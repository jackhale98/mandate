//! Story sifting (W3.4, CAUSAL_SPINE.md §8) in generated worlds: the new
//! patterns on chains built with the world's own people, towns and bills;
//! a sifted press story and a talk callback in real games; the same seed
//! twice gives the same matches; and (ignored, run by hand) the match count
//! of every pattern over many seeds.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mandate_content::{Condition, ContentBundle, ContentKey, bundle::read_dir_sources, load};
use mandate_core::SimDate;
use mandate_sim::actions::{Action, PlayerCommand};
use mandate_sim::characters::knows::{self, Openness};
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::events::{EventId, EventKind, EventLog};
use mandate_sim::media::{self, StorySource};
use mandate_sim::policy::works::WorksNews;
use mandate_sim::politics::PoliticianId;
use mandate_sim::spine::sift::{self, Bound, Lens, SiftMatch, Sifter};
use mandate_sim::spine::{Cause, Causes, Link, PlayerAct, Process};
use mandate_sim::standin::{self, Kind, Seat};
use mandate_sim::talk::context::{Args, Ctx};
use mandate_sim::talk::{self, TalkTarget};
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

fn base() -> Arc<ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    Arc::new(load(&src).unwrap().0)
}

fn engine(c: &Arc<ContentBundle>, seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap()
}

fn index(c: &ContentBundle, id: &str) -> usize {
    c.sift_patterns.iter().position(|p| p.id == id).unwrap()
}

fn sift_log(e: &Engine, log: &EventLog, id: &str) -> Vec<SiftMatch> {
    let (st, c) = (e.state(), e.content());
    Sifter::new(log, c, Lens::of_state(st, c)).pattern(index(c, id), None, 10)
}

fn day(n: u32) -> SimDate {
    SimDate(100_000 + n)
}

/// Two politicians who are not the player, with their characters.
fn two_others(e: &Engine) -> [(u32, CharacterId); 2] {
    let me = e.state().player.as_ref().unwrap().politician;
    let v: Vec<_> = e
        .state()
        .politics
        .politicians
        .iter()
        .filter(|p| p.id != me)
        .map(|p| (p.id.0, p.character))
        .take(2)
        .collect();
    [v[0], v[1]]
}

fn the_player(e: &Engine) -> (PoliticianId, CharacterId) {
    let p = e.state().player.as_ref().unwrap().politician;
    (p, characters::player_character(e.state()).unwrap())
}

fn town(m: u32) -> Bound {
    Bound::Town {
        at: Jurisdiction::town(MunicipalityId(m)),
    }
}

/// `sift.fall_from_grace`: a scandal, the case it prompted, a conviction,
/// all of one politician; a case against another, prompted by the same
/// scandal, is not theirs.
#[test]
fn a_fall_from_grace_on_a_built_chain() {
    let c = base();
    let e = engine(&c, 7);
    let [(p, pc), (q, _)] = two_others(&e);
    let mut log = EventLog::default();
    let broke = log.record(
        day(0),
        EventKind::ScandalBroke {
            scandal: 1,
            politician: p,
            municipality: 2,
            severity: "crime".into(),
            kind: "bribe".into(),
        },
        Cause::Process(Process::Press),
    );
    let case = |log: &mut EventLog, on: u32, case: u32, who: u32| {
        log.record(
            day(on),
            EventKind::CaseOpened {
                case,
                politician: who,
            },
            Causes::from(Cause::Process(Process::Justice)).and_event(Some(broke), Link::Prompted),
        )
    };
    let opened = case(&mut log, 10, 1, p);
    let other = case(&mut log, 11, 2, q);
    let developed = |log: &mut EventLog, on: u32, case: u32, who: u32, from: EventId| {
        log.record(
            day(on),
            EventKind::CaseDeveloped {
                case,
                politician: who,
                stage: "convicted".into(),
            },
            Causes::from(Cause::Process(Process::Justice)).and_event(Some(from), Link::Continues),
        )
    };
    let convicted = developed(&mut log, 200, 1, p, opened);
    developed(&mut log, 210, 2, q, other);
    let ms = sift_log(&e, &log, "sift.fall_from_grace");
    assert_eq!(ms.len(), 1, "{ms:?}");
    assert_eq!(ms[0].events, vec![broke, opened, convicted]);
    assert_eq!(ms[0].get("fallen"), Some(Bound::Person { id: pc }));
    assert_eq!(ms[0].get("town"), Some(town(2)));
}

/// `sift.promise_reelected`: a promise kept, then (nothing links them) the
/// player's win within a term; a win two terms on is not beside it.
#[test]
fn a_promise_then_a_win_on_a_built_chain() {
    let c = base();
    let e = engine(&c, 7);
    let [(_, asker), _] = two_others(&e);
    let (me, my) = the_player(&e);
    let mut log = EventLog::default();
    let offered = log.record(
        day(0),
        EventKind::AskOffered {
            ask: 1,
            template: "ask.vote".into(),
            big: true,
        },
        [Cause::Process(Process::Asks), Cause::Actor(asker)],
    );
    let accepted = log.record(
        day(1),
        EventKind::AskAccepted {
            ask: 1,
            template: "ask.vote".into(),
            big: true,
        },
        Causes::from(Cause::Player(PlayerAct::RespondAsk))
            .and_event(Some(offered), Link::Continues),
    );
    let kept = log.record(
        day(40),
        EventKind::AskResolved {
            ask: 1,
            template: "ask.vote".into(),
            outcome: "kept".into(),
            public: true,
        },
        Causes::from(Cause::Process(Process::Asks)).and_event(Some(accepted), Link::Ended),
    );
    let race = |log: &mut EventLog, on: u32, winner: u32, won: bool| {
        log.record(
            day(on),
            EventKind::RaceDecided {
                municipality: 1,
                mayor: false,
                winner,
                incumbent_defeated: false,
                player_won: won,
                player_ran: true,
                post: None,
            },
            Cause::Process(Process::Elections),
        )
    };
    // Lost first: not a win.
    race(&mut log, 100, asker_politician(&e, asker), false);
    let won = race(&mut log, 300, me.0, true);
    let ms = sift_log(&e, &log, "sift.promise_reelected");
    assert_eq!(ms.len(), 1, "{ms:?}");
    assert_eq!(ms[0].events, vec![offered, accepted, kept, won]);
    assert_eq!(ms[0].chain, 3);
    assert_eq!(ms[0].get("asker"), Some(Bound::Person { id: asker }));
    assert_eq!(ms[0].get("player"), Some(Bound::Person { id: my }));
    assert_eq!(ms[0].get("town"), Some(town(1)));
    // The spine invented no link to the race.
    assert!(log.get(won).unwrap().links().next().is_none());

    // Two terms on, the win is not beside the promise.
    let mut far = EventLog::default();
    let o = far.record(
        day(0),
        EventKind::AskOffered {
            ask: 1,
            template: "ask.vote".into(),
            big: true,
        },
        [Cause::Process(Process::Asks), Cause::Actor(asker)],
    );
    let a = far.record(
        day(1),
        EventKind::AskAccepted {
            ask: 1,
            template: "ask.vote".into(),
            big: true,
        },
        Causes::from(Cause::Player(PlayerAct::RespondAsk)).and_event(Some(o), Link::Continues),
    );
    far.record(
        day(40),
        EventKind::AskResolved {
            ask: 1,
            template: "ask.vote".into(),
            outcome: "kept".into(),
            public: true,
        },
        Causes::from(Cause::Process(Process::Asks)).and_event(Some(a), Link::Ended),
    );
    race(&mut far, 40 + 365 * 12, me.0, true);
    assert!(sift_log(&e, &far, "sift.promise_reelected").is_empty());
}

fn asker_politician(e: &Engine, c: CharacterId) -> u32 {
    e.state()
        .politics
        .politicians
        .iter()
        .find(|p| p.character == c)
        .map(|p| p.id.0)
        .unwrap()
}

/// `sift.law_works_opened`: the player's bill, enacted, its works approved
/// and opened; another member's bill with works is not the player's.
#[test]
fn a_law_whose_works_opened_on_a_built_chain() {
    let c = base();
    let e = engine(&c, 7);
    let (me, _) = the_player(&e);
    let [(p, pc), _] = two_others(&e);
    let mut log = EventLog::default();
    let bill = |log: &mut EventLog, policy: u32, sponsor: u32, by: Cause, at: u32| {
        let intro = log.record(
            day(at),
            EventKind::PolicyIntroduced {
                policy,
                municipality: 4,
                sponsor,
            },
            by,
        );
        let enacted = log.record(
            day(at + 30),
            EventKind::PolicyEnacted {
                policy,
                municipality: 4,
                yes: 5,
                no: 2,
                overrode_veto: false,
            },
            Causes::from(Cause::Process(Process::Lawmaking))
                .and_event(Some(intro), Link::Continues),
        );
        let works = |log: &mut EventLog, on: u32, stage: WorksNews, from: EventId, l: Link| {
            log.record(
                day(on),
                EventKind::Works {
                    works: policy,
                    kind: "park".into(),
                    hood: 0,
                    at: Jurisdiction::town(MunicipalityId(4)),
                    policy,
                    stage,
                    cause: None,
                },
                Causes::from(Cause::Process(Process::Lawmaking)).and_event(Some(from), l),
            )
        };
        let approved = works(log, at + 30, WorksNews::Approved, enacted, Link::Caused);
        let began = works(log, at + 60, WorksNews::Began, approved, Link::Continues);
        let opened = works(log, at + 400, WorksNews::Opened, began, Link::Continues);
        [intro, enacted, approved, opened]
    };
    let mine = bill(&mut log, 5, me.0, Cause::Player(PlayerAct::Introduce), 0);
    bill(&mut log, 6, p, Cause::Actor(pc), 10);
    let ms = sift_log(&e, &log, "sift.law_works_opened");
    assert_eq!(ms.len(), 1, "{ms:?}");
    assert_eq!(ms[0].events, mine.to_vec());
    assert_eq!(ms[0].get("bill"), Some(Bound::Bill { id: 5 }));
    assert_eq!(ms[0].get("town"), Some(town(4)));
}

/// How a game is played for the measurements.
#[derive(Clone, Copy, Debug)]
enum Style {
    /// The engaged stand-in.
    Engaged,
    /// The engaged stand-in, taking an envelope now and then.
    Shady,
}

#[derive(Default, Debug, PartialEq)]
struct Found {
    /// Matches by pattern, each once (pattern, events).
    matches: BTreeSet<(String, Vec<EventId>)>,
    /// Bindings, for the determinism check.
    bound: Vec<(String, Vec<(String, Bound)>)>,
    /// Sifted stories that ran, by pattern.
    stories: BTreeMap<String, u32>,
    /// Talk callbacks a teller could give, by pattern.
    callbacks: BTreeMap<String, u32>,
    /// Tellers with a callback when their match was found, and its pattern.
    tellers: Vec<(CharacterId, String)>,
    problems: Vec<String>,
}

fn ctx(e: &Engine, speaker: CharacterId) -> Ctx<'_> {
    let st = e.state();
    let pl = st.player.as_ref().unwrap();
    let me = characters::player_character(st).unwrap();
    Ctx {
        st,
        content: e.content(),
        town: pl.home(),
        me,
        speaker,
        about: None,
        here: pl.location,
        cap: knows::discretion_cap(st, e.content(), speaker, me, Openness::default()),
    }
}

fn sifted_holds(e: &Engine, speaker: CharacterId, pattern: &str) -> Option<Args> {
    let c = Condition::Sifted {
        slot: "speaker".into(),
        patterns: vec![ContentKey::from(pattern)],
        within_days: 365,
    };
    let mut a = Args::new();
    ctx(e, speaker).holds(&c, &mut a).then_some(a)
}

/// Play a game, sifting the live log each week from where the last sift
/// stopped (the log forgets as it would in a real game).
fn play(c: &Arc<ContentBundle>, seed: u64, style: Style, turns: u32) -> (Engine, Found) {
    play_until(c, seed, style, turns, false)
}

/// [`play`], stopping at the first teller with a callback when `teller`.
fn play_until(
    c: &Arc<ContentBundle>,
    seed: u64,
    style: Style,
    turns: u32,
    teller: bool,
) -> (Engine, Found) {
    let mut e = engine(c, seed);
    let mut f = Found::default();
    let mut cursor = EventId(0);
    let mut seen_story = 0u32;
    for t in 0..turns {
        if matches!(style, Style::Shady) && t % 9 == 3 {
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
        let st = e.state();
        let content = e.content();
        let new: Vec<SiftMatch> =
            Sifter::new(&st.events, content, Lens::of_state(st, content)).since(cursor);
        cursor = st.events.iter().last().map_or(cursor, |x| x.id);
        for m in new {
            let def = &content.sift_patterns[m.pattern];
            if !f.matches.insert((def.id.to_string(), m.events.clone())) {
                continue;
            }
            f.bound.push((def.id.to_string(), m.bound.clone()));
            let Some(talk) = &def.talk else { continue };
            for r in &talk.tellers {
                if let Some(Bound::Person { id }) = m.get(r)
                    && sifted_holds(&e, id, &def.id).is_some()
                {
                    *f.callbacks.entry(def.id.to_string()).or_default() += 1;
                    f.tellers.push((id, def.id.to_string()));
                }
            }
        }
        for s in st.media.stories.iter().filter(|s| s.id >= seen_story) {
            if let StorySource::Sifted {
                pattern, events, ..
            } = &s.source
            {
                *f.stories.entry(pattern.to_string()).or_default() += 1;
                for p in media::audit_story(st, s) {
                    f.problems.push(format!("seed {seed}: {p}"));
                }
                let i = index(content, pattern);
                let sifter = Sifter::new(&st.events, content, Lens::of_state(st, content));
                if sifter.verify(i, events).is_none() {
                    f.problems
                        .push(format!("seed {seed}: story {} does not verify", s.id));
                }
            }
        }
        seen_story = st.media.next_story;
        if teller && !f.tellers.is_empty() {
            break;
        }
    }
    (e, f)
}

/// Determinism (DEC-041): the same seed twice gives the same matches,
/// bindings and sifted stories.
#[test]
fn the_same_seed_sifts_the_same() {
    let c = base();
    let (_, a) = play(&c, 5, Style::Shady, 60);
    let (_, b) = play(&c, 5, Style::Shady, 60);
    assert!(!a.matches.is_empty(), "something matched");
    assert_eq!(a, b);
}

/// A sifted press story runs in a real game, traces to its chain and
/// verifies on the log; and a person bound in a match mentions it when the
/// player talks to them (the opener keyed by the pattern).
#[test]
fn a_sifted_story_and_a_talk_callback_in_real_games() {
    let c = base();
    let mut stories = 0;
    let mut problems = Vec::new();
    let mut said = None;
    for seed in [1u64, 2, 3] {
        let (_, f) = play(&c, seed, Style::Shady, 104);
        stories += f.stories.values().sum::<u32>();
        problems.extend(f.problems);
        if said.is_some() {
            continue;
        }
        // The same world played to the first match someone would tell.
        let (mut e, f) = play_until(&c, seed, Style::Engaged, 104, true);
        // Someone whose callback still holds.
        let Some((s, _)) = f
            .tellers
            .iter()
            .rev()
            .find(|(s, p)| sifted_holds(&e, *s, p).is_some())
            .cloned()
        else {
            continue;
        };
        // The first conversation of a day opens with their greeting (the
        // talk view's): the callback, keyed by the pattern, comes first. A
        // line of the same priority may win the draw: talk, and try again
        // on a later week.
        for _ in 0..6 {
            if !talk::can_talk(e.state(), e.content(), s)
                && let Some(l) = characters::routines::whereabouts(e.state(), e.content(), s)
            {
                let _ = e.apply(Command::Player(PlayerCommand::MoveTo { location: l }));
            }
            if let Some(g) = talk::greeting(e.state(), e.content(), s)
                && g.line.starts_with("line.open.sift.")
            {
                said = Some((seed, g.line.to_string(), g.key.clone(), g.args.clone()));
                break;
            }
            e.setup(|st| st.player.as_mut().unwrap().slots_used = 0);
            let _ = e.apply(Command::Player(PlayerCommand::Talk {
                to: TalkTarget::Person { person: s },
                topic: "topic.small_talk".into(),
                about: None,
                late_night: false,
            }));
            if e.apply(Command::EndTurn).is_err() {
                break;
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert!(stories > 0, "a sifted story ran");
    let (seed, line, key, args) = said.expect("a talk callback was said");
    println!("seed {seed}: {line} ({key}) {args:?}");
    assert!(key.starts_with("talk-sift-"));
    // Every variable the line uses has its argument (no raw `{$…}`).
    let ph = mandate_content::validate::fluent_placeholders(&c.locale_text("en"));
    let args: BTreeMap<String, String> = args.into_iter().collect();
    for v in &ph[&key] {
        assert!(
            args.contains_key(v) || args.contains_key(&format!("{v}_key")),
            "{key} has no ${v}"
        );
    }
}

/// The measurement (run by hand): match counts per pattern over many seeds,
/// for an engaged player and a shady one. `SIFT_SEEDS` (default 12) and
/// `SIFT_TURNS` (default 156, three years). A pattern that never fires is
/// reported, not tuned.
#[test]
#[ignore = "measurement; run by hand with --ignored --nocapture"]
fn measure_patterns() {
    let c = base();
    let seeds: u64 = std::env::var("SIFT_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(12);
    let turns: u32 = std::env::var("SIFT_TURNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(156);
    for style in [Style::Engaged, Style::Shady] {
        let mut matches: BTreeMap<String, (u32, u32)> = c
            .sift_patterns
            .iter()
            .map(|p| (p.id.to_string(), (0, 0)))
            .collect();
        let mut stories: BTreeMap<String, u32> = BTreeMap::new();
        let mut callbacks: BTreeMap<String, u32> = BTreeMap::new();
        let mut problems = Vec::new();
        for seed in 1..=seeds {
            let (_, f) = play(&c, seed, style, turns);
            let mut here: BTreeMap<&str, u32> = BTreeMap::new();
            for (p, _) in &f.matches {
                *here.entry(p.as_str()).or_default() += 1;
            }
            for (p, n) in here {
                let e = matches.get_mut(p).unwrap();
                e.0 += n;
                e.1 += 1;
            }
            for (p, n) in f.stories {
                *stories.entry(p).or_default() += n;
            }
            for (p, n) in f.callbacks {
                *callbacks.entry(p).or_default() += n;
            }
            problems.extend(f.problems);
        }
        println!("SIFT {style:?}: {seeds} seeds x {turns} turns");
        for (p, (n, s)) in &matches {
            println!(
                "SIFT {style:?} {p:28} matches {n:4} in {s:2} seeds; stories {:3}; callbacks {:3}",
                stories.get(p).copied().unwrap_or(0),
                callbacks.get(p).copied().unwrap_or(0),
            );
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }
}

/// The facts a match gives are names, towns and bills' keys, never prose;
/// a person the player has not heard of is not named.
#[test]
fn facts_name_only_the_heard_of() {
    let c = base();
    let e = engine(&c, 7);
    let [(_, pc), _] = two_others(&e);
    let bound = vec![
        ("fallen".to_string(), Bound::Person { id: pc }),
        ("town".to_string(), town(0)),
    ];
    let named = sift::facts(&bound, e.state(), &c, |_| true);
    assert!(named.contains_key("fallen"), "{named:?}");
    assert!(named.contains_key("town"), "{named:?}");
    let unnamed = sift::facts(&bound, e.state(), &c, |_| false);
    assert!(!unnamed.contains_key("fallen"), "{unnamed:?}");
    assert!(unnamed.contains_key("town"));
}

/// Small notes 8, item 3: the town paper runs one sifted story a week; a
/// second match there that week waits, and runs the next week (still within
/// its pattern's `press.within_days`), once. It was lost before: the
/// press's cursor moved past it. Two politicians fall from grace in the
/// player's town the same day (chains built in the live log).
#[test]
fn a_sifted_match_the_paper_had_no_room_for_runs_the_next_week() {
    let c = base();
    let mut e = engine(&c, 7);
    let home = e.state().player.as_ref().unwrap().home().0;
    let outlet = e.state().media.town_outlet(home).map(|o| o.id);
    assert!(outlet.is_some(), "the home town has its paper");
    let falls = two_others(&e);
    e.setup(|st| {
        let today = st.calendar.date;
        for (n, (who, _)) in falls.iter().enumerate() {
            let broke = st.events.record(
                today,
                EventKind::ScandalBroke {
                    scandal: 90_000 + n as u32,
                    politician: *who,
                    municipality: home,
                    severity: "crime".into(),
                    kind: "bribe".into(),
                },
                Cause::Process(Process::Press),
            );
            let opened = st.events.record(
                today,
                EventKind::CaseOpened {
                    case: 90_000 + n as u32,
                    politician: *who,
                },
                Causes::from(Cause::Process(Process::Justice))
                    .and_event(Some(broke), Link::Prompted),
            );
            st.events.record(
                today,
                EventKind::CaseDeveloped {
                    case: 90_000 + n as u32,
                    politician: *who,
                    stage: "convicted".into(),
                },
                Causes::from(Cause::Process(Process::Justice))
                    .and_event(Some(opened), Link::Continues),
            );
        }
    });
    let ran = |e: &Engine| -> Vec<(u32, u32, Vec<EventId>)> {
        e.state()
            .media
            .stories
            .iter()
            .filter_map(|s| match &s.source {
                StorySource::Sifted {
                    pattern, events, ..
                } if pattern == "sift.fall_from_grace" => {
                    Some((s.date.0, s.outlet, events.clone()))
                }
                _ => None,
            })
            .collect()
    };
    for _ in 0..6 {
        if ran(&e).len() >= 2 {
            break;
        }
        e.apply(Command::EndTurn).unwrap();
    }
    let stories = ran(&e);
    assert_eq!(
        stories.len(),
        2,
        "both falls run, a week apart: {stories:?}"
    );
    assert_eq!(stories[0].1, stories[1].1, "in the town's paper");
    assert!(stories[0].0 < stories[1].0, "one a week: {stories:?}");
    assert_ne!(stories[0].2, stories[1].2, "two matches, each once");
    // Never run again while it is still news.
    for _ in 0..3 {
        e.apply(Command::EndTurn).unwrap();
    }
    assert_eq!(ran(&e).len(), 2, "{:?}", ran(&e));
}
