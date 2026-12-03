//! `audit industries` (DEC-110 §8, I7): each industry over a run of the
//! canonical worlds, idle. Per industry: national jobs at the end over the
//! start (no industry dead or runaway), its closures and whether each is
//! explained (it names its plant, industry and factor, its cause is a
//! `Pressure`, and that factor was weaker than normal), what the closures
//! were blamed on, its openings, and the months its world index sat at a
//! bound. Across industries: one story does not dominate, openings against
//! closures, towns keep distinct mixes, and the totals reconcile exactly
//! every month.
//!
//! **Enforced** (`pass`): every closure explained; the totals exact; no
//! industry's median ratio outside 0.35 to 2.0. **Report only** (2026-12-03,
//! AGENT_CONTEXT rule 11: numbers are tuned once, at the end of M6; the
//! figures go to `TUNING_QUEUE.md`): the index at its clamp, the factor
//! shares, openings against closures, rank persistence and the defining
//! industries, each with its band and verdict.

use super::*;
use crate::lab::runner::{Driver, Game, Setup};
use mandate_sim::events::EventKind;
use mandate_sim::spine::Cause;
use std::collections::BTreeMap;

/// One industry in one world.
#[derive(Clone, Default)]
struct Ind {
    jobs0: f64,
    jobs1: f64,
    closures: usize,
    /// Named plant, industry, factor and a `Pressure` cause.
    explained: usize,
    /// The blamed factor's smoothed level was under 1 as it closed.
    below_one: usize,
    by_factor: BTreeMap<String, usize>,
    capacity_lost: f64,
    openings: usize,
    notices: usize,
    reprieves: usize,
    clamp_months: usize,
}

struct Run {
    scenario: String,
    seed: u64,
    inds: Vec<Ind>,
    months: usize,
    /// Town-months where a split sector's jobs or capacity is not the sum
    /// of its industries'.
    inexact: usize,
    /// Per town with two or more industries: the rank correlation of its
    /// industry shares at the start and the end.
    persistence: Vec<f64>,
    /// Distinct defining industries (each town's largest) and the largest
    /// share of towns one of them defines, at the start.
    defining: usize,
    defining_max_share: f64,
    plants0: usize,
}

fn town_shares(st: &mandate_sim::State, m: usize, n: usize) -> Vec<f64> {
    let mut v = vec![0.0; n];
    if let Some(mu) = st.economy.munis.get(m) {
        for x in &mu.industries {
            if let Some(s) = v.get_mut(x.k as usize) {
                *s += x.jobs.max(0.0);
            }
        }
    }
    let t: f64 = v.iter().sum();
    if t > 0.0 {
        for s in v.iter_mut() {
            *s /= t;
        }
    }
    v
}

/// Average ranks (ties share their mean rank).
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|a, b| v[*a].total_cmp(&v[*b]));
    let mut out = vec![0.0; v.len()];
    let mut i = 0;
    while i < idx.len() {
        let mut j = i;
        while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[i]] {
            j += 1;
        }
        let r = (i + j) as f64 / 2.0;
        for k in i..=j {
            out[idx[k]] = r;
        }
        i = j + 1;
    }
    out
}

fn world_run(cx: &Ctx, scenario: &Option<String>, seed: u64, years: u32) -> Result<Run, String> {
    let content = &cx.content;
    let n = content.industries.len();
    let mut g = Game::new(
        content,
        &Setup::small(seed, scenario.as_deref()),
        Driver::Idle,
    )?;
    let range = content.economy.industries.world_range;
    let split: Vec<bool> = (0..content.sectors.len())
        .map(|k| content.is_split(k))
        .collect();
    let mut inds = vec![Ind::default(); n];
    let national = |st: &mandate_sim::State| {
        let mut v = vec![0.0; n];
        for mu in &st.economy.munis {
            for x in &mu.industries {
                if let Some(s) = v.get_mut(x.k as usize) {
                    *s += x.jobs;
                }
            }
        }
        v
    };
    let st = g.e.state();
    for (k, j) in national(st).into_iter().enumerate() {
        inds[k].jobs0 = j;
    }
    let towns = st.world.municipalities.len();
    let shares0: Vec<Vec<f64>> = (0..towns).map(|m| town_shares(st, m, n)).collect();
    let plants0 = st.economy.plants.iter().filter(|p| p.is_open()).count();
    let mut defining: BTreeMap<usize, usize> = BTreeMap::new();
    for s in &shares0 {
        if let Some((k, x)) = s.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1))
            && *x > 0.0
        {
            *defining.entry(k).or_default() += 1;
        }
    }
    let mut last = st.events.iter().next_back().map(|e| e.id);
    let mut inexact = 0usize;
    let months = (years * 12) as usize;
    for _ in 0..months {
        g.step_month();
        let st = g.e.state();
        let econ = &st.economy;
        // The world index at a bound.
        for mk in &econ.markets {
            for (k, x) in mk.index.iter().enumerate().take(n) {
                if *x <= range[0] + 1e-9 || *x >= range[1] - 1e-9 {
                    inds[k].clamp_months += 1;
                }
            }
        }
        // Totals: a split sector is the sum of its industries, exactly.
        for mu in &econ.munis {
            for (s, sec) in mu.sectors.iter().enumerate() {
                if !split.get(s).copied().unwrap_or(false) {
                    continue;
                }
                let (mut jobs, mut cap) = (0.0, 0.0);
                for x in mu
                    .industries
                    .iter()
                    .filter(|x| content.industries[x.k as usize].sector_index == s)
                {
                    jobs += x.jobs;
                    cap += x.capacity;
                }
                if jobs != sec.jobs || cap != sec.capacity {
                    inexact += 1;
                }
            }
        }
        let new: Vec<_> = match last {
            Some(id) => st.events.after(id).to_vec(),
            None => st.events.iter().cloned().collect(),
        };
        if let Some(e) = new.last() {
            last = Some(e.id);
        }
        for e in &new {
            let pressure = e.causes.iter().any(|c| matches!(c, Cause::Pressure(_)));
            match &e.kind {
                EventKind::PlantClosure {
                    municipality,
                    industry: Some(ind),
                    plant,
                    factor,
                    ..
                } => {
                    let Some(k) = content.industry_index(ind) else {
                        continue;
                    };
                    let x = &mut inds[k];
                    x.closures += 1;
                    if let (Some(p), Some(f)) = (plant, factor) {
                        *x.by_factor.entry(f.key().to_string()).or_default() += 1;
                        if pressure {
                            x.explained += 1;
                        }
                        if let Some(pl) = econ.plants.get(*p as usize) {
                            x.capacity_lost += pl.capacity;
                        }
                        let level = econ
                            .munis
                            .get(*municipality as usize)
                            .and_then(|mu| mu.industries.iter().find(|s| s.k as usize == k))
                            .map(|s| s.factors[f.index()]);
                        if level.is_some_and(|l| l < 0.0) {
                            x.below_one += 1;
                        }
                    }
                }
                EventKind::PlantClosure { .. } => {}
                EventKind::PlantOpened { industry, .. } => {
                    if let Some(k) = content.industry_index(industry) {
                        inds[k].openings += 1;
                    }
                }
                EventKind::PlantThreatened { industry, .. } => {
                    if let Some(k) = content.industry_index(industry) {
                        inds[k].notices += 1;
                    }
                }
                EventKind::PlantReprieved { industry, .. } => {
                    if let Some(k) = content.industry_index(industry) {
                        inds[k].reprieves += 1;
                    }
                }
                _ => {}
            }
        }
    }
    let st = g.e.state();
    for (k, j) in national(st).into_iter().enumerate() {
        inds[k].jobs1 = j;
    }
    let mut persistence = Vec::new();
    for (m, a) in shares0.iter().enumerate() {
        let b = town_shares(st, m, n);
        let keep: Vec<usize> = (0..n).filter(|k| a[*k] > 0.0 || b[*k] > 0.0).collect();
        if keep.len() < 2 || a.iter().filter(|x| **x > 0.0).count() < 2 {
            continue;
        }
        let xa: Vec<f64> = keep.iter().map(|k| a[*k]).collect();
        let xb: Vec<f64> = keep.iter().map(|k| b[*k]).collect();
        persistence.push(corr(&ranks(&xa), &ranks(&xb)));
    }
    Ok(Run {
        scenario: short_scenario(scenario),
        seed,
        inds,
        months,
        inexact,
        persistence,
        defining: defining.len(),
        defining_max_share: defining.values().copied().max().unwrap_or(0) as f64
            / towns.max(1) as f64,
        plants0,
    })
}

pub fn run(cx: &Ctx) -> Result<Value, String> {
    let years = cx.years(30);
    let worlds = cx.worlds();
    let runs: Vec<Run> =
        crate::lab::runner::par_map(&worlds, crate::lab::runner::threads(), |(s, k)| {
            world_run(cx, s, *k, years)
        })
        .into_iter()
        .collect::<Result<_, _>>()?;
    let content = &cx.content;
    let mut rows: BTreeMap<String, Value> = BTreeMap::new();
    let mut outside = Vec::new();
    let mut unexplained = Vec::new();
    let mut all_factor: BTreeMap<String, usize> = BTreeMap::new();
    let (mut closures, mut explained, mut below, mut openings) = (0usize, 0usize, 0usize, 0usize);
    let (mut clamp, mut index_months) = (0usize, 0usize);
    let (mut lost, mut cap0) = (0.0, 0.0);
    for (k, d) in content.industries.iter().enumerate() {
        let ratios: Vec<f64> = runs
            .iter()
            .filter(|r| r.inds[k].jobs0 >= 1.0)
            .map(|r| r.inds[k].jobs1 / r.inds[k].jobs0)
            .collect();
        let sum = |f: &dyn Fn(&Ind) -> usize| runs.iter().map(|r| f(&r.inds[k])).sum::<usize>();
        let c = sum(&|x| x.closures);
        let e = sum(&|x| x.explained);
        let b = sum(&|x| x.below_one);
        let o = sum(&|x| x.openings);
        let cm = sum(&|x| x.clamp_months);
        let mut f: BTreeMap<String, usize> = BTreeMap::new();
        for r in &runs {
            for (key, v) in &r.inds[k].by_factor {
                *f.entry(key.clone()).or_default() += v;
                *all_factor.entry(key.clone()).or_default() += v;
            }
        }
        closures += c;
        explained += e;
        below += b;
        openings += o;
        clamp += cm;
        index_months += runs.iter().map(|r| r.months).sum::<usize>();
        lost += runs.iter().map(|r| r.inds[k].capacity_lost).sum::<f64>();
        cap0 += runs.iter().map(|r| r.inds[k].jobs0).sum::<f64>();
        let med = median(&ratios);
        let in_band = ratios.is_empty() || (0.35..=2.0).contains(&med);
        if !in_band {
            outside.push(d.id.to_string());
        }
        if e < c {
            unexplained.push(d.id.to_string());
        }
        let trend = mandate_core::math::pow(1.0 + d.trend, years as f64);
        rows.insert(
            d.id.to_string(),
            json!({
                "worlds": ratios.len(),
                "jobs_end_over_start": { "median": r3(med), "min": r3(quantile(&ratios, 0.0)), "max": r3(quantile(&ratios, 1.0)), "trend_compounded": r3(trend), "verdict": if in_band { "works" } else { "broken" } },
                "closures": c,
                "explained": e,
                "factor_below_one": b,
                "by_weakest_factor": f,
                "notices": sum(&|x| x.notices),
                "reprieves": sum(&|x| x.reprieves),
                "openings": o,
                "index_at_bound_share": r3(cm as f64 / (runs.iter().map(|r| r.months).sum::<usize>()).max(1) as f64),
                "verdict": if in_band && e == c { "works" } else { "broken" },
            }),
        );
    }
    let inexact: usize = runs.iter().map(|r| r.inexact).sum();
    let top = all_factor.values().copied().max().unwrap_or(0);
    let top_share = top as f64 / closures.max(1) as f64;
    let has = |k: &str| all_factor.get(k).copied().unwrap_or(0) > 0;
    let clamp_share = clamp as f64 / index_months.max(1) as f64;
    let open_ratio = openings as f64 / closures.max(1) as f64;
    let persistence: Vec<f64> = runs.iter().flat_map(|r| r.persistence.clone()).collect();
    let defining: Vec<f64> = runs.iter().map(|r| r.defining as f64).collect();
    let defining_max: Vec<f64> = runs.iter().map(|r| r.defining_max_share).collect();
    let verdict = |ok: bool| if ok { "works" } else { "weak" };
    let pass = unexplained.is_empty() && inexact == 0 && outside.is_empty();
    Ok(json!({
        "pass": pass,
        "params": { "seeds_per_scenario": cx.args.seeds, "years": years, "driver": "idle", "worlds": runs.len(), "scenarios": cx.scenarios().iter().map(short_scenario).collect::<Vec<_>>(), "named_plants_at_start": runs.iter().map(|r| r.plants0).sum::<usize>() },
        "by_industry": rows,
        "enforced": {
            "no_industry_dead_or_runaway": { "band": "median jobs at the end over the start, 0.35 to 2.0", "outside": outside, "verdict": if outside.is_empty() { "works" } else { "broken" } },
            "closures_explained": { "closures": closures, "explained": explained, "industries_with_unexplained": unexplained, "verdict": if explained == closures { "works" } else { "broken" } },
            "totals_exact": { "inexact_town_sector_months": inexact, "verdict": if inexact == 0 { "works" } else { "broken" } },
        },
        // Report only until the tuning pass at the end of M6 (2026-12-03).
        "report_only": {
            "blamed_factor_below_one": { "share": r3(below as f64 / closures.max(1) as f64), "band": "1.0", "verdict": verdict(below == closures) },
            "index_at_bound": { "share": r3(clamp_share), "band": "under 0.05", "verdict": verdict(clamp_share < 0.05) },
            "one_story_does_not_dominate": { "by_weakest_factor": all_factor, "top_share": r3(top_share), "supply_and_input_appear": has("supply") && has("input"), "band": "top under 0.60; supply and input each appear", "verdict": verdict(top_share < 0.6 && has("supply") && has("input")) },
            "openings_over_closures": { "openings": openings, "closures": closures, "ratio": r3(open_ratio), "band": "at least 0.40", "verdict": verdict(open_ratio >= 0.4) },
            "capacity_lost_to_closures_per_year": { "share_of_start_jobs": r3(lost / cap0.max(1.0) / years.max(1) as f64) },
            "towns_keep_their_mix": { "rank_persistence_median": r3(median(&persistence)), "towns": persistence.len(), "band": "at least 0.6", "verdict": verdict(median(&persistence) >= 0.6) },
            "defining_industries": { "per_world_median": r3(median(&defining)), "per_world_min": r3(quantile(&defining, 0.0)), "largest_share_of_towns_median": r3(median(&defining_max)), "band": "at least 8 a world (a medium world; these are small); none over 0.25 of towns", "verdict": verdict(median(&defining_max) <= 0.25) },
        },
        "worlds": runs.iter().map(|r| json!({ "scenario": r.scenario, "seed": r.seed, "plants_at_start": r.plants0, "defining": r.defining })).collect::<Vec<_>>(),
    }))
}
