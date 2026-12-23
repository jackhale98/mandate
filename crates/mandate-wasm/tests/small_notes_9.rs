//! Small notes 9 (`docs/development/progress/2026-12-10-small-notes-9.md`),
//! through the protocol:
//!
//! - **labels**: a place with no proper name but a name of its own (a
//!   plant) is named by it (`LocationView::name_key`), so two works of one
//!   kind in a town never read alike; a hidden place found is still drawn
//!   as the building it stands in (`found`);
//! - **one calendar across a skip and a night**: the recap's and the skip
//!   summary's spans and the skip's progress name the days the bar shows
//!   (the day played, DEC-114), so a date never runs back;
//! - **the recap's gaps**: others' lobbying on the player's bills and the
//!   bills they vote on, and the home town's top stories about others.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::act::SkipTargetKind;
use mandate_content::condition::NpcDeedKind;
use mandate_core::math::PortableFloat;
use mandate_protocol::*;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::player::knowledge::{Level, Source, Subject};
use mandate_sim::world::PlaceId;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::BTreeMap;
use std::sync::Arc;

fn content() -> Arc<mandate_content::ContentBundle> {
    let (c, _) = mandate_content::load(&mandate_content::embedded::sources()).unwrap();
    Arc::new(c)
}

fn engine(c: &Arc<mandate_content::ContentBundle>, seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap()
}

/// A label as the web composes it: the proper name, else the place's own
/// name key and its arguments, else its kind.
fn label(l: &LocationView) -> String {
    if !l.name.is_empty() {
        return l.name.clone();
    }
    match (&l.name_key, &l.name_args) {
        (Some(k), Some(a)) => format!("{k}{a:?}"),
        _ => format!("place-{}", l.kind_key),
    }
}

// --- Labels ----------------------------------------------------------------------------

/// The owner's Quarryrow (seed 1): two factories read "Factory" twice. Each
/// plant is named by its own name now, and no two places in a town read
/// alike unless the town has two of a kind with no name of their own.
#[test]
fn two_works_of_one_kind_read_by_their_own_names() {
    let c = content();
    let mut twins = 0;
    for seed in [
        mandate_seeds::seed("union_hall_shows_the_works_yard"),
        2,
        3,
        4,
        5,
    ] {
        let e = engine(&c, seed);
        let v = town_places_view(&e).unwrap();
        let spots: Vec<&LocationView> = v
            .neighborhoods
            .iter()
            .flat_map(|h| h.spots.iter().map(|s| &s.location))
            .filter(|l| matches!(l.location, LocationDto::Place { .. }))
            .collect();
        let st = e.state();
        for l in &spots {
            let LocationDto::Place { place } = l.location else {
                unreachable!()
            };
            let plant = mandate_sim::economy::plants::at_place(&st.economy, PlaceId(place));
            if plant.is_some() && l.name.is_empty() {
                let key = l.name_key.as_deref().unwrap_or_default();
                assert!(
                    key.starts_with("place-plant-"),
                    "a plant is named by its name: {l:?}"
                );
                let args = l.name_args.as_ref().unwrap();
                assert!(
                    args.contains_key("stem") && args.contains_key("works_key"),
                    "{args:?}"
                );
            } else {
                assert_eq!(l.name_key, None, "only a plant has a name key: {l:?}");
            }
        }
        let kinds = |k: &str| spots.iter().filter(|l| l.kind_key == k).count();
        twins += spots.iter().filter(|l| kinds(&l.kind_key) > 1).count();
        // Works read alike only when the engine names them alike.
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for l in spots.iter().filter(|l| l.name_key.is_some()) {
            *seen.entry(label(l)).or_default() += 1;
        }
        assert!(seen.values().all(|n| *n == 1), "seed {seed}: {seen:?}");
    }
    assert!(twins > 0, "some town has two places of one kind");
}

/// A hidden place found keeps the building it stood in: listed and named
/// as itself, and sent with its `looks_like` among the found lots.
#[test]
fn a_hidden_place_found_is_drawn_as_it_stood() {
    let c = content();
    let mut e = engine(&c, mandate_seeds::seed("union_hall_shows_the_works_yard"));
    let st = e.state();
    let town = mandate_sim::player::home(st).unwrap();
    let yard = st
        .world
        .places
        .iter()
        .find(|p| p.municipality == town && p.kind.key() == "works_yard")
        .map(|p| p.id)
        .expect("a works yard");
    let before = town_places_view(&e).unwrap();
    let lot = before
        .hidden
        .iter()
        .find(|h| h.place == yard.0)
        .cloned()
        .unwrap();
    assert!(before.found.is_empty());
    e.setup(|st| {
        let on = st.calendar.date;
        let k = &mut st.player.as_mut().unwrap().knowledge;
        k.learn(
            Subject::Place { place: yard },
            Level::Known,
            on,
            Source::Lab,
        );
    });
    let after = town_places_view(&e).unwrap();
    assert!(after.hidden.iter().all(|h| h.place != yard.0));
    assert_eq!(
        after.found,
        vec![lot.clone()],
        "found, and still a {}",
        lot.looks_like
    );
    let map = municipality_view(&e, town.0).unwrap();
    assert!(
        map.found
            .iter()
            .any(|h| h.place == yard.0 && h.looks_like == lot.looks_like)
    );
}

// --- One calendar ----------------------------------------------------------------------

/// The day the bar shows (DEC-114).
fn bar(e: &Engine) -> u32 {
    overview(e).day.day_number
}

/// Ending a turn: the recap's night runs from the day the bar showed to
/// the day it shows next, never from the turn's first day.
#[test]
fn the_recap_s_night_runs_between_the_days_the_bar_shows() {
    let c = content();
    let mut floated = false;
    for seed in [1, 7] {
        let mut e = engine(&c, seed);
        for _ in 0..6 {
            let before = bar(&e);
            floated |= before != DateView::of(e.state().calendar.date).day_number;
            e.apply(Command::EndTurn).unwrap();
            let after = bar(&e);
            assert!(after > before, "the bar moves on: {before} -> {after}");
            let r = recap_view(&e, None).unwrap();
            assert_eq!(
                (r.from.day_number, r.to.day_number),
                (before, after),
                "seed {seed}"
            );
        }
    }
    assert!(
        floated,
        "some turn's day played is not its first day (else nothing is tested)"
    );
}

/// A skip names the days the bar showed before it and shows after it, and
/// its progress never names a day before the one the skip began on.
#[test]
fn a_skip_names_the_days_the_bar_shows() {
    let c = content();
    let seed = mandate_seeds::seed("act_skip_spans_two_turns");
    let mut e = engine(&c, seed);
    e.apply(Command::EndTurn).unwrap();
    let before = bar(&e);
    let mut seen = Vec::new();
    let mut progress = |p: &mandate_sim::skip::SkipProgress| {
        seen.push(act::SkipProgressView::of(p));
        true
    };
    e.skip_with(SkipTargetKind::NextSession, None, &mut progress)
        .unwrap();
    let after = bar(&e);
    let s = skip_summary_view(&e).unwrap();
    assert!(s.turns >= 2, "the skip ran {} turns", s.turns);
    assert_eq!(s.from.day_number, before, "from: the day the bar showed");
    assert_eq!(s.to.day_number, after, "to: the day the bar shows now");
    assert!(seen.len() >= 2);
    let mut last = before;
    for p in &seen {
        assert_eq!(p.from.day_number, before);
        assert!(p.date.day_number >= last, "the progress ran back: {seen:?}");
        last = p.date.day_number;
    }
    // Each night of the skip is kept too, and they join up day to day.
    let nights = &e.state().act.recaps;
    for w in nights.windows(2) {
        assert_eq!(w[0].end.shown(), w[1].start.shown());
    }
}

// --- The recap's gaps ------------------------------------------------------------------

/// Draft a parks bill and table it at home: its id.
fn table(e: &mut Engine) -> u32 {
    let bill = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template: "policy.parks".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    bill
}

/// Others' lobbying is named: who, on which bill, which side and how many
/// members, from what they really did (the NPC deeds of the turn); the
/// player's own bill first, at most [`recap::LOBBY_LINES`]; and a vote says
/// how many members others had worked on, each way.
#[test]
fn the_recap_names_others_lobbying_and_the_town_s_stories() {
    let c = content();
    let (mut lobby, mut mine, mut counted) = (0, 0, 0);
    for seed in [31, 1, 5] {
        let mut e = engine(&c, seed);
        table(&mut e);
        let me = e.state().player.as_ref().unwrap().politician;
        let my_char = e.state().politics.get(me).unwrap().character;
        for _ in 0..16 {
            e.apply(Command::EndTurn).unwrap();
            let r = recap_view(&e, None).unwrap();
            let night = e.state().act.recaps.last().unwrap();
            let deeds: Vec<_> = e
                .state()
                .politics
                .npc_deeds
                .iter()
                .filter(|d| d.on >= night.start.date && d.on < night.end.date)
                .filter(|d| matches!(d.deed, NpcDeedKind::LobbyFor | NpcDeedKind::LobbyAgainst))
                .collect();
            let lines: Vec<_> = r.items.iter().filter(|i| i.group == "lobby").collect();
            assert!(lines.len() <= recap::LOBBY_LINES);
            for l in &lines {
                let key = l.text.key.as_str();
                assert!(key.starts_with("recap-lobby-"), "{key}");
                let n: usize = l.text.args["n"].parse().unwrap();
                assert!(n >= 1);
                let Some(RecapTargetDto::Person { character }) = l.to else {
                    panic!("a lobbying line goes to the lobbyist: {l:?}")
                };
                assert_ne!(character, my_char.0, "never the player's own lobbying");
                // It happened: on a bill the lead lobbied that turn, that side, the
                // others' deeds worked on `n` members, by `more` + 1 lobbyists.
                let pro = key.ends_with("-for");
                let more: usize = l.text.args["more"].parse().unwrap();
                let side: Vec<_> = deeds
                    .iter()
                    .filter(|d| (d.deed == NpcDeedKind::LobbyFor) == pro && d.by != my_char)
                    .collect();
                let fits = side.iter().filter(|d| d.by.0 == character).any(|lead| {
                    let on: Vec<_> = side.iter().filter(|d| d.policy == lead.policy).collect();
                    let mut members: Vec<u32> =
                        on.iter().filter_map(|d| d.person.map(|p| p.0)).collect();
                    members.sort_unstable();
                    members.dedup();
                    let mut by: Vec<u32> = on.iter().map(|d| d.by.0).collect();
                    by.sort_unstable();
                    by.dedup();
                    members.len() == n && by.len() == more + 1
                });
                assert!(
                    fits,
                    "{key}: {n} members by {} lobbyists: {side:?}",
                    more + 1
                );
                assert!(l.text.args.contains_key("policy_key"), "{l:?}");
                if key.contains("-mine-") {
                    mine += 1;
                    // A bill the player sponsored: the one tabled here, or
                    // one the player's office put forward (F7, 2026-12-15:
                    // a world moved, and a property tax bill of the player's
                    // came up beside the parks bill).
                    let sponsored = |p: Option<u32>| {
                        p.and_then(|p| e.state().policy.instances.get(p as usize))
                            .is_some_and(|i| i.sponsor == Some(me))
                    };
                    assert!(
                        deeds
                            .iter()
                            .any(|d| d.by.0 == character && sponsored(d.policy)),
                        "{l:?}"
                    );
                }
            }
            // The player's bill before the others.
            let first_other = lines.iter().position(|l| !l.text.key.contains("-mine-"));
            if let Some(i) = first_other {
                assert!(lines[i..].iter().all(|l| !l.text.key.contains("-mine-")));
            }
            lobby += lines.len();
            for i in r.items.iter().filter_map(|i| i.vote.as_ref()) {
                counted += (i.others_for + i.others_against) as usize;
            }
        }
    }
    assert!(lobby > 0, "others lobbied on the bills the player votes on");
    assert!(mine > 0, "others lobbied on the player's own bill");
    assert!(counted > 0, "a vote counts the members others worked on");
}

/// The headline key a story is told by.
fn crate_article_key(e: &Engine, s: &mandate_sim::media::Story) -> Option<String> {
    media::article(e, s).map(|a| a.headline_key)
}

/// The town's stories in a recap are about others, in the player's home
/// town, the heaviest first, at most [`recap::TOWN_PRESS_LINES`].
#[test]
fn the_town_s_stories_are_the_heaviest_about_others_at_home() {
    let c = content();
    let mut told = 0;
    for seed in [1, 5, 31] {
        let mut e = engine(&c, seed);
        let me = e.state().player.as_ref().unwrap().politician;
        let home = mandate_sim::player::home(e.state()).unwrap().0;
        for _ in 0..10 {
            e.apply(Command::EndTurn).unwrap();
            let r = recap_view(&e, None).unwrap();
            let night = e.state().act.recaps.last().unwrap();
            let mut expect: Vec<&mandate_sim::media::Story> = e
                .state()
                .media
                .stories
                .iter()
                .rev()
                .filter(|s| s.date > night.start.date && s.date <= night.end.date)
                .filter(|s| s.town == home && s.subject != Some(me))
                .collect();
            expect.sort_by(|a, b| b.score.pcmp(&a.score));
            let want: Vec<String> = expect
                .iter()
                .filter_map(|s| crate_article_key(&e, s))
                .take(recap::TOWN_PRESS_LINES)
                .collect();
            let about_me = e
                .state()
                .media
                .stories
                .iter()
                .filter(|s| s.date > night.start.date && s.date <= night.end.date)
                .filter(|s| s.subject == Some(me))
                .count()
                .min(recap::PRESS_LINES);
            let press: Vec<String> = r
                .items
                .iter()
                .filter(|i| i.group == "press")
                .map(|i| i.text.key.clone())
                // A rumour about the player is told in the same group; it is
                // no story of the papers.
                .filter(|k| k != "skip-item-rumour")
                .collect();
            // About the player first (as before), then the town's.
            assert_eq!(press.len(), about_me + want.len(), "{press:?}");
            assert_eq!(press[about_me..].to_vec(), want);
            told += want.len();
        }
    }
    assert!(told > 0, "some night ran a story about the town");
}

/// Every new line renders whole: the lobbying keys, the vote's others, a
/// place's own name.
#[test]
fn the_new_keys_render() {
    let c = content();
    let ph = mandate_content::validate::fluent_placeholders(&c.locale_text("en"));
    let has = |k: &str, vars: &[&str]| {
        let p = ph.get(k).unwrap_or_else(|| panic!("no line `{k}`"));
        for v in vars {
            assert!(p.contains(*v), "`{k}` has no `${v}`: {p:?}");
        }
        assert!(p.iter().all(|x| vars.contains(&x.as_str())), "`{k}`: {p:?}");
    };
    for k in [
        "recap-lobby-mine-for",
        "recap-lobby-mine-against",
        "recap-lobby-for",
        "recap-lobby-against",
    ] {
        has(k, &["name", "more", "n", "policy"]);
    }
    has("recap-others-lobbied", &["for", "against"]);
    has("ui-recap-group-lobby", &[]);
    // A plant's name as a label: `place-plant-<form>` takes the stem and the works.
    let e = engine(&c, mandate_seeds::seed("union_hall_shows_the_works_yard"));
    let v = town_places_view(&e).unwrap();
    let named: Vec<_> = v
        .neighborhoods
        .iter()
        .flat_map(|h| h.spots.iter())
        .filter_map(|s| s.location.name_key.clone())
        .collect();
    assert!(!named.is_empty());
    for k in named {
        let p = ph.get(&k).unwrap();
        assert!(p.iter().all(|x| x == "stem" || x == "works"), "{k}: {p:?}");
    }
}
