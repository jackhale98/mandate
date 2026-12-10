//! Playtest fixes 1 (the iPhone playtest of December 2026):
//!
//! - bug 1, one calendar: every countdown counts from the day the bar shows
//!   (the day played, DEC-114), and a deadline settled as this turn ends
//!   reads "this turn" (0 days left), shown on the day played, never on a
//!   date the bar has already passed;
//! - bug 5, a dilemma's line that cuts both ways is listed once, as mixed,
//!   never under both gains and costs.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::*;
use mandate_sim::Engine;
use mandate_sim::narrative::{Actor, CastEntry, Decision, DecisionId, DecisionStatus, Weight};
use mandate_testkit as kit;

const SEED: u64 = 31;

/// A pending decision injected for the test, due `days` after the turn
/// begins.
fn inject(e: &mut Engine, template: &str, cast: Vec<CastEntry>, days: u32) -> DecisionId {
    let mut id = DecisionId(0);
    let template = template.to_string();
    e.setup(|st| {
        id = st.narrative.decision_ids.alloc();
        let date = st.calendar.date;
        st.narrative.decisions.push(Decision {
            arc: None,
            id,
            template,
            weight: Weight::Significant,
            cast,
            reasons: Vec::new(),
            facts: Vec::new(),
            opened: date,
            deadline: date.add_days(days),
            chapter: 0,
            relevance: 1.0,
            goal: None,
            place: None,
            status: DecisionStatus::Pending,
            resolution: None,
            about: None,
        });
    });
    id
}

fn two_people(e: &Engine, roles: [&str; 2]) -> Vec<CastEntry> {
    let me = kit::me(e);
    e.state()
        .politics
        .politicians
        .iter()
        .filter(|p| p.character != me)
        .take(2)
        .zip(roles)
        .map(|(p, role)| CastEntry {
            role: role.into(),
            actor: Actor::Person { id: p.character },
        })
        .collect()
}

fn view_of(e: &Engine, id: DecisionId) -> DecisionView {
    let d = e
        .state()
        .narrative
        .decisions
        .iter()
        .find(|d| d.id == id)
        .unwrap()
        .clone();
    decision_view(e, &d).unwrap()
}

#[test]
fn a_deadline_this_turn_reads_this_turn_on_the_day_the_bar_shows() {
    let c = kit::only(&["arc.budget_round"]);
    let mut e = kit::world(&c, SEED);
    let turn = e.turn_days();
    let people = two_people(&e, ["proposer", "member"]);
    // Due on the turn's last day, on the first day of the next, and a week
    // into the turn after.
    let last = inject(&mut e, "dilemma.budget_hole", people.clone(), turn - 1);
    let next = inject(&mut e, "dilemma.budget_hole", people.clone(), turn);
    let later = inject(&mut e, "dilemma.budget_hole", people, turn + 7);
    let bar = overview(&e).day;
    let start = e.state().calendar.date;
    for id in [last, next] {
        let v = view_of(&e, id);
        assert_eq!(v.days_left, 0, "settled as this turn ends");
        assert_eq!(v.deadline, bar, "shown on the day the bar shows");
    }
    // Further off: counted from the day the bar shows, never from the
    // turn's first day, and never before the bar.
    let v = view_of(&e, later);
    let due = start.add_days(turn + 7);
    assert_eq!(v.deadline, DateView::of(due));
    assert_eq!(v.days_left, bar.day_number.abs_diff(due.0));
    assert!(v.deadline.day_number > bar.day_number);
    // One End turn later the first two are settled, and the third is still
    // in the future of the new bar.
    kit::end_turn(&mut e);
    let v = view_of(&e, later);
    let bar = overview(&e).day;
    if v.status == "pending" {
        assert!(v.days_left == 0 || v.deadline.day_number > bar.day_number);
    }
}

#[test]
fn a_line_that_cuts_both_ways_is_listed_once() {
    let c = kit::only(&["arc.water"]);
    let mut e = kit::world(&c, SEED);
    let people = two_people(&e, ["doctor", "manager"]);
    let id = inject(&mut e, "dilemma.water_inspection", people, 21);
    let v = view_of(&e, id);
    let inspect = v.options.iter().find(|o| o.id == "inspect").unwrap();
    assert!(
        !inspect.mixed.is_empty(),
        "the inspection is a mixed line: {inspect:?}"
    );
    for o in &v.options {
        for l in &o.gains {
            assert!(!o.costs.contains(l), "{} under both: {l:?}", o.id);
        }
        for l in &o.mixed {
            assert!(!o.costs.contains(l) && !o.gains.contains(l), "{l:?}");
        }
    }
}
