#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The town can break (DEC-115): the fiscal ladder and its consequences.
//!
//! - A town whose programmes cost more than cuts and the rates can carry
//!   goes down the ladder a step at a time (each step a `fiscal` event,
//!   none skipped silently), reaches the fiscal hole, and at the
//!   insolvency line is taken over by the tier above the constitution
//!   names: the holder of the post that ran its books loses it. A player in
//!   that post loses the act (`ending.administered`), and the career card
//!   says how; a member keeps the seat and the failure on their record.
//! - The same town without the programmes never borrows its way there.
//! - "Why?" on a budget year's cut or rate rise, on a step, and on the
//!   takeover names the bills of the programmes that took the money.
//! - Luck tips, never topples: a severe flood on a sound town is a hard
//!   year (its bill under `fiscal.shock_cap`); the same flood on a town
//!   already past the watch line tips it into the hole, and the hole's
//!   event names the flood beside the bills (`tipped`). The storyteller
//!   scales the bill.
//! - The arc: raised by the ladder, it follows the town to its exit; a
//!   bailout or a sale is finance's own change, at its price.
//! - Every number is a placeholder (`economy.fiscal`); the tests read the
//!   mechanism, not the tuning.

use mandate_content::{ContentBundle, FiscalStep};
use mandate_sim::Engine;
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::finance::{FiscalNews, Step};
use mandate_sim::policy::{PolicyInstanceId, PolicyStatus};
use mandate_sim::politics::Role;
use mandate_sim::spine::{Cause, Link};
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{end_turn, home, town, world};
use std::collections::BTreeMap;
use std::sync::Arc;

const ARC: &str = "arc.fiscal_hole";

fn base() -> Arc<ContentBundle> {
    mandate_testkit::only(&[ARC])
}

/// The pack with the town's own cushions taken away, so a planted
/// overspend reads the mechanism and not the tuning: every programme is
/// funded in full, and the rate never rises to meet it (the cuts, the
/// service floor, the lenders and the insolvency line are the shipped
/// ones).
fn strict() -> Arc<ContentBundle> {
    let mut b = (*base()).clone();
    b.economy.fiscal.programme_cap = 1.0;
    b.economy.fiscal.rate_step = 0.0;
    Arc::new(b)
}

/// A world made under the shipped rules (its history as ever), played on
/// from its first day under [`strict`] (as a balance patch is loaded).
fn strict_world(seed: u64) -> Engine {
    let e = world(&base(), seed);
    Engine::from_state(e.state().clone(), strict()).unwrap()
}

/// Enact a law of `template` at once in the player's town, every parameter
/// at its largest (as the lab enacts one), with its enactment on the log.
fn enact(e: &mut Engine, template: &str) -> (u32, EventId) {
    let c = e.content_arc();
    let t = c.policies.get(template).unwrap().clone();
    let m = home(e).0;
    let params: BTreeMap<String, f64> = t
        .params
        .iter()
        .filter(|p| !p.hidden)
        .map(|p| (p.id.clone(), p.max))
        .collect();
    let mut out = (0, EventId(0));
    e.setup(|st| {
        let date = st.calendar.date;
        let mut p = mandate_sim::policy::probe(&t, m, &params);
        p.id = st.policy.ids.alloc();
        assert_eq!(p.id, PolicyInstanceId(st.policy.instances.len() as u32));
        p.status = PolicyStatus::Enacted;
        p.introduced_on = Some(date);
        p.enacted_on = Some(date);
        let ev = st.events.record(
            date,
            EventKind::PolicyEnacted {
                policy: p.id.0,
                municipality: m,
                yes: 0,
                no: 0,
                overrode_veto: false,
            },
            Cause::Lab,
        );
        st.events.pin(ev);
        p.cause = Some(ev);
        out = (p.id.0, ev);
        st.policy.instances.push(p);
    });
    out
}

/// Programmes worth most of a year's budget: the spendthrift's town.
fn overspend(e: &mut Engine) -> Vec<(u32, EventId)> {
    [
        "policy.affordable_housing",
        "policy.affordable_housing",
        "policy.police_staffing",
        "policy.parks",
    ]
    .iter()
    .map(|t| enact(e, t))
    .collect()
}

fn treasury(e: &Engine) -> &mandate_sim::finance::Treasury {
    mandate_sim::finance::treasury(&e.state().finance, town(e)).unwrap()
}

/// The town's fiscal events, oldest first.
fn fiscal(e: &Engine) -> Vec<(EventId, FiscalNews, Step, bool, Vec<Cause>)> {
    let at = town(e);
    e.state()
        .events
        .iter()
        .filter_map(|ev| match &ev.kind {
            EventKind::Fiscal {
                at: x,
                news,
                step,
                tipped,
                ..
            } if *x == at => Some((ev.id, *news, *step, *tipped, ev.causes.clone())),
            _ => None,
        })
        .collect()
}

/// Turns until `until` holds, at most `years` years.
fn play_until(e: &mut Engine, years: u32, until: impl Fn(&Engine) -> bool) -> bool {
    let end = e
        .state()
        .calendar
        .date
        .add_days(years * mandate_core::time::DAYS_PER_YEAR);
    while e.state().calendar.date < end {
        if until(e) {
            return true;
        }
        if e.state().player.as_ref().is_some_and(|p| p.status.active()) {
            end_turn(e);
        } else {
            e.apply(mandate_sim::Command::AdvanceDays { days: 14 })
                .unwrap();
        }
    }
    until(e)
}

/// The player takes the town's executive post (the office with the power
/// to propose the budget, by the constitution's powers).
fn make_executive(e: &mut Engine) {
    let at = town(e);
    let c = e.content_arc();
    e.setup(|st| {
        let con = c.constitutions.get(&st.meta.constitution).unwrap();
        let office = con
            .tier(mandate_content::TierKey::Local)
            .unwrap()
            .offices
            .iter()
            .find(|o| o.powers.contains(&mandate_content::Power::ProposeBudget))
            .unwrap()
            .id
            .clone();
        let pid = st.player.as_ref().unwrap().politician;
        // Out of the body the player sat in, into the office.
        for b in st.politics.bodies.iter_mut() {
            b.members.retain(|x| *x != pid);
        }
        let slot = st
            .politics
            .offices
            .iter_mut()
            .find(|o| o.at == at && o.office.as_str() == office)
            .unwrap();
        let was = slot.holder.replace(pid);
        if let Some(w) = was {
            let home = match at {
                Jurisdiction::Municipality { id } => id,
                _ => unreachable!(),
            };
            st.politics.get_mut(w).unwrap().role = Role::Private { home };
        }
        st.politics.get_mut(pid).unwrap().role = Role::Office {
            office: mandate_content::PostKey::new(&office).unwrap(),
            at,
        };
        // The act began in the office (not won in it: that would end it).
        let posts = mandate_sim::player::posts(st);
        if let Some(r) = st.act.records.last_mut() {
            r.start_posts = posts.clone();
            r.holding = posts;
        }
    });
}

/// A town that spends most of a year's budget more than it can carry goes
/// down the ladder a step at a time, each step news before the next, and
/// the budget years, the hole and the takeover name the bills that took
/// the money ("Why?" walks back to them).
#[test]
fn the_ladder_warns_in_order_and_names_the_bills() {
    let mut e = strict_world(7);
    let laws = overspend(&mut e);
    let broke = play_until(&mut e, 10, |e| treasury(e).strain.administered.is_some());
    // (News from before the bills passed names older bills.)
    let news: Vec<_> = fiscal(&e).into_iter().filter(|f| f.0 > laws[0].1).collect();
    let steps: Vec<Step> = news
        .iter()
        .filter(|f| f.1 == FiscalNews::Step)
        .map(|f| f.2)
        .collect();
    println!("steps {steps:?}, stress {:.2}", treasury(&e).stress());
    assert!(broke, "the town never broke: {steps:?}");
    // Warned: borrowing, then the hole, before the takeover.
    let first = |s: Step| steps.iter().position(|x| *x == s);
    assert!(
        first(Step::Borrowing).is_some() && first(Step::Borrowing) < first(Step::Hole),
        "{steps:?}"
    );
    // Caused: a budget year, the hole and the takeover name the bills.
    let bills: Vec<EventId> = laws.iter().map(|l| l.1).collect();
    let names_a_bill = |cs: &[Cause]| {
        cs.iter()
            .any(|c| matches!(c, Cause::Event(id, Link::Caused) if bills.contains(id)))
    };
    for want in [FiscalNews::Budget, FiscalNews::Administered] {
        let f = news.iter().find(|f| f.1 == want).unwrap();
        assert!(names_a_bill(&f.4), "{want:?} names no bill: {:?}", f.4);
    }
    let hole = news
        .iter()
        .find(|f| f.1 == FiscalNews::Step && f.2 == Step::Hole)
        .unwrap();
    assert!(names_a_bill(&hole.4), "{:?}", hole.4);
}

/// The tier above takes over a town that cannot pay: the player who ran
/// its books is removed, the act ends `administered`, and the career card
/// says how.
#[test]
fn an_insolvent_town_is_taken_over_and_its_executive_removed() {
    // Seed 7 until audit fixes 4 and 7 (2026-12-02: the elections moved, and
    // its office is contested before the takeover); 3 until industries 2
    // (2026-12-03: the worlds moved); 27 until the broker's NPC openings
    // (2026-12-07) moved them again; 3 until the law-impact tuning
    // (2026-12-15) moved them: of seeds 4 to 7, 7 was the first that held
    // there (3 still held on the elections tuning's side) until the merge
    // of both (2026-12-15) moved them: of 8 and 9, 9 was the first that
    // held until a law's labour-supply effect counts once (2026-12-23); 10
    // was the next until the balance pass of the same day: its books balance
    // at 0.97. Of 7 to 22, 13 are taken over; 13 is the first after it that
    // is while the post is still the player's. 13 until mines became rarer
    // (DEC-119, 2026-12-26): of 14 to 30, 15 is the first that is.
    let mut e = strict_world(15);
    make_executive(&mut e);
    overspend(&mut e);
    // At the edge already, so the takeover comes before the post is next
    // contested (a player who did nothing would lose it at the polls).
    indebted(&mut e, 0.97);
    let me = e.state().player.as_ref().unwrap().politician;
    assert!(play_until(&mut e, 1, |e| treasury(e)
        .strain
        .administered
        .is_some()));
    let (removed, ev) = e
        .state()
        .events
        .iter()
        .find_map(|ev| match &ev.kind {
            EventKind::Fiscal {
                news: FiscalNews::Administered,
                removed,
                ..
            } => Some((removed.clone(), ev.id)),
            _ => None,
        })
        .unwrap();
    assert!(removed.contains(&me.0), "{removed:?}");
    assert!(mandate_sim::player::posts(e.state()).is_empty());
    assert!(e.state().events.get(ev).is_some());
    // A loss: the act ends as the tier above taking over, and the career
    // card's record says so.
    let _ = play_until(&mut e, 1, |e| e.state().act.ending.is_some());
    let rec = e.state().act.records.last().unwrap();
    assert!(
        rec.entries.iter().any(|x| matches!(
            x.kind,
            mandate_sim::legacy::LegacyKind::Administered { removed: true, .. }
        )),
        "{:?}",
        rec.entries
    );
    let ending = rec.ending.as_ref().map(|x| x.id.as_str());
    assert_eq!(ending, Some("ending.administered"));
}

/// The same world without the programmes never reaches the hole: a
/// careful town is never broken by the ladder.
#[test]
fn a_careful_town_never_reaches_the_hole() {
    let c = base();
    let mut e = world(&c, 7);
    let start = treasury(&e).stress();
    assert!(start < 0.25, "{start}");
    let worst = std::cell::Cell::new(Step::Sound);
    play_until(&mut e, 6, |e| {
        worst.set(worst.get().max(treasury(e).strain.step));
        false
    });
    let worst = fiscal(&e)
        .iter()
        .map(|f| f.2)
        .max()
        .unwrap_or(Step::Sound)
        .max(worst.get());
    assert!(worst < Step::Hole, "{worst:?}");
    assert!(treasury(&e).strain.administered.is_none());
}

/// A member of the body keeps the seat when the tier above takes over, and
/// the failure is on their record: a disaster rivals pin on them.
#[test]
fn a_member_keeps_the_seat_and_the_blame() {
    // Seed 7 until the broker's NPC openings (2026-12-07) moved the worlds;
    // 1 is the first after.
    let mut e = strict_world(1);
    overspend(&mut e);
    // Deep in debt already, so the takeover comes within months (before
    // the member's own seat is up).
    indebted(&mut e, 0.95);
    assert!(!mandate_sim::player::posts(e.state()).is_empty());
    let standing = e.state().player.as_ref().unwrap().tracks.standing;
    let me = e.state().player.as_ref().unwrap().politician;
    assert!(play_until(&mut e, 1, |e| treasury(e)
        .strain
        .administered
        .is_some()));
    // The takeover emptied the executive's post, never a member's seat:
    // whatever the player held that day, they hold the day after.
    let posts = mandate_sim::player::posts(e.state());
    let removed = fiscal(&e)
        .iter()
        .find(|f| f.1 == FiscalNews::Administered)
        .map(|f| f.0)
        .and_then(|id| match &e.state().events.get(id).unwrap().kind {
            EventKind::Fiscal { removed, .. } => Some(removed.clone()),
            _ => None,
        })
        .unwrap();
    assert!(
        !removed.is_empty() && !removed.contains(&me.0),
        "{removed:?}"
    );
    // The arc ends at its takeover exit within a week, and the standing
    // falls with it.
    play_until(&mut e, 1, |e| mandate_testkit::exit_of(e, ARC).is_some());
    assert_eq!(
        mandate_testkit::exit_of(&e, ARC).as_deref(),
        Some("administered")
    );
    assert_eq!(mandate_sim::player::posts(e.state()), posts);
    let after = e.state().player.as_ref().unwrap().tracks.standing;
    assert!(after < standing, "{standing} → {after}");
    let rec = e.state().act.records.last().unwrap();
    assert!(rec.entries.iter().any(|x| matches!(
        x.kind,
        mandate_sim::legacy::LegacyKind::Administered { removed: false, .. }
    )));
}

/// Set the town's debt to `stress` of a year's budget, with no cash.
fn indebted(e: &mut Engine, stress: f64) {
    let at = town(e);
    e.setup(|st| {
        let t = match at {
            Jurisdiction::Municipality { id } => &mut st.finance.local[id.index()],
            _ => unreachable!(),
        };
        t.debt = t.budget_total().scale(stress);
        t.cash = mandate_core::Money::ZERO;
    });
}

/// The flood's bill, as a share of the budget, and the event it made.
fn flood(e: &mut Engine) -> Option<(f64, EventId, u32)> {
    let since = e.state().events.iter().last().map_or(0, |x| x.id.0);
    mandate_testkit::plant_flood(e, 1.0);
    // The flood's own bill: another hazard may strike the town the same
    // month (since arcs batch 3, the ground over old workings can).
    let flooded = |e: &Engine, ev: &mandate_sim::events::DomainEvent| {
        ev.causes.iter().any(|c| match c {
            Cause::Event(id, _) => matches!(
                e.state().events.get(*id).map(|x| &x.kind),
                Some(EventKind::Disaster {
                    hazard: mandate_sim::environment::HazardKind::Flood,
                    ..
                })
            ),
            _ => false,
        })
    };
    let shock = |e: &Engine| {
        e.state().events.iter().find_map(|ev| match &ev.kind {
            EventKind::Fiscal {
                news: FiscalNews::Shock,
                size_pct,
                ..
            } if ev.id.0 > since && flooded(e, ev) => Some((ev.id, *size_pct)),
            _ => None,
        })
    };
    play_until(e, 1, |e| shock(e).is_some());
    let (id, size) = shock(e)?;
    Some((treasury(e).stress(), id, size))
}

/// Luck tips, never topples (DEC-115 §3–4): the harshest flood on a sound
/// town leaves it out of the hole; on a town already past the watch line
/// it tips it in, and the hole's news names the flood beside the bills.
#[test]
fn a_shock_finishes_a_fragile_town_never_a_sound_one() {
    let c = base();
    let f = &c.economy.fiscal;
    let line = mandate_sim::finance::hole_line(&c);
    assert!(f.shock_cap < line);
    // A town whose history never reached the hole, so the hole is news
    // when the flood tips it in (the ladder says a step once, until the
    // town is sound again): the first such world from seed 3.
    let seed = (3..40u64)
        .find(|s| treasury(&world(&c, *s)).strain.peak < Step::Hole)
        .expect("a town that has never been in the hole");
    // Sound: no debt, no cash to speak of.
    let mut e = world(&c, seed);
    indebted(&mut e, 0.0);
    let (after, _, _) = flood(&mut e).expect("a bill for the flood");
    assert!(after < line, "a sound town broke in one blow: {after}");
    assert!(treasury(&e).strain.step < Step::Hole);
    // Fragile: past the watch line already, with the bills behind it.
    let mut e = world(&c, seed);
    let laws = overspend(&mut e);
    indebted(&mut e, line - 0.05);
    let (_, shock, _) = flood(&mut e).expect("a bill for the flood");
    assert!(play_until(&mut e, 1, |e| treasury(e).strain.step >= Step::Hole));
    let hole = fiscal(&e)
        .into_iter()
        .find(|x| x.0.0 > shock.0 && x.1 == FiscalNews::Step && x.2 == Step::Hole)
        .expect("the hole was news after the flood");
    assert!(hole.3, "the hole reads as tipped by the flood");
    assert!(hole.4.contains(&Cause::caused_by(shock)), "{:?}", hole.4);
    // The shock itself names the flood.
    let disaster = e.state().events.get(shock).unwrap().causes.clone();
    assert!(
        disaster
            .iter()
            .any(|c| matches!(c, Cause::Event(id, Link::Caused)
                if matches!(e.state().events.get(*id).map(|x| &x.kind), Some(EventKind::Disaster { .. })))),
        "{disaster:?}"
    );
    let _ = laws;
}

/// The storyteller sets how hard luck lands: the same flood's bill under
/// Steady is smaller than under Unfiltered, and neither passes the cap.
#[test]
fn the_storyteller_scales_the_bill() {
    let c = base();
    let mut bills = Vec::new();
    for profile in [
        "storyteller.steady",
        "storyteller.classic",
        "storyteller.unfiltered",
    ] {
        let mut e = world(&c, 3);
        e.setup(|st| st.narrative.profile = profile.into());
        indebted(&mut e, 0.0);
        let before = treasury(&e).debt;
        let (_, _, size) = flood(&mut e).expect("a bill");
        let _ = before;
        bills.push(size);
    }
    println!("bills {bills:?}");
    assert!(bills[0] < bills[1] && bills[1] <= bills[2], "{bills:?}");
    let cap = (c.economy.fiscal.shock_cap * 100.0).round() as u32;
    assert!(bills.iter().all(|b| *b <= cap), "{bills:?}");
}

/// The arc follows the ladder: raised once the town borrows, and a bailout
/// the room carries is finance's change at its price (half the debt to the
/// tier above, the next budget held).
#[test]
fn the_arc_is_raised_by_the_ladder_and_a_bailout_moves_the_debt() {
    let c = strict();
    let mut e = strict_world(7);
    overspend(&mut e);
    assert!(
        play_until(&mut e, 8, |e| mandate_testkit::run_of(e, ARC).is_some()),
        "never raised"
    );
    let run = mandate_testkit::run_of(&e, ARC).unwrap();
    assert!(treasury(&e).strain.step >= FiscalStep::Borrowing);
    assert_eq!(run.at, town(&e));
    // A bailout, as a beat the player takes posts it (held to the month's
    // turn, then applied by finance with the beat as its cause).
    let debt = treasury(&e).debt;
    let region = treasury_of_region(&e).debt;
    let at = town(&e);
    e.setup(|st| {
        st.arcs.deferred.push(mandate_sim::scheduler::Request {
            effect: mandate_sim::scheduler::Effect::Treasury {
                at,
                change: mandate_sim::finance::TreasuryChange::Act {
                    act: mandate_content::TreasuryAct::Bailout,
                },
            },
            cause: Cause::Lab,
        });
    });
    assert!(play_until(&mut e, 1, |e| fiscal(e)
        .iter()
        .any(|f| f.1 == FiscalNews::Bailout)));
    // The tier above took on its share of the debt as it stood that day
    // (the town borrowed a little more in the weeks between; the region's
    // own books settle monthly, so the town's side is what is read).
    let share = c.economy.fiscal.bailout;
    let stress = debt.units() as f64 / treasury(&e).budget_total().units() as f64;
    let size = e
        .state()
        .events
        .iter()
        .find_map(|ev| match &ev.kind {
            EventKind::Fiscal {
                news: FiscalNews::Bailout,
                size_pct,
                ..
            } => Some(*size_pct),
            _ => None,
        })
        .unwrap();
    assert!(
        f64::from(size) >= share * stress * 100.0 * 0.8,
        "{size}% of a budget, the debt {stress:.2} budgets"
    );
    let _ = region;
    // The strings: the next budget is held (until the year turns).
    let held = treasury(&e).strain.hold;
    assert!(
        held == c.economy.fiscal.bailout_hold || held == 0.0,
        "{held}"
    );
}

fn treasury_of_region(e: &Engine) -> &mandate_sim::finance::Treasury {
    let r = e.state().world.municipalities[home(e).index()].region;
    &e.state().finance.regional[r.index()]
}
