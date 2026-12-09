//! Story sifting (W3.4): the two worked patterns of `tests.rs`, ported to
//! content (`content/base/sift.jsonc`), match the chains the Rust
//! predicates did; bindings require the same; a pattern's bad roles and
//! conditions are content errors; the content's tables agree with the
//! engine's kinds and acts. Logs are recorded by hand with the causes the
//! engine's sites give. The new patterns are tested on generated worlds
//! (`mandate-worldgen/tests/sift.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::graph::{self, Step};
use super::sift::{Bound, Lens, SiftMatch, Sifter};
use super::*;
use crate::events::{DomainEvent, EventLog};
use crate::politics::PoliticsState;
use crate::world::{Jurisdiction, MunicipalityId, World};
use mandate_content::ContentBundle;

fn content() -> ContentBundle {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let src = mandate_content::bundle::read_dir_sources(&dir).unwrap();
    mandate_content::load(&src).unwrap().0
}

fn day(n: u32) -> SimDate {
    SimDate(100_000 + n)
}

fn sift(log: &EventLog, c: &ContentBundle, id: &str) -> Vec<SiftMatch> {
    let pol = PoliticsState::default();
    let world = World::default();
    let lens = Lens {
        pol: &pol,
        world: &world,
        constitution: c.constitutions.values().next(),
        player: None,
    };
    let i = c.sift_patterns.iter().position(|p| p.id == id).unwrap();
    Sifter::new(log, c, lens).pattern(i, None, 10)
}

fn events(ms: &[SiftMatch]) -> Vec<Vec<EventId>> {
    ms.iter().map(|m| m.events.clone()).collect()
}

/// The favour of `tests.rs`, with its noise: an ask broken, one no
/// closure prompted.
fn favour() -> (EventLog, [EventId; 4]) {
    let mut log = EventLog::default();
    let recession = log.record(
        day(0),
        EventKind::GlobalRecessionBegan { depth_pct: 6 },
        Cause::Exogenous(Shock::WorldEconomy),
    );
    let closure = log.record(
        day(40),
        EventKind::PlantClosure {
            municipality: 3,
            sector: "sector.manufacturing".into(),
            jobs: 400,
            industry: None,
            plant: None,
            factor: None,
            upstream: None,
        },
        Causes::from(Cause::Pressure(Pressure::WorldDemand))
            .and_event(Some(recession), Link::Caused),
    );
    let offered = log.record(
        day(60),
        EventKind::AskOffered {
            ask: 1,
            template: "ask.vote".into(),
            big: true,
        },
        Causes::from(Cause::Process(Process::Asks))
            .and(Cause::Actor(CharacterId(7)))
            .and_event(Some(closure), Link::Prompted),
    );
    let accepted = log.record(
        day(61),
        EventKind::AskAccepted {
            ask: 1,
            template: "ask.vote".into(),
            big: true,
        },
        Cause::Player(PlayerAct::RespondAsk),
    );
    let voted = log.record(
        day(80),
        EventKind::PlayerDeed {
            deed: crate::asks::Deed::Vote {
                policy: 9,
                vote: crate::politics::Vote::Yes,
            },
        },
        Cause::Player(PlayerAct::Vote),
    );
    let kept = log.record(
        day(81),
        EventKind::AskResolved {
            ask: 1,
            template: "ask.vote".into(),
            outcome: "kept".into(),
            public: true,
        },
        Causes::from(Cause::Process(Process::Asks)).and_event(Some(voted), Link::Caused),
    );
    // Noise: an ask no closure prompted, promised and broken.
    log.record(
        day(90),
        EventKind::AskOffered {
            ask: 2,
            template: "ask.town_hall".into(),
            big: false,
        },
        [Cause::Process(Process::Asks), Cause::Actor(CharacterId(8))],
    );
    log.record(
        day(91),
        EventKind::AskAccepted {
            ask: 2,
            template: "ask.town_hall".into(),
            big: false,
        },
        Cause::Player(PlayerAct::RespondAsk),
    );
    log.record(
        day(120),
        EventKind::AskResolved {
            ask: 2,
            template: "ask.town_hall".into(),
            outcome: "broken".into(),
            public: false,
        },
        Cause::Process(Process::Asks),
    );
    (log, [closure, offered, accepted, kept])
}

/// Ported pattern 1: the content's `sift.favour_repaid` finds the chain
/// the Rust predicates of `tests.rs` found, and binds the asker and the
/// town as it goes.
#[test]
fn the_favour_repaid_is_found_as_the_rust_pattern_found_it() {
    let c = content();
    let (log, [closure, offered, accepted, kept]) = favour();
    // The Rust pattern, as `tests.rs` writes it.
    let is_closure = |e: &DomainEvent| matches!(e.kind, EventKind::PlantClosure { .. });
    let asked = |e: &DomainEvent| matches!(e.kind, EventKind::AskOffered { .. });
    let promised = |e: &DomainEvent| {
        matches!(e.kind, EventKind::AskAccepted { .. })
            && e.causes.iter().any(|c| c.player_act().is_some())
    };
    let kept_it = |e: &DomainEvent| matches!(&e.kind, EventKind::AskResolved { outcome, .. } if outcome == "kept");
    let rust = graph::matches(
        &log,
        &[
            Step::next(&is_closure),
            Step::next(&asked).via(Link::Prompted),
            Step::next(&promised),
            Step::next(&kept_it).via(Link::Ended),
        ],
        10,
    );
    let ms = sift(&log, &c, "sift.favour_repaid");
    assert_eq!(events(&ms), rust);
    assert_eq!(events(&ms), vec![vec![closure, offered, accepted, kept]]);
    let m = &ms[0];
    assert_eq!(m.chain, 4);
    assert_eq!(m.chain_end(), kept);
    assert_eq!(m.last(), kept);
    assert_eq!(m.get("asker"), Some(Bound::Person { id: CharacterId(7) }));
    assert_eq!(
        m.get("town"),
        Some(Bound::Town {
            at: Jurisdiction::town(MunicipalityId(3))
        })
    );
    assert_eq!(
        m.roles_of(CharacterId(7)).collect::<Vec<_>>(),
        vec!["asker"]
    );
    // The word kept finds both promises' starts, and keeps only the kept.
    let w = sift(&log, &c, "sift.word_kept");
    assert_eq!(events(&w), vec![vec![offered, accepted, kept]]);
}

/// Ported pattern 2: the bribe that ended a career, from the player's own
/// act to the end, as `tests.rs` found it; the other scandal is not it.
#[test]
fn the_bribe_that_ended_a_career_is_found_as_the_rust_pattern_found_it() {
    let c = content();
    let mut log = EventLog::default();
    log.record(
        day(0),
        EventKind::FactDiscoverable { hidden: 1 },
        [
            Cause::Actor(CharacterId(9)),
            Cause::Process(Process::Director),
        ],
    );
    log.record(
        day(5),
        EventKind::ScandalBroke {
            scandal: 1,
            politician: 9,
            municipality: 0,
            severity: "ethics".into(),
            kind: "back_room_deal".into(),
        },
        Causes::from(Cause::Process(Process::Press))
            .and_event(log.head(Thread::Hidden(1)), Link::Revealed),
    );
    let fact = log.record(
        day(10),
        EventKind::FactDiscoverable { hidden: 2 },
        [
            Cause::Player(PlayerAct::TakeBribe),
            Cause::Process(Process::Director),
        ],
    );
    let broke = log.record(
        day(20),
        EventKind::ScandalBroke {
            scandal: 2,
            politician: 0,
            municipality: 0,
            severity: "crime".into(),
            kind: "bribe".into(),
        },
        Causes::from(Cause::Process(Process::Press))
            .and_event(log.head(Thread::Hidden(2)), Link::Revealed),
    );
    let opened = log.record(
        day(30),
        EventKind::CaseOpened {
            case: 1,
            politician: 0,
        },
        Causes::from(Cause::Process(Process::Justice))
            .and_event(log.head(Thread::Scandal(2)), Link::Prompted),
    );
    log.record(
        day(90),
        EventKind::CaseDeveloped {
            case: 1,
            politician: 0,
            stage: "charged".into(),
        },
        Cause::Process(Process::Justice),
    );
    let convicted = log.record(
        day(200),
        EventKind::CaseDeveloped {
            case: 1,
            politician: 0,
            stage: "convicted".into(),
        },
        Cause::Process(Process::Justice),
    );
    let ended = log.record(
        day(200),
        EventKind::CareerEnded {
            reason: "prison".into(),
        },
        Cause::caused_by(convicted),
    );
    let own_act = |e: &DomainEvent| {
        matches!(e.kind, EventKind::FactDiscoverable { .. })
            && e.causes.iter().any(|c| c.player_act().is_some())
    };
    let story = |e: &DomainEvent| matches!(e.kind, EventKind::ScandalBroke { .. });
    let case = |e: &DomainEvent| matches!(e.kind, EventKind::CaseOpened { .. });
    let guilty = |e: &DomainEvent| matches!(&e.kind, EventKind::CaseDeveloped { stage, .. } if stage == "convicted");
    let over = |e: &DomainEvent| matches!(e.kind, EventKind::CareerEnded { .. });
    let rust = graph::matches(
        &log,
        &[
            Step::next(&own_act),
            Step::next(&story).via(Link::Revealed),
            Step::next(&case).via(Link::Prompted),
            Step::later(&guilty, 4),
            Step::next(&over).via(Link::Caused),
        ],
        10,
    );
    let ms = sift(&log, &c, "sift.bribe_ended_career");
    assert_eq!(events(&ms), rust);
    assert_eq!(
        events(&ms),
        vec![vec![fact, broke, opened, convicted, ended]]
    );
    // Since a cursor: only matches complete after it.
    let pol = PoliticsState::default();
    let world = World::default();
    let lens = Lens {
        pol: &pol,
        world: &world,
        constitution: None,
        player: None,
    };
    let s = Sifter::new(&log, &c, lens);
    let i = c
        .sift_patterns
        .iter()
        .position(|p| p.id == "sift.bribe_ended_career")
        .unwrap();
    assert_eq!(s.pattern(i, Some(convicted), 10).len(), 1);
    assert!(s.pattern(i, Some(ended), 10).is_empty());
    assert_eq!(
        s.verify(i, &[fact, broke, opened, convicted, ended])
            .map(|m| m.events),
        Some(vec![fact, broke, opened, convicted, ended])
    );
    assert!(s.verify(i, &[fact, broke, opened, ended]).is_none());
}

/// A role bound twice must bind the same: a closure in one town and a race
/// lost in another make no story; in the same town, within a term, they
/// do (beside the chain: no link between them).
#[test]
fn beside_the_chain_the_same_town_within_a_term() {
    let c = content();
    let race = |log: &mut EventLog, on: u32, town: u32, won: bool| {
        log.record(
            day(on),
            EventKind::RaceDecided {
                municipality: town,
                mayor: false,
                winner: 1,
                incumbent_defeated: false,
                player_won: won,
                player_ran: true,
                post: None,
            },
            Cause::Process(Process::Elections),
        )
    };
    let closure = |log: &mut EventLog, on: u32, town: u32| {
        log.record(
            day(on),
            EventKind::PlantClosure {
                municipality: town,
                sector: "sector.manufacturing".into(),
                jobs: 100,
                industry: None,
                plant: None,
                factor: None,
                upstream: None,
            },
            Cause::Pressure(Pressure::WorldDemand),
        )
    };
    let mut log = EventLog::default();
    let shut = closure(&mut log, 0, 2);
    race(&mut log, 300, 5, false);
    race(&mut log, 310, 2, true);
    let lost = race(&mut log, 400, 2, false);
    // Too late: past the longest term.
    let late = closure(&mut log, 500, 4);
    race(&mut log, 500 + 365 * 7, 4, false);
    let ms = sift(&log, &c, "sift.closure_cost_seat");
    assert_eq!(events(&ms), vec![vec![shut, lost]]);
    assert_eq!(ms[0].chain, 1);
    assert_eq!(ms[0].chain_end(), shut);
    assert!(ms.iter().all(|m| m.events[0] != late));
    // Nothing links them: the spine invented no link.
    assert!(log.get(lost).unwrap().links().next().is_none());
}

/// The content's tables agree with the engine: every event kind the engine
/// names is listed (with its detail rule), and every player act.
#[test]
fn the_contents_kinds_and_acts_are_the_engines() {
    use mandate_content::sift::{EVENT_KINDS, PLAYER_ACTS};
    // Every `kind_key` arm's name (read from the source: the enum has no
    // list of its variants).
    let src = include_str!("mod.rs");
    let body = src
        .split("pub fn kind_key")
        .nth(1)
        .and_then(|s| s.split("\n}\n").next())
        .unwrap();
    let mut keys: Vec<&str> = body
        .lines()
        .filter_map(|l| l.split("=> \"").nth(1))
        .filter_map(|l| l.split('"').next())
        .collect();
    keys.sort_unstable();
    let mut listed: Vec<&str> = EVENT_KINDS.iter().map(|(k, _)| *k).collect();
    listed.sort_unstable();
    assert!(keys.len() > 60, "read the kinds: {}", keys.len());
    assert_eq!(keys, listed);
    for a in PLAYER_ACTS {
        let act: PlayerAct = serde_json::from_value(serde_json::json!(a)).unwrap();
        assert_eq!(act.key(), *a);
    }
    // A detail the content lists is one the engine gives.
    let race = EventKind::RaceDecided {
        municipality: 0,
        mayor: false,
        winner: 0,
        incumbent_defeated: false,
        player_won: false,
        player_ran: true,
        post: None,
    };
    assert_eq!(super::sift::detail(&race).as_deref(), Some("lost"));
}

/// Bad patterns are content errors: an unknown role, a facet of the wrong
/// kind, a condition that reads the world now, an unknown kind or detail,
/// a beside with no window.
#[test]
fn bad_patterns_are_content_errors() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut src = mandate_content::bundle::read_dir_sources(&dir).unwrap();
    src.push(mandate_content::Source {
        path: "base/zz_bad_sift.jsonc".into(),
        text: r#"{ "kind": "sift_patterns", "items": [
          { "id": "sift.bad_role", "steps": [
              { "test": [ { "type": "event", "kinds": ["plant_closure"] } ], "bind": { "nobody": "town" } } ] },
          { "id": "sift.bad_kind", "roles": [ { "id": "who", "kind": "person" } ], "steps": [
              { "test": [ { "type": "event", "kinds": ["plant_closure"] } ], "bind": { "who": "town" } } ] },
          { "id": "sift.bad_world", "steps": [
              { "test": [ { "type": "track", "track": "standing", "min": 10 } ] } ] },
          { "id": "sift.bad_event", "steps": [
              { "test": [ { "type": "event", "kinds": ["no_such"] },
                          { "type": "event", "kinds": ["race_decided"], "detail": ["maybe"] } ] } ] },
          { "id": "sift.bad_beside", "roles": [ { "id": "town", "kind": "town" } ], "steps": [
              { "test": [ { "type": "event", "kinds": ["plant_closure"] } ], "bind": { "town": "town" } } ],
            "beside": [ { "test": [ { "type": "event", "kinds": ["race_decided"] } ], "bind": { "town": "town" } } ] },
          { "id": "sift.bad_by", "steps": [
              { "test": [ { "type": "event_by", "by": "someone", "role": "ghost" } ] } ] }
        ] }"#
            .into(),
    });
    let issues = match mandate_content::load(&src) {
        Ok((_, issues)) => issues,
        Err(issues) => issues,
    };
    let errs = |id: &str| -> Vec<String> {
        issues
            .iter()
            .filter(|i| i.severity == mandate_content::Severity::Error && i.file == id)
            .map(|i| i.message.clone())
            .collect()
    };
    assert!(
        errs("sift.bad_role")
            .iter()
            .any(|m| m.contains("unknown role `nobody`"))
    );
    assert!(
        errs("sift.bad_kind")
            .iter()
            .any(|m| m.contains("binds `who`"))
    );
    assert!(
        errs("sift.bad_world")
            .iter()
            .any(|m| m.contains("never the world as it is now"))
    );
    let e = errs("sift.bad_event");
    assert!(
        e.iter().any(|m| m.contains("unknown event kind `no_such`")),
        "{e:?}"
    );
    assert!(
        e.iter().any(|m| m.contains("`maybe` is no detail")),
        "{e:?}"
    );
    assert!(
        errs("sift.bad_beside")
            .iter()
            .any(|m| m.contains("needs one window"))
    );
    assert!(errs("sift.bad_by").iter().any(|m| m.contains("ghost")));
    // And an event condition outside a pattern.
    let refused = mandate_content::condition::ConditionUse::TalkLine.refuses(
        &mandate_content::Condition::Event {
            kinds: vec!["plant_closure".into()],
            detail: vec![],
        },
    );
    assert!(refused.is_some_and(|m| m.contains("only a sifting pattern")));
}
