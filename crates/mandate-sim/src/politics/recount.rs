//! The recount (STAGED_ARCS §8 item 11): a race decided inside the margin
//! the constitution's election law sets (`ElectionCalendarDef::recount`)
//! may have its ballots counted again, at the runner-up's request, within
//! `request_days`. Nothing here runs unless someone asks: a race nobody
//! contests keeps the count it was declared on, and no draw is taken.
//!
//! **The count-error model** (`politics.count`). The recount finds each
//! candidate's votes `V(1 + e)`, with `e` a keyed normal draw (`error_sd`)
//! held within `error_max`; the law's margin is wider than `error_max`
//! (the validator holds it), so no result declared by more than the
//! margin could be reversed by a count, even if one were asked for. It
//! also finds ballots in dispute, `|N(0, doubtful_sd)|` of the votes cast
//! (at most `error_max` of them), more where the runner-up had scrutineers
//! there (× 1 + `scrutiny`). The draws are keyed on the world's seed, the
//! post and the day it was decided (`Stream::Elections`), never on when
//! the recount was asked or who watched it, so the same race always
//! recounts the same way.
//!
//! **The petition.** Within `petition_days` of the recount, the court
//! orders the race run again where the ballots in dispute are at least
//! the margin the recount found, and otherwise dismisses it. A re-run is
//! held `rerun_days` after the order: each candidate's share moves by a
//! keyed normal draw (`rerun_sd`) and fewer vote (`rerun_turnout`).
//!
//! A count or a re-run that changes the winner hands the post over: the
//! new winner holds it, and the one declared leaves office.

use super::elections::{RaceResult, Seat, calendar_for};
use super::{PoliticianId, PoliticsState};
use crate::events::EventKind;
use crate::scheduler::{Effect, Outs, Reads};
use crate::spine::{Cause, Process};
use crate::world::{Jurisdiction, MunicipalityId, World};
use mandate_content::{ConstitutionDef, CountParams, RecountRuleDef};
use mandate_core::math::PortableFloat;
use mandate_core::{SimDate, SimRng, Stream};
use serde::{Deserialize, Serialize};

/// A recount asked for, and what became of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recount {
    pub seat: Seat,
    /// The day the race was decided (its result's date).
    pub date: SimDate,
    /// The winner the count declared, and the runner-up.
    pub declared: PoliticianId,
    pub runner_up: PoliticianId,
    /// Their votes as the count declared them.
    pub as_declared: (u64, u64),
    pub asked: SimDate,
    /// The day the ballots are counted again.
    pub count_on: SimDate,
    /// The runner-up's scrutineers were at the count.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scrutiny: bool,
    /// Counted: the votes the recount found, per candidate in the result's
    /// order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counted: Vec<u64>,
    /// Ballots set aside in dispute at the recount.
    #[serde(default)]
    pub doubtful: u64,
    /// The recount reversed the declared result.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overturned: bool,
    /// The court's ruling on a petition: its day, and whether it ordered
    /// the race run again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruling: Option<(SimDate, bool)>,
    /// The re-run's day, once ordered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rerun_on: Option<SimDate>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rerun_held: bool,
}

/// Where a recount stands (the `recount` condition's `stage`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Asked,
    Counted,
    Dismissed,
    Ordered,
    Rerun,
}

impl Recount {
    pub fn stage(&self) -> Stage {
        match (self.counted.is_empty(), self.ruling, self.rerun_held) {
            (true, ..) => Stage::Asked,
            (false, _, true) => Stage::Rerun,
            (false, None, false) => Stage::Counted,
            (false, Some((_, false)), false) => Stage::Dismissed,
            (false, Some((_, true)), false) => Stage::Ordered,
        }
    }

    /// The declared winner's and the runner-up's votes at the recount.
    fn pair(&self, res: &RaceResult) -> Option<(u64, u64)> {
        let i = res
            .candidates
            .iter()
            .position(|c| c.politician == self.declared)?;
        let j = res
            .candidates
            .iter()
            .position(|c| c.politician == self.runner_up)?;
        Some((*self.counted.get(i)?, *self.counted.get(j)?))
    }

    /// The margin the recount found between the two, in votes.
    pub fn recounted_margin(&self, res: &RaceResult) -> Option<u64> {
        self.pair(res).map(|(a, b)| a.abs_diff(b))
    }

    /// The ballots in dispute are at least the margin the recount found:
    /// what the court reads.
    pub fn disputed(&self, res: &RaceResult) -> bool {
        self.recounted_margin(res)
            .is_some_and(|m| !self.counted.is_empty() && self.doubtful >= m)
    }
}

/// The recount rule for a post: its calendar's (DEC-098: the election law
/// is data).
pub fn rule_for(c: &ConstitutionDef, post: Seat) -> Option<&RecountRuleDef> {
    calendar_for(c, post).and_then(|(cal, _)| cal.recount.as_ref())
}

/// The declared margin of a result: the winner's share less the
/// runner-up's, with their places in the result.
pub fn margin(res: &RaceResult) -> Option<(f64, usize, usize)> {
    let w = res
        .candidates
        .iter()
        .position(|c| c.politician == res.winner)?;
    let r = res
        .candidates
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != w)
        .max_by(|a, b| a.1.votes.cmp(&b.1.votes).then(b.0.cmp(&a.0)))
        .map(|x| x.0)?;
    let total: u64 = res.candidates.iter().map(|c| c.votes).sum();
    if total == 0 {
        return None;
    }
    let m = (res.candidates[w].votes as f64 - res.candidates[r].votes as f64) / total as f64;
    Some((m, w, r))
}

/// A result inside the law's margin.
pub fn within(res: &RaceResult, rule: &RecountRuleDef) -> bool {
    margin(res).is_some_and(|(m, ..)| m < rule.margin)
}

/// The race at a jurisdiction that may still be recounted: decided inside
/// its rule's margin no more than `request_days` ago, the player not a
/// candidate, nothing asked yet; the narrowest first, then the latest,
/// then the post's order.
pub fn declared<'a>(
    pol: &'a PoliticsState,
    c: &ConstitutionDef,
    at: Jurisdiction,
    today: SimDate,
    player: Option<PoliticianId>,
) -> Option<&'a RaceResult> {
    pol.elections
        .results
        .iter()
        .filter(|res| res.seat.at() == at && res.date <= today)
        .filter(|res| {
            player.is_none_or(|p| res.candidates.iter().all(|c| c.politician != p))
                && !pol
                    .elections
                    .recounts
                    .iter()
                    .any(|x| x.seat == res.seat && x.date == res.date)
                && rule_for(c, res.seat).is_some_and(|rule| {
                    within(res, rule) && res.date.days_until(today) <= u32::from(rule.request_days)
                })
        })
        .min_by(|a, b| {
            let ma = margin(a).map_or(1.0, |x| x.0);
            let mb = margin(b).map_or(1.0, |x| x.0);
            ma.pcmp(&mb)
                .then(b.date.cmp(&a.date))
                .then(a.seat.cmp(&b.seat))
        })
}

/// The latest recount asked for at a jurisdiction, with its result.
pub fn latest(pol: &PoliticsState, at: Jurisdiction) -> Option<(&Recount, &RaceResult)> {
    pol.elections
        .recounts
        .iter()
        .rev()
        .filter(|x| x.seat.at() == at)
        .find_map(|x| {
            pol.elections
                .results
                .iter()
                .find(|r| r.seat == x.seat && r.date == x.date)
                .map(|r| (x, r))
        })
}

/// The two candidates a recount at a jurisdiction is between: the race
/// that may still be recounted, else the latest asked for.
pub fn contenders<'a>(
    pol: &'a PoliticsState,
    c: &ConstitutionDef,
    at: Jurisdiction,
    today: SimDate,
    player: Option<PoliticianId>,
) -> Option<(PoliticianId, PoliticianId, &'a RaceResult)> {
    if let Some(res) = declared(pol, c, at, today, player) {
        let (_, w, r) = margin(res)?;
        return Some((
            res.candidates[w].politician,
            res.candidates[r].politician,
            res,
        ));
    }
    latest(pol, at).map(|(x, res)| (x.declared, x.runner_up, res))
}

/// The keyed stream of a race's recount: the world's seed, the post and
/// the day it was decided, and what is drawn (`what`).
fn rng_for(seed: u64, seat: Seat, date: SimDate, what: u64) -> SimRng {
    // The post's constitution id, folded (FNV-1a): ids are stable data.
    let id = seat.id().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    mandate_core::rng::keyed(
        seed,
        Stream::Elections,
        &[
            0x5EC0,
            what,
            u64::from(date.0),
            u64::from(seat.at().raw()),
            seat.at().tier_index(),
            seat.constituency().map_or(0, |c| u64::from(c.0) + 1),
            id,
        ],
    )
}

/// The count-error model: each candidate's votes counted again, and the
/// ballots set aside in dispute (× 1 + `scrutiny` with scrutineers). The
/// draws do not depend on `scrutineers`.
pub fn count(
    votes: &[u64],
    p: &CountParams,
    scrutineers: bool,
    rng: &mut SimRng,
) -> (Vec<u64>, u64) {
    let max = p.error_max.pmax(0.0);
    let counted = votes
        .iter()
        .map(|v| {
            let e = rng.normal(0.0, p.error_sd.pmax(0.0)).clamp(-max, max);
            (*v as f64 * (1.0 + e)).round().pmax(0.0) as u64
        })
        .collect();
    let total: u64 = votes.iter().sum();
    let share = rng.normal(0.0, p.doubtful_sd.pmax(0.0)).abs().pmin(max);
    let watched = if scrutineers {
        1.0 + p.scrutiny.pmax(0.0)
    } else {
        1.0
    };
    let doubtful = (share * total as f64 * watched).round().pmax(0.0) as u64;
    (counted, doubtful)
}

/// The race run again: each share moved by a keyed draw, fewer voting.
pub fn rerun(shares: &[f64], turnout: u64, p: &CountParams, rng: &mut SimRng) -> Vec<u64> {
    let moved: Vec<f64> = shares
        .iter()
        .map(|s| (s + rng.normal(0.0, p.rerun_sd.pmax(0.0))).pmax(0.0))
        .collect();
    let sum: f64 = moved.iter().sum::<f64>().pmax(1e-9);
    let voters = turnout as f64 * p.rerun_turnout.clamp(0.0, 1.0);
    moved
        .iter()
        .map(|s| (s / sum * voters).round().pmax(0.0) as u64)
        .collect()
}

/// The candidate with the most votes (a tie keeps `keep`'s place first).
fn top(votes: &[u64], keep: usize) -> usize {
    let mut best = keep;
    for (i, v) in votes.iter().enumerate() {
        if *v > votes[best] {
            best = i;
        }
    }
    best
}

/// A result takes the votes counted: votes, shares and winner.
fn restate(res: &mut RaceResult, votes: &[u64], keep: usize) -> PoliticianId {
    let total: u64 = votes.iter().sum();
    for (c, v) in res.candidates.iter_mut().zip(votes) {
        c.votes = *v;
        c.share = if total > 0 {
            (*v as f64 / total as f64) as f32
        } else {
            0.0
        };
    }
    let w = top(votes, keep);
    res.winner = res.candidates[w].politician;
    res.winner
}

/// The post passes from `from` to `to`: `to` holds it (a first term), and
/// `from`, if they still hold it, leaves office.
fn hand_over(
    st: &mut PoliticsState,
    world: &World,
    date: SimDate,
    seat: Seat,
    from: PoliticianId,
    to: PoliticianId,
) {
    if from == to {
        return;
    }
    super::seat_holder(st, world, seat, to);
    super::elections::set_role(st, to, seat.into());
    if let Some(p) = st.get_mut(to) {
        p.terms_in_office = 1;
    }
    if let Some(p) = st.get_mut(from)
        && p.role.post() == Some(seat)
    {
        let home = MunicipalityId(p.municipality());
        p.leave_office(date, home);
    }
}

fn record(
    out: &mut Outs<'_>,
    date: SimDate,
    x: &Recount,
    stage: &str,
    winner: PoliticianId,
    cause: Cause,
) {
    out.events.record(
        date,
        EventKind::Recount {
            municipality: x.seat.at().raw(),
            post: x.seat,
            decided: x.date,
            stage: stage.into(),
            winner: winner.0,
        },
        cause,
    );
}

/// Ask for the race that may still be recounted at `at` to be counted
/// again: nothing outside the law's margin or days, or once asked.
pub fn ask(
    st: &mut PoliticsState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    at: Jurisdiction,
    cause: Cause,
) {
    let Some(c) = r.content.constitutions.get(&r.meta.constitution) else {
        return;
    };
    let player = r.player.map(|p| p.politician);
    let Some(res) = declared(st, c, at, r.date, player) else {
        return;
    };
    let (Some(rule), Some((_, w, ru))) = (rule_for(c, res.seat), margin(res)) else {
        return;
    };
    let x = Recount {
        seat: res.seat,
        date: res.date,
        declared: res.candidates[w].politician,
        runner_up: res.candidates[ru].politician,
        as_declared: (res.candidates[w].votes, res.candidates[ru].votes),
        asked: r.date,
        count_on: r.date.add_days(u32::from(rule.count_days.max(1))),
        scrutiny: false,
        counted: Vec::new(),
        doubtful: 0,
        overturned: false,
        ruling: None,
        rerun_on: None,
        rerun_held: false,
    };
    record(out, r.date, &x, "asked", x.declared, cause);
    st.elections.recounts.push(x);
}

/// Scrutineers at the recount asked for at `at` (nothing once counted).
pub fn watch(st: &mut PoliticsState, at: Jurisdiction) {
    if let Some(x) = st
        .elections
        .recounts
        .iter_mut()
        .rev()
        .find(|x| x.seat.at() == at)
        && x.counted.is_empty()
    {
        x.scrutiny = true;
    }
}

/// A petition against the latest recount at `at`, ruled at once by the
/// law: a re-run where the ballots in dispute are at least the margin the
/// recount found, else dismissed. Nothing before the count, once ruled,
/// or after `petition_days`.
pub fn petition(
    st: &mut PoliticsState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    at: Jurisdiction,
    cause: Cause,
) {
    let Some(c) = r.content.constitutions.get(&r.meta.constitution) else {
        return;
    };
    let Some(i) = st
        .elections
        .recounts
        .iter()
        .rposition(|x| x.seat.at() == at)
    else {
        return;
    };
    let x = &st.elections.recounts[i];
    let Some(rule) = rule_for(c, x.seat) else {
        return;
    };
    if x.counted.is_empty()
        || x.ruling.is_some()
        || x.count_on.days_until(r.date) > u32::from(rule.petition_days)
    {
        return;
    }
    let Some(res) = st
        .elections
        .results
        .iter()
        .find(|res| res.seat == x.seat && res.date == x.date)
    else {
        return;
    };
    let ordered = x.disputed(res);
    let winner = res.winner;
    let rerun_days = u32::from(rule.rerun_days.max(1));
    let x = &mut st.elections.recounts[i];
    x.ruling = Some((r.date, ordered));
    if ordered {
        x.rerun_on = Some(r.date.add_days(rerun_days));
    }
    let x = x.clone();
    record(
        out,
        r.date,
        &x,
        if ordered { "ordered" } else { "dismissed" },
        winner,
        cause,
    );
}

/// Elections phase, daily: requests for recounts, scrutineers and
/// petitions; counts and re-runs falling due today.
pub fn daily(st: &mut PoliticsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let asks = out.take(|e| {
        matches!(
            e,
            Effect::Recount { .. } | Effect::Scrutiny { .. } | Effect::Petition { .. }
        )
    });
    for q in asks {
        match q.effect {
            Effect::Recount { at } => ask(st, r, out, at, q.cause),
            Effect::Scrutiny { at } => watch(st, at),
            Effect::Petition { at } => petition(st, r, out, at, q.cause),
            _ => {}
        }
    }
    due(st, r.content, r.world, r.meta.seed, r.date, out);
}

/// Counts and re-runs due on or before `today`.
pub fn due(
    st: &mut PoliticsState,
    content: &mandate_content::ContentBundle,
    world: &World,
    seed: u64,
    today: SimDate,
    out: &mut Outs<'_>,
) {
    if st.elections.recounts.is_empty() {
        return;
    }
    let p = &content.politics.count;
    for i in 0..st.elections.recounts.len() {
        let x = st.elections.recounts[i].clone();
        let Some(ri) = st
            .elections
            .results
            .iter()
            .position(|res| res.seat == x.seat && res.date == x.date)
        else {
            continue;
        };
        if x.counted.is_empty() && x.count_on <= today {
            let res = &st.elections.results[ri];
            let votes: Vec<u64> = res.candidates.iter().map(|c| c.votes).collect();
            let keep = margin(res).map_or(0, |m| m.1);
            let mut rng = rng_for(seed, x.seat, x.date, 1);
            let (counted, doubtful) = count(&votes, p, x.scrutiny, &mut rng);
            let res = &mut st.elections.results[ri];
            let winner = restate(res, &counted, keep);
            let overturned = winner != x.declared;
            if overturned {
                hand_over(st, world, today, x.seat, x.declared, winner);
            }
            let y = &mut st.elections.recounts[i];
            y.counted = counted;
            y.doubtful = doubtful;
            y.overturned = overturned;
            let y = y.clone();
            record(
                out,
                today,
                &y,
                if overturned {
                    "overturned"
                } else {
                    "confirmed"
                },
                winner,
                Cause::Process(Process::Elections),
            );
        } else if !x.rerun_held && x.rerun_on.is_some_and(|d| d <= today) {
            let res = &st.elections.results[ri];
            let total: u64 = res.candidates.iter().map(|c| c.votes).sum();
            let shares: Vec<f64> = res
                .candidates
                .iter()
                .map(|c| {
                    if total > 0 {
                        c.votes as f64 / total as f64
                    } else {
                        0.0
                    }
                })
                .collect();
            let before = res.winner;
            let keep = res
                .candidates
                .iter()
                .position(|c| c.politician == before)
                .unwrap_or(0);
            let mut rng = rng_for(seed, x.seat, x.date, 2);
            let votes = rerun(&shares, total, p, &mut rng);
            let res = &mut st.elections.results[ri];
            let winner = restate(res, &votes, keep);
            if winner != before {
                hand_over(st, world, today, x.seat, before, winner);
            }
            let y = &mut st.elections.recounts[i];
            y.rerun_held = true;
            let y = y.clone();
            record(
                out,
                today,
                &y,
                "rerun",
                winner,
                Cause::Process(Process::Elections),
            );
        }
    }
    // A recount is kept while its result is.
    let results = &st.elections.results;
    st.elections
        .recounts
        .retain(|x| results.iter().any(|r| r.seat == x.seat && r.date == x.date));
}

/// The lab's close race (`arcs grade`, `lab::Intervention::CloseRace`):
/// the latest race at `at` whose winner still holds the post and which the
/// player did not stand in has its top two set `gap` of the votes apart
/// (at least one vote; a lab's gap is inside any margin the validator
/// allows), the winner unchanged, and is dated today, with its result's
/// event. `false` where there is no such race.
pub fn plant(state: &mut crate::State, at: Jurisdiction, gap: f64) -> bool {
    let today = state.calendar.date;
    let player = state.player.as_ref().map(|p| p.politician);
    let world = &state.world;
    let pol = &mut state.politics;
    let Some(i) = pol.elections.results.iter().rposition(|r| {
        r.seat.at() == at
            && r.candidates.len() >= 2
            && player.is_none_or(|p| r.candidates.iter().all(|c| c.politician != p))
            && super::holder_of_post(pol, world, r.seat) == Some(r.winner)
    }) else {
        return false;
    };
    let mut res = pol.elections.results.remove(i);
    let Some((_, w, ru)) = margin(&res) else {
        pol.elections.results.insert(i, res);
        return false;
    };
    let total: u64 = res.candidates.iter().map(|c| c.votes).sum();
    let pair = res.candidates[w].votes + res.candidates[ru].votes;
    let gap = ((total as f64 * gap.clamp(0.0, 1.0)).round() as u64).clamp(1, pair.max(1));
    let wv = (pair + gap).div_ceil(2);
    let mut votes: Vec<u64> = res.candidates.iter().map(|c| c.votes).collect();
    votes[w] = wv;
    votes[ru] = pair - wv;
    restate(&mut res, &votes, w);
    res.date = today;
    let seat = res.seat;
    let winner = res.winner;
    pol.elections.results.push(res);
    state.events.record(
        today,
        EventKind::RaceDecided {
            municipality: at.raw(),
            mayor: seat.is_office(),
            winner: winner.0,
            incumbent_defeated: false,
            player_won: false,
            player_ran: false,
            post: Some(seat),
        },
        Cause::Lab,
    );
    true
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn params() -> CountParams {
        CountParams {
            error_sd: 0.0015,
            error_max: 0.004,
            doubtful_sd: 0.002,
            scrutiny: 1.0,
            rerun_sd: 0.02,
            rerun_turnout: 0.8,
        }
    }

    /// No count reverses a result declared by at least `error_max`: the
    /// law's margin is wider, so a race outside it never changes hands.
    #[test]
    fn a_count_never_reverses_a_margin_wider_than_its_error() {
        let p = params();
        for seed in 0..400u64 {
            for (a, b, c) in [
                (5020u64, 4980u64, 0u64),
                (50_200, 49_800, 3000),
                (1003, 997, 120),
                (40_000, 39_700, 20_300),
            ] {
                let total = (a + b + c) as f64;
                if ((a - b) as f64 / total) < p.error_max {
                    continue;
                }
                let mut rng = mandate_core::rng::keyed(seed, Stream::Elections, &[seed]);
                let (votes, _) = count(&[a, b, c], &p, seed % 2 == 0, &mut rng);
                assert_eq!(top(&votes, 0), 0, "seed {seed}: {a}/{b}/{c} → {votes:?}");
            }
        }
    }

    /// The same race counts the same way, watched or not; scrutineers
    /// only find more ballots in dispute.
    #[test]
    fn the_count_is_keyed_and_scrutiny_only_disputes_more() {
        let p = params();
        let seat = Seat::Office {
            office: mandate_content::PostKey::new("x").expect("a post key"),
            at: Jurisdiction::Nation,
        };
        let votes = [10_010u64, 9_990, 500];
        let (a, da) = count(&votes, &p, false, &mut rng_for(7, seat, SimDate(100), 1));
        let (b, db) = count(&votes, &p, true, &mut rng_for(7, seat, SimDate(100), 1));
        assert_eq!(a, b);
        assert!(db >= da);
        let (c, _) = count(&votes, &p, false, &mut rng_for(8, seat, SimDate(100), 1));
        assert_ne!(a, c, "another world counts differently");
        // Errors stay within `error_max`.
        for (v, n) in votes.iter().zip(&a) {
            assert!((*n as f64 - *v as f64).abs() <= *v as f64 * p.error_max + 1.0);
        }
    }

    /// Some close counts do reverse: the model can change a result that
    /// was inside its error.
    #[test]
    fn a_count_inside_its_error_can_reverse() {
        let p = params();
        let flips = (0..400u64)
            .filter(|s| {
                let mut rng = mandate_core::rng::keyed(*s, Stream::Elections, &[*s]);
                let (v, _) = count(&[5002, 4998], &p, false, &mut rng);
                top(&v, 0) == 1
            })
            .count();
        assert!(flips > 20 && flips < 300, "{flips} of 400");
    }

    #[test]
    fn a_rerun_keeps_its_turnout_share() {
        let p = params();
        let mut rng = mandate_core::rng::keyed(3, Stream::Elections, &[3]);
        let v = rerun(&[0.5, 0.49, 0.01], 10_000, &p, &mut rng);
        let sum: u64 = v.iter().sum();
        assert!((7_990..=8_010).contains(&sum), "{sum}");
    }
}
