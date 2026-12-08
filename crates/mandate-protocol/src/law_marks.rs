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
//!   community centre, a flood wall, market stalls, an incubator, berths, a
//!   reservoir):
//!   the project's own stage, where it stands. A site behind hoarding while
//!   it is built; a plaque once open; a stalled site, then an abandoned one,
//!   when the money or the law goes.
//! - **homes** (a `housing_supply` mechanism: affordable homes, a rebuild):
//!   building sites while the programme is delivering (in force, funded and
//!   ramped up: the homes a year it adds now), where it delivers them
//!   (DEC-116), more sites for more homes.
//! - **rent** (a `rent_cap` mechanism: rent relief's freeze): a notice to
//!   tenants on doors while the cap is in force and binds: the rise the
//!   market asks at the town's vacancy is more than the cap allows
//!   (`economy::housing::rent_cap_binds`, the rule the housing market
//!   applies). Rent is the town's (DEC-019): it binds everywhere or nowhere.
//! - **grants** (a `sector_subsidy` of a sector whose workplaces face the
//!   street, local services or visitors: small business grants): a shop
//!   front dressed to trade while the subsidy is paid.
//! - **kept** (a `service` mechanism on the environment line, from a law
//!   that builds no works: parks spending, clean air): planters on the
//!   neighbourhood's green while the money flows.
//! - **transit** (a `service` mechanism on the infrastructure line, from a
//!   law whose own line it is: transit frequency, night buses): a new
//!   timetable and flag at a bus stop of the neighbourhoods it serves while
//!   the money flows.
//! - **clinic** (a `service` mechanism on the health line, from a law bound
//!   to a place: clinic hours): the extended hours posted on that place's
//!   door while they are funded.
//!
//! A works the works art kit (DEC-099, round 8) draws in full carries its
//! site ([`TownWorksSiteView`]): the kit's kind, the ground it belongs on (a
//! flood wall on its bank, a road scheme on the road, a building or a park
//! at its plot, a reservoir's basin, berths on the quay), its stage, how far it is built and how long it has stood idle. The
//! client lays the site on the plan and falls back to the stage's cue on the
//! green spot (or the place's door) where the plan has no such ground.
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
//! fund), taxes and levies, wage floors, the safety and social service
//! lines, a health service bound to no place, an infrastructure service a
//! law of another line pays for (a bed tax spent on the streets), zoning
//! (its building already shows as the town's building sites), and subsidies
//! to works and farms (the plant shows its own state).

use crate::upkeep::FaultSpotView;
use mandate_content::faults::SpotKind;
use mandate_content::{BudgetCategory, MechanismDef, SectorDriver};
use mandate_core::math::PortableFloat;
use mandate_sim::Engine;
use mandate_sim::policy::families::Bound;
use mandate_sim::policy::works::{WorksProject, WorksSite, WorksStage};
use mandate_sim::policy::{PolicyInstance, PolicyStatus, impact, rent_cap_of, resolve};
use mandate_sim::world::{Jurisdiction, MunicipalityId, NeighborhoodId, NeighborhoodKind, PlaceId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// The kinds of mark.
pub const MARK_WORKS: &str = "works";
pub const MARK_HOMES: &str = "homes";
pub const MARK_RENT: &str = "rent";
pub const MARK_GRANTS: &str = "grants";
pub const MARK_KEPT: &str = "kept";
pub const MARK_TRANSIT: &str = "transit";
pub const MARK_CLINIC: &str = "clinic";

/// The cues (`tools/pixelkit/art/mandate/faultCues.ts`, drawn as `cue_<cue>`).
pub const CUE_WORKS_APPROVED: &str = "law_works_approved";
pub const CUE_WORKS_SITE: &str = "law_works_site";
pub const CUE_WORKS_OPEN: &str = "law_works_open";
pub const CUE_WORKS_STALLED: &str = "law_works_stalled";
pub const CUE_WORKS_ABANDONED: &str = "law_works_abandoned";
pub const CUE_HOMES: &str = "law_homes_board";
pub const CUE_RENT: &str = "law_rent_notice";
pub const CUE_GRANTS: &str = "law_grant_open";
pub const CUE_KEPT: &str = "law_planters";
pub const CUE_TRANSIT: &str = "law_transit_stop";
pub const CUE_CLINIC: &str = "law_clinic_hours";

/// Every cue a law's mark names (the art kit keeps a drawing of each).
pub const LAW_CUES: &[&str] = &[
    CUE_WORKS_APPROVED,
    CUE_WORKS_SITE,
    CUE_WORKS_OPEN,
    CUE_WORKS_STALLED,
    CUE_WORKS_ABANDONED,
    CUE_HOMES,
    CUE_RENT,
    CUE_GRANTS,
    CUE_KEPT,
    CUE_TRANSIT,
    CUE_CLINIC,
];

/// The works kinds the works art kit (DEC-099, `tools/pixelkit/art/mandate/
/// works.ts`) draws in full, and the ground each belongs on: the works'
/// own kind (`WorksProject::kind`, what a family's `works` clause builds) →
/// the kit's kind and its ground (`bank`: along the water's edge; `road`: a
/// strip of carriageway; `plot`: a building's plot; `basin`: a free stretch
/// of open ground for a reservoir's basin, by its place; `quay`: a run of
/// bank nearest its place, for berths). A works of any other kind (market
/// stalls) shows as its stage's cue. No family builds a road scheme, a
/// levee or homes today; their rows are here so one that does is drawn
/// where it belongs.
pub const WORKS_FORMS: &[(&str, &str, &str)] = &[
    ("flood_wall", "flood_wall", GROUND_BANK),
    ("sea_wall", "flood_wall", GROUND_BANK),
    ("levee", "levee", GROUND_BANK),
    ("road", "road", GROUND_ROAD),
    ("road_scheme", "road", GROUND_ROAD),
    ("community_centre", "civic", GROUND_PLOT),
    ("clinic", "civic", GROUND_PLOT),
    ("library", "civic", GROUND_PLOT),
    ("incubator", "civic", GROUND_PLOT),
    ("housing", "housing", GROUND_PLOT),
    ("park", "park", GROUND_PLOT),
    ("reservoir", "reservoir", GROUND_BASIN),
    ("port_berths", "berths", GROUND_QUAY),
];
pub const GROUND_BANK: &str = "bank";
pub const GROUND_ROAD: &str = "road";
pub const GROUND_PLOT: &str = "plot";
pub const GROUND_BASIN: &str = "basin";
pub const GROUND_QUAY: &str = "quay";

/// The kit's kind and ground for a works kind, if the kit draws it.
pub fn works_form(kind: &str) -> Option<(&'static str, &'static str)> {
    WORKS_FORMS
        .iter()
        .find(|(k, _, _)| *k == kind)
        .map(|(_, f, g)| (*f, *g))
}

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
/// Stop slots for a neighbourhood's law marks after the faults' (one: the
/// new timetable).
pub const STOP_MARK_SLOTS: u32 = 1;

/// A works drawn by the works art kit: what the client needs to lay its
/// site on the plan and draw it at its stage. Decided here (DEC-054): the
/// client only finds the ground on the plan and draws.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TownWorksSiteView {
    /// The works (a `WorksId`).
    pub id: u32,
    /// Its own kind (`community_centre`, `flood_wall`, …): the building a
    /// plot's works rises as.
    pub kind: String,
    /// The kit's kind: `flood_wall`, `levee`, `civic`, `housing`, `road`,
    /// `park`, `reservoir`, `berths`.
    pub form: String,
    /// The ground it belongs on: `bank`, `road`, `plot`, `basin`, `quay`.
    pub ground: String,
    /// `approved`, `building`, `open`, `stalled`, `abandoned` (an ageing
    /// works shows open).
    pub stage: String,
    /// Whole percent built (how far it got, for a stalled one).
    pub progress: u32,
    /// Months since it stalled (0 unless stalled or abandoned): its decay.
    pub months: u32,
    /// Keyed on the world and the works (DEC-041): its wear and its marks.
    pub seed: u32,
}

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
    /// A works the art kit draws in full: its site's kind, ground and stage
    /// (the cue, spot and place above are its fallback).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works: Option<TownWorksSiteView>,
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

/// The stop spot law marks take: the slot after every stop slot a fault
/// kind uses.
fn stop(engine: &Engine) -> FaultSpotView {
    let base = engine
        .content()
        .upkeep
        .faults
        .iter()
        .filter(|f| f.spot.kind == SpotKind::Stop)
        .map(|f| u32::from(f.spot.slots))
        .max()
        .unwrap_or(0);
    FaultSpotView {
        kind: SpotKind::Stop.key().into(),
        slot: base,
        slots: base + STOP_MARK_SLOTS,
    }
}

fn green(engine: &Engine, k: u32) -> FaultSpotView {
    let base = green_base(engine);
    FaultSpotView {
        kind: SpotKind::Green.key().into(),
        slot: base + k.min(GREEN_MARK_SLOTS - 1),
        slots: base + GREEN_MARK_SLOTS,
    }
}

/// The works cue for a stage (a planning notice while only approved).
pub fn works_cue(stage: &WorksStage) -> Option<&'static str> {
    match stage {
        WorksStage::Approved => Some(CUE_WORKS_APPROVED),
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
            .max_by(|a, b| a.1.pcmp(&b.1).then(b.0.cmp(&a.0)))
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
    // A rent cap holds the town's rent now (the housing market's own rule).
    let rent_binds = |cap: f64| {
        st.economy.munis.get(town.index()).is_some_and(|mu| {
            mandate_sim::economy::housing::rent_cap_binds(
                &mu.housing,
                st.economy.national.inflation,
                &content.economy,
                cap,
            )
        })
    };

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
                works: works_site(engine, w),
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
            works: None,
        };
        let mut homes = 0.0;
        let mut capped = false;
        let mut kept = 0.0;
        let mut trade: Vec<(SectorDriver, f64)> = Vec::new();
        let mut transit = 0.0;
        let mut care = 0.0;
        for mech in &t.mechanisms {
            match mech {
                MechanismDef::HousingSupply { param } => homes += impact::flat(p.param(param), k),
                MechanismDef::RentCap {
                    param,
                    loosest,
                    per_unit,
                } => {
                    capped |=
                        rent_cap_of(p.param(param), *loosest, *per_unit).is_some_and(&rent_binds)
                }
                MechanismDef::Service {
                    category: BudgetCategory::Environment,
                    param,
                    per_unit,
                } => kept += impact::linear(*per_unit, p.param(param), k),
                // A service on the infrastructure line from a law whose own
                // line it is (a bed tax spent on the streets is not one).
                MechanismDef::Service {
                    category: BudgetCategory::Infrastructure,
                    param,
                    per_unit,
                } if t.category == BudgetCategory::Infrastructure => {
                    transit += impact::linear(*per_unit, p.param(param), k)
                }
                MechanismDef::Service {
                    category: BudgetCategory::Health,
                    param,
                    per_unit,
                } => care += impact::linear(*per_unit, p.param(param), k),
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
        // A rent cap: notices on doors while it is in force and binds.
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
        // Transit: a new timetable at a stop where the service runs.
        if transit > 0.0 {
            for h in area.as_deref().unwrap_or(&hoods) {
                put(
                    *h,
                    TownLawMarkView {
                        spot: Some(stop(engine)),
                        ..mark(MARK_TRANSIT, CUE_TRANSIT, 0)
                    },
                );
            }
        }
        // Clinic hours: the hours posted on the door of each place the law
        // is bound to (none for a health service bound to no place).
        if care > 0.0 {
            for place in bound_places(st, p) {
                let Some(pl) = st.world.places.get(place.index()) else {
                    continue;
                };
                if !hoods.contains(&pl.neighborhood) || !pl.is_open() {
                    continue;
                }
                put(
                    pl.neighborhood,
                    TownLawMarkView {
                        place: Some(place.0),
                        ..mark(MARK_CLINIC, CUE_CLINIC, 0)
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

/// The places a law's family bill is bound to, in slot order.
fn bound_places(st: &mandate_sim::state::State, p: &PolicyInstance) -> Vec<PlaceId> {
    let Some(inst) = p
        .family
        .as_ref()
        .and_then(|d| st.policy.families.get(d.instance))
    else {
        return Vec::new();
    };
    inst.bindings
        .iter()
        .filter_map(|b| match b.bound {
            Bound::Place { place } => Some(place),
            _ => None,
        })
        .collect()
}

/// The site a works the art kit draws in full, at its stage now.
fn works_site(engine: &Engine, w: &WorksProject) -> Option<TownWorksSiteView> {
    let (form, ground) = works_form(&w.kind)?;
    let today = engine.state().calendar.date;
    let months = |since: mandate_core::SimDate| since.days_until(today) / 30;
    let abandon = u32::from(
        engine
            .content()
            .policy_family_params
            .works
            .abandon_after_months,
    );
    let (stage, idle) = match w.stage {
        WorksStage::Approved => ("approved", 0),
        WorksStage::Building => ("building", 0),
        WorksStage::Open { .. } | WorksStage::Ageing { .. } => ("open", 0),
        WorksStage::Stalled { since, .. } => ("stalled", months(since)),
        WorksStage::Abandoned { since, .. } => ("abandoned", abandon + months(since)),
    };
    let seed = mandate_core::hash::derive_u64(
        "law_marks.works",
        &[engine.state().meta.seed, u64::from(w.id.0)],
    );
    Some(TownWorksSiteView {
        id: w.id.0,
        kind: w.kind.clone(),
        form: form.into(),
        ground: ground.into(),
        stage: stage.into(),
        progress: (f64::from(w.progress).clamp(0.0, 1.0) * 100.0).floor() as u32,
        months: idle,
        seed: (seed & 0xffff_ffff) as u32,
    })
}

/// The law marks on one neighbourhood (empty for none).
pub fn law_marks_in(
    engine: &Engine,
    town: MunicipalityId,
    hood: NeighborhoodId,
) -> Vec<TownLawMarkView> {
    law_marks(engine, town).remove(&hood).unwrap_or_default()
}
