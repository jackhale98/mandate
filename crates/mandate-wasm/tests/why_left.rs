//! "Why?" left (M6 note 24): every outcome the player reads can be asked
//! about. The chamber lists the laws decided lately with the vote's event;
//! a skip summary keeps the event of each election, disaster and closure
//! it reports; the story sheet's lines and storyline stages name the event
//! they were recorded with; and an ask dropped from the sixty kept still
//! reads in full in a chain.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_content::ContentBundle;
use mandate_content::act::SkipTargetKind;
use mandate_protocol::*;
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::spine::{Cause, Shock};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        Arc::new(
            mandate_content::load(&mandate_content::embedded::sources())
                .unwrap()
                .0,
        )
    })
    .clone()
}

fn world(seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), content()).unwrap()
}

/// The chamber's "Decided lately": the home body's votes of the past year,
/// newest first, each a bill the view lists with the event of its vote; a
/// law already in force shows its "Why?" there.
#[test]
fn the_chamber_lists_laws_decided_lately() {
    let mut e = world(2026);
    // Nothing decided yet in the year before play began is listed as more
    // than the view keeps.
    let mut law = None;
    for _ in 0..60 {
        e.apply(Command::EndTurn).unwrap();
        let o = office_view(&e).unwrap();
        law = o
            .decided
            .iter()
            .find(|d| d.outcome == "enacted")
            .map(|d| d.bill);
        if law.is_some() {
            break;
        }
    }
    let law = law.expect("a law was passed at home");
    let o = office_view(&e).unwrap();
    assert!(!o.decided.is_empty() && o.decided.len() <= DECIDED_KEPT);
    let today = e.state().calendar.date;
    let mut last = None;
    for d in &o.decided {
        let ev = e.state().events.get(EventId(d.event)).unwrap();
        // The vote that decided this bill, at home, within the year.
        let (bill, yes, no, outcome) = match ev.kind {
            EventKind::PolicyEnacted {
                policy, yes, no, ..
            } => (policy, yes, no, "enacted"),
            EventKind::PolicyFailed {
                policy,
                yes,
                no,
                vetoed,
                ..
            } => (policy, yes, no, if vetoed { "vetoed" } else { "defeated" }),
            ref k => panic!("{k:?}"),
        };
        assert_eq!(
            (bill, yes, no, outcome),
            (d.bill, d.yes, d.no, d.outcome.as_str())
        );
        assert!(ev.date.days_until(today) <= DECIDED_DAYS);
        assert_eq!(d.date, DateView::of(ev.date));
        // Newest first.
        if let Some(prev) = last {
            assert!(d.event < prev);
        }
        last = Some(d.event);
        // A bill the view lists, and a decided one.
        let b = o.bills.iter().find(|b| b.id == d.bill).expect("listed");
        assert!(!matches!(
            b.status.as_str(),
            "draft" | "under_consideration"
        ));
        // Its "Why?" reads back to the bill's introduction.
        let v = why_view(&e, d.event, None).unwrap();
        assert!(matches!(
            v.chain[0].kind.as_str(),
            "policy_enacted" | "policy_failed"
        ));
        assert!(v.chain.iter().any(|s| s.kind == "policy_introduced"));
    }
    let b = o.bills.iter().find(|b| b.id == law).unwrap();
    assert!(matches!(
        b.status.as_str(),
        "enacted" | "in_effect" | "ended"
    ));
    // Every outcome named has a line.
    let ftl = mandate_content::embedded::sources()
        .into_iter()
        .filter(|s| s.path.ends_with("why.ftl"))
        .map(|s| s.text)
        .collect::<String>();
    for o in ["enacted", "defeated", "vetoed"] {
        assert!(ftl.contains(&format!("\ndecided-{o} =")), "decided-{o}");
    }
}

/// A skip summary keeps the event of the elections, disasters and closures
/// it reports: the line offers "Why?" on it, and it reads as that event.
#[test]
fn a_summary_keeps_its_disasters_and_closures() {
    let mut e = world(2026);
    e.apply(Command::EndTurn).unwrap();
    let home = e.state().player.as_ref().unwrap().home();
    let mut st = e.state().clone();
    let content = e.content_arc();
    let target = mandate_sim::skip::targets(&st, &content)
        .first()
        .map(|t| t.target)
        .expect("a point to skip to");
    let mut run = mandate_sim::skip::start(&st, &content, target).unwrap();
    // An item from before the events were kept (a skip saved at v45): it
    // has none, and those after line up all the same.
    let old = mandate_sim::skip::SummaryItem::Disaster {
        hazard: "storm".into(),
    };
    mandate_sim::skip::push(&mut run, old);
    assert!(run.events.is_empty());
    // A flood and a closure at home, recorded as the systems record them.
    let date = st.calendar.date;
    let flood = st.events.record(
        date,
        EventKind::Disaster {
            municipality: home.0,
            hazard: mandate_sim::environment::HazardKind::Flood,
            severity_pct: 40,
        },
        Cause::Exogenous(Shock::Hazard),
    );
    let sector = content.sectors.first().unwrap().id.clone();
    let closure = st.events.record(
        date,
        EventKind::PlantClosure {
            municipality: home.0,
            sector,
            jobs: 120,
            industry: None,
            plant: None,
            factor: None,
            upstream: None,
        },
        Cause::Exogenous(Shock::WorldEconomy),
    );
    mandate_sim::skip::observe(&mut run, &st, &content);
    assert_eq!(run.events, vec![flood.0, closure.0]);
    // Saved with the summary, and named by its line.
    let summary =
        mandate_sim::skip::finish(run, &st, &content, mandate_sim::skip::SkipStop::Reached);
    let json = serde_json::to_string(&summary).unwrap();
    assert_eq!(
        serde_json::from_str::<mandate_sim::skip::SkipSummary>(&json).unwrap(),
        summary
    );
    st.act.last_skip = Some(summary);
    let e = Engine::from_state(st, content).unwrap();
    let s = skip_summary_view(&e).unwrap();
    let line = |key: &str| s.items.iter().rfind(|l| l.text_key == key).unwrap();
    assert_eq!(line("skip-item-disaster").event, Some(flood.0));
    let first = s.items.iter().find(|l| l.text_key == "skip-item-disaster");
    assert_eq!(first.unwrap().args.get("hazard").unwrap(), "storm");
    assert_eq!(first.unwrap().event, None);
    assert_eq!(line("skip-item-plant-closure").event, Some(closure.0));
    assert_eq!(
        why_view(&e, flood.0, None).unwrap().chain[0].kind,
        "disaster"
    );
    assert_eq!(
        why_view(&e, closure.0, None).unwrap().chain[0].kind,
        "plant_closure"
    );
    // A summary saved before the field was kept still loads; its lines
    // name no event.
    let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
    old.as_object_mut().unwrap().remove("events").unwrap();
    let old: mandate_sim::skip::SkipSummary = serde_json::from_value(old).unwrap();
    assert!(old.events.is_empty());
    let mut st = e.state().clone();
    st.act.last_skip = Some(old);
    let e = Engine::from_state(st, e.content_arc()).unwrap();
    let s = skip_summary_view(&e).unwrap();
    assert!(
        s.items
            .iter()
            .all(|l| !l.text_key.starts_with("skip-item-disaster")
                && !l.text_key.starts_with("skip-item-plant-closure")
                || l.event.is_none())
    );
}

/// A real skip through an election: the line of the player's race names
/// the result's event. A skip hands election night back by default (the
/// playtest of 2026-12-15); the pack's switch lets this one run through it.
#[test]
fn a_summary_keeps_its_election() {
    let mut c = (*content()).clone();
    c.act_flow.hand_back.election_night = false;
    let mut e = generate(&WorldConfig::new(2, WorldSize::Small), Arc::new(c)).unwrap();
    e.apply(Command::EndTurn).unwrap();
    let mut found = None;
    // A skip stops at each interrupt (a vote, a stage, a scene): skip again.
    for _ in 0..40 {
        if e.apply(Command::Skip {
            target: SkipTargetKind::EndOfTerm,
            limit: None,
        })
        .is_err()
        {
            e.apply(Command::EndTurn).unwrap();
            continue;
        }
        let s = skip_summary_view(&e).unwrap();
        found = s
            .items
            .iter()
            .find(|l| l.text_key.starts_with("skip-item-election-"))
            .cloned();
        if found.is_some() {
            break;
        }
    }
    let line = found.expect("a skip ran through the player's election");
    let ev = line.event.expect("the election's line names its event");
    let v = why_view(&e, ev, None).unwrap();
    assert_eq!(v.chain[0].kind, "race_decided");
    assert!(v.chain.iter().any(|s| s.kind == "campaign_opened"));
}

/// The story sheet's lines and storyline stages name the event they were
/// recorded with (the fact-to-event lookup), and each can be asked about.
#[test]
fn story_lines_name_their_events() {
    let mut e = world(2026);
    let mut entries = 0;
    let mut stages = 0;
    for _ in 0..40 {
        e.apply(Command::EndTurn).unwrap();
        let s = story_view(&e);
        entries = s.entries.iter().filter(|x| x.event.is_some()).count();
        stages = s
            .storylines
            .iter()
            .flat_map(|l| &l.stages)
            .filter(|x| x.event.is_some())
            .count();
        if entries >= 3 && stages >= 1 {
            break;
        }
    }
    assert!(entries >= 3, "{entries} story lines named an event");
    assert!(stages >= 1, "{stages} stages named an event");
    let s = story_view(&e);
    let facts = &e.state().narrative.facts;
    let mut kinds = std::collections::BTreeSet::new();
    for line in &s.entries {
        let Some(ev) = line.event else { continue };
        let v = why_view(&e, ev, None).expect("the line's event can be asked about");
        let f = facts.iter().find(|f| f.id == line.id).unwrap();
        // The event it reads as is the fact's own.
        let want = match &f.kind {
            mandate_sim::narrative::FactKind::TownEvent { event } => Some(
                mandate_sim::spine::kind_key(&e.state().events.get(*event).unwrap().kind),
            ),
            mandate_sim::narrative::FactKind::DecisionOpened { .. } => Some("decision_opened"),
            mandate_sim::narrative::FactKind::DecisionResolved { .. } => Some("decision_resolved"),
            mandate_sim::narrative::FactKind::ChapterBegan { .. } => Some("chapter_began"),
            mandate_sim::narrative::FactKind::TrackWarning { .. } => Some("track_warning"),
            _ => None,
        };
        if let Some(want) = want {
            assert_eq!(v.chain[0].kind, want, "{}", line.text_key);
        } else {
            // A development: the storyteller's news of it.
            assert_eq!(v.chain[0].kind, "story_development", "{}", line.text_key);
        }
        // The chain's sentence is the line's.
        assert_eq!(v.chain[0].text_key, line.text_key);
        kinds.insert(v.chain[0].kind.clone());
    }
    assert!(!kinds.is_empty());
    for l in &s.storylines {
        for st in &l.stages {
            let Some(ev) = st.event else { continue };
            assert_eq!(ev, st.id);
            let v = why_view(&e, ev, None).unwrap();
            assert!(v.chain[0].kind.starts_with("arc_"), "{}", v.chain[0].kind);
        }
    }
}

/// The full names of everyone the player has not heard of.
fn strangers(e: &Engine) -> std::collections::BTreeSet<String> {
    use mandate_sim::player::knowledge::{Level, Subject, knows};
    let st = e.state();
    let me = mandate_sim::characters::player_character(st);
    st.politics
        .characters
        .people
        .iter()
        .filter(|c| Some(c.id) != me)
        .filter(|c| knows(st, &Subject::Person { person: c.id }) < Level::Heard)
        .filter_map(|c| mandate_sim::characters::profile(&st.politics, &st.world, c.id))
        .map(|p| p.full_name())
        .collect()
}

/// An ask dropped from those kept still reads in full in a chain: the
/// asks domain keeps its text while the log keeps its events, and prunes
/// it with them.
#[test]
fn an_old_ask_still_explains_itself() {
    // Keep two ended asks rather than sixty, so a short game drops some.
    let mut c = (*content()).clone();
    c.ask_params.history = 2;
    let mut e = generate(&WorldConfig::new(59, WorldSize::Small), Arc::new(c)).unwrap();
    // Each ask event's arguments while its ask is still kept.
    let mut seen: BTreeMap<u32, BTreeMap<String, String>> = BTreeMap::new();
    let ask_of = |k: &EventKind| match k {
        EventKind::AskOffered { ask, .. }
        | EventKind::AskAccepted { ask, .. }
        | EventKind::AskResolved { ask, .. } => Some(*ask),
        _ => None,
    };
    let mut checked = 0;
    for _ in 0..80 {
        e.apply(Command::EndTurn).unwrap();
        let st = e.state();
        for ev in st.events.iter() {
            let Some(ask) = ask_of(&ev.kind) else {
                continue;
            };
            let mut args = event_view(ev, &e).args;
            // The days left mean nothing once it is over.
            args.remove("days");
            if st.asks.get(mandate_sim::asks::AskId(ask)).is_some() {
                seen.insert(ev.id.0, args);
            } else if let Some(before) = seen.get(&ev.id.0) {
                assert!(st.asks.past(mandate_sim::asks::AskId(ask)).is_some());
                assert_eq!(&args, before, "ask {ask}'s event {}", ev.id.0);
                // In a chain too, where the name of someone the player has
                // not heard of is left empty (DEC-091) and nothing else is.
                let v = why_view(&e, ev.id.0, None).unwrap();
                let mut chain_args = v.chain[0].args.clone();
                chain_args.remove("days");
                let unheard = strangers(&e);
                let gated: BTreeMap<String, String> = before
                    .iter()
                    .map(|(k, value)| {
                        let shown = if unheard.contains(value) {
                            String::new()
                        } else {
                            value.clone()
                        };
                        (k.clone(), shown)
                    })
                    .collect();
                assert_eq!(chain_args, gated);
                checked += 1;
            }
        }
        if checked >= 10 && before_has_names(&seen) {
            break;
        }
    }
    assert!(checked >= 10, "{checked} old ask events checked");
    let st = e.state();
    // Bounded by the log: the first ask kept as text opened no earlier
    // than its oldest event, and the newest still has an event there.
    assert!(!st.asks.past.is_empty());
    assert!(st.asks.past.len() <= mandate_sim::asks::PAST_KEPT);
    let oldest = st.events.iter().next().map(|ev| ev.date).unwrap();
    assert!(st.asks.past[0].opened >= oldest, "an ask outlived the log");
    for p in &st.asks.past {
        assert!(st.asks.get(p.id).is_none());
    }
    let last = st.asks.past.last().unwrap();
    assert!(
        st.events
            .iter()
            .any(|ev| ask_of(&ev.kind) == Some(last.id.0)),
        "ask {} is kept with no event in the log",
        last.id.0
    );
}

/// At least one ask seen named someone or somewhere (its text takes
/// arguments beyond its name and outcome).
fn before_has_names(seen: &BTreeMap<u32, BTreeMap<String, String>>) -> bool {
    seen.values().any(|a| {
        a.keys()
            .any(|k| !matches!(k.as_str(), "ask_key" | "outcome" | "history" | "public"))
    })
}
