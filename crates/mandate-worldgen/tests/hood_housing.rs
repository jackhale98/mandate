#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Housing by neighbourhood (DEC-116) in played worlds: every town's
//! housing is split over its neighbourhoods, the town's figures stay their
//! sums month after month, movers settle where homes stand empty (the
//! control: the same world without the empty homes), and a homes programme
//! with an `area` builds there (the control: the same programme with no
//! area, and none).

use mandate_core::math::PortableFloat;
use mandate_sim::Engine;
use mandate_sim::economy::housing::Housing;
use mandate_sim::policy::{Clause, PolicyInstance, PolicyInstanceId, PolicyStatus};
use mandate_sim::world::NeighborhoodId;
use mandate_testkit::{self as kit, no_arcs, world};

const SEED: u64 = 3;

fn sums_hold(h: &Housing) {
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().pmax(1.0);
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
            assert_eq!(
                ids, mu.neighborhoods,
                "town {m} split by its neighbourhoods"
            );
            sums_hold(h);
            assert!(
                h.hoods.iter().all(|x| x.stock > 0.0),
                "turn {turn}, town {m}"
            );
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

/// Enact a homes programme of the home town now, with an area or none
/// (as the lab puts laws on the statute book; the engine implements it).
fn programme(e: &mut Engine, units: f64, area: Option<NeighborhoodId>) -> PolicyInstanceId {
    let town = kit::home(e);
    let mut id = PolicyInstanceId(0);
    e.setup(|st| {
        id = st.policy.ids.alloc();
        let date = st.calendar.date;
        st.policy.instances.push(PolicyInstance {
            id,
            template: "policy.affordable_housing".into(),
            tier: mandate_content::TierKey::Local,
            jurisdiction: town.0,
            sponsor: None,
            params: [("units".to_string(), units)].into_iter().collect(),
            clauses: area
                .map(|h| {
                    vec![Clause::Area {
                        neighborhoods: vec![h],
                    }]
                })
                .unwrap_or_default(),
            status: PolicyStatus::Enacted,
            stage: 1,
            next_stage_on: None,
            votes: Vec::new(),
            introduced_on: Some(date),
            enacted_on: Some(date),
            progress: 0.0,
            awareness: 0.1,
            end_reason: None,
            cause: None,
            ledger: Default::default(),
            family: None,
            estimate: None,
            claims: None,
            need: None,
        });
    });
    id
}

/// One neighbourhood's homes and vacancy in the home town.
fn homes_in(e: &Engine, hood: NeighborhoodId) -> (f64, f64) {
    let x = e.state().economy.munis[kit::home(e).index()]
        .housing
        .hood(hood)
        .unwrap()
        .clone();
    (x.stock, x.vacancy)
}

fn town_grew(e: &Engine) -> f64 {
    let h = &e.state().economy.munis[kit::home(e).index()].housing;
    h.stock / f64::from(h.baseline_stock.max(1)) - 1.0
}

fn fund(e: &mut Engine, id: PolicyInstanceId) {
    e.setup(|st| {
        if let Some(x) = st.finance.appropriations.get_mut(&id.0) {
            x.funded_share = 1.0;
        }
    })
}

#[test]
fn a_programme_with_an_area_changes_that_neighbourhood() {
    // Three copies of one world for two years: a homes programme for one
    // neighbourhood, the same programme with no area (the control: the
    // town's homes, built where builders would), and none. Funded in full
    // each turn, as the law-marks tests do.
    let units = 600.0;
    let fresh = || world(&no_arcs(), SEED);
    let mut a = fresh();
    let town = kit::home(&a).index();
    let hoods = a.state().world.municipalities[town].neighborhoods.clone();
    // The smallest neighbourhood with people, so the programme is felt.
    let here = *hoods
        .iter()
        .filter(|h| adults(&a, h.index()) > 500)
        .min_by_key(|h| adults(&a, h.index()))
        .unwrap();
    let mut c = fresh();
    let mut n = fresh();
    let pa = programme(&mut a, units, Some(here));
    let pc = programme(&mut c, units, None);
    let start: Vec<(f64, f64)> = hoods.iter().map(|h| homes_in(&a, *h)).collect();
    for _ in 0..110 {
        kit::end_turn(&mut a);
        kit::end_turn(&mut c);
        kit::end_turn(&mut n);
        fund(&mut a, pa);
        fund(&mut c, pc);
    }
    let i = hoods.iter().position(|h| *h == here).unwrap();
    let grew = |e: &Engine, j: usize| homes_in(e, hoods[j]).0 / start[j].0 - 1.0;
    let (ga, gc, gn) = (grew(&a, i), grew(&c, i), grew(&n, i));
    let others = |e: &Engine| {
        (0..hoods.len())
            .filter(|j| *j != i)
            .map(|j| grew(e, j))
            .fold(f64::MIN, f64::pmax)
    };
    eprintln!(
        "area: here {:.4} (vacancy {:.4}), elsewhere at most {:.4}; no area: here {:.4} (vacancy {:.4}); none: here {:.4} (vacancy {:.4}); town {:.4} / {:.4} / {:.4}",
        ga,
        homes_in(&a, here).1,
        others(&a),
        gc,
        homes_in(&c, here).1,
        gn,
        homes_in(&n, here).1,
        town_grew(&a),
        town_grew(&c),
        town_grew(&n),
    );
    // More homes here than anywhere else in the town, and than the same
    // programme gives it with no area, or no programme at all.
    assert!(ga > others(&a), "{ga} vs {}", others(&a));
    assert!(ga > gc + 0.005 && ga > gn + 0.005, "{ga} vs {gc}, {gn}");
    // Less pressure here: more homes stand empty than in the control.
    assert!(homes_in(&a, here).1 > homes_in(&c, here).1);
    // The town as a whole gains about what the control does.
    assert!((town_grew(&a) - town_grew(&c)).abs() < 0.01);
}
