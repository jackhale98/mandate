//! Staged arcs (A1, DEC-109) and the save file: a run in progress survives a
//! save and plays on as the game that was not saved.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{bundle::read_dir_sources, load};
use mandate_save::*;
use mandate_sim::actions::{Action, PlayerCommand};
use mandate_sim::arcs::beats::{self, BeatAction};
use mandate_sim::environment::{DeferredHazard, HazardKind};
use mandate_sim::talk::TalkTarget;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::Arc;

/// The base pack with the flood arc alone: these are the flood's tests
/// (task A1). The folded storylines have their own (`storylines.rs`).
fn content() -> Arc<mandate_content::ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    let mut b = load(&src).unwrap().0;
    b.arcs.retain(|a| a.id == "arc.flood");
    Arc::new(b)
}

fn req() -> SaveRequest {
    SaveRequest {
        run_id: "00112233445566778899aabbccddeeff".into(),
        revision: 1,
        parent_revision: None,
        device_id: "test-device".into(),
        saved_at: "2026-01-01T00:00:00Z".into(),
        protocol_version: 1,
        run_mode: RunMode::Story,
    }
}

/// A flood strikes the player's town at the next monthly hazard step.
fn plant_flood(e: &mut Engine) {
    let town = mandate_sim::player::home(e.state()).unwrap().0;
    let max = e.content().director.chance.hazard_max_defer_days;
    e.setup(|st| {
        let drawn = mandate_core::SimDate(st.calendar.date.0.saturating_sub(max + 1));
        st.environment.deferred.push(DeferredHazard {
            municipality: town,
            kind: HazardKind::Flood,
            severity: 0.9,
            drawn,
            hold_event: None,
        });
    });
}

/// One turn of a player who takes every beat a run offers (the first
/// option of a decision), then ends the turn.
fn turn(e: &mut Engine) {
    for _ in 0..8 {
        let offers = beats::offers(e.state(), e.content());
        let mut acted = false;
        for o in offers {
            let cmd = match &o.action {
                BeatAction::Visit { verb, .. } => e.route(PlayerCommand::Act {
                    action: Action::Visit { verb: verb.clone() },
                    late_night: false,
                }),
                BeatAction::Decision { decision } => {
                    let st = e.state();
                    let d = st
                        .narrative
                        .decision(mandate_sim::narrative::DecisionId(*decision))
                        .unwrap();
                    let option = e.content().dilemma(&d.template).unwrap().options[0]
                        .id
                        .clone();
                    Command::Player(PlayerCommand::Answer {
                        decision: *decision,
                        option,
                    })
                }
                BeatAction::Ask { ask } => {
                    let st = e.state();
                    let a = st.asks.get(mandate_sim::asks::AskId(*ask)).unwrap();
                    if !a.offered() {
                        continue;
                    }
                    Command::Player(PlayerCommand::RespondAsk {
                        ask: *ask,
                        accept: true,
                    })
                }
                BeatAction::Talk { person, topic } => {
                    let Some(at) = mandate_sim::characters::routines::whereabouts(
                        e.state(),
                        e.content(),
                        *person,
                    ) else {
                        continue;
                    };
                    Command::Player(PlayerCommand::Go {
                        location: at,
                        then: Some(Box::new(PlayerCommand::Talk {
                            to: TalkTarget::Person { person: *person },
                            topic: topic.clone(),
                            about: None,
                            late_night: false,
                        })),
                    })
                }
                // These arcs hold no scene.
                BeatAction::Exchange { .. } => continue,
            };
            if e.apply(cmd).is_ok() {
                acted = true;
                break;
            }
        }
        if !acted {
            break;
        }
    }
    e.apply(Command::EndTurn).unwrap();
}

#[test]
fn a_run_in_progress_survives_a_save() {
    let c = content();
    let mut e = generate(&WorldConfig::new(7, WorldSize::Small), c.clone()).unwrap();
    plant_flood(&mut e);
    for _ in 0..7 {
        turn(&mut e);
    }
    let st = e.state();
    let run = st.arcs.runs.first().expect("a run in progress");
    assert!(!run.done.is_empty() && !run.marks.is_empty(), "{run:?}");
    assert!(
        !st.environment.repairs.is_empty(),
        "the repairs the player pressed for are running"
    );
    // Save, load: the same state, arcs and all.
    let (bytes, meta) = encode(st, &req()).unwrap();
    assert_eq!(meta.format_version, SAVE_FORMAT_VERSION);
    let (loaded, _) = decode(&bytes).unwrap();
    assert_eq!(loaded.arcs, st.arcs);
    assert_eq!(loaded.environment.repairs, st.environment.repairs);
    assert_eq!(loaded.hash(), st.hash());
    // Continue both to the run's end: one state.
    let mut b = Engine::from_state(loaded, c.clone()).unwrap();
    for _ in 0..40 {
        turn(&mut e);
        turn(&mut b);
        assert_eq!(e.state_hash(), b.state_hash());
    }
    assert!(
        e.state().arcs.runs.is_empty() && e.state().arcs.past.len() == 1,
        "the run ended: {:?}",
        e.state().arcs
    );
    assert_eq!(e.state().arcs, b.state().arcs);
}
