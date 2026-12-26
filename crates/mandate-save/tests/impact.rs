//! The impact estimate kept with a law (DEC-111): a law that passes in play
//! carries what its bill said, and it survives a save. The estimate itself
//! sees no future: it is unchanged when the seed, the streams, the held
//! hazards and the hidden facts change.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{bundle::read_dir_sources, load};
use mandate_save::*;
use mandate_sim::policy::Resolved;
use mandate_sim::policy::impact;
use mandate_sim::world::Jurisdiction;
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

/// A law passed in play keeps what its bill said, dated the day it passed,
/// the same way twice, and reads back whole from a save.
#[test]
fn a_law_that_passes_keeps_its_estimate_through_a_save() {
    let c = content();
    let play = || {
        let mut e = generate(
            &WorldConfig {
                seed: 3,
                size: WorldSize::Small,
                scenario: None,
            },
            c.clone(),
        )
        .unwrap();
        let began = e.state().calendar.date;
        for _ in 0..80 {
            e.apply(Command::EndTurn).unwrap();
        }
        (e, began)
    };
    let (e, began) = play();
    assert_eq!(e.state_hash(), play().0.state_hash());
    let passed: Vec<_> = e
        .state()
        .policy
        .instances
        .iter()
        .filter(|p| p.enacted_on.is_some_and(|d| d > began))
        .collect();
    assert!(!passed.is_empty(), "a bill passed within eighty turns");
    for p in &passed {
        let est = p
            .estimate
            .as_ref()
            .expect("a law passed in play keeps its estimate");
        assert_eq!(Some(est.on), p.enacted_on);
        assert!(!est.outcomes.is_empty(), "{}", p.template);
        // Every direct count is filed under a ledger key.
        assert!(est.direct.keys().all(|k| !k.is_empty()));
    }
    let (bytes, _) = encode(e.state(), &req()).unwrap();
    let (back, _) = decode(&bytes).unwrap();
    assert_eq!(back.policy, e.state().policy);
    assert_eq!(back.hash(), e.state().hash());
}

/// Every template's estimate in the player's home town, as frozen bytes.
fn estimates(e: &Engine) -> Vec<(String, impact::Estimate)> {
    let st = e.state();
    let c = e.content();
    let home = mandate_sim::player::home(st).unwrap();
    let r = mandate_sim::scheduler::Reads::of_state(st, c);
    let x = impact::inputs(&r, &st.policy, Jurisdiction::town(home)).expect("a local estimate");
    c.policies
        .values()
        .map(|t| {
            let probe = mandate_sim::policy::probe(t, home.0, &Default::default());
            (
                t.id.to_string(),
                impact::estimate(&x, c, &Resolved::plain(t), &probe),
            )
        })
        .collect()
}

#[test]
fn the_estimate_sees_no_future() {
    let c = content();
    let mut e = generate(
        &WorldConfig {
            seed: 3,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap();
    e.apply(Command::AdvanceDays { days: 200 }).unwrap();
    let before = estimates(&e);
    assert_eq!(before.len(), c.policies.len());
    // Every template says something: a cost or a count, and outcomes.
    for (id, est) in &before {
        assert!(!est.outcomes.is_empty(), "{id}");
        assert!(est.cost.yearly > 0.0 || !est.direct.is_empty(), "{id}");
    }
    // Another seed, other streams, a flood held for next month, and every
    // secret gone or dated differently: none of it is read.
    let home = mandate_sim::player::home(e.state()).unwrap().0;
    e.setup(|st| {
        st.meta.seed ^= 0x5EED_5EED;
        st.rng = mandate_core::RngStreams::new(st.meta.seed);
        st.environment
            .deferred
            .push(mandate_sim::environment::DeferredHazard {
                municipality: home,
                kind: mandate_sim::environment::HazardKind::Flood,
                severity: 0.9,
                drawn: st.calendar.date,
                hold_event: None,
            });
        for h in st.narrative.hidden.iter_mut() {
            h.discoverable_on = Some(st.calendar.date);
            h.surfaced = !h.surfaced;
        }
        st.narrative.hidden.truncate(1);
    });
    let after = estimates(&e);
    assert_eq!(before, after);
    let frozen = |v: &[(String, impact::Estimate)]| {
        serde_json::to_vec(&v.iter().map(|(k, e)| (k, e.freeze())).collect::<Vec<_>>()).unwrap()
    };
    assert_eq!(frozen(&before), frozen(&after));
}
