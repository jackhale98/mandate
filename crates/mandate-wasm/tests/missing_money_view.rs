//! The missing money, the rest (M6 checklist "Follow-ups of built work";
//! `progress/2026-12-01-missing-money.md`, "Open"): the case is in the
//! town's finance view once found (the town's panel and the budget papers),
//! with "Why?" on its latest event; a treasury's news names a case found
//! within the year among its causes, so "Why?" on the town's fiscal step
//! reaches the missing money; and outside the player's focus, where no arc
//! tells the case, the jurisdiction's own people call an inquiry some weeks
//! after the find (in the focus it is the player's to answer).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::CaseFinding;
use mandate_protocol::{FinanceCaseView, municipality_view, why_view};
use mandate_sim::Engine;
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::finance::{FiscalNews, audit};
use mandate_sim::spine::{Cause, Link, Process};
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_testkit::{self as kit, no_arcs, world};

/// A small world whose home town has a signer who is not the player.
const SEED: u64 = 3;

fn plant(e: &mut Engine, at: Jurisdiction, theft: bool) -> Option<u32> {
    let c = e.content_arc();
    let mut id = None;
    e.setup(|st| id = audit::plant(st, &c, at, Some(theft)));
    id
}

fn case(e: &Engine, id: u32) -> audit::Shortfall {
    e.state()
        .finance
        .cases
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .unwrap()
}

/// The home town's case as its panel shows it.
fn shown(e: &Engine) -> Option<FinanceCaseView> {
    municipality_view(e, kit::home(e).0)
        .unwrap()
        .economy
        .unwrap()
        .case
}

/// Call an inquiry now (as an arc's `inquiry` effect does).
fn inquire(e: &mut Engine, at: Jurisdiction) {
    let c = e.content_arc();
    e.setup(|st| {
        let (today, seed) = (st.calendar.date, st.meta.seed);
        audit::inquire(
            &mut st.finance,
            &mut st.events,
            &c,
            seed,
            today,
            at,
            Cause::Process(Process::Budget),
        );
    });
}

#[test]
fn the_case_is_in_the_towns_finance_view_once_found_with_its_why() {
    let mut e = world(&no_arcs(), SEED);
    let at = kit::town(&e);
    let id = plant(&mut e, at, true).expect("a case at home");
    // Nobody knows yet: the panel says nothing.
    assert_eq!(shown(&e), None);
    inquire(&mut e, at);
    let c = case(&e, id);
    let v = shown(&e).expect("found by the inquiry");
    assert_eq!(v.stage, "inquiry");
    assert_eq!(v.size_pct, audit::pct_of(c.share));
    assert_eq!(v.found.day_number, c.found.unwrap().0);
    assert_eq!(v.reports.as_ref().unwrap().day_number, c.reports.unwrap().0);
    assert_eq!(v.event, c.event.map(|x| x.0));
    // "Why?" on it reaches the find.
    let why = why_view(&e, v.event.unwrap(), None).unwrap();
    assert!(
        why.chain
            .iter()
            .any(|s| s.text_key == "event-fiscal-missing")
    );
    // Whatever its stage, the panel shows the town's figures detailed or not:
    // the case is public record, as its news is.
    let detailed = municipality_view(&e, kit::home(&e).0)
        .unwrap()
        .economy
        .unwrap()
        .detailed;
    assert!(!detailed || shown(&e).is_some());
    // The inquiry reports: taken (a theft was planted).
    for _ in 0..12 {
        if case(&e, id).finding.is_some() {
            break;
        }
        kit::end_turn(&mut e);
    }
    assert_eq!(case(&e, id).finding, Some(CaseFinding::Theft));
    let v = shown(&e).unwrap();
    assert_eq!((v.stage.as_str(), v.reports), ("taken", None));
    assert_eq!(v.event, case(&e, id).event.map(|x| x.0));
    // Another town's case is not this town's.
    let other = (0..e.state().world.municipalities.len() as u32)
        .map(MunicipalityId)
        .find(|m| *m != kit::home(&e))
        .unwrap();
    let ov = municipality_view(&e, other.0).unwrap().economy.unwrap();
    assert_eq!(ov.case, None);
}

#[test]
fn a_fiscal_step_names_a_case_found_within_the_year_among_its_causes() {
    let mut e = world(&no_arcs(), SEED);
    let at = kit::town(&e);
    let id = plant(&mut e, at, false).expect("a case at home");
    inquire(&mut e, at);
    let found_event = case(&e, id).event.unwrap();
    // The books strained: the next month's ladder takes a step it has not
    // stood on since it was sound, and says so.
    let m = kit::home(&e).index();
    e.setup(|st| {
        let t = &mut st.finance.local[m];
        t.strain.cut = 0.05;
        t.strain.peak = mandate_sim::finance::Step::Sound;
    });
    let before = e.state().events.iter().map(|ev| ev.id).max().unwrap();
    let mut step = None;
    // The case's latest event as the step is taken (the inquiry may report
    // after it, continuing the case).
    let mut latest: EventId = found_event;
    for _ in 0..6 {
        latest = case(&e, id).event.unwrap();
        kit::end_turn(&mut e);
        step = e
            .state()
            .events
            .iter()
            .filter(|ev| ev.id > before)
            .find(|ev| {
                matches!(&ev.kind, EventKind::Fiscal { at: x, news: FiscalNews::Step, .. } if *x == at)
            })
            .map(|ev| (ev.id, ev.causes.clone()));
        if step.is_some() {
            break;
        }
    }
    let (ev, causes) = step.expect("the town's fiscal step");
    // It names the case's latest event as it was taken (the inquiry may
    // have reported earlier the same week).
    let named = causes.iter().find_map(|c| match c {
        Cause::Event(x, Link::Caused) => e.state().events.get(*x).filter(|x| {
            matches!(&x.kind, EventKind::Fiscal { at: y, news: FiscalNews::Missing | FiscalNews::Inquiry | FiscalNews::Error | FiscalNews::Taken, .. } if *y == at)
        }),
        _ => None,
    });
    let named = named.unwrap_or_else(|| panic!("{causes:?} names the case"));
    assert!(named.id >= latest, "{:?} before {latest:?}", named.id);
    assert_eq!(case(&e, id).event.map(|x| x >= named.id), Some(true));
    // "Why?" on the step reaches the money that went missing.
    let why = why_view(&e, ev.0, Some(6)).unwrap();
    assert!(
        why.chain
            .iter()
            .any(|s| s.id == found_event.0 || s.id == latest.0)
    );
    assert!(
        why.chain
            .iter()
            .any(|s| s.text_key == "event-fiscal-missing")
    );
}

#[test]
fn outside_the_focus_an_inquiry_is_called_after_the_find() {
    let mut e = world(&no_arcs(), SEED);
    let home = kit::town(&e);
    let [lo, hi] = e
        .content()
        .economy
        .fiscal
        .audit
        .outside_inquiry
        .expect("the base pack sets it");
    // A case at home and one in another town, both found today.
    let mine = plant(&mut e, home, false).expect("a case at home");
    let towns = e.state().world.municipalities.len() as u32;
    let (there, theirs) = (0..towns)
        .map(|m| Jurisdiction::town(MunicipalityId(m)))
        .filter(|j| *j != home)
        .find_map(|j| plant(&mut e, j, false).map(|id| (j, id)))
        .expect("a case in another town");
    e.setup(|st| {
        let today = st.calendar.date;
        for c in st.finance.cases.iter_mut() {
            c.found = Some(today);
        }
    });
    let found = e.state().calendar.date;
    // Not before `lo` days.
    while e.state().calendar.date.0 + 7 < found.0 + lo {
        kit::end_turn(&mut e);
        assert_eq!(case(&e, theirs).inquiry, None, "too soon");
    }
    // By `hi` days (and a week's grain), there; never at home.
    while e.state().calendar.date.0 < found.0 + hi + 7 {
        kit::end_turn(&mut e);
    }
    let c = case(&e, theirs);
    let called = c.inquiry.expect("an inquiry outside the focus");
    assert!(
        (lo..=hi + 7).contains(&found.days_until(called)),
        "{called:?}"
    );
    assert_eq!(c.at, there);
    assert_eq!(
        case(&e, mine).inquiry,
        None,
        "at home it is the player's to call"
    );
    let news = e
        .state()
        .events
        .iter()
        .filter(|ev| matches!(&ev.kind, EventKind::Fiscal { at, news: FiscalNews::Inquiry, .. } if *at == there))
        .count();
    assert_eq!(news, 1);
}
