//! Audit fixes 4 and 7: who runs the town, and why. Every executive race
//! (an `office` post of any instantiated tier) in baseline histories (idle
//! player, NPC turns): how often the governing party keeps the office, by
//! the town's record against the nation's and by how long the party has
//! held it; what the winner's margin is made of (the factor decomposition);
//! and the electorate's polarisation in every race (what directional voting,
//! β, reads).

use super::*;
use crate::lab::runner::{Driver, Game, Setup, par_map, threads};
use mandate_sim::politics::PartyId;

#[derive(Clone, Debug, Default)]
struct OfficeRace {
    held: bool,
    holder_ran: bool,
    /// Town approval of local government less the nation's (points).
    approval_gap: f64,
    /// Years the governing party had held the office (from the run's start
    /// at the least: `censored` when it held it all along).
    tenure: f64,
    censored: bool,
    /// The governing party's attachment share less the strongest other's.
    strength_gap: f64,
    /// Winner's margin over the runner-up, and each factor's part of it.
    margin: f64,
    factors: Vec<(String, f64)>,
    candidates: usize,
}

struct Run {
    races: Vec<OfficeRace>,
    polarisation: Vec<f64>,
    trust: Vec<f64>,
    towns: usize,
    never_changed: usize,
    turnover_years: Vec<f64>,
}

fn strength(st: &mandate_sim::State, hoods: &[u32], np: usize) -> Vec<f64> {
    let mut acc = vec![0.0; np];
    let mut tot = 0.0;
    for h in hoods {
        for c in &st.population.hoods[*h as usize].cohorts {
            let w = c.count as f64 * c.turnout as f64;
            tot += w;
            for (p, a) in c.party_id.iter().enumerate().take(np) {
                acc[p] += *a as f64 * w;
            }
        }
    }
    acc.iter().map(|a| a / f64::max(tot, 1.0)).collect()
}

fn approval(st: &mandate_sim::State, hoods: &[u32]) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for h in hoods {
        for c in &st.population.hoods[*h as usize].cohorts {
            s += c.gov_approval as f64 * c.count as f64;
            n += c.count as f64;
        }
    }
    s / f64::max(n, 1.0)
}

/// Attitude standard deviation across a race's cohorts (the vote's
/// `polarisation`).
fn polarisation(st: &mandate_sim::State, hoods: &[u32]) -> f64 {
    let na = st.population.attitude_count();
    let mut mean = vec![0.0; na];
    let mut n = 0.0;
    for h in hoods {
        for c in &st.population.hoods[*h as usize].cohorts {
            for k in 0..na {
                mean[k] += c.attitudes[k] as f64 * c.count as f64;
            }
            n += c.count as f64;
        }
    }
    for m in mean.iter_mut() {
        *m /= f64::max(n, 1.0);
    }
    let (mut acc, mut w) = (0.0, 0.0);
    for h in hoods {
        for c in &st.population.hoods[*h as usize].cohorts {
            for k in 0..na {
                let d = c.attitudes[k] as f64 - mean[k];
                acc += d * d * c.count as f64;
            }
            w += c.count as f64 * na as f64;
        }
    }
    (acc / f64::max(w, 1.0)).sqrt()
}

fn one(cx: &Ctx, scenario: &Option<String>, seed: u64, years: u32) -> Result<Run, String> {
    let mut g = Game::new(
        &cx.content,
        &Setup::small(seed, scenario.as_deref()),
        Driver::Idle,
    )?;
    let np = g.e.state().politics.parties.len();
    let nt = g.e.state().world.municipalities.len();
    let mut seen = g.e.state().politics.elections.last_election;
    // Per town: the executive's party and the month it took the office
    // (`None`: held since before the run).
    let exec_party = |st: &mandate_sim::State, t: usize| -> Option<PartyId> {
        let at =
            mandate_sim::world::Jurisdiction::town(mandate_sim::world::MunicipalityId(t as u32));
        st.politics
            .offices
            .iter()
            .filter(|o| o.at == at)
            .find_map(|o| o.holder)
            .and_then(|id| st.politics.get(id))
            .and_then(|p| p.party)
    };
    let mut since: Vec<(Option<PartyId>, Option<u32>)> = (0..nt)
        .map(|t| (exec_party(g.e.state(), t), None))
        .collect();
    let first: Vec<Option<PartyId>> = since.iter().map(|s| s.0).collect();
    let mut changed = vec![false; nt];
    let mut turnover_years = Vec::new();
    let mut races = Vec::new();
    let mut pol = Vec::new();
    let mut trust = Vec::new();
    for m in 1..=years * 12 {
        // Before the month: the state the campaign runs in.
        let pre: Vec<(f64, Vec<f64>)> = (0..nt)
            .map(|t| {
                let st = g.e.state();
                let hoods: Vec<u32> = st.world.municipalities[t]
                    .neighborhoods
                    .iter()
                    .map(|h| h.0)
                    .collect();
                (approval(st, &hoods), strength(st, &hoods, np))
            })
            .collect();
        let nat = {
            let st = g.e.state();
            let all: Vec<u32> = (0..st.population.hoods.len() as u32).collect();
            approval(st, &all)
        };
        g.step_month();
        let st = g.e.state();
        if st.politics.elections.last_election != seen {
            seen = st.politics.elections.last_election;
            let day = seen;
            for res in st
                .politics
                .elections
                .results
                .iter()
                .filter(|r| Some(r.date) == day)
            {
                let hoods: Vec<u32> = res
                    .seat
                    .at()
                    .hoods(&st.world)
                    .into_iter()
                    .map(|h| h as u32)
                    .collect();
                pol.push(polarisation(st, &hoods));
                if !res.seat.is_office() {
                    continue;
                }
                let Some(t) = res.seat.at().municipality().map(|x| x.0 as usize) else {
                    continue;
                };
                let gov = res
                    .incumbent
                    .and_then(|id| st.politics.get(id))
                    .and_then(|p| p.party)
                    .or(since[t].0);
                let win = st.politics.get(res.winner).and_then(|p| p.party);
                let s = &pre[t].1;
                let gi = gov.map(|p| p.index());
                let own = gi.and_then(|i| s.get(i)).copied().unwrap_or(0.0);
                let other = s
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| Some(*i) != gi)
                    .map(|(_, x)| *x)
                    .fold(0.0, f64::max);
                let mut sh: Vec<f64> = res.candidates.iter().map(|c| c.share as f64).collect();
                sh.sort_by(|a, b| b.total_cmp(a));
                let (tenure, censored) = match since[t].1 {
                    Some(m0) => ((m - m0) as f64 / 12.0, false),
                    None => (m as f64 / 12.0, true),
                };
                races.push(OfficeRace {
                    held: gov.is_some() && gov == win,
                    holder_ran: res
                        .incumbent
                        .is_some_and(|i| res.candidates.iter().any(|c| c.politician == i)),
                    approval_gap: (pre[t].0 - nat) * 100.0,
                    tenure,
                    censored,
                    strength_gap: (own - other) * 100.0,
                    margin: (sh[0] - sh.get(1).copied().unwrap_or(0.0)) * 100.0,
                    factors: res
                        .decomposition
                        .iter()
                        .map(|f| (f.factor.clone(), f.margin as f64 * 100.0))
                        .collect(),
                    candidates: res.candidates.len(),
                });
            }
            for h in &st.population.hoods {
                for c in &h.cohorts {
                    trust.push(c.trust as f64);
                }
            }
        }
        for t in 0..nt {
            let p = exec_party(st, t);
            if p != since[t].0 {
                if p.is_some() && since[t].0.is_some() {
                    changed[t] = true;
                    let from = since[t].1.unwrap_or(0);
                    turnover_years.push((m - from) as f64 / 12.0);
                }
                since[t] = (p, Some(m));
            }
        }
    }
    let never_changed = (0..nt)
        .filter(|t| first[*t].is_some() && !changed[*t])
        .count();
    Ok(Run {
        races,
        polarisation: pol,
        trust,
        towns: nt,
        never_changed,
        turnover_years,
    })
}

pub fn run(cx: &Ctx) -> Result<Value, String> {
    let years = cx.years(30);
    let worlds = cx.worlds();
    let runs: Vec<Run> = par_map(&worlds, threads(), |(s, k)| one(cx, s, *k, years))
        .into_iter()
        .collect::<Result<_, _>>()?;
    let races: Vec<&OfficeRace> = runs.iter().flat_map(|r| r.races.iter()).collect();
    let held = |v: &[&OfficeRace]| json!({ "races": v.len(), "held": r3(v.iter().filter(|r| r.held).count() as f64 / v.len().max(1) as f64) });
    let gaps: Vec<f64> = races.iter().map(|r| r.approval_gap).collect();
    let (a, b) = (quantile(&gaps, 1.0 / 3.0), quantile(&gaps, 2.0 / 3.0));
    let by_record: Vec<Value> = [(f64::MIN, a), (a, b), (b, f64::MAX)]
        .iter()
        .map(|(lo, hi)| {
            let v: Vec<&OfficeRace> = races
                .iter()
                .copied()
                .filter(|r| r.approval_gap >= *lo && r.approval_gap < *hi)
                .collect();
            let mut x = held(&v);
            x["approval_gap_pts"] = json!([r1(*lo), r1(*hi)]);
            x
        })
        .collect();
    let by_tenure: Vec<Value> = [(0.0, 4.5), (4.5, 8.5), (8.5, 16.5), (16.5, 1e9)]
        .iter()
        .map(|(lo, hi)| {
            let v: Vec<&OfficeRace> = races
                .iter()
                .copied()
                .filter(|r| r.tenure >= *lo && r.tenure < *hi)
                .collect();
            let mut x = held(&v);
            x["tenure_years"] = json!([lo, hi]);
            x["censored"] = json!(v.iter().filter(|r| r.censored).count());
            x
        })
        .collect();
    let mut factors: std::collections::BTreeMap<String, (Vec<f64>, Vec<f64>)> = Default::default();
    for r in &races {
        for (f, m) in &r.factors {
            let e = factors.entry(f.clone()).or_default();
            if r.held {
                e.0.push(*m);
            } else {
                e.1.push(*m);
            }
        }
    }
    let factors: Value = factors
        .into_iter()
        .map(|(f, (h, l))| {
            (
                f,
                json!({ "held_mean_pts": r1(mean(&h)), "lost_mean_pts": r1(mean(&l)) }),
            )
        })
        .collect::<serde_json::Map<_, _>>()
        .into();
    let towns: usize = runs.iter().map(|r| r.towns).sum();
    let never: usize = runs.iter().map(|r| r.never_changed).sum();
    let pol: Vec<f64> = runs
        .iter()
        .flat_map(|r| r.polarisation.iter().copied())
        .collect();
    let trust: Vec<f64> = runs.iter().flat_map(|r| r.trust.iter().copied()).collect();
    let turn: Vec<f64> = runs
        .iter()
        .flat_map(|r| r.turnover_years.iter().copied())
        .collect();
    let v = &cx.content.politics.vote;
    let beta = |p: f64| {
        let t = ((p - v.polarization_low) / (v.polarization_high - v.polarization_low).max(1e-6))
            .clamp(0.0, 1.0);
        v.beta_low + (v.beta_high - v.beta_low) * t
    };
    let betas: Vec<f64> = pol.iter().map(|p| beta(*p)).collect();
    let q = |x: &[f64]| json!({ "p05": r3(quantile(x, 0.05)), "p25": r3(quantile(x, 0.25)), "p50": r3(median(x)), "p75": r3(quantile(x, 0.75)), "p95": r3(quantile(x, 0.95)), "max": r3(quantile(x, 1.0)) });
    let all: Vec<&OfficeRace> = races.clone();
    let ran: Vec<&OfficeRace> = races.iter().copied().filter(|r| r.holder_ran).collect();
    let open: Vec<&OfficeRace> = races.iter().copied().filter(|r| !r.holder_ran).collect();
    Ok(json!({
        "params": { "seeds_per_scenario": cx.args.seeds, "years": years, "driver": "idle", "towns": towns },
        "executive_party_never_changed": { "count": never, "share": r3(never as f64 / towns.max(1) as f64) },
        "executive_races": held(&all),
        "holder_ran": held(&ran),
        "open_office": held(&open),
        "held_by_record_tercile": by_record,
        "held_by_tenure": by_tenure,
        "governing_strength_gap_pts": q(&races.iter().map(|r| r.strength_gap).collect::<Vec<_>>()),
        "margin_pts": q(&races.iter().map(|r| r.margin).collect::<Vec<_>>()),
        "candidates_mean": r3(mean(&races.iter().map(|r| r.candidates as f64).collect::<Vec<_>>())),
        "factor_margin": factors,
        "years_between_turnovers": q(&turn),
        "polarisation_all_races": q(&pol),
        "beta_all_races": q(&betas),
        "cohort_trust_at_elections": q(&trust),
    }))
}
