#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Fallible answers, the follow-ups (FALLIBLE_ANSWERS §5; progress
//! 2026-12-11): gossip says what it claims, can be passed on, and gets
//! back; the lobbying argument naming the broker follows what the player
//! believes.
//!
//! - a gossip line says the fact it claims (`$gossip` from `gossip_key`);
//! - what may be passed on reads the player's belief, never the truth, and
//!   never goes back to whoever said it, to the person it is about, or to
//!   the same listener twice;
//! - passed on, the listener holds it with the player as its source: taken
//!   up, it is what they say of the person, and hearing it back is no
//!   second source;
//! - wrong gossip that gets back: the person resents the player and whoever
//!   told them, and the claim is refuted (`refuted-gossip`); true gossip
//!   that does not get back warms the listener and refutes nothing;
//! - the broker argument is offered on the believed person, alike right or
//!   wrong; wrong, the member does not move and the claim is refuted.

use mandate_content::ContentBundle;
use mandate_content::conversation::TalkPart;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::actions::gossip;
use mandate_sim::actions::lobbying::{self, Argument};
use mandate_sim::characters::{self, CharacterId, MemoryKind, knows, town};
use mandate_sim::player::knowledge::{self, ClaimValue, GossipFact, Level, Source, Subject};
use mandate_sim::talk::{self, TalkTarget};
use mandate_sim::world::MunicipalityId;
use mandate_sim::{Command, Engine, State};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::sync::{Arc, OnceLock};

fn base() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| Arc::new(mandate_testkit::pack())).clone()
}

/// The base pack with the chance gossip gets back set to `p`.
fn heard_at(p: f64) -> Arc<ContentBundle> {
    let mut c = (*base()).clone();
    c.talk.fallible.gossip_heard_base = p;
    c.talk.fallible.gossip_heard_tie = 0.0;
    Arc::new(c)
}

fn engine(seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), base()).unwrap()
}

fn with(e: &Engine, c: Arc<ContentBundle>) -> Engine {
    Engine::from_state(e.state().clone(), c).unwrap()
}

fn home(st: &State) -> MunicipalityId {
    mandate_sim::player::home(st).unwrap()
}

fn me(st: &State) -> CharacterId {
    characters::player_character(st).unwrap()
}

/// People of the player's town (named, or in politics) who are not the
/// player.
fn townsfolk(st: &State) -> Vec<CharacterId> {
    let m = home(st);
    let me = me(st);
    st.politics
        .characters
        .people
        .iter()
        .filter(|p| (p.named.is_some() || p.politician.is_some()) && p.id != me)
        .filter(|p| characters::municipality_of(&st.politics, &st.world, p.id) == Some(m.0))
        .map(|p| p.id)
        .collect()
}

/// Walk to where someone is, if they are not here.
fn find(e: &mut Engine, person: CharacterId) {
    if !talk::can_talk(e.state(), e.content(), person)
        && let Some(l) = characters::routines::whereabouts(e.state(), e.content(), person)
    {
        let _ = e.apply(Command::Player(PlayerCommand::MoveTo { location: l }));
    }
}

/// Talk to someone on a topic (or a choice): the exchange, if they answered.
fn say(e: &mut Engine, person: CharacterId, topic: &str) -> Option<talk::Exchange> {
    find(e, person);
    let r = e
        .apply(Command::Player(PlayerCommand::Talk {
            to: TalkTarget::Person { person },
            topic: topic.into(),
            about: None,
            late_night: false,
        }))
        .ok()?
        .result?;
    let id = talk::ExchangeId(r.created?);
    e.state().player.as_ref()?.talk.exchange(id).cloned()
}

fn src(person: CharacterId) -> Source {
    Source::Talk {
        person,
        topic: "topic.open".into(),
    }
}

/// A fact about `about` that is not the truth (`other`: someone to name).
fn wrong_fact(st: &State, about: CharacterId, other: CharacterId) -> GossipFact {
    match knows::gossip_truth(st, about) {
        Some(GossipFact::Hides) => GossipFact::Owes { other },
        _ => GossipFact::Hides,
    }
}

/// A listener, someone they would know of, and a third person who told
/// the player something of them: the first such triple in town.
fn triple(e: &Engine) -> (CharacterId, CharacterId, CharacterId) {
    let st = e.state();
    let c = e.content();
    let folk = townsfolk(st);
    for &l in &folk {
        if !talk::can_talk(st, c, l) && characters::routines::whereabouts(st, c, l).is_none() {
            continue;
        }
        for &s in &folk {
            if s == l
                || knows::speaker_knows(st, c, l, &Subject::Person { person: s }) < Level::Heard
            {
                continue;
            }
            if let Some(&x) = folk.iter().find(|x| **x != l && **x != s) {
                return (l, s, x);
            }
        }
    }
    panic!("no listener, subject and source in town");
}

/// The player heard `fact` of `about` from `source`.
fn heard(e: &mut Engine, about: CharacterId, fact: GossipFact, source: CharacterId) {
    e.setup(|st| {
        knowledge::record_claim(
            st,
            Subject::Person { person: about },
            ClaimValue::Gossip { fact },
            src(source),
            false,
        );
    });
}

fn memory_of(st: &State, holder: CharacterId, actor: CharacterId) -> bool {
    st.politics.characters.get(holder).is_some_and(|c| {
        c.memories
            .iter()
            .any(|m| m.actor == actor && m.kind == MemoryKind::GossipedAboutMe)
    })
}

#[test]
fn a_gossip_line_says_the_fact_it_claims() {
    let mut said = 0;
    for seed in 1..=6u64 {
        let base_e = engine(seed);
        for person in townsfolk(base_e.state()) {
            let mut e = with(&base_e, base());
            // What is on their mind: asked until they gossip (three things
            // at most), each time something they have not said this week.
            for _ in 0..3 {
                let Some(x) = say(&mut e, person, "topic.open") else {
                    break;
                };
                let Some(line) = x.parts.iter().find(|p| p.part == TalkPart::Substance) else {
                    continue;
                };
                if !line.key.starts_with("talk-mind-gossip") || line.key == "talk-mind-gossip-heard"
                {
                    continue;
                }
                let Some(talk::AboutRef::Person { person: about }) = x.about else {
                    panic!("seed {seed}: gossip about no one");
                };
                let arg = |k: &str| {
                    line.args
                        .iter()
                        .find(|(a, _)| a == k)
                        .map(|(_, v)| v.clone())
                };
                // The claim the line recorded is the fact it says.
                let held = e
                    .state()
                    .player
                    .as_ref()
                    .unwrap()
                    .knowledge
                    .entry(&Subject::Person { person: about })
                    .and_then(|en| {
                        en.claims.iter().find(|c| {
                            c.sources.iter().any(|s| {
                                matches!(&s.source, Source::Talk { person: p, .. } if *p == person)
                            })
                        })
                    })
                    .map(|c| c.value.clone());
                let Some(ClaimValue::Gossip { fact }) = held else {
                    // Nothing to say of them: the line says so.
                    assert_eq!(
                        arg("gossip_key").as_deref(),
                        Some(talk::GOSSIP_NOTHING),
                        "seed {seed}: {} claimed nothing",
                        line.key
                    );
                    continue;
                };
                assert_eq!(
                    arg("gossip_key").as_deref(),
                    Some(format!("talk-gossip-{}", fact.key().replace('_', "-")).as_str()),
                    "seed {seed}: {}",
                    line.key
                );
                if let GossipFact::CloseTo { other } | GossipFact::Owes { other } = fact {
                    let name = characters::profile(&e.state().politics, &e.state().world, other)
                        .unwrap()
                        .full_name();
                    assert_eq!(arg("gossip_other"), Some(name));
                }
                said += 1;
                break;
            }
            if said >= 3 {
                return;
            }
        }
    }
    assert!(said > 0, "nobody gossiped in six worlds");
}

#[test]
fn what_may_be_passed_on_reads_the_belief_never_the_truth() {
    let e0 = engine(3);
    let (l, s, x) = triple(&e0);
    let st = e0.state();
    let truth = knows::gossip_truth(st, s);
    let wrong = wrong_fact(st, s, x);
    let mut offered = Vec::new();
    for fact in [truth.unwrap_or(GossipFact::Hides), wrong] {
        let mut e = with(&e0, base());
        heard(&mut e, s, fact, x);
        let p = gossip::pieces(e.state(), e.content(), l);
        assert_eq!(p.len(), 1, "{fact:?}");
        assert_eq!((p[0].about, p[0].fact, p[0].source), (s, fact, x));
        let choice = talk::hooks::offered(e.state(), e.content(), l)
            .into_iter()
            .find(|c| c.id == gossip::choice_id(s))
            .expect("offered in the conversation");
        // The same words but the fact, whether it is true or not.
        offered.push((
            choice.label_key,
            choice
                .costs
                .iter()
                .map(|(k, _)| k.clone())
                .collect::<Vec<_>>(),
            p[0].chance,
        ));
        // Never to whoever said it, nor to the person it is about.
        assert!(gossip::pieces(e.state(), e.content(), x).is_empty());
        assert!(gossip::pieces(e.state(), e.content(), s).is_empty());
    }
    assert_eq!(offered[0], offered[1]);
    // Passed on once, it is not offered to them again.
    let mut e = with(&e0, heard_at(0.0));
    heard(&mut e, s, wrong, x);
    let x2 = say(&mut e, l, &gossip::choice_id(s)).expect("passed on");
    assert!(x2.outcome.is_some_and(|k| k.starts_with("outcome-gossip-")));
    assert!(gossip::pieces(e.state(), e.content(), l).is_empty());
}

#[test]
fn wrong_gossip_that_gets_back_is_resented_and_refuted() {
    let e0 = engine(3);
    let (l, s, x) = triple(&e0);
    let mut e = with(&e0, heard_at(1.0));
    let fact = wrong_fact(e.state(), s, x);
    heard(&mut e, s, fact, x);
    let player = me(e.state());
    let before = characters::opinion(&e.state().politics, s, player);
    let ex = say(&mut e, l, &gossip::choice_id(s)).expect("passed on");
    assert_eq!(ex.outcome.as_deref(), Some("outcome-gossip-wrong"));
    let st = e.state();
    assert!(characters::opinion(&st.politics, s, player) < before);
    assert!(memory_of(st, s, player), "they remember the player");
    assert!(memory_of(st, s, x), "and whoever told the player");
    let entry = st
        .player
        .as_ref()
        .unwrap()
        .knowledge
        .entry(&Subject::Person { person: s })
        .unwrap();
    let c = entry
        .claims
        .iter()
        .find(|c| c.value == ClaimValue::Gossip { fact })
        .unwrap();
    let r = c.refuted.as_ref().expect("refuted");
    assert!(matches!(&r.source, Source::Action { action, .. } if action == "gossip"));
    // The listener holds it, from the player, by way of whoever told them.
    let g = st.politics.characters.passed.last().unwrap();
    assert_eq!(
        (g.listener, g.about, g.fact, g.source),
        (l, s, fact, Some(x))
    );
}

#[test]
fn true_gossip_taken_up_spreads_and_warms_the_listener() {
    // A world where some listener takes true gossip up.
    for seed in 1..=8u64 {
        let e0 = engine(seed);
        let st = e0.state();
        let c = e0.content();
        let folk = townsfolk(st);
        for &l in &folk {
            for &s in &folk {
                let Some(fact) = knows::gossip_truth(st, s) else {
                    continue;
                };
                let Some(&x) = folk.iter().find(|x| **x != l && **x != s) else {
                    continue;
                };
                if s == l
                    || matches!(fact, GossipFact::CloseTo { other } | GossipFact::Owes { other } if other == l)
                {
                    continue;
                }
                let mut e = with(&e0, heard_at(0.0));
                heard(&mut e, s, fact, x);
                let Some(p) = gossip::pieces(e.state(), c, l).into_iter().next() else {
                    continue;
                };
                if gossip::taken(e.state(), c, l, &p) != gossip::Taken::Taken {
                    continue;
                }
                let player = me(e.state());
                let warm = characters::opinion(&e.state().politics, l, player);
                let Some(ex) = say(&mut e, l, &gossip::choice_id(s)) else {
                    continue;
                };
                assert_eq!(ex.outcome.as_deref(), Some("outcome-gossip-taken"));
                let st = e.state();
                assert!(characters::opinion(&st.politics, l, player) > warm);
                // What they now say of the person is what they were told.
                let subject = Subject::Person { person: s };
                assert_eq!(
                    knows::belief(st, e.content(), l, &subject),
                    Some(ClaimValue::Gossip { fact })
                );
                // Heard back from them, it is no second source.
                assert_eq!(
                    knows::echo_circle(st, l, &subject, &ClaimValue::Gossip { fact }),
                    Some(knowledge::circle_of(&st.politics, x))
                );
                let entry = st
                    .player
                    .as_ref()
                    .unwrap()
                    .knowledge
                    .entry(&subject)
                    .unwrap();
                assert!(entry.claims.iter().all(|c| c.refuted.is_none()));
                assert!(!memory_of(st, s, player), "it did not get back");
                return;
            }
        }
    }
    panic!("no listener took true gossip up in eight worlds");
}

/// A world with a bill before the player's body on which the broker
/// argument is offered to some member once the player believes `who`, and
/// both a holder and someone who holds nothing whom the player could name.
struct BrokerWorld {
    e: Engine,
    bill: u32,
    member: CharacterId,
    holder: CharacterId,
    nobody: CharacterId,
}

fn believe(e: &mut Engine, who: CharacterId) {
    let s = Subject::Broker {
        town: home(e.state()),
    };
    let folk = townsfolk(e.state());
    e.setup(|st| {
        knowledge::teach_one(st, s.clone(), Level::Known, Source::LocalOption);
        if let Some(en) = st.player.as_mut().unwrap().knowledge.entries.get_mut(&s) {
            en.claims.clear();
        }
        let sp = folk.iter().copied().find(|c| *c != who).unwrap();
        knowledge::record_claim(
            st,
            s.clone(),
            ClaimValue::Person { person: who },
            src(sp),
            false,
        );
    });
}

fn broker_offered(e: &Engine, member: CharacterId, bill: u32) -> Option<lobbying::Pitch> {
    lobbying::arguments(e.state(), e.content(), member)
        .into_iter()
        .find(|p| p.argument == Argument::Broker && p.policy == bill)
}

fn broker_world() -> BrokerWorld {
    // Seeds 1 to 40 until the clarity and owner decisions merge, 2026-12-16,
    // moved the worlds (owner decisions 1, 2 and 5; a rumour corrected
    // once): none of 1 to 85 offers it now, and 86 is the first that does.
    for seed in 86..=125u64 {
        let e0 = engine(seed);
        let st = e0.state();
        let t = &st.politics.characters.towns[home(st).index()];
        let holders = town::holders(t);
        let folk = townsfolk(st);
        for &holder in &holders {
            if Some(holder) == characters::player_character(st) {
                continue;
            }
            let mut e = with(&e0, base());
            believe(&mut e, holder);
            for member in &folk {
                for bill in 0..e.state().policy.instances.len() as u32 {
                    let Some(p) = broker_offered(&e, *member, bill) else {
                        continue;
                    };
                    assert!(!p.wrong, "a holder named is not a wrong belief");
                    // Someone who holds nothing whom the player would take
                    // to want the same of the bill.
                    for &nobody in &folk {
                        if town::is_holder(t, nobody) || nobody == *member {
                            continue;
                        }
                        let mut w = with(&e0, base());
                        believe(&mut w, nobody);
                        if broker_offered(&w, *member, bill).is_some() {
                            return BrokerWorld {
                                e: e0,
                                bill,
                                member: *member,
                                holder,
                                nobody,
                            };
                        }
                    }
                }
            }
        }
    }
    panic!("no small world in 86..=125 offers the broker argument on a wrong belief");
}

#[test]
fn the_broker_argument_follows_the_belief_and_a_wrong_one_moves_nobody() {
    let w = broker_world();
    let id = lobbying::choice_id(w.bill, Argument::Broker);
    let politician =
        w.e.state()
            .politics
            .characters
            .get(w.member)
            .unwrap()
            .politician
            .unwrap();
    // Offered alike for a holder and for someone who holds nothing: the
    // same label, the same costs (the confidence word among them).
    let mut seen = Vec::new();
    for who in [w.holder, w.nobody] {
        let mut e = with(&w.e, base());
        believe(&mut e, who);
        let c = talk::hooks::offered(e.state(), e.content(), w.member)
            .into_iter()
            .find(|c| c.id == id)
            .expect("the broker argument is offered");
        let name = characters::profile(&e.state().politics, &e.state().world, who)
            .unwrap()
            .full_name();
        assert!(c.args.contains(&("broker".to_string(), name)));
        assert!(c.costs.iter().any(|(k, a)| k == "lobby-cost-belief"
            && a.iter().any(|(x, v)| x == "confidence" && v == "one_says")));
        seen.push((
            c.label_key,
            c.costs.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(),
        ));
    }
    assert_eq!(seen[0], seen[1]);
    // Named wrongly: the time is spent, the member does not move, they say
    // so, and the claim is refuted (only that one).
    let mut e = with(&w.e, base());
    believe(&mut e, w.nobody);
    let sway = e.state().politics.sway(politician, w.bill);
    let ex = say(&mut e, w.member, &id).expect("argued");
    assert_eq!(ex.outcome.as_deref(), Some("outcome-lobby-broker-wrong"));
    let st = e.state();
    assert_eq!(st.politics.sway(politician, w.bill), sway, "nobody moved");
    let s = Subject::Broker { town: home(st) };
    let c = st
        .player
        .as_ref()
        .unwrap()
        .knowledge
        .entry(&s)
        .unwrap()
        .claims
        .iter()
        .find(|c| c.value == ClaimValue::Person { person: w.nobody })
        .unwrap();
    assert!(matches!(
        &c.refuted.as_ref().expect("refuted").source,
        Source::Action { action, .. } if action == "lobby.broker"
    ));
    // Shown wrong, the belief is gone, and so is the argument.
    assert!(broker_offered(&e, w.member, w.bill).is_none());
}
