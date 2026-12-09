//! Claims about a bill (DEC-111 §4, decision 7): when a bill is tabled, up
//! to four claimants each state one figure for its lead outcome, at the
//! horizon in time for the election: the sponsor, the player's party, the
//! largest party whose line is against, and the town's paper. A claim is
//! the unslanted estimate pushed towards the claimant's side by how little
//! candour they have:
//!
//! `claimed = mid + side × (1 − candour) × (best − mid)` for a supporter,
//! and towards the worst end for an opponent, where `best` and `worst` are
//! the ends of the estimate's range in the direction the outcome is a gain.
//!
//! Below a candour of [`QUOTES_DIRECT_BELOW`] a supporter quotes the
//! bill's direct count as if it were the result ("900 homes"). Candour is a
//! person's integrity (a party speaks through its whip in the body) or the
//! paper's credibility. No draw is involved: a claim is a fact about who
//! said what.
//!
//! **Scored.** Once a law reaches a claim's horizon, the claim is read
//! against the law's own account: the ledger's "added" entry for the same
//! outcome (`impact::ledger_key`). It held up when it lies within half the
//! width of the estimate frozen at enactment, else it overstated or
//! understated the gain. The score is an event on the bill's thread, caused
//! by the law; "Why?" and the bill's view show it. Nothing reads a claim or
//! a score for an outcome (the owner, 2026-11-25: record and show it now).
//!
//! The policy domain writes its own bills only: the player hearing the
//! claims is a request to the player's ledger (`Effect::Learn`).

use super::impact::{self, Estimate, HORIZONS};
use super::{PolicyInstance, PolicyState, PolicyStatus};
use crate::characters::CharacterId;
use crate::events::EventKind;
use crate::player::knowledge::{Level, Source};
use crate::politics::{PartyId, PoliticianId};
use crate::scheduler::{Effect, Outs, Reads};
use crate::spine::{Cause, Link, Process};
use mandate_content::ImpactOutcome;
use mandate_core::SimDate;
use mandate_core::math::PortableFloat;
use serde::{Deserialize, Serialize};

/// Below this candour a supporter quotes the direct count as the result
/// (DEC-111 §4).
pub const QUOTES_DIRECT_BELOW: f64 = 0.3;

/// Who makes a claim, by their part in the bill's life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Sponsor,
    /// The player's party, through its whip in the body.
    Party,
    /// The largest party whose line is against, through its whip.
    Rival,
    /// The town's paper.
    Press,
}

impl Role {
    pub fn key(self) -> &'static str {
        match self {
            Role::Sponsor => "sponsor",
            Role::Party => "party",
            Role::Rival => "rival",
            Role::Press => "press",
        }
    }
}

/// The voice of a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Claimant {
    Person { person: CharacterId },
    Outlet { outlet: u32 },
}

/// How a claim held up against what the law did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Score {
    Held,
    Overstated,
    Understated,
}

impl Score {
    pub fn key(self) -> &'static str {
        match self {
            Score::Held => "held",
            Score::Overstated => "overstated",
            Score::Understated => "understated",
        }
    }
}

/// One claim on a bill.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Claim {
    pub role: Role,
    pub claimant: Claimant,
    /// The party it speaks for, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<PartyId>,
    /// +1 for the bill, −1 against, 0 neither (a free vote, a paper with
    /// no lean on it).
    pub side: i8,
    /// The outcome claimed: the estimate's lead (`OutcomeLine::key`).
    pub outcome: String,
    /// The horizon it speaks of (an index into [`HORIZONS`]).
    pub horizon: u8,
    /// The figure, in thousandths of the outcome's unit, signed.
    pub figure: i64,
    /// A supporter of little candour quoting the direct count.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub direct: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<Score>,
}

fn milli(v: f64) -> i64 {
    if v.is_finite() {
        mandate_core::math::round_half_away(v * 1000.0) as i64
    } else {
        0
    }
}

/// +1 when the outcome rising is a gain, −1 when its falling is (rent,
/// debt): the direction a supporter pushes.
pub fn gain_sign(outcome: &str) -> f64 {
    match outcome.split('.').next().unwrap_or("") {
        "rent" | "debt" => -1.0,
        _ => 1.0,
    }
}

/// The figure a claimant states: the middle of `r` pushed towards their
/// side by `1 − candour` of the way to the range's end.
pub fn slant(r: impact::Range, gain: f64, side: i8, candour: f64) -> f64 {
    let c = candour.clamp(0.0, 1.0);
    let (best, worst) = if gain > 0.0 {
        (r.hi, r.lo)
    } else {
        (r.lo, r.hi)
    };
    match side {
        s if s > 0 => r.mid + (1.0 - c) * (best - r.mid),
        s if s < 0 => r.mid + (1.0 - c) * (worst - r.mid),
        _ => r.mid,
    }
}

/// The direct count a low-candour supporter quotes for an outcome, if the
/// bill has one in the same unit.
fn direct_for(e: &Estimate, outcome: ImpactOutcome, h: usize) -> Option<f64> {
    let kinds: &[&str] = match outcome {
        ImpactOutcome::Homes => &["homes_started"],
        ImpactOutcome::SectorJobs => &["jobs_supported", "jobs_created"],
        _ => return None,
    };
    e.direct
        .iter()
        .find(|d| kinds.contains(&d.kind))
        .map(|d| d.at[h])
}

/// A claim from a voice of the given candour on the estimate's lead.
fn claim(
    e: &Estimate,
    role: Role,
    who: Claimant,
    party: Option<PartyId>,
    side: i8,
    candour: f64,
) -> Option<Claim> {
    let lead = e.outcomes.iter().find(|o| o.lead)?;
    let h = e.focus.min(HORIZONS.len() - 1);
    let key = lead.key();
    let direct = (side > 0 && candour < QUOTES_DIRECT_BELOW)
        .then(|| direct_for(e, lead.outcome, h))
        .flatten();
    let v = direct.unwrap_or_else(|| slant(lead.at[h], gain_sign(&key), side, candour));
    Some(Claim {
        role,
        claimant: who,
        party,
        side,
        outcome: key,
        horizon: h as u8,
        figure: milli(v),
        direct: direct.is_some(),
        score: None,
    })
}

/// The whip of a party in a bill's body: its longest-serving member (ties:
/// the lowest id), not the player.
fn whip(r: &Reads<'_>, inst: &PolicyInstance, party: PartyId) -> Option<PoliticianId> {
    let pol = r.politics();
    let c = r.content.constitutions.get(&r.meta.constitution)?;
    crate::politics::legislature_of(pol, c, inst.at())
        .iter()
        .filter_map(|id| pol.get(*id))
        .filter(|p| p.party == Some(party) && !p.is_player)
        .max_by(|a, b| {
            a.years_in_office
                .cmp(&b.years_in_office)
                .then(b.id.0.cmp(&a.id.0))
        })
        .map(|p| p.id)
}

/// The claims made on a bill as it is tabled: a pure function of published
/// state (the estimate), the people's own candour and their parties'
/// lines. Empty where the impact table covers no such tier or the bill has
/// no lead outcome.
pub fn make(r: &Reads<'_>, st: &PolicyState, inst: &PolicyInstance) -> Vec<Claim> {
    let Some(e) = impact::estimate_for(r, st, inst) else {
        return Vec::new();
    };
    let Some(t) = super::resolve(r.content, st, inst) else {
        return Vec::new();
    };
    let pol = r.politics();
    let mut out: Vec<Claim> = Vec::new();
    let person = |id: PoliticianId| pol.get(id);
    let mut voiced: Vec<PoliticianId> = Vec::new();
    // The sponsor, for the bill (never the player: their words are theirs).
    if let Some(s) = inst.sponsor.and_then(person).filter(|s| !s.is_player) {
        voiced.push(s.id);
        out.extend(claim(
            &e,
            Role::Sponsor,
            Claimant::Person {
                person: s.character,
            },
            s.party,
            1,
            f64::from(s.integrity),
        ));
    }
    let sponsor_party = inst.sponsor.and_then(person).and_then(|s| s.party);
    let governing = r
        .content
        .constitutions
        .get(&r.meta.constitution)
        .and_then(|c| crate::politics::executive_of(pol, c, inst.at()))
        .and_then(|x| pol.get(x))
        .and_then(|x| x.party);
    let line = |party: PartyId| -> i8 {
        crate::politics::party_line::member_stance(
            &r.content.politics.party_line,
            pol,
            Some(party),
            sponsor_party,
            governing,
            &t.signature_weights,
        )
        .map_or(0, |s| s.line)
    };
    // The player's party, through its whip, on its line.
    let mine = r
        .player
        .and_then(|p| pol.get(p.politician))
        .and_then(|p| p.party);
    if let Some(party) = mine
        && let Some(w) = whip(r, inst, party).filter(|w| !voiced.contains(w))
        && let Some(w) = person(w)
    {
        voiced.push(w.id);
        out.extend(claim(
            &e,
            Role::Party,
            Claimant::Person {
                person: w.character,
            },
            Some(party),
            line(party),
            f64::from(w.integrity),
        ));
    }
    // The largest party in the body whose line is against (most seats;
    // ties: the lowest id), through its whip.
    if let Some(c) = r.content.constitutions.get(&r.meta.constitution) {
        let mut seats: std::collections::BTreeMap<u32, u32> = Default::default();
        for id in crate::politics::legislature_of(pol, c, inst.at()) {
            if let Some(party) = pol.get(*id).and_then(|p| p.party) {
                *seats.entry(party.0).or_default() += 1;
            }
        }
        let rival = seats
            .iter()
            .filter(|(p, _)| Some(PartyId(**p)) != mine && line(PartyId(**p)) < 0)
            .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
            .map(|(p, _)| PartyId(*p));
        if let Some(party) = rival
            && let Some(w) = whip(r, inst, party).filter(|w| !voiced.contains(w))
            && let Some(w) = person(w)
        {
            out.extend(claim(
                &e,
                Role::Rival,
                Claimant::Person {
                    person: w.character,
                },
                Some(party),
                -1,
                f64::from(w.integrity),
            ));
        }
    }
    // The town's paper (its widest-read print outlet), on its editorial
    // lean, at its own credibility.
    let paper = r
        .media()
        .outlets
        .iter()
        .filter(|o| !o.social && o.scope.at() == inst.at())
        .max_by(|a, b| a.reach.pcmp(&b.reach).then(b.id.cmp(&a.id)));
    if let Some(o) = paper {
        let fit = crate::politics::alignment(&t.signature_weights, &o.lean);
        let side = if fit > 0.05 {
            1
        } else if fit < -0.05 {
            -1
        } else {
            0
        };
        out.extend(claim(
            &e,
            Role::Press,
            Claimant::Outlet { outlet: o.id },
            None,
            side,
            f64::from(o.credibility),
        ));
    }
    out
}

/// Weekly, before the week's stages (`procedures`): every bill before a
/// body that has no claims yet gets them. A player in that jurisdiction
/// hears them (`heard`, DEC-111 §4).
pub fn table(st: &mut PolicyState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let focus: Vec<crate::world::Jurisdiction> = r.player.map(|p| p.focus()).unwrap_or_default();
    for i in 0..st.instances.len() {
        let p = &st.instances[i];
        if p.status != PolicyStatus::UnderConsideration || p.claims.is_some() {
            continue;
        }
        let made = make(r, st, p);
        let p = &mut st.instances[i];
        if !made.is_empty() && focus.contains(&p.at()) {
            out.effects.push(
                Effect::Learn {
                    subject: crate::player::knowledge::bill_impact(p),
                    level: Level::Heard,
                    source: Source::Council { policy: p.id },
                },
                Cause::event_or(p.cause, Link::Continues, Cause::Process(Process::Lawmaking)),
            );
        }
        p.claims = Some(made);
    }
}

/// Whole calendar months from `a` to `b`.
fn months_between(a: SimDate, b: SimDate) -> u32 {
    let (x, y) = (a.calendar(), b.calendar());
    (y.year * 12 + y.month).saturating_sub(x.year * 12 + x.month)
}

/// How a claim holds against the law's account, given the frozen range at
/// its horizon (thousandths) and the account (the same unit): within half
/// the range's width it held up; else it over- or understated the gain.
pub fn score_of(c: &Claim, frozen: [i64; 3], account: i64) -> Score {
    let half = (frozen[2] - frozen[0]).abs() / 2;
    let diff = c.figure - account;
    if diff.abs() <= half {
        Score::Held
    } else if (diff as f64) * gain_sign(&c.outcome) > 0.0 {
        Score::Overstated
    } else {
        Score::Understated
    }
}

/// Monthly, after the laws book their month (`implementation`): each claim
/// on a law in force whose horizon has come is scored against the law's
/// ledger, once. Claims on an outcome the ledger keeps no account of are
/// never scored.
pub fn score(st: &mut PolicyState, r: &Reads<'_>, out: &mut Outs<'_>) {
    for p in st.instances.iter_mut() {
        if !p.active() {
            continue;
        }
        let (Some(on), Some(frozen), Some(claims)) =
            (p.enacted_on, p.estimate.as_ref(), p.claims.as_mut())
        else {
            continue;
        };
        let age = months_between(on, r.date);
        for (n, c) in claims.iter_mut().enumerate() {
            if c.score.is_some() || age < HORIZONS[(c.horizon as usize).min(2)] {
                continue;
            }
            let Some(range) = frozen.outcomes.get(&c.outcome) else {
                continue;
            };
            let Some(account) = impact::ledger_key(&c.outcome).and_then(|k| p.ledger.get(&k))
            else {
                continue;
            };
            let s = score_of(c, range[(c.horizon as usize).min(2)], milli(*account));
            c.score = Some(s);
            out.events.record(
                r.date,
                EventKind::ClaimScored {
                    policy: p.id.0,
                    claim: n as u8,
                    score: s,
                },
                Cause::event_or(p.cause, Link::Caused, Cause::Process(Process::Lawmaking)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r() -> impact::Range {
        impact::Range {
            lo: 100.0,
            mid: 150.0,
            hi: 200.0,
        }
    }

    #[test]
    fn a_claim_leans_by_its_lack_of_candour() {
        assert_eq!(slant(r(), 1.0, 1, 1.0), 150.0);
        assert_eq!(slant(r(), 1.0, 1, 0.0), 200.0);
        assert_eq!(slant(r(), 1.0, 1, 0.5), 175.0);
        assert_eq!(slant(r(), 1.0, -1, 0.5), 125.0);
        assert_eq!(slant(r(), 1.0, 0, 0.0), 150.0);
        // Rent: a fall is the gain, so a supporter claims the lower end.
        let rent = impact::Range {
            lo: -4.0,
            mid: -2.0,
            hi: -1.0,
        };
        assert_eq!(slant(rent, -1.0, 1, 0.0), -4.0);
        assert_eq!(slant(rent, -1.0, -1, 0.0), -1.0);
    }

    #[test]
    fn a_score_reads_the_account_against_the_frozen_range() {
        let c = |figure: i64, outcome: &str| Claim {
            role: Role::Sponsor,
            claimant: Claimant::Outlet { outlet: 0 },
            party: None,
            side: 1,
            outcome: outcome.into(),
            horizon: 1,
            figure,
            direct: false,
            score: None,
        };
        let frozen = [100_000, 150_000, 200_000];
        assert_eq!(score_of(&c(160_000, "homes"), frozen, 150_000), Score::Held);
        assert_eq!(
            score_of(&c(900_000, "homes"), frozen, 150_000),
            Score::Overstated
        );
        assert_eq!(
            score_of(&c(20_000, "homes"), frozen, 150_000),
            Score::Understated
        );
        // Rent: claiming a deeper fall than came is overstating.
        let frozen = [-4_000, -2_000, -1_000];
        assert_eq!(
            score_of(&c(-9_000, "rent"), frozen, -2_000),
            Score::Overstated
        );
    }
}
