#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The fourth batch of the dozen staged arcs (STAGED_ARCS §8 items 5 and
//! 6; DEC-109): the strike and the heatwave. For each, in a world that
//! raises it (each arc alone, the harness's `only`):
//!
//! - it is raised by simulated state with its own people and places, and
//!   its first stage offers something to do;
//! - a passive player and an engaged one (every lever, the stand-in's)
//!   reach different exits, with the difference in simulated state;
//! - one hash: the engaged game twice, and through save and load.
//!
//! And the engine pieces each needs: a spell of heat (forecast in summer,
//! in play only, by a keyed draw; its toll on the 65s and over, less the
//! care given), a town's unions' strength, and a firm's strain.
//!
//! Seeds are worlds that raise the arc at the player's home within the
//! harness's wait, as measured on 2026-12-03 with the base pack (the
//! grader's `arcs grade --seeds 16`); a world that moves is chosen again
//! by what the test needs, never by loosening what it asserts.

use mandate_core::math::PortableFloat;
use mandate_sim::Engine;
use mandate_sim::arcs::{ArcActor, beats};
use mandate_sim::economy::plants;
use mandate_sim::environment::{self, DeferredHazard, HazardKind};
use mandate_sim::events::EventKind;
use mandate_sim::world::{Area, PlaceKind};
use mandate_testkit::{self as kit, Policy, end_turn, exit_of, no_arcs, only, run_of, world};

/// Turns enough for either arc's longest path (three clocks of up to 42,
/// 35 and 28 days, a fortnight a turn).
const TURNS: u32 = 40;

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
fn one_hash(template: &str, seed: u64, prepare: &dyn Fn(&mut Engine)) {
    let c = only(&[template]);
    let play = |turns: u32| {
        let mut e = world(&c, seed);
        prepare(&mut e);
        kit::raised(&mut e, template);
        kit::play(&mut e, template, Policy::BEST, turns);
        e
    };
    let mut a = play(3);
    let b = play(3);
    assert_eq!(a.state_hash(), b.state_hash(), "{template}: twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: loaded");
    kit::play(&mut a, template, Policy::BEST, 10);
    kit::play(&mut h, template, Policy::BEST, 10);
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

// --- The strike --------------------------------------------------------------------------

const STRIKE: &str = "arc.strike";
/// A small world whose home town's pay falls behind prices while its
/// unions are strong, with a works at work (the grader's seed 5 until the
/// broker's NPC openings, 2026-12-07, moved the worlds; seed 3 until members
/// read the impact estimate, 2026-12-08, moved them; seed 1 until F7's
/// need-aware reactions, 2026-12-15, moved them: of seeds 2 to 5, 5 was the
/// first that held every strike test until the merge of the law-impact and
/// elections tuning, 2026-12-15, moved the worlds (each side alone kept
/// it): of 6 to 11, 11 is the first that holds them).
const STRIKE_SEED: u64 = 11;

#[test]
fn pay_behind_prices_raises_the_strike_with_its_own_people() {
    let c = only(&[STRIKE]);
    let mut e = world(&c, STRIKE_SEED);
    let r = kit::raised(&mut e, STRIKE);
    assert_eq!(r.stage, "claim");
    let st = e.state();
    let home = kit::home(&e);
    // The works is a running plant of the home town; its unions are as
    // strong as the raise asks.
    let Some(ArcActor::Place { id }) = r.actor("works") else {
        panic!("no works cast: {:?}", r.cast)
    };
    let p = plants::at_place(&st.economy, id).unwrap();
    assert!(p.is_open());
    assert_eq!(st.world.places[id.index()].municipality, home);
    let reads = mandate_sim::scheduler::Reads::of_state(st, &c);
    let strength = mandate_sim::condition::union_strength(&reads, home);
    assert!(strength >= 0.35, "{strength}");
    for p in ["steward", "manager"] {
        assert!(r.person(p).is_some(), "{p}");
    }
    let o = offered(&e, STRIKE);
    for b in ["meeting", "claim", "books"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn a_passive_player_sees_the_works_stop_and_an_engaged_one_brokers_a_deal() {
    let c = only(&[STRIKE]);
    let played = kit::exits(
        &c,
        STRIKE_SEED,
        STRIKE,
        &|_| {},
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {STRIKE_SEED}: passive {p}, engaged {g}");
    assert!(["won", "broken"].contains(&p.as_str()), "{p}");
    assert_eq!(g, "settled");
    // The difference is in the world: the passive player's works stood
    // idle (the walkout's stoppage on its industry), the engaged player's
    // never did, and the town's money helps the engaged one's firm pay
    // (relief on its margin, as the month turned).
    let play = |policy: Policy| {
        let mut e = world(&c, STRIKE_SEED);
        let r = kit::raised(&mut e, STRIKE);
        kit::play(&mut e, STRIKE, policy, TURNS);
        months(&mut e, 1);
        (e, r)
    };
    let (passive, r) = play(Policy::PASSIVE);
    let (engaged, _) = play(Policy::BEST);
    let Some(ArcActor::Place { id }) = r.actor("works") else {
        panic!("no works")
    };
    let walked_out = |e: &Engine| {
        e.state()
            .events
            .iter()
            .any(|ev| matches!(&ev.kind, EventKind::ArcStage { stage, .. } if stage == "walkout"))
    };
    assert!(walked_out(&passive) && !walked_out(&engaged));
    let relief = |e: &Engine| plants::at_place(&e.state().economy, id).map_or(0.0, |p| p.relief);
    assert!(relief(&engaged) > 0.0, "{}", relief(&engaged));
    assert!(relief(&passive) <= 0.0, "{}", relief(&passive));
}

#[test]
fn the_strike_is_one_hash_twice_and_through_save_and_load() {
    one_hash(STRIKE, STRIKE_SEED, &|_| {});
}

#[test]
fn unions_are_weaker_without_a_hall_and_a_firm_under_strain_reads_so() {
    let c = only(&[STRIKE]);
    let mut e = world(&c, STRIKE_SEED);
    let home = kit::home(&e);
    let strength = |e: &Engine| {
        let r = mandate_sim::scheduler::Reads::of_state(e.state(), &c);
        mandate_sim::condition::union_strength(&r, home)
    };
    let with = strength(&e);
    assert!(with > 0.0 && with <= 1.0, "{with}");
    let halls: Vec<_> = e
        .state()
        .world
        .places
        .iter()
        .filter(|p| p.municipality == home && p.kind == PlaceKind::UnionHall && p.is_open())
        .map(|p| p.id)
        .collect();
    assert!(
        !halls.is_empty(),
        "the strike's world has a union hall at home"
    );
    e.setup(|st| {
        for h in &halls {
            st.world.close_place(*h, st.calendar.date);
        }
    });
    let without = strength(&e);
    let half = c.economy.union.no_hall;
    assert!((without - with * half).abs() < 1e-9, "{with} {without}");
    // A works on short time or under notice is under strain; a running
    // one is when its own counters say demand is under its lines.
    for p in &e.state().economy.plants {
        let s = mandate_sim::condition::plant_strained(p);
        match p.status {
            plants::PlantStatus::Running => assert_eq!(s, p.turn > 0 || p.strain > 0),
            plants::PlantStatus::Closed { .. } => assert!(!s),
            _ => assert!(s),
        }
    }
}

// --- The heatwave ------------------------------------------------------------------------

const HEATWAVE: &str = "arc.heatwave";
/// A small world (the grader's seed 1; the lab plants the heat at home).
const HEATWAVE_SEED: u64 = 1;

/// A spell of heat is forecast for the player's town at the next monthly
/// hazard step (as the lab plants one: a held hazard past its longest
/// deferral).
fn plant_heat(e: &mut Engine) {
    let town = kit::home(e).0;
    let max = e.content().director.chance.hazard_max_defer_days;
    e.setup(|st| {
        let drawn = mandate_core::SimDate(st.calendar.date.0.saturating_sub(max + 1));
        st.environment.deferred.push(DeferredHazard {
            municipality: town,
            kind: HazardKind::Heatwave,
            severity: 0.9,
            drawn,
            hold_event: None,
        });
    });
}

/// A neighbourhood's share of adults aged 65 and over.
fn old_share(e: &Engine, hood: usize) -> f64 {
    let h = &e.state().population.hoods[hood];
    let old: u64 = h
        .cohorts
        .iter()
        .enumerate()
        .filter(|(ci, _)| {
            mandate_sim::population::age_of(*ci) == mandate_sim::population::AGE_BANDS - 1
        })
        .map(|(_, c)| u64::from(c.count))
        .sum();
    old as f64 / h.adults().max(1) as f64
}

#[test]
fn a_forecast_raises_the_heatwave_where_the_old_live() {
    let c = only(&[HEATWAVE]);
    let mut e = world(&c, HEATWAVE_SEED);
    let home = kit::home(&e);
    plant_heat(&mut e);
    let r = kit::raised(&mut e, HEATWAVE);
    assert_eq!(r.stage, "forecast");
    let st = e.state();
    let h = environment::heat_in(&st.environment, home.0).expect("a spell at home");
    assert_eq!(
        h.phase(st.calendar.date),
        environment::HeatPhase::Forecast,
        "raised before the heat begins"
    );
    // Told where the largest share of adults are 65 and over.
    let Some(ArcActor::Area {
        area: Area::Hood { id: hood },
    }) = r.actor("hood")
    else {
        panic!("no district cast: {:?}", r.cast)
    };
    let best = st
        .world
        .hoods_of(home)
        .map(|x| old_share(&e, x))
        .fold(0.0, f64::pmax);
    assert!((old_share(&e, hood.index()) - best).abs() < 1e-12);
    assert!(matches!(r.actor("hall"), Some(ArcActor::Place { .. })));
    assert!(r.person("nurse").is_some());
    let o = offered(&e, HEATWAVE);
    for b in ["hall", "list"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn a_passive_player_counts_the_toll_and_an_engaged_one_spares_most_of_it() {
    let c = only(&[HEATWAVE]);
    let played = kit::exits(
        &c,
        HEATWAVE_SEED,
        HEATWAVE,
        &plant_heat,
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {HEATWAVE_SEED}: passive {p}, engaged {g}");
    assert_eq!(p, "toll");
    assert_eq!(g, "spared");
    // The difference is in the world: the same spell (the same draw) took
    // fewer of the engaged player's town, by the care given against it.
    let play = |policy: Policy| {
        let mut e = world(&c, HEATWAVE_SEED);
        plant_heat(&mut e);
        kit::raised(&mut e, HEATWAVE);
        kit::play(&mut e, HEATWAVE, policy, TURNS);
        e
    };
    let (passive, engaged) = (play(Policy::PASSIVE), play(Policy::BEST));
    let home = kit::home(&passive).0;
    let spell = |e: &Engine| {
        environment::heat_in(&e.state().environment, home)
            .unwrap()
            .clone()
    };
    let (a, b) = (spell(&passive), spell(&engaged));
    assert_eq!(
        (a.begins, a.ends, a.severity),
        (b.begins, b.ends, b.severity)
    );
    assert_eq!(a.care, 0.0);
    assert!(b.care >= 0.5, "{}", b.care);
    let (da, db) = (a.deaths.unwrap(), b.deaths.unwrap());
    println!("deaths: passive {da}, engaged {db}");
    assert!(da > 0, "the planted spell takes someone");
    assert!(db < da, "{db} < {da}");
}

/// The warning is there to act on: however the draws fall, the forecast
/// stage holds the start of at least one of the player's turns, and so does
/// the heat after it (playtest of 2026-12-26: the forecast had come and gone
/// between two turns in 41 of 49 heatwaves). A player who missed it can
/// still see their old people through by doing everything in the heat.
#[test]
fn the_forecast_and_the_heat_each_last_a_turn_and_late_care_still_counts() {
    let c = only(&[HEATWAVE]);
    let mut spared_late = 0;
    for seed in 1..=8u64 {
        let mut e = world(&c, seed);
        plant_heat(&mut e);
        let (mut warned, mut hot) = (false, false);
        for _ in 0..TURNS {
            end_turn(&mut e);
            match run_of(&e, HEATWAVE).map(|r| r.stage.clone()).as_deref() {
                Some("forecast") => warned = true,
                Some("heat") => {
                    // Nothing was done in the weeks before.
                    if !hot {
                        let o = offered(&e, HEATWAVE);
                        assert!(o.contains(&"list".to_string()), "seed {seed}: {o:?}");
                        assert!(o.contains(&"hall".to_string()), "seed {seed}: {o:?}");
                    }
                    hot = true;
                    kit::play(&mut e, HEATWAVE, Policy::BEST, TURNS);
                    break;
                }
                _ => {}
            }
        }
        assert!(warned && hot, "seed {seed}: warned {warned}, hot {hot}");
        spared_late += u32::from(exit_of(&e, HEATWAVE).as_deref() == Some("spared"));
    }
    println!("spared by care given only in the heat: {spared_late} of 8");
    assert!(spared_late > 0);
}

#[test]
fn the_heatwave_is_one_hash_twice_and_through_save_and_load() {
    one_hash(HEATWAVE, HEATWAVE_SEED, &plant_heat);
}

#[test]
fn heat_is_forecast_in_summer_in_play_only_and_strikes_as_forecast() {
    // With the chance raised, a spell is forecast in every town within a
    // summer, never in the history, never outside the summer months, and
    // never a second while one is forecast or on; each begins (a
    // disaster) on the day it was forecast to, and its toll falls on the
    // 65s and over only.
    let mut b = (*no_arcs()).clone();
    b.economy.hazards.heatwave.chance = 1.0;
    let c = std::sync::Arc::new(b);
    let mut e = world(&c, HEATWAVE_SEED);
    let began = environment::play_began(&e.state().meta, &c);
    let forecasts = |e: &Engine| -> Vec<(u32, mandate_core::SimDate, u32, u32)> {
        e.state()
            .events
            .iter()
            .filter_map(|ev| match &ev.kind {
                EventKind::HeatForecast {
                    municipality,
                    begins,
                    days,
                    ..
                } => Some((*municipality, ev.date, *begins, *days)),
                _ => None,
            })
            .collect()
    };
    assert!(forecasts(&e).is_empty(), "none in the history");
    months(&mut e, 14);
    let all = forecasts(&e);
    assert!(!all.is_empty());
    for (m, day, begins, _) in &all {
        assert!(*day >= began);
        assert!(
            c.economy
                .hazards
                .heatwave
                .months
                .contains(&day.calendar().month),
            "forecast on {day:?}"
        );
        // It began as forecast: a heatwave disaster on that day.
        assert!(
            e.state().events.iter().any(|ev| ev.date.0 == *begins
                && matches!(&ev.kind, EventKind::Disaster { municipality, hazard: HazardKind::Heatwave, .. } if municipality == m)),
            "town {m}: no heat on day {begins}"
        );
    }
    // One at a time in a town: a forecast never falls inside an earlier
    // spell of its town.
    for (m, day, _, _) in &all {
        let inside = all.iter().any(|(m2, d2, b2, n2)| {
            m2 == m && d2 < day && *day < mandate_core::SimDate(*b2).add_days(*n2)
        });
        assert!(!inside, "town {m}: a second spell on {day:?}");
    }
    // No home was damaged by heat.
    assert!(
        e.state()
            .environment
            .hood_damage
            .iter()
            .all(|d| d.hazard != HazardKind::Heatwave)
    );
}
