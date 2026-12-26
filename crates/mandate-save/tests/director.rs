//! The director's variety and pacing cycle (E2, DEC-097 §3) and the save
//! file: the cycle survives it.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{bundle::read_dir_sources, load};
use mandate_save::*;
use mandate_sim::Command;
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::Arc;

fn content() -> Arc<mandate_content::ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    Arc::new(load(&src).unwrap().0)
}

fn req() -> SaveRequest {
    SaveRequest {
        run_id: "00112233445566778899aabbccddeeff".into(),
        revision: 1,
        parent_revision: None,
        device_id: "test-device".into(),
        saved_at: "2026-01-01T00:00:00Z".into(),
        protocol_version: 1,
        run_mode: RunMode::Ironman,
    }
}

/// A game a year and a half into play, with decisions answered by default.
fn played(seed: u64) -> mandate_sim::Engine {
    let mut e = generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        content(),
    )
    .unwrap();
    for _ in 0..40 {
        e.apply(Command::EndTurn).unwrap();
    }
    e
}

#[test]
fn the_pacing_cycle_survives_a_save() {
    let mut e = played(5);
    let n = &e.state().narrative;
    assert!(n.phase.is_some() && !n.phase_log.is_empty());
    assert!(!n.uses.is_empty() && !n.answers.is_empty());
    assert!(n.chapter.as_ref().unwrap().theme.is_some());
    let (bytes, meta) = encode(e.state(), &req()).unwrap();
    assert_eq!(meta.format_version, SAVE_FORMAT_VERSION);
    let (back, _) = decode(&bytes).unwrap();
    assert_eq!(back.hash(), e.state_hash());
    assert_eq!(back.narrative, *n);
    let mut loaded = mandate_sim::Engine::from_state(back, e.content_arc()).unwrap();
    for _ in 0..6 {
        e.apply(Command::EndTurn).unwrap();
        loaded.apply(Command::EndTurn).unwrap();
    }
    assert_eq!(loaded.state_hash(), e.state_hash());
}
