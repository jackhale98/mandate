//! Laws you can see in the street (M6 checklist, "The player's impact",
//! item 3, "make it visible"): the town view carries the marks a town's laws
//! leave on its neighbourhoods, drawn from the state they come from. Each
//! kind of mark shows in the neighbourhood whose state the law changed, not
//! in an untouched one, and goes when the state reverts (the law repealed,
//! its money stopped, its works stalled). View only: nothing here changes
//! what a law does.
//!
//! The laws are put on the statute book as the lab puts them (enacted at the
//! start of a turn, then implemented, funded and ramped up by the engine
//! itself); a test funds a programme in full where the town's budget room
//! would leave it short, as the policy families' tests do.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_core::math::PortableFloat;
use mandate_protocol::{
    CUE_CLINIC, CUE_GRANTS, CUE_HOMES, CUE_KEPT, CUE_RENT, CUE_TRANSIT, CUE_WORKS_ABANDONED,
    CUE_WORKS_APPROVED, CUE_WORKS_OPEN, CUE_WORKS_SITE, CUE_WORKS_STALLED, LAW_CUES, MARK_CLINIC,
    MARK_GRANTS, MARK_HOMES, MARK_KEPT, MARK_RENT, MARK_TRANSIT, MARK_WORKS, TownLawMarkView,
    WORKS_FORMS, town_state_view, works_cue, works_form,
};
use mandate_sim::Engine;
use mandate_sim::policy::families::{
    Bound, FamilyDraft, FamilyInstance, FamilyStatus, LapseReason, SlotBinding,
};
use mandate_sim::policy::works::{StallCause, WorksProject, WorksSite, WorksStage};
use mandate_sim::policy::{Clause, EndReason, PolicyInstance, PolicyInstanceId, PolicyStatus};
use mandate_sim::world::{NeighborhoodId, NeighborhoodKind};
use mandate_testkit::{self as kit, no_arcs, world};
use std::collections::BTreeMap;

/// A small world whose home town has districts of several kinds (a core or
/// inner one where shops trade, and a suburb, rural or industrial one with
/// no hotel, where they do not lean). 3 until the council weighed its votes
/// (DEC-122, 2026-12-27): it passes a parks law of its own there; 1 holds,
/// and 2, 4 and 5 do.
const SEED: u64 = 1;
/// Turns a test waits for a law to come into force and deliver.
const WAIT: u32 = 12;

fn game() -> Engine {
    world(&no_arcs(), SEED)
}

/// The home town's law marks by neighbourhood (only those with any).
fn marks(e: &Engine) -> BTreeMap<u32, Vec<TownLawMarkView>> {
    town_state_view(e, kit::home(e).0)
        .unwrap()
        .neighborhoods
        .into_iter()
        .filter_map(|h| h.marks.map(|m| (h.id, m)))
        .collect()
}

/// The neighbourhoods with a mark of a kind.
fn with(e: &Engine, kind: &str) -> Vec<u32> {
    marks(e)
        .into_iter()
        .filter(|(_, m)| m.iter().any(|x| x.kind == kind))
        .map(|(h, _)| h)
        .collect()
}

fn mark_of(e: &Engine, hood: NeighborhoodId, kind: &str) -> Option<TownLawMarkView> {
    marks(e)
        .remove(&hood.0)
        .and_then(|v| v.into_iter().find(|m| m.kind == kind))
}

fn hoods(e: &Engine) -> Vec<(NeighborhoodId, NeighborhoodKind)> {
    let st = e.state();
    st.world.municipalities[kit::home(e).index()]
        .neighborhoods
        .iter()
        .map(|h| (*h, st.world.neighborhoods[h.index()].kind))
        .collect()
}

/// A district of one of the kinds, else panic.
fn hood_of(e: &Engine, kinds: &[NeighborhoodKind]) -> NeighborhoodId {
    hoods(e)
        .into_iter()
        .find(|(_, k)| kinds.contains(k))
        .map(|(h, _)| h)
        .unwrap_or_else(|| panic!("no district of {kinds:?} in seed {SEED}: {:?}", hoods(e)))
}

/// Enact a law of the home town now (the engine implements and funds it).
fn law(
    e: &mut Engine,
    template: &str,
    params: &[(&str, f64)],
    area: Option<NeighborhoodId>,
) -> PolicyInstanceId {
    let town = kit::home(e);
    let mut id = PolicyInstanceId(0);
    e.setup(|st| {
        id = st.policy.ids.alloc();
        let date = st.calendar.date;
        st.policy.instances.push(PolicyInstance {
            id,
            template: template.into(),
            tier: mandate_content::TierKey::Local,
            jurisdiction: town.0,
            sponsor: None,
            params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            clauses: area
                .map(|h| {
                    vec![Clause::Area {
                        neighborhoods: vec![h],
                    }]
                })
                .unwrap_or_default(),
            status: PolicyStatus::Enacted,
            stage: 1,
            next_stage_on: None,
            votes: Vec::new(),
            introduced_on: Some(date),
            enacted_on: Some(date),
            progress: 0.0,
            awareness: 0.1,
            end_reason: None,
            cause: None,
            ledger: Default::default(),
            family: None,
            estimate: None,
            claims: None,
            fit: None,
        });
    });
    id
}

/// Fund a law in full once the town has appropriated for it.
fn fund(e: &mut Engine, id: PolicyInstanceId) {
    e.setup(|st| {
        if let Some(a) = st.finance.appropriations.get_mut(&id.0) {
            a.funded_share = 1.0;
        }
    });
}

fn repeal(e: &mut Engine, id: PolicyInstanceId) {
    e.setup(|st| {
        let p = st.policy.get_mut(id).unwrap();
        p.status = PolicyStatus::Ended;
        p.end_reason = Some(EndReason::Repealed);
    });
}

/// End turns, funding the law, until `hit` holds (at most `turns`).
fn until(e: &mut Engine, id: PolicyInstanceId, turns: u32, hit: impl Fn(&Engine) -> bool) -> bool {
    for _ in 0..turns {
        kit::end_turn(e);
        fund(e, id);
        if hit(e) {
            return true;
        }
    }
    false
}

#[test]
fn every_cue_is_one_the_art_kit_names() {
    // The art kit's list (`LAW_CUES` in tools/pixelkit/art/mandate/faultCues.ts)
    // is kept equal to this one by the web's dressing test.
    let mut seen: Vec<&str> = LAW_CUES.to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), LAW_CUES.len());
    assert!(LAW_CUES.iter().all(|c| c.starts_with("law_")));
    for stage in [
        WorksStage::Approved,
        WorksStage::Building,
        WorksStage::Open {
            since: mandate_core::SimDate(0),
        },
        WorksStage::Stalled {
            since: mandate_core::SimDate(0),
            cause: StallCause::Repealed,
        },
        WorksStage::Abandoned {
            since: mandate_core::SimDate(0),
            cause: StallCause::FundingCut,
        },
    ] {
        assert!(LAW_CUES.contains(&works_cue(&stage).unwrap()));
    }
    assert_eq!(works_cue(&WorksStage::Approved), Some(CUE_WORKS_APPROVED));
    // Every works kind a family builds is either drawn by the kit in full
    // (on the ground it belongs on) or shows its stage's cue; the kit's
    // kinds and grounds are the ones the client lays out.
    for (_, form, ground) in WORKS_FORMS {
        assert!(
            [
                "flood_wall",
                "levee",
                "civic",
                "housing",
                "road",
                "park",
                "reservoir",
                "berths"
            ]
            .contains(form),
            "{form}"
        );
        assert!(
            ["bank", "road", "plot", "basin", "quay"].contains(ground),
            "{ground}"
        );
    }
    assert_eq!(works_form("flood_wall"), Some(("flood_wall", "bank")));
    assert_eq!(works_form("community_centre"), Some(("civic", "plot")));
    assert_eq!(works_form("park"), Some(("park", "plot")));
    assert_eq!(works_form("reservoir"), Some(("reservoir", "basin")));
    assert_eq!(works_form("port_berths"), Some(("berths", "quay")));
    assert_eq!(works_form("market_stalls"), None);
}

#[test]
fn the_street_as_play_begins_is_the_baseline() {
    // Seed 3's town has laws in force from the years before play (parks,
    // grants): they are part of the street the player first walks.
    let mut e = game();
    let began = mandate_sim::environment::play_began(&e.state().meta, e.content());
    let town = kit::home(&e).0;
    let before = e
        .state()
        .policy
        .in_municipality(town)
        .filter(|p| p.status == PolicyStatus::InEffect && p.enacted_on.is_some_and(|d| d < began))
        .count();
    assert!(before > 0, "seed {SEED} has laws from before play");
    assert!(marks(&e).is_empty(), "{:?}", marks(&e));
    for _ in 0..3 {
        kit::end_turn(&mut e);
    }
    // Any mark a law passed since leaves names a law in force (or its works).
    for m in marks(&e).values().flatten() {
        let p = e.state().policy.get(PolicyInstanceId(m.law)).unwrap();
        assert!(p.enacted_on.is_some_and(|d| d >= began), "{m:?}");
        assert!(
            m.kind == MARK_WORKS || p.status == PolicyStatus::InEffect,
            "{m:?}"
        );
    }
}

#[test]
fn a_homes_programme_shows_building_sites_where_it_builds_while_it_delivers() {
    let mut e = game();
    let here = hood_of(
        &e,
        &[
            NeighborhoodKind::Inner,
            NeighborhoodKind::Suburb,
            NeighborhoodKind::Core,
        ],
    );
    let id = law(
        &mut e,
        "policy.affordable_housing",
        &[("units", 300.0)],
        Some(here),
    );
    assert!(
        until(&mut e, id, WAIT, |e| mark_of(e, here, MARK_HOMES).is_some()),
        "the programme's sites show once it delivers"
    );
    let m = mark_of(&e, here, MARK_HOMES).unwrap();
    assert_eq!(m.cue, CUE_HOMES);
    assert_eq!(m.law, id.0);
    assert!((1..=4).contains(&m.count), "{m:?}");
    assert_eq!(with(&e, MARK_HOMES), vec![here.0], "only where it builds");
    // More homes a year, more sites (once ramped up).
    until(&mut e, id, WAIT, |e| {
        e.state().policy.get(id).unwrap().progress >= 1.0
    });
    let full = mark_of(&e, here, MARK_HOMES).unwrap().count;
    assert_eq!(full, 2, "300 homes a year: two sites");
    // Its money stopped: the sites go.
    e.setup(|st| {
        st.finance
            .appropriations
            .get_mut(&id.0)
            .unwrap()
            .funded_share = 0.0
    });
    assert!(
        mark_of(&e, here, MARK_HOMES).is_none(),
        "unfunded, nothing is built"
    );
    fund(&mut e, id);
    assert!(mark_of(&e, here, MARK_HOMES).is_some());
    // Repealed: gone.
    repeal(&mut e, id);
    kit::end_turn(&mut e);
    assert!(with(&e, MARK_HOMES).is_empty(), "{:?}", marks(&e));
}

/// The home town's public homes started last month, by neighbourhood
/// (DEC-116: housing is kept by neighbourhood).
fn public_starts(e: &Engine) -> BTreeMap<u32, f64> {
    e.state().economy.munis[kit::home(e).index()]
        .housing
        .hoods
        .iter()
        .map(|x| (x.hood.0, x.public_starts))
        .collect()
}

#[test]
fn a_homes_programme_with_an_area_builds_there_and_shows_there() {
    // The economy's own delivery (DEC-116): the programme's homes start in
    // its area and nowhere else, and its sites stand where they start.
    let mut e = game();
    // Since the law-impact tuning (2026-12-15) this town's council passes
    // a town-wide homes programme before play begins; it is repealed, so
    // the starts measured are this programme's alone.
    let town = kit::home(&e);
    let before: Vec<PolicyInstanceId> = e
        .state()
        .policy
        .instances
        .iter()
        .filter(|p| {
            p.jurisdiction == town.0
                && p.template == "policy.affordable_housing"
                && matches!(p.status, PolicyStatus::Enacted | PolicyStatus::InEffect)
        })
        .map(|p| p.id)
        .collect();
    for old in before {
        repeal(&mut e, old);
    }
    let here = hood_of(&e, &[NeighborhoodKind::Suburb, NeighborhoodKind::Inner]);
    let id = law(
        &mut e,
        "policy.affordable_housing",
        &[("units", 300.0)],
        Some(here),
    );
    assert!(until(&mut e, id, WAIT, |e| mark_of(e, here, MARK_HOMES).is_some()));
    let started = public_starts(&e);
    assert!(started[&here.0] > 0.0, "{started:?}");
    assert!(
        started.iter().all(|(h, v)| *h == here.0 || *v == 0.0),
        "only its area builds: {started:?}"
    );
    assert_eq!(with(&e, MARK_HOMES), vec![here.0]);
}

/// Every neighbourhood with a homes site is one the programme's homes
/// start in, and the one given most has one; returns them.
fn sites_follow_starts(e: &Engine) -> Vec<u32> {
    let started = public_starts(e);
    let at = with(e, MARK_HOMES);
    assert!(!at.is_empty());
    for h in &at {
        assert!(
            started[h] > 0.0,
            "a site where nothing starts: {h} {started:?}"
        );
    }
    let most = started
        .iter()
        .max_by(|a, b| a.1.pcmp(b.1).then(b.0.cmp(a.0)))
        .map(|(h, _)| *h)
        .unwrap();
    assert!(at.contains(&most), "{most} not in {at:?} ({started:?})");
    let m = marks(e);
    for h in &at {
        let mk = m[h].iter().find(|x| x.kind == MARK_HOMES).unwrap();
        assert!((1..=4).contains(&mk.count), "{mk:?}");
    }
    at
}

#[test]
fn a_homes_programme_with_no_area_shows_sites_where_its_homes_go() {
    let mut e = game();
    let id = law(
        &mut e,
        "policy.affordable_housing",
        &[("units", 2000.0)],
        None,
    );
    assert!(until(&mut e, id, WAIT, |e| !with(e, MARK_HOMES).is_empty()));
    let at = sites_follow_starts(&e);
    for _ in 0..4 {
        kit::end_turn(&mut e);
        fund(&mut e, id);
        sites_follow_starts(&e);
    }
    // The control: the same programme sent to another district (an area)
    // builds there and leaves no site anywhere else.
    let mut f = game();
    let other = hoods(&f)
        .into_iter()
        .map(|(h, _)| h)
        .find(|h| !at.contains(&h.0))
        .unwrap();
    let id2 = law(
        &mut f,
        "policy.affordable_housing",
        &[("units", 2000.0)],
        Some(other),
    );
    assert!(until(&mut f, id2, WAIT, |e| !with(e, MARK_HOMES).is_empty()));
    assert_eq!(with(&f, MARK_HOMES), vec![other.0]);
    // The same world again: the same sites.
    let mut g = game();
    let id3 = law(
        &mut g,
        "policy.affordable_housing",
        &[("units", 2000.0)],
        None,
    );
    assert_eq!(id, id3);
    assert!(until(&mut g, id3, WAIT, |e| !with(e, MARK_HOMES).is_empty()));
    assert_eq!(with(&g, MARK_HOMES), at);
}

#[test]
fn a_rent_cap_posts_notices_where_it_is_in_force_and_binds() {
    // In its own area: notices there, none elsewhere. A full freeze (level
    // 3: no rise at all) binds while the market asks any rise.
    let mut e = game();
    let here = hoods(&e)[0].0;
    let id = law(
        &mut e,
        "policy.emergency_rent",
        &[("relief", 400.0), ("freeze", 3.0)],
        Some(here),
    );
    assert!(until(&mut e, id, WAIT, |e| mark_of(e, here, MARK_RENT).is_some()));
    let m = mark_of(&e, here, MARK_RENT).unwrap();
    assert_eq!((m.cue.as_str(), m.count), (CUE_RENT, 2));
    assert_eq!(with(&e, MARK_RENT), vec![here.0]);
    // Only while it binds: with homes standing empty the market asks rents
    // to fall, the cap holds nothing, and the notices come down; tight
    // again, they go back up (the housing market's own rule).
    let town = kit::home(&e).index();
    let tight = e.state().economy.munis[town].housing.vacancy;
    let binds = |e: &Engine, cap: f64| {
        mandate_sim::economy::housing::rent_cap_binds(
            &e.state().economy.munis[town].housing,
            e.state().economy.national.inflation,
            &e.content().economy,
            cap,
        )
    };
    assert!(binds(&e, 0.0), "the freeze binds at vacancy {tight}");
    e.setup(|st| st.economy.munis[town].housing.vacancy = 0.3);
    assert!(!binds(&e, 0.0));
    assert!(with(&e, MARK_RENT).is_empty(), "a cap that holds nothing");
    e.setup(|st| st.economy.munis[town].housing.vacancy = tight);
    assert_eq!(with(&e, MARK_RENT), vec![here.0]);
    repeal(&mut e, id);
    kit::end_turn(&mut e);
    assert!(with(&e, MARK_RENT).is_empty());

    // Town-wide: a notice in every district. No cap (freeze 0): none.
    let mut f = game();
    let id = law(
        &mut f,
        "policy.emergency_rent",
        &[("relief", 400.0), ("freeze", 3.0)],
        None,
    );
    assert!(until(&mut f, id, WAIT, |e| !with(e, MARK_RENT).is_empty()));
    let all: Vec<u32> = hoods(&f).iter().map(|(h, _)| h.0).collect();
    assert_eq!(with(&f, MARK_RENT), all);
    let mut g = game();
    let id = law(
        &mut g,
        "policy.emergency_rent",
        &[("relief", 400.0), ("freeze", 0.0)],
        None,
    );
    until(&mut g, id, 6, |_| false);
    assert_eq!(
        g.state().policy.get(id).unwrap().status,
        PolicyStatus::InEffect
    );
    assert!(
        with(&g, MARK_RENT).is_empty(),
        "relief alone leaves no notice"
    );
}

#[test]
fn business_grants_dress_shop_fronts_where_the_trade_leans() {
    let mut e = game();
    let shops = hood_of(&e, &[NeighborhoodKind::Core, NeighborhoodKind::Inner]);
    let id = law(
        &mut e,
        "policy.small_business_grants",
        &[("pct", 3.0)],
        None,
    );
    assert!(until(&mut e, id, WAIT, |e| mark_of(e, shops, MARK_GRANTS)
        .is_some()));
    let m = mark_of(&e, shops, MARK_GRANTS).unwrap();
    assert_eq!(m.cue, CUE_GRANTS);
    assert!((1..=3).contains(&m.count));
    // A district whose kind no trade leans to and with no hotel shows none.
    let st = e.state();
    let quiet: Vec<NeighborhoodId> = hoods(&e)
        .into_iter()
        .filter(|(h, k)| {
            matches!(
                k,
                NeighborhoodKind::Suburb | NeighborhoodKind::Industrial | NeighborhoodKind::Rural
            ) && !st
                .world
                .places
                .iter()
                .any(|p| p.neighborhood == *h && p.kind.key() == "hotel")
        })
        .map(|(h, _)| h)
        .collect();
    assert!(
        !quiet.is_empty(),
        "seed {SEED} has a district where shops do not lean"
    );
    for h in &quiet {
        assert!(mark_of(&e, *h, MARK_GRANTS).is_none(), "{h:?}");
    }
    repeal(&mut e, id);
    kit::end_turn(&mut e);
    assert!(with(&e, MARK_GRANTS).is_empty());
}

#[test]
fn parks_spending_keeps_the_greens_it_pays_for() {
    let mut e = game();
    let here = hoods(&e)[1].0;
    let id = law(&mut e, "policy.parks", &[("level", 2.0)], Some(here));
    assert!(until(&mut e, id, WAIT, |e| mark_of(e, here, MARK_KEPT).is_some()));
    let m = mark_of(&e, here, MARK_KEPT).unwrap();
    assert_eq!(m.cue, CUE_KEPT);
    let spot = m.spot.unwrap();
    assert_eq!(spot.kind, "green");
    // After every green slot a fault kind uses.
    let faults = e
        .content()
        .upkeep
        .faults
        .iter()
        .filter(|f| f.spot.kind.key() == "green")
        .map(|f| u32::from(f.spot.slots))
        .max()
        .unwrap();
    assert_eq!(spot.slot, faults);
    assert_eq!(with(&e, MARK_KEPT), vec![here.0]);
    repeal(&mut e, id);
    kit::end_turn(&mut e);
    assert!(with(&e, MARK_KEPT).is_empty());
}

/// A works project of a law, as a family's bill approves one (DEC-099).
fn works(e: &mut Engine, policy: PolicyInstanceId, hood: NeighborhoodId, months: u16) {
    works_of(e, "market_stalls", policy, hood, months);
}

fn works_of(
    e: &mut Engine,
    kind: &str,
    policy: PolicyInstanceId,
    hood: NeighborhoodId,
    months: u16,
) {
    let town = kit::home(e);
    e.setup(|st| {
        let id = st.policy.works.ids.alloc();
        let date = st.calendar.date;
        st.policy.works.projects.push(WorksProject {
            id,
            kind: kind.into(),
            policy,
            family: format!("family.{kind}"),
            at: mandate_sim::world::Jurisdiction::town(town),
            site: WorksSite::Neighborhood { hood },
            hood,
            sponsor: None,
            approved: date,
            months,
            contractor_risk: 0.0,
            progress: 0.0,
            condition: 1.0,
            stage: WorksStage::Approved,
            unfunded_months: 0,
        });
    });
}

fn works_cue_in(e: &Engine, hood: NeighborhoodId) -> Option<String> {
    mark_of(e, hood, MARK_WORKS).map(|m| m.cue)
}

#[test]
fn works_show_their_stage_where_they_stand() {
    // Market stalls being built, then open; their law's own service shows the works,
    // not planters.
    let mut e = game();
    let here = hoods(&e)[0].0;
    let id = law(&mut e, "policy.parks", &[("level", 1.0)], Some(here));
    works(&mut e, id, here, 3);
    assert_eq!(
        works_cue_in(&e, here).as_deref(),
        Some(CUE_WORKS_APPROVED),
        "approved: a planning notice on the ground"
    );
    assert_eq!(
        mark_of(&e, here, MARK_WORKS).unwrap().works,
        None,
        "market stalls are not one the kit draws in full: their cue alone"
    );
    assert!(until(&mut e, id, WAIT, |e| works_cue_in(e, here)
        .as_deref()
        == Some(CUE_WORKS_SITE)));
    let m = mark_of(&e, here, MARK_WORKS).unwrap();
    assert_eq!(m.spot.as_ref().unwrap().kind, "green");
    assert!(
        mark_of(&e, here, MARK_KEPT).is_none(),
        "a law that builds shows its works"
    );
    let others: Vec<u32> = with(&e, MARK_WORKS);
    assert_eq!(others, vec![here.0], "only where it stands");
    assert!(until(&mut e, id, 3 * WAIT, |e| works_cue_in(e, here)
        .as_deref()
        == Some(CUE_WORKS_OPEN)));

    // Another, its law repealed while it is building: stalled, then (given
    // up) abandoned.
    let mut f = game();
    let there = hoods(&f)[0].0;
    let id = law(&mut f, "policy.parks", &[("level", 1.0)], Some(there));
    works(&mut f, id, there, 24);
    assert!(until(&mut f, id, WAIT, |e| works_cue_in(e, there)
        .as_deref()
        == Some(CUE_WORKS_SITE)));
    repeal(&mut f, id);
    assert!(until(&mut f, id, WAIT, |e| works_cue_in(e, there)
        .as_deref()
        == Some(CUE_WORKS_STALLED)));
    let abandon = f.content().policy_family_params.works.abandon_after_months as u32;
    assert!(until(&mut f, id, 6 * (abandon + 2), |e| works_cue_in(
        e, there
    )
    .as_deref()
        == Some(CUE_WORKS_ABANDONED)));
}

/// The kit's site of the works in a neighbourhood, if any.
fn site_in(e: &Engine, hood: NeighborhoodId) -> Option<mandate_protocol::TownWorksSiteView> {
    mark_of(e, hood, MARK_WORKS).and_then(|m| m.works)
}

#[test]
fn a_flood_wall_carries_its_site_on_the_bank_by_its_stage() {
    let mut e = game();
    let here = hoods(&e)[0].0;
    let id = law(&mut e, "policy.parks", &[("level", 1.0)], Some(here));
    works_of(&mut e, "flood_wall", id, here, 3);
    let s = site_in(&e, here).expect("the kit draws a flood wall in full");
    assert_eq!(
        (s.form.as_str(), s.ground.as_str(), s.kind.as_str()),
        ("flood_wall", "bank", "flood_wall")
    );
    assert_eq!((s.stage.as_str(), s.progress, s.months), ("approved", 0, 0));
    // Its fallback where the plan has no bank: the stage's cue on a green.
    let m = mark_of(&e, here, MARK_WORKS).unwrap();
    assert_eq!(m.cue, CUE_WORKS_APPROVED);
    assert_eq!(m.spot.as_ref().unwrap().kind, "green");
    let seed = s.seed;
    assert!(until(&mut e, id, WAIT, |e| site_in(e, here)
        .is_some_and(|s| s.stage == "building" && s.progress > 0)));
    let s = site_in(&e, here).unwrap();
    assert!(s.progress < 100, "{s:?}");
    assert_eq!(s.seed, seed, "its look is keyed: the same for its life");
    assert_eq!(with(&e, MARK_WORKS), vec![here.0], "only where it stands");
    assert!(until(&mut e, id, 3 * WAIT, |e| site_in(e, here)
        .is_some_and(|s| s.stage == "open" && s.progress == 100)));

    // Another, its law repealed while it is building: stalled (idle for
    // months, counted), then abandoned (idle for at least the months it
    // takes to give one up).
    let mut f = game();
    let there = hoods(&f)[0].0;
    let id = law(&mut f, "policy.parks", &[("level", 1.0)], Some(there));
    works_of(&mut f, "community_centre", id, there, 24);
    assert_eq!(
        site_in(&f, there).map(|s| (s.form, s.ground)),
        Some(("civic".to_string(), "plot".to_string()))
    );
    assert!(until(&mut f, id, WAIT, |e| site_in(e, there)
        .is_some_and(|s| s.stage == "building")));
    repeal(&mut f, id);
    assert!(until(&mut f, id, WAIT, |e| site_in(e, there)
        .is_some_and(|s| s.stage == "stalled")));
    let built = site_in(&f, there).unwrap().progress;
    assert!(built > 0 && built < 100);
    assert!(until(&mut f, id, 4, |e| site_in(e, there)
        .is_some_and(|s| s.months >= 1)));
    assert_eq!(
        site_in(&f, there).unwrap().progress,
        built,
        "it got no further"
    );
    let abandon = f.content().policy_family_params.works.abandon_after_months as u32;
    assert!(until(&mut f, id, 6 * (abandon + 2), |e| site_in(e, there)
        .is_some_and(|s| s.stage == "abandoned")));
    assert!(site_in(&f, there).unwrap().months >= abandon);
}

#[test]
fn a_transit_service_posts_a_timetable_at_the_stops_it_serves() {
    // Town-wide: a new timetable at a stop of every district, on the stop
    // slot after every fault's.
    // Seed 4, not SEED, from 2026-12-16: need adding to a police law's
    // approval (owner decision 2) moved the worlds, and in SEED's town the
    // council passes a transit service of its own, whose timetables stay up
    // when this one's money stops. 4 is the first after it that holds.
    // 4 until programmes may take 0.7 of a budget (2026-12-23): its council
    // passes its own service, which replaces this one. 5 is the next.
    let game = || world(&no_arcs(), 5);
    let mut e = game();
    let id = law(&mut e, "policy.transit_frequency", &[("level", 2.0)], None);
    assert!(until(&mut e, id, WAIT, |e| !with(e, MARK_TRANSIT).is_empty()));
    let all: Vec<u32> = hoods(&e).iter().map(|(h, _)| h.0).collect();
    assert_eq!(with(&e, MARK_TRANSIT), all);
    let h = hoods(&e)[0].0;
    let m = mark_of(&e, h, MARK_TRANSIT).unwrap();
    assert_eq!(m.cue, CUE_TRANSIT);
    let spot = m.spot.unwrap();
    assert_eq!(spot.kind, "stop");
    let faults = e
        .content()
        .upkeep
        .faults
        .iter()
        .filter(|f| f.spot.kind.key() == "stop")
        .map(|f| u32::from(f.spot.slots))
        .max()
        .unwrap_or(0);
    assert_eq!(spot.slot, faults);
    // Its money stopped: gone; back when funded; repealed: gone.
    e.setup(|st| {
        st.finance
            .appropriations
            .get_mut(&id.0)
            .unwrap()
            .funded_share = 0.0
    });
    assert!(with(&e, MARK_TRANSIT).is_empty(), "unfunded, nothing runs");
    fund(&mut e, id);
    assert_eq!(with(&e, MARK_TRANSIT), all);
    repeal(&mut e, id);
    kit::end_turn(&mut e);
    assert!(with(&e, MARK_TRANSIT).is_empty());

    // In its own area only.
    let mut f = game();
    let here = hoods(&f)[1].0;
    let id = law(
        &mut f,
        "policy.transit_frequency",
        &[("level", 2.0)],
        Some(here),
    );
    assert!(until(&mut f, id, WAIT, |e| !with(e, MARK_TRANSIT).is_empty()));
    assert_eq!(with(&f, MARK_TRANSIT), vec![here.0]);
    // A service on another line (parks: the environment's) posts none.
    let mut g = game();
    let id = law(&mut g, "policy.parks", &[("level", 2.0)], None);
    assert!(until(&mut g, id, WAIT, |e| !with(e, MARK_KEPT).is_empty()));
    assert!(with(&g, MARK_TRANSIT).is_empty());
}

/// A clinic-hours bill bound to a place of the home town, enacted now.
fn clinic_hours(e: &mut Engine, place: mandate_sim::world::PlaceId) -> PolicyInstanceId {
    let id = law(e, "family.clinic_hours", &[("hours", 8.0)], None);
    let town = kit::home(e);
    e.setup(|st| {
        let fid = st.policy.families.ids.alloc();
        let date = st.calendar.date;
        let hood = st.world.places[place.index()].neighborhood;
        st.policy.families.instances.push(FamilyInstance {
            id: fid,
            family: "family.clinic_hours".into(),
            at: mandate_sim::world::Jurisdiction::town(town),
            bindings: vec![
                SlotBinding {
                    slot: "clinic".into(),
                    bound: Bound::Place { place },
                },
                SlotBinding {
                    slot: "hood".into(),
                    bound: Bound::Neighborhood { hood },
                },
            ],
            sponsors: Vec::new(),
            opened: date,
            trigger_held: date,
            status: FamilyStatus::Lapsed {
                on: date,
                reason: LapseReason::Eased,
            },
            drafts: vec![id],
            args: Default::default(),
        });
        st.policy.get_mut(id).unwrap().family = Some(FamilyDraft {
            instance: fid,
            choices: Vec::new(),
            sponsor: None,
            changed_axes: 0,
        });
    });
    id
}

#[test]
fn clinic_hours_are_posted_on_the_door_of_the_place_they_extend() {
    let mut e = game();
    let town = kit::home(&e);
    let (place, hood) = {
        let st = e.state();
        let p = st
            .world
            .places
            .iter()
            .filter(|p| {
                p.is_open() && st.world.neighborhoods[p.neighborhood.index()].municipality == town
            })
            .min_by_key(|p| (p.kind.key() != "clinic", p.id.0))
            .expect("an open place in town");
        (p.id, p.neighborhood)
    };
    let id = clinic_hours(&mut e, place);
    assert!(until(&mut e, id, WAIT, |e| mark_of(e, hood, MARK_CLINIC)
        .is_some()));
    let m = mark_of(&e, hood, MARK_CLINIC).unwrap();
    assert_eq!(m.cue, CUE_CLINIC);
    assert_eq!(m.place, Some(place.0));
    assert_eq!(with(&e, MARK_CLINIC), vec![hood.0], "only at its place");
    e.setup(|st| {
        st.finance
            .appropriations
            .get_mut(&id.0)
            .unwrap()
            .funded_share = 0.0
    });
    assert!(with(&e, MARK_CLINIC).is_empty(), "unfunded: the old hours");
    fund(&mut e, id);
    assert!(mark_of(&e, hood, MARK_CLINIC).is_some());
    repeal(&mut e, id);
    kit::end_turn(&mut e);
    assert!(with(&e, MARK_CLINIC).is_empty());
}
