//! Money missing from the accounts (STAGED_ARCS §8 item 7, `fiscal.audit`).
//!
//! Money goes missing quietly from a treasury's accounts (a keyed monthly
//! draw, rare): a real loss, booked as the administration's spending, so
//! the cash, the debt and the fiscal ladder carry it like any other bill
//! (DEC-115). Someone signed for it: a holder of a post whose powers reach
//! the accounts (the constitution's, by power; never the player). Whether
//! they took it or it was lost to an error is decided as it goes missing:
//! a theft is a hidden fact about them (DEC-030, DEC-034), which the
//! narrative records with its fate (`Effect::Hide`); an error leaves none.
//! Nothing about the case is news until it is found: by the audit as the
//! budget year turns, or sooner by an inquiry someone calls
//! (`Effect::Inquiry`). An inquiry reports some weeks later what it found:
//! the money taken (the fact comes out, `Effect::Surface`) or an error.
//! Where an inquiry named a thief, part of the money can be recovered
//! (`TreasuryAct::Recover`).
//!
//! Finance writes its own domain only: the fact and its airing are
//! requests to the narrative and the media. Every draw is keyed (the
//! treasury, the month, the case), so nothing shifts a stream.

use super::*;
use crate::events::{EventId, EventLog};
use crate::politics::PoliticianId;
use crate::spine::{Causes, Link};
use crate::world::Jurisdiction;
use mandate_content::CaseFinding;
use mandate_core::math::PortableFloat;
use mandate_core::{SimDate, Stream};

const KEY_MISSING: u64 = 0xA0D1;
const KEY_SIZE: u64 = 0xA0D2;
const KEY_SIGNER: u64 = 0xA0D3;
const KEY_THEFT: u64 = 0xA0D4;
const KEY_INQUIRY: u64 = 0xA0D5;
const KEY_OUTSIDE: u64 = 0xA0D6;

/// Cases kept, at most (the oldest go first).
pub const CASES_CAP: usize = 24;

/// Money missing from one jurisdiction's accounts: a case.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shortfall {
    pub id: u32,
    pub at: Jurisdiction,
    /// What went missing.
    pub amount: Money,
    /// Its share of the treasury's yearly budget when it went.
    pub share: f64,
    /// The day it went missing.
    pub missing: SimDate,
    /// The day the audit, or an inquiry, found it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<SimDate>,
    /// Whoever signed for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed: Option<PoliticianId>,
    /// The day an inquiry was called, and the day it reports.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inquiry: Option<SimDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reports: Option<SimDate>,
    /// What the inquiry found (`None` until it reports).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finding: Option<CaseFinding>,
    /// Part of it was recovered from the thief.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recovered: bool,
    /// The case's latest event (the next one continues it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<EventId>,
}

impl Shortfall {
    /// Open: it went missing within `open_days`.
    pub fn open(&self, today: SimDate, open_days: u32) -> bool {
        self.missing.days_until(today) <= open_days
    }
}

/// The latest open case in a jurisdiction's accounts.
pub fn case_at<'a>(
    fin: &'a FinanceState,
    content: &mandate_content::ContentBundle,
    at: Jurisdiction,
    today: SimDate,
) -> Option<&'a Shortfall> {
    let days = content.economy.fiscal.audit.open_days;
    fin.cases
        .iter()
        .rev()
        .find(|c| c.at == at && c.open(today, days))
}

/// The latest event of a case found in a jurisdiction whose money went
/// missing within the year: a treasury's news names it among its causes
/// (the loss is part of the year's books; a case nobody has found is not).
pub fn found_within_year(fin: &FinanceState, at: Jurisdiction, today: SimDate) -> Option<EventId> {
    fin.cases
        .iter()
        .rev()
        .find(|c| {
            c.at == at
                && c.found.is_some()
                && c.missing.days_until(today) <= mandate_core::time::DAYS_PER_YEAR
        })
        .and_then(|c| c.event)
}

/// The hidden fact a theft left about whoever signed for a case (one of
/// the audit's act's kind about them, made since it went missing).
pub fn theft_fact<'a>(
    n: &'a crate::narrative::NarrativeState,
    content: &mandate_content::ContentBundle,
    case: &Shortfall,
) -> Option<&'a crate::narrative::HiddenFact> {
    let kind = &content
        .media
        .npc_acts
        .get(&content.economy.fiscal.audit.act)?
        .hidden
        .kind;
    let who = case.signed?;
    n.hidden
        .iter()
        .rev()
        .find(|h| h.subject == Some(who) && &h.kind == kind && h.date >= case.missing)
}

fn keyed(seed: u64, parts: &[u64]) -> mandate_core::SimRng {
    mandate_core::rng::keyed(seed, Stream::Economy, parts)
}

/// A jurisdiction's key for draws: its tier and index.
fn at_key(at: Jurisdiction) -> [u64; 2] {
    match at {
        Jurisdiction::Municipality { id } => [0, u64::from(id.0)],
        Jurisdiction::Region { id } => [1, u64::from(id.0)],
        Jurisdiction::Nation => [2, 0],
    }
}

/// Every treasury's jurisdiction.
fn all_at(fin: &FinanceState) -> Vec<Jurisdiction> {
    (0..fin.local.len())
        .map(|i| Jurisdiction::town(crate::world::MunicipalityId(i as u32)))
        .chain((0..fin.regional.len()).map(|i| Jurisdiction::Region {
            id: crate::world::RegionId(i as u32),
        }))
        .chain(fin.national.iter().map(|_| Jurisdiction::Nation))
        .collect()
}

/// Who signs for a jurisdiction's accounts: the holders of a post there
/// whose powers list the first of `signers` someone other than the player
/// holds, in the order the constitution's bodies and offices list them.
pub fn signers(r: &Reads<'_>, at: Jurisdiction) -> Vec<PoliticianId> {
    let Some(c) = r.content.constitutions.get(&r.meta.constitution) else {
        return Vec::new();
    };
    let pol = r.politics();
    let me = r.player.map(|p| p.politician);
    let officials = crate::politics::officials_at(pol, at);
    for power in &r.content.economy.fiscal.audit.signers {
        let mut v: Vec<PoliticianId> = Vec::new();
        for id in &officials {
            if Some(*id) != me
                && !v.contains(id)
                && crate::politics::holds_power_at(pol, c, *id, *power, at)
            {
                v.push(*id);
            }
        }
        if !v.is_empty() {
            return v;
        }
    }
    Vec::new()
}

/// What a case is when it goes missing: how much, who signed for it, and
/// whether they took it. Keyed by the jurisdiction and the day, so a lab
/// that plants one (`plant`) and the month's draw agree.
struct Made {
    amount: Money,
    share: f64,
    signed: Option<PoliticianId>,
    theft: bool,
}

fn make(r: &Reads<'_>, t: &Treasury, at: Jurisdiction, theft: Option<bool>) -> Option<Made> {
    let a = &r.content.economy.fiscal.audit;
    let seed = r.meta.seed;
    let [k0, k1] = at_key(at);
    let day = u64::from(r.date.0);
    let u = keyed(seed, &[KEY_SIZE, k0, k1, day]).next_f64();
    let share = a.size[0] + (a.size[1] - a.size[0]) * u;
    let amount = t.budget_total().scale(share);
    if amount.0 <= 0 {
        return None;
    }
    let who = signers(r, at);
    let signed = (!who.is_empty()).then(|| {
        let i = keyed(seed, &[KEY_SIGNER, k0, k1, day]).below(who.len() as u64) as usize;
        who[i]
    });
    let theft = match (theft, signed) {
        (_, None) => false,
        (Some(x), Some(_)) => x,
        (None, Some(p)) => {
            let integrity = r.politics().get(p).map_or(0.5, |x| f64::from(x.integrity));
            let chance =
                a.theft * mandate_core::math::pow((1.0 - integrity).pmax(0.0), a.integrity_power);
            keyed(seed, &[KEY_THEFT, k0, k1, day]).chance(chance)
        }
    };
    Some(Made {
        amount,
        share,
        signed,
        theft,
    })
}

/// Book a case that went missing today: the loss is the administration's
/// spending (the books and the ladder carry it), and a theft is a request
/// for its hidden fact. Returns the case and the request, if any.
fn book(
    fin: &mut FinanceState,
    r: &Reads<'_>,
    at: Jurisdiction,
    m: Made,
) -> Option<(u32, Option<(crate::scheduler::Effect, Cause)>)> {
    let t = ladder::treasury_mut(fin, at)?;
    t.spend(Category::Administration, m.amount);
    let id = fin.next_case;
    fin.next_case += 1;
    fin.cases.push(Shortfall {
        id,
        at,
        amount: m.amount,
        share: m.share,
        missing: r.date,
        found: None,
        signed: m.signed,
        inquiry: None,
        reports: None,
        finding: None,
        recovered: false,
        event: None,
    });
    if fin.cases.len() > CASES_CAP {
        fin.cases.remove(0);
    }
    let hide = match (m.theft, m.signed) {
        (true, Some(subject)) => Some((
            crate::scheduler::Effect::Hide {
                act: r.content.economy.fiscal.audit.act.clone(),
                subject,
            },
            crate::spine::actor(r.politics(), subject),
        )),
        _ => None,
    };
    Some((id, hide))
}

/// Monthly (with the month's accrual), in play: money may go missing from
/// each treasury with no case open, at a twelfth of `fiscal.audit.chance`.
pub(super) fn monthly(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let a = &r.content.economy.fiscal.audit;
    // Not in the history before play: a theft's fact is recorded only in
    // play (as NPCs' own acts are), and a case from the history would read
    // as an error for want of one.
    if a.chance <= 0.0 || r.calendar.phase == crate::state::GamePhase::BurnIn {
        return;
    }
    let day = u64::from(r.date.0);
    for at in all_at(fin) {
        if case_at(fin, r.content, at, r.date).is_some() {
            continue;
        }
        let [k0, k1] = at_key(at);
        if !keyed(r.meta.seed, &[KEY_MISSING, k0, k1, day]).chance(a.chance / 12.0) {
            continue;
        }
        let Some(t) = treasury(fin, at) else { continue };
        let Some(m) = make(r, t, at, None) else {
            continue;
        };
        if let Some((_, Some((effect, cause)))) = book(fin, r, at, m) {
            out.effects.push(effect, cause);
        }
    }
}

/// The share as the events give it: whole per cent, at least 1.
pub fn pct_of(share: f64) -> u32 {
    (mandate_core::math::round_half_away((share * 100.0).pmax(0.0)) as u32).max(1)
}

/// A case's news, as a treasury's event (`FiscalNews`), continuing the
/// case's own latest event.
fn record(
    fin: &mut FinanceState,
    events: &mut EventLog,
    date: SimDate,
    case: u32,
    what: FiscalNews,
    cause: Cause,
) -> Option<EventId> {
    let i = fin.cases.iter().position(|c| c.id == case)?;
    let (at, share, prior) = {
        let c = &fin.cases[i];
        (c.at, c.share, c.event)
    };
    let t = treasury(fin, at)?;
    let mut kind = ladder::news(t, at, what, t.strain.step);
    if let EventKind::Fiscal { size_pct, .. } = &mut kind {
        *size_pct = pct_of(share);
    }
    let ev = events.record(
        date,
        kind,
        Causes::from(cause).and_event(prior, Link::Continues),
    );
    fin.cases[i].event = Some(ev);
    Some(ev)
}

/// As the budget year turns, the audit finds what went missing in the
/// year and was not found sooner.
pub(super) fn year_close(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let unfound: Vec<u32> = fin
        .cases
        .iter()
        .filter(|c| c.found.is_none())
        .map(|c| c.id)
        .collect();
    for id in unfound {
        if let Some(c) = fin.cases.iter_mut().find(|c| c.id == id) {
            c.found = Some(r.date);
        }
        record(
            fin,
            out.events,
            r.date,
            id,
            FiscalNews::Missing,
            Cause::Process(Process::Budget),
        );
    }
}

/// Call an inquiry into a jurisdiction's open case (`Effect::Inquiry`):
/// it finds the case now if the audit has not, and reports
/// `fiscal.audit.inquiry_days` later. Nothing where no case is open, or
/// an inquiry is called already. Finance's own change: the applier, and
/// the commands that ask for it outside the scheduler.
pub fn inquire(
    fin: &mut FinanceState,
    events: &mut EventLog,
    content: &mandate_content::ContentBundle,
    seed: u64,
    today: SimDate,
    at: Jurisdiction,
    cause: Cause,
) -> Option<u32> {
    let a = &content.economy.fiscal.audit;
    let id = case_at(fin, content, at, today)
        .filter(|c| c.inquiry.is_none())?
        .id;
    let [lo, hi] = a.inquiry_days;
    let days = lo + keyed(seed, &[KEY_INQUIRY, u64::from(id)]).below(u64::from(hi - lo) + 1) as u32;
    let c = fin.cases.iter_mut().find(|c| c.id == id)?;
    let unfound = c.found.is_none();
    c.found.get_or_insert(today);
    c.inquiry = Some(today);
    c.reports = Some(today.add_days(days.max(1)));
    if unfound {
        record(fin, events, today, id, FiscalNews::Missing, cause);
    }
    record(fin, events, today, id, FiscalNews::Inquiry, cause);
    Some(id)
}

/// Finance domain, weekly (with the media's week, so a theft found comes
/// out the same day): outside the player's focus, a case found and left
/// `fiscal.audit.outside_inquiry` days gets its inquiry (the
/// jurisdiction's own people call it: no arc tells the case there); then
/// inquiries whose day has come report what they found. A theft's hidden
/// fact comes out (`Effect::Surface`).
pub fn weekly(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    if let Some([lo, hi]) = r.content.economy.fiscal.audit.outside_inquiry {
        let focus: Vec<Jurisdiction> = r.player.map(|p| p.focus()).unwrap_or_default();
        let left: Vec<(u32, Jurisdiction)> = fin
            .cases
            .iter()
            .filter(|c| c.inquiry.is_none() && !focus.contains(&c.at))
            .filter_map(|c| {
                let wait = lo
                    + keyed(r.meta.seed, &[KEY_OUTSIDE, u64::from(c.id)])
                        .below(u64::from(hi - lo) + 1) as u32;
                c.found
                    .is_some_and(|f| f.add_days(wait) <= r.date)
                    .then_some((c.id, c.at))
            })
            .collect();
        for (id, at) in left {
            // `inquire` acts on the jurisdiction's latest open case: this one,
            // one case being open at a time.
            if case_at(fin, r.content, at, r.date).is_some_and(|c| c.id == id) {
                inquire(
                    fin,
                    out.events,
                    r.content,
                    r.meta.seed,
                    r.date,
                    at,
                    Cause::Process(Process::Budget),
                );
            }
        }
    }
    let due: Vec<u32> = fin
        .cases
        .iter()
        .filter(|c| c.finding.is_none() && c.reports.is_some_and(|d| d <= r.date))
        .map(|c| c.id)
        .collect();
    for id in due {
        let Some(c) = fin.cases.iter().find(|c| c.id == id) else {
            continue;
        };
        let fact = theft_fact(r.narrative(), r.content, c).map(|h| h.id);
        let finding = if fact.is_some() {
            CaseFinding::Theft
        } else {
            CaseFinding::Error
        };
        if let Some(c) = fin.cases.iter_mut().find(|c| c.id == id) {
            c.finding = Some(finding);
        }
        let news = match finding {
            CaseFinding::Theft => FiscalNews::Taken,
            _ => FiscalNews::Error,
        };
        let ev = record(
            fin,
            out.events,
            r.date,
            id,
            news,
            Cause::Process(Process::Budget),
        );
        if let (Some(hidden), Some(ev)) = (fact, ev) {
            out.effects.push(
                crate::scheduler::Effect::Surface { hidden, by: None },
                Cause::caused_by(ev),
            );
        }
    }
}

/// Recover part of what a named thief took (`TreasuryAct::Recover`):
/// `fiscal.audit.recovered` of the latest case an inquiry found taken,
/// once. Returns the share of the budget recovered.
pub(super) fn recover(
    fin: &mut FinanceState,
    content: &mandate_content::ContentBundle,
    today: SimDate,
    at: Jurisdiction,
) -> Option<(u32, f64)> {
    let a = &content.economy.fiscal.audit;
    let id = case_at(fin, content, at, today)
        .filter(|c| c.finding == Some(CaseFinding::Theft) && !c.recovered)?
        .id;
    let c = fin.cases.iter_mut().find(|c| c.id == id)?;
    c.recovered = true;
    let back = c.amount.scale(a.recovered);
    let share = c.share * a.recovered;
    let t = ladder::treasury_mut(fin, at)?;
    t.cash += back;
    Some((id, share))
}

/// The lab plants a case (a cause the grader and tests can plant, as a
/// disaster or a closure): money goes missing from a jurisdiction's
/// accounts today, as the month's draw would have it, and `theft` forces
/// whether it was taken (`None`: the draw decides). Whole-state: the
/// hidden fact is recorded at once. Returns the case's id.
pub fn plant(
    state: &mut crate::State,
    content: &mandate_content::ContentBundle,
    at: Jurisdiction,
    theft: Option<bool>,
) -> Option<u32> {
    let (made, hide) = {
        let r = Reads::of_state(state, content);
        let t = treasury(&state.finance, at)?;
        let m = make(&r, t, at, theft)?;
        let subject = m.signed.filter(|_| m.theft);
        (m, subject)
    };
    let mut fin = state.finance.clone();
    let (id, _) = book(&mut fin, &Reads::of_state(state, content), at, made)?;
    state.finance = fin;
    if let Some(subject) = hide
        && let Some(def) = content
            .media
            .npc_acts
            .get(&content.economy.fiscal.audit.act)
    {
        let cause = crate::spine::actor(&state.politics, subject);
        crate::media::hide(state, content, &def.hidden, subject, Vec::new(), cause);
    }
    Some(id)
}
