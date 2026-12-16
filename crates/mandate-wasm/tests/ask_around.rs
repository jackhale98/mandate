//! "Ask what they've heard" pays sometimes (DEC-091, amended 2026-12-16:
//! "gossip pays sometimes"). The 2026-12-15 playtest asked six times and
//! heard "Nothing worth repeating" six times, which teaches the player never
//! to ask. Over many worlds and conversations, asking around now turns
//! something up about a third of the time, and still costs its half slot.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::{PersonGroup, people_view};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::actions::secrets::ask_id;
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::player::knowledge::{ClaimValue, Source, Subject};
use mandate_sim::talk::{self, TalkTarget};
use mandate_sim::{Command, Engine};
use std::sync::Arc;

fn content() -> Arc<mandate_content::ContentBundle> {
    let (c, _) = mandate_content::load(&mandate_content::embedded::sources()).unwrap();
    Arc::new(c)
}

/// The people the Notebook lists (who matters now, in office, the rest),
/// as a player picks whom to ask: the first `n`.
fn asked(e: &Engine, n: usize) -> Vec<CharacterId> {
    people_view(e)
        .unwrap()
        .rows
        .iter()
        .filter(|r| {
            matches!(
                r.group,
                PersonGroup::Now | PersonGroup::Office | PersonGroup::Rest
            )
        })
        .map(|r| CharacterId(r.id))
        .take(n)
        .collect()
}

/// What one ask did.
struct Asked {
    outcome: String,
    /// The conversation's time was paid (a half slot, or the half left).
    paid: bool,
    /// Gossip passed on: the player now holds it as the speaker's claim.
    claim_held: bool,
}

/// Ask `person` what they've heard, in a fork of the game; `None` when the
/// conversation could not be had.
fn ask(e: &Engine, person: CharacterId) -> Option<Asked> {
    let mut e = Engine::from_state(e.state().clone(), e.content_arc()).unwrap();
    if !talk::can_talk(e.state(), e.content(), person)
        && let Some(l) = characters::routines::whereabouts(e.state(), e.content(), person)
    {
        let _ = e.apply(Command::Player(PlayerCommand::MoveTo { location: l }));
    }
    let time = |e: &Engine| {
        let pl = e.state().player.as_ref().unwrap();
        (pl.slots_used, pl.talk.half_slot)
    };
    let before = time(&e);
    let r = e
        .apply(Command::Player(PlayerCommand::Talk {
            to: TalkTarget::Person { person },
            topic: ask_id(),
            about: None,
            late_night: false,
        }))
        .ok()?;
    let outcome = r.result?.outcome_key;
    let paid = time(&e) != before;
    let claim_held = e
        .state()
        .player
        .as_ref()
        .unwrap()
        .knowledge
        .entries
        .iter()
        .any(|(s, en)| {
            matches!(s, Subject::Person { .. })
                && en.claims.iter().any(|c| {
                    matches!(c.value, ClaimValue::Gossip { .. })
                        && c.sources.iter().any(|x| {
                            matches!(&x.source, Source::Talk { person: p, topic } if *p == person && *topic == ask_id())
                        })
                })
        });
    Some(Asked {
        outcome,
        paid,
        claim_held,
    })
}

/// Asked across seeds, at the start and a few turns in: (asked, a secret
/// told, gossip passed on).
fn rate(
    c: &Arc<mandate_content::ContentBundle>,
    seeds: std::ops::RangeInclusive<u64>,
) -> (u32, u32, u32) {
    let (mut n, mut secret, mut gossip) = (0, 0, 0);
    for seed in seeds {
        let mut e = mandate_testkit::world(c, seed);
        for turn in 0..=6 {
            if turn % 3 == 0 {
                for p in asked(&e, 6) {
                    let Some(a) = ask(&e, p) else { continue };
                    n += 1;
                    // Its small cost stays, whatever it turns up.
                    assert!(a.paid, "seed {seed}: asking around costs its time");
                    match a.outcome.as_str() {
                        "outcome-secret-nothing" => assert!(!a.claim_held),
                        "outcome-secret-gossip" => {
                            assert!(
                                a.claim_held,
                                "seed {seed}: the gossip is held as their claim"
                            );
                            gossip += 1;
                        }
                        k => {
                            assert!(k.starts_with("outcome-secret-told-"), "{k}");
                            secret += 1;
                        }
                    }
                }
            }
            e.apply(Command::EndTurn).unwrap();
        }
    }
    (n, secret, gossip)
}

/// Before (2026-12-16): 5 of 432 asks turned anything up (1.2%), all of
/// them secrets: only those cast in a live secret's roles or of its
/// occupations know one, and the people a player asks (the Notebook's) are
/// rarely either. After: gossip about someone they know, at
/// `secrets.tell.gossip`.
#[test]
fn asking_around_turns_something_up_about_a_third_of_the_time() {
    let c = content();
    let (n, secret, gossip) = rate(&c, 1..=24);
    let share = f64::from(secret + gossip) / f64::from(n);
    eprintln!("asked {n}: a secret {secret}, gossip {gossip}: {share:.3}");
    assert!(n >= 200, "enough conversations: {n}");
    assert!((0.25..=0.42).contains(&share), "{share:.3}");
}

/// Asked again the same week, the same person says the same (one keyed
/// draw on them and the week), and a second time it is nothing new.
#[test]
fn asking_the_same_person_again_hears_nothing_new() {
    let c = content();
    for seed in 1..=12 {
        let e = mandate_testkit::world(&c, seed);
        for p in asked(&e, 6) {
            let mut f = Engine::from_state(e.state().clone(), e.content_arc()).unwrap();
            let Some(first) = ask(&f, p) else { continue };
            if first.outcome != "outcome-secret-gossip" {
                continue;
            }
            // In the fork that heard it, the same week.
            if !talk::can_talk(f.state(), f.content(), p)
                && let Some(l) = characters::routines::whereabouts(f.state(), f.content(), p)
            {
                let _ = f.apply(Command::Player(PlayerCommand::MoveTo { location: l }));
            }
            let say = |f: &mut Engine| {
                f.apply(Command::Player(PlayerCommand::Talk {
                    to: TalkTarget::Person { person: p },
                    topic: ask_id(),
                    about: None,
                    late_night: false,
                }))
                .unwrap()
                .result
                .unwrap()
                .outcome_key
            };
            assert_eq!(say(&mut f), "outcome-secret-gossip");
            assert_eq!(
                say(&mut f),
                "outcome-secret-nothing",
                "seed {seed}: nothing new"
            );
            return;
        }
    }
    panic!("no gossip passed on in twelve worlds");
}
