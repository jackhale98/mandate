//! Conversations that remember (ENGAGEMENT §4.8, E13): line priorities,
//! once-only lines, lines that follow others, the repetition guard across
//! priorities, the `player_did` and `ask_outcome` conditions and `$count`,
//! in whole games.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::condition::{AskOutcomeKind, DeedKind, DeedScope};
use mandate_content::conversation::{TalkLineDef, TalkOnce, TalkPart};
use mandate_content::{Condition, ContentBundle, bundle::read_dir_sources, load};
use mandate_core::SimDate;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::asks::{Ask, AskId, AskStatus, Asker, Deed, DeedRecord, History};
use mandate_sim::characters::knows::{self, Openness};
use mandate_sim::characters::{self, CharacterId, MemoryKind, Relationship};
use mandate_sim::places::Location;
use mandate_sim::talk::context::{Args, Ctx};
use mandate_sim::talk::{self, TalkTarget, UsedLine, reply};
use mandate_sim::world::NeighborhoodId;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::Arc;

fn base() -> ContentBundle {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    load(&src).unwrap().0
}

fn game(seed: u64, c: &Arc<ContentBundle>) -> Engine {
    generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap()
}

fn me(e: &Engine) -> CharacterId {
    characters::player_character(e.state()).unwrap()
}

/// A small-talk line for the tests: no conditions but an always-true
/// opinion range (so it is not filler by accident), a priority and memory.
fn line(id: &str, priority: u8, once: TalkOnce, after: &[&str]) -> TalkLineDef {
    TalkLineDef {
        id: id.into(),
        part: TalkPart::Substance,
        topic: Some("topic.small_talk".into()),
        voice: None,
        key: "talk-small-weather".into(),
        when: vec![Condition::Opinion {
            slot: "speaker".into(),
            min: Some(-100.0),
            max: None,
        }],
        weight: 1.0,
        fallback: false,
        miss: false,
        claim: None,
        teaches: Vec::new(),
        lead: None,
        effects: Vec::new(),
        priority,
        once,
        after: after.iter().map(|a| a.to_string()).collect(),
    }
}

/// The base pack with small talk replaced by these lines (no openers,
/// quotes or closers either, so a reply is its substance).
fn with_small_talk(lines: Vec<TalkLineDef>) -> Arc<ContentBundle> {
    let mut c = base();
    c.talk_lines.retain(|l| {
        l.part == TalkPart::Substance && l.topic.as_deref() != Some("topic.small_talk")
    });
    c.talk_lines.extend(lines);
    Arc::new(c)
}

/// Someone in town to talk to (not the player), and the player beside them.
fn someone(e: &mut Engine, k: usize) -> CharacterId {
    let me = me(e);
    let town = e.state().player.as_ref().unwrap().home();
    let people: Vec<CharacterId> = e
        .state()
        .politics
        .characters
        .people
        .iter()
        .filter(|c| c.id != me && c.named.is_some())
        .filter(|c| {
            characters::profile(&e.state().politics, &e.state().world, c.id)
                .and_then(|p| e.state().world.neighborhoods.get(p.home as usize))
                .is_some_and(|h| h.municipality == town)
        })
        .map(|c| c.id)
        .collect();
    assert!(people.len() > k, "people in town");
    people[k]
}

fn ctx<'a>(e: &'a Engine, speaker: CharacterId) -> Ctx<'a> {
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

/// The substance line a reply to small talk would say.
fn small_talk(e: &Engine, speaker: CharacterId, used: &[UsedLine], n: u32) -> String {
    let c = ctx(e, speaker);
    let topic = e.content().talk_topic("topic.small_talk").unwrap();
    let x = reply::compose(&c, topic, used, 3, n);
    x.parts
        .iter()
        .find(|p| p.part == TalkPart::Substance)
        .map(|p| p.line.id.clone())
        .unwrap_or_default()
}

fn used(lines: &[&str]) -> Vec<UsedLine> {
    lines
        .iter()
        .map(|l| UsedLine {
            line: l.to_string(),
            on: SimDate(0),
        })
        .collect()
}

#[test]
fn the_highest_priority_with_a_candidate_wins_after_the_guard() {
    let c = with_small_talk(vec![
        line("line.t.filler", 0, TalkOnce::None, &[]),
        line("line.t.situ", 1, TalkOnce::None, &[]),
        line("line.t.situ.2", 1, TalkOnce::None, &[]),
        line("line.t.react", 2, TalkOnce::None, &[]),
    ]);
    let mut e = game(42, &c);
    let s = someone(&mut e, 0);
    for n in 0..6 {
        assert_eq!(
            small_talk(&e, s, &[], n),
            "line.t.react",
            "the top priority"
        );
    }
    // The guard works across every priority: the reactive line said, the
    // situational ones come next (never the filler while they remain).
    for n in 0..6 {
        let x = small_talk(&e, s, &used(&["line.t.react"]), n);
        assert!(x.starts_with("line.t.situ"), "{x}");
    }
    assert_eq!(
        small_talk(
            &e,
            s,
            &used(&["line.t.react", "line.t.situ", "line.t.situ.2"]),
            0
        ),
        "line.t.filler"
    );
    // Every line said: the one said longest ago, whatever its priority.
    assert_eq!(
        small_talk(
            &e,
            s,
            &used(&[
                "line.t.situ",
                "line.t.filler",
                "line.t.react",
                "line.t.situ.2"
            ]),
            0
        ),
        "line.t.situ"
    );
}

#[test]
fn once_lines_are_said_once_in_their_scope_and_after_lines_wait() {
    let c = with_small_talk(vec![
        line("line.t.filler", 0, TalkOnce::None, &[]),
        line("line.t.mine", 3, TalkOnce::Speaker, &[]),
        line("line.t.first", 2, TalkOnce::Run, &[]),
        line("line.t.then", 1, TalkOnce::None, &["line.t.first"]),
    ]);
    let mut e = game(42, &c);
    let (a, b) = (someone(&mut e, 0), someone(&mut e, 1));
    assert_eq!(small_talk(&e, a, &[], 0), "line.t.mine");
    // `a` said their once-only line: for `a` it is spent, for `b` it is not.
    e.setup(|st| {
        let pl = st.player.as_mut().unwrap();
        pl.talk
            .record_said(&c, a, &["line.t.mine".to_string()], SimDate(1));
    });
    assert_eq!(small_talk(&e, a, &[], 0), "line.t.first");
    assert_eq!(small_talk(&e, b, &[], 0), "line.t.mine");
    // Not yet heard `line.t.first`: `line.t.then` waits (the filler is next).
    e.setup(|st| {
        st.player.as_mut().unwrap().talk.record_said(
            &c,
            b,
            &["line.t.mine".to_string()],
            SimDate(1),
        );
    });
    let both = used(&["line.t.first"]);
    assert_eq!(small_talk(&e, b, &both, 0), "line.t.filler");
    // `a` says the once-in-the-run line: spent for everyone, and the line
    // that follows it may be said by anyone.
    e.setup(|st| {
        st.player.as_mut().unwrap().talk.record_said(
            &c,
            a,
            &["line.t.first".to_string()],
            SimDate(2),
        );
    });
    assert_eq!(small_talk(&e, b, &[], 0), "line.t.then");
    assert_eq!(small_talk(&e, a, &[], 0), "line.t.then");
    let h = &e.state().player.as_ref().unwrap().talk.heard_once;
    let keys: Vec<(&str, Option<CharacterId>)> =
        h.iter().map(|x| (x.line.as_str(), x.speaker)).collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted, "sorted by (line, speaker)");
    assert_eq!(h.len(), 3, "line.t.first for anyone, line.t.mine for each");
}

#[test]
fn a_once_line_is_never_said_twice_in_real_talks() {
    let c = with_small_talk(vec![
        line("line.t.filler", 0, TalkOnce::None, &[]),
        line("line.t.filler.2", 0, TalkOnce::None, &[]),
        line("line.t.mine", 3, TalkOnce::Speaker, &[]),
    ]);
    let mut c2 = (*c).clone();
    // A guard that remembers one line: only `once` keeps it from returning.
    c2.talk.memory_lines = 1;
    let c = Arc::new(c2);
    let mut e = game(42, &c);
    let s = someone(&mut e, 0);
    let mut said = 0;
    let mut talks = 0;
    for _ in 0..8 {
        if !talk::can_talk(e.state(), e.content(), s)
            && let Some(l) = characters::routines::whereabouts(e.state(), e.content(), s)
        {
            e.apply(Command::Player(PlayerCommand::MoveTo { location: l }))
                .unwrap();
        }
        e.setup(|st| st.player.as_mut().unwrap().slots_used = 0);
        let Ok(r) = e.apply(Command::Player(PlayerCommand::Talk {
            to: TalkTarget::Person { person: s },
            topic: "topic.small_talk".into(),
            about: None,
            late_night: false,
        })) else {
            e.apply(Command::EndTurn).unwrap();
            continue;
        };
        talks += 1;
        let r = r.result.unwrap();
        let x = e
            .state()
            .player
            .as_ref()
            .unwrap()
            .talk
            .exchange(talk::ExchangeId(r.created.unwrap()))
            .unwrap()
            .clone();
        said += x.parts.iter().filter(|p| p.line == "line.t.mine").count();
        e.apply(Command::EndTurn).unwrap();
    }
    assert!(talks >= 3, "{talks} talks");
    assert_eq!(said, 1, "said once, then never again");
    let h = &e.state().player.as_ref().unwrap().talk.heard_once;
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].speaker, Some(s));
}

fn holds(e: &Engine, speaker: CharacterId, c: &Condition) -> Option<Args> {
    let x = ctx(e, speaker);
    let mut a = Args::new();
    x.holds(c, &mut a).then_some(a)
}

fn did(deed: DeedKind, scope: DeedScope, within_days: u32) -> Condition {
    Condition::PlayerDid {
        deed,
        within_days,
        scope,
    }
}

fn home(e: &Engine, c: CharacterId) -> NeighborhoodId {
    NeighborhoodId(
        characters::profile(&e.state().politics, &e.state().world, c)
            .unwrap()
            .home,
    )
}

fn push_deed(e: &mut Engine, deed: Deed, days_ago: u32) {
    e.setup(|st| {
        let on = SimDate(st.calendar.date.0 - days_ago);
        st.asks.deeds.push(DeedRecord { on, deed });
    });
}

#[test]
fn player_did_reads_each_scope() {
    let c = Arc::new(base());
    let mut e = game(42, &c);
    // A politician to talk to, sponsoring the player's drafted bill.
    let template = c
        .policies
        .values()
        .find(|t| t.tier == mandate_content::TierKey::Local && t.unlock.is_none())
        .unwrap()
        .id
        .clone();
    e.apply(e.route(PlayerCommand::DraftPolicy {
        template,
        params: Default::default(),
    }))
    .unwrap();
    let bill = e.state().policy.instances.last().unwrap().id.0;
    let me = me(&e);
    let sponsor = e
        .state()
        .politics
        .politicians
        .iter()
        .find(|p| !p.is_player && p.character != me)
        .map(|p| (p.id, p.character))
        .unwrap();
    let speaker = sponsor.1;
    e.setup(|st| st.policy.instances[bill as usize].sponsor = Some(sponsor.0));
    let vote = did(DeedKind::Vote, DeedScope::Speaker, 30);
    assert!(holds(&e, speaker, &vote).is_none(), "no vote yet");
    push_deed(
        &mut e,
        Deed::Vote {
            policy: bill,
            vote: mandate_sim::politics::Vote::Yes,
        },
        5,
    );
    let a = holds(&e, speaker, &vote).expect("a vote on the speaker's bill");
    assert_eq!(a["days"], "5");
    assert_eq!(a["count"], "1");
    assert_eq!(a["vote"], "yes");
    assert_eq!(a["deed_key"], "talk-deed-vote");
    assert!(a.contains_key("law_key"));
    // Outside the window it does not hold.
    assert!(holds(&e, speaker, &did(DeedKind::Vote, DeedScope::Speaker, 4)).is_none());
    // Someone else's bill is not the speaker's.
    let other = someone(&mut e, 3);
    let theirs = e
        .state()
        .politics
        .characters
        .get(other)
        .and_then(|x| x.politician);
    if theirs != Some(sponsor.0) {
        assert!(holds(&e, other, &vote).is_none(), "not their bill");
    }
    // A canvass in the speaker's home neighbourhood, twice; one elsewhere.
    let h = home(&e, speaker);
    let elsewhere = e
        .state()
        .world
        .neighborhoods
        .iter()
        .find(|n| n.id != h && n.municipality == e.state().player.as_ref().unwrap().home())
        .unwrap()
        .id;
    let canvass = did(DeedKind::Canvass, DeedScope::SpeakerHome, 30);
    push_deed(&mut e, Deed::Canvass { hood: elsewhere }, 3);
    assert!(holds(&e, speaker, &canvass).is_none(), "not their streets");
    push_deed(&mut e, Deed::Canvass { hood: h }, 9);
    push_deed(&mut e, Deed::Canvass { hood: h }, 2);
    let a = holds(&e, speaker, &canvass).expect("a canvass on their streets");
    assert_eq!(a["count"], "2");
    assert_eq!(a["days"], "2", "the latest");
    // A town hall here: the player stands on those streets.
    e.apply(Command::Player(PlayerCommand::MoveTo {
        location: Location::Street {
            neighborhood: elsewhere,
        },
    }))
    .unwrap();
    let here = did(DeedKind::TownHall, DeedScope::Here, 30);
    assert!(holds(&e, speaker, &here).is_none());
    push_deed(&mut e, Deed::TownHall { hood: elsewhere }, 1);
    assert!(holds(&e, speaker, &here).is_some(), "a meeting here");
    // Today's deed, still only in the event log, counts too.
    let talked = did(DeedKind::Talk, DeedScope::Speaker, 7);
    assert!(holds(&e, speaker, &talked).is_none());
    e.setup(|st| {
        mandate_sim::asks::record_deed(
            st,
            Deed::Talk {
                person: speaker,
                topic: "topic.small_talk".into(),
                about: None,
            },
        )
    });
    assert_eq!(holds(&e, speaker, &talked).unwrap()["days"], "0");
}

fn ask(id: u32, asker: CharacterId, status: AskStatus) -> Ask {
    Ask {
        id: AskId(id),
        template: "ask.fault".into(),
        promise: false,
        asker: Asker::Person { id: asker },
        cast: Vec::new(),
        needs: Vec::new(),
        step: 0,
        done: Vec::new(),
        public: false,
        big: false,
        opened: SimDate(0),
        respond_by: SimDate(0),
        due: SimDate(0),
        status,
        history: History::None,
        race: None,
        answer: None,
        tries: 0,
        arc: None,
    }
}

#[test]
fn ask_outcome_reads_accepted_kept_and_broken() {
    let c = Arc::new(base());
    let mut e = game(42, &c);
    let s = someone(&mut e, 0);
    let today = e.state().calendar.date.0;
    let cond = |status| Condition::AskOutcome {
        slot: "speaker".into(),
        status,
        within_days: 30,
    };
    for k in [
        AskOutcomeKind::Accepted,
        AskOutcomeKind::Kept,
        AskOutcomeKind::Broken,
    ] {
        assert!(holds(&e, s, &cond(k)).is_none());
    }
    e.setup(|st| {
        st.asks.asks.push(ask(
            900,
            s,
            AskStatus::Accepted {
                on: SimDate(today - 3),
            },
        ));
        st.asks.asks.push(ask(
            901,
            s,
            AskStatus::Kept {
                on: SimDate(today - 40),
            },
        ));
        st.asks.asks.push(ask(
            902,
            s,
            AskStatus::Broken {
                on: SimDate(today - 10),
            },
        ));
    });
    let a = holds(&e, s, &cond(AskOutcomeKind::Accepted)).expect("accepted");
    assert_eq!(a["ask_key"], "talk-ask");
    assert_eq!(a["ask_template"], "fault");
    assert_eq!(a["days"], "3");
    assert!(
        holds(&e, s, &cond(AskOutcomeKind::Kept)).is_none(),
        "kept too long ago"
    );
    assert!(holds(&e, s, &cond(AskOutcomeKind::Broken)).is_some());
    // Another person's asks are not theirs.
    let other = someone(&mut e, 1);
    assert!(holds(&e, other, &cond(AskOutcomeKind::Broken)).is_none());
}

#[test]
fn remembers_counts_the_memories() {
    let c = Arc::new(base());
    let mut e = game(42, &c);
    let s = someone(&mut e, 0);
    let me = me(&e);
    let cond = Condition::Remembers {
        slot: "speaker".into(),
        kinds: vec!["backed_my_bill".into(), "stood_with_me".into()],
    };
    e.setup(|st| {
        st.politics.characters.edges.insert(
            (s.0, me.0),
            Relationship {
                opinion: 10.0,
                trust: 0.5,
                bonds: Vec::new(),
                familiar: 0,
            },
        );
        let date = st.calendar.date;
        for k in [
            MemoryKind::BackedMyBill,
            MemoryKind::StoodWithMe,
            MemoryKind::BackedMyBill,
            MemoryKind::Met,
        ] {
            characters::remember(&mut st.politics, &c, date, s, me, k, None, None);
        }
    });
    let a = holds(&e, s, &cond).expect("they remember");
    let n: usize = a["count"].parse().unwrap();
    let held = e
        .state()
        .politics
        .characters
        .get(s)
        .unwrap()
        .memories
        .iter()
        .filter(|m| {
            m.actor == me && matches!(m.kind, MemoryKind::BackedMyBill | MemoryKind::StoodWithMe)
        })
        .count();
    assert_eq!(n, held);
    assert!(n >= 2, "{n}");
}

#[test]
fn heard_once_is_bounded_by_the_cap() {
    let mut c = base();
    c.talk.heard_once_cap = 3;
    c.talk_lines
        .extend((0..8).map(|i| line(&format!("line.t.once.{i}"), 2, TalkOnce::Run, &[])));
    let c = Arc::new(c);
    let mut e = game(42, &c);
    let s = someone(&mut e, 0);
    for i in 0..8u32 {
        e.setup(|st| {
            st.player.as_mut().unwrap().talk.record_said(
                &c,
                s,
                &[format!("line.t.once.{i}")],
                SimDate(10 + i),
            )
        });
    }
    let h = &e.state().player.as_ref().unwrap().talk.heard_once;
    let lines: Vec<&str> = h.iter().map(|x| x.line.as_str()).collect();
    assert_eq!(lines, ["line.t.once.5", "line.t.once.6", "line.t.once.7"]);
}
