//! NPC schemes (E4; ENGAGEMENT §4.5; DEC-033 B): schemes are arcs that
//! advance on what NPCs really did (the deeds log), whatever the player
//! knows of the schemer's plans (K6, DEC-091), and a game with them is
//! deterministic: run A = run B = save, load and continue.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::bundle::read_dir_sources;
use mandate_content::knowledge::Level;
use mandate_content::{ContentBundle, load};
use mandate_save::*;
use mandate_sim::player::knowledge::{Source, Subject};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::Arc;

fn content() -> Arc<ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    Arc::new(load(&src).unwrap().0)
}

fn game(seed: u64, c: &Arc<ContentBundle>) -> Engine {
    generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap()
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

/// The state without the player's ledger.
fn world(e: &Engine) -> serde_json::Value {
    let mut v = serde_json::to_value(e.state()).unwrap();
    v.pointer_mut("/player")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("knowledge");
    v
}

/// The player knows both schemers' plans at `level` (test setup).
fn know_plans(e: &mut Engine, level: Level) {
    e.setup(|st| {
        let on = st.calendar.date;
        let p = st.player.as_mut().unwrap();
        let town = p.home();
        let k = &mut p.knowledge;
        k.lab_omniscient = false;
        for s in [Subject::Broker { town }, Subject::RivalPlans { town }] {
            k.entries.remove(&s);
            k.learn(s, level, on, Source::Lab);
        }
    });
}

fn is_scheme(c: &ContentBundle, template: &str) -> bool {
    c.arcs
        .iter()
        .any(|d| d.id == template && d.scheme.is_some())
}

/// Every scheme stage seen, as (day, run, template, stage), in order.
fn note(e: &Engine, seen: &mut Vec<(u32, u32, String, String)>) {
    let st = e.state();
    let c = e.content();
    for r in st.arcs.runs.iter().filter(|r| is_scheme(c, &r.template)) {
        let key = (r.since.0, r.id.0, r.template.clone(), r.stage.clone());
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    for p in st.arcs.past.iter().filter(|p| is_scheme(c, &p.template)) {
        let key = (p.ended.0, p.id.0, p.template.clone(), p.exit.clone());
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
}

const DAYS: u32 = 720;

fn play(e: &mut Engine, days: u32, seen: &mut Vec<(u32, u32, String, String)>) {
    let end = e.state().calendar.date.add_days(days);
    while e.state().calendar.date < end {
        e.apply(Command::EndTurn).unwrap();
        note(e, seen);
    }
}

/// K6 for schemes: a player who knows both schemers' plans and one who
/// knows nothing of them, with the same commands, live in the same world;
/// the schemes take the same stages on the same days.
#[test]
fn schemes_advance_identically_whatever_the_player_knows() {
    let c = content();
    let mut advanced = 0;
    for seed in [5u64, 61, 2026] {
        let mut blind = game(seed, &c);
        let mut knowing = game(seed, &c);
        know_plans(&mut blind, Level::Unknown);
        know_plans(&mut knowing, Level::Known);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for _ in 0..(DAYS / 180) {
            play(&mut blind, 180, &mut a);
            play(&mut knowing, 180, &mut b);
            assert_eq!(world(&blind), world(&knowing), "seed {seed}");
        }
        assert_eq!(a, b, "seed {seed}: scheme stages");
        let runs: std::collections::BTreeSet<u32> = a.iter().map(|s| s.1).collect();
        // A run that took more than its opening stage.
        if runs
            .iter()
            .any(|id| a.iter().filter(|s| s.1 == *id).count() > 1)
        {
            advanced += 1;
        }
        // The deeds log stays bounded and sorted.
        let deeds = &blind.state().politics.npc_deeds;
        assert!(deeds.len() <= mandate_sim::politics::deeds::NPC_DEEDS_CAP);
        assert!(deeds.windows(2).all(|w| w[0].on <= w[1].on), "seed {seed}");
        assert!(!deeds.is_empty(), "seed {seed}: NPCs did things");
    }
    assert!(advanced > 0, "a scheme advanced in some seed");
}

/// Run A = run B = save, load and continue, with schemes and deeds in the
/// state at the save.
#[test]
fn schemes_are_deterministic_across_save_and_load() {
    let c = content();
    let seed = 61;
    let mut a = game(seed, &c);
    let mut b = game(seed, &c);
    let (mut sa, mut sb) = (Vec::new(), Vec::new());
    play(&mut a, 400, &mut sa);
    play(&mut b, 400, &mut sb);
    assert_eq!(a.state_hash(), b.state_hash(), "run A = run B");
    assert!(
        !b.state().politics.npc_deeds.is_empty(),
        "deeds are in the save"
    );
    let (bytes, _) = encode(b.state(), &req()).unwrap();
    let (state, _) = decode(&bytes).unwrap();
    assert_eq!(state.hash(), b.state_hash(), "round trip");
    let mut b2 = Engine::from_state(state, c).unwrap();
    play(&mut a, 300, &mut sa);
    play(&mut b2, 300, &mut sb);
    assert_eq!(a.state_hash(), b2.state_hash(), "save, load and continue");
    assert_eq!(sa, sb, "scheme stages");
    assert!(!sa.is_empty(), "a scheme ran");
}
