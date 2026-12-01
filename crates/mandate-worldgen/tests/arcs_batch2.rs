#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The second batch of the dozen staged arcs (STAGED_ARCS §8 items 12 and
//! 2; DEC-109): the buyer and the water. For each, in a world that raises
//! it by itself (each arc alone, the harness's `only`):
//!
//! - it is raised by simulated state with its own people and places, and
//!   its first stage offers something to do;
//! - a passive player and an engaged one (every lever, the stand-in's)
//!   reach different exits, with the difference in simulated state;
//! - one hash: the engaged game twice, and through save and load.
//!
//! And the buyer's economy request (`Effect::Investment`): in a twin of a
//! world, the request brings a works' reopening forward; without it, or
//! where no works waits, the world is unchanged.
//!
//! Seeds are worlds that raise the arc at the player's home within the
//! harness's wait, as measured on 2026-12-01 with the base pack (the
//! grader's `arcs grade --seeds 16`); a world that moves is chosen again
//! by what the test needs, never by loosening what it asserts.

use mandate_sim::Engine;
use mandate_sim::arcs::{ArcActor, beats};
use mandate_sim::economy::plants;
use mandate_sim::scheduler::{Effect, Request};
use mandate_sim::spine::{Cause, Process};
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{self as kit, Policy, me, no_arcs, only, world};

/// Turns enough for either arc's longest path (the buyer's: two clocks of
/// up to 56 and 84 days, then up to 70 days signing).
const TURNS: u32 = 90;

/// The beat ids a run of `template` offered on the day it was raised.
fn offered(e: &Engine, template: &str) -> Vec<String> {
    let c = e.content().clone();
    let r = kit::run_of(e, template).unwrap();
    beats::offers(e.state(), &c)
        .iter()
        .filter(|o| o.run == r.id)
        .map(|o| o.beat.beat.clone())
        .collect()
}

/// One hash: the engaged game played twice from the same world, and the
/// same game through a save (the state as JSON) and a load.
fn one_hash(template: &str, seed: u64) {
    let c = only(&[template]);
    let play = |turns: u32| {
        let mut e = world(&c, seed);
        kit::raised(&mut e, template);
        kit::play(&mut e, template, Policy::BEST, turns);
        e
    };
    let mut a = play(6);
    let b = play(6);
    assert_eq!(a.state_hash(), b.state_hash(), "{template}: twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: loaded");
    kit::play(&mut a, template, Policy::BEST, 12);
    kit::play(&mut h, template, Policy::BEST, 12);
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: after a load");
}

/// End turns until the calendar's month has turned `n` times.
fn months(e: &mut Engine, n: u32) {
    for _ in 0..n {
        let m = e.state().calendar.date.calendar().month;
        while e.state().calendar.date.calendar().month == m {
            kit::end_turn(e);
        }
    }
}

// --- The buyer ---------------------------------------------------------------------------

const BUYER: &str = "arc.buyer";
/// A small world whose home town has a closed works with investment
/// gathered toward it (three quarters of a plant's size, and no more
/// coming) from the start (the grader's seed 10).
const BUYER_SEED: u64 = 10;

#[test]
fn a_firm_looks_at_a_closed_works_with_its_own_people() {
    let c = only(&[BUYER]);
    let mut e = world(&c, BUYER_SEED);
    let r = kit::raised(&mut e, BUYER);
    assert_eq!(r.stage, "looking");
    let st = e.state();
    let home = kit::home(&e);
    // The works is the one the town's investment would take.
    let Some(ArcActor::Place { id }) = r.actor("site") else {
        panic!("no works cast: {:?}", r.cast)
    };
    let works = plants::waiting_works(&st.economy, &c, home).unwrap();
    assert_eq!(works.place, id);
    let share = plants::pool_share(&st.economy, &c, &st.world, home).unwrap();
    assert!(share >= 0.25, "{share}");
    // The other town is another town of the same region.
    let Some(ArcActor::Jurisdiction {
        at: Jurisdiction::Municipality { id: other },
    }) = r.actor("rival")
    else {
        panic!("no other town: {:?}", r.cast)
    };
    assert_ne!(other, home);
    assert_eq!(
        st.world.municipalities[other.index()].region,
        st.world.municipalities[home.index()].region
    );
    for p in ["steward", "manager", "ratepayer"] {
        assert!(r.person(p).is_some(), "{p}");
    }
    let o = offered(&e, BUYER);
    for b in ["walk", "terms", "cost"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn a_passive_player_sees_the_firm_go_and_an_engaged_one_the_works_reopen() {
    let c = only(&[BUYER]);
    let played = kit::exits(
        &c,
        BUYER_SEED,
        BUYER,
        &|_| {},
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {BUYER_SEED}: passive {p}, engaged {g}");
    assert!(["gone", "elsewhere"].contains(&p.as_str()), "{p}");
    assert_eq!(g, "bought");
    // The difference is in the world: a works is open at the engaged
    // player's site, and the passive player's stays boarded.
    let open_at_site = |e: &Engine| {
        let site = kit::summary_of(e, BUYER)
            .and_then(|s| s.cast.iter().find(|x| x.role == "site").map(|x| x.actor));
        let Some(ArcActor::Place { id }) = site else {
            panic!("no site")
        };
        plants::at_place(&e.state().economy, id).is_some_and(|p| p.is_open())
    };
    let mut passive = world(&c, BUYER_SEED);
    kit::raised(&mut passive, BUYER);
    kit::play(&mut passive, BUYER, Policy::PASSIVE, TURNS);
    let mut engaged = world(&c, BUYER_SEED);
    kit::raised(&mut engaged, BUYER);
    kit::play(&mut engaged, BUYER, Policy::BEST, TURNS);
    assert!(!open_at_site(&passive), "the passive player's works stays shut");
    assert!(open_at_site(&engaged), "the engaged player's works is open");
    let marks = &kit::summary_of(&engaged, BUYER).unwrap().marks;
    assert!(marks.contains(&"offered".to_string()), "{marks:?}");
    let steward = kit::summary_of(&engaged, BUYER)
        .and_then(|s| s.cast.iter().find(|x| x.role == "steward").map(|x| x.actor))
        .and_then(|a| match a {
            ArcActor::Person { id } => Some(id),
            _ => None,
        })
        .unwrap();
    let op = |e: &Engine| mandate_sim::characters::opinion(&e.state().politics, steward, me(e));
    assert!(
        op(&engaged) > op(&passive),
        "{} vs {}",
        op(&engaged),
        op(&passive)
    );
}

#[test]
fn the_buyer_is_one_hash_twice_and_through_save_and_load() {
    one_hash(BUYER, BUYER_SEED);
}

/// The economy's request: a firm's investment brought forward to the
/// works waiting in a town. In a twin of the same world (no arcs), the
/// request opens the works at the month's turn, where the pool alone would
/// not have; a request for a town with no works waiting changes nothing,
/// and neither does no request (the twin's hash is the untouched world's).
#[test]
fn the_investment_request_brings_a_reopening_forward_and_nothing_else() {
    let c = no_arcs();
    let base = world(&c, BUYER_SEED);
    let home = kit::home(&base);
    let st = base.state();
    let works = plants::waiting_works(&st.economy, &c, home).unwrap().place;
    let share = plants::pool_share(&st.economy, &c, &st.world, home).unwrap();
    assert!((0.25..1.0).contains(&share), "{share}");
    // A town of the world with no works waiting.
    let idle = st
        .world
        .municipalities
        .iter()
        .find(|m| plants::waiting_works(&st.economy, &c, m.id).is_none())
        .unwrap()
        .id;
    let ask = |e: &mut Engine, m: u32| {
        e.setup(|st| {
            st.arcs.deferred.push(Request {
                effect: Effect::Investment {
                    municipality: m,
                    share: 0.5,
                },
                cause: Cause::Process(Process::Arcs),
            })
        })
    };
    let mut with = world(&c, BUYER_SEED);
    ask(&mut with, home.0);
    let mut without = world(&c, BUYER_SEED);
    let mut elsewhere = world(&c, BUYER_SEED);
    ask(&mut elsewhere, idle.0);
    for e in [&mut with, &mut without, &mut elsewhere] {
        months(e, 2);
    }
    let open = |e: &Engine| plants::at_place(&e.state().economy, works).is_some_and(|p| p.is_open());
    assert!(open(&with), "the request opened the works");
    assert!(!open(&without), "the pool alone did not");
    assert_eq!(
        without.state_hash(),
        elsewhere.state_hash(),
        "a request with no works to come to changes nothing"
    );
    // The works that opened is the economy's: a new plant (ids are never
    // reused) of an industry that opens by investment, at the old place.
    let p = plants::at_place(&with.state().economy, works).unwrap();
    assert!(p.id.0 as usize >= base.state().economy.plants.len());
}

// --- The water ---------------------------------------------------------------------------

const WATER: &str = "arc.water";
/// A small world whose home town has the region's pollution among its
/// three strongest worries and a works open (the grader's seed 1).
const WATER_SEED: u64 = 1;

#[test]
fn a_worry_about_the_water_raises_the_brook_with_its_own_people() {
    let c = only(&[WATER]);
    let mut e = world(&c, WATER_SEED);
    let r = kit::raised(&mut e, WATER);
    assert_eq!(r.stage, "colour");
    let Some(ArcActor::Place { id }) = r.actor("site") else {
        panic!("no works cast: {:?}", r.cast)
    };
    let works = plants::at_place(&e.state().economy, id).unwrap();
    assert!(works.is_open());
    let doctor = r.person("doctor").unwrap();
    assert!(
        [
            "occupation.gp",
            "occupation.nurse",
            "occupation.teacher",
            "occupation.organiser"
        ]
        .contains(&kit::occupation(&e, doctor).as_str())
    );
    assert!(r.person("manager").is_some());
    let o = offered(&e, WATER);
    for b in ["brook", "clinic", "outfall"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn a_passive_player_sees_the_figures_in_the_paper_and_an_engaged_one_the_inspection() {
    let c = only(&[WATER]);
    let played = kit::exits(
        &c,
        WATER_SEED,
        WATER,
        &|_| {},
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {WATER_SEED}: passive {p}, engaged {g}");
    assert!(["exposed", "muddied"].contains(&p.as_str()), "{p}");
    assert_eq!(g, "cleaner");
    // The difference is in the world: the inspection cut the region's
    // pollution (the environment applied it), so the engaged player's
    // region is cleaner than the passive player's when both have ended.
    let pollution = |e: &Engine| {
        let st = e.state();
        let region = st.world.municipalities[kit::home(e).index()].region;
        st.environment.regions[region.index()].pollution
    };
    let mut passive = world(&c, WATER_SEED);
    kit::raised(&mut passive, WATER);
    kit::play(&mut passive, WATER, Policy::PASSIVE, TURNS);
    let mut engaged = world(&c, WATER_SEED);
    kit::raised(&mut engaged, WATER);
    kit::play(&mut engaged, WATER, Policy::BEST, TURNS);
    // Read on the same day.
    let day = passive.state().calendar.date.max(engaged.state().calendar.date);
    for e in [&mut passive, &mut engaged] {
        while e.state().calendar.date < day {
            kit::end_turn(e);
        }
    }
    assert!(
        pollution(&engaged) < pollution(&passive),
        "{} vs {}",
        pollution(&engaged),
        pollution(&passive)
    );
    let marks = &kit::summary_of(&engaged, WATER).unwrap().marks;
    assert!(marks.contains(&"inspected".to_string()), "{marks:?}");
}

#[test]
fn the_water_is_one_hash_twice_and_through_save_and_load() {
    one_hash(WATER, WATER_SEED);
}
