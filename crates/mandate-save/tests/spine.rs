//! The causal spine (S1) and the save file: a game saved on the way plays on
//! as the one that was not, and everything recorded names a known cause.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{bundle::read_dir_sources, load};
use mandate_save::*;
use mandate_sim::events::EventKind;
use mandate_sim::spine::{Cause, Link, Thread};
use mandate_sim::{Command, Engine};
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
        run_mode: RunMode::Story,
    }
}

/// A new game, played `turns` turns.
fn game(c: &Arc<mandate_content::ContentBundle>, turns: u32) -> Engine {
    let mut e = generate(
        &WorldConfig {
            seed: 2026,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap();
    for _ in 0..turns {
        e.apply(Command::EndTurn).unwrap();
    }
    e
}

#[test]
fn a_game_saved_on_the_way_plays_on_the_same_and_everything_is_caused() {
    let c = content();
    let began = game(&c, 0).state().events.iter().last().unwrap().id;
    let e = game(&c, 26);
    let half = game(&c, 13);
    let (bytes, meta) = encode(half.state(), &req()).unwrap();
    assert_eq!(meta.format_version, SAVE_FORMAT_VERSION);
    let (st, _) = decode(&bytes).unwrap();
    let mut resumed = Engine::from_state(st, c.clone()).unwrap();
    for _ in 0..13 {
        resumed.apply(Command::EndTurn).unwrap();
    }
    assert_eq!(resumed.state_hash(), e.state_hash());

    let log = &e.state().events;
    let new: Vec<_> = log.iter().filter(|x| x.id > began).collect();
    assert!(new.len() > 50, "a year of events: {}", new.len());
    // Everything recorded names known causes only.
    for x in &new {
        assert!(!x.causes.is_empty(), "{:?}", x.kind);
        assert!(x.causes.iter().all(Cause::is_known), "{:?}", x.kind);
    }
    // A law that expired is linked `ended`, and is its thread's latest event.
    for (x, policy) in new.iter().filter_map(|x| match &x.kind {
        EventKind::PolicyExpired { policy, .. } => Some((x, *policy)),
        _ => None,
    }) {
        assert!(x.links().any(|(_, l)| l == Link::Ended));
        assert_eq!(log.head(Thread::Bill(policy)), Some(x.id));
    }
    // The log stays whole: no link dangles, and each thread's latest event
    // is kept and is the one replaying the log gives. (A thread whose latest
    // event was pruned is forgotten, so replaying can name more of them.)
    for x in log.iter() {
        for (k, _) in x.links() {
            assert!(k < x.id && log.get(k).is_some());
        }
    }
    let replayed = log.replayed_heads();
    assert!(!log.heads().is_empty());
    for h in log.heads() {
        assert!(replayed.contains(h), "{h:?}");
    }
    assert!(log.len() <= mandate_sim::spine::prune::MAX_EVENTS);
}
