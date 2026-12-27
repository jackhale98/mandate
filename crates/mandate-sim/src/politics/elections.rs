//! Elections (DEC-028), polls (DEC-029), and their research-informed
//! refinements (DEC-071).
//!
//! The pipeline per local election:
//! 1. **Open** (campaign start): candidacy and party nomination per seat;
//!    hidden race shocks and a national swing are drawn from keyed streams.
//! 2. **Campaign** (weekly): abstract NPC campaigning; persuasion decays.
//!    Pollsters publish noisy estimates (never the truth).
//! 3. **Election day**: per-cohort logit vote with separate turnout; plurality
//!    tabulation; seats change hands; a factor decomposition explains the result.

use super::parties::PartyId;
use super::{
    INSTANTIATED_TIERS, PoliticianId, PoliticsState, Post, Role, body_members_at, holder_of,
    mean_attitudes, members_of, new_politician,
};
use crate::events::EventKind;
use crate::population::{Cohort, PopulationState};
use crate::scheduler::{Outs, Reads};
use crate::spine::{Cause, Causes, Link, Pressure, Process, Shock, Thread};
use crate::world::{Jurisdiction, MunicipalityId, World};
use mandate_content::condition::NpcDeedKind;
use mandate_content::{
    ConstitutionDef, ContentBundle, ElectionCalendarDef, ElectionTiming, PoliticsParams, PostKey,
    PostRef,
};
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use mandate_core::math::{clamp, exp};
use mandate_core::{SimDate, SimRng, Stream};
use serde::{Deserialize, Serialize};

/// Results are kept for this many past elections per seat (save size).
const KEEP_ELECTIONS: usize = 3;

/// What a race is for: a constitution post (DEC-098). The saved shape of a
/// race's seat is a `Post`'s.
pub type Seat = Post;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    pub politician: PoliticianId,
    pub party: Option<PartyId>,
    /// Per race neighbourhood (aligned with `Race::hoods`), 0..1.
    pub awareness: Vec<f32>,
    /// Awareness when the campaign opened (for the "campaign" factor).
    pub awareness_start: Vec<f32>,
    /// Decaying persuasion from contact (utility units).
    pub persuasion: Vec<f32>,
    /// Turnout mobilisation from contact (0..1).
    pub mobilisation: Vec<f32>,
    /// Recent contact count (diminishing returns; decays).
    pub contacts: Vec<f32>,
    pub spent: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Race {
    pub seat: Seat,
    pub opened: SimDate,
    pub election_day: SimDate,
    pub hoods: Vec<u32>,
    pub incumbent: Option<PoliticianId>,
    pub candidates: Vec<Candidate>,
    pub partisan: bool,
    /// Hidden per-candidate shock (utility units), revealed on election day.
    pub shock: Vec<f32>,
    /// Hidden standard-normal draw for the race's shared polling error.
    pub poll_bias_z: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CandidateResult {
    pub politician: PoliticianId,
    pub party: Option<PartyId>,
    pub votes: u64,
    pub share: f32,
    /// Final poll average share (before the result), if polled.
    pub final_poll: Option<f32>,
}

/// One factor's contribution to the winner's margin over the runner-up (share points 0..1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FactorShare {
    pub factor: String,
    pub margin: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RaceResult {
    pub seat: Seat,
    pub date: SimDate,
    pub candidates: Vec<CandidateResult>,
    pub winner: PoliticianId,
    pub incumbent: Option<PoliticianId>,
    pub turnout: f32,
    pub decomposition: Vec<FactorShare>,
    /// Winner's share per neighbourhood (hood id, share).
    pub hood_winner_share: Vec<(u32, f32)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Poll {
    /// Index into `ElectionState::races`.
    pub race: u32,
    pub date: SimDate,
    pub pollster: u8,
    /// Share per candidate (aligned with the race's candidates), among decided voters.
    pub shares: Vec<f32>,
    pub undecided: f32,
    pub sample: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ElectionState {
    /// Races of the current campaign (empty between campaigns).
    pub races: Vec<Race>,
    pub polls: Vec<Poll>,
    /// National party swing for the current cycle (utility units, hidden).
    pub national_swing: Vec<f32>,
    /// Per pollster, per party house effect (share units).
    pub house_effects: Vec<Vec<f32>>,
    pub results: Vec<RaceResult>,
    /// Turnout per neighbourhood at the last election (population reads it for habit).
    pub last_hood_turnout: Vec<(u32, f32)>,
    pub last_election: Option<SimDate>,
    /// Campaign window of the current/next local election.
    pub campaign_open: Option<SimDate>,
    pub next_day: Option<SimDate>,
    /// Recounts asked for (STAGED_ARCS §8 item 11), kept while their
    /// results are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recounts: Vec<super::recount::Recount>,
}

impl ElectionState {
    /// The running races for posts of a jurisdiction.
    pub fn races_in(&self, at: Jurisdiction) -> impl Iterator<Item = (usize, &Race)> {
        self.races
            .iter()
            .enumerate()
            .filter(move |(_, r)| r.seat.at() == at)
    }

    pub fn latest_result(&self, seat: Seat) -> Option<&RaceResult> {
        self.results.iter().rev().find(|r| r.seat == seat)
    }
}

// --- Calendar ------------------------------------------------------------------

/// A post's election calendar and term (DEC-098): its own calendar if it
/// has one, else its tier's, with its own term. `None` for a post the
/// voters do not choose, or a tier without elections.
pub fn calendar_for(c: &ConstitutionDef, post: Post) -> Option<(&ElectionCalendarDef, u32)> {
    calendar_of(c, post.at().tier(), post.def(c)?)
}

fn calendar_of<'a>(
    c: &'a ConstitutionDef,
    tier: mandate_content::TierKey,
    d: PostRef<'a>,
) -> Option<(&'a ElectionCalendarDef, u32)> {
    if !d.elected() {
        return None;
    }
    let cal = d.calendar().or(c.tier(tier)?.elections.as_ref())?;
    Some((cal, (d.term_years() as u32).max(1)))
}

/// Whether a post (by definition) is elected on `day`.
fn elects_on(
    c: &ConstitutionDef,
    tier: mandate_content::TierKey,
    d: PostRef<'_>,
    day: SimDate,
) -> bool {
    calendar_of(c, tier, d).is_some_and(|(cal, term)| {
        next_election_day(cal, term, SimDate(day.0.saturating_sub(1))) == day
    })
}

/// The next election day strictly after `after` across the instantiated
/// tiers' elected posts, with its campaign length in weeks (the longest of
/// the posts elected that day).
pub fn next_cycle(c: &ConstitutionDef, after: SimDate) -> Option<(SimDate, u8)> {
    let mut best: Option<(SimDate, u8)> = None;
    for tier in INSTANTIATED_TIERS {
        let Some(t) = c.tier(tier) else { continue };
        for d in t.posts() {
            let Some((cal, term)) = calendar_of(c, tier, d) else {
                continue;
            };
            let day = next_election_day(cal, term, after);
            best = match best {
                Some((b, w)) if b < day => Some((b, w)),
                Some((b, w)) if b == day => Some((b, w.max(cal.campaign_weeks))),
                _ => Some((day, cal.campaign_weeks)),
            };
        }
    }
    best
}

/// The run's constitution, through the reads.
fn constitution<'a>(r: &Reads<'a>) -> Option<&'a ConstitutionDef> {
    r.content.constitutions.get(&r.meta.constitution)
}

/// The nomination gate for a post (`career.nomination`, by role word).
pub fn nomination_open(
    content: &ContentBundle,
    c: &ConstitutionDef,
    post: Post,
    standing: f64,
) -> bool {
    post.word(c)
        .and_then(|w| content.career.nomination.get(w))
        .is_none_or(|g| g.open(standing))
}

/// Whether a politician lives in a jurisdiction (their town, or above it).
fn lives_in(world: &World, p: &super::Politician, at: Jurisdiction) -> bool {
    let mut j = Some(Jurisdiction::town(MunicipalityId(p.municipality())));
    while let Some(x) = j {
        if x == at {
            return true;
        }
        j = x.parent(world);
    }
    false
}

/// First election day strictly after `after`.
pub fn next_election_day(cal: &ElectionCalendarDef, term: u32, after: SimDate) -> SimDate {
    let mut y = after.calendar().year;
    loop {
        if y % term == cal.cycle_offset as u32 % term {
            let d = SimDate::from_ymd(y, cal.month as u32, cal.day as u32);
            if d > after {
                return d;
            }
        }
        y += 1;
    }
}

// --- Daily system --------------------------------------------------------------

/// Politics domain, Elections phase, daily: open campaigns, campaign weekly,
/// publish polls, and hold elections on their day.
pub fn daily(st: &mut PoliticsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    super::recount::daily(st, r, out);
    let Some(c) = constitution(r) else {
        return;
    };
    let today = r.date;
    // Schedule: the next day any elected post is chosen, each on its own
    // term and calendar (one cycle in M6).
    let Some((next, weeks)) = next_cycle(c, SimDate(today.0.saturating_sub(1))) else {
        return;
    };
    let params = &r.content.politics;
    if st.elections.next_day.is_none_or(|d| d < today) {
        st.elections.next_day = Some(next);
        st.elections.campaign_open = Some(next.sub_days(weeks as u32 * 7));
    }
    let (Some(day), Some(open)) = (st.elections.next_day, st.elections.campaign_open) else {
        return;
    };
    // Opens on its day, or late (a game starting or loading inside the window).
    if today >= open && today < day && st.elections.races.is_empty() {
        open_campaign(st, r, out, c, day);
    }
    if !st.elections.races.is_empty() && today < day {
        let since = st
            .elections
            .races
            .first()
            .map(|r| r.opened)
            .unwrap_or(open)
            .days_until(today);
        if since.is_multiple_of(7) {
            campaign_week(st, r, out);
            broker_backing(st, r, out);
        }
        // From the day the campaign opens (playtest 2026-12-15: the race
        // had no poll to show until its third week).
        if since.is_multiple_of(params.polls.every_days.max(1) as u32) {
            publish_polls(st, r, out, day);
        }
    }
    if today == day && !st.elections.races.is_empty() {
        hold(st, r, out);
    }
}

trait DateExt {
    fn sub_days(self, d: u32) -> SimDate;
}
impl DateExt for SimDate {
    fn sub_days(self, d: u32) -> SimDate {
        SimDate(self.0.saturating_sub(d))
    }
}

// --- Opening: candidacy and nomination ------------------------------------------

fn names(r: &Reads<'_>) -> (Vec<String>, Vec<String>) {
    let g = r
        .content
        .name_pools
        .get("names.given")
        .map(|p| p.prefixes.clone())
        .unwrap_or_default();
    let f = r
        .content
        .name_pools
        .get("names.family")
        .map(|p| p.prefixes.clone())
        .unwrap_or_default();
    (g, f)
}

/// A sitting holder of an office stands again at this chance (a hidden
/// draw: the player is told only that they usually do).
const OFFICE_STANDS_AGAIN: f64 = 0.85;
/// A sitting member of a body stands again at this chance.
const SEAT_STANDS_AGAIN: f64 = 0.82;
/// Holders this old retire (an office's, a body's members').
pub const OFFICE_RETIRE_AGE: u32 = 74;
pub const SEAT_RETIRE_AGE: u32 = 76;

/// Whether a sitting holder (not the player) may stand again: the rule a
/// campaign's opening draws on, and the filing view shows in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outlook {
    /// They have served the post's term limit.
    TermLimited,
    /// They are of an age to retire.
    Retiring,
    /// They usually stand again (a draw the player does not see).
    Usually,
}

/// A sitting holder's outlook (`term_limit`: the post's, for an office;
/// `retire_age`: `OFFICE_RETIRE_AGE` or `SEAT_RETIRE_AGE`).
pub fn outlook(
    st: &PoliticsState,
    id: PoliticianId,
    year: u32,
    term_limit: Option<u8>,
    retire_age: u32,
) -> Outlook {
    let limited = term_limit.is_some_and(|l| st.get(id).is_some_and(|p| p.terms_in_office >= l));
    if limited {
        Outlook::TermLimited
    } else if age(st, id, year) >= retire_age {
        Outlook::Retiring
    } else {
        Outlook::Usually
    }
}

fn age(st: &PoliticsState, id: PoliticianId, year: u32) -> u32 {
    st.get(id)
        .map(|p| year.saturating_sub(p.birth_year))
        .unwrap_or(50)
}

/// Party support in a constituency: turnout-weighted attachment shares.
fn party_strength(pop: &PopulationState, hoods: &[u32], parties: usize) -> Vec<f64> {
    let mut acc = vec![0.0; parties];
    let mut total = 0.0;
    for &h in hoods {
        for c in &pop.hoods[h as usize].cohorts {
            let w = c.count as f64 * c.turnout as f64;
            total += w;
            for (p, a) in c.party_id.iter().enumerate().take(parties) {
                acc[p] += *a as f64 * w;
            }
        }
    }
    acc.iter().map(|a| a / total.pmax(1.0)).collect()
}

fn open_campaign(
    st: &mut PoliticsState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    c: &ConstitutionDef,
    day: SimDate,
) {
    let params = &r.content.politics;
    let pop = r.population();
    let world = r.world;
    let year = r.date.calendar().year;
    let seed = r.meta.seed;
    let np = st.parties.len();
    let (given, family) = names(r);
    // National swing and pollster house effects for this cycle.
    let mut cycle_rng = mandate_core::rng::keyed(seed, Stream::Elections, &[day.0 as u64, 0]);
    st.elections.national_swing = (0..np)
        .map(|_| cycle_rng.normal(0.0, params.vote.national_swing_sd) as f32)
        .collect();
    st.elections.house_effects = (0..params.polls.pollsters.len())
        .map(|_| {
            (0..np)
                .map(|_| cycle_rng.normal(0.0, params.polls.house_sd) as f32)
                .collect()
        })
        .collect();
    st.elections.polls.clear();
    let player = r.player.map(|p| p.politician);
    let filing = r.player.and_then(|p| p.filing);
    let standing = r.player.map(|p| p.tracks.standing as f64).unwrap_or(0.0);
    // A party will not renominate an officeholder it has lost patience with.
    let renominated = r
        .player
        .is_none_or(|p| p.tracks.standing as f64 >= params.vote.renomination_standing);
    if !renominated && !matches!(filing, Some(Filing::Retire)) {
        // The party's rule, on the player's Standing.
        out.events.record(
            r.date,
            EventKind::PlayerDeselected,
            [
                Cause::Pressure(Pressure::Track),
                Cause::Process(Process::Parties),
            ],
        );
    }
    // The post the player filed for, when it is not one they hold (standing
    // again for a post held is renomination, above). When their party does
    // not nominate them for it, they stand for what they hold as if they had
    // not filed, and are told why (play note 20).
    let held = player.and_then(|id| st.get(id)).and_then(|p| p.role.post());
    let player_party = player.and_then(|id| st.get(id)).and_then(|p| p.party);
    let sought = match filing {
        Some(Filing::Stand { post }) if Some(post) != held => Some(post),
        _ => None,
    };
    // Why the party passed the player over for `sought`, once decided. A
    // jurisdiction's offices are decided before its seats, so a refused
    // office leaves the player their seat (one instantiated tier: a seat and
    // the office filed for are in the same town).
    let mut refused: Option<Refusal> = None;
    // Whether the player defends what they hold (no filing, or a filing the
    // party refused) or files for `post`.
    let stands_for = |post: Post, refused: bool| match filing {
        None => true,
        Some(Filing::Stand { post: p }) => p == post || refused,
        Some(Filing::Retire) => false,
    };

    let mut races = Vec::new();
    for tier in INSTANTIATED_TIERS {
        let Some(t) = c.tier(tier) else { continue };
        for at in Jurisdiction::all_of(tier, world) {
            if !st.bodies.iter().any(|b| b.at == at) && !st.offices.iter().any(|o| o.at == at) {
                continue;
            }
            let all_hoods: Vec<u32> = at.hoods(world).into_iter().map(|h| h as u32).collect();
            // Keyed by the day and the jurisdiction (the local tier's key is
            // the town's alone, as before tiers).
            let key: Vec<u64> = match at.tier_index() {
                0 => vec![day.0 as u64, 1 + at.raw() as u64],
                i => vec![day.0 as u64, 1 + at.raw() as u64, i],
            };
            let mut rng = mandate_core::rng::keyed(seed, Stream::Elections, &key);
            // The members of the jurisdiction's bodies (an open office draws
            // ambitious members, who then leave their seats).
            let members = body_members_at(st, at);
            let mut leaving: Vec<PoliticianId> = Vec::new();
            let mut office_candidates: Vec<PoliticianId> = Vec::new();
            // --- Offices first: an open office draws ambitious members.
            for office in t
                .offices
                .iter()
                .filter(|o| elects_on(c, tier, PostRef::Office(o), day))
            {
                let Some(key) = PostKey::new(&office.id) else {
                    continue;
                };
                let post = Post::Office { office: key, at };
                let cal = calendar_for(c, post).map(|(cal, _)| cal);
                let Some(cal) = cal else { continue };
                let holder = holder_of(st, &office.id, at);
                let term_limit = office.term_limit;
                let gate = nomination_open(r.content, c, post, standing);
                let holder_runs = holder.is_some_and(|id| {
                    let p = st.get(id);
                    let limited =
                        term_limit.is_some_and(|l| p.is_some_and(|p| p.terms_in_office >= l));
                    if Some(id) == player {
                        return stands_for(post, refused.is_some()) && !limited && renominated;
                    }
                    outlook(st, id, year, term_limit, OFFICE_RETIRE_AGE) == Outlook::Usually
                        && rng.chance(OFFICE_STANDS_AGAIN)
                });
                // A challenge to the party's own holder (DEC-015; owner,
                // 2026-12-16, decision 4): the player filed for the office
                // their party holds, its holder stands again, and the office
                // declares how a party chooses its candidate. Decided now, by
                // the odds the nomination card shows; the winner is the
                // party's nominee. Its own keyed draw: the jurisdiction's
                // stream does not move.
                let mut lost_primary = false;
                let holder_runs = match (holder, player) {
                    (Some(h), Some(me))
                        if holder_runs
                            && h != me
                            && sought == Some(post)
                            && gate
                            && st.get(h).and_then(|p| p.party).is_some()
                            && st.get(me).is_some_and(|p| {
                                p.party == st.get(h).and_then(|x| x.party) && lives_in(world, p, at)
                            }) =>
                    {
                        match super::primary::odds(
                            r.content, c, st, pop, world, post, me, standing, h,
                        ) {
                            Some(o) => {
                                let (won, share) = super::primary::roll(seed, day, post, o.odds);
                                primary_held(st, r, out, post, &o, me, won, share);
                                lost_primary = !won;
                                !won
                            }
                            None => holder_runs,
                        }
                    }
                    _ => holder_runs,
                };
                let strength = party_strength(pop, &all_hoods, np);
                // A credible challenger (audit fix 4): the weaker the
                // party holding the office (its approval against the
                // nation's, its terms in it), the likelier another party
                // fields a known member, and the better its recruit.
                let gov_party = holder.and_then(|id| st.get(id)).and_then(|p| p.party);
                let ch = &params.vote.challenger;
                let weakness = match gov_party {
                    Some(_) => {
                        let held = super::party_terms(st, post)
                            .saturating_sub(params.vote.change_grace_terms);
                        clamp(
                            ch.record_scale
                                * (national_approval(pop) - approval_in(pop, &all_hoods))
                                + ch.per_term * f64::from(held),
                            0.0,
                            1.0,
                        )
                    }
                    None => 0.0,
                };
                let mut cands: Vec<PoliticianId> = Vec::new();
                for pi in 0..np {
                    let pid = PartyId(pi as u32);
                    if pi >= 2 && strength[pi] < params.vote.minor_party_threshold {
                        continue;
                    }
                    if holder_runs
                        && holder
                            .and_then(|id| st.get(id))
                            .is_some_and(|p| p.party == Some(pid))
                    {
                        if let Some(id) = holder {
                            cands.push(id);
                        }
                        continue;
                    }
                    // The player's party nominates the player when they file
                    // (the post's nomination gate, `career.nomination`).
                    if filing == Some(Filing::Stand { post })
                        && player
                            .and_then(|id| st.get(id))
                            .is_some_and(|p| p.party == Some(pid) && lives_in(world, p, at))
                        && gate
                    {
                        if let Some(id) = player {
                            cands.push(id);
                            if members.contains(&id) {
                                leaving.push(id);
                            }
                        }
                        continue;
                    }
                    // An ambitious member of this party, else a fresh candidate.
                    let pick = members
                        .iter()
                        .copied()
                        .filter(|id| Some(*id) != player)
                        .filter(|id| {
                            st.get(*id)
                                .is_some_and(|p| p.party == Some(pid) && p.ambition > 0.6)
                        })
                        .max_by(|a, b| {
                            let s = |id: &PoliticianId| {
                                st.get(*id).map(|p| p.ambition + p.oratory).unwrap_or(0.0)
                            };
                            s(a).pcmp(&s(b))
                        })
                        .filter(|_| {
                            let w = if Some(pid) == gov_party {
                                0.0
                            } else {
                                weakness
                            };
                            rng.chance(ch.member_runs + (1.0 - ch.member_runs) * w)
                        });
                    let id = match pick {
                        Some(id) => {
                            leaving.push(id);
                            id
                        }
                        None => {
                            let id = recruit(
                                st, &mut rng, &given, &family, world, pop, &all_hoods, pid, year,
                                r.content, seed,
                            );
                            if Some(pid) != gov_party
                                && let Some(p) = st.get_mut(id)
                            {
                                let k = (ch.quality * weakness) as f32;
                                p.oratory += k * (1.0 - p.oratory);
                                p.integrity += k * (1.0 - p.integrity);
                            }
                            id
                        }
                    };
                    cands.push(id);
                }
                if sought == Some(post) && !player.is_some_and(|id| cands.contains(&id)) {
                    let holder_stands = holder_runs
                        && holder
                            .and_then(|id| st.get(id))
                            .is_some_and(|h| h.party.is_some() && h.party == player_party);
                    refused = Some(Refusal::of(
                        st,
                        &cands,
                        player_party,
                        holder.filter(|_| holder_stands),
                        gate,
                        nomination_min(r.content, c, post),
                    ));
                    if lost_primary && let Some(x) = refused.as_mut() {
                        x.reason = "primary";
                    }
                }
                if !cands.is_empty() {
                    races.push(new_race(
                        st,
                        r,
                        post,
                        all_hoods.clone(),
                        holder,
                        cands.clone(),
                        cal,
                        day,
                        &mut rng,
                    ));
                }
                office_candidates.extend(cands);
            }
            // --- Then each body's seats, constituency by constituency.
            for body in t
                .bodies
                .iter()
                .filter(|b| elects_on(c, tier, PostRef::Body(b), day))
            {
                let Some(key) = PostKey::new(&body.id) else {
                    continue;
                };
                if PostRef::Body(body).constituency() != Some(mandate_content::Constituency::Ward) {
                    // At-large bodies are not instantiated here yet (validation).
                    continue;
                }
                let sitting_members: Vec<PoliticianId> = members_of(st, &body.id, at).to_vec();
                let wards: Vec<_> = at.constituencies(world).cloned().collect();
                for (wi, ward) in wards.iter().enumerate() {
                    let post = Post::Seat {
                        body: key,
                        at,
                        constituency: Some(ward.id),
                    };
                    let Some((cal, _)) = calendar_for(c, post) else {
                        continue;
                    };
                    let hoods: Vec<u32> = ward.neighborhoods.iter().map(|h| h.0).collect();
                    let sitting = sitting_members.get(wi).copied();
                    let runs = sitting.is_some_and(|id| {
                        if leaving.contains(&id) {
                            return false;
                        }
                        if Some(id) == player {
                            return stands_for(post, refused.is_some()) && renominated;
                        }
                        outlook(st, id, year, None, SEAT_RETIRE_AGE) == Outlook::Usually
                            && rng.chance(SEAT_STANDS_AGAIN)
                    });
                    let gate = nomination_open(r.content, c, post, standing);
                    let strength = party_strength(pop, &hoods, np);
                    // A credible challenger for a seat (tuning pass,
                    // 2026-12-15): a sitting member who stands again on a
                    // thin record of their own draws known names and
                    // better recruits from the other parties.
                    let ch = &params.vote.challenger;
                    let sitting_party = sitting.and_then(|id| st.get(id)).and_then(|p| p.party);
                    let weakness = match sitting.and_then(|id| st.get(id)) {
                        Some(p) if runs => clamp(
                            ch.seat_record_scale
                                * (params.vote.record_baseline - f64::from(p.record)),
                            0.0,
                            1.0,
                        ),
                        _ => 0.0,
                    };
                    let mut cands = Vec::new();
                    for pi in 0..np {
                        let pid = PartyId(pi as u32);
                        if pi >= 2 && strength[pi] < params.vote.minor_party_threshold {
                            continue;
                        }
                        if runs
                            && sitting
                                .and_then(|id| st.get(id))
                                .is_some_and(|p| p.party == Some(pid))
                        {
                            if let Some(id) = sitting {
                                cands.push(id);
                            }
                            continue;
                        }
                        // A player who filed for this seat (not one they
                        // hold: that is renomination, above) is their
                        // party's nominee there.
                        if sought == Some(post)
                            && gate
                            && player
                                .and_then(|id| st.get(id))
                                .is_some_and(|p| p.party == Some(pid))
                        {
                            if let Some(id) = player {
                                cands.push(id);
                            }
                            continue;
                        }
                        // A former officeholder of this party living here, else a recruit.
                        let former = st
                            .politicians
                            .iter()
                            .filter(|p| {
                                !p.in_office()
                                    && lives_in(world, p, at)
                                    && p.party == Some(pid)
                                    && !p.is_player
                                    && hoods.contains(&p.home)
                                    && year.saturating_sub(p.birth_year) < 70
                                    && p.ambition > 0.5
                            })
                            .map(|p| p.id)
                            .find(|id| !office_candidates.contains(id));
                        let w = if Some(pid) == sitting_party {
                            0.0
                        } else {
                            weakness
                        };
                        let id = match former {
                            Some(id) if rng.chance(0.6 + 0.4 * w) => id,
                            _ => {
                                let id = recruit(
                                    st, &mut rng, &given, &family, world, pop, &hoods, pid, year,
                                    r.content, seed,
                                );
                                if w > 0.0
                                    && let Some(p) = st.get_mut(id)
                                {
                                    let k = (ch.quality * w) as f32;
                                    p.oratory += k * (1.0 - p.oratory);
                                    p.integrity += k * (1.0 - p.integrity);
                                }
                                id
                            }
                        };
                        cands.push(id);
                    }
                    if sought == Some(post) && !player.is_some_and(|id| cands.contains(&id)) {
                        let sitting_stands = runs
                            && sitting
                                .and_then(|id| st.get(id))
                                .is_some_and(|h| h.party.is_some() && h.party == player_party);
                        refused = Some(Refusal::of(
                            st,
                            &cands,
                            player_party,
                            sitting.filter(|_| sitting_stands),
                            gate,
                            nomination_min(r.content, c, post),
                        ));
                    }
                    races.push(new_race(
                        st, r, post, hoods, sitting, cands, cal, day, &mut rng,
                    ));
                }
            }
        }
    }
    // The player filed for a post and is not on its ballot: say why, and
    // what they stand for now (play note 20).
    let on_ballot = |race: &Race| {
        race.candidates
            .iter()
            .any(|cd| Some(cd.politician) == player)
    };
    let refusal = sought
        .filter(|post| {
            !races
                .iter()
                .any(|race| race.seat == *post && on_ballot(race))
        })
        .map(|post| {
            let instead = races
                .iter()
                .find(|race| on_ballot(race))
                .map(|race| race.seat);
            (post, refused.unwrap_or_default(), instead)
        });
    st.elections.races = races;
    out.events.record(
        r.date,
        EventKind::CampaignOpened { election_day: day },
        Cause::Process(Process::Elections),
    );
    // The player's rival is their strongest opponent in the race they now
    // stand in, from the day it opens (the playtest of 2026-12-15: "Your
    // rival: Hal (mayor)" through a ward race until the month turned).
    if let Some(pl) = r.player {
        let m = pl.home().index();
        let found = crate::characters::town::rival_why(st, world, Some(c), r.player, m);
        if let Some(t) = st.characters.towns.get_mut(m) {
            let was = t.rival;
            t.rival = found.map(|(id, _)| id);
            if let Some((now, why)) = found
                && was != Some(now)
            {
                out.events.record(
                    r.date,
                    EventKind::RivalChanged {
                        municipality: m as u32,
                        rival: now.0,
                        was: was.map(|w| w.0),
                        why: why.word().into(),
                    },
                    Cause::Process(Process::Elections),
                );
            }
        }
    }
    if let Some((post, why, instead)) = refusal {
        // The party's rule, and what lay behind it: the holder's own choice
        // to stand again, or the player's Standing.
        let behind = match why.holder.and_then(|id| st.get(id)) {
            Some(h) => Cause::Actor(h.character),
            None => Cause::Pressure(Pressure::Track),
        };
        out.events.record(
            r.date,
            EventKind::NominationRefused {
                post,
                reason: why.reason.into(),
                nominee: why.nominee.map(|id| id.0),
                standing: standing.pmax(0.0).round() as u32,
                min_standing: why.min.map(|m| m.pmax(0.0).round() as u32),
                instead,
            },
            [Cause::Process(Process::Parties), behind],
        );
    }
}

/// A challenge decided (`primary`): the fact, what the holder remembers
/// (beaten by the player, or stood against), and a lost challenge's cost
/// with the party (`vote.primary.loss_standing`, applied by the player).
#[allow(clippy::too_many_arguments)]
fn primary_held(
    st: &mut PoliticsState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    post: Post,
    o: &super::primary::PrimaryOdds,
    me: PoliticianId,
    won: bool,
    share: f64,
) {
    use crate::characters::{MemoryKind, remember};
    let pct = |x: f64| clamp((x * 100.0).round(), 0.0, 100.0) as u32;
    let holder_char = st.get(o.holder).map(|p| p.character);
    let my_char = st.get(me).map(|p| p.character);
    let mut causes = Causes::from(Cause::Process(Process::Parties));
    if let Some(hc) = holder_char {
        causes = causes.and(Cause::Actor(hc));
    }
    out.events.record(
        r.date,
        EventKind::PrimaryHeld {
            post,
            how: o.how.word().into(),
            holder: o.holder.0,
            won,
            odds: pct(o.odds),
            share: pct(share),
        },
        causes,
    );
    if let (Some(hc), Some(mc)) = (holder_char, my_char) {
        let kind = if won {
            MemoryKind::DefeatedMe
        } else {
            MemoryKind::StoodAgainstMe
        };
        let subject = Some(crate::characters::Subject::Seat { seat: post });
        remember(st, r.content, r.date, hc, mc, kind, subject, None);
    }
    if !won {
        out.effects.push(
            crate::scheduler::Effect::PlayerTrack {
                standing: r.content.politics.vote.primary.loss_standing as f32,
                viability: 0.0,
                money: 0.0,
                legal_floor: None,
            },
            Cause::Process(Process::Parties),
        );
    }
}

/// Why the player's party did not nominate them for the post they filed
/// for (play note 20).
#[derive(Clone, Copy, Debug)]
struct Refusal {
    /// `holder` (the party's sitting holder stands again), `standing` (below
    /// the post's gate), `party` (the party fields no one there), `other`.
    reason: &'static str,
    /// The party's sitting holder, when they stand again.
    holder: Option<PoliticianId>,
    /// The party's nominee instead.
    nominee: Option<PoliticianId>,
    /// The post's Standing gate, if it has one.
    min: Option<f64>,
}

impl Default for Refusal {
    fn default() -> Self {
        Refusal {
            reason: "other",
            holder: None,
            nominee: None,
            min: None,
        }
    }
}

impl Refusal {
    fn of(
        st: &PoliticsState,
        cands: &[PoliticianId],
        party: Option<PartyId>,
        holder: Option<PoliticianId>,
        gate: bool,
        min: Option<f64>,
    ) -> Refusal {
        let nominee = party.and_then(|pid| {
            cands
                .iter()
                .copied()
                .find(|id| st.get(*id).is_some_and(|p| p.party == Some(pid)))
        });
        let reason = if holder.is_some() {
            "holder"
        } else if !gate {
            "standing"
        } else if nominee.is_none() {
            "party"
        } else {
            "other"
        };
        Refusal {
            reason,
            holder,
            nominee,
            min,
        }
    }
}

/// The Standing a post's nomination gate asks (`career.nomination`), if any.
pub fn nomination_min(content: &ContentBundle, c: &ConstitutionDef, post: Post) -> Option<f64> {
    post.word(c)
        .and_then(|w| content.career.nomination.get(w))
        .and_then(|g| g.min_standing)
}

/// A fresh candidate for a party, from the neighbourhoods of a race: their
/// home is one of them, and they live in its town.
#[allow(clippy::too_many_arguments)]
fn recruit(
    st: &mut PoliticsState,
    rng: &mut SimRng,
    given: &[String],
    family: &[String],
    world: &World,
    pop: &PopulationState,
    hoods: &[u32],
    party: PartyId,
    year: u32,
    content: &mandate_content::ContentBundle,
    seed: u64,
) -> PoliticianId {
    let hs: Vec<usize> = hoods.iter().map(|h| *h as usize).collect();
    let local = mean_attitudes(pop, &hs);
    let platform = st
        .party(party)
        .map(|p| p.platform.clone())
        .unwrap_or_else(|| local.clone());
    let mut att = vec![0.0f32; local.len()];
    for k in 0..att.len().min(platform.len()) {
        att[k] = clamp(
            0.55 * platform[k] as f64 + 0.45 * local[k] as f64 + rng.normal(0.0, 0.12),
            -1.0,
            1.0,
        ) as f32;
    }
    let home = *rng.pick(hoods).unwrap_or(&0);
    let town = world
        .neighborhoods
        .get(home as usize)
        .map(|n| n.municipality)
        .unwrap_or(MunicipalityId(0));
    let municipality = town.0;
    let id = new_politician(
        st,
        rng,
        given,
        family,
        Role::Private { home: town },
        att,
        Some(party),
        home,
        year,
        content,
        seed,
    );
    if let Some(p) = st.get_mut(id) {
        p.birth_year = year.saturating_sub(rng.range_i64(26, 62) as u32);
    }
    // The party's longest-serving local officeholder takes them under their wing.
    let mentor = st
        .politicians
        .iter()
        .filter(|p| {
            p.id != id
                && !p.is_player
                && p.in_office()
                && p.party == Some(party)
                && p.municipality() == municipality
        })
        .max_by(|a, b| {
            a.years_in_office
                .cmp(&b.years_in_office)
                .then(b.id.cmp(&a.id))
        })
        .map(|p| p.character);
    if let (Some(m), Some(me)) = (mentor, st.get(id).map(|p| p.character)) {
        crate::characters::bond(st, content, me, m, crate::characters::Bond::Mentor, true);
    }
    id
}

#[allow(clippy::too_many_arguments)]
fn new_race(
    st: &PoliticsState,
    r: &Reads<'_>,
    seat: Seat,
    hoods: Vec<u32>,
    incumbent: Option<PoliticianId>,
    candidates: Vec<PoliticianId>,
    cal: &ElectionCalendarDef,
    day: SimDate,
    rng: &mut SimRng,
) -> Race {
    let params = &r.content.politics;
    let pop = r.population();
    let player = r.player.map(|p| p.politician);
    let cands = candidates
        .iter()
        .map(|id| {
            let p = st.get(*id);
            let in_office_here =
                p.is_some_and(|p| p.role.post().is_some_and(|q| q.at() == seat.at()));
            let is_incumbent = Some(*id) == incumbent;
            let awareness: Vec<f32> = hoods
                .iter()
                .map(|h| {
                    if Some(*id) == player {
                        let cs = &pop.hoods[*h as usize].cohorts;
                        let (s, n) = cs.iter().fold((0.0f64, 0.0f64), |(s, n), c| {
                            (
                                s + c.player_awareness as f64 * c.count as f64,
                                n + c.count as f64,
                            )
                        });
                        let own = (s / n.pmax(1.0)) as f32;
                        return if is_incumbent {
                            own.pmax(
                                params.vote.incumbent_awareness as f32
                                    * params.vote.player_incumbent_awareness as f32,
                            )
                        } else {
                            own.pmax(params.vote.challenger_awareness as f32)
                        };
                    }
                    let base = if is_incumbent {
                        params.vote.incumbent_awareness
                    } else if in_office_here {
                        params.vote.incumbent_awareness * params.vote.officeholder_awareness
                    } else {
                        params.vote.challenger_awareness
                    };
                    let home = p.is_some_and(|p| p.home == *h);
                    (base
                        + if home {
                            params.vote.home_awareness_bonus
                        } else {
                            0.0
                        })
                    .pmin(params.vote.awareness_cap) as f32
                })
                .collect();
            Candidate {
                politician: *id,
                party: p.and_then(|p| p.party),
                awareness_start: awareness.clone(),
                awareness,
                persuasion: vec![0.0; hoods.len()],
                mobilisation: vec![0.0; hoods.len()],
                contacts: vec![0.0; hoods.len()],
                spent: 0.0,
            }
        })
        .collect::<Vec<_>>();
    let n = cands.len();
    Race {
        seat,
        opened: r.date,
        election_day: day,
        hoods,
        incumbent,
        candidates: cands,
        partisan: cal.partisan_ballot,
        shock: (0..n)
            .map(|_| rng.normal(0.0, params.vote.race_shock_sd) as f32)
            .collect(),
        poll_bias_z: (0..n).map(|_| rng.normal(0.0, 1.0) as f32).collect(),
    }
}

// --- Campaign ------------------------------------------------------------------

/// Weekly: persuasion and contact decay; abstract campaigning for NPC candidates.
fn campaign_week(st: &mut PoliticsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let params = &r.content.politics.campaign;
    let decay = exp(-7.0 * core_ln2() / params.persuasion_half_life_days.pmax(1.0)) as f32;
    let player = r.player.map(|p| p.politician);
    let focus = r.player.map(|p| p.focus()).unwrap_or_default();
    let pop = r.population();
    let rng = out.rng.get(Stream::Elections);
    let PoliticsState {
        elections,
        politicians,
        ..
    } = st;
    for race in elections.races.iter_mut() {
        for c in race.candidates.iter_mut() {
            for v in c.persuasion.iter_mut() {
                *v *= decay;
            }
            for v in c.contacts.iter_mut() {
                *v *= params.contact_memory as f32;
            }
            // The player campaigns with commands; NPCs in the player's town use
            // the full AI (npc.rs). Everyone else is abstracted here.
            if Some(c.politician) == player || focus.contains(&race.seat.at()) {
                continue;
            }
            // NPC campaign effort: contacts weighted toward populous neighbourhoods
            // they are least known in (DEC-030: the same contact rules as the player).
            let skill = politicians
                .get(c.politician.index())
                .map(|p| params.npc_effort_base + p.oratory as f64)
                .unwrap_or(1.0);
            let effort = params.npc_contacts_per_week * skill;
            let mut whole = effort.floor() as u32;
            if rng.chance(effort - effort.floor()) {
                whole += 1;
            }
            for _ in 0..whole {
                let weights: Vec<f64> = race
                    .hoods
                    .iter()
                    .enumerate()
                    .map(|(i, h)| {
                        let adults = pop.hoods[*h as usize].adults() as f64;
                        adults * (1.05 - c.awareness[i] as f64) / (1.0 + c.contacts[i] as f64)
                    })
                    .collect();
                if let Some(i) = rng.weighted_index(&weights) {
                    contact(c, i, params, 1.0);
                }
            }
        }
    }
}

/// Whom the power broker of a race's jurisdiction backs (M6 note 27): the
/// candidate they regard most (their opinion of them plus
/// `characters.broker.back_values` × shared views), at least
/// `back_min_opinion`; ties go to the earlier candidate. Nobody when the
/// broker is standing themselves. Read from live state each week, so
/// nothing is stored: (the broker, the candidate's index in the race).
pub fn backed(
    pol: &PoliticsState,
    world: &World,
    pop: &PopulationState,
    content: &ContentBundle,
    race: &Race,
) -> Option<(crate::characters::CharacterId, usize)> {
    let broker = crate::characters::town::broker_of(pol, world, pop, race.seat.at())?;
    let k = &content.characters.broker;
    let char_of = |p: PoliticianId| pol.get(p).map(|x| x.character);
    if race
        .candidates
        .iter()
        .any(|c| char_of(c.politician) == Some(broker))
    {
        return None;
    }
    let views = broker_views(pol, world, broker)?;
    let mut best: Option<(usize, f64)> = None;
    for (i, c) in race.candidates.iter().enumerate() {
        let Some(regard) = regard(pol, content, &views, broker, c.politician) else {
            continue;
        };
        if regard >= k.back_min_opinion && best.is_none_or(|b| regard > b.1) {
            best = Some((i, regard));
        }
    }
    best.map(|(i, _)| (broker, i))
}

/// The broker's views (one per attitude).
pub fn broker_views(
    pol: &PoliticsState,
    world: &World,
    broker: crate::characters::CharacterId,
) -> Option<Vec<f64>> {
    Some(
        crate::characters::profile(pol, world, broker)?
            .values
            .iter()
            .map(|v| *v as f64)
            .collect(),
    )
}

/// How much a broker thinks of a politician: their opinion of them plus
/// `characters.broker.back_values` × shared views (−1..1).
pub fn regard(
    pol: &PoliticsState,
    content: &ContentBundle,
    views: &[f64],
    broker: crate::characters::CharacterId,
    who: PoliticianId,
) -> Option<f64> {
    let p = pol.get(who)?;
    let opinion = pol
        .characters
        .edge(broker, p.character)
        .map(|e| e.opinion as f64)
        .unwrap_or(0.0);
    Some(opinion + content.characters.broker.back_values * super::alignment(views, &p.attitudes))
}

/// Whom the broker of race `ri`'s jurisdiction works against in it (DEC-096
/// §3): the candidate they regard least, at or below `oppose_regard`; and
/// whom they fund instead, that candidate's strongest opponent (by the
/// polls, else the one they regard most). Nobody when the broker stands.
/// (the broker, against, funded), as candidate indices.
pub fn opposed(
    pol: &PoliticsState,
    world: &World,
    pop: &PopulationState,
    content: &ContentBundle,
    ri: usize,
) -> Option<(crate::characters::CharacterId, usize, usize)> {
    let race = pol.elections.races.get(ri)?;
    let broker = crate::characters::town::broker_of(pol, world, pop, race.seat.at())?;
    let k = &content.characters.broker;
    if race
        .candidates
        .iter()
        .any(|c| pol.get(c.politician).map(|p| p.character) == Some(broker))
    {
        return None;
    }
    let views = broker_views(pol, world, broker)?;
    let regards: Vec<f64> = race
        .candidates
        .iter()
        .map(|c| regard(pol, content, &views, broker, c.politician).unwrap_or(0.0))
        .collect();
    let (against, low) = regards
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.pcmp(b.1).then(a.0.cmp(&b.0)))?;
    if *low > k.oppose_regard {
        return None;
    }
    let polls = poll_average(&pol.elections, ri);
    let strength = |i: usize| match &polls {
        Some(p) => p.get(i).copied().unwrap_or(0.0) as f64,
        None => regards[i],
    };
    let funded = (0..race.candidates.len())
        .filter(|i| *i != against)
        .max_by(|a, b| strength(*a).pcmp(&strength(*b)).then(b.cmp(a)))?;
    Some((broker, against, funded))
}

/// The broker's backing, weekly (M6 note 27): money for the candidate they
/// favour (`back_money`; the player's through an effect request) and their
/// organisation's door-knocking (`back_contacts` canvass-equivalents, each
/// where the candidate is least known among the most people, as an NPC
/// campaign spends its own). Draws nothing.
fn broker_backing(st: &mut PoliticsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let k = &r.content.characters.broker;
    let params = &r.content.politics.campaign;
    let pop = r.population();
    let player = r.player.map(|p| p.politician);
    let focus = r.player.map(|p| p.focus()).unwrap_or_default();
    for ri in 0..st.elections.races.len() {
        let Some((broker, ci)) = backed(st, r.world, pop, r.content, &st.elections.races[ri])
        else {
            continue;
        };
        let race = &mut st.elections.races[ri];
        let Some(c) = race.candidates.get_mut(ci) else {
            continue;
        };
        for _ in 0..k.back_contacts {
            let best = race
                .hoods
                .iter()
                .enumerate()
                .map(|(i, h)| {
                    let adults = pop.hoods.get(*h as usize).map_or(0, |x| x.adults()) as f64;
                    (
                        i,
                        adults * (1.05 - c.awareness[i] as f64) / (1.0 + c.contacts[i] as f64),
                    )
                })
                .fold(None::<(usize, f64)>, |b, x| match b {
                    Some(b) if b.1 >= x.1 => Some(b),
                    _ => Some(x),
                });
            if let Some((i, _)) = best {
                contact(c, i, params, 1.0);
            }
        }
        let who = c.politician;
        let (opened, at) = (race.opened, race.seat.at());
        // The broker's backing, logged once a race (the deeds log, E4).
        if let Some(w) = st.get(who).map(|p| p.character)
            && !super::deeds::since(st, opened)
                .iter()
                .any(|d| d.by == broker && d.deed == NpcDeedKind::Endorse && d.person == Some(w))
        {
            let d = super::deeds::NpcDeed::new(r.date, broker, NpcDeedKind::Endorse, at).person(w);
            super::deeds::record(st, &focus, d);
        }
        give(st, out, player, who, k.back_money, Cause::Actor(broker));
    }
    // Open opposition (DEC-096 §3): money behind the strongest opponent of
    // whoever the broker works against, told once a campaign.
    if k.rival_money <= 0.0 {
        return;
    }
    let since = st
        .elections
        .races
        .iter()
        .map(|r| r.opened)
        .min()
        .unwrap_or(r.date);
    let told: Vec<(u32, u32, u32)> = out
        .events
        .iter()
        .rev()
        .take_while(|e| e.date >= since)
        .filter_map(|e| match e.kind {
            EventKind::BrokerFundedRival {
                broker,
                politician,
                against,
                ..
            } => Some((broker, politician, against)),
            _ => None,
        })
        .collect();
    for ri in 0..st.elections.races.len() {
        let Some((broker, against, funded)) = opposed(st, r.world, pop, r.content, ri) else {
            continue;
        };
        let race = &st.elections.races[ri];
        let (against, funded) = (
            race.candidates[against].politician,
            race.candidates[funded].politician,
        );
        let at = race.seat.at();
        let cause = Cause::Actor(broker);
        if !told.contains(&(broker.0, funded.0, against.0)) {
            out.events.record(
                r.date,
                EventKind::BrokerFundedRival {
                    broker: broker.0,
                    politician: funded.0,
                    against: against.0,
                    municipality: at.municipality().map_or(u32::MAX, |m| m.0),
                },
                cause,
            );
            // Money behind a candidate, against another (the deeds log, E4).
            if let (Some(f), Some(a)) = (
                st.get(funded).map(|p| p.character),
                st.get(against).map(|p| p.character),
            ) {
                let d = super::deeds::NpcDeed::new(r.date, broker, NpcDeedKind::Fund, at)
                    .person(f)
                    .against(a);
                super::deeds::record(st, &focus, d);
            }
            // Funding is on the record: the one worked against knows.
            if Some(against) != player
                && let Some(h) = st.get(against).map(|p| p.character)
            {
                crate::characters::remember(
                    st,
                    r.content,
                    r.date,
                    h,
                    broker,
                    crate::characters::MemoryKind::StoodAgainstMe,
                    None,
                    Some(k.oppose_opinion),
                );
            }
        }
        give(st, out, player, funded, k.rival_money, cause);
    }
}

/// Campaign money from the broker: the player's through an effect request.
fn give(
    st: &mut PoliticsState,
    out: &mut Outs<'_>,
    player: Option<PoliticianId>,
    who: PoliticianId,
    money: f64,
    cause: Cause,
) {
    if Some(who) == player {
        out.effects.push(
            crate::scheduler::Effect::PlayerTrack {
                standing: 0.0,
                viability: 0.0,
                money,
                legal_floor: None,
            },
            cause,
        );
    } else if let Some(p) = st.get_mut(who) {
        p.funds += money;
    }
}

fn core_ln2() -> f64 {
    core::f64::consts::LN_2
}

/// Apply one campaign contact (canvass-equivalent) to a neighbourhood, with
/// diminishing returns. `scale` lets town halls and ads reuse the rule.
pub fn contact(c: &mut Candidate, i: usize, params: &mandate_content::CampaignParams, scale: f64) {
    let factor = mandate_core::math::pow(params.diminishing, c.contacts[i] as f64) * scale;
    c.awareness[i] = clamp(
        c.awareness[i] as f64
            + params.awareness_per_canvass * factor * (1.0 - c.awareness[i] as f64),
        0.0,
        1.0,
    ) as f32;
    c.persuasion[i] += (params.persuasion_per_canvass * factor) as f32;
    c.mobilisation[i] = clamp(
        c.mobilisation[i] as f64 + params.mobilisation_per_canvass * factor,
        0.0,
        1.0,
    ) as f32;
    c.contacts[i] += 1.0;
}

/// One ad buy: broad, shallow reach (money instead of time). Raises name
/// recognition everywhere in the race, persuades a little, mobilises nobody,
/// and saturates within a turn (`nth` = buys already made this turn).
pub fn advertise(c: &mut Candidate, params: &mandate_content::CampaignParams, nth: u8) {
    let f = mandate_core::math::pow(params.ad_saturation, nth as f64);
    for i in 0..c.awareness.len() {
        c.awareness[i] = clamp(
            c.awareness[i] as f64 + params.awareness_per_ad * f * (1.0 - c.awareness[i] as f64),
            0.0,
            1.0,
        ) as f32;
        c.persuasion[i] += (params.ad_persuasion_share * params.persuasion_per_canvass * f) as f32;
    }
    c.spent += params.ad_cost as f64;
}

// --- Vote model ------------------------------------------------------------------

/// Which utility terms to include (all for the real count; one off for decomposition).
#[derive(Clone, Copy)]
struct Terms {
    issues: bool,
    party: bool,
    valence: bool,
    record: bool,
    campaign: bool,
    shock: bool,
    /// Time for a change (audit fix 4).
    change: bool,
    /// Fraction of the hidden race shock visible (polls see part of it late on).
    shock_visible: f64,
}

const ALL: Terms = Terms {
    issues: true,
    party: true,
    valence: true,
    record: true,
    campaign: true,
    shock: true,
    change: true,
    shock_visible: 1.0,
};

/// Context shared by every cohort in a race.
struct RaceCtx<'a> {
    race: &'a Race,
    st: &'a PoliticsState,
    params: &'a PoliticsParams,
    pop: &'a PopulationState,
    player: Option<PoliticianId>,
    mean: Vec<f32>,
    beta: f64,
    turnout_mult: f64,
    media: f64,
    retro: f64,
    /// Approval of local government across the nation (residents' mean):
    /// the benchmark a place's own approval is judged against.
    approval_benchmark: f64,
    /// Local viability per candidate (party strength relative to the strongest).
    viability: Vec<f64>,
    /// How much the constituency's voters weigh each issue (mean 1; DEC-078
    /// decision 3, per constituency since N2).
    salience: Vec<f64>,
    /// The party holding the post at the campaign's opening (the
    /// incumbent's), and for an office the cost of its time in it (audit
    /// fix 4: `change_per_term` × terms beyond the grace, capped).
    gov_party: Option<PartyId>,
    change: f64,
    /// Scandal of the outgoing holder of an office, when they do not run
    /// (their party's nominee carries `governing_party_record` of it).
    stain: f64,
    /// The player's party, when the player is not a candidate in this race
    /// for an office (their coattails, audit fix 4).
    coattail_party: Option<PartyId>,
}

/// Mean attitude standard deviation across a set of neighbourhoods (polarisation).
fn polarisation(pop: &PopulationState, hoods: &[u32], mean: &[f32]) -> f64 {
    let na = mean.len();
    let mut acc = 0.0;
    let mut w = 0.0;
    for &h in hoods {
        for c in &pop.hoods[h as usize].cohorts {
            let n = c.count as f64;
            for k in 0..na {
                let d = c.attitudes[k] as f64 - mean[k] as f64;
                acc += d * d * n;
            }
            w += n * na as f64;
        }
    }
    mandate_core::math::sqrt(acc / w.pmax(1.0))
}

/// Approval of local government among a constituency's residents (½ when
/// nobody lives there).
pub(crate) fn approval_in(pop: &PopulationState, hoods: &[u32]) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for &h in hoods {
        for c in &pop.hoods[h as usize].cohorts {
            s += c.gov_approval as f64 * c.count as f64;
            n += c.count as f64;
        }
    }
    if n > 0.0 { s / n } else { 0.5 }
}

/// Approval of local government across the nation, weighted by residents
/// (½ when nobody lives anywhere).
pub fn national_approval(pop: &PopulationState) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for h in &pop.hoods {
        for c in &h.cohorts {
            s += c.gov_approval as f64 * c.count as f64;
            n += c.count as f64;
        }
    }
    if n > 0.0 { s / n } else { 0.5 }
}

fn race_ctx<'a>(st: &'a PoliticsState, r: &'a Reads<'_>, race: &'a Race) -> RaceCtx<'a> {
    let params = &r.content.politics;
    let pop = r.population();
    let hs: Vec<usize> = race.hoods.iter().map(|h| *h as usize).collect();
    let mean = mean_attitudes(pop, &hs);
    let pol = polarisation(pop, &race.hoods, &mean);
    let v = &params.vote;
    let t = clamp(
        (pol - v.polarization_low) / (v.polarization_high - v.polarization_low).pmax(1e-6),
        0.0,
        1.0,
    );
    let beta = v.beta_low + (v.beta_high - v.beta_low) * t;
    let timing = constitution(r)
        .and_then(|c| calendar_for(c, race.seat))
        .map(|(c, _)| c.timing);
    let turnout_mult = match timing {
        Some(ElectionTiming::Concurrent) => params.turnout.concurrent,
        _ => params.turnout.standalone,
    };
    // Media weight: towns that dominate their region are judged on their record.
    // (M6: local races; a town is its jurisdiction's raw id.)
    let m = race.seat.at().raw() as usize;
    let world = r.world;
    let region_pop: u64 = world
        .municipalities
        .get(m)
        .and_then(|mu| world.regions.get(mu.region.index()))
        .map(|re| {
            re.municipalities
                .iter()
                .map(|x| pop.municipality_total(world, *x))
                .sum()
        })
        .unwrap_or(1);
    let own = pop.municipality_total(world, MunicipalityId(m as u32));
    let media = v.media_base + v.media_town_share * own as f64 / region_pop.max(1) as f64;
    // Benchmarked retrospective (DEC-071 §2): the year's change in local
    // unemployment against the nation's, and how far the town's rate now
    // sits above the nation's (a closure is not forgotten in a year).
    let econ = r.economy();
    let retro = econ
        .munis
        .get(m)
        .map(|e| {
            let du = match (
                e.history.last(),
                e.history.get(e.history.len().saturating_sub(13)),
            ) {
                (Some(a), Some(b)) => (a.unemployment - b.unemployment) as f64,
                _ => 0.0,
            };
            let h = &econ.national.history;
            let dn = match (h.last(), h.get(h.len().saturating_sub(13))) {
                (Some(a), Some(b)) => (a.unemployment - b.unemployment) as f64,
                _ => 0.0,
            };
            let level = match (e.history.last(), h.last()) {
                (Some(a), Some(b)) => (a.unemployment - b.unemployment) as f64,
                _ => 0.0,
            };
            clamp(
                -(du - dn + v.retro_level_weight * level) * v.retro_unemployment_scale,
                -1.0,
                1.0,
            )
        })
        .unwrap_or(0.0);
    let strength = party_strength(pop, &race.hoods, st.parties.len());
    let top = strength.iter().cloned().fold(0.0, f64::pmax).pmax(1e-6);
    let viability = race
        .candidates
        .iter()
        .map(|c| match c.party.and_then(|p| strength.get(p.index())) {
            Some(s) => (s / top).pmin(1.0),
            None => v.independent_viability,
        })
        .collect();
    // The constituency's own worries (DEC-092, N2): a ward weighs its
    // neighbourhoods' concerns; a town-wide race, the town's.
    let salience = match crate::concerns::salience_in(pop, r.content, world, &hs) {
        Some(s) => s.iter().map(|x| *x as f64).collect(),
        None => vec![1.0; mean.len()],
    };
    let holder = race.incumbent.and_then(|id| st.get(id));
    let gov_party = holder.and_then(|p| p.party);
    let office = race.seat.is_office();
    let change = if office && gov_party.is_some() {
        let held = super::party_terms(st, race.seat).saturating_sub(v.change_grace_terms);
        v.change_per_term * f64::from(held.min(v.change_cap_terms))
    } else {
        0.0
    };
    let holder_runs = race
        .candidates
        .iter()
        .any(|c| Some(c.politician) == race.incumbent);
    let stain = match holder {
        Some(h) if office && !holder_runs => h.scandal as f64,
        _ => 0.0,
    };
    let player = r.player.map(|p| p.politician);
    let player_runs = race.candidates.iter().any(|c| Some(c.politician) == player);
    let coattail_party = player
        .filter(|_| office && !player_runs)
        .and_then(|id| st.get(id))
        .and_then(|p| p.party);
    RaceCtx {
        gov_party,
        change,
        stain,
        coattail_party,
        race,
        st,
        params,
        pop,
        viability,
        salience,
        player: r.player.map(|p| p.politician),
        mean,
        beta,
        turnout_mult,
        media,
        retro,
        approval_benchmark: national_approval(pop),
    }
}

impl RaceCtx<'_> {
    /// Utility of each candidate for one cohort in race neighbourhood `i`. The
    /// issue term weighs each attitude by the constituency's salience (mean 1).
    fn utilities(&self, i: usize, c: &Cohort, terms: Terms, swing: &[f32]) -> Vec<f64> {
        let v = &self.params.vote;
        let h = self.race.hoods[i];
        self.race
            .candidates
            .iter()
            .enumerate()
            .map(|(k, cand)| {
                let Some(p) = self.st.get(cand.politician) else {
                    return 0.0;
                };
                let party = cand.party.and_then(|id| self.st.party(id));
                // Perceived position: the person, coloured by the party label.
                // (Computed in place: this is the hottest loop in an election.)
                let blend = if self.race.partisan { party } else { None };
                let na = self.mean.len();
                let mut prox = 0.0;
                let mut dir = 0.0;
                for a in 0..na {
                    let x = c.attitudes[a] as f64;
                    let q = match blend {
                        Some(pt) => {
                            v.perceived_own_weight as f32 * p.attitudes[a]
                                + v.perceived_party_weight as f32 * pt.platform[a]
                        }
                        None => p.attitudes[a],
                    } as f64;
                    // Each issue weighs as much as the constituency's concerns make it.
                    let w = self.salience[a];
                    prox -= w * (x - q) * (x - q);
                    dir += w * (x - self.mean[a] as f64) * (q - self.mean[a] as f64);
                }
                let issue = ((1.0 - self.beta) * prox / na as f64 * 4.0
                    + self.beta * dir / na as f64 * 4.0)
                    * v.issue_weight;
                let pid_share = cand
                    .party
                    .and_then(|id| c.party_id.get(id.index()))
                    .copied()
                    .unwrap_or(0.0) as f64;
                // Loyalty counts up to a point (`party_cap`).
                let partisan = if self.race.partisan {
                    pid_share.pmin(v.party_cap) * v.party_weight
                } else {
                    0.0
                };
                let quality = v.valence_weight
                    * (v.valence_oratory * (p.oratory as f64 - 0.5)
                        + v.valence_integrity * (p.integrity as f64 - 0.5)
                        - p.scandal as f64)
                    + if p.home == h { v.home_ward_bonus } else { 0.0 };
                // An incumbent's good record of their own helps with voters
                // who know them. It is part of the record on election night
                // (the player's "Your record in office"), beside the record
                // of those in charge (tuning pass, 2026-12-15: it was counted
                // as valence, so a strong record never showed there).
                let own_record = if Some(cand.politician) == self.race.incumbent {
                    v.record_bonus * (p.record as f64 - v.record_baseline).pmax(0.0)
                } else {
                    0.0
                };
                // A thin record is attacked in the campaign: every voter hears.
                let absentee = if Some(cand.politician) == self.race.incumbent {
                    v.record_penalty * (p.record as f64 - v.record_baseline).pmin(0.0)
                } else {
                    0.0
                };
                // Record: incumbents (and the governing party's nominee, at half weight).
                let incumbent = Some(cand.politician) == self.race.incumbent;
                let gov_party = self.gov_party;
                let governing = cand.party.is_some() && cand.party == gov_party;
                // The outgoing holder's scandal follows their party's nominee.
                let quality = if governing && !incumbent {
                    quality - v.valence_weight * v.governing_party_record * self.stain
                } else {
                    quality
                };
                let record_weight = if incumbent {
                    1.0
                } else if governing {
                    v.governing_party_record
                } else {
                    0.0
                };
                let exec = if self.race.seat.is_office() {
                    v.executive_multiplier
                } else {
                    1.0
                };
                let mut record = record_weight
                    * v.retrospective_weight
                    * exec
                    * self.media
                    * ((c.gov_approval as f64 - self.approval_benchmark)
                        + v.retro_economy_weight * self.retro);
                if record < 0.0 && self.race.partisan {
                    record *= 1.0 - v.partisan_discount * pid_share / 0.7;
                }
                record += own_record;
                if Some(cand.politician) == self.player {
                    record += c.player_approval as f64 * v.player_approval_weight;
                }
                // The player's coattails (audit fix 4): what voters think of
                // the player rubs off on their party's nominee for an office,
                // as far as they know the player.
                let coattail = if cand.party.is_some() && cand.party == self.coattail_party {
                    v.coattail_weight * c.player_awareness as f64 * c.player_approval as f64
                } else {
                    0.0
                };
                // Time for a change (audit fix 4): voters not attached to
                // the party long in an office tire of it.
                let change = if governing {
                    -self.change * (1.0 - pid_share).pmax(0.0)
                } else {
                    0.0
                };
                let aw = if terms.campaign {
                    cand.awareness[i] as f64
                } else {
                    cand.awareness_start[i] as f64
                };
                let aw = if Some(cand.politician) == self.player {
                    aw.pmax(if terms.campaign {
                        c.player_awareness as f64
                    } else {
                        0.0
                    })
                } else {
                    aw
                };
                let aw = known_share(aw, v.awareness_known, v.awareness_beyond);
                let persuasion = if terms.campaign {
                    cand.persuasion[i] as f64
                } else {
                    0.0
                };
                let known = (if terms.issues { issue } else { 0.0 })
                    + (if terms.valence { quality } else { 0.0 })
                    + (if terms.record { record } else { 0.0 })
                    + persuasion;
                let shock = if terms.shock {
                    self.race.shock[k] as f64 * terms.shock_visible
                        + cand
                            .party
                            .and_then(|id| swing.get(id.index()))
                            .copied()
                            .unwrap_or(0.0) as f64
                } else {
                    0.0
                };
                let wasted =
                    v.strategic_weight * mandate_core::math::powi(1.0 - self.viability[k], 2);
                aw * known
                    + if terms.party { partisan - wasted } else { 0.0 }
                    + if terms.record {
                        absentee + coattail
                    } else {
                        0.0
                    }
                    + if terms.change { change } else { 0.0 }
                    + shock
            })
            .collect()
    }

    fn turnout(&self, i: usize, c: &Cohort, terms: Terms) -> f64 {
        let t = &self.params.turnout;
        let mob: f64 = if terms.campaign {
            self.race
                .candidates
                .iter()
                .map(|cd| cd.mobilisation[i] as f64)
                .fold(0.0, f64::pmax)
        } else {
            0.0
        };
        // Duty (audit fix 7): trust in the town hall brings people out.
        let duty = (1.0 + t.trust_duty * (c.trust as f64 - t.trust_mid)).pmax(0.0);
        clamp(
            (1.0 - t.habit) * c.turnout as f64 * self.turnout_mult * duty
                + t.habit * c.last_turnout as f64
                + mob * t.mobilisation_max,
            0.02,
            0.95,
        )
    }

    /// Expected votes per candidate and total turnout votes; optional per-hood shares.
    fn tally(
        &self,
        terms: Terms,
        swing: &[f32],
        per_hood: bool,
    ) -> (Vec<f64>, f64, f64, Vec<Vec<f64>>) {
        let n = self.race.candidates.len();
        let mut votes = vec![0.0; n];
        let mut voters = 0.0;
        let mut adults = 0.0;
        let mut hood_votes = Vec::new();
        for (i, h) in self.race.hoods.iter().enumerate() {
            let mut hv = vec![0.0; n];
            for c in &self.pop.hoods[*h as usize].cohorts {
                if c.count == 0 {
                    continue;
                }
                let t = self.turnout(i, c, terms);
                let cast = c.count as f64 * t;
                adults += c.count as f64;
                voters += cast;
                let u = self.utilities(i, c, terms, swing);
                let max = u.iter().cloned().fold(f64::MIN, f64::pmax);
                let e: Vec<f64> = u.iter().map(|x| exp(x - max)).collect();
                let s: f64 = e.iter().sum::<f64>().pmax(1e-12);
                for k in 0..n {
                    let v = cast * e[k] / s;
                    votes[k] += v;
                    hv[k] += v;
                }
            }
            if per_hood {
                hood_votes.push(hv);
            }
        }
        (votes, voters, adults, hood_votes)
    }
}

/// How much of a candidate's case reaches a voter at awareness `aw`: in
/// full up to `awareness_known`, then `awareness_beyond` of each further
/// point (name recognition has diminishing returns once a candidate is known).
pub fn known_share(aw: f64, known: f64, beyond: f64) -> f64 {
    if aw <= known {
        aw
    } else {
        known + (aw - known) * beyond
    }
}

fn shares(v: &[f64]) -> Vec<f64> {
    let s: f64 = v.iter().sum::<f64>().pmax(1e-12);
    v.iter().map(|x| x / s).collect()
}

/// Expected vote shares now (the model truth without the hidden shock): used by
/// the NPC AI and lab tools, never shown to the player (DEC-029).
pub fn expected_shares(st: &PoliticsState, r: &Reads<'_>, race: &Race) -> Vec<f64> {
    let ctx = race_ctx(st, r, race);
    let terms = Terms {
        shock: false,
        shock_visible: 0.0,
        ..ALL
    };
    shares(&ctx.tally(terms, &st.elections.national_swing, false).0)
}

// --- Polls -----------------------------------------------------------------------

fn publish_polls(st: &mut PoliticsState, r: &Reads<'_>, out: &mut Outs<'_>, day: SimDate) {
    if r.calendar.phase == crate::state::GamePhase::BurnIn {
        return;
    }
    let params = &r.content.politics.polls;
    let focus = r.player.map(|p| p.focus()).unwrap_or_default();
    let rng = out.rng.get(Stream::Elections);
    let mut new_polls = Vec::new();
    for (ri, race) in st.elections.races.iter().enumerate() {
        // Pollsters cover races for offices everywhere and seats in the
        // player's focus.
        if !race.seat.is_office() && !focus.contains(&race.seat.at()) {
            continue;
        }
        let ctx = race_ctx(st, r, race);
        let total_days = race.opened.days_until(day).max(1) as f64;
        let left = r.date.days_until(day) as f64;
        let progress = 1.0 - left / total_days;
        let terms = Terms {
            shock_visible: 0.6 * progress,
            ..ALL
        };
        let (votes, _, _, _) = ctx.tally(terms, &st.elections.national_swing, false);
        let truth = shares(&votes);
        let undecided: f64 = {
            let mut acc = 0.0;
            let mut w = 0.0;
            for (i, h) in race.hoods.iter().enumerate() {
                let n = r.population().hoods[*h as usize].adults() as f64;
                let known = race
                    .candidates
                    .iter()
                    .map(|c| c.awareness[i] as f64)
                    .fold(0.0, f64::pmax);
                acc += n * (1.0 - known) * 0.4;
                w += n;
            }
            clamp(acc / w.pmax(1.0), 0.02, 0.4)
        };
        let shared = params.shared_sd * (1.0 + (params.early_multiplier - 1.0) * (1.0 - progress));
        let pollster = (rng.below(params.pollsters.len().max(1) as u64)) as u8;
        let house = st.elections.house_effects.get(pollster as usize);
        let n = params.sample_size as f64;
        let mut s: Vec<f64> = truth
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let party = race.candidates[k].party;
                let he = party
                    .and_then(|id| house.and_then(|h| h.get(id.index())))
                    .copied()
                    .unwrap_or(0.0) as f64;
                let sampling = mandate_core::math::sqrt(p * (1.0 - p) / n.pmax(1.0));
                (p + race.poll_bias_z[k] as f64 * shared + he + rng.normal(0.0, sampling))
                    .pmax(0.005)
            })
            .collect();
        let sum: f64 = s.iter().sum();
        for v in s.iter_mut() {
            *v /= sum;
        }
        new_polls.push(Poll {
            race: ri as u32,
            date: r.date,
            pollster,
            shares: s.iter().map(|v| *v as f32).collect(),
            undecided: undecided as f32,
            sample: params.sample_size,
        });
    }
    if !new_polls.is_empty() {
        out.events.record(
            r.date,
            EventKind::PollsPublished {
                count: new_polls.len() as u32,
            },
            Causes::from(Cause::Process(Process::Elections)).and_event(
                st.elections
                    .next_day
                    .and_then(|d| out.events.open_head(Thread::Election(d.0))),
                Link::Continues,
            ),
        );
    }
    st.elections.polls.extend(new_polls);
}

/// Average of the latest poll from each pollster for a race.
pub fn poll_average(st: &ElectionState, race: usize) -> Option<Vec<f32>> {
    let mut latest: Vec<&Poll> = Vec::new();
    for p in st.polls.iter().rev().filter(|p| p.race as usize == race) {
        if !latest.iter().any(|q| q.pollster == p.pollster) {
            latest.push(p);
        }
    }
    let first = latest.first()?;
    let mut avg = vec![0.0f32; first.shares.len()];
    for p in &latest {
        for (a, s) in avg.iter_mut().zip(&p.shares) {
            *a += s / latest.len() as f32;
        }
    }
    Some(avg)
}

/// How the polls have a candidate in a race.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollState {
    Ahead,
    Behind,
    /// Within the polls' own error (two standard errors of a lead in a
    /// sample of the pollsters' size): too close to call.
    Close,
}

impl PollState {
    pub fn key(self) -> &'static str {
        match self {
            PollState::Ahead => "ahead",
            PollState::Behind => "behind",
            PollState::Close => "close",
        }
    }
}

/// A candidate's lead over the best of the others in a race's poll average,
/// in whole points, and how that reads. `None` before a poll.
pub fn poll_lead(
    st: &ElectionState,
    content: &ContentBundle,
    race: usize,
    who: PoliticianId,
) -> Option<(i32, PollState)> {
    let avg = poll_average(st, race)?;
    let me = st
        .races
        .get(race)?
        .candidates
        .iter()
        .position(|c| c.politician == who)?;
    let best = avg
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != me)
        .map(|(_, s)| f64::from(*s))
        .reduce(|a, b| a.pmax(b))?;
    let lead = ((f64::from(*avg.get(me)?) - best) * 100.0).round() as i32;
    let n = f64::from(content.politics.polls.sample_size.max(1));
    let error = (2.0 * mandate_core::math::sqrt(0.5 / n) * 100.0).round() as i32;
    let state = match lead {
        l if l.abs() <= error => PollState::Close,
        l if l > 0 => PollState::Ahead,
        _ => PollState::Behind,
    };
    Some((lead, state))
}

// --- Election day ------------------------------------------------------------------

const FACTORS: [&str; 7] = [
    "issues", "party", "valence", "record", "campaign", "change", "shock",
];

fn hold(st: &mut PoliticsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    // Whom each race's broker backed: their standing rides on it (DEC-096 §4).
    let backers: Vec<_> = st
        .elections
        .races
        .iter()
        .map(|race| backed(st, r.world, r.population(), r.content, race))
        .collect();
    let mut standing = Vec::new();
    let races = std::mem::take(&mut st.elections.races);
    let swing = st.elections.national_swing.clone();
    let player = r.player.map(|p| p.politician);
    let mut results = Vec::new();
    let mut hood_turnout: Vec<(u32, f32)> = Vec::new();
    for (ri, race) in races.iter().enumerate() {
        let ctx = race_ctx(st, r, race);
        let (votes, voters, adults, hood_votes) = ctx.tally(ALL, &swing, true);
        let sh = shares(&votes);
        let mut order: Vec<usize> = (0..votes.len()).collect();
        order.stable_sort_by(|a, b| votes[*b].pcmp(&votes[*a]));
        let Some(&w) = order.first() else { continue };
        let runner = order.get(1).copied();
        if let Some(Some((b, ci))) = backers.get(ri) {
            let k = &r.content.characters.broker;
            standing.push((
                *b,
                if *ci == w {
                    k.standing_win
                } else {
                    -k.standing_loss
                },
            ));
        }
        // Factor decomposition of the winner's margin over the runner-up.
        // History (burn-in) results need no explanation screen: skip the cost.
        let explain = r.calendar.phase != crate::state::GamePhase::BurnIn;
        let decomposition = runner
            .filter(|_| explain)
            .map(|ru| {
                let margin = |v: &[f64]| {
                    let s = shares(v);
                    (s[w] - s[ru]) as f32
                };
                let full = margin(&votes);
                FACTORS
                    .iter()
                    // No party holds a seat's term against it: only an
                    // office's race has a "change" to explain.
                    .filter(|f| **f != "change" || ctx.change > 0.0)
                    .map(|f| {
                        let mut t = ALL;
                        match *f {
                            "issues" => t.issues = false,
                            "party" => t.party = false,
                            "valence" => t.valence = false,
                            "record" => t.record = false,
                            "campaign" => t.campaign = false,
                            "change" => t.change = false,
                            _ => t.shock = false,
                        }
                        let without = ctx.tally(t, &swing, false).0;
                        FactorShare {
                            factor: (*f).to_string(),
                            margin: full - margin(&without),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let final_poll = poll_average(&st.elections, ri);
        let hood_winner_share = race
            .hoods
            .iter()
            .zip(&hood_votes)
            .map(|(h, hv)| (*h, shares(hv)[w] as f32))
            .collect();
        for (i, h) in race.hoods.iter().enumerate() {
            if race.seat.is_office() {
                let t: f64 = ctx.pop.hoods[*h as usize]
                    .cohorts
                    .iter()
                    .map(|c| ctx.turnout(i, c, ALL) * c.count as f64)
                    .sum::<f64>()
                    / ctx.pop.hoods[*h as usize].adults().max(1) as f64;
                hood_turnout.push((*h, t as f32));
            }
        }
        results.push(RaceResult {
            seat: race.seat,
            date: r.date,
            candidates: race
                .candidates
                .iter()
                .enumerate()
                .map(|(k, c)| CandidateResult {
                    politician: c.politician,
                    party: c.party,
                    votes: votes[k].round() as u64,
                    share: sh[k] as f32,
                    final_poll: final_poll.as_ref().and_then(|p| p.get(k)).copied(),
                })
                .collect(),
            winner: race.candidates[w].politician,
            incumbent: race.incumbent,
            turnout: (voters / adults.pmax(1.0)) as f32,
            decomposition,
            hood_winner_share,
        });
    }
    // Posts change hands: seats first, then offices.
    let mut ran: Vec<PoliticianId> = Vec::new();
    for res in &results {
        for c in &res.candidates {
            ran.push(c.politician);
        }
    }
    let mut new_holders: Vec<PoliticianId> = Vec::new();
    for offices_pass in [false, true] {
        for res in results
            .iter()
            .filter(|x| x.seat.is_office() == offices_pass)
        {
            // An office's party keeps count of its terms (audit fix 4).
            let party_of = |st: &PoliticsState, id: Option<PoliticianId>| {
                id.and_then(|id| st.get(id)).and_then(|p| p.party)
            };
            let before = party_of(st, super::holder_of_post(st, r.world, res.seat));
            let after = party_of(st, Some(res.winner));
            let terms = super::party_terms(st, res.seat);
            super::seat_holder(st, r.world, res.seat, res.winner);
            if let Post::Office { office, at } = res.seat
                && let Some(o) = st
                    .offices
                    .iter_mut()
                    .find(|o| o.at == at && o.office == office)
            {
                o.party_terms = if before.is_some() && before == after {
                    terms.saturating_add(1)
                } else {
                    1
                };
            }
            set_role(st, res.winner, res.seat.into());
            new_holders.push(res.winner);
        }
    }
    // Anyone whose claimed post now belongs to someone else leaves office.
    let bodies = st.bodies.clone();
    let offices = st.offices.clone();
    for p in st.politicians.iter_mut() {
        let holds = match p.role {
            Role::Seat { body, at, .. } => bodies
                .iter()
                .find(|b| b.at == at && b.body == body)
                .is_some_and(|b| b.members.contains(&p.id)),
            Role::Office { office, at } => offices
                .iter()
                .find(|o| o.at == at && o.office == office)
                .is_some_and(|o| o.holder == Some(p.id)),
            Role::Private { .. } => true,
        };
        if !holds {
            p.leave_office(r.date, MunicipalityId(p.municipality()));
        }
    }
    // Re-elected incumbents add a term; newcomers start their first.
    for res in &results {
        if let Some(p) = st.get_mut(res.winner) {
            if res.incumbent == Some(res.winner) {
                p.terms_in_office = p.terms_in_office.saturating_add(1);
            } else {
                p.terms_in_office = 1;
            }
        }
    }
    // Events: the player's focus in detail, elsewhere offices changing hands.
    let focus = r.player.map(|p| p.focus()).unwrap_or_default();
    for res in &results {
        let m = res.seat.at().raw();
        let defeated = res
            .incumbent
            .is_some_and(|i| i != res.winner && res.candidates.iter().any(|c| c.politician == i));
        let mine = focus.contains(&res.seat.at());
        if mine || (res.seat.is_office() && defeated) {
            out.events.record(
                r.date,
                EventKind::RaceDecided {
                    municipality: m,
                    mayor: res.seat.is_office(),
                    post: Some(res.seat),
                    winner: res.winner.0,
                    incumbent_defeated: defeated,
                    player_won: player == Some(res.winner),
                    player_ran: player
                        .is_some_and(|p| res.candidates.iter().any(|c| c.politician == p)),
                },
                // The calendar's election, and the part of every race
                // nobody controls (exogenous by design). The log links
                // the campaign; what moved the votes is continuous, and
                // attributed offline (the factor decomposition, the twins).
                [
                    Cause::Process(Process::Elections),
                    Cause::Exogenous(Shock::Race),
                ],
            );
        }
    }
    out.events.record(
        r.date,
        EventKind::ElectionHeld {
            races: results.len() as u32,
        },
        Cause::Process(Process::Elections),
    );
    // Characters remember who beat them (DEC-031): a loser the winner (a
    // rival from then on), a winner the losers, briefly.
    for res in &results {
        let Some(wc) = st.get(res.winner).map(|p| p.character) else {
            continue;
        };
        let subject = Some(crate::characters::Subject::Seat { seat: res.seat });
        for c in res.candidates.iter().filter(|c| c.politician != res.winner) {
            let Some(lc) = st.get(c.politician).map(|p| p.character) else {
                continue;
            };
            use crate::characters::{Bond, MemoryKind, bond, remember};
            if player != Some(c.politician) {
                remember(
                    st,
                    r.content,
                    r.date,
                    lc,
                    wc,
                    MemoryKind::DefeatedMe,
                    subject,
                    None,
                );
                bond(st, r.content, lc, wc, Bond::Rival, true);
            }
            if player != Some(res.winner) {
                remember(
                    st,
                    r.content,
                    r.date,
                    wc,
                    lc,
                    MemoryKind::LostToMe,
                    subject,
                    None,
                );
            }
        }
    }
    // Keep the last few cycles only.
    for (b, delta) in standing {
        crate::characters::town::add_standing(st, b, delta);
    }
    st.elections.results.extend(results);
    let dates: Vec<SimDate> = {
        let mut d: Vec<SimDate> = st.elections.results.iter().map(|x| x.date).collect();
        d.dedup();
        d
    };
    if dates.len() > KEEP_ELECTIONS {
        let cutoff = dates[dates.len() - KEEP_ELECTIONS];
        st.elections.results.retain(|x| x.date >= cutoff);
    }
    st.elections.last_hood_turnout = hood_turnout;
    st.elections.last_election = Some(r.date);
    st.elections.polls.clear();
    st.elections.next_day = None;
    st.elections.campaign_open = None;
    let _ = new_holders;
}

pub(super) fn set_role(st: &mut PoliticsState, id: PoliticianId, role: Role) {
    if let Some(p) = st.get_mut(id) {
        p.role = role;
    }
}

/// Monthly: records fade (`career.record_fade`), and NPC officeholders'
/// records drift toward their own diligence. The player has no baseline:
/// their record is earned, and their laws in effect add what they deliver
/// (owner, 2026-12-16; `policy::delivery`).
pub fn monthly(st: &mut PoliticsState, r: &Reads<'_>, _out: &mut Outs<'_>) {
    let c = &r.content.career;
    let keep = (1.0 - c.record_fade) as f32;
    for p in st.politicians.iter_mut() {
        p.record *= keep;
        if p.in_office() && !p.is_player {
            let diligence = c.diligence_integrity as f32 * p.integrity
                + c.diligence_ambition as f32 * p.ambition;
            p.record = (p.record + c.npc_diligence_rate as f32 * diligence).pmin(1.0);
        }
    }
    if let Some(me) = r.player.map(|p| p.politician) {
        let books = crate::policy::delivery::Books {
            content: r.content,
            world: r.world,
            exposure: &r.environment().exposure,
            pop: r.population(),
            policy: r.policy(),
            finance: r.finance(),
            since: crate::policy::delivery::play_began(r.meta, r.content),
        };
        let gain: f64 = books.sponsor(me).iter().map(|d| d.gain).sum();
        if gain > 0.0 {
            super::add_record(st, me, gain as f32);
        }
    }
}

/// Yearly upkeep: time in office, scandal decay, and war chests.
pub fn yearly(st: &mut PoliticsState, r: &Reads<'_>, _out: &mut Outs<'_>) {
    let c = &r.content.career;
    for p in st.politicians.iter_mut() {
        if p.in_office() {
            p.years_in_office = p.years_in_office.saturating_add(1);
            p.funds += c.officeholder_funds + c.officeholder_funds_oratory * p.oratory as f64;
        }
        p.scandal *= c.scandal_keep_yearly as f32;
    }
}

/// The player's intention for the next election (DEC-098): stand for a post
/// (`None` on the player's side means "defend what I hold").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum Filing {
    Stand {
        post: Post,
    },
    /// Sit this election out.
    Retire,
}
mandate_core::internally_tagged!(Filing, "type");

/// The player's seat in their town's legislature (their district's), as a
/// filing: standing again for the body.
pub fn seat_filing(state: &crate::State, content: &ContentBundle) -> Option<Filing> {
    let pl = state.player.as_ref()?;
    let c = content.constitutions.get(&state.meta.constitution)?;
    let at = Jurisdiction::town(pl.home());
    let post = super::legislature_seat(c, at, pl.district())?;
    Some(Filing::Stand { post })
}

/// The executive office of the player's town, as a filing.
pub fn executive_filing(state: &crate::State, content: &ContentBundle) -> Option<Filing> {
    let pl = state.player.as_ref()?;
    let c = content.constitutions.get(&state.meta.constitution)?;
    let post = super::executive_post(c, Jurisdiction::town(pl.home()))?;
    Some(Filing::Stand { post })
}

/// Fill a post left empty mid-term (a removal from office, DEC-006): the
/// departing holder's party appoints a newcomer from the seat's district
/// (or the jurisdiction), like a recruit for an election. Keyed by the date
/// and the departing politician, so no sequential stream moves.
pub(crate) fn appoint_replacement(
    st: &mut PoliticsState,
    r: &Reads<'_>,
    leaving: PoliticianId,
) -> Option<PoliticianId> {
    let p = st.get(leaving)?.clone();
    let post = super::post_held(st, r.world, leaving)?;
    let hoods: Vec<u32> = post.hoods(r.world).into_iter().map(|h| h as u32).collect();
    let party = p.party.or(st.parties.first().map(|x| x.id))?;
    let (given, family) = names(r);
    let mut rng = mandate_core::rng::keyed(
        r.meta.seed,
        Stream::Elections,
        &[0xA990, r.date.0 as u64, leaving.0 as u64],
    );
    let id = recruit(
        st,
        &mut rng,
        &given,
        &family,
        r.world,
        r.population(),
        &hoods,
        party,
        r.date.calendar().year,
        r.content,
        r.meta.seed,
    );
    super::seat_holder(st, r.world, post, id);
    set_role(st, id, post.into());
    if let Some(x) = st.get_mut(id) {
        x.record = 0.3;
    }
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::known_share;

    #[test]
    fn being_known_matters_more_than_being_famous() {
        assert_eq!(known_share(0.3, 0.6, 0.25), 0.3);
        assert_eq!(known_share(0.6, 0.6, 0.25), 0.6);
        let top = known_share(1.0, 0.6, 0.25);
        assert!((top - 0.7).abs() < 1e-12, "{top}");
        // Off (known 1): awareness counts in full.
        assert_eq!(known_share(0.9, 1.0, 0.25), 0.9);
    }
}
