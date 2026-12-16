//! A silent signer is absent (owner, 2026-12-16, item 1; as with votes,
//! 2026-12-15: "If you don't vote you should just be absent").
//!
//! A player who holds the office that signs a bill (whatever office the
//! constitution's `sign` stage names) and declares nothing by the day is
//! absent: the bill goes on by the constitution's rule for an unsigned bill
//! (`StageDef::Sign::unsigned`): it becomes law, or dies in a pocket veto.
//! The bill shows they did not sign; the night's recap and its "Why?" say
//! they were absent. Before the day they can still sign or veto, and that
//! counts at its word.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::{ContentBundle, StageDef, Unsigned};
use mandate_protocol::{office_view, recap_view};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::events::EventKind;
use mandate_sim::policy::{
    Ballot, EndReason, PolicyInstanceId, PolicyStatus, VoteRecord, ballot_of,
};
use mandate_sim::politics::{self, Role, Vote};
use mandate_sim::world::Jurisdiction;
use mandate_sim::{Command, Engine};
use mandate_testkit::{no_arcs, world};
use std::sync::Arc;

/// The ordinance procedure's signature stage: its index and its rule for
/// an unsigned bill.
fn sign_stage(e: &Engine) -> (u8, Unsigned) {
    let c = e.content();
    c.constitutions
        .get(&e.state().meta.constitution)
        .unwrap()
        .tier(mandate_content::TierKey::Local)
        .unwrap()
        .procedure("ordinance")
        .unwrap()
        .stages
        .iter()
        .enumerate()
        .find_map(|(i, s)| match s {
            StageDef::Sign { unsigned, .. } => Some((i as u8, *unsigned)),
            StageDef::Vote { .. } => None,
        })
        .unwrap()
}

/// A world where the player holds the town's signing office and a
/// colleague's parks bill is before the council, every member declared for
/// it: the bill.
fn signer_world(content: &Arc<ContentBundle>, seed: u64) -> (Engine, u32) {
    let mut e = world(content, seed);
    let bill = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template: "policy.parks".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    let c = e.content_arc();
    let k = c
        .constitutions
        .get(&e.state().meta.constitution)
        .unwrap()
        .clone();
    e.setup(|s| {
        let me = s.player.as_ref().unwrap().politician;
        let town = Jurisdiction::town(s.player.as_ref().unwrap().home());
        // The player and the executive change posts (a lab setup): the
        // player signs, the old executive sits in the player's seat.
        let office = politics::executive_post(&k, town).unwrap();
        let exec = politics::executive_of(&s.politics, &k, town).unwrap();
        let seat = politics::post_held(&s.politics, &s.world, me).unwrap();
        politics::seat_holder(&mut s.politics, &s.world, office, me);
        politics::seat_holder(&mut s.politics, &s.world, seat, exec);
        s.politics.get_mut(me).unwrap().role = Role::from(office);
        s.politics.get_mut(exec).unwrap().role = Role::from(seat);
        // A colleague's bill, the council for it.
        let members = politics::legislature_of(&s.politics, &k, town).to_vec();
        s.policy.instances[bill as usize].sponsor = Some(members[0]);
        for m in members {
            s.politics.declared_votes.insert((m.0, bill), 1);
        }
    });
    (e, bill)
}

/// Ends turns until the bill's signature stage is held: its record.
fn until_signed(e: &mut Engine, bill: u32) -> VoteRecord {
    let (stage, _) = sign_stage(e);
    for _ in 0..12 {
        e.apply(Command::EndTurn).unwrap();
        let p = e.state().policy.get(PolicyInstanceId(bill)).unwrap();
        if let Some(v) = p.votes.iter().find(|v| v.stage == stage) {
            return v.clone();
        }
        assert_eq!(
            p.status,
            PolicyStatus::UnderConsideration,
            "the council passed it: {:?}",
            p.votes
        );
    }
    panic!("the bill never came to its signature");
}

fn inst(e: &Engine, bill: u32) -> mandate_sim::policy::PolicyInstance {
    e.state()
        .policy
        .get(PolicyInstanceId(bill))
        .unwrap()
        .clone()
}

fn card(e: &Engine, bill: u32) -> mandate_protocol::office::BillView {
    office_view(e)
        .unwrap()
        .bills
        .into_iter()
        .find(|b| b.id == bill)
        .unwrap()
}

#[test]
fn a_silent_signer_is_absent_and_the_bill_becomes_law_unsigned() {
    let (mut e, bill) = signer_world(&no_arcs(), 31);
    let me = e.state().player.as_ref().unwrap().politician;
    let (_, rule) = sign_stage(&e);
    assert_eq!(rule, Unsigned::BecomesLaw, "the base constitution's rule");
    assert_eq!(
        ballot_of(&e.state().politics, me, &inst(&e, bill)),
        Ballot::Absent
    );
    // The bill says so before the day: the player signs it, has not, and
    // what becomes of it unsigned; they can still sign or veto.
    let b = card(&e, bill);
    assert!(b.player_signs);
    assert!(b.can_vote, "they can still sign or veto");
    assert_eq!(b.signer_absent.as_deref(), Some("becomes_law"));
    assert_eq!(b.signer.as_ref().unwrap().lean, "absent");

    let rec = until_signed(&mut e, bill);
    assert!(rec.absent);
    assert_eq!((rec.yes, rec.no), (0, 0), "no signature, no veto");
    assert!(rec.passed && !rec.veto);
    let p = inst(&e, bill);
    assert!(matches!(
        p.status,
        PolicyStatus::Enacted | PolicyStatus::InEffect
    ));
    // The law carries the council's tally, not the signature's.
    let enacted = e.state().events.iter().find_map(|x| match x.kind {
        EventKind::PolicyEnacted {
            policy,
            yes,
            overrode_veto,
            ..
        } if policy == bill => Some((yes, overrode_veto)),
        _ => None,
    });
    let (yes, overrode) = enacted.expect("enacted");
    assert!(yes > 1 && !overrode);

    // The bill shows they did not sign.
    let b = card(&e, bill);
    let v = b.votes.last().unwrap();
    assert!(v.unsigned && v.absent && v.passed);
    assert!(b.signer_absent.is_none(), "decided");
    // The night's recap and its "Why?": absent.
    let r = recap_view(&e, None).unwrap();
    let item = r
        .items
        .iter()
        .find(|i| {
            i.vote
                .as_ref()
                .is_some_and(|v| v.policy == bill && v.stage_key.starts_with("stage-sign-"))
        })
        .expect("the signature is in the night's recap");
    assert_eq!(item.text.key, "recap-vote-unsigned");
    let v = item.vote.as_ref().unwrap();
    assert_eq!(v.my_vote.as_deref(), Some("absent"));
    assert_eq!(v.how, "unsigned");
    assert_eq!(item.group, "vote", "as the absent vote is grouped");
    assert!(item.why.iter().any(|w| w.key == "recap-you-absent-signer"));
    assert!(!item.why.iter().any(|w| w.key.starts_with("recap-how-")));
}

#[test]
fn a_declared_signature_or_veto_counts_at_its_word() {
    for (vote, signs) in [(Vote::Yes, true), (Vote::No, false)] {
        let (mut e, bill) = signer_world(&no_arcs(), 31);
        e.apply(e.route(PlayerCommand::CastVote { policy: bill, vote }))
            .unwrap();
        let b = card(&e, bill);
        assert!(b.signer_absent.is_none());
        assert_eq!(
            b.signer.as_ref().unwrap().lean,
            if signs { "sign" } else { "veto" }
        );
        let rec = until_signed(&mut e, bill);
        assert!(!rec.absent);
        if signs {
            assert!(rec.passed && !rec.veto && (rec.yes, rec.no) == (1, 0));
        } else {
            // Vetoed: the council's override tally, or the veto alone.
            assert!(rec.veto, "{rec:?}");
        }
        let b = card(&e, bill);
        assert!(!b.votes.iter().any(|v| v.unsigned));
    }
}

/// A constitution whose rule for an unsigned bill is a pocket veto: the
/// bill dies, with no override.
#[test]
fn under_a_pocket_veto_an_unsigned_bill_dies() {
    let mut c = (*no_arcs()).clone();
    for k in c.constitutions.values_mut() {
        for t in &mut k.tiers {
            for p in &mut t.procedures {
                for s in &mut p.stages {
                    if let StageDef::Sign { unsigned, .. } = s {
                        *unsigned = Unsigned::PocketVeto;
                    }
                }
            }
        }
    }
    let (mut e, bill) = signer_world(&Arc::new(c), 31);
    assert_eq!(card(&e, bill).signer_absent.as_deref(), Some("pocket_veto"));
    let rec = until_signed(&mut e, bill);
    assert!(rec.absent && !rec.passed && rec.veto);
    let p = inst(&e, bill);
    assert_eq!(p.status, PolicyStatus::Ended);
    assert_eq!(p.end_reason, Some(EndReason::Vetoed));
    assert_eq!(p.votes.len(), 2, "no override was tried: {:?}", p.votes);
    let r = recap_view(&e, None).unwrap();
    let item = r
        .items
        .iter()
        .find(|i| {
            i.vote
                .as_ref()
                .is_some_and(|v| v.policy == bill && v.how == "unsigned")
        })
        .unwrap();
    assert_eq!(item.text.key, "recap-vote-pocket-veto");
    assert!(item.why.iter().any(|w| w.key == "recap-you-absent-signer"));
    let b = card(&e, bill);
    let v = b.votes.last().unwrap();
    assert!(v.unsigned && !v.passed);
}

/// Another holder of the office still decides by their lean: only the
/// player's silence is absence.
#[test]
fn an_npc_signer_is_never_absent() {
    let mut e = world(&no_arcs(), 31);
    let bill = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template: "policy.parks".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    let c = e.content_arc();
    let k = c
        .constitutions
        .get(&e.state().meta.constitution)
        .unwrap()
        .clone();
    e.setup(|s| {
        let town = Jurisdiction::town(s.player.as_ref().unwrap().home());
        for m in politics::legislature_of(&s.politics, &k, town).to_vec() {
            s.politics.declared_votes.insert((m.0, bill), 1);
        }
    });
    assert!(!card(&e, bill).player_signs);
    let rec = until_signed(&mut e, bill);
    assert!(!rec.absent);
    assert!(rec.yes + rec.no >= 1);
}
