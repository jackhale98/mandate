//! Environment dynamics (DEC-023): a seeded regional trajectory (warming,
//! drying, storminess), resource stocks, pollution, and hazard events.
//! Hazards strike towns; within a town they fall by neighbourhood exposure
//! (DEC-090 D8, `exposure`).

pub mod exposure;

pub use exposure::{HoodDamage, HoodExposure, HoodHazard, HoodHit, hood_hazard};

use crate::events::EventKind;
use crate::scheduler::{Effect, EffectQueue, Outs, Reads};
use crate::spine::{Cause, Causes, Link, Process, Shock};
use crate::state::WorldMeta;
use crate::world::{NeighborhoodId, World};
use mandate_content::{ContentBundle, SectorDriver};
use mandate_core::math::clamp;
use mandate_core::{SimDate, SimRng, Stream};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trajectory {
    /// °C per year.
    pub warming: f64,
    /// Change in water availability per year.
    pub drying: f64,
    /// Change in storm intensity multiplier per year.
    pub storminess: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RegionEnv {
    pub temp_anomaly: f64,
    /// Water availability (1.0 = baseline).
    pub water: f64,
    /// Remaining share of the initial mineral stock.
    pub mineral_stock: f64,
    pub timber_stock: f64,
    pub fish_stock: f64,
    pub pollution: f64,
    pub storm_multiplier: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HazardKind {
    Flood,
    Drought,
    Wildfire,
    Storm,
    Earthquake,
    /// The ground over old workings gives way (a sinkhole): keyed to a
    /// town's extraction history, not its terrain (`workings`).
    Subsidence,
}

/// A hazard the director held back (DEC-033 B: timing only). It strikes at
/// its drawn severity once the hold lifts, and at the latest
/// `director.chance.hazard_max_defer_days` after it was drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeferredHazard {
    pub municipality: u32,
    pub kind: HazardKind,
    pub severity: f64,
    pub drawn: mandate_core::SimDate,
    /// The event that logged the hold (the causal spine): what ends this
    /// hold links to it, so two holds over one town never cross. Absent in
    /// a hold from before the spine, and in the lab's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_event: Option<crate::events::EventId>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentState {
    pub trajectory: Trajectory,
    pub regions: Vec<RegionEnv>,
    pub disasters_total: u32,
    /// Hazards held by the director, waiting to strike.
    #[serde(default)]
    pub deferred: Vec<DeferredHazard>,
    /// Each neighbourhood's exposure, indexed by neighbourhood (DEC-090 D8):
    /// fixed for a run, derived as the world is generated (or, for an older
    /// save, when it is migrated). Empty: every neighbourhood alike.
    pub exposure: Vec<HoodExposure>,
    /// Neighbourhoods with homes damaged and not yet repaired, by
    /// neighbourhood id (ascending).
    pub hood_damage: Vec<HoodDamage>,
    /// Repairs running faster for a while (`Effect::Recovery`, DEC-109), in
    /// the order asked. Not written while there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repairs: Vec<RepairBoost>,
}

/// Damaged homes in a neighbourhood are repaired `factor` times as fast
/// until a day (someone put money or hands to it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairBoost {
    pub neighborhood: u32,
    pub factor: f64,
    pub until: SimDate,
}

/// The longest a repair boost lasts, and the most it multiplies the rate.
pub const REPAIR_BOOST_MAX_MONTHS: u16 = 36;
pub const REPAIR_BOOST_MAX_FACTOR: f64 = 4.0;

/// Repairs in a neighbourhood run `factor` times as fast for `months`
/// months from `today` (clamped; a factor of 1 or less asks for nothing).
/// The environment's own change: the applier of `Effect::Recovery`, and
/// the commands that ask for it outside the scheduler.
pub fn boost_repairs(
    env: &mut EnvironmentState,
    today: SimDate,
    neighborhood: u32,
    factor: f64,
    months: u16,
) {
    if !factor.is_finite() || factor <= 1.0 || months == 0 {
        return;
    }
    env.repairs.push(RepairBoost {
        neighborhood,
        factor: factor.min(REPAIR_BOOST_MAX_FACTOR),
        until: today.add_days(u32::from(months.min(REPAIR_BOOST_MAX_MONTHS)) * 30),
    });
}

/// The most an inspection cuts a region's pollution at once.
pub const ABATE_MAX: f64 = 0.5;

/// A region's pollution falls by `share` at once (an inspection made an
/// operator clean up, `Effect::Abate`); the monthly drift then brings it
/// back as industry keeps working. The environment's own change.
pub fn abate(env: &mut EnvironmentState, region: usize, share: f64) {
    if let Some(e) = env.regions.get_mut(region)
        && share.is_finite()
        && share > 0.0
    {
        e.pollution *= 1.0 - share.min(ABATE_MAX);
    }
}

/// Environment domain, daily: repairs other domains asked for.
pub fn effects(env: &mut EnvironmentState, r: &Reads<'_>, out: &mut Outs<'_>) {
    for q in out.take(|e| matches!(e, Effect::Recovery { .. })) {
        if let Effect::Recovery {
            neighborhood,
            factor,
            months,
        } = q.effect
        {
            boost_repairs(env, r.date, neighborhood, factor, months);
        }
    }
}

impl EnvironmentState {
    /// A neighbourhood's exposure (`None` before exposure is derived).
    pub fn exposure(&self, id: NeighborhoodId) -> Option<HoodExposure> {
        self.exposure.get(id.index()).copied()
    }

    /// A neighbourhood's unrepaired damage, if any.
    pub fn damage(&self, id: NeighborhoodId) -> Option<&HoodDamage> {
        self.hood_damage
            .binary_search_by_key(&id.0, |d| d.neighborhood)
            .ok()
            .and_then(|i| self.hood_damage.get(i))
    }

    /// Record a strike's damage in a neighbourhood (added to what is still
    /// unrepaired).
    fn record_damage(&mut self, neighborhood: u32, hazard: HazardKind, date: SimDate, damage: f64) {
        let pm = exposure::per_mille(damage);
        if pm == 0 {
            return;
        }
        match self
            .hood_damage
            .binary_search_by_key(&neighborhood, |d| d.neighborhood)
        {
            Ok(i) => {
                let d = &mut self.hood_damage[i];
                d.damaged_pm = d.damaged_pm.saturating_add(pm).min(1000);
                d.hazard = hazard;
                d.struck = date;
            }
            Err(i) => self.hood_damage.insert(
                i,
                HoodDamage {
                    neighborhood,
                    hazard,
                    struck: date,
                    damaged_pm: pm,
                },
            ),
        }
    }
}

pub fn init(
    world: &World,
    meta: &WorldMeta,
    content: &mandate_content::ContentBundle,
    rng: &mut SimRng,
) -> EnvironmentState {
    // A scenario's era fixes a trend instead of drawing it (no draw is made).
    let era = content
        .scenario_or_random(meta.params.scenario.as_deref())
        .era;
    let trajectory = Trajectory {
        warming: rng.range_f64(0.01, 0.045),
        drying: match era.drying {
            Some(v) => v,
            None => rng.normal(0.002, 0.004),
        },
        storminess: match era.storminess {
            Some(v) => v,
            None => rng.range_f64(0.0, 0.01),
        },
    };
    let regions = world
        .regions
        .iter()
        .map(|_| RegionEnv {
            temp_anomaly: 0.0,
            water: 1.0,
            mineral_stock: 1.0,
            timber_stock: 1.0,
            fish_stock: 1.0,
            pollution: 0.2,
            storm_multiplier: 1.0,
        })
        .collect();
    EnvironmentState {
        trajectory,
        regions,
        disasters_total: 0,
        deferred: Vec::new(),
        // Derived from the terrain by worldgen once the world exists.
        exposure: Vec::new(),
        hood_damage: Vec::new(),
        repairs: Vec::new(),
    }
}

/// Monthly drift of climate, stocks, and pollution; damaged homes are
/// repaired.
pub fn drift(env: &mut EnvironmentState, r: &Reads<'_>, _out: &mut Outs<'_>) {
    let rate = r.content.economy.hazards.repair_rate.clamp(0.0, 1.0);
    // A boost that has run out is gone; the strongest one left counts.
    env.repairs.retain(|b| b.until > r.date);
    for d in env.hood_damage.iter_mut() {
        let boost = env
            .repairs
            .iter()
            .filter(|b| b.neighborhood == d.neighborhood)
            .map(|b| b.factor)
            .fold(1.0, f64::max);
        let fixed = (f64::from(d.damaged_pm) * (rate * boost).min(1.0))
            .ceil()
            .max(1.0) as u16;
        d.damaged_pm = d.damaged_pm.saturating_sub(fixed);
    }
    env.hood_damage.retain(|d| d.damaged_pm > 0);
    let econ = r.economy();
    let t = env.trajectory.clone();
    let month = r.date.calendar().month;
    for (ri, reg) in r.world.regions.iter().enumerate() {
        let Some(e) = env.regions.get_mut(ri) else {
            continue;
        };
        e.temp_anomaly += t.warming / 12.0;
        let seasonal = if (6..=9).contains(&month) {
            -0.05
        } else {
            0.02
        };
        e.water = clamp(
            e.water - t.drying / 12.0 - e.temp_anomaly * 0.0004 + seasonal * 0.02,
            0.2,
            1.4,
        );
        e.storm_multiplier = clamp(e.storm_multiplier + t.storminess / 12.0, 0.5, 3.0);
        let (mut resource_jobs, mut industry) = (0.0, 0.0);
        for m in &reg.municipalities {
            if let Some(me) = econ.munis.get(m.index()) {
                let extraction = me.jobs_with(r.content, SectorDriver::Extraction);
                resource_jobs += extraction;
                industry += me.jobs_with(r.content, SectorDriver::Industrial) + extraction;
            }
        }
        let scale = 1.0 / 60_000.0;
        e.mineral_stock = clamp(e.mineral_stock - resource_jobs * scale * 0.002, 0.0, 1.0);
        e.timber_stock = clamp(
            e.timber_stock + 0.002 - resource_jobs * scale * 0.0015,
            0.0,
            1.0,
        );
        e.fish_stock = clamp(
            e.fish_stock + 0.004 * e.fish_stock * (1.0 - e.fish_stock)
                - resource_jobs * scale * 0.0005,
            0.05,
            1.0,
        );
        e.pollution = clamp(
            e.pollution * (1.0 - 0.004) + industry * scale * 0.002,
            0.0,
            3.0,
        );
    }
}

/// Monthly hazard events per municipality; consequences flow as effects.
pub fn hazards(env: &mut EnvironmentState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let month = r.date.calendar().month;
    if month == 7 {
        regional_droughts(env, r, out);
    }
    let summer = (6..=9).contains(&month);
    let stormy_season = matches!(month, 9..=12 | 1..=2);
    for (m, mu) in r.world.municipalities.iter().enumerate() {
        let g = &mu.geo;
        let Some(e) = env.regions.get(mu.region.index()) else {
            continue;
        };
        let fin = r.finance();
        let mods =
            crate::policy::mods_for(r.policy(), r.content, m as u32, &|id| fin.funded_share(id));
        let checks = [
            (HazardKind::Flood, 0.0035 * g.flood * e.storm_multiplier),
            // Droughts are regional; see `regional_droughts`.
            (
                HazardKind::Wildfire,
                if summer {
                    0.004 * g.wildfire * (1.0 + e.temp_anomaly) / e.water.max(0.3)
                } else {
                    0.0
                },
            ),
            (
                HazardKind::Storm,
                if stormy_season {
                    0.004 * g.storm * e.storm_multiplier
                } else {
                    0.0
                },
            ),
            (HazardKind::Earthquake, 0.0003 * g.seismic),
        ];
        // The ground over old workings: a keyed draw (never this
        // system's sequence, so no other strike moves), after the rest.
        let subsided = subsidence_roll(r, m as u32);
        for (kind, p) in checks {
            // The same sequential stream as ever (re-borrowed per check).
            let rng = out.rng.get(Stream::Environment);
            if !rng.chance(p) {
                continue;
            }
            let severity = rng.range_f64(0.2, 1.0);
            // The director's levers (DEC-033 B) apply to the player's town:
            // a held strike waits (timing only); under a thinner profile some
            // strikes miss. Neither draws from this stream.
            match director_lever(r, m as u32) {
                Lever::Hold => {
                    let hold = out.events.record(
                        r.date,
                        EventKind::DirectorIntervention {
                            lever: "hazard_held".into(),
                            municipality: m as u32,
                        },
                        [
                            Cause::Exogenous(Shock::Hazard),
                            Cause::Process(Process::Director),
                        ],
                    );
                    env.deferred.push(DeferredHazard {
                        municipality: m as u32,
                        kind,
                        severity,
                        drawn: r.date,
                        hold_event: Some(hold),
                    });
                    continue;
                }
                Lever::Miss => {
                    out.events.record(
                        r.date,
                        EventKind::DirectorIntervention {
                            lever: "hazard_averted".into(),
                            municipality: m as u32,
                        },
                        [
                            Cause::Exogenous(Shock::Hazard),
                            Cause::Process(Process::Director),
                        ],
                    );
                    continue;
                }
                Lever::None => {}
            }
            strike(env, r, out, m as u32, kind, severity, &mods, None);
        }
        if let Some(severity) = subsided {
            let kind = HazardKind::Subsidence;
            match director_lever(r, m as u32) {
                Lever::Hold => {
                    let hold = out.events.record(
                        r.date,
                        EventKind::DirectorIntervention {
                            lever: "hazard_held".into(),
                            municipality: m as u32,
                        },
                        [
                            Cause::Exogenous(Shock::Hazard),
                            Cause::Process(Process::Director),
                        ],
                    );
                    env.deferred.push(DeferredHazard {
                        municipality: m as u32,
                        kind,
                        severity,
                        drawn: r.date,
                        hold_event: Some(hold),
                    });
                }
                Lever::Miss => {
                    out.events.record(
                        r.date,
                        EventKind::DirectorIntervention {
                            lever: "hazard_averted".into(),
                            municipality: m as u32,
                        },
                        [
                            Cause::Exogenous(Shock::Hazard),
                            Cause::Process(Process::Director),
                        ],
                    );
                }
                Lever::None => strike(env, r, out, m as u32, kind, severity, &mods, None),
            }
        }
    }
    // Held hazards strike once the hold lifts, or at the latest after the
    // longest deferral the director may impose.
    let max = r.content.director.chance.hazard_max_defer_days;
    let due: Vec<DeferredHazard> = {
        let (due, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut env.deferred)
            .into_iter()
            .partition(|h| h.drawn.add_days(max) <= r.date || !held(r, h.municipality));
        env.deferred = keep;
        due
    };
    for h in due {
        // A thinner profile thins late strikes too; and the ground gives
        // way only over old workings (a works may have reopened since).
        let bare = h.kind == HazardKind::Subsidence && gives_way(r, h.municipality).is_none();
        if bare || missed(r, h.municipality) {
            out.events.record(
                r.date,
                EventKind::DirectorIntervention {
                    lever: "hazard_averted".into(),
                    municipality: h.municipality,
                },
                // This hold's own end (a town can have several).
                Causes::from(Cause::Process(Process::Director))
                    .and_event(h.hold_event, Link::Ended),
            );
            continue;
        }
        let fin = r.finance();
        let mods = crate::policy::mods_for(r.policy(), r.content, h.municipality, &|id| {
            fin.funded_share(id)
        });
        let late = out.events.record(
            r.date,
            EventKind::DirectorIntervention {
                lever: "hazard_struck_late".into(),
                municipality: h.municipality,
            },
            Causes::from(Cause::Process(Process::Director)).and_event(h.hold_event, Link::Ended),
        );
        strike(
            env,
            r,
            out,
            h.municipality,
            h.kind,
            h.severity,
            &mods,
            Some(late),
        );
    }
}

/// Keyed-draw tag of the subsidence roll (DEC-041).
const KEY_SUBSIDENCE: u64 = 0x5B51;

/// A town's old workings (its extraction history), as the environment
/// reads them for subsidence: its works dug into the ground (plants at a
/// place of a kind the registry drives by extraction).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Workings {
    /// Each closed extraction works counts whole, each open one
    /// `subsidence.open`, at most `subsidence.max_workings`.
    pub weight: f64,
    /// The works the ground gives way over: the most recently closed
    /// extraction works, else the largest open one.
    pub plant: crate::economy::plants::PlantId,
    pub place: crate::world::PlaceId,
    /// Its district: where a sinkhole falls.
    pub hood: NeighborhoodId,
}

/// A town's old workings, or `None` where it has no extraction works.
pub fn workings(
    world: &World,
    econ: &crate::economy::EconomyState,
    content: &ContentBundle,
    m: crate::world::MunicipalityId,
) -> Option<Workings> {
    let p = &content.economy.hazards.subsidence;
    let mut weight = 0.0;
    // (closed, when it closed or its size, id) of the works it falls over.
    let mut over: Option<((bool, i64, u32), Workings)> = None;
    for pl in crate::economy::plants::of_town(econ, m) {
        let Some(place) = world.places.get(pl.place.index()) else {
            continue;
        };
        // Works dug into the ground: a plant at a place whose kind the
        // registry drives by extraction (a mine or a quarry; a fishing
        // quay is a port).
        let dug = content
            .place_kind(place.kind.key())
            .is_some_and(|k| k.drivers.contains(&SectorDriver::Extraction));
        if !dug {
            continue;
        }
        let key = match pl.status {
            crate::economy::plants::PlantStatus::Closed { since, .. } => {
                weight += 1.0;
                (true, i64::from(since.0), pl.id.0)
            }
            _ => {
                weight += p.open.max(0.0);
                (false, pl.capacity.round() as i64, pl.id.0)
            }
        };
        if over.is_none_or(|(k, _)| key > k) {
            over = Some((
                key,
                Workings {
                    weight: 0.0,
                    plant: pl.id,
                    place: pl.place,
                    hood: place.neighborhood,
                },
            ));
        }
    }
    over.map(|(_, w)| Workings {
        weight: weight.min(p.max_workings.max(0.0)),
        ..w
    })
}

/// Where the ground over a town's old workings gives way: the district
/// over the works, where its workings weigh anything (a closed works, or
/// open ones where `subsidence.open` counts them).
fn gives_way(r: &Reads<'_>, m: u32) -> Option<NeighborhoodId> {
    workings(
        r.world,
        r.economy(),
        r.content,
        crate::world::MunicipalityId(m),
    )
    .filter(|w| w.weight > 0.0)
    .map(|w| w.hood)
}

/// This month's subsidence in a town, if any: its severity. A keyed draw
/// at `subsidence.chance` × its workings.
fn subsidence_roll(r: &Reads<'_>, m: u32) -> Option<f64> {
    let p = &r.content.economy.hazards.subsidence;
    if p.chance <= 0.0 {
        return None;
    }
    let w = workings(
        r.world,
        r.economy(),
        r.content,
        crate::world::MunicipalityId(m),
    )?
    .weight;
    if w <= 0.0 {
        return None;
    }
    let mut k = mandate_core::rng::keyed(
        r.meta.seed,
        Stream::Environment,
        &[KEY_SUBSIDENCE, r.date.0 as u64, m as u64],
    );
    k.chance(p.chance * w).then(|| k.range_f64(0.3, 1.0))
}

enum Lever {
    None,
    Hold,
    Miss,
}

/// The director holds hazards on this town now.
fn held(r: &Reads<'_>, m: u32) -> bool {
    r.narrative()
        .chance
        .hazard_hold
        .is_some_and(|(t, until)| t == m && r.date < until)
}

fn director_lever(r: &Reads<'_>, m: u32) -> Lever {
    if held(r, m) {
        return Lever::Hold;
    }
    if missed(r, m) {
        return Lever::Miss;
    }
    Lever::None
}

/// Under a thinner profile, does this strike on the town miss?
fn missed(r: &Reads<'_>, m: u32) -> bool {
    if let Some((t, keep)) = r.narrative().chance.hazard_keep
        && t == m
    {
        // Keyed by the director's stream (never this system's sequence).
        let mut k = mandate_core::rng::keyed(
            r.meta.seed,
            Stream::Director,
            &[crate::narrative::KEY_HAZARD_KEEP, r.date.0 as u64, m as u64],
        );
        if !k.chance(keep as f64) {
            return true;
        }
    }
    false
}

/// The struck town's bill for the homes a hazard damaged (DEC-115: luck
/// can tip a fragile treasury). Finance prices it: `fiscal.shock_per_damage`
/// × the share damaged × the storyteller's `shock_scale`, never past
/// `fiscal.shock_cap` of its budget.
fn bill(effects: &mut EffectQueue, municipality: u32, damage: f64, cause: Cause) {
    if damage > 0.0 {
        effects.push(
            Effect::Treasury {
                at: crate::world::Jurisdiction::town(crate::world::MunicipalityId(municipality)),
                change: crate::finance::TreasuryChange::Shock { damage },
            },
            cause,
        );
    }
}

/// A hazard strikes a municipality: the event and its consequences as
/// effects. Exogenous by design; `late` is the director's lever that moved
/// its date (the cause is still the hazard).
#[allow(clippy::too_many_arguments)]
fn strike(
    env: &mut EnvironmentState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    municipality: u32,
    kind: HazardKind,
    severity: f64,
    mods: &crate::policy::PolicyMods,
    late: Option<crate::events::EventId>,
) {
    // The ground gives way only over old workings (a planted strike may
    // name a town with none): nothing happens elsewhere.
    let over = match kind {
        HazardKind::Subsidence => match gives_way(r, municipality) {
            Some(h) => Some(h),
            None => return,
        },
        _ => None,
    };
    env.disasters_total += 1;
    let ev = out.events.record(
        r.date,
        EventKind::Disaster {
            municipality,
            hazard: kind,
            severity_pct: (severity * 100.0).round() as u32,
        },
        Causes::from(Cause::Exogenous(Shock::Hazard)).and_event(late, Link::Continues),
    );
    if severity > 0.7 {
        out.events.pin(ev);
    }
    let cause = Cause::caused_by(ev);
    match kind {
        HazardKind::Flood | HazardKind::Storm | HazardKind::Earthquake => {
            // Protective policies (flood defences) reduce the damage.
            let protection = match kind {
                HazardKind::Flood => mods.flood_protection,
                HazardKind::Storm => mods.storm_protection,
                _ => 0.0,
            };
            let damage = severity
                * if kind == HazardKind::Earthquake {
                    0.04
                } else {
                    0.02
                };
            // Shared by exposure: the flood-prone district takes most of a
            // flood; the town's total is the same as an even split.
            let town = fall(
                env,
                r,
                out,
                municipality,
                kind,
                damage,
                &|h| match kind {
                    HazardKind::Flood => mods.protection_at(mandate_content::HazardKey::Flood, h),
                    HazardKind::Storm => mods.protection_at(mandate_content::HazardKey::Storm, h),
                    _ => protection,
                },
                true,
                cause,
            );
            out.effects.push(
                Effect::HousingDamage {
                    municipality,
                    fraction: town,
                },
                cause,
            );
            bill(out.effects, municipality, town, cause);
            sector_shock(
                out.effects,
                r.content,
                SectorDriver::Visitor,
                municipality,
                1.0 - 0.4 * severity,
                6,
                cause,
            );
        }
        HazardKind::Subsidence => {
            // A street over the workings drops: the district over them
            // takes it all, and nobody leaves the town at once (those
            // whose homes went stay elsewhere for a while).
            let Some(hood) = over else { return };
            let params = &r.content.economy.hazards;
            let damage = (severity * params.subsidence.damage)
                .clamp(0.0, params.max_hood_damage.clamp(0.0, 1.0));
            let town = fall_on(env, r, out, municipality, hood, kind, damage, cause);
            out.effects.push(
                Effect::HousingDamage {
                    municipality,
                    fraction: town,
                },
                cause,
            );
            bill(out.effects, municipality, town, cause);
        }
        HazardKind::Drought => {
            // Felt evenly across the town.
            fall(env, r, out, municipality, kind, 0.0, &|_| 0.0, false, cause);
            sector_shock(
                out.effects,
                r.content,
                SectorDriver::LandBased,
                municipality,
                1.0 - 0.45 * severity,
                12,
                cause,
            );
        }
        HazardKind::Wildfire => {
            // The forest edge burns; those who lose homes stay elsewhere for
            // a while, none leave the town for good (as before).
            let town = fall(
                env,
                r,
                out,
                municipality,
                kind,
                severity * 0.008,
                &|h| mods.protection_at(mandate_content::HazardKey::Wildfire, h),
                false,
                cause,
            );
            out.effects.push(
                Effect::HousingDamage {
                    municipality,
                    fraction: town,
                },
                cause,
            );
            bill(out.effects, municipality, town, cause);
            sector_shock(
                out.effects,
                r.content,
                SectorDriver::Visitor,
                municipality,
                1.0 - 0.5 * severity,
                9,
                cause,
            );
            sector_shock(
                out.effects,
                r.content,
                SectorDriver::Extraction,
                municipality,
                1.0 - 0.3 * severity,
                12,
                cause,
            );
        }
    }
}

/// Each July, a drought may strike a whole region; drought-prone towns in it
/// lose farm output for a year. One event per region, at its capital.
fn regional_droughts(env: &mut EnvironmentState, r: &Reads<'_>, out: &mut Outs<'_>) {
    for (ri, reg) in r.world.regions.iter().enumerate() {
        let Some(e) = env.regions.get(ri) else {
            continue;
        };
        let n = reg.municipalities.len().max(1) as f64;
        let mean = reg
            .municipalities
            .iter()
            .map(|m| r.world.municipalities[m.index()].geo.drought)
            .sum::<f64>()
            / n;
        let rng = out.rng.get(Stream::Environment);
        if !rng.chance(0.06 * mean / e.water.max(0.3)) {
            continue;
        }
        let severity = rng.range_f64(0.3, 1.0);
        env.disasters_total += 1;
        let ev = out.events.record(
            r.date,
            EventKind::Disaster {
                municipality: reg.capital.0,
                hazard: HazardKind::Drought,
                severity_pct: (severity * 100.0).round() as u32,
            },
            Cause::Exogenous(Shock::Hazard),
        );
        if severity > 0.7 {
            out.events.pin(ev);
        }
        for m in &reg.municipalities {
            let g = &r.world.municipalities[m.index()].geo;
            if g.drought >= 0.25 {
                fall(
                    env,
                    r,
                    out,
                    m.0,
                    HazardKind::Drought,
                    0.0,
                    &|_| 0.0,
                    false,
                    Cause::caused_by(ev),
                );
                sector_shock(
                    out.effects,
                    r.content,
                    SectorDriver::LandBased,
                    m.0,
                    1.0 - 0.45 * severity * g.drought.min(1.0),
                    12,
                    Cause::caused_by(ev),
                );
            }
        }
    }
}

/// Where a strike falls in a town (DEC-090 D8): its damage (before
/// protection) shared by neighbourhood exposure, the footprint recorded, and
/// each neighbourhood's share sent to the population (`HoodDisaster`: who
/// leaves for good if `leaves`, who stays elsewhere for a while, how hard it
/// was hit). Returns the town's damage, a share of its homes.
#[allow(clippy::too_many_arguments)]
fn fall(
    env: &mut EnvironmentState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    municipality: u32,
    kind: HazardKind,
    damage: f64,
    protection: &dyn Fn(u32) -> f64,
    leaves: bool,
    cause: Cause,
) -> f64 {
    let params = &r.content.economy.hazards;
    let pop = r.population();
    let residents = |h: usize| pop.hood_total(h);
    // Protection: the town's policies, plus a neighbourhood's own (an
    // `area` clause of a family bill, DEC-092).
    let hits = exposure::split(
        r.world,
        &env.exposure,
        &residents,
        municipality,
        kind,
        damage,
        protection,
        params,
    );
    let mut town = 0.0;
    for hit in &hits {
        town += hit.share * hit.damage;
        env.record_damage(hit.neighborhood, kind, r.date, hit.damage);
        out.effects.push(
            Effect::HoodDisaster {
                neighborhood: hit.neighborhood,
                relative: hit.relative,
                leave: if leaves {
                    hit.damage * params.leave_share.clamp(0.0, 1.0)
                } else {
                    0.0
                },
                temporary: hit.damage * params.temporary_share.clamp(0.0, 1.0),
            },
            cause,
        );
    }
    town
}

/// A strike that falls on one neighbourhood of a town (subsidence over its
/// workings): `damage` of its homes, felt there `1 / its share` times as
/// hard as the town's average (at most `max_relative`) and nowhere else;
/// nobody leaves for good. Returns the town's damage, a share of its homes.
#[allow(clippy::too_many_arguments)]
fn fall_on(
    env: &mut EnvironmentState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    municipality: u32,
    hood: NeighborhoodId,
    kind: HazardKind,
    damage: f64,
    cause: Cause,
) -> f64 {
    let params = &r.content.economy.hazards;
    let pop = r.population();
    let Some(mu) = r.world.municipalities.get(municipality as usize) else {
        return 0.0;
    };
    let total: u64 = mu
        .neighborhoods
        .iter()
        .map(|h| pop.hood_total(h.index()))
        .sum();
    let share = if total > 0 {
        pop.hood_total(hood.index()) as f64 / total as f64
    } else {
        1.0 / mu.neighborhoods.len().max(1) as f64
    };
    if share <= 0.0 {
        return 0.0;
    }
    env.record_damage(hood.0, kind, r.date, damage);
    for h in &mu.neighborhoods {
        let here = *h == hood;
        out.effects.push(
            Effect::HoodDisaster {
                neighborhood: h.0,
                relative: if here {
                    (1.0 / share).min(params.max_relative.max(1.0))
                } else {
                    0.0
                },
                leave: 0.0,
                temporary: if here {
                    damage * params.temporary_share.clamp(0.0, 1.0)
                } else {
                    0.0
                },
            },
            cause,
        );
    }
    share * damage
}

/// Shock every sector with a driver in a municipality (economy applies).
fn sector_shock(
    effects: &mut EffectQueue,
    content: &ContentBundle,
    driver: SectorDriver,
    municipality: u32,
    factor: f64,
    months: u16,
    cause: Cause,
) {
    for (_, def) in content.sectors_with(driver) {
        effects.push(
            Effect::SectorShock {
                municipality,
                sector: def.id.clone(),
                factor,
                months,
            },
            cause,
        );
    }
}
