#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The third batch of the dozen staged arcs (STAGED_ARCS §8 items 9 and
//! 10; DEC-109): the sinkhole and the team. For each, in a world that
//! raises it (each arc alone, the harness's `only`):
//!
//! - it is raised by simulated state with its own people and places, and
//!   its first stage offers something to do;
//! - a passive player and an engaged one (every lever, the stand-in's)
//!   reach different exits, with the difference in simulated state;
//! - one hash: the engaged game twice, and through save and load.
//!
//! And the engine pieces each needs: subsidence, a hazard keyed to a
//! town's extraction history (it falls only over its old workings, by a
//! keyed draw), and a club's crowd and ground. And the water's `$jobs`
//! (the draft-variety report's "17282 jobs on the line"): the plant's own
//! jobs, not its town's or its region's.
//!
//! Seeds are worlds that raise the arc at the player's home within the
//! harness's wait, as measured on 2026-12-01 with the base pack (the
//! grader's `arcs grade --seeds 16`); a world that moves is chosen again
//! by what the test needs, never by loosening what it asserts.

use mandate_sim::Engine;
use mandate_sim::arcs::{ArcActor, beats};
use mandate_sim::economy::plants;
use mandate_sim::environment::{self, DeferredHazard, HazardKind};
use mandate_sim::world::{Area, Jurisdiction, PlaceKind};
use mandate_testkit::{self as kit, Policy, no_arcs, only, world};

/// Turns enough for either arc's longest path (two clocks of up to 42 and
/// 56 days, a fortnight a turn).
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
    let mut a = play(4);
    let b = play(4);
    assert_eq!(a.state_hash(), b.state_hash(), "{template}: twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: loaded");
    kit::play(&mut a, template, Policy::BEST, 10);
    kit::play(&mut h, template, Policy::BEST, 10);
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: after a load");
}

/// When play began in a world.
fn began(e: &Engine) -> mandate_core::SimDate {
    environment::play_began(&e.state().meta, e.content())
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

// --- The sinkhole ------------------------------------------------------------------------

const SINKHOLE: &str = "arc.sinkhole";
/// A small world whose home town has a closed works dug into the ground
/// (its workings) as play begins (tests/seeds.json).
fn sinkhole_seed() -> u64 {
    mandate_seeds::seed("home_over_old_workings")
}

/// The ground gives way over the player's town's workings at the next
/// monthly hazard step (as the lab plants one: a held hazard past its
/// longest deferral).
fn plant_sinkhole(e: &mut Engine) {
    let town = kit::home(e).0;
    let max = e.content().director.chance.hazard_max_defer_days;
    e.setup(|st| {
        let drawn = mandate_core::SimDate(st.calendar.date.0.saturating_sub(max + 1));
        st.environment.deferred.push(DeferredHazard {
            municipality: town,
            kind: HazardKind::Subsidence,
            severity: 0.9,
            drawn,
            hold_event: None,
        });
    });
}

#[test]
fn a_street_drops_over_the_old_workings_with_its_own_people() {
    let c = only(&[SINKHOLE]);
    let mut e = world(&c, sinkhole_seed());
    let home = kit::home(&e);
    let w = {
        let st = e.state();
        environment::workings(&st.world, &st.economy, &c, home, began(&e))
            .expect("workings at home")
    };
    assert!(w.weight > 0.0, "a closed works under the town");
    plant_sinkhole(&mut e);
    let r = kit::raised(&mut e, SINKHOLE);
    assert_eq!(r.stage, "dropped");
    let st = e.state();
    // The works is the one over whose galleries it fell, closed; the
    // district is the one over it, and the only one damaged.
    let Some(ArcActor::Place { id }) = r.actor("works") else {
        panic!("no works cast: {:?}", r.cast)
    };
    assert_eq!(id, w.place);
    assert!(!plants::at_place(&st.economy, id).unwrap().is_open());
    assert_eq!(
        r.actor("hood"),
        Some(ArcActor::Area {
            area: Area::Hood { id: w.hood }
        })
    );
    for h in st.world.hoods_of(home) {
        let d = st
            .environment
            .damage(mandate_sim::world::NeighborhoodId(h as u32))
            .filter(|d| d.hazard == HazardKind::Subsidence);
        assert_eq!(d.is_some(), h == w.hood.index(), "hood {h}");
    }
    assert!(st.population.displaced_from(w.hood) > 0);
    assert!(r.person("resident").is_some());
    let o = offered(&e, SINKHOLE);
    for b in ["cordon", "street"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn a_passive_player_sees_the_street_condemned_and_an_engaged_one_rebuilt() {
    let c = only(&[SINKHOLE]);
    let played = kit::exits(
        &c,
        sinkhole_seed(),
        SINKHOLE,
        &plant_sinkhole,
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {}: passive {p}, engaged {g}", sinkhole_seed());
    assert_eq!(p, "condemned");
    assert!(["settled", "moved"].contains(&g.as_str()), "{g}");
    // The difference is in the world: the engaged player's district is
    // repaired faster (the environment applied the boost), and the
    // passive player's displaced left for good.
    let play = |policy: Policy| {
        let mut e = world(&c, sinkhole_seed());
        plant_sinkhole(&mut e);
        kit::raised(&mut e, SINKHOLE);
        kit::play(&mut e, SINKHOLE, policy, TURNS);
        e
    };
    let (mut passive, mut engaged) = (play(Policy::PASSIVE), play(Policy::BEST));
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
    let boosted = |e: &Engine| !e.state().environment.repairs.is_empty();
    assert!(boosted(&engaged) && !boosted(&passive));
}

#[test]
fn the_sinkhole_is_one_hash_twice_and_through_save_and_load() {
    one_hash(SINKHOLE, sinkhole_seed(), &plant_sinkhole);
}

#[test]
fn subsidence_falls_only_over_workings_and_by_a_keyed_draw() {
    // With the chance raised to every month, the ground gives way within
    // a year in every town with workings, and in no other; each strike's
    // damage lies in the district over the works, and nowhere else.
    let mut b = (*no_arcs()).clone();
    b.economy.hazards.subsidence.chance = 0.5;
    let c = std::sync::Arc::new(b);
    let mut e = world(&c, sinkhole_seed());
    let start = e.state().environment.disasters_total;
    let towns: Vec<_> = e
        .state()
        .world
        .municipalities
        .iter()
        .map(|m| m.id)
        .collect();
    let over = |e: &Engine, m| {
        let st = e.state();
        environment::workings(&st.world, &st.economy, &c, m, began(e)).filter(|w| w.weight > 0.0)
    };
    let before: Vec<_> = towns.iter().map(|m| over(&e, *m)).collect();
    months(&mut e, 2);
    assert!(e.state().environment.disasters_total > start);
    let st = e.state();
    let mut struck = 0;
    for d in st
        .environment
        .hood_damage
        .iter()
        .filter(|d| d.hazard == HazardKind::Subsidence)
    {
        struck += 1;
        let hood = mandate_sim::world::NeighborhoodId(d.neighborhood);
        let m = st.world.neighborhoods[hood.index()].municipality;
        let w = before[m.index()].expect("struck only over workings");
        assert_eq!(w.hood, hood);
    }
    assert!(struck > 0);
    // A planted strike on a town without workings does nothing at all.
    let bare = towns
        .iter()
        .copied()
        .find(|m| {
            let st = e.state();
            environment::workings(&st.world, &st.economy, &c, *m, began(&e)).is_none()
        })
        .expect("a town with no works dug into the ground");
    let max = c.director.chance.hazard_max_defer_days;
    e.setup(|st| {
        let drawn = mandate_core::SimDate(st.calendar.date.0.saturating_sub(max + 1));
        st.environment.deferred.push(DeferredHazard {
            municipality: bare.0,
            kind: HazardKind::Subsidence,
            severity: 1.0,
            drawn,
            hold_event: None,
        });
    });
    // Its twin without the planted strike strikes the same towns: the
    // director's hold lapses (its own event), and nothing falls.
    let mut twin = Engine::from_state(e.state().clone(), c.clone()).unwrap();
    twin.setup(|st| st.environment.deferred.retain(|h| h.municipality != bare.0));
    months(&mut e, 1);
    months(&mut twin, 1);
    assert!(
        e.state().environment.deferred.is_empty() || {
            e.state()
                .environment
                .deferred
                .iter()
                .all(|h| h.municipality != bare.0)
        }
    );
    let (a, b) = (&e.state().environment, &twin.state().environment);
    assert_eq!(a.disasters_total, b.disasters_total);
    assert_eq!(a.hood_damage, b.hood_damage);
    assert_eq!(
        e.state().economy.munis[bare.index()].housing.stock,
        twin.state().economy.munis[bare.index()].housing.stock
    );
}

// --- The team ----------------------------------------------------------------------------

const TEAM: &str = "arc.team";
/// A small world whose home town's club draws a crowd worth having, with
/// no ground of its own, while its young leave (the grader's seed 8 until
/// audit fixes 4 and 7, 2026-12-02: the elections moved; seed 3 until industries 2, 2026-12-03,
/// moved the worlds; seed 11 until the broker's NPC openings, 2026-12-07,
/// moved them again; seed 3 is the first that holds every team test).
const TEAM_SEED: u64 = 3;

#[test]
fn a_club_without_a_ground_raises_the_team_with_its_own_people() {
    let c = only(&[TEAM]);
    let mut e = world(&c, TEAM_SEED);
    let r = kit::raised(&mut e, TEAM);
    assert_eq!(r.stage, "gate");
    let st = e.state();
    let home = kit::home(&e);
    let Some(ArcActor::Place { id }) = r.actor("pitch") else {
        panic!("no pitch cast: {:?}", r.cast)
    };
    let pitch = &st.world.places[id.index()];
    assert_eq!(pitch.kind, PlaceKind::Park);
    assert_eq!(pitch.municipality, home);
    let crowd = mandate_sim::places::crowd(&st.world, &st.population, &c, home).unwrap();
    assert!((500.0..=5000.0).contains(&crowd.crowd), "{}", crowd.crowd);
    assert!(!mandate_sim::places::has_ground(&st.world, home));
    let Some(ArcActor::Jurisdiction {
        at: Jurisdiction::Municipality { id: other },
    }) = r.actor("other")
    else {
        panic!("no other town: {:?}", r.cast)
    };
    assert_ne!(other, home);
    assert_eq!(
        st.world.municipalities[other.index()].region,
        st.world.municipalities[home.index()].region
    );
    for p in ["fan", "chair"] {
        assert!(r.person(p).is_some(), "{p}");
    }
    let o = offered(&e, TEAM);
    for b in ["match", "books"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn a_passive_player_loses_the_club_and_an_engaged_one_keeps_it() {
    let c = only(&[TEAM]);
    let played = kit::exits(
        &c,
        TEAM_SEED,
        TEAM,
        &|_| {},
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {TEAM_SEED}: passive {p}, engaged {g}");
    assert!(["moved", "folded"].contains(&p.as_str()), "{p}");
    assert!(["home", "lodgers"].contains(&g.as_str()), "{g}");
    // The difference is in the world: the town that kept its club has a
    // ground (the world opened it); where it moved, the other town has.
    let play = |policy: Policy| {
        let mut e = world(&c, TEAM_SEED);
        let r = kit::raised(&mut e, TEAM);
        kit::play(&mut e, TEAM, policy, TURNS);
        kit::end_turn(&mut e);
        (e, r)
    };
    let (passive, r) = play(Policy::PASSIVE);
    let (engaged, _) = play(Policy::BEST);
    let home = kit::home(&passive);
    let ground = |e: &Engine, m| mandate_sim::places::has_ground(&e.state().world, m);
    assert!(!ground(&passive, home));
    if g == "home" {
        assert!(ground(&engaged, home));
    }
    if p == "moved"
        && let Some(ArcActor::Jurisdiction {
            at: Jurisdiction::Municipality { id: other },
        }) = r.actor("other")
    {
        assert!(ground(&passive, other));
    }
}

#[test]
fn the_team_is_one_hash_twice_and_through_save_and_load() {
    one_hash(TEAM, TEAM_SEED, &|_| {});
}

// --- The water's jobs --------------------------------------------------------------------

/// The draft-variety report saw seed 3's water front page say "17282 jobs
/// on the line" for one works (`pitch-water-standfirst`, `$jobs` from the
/// `plant` fact). It is the works' own size as the economy holds it, not
/// its town's or its region's: a named plant takes a share of its
/// industry's capacity in its town (DEC-110; `named_share`, at most
/// `max_town_share` of the town's jobs), and in a city of 290,000 jobs the
/// flour mill holds about 17,000 of them. The fact gives the plant's jobs
/// on the town's sheet, which add up with the industry's other firms to the
/// industry's.
#[test]
fn the_water_gives_the_works_own_jobs() {
    let c = only(&["arc.water"]);
    let e = world(&c, 3);
    let st = e.state();
    let r = mandate_sim::scheduler::Reads::of_state(st, &c);
    let v = mandate_sim::narrative::cast::View::new(&r, &st.politics);
    for m in &st.world.municipalities {
        let cx = mandate_sim::condition::Ctx::new(&v, Some(st), Some(Jurisdiction::town(m.id)));
        let mut a = mandate_sim::condition::Args::new();
        let cond: mandate_content::Condition =
            serde_json::from_str(r#"{ "type": "plant", "status": ["running", "short_time"] }"#)
                .unwrap();
        if !mandate_sim::condition::holds(&cx, &cond, &mut a) {
            continue;
        }
        let jobs: u32 = a["jobs"].parse().unwrap();
        // The plant the fact names: the town's first open one, by id.
        let p = st
            .economy
            .plants
            .iter()
            .find(|p| {
                st.world.places[p.place.index()].municipality == m.id
                    && matches!(
                        p.status,
                        plants::PlantStatus::Running | plants::PlantStatus::ShortTime { .. }
                    )
            })
            .unwrap();
        let f = plants::facts(&st.economy, &st.world, &c, p.id).unwrap();
        assert_eq!(f.jobs, jobs, "the fact's jobs are the plant's own");
        // Its own share of its industry's jobs in the town.
        let (_, inds) = plants::town_jobs(&st.economy, &c, m.id.index());
        let ind = inds
            .iter()
            .find(|i| i.plants.iter().any(|x| x.plant == p.id))
            .unwrap();
        assert!(jobs <= ind.jobs);
        let town: f64 = st.economy.munis[m.id.index()].total_jobs();
        assert!(
            f64::from(jobs) < 0.2 * town,
            "{jobs} of {town}: a share of the town, never its whole"
        );
    }
}
