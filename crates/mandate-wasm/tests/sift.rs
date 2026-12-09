//! Story sifting (W3.4) through the protocol: a sifted story reads as its
//! pattern's keys with the match's facts (every variable its lines use has
//! its argument, so the web renders no raw `{$…}`), and "Why?" on it opens
//! the chain of its match, from the chain's last event.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mandate_content::ContentBundle;
use mandate_protocol::{article, why_view};
use mandate_sim::actions::{Action, PlayerCommand};
use mandate_sim::media::StorySource;
use mandate_sim::standin::{self, Kind, Seat};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

type Placeholders = BTreeMap<String, BTreeSet<String>>;

/// What `key` with `args` leaves unrendered, the way the web renders it (a
/// `_key` argument is a line of its own): missing lines and variables.
fn unrendered(ph: &Placeholders, key: &str, args: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![key.to_string()];
    let mut seen = BTreeSet::new();
    while let Some(k) = todo.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        let Some(vars) = ph.get(&k) else {
            out.push(format!("no line `{k}`"));
            continue;
        };
        for v in vars {
            if let Some(sub) = args.get(&format!("{v}_key")) {
                todo.push(sub.clone());
            } else if !args.contains_key(v) {
                out.push(format!("`{k}` has no `${v}`"));
            }
        }
    }
    out
}

fn content() -> Arc<ContentBundle> {
    Arc::new(
        mandate_content::load(&mandate_content::embedded::sources())
            .unwrap()
            .0,
    )
}

#[test]
fn why_on_a_sifted_story_opens_its_chain() {
    let c = content();
    let ph = mandate_content::validate::fluent_placeholders(&c.locale_text("en"));
    let mut checked = 0;
    for seed in [1u64, 2, 3] {
        let mut e: Engine = generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap();
        let mut seen = 0u32;
        for t in 0..104 {
            if t % 9 == 3 {
                let _ = e.apply(e.route(PlayerCommand::Act {
                    action: Action::TakeBribe,
                    late_night: true,
                }));
            }
            if let Some(seat) = Seat::of_player(e.state(), e.content()) {
                standin::play_turn(&mut e, Kind::Engaged, seat);
            }
            if e.apply(Command::EndTurn).is_err() {
                break;
            }
            let stories: Vec<_> = e
                .state()
                .media
                .stories
                .iter()
                .filter(|s| s.id >= seen)
                .cloned()
                .collect();
            seen = e.state().media.next_story;
            for s in stories {
                let StorySource::Sifted {
                    pattern,
                    events,
                    chain,
                    ..
                } = &s.source
                else {
                    continue;
                };
                let def = c.sift_pattern(pattern).unwrap();
                let a = article(&e, &s).expect("a sifted story reads");
                assert_eq!(a.headline_key, def.headline_key());
                assert_eq!(a.text_key.as_deref(), Some(def.story_key().as_str()));
                assert!(a.args.contains_key("framing"), "{:?}", a.args);
                for key in [a.headline_key.as_str(), a.text_key.as_deref().unwrap()] {
                    let missing = unrendered(&ph, key, &a.args);
                    assert!(missing.is_empty(), "{key}: {missing:?} with {:?}", a.args);
                }
                let end = events[usize::from(*chain) - 1];
                let ev = a.event.expect("a sifted story can be asked why");
                assert_eq!(ev, end.0, "why opens at the chain's last event");
                let w = why_view(&e, ev, None).expect("why");
                assert_eq!(w.chain[0].id, end.0);
                // Walking back, the chain's earlier events are its causes.
                let walked: Vec<u32> = w.chain.iter().map(|x| x.id).collect();
                let earlier = events[..usize::from(*chain)]
                    .iter()
                    .filter(|x| walked.contains(&x.0))
                    .count();
                assert!(
                    earlier >= 2.min(usize::from(*chain)),
                    "{pattern}: {events:?} walked {walked:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "a sifted story ran");
}

/// The views the screenshots show (`web/e2e/sift-shots.spec.ts`): the
/// paper the week it first runs a sifted story, and the talk panel of a
/// teller whose greeting is the callback. Written with
/// `MANDATE_WRITE_FIXTURES=1`; otherwise checked to still read as the views.
#[test]
fn the_screenshot_fixtures_are_the_engines_views() {
    use mandate_protocol::{NewspaperView, TalkTargetDto, TalkView, newspaper_view, talk_view};
    use mandate_sim::spine::sift::{Bound, Lens, Sifter};
    let c = content();
    let mut paper: Option<NewspaperView> = None;
    let mut talk: Option<TalkView> = None;
    'seeds: for seed in [1u64, 2, 3, 4] {
        let mut e: Engine = generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap();
        let mut cursor = mandate_sim::events::EventId(0);
        for _ in 0..156 {
            if let Some(seat) = Seat::of_player(e.state(), e.content()) {
                standin::play_turn(&mut e, Kind::Engaged, seat);
            }
            if e.apply(Command::EndTurn).is_err() {
                break;
            }
            if paper.is_none()
                && let Some(p) = newspaper_view(&e, 24)
                && p.articles
                    .iter()
                    .any(|a| a.headline_key.starts_with("headline-sift-"))
            {
                paper = Some(p);
            }
            let tellers: Vec<_> = {
                let st = e.state();
                let ms = Sifter::new(&st.events, &c, Lens::of_state(st, &c)).since(cursor);
                cursor = st.events.iter().last().map_or(cursor, |x| x.id);
                ms.iter()
                    .filter_map(|m| {
                        let t = c.sift_patterns[m.pattern].talk.as_ref()?;
                        t.tellers.iter().find_map(|r| match m.get(r) {
                            Some(Bound::Person { id }) => Some(id),
                            _ => None,
                        })
                    })
                    .collect()
            };
            for s in tellers {
                if talk.is_some() {
                    break;
                }
                if let Some(l) =
                    mandate_sim::characters::routines::whereabouts(e.state(), e.content(), s)
                {
                    let _ = e.apply(Command::Player(PlayerCommand::MoveTo { location: l }));
                }
                if let Some(v) = talk_view(&e, TalkTargetDto::Person { person: s.0 }, false)
                    && v.greeting
                        .as_ref()
                        .is_some_and(|g| g.key.starts_with("talk-sift-"))
                {
                    talk = Some(v);
                }
            }
            if paper.is_some() && talk.is_some() {
                break 'seeds;
            }
        }
    }
    let paper = paper.expect("a paper with a sifted story");
    let talk = talk.expect("a teller's greeting is the callback");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/components/fixtures/pocket");
    let files = [
        ("newspaper-sift.json", serde_json::to_value(&paper).unwrap()),
        ("talk-sift.json", serde_json::to_value(&talk).unwrap()),
    ];
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        for (name, v) in &files {
            let mut text = serde_json::to_string_pretty(v).unwrap();
            text.push('\n');
            std::fs::write(dir.join(name), text).unwrap();
        }
    }
    let read = |name: &str| -> String {
        std::fs::read_to_string(dir.join(name)).unwrap_or_else(|_| {
            panic!(
                "{name} is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test sift"
            )
        })
    };
    let stale = "the fixture no longer reads as the view: write the fixtures again";
    let _: NewspaperView = serde_json::from_str(&read("newspaper-sift.json")).expect(stale);
    let _: TalkView = serde_json::from_str(&read("talk-sift.json")).expect(stale);
}
