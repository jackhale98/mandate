//! Disasters you can see in the street (M6 checklist, "The player's
//! impact", item 3): the town view carries a sinkhole's spot and the cue
//! the street draws, through the story's stages, and each neighbourhood's
//! damage as it is repaired. View only: nothing here changes what damage
//! does.
//!
//! The sinkhole is planted as the lab plants it (`arcs grade`: a held
//! subsidence past its longest deferral) in the world the arc's own tests
//! use (seed 4: the home town has a closed works dug into the ground); the
//! flood with the test kit's `plant_flood`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::{
    CUE_FILLED, CUE_OPEN, CUE_ROAD, CUE_WORKS, NEW_ROAD_MONTHS, SINKHOLE_ARC, SINKHOLE_STAGES,
    TownHoodStateView, TownScarView, town_state_view,
};
use mandate_sim::Engine;
use mandate_sim::arcs::ArcActor;
use mandate_sim::environment::{DeferredHazard, HazardKind};
use mandate_sim::world::{Area, NeighborhoodId};
use mandate_testkit::{self as kit, Policy, no_arcs, only, world};

/// A world whose home town can sink (tests/seeds.json).
fn seed() -> u64 {
    mandate_seeds::seed("home_over_old_workings")
}
const TURNS: u32 = 40;

/// The sinkhole's arc alone, and the ground giving way only where a test
/// plants it (no second strike in the years a story is followed).
fn sinkhole_only() -> std::sync::Arc<mandate_content::ContentBundle> {
    let mut b = (*only(&[SINKHOLE_ARC])).clone();
    b.economy.hazards.subsidence.chance = 0.0;
    std::sync::Arc::new(b)
}

fn plant_sinkhole(e: &mut Engine) {
    let town = kit::home(e).0;
    let max = e.content().director.chance.hazard_max_defer_days;
    e.setup(|st| {
        let drawn = mandate_core::SimDate(st.calendar.date.0.saturating_sub(max + 1));
        st.environment.deferred.push(DeferredHazard {
            municipality: town,
            kind: HazardKind::Subsidence,
            severity: 0.9,
            drawn,
            hold_event: None,
        });
    });
}

/// The home town's neighbourhoods as the town view shows them.
fn hoods(e: &Engine) -> Vec<TownHoodStateView> {
    town_state_view(e, kit::home(e).0).unwrap().neighborhoods
}

fn hood(e: &Engine, id: NeighborhoodId) -> TownHoodStateView {
    hoods(e).into_iter().find(|h| h.id == id.0).unwrap()
}

/// The district the sinkhole's run is about.
fn district(e: &Engine) -> NeighborhoodId {
    let cast = kit::run_of(e, SINKHOLE_ARC)
        .map(|r| r.cast.clone())
        .or_else(|| kit::summary_of(e, SINKHOLE_ARC).map(|p| p.cast.clone()))
        .unwrap();
    match cast.iter().find(|c| c.role == "hood").map(|c| c.actor) {
        Some(ArcActor::Area {
            area: Area::Hood { id },
        }) => id,
        other => panic!("no district: {other:?}"),
    }
}

/// The road slot after every road slot a fault kind uses.
fn hole_slot(e: &Engine) -> u32 {
    e.content()
        .upkeep
        .faults
        .iter()
        .filter(|f| f.spot.kind.key() == "road")
        .map(|f| u32::from(f.spot.slots))
        .max()
        .unwrap()
}

/// The district's scar after each turn, until the run has ended and its
/// damage is repaired (or `turns` turns), by a policy: the cues seen, in
/// order, without repeats.
fn cues_through(e: &mut Engine, policy: Policy, turns: u32) -> Vec<(String, bool)> {
    let at = district(e);
    let mut seen: Vec<(String, bool)> = Vec::new();
    let note = |e: &Engine, seen: &mut Vec<(String, bool)>| {
        if let Some(s) = hood(e, at).scar {
            let k = (s.cue.clone(), s.boarded);
            if seen.last() != Some(&k) {
                seen.push(k);
            }
        }
    };
    note(e, &mut seen);
    let played = kit::play(e, SINKHOLE_ARC, policy, TURNS);
    assert!(played.exit.is_some(), "the run ended");
    note(e, &mut seen);
    for _ in 0..turns {
        kit::end_turn(e);
        note(e, &mut seen);
        if hood(e, at).damage.is_none() {
            break;
        }
    }
    seen
}

#[test]
fn the_cue_table_names_every_stage_of_the_sinkhole() {
    let c = kit::pack();
    let def = c.arcs.iter().find(|a| a.id == SINKHOLE_ARC).unwrap();
    let mut stages: Vec<&str> = def.stages.iter().map(|s| s.id.as_str()).collect();
    let mut table: Vec<&str> = SINKHOLE_STAGES.iter().map(|s| s.0).collect();
    stages.sort_unstable();
    table.sort_unstable();
    assert_eq!(
        stages, table,
        "the scar's table follows arc.sinkhole's stages"
    );
    // Exits rebuilt on the town's money (or the owners') end as a new road,
    // the fill as a patch; the condemned street stays open, its homes boarded.
    for (id, _, after, boarded) in SINKHOLE_STAGES {
        let exit = def
            .stages
            .iter()
            .find(|s| s.id == *id)
            .unwrap()
            .exit
            .is_some();
        assert_eq!(*boarded, *id == "condemned", "{id}");
        if !exit {
            assert_eq!(*after, Some(CUE_OPEN), "{id}");
        }
    }
}

#[test]
fn the_hole_shows_on_its_spot_from_the_night_the_street_drops() {
    let c = only(&[SINKHOLE_ARC]);
    let mut e = world(&c, seed());
    assert!(
        hoods(&e).iter().all(|h| h.scar.is_none()),
        "no scar before the ground gives way"
    );
    plant_sinkhole(&mut e);
    let r = kit::raised(&mut e, SINKHOLE_ARC);
    assert_eq!(r.stage, "dropped");
    let at = district(&e);
    let slot = hole_slot(&e);
    for h in hoods(&e) {
        if h.id == at.0 {
            let d = h.damage.clone().expect("the district is damaged");
            assert_eq!(d.hazard, "subsidence");
            assert!(d.damaged_pm > 0);
            assert!(h.displaced_away > 0, "its people are away");
            let s = h.scar.expect("a scar in the district");
            assert_eq!(
                s,
                TownScarView {
                    kind: "sinkhole".into(),
                    spot: mandate_protocol::FaultSpotView {
                        kind: "road".into(),
                        slot,
                        slots: slot + 1,
                    },
                    cue: CUE_OPEN.into(),
                    boarded: false,
                }
            );
        } else {
            assert!(h.scar.is_none(), "only the district over the workings");
        }
    }
    // Every fault on the district's road stands on another slot.
    for f in town_state_view(&e, kit::home(&e).0).unwrap().faults {
        if f.neighborhood == at.0 && f.spot.kind == "road" {
            assert!(f.spot.slot < slot);
        }
    }
    // The view survives the JSON the worker sends.
    let v = town_state_view(&e, kit::home(&e).0).unwrap();
    let back: mandate_protocol::TownStateView =
        serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
    assert_eq!(back, v);
}

#[test]
fn the_cue_follows_the_story_to_its_exit_and_clears_with_the_repairs() {
    let c = sinkhole_only();
    let start = |c: &std::sync::Arc<mandate_content::ContentBundle>| {
        let mut e = world(c, seed());
        plant_sinkhole(&mut e);
        kit::raised(&mut e, SINKHOLE_ARC);
        e
    };
    // Rebuilt on firm ground: open, works while the damage lasts, a new road.
    let mut engaged = start(&c);
    let seen = cues_through(&mut engaged, Policy::BEST, 80);
    let exit = kit::exit_of(&engaged, SINKHOLE_ARC).unwrap();
    assert!(["settled", "moved"].contains(&exit.as_str()), "{exit}");
    let cues: Vec<&str> = seen.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(cues, [CUE_OPEN, CUE_WORKS, CUE_ROAD], "{exit}");
    assert!(seen.iter().all(|s| !s.1), "no home boarded");
    // The new road looks new for a while, then is just the road.
    let at = district(&engaged);
    for _ in 0..(NEW_ROAD_MONTHS * 3) {
        kit::end_turn(&mut engaged);
    }
    assert!(hood(&engaged, at).scar.is_none(), "an old road by now");

    // Left alone: the street is condemned, the hole stays and the homes are boarded.
    let mut passive = start(&c);
    let seen = cues_through(&mut passive, Policy::PASSIVE, 80);
    assert_eq!(
        kit::exit_of(&passive, SINKHOLE_ARC).as_deref(),
        Some("condemned")
    );
    assert_eq!(
        seen,
        [(CUE_OPEN.to_string(), false), (CUE_OPEN.to_string(), true)]
    );
    let at = district(&passive);
    assert!(hood(&passive, at).scar.is_some_and(|s| s.boarded));
}

#[test]
fn a_filled_street_shows_works_then_a_patch_for_good() {
    // The fill, chosen at the turn by whoever answers the dilemma with
    // `fill`: play the run to its climax and answer it so.
    let c = sinkhole_only();
    let mut e = world(&c, seed());
    plant_sinkhole(&mut e);
    kit::raised(&mut e, SINKHOLE_ARC);
    let at = district(&e);
    assert!(kit::until_stage(
        &mut e,
        SINKHOLE_ARC,
        "street",
        Policy::PASSIVE,
        TURNS
    ));
    let mut answered = false;
    for _ in 0..TURNS {
        if !answered
            && let Some(d) = e
                .state()
                .narrative
                .decisions
                .iter()
                .find(|d| {
                    d.template == "dilemma.sinkhole_street"
                        && d.status == mandate_sim::narrative::DecisionStatus::Pending
                })
                .map(|d| d.id.0)
        {
            e.apply(mandate_sim::Command::Player(
                mandate_sim::actions::PlayerCommand::Answer {
                    decision: d,
                    option: "fill".into(),
                },
            ))
            .unwrap();
            answered = true;
        }
        if kit::exit_of(&e, SINKHOLE_ARC).is_some() {
            break;
        }
        kit::end_turn(&mut e);
    }
    assert!(answered, "the street's dilemma was asked");
    assert_eq!(kit::exit_of(&e, SINKHOLE_ARC).as_deref(), Some("filled"));
    let mut seen = vec![hood(&e, at).scar.unwrap().cue];
    for _ in 0..80 {
        kit::end_turn(&mut e);
        let cue = hood(&e, at).scar.unwrap().cue;
        if seen.last() != Some(&cue) {
            seen.push(cue);
        }
        if hood(&e, at).damage.is_none() {
            break;
        }
    }
    assert_eq!(seen, [CUE_WORKS, CUE_FILLED]);
    for _ in 0..(NEW_ROAD_MONTHS * 3) {
        kit::end_turn(&mut e);
    }
    assert_eq!(
        hood(&e, at).scar.unwrap().cue,
        CUE_FILLED,
        "the patch stays"
    );
}

#[test]
fn a_sinkhole_with_no_story_shows_while_its_damage_lasts() {
    // No arcs: nobody tells the story, and the hole still shows.
    let c = no_arcs();
    let mut e = world(&c, seed());
    plant_sinkhole(&mut e);
    let mut at = None;
    for _ in 0..4 {
        kit::end_turn(&mut e);
        at = hoods(&e)
            .into_iter()
            .find(|h| h.damage.as_ref().is_some_and(|d| d.hazard == "subsidence"));
        if at.is_some() {
            break;
        }
    }
    let h = at.expect("the ground gave way");
    assert_eq!(h.scar.as_ref().unwrap().cue, CUE_OPEN);
    let id = NeighborhoodId(h.id);
    let mut n = 0;
    while hood(&e, id).damage.is_some() {
        assert_eq!(hood(&e, id).scar.unwrap().cue, CUE_OPEN);
        kit::end_turn(&mut e);
        n += 1;
        assert!(n < 200, "repaired in the end");
    }
    assert!(hood(&e, id).scar.is_none(), "gone with the damage");
}

#[test]
fn flood_damage_is_in_the_view_and_falls_as_repairs_proceed() {
    let c = no_arcs();
    let mut e = world(&c, 8);
    kit::plant_flood(&mut e, 0.9);
    let mut struck = Vec::new();
    for _ in 0..4 {
        kit::end_turn(&mut e);
        struck = hoods(&e)
            .into_iter()
            .filter(|h| h.damage.as_ref().is_some_and(|d| d.hazard == "flood"))
            .collect();
        if !struck.is_empty() {
            break;
        }
    }
    assert!(!struck.is_empty(), "the flood damaged homes");
    assert!(
        struck.iter().all(|h| h.scar.is_none()),
        "a flood leaves no hole"
    );
    let h = struck
        .iter()
        .max_by_key(|h| h.damage.as_ref().unwrap().damaged_pm)
        .unwrap();
    let id = NeighborhoodId(h.id);
    let mut last = h.damage.as_ref().unwrap().damaged_pm;
    let mut n = 0;
    while let Some(d) = hood(&e, id).damage {
        assert!(d.damaged_pm <= last, "repairs only lower it");
        last = d.damaged_pm;
        kit::end_turn(&mut e);
        n += 1;
        assert!(n < 400, "repaired in the end");
    }
}
