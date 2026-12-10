//! The fiscal ladder (DEC-115): a treasury that pays for more than it takes
//! goes down it a step at a time, each step news the player can see and ask
//! "Why?" about: a law funded below its cost, the rates raised, services
//! cut, debt rising, lenders charging more, the fiscal hole, and at the end
//! the tier above taking it over. Every step but the last can be climbed
//! back at a price (a cut, a rate rise, an asset sold, a bailout with
//! strings: `Effect::Treasury` and the budget's own votes).
//!
//! Luck tips, never topples (§3): a disaster sends the struck town a bill
//! (`TreasuryChange::Shock`), scaled by the storyteller and never more than
//! `fiscal.shock_cap` of its budget, which validation keeps under the fiscal
//! hole's line. A shock can finish a town its spending made fragile; one
//! with reserves has a hard year.
//!
//! Finance writes its own domain only: the posts the tier above empties are
//! `Effect::Removal` requests (politics applies them).

use super::*;
use crate::spine::{Causes, Link, Thread};
use crate::world::{Jurisdiction, RegionId};
use mandate_content::{ContentBundle, FiscalParams, Indicator, TreasuryAct};
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;

/// What another domain asks of a treasury (`Effect::Treasury`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum TreasuryChange {
    /// A disaster's bill: `damage` is the share of the town's homes it
    /// damaged (after any wall).
    Shock { damage: f64 },
    /// A lever (DEC-115 §2), priced by `economy.fiscal`.
    Act { act: TreasuryAct },
}
mandate_core::internally_tagged!(TreasuryChange, "type");

/// The programmes of a town that take the most from its budget, costliest
/// first ([`CULPRITS`] at most): the bills "Why?" names.
pub(super) fn culprits_of(fin: &FinanceState, m: u32) -> Vec<u32> {
    let mut v: Vec<(f64, u32)> = fin
        .appropriations
        .iter()
        .filter(|(_, a)| a.municipality == m)
        .map(|(id, a)| (a.annual_cost * (1.0 - a.borrow_share), *id))
        .filter(|(c, _)| *c > 0.0)
        .collect();
    v.stable_sort_by(|a, b| b.0.pcmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().take(CULPRITS).map(|x| x.1).collect()
}

/// The fiscal hole's line: the crisis registry's `begin` for budget stress,
/// so the crisis and the ladder's step are one number.
pub fn hole_line(content: &ContentBundle) -> f64 {
    content
        .crises
        .iter()
        .find(|c| c.indicator == Indicator::BudgetStress)
        .map_or(f64::INFINITY, |c| c.begin)
}

/// A treasury's jurisdiction by its tier and index.
fn at_of(tier: TierKind, i: usize) -> Jurisdiction {
    match tier {
        TierKind::Local => Jurisdiction::town(crate::world::MunicipalityId(i as u32)),
        TierKind::Regional => Jurisdiction::Region {
            id: RegionId(i as u32),
        },
        TierKind::National => Jurisdiction::Nation,
    }
}

/// A jurisdiction's treasury, to change it.
pub(super) fn treasury_mut(fin: &mut FinanceState, at: Jurisdiction) -> Option<&mut Treasury> {
    match at {
        Jurisdiction::Municipality { id } => fin.local.get_mut(id.index()),
        Jurisdiction::Region { id } => fin.regional.get_mut(id.index()),
        Jurisdiction::Nation => fin.national.as_mut(),
    }
}

/// What lenders charge a treasury over its tier's own spread.
pub fn extra_spread(b: &mandate_content::BorrowingParams, t: &Treasury) -> f64 {
    let i = match t.tier {
        TierKind::Local => 0,
        TierKind::Regional => 1,
        TierKind::National => 2,
    };
    (spread(b, t) - b.spreads[i]).pmax(0.0)
}

/// The step a treasury stands on now: the highest whose reading holds.
pub fn step_of(
    fin: &FinanceState,
    t: &Treasury,
    at: Jurisdiction,
    content: &ContentBundle,
) -> Step {
    let e = &content.economy;
    let f = &e.fiscal;
    if t.strain.administered.is_some() {
        return Step::Administered;
    }
    let stress = t.stress();
    let rising = t.debt > t.last_year.debt || t.strain.gap > 0.0;
    if stress >= hole_line(content) {
        Step::Hole
    } else if extra_spread(&e.borrowing, t) >= f.lenders && t.debt.0 > 0 {
        Step::Lenders
    } else if stress >= f.watch && rising {
        Step::Borrowing
    } else if t.strain.cut > 0.0 {
        Step::ServicesCut
    } else if t.strain.rate_rise > 0.0 {
        Step::RatesUp
    } else if at.municipality().is_some_and(|m| {
        fin.appropriations
            .values()
            .any(|a| a.municipality == m.0 && a.funded_share < 0.995 && a.annual_cost > 0.0)
    }) {
        Step::Underfunded
    } else {
        Step::Sound
    }
}

fn pct(x: f64) -> u32 {
    mandate_core::math::round_half_away((x * 100.0).pmax(0.0)) as u32
}

/// What a treasury's news names as its causes: the bills of the programmes
/// that took the money, its last step, and a shock within the year.
fn causes(
    out: &Outs<'_>,
    t: &Treasury,
    base: Cause,
    today: mandate_core::SimDate,
    case: Option<crate::events::EventId>,
) -> Causes {
    let mut c = Causes::from(base).and_event(case, Link::Caused);
    for id in &t.strain.culprits {
        c = c.and_event(out.events.head(Thread::Bill(*id)), Link::Caused);
    }
    c = c.and_event(t.strain.event, Link::Continues);
    if let Some((shock, on, _)) = t.strain.shock
        && on.days_until(today) <= mandate_core::time::DAYS_PER_YEAR
    {
        c = c.and(Cause::caused_by(shock));
    }
    c
}

/// A shock within the year found the treasury already past the watch line:
/// luck finished what spending began.
fn tipped(t: &Treasury, f: &FiscalParams, today: mandate_core::SimDate) -> bool {
    t.strain.shock.is_some_and(|(_, on, before)| {
        on.days_until(today) <= mandate_core::time::DAYS_PER_YEAR && before >= f.watch
    })
}

/// A treasury's news, as an event (the shape every kind shares).
pub(super) fn news(t: &Treasury, at: Jurisdiction, news: FiscalNews, step: Step) -> EventKind {
    EventKind::Fiscal {
        at,
        news,
        step,
        debt_pct: pct(t.stress()),
        rate_pct: 0,
        cut_pct: 0,
        gap_pct: 0,
        size_pct: 0,
        tipped: false,
        removed: Vec::new(),
    }
}

/// The sub-national treasuries, by tier and index.
fn subnational(fin: &FinanceState) -> Vec<(TierKind, usize)> {
    (0..fin.local.len())
        .map(|i| (TierKind::Local, i))
        .chain((0..fin.regional.len()).map(|i| (TierKind::Regional, i)))
        .collect()
}

/// The year's news (as the budget year turns): what closing each
/// treasury's gap took, caused by the programmes that took the money.
pub(super) fn budget_news(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    for (tier, i) in subnational(fin) {
        let at = at_of(tier, i);
        let case = super::audit::found_within_year(fin, at, r.date);
        let Some(t) = treasury_mut(fin, at) else {
            continue;
        };
        let s = &t.strain;
        if s.rate_rise < 0.0005 && s.cut < 0.0005 && s.gap < 0.0005 {
            continue;
        }
        let mut kind = news(t, at, FiscalNews::Budget, t.strain.step);
        if let EventKind::Fiscal {
            rate_pct,
            cut_pct,
            gap_pct,
            ..
        } = &mut kind
        {
            *rate_pct = pct(t.strain.rate_rise).max(1);
            if t.strain.rate_rise < 0.0005 {
                *rate_pct = 0;
            }
            *cut_pct = pct(t.strain.cut);
            *gap_pct = pct(t.strain.gap);
        }
        let c = causes(out, t, Cause::Process(Process::Budget), r.date, case);
        let ev = out.events.record(r.date, kind, c);
        t.strain.event = Some(ev);
    }
}

/// Who holds a post at `at` whose constitution powers include `power`.
fn holders(r: &Reads<'_>, at: Jurisdiction, power: mandate_content::Power) -> Vec<u32> {
    let Some(c) = r.content.constitutions.get(&r.meta.constitution) else {
        return Vec::new();
    };
    let pol = r.politics();
    let mut out: Vec<u32> = Vec::new();
    for id in crate::politics::officials_at(pol, at) {
        if crate::politics::holds_power_at(pol, c, id, power, at) && !out.contains(&id.0) {
            out.push(id.0);
        }
    }
    out
}

/// The jurisdiction of the tier `by` above `at` (its region, its nation).
fn above(r: &Reads<'_>, at: Jurisdiction, by: mandate_content::TierKey) -> Option<Jurisdiction> {
    let mut j = at;
    for _ in 0..3 {
        j = j.parent(r.world)?;
        if j.tier() == by {
            return Some(j);
        }
    }
    None
}

/// Each sub-national treasury's step now, and its news when it reaches a
/// step it has not stood on since it was last sound; a treasury past
/// `fiscal.insolvent` is taken over by the tier above the constitution
/// names, and the holders of the post that ran its books lose it.
pub(super) fn ladder(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let f = &r.content.economy.fiscal;
    let constitution = r.content.constitutions.get(&r.meta.constitution);
    for (tier, i) in subnational(fin) {
        let at = at_of(tier, i);
        // An administrator stays until the debt is back under the watch
        // line; the town's own posts are filled again as ever.
        if let Some(t) = treasury_mut(fin, at)
            && t.strain.administered.is_some()
            && t.stress() < f.watch
        {
            t.strain.administered = None;
        }
        let Some(t) = super::treasury(fin, at) else {
            continue;
        };
        let mut step = step_of(fin, t, at, r.content);
        let insolvency = constitution
            .and_then(|c| c.tier(at.tier()))
            .and_then(|x| x.insolvency.as_ref());
        if step != Step::Administered
            && t.stress() >= f.insolvent
            && let Some(def) = insolvency
            && let Some(up) = above(r, at, def.by)
        {
            administer(fin, r, out, at, up, def.removes);
            step = Step::Administered;
        }
        let today = r.date;
        let case = super::audit::found_within_year(fin, at, today);
        let Some(t) = treasury_mut(fin, at) else {
            continue;
        };
        if step > t.strain.peak && step != Step::Administered {
            let mut kind = news(t, at, FiscalNews::Step, step);
            if let EventKind::Fiscal { tipped: x, .. } = &mut kind {
                *x = step >= Step::Hole && tipped(t, f, today);
            }
            let c = causes(out, t, Cause::Process(Process::Budget), today, case);
            let ev = out.events.record(today, kind, c);
            if step >= Step::Hole {
                out.events.pin(ev);
            }
            t.strain.event = Some(ev);
        }
        settle_peak(&mut t.strain, step, today, f.recover_days);
        t.strain.step = step;
    }
}

/// The worst step since the treasury was last sound, after a month at
/// `step` (DEC-115, amended 2026-12-09: a second fall is news). Sound
/// clears it; a step at or past it is the new worst. A better step starts
/// (or continues) a recovery: held `recover_days` (0: never), the worst is
/// set back to the worst step stood on during it, and a recovery that goes
/// on below that starts again today. Moving within the same step changes
/// nothing.
pub(super) fn settle_peak(
    s: &mut Strain,
    step: Step,
    today: mandate_core::SimDate,
    recover_days: u32,
) {
    if step == Step::Sound {
        s.peak = Step::Sound;
        s.better = None;
        return;
    }
    if step >= s.peak {
        s.peak = step;
        s.better = None;
        return;
    }
    let (since, worst) = match s.better {
        Some((since, worst)) => (since, worst.max(step)),
        None => (today, step),
    };
    if recover_days > 0 && since <= today && since.days_until(today) >= recover_days {
        s.peak = worst;
        s.better = (step < worst).then_some((today, step));
    } else {
        s.better = Some((since, worst));
    }
}

/// The tier above takes a treasury over (DEC-115): it takes on
/// `fiscal.administered_debt` of the debt, holds the budget, and the
/// holders of posts with the power the constitution names lose them.
fn administer(
    fin: &mut FinanceState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    at: Jurisdiction,
    up: Jurisdiction,
    removes: mandate_content::Power,
) {
    let f = &r.content.economy.fiscal;
    let removed = holders(r, at, removes);
    let case = super::audit::found_within_year(fin, at, r.date);
    let Some(t) = treasury_mut(fin, at) else {
        return;
    };
    let moved = t.debt.scale(f.administered_debt);
    let mut kind = news(t, at, FiscalNews::Administered, Step::Administered);
    if let EventKind::Fiscal {
        size_pct,
        tipped: x,
        removed: who,
        ..
    } = &mut kind
    {
        *size_pct = pct(moved.units() as f64 / (t.budget_total().units() as f64).pmax(1.0));
        *x = tipped(t, f, r.date);
        *who = removed.clone();
    }
    let c = causes(out, t, Cause::Process(Process::Budget), r.date, case);
    let ev = out.events.record(r.date, kind, c);
    out.events.pin(ev);
    t.debt -= moved;
    t.strain.administered = Some(r.date);
    t.strain.event = Some(ev);
    t.strain.peak = Step::Administered;
    if let Some(p) = treasury_mut(fin, up) {
        p.debt += moved;
    }
    for p in removed {
        out.effects.push(
            crate::scheduler::Effect::Removal {
                politician: crate::politics::PoliticianId(p),
                barred: false,
            },
            Cause::caused_by(ev),
        );
    }
}

/// Apply a change another domain asked for (`Effect::Treasury`), at its
/// price, with its cause.
pub(super) fn change(
    fin: &mut FinanceState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    at: Jurisdiction,
    what: TreasuryChange,
    cause: Cause,
) {
    let f = &r.content.economy.fiscal;
    let scale = r
        .narrative()
        .profile(r.content)
        .map_or(1.0, |p| p.shock_scale)
        .pmax(0.0);
    let up = at.parent(r.world);
    let Some(t) = treasury_mut(fin, at) else {
        return;
    };
    let budget = t.budget_total();
    let share_of = |m: Money| m.units() as f64 / (budget.units() as f64).pmax(1.0);
    let step = t.strain.step;
    match what {
        TreasuryChange::Shock { damage } => {
            let share = (f.shock_per_damage * damage.pmax(0.0) * scale).pmin(f.shock_cap);
            let bill = budget.scale(share);
            if bill.0 <= 0 {
                return;
            }
            let before = t.stress();
            t.spend(Category::Infrastructure, bill);
            let mut kind = news(t, at, FiscalNews::Shock, step);
            if let EventKind::Fiscal {
                size_pct,
                tipped: x,
                ..
            } = &mut kind
            {
                *size_pct = pct(share);
                *x = before >= f.watch;
            }
            let ev = out.events.record(r.date, kind, cause);
            t.strain.shock = Some((ev, r.date, before));
        }
        TreasuryChange::Act {
            act: TreasuryAct::Sale,
        } => {
            let price = budget.scale(f.sale);
            let pay = price.min(t.debt).max(Money::ZERO);
            t.debt -= pay;
            t.cash += price - pay;
            let mut kind = news(t, at, FiscalNews::Sale, step);
            if let EventKind::Fiscal { size_pct, .. } = &mut kind {
                *size_pct = pct(share_of(price));
            }
            let ev = out.events.record(r.date, kind, cause);
            t.strain.event = Some(ev);
        }
        TreasuryChange::Act {
            act: TreasuryAct::Bailout,
        } => {
            let Some(up) = up else { return };
            let moved = t.debt.scale(f.bailout);
            t.debt -= moved;
            t.strain.hold = f.bailout_hold;
            let mut kind = news(t, at, FiscalNews::Bailout, step);
            if let EventKind::Fiscal { size_pct, .. } = &mut kind {
                *size_pct = pct(share_of(moved));
            }
            let ev = out.events.record(r.date, kind, cause);
            t.strain.event = Some(ev);
            if let Some(p) = treasury_mut(fin, up) {
                p.debt += moved;
            }
        }
        // The thief an inquiry named pays part of it back (`audit`).
        TreasuryChange::Act {
            act: TreasuryAct::Recover,
        } => {
            if let Some((case, share)) = super::audit::recover(fin, r.content, r.date, at) {
                let Some(t) = treasury(fin, at) else { return };
                let mut kind = news(t, at, FiscalNews::Recovered, step);
                if let EventKind::Fiscal { size_pct, .. } = &mut kind {
                    *size_pct = pct(share).max(1);
                }
                let prior = fin
                    .cases
                    .iter()
                    .find(|c| c.id == case)
                    .and_then(|c| c.event);
                let ev = out.events.record(
                    r.date,
                    kind,
                    Causes::from(cause).and_event(prior, Link::Continues),
                );
                if let Some(c) = fin.cases.iter_mut().find(|c| c.id == case) {
                    c.event = Some(ev);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mandate_core::SimDate;

    /// The steps announced over a run of months (a step is news when it is
    /// past the worst since, as `ladder` reads it).
    fn announced(months: &[Step], recover_days: u32) -> Vec<(usize, Step)> {
        let mut s = Strain::default();
        let mut out = Vec::new();
        for (i, step) in months.iter().enumerate() {
            if *step > s.peak && *step != Step::Administered {
                out.push((i, *step));
            }
            settle_peak(&mut s, *step, SimDate(i as u32 * 30), recover_days);
            s.step = *step;
        }
        out
    }

    #[test]
    fn a_second_fall_after_a_year_at_a_better_step_is_news() {
        let mut months = vec![Step::ServicesCut, Step::Borrowing, Step::Hole];
        // Climbed back to borrowing and held there a year and more.
        months.extend(std::iter::repeat_n(Step::Borrowing, 14));
        months.push(Step::Hole);
        let got = announced(&months, 365);
        assert_eq!(
            got,
            vec![
                (0, Step::ServicesCut),
                (1, Step::Borrowing),
                (2, Step::Hole),
                (17, Step::Hole)
            ]
        );
        // Without re-arming (0), the second fall is silent, as before.
        assert_eq!(announced(&months, 0).len(), 3);
    }

    #[test]
    fn a_short_recovery_or_moving_within_a_step_is_not_news() {
        // Back to borrowing for half a year, then the hole again: silent.
        let mut months = vec![Step::Hole];
        months.extend(std::iter::repeat_n(Step::Borrowing, 6));
        months.push(Step::Hole);
        assert_eq!(announced(&months, 365), vec![(0, Step::Hole)]);
        // Standing on one step for years announces it once.
        let months = vec![Step::Borrowing; 40];
        assert_eq!(announced(&months, 365), vec![(0, Step::Borrowing)]);
    }

    #[test]
    fn the_worst_step_of_the_recovery_is_kept_and_sound_clears_all() {
        // From the hole, a year between borrowing and cut: re-armed at
        // borrowing, so lenders (worse) is news and borrowing is not.
        let mut months = vec![Step::Hole];
        for i in 0..14 {
            months.push(if i % 2 == 0 {
                Step::ServicesCut
            } else {
                Step::Borrowing
            });
        }
        months.push(Step::Borrowing);
        months.push(Step::Lenders);
        let got = announced(&months, 365);
        assert_eq!(got, vec![(0, Step::Hole), (16, Step::Lenders)]);
        // Sound clears the worst at once, whatever the time.
        let months = vec![Step::Hole, Step::Sound, Step::ServicesCut];
        assert_eq!(
            announced(&months, 365),
            vec![(0, Step::Hole), (2, Step::ServicesCut)]
        );
    }
}
