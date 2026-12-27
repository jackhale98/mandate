//! Casting roles from live actors and evaluating conditions on live state in
//! the player's town (DEC-032, DEC-077 §4). Read-only: the same functions
//! serve the director (inside the scheduler), NPC goals (in the politics
//! domain), the Commands phase, views, and the grounding audit.

use super::{Actor, AnswerRecord, CastEntry, Reason};
use crate::characters::{self, CharacterId};
use crate::player::PlayerState;
use crate::policy::{PolicyInstance, PolicyStatus};
use crate::politics::{PoliticianId, PoliticsState, Role};
use crate::scheduler::Reads;
use mandate_content::{
    BillSponsor, Cast, Condition, ContentBundle, PartyRel, Power, RoleDef, TrackKey,
};
use mandate_core::SimDate;
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;

/// Read-only access for casting and conditions. `pol` is passed separately
/// because the politics domain evaluates goals while it is being written.
pub struct View<'a> {
    pub r: &'a Reads<'a>,
    pub pol: &'a PoliticsState,
    /// People spotlighted lately: cast others first, for variety (order
    /// only; never who may be cast).
    pub recent: Vec<CharacterId>,
    /// The player's past answers, for `answered` conditions. The director
    /// sets them (the narrative domain is not readable while it writes it);
    /// elsewhere they are read from the state.
    pub answers: Option<Vec<AnswerRecord>>,
}

impl<'a> View<'a> {
    pub fn new(r: &'a Reads<'a>, pol: &'a PoliticsState) -> Self {
        View {
            r,
            pol,
            recent: Vec::new(),
            answers: None,
        }
    }

    /// The player's past answers, oldest first.
    pub fn answers(&self) -> &[AnswerRecord] {
        match &self.answers {
            Some(a) => a,
            None => &self.r.narrative().answers,
        }
    }

    pub fn content(&self) -> &'a ContentBundle {
        self.r.content
    }

    pub fn date(&self) -> SimDate {
        self.r.date
    }

    pub fn player(&self) -> Option<&'a PlayerState> {
        self.r.player
    }

    /// The player's town (municipality index; DEC-098: their home).
    pub fn town(&self) -> Option<u32> {
        self.player().map(|p| p.home().0)
    }

    /// The player's character.
    pub fn me(&self) -> Option<CharacterId> {
        let pl = self.player()?;
        self.pol.get(pl.politician).map(|p| p.character)
    }

    pub fn town_character(&self) -> Option<&'a characters::TownCharacter> {
        self.pol.characters.towns.get(self.town()? as usize)
    }

    /// When play began: the end of the history warm-up (DEC-022).
    pub fn play_began(&self) -> SimDate {
        self.r.meta.start_date.add_days(
            self.content().tuning.burn_in_years as u32 * mandate_core::time::DAYS_PER_YEAR,
        )
    }

    /// The municipality a character belongs to.
    pub fn town_of(&self, id: CharacterId) -> Option<u32> {
        characters::municipality_of(self.pol, self.r.world, id)
    }

    /// The player's next local election day (a running race's, else the calendar's).
    pub fn next_election(&self) -> Option<SimDate> {
        let pl = self.player()?;
        let me = pl.politician;
        if let Some(r) = self
            .pol
            .elections
            .races
            .iter()
            .find(|r| r.candidates.iter().any(|c| c.politician == me))
        {
            return Some(r.election_day);
        }
        if let Some(d) = self.pol.elections.next_day.filter(|d| *d >= self.date()) {
            return Some(d);
        }
        let c = self
            .content()
            .constitutions
            .get(&self.r.meta.constitution)?;
        crate::politics::elections::next_cycle(c, self.date()).map(|(d, _)| d)
    }

    /// The player is standing in a running race.
    pub fn campaigning(&self) -> bool {
        let Some(pl) = self.player() else {
            return false;
        };
        characters::is_candidate(self.pol, pl.politician)
    }

    fn policy(&self, id: u32) -> Option<&'a PolicyInstance> {
        self.r.policy().instances.get(id as usize)
    }

    /// What the player's party expects on a bill: +1 yes, −1 no, 0 free vote
    /// (the party line: its platform against the bill, DEC-027).
    pub fn party_line(&self, bill: u32) -> i8 {
        let Some(pl) = self.player() else { return 0 };
        crate::politics::party_line::player_stance(
            self.content(),
            self.pol,
            self.r.policy(),
            &self.r.meta.constitution,
            pl.politician,
            bill,
        )
        .map_or(0, |s| s.line)
    }

    /// How the player's ward leans on a bill: its public support there
    /// (positive = for).
    pub fn ward_lean(&self, bill: u32) -> f64 {
        let (Some(pl), Some(inst)) = (self.player(), self.policy(bill)) else {
            return 0.0;
        };
        let Some(t) = crate::policy::resolve(self.content(), self.r.policy(), inst) else {
            return 0.0;
        };
        let hoods = crate::policy::ward_hoods(self.r.world, pl.district());
        let need = crate::policy::need_of(self.r, self.r.population(), &t, Some(inst), inst.at());
        crate::policy::public_support(&t, &need, &hoods)
    }

    /// The player can still declare a vote on the bill.
    pub fn can_vote(&self, bill: u32) -> bool {
        let Some(pl) = self.player() else {
            return false;
        };
        let Some(p) = self.policy(bill) else {
            return false;
        };
        if p.status != PolicyStatus::UnderConsideration
            || p.jurisdiction != pl.home().0
            || p.sponsor == Some(pl.politician)
            || self
                .pol
                .declared_votes
                .contains_key(&(pl.politician.0, bill))
        {
            return false;
        }
        let Some(me) = self.pol.get(pl.politician) else {
            return false;
        };
        let powers = crate::actions::powers_for(self.content(), &self.r.meta.constitution, me.role);
        (powers.contains(&Power::ApproveOrdinance) || powers.contains(&Power::Veto))
            && self
                .content()
                .constitutions
                .get(&self.r.meta.constitution)
                .is_some_and(|c| crate::policy::has_say(c, self.pol, pl.politician, p))
    }

    pub(crate) fn track(&self, t: TrackKey) -> Option<f64> {
        let pl = self.player()?;
        Some(match t {
            TrackKey::Viability => pl.tracks.viability as f64,
            TrackKey::LegalJeopardy => pl.tracks.legal_jeopardy as f64,
            TrackKey::Threat => pl.tracks.threat as f64,
            TrackKey::Standing => pl.tracks.standing as f64,
            TrackKey::Health => pl.tracks.health as f64,
            TrackKey::Mandate => pl.mandate as f64,
            TrackKey::Record => self.pol.get(pl.politician).map(|p| p.record as f64)? * 100.0,
        })
    }

    /// Named people of the town with an occupation.
    fn named_in_town(&self, occupations: &[String]) -> Vec<CharacterId> {
        let Some(m) = self.town() else {
            return Vec::new();
        };
        self.pol
            .characters
            .people
            .iter()
            .filter(|c| {
                c.named
                    .as_deref()
                    .is_some_and(|n| occupations.contains(&n.occupation))
            })
            .filter(|c| self.town_of(c.id) == Some(m))
            .map(|c| c.id)
            .collect()
    }

    /// Everyone holding a post in the town: its bodies' members, then its
    /// office holders (not the player; DEC-098).
    pub fn officeholders(&self) -> Vec<PoliticianId> {
        let Some(m) = self.town() else {
            return Vec::new();
        };
        let at = crate::world::Jurisdiction::town(crate::world::MunicipalityId(m));
        crate::politics::officials_at(self.pol, at)
            .into_iter()
            .filter(|id| self.pol.get(*id).is_some_and(|p| !p.is_player))
            .collect()
    }
}

/// Keyed-RNG tag of the casting draw (DEC-041): one per kind of draw,
/// never reused.
const KEY_CAST: u64 = 0xCA57;

/// A story's casting key (small notes 7): the id it will take and its
/// template, so each story draws its own cast and replays it exactly.
pub fn story_key(kind: &str, id: u32, template: &str) -> u64 {
    mandate_core::hash::derive_u64(&format!("cast/{kind}/{template}"), &[u64::from(id)])
}

/// One role's key within a story's ([`story_key`]).
pub fn role_key(story: u64, role: &str) -> u64 {
    mandate_core::hash::derive_u64(role, &[story])
}

/// People cast lately (small notes 7): in a live arc run, ask or
/// decision, or in one that ended within `days` of `date`; sorted, each
/// once. Read from the records the domains keep (nothing new is saved):
/// the arcs' runs and their last ended ones, the asks kept, the
/// decisions.
pub fn recently_cast(
    arcs: Option<&crate::arcs::ArcsState>,
    asks: Option<&crate::asks::AskState>,
    narrative: Option<&super::NarrativeState>,
    date: SimDate,
    days: u32,
) -> Vec<CharacterId> {
    use crate::asks::AskStatus;
    let lately = |d: SimDate| d <= date && d.days_until(date) <= days;
    let mut out: Vec<CharacterId> = Vec::new();
    let add_arc = |cast: &[crate::arcs::ArcCastEntry], out: &mut Vec<CharacterId>| {
        out.extend(cast.iter().filter_map(|c| match c.actor {
            crate::arcs::ArcActor::Person { id } => Some(id),
            _ => None,
        }));
    };
    if let Some(a) = arcs {
        for r in &a.runs {
            add_arc(&r.cast, &mut out);
        }
        for p in a.past.iter().filter(|p| lately(p.ended)) {
            add_arc(&p.cast, &mut out);
        }
    }
    let people = |cast: &[CastEntry]| -> Vec<CharacterId> {
        cast.iter()
            .filter_map(|c| match c.actor {
                Actor::Person { id } => Some(id),
                _ => None,
            })
            .collect()
    };
    if let Some(a) = asks {
        for x in a.asks.iter().chain(&a.past) {
            let live = match &x.status {
                AskStatus::Offered | AskStatus::Accepted { .. } => true,
                AskStatus::Kept { on }
                | AskStatus::Broken { on }
                | AskStatus::Declined { on, .. }
                | AskStatus::Void { on, .. } => lately(*on),
            };
            if live {
                out.extend(people(&x.cast));
            }
        }
    }
    if let Some(n) = narrative {
        for d in &n.decisions {
            let ended = d.resolution.as_ref().map_or(d.deadline, |r| r.date);
            if d.status == super::DecisionStatus::Pending || lately(ended) {
                out.extend(people(&d.cast));
            }
        }
    }
    out.stable_sort();
    out.dedup();
    out
}

/// A candidate's weight in the casting draw: `order_falloff` per place
/// down the role's list, × `recent_weight` if cast lately.
pub fn cast_weight(p: &mandate_content::CastingParams, order: usize, recent: bool) -> f64 {
    let o = i32::try_from(order).unwrap_or(i32::MAX);
    mandate_core::math::powi(p.order_falloff, o) * if recent { p.recent_weight } else { 1.0 }
}

/// The casting draw (small notes 7): candidates as (hard preferences,
/// weight, id), returned best first: by their hard preferences, then by an
/// exponential race within each (one keyed draw `u` each, in id order;
/// `−ln u / weight` ascending), so a candidate comes first with odds
/// proportional to its weight. The same key and candidates give the same
/// order, natively and in WASM (`libm`).
pub fn draw_order<G: Ord + Copy>(seed: u64, key: u64, mut xs: Vec<(G, f64, u32)>) -> Vec<u32> {
    xs.stable_sort_by_key(|x| x.2);
    let mut rng = mandate_core::rng::keyed(seed, mandate_core::Stream::Director, &[KEY_CAST, key]);
    let mut keyed: Vec<(G, f64, u32)> = xs
        .into_iter()
        .map(|(g, w, id)| {
            let u = 1.0 - rng.next_f64();
            (g, -mandate_core::math::ln(u) / w.pmax(1e-12), id)
        })
        .collect();
    keyed.stable_sort_by(|a, b| a.0.cmp(&b.0).then(a.1.pcmp(&b.1)).then(a.2.cmp(&b.2)));
    keyed.into_iter().map(|x| x.2).collect()
}

fn occupation_rank(
    v: &View<'_>,
    id: CharacterId,
    list: &[String],
) -> (u8, u8, u8, i64, usize, u32) {
    let content = v.content();
    let crisis = v
        .town_character()
        .and_then(|t| t.crisis())
        .map(|c| c.kind.as_str());
    let n = v.pol.characters.get(id).and_then(|c| c.named.as_deref());
    let occ = n.and_then(|n| content.occupation(&n.occupation));
    let stake = occ.is_some_and(|o| crisis.is_some_and(|c| o.stake.crises.iter().any(|x| x == c)));
    let leader = occ.is_some_and(|o| o.leader);
    let influence = occ.map(|o| (o.influence * 1000.0) as i64).unwrap_or(0);
    let order = n
        .and_then(|n| list.iter().position(|o| *o == n.occupation))
        .unwrap_or(usize::MAX);
    // Sort ascending: stake first, then someone not seen lately, leaders,
    // influence, list order, id.
    let seen = v.recent.contains(&id);
    (
        !stake as u8,
        seen as u8,
        !leader as u8,
        -influence,
        order,
        id.0,
    )
}

/// Every actor that could fill a role, best first (deterministic).
pub fn candidates(
    v: &View<'_>,
    cast: &Cast,
    so_far: &[CastEntry],
    goal_holder: Option<CharacterId>,
) -> Vec<Actor> {
    candidates_drawn(v, cast, so_far, goal_holder, None)
}

/// Every actor that could fill a role, in the order a story with this
/// role key ([`role_key`]) tries them: a role cast from a list of
/// occupations is drawn ([`draw_order`]; a crisis stake first, then
/// weighted by list order and away from people cast lately, `v.recent`);
/// without a key, best first ([`candidates`]). The same set either way.
pub fn candidates_drawn(
    v: &View<'_>,
    cast: &Cast,
    so_far: &[CastEntry],
    goal_holder: Option<CharacterId>,
    key: Option<u64>,
) -> Vec<Actor> {
    let me = v.me();
    let Some(m) = v.town() else {
        return Vec::new();
    };
    let person = |id: CharacterId| Actor::Person { id };
    let not_me = |id: &CharacterId| Some(*id) != me;
    match cast {
        Cast::Broker => v
            .town_character()
            .and_then(|t| t.broker)
            .filter(not_me)
            .map(person)
            .into_iter()
            .collect(),
        Cast::Rival => {
            // The town's rival; in a campaign, whoever stands against the
            // player (the town's rival first if they do).
            let named = v.town_character().and_then(|t| t.rival).filter(not_me);
            let mut out: Vec<Actor> = Vec::new();
            if v.campaigning() {
                let me_pol = v.player().map(|p| p.politician);
                let opponents: Vec<CharacterId> = v
                    .pol
                    .elections
                    .races
                    .iter()
                    .filter(|r| r.candidates.iter().any(|c| Some(c.politician) == me_pol))
                    .flat_map(|r| r.candidates.iter())
                    .filter(|c| Some(c.politician) != me_pol)
                    .filter_map(|c| v.pol.get(c.politician).map(|p| p.character))
                    .collect();
                if let Some(r) = named.filter(|r| opponents.contains(r)) {
                    out.push(person(r));
                }
                out.extend(
                    opponents
                        .into_iter()
                        .filter(|o| Some(*o) != named)
                        .map(person),
                );
            } else if let Some(r) = named {
                out.push(person(r));
            }
            out
        }
        Cast::Office { office } => {
            // The named office of the town, else its executive (DEC-098).
            let at = crate::world::Jurisdiction::town(crate::world::MunicipalityId(m));
            let c = v.content().constitutions.get(&v.r.meta.constitution);
            let holder = match (office, c) {
                (Some(o), _) => crate::politics::holder_of(v.pol, o, at),
                (None, Some(c)) => crate::politics::executive_of(v.pol, c, at),
                (None, None) => None,
            };
            holder
                .and_then(|p| v.pol.get(p))
                .filter(|p| !p.is_player)
                .map(|p| person(p.character))
                .into_iter()
                .collect()
        }
        Cast::Occupation { occupations } => {
            let mut ids = v.named_in_town(occupations);
            let Some(k) = key else {
                ids.stable_sort_by_key(|id| occupation_rank(v, *id, occupations));
                return ids.into_iter().map(person).collect();
            };
            let p = &v.content().characters.casting;
            let xs: Vec<(u8, f64, u32)> = ids
                .iter()
                .map(|id| {
                    let (stake, seen, _, _, order, _) = occupation_rank(v, *id, occupations);
                    (stake, cast_weight(p, order, seen == 1), id.0)
                })
                .collect();
            draw_order(v.r.meta.seed, k, xs)
                .into_iter()
                .map(|i| person(CharacterId(i)))
                .collect()
        }
        Cast::Colleague { party } => {
            let my_party = v
                .player()
                .and_then(|pl| v.pol.get(pl.politician))
                .and_then(|p| p.party);
            v.officeholders()
                .into_iter()
                .filter_map(|id| v.pol.get(id))
                // Colleagues sit in a body (a seat, not an office).
                .filter(|p| matches!(p.role, Role::Seat { .. }))
                .filter(|p| match party {
                    PartyRel::Any => true,
                    PartyRel::Same => p.party.is_some() && p.party == my_party,
                    PartyRel::Other => p.party != my_party,
                })
                .map(|p| person(p.character))
                .collect()
        }
        Cast::Creditor => {
            let Some(me) = me else { return Vec::new() };
            let mut v2: Vec<(u32, SimDate, CharacterId)> = Vec::new();
            for f in v.pol.characters.favours.iter().filter(|f| f.debtor == me) {
                if v.town_of(f.creditor) != Some(m) {
                    continue;
                }
                match v2.iter_mut().find(|x| x.2 == f.creditor) {
                    Some(x) => {
                        x.0 += f.count as u32;
                        x.1 = x.1.min(f.since);
                    }
                    None => v2.push((f.count as u32, f.since, f.creditor)),
                }
            }
            v2.stable_sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
            v2.into_iter().map(|x| person(x.2)).collect()
        }
        Cast::Bill {
            sponsor,
            sponsored_by,
            called_by,
        } => {
            let player_pol = v.player().map(|p| p.politician);
            let by = sponsored_by
                .as_deref()
                .and_then(|r| super::person_of(so_far, r));
            let caller = called_by
                .as_deref()
                .and_then(|r| super::person_of(so_far, r));
            let mut bills: Vec<&PolicyInstance> =
                v.r.policy()
                    .in_municipality(m)
                    .filter(|p| p.status == PolicyStatus::UnderConsideration)
                    .filter(|p| match sponsor {
                        BillSponsor::Any => true,
                        BillSponsor::Player => p.sponsor.is_some() && p.sponsor == player_pol,
                        BillSponsor::Other => p.sponsor != player_pol,
                    })
                    .filter(|p| {
                        sponsored_by.is_none()
                            || by.is_some_and(|c| {
                                p.sponsor
                                    .and_then(|s| v.pol.get(s))
                                    .is_some_and(|s| s.character == c)
                            })
                    })
                    .filter(|p| {
                        called_by.is_none()
                            || caller.zip(me).is_some_and(|(c, me)| {
                                v.pol.characters.favours.iter().any(|f| {
                                    f.debtor == me && f.creditor == c && f.called == Some(p.id.0)
                                })
                            })
                    })
                    .collect();
            bills.stable_sort_by_key(|p| (p.next_stage_on, p.id.0));
            bills
                .into_iter()
                .map(|p| Actor::Policy { id: p.id.0 })
                .collect()
        }
        Cast::SponsorOf { role } => match super::actor_of(so_far, role) {
            Some(Actor::Policy { id }) => v
                .policy(id)
                .and_then(|p| p.sponsor)
                .and_then(|s| v.pol.get(s))
                .filter(|s| !s.is_player)
                .map(|s| person(s.character))
                .into_iter()
                .collect(),
            _ => Vec::new(),
        },
        Cast::WardNeighborhood => {
            let Some(pl) = v.player() else {
                return Vec::new();
            };
            let pop = v.r.population();
            let mut hoods: Vec<(i64, usize)> = crate::policy::ward_hoods(v.r.world, pl.district())
                .into_iter()
                .map(|h| {
                    let cs = &pop.hoods[h].cohorts;
                    let n: f64 = cs.iter().map(|c| c.count as f64).sum::<f64>().pmax(1.0);
                    let gov: f64 = cs
                        .iter()
                        .map(|c| c.gov_approval as f64 * c.count as f64)
                        .sum::<f64>()
                        / n;
                    ((gov * 1e6) as i64, h)
                })
                .collect();
            hoods.stable_sort();
            hoods
                .into_iter()
                .map(|(_, h)| Actor::Neighborhood { id: h as u32 })
                .collect()
        }
        Cast::Law {
            templates,
            building,
            sponsor,
        } => {
            let player_pol = v.player().map(|p| p.politician);
            let mut laws: Vec<&PolicyInstance> =
                v.r.policy()
                    .in_municipality(m)
                    .filter(|p| matches!(p.status, PolicyStatus::Enacted | PolicyStatus::InEffect))
                    .filter(|p| templates.is_empty() || templates.contains(&p.template))
                    .filter(|p| !building || p.progress < 1.0)
                    .filter(|p| match sponsor {
                        BillSponsor::Any => true,
                        BillSponsor::Player => p.sponsor.is_some() && p.sponsor == player_pol,
                        BillSponsor::Other => p.sponsor != player_pol,
                    })
                    .collect();
            // Being built first, then the newest.
            laws.stable_sort_by_key(|p| {
                (
                    (p.progress >= 1.0) as u8,
                    std::cmp::Reverse(p.enacted_on),
                    p.id.0,
                )
            });
            laws.into_iter()
                .map(|p| Actor::Policy { id: p.id.0 })
                .collect()
        }
        Cast::GoalHolder => goal_holder.filter(not_me).map(person).into_iter().collect(),
        Cast::Ally => {
            // Colleagues by their opinion of the player, warmest first.
            let mut xs: Vec<(f32, CharacterId)> = v
                .officeholders()
                .into_iter()
                .filter_map(|id| v.pol.get(id))
                .filter(|p| !p.is_player)
                .map(|p| {
                    let o = me
                        .map(|me| characters::opinion(v.pol, p.character, me))
                        .unwrap_or(0.0);
                    (o, p.character)
                })
                .collect();
            xs.stable_sort_by(|a, b| b.0.pcmp(&a.0).then(a.1.cmp(&b.1)));
            xs.into_iter().map(|(_, c)| person(c)).collect()
        }
    }
}

/// Cast every role (keeping `preset` entries by role id). People are not
/// cast twice in one decision. `None` if a role cannot be filled.
pub fn cast_roles(
    v: &View<'_>,
    roles: &[RoleDef],
    preset: &[CastEntry],
    goal_holder: Option<CharacterId>,
    key: Option<u64>,
) -> Option<Vec<CastEntry>> {
    let mut out: Vec<CastEntry> = Vec::new();
    for r in roles {
        if let Some(p) = preset.iter().find(|p| p.role == r.id) {
            out.push(p.clone());
            continue;
        }
        let k = key.map(|k| role_key(k, &r.id));
        let pick = candidates_drawn(v, &r.cast, &out, goal_holder, k)
            .into_iter()
            .find(|a| !out.iter().any(|c| c.actor == *a))?;
        out.push(CastEntry {
            role: r.id.clone(),
            actor: pick,
        });
    }
    // Storyline casts may carry roles the template does not name; keep them.
    for p in preset {
        if !out.iter().any(|c| c.role == p.role) {
            out.push(p.clone());
        }
    }
    Some(out)
}

/// Cast every role so that `ok` holds for the whole cast: a depth-first
/// search over each role's first candidates (at most `width` per role), in
/// the order the story's key draws them ([`candidates_drawn`]; best first
/// without one), so the result is deterministic. `None` if no cast
/// satisfies it.
pub fn cast_search(
    v: &View<'_>,
    roles: &[RoleDef],
    preset: &[CastEntry],
    goal_holder: Option<CharacterId>,
    width: usize,
    ok: &dyn Fn(&[CastEntry]) -> bool,
    key: Option<u64>,
) -> Option<Vec<CastEntry>> {
    struct Search<'s, 'v> {
        v: &'s View<'v>,
        roles: &'s [RoleDef],
        preset: &'s [CastEntry],
        goal_holder: Option<CharacterId>,
        width: usize,
        ok: &'s dyn Fn(&[CastEntry]) -> bool,
        key: Option<u64>,
    }
    fn go(s: &Search<'_, '_>, so_far: &mut Vec<CastEntry>, budget: &mut u32) -> bool {
        let Search {
            v,
            roles,
            preset,
            goal_holder,
            width,
            ok,
            key,
        } = *s;
        let Some(r) = roles.get(so_far.len()) else {
            let mut full = so_far.clone();
            for p in preset {
                if !full.iter().any(|c| c.role == p.role) {
                    full.push(p.clone());
                }
            }
            if ok(&full) {
                *so_far = full;
                return true;
            }
            return false;
        };
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        let options: Vec<Actor> = match preset.iter().find(|p| p.role == r.id) {
            Some(p) => vec![p.actor],
            None => {
                let k = key.map(|k| role_key(k, &r.id));
                candidates_drawn(v, &r.cast, so_far, goal_holder, k)
                    .into_iter()
                    .filter(|a| !so_far.iter().any(|c| c.actor == *a))
                    .take(width)
                    .collect()
            }
        };
        let depth = so_far.len();
        for a in options {
            so_far.push(CastEntry {
                role: r.id.clone(),
                actor: a,
            });
            if go(s, so_far, budget) {
                return true;
            }
            so_far.truncate(depth);
        }
        false
    }
    let s = Search {
        v,
        roles,
        preset,
        goal_holder,
        width,
        ok,
        key,
    };
    let mut so_far = Vec::new();
    let mut budget = 200;
    go(&s, &mut so_far, &mut budget).then_some(so_far)
}

/// Does an actor still fill its role (the grounding audit, and lapsing)?
pub fn still_cast(
    v: &View<'_>,
    role: &RoleDef,
    actor: Actor,
    cast: &[CastEntry],
    goal_holder: Option<CharacterId>,
) -> bool {
    // A rival stays a rival while they stand against the player, even when
    // the polls make someone else the strongest opponent this week.
    if matches!(role.cast, Cast::Rival)
        && let Actor::Person { id } = actor
        && opposes_in_race(v, id)
    {
        return true;
    }
    candidates(v, &role.cast, cast, goal_holder).contains(&actor)
}

/// The person is a candidate in the player's running race.
pub fn opposes_in_race(v: &View<'_>, id: CharacterId) -> bool {
    let Some(pl) = v.player() else {
        return false;
    };
    v.pol.elections.races.iter().any(|r| {
        r.candidates.iter().any(|c| c.politician == pl.politician)
            && r.candidates.iter().any(|c| {
                c.politician != pl.politician
                    && v.pol.get(c.politician).is_some_and(|p| p.character == id)
            })
    })
}

/// Does a condition hold for this cast? The one evaluator
/// (`crate::condition`), in the player's home town, inside the simulation.
pub fn holds(v: &View<'_>, c: &Condition, cast: &[CastEntry]) -> bool {
    let cx = crate::condition::Ctx::narrative(v, cast);
    crate::condition::holds(&cx, c, &mut crate::condition::Args::new())
}

/// The arguments a decision's triggers give its text (DEC-100 §3: a
/// situation built from the town's live details): each trigger that holds
/// for this cast adds what it reads (a plant's name and jobs, the hazard
/// that struck, an open proposal's places, a worry), in key order. Those
/// the view gives every decision anyway (`player`, `crisis_key`) are left
/// out. Read once, when the decision opens, and kept with it.
pub fn trigger_facts(
    v: &View<'_>,
    conds: &[Condition],
    cast: &[CastEntry],
) -> Vec<(String, String)> {
    let cx = crate::condition::Ctx::narrative(v, cast);
    let mut args = crate::condition::Args::new();
    for c in conds {
        let mut x = crate::condition::Args::new();
        if crate::condition::holds(&cx, c, &mut x) {
            args.extend(x);
        }
    }
    args.into_iter()
        .filter(|(k, _)| k != "player" && k != "crisis_key")
        .collect()
}

/// The answers an `answered` condition matches for this cast, newest first
/// (empty for any other condition): the template (and option), within the
/// window, and the `same_cast` roles cast as they were.
pub fn answered_matches<'v>(
    v: &'v View<'_>,
    c: &Condition,
    cast: &[CastEntry],
) -> Vec<&'v AnswerRecord> {
    let Condition::Answered { same_cast, .. } = c else {
        return Vec::new();
    };
    answered_records(v, c)
        .into_iter()
        .filter(|a| {
            same_cast.iter().all(|r| {
                let then = super::actor_of(&a.cast, r);
                then.is_some() && then == super::actor_of(cast, r)
            })
        })
        .collect()
}

/// The answers an `answered` condition matches whatever the cast, newest
/// first: the template (and option), within the window.
pub fn answered_records<'v>(v: &'v View<'_>, c: &Condition) -> Vec<&'v AnswerRecord> {
    let Condition::Answered {
        template,
        option,
        min_days,
        max_days,
        ..
    } = c
    else {
        return Vec::new();
    };
    let date = v.date();
    v.answers()
        .iter()
        .rev()
        .filter(|a| &a.template == template && option.as_ref().is_none_or(|o| *o == a.option))
        .filter(|a| {
            a.date <= date && {
                let age = a.date.days_until(date);
                age >= *min_days && max_days.is_none_or(|m| age <= m)
            }
        })
        .collect()
}

/// The keyed draw's salt for a `sponsored_law` condition: its own
/// parameters, so one law gives one answer per condition.
pub(crate) fn sponsored_law_salt(c: &Condition) -> u64 {
    let Condition::SponsoredLaw {
        status,
        min_age_days,
        max_age_days,
        chance,
        slot,
    } = c
    else {
        return 0;
    };
    mandate_core::hash::derive_u64(
        &format!(
            "sponsored_law/{status:?}/{min_age_days}/{max_age_days:?}/{chance}/{}",
            slot.as_deref().unwrap_or("")
        ),
        &[],
    )
}

/// Why the situation came up (for relevance and the "why" panel).
pub fn reasons(v: &View<'_>, conds: &[Condition], cast: &[CastEntry]) -> Vec<Reason> {
    let mut out = Vec::new();
    let town = v.town_character();
    for c in conds {
        match c {
            Condition::Crisis {
                kind: Some(kind), ..
            } => {
                if let Some(x) = town.and_then(|t| t.crises.iter().find(|x| &x.kind == kind)) {
                    out.push(Reason::Crisis {
                        kind: kind.clone(),
                        severity: x.severity,
                    });
                }
            }
            Condition::Crisis { kind: None, .. } => {
                if let Some(x) = town.and_then(|t| t.crisis()) {
                    out.push(Reason::Crisis {
                        kind: x.kind.clone(),
                        severity: x.severity,
                    });
                }
            }
            Condition::Concern {
                concern: Some(concern),
                ..
            } => out.push(Reason::Concern {
                concern: concern.clone(),
            }),
            Condition::ElectionWithin { .. } | Condition::Campaigning { is: true } => {
                if let Some(d) = v.next_election() {
                    out.push(Reason::Election {
                        days: v.date().days_until(d),
                    });
                }
            }
            Condition::Track { track, .. } => out.push(Reason::Pressure {
                track: format!("{track:?}").to_lowercase(),
            }),
            Condition::Goal { slot, goal } => {
                if let Some(p) = super::person_of(cast, slot) {
                    out.push(Reason::Goal {
                        person: p,
                        goal: goal.clone(),
                    });
                }
            }
            _ => {}
        }
    }
    if let Some(me) = v.me() {
        for e in cast {
            if let Actor::Person { id } = e.actor
                && v.pol
                    .characters
                    .get(id)
                    .is_some_and(|c| c.memories.iter().any(|m| m.actor == me))
                && !out
                    .iter()
                    .any(|r| matches!(r, Reason::Memory { person } if *person == id))
            {
                out.push(Reason::Memory { person: id });
            }
        }
    }
    if cast
        .iter()
        .any(|e| matches!(e.actor, Actor::Neighborhood { .. }))
    {
        out.push(Reason::Ward);
    }
    out
}

/// Every cast actor still exists (the grounding audit's first test).
pub fn actors_exist(v: &View<'_>, cast: &[CastEntry]) -> bool {
    cast.iter().all(|e| match e.actor {
        Actor::Person { id } => v.pol.characters.get(id).is_some(),
        Actor::Neighborhood { id } => (id as usize) < v.r.world.neighborhoods.len(),
        Actor::Policy { id } => v.r.policy().instances.get(id as usize).is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn firsts(xs: &[(u8, f64, u32)], keys: u64) -> std::collections::BTreeMap<u32, u32> {
        let mut out = std::collections::BTreeMap::new();
        for k in 0..keys {
            let first = draw_order(7, k, xs.to_vec())[0];
            *out.entry(first).or_insert(0) += 1;
        }
        out
    }

    /// The draw replays: the same seed, key and candidates (in any order)
    /// give the same order, every candidate once.
    #[test]
    fn the_draw_replays_whatever_the_candidates_order() {
        let xs = vec![(0u8, 1.0, 5), (0, 0.5, 2), (1, 1.0, 9), (0, 0.25, 4)];
        let mut ys = xs.clone();
        ys.reverse();
        for k in 0..50 {
            let a = draw_order(11, k, xs.clone());
            assert_eq!(a, draw_order(11, k, ys.clone()));
            let mut s = a.clone();
            s.sort_unstable();
            assert_eq!(s, vec![2, 4, 5, 9]);
        }
    }

    /// A hard preference is kept: a candidate of a later group never comes
    /// before one of an earlier group, whatever the weights.
    #[test]
    fn hard_preferences_come_first() {
        let xs = vec![(1u8, 1.0, 1), (0, 0.01, 2), (1, 1.0, 3)];
        for k in 0..200 {
            assert_eq!(draw_order(3, k, xs.clone())[0], 2);
        }
    }

    /// Within a group a candidate comes first with odds in proportion to
    /// its weight (1 : 0.5 : 0.25 gives 4/7, 2/7, 1/7), so the order varies
    /// from story to story.
    #[test]
    fn odds_follow_the_weights() {
        let xs = vec![(0u8, 1.0, 10), (0, 0.5, 11), (0, 0.25, 12)];
        let n = 7000;
        let f = firsts(&xs, n);
        for (id, want) in [(10u32, 4.0 / 7.0), (11, 2.0 / 7.0), (12, 1.0 / 7.0)] {
            let got = f64::from(f.get(&id).copied().unwrap_or(0)) / n as f64;
            assert!((got - want).abs() < 0.03, "{id}: {got} vs {want}");
        }
    }

    /// The weights lean toward list order and away from people cast lately,
    /// never to nothing; keys differ by story and by role.
    #[test]
    fn weights_lean_by_order_and_recency() {
        let p = mandate_content::CastingParams::default();
        assert_eq!(cast_weight(&p, 0, false), 1.0);
        assert!(cast_weight(&p, 1, false) < cast_weight(&p, 0, false));
        assert!(cast_weight(&p, 0, true) < cast_weight(&p, 0, false));
        assert!(cast_weight(&p, 30, true) > 0.0);
        assert_ne!(story_key("arc", 1, "arc.x"), story_key("arc", 2, "arc.x"));
        assert_ne!(story_key("arc", 1, "arc.x"), story_key("ask", 1, "arc.x"));
        let s = story_key("arc", 1, "arc.x");
        assert_ne!(role_key(s, "neighbour"), role_key(s, "organiser"));
    }
}
