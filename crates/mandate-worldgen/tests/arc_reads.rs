#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! Reads of a neighbourhood for a neighbourhood's matter (arc reach,
//! 2026-12-02; DEC-116, DEC-098):
//!
//! - a `concern` of `any_area` holds where some neighbourhood of the town
//!   ranks the worry among its top, whatever the town's ranking;
//! - `housing` with `tightest` reads the neighbourhood with the fewest
//!   homes standing empty, and tells the town's figures;
//! - an `area` role picked `most_worried` or `tightest` is that
//!   neighbourhood: the zoning fight and the developer are told where the
//!   worry and the shortage are.

use mandate_content::{Condition, ContentBundle};
use mandate_sim::Engine;
use mandate_sim::arcs::ArcActor;
use mandate_sim::concerns::{self, Scope};
use mandate_sim::condition::{self, Args, Ctx};
use mandate_sim::world::{Area, Jurisdiction, NeighborhoodId};
use mandate_testkit::{self as kit, pack, world};
use std::sync::Arc;

/// Small worlds read (none is chosen for a feature: every assertion is
/// checked against the state read independently).
const SEEDS: std::ops::RangeInclusive<u64> = 1..=6;

fn parse(s: &str) -> Condition {
    serde_json::from_str(s).unwrap()
}

fn holds(e: &Engine, at: Jurisdiction, c: &str) -> (bool, Args) {
    let content = e.content().clone();
    condition::on_state(e.state(), &content, |v| {
        let cx = Ctx::new(v, None, Some(at));
        let mut args = Args::new();
        let ok = condition::holds(&cx, &parse(c), &mut args);
        (ok, args)
    })
}

/// Where a concern stands among a neighbourhood's measured worries (0 the
/// strongest), if anyone there worries about it.
fn place_in(e: &Engine, c: &ContentBundle, hood: usize, concern: usize) -> Option<usize> {
    let st = e.state();
    let r = concerns::ranked(
        &st.population,
        c,
        &st.world,
        Scope::Neighbourhood(NeighborhoodId(hood as u32)),
        mandate_content::condition::Worry::Measured,
    );
    concerns::place(&r, concern).map(|p| p.0)
}

#[test]
fn a_worry_of_any_neighbourhood_holds_where_one_ranks_it_top() {
    let c = Arc::new(pack());
    let (mut seen_held, mut seen_not) = (0, 0);
    for seed in SEEDS {
        let e = world(&c, seed);
        let at = kit::town(&e);
        let hoods = at.hoods(&e.state().world);
        assert!(hoods.len() > 1, "seed {seed}: a town of one neighbourhood");
        for (i, k) in c.concerns.iter().enumerate() {
            for top in [1usize, 2] {
                let want = hoods
                    .iter()
                    .any(|h| place_in(&e, &c, *h, i).is_some_and(|p| p < top));
                let (ok, args) = holds(
                    &e,
                    at,
                    &format!(
                        r#"{{ "type": "concern", "of": "any_area", "concern": "{}", "top": {top} }}"#,
                        k.id
                    ),
                );
                assert_eq!(ok, want, "seed {seed}: {} top {top}", k.id);
                if ok {
                    assert_eq!(args["concern_key"], k.name_key);
                    seen_held += 1;
                } else {
                    seen_not += 1;
                }
            }
        }
    }
    assert!(
        seen_held > 0 && seen_not > 0,
        "{seen_held} held, {seen_not} not"
    );
}

#[test]
fn the_tightest_neighbourhood_is_read_and_the_town_is_told() {
    let c = Arc::new(pack());
    let mut e = world(&c, 3);
    let at = kit::town(&e);
    let m = kit::home(&e);
    let hoods = at.hoods(&e.state().world);
    // One neighbourhood with almost no empty homes; the town barely moves.
    let tight = NeighborhoodId(hoods[hoods.len() - 1] as u32);
    e.setup(|st| {
        let h = &mut st.economy.munis[m.index()].housing;
        h.hoods
            .iter_mut()
            .find(|x| x.hood == tight)
            .unwrap()
            .vacancy = 0.004;
    });
    let town_vac = e.state().economy.munis[m.index()].housing.vacancy;
    assert!(town_vac > 0.01, "the town's own vacancy {town_vac}");
    let (ok, a) = holds(
        &e,
        at,
        r#"{ "type": "housing", "tightest": true, "max_vacancy": 0.01 }"#,
    );
    assert!(ok, "{a:?}");
    assert_eq!(a["area_vacancy"], "0.4");
    // `$vacancy` is the town's (the text names the town).
    let v: f64 = a["vacancy"].parse().unwrap();
    assert!((v - town_vac * 100.0).abs() < 0.051, "{a:?}");
    // The town's own read does not hold; nor the tightest above its share.
    assert!(!holds(&e, at, r#"{ "type": "housing", "max_vacancy": 0.01 }"#).0);
    assert!(
        !holds(
            &e,
            at,
            r#"{ "type": "housing", "tightest": true, "max_vacancy": 0.003 }"#
        )
        .0
    );
    // The developer's neighbourhood is that one.
    let cast = condition::on_state(e.state(), &c, |v| {
        mandate_sim::arcs::cast::cast(v, at, c.arc("arc.developer").unwrap())
    });
    if let Some(cast) = cast {
        let hood = cast.iter().find(|x| x.role == "hood").unwrap();
        assert_eq!(
            hood.actor,
            ArcActor::Area {
                area: Area::Hood { id: tight }
            }
        );
    }
}

#[test]
fn the_zoning_fight_is_told_where_housing_worries_most() {
    let c = Arc::new(pack());
    let housing = c.concern_index("concern.housing").unwrap();
    let mut told = 0;
    for seed in SEEDS {
        let e = world(&c, seed);
        let at = kit::town(&e);
        let Some(cast) = condition::on_state(e.state(), &c, |v| {
            mandate_sim::arcs::cast::cast(v, at, c.arc("arc.zoning").unwrap())
        }) else {
            continue;
        };
        let Some(ArcActor::Area {
            area: Area::Hood { id },
        }) = cast.iter().find(|x| x.role == "hood").map(|x| x.actor)
        else {
            panic!("seed {seed}: the zoning fight's neighbourhood")
        };
        let best = at
            .hoods(&e.state().world)
            .into_iter()
            .filter_map(|h| place_in(&e, &c, h, housing))
            .min();
        assert_eq!(
            place_in(&e, &c, id.index(), housing),
            best,
            "seed {seed}: housing ranks higher elsewhere"
        );
        told += 1;
    }
    assert!(told > 0);
}
