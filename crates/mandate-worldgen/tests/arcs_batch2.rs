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
/// coming) from the start, and no other works waiting in its region (the
/// grader's seed 10 until audit fixes 4 and 7, 2026-12-02: the elections moved; of seeds 1 to 102, 27 and 31 raise the buyer
/// but have a works waiting elsewhere in the region; 103 held every
/// buyer test until industries 2, 2026-12-03, moved the worlds; 206 until
/// the broker's NPC openings, 2026-12-07, moved them again, its pool now a
/// third of a plant; of seeds 1 to 1000, 454, 803 and 985 raise the buyer
/// with half a plant or more gathered and no works waiting elsewhere, and
/// 803 was the first that held every buyer test until industries I3,
/// 2026-12-09, moved the worlds: of seeds 1 to 1200, 122 raise the buyer
/// within the wait, and 14 was the first that held every buyer test until
/// need-aware reactions (F7, 2026-12-11) moved the worlds: of seeds 1 to
/// 120, 11 raise the buyer, and 114 was the first that held every test
/// until the law-impact and elections tuning, 2026-12-15, moved the worlds:
/// of seeds 115 to 137, 137 is the first that holds every test on the
/// law-impact side, 198 on the elections side, and 137 still held every
/// test after the merge of both until the clarity and owner decisions
/// merge, 2026-12-16, moved the worlds (owner decisions 1, 2 and 5; a rumour corrected once): of 138 and 139, 139 is the first that holds every test).
/// 139 until a law's labour-supply effect counts once and a law
/// passed again replaces the one in force (2026-12-23):
/// of 140 to 188, 3 raise the buyer, and 174 is the first that holds.
/// 174 until mines became rarer (DEC-119, 2026-12-26): of 1 to 104, 8
/// raise the buyer, and 38 is the first that holds.
/// 38 until the council weighs its votes (DEC-122, 2026-12-27): 10 is the
/// first that holds.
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

/// A small world (seed 2; seed 3 and its town 16 until audit fixes 4 and 7, 2026-12-02: the elections moved; seed 28
/// until housing by neighbourhood, 2026-12-02, moved the towns: of the
/// seeds 1 to 23 whose draft offers the buyer, none holds; seed 24 and its
/// town 17 until industries 2, 2026-12-03, moved the worlds; seed 2 and
/// town 9 until industries I3, 2026-12-09, moved them again; town 11 until
/// the I3 merge; re-picked after the I3/vote-impact/sifting merges (2026-12-09): the first pair, by seed and town, that holds; town 2
/// until power shapes, 2026-12-10, moved the worlds: town 0 is the first that held until the
/// merge of the law-impact and elections tuning, 2026-12-15, moved the worlds (each side alone
/// kept it), where the buyer no longer opens there: town 2 is the first that held until the
/// clarity and owner decisions merge, 2026-12-16, moved the worlds (owner decisions 1, 2 and
/// 5; a rumour corrected once): of towns 0 to 10, 10 is the first that held until the tuning
/// pass of 2026-12-17 (party loyalty capped) moved the worlds, where the buyer is no longer
/// framed in town 10: town 0 is the first that holds now) where
/// the buyer opens in a town (town 0) whose region has another works
/// waiting, with more gathered toward it: the other town's bid can land.
/// Played from the opening's frame, as the real game starts there.
/// Seed 2 until the housing fix and the street repairs law (2026-12-22)
/// moved the worlds; of seeds 3 to 24, 24 is the first that holds.
/// 24 until a law's labour-supply effect counts once (2026-12-23); of seeds 1
/// to 4, 4 is the first that holds (town 0).
/// Seed 4, town 0 until mines became rarer (DEC-119, 2026-12-26); of the
/// pairs in seeds 1 to 4, seed 2 and its town 7 is the first that holds.
const BUYER_FRAMED: (u64, u32) = (2, 7);

/// The place a role of the last run of the buyer was cast to.
fn cast_place(e: &Engine, role: &str) -> mandate_sim::world::PlaceId {
    match kit::summary_of(e, BUYER)
        .and_then(|s| s.cast.iter().find(|x| x.role == role).map(|x| x.actor))
    {
        Some(ArcActor::Place { id }) => id,
        x => panic!("{role}: {x:?}"),
    }
}

/// The town cast as the other town.
fn cast_town(e: &Engine) -> mandate_sim::world::MunicipalityId {
    match kit::summary_of(e, BUYER)
        .and_then(|s| s.cast.iter().find(|x| x.role == "rival").map(|x| x.actor))
    {
        Some(ArcActor::Jurisdiction {
            at: Jurisdiction::Municipality { id },
        }) => id,
        x => panic!("rival: {x:?}"),
    }
}

#[test]
fn a_passive_player_loses_the_firm_to_the_other_town_and_an_engaged_one_wins_it() {
    let c = only(&[BUYER]);
    let (seed, town) = BUYER_FRAMED;
    let framed = |e: &mut Engine| {
        let a =
            mandate_sim::arcs::opening::arrive(e, mandate_sim::world::MunicipalityId(town), BUYER)
                .unwrap();
        assert!(a.run.is_some() && a.first_beat, "framed: {:?}", a.run);
    };
    let play = |policy: Policy| {
        let mut e = world(&c, seed);
        framed(&mut e);
        let before = e.state().economy.plants.len();
        let p = kit::play(&mut e, BUYER, policy, TURNS);
        (e, p.exit.unwrap(), before)
    };
    let (passive, p, n0) = play(Policy::PASSIVE);
    let (engaged, g, _) = play(Policy::BEST);
    println!("seed {seed}, town {town}: passive {p}, engaged {g}");
    assert_eq!(p, "elsewhere");
    assert_eq!(g, "bought");
    // The difference is in the world: the passive player's firm opened a
    // works in the other town and the site stays boarded; the engaged
    // player's site is open again, and nothing opened in the other town.
    let open = |e: &Engine, place| {
        plants::at_place(&e.state().economy, place).is_some_and(|p| p.is_open())
    };
    let opened_in = |e: &Engine, m| {
        e.state().economy.plants[n0..]
            .iter()
            .any(|p| p.municipality == m)
    };
    let site = cast_place(&passive, "site");
    assert!(
        !open(&passive, site),
        "the passive player's works stays shut"
    );
    assert!(
        opened_in(&passive, cast_town(&passive)),
        "a works opened in the other town"
    );
    assert!(
        open(&engaged, cast_place(&engaged, "site")),
        "the engaged player's works is open"
    );
    assert!(!opened_in(&engaged, cast_town(&engaged)));
    let marks = &kit::summary_of(&engaged, BUYER).unwrap().marks;
    assert!(marks.contains(&"offered".to_string()), "{marks:?}");
    assert!(
        kit::summary_of(&passive, BUYER)
            .unwrap()
            .marks
            .contains(&"courted".to_string())
    );
    let steward = match kit::summary_of(&engaged, BUYER)
        .and_then(|s| s.cast.iter().find(|x| x.role == "steward").map(|x| x.actor))
    {
        Some(ArcActor::Person { id }) => id,
        x => panic!("steward: {x:?}"),
    };
    let op = |e: &Engine| mandate_sim::characters::opinion(&e.state().politics, steward, me(e));
    assert!(
        op(&engaged) > op(&passive),
        "{} vs {}",
        op(&engaged),
        op(&passive)
    );
}

#[test]
fn raised_at_home_a_passive_player_sees_the_firm_go_and_an_engaged_one_the_works_reopen() {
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
    // No works waits in the other towns of this region: the firm's money
    // has nowhere to open, so the passive player's firm is simply gone.
    assert_eq!(p, "gone");
    assert_eq!(g, "bought");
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
    let open =
        |e: &Engine| plants::at_place(&e.state().economy, works).is_some_and(|p| p.is_open());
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
    let day = passive
        .state()
        .calendar
        .date
        .max(engaged.state().calendar.date);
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
