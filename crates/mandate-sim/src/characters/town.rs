//! Town character (DEC-077 §1): what a town is like, derived from the
//! simulation each month and stored: its defining industry, a live local
//! crisis (from the crisis registry, with hysteresis and a severity trend),
//! a power broker, a named rival, and its local priorities (its top
//! concerns). Nothing here is authored per run.

use super::CharacterId;
use crate::player::PlayerState;
use crate::politics::elections::{Filing, Seat};
use crate::politics::{PoliticianId, PoliticsState};
use crate::scheduler::Reads;
use crate::world::{Jurisdiction, MunicipalityId, World};
use mandate_content::{ConstitutionDef, ContentKey, SectorDriver};
use mandate_core::SimDate;
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use serde::{Deserialize, Serialize};

/// A crisis a town is living through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveCrisis {
    /// Crisis kind content id.
    pub kind: ContentKey,
    /// 0..1, this month.
    pub severity: f32,
    pub since: SimDate,
    /// Monthly severity, oldest first (the trend).
    pub history: Vec<f32>,
}

impl ActiveCrisis {
    /// Severity change over the kept history (positive = worsening).
    pub fn trend(&self) -> f32 {
        match (self.history.first(), self.history.last()) {
            (Some(a), Some(b)) => b - a,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TownCharacter {
    /// The sector that defines the town (content id): the largest relative
    /// to its national share, public employment aside.
    pub industry: Option<ContentKey>,
    /// Its share of the town's jobs.
    pub industry_share: f32,
    /// Crises in progress, in registry order.
    pub crises: Vec<ActiveCrisis>,
    /// Who leads the pull this month: the shape's first holder (a patron,
    /// the visible power, the stronger camp's leader, a family's head, the
    /// paper's owner); `None` where nobody does.
    pub broker: Option<CharacterId>,
    pub rival: Option<CharacterId>,
    /// The town's top concerns (content ids), strongest first.
    pub priorities: Vec<ContentKey>,
    /// How power is held here (DEC-117): absent until drawn, and without a
    /// shape registry (today's broker then holds it alone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<PowerShape>,
}

/// How power is held in a town (DEC-117): the shape it drew from
/// `power_shapes.jsonc` and who holds it now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PowerShape {
    /// The shape's content id (`shape.patron`, ...).
    pub id: ContentKey,
    /// Who holds the pull this month, the leading one first (empty:
    /// nobody does).
    pub holders: Vec<CharacterId>,
    /// A family's name (the `family` holders).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// How many shapes the town drew before this one (keys the draw).
    pub generation: u32,
    /// When it was drawn.
    pub since: SimDate,
}

impl TownCharacter {
    /// The live crisis: the most severe in progress (ties: registry order).
    pub fn crisis(&self) -> Option<&ActiveCrisis> {
        self.crises
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.severity.pcmp(&b.1.severity).then(b.0.cmp(&a.0)))
            .map(|(_, c)| c)
    }
}

/// Every town's character this month, carrying crisis state forward from
/// `prev` (hysteresis and the trend).
pub fn compute_all_from(
    pol: &PoliticsState,
    r: &Reads<'_>,
    prev: &[TownCharacter],
) -> Vec<TownCharacter> {
    let world = r.world;
    let content = r.content;
    let econ = r.economy();
    let n = world.municipalities.len();
    // National jobs by sector, for distinctiveness.
    let mut national = vec![0.0f64; content.sectors.len()];
    for mu in &econ.munis {
        for (k, s) in mu.sectors.iter().enumerate() {
            if let Some(x) = national.get_mut(k) {
                *x += s.jobs;
            }
        }
    }
    let total_national: f64 = national.iter().sum::<f64>().pmax(1.0);
    // Who lives and works in each town (one pass).
    let mut officeholders: Vec<Vec<PoliticianId>> = vec![Vec::new(); n];
    for p in &pol.politicians {
        if p.in_office()
            && !p.is_player
            && let Some(v) = officeholders.get_mut(p.municipality() as usize)
        {
            v.push(p.id);
        }
    }
    let mut leaders: Vec<Vec<CharacterId>> = vec![Vec::new(); n];
    for c in &pol.characters.people {
        let Some(nc) = c.named.as_deref() else {
            continue;
        };
        if !content.occupation(&nc.occupation).is_some_and(|o| o.leader) {
            continue;
        }
        let m = nc
            .place
            .and_then(|p| world.places.get(p.index()))
            .map(|p| p.municipality.0)
            .or_else(|| {
                world
                    .neighborhoods
                    .get(nc.home as usize)
                    .map(|h| h.municipality.0)
            });
        if let Some(v) = m.and_then(|m| leaders.get_mut(m as usize)) {
            v.push(c.id);
        }
    }
    let k = &content.characters.town;
    (0..n)
        .map(|m| {
            let old = prev.get(m);
            // Defining industry: share × location quotient.
            let mut industry: Option<(usize, f64, f64)> = None;
            if let Some(mu) = econ.munis.get(m) {
                let total = mu.total_jobs().pmax(1.0);
                for (i, (s, def)) in mu.sectors.iter().zip(&content.sectors).enumerate() {
                    if def.driver == SectorDriver::Public || s.jobs <= 0.0 {
                        continue;
                    }
                    let share = s.jobs / total;
                    let nat = national.get(i).copied().unwrap_or(0.0) / total_national;
                    let score = share * share / nat.pmax(1e-6);
                    if industry.is_none_or(|b| score > b.1) {
                        industry = Some((i, score, share));
                    }
                }
            }
            // Crises, with hysteresis.
            let mut crises = Vec::new();
            for def in &content.crises {
                let v = crate::concerns::indicator(r, m, def.indicator);
                let was = old.and_then(|t| t.crises.iter().find(|c| c.kind == def.id));
                let on = if was.is_some() {
                    v >= def.end
                } else {
                    v >= def.begin
                };
                if !on {
                    continue;
                }
                let sev = def.severity(v) as f32;
                let mut history = was.map(|c| c.history.clone()).unwrap_or_default();
                history.push(sev);
                let keep = k.trend_months.max(1) as usize;
                if history.len() > keep {
                    history.drain(..history.len() - keep);
                }
                crises.push(ActiveCrisis {
                    kind: def.id.clone(),
                    severity: sev,
                    since: was.map(|c| c.since).unwrap_or(r.date),
                    history,
                });
            }
            let mut t = TownCharacter {
                industry: industry
                    .and_then(|(i, _, _)| content.sectors.get(i))
                    .map(|s| s.id.clone()),
                industry_share: industry.map(|(_, _, s)| s as f32).unwrap_or(0.0),
                crises,
                broker: None,
                rival: rival(
                    pol,
                    world,
                    r.content.constitutions.get(&r.meta.constitution),
                    r.player,
                    m,
                ),
                shape: None,
                priorities: crate::concerns::top(
                    &crate::concerns::ranked(
                        r.population(),
                        content,
                        world,
                        crate::concerns::Scope::town(crate::world::MunicipalityId(m as u32)),
                        mandate_content::condition::Worry::Measured,
                    ),
                    3,
                )
                .filter_map(|(i, _)| content.concerns.get(i).map(|c| c.id.clone()))
                .collect(),
            };
            let patron = broker(
                pol,
                r,
                &t,
                &officeholders[m],
                &leaders[m],
                old.and_then(|o| o.broker),
            );
            let found = Found {
                patron,
                officeholders: &officeholders[m],
                leaders: &leaders[m],
            };
            t.shape = draw_shape(pol, r, m, &t, old.and_then(|o| o.shape.as_ref()), &found);
            t.broker = match &t.shape {
                Some(s) => s.holders.first().copied(),
                None => patron,
            };
            t
        })
        .collect()
}

/// Keyed-RNG tag of a town's shape draw (DEC-041): never reused.
const KEY_SHAPE: u64 = 0x5A9E_0001;

/// What the monthly pass found in a town, for the holders.
struct Found<'a> {
    patron: Option<CharacterId>,
    officeholders: &'a [PoliticianId],
    leaders: &'a [CharacterId],
}

/// The town's shape this month: the one it has while its `when` holds and
/// its holders are found, else a new draw by weight among those that hold
/// (keyed by the town and its generation; DEC-041). `None` without a
/// shape registry.
fn draw_shape(
    pol: &PoliticsState,
    r: &Reads<'_>,
    m: usize,
    t: &TownCharacter,
    prev: Option<&PowerShape>,
    found: &Found<'_>,
) -> Option<PowerShape> {
    let content = r.content;
    if content.power_shapes.is_empty() {
        return None;
    }
    let at = Jurisdiction::town(MunicipalityId(m as u32));
    let v = crate::narrative::cast::View::new(r, pol);
    let cx = crate::condition::Ctx::new(&v, None, Some(at));
    let fits = |d: &mandate_content::power_shapes::PowerShapeDef| {
        let ok = d
            .when
            .iter()
            .all(|c| crate::condition::holds(&cx, c, &mut crate::condition::Args::new()));
        if !ok {
            return None;
        }
        holders_of(pol, r, at, t, d, found)
    };
    if let Some(p) = prev
        && let Some(d) = content.power_shape(&p.id)
        && let Some((holders, family)) = fits(d)
    {
        return Some(PowerShape {
            id: p.id.clone(),
            holders,
            family,
            generation: p.generation,
            since: p.since,
        });
    }
    let generation = prev.map_or(0, |p| p.generation + 1);
    let open: Vec<_> = content
        .power_shapes
        .iter()
        .filter_map(|d| fits(d).map(|h| (d, h)))
        .collect();
    let total: f64 = open.iter().map(|(d, _)| d.weight).sum();
    if open.is_empty() || total <= 0.0 {
        return None;
    }
    let mut x = mandate_core::rng::keyed(
        r.meta.seed,
        mandate_core::Stream::Npc,
        &[KEY_SHAPE, m as u64, u64::from(generation)],
    )
    .next_f64()
        * total;
    let last = open.len() - 1;
    for (i, (d, (holders, family))) in open.into_iter().enumerate() {
        x -= d.weight;
        if x < 0.0 || i == last {
            return Some(PowerShape {
                id: d.id.clone(),
                holders,
                family,
                generation,
                since: r.date,
            });
        }
    }
    None
}

/// A person's family name (a politician's or a Named character's).
pub fn family_name(pol: &PoliticsState, id: CharacterId) -> Option<&str> {
    let c = pol.characters.get(id)?;
    if let Some(p) = c.politician.and_then(|p| pol.get(p)) {
        return Some(p.family.as_str());
    }
    c.named.as_deref().map(|n| n.family.as_str())
}

/// A leader's weight in town: their organisation's influence, its stake
/// in the town's industry and live crisis (× `broker_stake`), and their
/// standing; with their occupation.
fn leader_score(
    content: &mandate_content::ContentBundle,
    pol: &PoliticsState,
    t: &TownCharacter,
    id: CharacterId,
) -> Option<(f64, ContentKey)> {
    let n = pol.characters.get(id)?.named.as_deref()?;
    let o = content.occupation(&n.occupation)?;
    let driver = t
        .industry
        .as_deref()
        .and_then(|s| content.sector(s))
        .map(|s| s.driver);
    let crisis = t.crisis().map(|c| c.kind.as_str());
    let stake = driver.is_some_and(|d| o.stake.drivers.contains(&d)) as u8 as f64
        + crisis.is_some_and(|c| o.stake.crises.iter().any(|x| x == c)) as u8 as f64;
    Some((
        o.influence + content.characters.town.broker_stake * stake + standing(pol, id),
        o.id.clone(),
    ))
}

/// Who holds a shape's pull in a town (and a family's name), or `None`
/// when they cannot be found (the shape does not fit).
fn holders_of(
    pol: &PoliticsState,
    r: &Reads<'_>,
    at: Jurisdiction,
    t: &TownCharacter,
    d: &mandate_content::power_shapes::PowerShapeDef,
    found: &Found<'_>,
) -> Option<(Vec<CharacterId>, Option<String>)> {
    use mandate_content::power_shapes::HoldersDef as H;
    let content = r.content;
    match &d.holders {
        H::Broker => found.patron.map(|b| (vec![b], None)),
        H::Executive => {
            let c = content.constitutions.get(&r.meta.constitution)?;
            let p = crate::politics::executive_of(pol, c, at)?;
            let id = pol.get(p).filter(|p| !p.is_player)?.character;
            Some((vec![id], None))
        }
        H::Camps => {
            let mut scored: Vec<(f64, CharacterId, ContentKey)> = found
                .leaders
                .iter()
                .filter(|id| {
                    pol.characters
                        .get(**id)
                        .and_then(|c| c.named.as_deref())
                        .and_then(|n| content.occupation(&n.occupation))
                        .is_some_and(|o| !o.stake.drivers.is_empty() || !o.stake.crises.is_empty())
                })
                .filter_map(|id| leader_score(content, pol, t, *id).map(|(s, o)| (s, *id, o)))
                .collect();
            scored.stable_sort_by(|a, b| b.0.pcmp(&a.0).then(a.1.cmp(&b.1)));
            let first = scored.first()?.clone();
            let second = scored.iter().find(|x| x.2 != first.2)?;
            Some((vec![first.1, second.1], None))
        }
        H::Family => {
            // Everyone in a post or leading an organisation, by family name.
            let mut people: Vec<(CharacterId, f64)> = Vec::new();
            for pid in found.officeholders {
                if let Some(p) = pol.get(*pid) {
                    let office = p.role.post().is_some_and(|q| q.is_office());
                    let w = 10.0
                        + p.years_in_office as f64 * if office { 2.0 } else { 1.0 }
                        + if office { 5.0 } else { 0.0 };
                    people.push((p.character, w));
                }
            }
            for id in found.leaders {
                if let Some((s, _)) = leader_score(content, pol, t, *id) {
                    people.push((*id, s));
                }
            }
            let mut names: Vec<(&str, usize)> = Vec::new();
            for (id, _) in &people {
                let Some(f) = family_name(pol, *id).filter(|f| !f.is_empty()) else {
                    continue;
                };
                match names.iter_mut().find(|x| x.0 == f) {
                    Some(x) => x.1 += 1,
                    None => names.push((f, 1)),
                }
            }
            let (name, n) = names
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0)))?;
            if n < 2 {
                return None;
            }
            let mut kin: Vec<(CharacterId, f64)> = people
                .into_iter()
                .filter(|(id, _)| family_name(pol, *id) == Some(name))
                .collect();
            kin.stable_sort_by(|a, b| b.1.pcmp(&a.1).then(a.0.cmp(&b.0)));
            Some((
                kin.into_iter().map(|x| x.0).collect(),
                Some(name.to_string()),
            ))
        }
        H::OutletOwner { occupations } => {
            let owner = found
                .leaders
                .iter()
                .filter(|id| {
                    pol.characters
                        .get(**id)
                        .and_then(|c| c.named.as_deref())
                        .is_some_and(|n| occupations.contains(&n.occupation))
                })
                .filter_map(|id| leader_score(content, pol, t, *id).map(|(s, _)| (s, *id)))
                .max_by(|a, b| a.0.pcmp(&b.0).then(b.1.cmp(&a.1)))?;
            Some((vec![owner.1], None))
        }
        H::Nobody => Some((Vec::new(), None)),
    }
}

/// The shape's definition for a town character (`None`: no shape drawn).
pub fn shape_def<'a>(
    content: &'a mandate_content::ContentBundle,
    t: &TownCharacter,
) -> Option<&'a mandate_content::power_shapes::PowerShapeDef> {
    content.power_shape(&t.shape.as_ref()?.id)
}

/// Everyone who really holds the pull in a town: the leading holder (the
/// `broker`) first, then the shape's other holders.
pub fn holders(t: &TownCharacter) -> Vec<CharacterId> {
    let mut out: Vec<CharacterId> = t.broker.into_iter().collect();
    for h in t.shape.iter().flat_map(|s| s.holders.iter()) {
        if !out.contains(h) {
            out.push(*h);
        }
    }
    out
}

/// Whether someone really holds pull in a town.
pub fn is_holder(t: &TownCharacter, who: CharacterId) -> bool {
    t.broker == Some(who) || t.shape.as_ref().is_some_and(|s| s.holders.contains(&who))
}

// --- What the shapes' conditions read (DEC-117) --------------------------------------

/// The share of the town legislature's seats one party holds: the party of
/// the executive's holder, or the largest (`None`: no seats, or no
/// executive's party).
pub fn seat_share(
    pol: &PoliticsState,
    c: &ConstitutionDef,
    at: Jurisdiction,
    executive: bool,
) -> Option<f64> {
    let seats = crate::politics::legislature_of(pol, c, at);
    if seats.is_empty() {
        return None;
    }
    let mut parties: Vec<(crate::politics::PartyId, usize)> = Vec::new();
    for p in seats.iter().filter_map(|id| pol.get(*id)) {
        let Some(party) = p.party else { continue };
        match parties.iter_mut().find(|x| x.0 == party) {
            Some(x) => x.1 += 1,
            None => parties.push((party, 1)),
        }
    }
    let n = if executive {
        let party = crate::politics::executive_of(pol, c, at)
            .and_then(|p| pol.get(p))
            .and_then(|p| p.party)?;
        parties.iter().find(|x| x.0 == party).map_or(0, |x| x.1)
    } else {
        parties.iter().map(|x| x.1).max().unwrap_or(0)
    };
    Some(n as f64 / seats.len() as f64)
}

/// The organisation leaders of a town (Named characters whose occupation
/// leads one), in id order.
pub fn leaders_in(
    pol: &PoliticsState,
    world: &World,
    content: &mandate_content::ContentBundle,
    m: MunicipalityId,
) -> Vec<CharacterId> {
    pol.characters
        .people
        .iter()
        .filter(|c| {
            c.named
                .as_deref()
                .and_then(|n| content.occupation(&n.occupation))
                .is_some_and(|o| o.leader)
        })
        .filter(|c| super::municipality_of(pol, world, c.id) == Some(m.0))
        .map(|c| c.id)
        .collect()
}

/// The most people of one family name holding posts or leading
/// organisations in a town (the player not counted).
pub fn kin_in_posts(
    pol: &PoliticsState,
    world: &World,
    content: &mandate_content::ContentBundle,
    m: MunicipalityId,
) -> usize {
    let mut people: Vec<CharacterId> = pol
        .politicians
        .iter()
        .filter(|p| p.in_office() && !p.is_player && p.municipality() == m.0)
        .map(|p| p.character)
        .collect();
    people.extend(leaders_in(pol, world, content, m));
    let mut names: Vec<(&str, usize)> = Vec::new();
    for id in people {
        let Some(f) = family_name(pol, id).filter(|f| !f.is_empty()) else {
            continue;
        };
        match names.iter_mut().find(|x| x.0 == f) {
            Some(x) => x.1 += 1,
            None => names.push((f, 1)),
        }
    }
    names.iter().map(|x| x.1).max().unwrap_or(0)
}

pub fn compute_all(pol: &PoliticsState, r: &Reads<'_>) -> Vec<TownCharacter> {
    compute_all_from(pol, r, &pol.characters.towns)
}

/// The power broker: the organisation leader with the most weight and stake
/// in the defining industry or the live crisis, or else the most senior
/// officeholder (an office counts double a seat); each with the standing
/// they have won or lost as broker (DEC-096 §4), so the role changes hands,
/// and the broker in place with `standing_hold` more (so it does not flicker).
fn broker(
    pol: &PoliticsState,
    r: &Reads<'_>,
    t: &TownCharacter,
    officeholders: &[PoliticianId],
    leaders: &[CharacterId],
    holder: Option<CharacterId>,
) -> Option<CharacterId> {
    let content = r.content;
    let k = &content.characters.town;
    let hold = content.characters.broker.standing_hold;
    let driver = t
        .industry
        .as_deref()
        .and_then(|s| content.sector(s))
        .map(|s| s.driver);
    let crisis = t.crisis().map(|c| c.kind.as_str());
    let mut best: Option<(CharacterId, f64)> = None;
    let mut consider = |id: CharacterId, score: f64| {
        let score = score + if Some(id) == holder { hold } else { 0.0 };
        if best.is_none_or(|b| score > b.1 || (score == b.1 && id < b.0)) {
            best = Some((id, score));
        }
    };
    for &id in leaders {
        let Some(o) = pol
            .characters
            .get(id)
            .and_then(|c| c.named.as_deref())
            .and_then(|n| content.occupation(&n.occupation))
        else {
            continue;
        };
        let stake = driver.is_some_and(|d| o.stake.drivers.contains(&d)) as u8 as f64
            + crisis.is_some_and(|c| o.stake.crises.iter().any(|x| x == c)) as u8 as f64;
        if stake > 0.0 {
            consider(id, o.influence + k.broker_stake * stake + standing(pol, id));
        }
    }
    for &pid in officeholders {
        let Some(p) = pol.get(pid) else { continue };
        // Seniority by post (DEC-098): a single-holder office counts double.
        let office = p.role.post().is_some_and(|q| q.is_office());
        let score = k.broker_seniority * p.years_in_office as f64 * if office { 2.0 } else { 1.0 }
            + if office { 0.3 } else { 0.0 }
            + standing(pol, p.character);
        consider(p.character, score);
    }
    best.map(|b| b.0)
}

/// The post a town's leading figure will want next: the player's (by their
/// filing, else what they hold, else their district's seat in the
/// legislature) in their own town; elsewhere, the town's executive office.
fn wanted_seat(
    pol: &PoliticsState,
    c: &ConstitutionDef,
    player: Option<&PlayerState>,
    m: usize,
) -> Option<(Option<PoliticianId>, Seat)> {
    let at = Jurisdiction::town(MunicipalityId(m as u32));
    if let Some(pl) = player
        && pl.home().index() == m
    {
        let me = pol.get(pl.politician)?;
        // The race they are on the ballot in, first: a filing the party
        // refused leaves them standing for another post (playtest
        // 2026-12-15: "Your rival: Hal (mayor)" through a ward race).
        if let Some(r) = pol
            .elections
            .races
            .iter()
            .find(|r| r.candidates.iter().any(|c| c.politician == me.id))
        {
            return Some((Some(me.id), r.seat));
        }
        let seat = match (pl.filing, me.role.post()) {
            (Some(Filing::Retire), _) => return None,
            (Some(Filing::Stand { post }), _) => post,
            (None, Some(post)) => post,
            (None, None) => crate::politics::legislature_seat(c, at, pl.district())?,
        };
        return Some((Some(me.id), seat));
    }
    let seat = crate::politics::executive_post(c, at)?;
    Some((crate::politics::executive_of(pol, c, at), seat))
}

/// The named rival (DEC-077 §1): whoever competes with the town's leading
/// figure (the player, in their town) for the next seat they will want — the
/// strongest opponent in a running race, else the seat's holder, else the
/// runner-up there last time, else the most ambitious officeholder of
/// another party.
pub fn rival(
    pol: &PoliticsState,
    world: &World,
    c: Option<&ConstitutionDef>,
    player: Option<&PlayerState>,
    m: usize,
) -> Option<CharacterId> {
    rival_why(pol, world, c, player, m).map(|(id, _)| id)
}

/// Why someone is a town's rival ([`rival`]'s rule, in its order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RivalWhy {
    /// The strongest opponent in a race for the seat now running.
    Race,
    /// They hold the seat.
    Holder,
    /// They came second for the seat last time.
    RunnerUp,
    /// The most ambitious officeholder of another party.
    Ambition,
}

impl RivalWhy {
    /// The stable word (`race`, `holder`, `runner_up`, `ambition`; Fluent
    /// `rival-why-<word>`).
    pub fn word(self) -> &'static str {
        match self {
            RivalWhy::Race => "race",
            RivalWhy::Holder => "holder",
            RivalWhy::RunnerUp => "runner_up",
            RivalWhy::Ambition => "ambition",
        }
    }
}

/// [`rival`], with the rule that named them (playtest 2026-12-09: the
/// rival changed twice and nothing said why).
pub fn rival_why(
    pol: &PoliticsState,
    world: &World,
    c: Option<&ConstitutionDef>,
    player: Option<&PlayerState>,
    m: usize,
) -> Option<(CharacterId, RivalWhy)> {
    let _ = world;
    let (me, seat) = wanted_seat(pol, c?, player, m)?;
    let char_of = |p: PoliticianId| pol.get(p).map(|x| x.character);
    let not_me = |p: &PoliticianId| Some(*p) != me;
    if let Some((ri, race)) = pol
        .elections
        .races
        .iter()
        .enumerate()
        .find(|(_, r)| r.seat == seat)
    {
        let polls = crate::politics::elections::poll_average(&pol.elections, ri);
        let best = race
            .candidates
            .iter()
            .enumerate()
            .filter(|(_, c)| not_me(&c.politician))
            .max_by(|a, b| {
                let s = |i: usize| {
                    polls
                        .as_ref()
                        .and_then(|p| p.get(i))
                        .copied()
                        .unwrap_or(0.0)
                };
                s(a.0).pcmp(&s(b.0)).then(b.0.cmp(&a.0))
            })
            .map(|(_, c)| c.politician);
        if let Some(p) = best {
            return char_of(p).map(|c| (c, RivalWhy::Race));
        }
    }
    let holder = match seat {
        Seat::Office { office, at } => crate::politics::holder_of(pol, office.as_str(), at),
        Seat::Seat { .. } => pol
            .politicians
            .iter()
            .find(|p| p.role.post() == Some(seat))
            .map(|p| p.id),
    };
    if let Some(h) = holder.filter(not_me) {
        return char_of(h).map(|c| (c, RivalWhy::Holder));
    }
    if let Some(res) = pol.elections.latest_result(seat) {
        let mut cands: Vec<_> = res
            .candidates
            .iter()
            .filter(|c| not_me(&c.politician))
            .collect();
        cands.stable_sort_by(|a, b| b.share.pcmp(&a.share));
        if let Some(c) = cands.first() {
            return char_of(c.politician).map(|c| (c, RivalWhy::RunnerUp));
        }
    }
    let my_party = me.and_then(|p| pol.get(p)).and_then(|p| p.party);
    pol.politicians
        .iter()
        .filter(|p| p.in_office() && p.municipality() as usize == m && not_me(&p.id))
        .filter(|p| my_party.is_none() || p.party != my_party)
        .max_by(|a, b| a.ambition.pcmp(&b.ambition).then(b.id.cmp(&a.id)))
        .map(|p| (p.character, RivalWhy::Ambition))
}

// --- What the broker does (M6 note 27) ------------------------------------------------

/// The town whose broker speaks for a jurisdiction (DEC-098): the town
/// itself, else the most populous town within it (ties: the lowest id).
pub fn leading_town(
    world: &World,
    pop: &crate::population::PopulationState,
    at: Jurisdiction,
) -> Option<MunicipalityId> {
    if let Some(m) = at.municipality() {
        return Some(m);
    }
    let mut adults: Vec<u64> = vec![0; world.municipalities.len()];
    for h in at.hoods(world) {
        let (Some(n), Some(hp)) = (world.neighborhoods.get(h), pop.hoods.get(h)) else {
            continue;
        };
        if let Some(a) = adults.get_mut(n.municipality.index()) {
            *a += hp.adults();
        }
    }
    adults
        .iter()
        .enumerate()
        .filter(|(_, a)| **a > 0)
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))
        .map(|(m, _)| MunicipalityId(m as u32))
}

/// The power broker of a jurisdiction, from live state: its leading town's.
pub fn broker_of(
    pol: &PoliticsState,
    world: &World,
    pop: &crate::population::PopulationState,
    at: Jurisdiction,
) -> Option<CharacterId> {
    let m = leading_town(world, pop, at)?;
    pol.characters.towns.get(m.index())?.broker
}

/// A broker's standing (DEC-096 §4): what they have won or lost as broker.
pub fn standing(pol: &PoliticsState, who: CharacterId) -> f64 {
    pol.characters.standing.get(&who.0).copied().unwrap_or(0.0) as f64
}

/// Add to a broker's standing (the politics domain's own write, or an
/// `Effect::BrokerStanding` request).
pub fn add_standing(pol: &mut PoliticsState, who: CharacterId, delta: f64) {
    if delta == 0.0 {
        return;
    }
    let s = pol.characters.standing.entry(who.0).or_default();
    *s += delta as f32;
}

/// Monthly: standing fades (× `standing_keep`); what is left near nothing
/// is dropped.
pub fn fade_standing(pol: &mut PoliticsState, keep: f64) {
    pol.characters.standing.retain(|_, s| {
        *s *= keep as f32;
        s.abs() >= 1e-3
    });
}

/// What a broker speaks for: their organisation's stake (its sector drivers,
/// and the crises it is drawn into that the town is living through), with
/// its influence; a broker with no organisation (an officeholder) speaks
/// for the town's own industry and live crisis.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stake {
    pub drivers: Vec<SectorDriver>,
    /// Live crises of the town the broker speaks for (content ids).
    pub crises: Vec<ContentKey>,
    pub influence: f64,
}

pub fn stake_of(
    content: &mandate_content::ContentBundle,
    pol: &PoliticsState,
    town: &TownCharacter,
    broker: CharacterId,
) -> Stake {
    let org = pol
        .characters
        .get(broker)
        .and_then(|c| c.named.as_deref())
        .and_then(|n| content.occupation(&n.occupation))
        .filter(|o| o.leader);
    match org {
        Some(o) => Stake {
            drivers: o.stake.drivers.clone(),
            crises: town
                .crises
                .iter()
                .filter(|c| o.stake.crises.contains(&c.kind))
                .map(|c| c.kind.clone())
                .collect(),
            influence: (o.influence + standing(pol, broker)).pmax(0.0),
        },
        None => Stake {
            drivers: town
                .industry
                .as_deref()
                .and_then(|s| content.sector(s))
                .map(|s| s.driver)
                .into_iter()
                .collect(),
            crises: town.crisis().map(|c| c.kind.clone()).into_iter().collect(),
            influence: (content.characters.broker.officeholder_influence + standing(pol, broker))
                .pmax(0.0),
        },
    }
}

/// Which way a bill touches a stake: +1 when it subsidises or adds
/// capacity to one of its industries or answers one of its crises, −1 when
/// it cuts capacity there (and does nothing for it), 0 when it does not
/// touch it at all.
pub fn interest(
    content: &mandate_content::ContentBundle,
    t: &mandate_content::PolicyTemplate,
    inst: &crate::policy::PolicyInstance,
    stake: &Stake,
) -> f64 {
    use mandate_content::MechanismDef as M;
    let ours = |sector: &str| {
        content
            .sector(sector)
            .is_some_and(|s| stake.drivers.contains(&s.driver))
    };
    let mut up = false;
    let mut down = false;
    for m in &t.mechanisms {
        let amount = match m {
            M::SectorSubsidy { sector, param, .. } if ours(sector) => inst.param(param),
            M::SectorCapacity {
                sector,
                param,
                per_unit,
                ..
            } if ours(sector) => per_unit * inst.param(param),
            _ => 0.0,
        };
        up |= amount > 0.0;
        down |= amount < 0.0;
    }
    let answers = stake.crises.iter().any(|k| {
        content
            .crises
            .iter()
            .find(|c| c.id == *k)
            .is_some_and(|c| c.policies.contains(&t.id))
    });
    if up || answers {
        1.0
    } else if down {
        -1.0
    } else {
        0.0
    }
}

/// The broker's pull on a bill (the vote model's `broker` term before each
/// member's [`compliance`]): who leans, and how hard, signed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokerPull {
    pub broker: CharacterId,
    pub pull: f64,
    /// Two camps (DEC-117): the other camp's leader and their own pull,
    /// which each member feels as far as they go along with them.
    pub rival: Option<(CharacterId, f64)>,
    /// A family (DEC-117): its own people in posts go along with its head
    /// whatever they think of them.
    pub family: bool,
}

impl BrokerPull {
    /// One holder's pull, as today.
    pub fn single(broker: CharacterId, pull: f64) -> Self {
        BrokerPull {
            broker,
            pull,
            rival: None,
            family: false,
        }
    }

    /// The pull a member feels (the vote model's `broker` term, DEC-117):
    /// the leading holder's pull × how far they go along with them (all
    /// the way for the family's own), plus the other camp's.
    pub fn felt(&self, pol: &PoliticsState, member: CharacterId) -> f64 {
        let kin = self.family
            && member != self.broker
            && family_name(pol, member).is_some_and(|f| family_name(pol, self.broker) == Some(f));
        let lead = if kin {
            1.0
        } else {
            compliance(pol, member, self.broker)
        };
        self.pull * lead
            + self
                .rival
                .map_or(0.0, |(r, p)| p * compliance(pol, member, r))
    }
}

/// The holders of a bill's jurisdiction lean on its members when the bill
/// touches their stake (`characters.broker.vote_pull` × the shape's
/// `vote_scale` × influence × the way it touches it): one holder, a family
/// through its head, or two camps each on its own stake; `None` when it
/// touches none of theirs, or nobody holds the pull (DEC-117).
pub fn broker_pull(
    content: &mandate_content::ContentBundle,
    pol: &PoliticsState,
    world: &World,
    pop: &crate::population::PopulationState,
    t: &mandate_content::PolicyTemplate,
    inst: &crate::policy::PolicyInstance,
) -> Option<BrokerPull> {
    use mandate_content::power_shapes::HoldersDef as H;
    let m = leading_town(world, pop, inst.at())?;
    let town = pol.characters.towns.get(m.index())?;
    let def = shape_def(content, town);
    let scale = def.map_or(1.0, |d| d.vote_scale);
    if scale <= 0.0 {
        return None;
    }
    let pull_of = |who: CharacterId| {
        let stake = stake_of(content, pol, town, who);
        content.characters.broker.vote_pull
            * scale
            * stake.influence
            * interest(content, t, inst, &stake)
    };
    let holders = holders(town);
    let lead = *holders.first()?;
    let camps = def.is_some_and(|d| matches!(d.holders, H::Camps));
    let family = def.is_some_and(|d| matches!(d.holders, H::Family));
    let first = (lead, pull_of(lead));
    let second = holders
        .get(1)
        .filter(|_| camps)
        .map(|r| (*r, pull_of(*r)))
        .filter(|x| x.1 != 0.0);
    match (first.1 != 0.0, second) {
        (true, rival) => Some(BrokerPull {
            broker: first.0,
            pull: first.1,
            rival,
            family,
        }),
        (false, Some((r, p))) => Some(BrokerPull::single(r, p)),
        (false, None) => None,
    }
}

/// How far someone goes along with the broker (0..1): ½ when they have no
/// view of them, 0 when they loathe them, 1 when they admire them (their
/// opinion of the broker; a first impression of the player does not count).
pub fn compliance(pol: &PoliticsState, member: CharacterId, broker: CharacterId) -> f64 {
    if member == broker {
        return 0.0;
    }
    let op = pol
        .characters
        .edge(member, broker)
        .map(|e| e.opinion as f64)
        .unwrap_or(0.0);
    (0.5 + op / 200.0).clamp(0.0, 1.0)
}

/// The income classes (0 low, 1 middle, 2 high) who depend on a broker and
/// who resent them: their organisation's `class` weights above and below a
/// third. A broker with no organisation has neither.
pub fn depend_and_resent(
    content: &mandate_content::ContentBundle,
    pol: &PoliticsState,
    broker: CharacterId,
) -> (Vec<u8>, Vec<u8>) {
    let Some(o) = pol
        .characters
        .get(broker)
        .and_then(|c| c.named.as_deref())
        .and_then(|n| content.occupation(&n.occupation))
    else {
        return (Vec::new(), Vec::new());
    };
    let total: f64 = o.class.iter().sum();
    if total <= 0.0 {
        return (Vec::new(), Vec::new());
    }
    let third = total / 3.0;
    let mut depend = Vec::new();
    let mut resent = Vec::new();
    for (i, w) in o.class.iter().enumerate() {
        if *w > third + 1e-9 {
            depend.push(i as u8);
        } else if *w < third - 1e-9 {
            resent.push(i as u8);
        }
    }
    (depend, resent)
}
