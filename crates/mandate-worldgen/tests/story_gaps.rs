#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Two gaps in a term's stories (story gaps, 2026-12-02; STAGED_ARCS
//! corrections 36 and 37):
//!
//! - **a favour is called in**: the creditor brings a measure of their own
//!   before the body (the reminder's `bring` move, `table`), one a yes
//!   would cost the player, and calls the favour in on it, or on any bill
//!   they take up (one of anyone's that their values lean for), not only
//!   one they sponsor: most creditors hold no post and sponsor nothing.
//!   With both off (the control) the same worlds' favours wait out their
//!   reminder;
//! - **a quiet place gets an opportunity**: an `opportunity` arc whose
//!   `raise` holds is never raised by the weekly step; it waits until the
//!   place has had no story for `director.quiet_arc_turns` turns, and the
//!   director brings it there (`arc_opportunity`).
//!
//! Both play the term probe's small worlds (`term_pacing`), each begun on
//! its draft's best opening and played by the engaged stand-in. A world
//! that moves is chosen again by what the test needs.

use mandate_content::{Condition, ContentBundle};
use mandate_sim::Engine;
use mandate_sim::arcs::audition::{self, Params};
use mandate_sim::arcs::opening::{self, OpeningChoice};
use mandate_sim::events::EventKind;
use mandate_sim::standin::{self, Career, Kind};
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{pack, world};
use std::sync::Arc;

/// The probe's worlds these tests play (seeds 1 to 12 in `term_pacing`).
const PROBE: std::ops::RangeInclusive<u64> = 1..=8;
/// The probe's worlds, with the world `tests/seeds.json` names for a
/// favour called in on a bill its creditor took up
/// (`favour_called_on_a_bill_taken_up`): which world holds one moves with
/// the draft's best opening (it moved when the crises became arcs,
/// STAGED_ARCS A6).
fn seeds() -> Vec<u64> {
    let mut s: Vec<u64> = PROBE.collect();
    let named = mandate_seeds::seed("favour_called_on_a_bill_taken_up");
    if !s.contains(&named) {
        s.push(named);
    }
    s
}
/// A term: 104 fortnightly turns.
const TURNS: u32 = 104;

/// The world begun on its draft's best opening.
fn begun(c: &Arc<ContentBundle>, seed: u64) -> Engine {
    let base = world(c, seed);
    let d = audition::audition(base.state(), c, Params::for_state(base.state())).unwrap();
    let a = d.offered().next().expect("an opening");
    let choice = OpeningChoice {
        months_ahead: d.months_ahead,
        town: a.candidate.town.0,
        template: a.candidate.template.clone(),
    };
    let mut e = base;
    opening::open(&mut e, &choice).unwrap();
    e
}

/// What the favours at home came to over a term: how many reached the
/// turn (`called_in`), how many of those were called on a bill the
/// creditor did not sponsor, and every exit.
#[derive(Debug, Default)]
struct Favours {
    called: u32,
    taken_up: u32,
    exits: Vec<String>,
}

fn favours(c: &Arc<ContentBundle>, seed: u64) -> Favours {
    let mut e = begun(c, seed);
    let home = Jurisdiction::town(mandate_sim::player::home(e.state()).unwrap());
    let mut career = Career::new(Kind::Engaged);
    let mut out = Favours::default();
    let mut seen: Vec<u32> = Vec::new();
    for _ in 0..TURNS {
        if standin::step(&mut e, &mut career) == standin::Stepped::Over {
            break;
        }
        let st = e.state();
        let me = st
            .player
            .as_ref()
            .and_then(|p| st.politics.get(p.politician))
            .map(|p| p.character);
        for r in st.arcs.at(home).filter(|r| r.template == "arc.favour_debt") {
            if r.stage != "called_in" || seen.contains(&r.id.0) {
                continue;
            }
            seen.push(r.id.0);
            let creditor = r.person("creditor");
            let bill = st
                .politics
                .characters
                .favours
                .iter()
                .find(|f| Some(f.debtor) == me && Some(f.creditor) == creditor)
                .and_then(|f| f.called);
            let sponsored = bill
                .and_then(|b| st.policy.instances.get(b as usize))
                .and_then(|b| b.sponsor)
                .and_then(|s| st.politics.get(s))
                .is_some_and(|s| Some(s.character) == creditor);
            assert!(bill.is_some(), "seed {seed}: a call names no bill");
            if !sponsored {
                out.taken_up += 1;
            }
        }
    }
    out.exits = e
        .state()
        .arcs
        .past
        .iter()
        .filter(|p| p.at == home && p.template == "arc.favour_debt")
        .map(|p| p.exit.clone())
        .collect();
    // Runs that reached the turn, ended or live.
    let st = e.state();
    let turned = |t: Option<&mandate_sim::arcs::ArcTurn>| t.is_some_and(|t| t.stage == "called_in");
    out.called = st
        .arcs
        .past
        .iter()
        .filter(|p| p.at == home && p.template == "arc.favour_debt" && turned(p.turn.as_ref()))
        .count() as u32
        + st.arcs
            .at(home)
            .filter(|r| r.template == "arc.favour_debt" && turned(r.turn.as_ref()))
            .count() as u32;
    out
}

/// The pack as it was before the mechanism (the control): the call read
/// from the creditor's own bills only (`bill_costs` without `taken_up`),
/// and no measure brought (the reminder's `bring` move removed).
fn sponsored_only(mut b: ContentBundle) -> ContentBundle {
    fn off(cs: &mut [Condition]) {
        for c in cs {
            if let Condition::BillCosts { taken_up, .. } = c {
                *taken_up = false;
            }
        }
    }
    let a = b
        .arcs
        .iter_mut()
        .find(|a| a.id == "arc.favour_debt")
        .unwrap();
    off(&mut a.facts);
    for s in a.stages.iter_mut() {
        for e in s.next.iter_mut() {
            off(&mut e.when);
        }
        s.beats.retain(|x| x.id != "bring");
    }
    b
}

#[test]
fn a_creditor_brings_the_call_and_calls_the_favour_in() {
    let on = Arc::new(pack());
    let off = Arc::new(sponsored_only(pack()));
    let (mut with, mut without) = (Favours::default(), Favours::default());
    for seed in seeds() {
        let a = favours(&on, seed);
        let b = favours(&off, seed);
        println!("seed {seed}: on {a:?}; off {b:?}");
        with.called += a.called;
        with.taken_up += a.taken_up;
        with.exits.extend(a.exits);
        without.called += b.called;
        without.taken_up += b.taken_up;
        without.exits.extend(b.exits);
    }
    assert!(
        with.called > 0 && with.taken_up > 0,
        "no favour was called in on a bill the creditor took up: {with:?}"
    );
    assert!(
        without.taken_up == 0 && without.called < with.called,
        "with the mechanism off, favours still reached their turn: {without:?} (on: {with:?})"
    );
    assert!(
        with.exits.iter().any(|x| x != "settled"),
        "every favour still waited out its reminder: {with:?}"
    );
}

#[test]
fn a_quiet_home_is_brought_an_opportunity() {
    let c = Arc::new(pack());
    let def = c.arc("arc.streets").expect("the streets in the pack");
    assert!(def.opportunity, "the streets is an opportunity");
    let mut brought = 0;
    for seed in PROBE {
        let mut e = begun(&c, seed);
        let home = Jurisdiction::town(mandate_sim::player::home(e.state()).unwrap());
        let mut career = Career::new(Kind::Engaged);
        let mut quiet = 0u32;
        let turns = u32::from(c.director.quiet_arc_turns);
        for _ in 0..TURNS {
            let from = e.state().calendar.date;
            // An NPC's scheme (E4) runs beside the stories, out of sight:
            // it neither fills the place nor breaks its quiet (2026-12-08).
            let told = |t: &str| c.arc(t).is_none_or(|d| d.scheme.is_none());
            let busy_before = e.state().arcs.at(home).any(|r| told(&r.template));
            if standin::step(&mut e, &mut career) == standin::Stepped::Over {
                break;
            }
            let st = e.state();
            let raised: Vec<(u32, String)> = st
                .events
                .iter()
                .filter(|ev| ev.date > from)
                .filter_map(|ev| match &ev.kind {
                    EventKind::ArcRaised { arc, template, at } if *at == home => {
                        Some((*arc, template.clone()))
                    }
                    _ => None,
                })
                .collect();
            for (_, t) in raised.iter().filter(|(_, t)| t == "arc.streets") {
                // Never raised beside another story, nor before the place
                // had been quiet for the director's turns.
                assert!(
                    !busy_before,
                    "seed {seed}: {t} raised while another story ran at home"
                );
                assert!(
                    quiet >= turns.saturating_sub(1),
                    "seed {seed}: {t} raised after {quiet} quiet turns"
                );
                let logged = st.events.iter().any(|ev| {
                    ev.date > from
                        && matches!(&ev.kind, EventKind::DirectorIntervention { lever, .. } if lever == "arc_opportunity")
                });
                assert!(logged, "seed {seed}: the arrival was not logged");
                brought += 1;
            }
            let raised_told = raised.iter().any(|(_, t)| told(t));
            if !st.arcs.at(home).any(|r| told(&r.template)) && !raised_told {
                quiet += 1;
            } else {
                quiet = 0;
            }
        }
    }
    assert!(brought > 0, "no quiet home was brought the streets");
}
