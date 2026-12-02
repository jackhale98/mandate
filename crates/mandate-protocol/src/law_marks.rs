//! Laws you can see in the street (M6 checklist, "The player's impact",
//! item 3, "make it visible"): the marks a town's laws leave on its
//! neighbourhoods, for the town view's dress pass, beside a disaster's scar
//! (`crate::scars`). Read-only: it reads the laws in force, their works and
//! the money behind them, decides nothing, and writes nothing.
//!
//! A mark is drawn from what the simulation keeps, never from the vote
//! alone, so it comes and goes with the state:
//!
//! - **works** (DEC-099; every family whose option builds one: a park, a
//!   community centre, a flood wall, market stalls, an incubator, berths):
//!   the project's own stage, where it stands. A site behind hoarding while
//!   it is built; a plaque once open; a stalled site, then an abandoned one,
//!   when the money or the law goes.
//! - **homes** (a `housing_supply` mechanism: affordable homes, a rebuild):
//!   building sites while the programme is delivering (in force, funded and
//!   ramped up: the homes a year it adds now), where it delivers them
//!   (DEC-116), more sites for more homes.
//! - **rent** (a `rent_cap` mechanism: rent relief's freeze): a notice to
//!   tenants on doors while the cap is in force.
//! - **grants** (a `sector_subsidy` of a sector whose workplaces face the
//!   street, local services or visitors: small business grants): a shop
//!   front dressed to trade while the subsidy is paid.
//! - **kept** (a `service` mechanism on the environment line, from a law
//!   that builds no works: parks spending, clean air): planters on the
//!   neighbourhood's green while the money flows.
//!
//! Only laws enacted since play began leave a mark: the street the player
//! first walks is the town's baseline, laws of the years before included.
//!
//! Where: a works stands at its site (its place, else a green spot of its
//! neighbourhood); every other mark falls on the law's area (an option's
//! `area` clause) and, with no area, on the neighbourhoods its mechanism
//! reaches: the whole town for a rent cap or a service, the districts whose
//! workplaces the subsidised sector leans to for grants. A homes programme
//! shows where the economy builds its homes (DEC-116, housing by
//! neighbourhood): its area, else where the town's programmes with no area
//! went last month (where builders would build: stock, land, local
//! vacancy and zoning), in each neighbourhood given at least half a site's
//! homes a year, else the one given most. The client turns
//! a count of building sites, doors or shop fronts into plots and doorsteps
//! of the plan, as it does a flood's marks.
//!
//! Laws with nothing physical to show leave no mark: transfers (the hardship
//! fund), taxes and levies, wage floors, the safety, health, transport and
//! social service lines, zoning (its building already shows as the town's
//! building sites), and subsidies to works and farms (the plant shows its
//! own state).

use crate::upkeep::FaultSpotView;
use mandate_content::faults::SpotKind;
use mandate_content::{BudgetCategory, MechanismDef, SectorDriver};
use mandate_sim::Engine;
use mandate_sim::policy::works::{WorksSite, WorksStage};
use mandate_sim::policy::{PolicyInstance, PolicyStatus, impact, rent_cap_of, resolve};
use mandate_sim::world::{Jurisdiction, MunicipalityId, NeighborhoodId, NeighborhoodKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// The kinds of mark.
pub const MARK_WORKS: &str = "works";
pub const MARK_HOMES: &str = "homes";
pub const MARK_RENT: &str = "rent";
pub const MARK_GRANTS: &str = "grants";
pub const MARK_KEPT: &str = "kept";

/// The cues (`tools/pixelkit/art/mandate/faultCues.ts`, drawn as `cue_<cue>`).
pub const CUE_WORKS_SITE: &str = "law_works_site";
pub const CUE_WORKS_OPEN: &str = "law_works_open";
pub const CUE_WORKS_STALLED: &str = "law_works_stalled";
pub const CUE_WORKS_ABANDONED: &str = "law_works_abandoned";
pub const CUE_HOMES: &str = "law_homes_board";
pub const CUE_RENT: &str = "law_rent_notice";
pub const CUE_GRANTS: &str = "law_grant_open";
pub const CUE_KEPT: &str = "law_planters";

/// Every cue a law's mark names (the art kit keeps a drawing of each).
pub const LAW_CUES: &[&str] = &[
    CUE_WORKS_SITE,
    CUE_WORKS_OPEN,
    CUE_WORKS_STALLED,
    CUE_WORKS_ABANDONED,
    CUE_HOMES,
    CUE_RENT,
    CUE_GRANTS,
    CUE_KEPT,
];

/// Homes a year one building site stands for (a programme of 300 shows
/// two; at most [`MAX_SITES`]).
pub const HOMES_PER_SITE: f64 = 150.0;
pub const MAX_SITES: u32 = 4;
/// Shop fronts per point of wage subsidy paid (at most [`MAX_FRONTS`]).
pub const MAX_FRONTS: u32 = 3;
/// Doors with a tenants' notice: in a law's own area, and elsewhere in town.
pub const NOTICES_IN_AREA: u32 = 2;
pub const NOTICES_ELSEWHERE: u32 = 1;
/// Green slots for a neighbourhood's law marks after the faults' (the
/// planters first, then works on a neighbourhood site in id order).
pub const GREEN_MARK_SLOTS: u32 = 4;

/// One mark a law leaves on a neighbourhood's streets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TownLawMarkView {
    /// `works`, `homes`, `rent`, `grants`, `kept`.
    pub kind: String,
    /// The law it comes from (a policy instance id).
    pub law: u32,
    /// Its template or family (content id).
    pub policy: String,
    /// The cue to draw now (`law_*`).
    pub cue: String,
    /// A green spot of the neighbourhood, named as a fault's (a works on a
    /// neighbourhood site, the planters).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot: Option<FaultSpotView>,
    /// The place it stands before (a works at a place).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<u32>,
    /// How many: building sites (`homes`), doors (`rent`), shop fronts
    /// (`grants`); 0 for a mark on a spot or a place.
    pub count: u32,
}

/// The first green slot law marks take: the one after every green slot a
/// fault kind uses.
fn green_base(engine: &Engine) -> u32 {
    engine
        .content()
        .upkeep
        .faults
        .iter()
        .filter(|f| f.spot.kind == SpotKind::Green)
        .map(|f| u32::from(f.spot.slots))
        .max()
        .unwrap_or(0)
}

fn green(engine: &Engine, k: u32) -> FaultSpotView {
    let base = green_base(engine);
    FaultSpotView {
        kind: SpotKind::Green.key().into(),
        slot: base + k.min(GREEN_MARK_SLOTS - 1),
        slots: base + GREEN_MARK_SLOTS,
    }
}

/// The works cue for a stage (none before building begins).
pub fn works_cue(stage: &WorksStage) -> Option<&'static str> {
    match stage {
        WorksStage::Approved => None,
        WorksStage::Building => Some(CUE_WORKS_SITE),
        WorksStage::Open { .. } | WorksStage::Ageing { .. } => Some(CUE_WORKS_OPEN),
        WorksStage::Stalled { .. } => Some(CUE_WORKS_STALLED),
        WorksStage::Abandoned { .. } => Some(CUE_WORKS_ABANDONED),
    }
}

fn lean(l: &mandate_content::NeighborhoodLean, k: NeighborhoodKind) -> f64 {
    match k {
        NeighborhoodKind::Core => l.core,
        NeighborhoodKind::Inner => l.inner,
        NeighborhoodKind::Waterfront => l.waterfront,
        NeighborhoodKind::Industrial => l.industrial,
        NeighborhoodKind::Suburb => l.suburb,
        NeighborhoodKind::Rural => l.rural,
    }
}

/// Whether a sector's workplaces face the street (shops, cafés, hotels).
fn street_trade(d: SectorDriver) -> bool {
    matches!(d, SectorDriver::LocalServices | SectorDriver::Visitor)
}

/// A law's live scale: implementation × funding × its option's effect (0
/// while it delivers nothing).
fn live(engine: &Engine, p: &PolicyInstance, effect: f64) -> f64 {
    let funded = engine.state().finance.funded_share(p.id.0);
    impact::scale(p, funded, effect)
}

/// Where a homes programme delivers (DEC-116), as homes a year by
/// neighbourhood: one with an area builds there (shared evenly, as the
/// economy builds it); one without builds where the town's programmes with
/// no area went last month (each neighbourhood's `public_share`). Empty
/// while the town's housing is not split by neighbourhood.
pub fn homes_delivered(
    engine: &Engine,
    town: MunicipalityId,
    area: Option<&[NeighborhoodId]>,
    homes: f64,
) -> Vec<(NeighborhoodId, f64)> {
    let Some(h) = engine
        .state()
        .economy
        .munis
        .get(town.index())
        .map(|e| &e.housing)
    else {
        return Vec::new();
    };
    match area.filter(|a| !a.is_empty()) {
        Some(a) => a
            .iter()
            .filter(|id| h.hood(**id).is_some())
            .map(|id| (*id, homes / a.len() as f64))
            .collect(),
        None => h
            .hoods
            .iter()
            .map(|x| (x.hood, homes * x.public_share))
            .collect(),
    }
}

/// The neighbourhoods a homes programme shows building sites in: each
/// where it delivers at least half a site's homes a year (one site per
/// [`HOMES_PER_SITE`] or part of one, at most [`MAX_SITES`]), and where it delivers
/// most if none does (ties to the lower id).
fn homes_sites(delivered: &[(NeighborhoodId, f64)]) -> Vec<(NeighborhoodId, u32)> {
    let sites = |homes: f64| ((homes / HOMES_PER_SITE).ceil() as u32).clamp(1, MAX_SITES);
    let mut out: Vec<(NeighborhoodId, u32)> = delivered
        .iter()
        .filter(|(_, homes)| *homes >= HOMES_PER_SITE / 2.0)
        .map(|(h, homes)| (*h, sites(*homes)))
        .collect();
    if out.is_empty()
        && let Some((h, homes)) = delivered
            .iter()
            .filter(|(_, homes)| *homes > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
    {
        out.push((*h, sites(*homes)));
    }
    out
}

/// Every law mark in a town, by neighbourhood (ascending), each list in
/// law order. Neighbourhoods with none are left out.
pub fn law_marks(
    engine: &Engine,
    town: MunicipalityId,
) -> BTreeMap<NeighborhoodId, Vec<TownLawMarkView>> {
    let st = engine.state();
    let content = engine.content();
    let at = Jurisdiction::town(town);
    let hoods: Vec<NeighborhoodId> = at
        .hoods(&st.world)
        .into_iter()
        .map(|i| NeighborhoodId(i as u32))
        .collect();
    let mut out: BTreeMap<NeighborhoodId, Vec<TownLawMarkView>> = BTreeMap::new();
    let mut put = |h: NeighborhoodId, m: TownLawMarkView| out.entry(h).or_default().push(m);
    // The street as play began is the town's baseline: laws enacted before
    // then (in the history the world was generated with) are part of it.
    let began = mandate_sim::environment::play_began(&st.meta, content);

    // Works: each project where it stands, by its stage (id order).
    let mut on_green: BTreeMap<NeighborhoodId, u32> = BTreeMap::new();
    for w in st
        .policy
        .works
        .projects
        .iter()
        .filter(|w| w.at == at && w.approved >= began)
    {
        let Some(cue) = works_cue(&w.stage) else {
            continue;
        };
        let (spot, place) = match w.site {
            WorksSite::Place { place } => (None, Some(place.0)),
            WorksSite::Neighborhood { .. } => {
                let k = on_green.entry(w.hood).or_default();
                *k += 1;
                (Some(green(engine, *k)), None)
            }
        };
        put(
            w.hood,
            TownLawMarkView {
                kind: MARK_WORKS.into(),
                law: w.policy.0,
                policy: w.family.clone(),
                cue: cue.into(),
                spot,
                place,
                count: 0,
            },
        );
    }

    // The laws in force, in id order.
    for p in st.policy.instances.iter().filter(|p| {
        p.at() == at
            && p.status == PolicyStatus::InEffect
            && p.enacted_on.is_some_and(|d| d >= began)
    }) {
        let Some(t) = resolve(content, &st.policy, p) else {
            continue;
        };
        let k = live(engine, p, t.effect_factor);
        let area: Option<Vec<NeighborhoodId>> = p.area().map(<[NeighborhoodId]>::to_vec);
        let builds = st.policy.works.projects.iter().any(|w| w.policy == p.id);
        let mark = |kind: &str, cue: &str, count: u32| TownLawMarkView {
            kind: kind.into(),
            law: p.id.0,
            policy: p.template.clone(),
            cue: cue.into(),
            spot: None,
            place: None,
            count,
        };
        let mut homes = 0.0;
        let mut capped = false;
        let mut kept = 0.0;
        let mut trade: Vec<(SectorDriver, f64)> = Vec::new();
        for mech in &t.mechanisms {
            match mech {
                MechanismDef::HousingSupply { param } => homes += impact::flat(p.param(param), k),
                MechanismDef::RentCap {
                    param,
                    loosest,
                    per_unit,
                } => capped |= rent_cap_of(p.param(param), *loosest, *per_unit).is_some(),
                MechanismDef::Service {
                    category: BudgetCategory::Environment,
                    param,
                    per_unit,
                } => kept += impact::linear(*per_unit, p.param(param), k),
                MechanismDef::SectorSubsidy { sector, param, .. } => {
                    if let Some(d) = content.sector(sector).map(|s| s.driver)
                        && street_trade(d)
                    {
                        trade.push((d, impact::percent(p.param(param), k) * 100.0));
                    }
                }
                _ => {}
            }
        }
        // Homes: building sites where the programme delivers (DEC-116).
        if homes > 0.0 {
            for (h, sites) in homes_sites(&homes_delivered(engine, town, area.as_deref(), homes)) {
                put(h, mark(MARK_HOMES, CUE_HOMES, sites));
            }
        }
        // A rent cap: notices on doors where it is in force.
        if capped {
            match &area {
                Some(a) => {
                    for h in a {
                        put(*h, mark(MARK_RENT, CUE_RENT, NOTICES_IN_AREA));
                    }
                }
                None => {
                    for h in &hoods {
                        put(*h, mark(MARK_RENT, CUE_RENT, NOTICES_ELSEWHERE));
                    }
                }
            }
        }
        // Grants: shop fronts trading where the subsidised trade's
        // workplaces lean.
        for (d, pct) in trade.iter().filter(|(_, pct)| *pct > 0.0) {
            let fronts = (pct.ceil() as u32).clamp(1, MAX_FRONTS);
            let lc = &content.opinion.local_concerns;
            let leans = lc.sector_kinds.iter().find(|s| s.driver == *d);
            let places_of = |h: NeighborhoodId| {
                st.world.places.iter().any(|pl| {
                    pl.neighborhood == h
                        && pl.is_open()
                        && lc.workplaces.get(pl.kind.key()) == Some(d)
                })
            };
            let reach: Vec<NeighborhoodId> = match &area {
                Some(a) => a.clone(),
                None => hoods
                    .iter()
                    .copied()
                    .filter(|h| {
                        let kind = st.world.neighborhoods.get(h.index()).map(|n| n.kind);
                        kind.zip(leans)
                            .is_some_and(|(k, l)| lean(&l.kinds, k) > 0.0)
                            || places_of(*h)
                    })
                    .collect(),
            };
            for h in reach {
                put(h, mark(MARK_GRANTS, CUE_GRANTS, fronts));
            }
        }
        // Kept greens: planters while the money flows (a law that builds a
        // works shows the works instead).
        if kept > 0.0 && !builds {
            for h in area.as_deref().unwrap_or(&hoods) {
                put(
                    *h,
                    TownLawMarkView {
                        spot: Some(green(engine, 0)),
                        ..mark(MARK_KEPT, CUE_KEPT, 0)
                    },
                );
            }
        }
    }
    // One mark of a kind per neighbourhood: the first law's (a second rent
    // cap or a second grant adds nothing to see), with the largest count.
    for v in out.values_mut() {
        let mut seen: Vec<TownLawMarkView> = Vec::new();
        for m in v.drain(..) {
            if m.kind == MARK_WORKS {
                seen.push(m);
                continue;
            }
            match seen.iter_mut().find(|s| s.kind == m.kind) {
                Some(s) => s.count = s.count.max(m.count),
                None => seen.push(m),
            }
        }
        *v = seen;
    }
    out
}

/// The law marks on one neighbourhood (empty for none).
pub fn law_marks_in(
    engine: &Engine,
    town: MunicipalityId,
    hood: NeighborhoodId,
) -> Vec<TownLawMarkView> {
    law_marks(engine, town).remove(&hood).unwrap_or_default()
}
