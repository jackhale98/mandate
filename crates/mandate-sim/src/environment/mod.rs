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
use mandate_core::math::PortableFloat;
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
    /// A spell of heat: forecast days ahead, no damage to homes; its cost
    /// falls on the oldest residents (`heat`).
    Heatwave,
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
    /// Spells of heat (STAGED_ARCS §8 item 6), at most one a town:
    /// forecast, on, or over within [`HEAT_OVER_DAYS`], by town
    /// (ascending). Not written while there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heat: Vec<HeatSpell>,
    /// The last drought each town felt (small notes 6), by town
    /// (ascending), kept [`DROUGHT_KEPT_DAYS`]: a drought damages no homes,
    /// so it leaves no footprint for a story to read. Not written while
    /// there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub droughts: Vec<DroughtMark>,
}

/// How long a town's last drought is kept (two years: the recovery
/// crisis's own reach).
pub const DROUGHT_KEPT_DAYS: u32 = 730;

/// A drought a town felt: the day, and its event (the region's, at its
/// capital, for a regional one).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DroughtMark {
    pub municipality: u32,
    pub struck: SimDate,
    pub event: crate::events::EventId,
}

/// A spell of heat in a town: forecast on `forecast`, on from `begins`
/// until `ends`, and the care given against it (a share of its toll
/// spared). As it ends the environment counts its toll (`deaths`) and
/// asks the population to take it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeatSpell {
    pub municipality: u32,
    pub forecast: SimDate,
    pub begins: SimDate,
    pub ends: SimDate,
    pub severity: f64,
    /// Care given against it so far (0..`heatwave.max_care`).
    #[serde(default)]
    pub care: f64,
    /// Residents aged 65 and over it killed, once it is over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deaths: Option<u32>,
    /// The forecast's event (what its beginning continues).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<crate::events::EventId>,
    /// The event of its beginning (the disaster; what its toll is caused
    /// by).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub struck: Option<crate::events::EventId>,
}

/// Where a spell of heat stands on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatPhase {
    Forecast,
    On,
    Over,
}

impl HeatSpell {
    pub fn phase(&self, today: SimDate) -> HeatPhase {
        if today < self.begins {
            HeatPhase::Forecast
        } else if today < self.ends {
            HeatPhase::On
        } else {
            HeatPhase::Over
        }
    }
    /// Its length in days.
    pub fn days(&self) -> u32 {
        self.begins.days_until(self.ends)
    }
}

/// Days a spell of heat is kept once over (what a story reads of it).
pub const HEAT_OVER_DAYS: u32 = 60;

/// The most of a town's 65s and over one spell can take.
pub const HEAT_MAX_TOLL: f64 = 0.05;

/// A town's spell of heat, if it has one.
pub fn heat_in(env: &EnvironmentState, municipality: u32) -> Option<&HeatSpell> {
    env.heat
        .binary_search_by_key(&municipality, |h| h.municipality)
        .ok()
        .and_then(|i| env.heat.get(i))
}

/// Care against a town's spell of heat, forecast or on (a hall opened as
/// a cool room, people checked on): `share` more of its toll spared, up to
/// `heatwave.max_care`. The environment's own change: the applier of
/// `Effect::HeatCare`, and of the commands that ask for it.
pub fn give_care(
    env: &mut EnvironmentState,
    content: &ContentBundle,
    today: SimDate,
    municipality: u32,
    share: f64,
) {
    let max = content.economy.hazards.heatwave.max_care.clamp(0.0, 1.0);
    if let Ok(i) = env
        .heat
        .binary_search_by_key(&municipality, |h| h.municipality)
        && let Some(h) = env.heat.get_mut(i)
        && h.phase(today) != HeatPhase::Over
        && share.is_finite()
        && share > 0.0
    {
        h.care = (h.care + share).pmin(max);
    }
}

/// A town's residents aged 65 and over, where they live now.
pub fn old_residents(
    world: &World,
    pop: &crate::population::PopulationState,
    m: crate::world::MunicipalityId,
) -> u64 {
    let Some(mu) = world.municipalities.get(m.index()) else {
        return 0;
    };
    mu.neighborhoods
        .iter()
        .filter_map(|h| pop.hoods.get(h.index()))
        .flat_map(|h| h.cohorts.iter().enumerate())
        .filter(|(ci, _)| crate::population::age_of(*ci) == crate::population::AGE_BANDS - 1)
        .map(|(_, c)| u64::from(c.count))
        .sum()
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
        factor: factor.pmin(REPAIR_BOOST_MAX_FACTOR),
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
        e.pollution *= 1.0 - share.pmin(ABATE_MAX);
    }
}

/// Environment domain, daily: repairs and care other domains asked for;
/// spells of heat begin and end.
pub fn effects(env: &mut EnvironmentState, r: &Reads<'_>, out: &mut Outs<'_>) {
    for q in out.take(|e| matches!(e, Effect::Recovery { .. } | Effect::HeatCare { .. })) {
        match q.effect {
            Effect::Recovery {
                neighborhood,
                factor,
                months,
            } => boost_repairs(env, r.date, neighborhood, factor, months),
            Effect::HeatCare {
                municipality,
                share,
            } => give_care(env, r.content, r.date, municipality, share),
            _ => {}
        }
    }
    heat_daily(env, r, out);
}

/// A spell of heat begins (the disaster), and as it ends its toll is
/// counted and the population asked to take it: `heatwave.toll` × its
/// severity × its days × (1 − the care given) × (1 + `shortfall` × the
/// town's care shortfall) of its 65s and over. One long over is dropped.
fn heat_daily(env: &mut EnvironmentState, r: &Reads<'_>, out: &mut Outs<'_>) {
    if env.heat.is_empty() {
        return;
    }
    let today = r.date;
    let p = &r.content.economy.hazards.heatwave;
    env.heat
        .retain(|h| h.deaths.is_none() || h.ends.add_days(HEAT_OVER_DAYS) > today);
    let mut struck = 0;
    for h in env.heat.iter_mut() {
        if h.struck.is_none() && h.begins <= today {
            let ev = out.events.record(
                today,
                EventKind::Disaster {
                    municipality: h.municipality,
                    hazard: HazardKind::Heatwave,
                    severity_pct: (h.severity * 100.0).round() as u32,
                },
                Causes::from(Cause::Exogenous(Shock::Hazard)).and_event(h.event, Link::Continues),
            );
            if h.severity > 0.7 {
                out.events.pin(ev);
            }
            h.struck = Some(ev);
            struck += 1;
        }
        if h.deaths.is_none() && h.ends <= today {
            let m = crate::world::MunicipalityId(h.municipality);
            let old = old_residents(r.world, r.population(), m);
            let shortfall =
                crate::concerns::indicator(r, m.index(), mandate_content::Indicator::CareShortfall)
                    .pmax(0.0);
            let care = h.care.clamp(0.0, p.max_care.clamp(0.0, 1.0));
            let share = (p.toll.pmax(0.0)
                * h.severity
                * f64::from(h.days())
                * (1.0 - care)
                * (1.0 + p.shortfall.pmax(0.0) * shortfall))
                .clamp(0.0, HEAT_MAX_TOLL);
            h.deaths = Some((old as f64 * share).round() as u32);
            if share > 0.0 {
                let cause = match h.struck {
                    Some(ev) => Cause::caused_by(ev),
                    None => Cause::Exogenous(Shock::Hazard),
                };
                out.effects.push(
                    Effect::HeatToll {
                        municipality: h.municipality,
                        share,
                    },
                    cause,
                );
            }
        }
    }
    env.disasters_total += struck;
}

impl EnvironmentState {
    /// A neighbourhood's exposure (`None` before exposure is derived).
    pub fn exposure(&self, id: NeighborhoodId) -> Option<HoodExposure> {
        self.exposure.get(id.index()).copied()
    }

    /// The last drought a town felt, if it is still kept.
    pub fn drought(&self, municipality: u32) -> Option<&DroughtMark> {
        self.droughts
            .binary_search_by_key(&municipality, |d| d.municipality)
            .ok()
            .and_then(|i| self.droughts.get(i))
    }

    /// Record that a town felt a drought (the latest replaces the last).
    fn record_drought(
        &mut self,
        municipality: u32,
        struck: SimDate,
        event: crate::events::EventId,
    ) {
        let mark = DroughtMark {
            municipality,
            struck,
            event,
        };
        match self
            .droughts
            .binary_search_by_key(&municipality, |d| d.municipality)
        {
            Ok(i) => self.droughts[i] = mark,
            Err(i) => self.droughts.insert(i, mark),
        }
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
        heat: Vec::new(),
        droughts: Vec::new(),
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
            .fold(1.0, f64::pmax);
        let fixed = (f64::from(d.damaged_pm) * (rate * boost).pmin(1.0))
            .ceil()
            .pmax(1.0) as u16;
        d.damaged_pm = d.damaged_pm.saturating_sub(fixed);
    }
    env.hood_damage.retain(|d| d.damaged_pm > 0);
    env.droughts
        .retain(|d| d.struck > r.date || d.struck.days_until(r.date) < DROUGHT_KEPT_DAYS);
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
        // Each stock is drawn down by the jobs of the industries that name
        // it (DEC-110 I8): the pits and wells take the minerals, the crews
        // the timber, the boats the fish.
        let (mut stock_jobs, mut industry) = ([0.0; 3], 0.0);
        for m in &reg.municipalities {
            if let Some(me) = econ.munis.get(m.index()) {
                let extraction = me.jobs_with(r.content, SectorDriver::Extraction);
                for (a, b) in stock_jobs
                    .iter_mut()
                    .zip(crate::economy::industries::stock_jobs(me, r.content))
                {
                    *a += b;
                }
                industry += me.jobs_with(r.content, SectorDriver::Industrial) + extraction;
            }
        }
        let [mineral_jobs, timber_jobs, fish_jobs] = stock_jobs;
        let scale = 1.0 / 60_000.0;
        e.mineral_stock = clamp(e.mineral_stock - mineral_jobs * scale * 0.002, 0.0, 1.0);
        e.timber_stock = clamp(
            e.timber_stock + 0.002 - timber_jobs * scale * 0.0015,
            0.0,
            1.0,
        );
        e.fish_stock = clamp(
            e.fish_stock + 0.004 * e.fish_stock * (1.0 - e.fish_stock) - fish_jobs * scale * 0.0005,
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
        let mods = crate::policy::mods_for(r.policy(), r.content, r.world, m as u32, &|id| {
            fin.funded_share(id)
        });
        let checks = [
            (HazardKind::Flood, 0.0035 * g.flood * e.storm_multiplier),
            // Droughts are regional; see `regional_droughts`.
            (
                HazardKind::Wildfire,
                if summer {
                    0.004 * g.wildfire * (1.0 + e.temp_anomaly) / e.water.pmax(0.3)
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
        // The sequential stream draws as ever (each check, then a hit's
        // severity); the ground over old workings is a keyed draw (never
        // this system's sequence, so no other strike moves), after the rest.
        let mut drawn: Vec<(HazardKind, f64)> = Vec::new();
        for (kind, p) in checks {
            // The same sequential stream as ever (re-borrowed per check).
            let rng = out.rng.get(Stream::Environment);
            if rng.chance(p) {
                drawn.push((kind, rng.range_f64(0.2, 1.0)));
            }
        }
        if let Some(severity) = subsidence_roll(r, m as u32) {
            drawn.push((HazardKind::Subsidence, severity));
        }
        let busy = heat_in(env, m as u32).is_some_and(|h| h.phase(r.date) != HeatPhase::Over);
        if let Some(severity) = heat_roll(r, m as u32, e.temp_anomaly, busy) {
            drawn.push((HazardKind::Heatwave, severity));
        }
        for (kind, severity) in drawn {
            // Heat is forecast weeks ahead, as weather is, and never held
            // or missed (as a region's drought is not): whether a town has
            // a spell then depends on nothing the director timed.
            if kind == HazardKind::Heatwave {
                strike(env, r, out, m as u32, kind, severity, &mods, None);
                continue;
            }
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
        let mods = crate::policy::mods_for(r.policy(), r.content, r.world, h.municipality, &|id| {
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
/// place of a kind the registry drives by extraction) that closed before
/// play began. History: nothing done in play (a closure, the director's
/// timing) changes whether the ground over them gives way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Workings {
    /// The works closed before play began, at most
    /// `subsidence.max_workings`.
    pub weight: f64,
    /// The works the ground gives way over: the most recently closed.
    pub plant: crate::economy::plants::PlantId,
    pub place: crate::world::PlaceId,
    /// Its district: where a sinkhole falls.
    pub hood: NeighborhoodId,
}

/// When play began: the end of the history warm-up (DEC-022).
pub fn play_began(meta: &WorldMeta, content: &ContentBundle) -> SimDate {
    meta.start_date
        .add_days(content.tuning.burn_in_years as u32 * mandate_core::time::DAYS_PER_YEAR)
}

/// A town's old workings, or `None` where none closed before `began`
/// (when play began).
pub fn workings(
    world: &World,
    econ: &crate::economy::EconomyState,
    content: &ContentBundle,
    m: crate::world::MunicipalityId,
    began: SimDate,
) -> Option<Workings> {
    let p = &content.economy.hazards.subsidence;
    let mut weight = 0.0f64;
    // (when it closed, id) of the works it falls over.
    let mut over: Option<((u32, u32), Workings)> = None;
    for pl in crate::economy::plants::of_town(econ, m) {
        let crate::economy::plants::PlantStatus::Closed { since, .. } = pl.status else {
            continue;
        };
        if since >= began {
            continue;
        }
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
        weight += 1.0;
        let key = (since.0, pl.id.0);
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
        weight: weight.pmin(p.max_workings.pmax(0.0)),
        ..w
    })
}

/// Where the ground over a town's old workings gives way: the district
/// over the most recently closed works.
fn gives_way(r: &Reads<'_>, m: u32) -> Option<NeighborhoodId> {
    workings(
        r.world,
        r.economy(),
        r.content,
        crate::world::MunicipalityId(m),
        play_began(r.meta, r.content),
    )
    .filter(|w| w.weight > 0.0)
    .map(|w| w.hood)
}

/// This month's subsidence in a town, if any: its severity. A keyed draw
/// at `subsidence.chance` × its workings.
fn subsidence_roll(r: &Reads<'_>, m: u32) -> Option<f64> {
    let p = &r.content.economy.hazards.subsidence;
    // The galleries of works closed in the history give way in play: the
    // history is what makes the workings, never a run of sinkholes.
    let began = play_began(r.meta, r.content);
    if p.chance <= 0.0 || r.date < began {
        return None;
    }
    let w = workings(
        r.world,
        r.economy(),
        r.content,
        crate::world::MunicipalityId(m),
        began,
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

/// Keyed-draw tags of the heat roll and a spell's span (DEC-041).
const KEY_HEAT: u64 = 0x5B52;
const KEY_HEAT_SPAN: u64 = 0x5B53;

/// This month's spell of heat in a town, if one is forecast: its severity.
/// A keyed draw in the summer months, in play only (the history is as it
/// was), at `heatwave.chance` × (1 + `warmth` × the region's warming) ×
/// (½ + the town's dryness), and never while the town has a spell
/// forecast or on.
fn heat_roll(r: &Reads<'_>, m: u32, warming: f64, busy: bool) -> Option<f64> {
    let p = &r.content.economy.hazards.heatwave;
    let month = r.date.calendar().month;
    if busy
        || p.chance <= 0.0
        || !p.months.contains(&month)
        || r.date < play_began(r.meta, r.content)
    {
        return None;
    }
    let g = &r.world.municipalities.get(m as usize)?.geo;
    let chance =
        p.chance * (1.0 + p.warmth * warming).pmax(0.0) * (0.5 + g.drought.clamp(0.0, 1.0));
    let mut k = mandate_core::rng::keyed(
        r.meta.seed,
        Stream::Environment,
        &[KEY_HEAT, r.date.0 as u64, m as u64],
    );
    k.chance(chance).then(|| k.range_f64(0.3, 1.0))
}

/// A spell of heat is forecast for a town: its span drawn by key, the
/// forecast recorded (`late`: the director's lever that moved its date).
/// A town with a spell forecast or on gets no second one.
fn forecast(
    env: &mut EnvironmentState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    municipality: u32,
    severity: f64,
    late: Option<crate::events::EventId>,
) {
    let today = r.date;
    if heat_in(env, municipality).is_some_and(|h| h.phase(today) != HeatPhase::Over) {
        return;
    }
    let p = &r.content.economy.hazards.heatwave;
    let mut k = mandate_core::rng::keyed(
        r.meta.seed,
        Stream::Environment,
        &[KEY_HEAT_SPAN, today.0 as u64, municipality as u64],
    );
    let span = |k: &mut SimRng, [a, b]: [u32; 2]| {
        let (a, b) = (a.min(b), a.max(b));
        k.range_i64(i64::from(a), i64::from(b)).max(0) as u32
    };
    let lead = span(&mut k, p.lead_days).max(1);
    let days = span(&mut k, p.days).max(1);
    let begins = today.add_days(lead);
    let ev = out.events.record(
        today,
        EventKind::HeatForecast {
            municipality,
            severity_pct: (severity * 100.0).round() as u32,
            begins: begins.0,
            days,
        },
        Causes::from(Cause::Exogenous(Shock::Hazard)).and_event(late, Link::Continues),
    );
    let spell = HeatSpell {
        municipality,
        forecast: today,
        begins,
        ends: begins.add_days(days),
        severity,
        care: 0.0,
        deaths: None,
        event: Some(ev),
        struck: None,
    };
    match env
        .heat
        .binary_search_by_key(&municipality, |h| h.municipality)
    {
        Ok(i) => env.heat[i] = spell,
        Err(i) => env.heat.insert(i, spell),
    }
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
    // Heat is forecast first: it strikes when it begins (`heat_daily`).
    if kind == HazardKind::Heatwave {
        forecast(env, r, out, municipality, severity, late);
        return;
    }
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
        // Forecast above; never here.
        HazardKind::Heatwave => {}
        HazardKind::Drought => {
            // Felt evenly across the town.
            env.record_drought(municipality, r.date, ev);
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
        if !rng.chance(0.06 * mean / e.water.pmax(0.3)) {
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
                env.record_drought(m.0, r.date, ev);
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
                    1.0 - 0.45 * severity * g.drought.pmin(1.0),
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
                    (1.0 / share).pmin(params.max_relative.pmax(1.0))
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
