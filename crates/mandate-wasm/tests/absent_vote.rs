//! "If you don't vote you should just be absent" (owner, 2026-12-15).
//!
//! The player's seat casts no ballot until they declare a vote: in the
//! tally and its event, the vote's record, the bill's backing, the night's
//! recap, the whip's forecast and End turn's note, an undeclared player is
//! absent and counts neither yes nor no (the base constitution's bodies
//! take their rules of the votes cast). A declared vote counts as declared.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::{DecisionRule, RuleBase, StageDef};
use mandate_protocol::{office::pass_chance, office_view, pocket_view, recap_view};
use mandate_sim::events::EventKind;
use mandate_sim::policy::backing::{self, Backing};
use mandate_sim::policy::{Ballot, PolicyInstanceId, PolicyStatus, VoteRecord, ballot_of};
use mandate_sim::politics::{PoliticianId, Vote};
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};

/// Draft a parks bill, table it at home, and hand it to another member of
/// the player's body (as if they had tabled it): its id, the body and the
/// seats.
fn others_bill(e: &mut Engine) -> (u32, String, u32) {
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
    let st = e.state();
    let c = e.content_arc();
    let p = st.policy.get(PolicyInstanceId(bill)).unwrap();
    let body = c
        .constitutions
        .get(&st.meta.constitution)
        .unwrap()
        .tier(p.tier)
        .unwrap()
        .procedure("ordinance")
        .unwrap()
        .stages
        .iter()
        .find_map(|s| match s {
            StageDef::Vote { body, .. } => Some(body.clone()),
            StageDef::Sign { .. } => None,
        })
        .unwrap();
    let me = st.player.as_ref().unwrap().politician;
    let members = mandate_sim::politics::members_of(&st.politics, &body, p.at()).to_vec();
    assert!(members.contains(&me), "the player sits in the body");
    let other = *members.iter().find(|m| **m != me).unwrap();
    e.setup(|st| st.policy.instances[bill as usize].sponsor = Some(other));
    (bill, body, members.len() as u32)
}

/// The body's vote on the bill, ending turns until it is held: the record,
/// and whether End turn named the vote as one the player would miss in the
/// turn it was held.
fn until_voted(e: &mut Engine, bill: u32) -> (VoteRecord, bool) {
    for _ in 0..12 {
        let warned = pocket_view(e)
            .unwrap()
            .absent_votes
            .iter()
            .any(|v| v.policy == bill);
        e.apply(Command::EndTurn).unwrap();
        let p = e.state().policy.get(PolicyInstanceId(bill)).unwrap();
        if let Some(v) = p.votes.first() {
            return (v.clone(), warned);
        }
    }
    panic!("the bill never came to a vote");
}

/// The event that decided the bill: its tally.
fn decided(e: &Engine, bill: u32) -> Option<(u32, u32)> {
    e.state().events.iter().find_map(|x| match x.kind {
        EventKind::PolicyEnacted {
            policy, yes, no, ..
        }
        | EventKind::PolicyFailed {
            policy, yes, no, ..
        } if policy == bill => Some((yes, no)),
        _ => None,
    })
}

#[test]
fn an_undeclared_player_is_absent_and_a_declared_one_counts() {
    let mut e = world(&no_arcs(), 31);
    let (bill, body, seats) = others_bill(&mut e);
    let me: PoliticianId = e.state().player.as_ref().unwrap().politician;
    let mut voted = Engine::from_state(e.state().clone(), e.content_arc()).unwrap();
    voted
        .apply(voted.route(mandate_sim::actions::PlayerCommand::CastVote {
            policy: bill,
            vote: Vote::Yes,
        }))
        .unwrap();
    let inst = |e: &Engine| {
        e.state()
            .policy
            .get(PolicyInstanceId(bill))
            .unwrap()
            .clone()
    };
    assert_eq!(
        ballot_of(&e.state().politics, me, &inst(&e)),
        Ballot::Absent
    );
    assert_eq!(
        ballot_of(&voted.state().politics, me, &inst(&voted)),
        Ballot::Declared(true)
    );

    // Undeclared: absent from the tally, its record and its event.
    let (rec, warned) = until_voted(&mut e, bill);
    assert!(warned, "End turn named the vote the player would miss");
    assert!(rec.absent);
    assert_eq!(rec.player, None, "no ballot of theirs");
    assert_eq!(rec.yes + rec.no, seats - 1, "every other seat voted");
    assert!(rec.blocs.iter().map(|b| b.yes + b.no).sum::<u32>() == seats - 1);
    assert!(!rec.crossed.iter().any(|(id, _)| *id == me.0));
    // Of the votes cast (the base constitution's `counts`).
    let rule = DecisionRule::Majority;
    assert_eq!(
        rec.passed,
        mandate_sim::policy::passes(rule, rec.yes, rec.yes + rec.no)
    );
    if let Some((yes, no)) = decided(&e, bill).filter(|_| inst(&e).votes.len() == 1) {
        assert_eq!(
            (yes, no),
            (rec.yes, rec.no),
            "the event's tally is the record's"
        );
    }
    // The night's recap: absent, and never "you voted".
    let r = recap_view(&e, None).unwrap();
    let item = r
        .items
        .iter()
        .find(|i| i.vote.as_ref().is_some_and(|v| v.policy == bill))
        .expect("the vote is in the night's recap");
    let v = item.vote.as_ref().unwrap();
    assert_eq!(v.my_vote.as_deref(), Some("absent"));
    assert_eq!(item.group, "vote");
    assert_ne!(v.how, "yours");
    assert!(item.why.iter().any(|w| w.key == "recap-you-absent"));
    assert!(!item.why.iter().any(|w| w.key == "recap-you-voted"));
    assert_eq!(v.needed, Some((rec.yes + rec.no) / 2 + 1));
    // The bill's backing: an absent player did not vote for it.
    let since = backing::arrived(e.state(), e.content());
    assert_eq!(backing::backing(e.state(), since, &inst(&e)), None);

    // Declared: their ballot counts, as declared.
    let (rec, warned) = until_voted(&mut voted, bill);
    assert!(!warned, "a declared vote is no absence");
    assert!(!rec.absent);
    assert_eq!(rec.player, Some(true));
    assert_eq!(rec.yes + rec.no, seats);
    let r = recap_view(&voted, None).unwrap();
    let item = r
        .items
        .iter()
        .find(|i| i.vote.as_ref().is_some_and(|v| v.policy == bill))
        .unwrap();
    assert_eq!(item.vote.as_ref().unwrap().my_vote.as_deref(), Some("yes"));
    assert!(item.why.iter().any(|w| w.key == "recap-you-voted"));
    let p = inst(&voted);
    if matches!(p.status, PolicyStatus::Enacted | PolicyStatus::InEffect) {
        let since = backing::arrived(voted.state(), voted.content());
        assert_eq!(
            backing::backing(voted.state(), since, &p),
            Some(Backing::VotedFor)
        );
    }
    assert!(!body.is_empty());
}

/// The forecast counts the undeclared seat absent, as the vote will: the
/// player's row casts nothing, the chance it passes is the others' chances
/// tallied of the votes cast, and the card says so. Declared, the seat
/// counts at its word.
#[test]
fn the_forecast_counts_an_undeclared_seat_absent() {
    let mut e = world(&no_arcs(), 31);
    let (bill, _, seats) = others_bill(&mut e);
    in_chamber(&mut e);
    let card = |e: &Engine| {
        office_view(e)
            .unwrap()
            .bills
            .into_iter()
            .find(|b| b.id == bill)
            .unwrap()
    };
    let b = card(&e);
    assert!(b.whip_exact);
    assert!(b.player_absent);
    assert_eq!(b.counts, "cast");
    assert_eq!(b.seats, seats);
    let mine = b.whip.iter().find(|w| w.is_player).unwrap();
    assert_eq!(mine.settled.as_deref(), Some("absent"));
    assert_eq!(mine.lean, "absent");
    assert_eq!(mine.yes_probability, 0.0);
    let others: Vec<f64> = b
        .whip
        .iter()
        .filter(|w| !w.is_player)
        .map(|w| w.yes_probability)
        .collect();
    assert_eq!(others.len() as u32, seats - 1);
    assert_eq!(
        b.needed,
        (seats - 1) / 2 + 1,
        "a majority of the votes cast"
    );
    let pct = pass_chance(&others, DecisionRule::Majority, RuleBase::Cast, seats) * 100.0;
    assert_eq!(
        b.pass_pct,
        Some(mandate_core::math::round_half_away(pct) as u32)
    );
    let sum: f64 = others.iter().sum();
    assert!((b.expected_yes - sum).abs() < 1e-9);

    // Declared yes: the seat is a certain yes, and nobody is absent.
    e.apply(e.route(mandate_sim::actions::PlayerCommand::CastVote {
        policy: bill,
        vote: Vote::Yes,
    }))
    .unwrap();
    let b = card(&e);
    assert!(!b.player_absent);
    let mine = b.whip.iter().find(|w| w.is_player).unwrap();
    assert_eq!(mine.settled.as_deref(), Some("yes"));
    assert_eq!(mine.yes_probability, 1.0);
    assert_eq!(b.needed, seats / 2 + 1);
    let all: Vec<f64> = b.whip.iter().map(|w| w.yes_probability).collect();
    let pct = pass_chance(&all, DecisionRule::Majority, RuleBase::Cast, seats) * 100.0;
    assert_eq!(
        b.pass_pct,
        Some(mandate_core::math::round_half_away(pct) as u32)
    );
}

/// A declared abstention casts no ballot either: neither yes nor no.
#[test]
fn an_abstention_counts_neither_way() {
    let mut e = world(&no_arcs(), 31);
    let (bill, _, seats) = others_bill(&mut e);
    e.apply(e.route(mandate_sim::actions::PlayerCommand::CastVote {
        policy: bill,
        vote: Vote::Abstain,
    }))
    .unwrap();
    let (rec, warned) = until_voted(&mut e, bill);
    assert!(!warned);
    assert!(rec.absent);
    assert_eq!(rec.player, None);
    assert_eq!(rec.yes + rec.no, seats - 1);
    let r = recap_view(&e, None).unwrap();
    let item = r
        .items
        .iter()
        .find(|i| i.vote.as_ref().is_some_and(|v| v.policy == bill))
        .unwrap();
    assert_eq!(
        item.vote.as_ref().unwrap().my_vote.as_deref(),
        Some("abstain")
    );
    assert!(item.why.iter().any(|w| w.key == "recap-you-abstained"));
}

/// Walk to a place that gives the exact count (the chamber).
fn in_chamber(e: &mut Engine) {
    let c = e.content_arc();
    let home = kit::home(e);
    let chamber = e.state().world.municipalities[home.index()]
        .places
        .iter()
        .copied()
        .find(|p| {
            let place = &e.state().world.places[p.index()];
            place.is_open()
                && c.place_kind(place.kind.key()).is_some_and(|d| {
                    mandate_sim::places::kind_offers(
                        d,
                        mandate_sim::places::Offer::Service("whip_exact"),
                    )
                })
        })
        .expect("a place gives the exact count");
    e.apply(Command::Player(
        mandate_sim::actions::PlayerCommand::MoveTo {
            location: mandate_sim::places::Location::Place { place: chamber },
        },
    ))
    .unwrap();
}
