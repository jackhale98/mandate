#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! Where arcs meet (DEC-109 §4.2, STAGED_ARCS §3.1): the director's real
//! interaction between arcs, kept here and nowhere else. Every arc's own
//! tests use worlds that hold that arc alone (`mandate-testkit`'s `only`),
//! so adding an arc to the pack does not reach them; what does reach this
//! file is what arcs do to each other:
//!
//! - the places for arcs (`director.arcs_active`) go by rank (the arc
//!   template's `rank`): a crisis is never kept out by matters raised
//!   before it, and a matter is;
//! - a run resting in a stage `aside` (the favour's debt waiting on its
//!   call) holds no place (arc reach, 2026-12-02);
//! - a crisis runs beside a standing arc and leads the chapter over it;
//! - a scene that was announced can be held, whichever arc leads the
//!   chapter (DEC-120; one scene a chapter until 2026-12-26).

use mandate_content::ContentBundle;
use mandate_content::arcs::ArcRank;
use mandate_sim::Engine;
use mandate_sim::arcs::exchange;
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{self as kit, end_turn, plant_flood, run_of, summary_of, world};
use std::sync::Arc;

const FLOOD: &str = "arc.flood";
const ZONING: &str = "arc.zoning";
const FAVOUR: &str = "arc.favour_debt";
const ROUND: &str = "arc.budget_round";
const RIVAL: &str = "arc.rival";

/// A world whose home town has housing as its strongest worry from the
/// start: the zoning fight is raised in the first turns (the zoning fight's
/// own seed, `arcs_zoning.rs`).
/// 2 until mines became rarer (DEC-119, 2026-12-26): 5 is the first now.
/// 5 until the council weighs its votes (DEC-122, 2026-12-27): 2 is the first
/// now (and 10 and 11).
const ZONING_SEED: u64 = 2;

/// The player owes a favour to a member of the town's body: the favour arc
/// (a matter) is raised.
fn owe_a_favour(e: &mut Engine) {
    let town = kit::home(e);
    let date = e.state().calendar.date;
    let me = kit::me(e);
    let creditor = e
        .state()
        .politics
        .politicians
        .iter()
        .find(|p| !p.is_player && p.municipality() == town.0 && p.role.post().is_some())
        .map(|p| p.character)
        .unwrap();
    e.setup(|st| {
        mandate_sim::characters::owe(&mut st.politics, me, creditor, "favour-lab", None, date);
    });
}

/// Live runs at the player's home that hold a place (standing arcs and
/// runs resting in a stage aside left out).
fn holding(e: &Engine) -> Vec<String> {
    let at: Jurisdiction = kit::town(e);
    e.state()
        .arcs
        .at(at)
        .filter(|r| {
            e.content().arc(&r.template).is_some_and(|d| {
                d.standing.is_none() && !d.stages.iter().any(|s| s.id == r.stage && s.aside)
            })
        })
        .map(|r| r.template.clone())
        .collect()
}

/// Two matters hold both places; then a flood strikes. Returns whether a
/// flood run was raised (live or ended) and the places held as it came.
fn crowded_flood(c: &Arc<ContentBundle>) -> (bool, Vec<String>) {
    let mut e = world(c, ZONING_SEED);
    kit::raised(&mut e, ZONING);
    owe_a_favour(&mut e);
    kit::raised(&mut e, FAVOUR);
    let full = holding(&e);
    assert_eq!(
        full.len(),
        usize::from(c.director.arcs_active),
        "both places held by matters: {full:?}"
    );
    plant_flood(&mut e, 0.9);
    for _ in 0..6 {
        if run_of(&e, FLOOD).is_some() || summary_of(&e, FLOOD).is_some() {
            return (true, full);
        }
        end_turn(&mut e);
    }
    (false, full)
}

/// A debt waiting on its creditor's call (the favour's `reminder`, a stage
/// `aside`) holds no place: the flood, ranked as a matter, is raised beside
/// the zoning fight and the favour once the favour waits (arc reach,
/// 2026-12-02: a reminder lasts up to 400 days, and kept other matters out
/// of a town all that while).
#[test]
fn a_debt_waiting_on_its_call_holds_no_place() {
    let c = kit::only(&[ZONING, FAVOUR, FLOOD]);
    let mut b = (*c).clone();
    b.arcs.iter_mut().find(|a| a.id == FLOOD).unwrap().rank = ArcRank::Matter;
    let c = Arc::new(b);
    let mut e = world(&c, ZONING_SEED);
    kit::raised(&mut e, ZONING);
    owe_a_favour(&mut e);
    kit::raised(&mut e, FAVOUR);
    for _ in 0..8 {
        if run_of(&e, FAVOUR).is_some_and(|r| r.stage == "reminder") {
            break;
        }
        end_turn(&mut e);
    }
    assert_eq!(
        run_of(&e, FAVOUR).map(|r| r.stage.as_str()),
        Some("reminder")
    );
    assert!(run_of(&e, ZONING).is_some(), "the zoning fight still runs");
    assert_eq!(holding(&e), vec![ZONING.to_string()]);
    plant_flood(&mut e, 0.9);
    let mut raised = false;
    for _ in 0..4 {
        end_turn(&mut e);
        if run_of(&e, FLOOD).is_some() || summary_of(&e, FLOOD).is_some() {
            raised = true;
            break;
        }
    }
    assert!(raised, "the flood was kept out beside a waiting debt");
}

#[test]
fn a_crisis_is_never_kept_out_of_a_place_by_matters() {
    let c = kit::only(&[ZONING, FAVOUR, FLOOD]);
    assert_eq!(c.arc(FLOOD).unwrap().rank, ArcRank::Crisis);
    assert_eq!(c.arc(ZONING).unwrap().rank, ArcRank::Matter);
    let (raised, full) = crowded_flood(&c);
    assert!(raised, "the flood was kept out by {full:?}");

    // The same world with the flood ranked as a matter: the places are
    // full, and it waits (its owning system resolves the water alone). The
    // favour's debt keeps its place while it waits for the call here (no
    // stage aside), so the places stay full for the six turns.
    let mut b = (*c).clone();
    b.arcs.iter_mut().find(|a| a.id == FLOOD).unwrap().rank = ArcRank::Matter;
    for s in &mut b.arcs.iter_mut().find(|a| a.id == FAVOUR).unwrap().stages {
        s.aside = false;
    }
    let (raised, _) = crowded_flood(&Arc::new(b));
    assert!(!raised, "a matter is held back when the places are full");
}

/// A crisis runs beside the standing arc, and outranks it for the
/// chapter's lead while it can still turn: the flood's meeting is the
/// chapter's climax, though the budget round turns in the same chapter.
/// The round is raised all the same (a standing arc is outside the cap),
/// and each ends by its own rules. (Moved from `budget_round.rs`.)
#[test]
fn a_flood_runs_beside_the_round_and_leads_the_chapter() {
    let c = kit::only(&[ROUND, FLOOD]);
    let flood_def = c.arc(FLOOD).unwrap();
    // A world where the flood's turn comes before the round's (seed 7 before
    // industries, 99 after: one of eleven tried; 106 since the power broker
    // leans on votes, M6 note 27, which puts flood defences in force in
    // seed 99's town before the flood, so its arc has no meeting; 111 since
    // the DEC-106 worries moved the worlds, as `arcs.rs`; 112 since housing
    // by neighbourhood moved the towns: 111's round leads the chapter; 113
    // since mines became rarer, DEC-119; 3, the first of 1 to 4 that does,
    // since the council weighs its votes, DEC-122).
    let mut e = world(&c, 3);
    plant_flood(&mut e, 0.9);
    let mut together = false;
    let mut flood_led = false;
    for _ in 0..40 {
        end_turn(&mut e);
        let st = e.state();
        let flood = run_of(&e, FLOOD);
        together |= flood.is_some() && run_of(&e, ROUND).is_some();
        // While the flood has not turned and its turn is ahead, it leads,
        // whatever else runs.
        if let Some(f) = flood
            && f.turn.is_none()
            && mandate_sim::arcs::turn_ahead(flood_def, &f.stage)
        {
            let lead = st.narrative.chapter.as_ref().and_then(|ch| ch.lead);
            assert_eq!(lead, Some(f.id.0), "{:?}", st.narrative.chapter);
            flood_led = true;
        }
    }
    assert!(together, "the flood and the round ran at once");
    assert!(flood_led);
    let st = e.state();
    let rounds: Vec<_> = st
        .arcs
        .past
        .iter()
        .filter(|p| p.template == ROUND)
        .collect();
    assert!(!rounds.is_empty(), "the round ended by its own rules");
    // The first chapter's climax was the flood's turn, and the round
    // turned inside the same chapter without being it.
    let first = &st.narrative.chapters[0];
    println!("{first:?}");
    assert_eq!(first.climaxes, 1);
    assert_eq!(first.turn.as_deref(), Some("arc.flood/meeting"));
    let turned = rounds[0].turn.as_ref().unwrap().on;
    assert!(turned >= first.start && Some(turned) <= first.closed);
    assert!(st.narrative.chapters.iter().all(|ch| ch.climaxes <= 1));
}

/// The rival's debate is announced as its stage begins, and is there to be
/// held every day until its last, whichever arc leads the chapter (DEC-120).
/// Under the old rule of one scene a chapter, the lead's, it was told and
/// never opened in 20 careers of 64.
#[test]
fn an_announced_debate_can_be_held_whichever_arc_leads() {
    let c = kit::only(&[RIVAL, FAVOUR]);
    let open = |e: &Engine| {
        let r = run_of(e, RIVAL).unwrap();
        let bref = exchange::beat_ref(r, "debate");
        exchange::view::open_scenes(e.state(), &c)
            .iter()
            .any(|(run, b, _)| *run == r.id && *b == bref)
    };
    let (mut turns, mut beside) = (0, 0);
    for seed in 1..=4u64 {
        let mut e = world(&c, seed);
        let (mut announced, mut owed) = (false, false);
        for _ in 0..32 {
            end_turn(&mut e);
            // A debt taken on as the campaign opens is still waiting at the
            // debate.
            if !owed && run_of(&e, RIVAL).is_some() {
                owe_a_favour(&mut e);
                owed = true;
            }
            if run_of(&e, RIVAL).is_none_or(|r| r.stage != "showdown") {
                continue;
            }
            announced = true;
            if exchange::held(&c, run_of(&e, RIVAL).unwrap()) != Some("no") {
                break;
            }
            turns += 1;
            assert!(open(&e), "seed {seed}: announced and not open");
            // The favour, whose table is a scene too, leads the chapter.
            if let Some(favour) = run_of(&e, FAVOUR).map(|r| r.id.0) {
                beside += 1;
                e.setup(|st| st.narrative.chapter.as_mut().unwrap().lead = Some(favour));
                assert!(open(&e), "seed {seed}: shut because another arc leads");
            }
        }
        assert!(announced, "seed {seed}: no debate was called");
        // Never gone to: the empty chair, and nothing left to go to.
        let r = run_of(&e, RIVAL).unwrap();
        assert_eq!(exchange::held(&c, r), Some("absent"));
        assert_eq!(exchange::clock_ahead(&c, r), None);
        assert!(!open(&e));
    }
    println!("a debate open on {turns} turns, on {beside} beside a debt that led");
    assert!(turns >= 4 && beside > 0, "{turns}, {beside}");
}
