//! The ground game's memory (E1, DEC-097 §1) and the save file: what the
//! canvass remembers survives it.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{bundle::read_dir_sources, load};
use mandate_save::*;
use mandate_sim::Command;
use mandate_sim::actions::{Action, PlayerCommand};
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

/// A game in which the player has canvassed two ward neighbourhoods.
fn canvassed(seed: u64) -> (mandate_sim::Engine, Vec<u32>) {
    let mut e = generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        content(),
    )
    .unwrap();
    let ward = {
        let st = e.state();
        mandate_sim::policy::ward_hoods(&st.world, st.player.as_ref().unwrap().district())
    };
    let mut done = Vec::new();
    for h in ward.iter().take(2) {
        let cmd = e.route(PlayerCommand::Act {
            action: Action::Canvass {
                neighborhood: *h as u32,
                issue: None,
            },
            late_night: false,
        });
        e.apply(cmd).unwrap();
        done.push(*h as u32);
        e.apply(Command::EndTurn).unwrap();
    }
    (e, done)
}

#[test]
fn the_canvass_memory_survives_a_save() {
    let (mut e, done) = canvassed(5);
    let g = &e.state().player.as_ref().unwrap().ground;
    assert_eq!(
        g.hoods.iter().map(|h| h.hood.0).collect::<Vec<_>>(),
        {
            let mut d = done.clone();
            d.sort();
            d
        },
        "each canvassed neighbourhood is remembered"
    );
    let (bytes, meta) = encode(e.state(), &req()).unwrap();
    assert_eq!(meta.format_version, SAVE_FORMAT_VERSION);
    let (back, _) = decode(&bytes).unwrap();
    assert_eq!(back.hash(), e.state_hash());
    assert_eq!(back.player.as_ref().unwrap().ground, *g);
    // Continuing from the load matches continuing in place.
    let mut loaded = mandate_sim::Engine::from_state(back, e.content_arc()).unwrap();
    for _ in 0..4 {
        e.apply(Command::EndTurn).unwrap();
        loaded.apply(Command::EndTurn).unwrap();
    }
    assert_eq!(loaded.state_hash(), e.state_hash());
}
