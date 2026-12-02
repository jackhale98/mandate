#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Housing by neighbourhood (DEC-116) in played worlds: every town's
//! housing is split over its neighbourhoods, the town's figures stay their
//! sums month after month, and movers settle where homes stand empty (the
//! control: the same world without the empty homes).

use mandate_sim::Engine;
use mandate_sim::economy::housing::Housing;
use mandate_testkit::{self as kit, no_arcs, world};

const SEED: u64 = 3;

fn sums_hold(h: &Housing) {
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(1.0);
    assert!(close(h.stock, h.hoods.iter().map(|x| x.stock).sum()));
    assert!(close(
        h.households,
        h.hoods.iter().map(|x| x.households).sum()
    ));
    for (i, p) in h.pipeline.iter().enumerate() {
        assert!(close(*p, h.hoods.iter().map(|x| x.pipeline[i]).sum()));
    }
    assert!(close(
        h.last_starts,
        h.hoods.iter().map(|x| x.last_starts).sum()
    ));
}

#[test]
fn every_town_is_the_sum_of_its_neighbourhoods() {
    let mut e = world(&no_arcs(), SEED);
    for turn in 0..10 {
        let st = e.state();
        for (m, mu) in st.world.municipalities.iter().enumerate() {
            let h = &st.economy.munis[m].housing;
            let ids: Vec<_> = h.hoods.iter().map(|x| x.hood).collect();
            assert_eq!(ids, mu.neighborhoods, "town {m} split by its neighbourhoods");
            sums_hold(h);
            assert!(h.hoods.iter().all(|x| x.stock > 0.0), "turn {turn}, town {m}");
        }
        kit::end_turn(&mut e);
    }
}

/// The adults of one neighbourhood of the home town.
fn adults(e: &Engine, hood: usize) -> u64 {
    e.state().population.hoods[hood].adults()
}

#[test]
fn movers_settle_where_homes_stand_empty() {
    // Two copies of one world; in one, a neighbourhood of the home town
    // gains a fifth more homes at once (so they stand empty). Over the
    // next months more of the town's arrivals settle there than in the
    // copy without them.
    let mut a = world(&no_arcs(), SEED);
    let mut b = world(&no_arcs(), SEED);
    let town = kit::home(&a).index();
    let hood = a.state().world.municipalities[town].neighborhoods[0];
    a.setup(|st| {
        let h = &mut st.economy.munis[town].housing;
        let x = h.hoods.iter_mut().find(|x| x.hood == hood).unwrap();
        x.stock *= 1.2;
        h.total();
    });
    let (a0, b0) = (adults(&a, hood.index()), adults(&b, hood.index()));
    assert_eq!(a0, b0);
    for _ in 0..26 {
        kit::end_turn(&mut a);
        kit::end_turn(&mut b);
    }
    let vac = |e: &Engine| {
        e.state().economy.munis[town]
            .housing
            .hood(hood)
            .unwrap()
            .vacancy
    };
    assert!(vac(&a) > vac(&b), "{} vs {}", vac(&a), vac(&b));
    let (a1, b1) = (adults(&a, hood.index()), adults(&b, hood.index()));
    assert!(a1 > b1, "with room {a1}, without {b1} (from {a0})");
}
