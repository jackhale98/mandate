//! The town's pitch (small notes 9): `TownPlaceStateView.pitch` marks the
//! place the club plays at, which the street draws as a pitch. While the
//! team's story is live it is the park its `pitch` role cast, so the "match"
//! visit and the story's picture are at the pitch the street shows.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::{club_pitch, town_state_view};
use mandate_sim::arcs::ArcActor;
use mandate_testkit::{self as kit, world};

const TEAM: &str = "arc.team";

fn pitches(e: &mandate_sim::Engine) -> Vec<u32> {
    let v = town_state_view(e, kit::home(e).0).expect("the home town's view");
    v.places
        .iter()
        .filter(|p| p.pitch == Some(true))
        .map(|p| p.id)
        .collect()
}

#[test]
fn the_pitch_on_the_street_is_the_park_the_team_plays_at() {
    let content = kit::only(&[TEAM]);
    let mut e = world(&content, 3);
    let before = pitches(&e);
    assert_eq!(before.len(), 1, "one pitch in the town: {before:?}");
    let run = kit::raised(&mut e, TEAM);
    let cast = run
        .cast
        .iter()
        .find(|c| c.role == "pitch")
        .expect("the pitch role");
    let ArcActor::Place { id } = cast.actor else {
        panic!("the pitch is a place: {:?}", cast.actor)
    };
    assert_eq!(pitches(&e), vec![id.0], "the street's pitch is the story's");
    assert_eq!(before, vec![id.0], "and was there before the story");
    assert_eq!(club_pitch(&e, kit::home(&e)), Some(id));
}

#[test]
fn every_town_with_an_open_park_and_a_crowd_has_one_pitch() {
    let content = kit::no_arcs();
    for seed in [1, 2, 5, 8] {
        let e = world(&content, seed);
        for m in &e.state().world.municipalities {
            let n = town_state_view(&e, m.id.0)
                .map(|v| v.places.iter().filter(|p| p.pitch == Some(true)).count())
                .unwrap_or(0);
            let expected = usize::from(club_pitch(&e, m.id).is_some());
            assert_eq!(n, expected, "seed {seed}, town {}", m.id.0);
        }
    }
}
