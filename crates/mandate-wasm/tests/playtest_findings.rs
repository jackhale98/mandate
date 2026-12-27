//! What the simulated playthrough of 2026-12-26 found, in the views
//! (DEC-122):
//!
//! - a quiet turn offers the next stop to skip to, and only a quiet turn;
//! - the skip sheet names the small asks a skip would let run out;
//! - an event of the day says how far off it is, and "now" only while on;
//! - a rival for the player's post is named as one wherever they are met;
//! - what the player knows of support is about a measure with a name.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::knowledge::Level;
use mandate_protocol::pocket_view;
use mandate_sim::player::knowledge::{PolicyRef, Source, Subject};
use mandate_sim::world::Jurisdiction;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::sync::{Arc, OnceLock};

const SEEDS: [u64; 4] = [1, 2, 7, 31];

fn content() -> Arc<mandate_content::ContentBundle> {
    static C: OnceLock<Arc<mandate_content::ContentBundle>> = OnceLock::new();
    C.get_or_init(|| Arc::new(mandate_testkit::pack())).clone()
}

fn game(seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), content()).unwrap()
}

#[test]
fn only_a_quiet_turn_offers_to_skip_ahead() {
    let (mut quiet, mut busy, mut standing) = (0, 0, 0);
    for seed in SEEDS {
        let mut e = game(seed);
        for _ in 0..40 {
            let p = pocket_view(&e).unwrap();
            let st = e.state();
            let me = st.player.as_ref().unwrap().politician;
            let running = mandate_sim::characters::is_candidate(&st.politics, me);
            match &p.skip {
                Some(s) => {
                    quiet += 1;
                    assert!(p.needs_you.is_empty(), "seed {seed}: something waits");
                    assert!(!running, "seed {seed}: offered in a campaign");
                    // The nearest stop the skip sheet itself would offer.
                    let sheet = mandate_protocol::act::term_review_view(&e);
                    let day = |d: &mandate_protocol::DateView| (d.year, d.month, d.day);
                    let nearest = sheet.targets.iter().map(|t| day(&t.date)).min().unwrap();
                    assert_eq!(day(&s.date), nearest);
                    assert_eq!(s.target, sheet.targets[0].target, "the sheet opens on it");
                    assert!(sheet.targets.iter().any(|t| t.target == s.target));
                }
                None if running => standing += 1,
                None => busy += u32::from(!p.needs_you.is_empty()),
            }
            e.apply(Command::EndTurn).unwrap();
        }
    }
    assert!(
        quiet > 0 && busy > 0 && standing > 0,
        "{quiet} {busy} {standing}"
    );
}

/// A skip does not stop for a small ask (DEC-102 clause 7), so the sheet says
/// which ones run out before the stop, and those are the ones that do.
#[test]
fn the_skip_sheet_names_the_asks_that_run_out() {
    let (mut named, mut lapsed) = (0, 0);
    for seed in 1..=12 {
        let mut e = game(seed);
        for _ in 0..12 {
            let p = pocket_view(&e).unwrap();
            let sheet = mandate_protocol::act::term_review_view(&e);
            // Later stops leave out nothing a sooner one names.
            for w in sheet.targets.windows(2) {
                assert!(w[0].lapses.iter().all(|a| w[1].lapses.contains(a)));
            }
            if let Some(s) = &p.skip {
                assert!(s.lapses.is_empty(), "seed {seed}: an ask on a quiet turn");
            }
            let open = |id: u32| {
                p.asks
                    .iter()
                    .find(|a| a.id == id)
                    .is_some_and(|a| a.status == "offered" && !a.big)
            };
            let Some(t) = sheet.targets.first().filter(|t| !t.lapses.is_empty()) else {
                e.apply(Command::EndTurn).unwrap();
                continue;
            };
            assert!(t.lapses.iter().all(|a| open(a.id)), "seed {seed}");
            named += 1;
            let due: Vec<_> = t
                .lapses
                .iter()
                .map(|a| {
                    (
                        a.id,
                        e.state()
                            .asks
                            .get(mandate_sim::asks::AskId(a.id))
                            .unwrap()
                            .respond_by,
                    )
                })
                .collect();
            let target = t.target.to_content();
            e.apply(Command::Skip {
                target,
                limit: None,
            })
            .unwrap();
            // However far the skip got, those whose day it passed ran out.
            let st = e.state();
            for (id, by) in due.into_iter().filter(|d| d.1 < st.calendar.date) {
                let a = st.asks.get(mandate_sim::asks::AskId(id));
                assert!(
                    a.is_none_or(|a| !a.offered()),
                    "seed {seed}: ask {id}, due {by:?}, is still on the table"
                );
                lapsed += 1;
            }
        }
    }
    assert!(named > 0, "no ask was on the table");
    assert!(
        lapsed > 0,
        "{named} turns with asks named, and none ran out"
    );
}

#[test]
fn an_event_says_when_it_starts_and_is_now_only_while_on() {
    let (mut ahead, mut on, mut over) = (0, 0, 0);
    for seed in SEEDS {
        let mut e = game(seed);
        for _ in 0..6 {
            let cap = e.state().player.as_ref().unwrap().slot_cap();
            for used in 0..cap {
                e.setup(|s| s.player.as_mut().unwrap().slots_used = used);
                for x in pocket_view(&e)
                    .unwrap()
                    .fortnight
                    .iter()
                    .filter(|x| x.today)
                {
                    match x.starts_after {
                        Some(n) => {
                            assert!(!x.now && n > 0, "seed {seed}: {x:?}");
                            ahead += 1;
                        }
                        None if x.now => on += 1,
                        None => over += 1,
                    }
                }
            }
            e.apply(Command::EndTurn).unwrap();
        }
    }
    assert!(ahead > 0 && on > 0 && over > 0, "{ahead} {on} {over}");
}

#[test]
fn whoever_stands_against_the_player_is_marked_as_that() {
    let mut met = 0;
    for seed in [1, 7] {
        let mut e = game(seed);
        for _ in 0..48 {
            let st = e.state();
            let me = st.player.as_ref().unwrap().politician;
            let rivals: Vec<u32> = st
                .politics
                .elections
                .races
                .iter()
                .filter(|r| r.candidates.iter().any(|c| c.politician == me))
                .flat_map(|r| r.candidates.iter())
                .filter(|c| c.politician != me)
                .filter_map(|c| st.politics.get(c.politician))
                .map(|p| p.character.0)
                .collect();
            for p in &st.politics.politicians {
                let r = mandate_protocol::person_ref(&e, p.character).unwrap();
                assert_eq!(
                    r.against,
                    rivals.contains(&p.character.0),
                    "seed {seed}: {:?}",
                    p.character
                );
                met += u32::from(r.against);
            }
            e.apply(Command::EndTurn).unwrap();
        }
    }
    assert!(met > 0, "nobody stood against the player");
}

/// The Notebook names the measure an entry is about, whether it was learned
/// of a standard one, of a proposal, or of a family of them (an adviser's
/// report names the family: the entry is the proposal of it last raised).
#[test]
fn what_is_known_of_support_and_proposals_names_the_measure() {
    let mut e = game(1);
    let town = mandate_testkit::home(&e);
    let raised = loop {
        let last = e.state().policy.families.instances.last().cloned();
        if let Some(i) = last.filter(|i| i.at == Jurisdiction::town(town)) {
            break i;
        }
        assert!(e.state().calendar.turn < 60, "no proposal was raised");
        e.apply(Command::EndTurn).unwrap();
    };
    let on = e.state().calendar.date;
    let support = |policy| Subject::PolicySupport { town, policy };
    e.setup(|s| {
        let k = &mut s.player.as_mut().unwrap().knowledge;
        k.entries.clear();
        for subject in [
            support(PolicyRef::Template {
                template: raised.family.clone(),
            }),
            support(PolicyRef::Proposal {
                proposal: raised.id,
            }),
            Subject::Proposal {
                proposal: raised.id,
            },
        ] {
            k.learn(subject, Level::Known, on, Source::Lab);
        }
    });
    let ftl = content().locale_text("en");
    let n = mandate_protocol::notebook_view(&e).unwrap();
    let entries: Vec<_> = n.sections.iter().flat_map(|s| &s.entries).collect();
    assert_eq!(entries.len(), 3);
    let names: Vec<&String> = entries.iter().map(|x| &x.args["policy_key"]).collect();
    assert!(
        names.iter().all(|k| *k == names[0]),
        "one measure: {names:?}"
    );
    assert!(
        ftl.lines()
            .any(|l| l.starts_with(&format!("{} =", names[0]))),
        "{} is not worded",
        names[0]
    );
    for x in &entries {
        match x.title_key.as_str() {
            "notebook-proposal" => {
                let state = x.args["state"].as_str();
                assert!(["open", "drafted", "lapsed"].contains(&state), "{state}");
            }
            _ => assert!(x.args.contains_key("support"), "{:?}", x.args),
        }
    }
}
