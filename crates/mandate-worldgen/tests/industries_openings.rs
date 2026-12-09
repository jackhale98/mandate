//! Industries I3 (DEC-110, `docs/design/INDUSTRIES.md` §3, "What I3
//! built"): openings. Where no closed works waits, investment gathers
//! toward a works on a new plot; the world opens the place and hands it
//! back to the economy, which records the plant; the characters domain
//! seats its people. A reopened works keeps its place id. Both are
//! deterministic and survive a save.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mandate_content::ContentBundle;
use mandate_sim::economy::industries;
use mandate_sim::economy::plants::{self, PlantStatus};
use mandate_sim::events::EventKind;
use mandate_sim::spine::{Cause, Pressure};
use mandate_sim::world::MunicipalityId;
use mandate_sim::{Command, Engine};
use mandate_testkit as kit;
use std::sync::{Arc, OnceLock};

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(kit::no_arcs).clone()
}

fn month(e: &mut Engine) {
    let next = industries::add_months(e.state().calendar.date, 1);
    let days = e.state().calendar.date.days_until(next).max(1);
    e.apply(Command::AdvanceDays { days }).unwrap();
}

/// The player's town with nothing waiting to reopen and a full pool: the
/// month turns until a works opens there. Returns the opening event's
/// index in the log.
fn open_new_works(e: &mut Engine, c: &ContentBundle) -> Option<usize> {
    let town = kit::home(e);
    if plants::waiting_works(&e.state().economy, c, town).is_some() {
        return None;
    }
    let from = e.state().events.iter().count();
    e.setup(|s| s.economy.munis[town.index()].prospect = 1.0e6);
    for _ in 0..3 {
        month(e);
        let found = e.state().events.iter().enumerate().skip(from).find(|(_, ev)| {
            matches!(ev.kind, EventKind::PlantOpened { municipality, .. } if municipality == town.0)
        });
        if let Some((i, _)) = found {
            return Some(i);
        }
    }
    None
}

/// A world whose player's town opens a works on a new plot.
fn world_with_new_works(c: &Arc<ContentBundle>) -> (Engine, u64, usize) {
    for seed in 1..=24u64 {
        let mut e = kit::world(c, seed);
        if let Some(i) = open_new_works(&mut e, c) {
            return (e, seed, i);
        }
    }
    panic!("no world of 24 opens a works on a new plot in its player's town");
}

/// A works on a new plot: a new place of its industry's kind in a district
/// of the kind that hosts it, opened in the run; a running plant there
/// with the next id, caused by slack labour, not reopened; its manager or
/// steward and its hands seated there; the town's jobs unchanged by the
/// move out of the unnamed firms.
#[test]
fn a_works_opens_on_a_new_plot_with_its_people() {
    let c = content();
    let (mut e, seed, i) = world_with_new_works(&c);
    let st = e.state();
    let ev = st.events.iter().nth(i).unwrap();
    let EventKind::PlantOpened {
        municipality,
        plant,
        reopened,
        jobs,
        ..
    } = ev.kind.clone()
    else {
        unreachable!()
    };
    assert!(!reopened, "seed {seed}: the works reopened, not new");
    assert!(jobs > 0);
    assert!(
        ev.causes
            .iter()
            .any(|x| matches!(x, Cause::Pressure(Pressure::SlackLabour))),
        "seed {seed}: the opening is not caused by slack labour: {:?}",
        ev.causes
    );
    let pl = st.economy.plants[plant as usize].clone();
    assert_eq!(pl.id.0, plant, "plant ids are their index");
    assert!(matches!(pl.status, PlantStatus::Running));
    let place = st.world.places[pl.place.index()].clone();
    assert_eq!(place.municipality, MunicipalityId(municipality));
    assert!(place.is_open());
    assert!(place.opened.is_some(), "the place was opened in the run");
    let def = c.industry(&pl.industry).unwrap();
    assert_eq!(def.plants.place_kind.as_deref(), Some(place.kind.key()));
    let area = plants::works_area(place.kind).unwrap();
    assert_eq!(
        st.world.neighborhoods[place.neighborhood.index()].kind,
        area
    );
    // No other plant ever stood there.
    assert_eq!(
        st.economy
            .plants
            .iter()
            .filter(|x| x.place == pl.place)
            .count(),
        1
    );
    // The town lists it.
    assert!(
        st.world.municipalities[municipality as usize]
            .places
            .contains(&pl.place)
    );
    // Its people: by the next turn's end, those of a works of its kind
    // (the steward is certain) and the hands it took on.
    kit::end_turn(&mut e);
    let st = e.state();
    let people: Vec<_> = st
        .politics
        .characters
        .people
        .iter()
        .filter_map(|x| x.named.as_deref())
        .filter(|n| n.place == Some(pl.place))
        .collect();
    let hands: usize = c
        .occupations
        .iter()
        .filter(|o| o.places.iter().any(|k| k == place.kind.key()))
        .map(|o| o.hired as usize)
        .sum();
    assert!(hands > 0, "the base pack takes on hands at a new works");
    assert!(
        people.len() > hands,
        "seed {seed}: {} people at the new works, {hands} hands",
        people.len()
    );
    assert!(
        people
            .iter()
            .any(|n| n.occupation == "occupation.shop_steward")
    );
    for n in &people {
        let home = &st.world.neighborhoods[n.home as usize];
        assert_eq!(home.municipality, place.municipality, "they live in town");
    }
    // The plant's jobs are its share of the industry's, which still adds up.
    let mu = &st.economy.munis[municipality as usize];
    let k = c.industry_index(&pl.industry).unwrap();
    let ind = mu.industries.iter().find(|x| x.k as usize == k).unwrap();
    let open: f64 = plants::of_town(&st.economy, place.municipality)
        .filter(|x| x.is_open() && x.industry == pl.industry)
        .map(|x| x.capacity)
        .sum();
    assert!((ind.capacity - (ind.small + open)).abs() < 1e-6);
}

/// The same seed twice gives the same opening and the same state, and the
/// state survives a save and load and goes on the same.
#[test]
fn a_new_works_is_deterministic_and_survives_a_save() {
    let c = content();
    let (a, seed, _) = world_with_new_works(&c);
    let mut b = kit::world(&c, seed);
    open_new_works(&mut b, &c).expect("the twin opened nothing");
    assert_eq!(a.state_hash(), b.state_hash(), "seed {seed}: twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "loaded");
    let mut a = a;
    for _ in 0..3 {
        month(&mut a);
        month(&mut h);
    }
    assert_eq!(a.state_hash(), h.state_hash(), "after a load");
}

/// A closed works that reopens keeps its place: the new plant (a new id)
/// stands at the old one's place id, the place is open again, and no
/// place is added.
#[test]
fn a_reopened_works_keeps_its_place_id() {
    let c = content();
    for seed in 1..=8u64 {
        let mut e = kit::world(&c, seed);
        let town = kit::home(&e);
        let Some(old) = plants::of_town(&e.state().economy, town)
            .find(|p| {
                p.is_open()
                    && c.industry(&p.industry).is_some_and(|d| {
                        d.plants.closes && d.plants.opens == mandate_content::PlantOpens::Investment
                    })
            })
            .cloned()
        else {
            continue;
        };
        e.setup(|s| {
            plants::close_now(s, &c, old.id, Cause::Lab).unwrap();
        });
        month(&mut e);
        assert!(!e.state().world.places[old.place.index()].is_open());
        let places = e.state().world.places.len();
        e.setup(|s| s.economy.munis[town.index()].prospect = 1.0e6);
        let mut reopened = None;
        for _ in 0..3 {
            month(&mut e);
            reopened = e.state().events.iter().find_map(|ev| match ev.kind {
                EventKind::PlantOpened {
                    plant,
                    reopened: true,
                    municipality,
                    ..
                } if municipality == town.0 => Some(plant),
                _ => None,
            });
            if reopened.is_some() {
                break;
            }
        }
        let plant = reopened.expect("no works reopened");
        let st = e.state();
        let new = &st.economy.plants[plant as usize];
        assert_ne!(new.id, old.id, "ids are never reused");
        assert_eq!(
            new.place, old.place,
            "seed {seed}: the works kept its place id"
        );
        assert!(st.world.places[old.place.index()].is_open());
        assert_eq!(st.world.places.len(), places, "no place was added");
        return;
    }
    panic!("no world of 8 has a works that can close and reopen at home");
}

/// Places opened in history stand as play begins: none is marked as
/// opened in the run, and their works have people like any other.
#[test]
fn works_opened_in_history_stand_as_play_begins() {
    let c = content();
    let mut later = 0usize;
    for seed in 1..=4u64 {
        let e = kit::world(&c, seed);
        let st = e.state();
        assert!(
            st.world.places.iter().all(|p| p.opened.is_none()),
            "seed {seed}"
        );
        // Works places opened during history (after worldgen's places):
        // each has the people of its kind.
        for pl in st.economy.plants.iter().filter(|p| p.is_open()) {
            let hist = st
                .events
                .iter()
                .any(|ev| matches!(ev.kind, EventKind::PlantOpened { plant, reopened: false, .. } if plant == pl.id.0));
            if !hist {
                continue;
            }
            later += 1;
            assert!(
                st.politics
                    .characters
                    .people
                    .iter()
                    .filter_map(|x| x.named.as_deref())
                    .any(|n| n.place == Some(pl.place)),
                "seed {seed}: nobody at the works plant {} opened in history",
                pl.id.0
            );
        }
    }
    eprintln!("works opened on new plots in history and standing: {later}");
}
