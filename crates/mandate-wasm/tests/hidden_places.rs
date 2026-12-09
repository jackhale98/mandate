//! Hidden places on the knowledge ledger (M6 G2; DEC-090 D7, TOWN_GENERATION
//! §11, M6_ENGINE_CONTRACTS §1.1 `place`, §1.7):
//!
//! - generated towns have hidden places (content-driven: `places.jsonc`
//!   `hidden`), appended after every other place, unnamed;
//! - until the ledger holds one at `known`, the views leave it out (the
//!   town's places, the municipality panel, the map layers, talk's "about"
//!   list) and send it only as a layout lot drawn as an ordinary building;
//!   once known it is listed like any place;
//! - each route finds one: walking its streets (by the day part, or at any
//!   time once heard of), being shown on a visit (an introduction, a
//!   verb), a tip overheard, a talk lead followed, a story's `reveal_place`
//!   (`mandate-save/tests/knowledge_producers.rs`), arriving there;
//! - the K6 guard: an omniscient and a default player with the same
//!   commands live in one world.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::*;
use mandate_sim::actions::{Action, PlayerCommand};
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::places::Location;
use mandate_sim::player::knowledge::{self as k, LeadTarget, Level, Source, Subject};
use mandate_sim::talk::{self, TalkTarget};
use mandate_sim::world::{NeighborhoodId, PlaceId, PlaceKind};
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};

fn go(e: &mut Engine, loc: Location) {
    e.apply(Command::Player(PlayerCommand::MoveTo { location: loc }))
        .unwrap();
}

fn level(e: &Engine, place: PlaceId) -> Level {
    e.state()
        .player
        .as_ref()
        .unwrap()
        .knowledge
        .level(&Subject::Place { place })
}

/// The player's town's hidden places, by id.
fn hidden(e: &Engine) -> Vec<(PlaceId, PlaceKind, NeighborhoodId)> {
    let st = e.state();
    let town = kit::home(e);
    st.world
        .places
        .iter()
        .filter(|p| p.municipality == town && k::is_hidden(e.content(), p))
        .map(|p| (p.id, p.kind, p.neighborhood))
        .collect()
}

fn of_kind(e: &Engine, kind: PlaceKind) -> Option<(PlaceId, NeighborhoodId)> {
    hidden(e)
        .into_iter()
        .find(|(_, k, _)| *k == kind)
        .map(|(p, _, h)| (p, h))
}

/// The places the town's list shows (`TownPlacesView` spots).
fn listed(e: &Engine) -> Vec<PlaceId> {
    let v = town_places_view(e).unwrap();
    v.neighborhoods
        .iter()
        .flat_map(|h| &h.spots)
        .filter_map(|s| match s.location.location {
            LocationDto::Place { place } => Some(PlaceId(place)),
            _ => None,
        })
        .collect()
}

/// Spend the player's standard slots, so it is late at night.
fn late(e: &mut Engine) {
    e.setup(|st| {
        if let Some(pl) = st.player.as_mut() {
            pl.slots_used = pl.slot_cap();
        }
    });
}

/// Seeds whose home town has each of these hidden kinds.
fn seed_with(
    c: &std::sync::Arc<mandate_content::ContentBundle>,
    kinds: &[PlaceKind],
) -> (u64, Engine) {
    for seed in 1..80u64 {
        let e = world(c, seed);
        if kinds.iter().all(|k| of_kind(&e, *k).is_some()) {
            return (seed, e);
        }
    }
    panic!("no seed below 80 has {kinds:?} at home");
}

#[test]
fn towns_have_hidden_places_after_every_other() {
    let c = no_arcs();
    let mut towns = 0;
    let mut with = 0;
    for seed in [3u64, 17, 31] {
        let e = world(&c, seed);
        let st = e.state();
        let first = st
            .world
            .places
            .iter()
            .position(|p| k::is_hidden(e.content(), p))
            .expect("hidden places");
        // Every hidden place comes after every place the towns were made
        // with (no id moved). The places after them are works the burn-in
        // history opened, each a plant's.
        let hidden_end = st.world.places[first..]
            .iter()
            .position(|p| !k::is_hidden(e.content(), p))
            .map_or(st.world.places.len(), |n| first + n);
        for p in &st.world.places[hidden_end..] {
            assert!(
                st.economy.plants.iter().any(|x| x.place == p.id),
                "{seed}: {:?} {:?} after the hidden places is no works opened in history",
                p.id,
                p.kind
            );
        }
        for mu in &st.world.municipalities {
            towns += 1;
            let hid: Vec<_> = mu
                .places
                .iter()
                .map(|p| &st.world.places[p.index()])
                .filter(|p| k::is_hidden(e.content(), p))
                .collect();
            with += usize::from(!hid.is_empty());
            // Every town has its back room; none is named; one of a kind.
            assert!(
                hid.iter().any(|p| p.kind == PlaceKind::BackRoom),
                "{}",
                mu.name
            );
            for p in &hid {
                assert!(p.name.is_empty());
                assert_eq!(hid.iter().filter(|q| q.kind == p.kind).count(), 1);
                assert_eq!(
                    st.world.neighborhoods[p.neighborhood.index()].municipality,
                    mu.id
                );
            }
        }
    }
    assert_eq!(with, towns);
}

#[test]
fn hidden_places_are_redacted_until_known() {
    let c = no_arcs();
    let (seed, mut e) = seed_with(&c, &[PlaceKind::BackRoom]);
    let (back, hood) = of_kind(&e, PlaceKind::BackRoom).unwrap();
    let town = kit::home(&e);
    assert_eq!(level(&e, back), Level::Unknown);
    // The town's list, its lots, the municipality panel, talk's places.
    assert!(!listed(&e).contains(&back));
    let v = town_places_view(&e).unwrap();
    let lot = v.hidden.iter().find(|l| l.place == back.0).expect("a lot");
    assert_eq!(lot.neighborhood, hood.0);
    assert_eq!(lot.kind_key, "back_room");
    assert_eq!(lot.looks_like, "shop");
    let m = municipality_view(&e, town.0).unwrap();
    assert!(m.places.iter().all(|p| p.id != back.0));
    assert!(m.hidden.iter().any(|l| l.place == back.0));
    let gate = Gate::of(&e);
    assert!(!place_listed(&gate, e.state(), back));
    // No notebook entry and no gap name it.
    let nb = serde_json::to_string(&notebook_view(&e)).unwrap();
    assert!(!nb.contains("place-back_room"), "{nb}");
    // The lab switch lists everything (the views read `knows`).
    let mut lab = world(&c, seed);
    lab.set_lab_omniscient(true);
    assert!(listed(&lab).contains(&back));
    assert!(town_places_view(&lab).unwrap().hidden.is_empty());
    // Found: listed, routable, no longer a lot; the other views agree.
    go(&mut e, Location::Place { place: back });
    assert_eq!(level(&e, back), Level::Known);
    assert!(listed(&e).contains(&back));
    let v = town_places_view(&e).unwrap();
    assert!(v.hidden.iter().all(|l| l.place != back.0));
    let m = municipality_view(&e, town.0).unwrap();
    assert!(
        m.places
            .iter()
            .any(|p| p.id == back.0 && p.kind == "back_room")
    );
    let nb = notebook_view(&e).unwrap();
    let entry = nb
        .sections
        .iter()
        .flat_map(|s| &s.entries)
        .find(|x| x.title_key == "notebook-place")
        .expect("a notebook entry");
    assert_eq!(
        entry.args.get("place_key").map(String::as_str),
        Some("place-back_room")
    );
    assert!(entry.args.contains_key("hood"));
    // The same places, found or not, for the layout plan: the lot and the
    // spot stand in one neighbourhood.
    let spot = v
        .neighborhoods
        .iter()
        .find(|h| {
            h.spots
                .iter()
                .any(|s| s.location.location == LocationDto::Place { place: back.0 })
        })
        .unwrap();
    assert_eq!(spot.id, hood.0);
}

#[test]
fn walking_the_streets_finds_by_the_day_part_or_a_tip() {
    let c = no_arcs();
    let (_, mut e) = seed_with(&c, &[PlaceKind::BackRoom]);
    let (back, hood) = of_kind(&e, PlaceKind::BackRoom).unwrap();
    // By day the back room is a shop front like any other.
    go(&mut e, Location::Street { neighborhood: hood });
    assert_eq!(level(&e, back), Level::Unknown, "not found by day");
    // Late at night the light under the door gives it away.
    late(&mut e);
    go(&mut e, Location::Home);
    go(&mut e, Location::Street { neighborhood: hood });
    assert_eq!(level(&e, back), Level::Known, "found walking at night");
    let entry = e
        .state()
        .player
        .as_ref()
        .unwrap()
        .knowledge
        .entry(&Subject::Place { place: back })
        .unwrap();
    assert!(matches!(&entry.learned[0].source, Source::Action { action, .. } if action == "walk"));

    // A tip (the diner's introduction: `heard`) says where to look, and
    // then walking finds it at any time.
    let (_, mut f) = seed_with(&c, &[PlaceKind::BackRoom]);
    let (back, hood) = of_kind(&f, PlaceKind::BackRoom).unwrap();
    let diner = f
        .state()
        .world
        .places
        .iter()
        .find(|p| p.municipality == kit::home(&f) && p.kind == PlaceKind::Diner)
        .unwrap()
        .id;
    go(&mut f, Location::Place { place: diner });
    assert_eq!(level(&f, back), Level::Heard, "the diner's nod");
    assert!(
        !listed(&f).contains(&back),
        "heard is a hint, not a listing"
    );
    // The notebook's lead points to the streets, never to the place.
    let nb = notebook_view(&f).unwrap();
    let entry = nb
        .sections
        .iter()
        .flat_map(|s| &s.entries)
        .find(|x| x.subject == SubjectDto::Place { place: back.0 })
        .unwrap();
    let lead = entry.lead.as_ref().expect("a lead");
    assert_eq!(lead.key, "lead-notebook-hidden-place");
    assert_eq!(
        lead.to.as_ref().unwrap().location,
        LocationDto::Street {
            neighborhood: hood.0
        }
    );
    go(&mut f, Location::Street { neighborhood: hood });
    assert_eq!(level(&f, back), Level::Known, "found by day once heard of");
}

#[test]
fn being_shown_on_a_visit_finds_the_works_yard() {
    let c = no_arcs();
    let (_, mut e) = seed_with(&c, &[PlaceKind::WorksYard]);
    let (yard, _) = of_kind(&e, PlaceKind::WorksYard).unwrap();
    let union = e
        .state()
        .world
        .places
        .iter()
        .find(|p| p.municipality == kit::home(&e) && p.kind == PlaceKind::UnionHall)
        .map(|p| p.id);
    if let Some(union) = union {
        go(&mut e, Location::Place { place: union });
        assert_eq!(level(&e, yard), Level::Known, "the steward shows the yard");
        let entry = e
            .state()
            .player
            .as_ref()
            .unwrap()
            .knowledge
            .entry(&Subject::Place { place: yard })
            .unwrap();
        assert!(matches!(entry.learned[0].source, Source::Visit { place } if place == union));
    }
    // From the lookout's view (a verb's grant), where there is one.
    let (_, mut f) = seed_with(&c, &[PlaceKind::WorksYard, PlaceKind::Lookout]);
    let (yard, _) = of_kind(&f, PlaceKind::WorksYard).unwrap();
    let (look, _) = of_kind(&f, PlaceKind::Lookout).unwrap();
    // Morning: the verb's day parts.
    go(&mut f, Location::Place { place: look });
    assert_eq!(level(&f, look), Level::Known, "arriving finds it");
    assert_eq!(level(&f, yard), Level::Unknown);
    f.apply(Command::Player(PlayerCommand::Act {
        action: Action::Visit {
            verb: "verb.take_in_view".into(),
        },
        late_night: false,
    }))
    .unwrap();
    assert_eq!(level(&f, yard), Level::Known, "seen from above");
}

#[test]
fn a_tip_overheard_names_the_back_room() {
    let c = no_arcs();
    for seed in 1..40u64 {
        let mut e = world(&c, seed);
        let Some((back, hood)) = of_kind(&e, PlaceKind::BackRoom) else {
            continue;
        };
        let market = e
            .state()
            .world
            .places
            .iter()
            .find(|p| {
                p.municipality == kit::home(&e)
                    && p.kind == PlaceKind::Market
                    && p.neighborhood == hood
            })
            .map(|p| p.id);
        let Some(market) = market else { continue };
        for _ in 0..30 {
            go(&mut e, Location::Place { place: market });
            go(&mut e, Location::Home);
            let entry = e
                .state()
                .player
                .as_ref()
                .unwrap()
                .knowledge
                .entry(&Subject::Place { place: back })
                .cloned();
            if let Some(entry) = entry {
                assert_eq!(entry.level, Level::Heard, "a tip is a hint");
                assert!(
                    matches!(&entry.learned[0].source, Source::Overheard { line, .. } if line == "overheard.tip.back_room")
                );
                assert!(!listed(&e).contains(&back));
                return;
            }
            kit::end_turn(&mut e);
        }
    }
    panic!("the tip was never overheard");
}

/// The diner owner's who-runs-things line leads to the back room; following
/// the lead (a `Go` to it, as the pocket's route sends) finds it.
#[test]
fn a_talk_lead_followed_finds_the_back_room() {
    let c = no_arcs();
    for seed in 1..60u64 {
        let mut e = world(&c, seed);
        let Some((back, _)) = of_kind(&e, PlaceKind::BackRoom) else {
            continue;
        };
        let owner: Option<CharacterId> = e
            .state()
            .politics
            .characters
            .people
            .iter()
            .map(|p| p.id)
            .find(|id| {
                // A diner owner in the player's town.
                let at = characters::routines::whereabouts(e.state(), e.content(), *id);
                let town = match at {
                    Some(Location::Place { place }) => {
                        Some(e.state().world.places[place.index()].municipality)
                    }
                    Some(Location::Street { neighborhood }) => {
                        Some(e.state().world.neighborhoods[neighborhood.index()].municipality)
                    }
                    _ => None,
                };
                kit::occupation(&e, *id) == "occupation.diner_owner" && town == Some(kit::home(&e))
            });
        let Some(owner) = owner else { continue };
        if !talk::can_talk(e.state(), e.content(), owner) {
            let at = characters::routines::whereabouts(e.state(), e.content(), owner).unwrap();
            go(&mut e, at);
        }
        if !talk::can_talk(e.state(), e.content(), owner) {
            continue;
        }
        let r = e.apply(Command::Player(PlayerCommand::Talk {
            to: TalkTarget::Person { person: owner },
            topic: "topic.who_runs".into(),
            about: None,
            late_night: false,
        }));
        if r.is_err() {
            continue;
        }
        let lead = e
            .state()
            .player
            .as_ref()
            .unwrap()
            .knowledge
            .leads
            .iter()
            .find(|l| matches!(&l.to, LeadTarget::PlaceKind { kind, .. } if kind == "back_room"))
            .cloned();
        let Some(_) = lead else { continue };
        // The lead's route goes to the place itself (led there: it works).
        let nb = notebook_view(&e).unwrap();
        let lv = nb
            .leads
            .iter()
            .find(|l| l.key == "lead-ask-back-room")
            .expect("the lead in the notebook");
        assert_eq!(
            lv.to.as_ref().unwrap().location,
            LocationDto::Place { place: back.0 }
        );
        // Not found yet (the diner's introduction may have said there is one).
        assert!(level(&e, back) < Level::Known);
        assert!(!listed(&e).contains(&back));
        e.apply(Command::Player(PlayerCommand::Go {
            location: Location::Place { place: back },
            then: None,
        }))
        .unwrap();
        assert_eq!(level(&e, back), Level::Known);
        assert!(listed(&e).contains(&back));
        return;
    }
    panic!("no diner owner gave the back-room lead in 60 seeds");
}

/// K6 (DEC-091): with the same commands (walking every neighbourhood by day
/// and at night, visiting each hidden place and the diner, then turns), an
/// omniscient and a default player live in the same world.
#[test]
fn an_omniscient_and_a_default_player_find_the_same_world() {
    let c = no_arcs();
    let commands = |e: &Engine| -> Vec<Location> {
        let st = e.state();
        let mu = &st.world.municipalities[kit::home(e).index()];
        let mut out: Vec<Location> = mu
            .neighborhoods
            .iter()
            .map(|h| Location::Street { neighborhood: *h })
            .collect();
        out.extend(
            hidden(e)
                .into_iter()
                .map(|(p, _, _)| Location::Place { place: p }),
        );
        out
    };
    for seed in [5u64, 61] {
        let mut a = world(&c, seed);
        let mut lab = world(&c, seed);
        lab.set_lab_omniscient(true);
        for turn in 0..6 {
            for e in [&mut a, &mut lab] {
                for loc in commands(e) {
                    go(e, loc);
                }
                if turn % 2 == 1 {
                    late(e);
                    for loc in commands(e) {
                        go(e, loc);
                    }
                }
                kit::end_turn(e);
            }
            assert_eq!(
                state_less_ledger(&a),
                state_less_ledger(&lab),
                "seed {seed}, turn {turn}"
            );
        }
        assert_ne!(
            a.state().player.as_ref().unwrap().knowledge,
            lab.state().player.as_ref().unwrap().knowledge
        );
    }
}

fn state_less_ledger(e: &Engine) -> serde_json::Value {
    let mut v = serde_json::to_value(e.state()).unwrap();
    v.pointer_mut("/player")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("knowledge");
    v
}
