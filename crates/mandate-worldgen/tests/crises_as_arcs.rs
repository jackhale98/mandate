#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! Today's crises as arcs (STAGED_ARCS A6; DEC-109 §6): the crisis
//! registry keeps the matter (its line, its severity, the director's
//! tension), and each crisis is told by the arcs it names
//! (`CrisisDef::arcs`), once a crisis, ending in a named exit.
//!
//! - every crisis names the arcs that tell it, and the crisis's own
//!   choice is a beat of one of them (never spotlit on its own);
//! - the lost jobs (`arc.layoffs`) and the clear-up (`arc.recovery`): a
//!   passive player and an engaged one reach different exits, and every
//!   exit is reached;
//! - one matter, told once: the lost jobs are held while the plant's
//!   review tells the jobs crisis, and the clear-up leaves a flood to the
//!   flood's arc;
//! - an ending names the crisis its run told (the career card's line);
//! - one hash: the engaged game twice, and through save and load.
//!
//! Seeds come from `tests/seeds.json` (`mandate_seeds::seed`): each is a
//! world the requirement of the same name describes, found again when the
//! world moves.

use mandate_seeds::requirements::{
    CRISIS_ARC_TURNS, crisis_arc_exits, plant_and_jobs, review_tells, shed, storm,
};
use mandate_sim::Engine;
use mandate_sim::arcs::CRISIS_TOLD;
use mandate_sim::arcs::step::{Held, held};
use mandate_sim::events::EventKind;
use mandate_testkit::{self as kit, Policy, only, world};

const LAYOFFS: &str = "arc.layoffs";
const RECOVERY: &str = "arc.recovery";

/// The facts the ending of the latest run of `template` carries.
fn ending_facts(e: &Engine, template: &str) -> Vec<(String, String)> {
    e.state()
        .events
        .iter()
        .rev()
        .find_map(|ev| match &ev.kind {
            EventKind::ArcEnded {
                template: t, facts, ..
            } if t == template => Some(facts.clone()),
            _ => None,
        })
        .expect("an ending")
}

/// The crisis an ending names, if it names one.
fn told(e: &Engine, template: &str) -> Option<String> {
    ending_facts(e, template)
        .into_iter()
        .find(|(k, _)| k == CRISIS_TOLD)
        .map(|(_, v)| v)
}

/// The engaged game of `template` (prepared), played to its end.
fn engaged(template: &str, seed: u64, prepare: &dyn Fn(&mut Engine)) -> Engine {
    let mut e = world(&only(&[template]), seed);
    prepare(&mut e);
    kit::raised(&mut e, template);
    kit::play(&mut e, template, Policy::BEST, CRISIS_ARC_TURNS);
    e
}

// --- The registry and its tellers ---------------------------------------------------------

#[test]
fn every_crisis_names_the_arcs_that_tell_it_and_its_choice_is_theirs() {
    let c = kit::pack();
    let want: &[(&str, &[&str])] = &[
        (
            "crisis.plant_closure",
            &["arc.plant_closure", "arc.layoffs"],
        ),
        (
            "crisis.disaster_recovery",
            &["arc.flood", "arc.sinkhole", "arc.recovery"],
        ),
        ("crisis.housing_squeeze", &["arc.zoning"]),
        ("crisis.fiscal_hole", &["arc.fiscal_hole"]),
    ];
    for (crisis, arcs) in want {
        let def = c.crises.iter().find(|x| x.id == *crisis).unwrap();
        assert_eq!(def.arcs, *arcs, "{crisis}");
        for a in *arcs {
            assert!(c.arc(a).is_some(), "{crisis}: no arc {a}");
        }
    }
    // The crises' own choices are beats of their tellers, never spotlit on
    // their own; the fiscal hole's is the debts arc's own turn.
    for (dilemma, arc) in [
        ("dilemma.plant_layoffs", LAYOFFS),
        ("dilemma.disaster_relief", RECOVERY),
        ("dilemma.housing_squeeze", "arc.zoning"),
    ] {
        let d = c.dilemma(dilemma).unwrap();
        assert!(d.arc_only, "{dilemma} is spotlit on its own");
        let def = c.arc(arc).unwrap();
        assert!(
            def.stages.iter().flat_map(|s| &s.beats).any(|b| matches!(
                &b.kind,
                mandate_content::arcs::BeatKind::Decision { dilemma: x, .. } if x == dilemma
            )),
            "{arc} has no beat for {dilemma}"
        );
    }
    assert!(c.dilemma("dilemma.fiscal_hole").is_none());
    // Each new arc has at least two exits.
    for a in [LAYOFFS, RECOVERY] {
        let exits = c
            .arc(a)
            .unwrap()
            .stages
            .iter()
            .filter(|s| s.exit.is_some())
            .count();
        assert!(exits >= 2, "{a}: {exits} exits");
    }
}

// --- The lost jobs ------------------------------------------------------------------------

#[test]
fn the_lost_jobs_end_lean_for_a_passive_player_and_retrained_for_an_engaged_one() {
    let seed = mandate_seeds::seed("layoffs_lean_or_retrained");
    let (p, e) = crisis_arc_exits(seed, LAYOFFS, &shed);
    assert_eq!(p.as_deref(), Some("lean"));
    assert_eq!(e.as_deref(), Some("retrained"));
    // The engaged player put retraining to the room, and the ending names
    // the crisis it told.
    let g = engaged(LAYOFFS, seed, &shed);
    let s = kit::summary_of(&g, LAYOFFS).unwrap();
    assert!(s.marks.iter().any(|m| m == "funded"), "{:?}", s.marks);
    assert_eq!(told(&g, LAYOFFS).as_deref(), Some("crisis.plant_closure"));
}

#[test]
fn the_lost_jobs_recover_by_themselves_or_are_answered_by_a_law() {
    let seed = mandate_seeds::seed("layoffs_recovered_or_retrained");
    let (p, e) = crisis_arc_exits(seed, LAYOFFS, &|_| {});
    assert_eq!(p.as_deref(), Some("recovered"));
    assert_eq!(e.as_deref(), Some("retrained"));
    let seed = mandate_seeds::seed("layoffs_answered");
    let c = only(&[LAYOFFS]);
    let p = kit::exits(
        &c,
        seed,
        LAYOFFS,
        &shed,
        &[Policy::PASSIVE],
        CRISIS_ARC_TURNS,
    );
    assert_eq!(p[0].exit.as_deref(), Some("answered"));
}

// --- The clear-up -------------------------------------------------------------------------

#[test]
fn the_clear_up_is_hollowed_for_a_passive_player_and_rebuilt_for_an_engaged_one() {
    let seed = mandate_seeds::seed("recovery_hollowed_or_rebuilt");
    let (p, e) = crisis_arc_exits(seed, RECOVERY, &storm);
    assert_eq!(p.as_deref(), Some("hollowed"));
    assert_eq!(e.as_deref(), Some("rebuilt"));
    let g = engaged(RECOVERY, seed, &storm);
    let facts = ending_facts(&g, RECOVERY);
    assert!(
        facts.iter().any(|(k, v)| k == "hazard" && v == "storm"),
        "{facts:?}"
    );
    assert_eq!(
        told(&g, RECOVERY).as_deref(),
        Some("crisis.disaster_recovery")
    );
    let seed = mandate_seeds::seed("recovery_patched");
    let c = only(&[RECOVERY]);
    let p = kit::exits(
        &c,
        seed,
        RECOVERY,
        &storm,
        &[Policy::PASSIVE],
        CRISIS_ARC_TURNS,
    );
    assert_eq!(p[0].exit.as_deref(), Some("patched"));
}

#[test]
fn a_flood_is_left_to_the_flood() {
    // The same world as the storm's, flooded: the recovery crisis comes,
    // and the clear-up is never raised (its raise excepts a flood).
    let seed = mandate_seeds::seed("recovery_hollowed_or_rebuilt");
    let mut e = world(&only(&[RECOVERY]), seed);
    kit::plant_flood(&mut e, 0.9);
    let m = kit::home(&e).index();
    let mut crisis = false;
    for _ in 0..12 {
        kit::end_turn(&mut e);
        assert!(
            kit::run_of(&e, RECOVERY).is_none(),
            "the clear-up told a flood"
        );
        if e.state().politics.characters.towns[m]
            .crises
            .iter()
            .any(|c| c.kind == "crisis.disaster_recovery")
        {
            crisis = true;
            assert_eq!(
                held(e.state(), e.content(), kit::town(&e), RECOVERY),
                Some(Held::Raise)
            );
        }
    }
    assert!(crisis, "the flood brought no recovery crisis");
}

// --- One matter, told once ----------------------------------------------------------------

#[test]
fn the_lost_jobs_are_held_while_the_plant_review_tells_the_jobs_crisis() {
    let seed = mandate_seeds::seed("plant_review_tells_the_jobs_crisis");
    let mut e = plant_and_jobs(seed).unwrap();
    let m = kit::home(&e).index();
    let since = |e: &Engine| {
        e.state().politics.characters.towns[m]
            .crises
            .iter()
            .find(|c| c.kind == "crisis.plant_closure")
            .map(|c| c.since)
    };
    let mut told_since = None;
    for _ in 0..CRISIS_ARC_TURNS {
        kit::end_turn(&mut e);
        if review_tells(&e) && told_since.is_none() {
            told_since = since(&e);
            // The review carries the crisis; the lost jobs are not raised.
            let r = kit::run_of(&e, "arc.plant_closure").unwrap();
            assert!(r.has_mark("crisis.plant_closure"), "{:?}", r.marks);
        }
        // From then, for as long as that crisis lasts, the lost jobs are
        // never raised: the review told it, live or ended.
        if told_since.is_some() && since(&e) == told_since {
            assert!(
                kit::run_of(&e, LAYOFFS).is_none(),
                "the jobs crisis told twice"
            );
        }
    }
    assert!(told_since.is_some(), "the review never told the crisis");
}

// --- One hash -----------------------------------------------------------------------------

#[test]
fn a_crisis_arc_gives_one_hash_twice_and_through_a_save() {
    let seed = mandate_seeds::seed("recovery_hollowed_or_rebuilt");
    let c = only(&[RECOVERY]);
    let play = |turns: u32| {
        let mut e = world(&c, seed);
        storm(&mut e);
        kit::raised(&mut e, RECOVERY);
        kit::play(&mut e, RECOVERY, Policy::BEST, turns);
        e
    };
    let mut a = play(3);
    let b = play(3);
    assert_eq!(a.state_hash(), b.state_hash(), "twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "loaded");
    kit::play(&mut a, RECOVERY, Policy::BEST, 30);
    kit::play(&mut h, RECOVERY, Policy::BEST, 30);
    assert_eq!(a.state_hash(), h.state_hash(), "after a load");
    assert!(kit::exit_of(&a, RECOVERY).is_some());
}
