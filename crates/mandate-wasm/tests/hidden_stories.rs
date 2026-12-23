//! A storyline's hidden stage is told nowhere until the player learns of it
//! (DEC-091; the audit of 2026-12-23, item 5): not in the Overview's recent
//! developments, not in a night's or a skip's summary, and not by "Why?",
//! asked of it or reached from what it led to. Learned of, it is told.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use mandate_content::ContentBundle;
use mandate_content::act::SkipTargetKind;
use mandate_protocol::{overview, recap_view, skip_summary_view, why_view};
use mandate_sim::Engine;
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::finance::audit;
use mandate_testkit::{self as kit, only, pack, world};
use std::collections::BTreeSet;
use std::sync::Arc;

const ARC: &str = "arc.missing_money";
/// The hidden stage's own line: "… { $suspect } signed for them."
const SIGNS: &str = "arc-missing-signs";
/// A small world whose home town casts every role.
const SEED: u64 = 3;

/// Money goes missing at the player's home; the first turn after has the
/// story in its hidden stage.
fn signs() -> Engine {
    let mut e = world(&only(&[ARC]), SEED);
    let (c, at) = (e.content_arc(), kit::town(&e));
    e.setup(|st| {
        audit::plant(st, &c, at, Some(true)).expect("a case at home");
    });
    let run = kit::raised(&mut e, ARC);
    assert_eq!(run.stage, "signs");
    e
}

fn told(e: &Engine) -> Vec<String> {
    let v = overview(e);
    v.recent_events.into_iter().map(|x| x.text_key).collect()
}

/// Every line of the night's recap and the last skip's summary, as text.
fn summaries(e: &Engine) -> String {
    let recap = serde_json::to_string(&recap_view(e, None)).unwrap();
    recap + &serde_json::to_string(&skip_summary_view(e)).unwrap()
}

fn stage_event(e: &Engine, stage: &str) -> Option<EventId> {
    e.state()
        .events
        .iter()
        .find(|x| {
            matches!(&x.kind, EventKind::ArcStage { template, stage: s, .. }
                if template == ARC && s == stage)
        })
        .map(|x| x.id)
}

#[test]
fn a_hidden_stage_is_told_nowhere_until_it_is_known() {
    let mut e = signs();
    let id = stage_event(&e, "signs").unwrap();
    assert!(!told(&e).iter().any(|k| k == SIGNS), "{:?}", told(&e));
    assert!(why_view(&e, id.0, None).is_none());
    let s = summaries(&e);
    assert!(!s.contains("arc-missing"), "{s}");
    // Learned of (the lab's switch: everything known), it is told.
    e.set_lab_omniscient(true);
    assert!(told(&e).iter().any(|k| k == SIGNS), "{:?}", told(&e));
    assert!(why_view(&e, id.0, None).is_some());
    e.set_lab_omniscient(false);
    // Out in the open, the story is told; how it began stays unread, and
    // "Why?" on the find does not name who signed.
    for _ in 0..40 {
        if kit::run_of(&e, ARC).is_none_or(|r| r.stage != "signs") {
            break;
        }
        kit::end_turn(&mut e);
        assert!(!told(&e).iter().any(|k| k == SIGNS));
    }
    let find = stage_event(&e, "find").expect("the audit found it");
    assert!(told(&e).iter().any(|k| k == "arc-missing-find"));
    assert!(!told(&e).iter().any(|k| k == SIGNS));
    let why = why_view(&e, find.0, None).unwrap();
    assert!(why.chain.iter().all(|s| s.text_key != SIGNS));
    assert!(why.chain.len() > 1, "what lay behind it is still walked to");
}

#[test]
fn a_skip_does_not_announce_a_story_still_hidden() {
    let mut e = world(&only(&[ARC]), SEED);
    let (c, at) = (e.content_arc(), kit::town(&e));
    e.setup(|st| {
        audit::plant(st, &c, at, Some(true)).expect("a case at home");
    });
    // (An interrupt stops a skip: on again until the story is raised.)
    for _ in 0..12 {
        e.skip_with(SkipTargetKind::EndOfTerm, None, &mut |_| true)
            .unwrap();
        if stage_event(&e, "signs").is_some() {
            break;
        }
    }
    // The skip ran over the raising, and the story is still in its signs.
    assert!(stage_event(&e, "signs").is_some(), "raised in the skip");
    let run = kit::run_of(&e, ARC).unwrap();
    assert_eq!(run.stage, "signs");
    let s = summaries(&e);
    assert!(!s.contains("arc-missing"), "{s}");
}

/// The audit's own case: the whole game, idle, from seed 7 (its money goes
/// missing around turn 17) and beyond it. No line a player reads there is a
/// hidden stage's.
#[test]
fn an_idle_game_never_reads_a_hidden_stage() {
    let c: Arc<ContentBundle> = Arc::new(pack());
    let hidden: BTreeSet<&str> = c
        .arcs
        .iter()
        .flat_map(|a| a.stages.iter())
        .filter(|s| s.hidden)
        .map(|s| s.key.as_str())
        .collect();
    assert!(hidden.contains(SIGNS));
    let mut entered = 0;
    for seed in [3, 7, 11] {
        let mut e = world(&c, seed);
        for _ in 0..24 {
            kit::end_turn(&mut e);
            for k in told(&e) {
                assert!(!hidden.contains(k.as_str()), "seed {seed}: {k}");
            }
        }
        entered += (e.state().events.iter())
            .filter(|x| {
                matches!(&x.kind, EventKind::ArcStage { template, stage, .. }
                    if c.arc(template).and_then(|a| a.stage(stage)).is_some_and(|s| s.hidden))
            })
            .count();
    }
    println!("hidden stages entered: {entered}");
    assert!(entered > 0, "no world entered a hidden stage");
}
