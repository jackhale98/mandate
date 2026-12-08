#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The press covers the player's work (E5, M6 checklist (b)): a law the
//! player brought in or voted for, a public ask or campaign promise kept or
//! broken, a repair their casework moved up the queue. Over worlds an
//! engaged stand-in plays:
//!
//! - most careers see a story about their work, and each story is a deed
//!   of theirs the log keeps (REQ-003);
//! - a story per deed and outlet, never one per turn;
//! - the same seed runs the same stories.
//!
//! `MANDATE_PRESS_SEEDS` (default 4) and `MANDATE_PRESS_TURNS` (default 52,
//! two years) widen the run; it prints the stories per run by kind.

use mandate_content::{ContentBundle, bundle::read_dir_sources, load};
use mandate_sim::media::{self, StorySource, WorkKind};
use mandate_sim::scheduler::Reads;
use mandate_sim::standin::{self, Kind, Seat};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

fn base() -> Arc<ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    Arc::new(load(&src).unwrap().0)
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// One engaged career: the stories about the player's work, by kind; the
/// deeds the log recorded; the problems the audit found.
struct Run {
    stories: BTreeMap<&'static str, u32>,
    deeds: u32,
    covered: u32,
    problems: Vec<String>,
    log: Vec<String>,
    /// Stories by the outlet's slant (`hostile`, `straight`, `sympathetic`).
    framing: BTreeMap<&'static str, u32>,
}

fn play(c: &Arc<ContentBundle>, seed: u64, turns: u64) -> Run {
    let mut e: Engine = generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap();
    let mut run = Run {
        stories: BTreeMap::new(),
        deeds: 0,
        covered: 0,
        problems: Vec::new(),
        log: Vec::new(),
        framing: BTreeMap::new(),
    };
    let mut seen_story = e.state().media.next_story;
    let mut seen_event = e.state().events.iter().last().map_or(0, |x| x.id.0);
    let mut deeds: Vec<u32> = Vec::new();
    for _ in 0..turns {
        if let Some(seat) = Seat::of_player(e.state(), e.content()) {
            standin::play_turn(&mut e, Kind::Engaged, seat);
        }
        if e.apply(Command::EndTurn).is_err() {
            break;
        }
        let st = e.state();
        // The player's deeds the log recorded this turn (what the press reads).
        if let Some(pl) = st.player.as_ref() {
            let r = Reads::of_state(st, e.content());
            for ev in st.events.iter().filter(|x| x.id.0 > seen_event) {
                if media::work_of(&r, pl.politician, pl.home().0, &ev.kind).is_some() {
                    deeds.push(ev.id.0);
                }
            }
        }
        seen_event = st.events.iter().last().map_or(seen_event, |x| x.id.0);
        for s in st.media.stories.iter().filter(|s| s.id >= seen_story) {
            let StorySource::Work { event, kind } = s.source else {
                continue;
            };
            *run.stories.entry(kind.key()).or_default() += 1;
            run.log
                .push(format!("{}:{}:{}", s.date.0, kind.key(), s.outlet));
            let slant = if s.framing < -0.25 {
                "hostile"
            } else if s.framing > 0.25 {
                "sympathetic"
            } else {
                "straight"
            };
            *run.framing.entry(slant).or_default() += 1;
            for p in media::audit_story(st, s) {
                run.problems.push(format!("seed {seed}: {p}"));
            }
            if st.events.get(event).is_none() {
                run.problems
                    .push(format!("seed {seed}: story {} has no event", s.id));
            }
            if !deeds.contains(&event.0) {
                run.problems.push(format!(
                    "seed {seed}: story {} is no deed of the turn's",
                    s.id
                ));
            }
        }
        seen_story = st.media.next_story;
    }
    run.deeds = deeds.len() as u32;
    let st = e.state();
    run.covered = deeds
        .iter()
        .filter(|d| {
            st.media
                .stories
                .iter()
                .any(|s| matches!(s.source, StorySource::Work { event, .. } if event.0 == **d))
        })
        .count() as u32;
    // A story per deed and outlet: never the same deed twice in one paper.
    let mut pairs: Vec<(u32, u32)> = st
        .media
        .stories
        .iter()
        .filter_map(|s| match s.source {
            StorySource::Work { event, .. } => Some((event.0, s.outlet)),
            _ => None,
        })
        .collect();
    let n = pairs.len();
    pairs.sort_unstable();
    pairs.dedup();
    if pairs.len() != n {
        run.problems
            .push(format!("seed {seed}: a deed ran twice in one outlet"));
    }
    run
}

/// An engaged player's work is news in most worlds, each story a deed of
/// theirs (REQ-003), at most once per outlet.
#[test]
fn the_press_covers_an_engaged_players_work() {
    let c = base();
    let seeds = env("MANDATE_PRESS_SEEDS", 4);
    let turns = env("MANDATE_PRESS_TURNS", 52);
    let mut problems = Vec::new();
    let mut with = 0;
    let mut total: BTreeMap<&'static str, u32> = BTreeMap::new();
    let (mut deeds, mut covered) = (0, 0);
    for seed in 1..=seeds {
        let r = play(&c, seed, turns);
        let n: u32 = r.stories.values().sum();
        eprintln!(
            "seed {seed}: {n} stories {:?}; {} deeds, {} covered",
            r.stories, r.deeds, r.covered
        );
        with += u64::from(n > 0);
        for (k, v) in r.stories.iter().chain(&r.framing) {
            *total.entry(k).or_default() += v;
        }
        deeds += r.deeds;
        covered += r.covered;
        problems.extend(r.problems);
    }
    eprintln!(
        "{seeds} seeds × {turns} turns: runs with a story {with}/{seeds}; stories {total:?}; deeds {deeds}, covered {covered}"
    );
    assert!(
        problems.is_empty(),
        "{:#?}",
        &problems[..problems.len().min(20)]
    );
    assert!(
        with * 2 > seeds,
        "most engaged careers see their work in the paper: {with}/{seeds}"
    );
    // Modest: never more stories than deeds × the outlets that reach town.
    let n: u32 = ["hostile", "straight", "sympathetic"]
        .iter()
        .map(|k| total.get(k).copied().unwrap_or(0))
        .sum();
    assert!(n <= deeds * 3, "{n} stories for {deeds} deeds");
    assert!(covered * 2 >= deeds, "{covered} of {deeds} deeds covered");
}

/// The same seed runs the same stories about the player's work.
#[test]
fn the_press_on_the_players_work_is_deterministic() {
    let c = base();
    let a = play(&c, 3, 30);
    let b = play(&c, 3, 30);
    assert_eq!(a.log, b.log);
    assert_eq!(a.stories, b.stories);
}

/// Every kind is a key the English pack heads a story with.
#[test]
fn every_kind_has_a_headline_and_a_line() {
    let c = base();
    let keys = mandate_content::validate::fluent_keys(&c.locale_text("en"));
    for k in [
        WorkKind::LawSponsored,
        WorkKind::LawVoted,
        WorkKind::AskKept,
        WorkKind::AskBroken,
        WorkKind::PromiseKept,
        WorkKind::PromiseBroken,
        WorkKind::Repair,
    ] {
        let k = k.key().replace('_', "-");
        for key in [format!("headline-work-{k}"), format!("story-work-{k}")] {
            assert!(keys.contains(&key), "no English line for {key}");
        }
    }
}
