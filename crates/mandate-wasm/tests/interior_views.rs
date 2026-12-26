//! Round 9's interiors (DEC-088; round 10's below): at the news office, the party office, the
//! community centre and the union hall the place view carries the kind's
//! recipe (the content's JSON the client composes the room from), and whoever
//! heads the organisation that is the place (the editor, the party chair,
//! the union steward: an occupation with `leader`) is `presiding` there, so
//! the room seats them at the head's desk; nobody is placed by office or
//! name (DEC-098).
//!
//! Also the web fixture the room tests read: each place's view as the engine
//! made it with the player there, written with
//! `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test interior_views`;
//! otherwise the file must still read as today's views.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::*;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::places::Location;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

const KINDS: [&str; 4] = [
    "news_office",
    "party_office",
    "community_centre",
    "union_hall",
];

fn game(seed: u64) -> Engine {
    let c = Arc::new(
        mandate_content::load(&mandate_content::embedded::sources())
            .unwrap()
            .0,
    );
    generate(&WorldConfig::new(seed, WorldSize::Small), c).unwrap()
}

/// The player's town's first place of each kind.
fn places(e: &Engine) -> BTreeMap<&'static str, Location> {
    let st = e.state();
    let home = mandate_sim::player::home(st).unwrap().0;
    let mut out = BTreeMap::new();
    for p in &st.world.places {
        let key = p.kind.key();
        if p.municipality.0 == home && KINDS.contains(&key) && !out.contains_key(key) {
            let k = KINDS.iter().find(|k| **k == key).unwrap();
            out.insert(*k, Location::Place { place: p.id });
        }
    }
    out
}

/// The views of the four places, each taken with the player there.
fn views_of(
    e: &mut Engine,
    at: &BTreeMap<&'static str, Location>,
) -> BTreeMap<&'static str, PlacePanelView> {
    let mut views = BTreeMap::new();
    for (kind, loc) in at {
        e.apply(Command::Player(PlayerCommand::MoveTo { location: *loc }))
            .unwrap();
        let v = place_panel_view(e, LocationDto::of(*loc)).unwrap();
        assert!(v.here, "{kind}");
        let recipe = v
            .interior
            .as_ref()
            .expect("the room's recipe comes with the view");
        assert_eq!(recipe["id"], format!("interior.{kind}"), "{kind}");
        assert_eq!(v.here_as.len(), v.people.len());
        views.insert(*kind, v);
    }
    views
}

/// What the room tests (`web/src/interior/offers.test.ts`) seat: the head
/// at the paper and at the union hall, and someone at work (the organiser)
/// first in the community centre. Who is in on the first morning follows
/// their routines, so a world is chosen where they are.
fn seats_the_room_tests(views: &BTreeMap<&'static str, PlacePanelView>) -> bool {
    let presides = |k: &str| views[k].here_as.iter().any(|h| h == "presiding");
    presides("news_office")
        && presides("union_hall")
        && views["community_centre"]
            .here_as
            .first()
            .is_some_and(|h| h == "works")
}

#[test]
fn round_nine_places_carry_their_rooms_and_heads_preside() {
    // The first world whose player's town has all four, with the people
    // the room tests seat in on the first morning (the names and seeds move
    // with worldgen and routines; only that matters).
    let (e, at, views) = (1..80u64)
        .filter_map(|seed| {
            let mut e = game(seed);
            let at = places(&e);
            if at.len() != KINDS.len() {
                return None;
            }
            let views = views_of(&mut e, &at);
            seats_the_room_tests(&views).then_some((e, at, views))
        })
        .next()
        .expect("a town with a paper, a party office, a community centre and a union hall, their people in");
    // The heads: wherever someone presides at these places, they are the
    // leader whose own workplace it is; their staff work there.
    let st = e.state();
    let content = e.content();
    for (kind, v) in &views {
        for (p, how) in v.people.iter().zip(&v.here_as) {
            let Some(id) = p.id else { continue };
            let c = st
                .politics
                .characters
                .get(mandate_sim::characters::CharacterId(id))
                .unwrap();
            let Some(n) = c.named.as_deref() else {
                continue;
            };
            let Location::Place { place } = at[kind] else {
                unreachable!()
            };
            if n.place == Some(place) {
                let leader = content.occupation(&n.occupation).is_some_and(|o| o.leader);
                assert_eq!(
                    how,
                    if leader { "presiding" } else { "works" },
                    "{kind}: {}",
                    n.occupation
                );
            }
        }
    }
    assert!(
        views
            .values()
            .any(|v| v.here_as.iter().any(|h| h == "presiding")),
        "someone heads one of the four places at the start of play"
    );
    // The web fixture.
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/interior/fixtures/places.json");
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut text = serde_json::to_string_pretty(&views).unwrap();
        text.push('\n');
        std::fs::write(&path, text).unwrap();
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("places.json is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test interior_views")
    });
    let read: BTreeMap<String, PlacePanelView> = serde_json::from_str(&text)
        .expect("the fixture no longer reads as the view: write it again");
    assert_eq!(read.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut k = KINDS.to_vec();
        k.sort_unstable();
        k
    });
}

// ---- Round 10 ------------------------------------------------------------------

/// Round 10's rooms: the works (one recipe for the factory, the mill, the
/// mine and the port), the clinic, the school and the business association.
const KINDS_10: [&str; 4] = ["works", "clinic", "school", "business_association"];

/// The player's town's first place of each of round 10's kinds (the works:
/// the first factory, mill, mine, quarry, oil field or port).
fn places_10(e: &Engine) -> BTreeMap<&'static str, Location> {
    let st = e.state();
    let home = mandate_sim::player::home(st).unwrap().0;
    let mut out = BTreeMap::new();
    for p in &st.world.places {
        let key = match p.kind.key() {
            "factory" | "mill" | "mine" | "quarry" | "oil_field" | "port" => "works",
            k => k,
        };
        if p.municipality.0 == home && KINDS_10.contains(&key) && !out.contains_key(key) {
            let k = KINDS_10.iter().find(|k| **k == key).unwrap();
            out.insert(*k, Location::Place { place: p.id });
        }
    }
    out
}

#[test]
fn round_ten_places_carry_their_rooms_and_heads_preside() {
    // The first world whose player's town has the four, with someone
    // presiding at each on the first morning: the manager at the works, the
    // doctor at the clinic (`presides`), the head at the school (`presides`),
    // the chair at the business association (a leader).
    let (e, at, views) = (1..200u64)
        .filter_map(|seed| {
            let mut e = game(seed);
            let at = places_10(&e);
            if at.len() != KINDS_10.len() {
                return None;
            }
            let mut views = BTreeMap::new();
            for (kind, loc) in &at {
                e.apply(Command::Player(PlayerCommand::MoveTo { location: *loc }))
                    .unwrap();
                let v = place_panel_view(&e, LocationDto::of(*loc)).unwrap();
                assert!(v.here, "{kind}");
                let recipe = v
                    .interior
                    .as_ref()
                    .expect("the room's recipe comes with the view");
                assert_eq!(recipe["id"], format!("interior.{kind}"), "{kind}");
                assert_eq!(v.here_as.len(), v.people.len());
                views.insert(*kind, v);
            }
            views
                .values()
                .all(|v| v.here_as.iter().any(|h| h == "presiding"))
                .then_some((e, at, views))
        })
        .next()
        .expect("a town with a works, a clinic, a school and a business association, each head in");
    // Whoever presides is named at the place, and a leader or one who
    // `presides` there; everyone else named there works there.
    let st = e.state();
    let content = e.content();
    for (kind, v) in &views {
        let Location::Place { place } = at[kind] else {
            unreachable!()
        };
        for (p, how) in v.people.iter().zip(&v.here_as) {
            let Some(id) = p.id else { continue };
            let c = st
                .politics
                .characters
                .get(mandate_sim::characters::CharacterId(id))
                .unwrap();
            let Some(n) = c.named.as_deref() else {
                continue;
            };
            if n.place == Some(place) {
                let heads = content
                    .occupation(&n.occupation)
                    .is_some_and(|o| o.leader || o.presides);
                assert_eq!(
                    how,
                    if heads { "presiding" } else { "works" },
                    "{kind}: {}",
                    n.occupation
                );
            }
        }
    }
    // The web fixture (`web/src/interior/offers.test.ts`).
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/interior/fixtures/places-round10.json");
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        let mut text = serde_json::to_string_pretty(&views).unwrap();
        text.push('\n');
        std::fs::write(&path, text).unwrap();
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("places-round10.json is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test interior_views")
    });
    let read: BTreeMap<String, PlacePanelView> = serde_json::from_str(&text)
        .expect("the fixture no longer reads as the view: write it again");
    assert_eq!(read.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut k = KINDS_10.to_vec();
        k.sort_unstable();
        k
    });
}

// ---- Round 11 ------------------------------------------------------------------

/// Round 11's rooms with people of their own that a player's own town can
/// have in the open: the market always, the hotel in some. (The other
/// recipes are checked in `mandate-content/tests/interiors.rs` and
/// `web/src/interior/round11.test.ts`; most of their places stand in cities,
/// where no career starts yet.)
const KINDS_11: [&str; 2] = ["hotel", "market"];

#[test]
fn round_eleven_places_carry_their_rooms() {
    // Each view is from the first world whose player's town has the place,
    // with someone who works there in.
    let mut views: BTreeMap<&'static str, PlacePanelView> = BTreeMap::new();
    for seed in 1..60u64 {
        if views.len() == KINDS_11.len() {
            break;
        }
        let mut e = game(seed);
        let home = mandate_sim::player::home(e.state()).unwrap().0;
        for kind in KINDS_11 {
            if views.contains_key(kind) {
                continue;
            }
            let places = &e.state().world.places;
            let Some(p) = places
                .iter()
                .find(|p| p.municipality.0 == home && p.kind.key() == kind)
            else {
                continue;
            };
            let loc = Location::Place { place: p.id };
            e.apply(Command::Player(PlayerCommand::MoveTo { location: loc }))
                .unwrap();
            let v = place_panel_view(&e, LocationDto::of(loc)).unwrap();
            assert!(v.here, "{kind}");
            let recipe = v
                .interior
                .as_ref()
                .expect("the room's recipe comes with the view");
            assert_eq!(recipe["id"], format!("interior.{kind}"), "{kind}");
            assert_eq!(v.here_as.len(), v.people.len());
            // Traders and the hotel's manager work at theirs.
            if v.here_as.iter().any(|h| h == "works") {
                views.insert(kind, v);
            }
        }
    }
    assert_eq!(views.len(), KINDS_11.len(), "{:?}", views.keys());
    // The web fixture (`web/src/interior/round11.test.ts`).
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/interior/fixtures/places-round11.json");
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        let mut text = serde_json::to_string_pretty(&views).unwrap();
        text.push('\n');
        std::fs::write(&path, text).unwrap();
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("places-round11.json is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test interior_views")
    });
    let read: BTreeMap<String, PlacePanelView> = serde_json::from_str(&text)
        .expect("the fixture no longer reads as the view: write it again");
    assert_eq!(read.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut k = KINDS_11.to_vec();
        k.sort_unstable();
        k
    });
}
