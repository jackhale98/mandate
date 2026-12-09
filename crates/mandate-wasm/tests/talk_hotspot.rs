//! A talk beat at a hotspot (small notes 8; M6 checklist (b), "Interiors,
//! small to medium"): the place view says which arcs' talk beats the player
//! can take with someone present (`PlacePanelView.talks_here`), so a room
//! lists each at the hotspot where that person sits (the steward's corner,
//! the manager's desk at the works). The engine decides who is there and
//! what they have; the web only seats them. Gated as the arc's own sheet
//! and "Needs you" are: a run the player does not know lists nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::{LocationDto, PlacePanelView, place_panel_view, talk_location};
use mandate_sim::Engine;
use mandate_sim::arcs::beats::{self, BeatAction};
use mandate_sim::characters::CharacterId;
use mandate_sim::places::Location;
use mandate_testkit::{
    self as kit, Kind, Policy, Scene, end_turn, only, run_of, shock_plant, world,
};

const PLANT: &str = "arc.plant_closure";
/// A small world with a plant at home that a planted fall in demand puts on
/// short time, then under notice (as `mandate-worldgen/tests/arcs_x4.rs`).
const PLANT_SEED: u64 = 8;

/// The run's talk offers now: (person, beat).
fn talk_offers(e: &Engine) -> Vec<(u32, String)> {
    let run = run_of(e, PLANT).unwrap().id;
    beats::offers(e.state(), e.content())
        .into_iter()
        .filter(|o| o.run == run)
        .filter_map(|o| match o.action {
            BeatAction::Talk { person, .. } => Some((person.0, o.beat.beat.clone())),
            _ => None,
        })
        .collect()
}

fn present(v: &PlacePanelView, id: u32) -> bool {
    v.people.iter().any(|p| p.id == Some(id))
}

/// Where someone can be found now, as the place view's location.
fn where_is(e: &Engine, person: u32) -> Option<LocationDto> {
    match talk_location(e, CharacterId(person))? {
        Location::Place { place } => Some(LocationDto::Place { place: place.0 }),
        _ => None,
    }
}

/// Every talk beat listed at a place is with someone there, of the run, with
/// the arc's own button and topic; every offer with someone there is listed.
fn lists_what_is_had_here(e: &Engine, v: &PlacePanelView) {
    let run = run_of(e, PLANT).unwrap().id;
    for t in &v.talks_here {
        assert!(present(v, t.person), "{t:?}");
        assert_eq!(t.arc, run.0);
        assert!(t.label.key.starts_with("talk-arc-plant-"), "{t:?}");
        assert!(!t.topic.is_empty());
    }
    for (p, beat) in talk_offers(e).iter().filter(|(p, _)| present(v, *p)) {
        assert!(
            v.talks_here
                .iter()
                .any(|t| t.person == *p && &t.beat == beat),
            "{beat} with {p}: {:?}",
            v.talks_here
        );
    }
}

/// The steward's short-time beat as the works lists it, for the phone
/// screenshot (`web/e2e/small-notes-8-shots.spec.ts`), which seats it on
/// whoever works at the room it draws. Written with
/// `MANDATE_WRITE_FIXTURES=1`; otherwise the file must still read as
/// today's view.
fn fixture(t: &mandate_protocol::TalkHereView) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/interior/fixtures/talk-beat.json");
    if std::env::var("MANDATE_WRITE_FIXTURES").is_ok() {
        std::fs::write(&path, serde_json::to_string_pretty(t).unwrap() + "\n").unwrap();
    } else {
        let on_disk: mandate_protocol::TalkHereView = serde_json::from_str(
            &std::fs::read_to_string(&path).expect(
                "talk-beat.json: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test talk_hotspot",
            ),
        )
        .unwrap();
        assert_eq!(on_disk.label.key, t.label.key);
    }
}

#[test]
fn a_place_lists_the_arcs_talk_with_whoever_is_there() {
    let c = only(&[PLANT]);
    let mut e = world(&c, PLANT_SEED);
    let plant = shock_plant(&mut e, 0.72, 30);
    for _ in 0..20 {
        if run_of(&e, PLANT).is_some() {
            break;
        }
        end_turn(&mut e);
    }
    assert_eq!(
        run_of(&e, PLANT).expect("short time raised it").stage,
        "short_time"
    );
    let works = LocationDto::Place {
        place: e.state().economy.plants[plant.index()].place.0,
    };

    // The works is entered by the room with the two talk hotspots.
    let v = place_panel_view(&e, works).unwrap();
    let recipe = v.interior.as_ref().expect("the works has a room");
    let talk: Vec<(&str, &str)> = recipe["hotspots"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|h| Some((h["id"].as_str()?, h["talk"].as_str()?)))
        .collect();
    assert_eq!(
        talk,
        [("managers_desk", "manager"), ("stewards_corner", "steward")]
    );

    // Short time is a hidden stage: where the one the arc would talk with
    // is, nothing of it is listed; once the player knows (the lab's switch)
    // it is.
    let (owner, need) = talk_offers(&e).into_iter().next().expect("a talk offer");
    assert_eq!(need, "need");
    let at = where_is(&e, owner).expect("the owner can be found");
    let v = place_panel_view(&e, at).unwrap();
    assert!(present(&v, owner));
    assert!(v.talks_here.is_empty(), "{:?}", v.talks_here);
    e.set_lab_omniscient(true);
    let v = place_panel_view(&e, at).unwrap();
    assert!(
        v.talks_here
            .iter()
            .any(|t| t.person == owner && t.beat == "need")
    );
    lists_what_is_had_here(&e, &v);
    e.set_lab_omniscient(false);

    // Under notice (in the open): the steward, who works at the plant, has
    // short time to talk about, and the works lists it with them.
    kit::until_stage(
        &mut e,
        PLANT,
        "notice",
        Policy::new(Kind::Passive, Scene::Away),
        60,
    );
    assert_eq!(run_of(&e, PLANT).unwrap().stage, "notice");
    let steward = run_of(&e, PLANT).unwrap().person("steward").unwrap().0;
    let mut seen = false;
    for _ in 0..8 {
        let v = place_panel_view(&e, works).unwrap();
        lists_what_is_had_here(&e, &v);
        if present(&v, steward) {
            let short = v
                .talks_here
                .iter()
                .find(|t| t.person == steward && t.beat == "short");
            assert!(short.is_some(), "{:?}", v.talks_here);
            fixture(short.unwrap());
            seen = true;
            break;
        }
        end_turn(&mut e);
        if run_of(&e, PLANT).is_none_or(|r| r.stage != "notice") {
            break;
        }
    }
    assert!(
        seen,
        "the steward is at the works on some turn under notice"
    );
}
