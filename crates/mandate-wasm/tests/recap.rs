//! The night's recap (M6 checklist "While you were away", owner
//! 2026-12-09), through the protocol, over turns played:
//!
//! - a vote of the night on the player's bill is named with its tally, its
//!   parties' counts, the player's own vote and how it was decided; a tap
//!   goes to the bill;
//! - an ask the player never answered is named as lapsed;
//! - a change of rival is named, and a tap goes to the new rival;
//! - a quiet night is not `notable`, and the recap is kept for the last
//!   few nights only;
//! - every line renders whole (no raw `{$…}`), and the recap survives a
//!   save.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::{RecapTargetDto, RecapView, recap_view};
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};
use std::collections::{BTreeMap, BTreeSet};

type Placeholders = BTreeMap<String, BTreeSet<String>>;

/// What `key` with `args` leaves unrendered, as the web renders it (a
/// `_key` argument is a line of its own).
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

/// Every line of a recap renders whole.
fn renders(e: &Engine, r: &RecapView) {
    let ph = mandate_content::validate::fluent_placeholders(&e.content().locale_text("en"));
    let mut lines = Vec::new();
    for i in &r.items {
        lines.push(&i.text);
        lines.extend(i.why.iter());
    }
    for c in &r.changes {
        lines.extend(c.reasons.iter());
        assert!(ph.contains_key(&c.label_key), "{}", c.label_key);
    }
    for t in lines {
        let gaps = unrendered(&ph, &t.key, &t.args);
        assert!(gaps.is_empty(), "{}: {gaps:?}", t.key);
    }
}

/// Draft a parks bill and table it at home: its id.
fn table(e: &mut Engine) -> u32 {
    let bill = e
        .apply(e.route(mandate_sim::actions::PlayerCommand::DraftPolicy {
            template: "policy.parks".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(mandate_sim::actions::PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    bill
}

#[test]
fn the_night_s_votes_are_named_with_their_counts() {
    let mut e = world(&no_arcs(), 31);
    let bill = table(&mut e);
    let mut found = None;
    for _ in 0..24 {
        e.apply(Command::EndTurn).unwrap();
        let r = recap_view(&e, None).expect("a recap after every turn");
        renders(&e, &r);
        if let Some(i) = r
            .items
            .iter()
            .find(|i| i.vote.as_ref().is_some_and(|v| v.policy == bill))
        {
            found = Some((r.clone(), i.clone()));
            break;
        }
    }
    let (r, i) = found.expect("the bill came to a vote");
    let v = i.vote.as_ref().unwrap();
    assert!(r.notable, "a vote on the player's bill is worth the sheet");
    assert_eq!(i.group, "vote");
    assert!(v.sponsor_is_player);
    assert_eq!(i.to, Some(RecapTargetDto::Bill { policy: bill }));
    assert!(i.text.key.starts_with("recap-vote-"), "{}", i.text.key);
    assert_eq!(i.text.args.get("yes"), Some(&v.yes.to_string()));
    if v.stage_key.starts_with("stage-vote-") {
        // A body's tally: its parties add up to it, the player (a member)
        // voted, and how it was decided is said.
        let (y, n) = v
            .blocs
            .iter()
            .fold((0, 0), |(y, n), b| (y + b.yes, n + b.no));
        assert_eq!((y, n), (v.yes, v.no));
        assert!(!v.blocs.is_empty());
        assert!(v.my_vote.is_some(), "the player sits in the body");
        assert!(v.needed.is_some());
        assert!(["yours", "crossed", "whip", "free"].contains(&v.how.as_str()));
        assert!(
            i.why
                .iter()
                .any(|w| w.key == format!("recap-how-{}", v.how))
        );
        assert!(i.why.iter().any(|w| w.key == "recap-you-sponsored"));
        assert!(i.why.iter().any(|w| w.key == "recap-you-voted"));
    }
    // The vote is first among the night's items but for news about the
    // player themself.
    let first = r.items.iter().position(|x| x.group != "you").unwrap();
    assert_eq!(r.items[first].group, "vote");
}

#[test]
fn an_ask_left_to_lapse_is_named() {
    for seed in [31u64, 32, 33, 34] {
        let mut e = world(&no_arcs(), seed);
        for _ in 0..40 {
            e.apply(Command::EndTurn).unwrap();
            let r = recap_view(&e, None).unwrap();
            renders(&e, &r);
            if let Some(i) = r
                .items
                .iter()
                .find(|i| i.text.key == "recap-ask-lapsed" || i.text.key == "recap-ask-came-lapsed")
            {
                assert_eq!(i.group, "ask");
                assert!(r.notable);
                assert!(i.text.args.contains_key("ask_key"));
                return;
            }
        }
    }
    panic!("no ask lapsed in 40 turns of four worlds");
}

#[test]
fn a_change_of_rival_is_named() {
    let mut e = world(&no_arcs(), 31);
    let home = kit::home(&e).index();
    let me = kit::me(&e);
    let was = e.state().politics.characters.towns[home].rival.unwrap();
    let stand_in = e
        .state()
        .politics
        .characters
        .people
        .iter()
        .map(|p| p.id)
        .find(|p| *p != me && *p != was)
        .unwrap();
    e.setup(|st| st.politics.characters.towns[home].rival = Some(stand_in));
    for _ in 0..8 {
        e.apply(Command::EndTurn).unwrap();
        let r = recap_view(&e, None).unwrap();
        renders(&e, &r);
        if let Some(i) = r.items.iter().find(|i| i.group == "rival") {
            let now = e.state().politics.characters.towns[home].rival.unwrap();
            assert_eq!(i.text.key, "event-rival-changed");
            assert_eq!(i.to, Some(RecapTargetDto::Person { character: now.0 }));
            assert!(i.event.is_some(), "\"Why?\" on it");
            assert!(r.notable);
            return;
        }
    }
    panic!("the rival's change was not in a recap");
}

#[test]
fn nights_are_kept_and_survive_a_save() {
    let mut e = world(&no_arcs(), 32);
    assert!(recap_view(&e, None).is_none(), "no night before the first");
    for _ in 0..6 {
        e.apply(Command::EndTurn).unwrap();
    }
    let r = recap_view(&e, None).unwrap();
    assert_eq!(r.nights.len(), mandate_sim::recap::KEPT);
    assert_eq!(r.nights.last(), Some(&r.turn));
    assert_eq!(r.turn, e.state().calendar.turn);
    // An earlier night reads as it was.
    let first = r.nights[0];
    let old = recap_view(&e, Some(first)).unwrap();
    assert_eq!(old.turn, first);
    assert!(recap_view(&e, Some(first.saturating_sub(1))).is_none());
    // The days of the night: from the day played to the next morning.
    assert!(r.from.day_number < r.to.day_number);
    // Through a save, one view.
    let req = mandate_save::SaveRequest {
        run_id: "00112233445566778899aabbccddeeff".into(),
        revision: 1,
        parent_revision: None,
        device_id: "test".into(),
        saved_at: "2026-01-01T00:00:00Z".into(),
        protocol_version: 1,
        run_mode: mandate_save::RunMode::Ironman,
    };
    let (bytes, _) = mandate_save::encode(e.state(), &req).unwrap();
    let (st, _) = mandate_save::decode(&bytes).unwrap();
    let back = Engine::from_state(st, e.content_arc()).unwrap();
    assert_eq!(back.state_hash(), e.state_hash());
    assert_eq!(recap_view(&back, None), Some(r));
}
