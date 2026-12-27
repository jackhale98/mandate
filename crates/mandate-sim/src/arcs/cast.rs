//! Casting an arc's roles (STAGED_ARCS §4.1): each role binds to something
//! real, relative to the arc's jurisdiction and never the player's town.
//! People are cast by occupation or by a power their post lists (never an
//! office's name); areas step down one level; places are of a kind, near an
//! area. Deterministic: candidates are ranked by simulated state and then
//! by id; a run's people cast from a list of occupations are then drawn
//! among those who fit (small notes 7), by one keyed draw per role keyed
//! on the run and the role, so a cast replays exactly.
//!
//! Also here: the facts a run's text is given (its cast's names, its dates,
//! the readings of its template's `facts`), and the readings a run takes
//! as it is raised.

use super::{ArcActor, ArcCastEntry, ArcRun};
use crate::characters::{self, CharacterId};
use crate::condition::Args;
use crate::narrative::cast::{View, cast_weight, draw_order};
use crate::scheduler::Reads;
use crate::world::{Area, Jurisdiction, NeighborhoodId, World};
use mandate_content::ContentBundle;
use mandate_content::arcs::{
    ArcCast, ArcDef, ArcRoleDef, AreaPick, JurisdictionPick, PRESENCE_SUFFIX,
};
use mandate_content::{HazardKey, Power};
use mandate_core::SimDate;
use mandate_core::StableSort;

/// The areas one level down from a jurisdiction: of a town, its
/// neighbourhoods; of a region, its towns; of the nation, its regions.
pub fn areas_below(world: &World, at: Jurisdiction) -> Vec<Area> {
    match at {
        Jurisdiction::Municipality { id } => world
            .hoods_of(id)
            .map(|h| Area::Hood {
                id: NeighborhoodId(h as u32),
            })
            .collect(),
        Jurisdiction::Region { id } => world
            .regions
            .get(id.index())
            .map(|r| {
                r.municipalities
                    .iter()
                    .map(|m| Area::In {
                        at: Jurisdiction::town(*m),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        Jurisdiction::Nation => world
            .regions
            .iter()
            .map(|r| Area::In {
                at: Jurisdiction::Region { id: r.id },
            })
            .collect(),
    }
}

/// The hazard as the environment keeps it.
pub fn hazard_kind(h: HazardKey) -> crate::environment::HazardKind {
    use crate::environment::HazardKind;
    match h {
        HazardKey::Flood => HazardKind::Flood,
        HazardKey::Storm => HazardKind::Storm,
        HazardKey::Wildfire => HazardKind::Wildfire,
        HazardKey::Subsidence => HazardKind::Subsidence,
    }
}

/// An area's unrepaired damage: per mille of each neighbourhood's homes ×
/// its residents as play began (a weight that never moves), summed; with
/// `hazard`, only what that hazard did.
pub fn damage(r: &Reads<'_>, area: Area, hazard: Option<HazardKey>) -> u64 {
    let env = r.environment();
    let pop = r.population();
    area.hoods(r.world)
        .into_iter()
        .filter_map(|h| {
            let d = env.damage(NeighborhoodId(h as u32))?;
            if hazard.is_some_and(|k| hazard_kind(k) != d.hazard) {
                return None;
            }
            let w = pop.hoods.get(h).map_or(0, |x| x.baseline_population.max(1));
            Some(u64::from(d.damaged_pm) * u64::from(w))
        })
        .sum()
}

/// Homes in an area: its town's dwellings by its share of the town's
/// residents as play began.
fn homes_in(r: &Reads<'_>, area: Area) -> f64 {
    let pop = r.population();
    let econ = r.economy();
    let base = |h: usize| {
        pop.hoods
            .get(h)
            .map_or(0.0, |x| f64::from(x.baseline_population))
    };
    area.hoods(r.world)
        .into_iter()
        .filter_map(|h| {
            let m = r.world.neighborhoods.get(h)?.municipality;
            let town: f64 = r.world.hoods_of(m).map(base).sum();
            let stock = econ.munis.get(m.index())?.housing.stock;
            (town > 0.0).then(|| stock * base(h) / town)
        })
        .sum()
}

/// Homes damaged and not yet repaired in an area (an estimate in whole
/// homes: the damaged share of each neighbourhood × its homes).
pub fn damaged_homes(r: &Reads<'_>, area: Area) -> u64 {
    let env = r.environment();
    area.hoods(r.world)
        .into_iter()
        .map(|h| {
            let id = NeighborhoodId(h as u32);
            let pm = env.damage(id).map_or(0.0, |d| f64::from(d.damaged_pm));
            pm / 1000.0 * homes_in(r, Area::Hood { id })
        })
        .sum::<f64>()
        .round() as u64
}

/// People of an area staying elsewhere after a disaster, and its residents
/// (those away included).
pub fn away(r: &Reads<'_>, area: Area) -> (u64, u64) {
    let pop = r.population();
    let (mut away, mut home) = (0u64, 0u64);
    for h in area.hoods(r.world) {
        away += pop.displaced_from(NeighborhoodId(h as u32));
        home += pop.hood_total(h);
    }
    (away, home + away)
}

/// Where a concern (registry index) stands among an area's worries
/// (measured, as `concern` conditions rank them; 0 the strongest, past the
/// last where nobody worries about it) and its level there.
fn worried(r: &Reads<'_>, area: Area, concern: Option<usize>) -> (i64, f64) {
    let Some(i) = concern else {
        return (i64::MAX, 0.0);
    };
    let hoods = area.hoods(r.world);
    let ranking = crate::concerns::ranked(
        r.population(),
        r.content,
        r.world,
        crate::concerns::Scope::District(&hoods),
        mandate_content::condition::Worry::Measured,
    );
    crate::concerns::place(&ranking, i).map_or((i64::MAX, 0.0), |(p, w)| (p as i64, w))
}

/// The player's mean approval among an area's residents.
fn approval(r: &Reads<'_>, area: Area) -> f64 {
    let pop = r.population();
    let (mut acc, mut n) = (0.0, 0.0);
    for h in area.hoods(r.world) {
        for c in pop
            .hoods
            .get(h)
            .map(|x| x.cohorts.as_slice())
            .unwrap_or(&[])
        {
            acc += f64::from(c.player_approval) * f64::from(c.count);
            n += f64::from(c.count);
        }
    }
    if n > 0.0 { acc / n } else { 0.0 }
}

/// An area's streets (the upkeep domain): the mean condition of its
/// districts that are kept (1 where none is), and the faults open there.
fn kept(r: &Reads<'_>, area: Area) -> (f64, i64) {
    let Some(u) = r.upkeep() else {
        return (1.0, 0);
    };
    let (mut acc, mut n, mut open) = (0.0, 0.0, 0i64);
    for h in area.hoods(r.world) {
        let id = NeighborhoodId(h as u32);
        if let Some(c) = u.condition(id) {
            acc += f64::from(c);
            n += 1.0;
        }
        open += u.in_hood(id).filter(|f| !f.fixed()).count() as i64;
    }
    (if n > 0.0 { acc / n } else { 1.0 }, open)
}

/// A person's town (a named person's home, a politician's).
fn town_of(v: &View<'_>, id: CharacterId) -> Option<u32> {
    v.town_of(id)
}

/// Whether a town is inside a jurisdiction.
fn town_in(world: &World, at: Jurisdiction, m: u32) -> bool {
    match at {
        Jurisdiction::Municipality { id } => id.0 == m,
        Jurisdiction::Region { id } => world
            .municipalities
            .get(m as usize)
            .is_some_and(|x| x.region == id),
        Jurisdiction::Nation => true,
    }
}

/// Every actor that could fill a role, best first; with a role key, a
/// role cast from a list of occupations in the order its draw gives.
fn candidates(
    v: &View<'_>,
    at: Jurisdiction,
    role: &ArcRoleDef,
    so_far: &[ArcCastEntry],
    key: Option<u64>,
) -> Vec<ArcActor> {
    let r = v.r;
    let world = r.world;
    let me = v.me();
    let taken = |a: &ArcActor| so_far.iter().any(|c| &c.actor == a);
    let area_of = |near: &Option<String>| -> Option<Vec<usize>> {
        let n = near.as_deref()?;
        match so_far.iter().find(|c| c.role == n)?.actor {
            ArcActor::Area { area } => Some(area.hoods(world)),
            _ => None,
        }
    };
    let mut out: Vec<ArcActor> = match &role.cast {
        ArcCast::Occupation {
            occupations,
            near,
            at: works_at,
        } => {
            let near = area_of(near);
            // A place role: someone whose own workplace it is comes first.
            let place = works_at
                .as_deref()
                .and_then(|n| so_far.iter().find(|c| c.role == n))
                .and_then(|c| match c.actor {
                    ArcActor::Place { id } => Some(id),
                    _ => None,
                });
            let mut people: Vec<(bool, bool, usize, i64, u32)> = v
                .pol
                .characters
                .people
                .iter()
                .filter(|c| Some(c.id) != me)
                .filter_map(|c| {
                    let n = c.named.as_deref()?;
                    let order = occupations.iter().position(|o| *o == n.occupation)?;
                    if !town_of(v, c.id).is_some_and(|m| town_in(world, at, m)) {
                        return None;
                    }
                    let elsewhere = place.is_some_and(|p| n.place != Some(p));
                    let far = near
                        .as_ref()
                        .is_some_and(|hs| !hs.contains(&(n.home as usize)));
                    let influence = r
                        .content
                        .occupation(&n.occupation)
                        .map_or(0, |o| (o.influence * 1000.0) as i64);
                    Some((elsewhere, far, order, -influence, c.id.0))
                })
                .collect();
            // Drawn (small notes 7): the place and the district stay hard
            // preferences; within them, weighted by list order and away
            // from people cast lately. Without a key, best first.
            let ids: Vec<u32> = match key {
                Some(k) => {
                    let p = &r.content.characters.casting;
                    let xs = people
                        .iter()
                        .map(|x| {
                            let recent = v.recent.contains(&CharacterId(x.4));
                            ((x.0, x.1), cast_weight(p, x.2, recent), x.4)
                        })
                        .collect();
                    draw_order(r.meta.seed, k, xs)
                }
                None => {
                    people.stable_sort();
                    people.into_iter().map(|x| x.4).collect()
                }
            };
            ids.into_iter()
                .map(|id| ArcActor::Person {
                    id: CharacterId(id),
                })
                .collect()
        }
        ArcCast::Post { power, party } => {
            use mandate_content::PartyRel;
            let mine = v
                .player()
                .and_then(|pl| v.pol.get(pl.politician))
                .and_then(|p| p.party);
            let party_of = |c: CharacterId| {
                v.pol
                    .characters
                    .get(c)
                    .and_then(|x| x.politician)
                    .and_then(|p| v.pol.get(p))
                    .and_then(|p| p.party)
            };
            let mut holders: Vec<CharacterId> = post_holders(v, at, *power)
                .into_iter()
                .filter(|c| Some(*c) != me)
                .collect();
            // A preference, never a filter: of the player's party first
            // (whoever thinks most of them), or of another first (whoever
            // thinks least); then the rest, in the constitution's order,
            // which is the order when no party is asked for.
            if let (Some(me), false) = (me, *party == PartyRel::Any) {
                let same = *party == PartyRel::Same;
                let mut ranked: Vec<(bool, i64, usize, CharacterId)> = holders
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let theirs = party_of(*c);
                        let fits = if same {
                            mine.is_some() && theirs == mine
                        } else {
                            theirs != mine
                        };
                        let o = f64::from(characters::opinion(v.pol, *c, me));
                        let sign = if same { -1.0 } else { 1.0 };
                        (!fits, (sign * o * 100.0) as i64, i, *c)
                    })
                    .collect();
                ranked.stable_sort();
                holders = ranked.into_iter().map(|x| x.3).collect();
            }
            holders
                .into_iter()
                .map(|id| ArcActor::Person { id })
                .collect()
        }
        // The town's named rival; in a campaign, whoever stands against
        // the player (the narrative's own rule; a town's matter).
        ArcCast::Rival => match at {
            Jurisdiction::Municipality { id } if v.town() == Some(id.0) => {
                crate::narrative::cast::candidates(v, &mandate_content::Cast::Rival, &[], None)
                    .into_iter()
                    .filter_map(|a| match a {
                        crate::narrative::Actor::Person { id } => Some(ArcActor::Person { id }),
                        _ => None,
                    })
                    .collect()
            }
            _ => Vec::new(),
        },
        // Whoever there the player owes most, the oldest debt first.
        ArcCast::Creditor => {
            let Some(me) = me else { return Vec::new() };
            let mut owed: Vec<(u32, SimDate, CharacterId)> = Vec::new();
            for f in v.pol.characters.favours.iter().filter(|f| f.debtor == me) {
                if !town_of(v, f.creditor).is_some_and(|m| town_in(world, at, m)) {
                    continue;
                }
                match owed.iter_mut().find(|x| x.2 == f.creditor) {
                    Some(x) => {
                        x.0 += u32::from(f.count);
                        x.1 = x.1.min(f.since);
                    }
                    None => owed.push((u32::from(f.count), f.since, f.creditor)),
                }
            }
            owed.stable_sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
            owed.into_iter()
                .map(|x| ArcActor::Person { id: x.2 })
                .collect()
        }
        // The town's power broker, as its character names them (a town's
        // matter; never the player).
        ArcCast::Broker => match at {
            Jurisdiction::Municipality { id } => v
                .pol
                .characters
                .towns
                .get(id.index())
                .and_then(|t| t.broker)
                .filter(|b| Some(*b) != me)
                .map(|id| ArcActor::Person { id })
                .into_iter()
                .collect(),
            _ => Vec::new(),
        },
        // Where a cast person works: the place their post sits, else
        // their own workplace; inside the jurisdiction.
        ArcCast::Workplace { of } => {
            let person = so_far
                .iter()
                .find(|c| &c.role == of)
                .and_then(|c| match c.actor {
                    ArcActor::Person { id } => Some(id),
                    _ => None,
                });
            let Some(ch) = person.and_then(|p| v.pol.characters.get(p)) else {
                return Vec::new();
            };
            let kind = ch
                .politician
                .and_then(|p| crate::politics::posts_of(v.pol, p).into_iter().next())
                .filter(|post| post.at() == at)
                .and_then(|post| crate::politics::workplace_of(v.pol, post));
            let own = ch.named.as_deref().and_then(|n| n.place);
            let mut places: Vec<(u8, u32)> = world
                .places
                .iter()
                .filter(|p| p.is_open() && town_in(world, at, p.municipality.0))
                .filter_map(|p| {
                    if kind == Some(p.kind) {
                        Some((0, p.id.0))
                    } else if own == Some(p.id) {
                        Some((1, p.id.0))
                    } else {
                        None
                    }
                })
                .collect();
            places.stable_sort();
            places
                .into_iter()
                .map(|p| ArcActor::Place {
                    id: crate::world::PlaceId(p.1),
                })
                .collect()
        }
        ArcCast::Area {
            pick,
            hazard,
            concern,
            place,
        } => {
            let env = r.environment();
            let worry = concern.as_deref().and_then(|k| r.content.concern_index(k));
            // The district of a cast place first, where one is named.
            let holds = place
                .as_deref()
                .and_then(|n| so_far.iter().find(|c| c.role == n))
                .and_then(|c| match c.actor {
                    ArcActor::Place { id } => world.places.get(id.index()).map(|p| p.neighborhood),
                    _ => None,
                });
            let mut areas: Vec<(bool, i64, i64, i64, Area)> = areas_below(world, at)
                .into_iter()
                .map(|a| {
                    let away_from = holds.is_some_and(|h| !a.hoods(world).contains(&h.index()));
                    let (x, y, z, a) = match pick {
                        // The largest share of homes the hazard damaged; where a
                        // strike fell evenly, where most people are away; then
                        // the most exposed.
                        AreaPick::MostExposed => {
                            let hoods = a.hoods(world);
                            let worst = hoods
                                .iter()
                                .filter_map(|h| env.damage(NeighborhoodId(*h as u32)))
                                .filter(|d| hazard.is_none_or(|k| hazard_kind(k) == d.hazard))
                                .map(|d| i64::from(d.damaged_pm))
                                .max()
                                .unwrap_or(0);
                            let exposure = hoods
                                .iter()
                                .filter_map(|h| {
                                    let e = env.exposure(NeighborhoodId(*h as u32))?;
                                    hazard.and_then(|k| e.of(hazard_kind(k))).map(i64::from)
                                })
                                .max()
                                .unwrap_or(0);
                            (-worst, -(away(r, a).0 as i64), -exposure, a)
                        }
                        AreaPick::LeastPleased => ((approval(r, a) * 1e6) as i64, 0, 0, a),
                        // Where the worry ranks highest, then is strongest.
                        AreaPick::MostWorried => {
                            let (place, level) = worried(r, a, worry);
                            (
                                place,
                                -(level * 1e6) as i64,
                                (approval(r, a) * 1e6) as i64,
                                a,
                            )
                        }
                        // The smallest share of homes standing empty.
                        AreaPick::Tightest => {
                            let vacancy =
                                crate::condition::homes_in(world, r.economy(), &a.hoods(world))
                                    .map_or(1.0, |(s, e)| e / s);
                            ((vacancy * 1e6) as i64, (approval(r, a) * 1e6) as i64, 0, a)
                        }
                        // The largest share of adults aged 65 and over.
                        AreaPick::Oldest => {
                            let pop = r.population();
                            let (old, adults) = a
                                .hoods(world)
                                .iter()
                                .filter_map(|h| pop.hoods.get(*h))
                                .flat_map(|h| h.cohorts.iter().enumerate())
                                .fold((0u64, 0u64), |(o, n), (ci, c)| {
                                    let old = crate::population::age_of(ci)
                                        == crate::population::AGE_BANDS - 1;
                                    (
                                        o + if old { u64::from(c.count) } else { 0 },
                                        n + u64::from(c.count),
                                    )
                                });
                            let share = if adults > 0 {
                                old as f64 / adults as f64
                            } else {
                                0.0
                            };
                            (-(share * 1e6) as i64, (approval(r, a) * 1e6) as i64, 0, a)
                        }
                        // Where the winner the count declared did worst
                        // (the seat's district first).
                        AreaPick::Contested => {
                            let shares = contested_shares(v, at);
                            let hoods = a.hoods(world);
                            let worst = shares
                                .iter()
                                .filter(|(h, _)| hoods.contains(&(*h as usize)))
                                .map(|(_, s)| f64::from(*s))
                                .fold(None, |b: Option<f64>, x| match b {
                                    Some(b) if b <= x => Some(b),
                                    _ => Some(x),
                                });
                            (
                                i64::from(worst.is_none()),
                                (worst.unwrap_or(1.0) * 1e6) as i64,
                                (approval(r, a) * 1e6) as i64,
                                a,
                            )
                        }
                        AreaPick::WorstKept => {
                            let (condition, open) = kept(r, a);
                            (
                                (condition * 1e6) as i64,
                                -open,
                                (approval(r, a) * 1e6) as i64,
                                a,
                            )
                        }
                    };
                    (away_from, x, y, z, a)
                })
                .collect();
            areas.stable_sort();
            areas
                .into_iter()
                .map(|x| ArcActor::Area { area: x.4 })
                .collect()
        }
        ArcCast::Place { kinds, near } => {
            let near = area_of(near);
            let mut places: Vec<(bool, usize, u32)> = world
                .places
                .iter()
                .filter(|p| p.is_open() && town_in(world, at, p.municipality.0))
                .filter_map(|p| {
                    let order = kinds.iter().position(|k| k == p.kind.key())?;
                    let far = near
                        .as_ref()
                        .is_some_and(|hs| !hs.contains(&p.neighborhood.index()));
                    Some((far, order, p.id.0))
                })
                .collect();
            places.stable_sort();
            places
                .into_iter()
                .map(|p| ArcActor::Place {
                    id: crate::world::PlaceId(p.2),
                })
                .collect()
        }
        ArcCast::Jurisdiction { pick } => match (pick, at) {
            (JurisdictionPick::Parent, Jurisdiction::Municipality { id }) => world
                .municipalities
                .get(id.index())
                .map(|m| ArcActor::Jurisdiction {
                    at: Jurisdiction::Region { id: m.region },
                })
                .into_iter()
                .collect(),
            (JurisdictionPick::Parent, Jurisdiction::Region { .. }) => {
                vec![ArcActor::Jurisdiction {
                    at: Jurisdiction::Nation,
                }]
            }
            (JurisdictionPick::Parent, Jurisdiction::Nation) => Vec::new(),
            // Another town of the region: one whose works waits for a firm
            // first (its bid is real), the investment gathered toward it,
            // then the most jobs, then the lowest id.
            (JurisdictionPick::Sibling, Jurisdiction::Municipality { id }) => {
                let econ = r.economy();
                let Some(region) = world.municipalities.get(id.index()).map(|m| m.region) else {
                    return Vec::new();
                };
                let mut towns: Vec<(u8, i64, i64, u32)> = world
                    .municipalities
                    .iter()
                    .filter(|m| m.region == region && m.id != id)
                    .map(|m| {
                        let share =
                            crate::economy::plants::pool_share(econ, r.content, world, m.id);
                        let jobs = econ.munis.get(m.id.index()).map_or(0.0, |x| x.total_jobs());
                        (
                            u8::from(share.is_none()),
                            -((share.unwrap_or(0.0) * 1000.0).round() as i64),
                            -(jobs.round() as i64),
                            m.id.0,
                        )
                    })
                    .collect();
                towns.stable_sort();
                towns
                    .into_iter()
                    .map(|t| ArcActor::Jurisdiction {
                        at: Jurisdiction::town(crate::world::MunicipalityId(t.3)),
                    })
                    .collect()
            }
            (JurisdictionPick::Sibling, _) => Vec::new(),
        },
        // A named plant in one of the states asked for: the furthest on in
        // its review first, then the most jobs, then the lowest id.
        ArcCast::Plant { status } => {
            use mandate_content::condition::PlantState as S;
            let econ = r.economy();
            let mut plants: Vec<(u8, i64, u32, crate::world::PlaceId)> = econ
                .plants
                .iter()
                .filter(|p| {
                    world
                        .places
                        .get(p.place.index())
                        .is_some_and(|pl| at.contains_hood(world, pl.neighborhood))
                })
                .filter_map(|p| {
                    let s = crate::condition::plant_state(&p.status);
                    let fits = if status.is_empty() {
                        s != S::Closed
                    } else {
                        status.contains(&s)
                    };
                    if !fits {
                        return None;
                    }
                    let rank = match s {
                        S::Threatened => 0,
                        S::ShortTime => 1,
                        S::Running => 2,
                        S::Closed => 3,
                    };
                    Some((rank, -(p.capacity.round() as i64), p.id.0, p.place))
                })
                .collect();
            plants.stable_sort();
            plants
                .into_iter()
                .map(|p| ArcActor::Place { id: p.3 })
                .collect()
        }
        // A works waiting for a firm: in the town gathered furthest toward
        // its works, then the lowest town id.
        ArcCast::Works => {
            let econ = r.economy();
            let mut towns: Vec<(i64, u32, crate::world::PlaceId)> = world
                .municipalities
                .iter()
                .filter(|m| match at {
                    Jurisdiction::Municipality { id } => m.id == id,
                    Jurisdiction::Region { id } => m.region == id,
                    Jurisdiction::Nation => true,
                })
                .filter_map(|m| {
                    let works = crate::economy::plants::waiting_works(econ, r.content, m.id)?;
                    let share = crate::economy::plants::pool_share(econ, r.content, world, m.id)
                        .unwrap_or(0.0);
                    Some((-((share * 1000.0).round() as i64), m.id.0, works.place))
                })
                .collect();
            towns.stable_sort();
            towns
                .into_iter()
                .map(|t| ArcActor::Place { id: t.2 })
                .collect()
        }
        // Whoever signed for the money missing from the accounts (the
        // latest open case there; finance's audit), never the player.
        ArcCast::Suspect => crate::finance::audit::case_at(r.finance(), r.content, at, r.date)
            .and_then(|c| c.signed)
            .and_then(|p| v.pol.get(p))
            .map(|p| p.character)
            .filter(|c| Some(*c) != me)
            .map(|id| ArcActor::Person { id })
            .into_iter()
            .collect(),
        // The works over whose old workings the ground gives way, in each
        // town of the jurisdiction (the environment's own reading).
        ArcCast::Workings => world
            .municipalities
            .iter()
            .filter(|m| town_in(world, at, m.id.0))
            .filter_map(|m| {
                crate::environment::workings(world, r.economy(), r.content, m.id, v.play_began())
            })
            .map(|w| ArcActor::Place { id: w.place })
            .collect(),
        // A candidate in the race a recount reads there.
        ArcCast::Contender { side } => {
            use mandate_content::arcs::ContenderSide;
            let Some(c) = v.content().constitutions.get(&v.r.meta.constitution) else {
                return Vec::new();
            };
            let player = v.player().map(|p| p.politician);
            crate::politics::recount::contenders(v.pol, c, at, v.date(), player)
                .map(|(d, ru, _)| match side {
                    ContenderSide::Declared => d,
                    ContenderSide::RunnerUp => ru,
                })
                .and_then(|p| v.pol.get(p))
                .map(|p| p.character)
                .filter(|c| Some(*c) != me)
                .map(|id| ArcActor::Person { id })
                .into_iter()
                .collect()
        }
        // The subject of a party secret there: soonest to come out first,
        // then the one whose story broke last.
        ArcCast::Accused => {
            let mut out: Vec<ArcActor> = Vec::new();
            for (p, _) in crate::condition::party_secrets(v, at, None, None, None) {
                if let Some(id) = v.pol.get(p).map(|p| p.character)
                    && Some(id) != me
                    && !out.contains(&ArcActor::Person { id })
                {
                    out.push(ArcActor::Person { id });
                }
            }
            out
        }
        // A colleague of a cast person, of a wing: the most ambitious
        // first.
        ArcCast::PartyColleague { of, wing } => {
            let Some(p) = so_far
                .iter()
                .find(|c| &c.role == of)
                .and_then(|c| match c.actor {
                    ArcActor::Person { id } => v.pol.characters.get(id),
                    _ => None,
                })
                .and_then(|c| c.politician)
            else {
                return Vec::new();
            };
            let mut group: Vec<(i64, u32, CharacterId)> = party_group(v, at, p, *wing)
                .into_iter()
                .filter_map(|id| v.pol.get(id))
                .map(|x| (-((x.ambition * 1000.0) as i64), x.id.0, x.character))
                .collect();
            group.stable_sort();
            group
                .into_iter()
                .map(|x| ArcActor::Person { id: x.2 })
                .collect()
        }
        // Not yet (`mandate_content::arcs::not_yet`): never raised.
        ArcCast::Subject => Vec::new(),
    };
    out.retain(|a| !taken(a));
    out
}

/// The winner's share per neighbourhood in the race a recount reads at a
/// jurisdiction (empty without one).
fn contested_shares(v: &View<'_>, at: Jurisdiction) -> Vec<(u32, f32)> {
    let Some(c) = v.content().constitutions.get(&v.r.meta.constitution) else {
        return Vec::new();
    };
    let player = v.player().map(|p| p.politician);
    crate::politics::recount::contenders(v.pol, c, at, v.date(), player)
        .map(|(.., res)| res.hood_winner_share.clone())
        .unwrap_or_default()
}

/// The party group of a politician at a jurisdiction: the holders of its
/// posts of their party, they and the player aside, each once; of their
/// wing (`same`), of another (`other`) or either, as each leans within the
/// group (`politics::lean_at`).
pub fn party_group(
    v: &View<'_>,
    at: Jurisdiction,
    of: crate::politics::PoliticianId,
    wing: mandate_content::arcs::WingRel,
) -> Vec<crate::politics::PoliticianId> {
    use mandate_content::arcs::WingRel;
    let Some(p) = v.pol.get(of) else {
        return Vec::new();
    };
    if p.party.is_none() {
        return Vec::new();
    }
    let theirs = crate::politics::lean_at(v.pol, at, of);
    let player = v.player().map(|pl| pl.politician);
    let mut out = Vec::new();
    for id in crate::politics::officials_at(v.pol, at) {
        if id == of || Some(id) == player || out.contains(&id) {
            continue;
        }
        let Some(x) = v.pol.get(id).filter(|x| x.party == p.party) else {
            continue;
        };
        let same = crate::politics::lean_at(v.pol, at, x.id) == theirs;
        let fits = match wing {
            WingRel::Any => true,
            WingRel::Same => same,
            WingRel::Other => !same,
        };
        if fits {
            out.push(id);
        }
    }
    out
}

/// The holders of posts at a jurisdiction whose constitution lists a
/// power: offices first, then seats, in the constitution's order.
fn post_holders(v: &View<'_>, at: Jurisdiction, power: Power) -> Vec<CharacterId> {
    let mut out = Vec::new();
    for id in power_holders(v, at, power) {
        if let Some(ch) = v.pol.get(id).map(|p| p.character)
            && !out.contains(&ch)
        {
            out.push(ch);
        }
    }
    out
}

/// The politicians who hold a post for a jurisdiction that lists a power
/// (the player included): offices first, then seats, each once.
pub fn power_holders(
    v: &View<'_>,
    at: Jurisdiction,
    power: Power,
) -> Vec<crate::politics::PoliticianId> {
    let pol = v.pol;
    let Some(c) = v.content().constitutions.get(&v.r.meta.constitution) else {
        return Vec::new();
    };
    let holders = pol
        .offices
        .iter()
        .filter(|o| o.at == at)
        .filter_map(|o| o.holder)
        .chain(crate::politics::officials_at(pol, at));
    let mut out = Vec::new();
    for id in holders {
        if crate::politics::holds_power_at(pol, c, id, power, at) && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Bind a template's roles at a jurisdiction, in order (a later role may
/// name an earlier one), each to its best candidate. `None` when a
/// required role cannot be filled.
pub fn cast(v: &View<'_>, at: Jurisdiction, def: &ArcDef) -> Option<Vec<ArcCastEntry>> {
    cast_keyed(v, at, def, None)
}

/// [`cast`] as the run `id` would be cast (small notes 7): a role cast
/// from a list of occupations is drawn, keyed on the run and the role
/// ([`crate::narrative::cast::draw_order`]), leaning toward the list's
/// order and away from people cast lately (`v.recent`).
pub fn cast_run(
    v: &View<'_>,
    at: Jurisdiction,
    def: &ArcDef,
    id: super::ArcId,
) -> Option<Vec<ArcCastEntry>> {
    let key = crate::narrative::cast::story_key("arc", id.0, &def.id);
    cast_keyed(v, at, def, Some(key))
}

fn cast_keyed(
    v: &View<'_>,
    at: Jurisdiction,
    def: &ArcDef,
    key: Option<u64>,
) -> Option<Vec<ArcCastEntry>> {
    let mut out: Vec<ArcCastEntry> = Vec::new();
    for role in &def.roles {
        let k = key.map(|k| crate::narrative::cast::role_key(k, &role.id));
        match candidates(v, at, role, &out, k).into_iter().next() {
            Some(actor) => out.push(ArcCastEntry {
                role: role.id.clone(),
                actor,
            }),
            None if role.optional => {}
            None => return None,
        }
    }
    Some(out)
}

/// The readings a run takes as it is raised: for each area role, its
/// unrepaired damage (`<role>.damage`) and homes damaged (`<role>.homes`);
/// for each town cast as a jurisdiction, the next plant's id
/// (`<role>.plants`: a plant of a higher id opened after it, as ids are
/// never reused).
pub fn base_readings(r: &Reads<'_>, cast: &[ArcCastEntry]) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for c in cast {
        match c.actor {
            ArcActor::Area { area } => {
                out.push((format!("{}.damage", c.role), damage(r, area, None)));
                out.push((format!("{}.homes", c.role), damaged_homes(r, area)));
            }
            ArcActor::Jurisdiction {
                at: Jurisdiction::Municipality { .. },
            } => {
                out.push((
                    format!("{}.plants", c.role),
                    r.economy().plants.len() as u64,
                ));
            }
            _ => {}
        }
    }
    out
}

/// A jurisdiction's name (the nation has none: the capital's region is
/// not it; an empty string).
pub fn jurisdiction_name(world: &World, at: Jurisdiction) -> String {
    match at {
        Jurisdiction::Municipality { id } => world
            .municipalities
            .get(id.index())
            .map(|m| m.name.clone())
            .unwrap_or_default(),
        Jurisdiction::Region { id } => world
            .regions
            .get(id.index())
            .map(|r| r.name.clone())
            .unwrap_or_default(),
        Jurisdiction::Nation => String::new(),
    }
}

/// An area's name.
pub fn area_name(world: &World, area: Area) -> String {
    match area {
        Area::Hood { id } => world
            .neighborhoods
            .get(id.index())
            .map(|h| h.name.clone())
            .unwrap_or_default(),
        Area::Constituency { id } => world
            .constituencies
            .get(id.index())
            .map(|c| c.number.to_string())
            .unwrap_or_default(),
        Area::In { at } => jurisdiction_name(world, at),
    }
}

/// A place's name: its own, else its neighbourhood's.
pub fn place_name(world: &World, id: crate::world::PlaceId) -> String {
    let Some(p) = world.places.get(id.index()) else {
        return String::new();
    };
    if !p.name.is_empty() {
        return p.name.clone();
    }
    world
        .neighborhoods
        .get(p.neighborhood.index())
        .map(|h| h.name.clone())
        .unwrap_or_default()
}

/// The cast's names by role (facts, never prose): a person's full name, an
/// area's, a place's, a jurisdiction's.
pub fn names(
    pol: &crate::politics::PoliticsState,
    world: &World,
    cast: &[ArcCastEntry],
) -> Vec<(String, String)> {
    cast.iter()
        .map(|c| {
            let name = match c.actor {
                ArcActor::Person { id } => characters::profile(pol, world, id)
                    .map(|p| p.full_name())
                    .unwrap_or_default(),
                ArcActor::Area { area } => area_name(world, area),
                ArcActor::Place { id } => place_name(world, id),
                ArcActor::Jurisdiction { at } => jurisdiction_name(world, at),
            };
            (c.role.clone(), name)
        })
        .collect()
}

/// Whether each optional role is cast (`<role>_cast`: `yes` or `no`), so
/// a line can name an optional person when there is one and say something
/// else when there is not (a Fluent select on `$<role>_cast`). A required
/// role is always cast, and has no such argument.
pub fn presence(def: &ArcDef, cast: &[ArcCastEntry]) -> Vec<(String, String)> {
    def.roles
        .iter()
        .filter(|r| r.optional)
        .map(|r| {
            let cast = cast.iter().any(|c| c.role == r.id);
            (
                format!("{}{}", r.id, PRESENCE_SUFFIX),
                if cast { "yes" } else { "no" }.to_string(),
            )
        })
        .collect()
}

/// [`presence`] by the run's template, when the content has it.
pub fn presence_of(
    content: &ContentBundle,
    template: &str,
    cast: &[ArcCastEntry],
) -> Vec<(String, String)> {
    content
        .arc(template)
        .map(|d| presence(d, cast))
        .unwrap_or_default()
}

/// A date's arguments: `<prefix>day` and `<prefix>month_key`.
fn date_args(prefix: &str, d: SimDate, out: &mut Args) {
    let c = d.calendar();
    out.insert(format!("{prefix}day"), c.day.to_string());
    out.insert(format!("{prefix}month_key"), format!("month-{}", c.month));
}

/// The dated facts of a run now (`COMMON_ARGS` less the names): the day
/// the matter began, weeks since, the clock's day.
pub fn dates(run: &ArcRun, today: SimDate) -> Args {
    let mut a = Args::new();
    date_args("", run.began, &mut a);
    a.insert("year".into(), run.began.calendar().year.to_string());
    let days = if today >= run.began {
        run.began.days_until(today)
    } else {
        0
    };
    a.insert("weeks".into(), (days / 7).to_string());
    if let Some(c) = run.clock {
        date_args("clock_", c, &mut a);
    }
    a
}

/// The facts recorded with a run's event: its dates and the readings of
/// its template's `facts` (conditions evaluated for their arguments), as
/// they are now. Names are resolved when the event is read.
pub fn facts(v: &View<'_>, def: &ArcDef, run: &ArcRun) -> Vec<(String, String)> {
    let mut a = dates(run, v.date());
    if let Some(held) = super::exchange::held(v.content(), run) {
        a.insert("held".into(), held.into());
    }
    let people = run.narrative_cast();
    let cx = super::step::context(v, run, &people);
    for f in &def.facts {
        let mut x = Args::new();
        if crate::condition::holds(&cx, f, &mut x) {
            a.extend(x);
        }
    }
    a.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn content() -> ContentBundle {
        let src = mandate_content::bundle::read_dir_sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),
        )
        .unwrap();
        mandate_content::load(&src).unwrap().0
    }

    fn person(role: &str, id: u32) -> ArcCastEntry {
        ArcCastEntry {
            role: role.into(),
            actor: ArcActor::Person {
                id: CharacterId(id),
            },
        }
    }

    /// An optional role says whether it is cast (`<role>_cast`), so a line
    /// can name the person when there is one and say something else when
    /// not; a required role never carries it.
    #[test]
    fn presence_says_which_optional_roles_are_cast() {
        let c = content();
        let favour = c.arc("arc.favour_debt").unwrap();
        let get = |cast: &[ArcCastEntry]| -> BTreeMap<String, String> {
            presence(favour, cast).into_iter().collect()
        };
        let with = get(&[person("creditor", 1), person("colleague", 2)]);
        assert_eq!(with.get("colleague_cast").map(String::as_str), Some("yes"));
        assert_eq!(with.get("other_cast").map(String::as_str), Some("no"));
        assert!(!with.contains_key("creditor_cast"), "{with:?}");
        let without = get(&[person("creditor", 1)]);
        assert_eq!(
            without.get("colleague_cast").map(String::as_str),
            Some("no")
        );
        // By the template's id, and nothing for one the content lacks.
        assert_eq!(
            presence_of(
                &c,
                "arc.favour_debt",
                &[person("creditor", 1), person("other", 3)]
            ),
            vec![
                ("colleague_cast".to_string(), "no".to_string()),
                ("other_cast".to_string(), "yes".to_string()),
            ]
        );
        assert!(presence_of(&c, "arc.nonesuch", &[]).is_empty());
    }
}
