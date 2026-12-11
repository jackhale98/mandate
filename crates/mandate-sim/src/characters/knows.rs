//! What a speaker knows, and what they will tell the player (DEC-093;
//! M6_ENGINE_CONTRACTS §3.4).
//!
//! **NPCs keep no ledgers** (DEC-091 §1.10). What someone knows is derived
//! from the content rules (`talk_params.speaker_knows`: who knows what, to
//! what level) and the live state, so nothing is stored and nothing is
//! added to saves.
//!
//! **Discretion** caps what they tell: their opinion of the player sets a
//! band (`talk_params.discretion`), the friendliest tell the most only with
//! enough trust, traits shift the cap by whole levels (schemers and the
//! cautious one more guarded; the vain one more open when flattered), and a
//! favour they owe the player, called in, opens them up by one. They tell
//! `min(what they know, the cap)`.
//!
//! **Officeholders and workers** (M6 note 19): someone holding a post knows
//! every neighbourhood of its jurisdiction by report (the `officeholder`
//! rules: the letters and the casework tell them the complaint plainly, not
//! the street-by-street detail a resident has), and someone who works in a
//! neighbourhood hears what is said there (`works_there`). The levels are
//! content; who counts is read from the constitution's posts, never by name.

use super::CharacterId;
use crate::player::knowledge::{self, ClaimValue, GossipFact, Level, Subject};
use crate::state::State;
use crate::world::MunicipalityId;
use mandate_content::ContentBundle;
use mandate_content::conversation::{KnownSubject, KnowsWho};
use mandate_core::math::PortableFloat;

/// A speaker's role for topics and fallback lines: their occupation id, or
/// their post's role word from the constitution (a body's `member_key`, an
/// office's id; DEC-098). `None`: a politician out of office.
pub fn role_key(state: &State, content: &ContentBundle, id: CharacterId) -> Option<String> {
    let c = state.politics.characters.get(id)?;
    if let Some(p) = c.politician.and_then(|p| state.politics.get(p)) {
        let constitution = content.constitutions.get(&state.meta.constitution)?;
        return crate::politics::role_word(constitution, p).map(str::to_string);
    }
    c.named.as_deref().map(|n| n.occupation.clone())
}

/// What a name tag, list row or card says someone is (the one label rule).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoleLabel {
    /// Holds a post: the constitution's role word (`councillor`, ...).
    Post(String),
    /// Stands in a running race.
    Candidate,
    /// Out of office: their trade, as an occupation's name key.
    Trade(String),
    /// Out of office with no trade: only ever the player's own standing.
    OutOfOffice,
}

/// A stable mix of a character id and another number (a place's id), for
/// the derived trade and workplace: no stream is drawn, so nothing is saved
/// and no outcome moves.
fn mix(id: CharacterId, x: u32) -> u64 {
    let h = (u64::from(id.0) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(x);
    let h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 29)
}

/// The place kinds an occupation works at (not a neighbourhood's streets).
fn work_kinds(o: &mandate_content::OccupationDef) -> impl Iterator<Item = &str> {
    o.places
        .iter()
        .map(String::as_str)
        .filter(|k| *k != "streets")
}

/// The places of a town that stood as play began (the layout plans those;
/// a place opened later never changes a trade drawn before it).
fn standing_places(
    state: &State,
    town: MunicipalityId,
) -> impl Iterator<Item = &crate::world::Place> {
    state
        .world
        .places
        .iter()
        .filter(move |p| p.municipality == town && p.opened.is_none())
}

/// A politician out of office has no occupation in state (and saves do not
/// change), so their trade is derived: stable for a character, drawn from the
/// working occupations (no leader, nobody who heads their place, nobody
/// without work) that have a workplace in their town (INDUSTRIES I9),
/// those that share their pet issue first. With none in town, from the
/// non-leader occupations that share their pet issue, as before.
pub fn trade_of<'a>(
    state: &State,
    content: &'a ContentBundle,
    id: CharacterId,
) -> Option<&'a mandate_content::OccupationDef> {
    let c = state.politics.characters.get(id)?;
    if let Some(n) = c.named.as_deref() {
        return content.occupation(&n.occupation);
    }
    let mut kinds: Vec<&str> = Vec::new();
    if let Some(t) = super::municipality_of(&state.politics, &state.world, id) {
        for p in standing_places(state, MunicipalityId(t)) {
            if !kinds.contains(&p.kind.key()) {
                kinds.push(p.kind.key());
            }
        }
    }
    let works_in_town =
        |o: &mandate_content::OccupationDef| work_kinds(o).any(|k| kinds.contains(&k));
    let pet =
        |o: &&mandate_content::OccupationDef| o.expertise.as_deref() == Some(c.expertise.as_str());
    let working: Vec<&_> = content
        .occupations
        .iter()
        .filter(|o| !o.leader && !o.presides && o.chance > 0.0 && works_in_town(o))
        .collect();
    let mut pool: Vec<&_> = working.iter().copied().filter(pet).collect();
    if pool.is_empty() {
        pool = working;
    }
    if pool.is_empty() {
        pool = content
            .occupations
            .iter()
            .filter(|o| !o.leader)
            .filter(pet)
            .collect();
    }
    if pool.is_empty() {
        pool = content.occupations.iter().filter(|o| !o.leader).collect();
    }
    if pool.is_empty() {
        return None;
    }
    let h = (u64::from(id.0) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    pool.get(((h >> 33) as usize) % pool.len()).copied()
}

/// Where a politician out of office plies their trade (INDUSTRIES I9): one
/// of their town's places that hosts it, stable for the character (the
/// places that stood as play began first; a place's later closing keeps
/// it, so a sheet can say they were laid off). `None` for anyone else, or
/// a trade with no such place in town.
pub fn trade_place<'a>(
    state: &'a State,
    content: &ContentBundle,
    id: CharacterId,
) -> Option<&'a crate::world::Place> {
    let c = state.politics.characters.get(id)?;
    if c.named.is_some() {
        return None;
    }
    let p = c.politician.and_then(|p| state.politics.get(p))?;
    if p.in_office() || p.is_player {
        return None;
    }
    let town = MunicipalityId(super::municipality_of(&state.politics, &state.world, id)?);
    let trade = trade_of(state, content, id)?;
    let hosts = |pl: &&crate::world::Place| work_kinds(trade).any(|k| pl.kind.key() == k);
    let pick = |it: Vec<&'a crate::world::Place>| it.into_iter().max_by_key(|pl| mix(id, pl.id.0));
    pick(standing_places(state, town).filter(hosts).collect()).or_else(|| {
        pick(
            state
                .world
                .places
                .iter()
                .filter(|pl| pl.municipality == town)
                .filter(hosts)
                .collect(),
        )
    })
}

/// The post someone held before, if they are out of office now (M6 note
/// 16): the last post and their years in elected office in all.
pub fn former_post(
    pol: &crate::politics::PoliticsState,
    id: CharacterId,
) -> Option<(crate::politics::LastPost, u32)> {
    let p = pol
        .characters
        .get(id)?
        .politician
        .and_then(|p| pol.get(p))?;
    if p.in_office() {
        return None;
    }
    Some((p.last_post?, u32::from(p.years_in_office)))
}

/// The single rule for labelling a person: their post, else a running
/// race, else their trade. "Out of office" is left for the player's own
/// standing, never a passer-by's (owner note, 2026-11-21).
pub fn role_label(state: &State, content: &ContentBundle, id: CharacterId) -> RoleLabel {
    let Some(c) = state.politics.characters.get(id) else {
        return RoleLabel::OutOfOffice;
    };
    if let Some(p) = c.politician.and_then(|p| state.politics.get(p)) {
        let word = content
            .constitutions
            .get(&state.meta.constitution)
            .and_then(|k| crate::politics::role_word(k, p));
        if let Some(w) = word {
            return RoleLabel::Post(w.to_string());
        }
        if super::is_candidate(&state.politics, p.id) {
            return RoleLabel::Candidate;
        }
        if p.is_player {
            return RoleLabel::OutOfOffice;
        }
    }
    match trade_of(state, content, id) {
        Some(o) => RoleLabel::Trade(o.name_key.clone()),
        None => RoleLabel::OutOfOffice,
    }
}

/// Where someone works, in town `town`: their own place (a named
/// character's), else where their post sits (DEC-098). `None` for someone
/// with neither.
pub fn workplace(
    state: &State,
    c: CharacterId,
    town: MunicipalityId,
) -> Option<&crate::world::Place> {
    let ch = state.politics.characters.get(c)?;
    if let Some(p) = ch
        .named
        .as_deref()
        .and_then(|n| n.place)
        .and_then(|p| state.world.places.get(p.index()))
    {
        return Some(p);
    }
    let kind = ch
        .politician
        .and_then(|p| state.politics.get(p))
        .and_then(|p| p.role.post())
        .and_then(|post| crate::politics::workplace_of(&state.politics, post))?;
    state
        .world
        .places
        .iter()
        .find(|p| p.municipality == town && p.kind == kind)
}

/// The jurisdiction of the post someone holds (`None`: no post).
fn post_at(state: &State, c: CharacterId) -> Option<crate::world::Jurisdiction> {
    state
        .politics
        .characters
        .get(c)?
        .politician
        .and_then(|p| state.politics.get(p))
        .and_then(|p| p.role.post())
        .map(|post| post.at())
}

/// Whether someone holds a post whose jurisdiction (and so its districts)
/// covers this neighbourhood (DEC-098).
pub fn holds_post_over(state: &State, c: CharacterId, hood: crate::world::NeighborhoodId) -> bool {
    post_at(state, c).is_some_and(|at| at.contains_hood(&state.world, hood))
}

/// Whether someone holds a post whose jurisdiction covers this town.
fn holds_post_over_town(state: &State, c: CharacterId, town: MunicipalityId) -> bool {
    use crate::world::Jurisdiction as J;
    match post_at(state, c) {
        Some(J::Municipality { id }) => id == town,
        Some(J::Region { id }) => state
            .world
            .municipalities
            .get(town.index())
            .is_some_and(|m| m.region == id),
        Some(J::Nation) => true,
        None => false,
    }
}

/// Whether someone works in this neighbourhood (their workplace is there).
pub fn works_in(state: &State, c: CharacterId, hood: crate::world::NeighborhoodId) -> bool {
    let Some(town) = state
        .world
        .neighborhoods
        .get(hood.index())
        .map(|h| h.municipality)
    else {
        return false;
    };
    workplace(state, c, town).is_some_and(|p| p.neighborhood == hood)
}

/// The town a subject is about (`None`: no town's local knowledge covers it).
fn subject_town(state: &State, s: &Subject) -> Option<MunicipalityId> {
    match s {
        Subject::TownConcerns { town }
        | Subject::Broker { town }
        | Subject::RivalPlans { town }
        | Subject::PolicySupport { town, .. }
        | Subject::Situational { town, .. }
        | Subject::Layer { town, .. }
        | Subject::Sector { town, .. } => Some(*town),
        Subject::BillImpact { at, .. } => match at {
            crate::world::Jurisdiction::Municipality { id } => Some(*id),
            _ => None,
        },
        Subject::Site { place } | Subject::Service { place } => state
            .world
            .places
            .get(place.index())
            .map(|p| p.municipality),
        Subject::HoodConcerns { hood } => state
            .world
            .neighborhoods
            .get(hood.index())
            .map(|h| h.municipality),
        Subject::Person { person } => {
            super::municipality_of(&state.politics, &state.world, *person).map(MunicipalityId)
        }
        Subject::Place { place } => state
            .world
            .places
            .get(place.index())
            .map(|p| p.municipality),
        Subject::Proposal { .. } | Subject::Secret { .. } => None,
    }
}

/// Whether a `who` rule describes the speaker (in town `town`, on subject `s`).
fn is_who(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    who: KnowsWho,
    town: MunicipalityId,
    s: &Subject,
) -> bool {
    let Some(c) = state.politics.characters.get(speaker) else {
        return false;
    };
    let named = c.named.as_deref();
    let occupation = named.and_then(|n| content.occupation(&n.occupation));
    let tc = state.politics.characters.towns.get(town.index());
    match who {
        KnowsWho::AnyoneLocal => true,
        KnowsWho::Leader => occupation.is_some_and(|o| o.leader),
        KnowsWho::StakeOverlap => {
            let Some(o) = occupation else {
                return false;
            };
            let driver = tc
                .and_then(|t| t.industry.as_deref())
                .and_then(|s| content.sector(s))
                .map(|s| s.driver);
            let crisis = tc.and_then(|t| t.crisis()).map(|x| x.kind.as_str());
            driver.is_some_and(|d| o.stake.drivers.contains(&d))
                || crisis.is_some_and(|k| o.stake.crises.iter().any(|x| x == k))
        }
        // Any holder of the town's power (DEC-117: both camps, the family).
        KnowsWho::Broker => tc.is_some_and(|t| super::town::is_holder(t, speaker)),
        KnowsWho::Politician => c.politician.is_some(),
        // Sponsors arrive with policy families (F-series): nobody yet.
        KnowsWho::Sponsor => false,
        KnowsWho::Workplace => named.is_some_and(|n| n.place.is_some()),
        KnowsWho::Officeholder => match s {
            Subject::HoodConcerns { hood } => holds_post_over(state, speaker, *hood),
            _ => holds_post_over_town(state, speaker, town),
        },
        KnowsWho::WorksThere => match s {
            Subject::HoodConcerns { hood } => works_in(state, speaker, *hood),
            _ => false,
        },
        KnowsWho::FormerOfficeholder => former_post(&state.politics, speaker).is_some(),
    }
}

/// Whether a rule's subject covers a ledger subject, for this speaker.
fn covers(state: &State, speaker: CharacterId, what: KnownSubject, s: &Subject) -> bool {
    let ch = &state.politics.characters;
    match (what, s) {
        (KnownSubject::TownConcerns, Subject::TownConcerns { .. })
        | (KnownSubject::Broker, Subject::Broker { .. })
        | (KnownSubject::RivalPlans, Subject::RivalPlans { .. })
        | (KnownSubject::PolicySupport, Subject::PolicySupport { .. }) => true,
        (KnownSubject::HomeConcerns, Subject::HoodConcerns { hood }) => {
            super::profile(&state.politics, &state.world, speaker).is_some_and(|p| p.home == hood.0)
        }
        (KnownSubject::HoodConcerns, Subject::HoodConcerns { .. }) => true,
        // Those in office, and those who held a post (M6 note 16): a town
        // knows who used to speak for it.
        (KnownSubject::Council, Subject::Person { person }) => ch
            .get(*person)
            .and_then(|c| c.politician)
            .and_then(|p| state.politics.get(p))
            .is_some_and(|p| p.in_office() || p.last_post.is_some()),
        (KnownSubject::WorkplacePeople, Subject::Person { person }) => {
            let place = |id: CharacterId| ch.get(id).and_then(|c| c.named.as_deref()?.place);
            *person != speaker && place(speaker).is_some() && place(speaker) == place(*person)
        }
        (KnownSubject::Themselves, Subject::Person { person }) => *person == speaker,
        // Proposals arrive with policy families (F-series).
        (KnownSubject::SponsoredProposals | KnownSubject::WorkplaceProposals, _) => false,
        _ => false,
    }
}

/// What a speaker knows of a subject (derived from `talk_params.speaker_knows`;
/// never stored). Local knowledge only: a subject of another town is unknown,
/// except to someone holding a post over it (the `officeholder` rules).
pub fn speaker_knows(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    s: &Subject,
) -> Level {
    knows_by(state, content, speaker, s, false)
}

/// A `who` rule that cannot be seen from outside: who the power broker is
/// is itself something to find out. Every other rule reads public facts (an
/// occupation, a post, a workplace, a home).
fn hidden(who: KnowsWho) -> bool {
    matches!(who, KnowsWho::Broker)
}

/// What public facts say a person would know of a subject (M6 note 26): the
/// same rules as [`speaker_knows`], without those nobody could see from
/// outside ([`hidden`]) and before any discretion. This orders the talk
/// panel, so the panel never shows what someone secretly knows, or what
/// they are willing to say.
pub fn expected_knows(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    s: &Subject,
) -> Level {
    knows_by(state, content, speaker, s, true)
}

fn knows_by(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    s: &Subject,
    public_only: bool,
) -> Level {
    let Some(town) = subject_town(state, s) else {
        return Level::Unknown;
    };
    let local = super::municipality_of(&state.politics, &state.world, speaker) == Some(town.0);
    content
        .talk
        .speaker_knows
        .iter()
        .filter(|r| !(public_only && hidden(r.who)))
        .filter(|r| local || r.who == KnowsWho::Officeholder)
        .filter(|r| covers(state, speaker, r.subject, s))
        .filter(|r| is_who(state, content, speaker, r.who, town, s))
        .map(|r| r.level)
        .max()
        .unwrap_or_default()
}

/// What shifts a speaker's discretion beyond the relationship.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Openness {
    /// The player made small talk with them earlier this week.
    pub flattered: bool,
    /// A favour they owe the player is being called in.
    pub favour_called: bool,
}

fn shift(l: Level, by: i32) -> Level {
    let i = Level::ALL.iter().position(|x| *x == l).unwrap_or(0) as i32;
    Level::ALL[(i + by).clamp(0, Level::ALL.len() as i32 - 1) as usize]
}

/// The most a speaker tells the player (§3.4): the opinion band's level
/// (the friendliest's `top` only with trust; else one less), shifted by
/// traits, flattery and a called-in favour.
pub fn discretion_cap(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    player: CharacterId,
    open: Openness,
) -> Level {
    let t = &content.talk;
    let d = &t.discretion;
    let op = super::opinion(&state.politics, speaker, player) as f64;
    let trust = super::trust(&state.politics, content, speaker, player) as f64;
    let base = match d.bands.iter().find(|b| op < b.below) {
        Some(b) => b.tells,
        None if trust >= d.trust_for_detailed => d.top,
        None => shift(d.top, -1),
    };
    let traits = state
        .politics
        .characters
        .get(speaker)
        .map(|c| c.traits.as_slice())
        .unwrap_or(&[]);
    let mut by: i32 = traits
        .iter()
        .filter_map(|x| t.trait_discretion.get(x))
        .map(|v| *v as i32)
        .sum();
    if open.flattered {
        by += traits
            .iter()
            .filter_map(|x| t.flattered_discretion.get(x))
            .map(|v| *v as i32)
            .sum::<i32>();
    }
    if open.favour_called {
        by += t.favour_discretion as i32;
    }
    shift(base, by)
}

/// What a speaker would tell the player of a subject: what they know,
/// capped by their discretion.
pub fn tells(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    s: &Subject,
    cap: Level,
) -> Level {
    speaker_knows(state, content, speaker, s).min(cap)
}

// --- What a speaker believes (FALLIBLE_ANSWERS §3) ---------------------------------

/// Keyed-RNG tag of a speaker's accuracy draw (DEC-041): never reused.
pub const KEY_BELIEF: u64 = 0xBE11_EF01;

/// Who holds what a subject is about: the town's holders (who runs
/// things), the rival (their plans), the person (gossip).
fn power_of(state: &State, s: &Subject) -> Vec<CharacterId> {
    let pol = &state.politics;
    match s {
        Subject::Broker { town } => pol
            .characters
            .towns
            .get(town.index())
            .map(super::town::holders)
            .unwrap_or_default(),
        Subject::RivalPlans { town } => pol
            .characters
            .towns
            .get(town.index())
            .and_then(|t| t.rival)
            .into_iter()
            .collect(),
        Subject::Person { person } => vec![*person],
        _ => Vec::new(),
    }
}

/// How close a speaker stands to power on a subject (0..1; §3): what
/// public facts say they know of it, a post or an organisation they lead,
/// working at a holder's place, and any relationship with a holder
/// (`talk_params.fallible`).
pub fn closeness(state: &State, content: &ContentBundle, speaker: CharacterId, s: &Subject) -> f64 {
    let k = &content.talk.fallible;
    let pol = &state.politics;
    let level = Level::ALL
        .iter()
        .position(|l| *l == expected_knows(state, content, speaker, s))
        .unwrap_or(0) as f64
        / (Level::ALL.len() - 1).max(1) as f64;
    let c = pol.characters.get(speaker);
    let post = c
        .and_then(|c| c.politician)
        .and_then(|p| pol.get(p))
        .is_some_and(|p| p.in_office())
        || c.and_then(|c| c.named.as_deref())
            .and_then(|n| content.occupation(&n.occupation))
            .is_some_and(|o| o.leader);
    let place = |id: CharacterId| {
        pol.characters
            .get(id)
            .and_then(|c| c.named.as_deref()?.place)
    };
    let holders: Vec<CharacterId> = power_of(state, s)
        .into_iter()
        .filter(|h| *h != speaker)
        .collect();
    let works_with =
        place(speaker).is_some() && holders.iter().any(|h| place(*h) == place(speaker));
    let tie = holders.iter().any(|h| {
        pol.characters.edge(speaker, *h).is_some() || pol.characters.edge(*h, speaker).is_some()
    });
    (k.level * level
        + k.post * f64::from(u8::from(post))
        + k.works_with * f64::from(u8::from(works_with))
        + k.tie * f64::from(u8::from(tie)))
    .clamp(0.0, 1.0)
}

/// The chance a speaker's belief on a subject is right (§3):
/// `base + closeness × slope`, within [min, max].
pub fn accuracy(state: &State, content: &ContentBundle, speaker: CharacterId, s: &Subject) -> f64 {
    let k = &content.talk.fallible;
    (k.base + closeness(state, content, speaker, s) * k.slope).clamp(k.min, k.max)
}

/// A stable number for a subject (keys the accuracy draw).
fn subject_key(s: &Subject) -> u64 {
    let (kind, n) = match s {
        Subject::Broker { town } => ("broker", u64::from(town.0)),
        Subject::RivalPlans { town } => ("rival_plans", u64::from(town.0)),
        Subject::Person { person } => ("person", u64::from(person.0)),
        other => (other.key(), 0),
    };
    mandate_core::hash::derive_u64(kind, &[n])
}

/// Whether a speaker's belief on a subject is right this month: one keyed
/// draw per speaker, subject and month (DEC-041; no stream moves), so the
/// same person gives the same answer all month.
pub fn is_right(state: &State, content: &ContentBundle, speaker: CharacterId, s: &Subject) -> bool {
    let d = state.calendar.date.calendar();
    let month = u64::from(d.year) * 12 + u64::from(d.month);
    mandate_core::rng::keyed(
        state.meta.seed,
        mandate_core::Stream::Dialogue,
        &[KEY_BELIEF, u64::from(speaker.0), subject_key(s), month],
    )
    .chance(accuracy(state, content, speaker, s))
}

/// What a speaker believes of a subject people can be wrong about (§3):
/// the truth when their draw this month is right, else the wrong answer
/// their position makes likely. A holder of the pull names themself (they
/// stay coy, never naming someone else); the rival knows their own plans.
/// `None` for a subject nobody can be wrong about, or with no truth.
pub fn belief(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    s: &Subject,
) -> Option<ClaimValue> {
    let pol = &state.politics;
    match s {
        Subject::Broker { town } => {
            let truth = knowledge::broker_truth(pol, *town)?;
            let t = pol.characters.towns.get(town.index())?;
            if super::town::is_holder(t, speaker) {
                return Some(ClaimValue::Person { person: speaker });
            }
            if is_right(state, content, speaker, s) {
                return Some(truth);
            }
            Some(wrong_broker(state, content, speaker, *town, t).unwrap_or(truth))
        }
        Subject::RivalPlans { town } => {
            let rival = pol.characters.towns.get(town.index())?.rival?;
            let truth = knowledge::rival_plan(pol, rival);
            if speaker == rival || is_right(state, content, speaker, s) {
                return Some(truth);
            }
            Some(wrong_plans(state, content, rival, &truth))
        }
        Subject::Person { person } => {
            // Gossip the player passed on to them and they took up is what
            // they now say (FALLIBLE_ANSWERS §5).
            if let Some(g) = pol.characters.passed_to(speaker, *person) {
                return Some(ClaimValue::Gossip { fact: g.fact });
            }
            let truth = gossip_truth(state, *person)?;
            if is_right(state, content, speaker, s) {
                return Some(ClaimValue::Gossip { fact: truth });
            }
            Some(ClaimValue::Gossip {
                fact: wrong_gossip(state, content, *person, truth).unwrap_or(truth),
            })
        }
        _ => None,
    }
}

/// Whom a speaker's claim really comes from, for independence (§4): when
/// what they say of a person is gossip the player passed on to them, the
/// circle of whoever told the player it (hearing it back is no second
/// source); `None`: their own.
pub fn echo_circle(
    state: &State,
    speaker: CharacterId,
    s: &Subject,
    value: &ClaimValue,
) -> Option<knowledge::Circle> {
    let (Subject::Person { person }, ClaimValue::Gossip { fact }) = (s, value) else {
        return None;
    };
    let pol = &state.politics;
    let g = pol.characters.passed_to(speaker, *person)?;
    if g.fact != *fact {
        return None;
    }
    Some(match g.source {
        Some(src) => knowledge::circle_of(pol, src),
        None => super::player_character(state)
            .map(|me| knowledge::circle_of(pol, me))
            .unwrap_or_default(),
    })
}

/// The holder of a town's executive office, as a person (not the player).
fn visible_power(
    state: &State,
    content: &ContentBundle,
    town: MunicipalityId,
) -> Option<CharacterId> {
    let c = content.constitutions.get(&state.meta.constitution)?;
    let p =
        crate::politics::executive_of(&state.politics, c, crate::world::Jurisdiction::town(town))?;
    state
        .politics
        .get(p)
        .filter(|p| !p.is_player)
        .map(|p| p.character)
}

/// The visible power as a claim: the executive's holder (the safe answer).
pub fn visible_claim(
    state: &State,
    content: &ContentBundle,
    town: MunicipalityId,
) -> Option<ClaimValue> {
    visible_power(state, content, town).map(|person| ClaimValue::Person { person })
}

/// A wrong answer on who runs a town (§3, POWER_SHAPES §2): the first of
/// the shape's `errors` that applies to the speaker and is not a holder.
fn wrong_broker(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
    town: MunicipalityId,
    t: &super::TownCharacter,
) -> Option<ClaimValue> {
    use mandate_content::power_shapes::ErrorDef as E;
    let pol = &state.politics;
    let k = &content.talk.fallible;
    let me = super::player_character(state);
    let holders = super::town::holders(t);
    let nobody_truth = holders.is_empty();
    let patron = [E::Boss, E::Resented, E::VisiblePower];
    let errors: &[E] = match super::town::shape_def(content, t) {
        Some(d) => &d.errors,
        None => &patron,
    };
    let ok = |c: CharacterId| c != speaker && Some(c) != me && !holders.contains(&c);
    let in_town = |c: CharacterId| super::municipality_of(pol, &state.world, c) == Some(town.0);
    let place = |id: CharacterId| {
        pol.characters
            .get(id)
            .and_then(|c| c.named.as_deref()?.place)
    };
    let leader = |id: CharacterId| {
        pol.characters
            .get(id)
            .and_then(|c| c.named.as_deref())
            .and_then(|n| content.occupation(&n.occupation))
            .is_some_and(|o| o.leader)
    };
    let opinion =
        |a: CharacterId, b: CharacterId| pol.characters.edge(a, b).map(|e| f64::from(e.opinion));
    for e in errors {
        let named = match e {
            E::Boss => place(speaker).and_then(|p| {
                pol.characters
                    .people
                    .iter()
                    .map(|c| c.id)
                    .find(|c| *c != speaker && place(*c) == Some(p) && leader(*c))
            }),
            E::Resented => pol
                .characters
                .edges
                .range((speaker.0, 0)..=(speaker.0, u32::MAX))
                .map(|((_, o), r)| (CharacterId(*o), f64::from(r.opinion)))
                .filter(|(o, x)| *x < k.resent_below && ok(*o) && in_town(*o))
                .min_by(|a, b| a.1.pcmp(&b.1).then(a.0.cmp(&b.0)))
                .map(|x| x.0),
            E::VisiblePower => visible_power(state, content, town),
            E::RivalCamp => {
                // Their side: where they work, else whom they think better of.
                let side = match holders.as_slice() {
                    [a, b] => {
                        if place(speaker).is_some() && place(speaker) == place(*a) {
                            Some(*b)
                        } else if place(speaker).is_some() && place(speaker) == place(*b) {
                            Some(*a)
                        } else {
                            match (opinion(speaker, *a), opinion(speaker, *b)) {
                                (Some(x), Some(y)) if x > y => Some(*b),
                                (Some(x), Some(y)) if y > x => Some(*a),
                                (Some(_), None) => Some(*b),
                                (None, Some(_)) => Some(*a),
                                _ => None,
                            }
                        }
                    }
                    _ => None,
                };
                // Naming the other camp's leader: a holder too, but not the
                // one who leads, so it is wrong only when it is not the lead.
                if let Some(o) = side
                    && Some(o) != t.broker
                    && o != speaker
                {
                    return Some(ClaimValue::Person { person: o });
                }
                None
            }
            E::Relative => {
                let kin: Vec<CharacterId> = holders.iter().skip(1).copied().collect();
                let dealt = kin
                    .iter()
                    .filter(|c| **c != speaker)
                    .max_by(|a, b| {
                        let w = |c: CharacterId| {
                            opinion(speaker, c).map_or(-1.0, f64::abs)
                                + if place(speaker).is_some() && place(speaker) == place(c) {
                                    200.0
                                } else {
                                    0.0
                                }
                        };
                        w(**a).pcmp(&w(**b)).then(b.cmp(a))
                    })
                    .copied();
                if let Some(o) = dealt {
                    return Some(ClaimValue::Person { person: o });
                }
                None
            }
            E::Occupation { occupations } => pol
                .characters
                .people
                .iter()
                .filter(|c| {
                    c.named
                        .as_deref()
                        .is_some_and(|n| occupations.contains(&n.occupation))
                })
                .map(|c| c.id)
                .find(|c| ok(*c) && in_town(*c)),
            E::Nobody => {
                if nobody_truth {
                    None
                } else {
                    return Some(ClaimValue::Nobody);
                }
            }
        };
        if let Some(c) = named.filter(|c| ok(*c)) {
            return Some(ClaimValue::Person { person: c });
        }
    }
    None
}

/// A wrong answer on the rival's plans (§3): they will defend the post
/// they hold, or take the obvious step up (the executive office of their
/// post's jurisdiction), else they will not stand.
fn wrong_plans(
    state: &State,
    content: &ContentBundle,
    rival: CharacterId,
    truth: &ClaimValue,
) -> ClaimValue {
    let pol = &state.politics;
    let held = pol
        .characters
        .get(rival)
        .and_then(|c| c.politician)
        .and_then(|p| pol.get(p))
        .and_then(|p| p.role.post());
    let up = held.and_then(|post| {
        content
            .constitutions
            .get(&state.meta.constitution)
            .and_then(|c| crate::politics::executive_post(c, post.at()))
    });
    let tries = [
        held.map(|post| ClaimValue::Stands { post }),
        up.map(|post| ClaimValue::Stands { post }),
        Some(ClaimValue::NotStanding),
    ];
    tries
        .into_iter()
        .flatten()
        .find(|v| v != truth)
        .unwrap_or_else(|| truth.clone())
}

/// What is true of a person that gossip could tell (§2): something they
/// hide (a hidden fact about them not yet out), else whom they owe, else
/// whom they are close to (their warmest tie, at least 30). `None`:
/// nothing to tell.
pub fn gossip_truth(state: &State, person: CharacterId) -> Option<GossipFact> {
    let pol = &state.politics;
    let politician = pol.characters.get(person).and_then(|c| c.politician);
    let hides = state.narrative.hidden.iter().any(|h| {
        !h.surfaced
            && (h
                .actors
                .iter()
                .any(|a| matches!(a, crate::narrative::Actor::Person { id } if *id == person))
                || (politician.is_some() && h.subject == politician))
    });
    if hides {
        return Some(GossipFact::Hides);
    }
    let me = super::player_character(state);
    if let Some(f) = pol
        .characters
        .favours
        .iter()
        .find(|f| f.debtor == person && Some(f.creditor) != me)
    {
        return Some(GossipFact::Owes { other: f.creditor });
    }
    pol.characters
        .edges
        .range((person.0, 0)..=(person.0, u32::MAX))
        .map(|((_, o), r)| (CharacterId(*o), f64::from(r.opinion)))
        .filter(|(o, x)| *x >= 30.0 && Some(*o) != me)
        .max_by(|a, b| a.1.pcmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(other, _)| GossipFact::CloseTo { other })
}

/// The rumour most told of someone in their role (§3): an officeholder
/// owes someone (the town's leading holder, else its visible power); a
/// leader is close to the visible power; anyone else has something to hide.
fn wrong_gossip(
    state: &State,
    content: &ContentBundle,
    person: CharacterId,
    truth: GossipFact,
) -> Option<GossipFact> {
    let pol = &state.politics;
    let town = MunicipalityId(super::municipality_of(pol, &state.world, person)?);
    let c = pol.characters.get(person)?;
    let office = c
        .politician
        .and_then(|p| pol.get(p))
        .is_some_and(|p| p.in_office());
    let leader = c
        .named
        .as_deref()
        .and_then(|n| content.occupation(&n.occupation))
        .is_some_and(|o| o.leader);
    let visible = visible_power(state, content, town).filter(|v| *v != person);
    let lead = pol
        .characters
        .towns
        .get(town.index())
        .and_then(|t| t.broker)
        .filter(|b| *b != person);
    let guess = if office {
        lead.or(visible).map(|other| GossipFact::Owes { other })
    } else if leader {
        visible.map(|other| GossipFact::CloseTo { other })
    } else {
        Some(GossipFact::Hides)
    };
    guess
        .filter(|g| *g != truth)
        .or_else(|| (truth != GossipFact::Hides).then_some(GossipFact::Hides))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifting_clamps_to_the_levels() {
        assert_eq!(shift(Level::Known, -1), Level::Heard);
        assert_eq!(shift(Level::Heard, -3), Level::Unknown);
        assert_eq!(shift(Level::Known, 2), Level::Detailed);
        assert_eq!(shift(Level::Detailed, 0), Level::Detailed);
    }
}
