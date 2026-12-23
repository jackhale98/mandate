//! The policy responsiveness lab gate (M6_ENGINE_CONTRACTS §2.22, task F7):
//! a law aimed at a need a town has should matter more than the same law
//! where the need is not.
//!
//! For each standard policy that names the worries it answers, in each of
//! `--seeds` small worlds: of the towns of comparable size (residents
//! within `size_ratio` of each other), the pair that differs most in need
//! (residents' mean level of its addressed worries, the need term's own
//! reading) at month 1. The law is enacted in both towns of one fork, at
//! its defaults, or sized to each town where its size is in absolute
//! units (homes a year: the same law per resident), and compared month by
//! month with an untouched fork for `--months`:
//!
//! - **support:** its anticipated support with the need term against value
//!   alignment alone, in each town (the need part of support, no twin);
//! - **approval:** the change in approval of the town hall (points), the
//!   mean over the law's run;
//! - **relief:** how far the addressed worries fell (points of level), the
//!   mean over the law's run.
//!
//! A policy passes when, over the worlds, the high-need town's figure
//! beats the low-need town's by at least the margin on approval and on
//! relief (the support part, the figures at the last month and what the
//! law did to homes, rents and jobs are reported beside them).
//!
//! Only towns without the law are compared: since a law passed again
//! replaces the one in force (2026-12-23), a town that has it shows nothing.
//!
//! Why comparable towns, sized laws and means over the run (the tuning
//! pass, 2026-12-15, `progress/2026-12-15-law-impact-tuning.md`): the most
//! and least needy towns of a world were often the capital and a small
//! town, so a law of 300 homes a year was 0.05% of one's homes and 1.5%
//! of the other's, and the gate measured size, not need; a worry that
//! answers a change (the cost of living is a year's loss of real income)
//! is relieved while the change is new, so the last month alone missed
//! all of a payment's relief; and the last month carries a run's luck (a
//! plant's closure in one fork and not the other) where the mean over the
//! run halves the noise (t of the passing laws' differences 1.5–2× the
//! last month's).
//!
//! Policy families bind to the town and are not enacted by the lab; they
//! share the need term's code (`mandate_sim::policy::need`) and are not
//! gated here.

use crate::lab::runner::{Driver, Game, Intervention, Setup, par_map, threads};
use mandate_content::{ContentBundle, PolicyTemplate, TierKey};
use mandate_sim::policy::need::Need;
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The gate's settings.
#[derive(Clone, Debug)]
pub struct Config {
    pub seeds: u64,
    pub first_seed: u64,
    pub months: u32,
    /// The least a high-need town's figure must beat a low-need town's by:
    /// approval (points) and relief (points); the support part (−1..1) is
    /// reported against its margin, not gated.
    pub margin_support: f64,
    pub margin_approval: f64,
    pub margin_relief: f64,
    /// Worlds whose towns differ in need by less than this are skipped.
    pub min_contrast: f64,
    /// The most two compared towns' residents may differ by (a ratio).
    pub size_ratio: f64,
    /// Only these templates (all when empty).
    pub only: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            seeds: 8,
            first_seed: 1,
            months: 24,
            margin_support: 0.05,
            margin_approval: 0.25,
            margin_relief: 0.25,
            min_contrast: 0.1,
            size_ratio: 2.0,
            only: Vec::new(),
        }
    }
}

/// The policies the gate covers: live local templates that name a worry.
fn covered<'a>(content: &'a ContentBundle, cfg: &Config) -> Vec<&'a PolicyTemplate> {
    content
        .policies
        .values()
        .filter(|t| t.tier == TierKey::Local && !t.retired && !t.address_weights.is_empty())
        .filter(|t| cfg.only.is_empty() || cfg.only.iter().any(|o| *o == t.id.as_str()))
        .collect()
}

/// Residents' mean of the template's addressed worries in a town (0..1).
fn worry(st: &mandate_sim::State, t: &PolicyTemplate, town: u32) -> f64 {
    let (mut acc, mut w) = (0.0, 0.0);
    for h in st.world.hoods_of(MunicipalityId(town)) {
        let n = st.population.hood_total(h) as f64;
        let levels = st.population.hood_concerns.get(h).map(|c| &c.levels);
        for (i, wt) in &t.address_weights {
            let l = levels.and_then(|v| v.get(*i)).copied().unwrap_or(0.0);
            acc += n * wt * f64::from(l);
        }
        w += n;
    }
    if w > 0.0 { acc / w } else { 0.0 }
}

/// Residents' mean level of each worry in a town (0..1, registry order).
fn levels(st: &mandate_sim::State, town: u32) -> Vec<f64> {
    let mut acc: Vec<f64> = Vec::new();
    let mut w = 0.0;
    for h in st.world.hoods_of(MunicipalityId(town)) {
        let n = st.population.hood_total(h) as f64;
        if let Some(c) = st.population.hood_concerns.get(h) {
            if acc.len() < c.levels.len() {
                acc.resize(c.levels.len(), 0.0);
            }
            for (i, l) in c.levels.iter().enumerate() {
                acc[i] += n * f64::from(*l);
            }
        }
        w += n;
    }
    if w > 0.0 {
        acc.iter_mut().for_each(|x| *x /= w);
    }
    acc
}

/// Approval of the town hall in a town (0..1), adults weighted.
fn approval(st: &mandate_sim::State, town: u32) -> f64 {
    let (mut acc, mut w) = (0.0, 0.0);
    for h in st.world.hoods_of(MunicipalityId(town)) {
        if let Some(hp) = st.population.hoods.get(h) {
            for c in &hp.cohorts {
                acc += f64::from(c.count) * f64::from(c.gov_approval);
                w += f64::from(c.count);
            }
        }
    }
    if w > 0.0 { acc / w } else { 0.0 }
}

/// A law sized to its town: a template whose cost is per unit of a
/// parameter in absolute terms (homes a year) has that parameter scaled by
/// the town's residents against the pair's mean, so both towns get the
/// same law per resident (snapped to the parameter's step and range);
/// every other template is enacted at its defaults (its parameters are
/// already per resident: a service level, a share of wages, a payment).
fn sized(t: &PolicyTemplate, people: f64, mean: f64) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    if t.cost.per_unit > 0.0
        && mean > 0.0
        && let Some(id) = &t.cost.param
        && let Some(p) = t.params.iter().find(|p| &p.id == id)
    {
        out.insert(id.clone(), p.default * people / mean);
    }
    out
}

/// The need of a template at its defaults in a town, and its support there
/// with and without the need term.
struct Reading {
    level: f64,
    support: f64,
    blind: f64,
}

fn reading(
    content: &ContentBundle,
    st: &mandate_sim::State,
    t: &PolicyTemplate,
    town: u32,
) -> Reading {
    let at = Jurisdiction::town(MunicipalityId(town));
    let hoods: Vec<usize> = st.world.hoods_of(MunicipalityId(town)).collect();
    let need = mandate_sim::policy::need_in(st, content, t, None, at);
    let blind = Need::blind(&content.opinion.need, &st.population);
    Reading {
        level: need.summary(&hoods).map_or(0.0, |s| s.level),
        support: mandate_sim::policy::public_support(t, &need, &hoods),
        blind: mandate_sim::policy::public_support(t, &blind, &hoods),
    }
}

/// One world's rows: per covered template, its high- and low-need towns
/// and what the law did in each.
fn world(content: &Arc<ContentBundle>, cfg: &Config, seed: u64) -> Result<Vec<Value>, String> {
    let mut g = Game::new(content, &Setup::small(seed, None), Driver::None)?;
    g.run_to(1, &[], &mut Vec::new());
    let end = 1 + cfg.months;
    let towns: Vec<u32> = {
        let st = g.e.state();
        (0..st.world.municipalities.len() as u32)
            .filter(|m| {
                st.population
                    .municipality_total(&st.world, MunicipalityId(*m))
                    > 0
            })
            .collect()
    };
    if towns.len() < 2 {
        return Ok(Vec::new());
    }
    let ts = covered(content, cfg);
    // The untouched fork's measures each month after enactment: approval
    // by town, and each template's worry by town.
    let measures = |st: &mandate_sim::State| -> (Vec<f64>, Vec<Vec<f64>>, Vec<Vec<f64>>) {
        let n = st.world.municipalities.len() as u32;
        (
            (0..n).map(|m| approval(st, m)).collect(),
            ts.iter()
                .map(|t| (0..n).map(|m| worry(st, t, m)).collect())
                .collect(),
            (0..n).map(|m| levels(st, m)).collect(),
        )
    };
    let mut base = g.fork()?;
    let mut base_series = Vec::new();
    for month in 2..=end {
        base.run_to(month, &[], &mut Vec::new());
        base_series.push(measures(base.e.state()));
    }
    let mut rows = Vec::new();
    for (ti, t) in ts.iter().enumerate() {
        let st = g.e.state();
        // A town that has the law already is no test of it: passed again it
        // replaces itself and changes nothing (2026-12-23).
        let has = |m: u32| {
            st.policy.instances.iter().any(|p| {
                p.active() && p.template == t.id && p.at() == Jurisdiction::town(MunicipalityId(m))
            })
        };
        let read: Vec<(u32, Reading)> = towns
            .iter()
            .filter(|m| !has(**m))
            .map(|m| (*m, reading(content, st, t, *m)))
            .collect();
        // The most and least needy towns of comparable size: of the pairs
        // whose residents differ by at most `size_ratio`, the one with the
        // widest contrast in need (ties to the lower town ids).
        let people = |m: u32| {
            st.population
                .municipality_total(&st.world, MunicipalityId(m)) as f64
        };
        // (Indices into `read`.)
        let mut pair: Option<(usize, usize)> = None;
        for (i, a) in read.iter().enumerate() {
            for (j, b) in read.iter().enumerate() {
                let (pa, pb) = (people(a.0), people(b.0));
                if a.1.level <= b.1.level || pa.max(pb) > cfg.size_ratio * pa.min(pb) {
                    continue;
                }
                let wider = pair
                    .is_none_or(|(h, l)| a.1.level - b.1.level > read[h].1.level - read[l].1.level);
                if wider {
                    pair = Some((i, j));
                }
            }
        }
        let Some((hi, lo)) = pair.map(|(h, l)| (&read[h], &read[l])) else {
            rows.push(
                json!({ "policy": t.id, "seed": seed, "skipped": "contrast", "contrast": 0.0 }),
            );
            continue;
        };
        let contrast = hi.1.level - lo.1.level;
        if contrast < cfg.min_contrast || hi.0 == lo.0 {
            rows.push(json!({ "policy": t.id, "seed": seed, "skipped": "contrast", "contrast": r3(contrast) }));
            continue;
        }
        let (st0_people, st0_homes): (BTreeMap<u32, u64>, BTreeMap<u32, f64>) = {
            let st = g.e.state();
            [hi.0, lo.0]
                .iter()
                .map(|m| {
                    (
                        (
                            *m,
                            st.population
                                .municipality_total(&st.world, MunicipalityId(*m)),
                        ),
                        (
                            *m,
                            st.economy
                                .munis
                                .get(*m as usize)
                                .map_or(0.0, |e| e.housing.stock),
                        ),
                    )
                })
                .unzip()
        };
        let mut x = g.fork()?;
        for town in [hi.0, lo.0] {
            x.intervene(&Intervention::Policy {
                template: t.id.to_string(),
                town,
                params: sized(
                    t,
                    st0_people[&town] as f64,
                    (st0_people[&hi.0] + st0_people[&lo.0]) as f64 / 2.0,
                ),
            })?;
        }
        // The mean over the law's run of each month's difference from
        // the untouched fork (a worry that answers a change, such as the
        // cost of living, is relieved while the change is new).
        let mut run = BTreeMap::<u32, (f64, f64)>::new();
        let mut by = BTreeMap::<u32, BTreeMap<String, f64>>::new();
        for (i, month) in (2..=end).enumerate() {
            x.run_to(month, &[], &mut Vec::new());
            let st = x.e.state();
            let (ba, bw, bl) = &base_series[i];
            for m in [hi.0, lo.0] {
                let e = run.entry(m).or_default();
                e.0 += approval(st, m) - ba[m as usize];
                e.1 += bw[ti][m as usize] - worry(st, t, m);
                let xl = levels(st, m);
                for (ci, _) in &t.address_weights {
                    let key = content
                        .concerns
                        .get(*ci)
                        .map_or(String::new(), |c| c.id.to_string());
                    *by.entry(m).or_default().entry(key).or_default() +=
                        bl[m as usize].get(*ci).copied().unwrap_or(0.0)
                            - xl.get(*ci).copied().unwrap_or(0.0);
                }
            }
        }
        let months = f64::from(end - 1);
        let (bs, xs) = (base.e.state(), x.e.state());
        // What the law did to the town's economy by the last month: a
        // percentage change, or a difference in points.
        let econ = |m: u32, f: &dyn Fn(&mandate_sim::economy::MuniEcon) -> f64, pct: bool| match (
            xs.economy.munis.get(m as usize),
            bs.economy.munis.get(m as usize),
        ) {
            (Some(a), Some(b)) if pct && f(b) > 0.0 => (f(a) / f(b) - 1.0) * 100.0,
            (Some(a), Some(b)) if !pct => (f(a) - f(b)) * 100.0,
            _ => 0.0,
        };
        let side = |m: u32, r: &Reading| {
            let (ra, rw) = run.get(&m).copied().unwrap_or_default();
            json!({
                "people": st0_people[&m],
                "params": sized(t, st0_people[&m] as f64, (st0_people[&hi.0] + st0_people[&lo.0]) as f64 / 2.0),
                "rent_pct": r3(econ(m, &|e| e.housing.rent, true)),
                "homes_pct": r3(econ(m, &|e| e.housing.stock, true)),
                "unemployment_pts": r3(econ(m, &|e| e.unemployment, false)),
                "homes": r3(st0_homes[&m]),
                "town": m,
                "need": r3(r.level),
                "support": r3(r.support),
                "blind": r3(r.blind),
                "support_part": r3(r.support - r.blind),
                "approval_pts": r3(ra / months * 100.0),
                "relief_pts": r3(rw / months * 100.0),
                "relief_by": by.get(&m).map(|b| b.iter().map(|(k, v)| (k.clone(), json!(r3(v / months * 100.0)))).collect::<serde_json::Map<_, _>>()),
                "approval_end": r3((approval(xs, m) - approval(bs, m)) * 100.0),
                "relief_end": r3((worry(bs, t, m) - worry(xs, t, m)) * 100.0),
            })
        };
        rows.push(json!({
            "policy": t.id,
            "seed": seed,
            "contrast": r3(contrast),
            "high": side(hi.0, &hi.1),
            "low": side(lo.0, &lo.1),
        }));
    }
    Ok(rows)
}

fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// t of a mean (0 with fewer than two values or no spread).
fn t_stat(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let m = mean(v);
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64;
    if var <= 0.0 {
        0.0
    } else {
        m / (var / v.len() as f64).sqrt()
    }
}

/// Run the gate: the per-policy verdicts (JSON), and the policies that fail.
pub fn run(content: &Arc<ContentBundle>, cfg: &Config) -> Result<(Value, Vec<String>), String> {
    let seeds: Vec<u64> = (cfg.first_seed..cfg.first_seed + cfg.seeds).collect();
    let worlds = par_map(&seeds, threads(), |s| world(content, cfg, *s));
    let mut rows: Vec<Value> = Vec::new();
    for w in worlds {
        rows.extend(w?);
    }
    let mut policies = Vec::new();
    let mut failing = Vec::new();
    for t in covered(content, cfg) {
        let mine: Vec<&Value> = rows
            .iter()
            .filter(|r| r["policy"] == t.id.as_str() && r.get("high").is_some())
            .collect();
        let skipped = rows
            .iter()
            .filter(|r| r["policy"] == t.id.as_str() && r.get("skipped").is_some())
            .count();
        let diff = |k: &str| -> Vec<f64> {
            mine.iter()
                .map(|r| r["high"][k].as_f64().unwrap_or(0.0) - r["low"][k].as_f64().unwrap_or(0.0))
                .collect()
        };
        let side = |s: &str, k: &str| -> f64 {
            mean(
                &mine
                    .iter()
                    .map(|r| r[s][k].as_f64().unwrap_or(0.0))
                    .collect::<Vec<_>>(),
            )
        };
        let (sp, ap, rl) = (
            diff("support_part"),
            diff("approval_pts"),
            diff("relief_pts"),
        );
        // The support part is reported, not gated: its sign follows the
        // town's values (need amplifies a reaction either way), so "higher
        // where needed" holds only for a policy the town likes.
        let checks = [
            ("approval_pts", mean(&ap), cfg.margin_approval),
            ("relief_pts", mean(&rl), cfg.margin_relief),
        ];
        let _ = &sp;
        let failed: Vec<&str> = if mine.is_empty() {
            vec!["no_world"]
        } else {
            checks
                .iter()
                .filter(|(_, m, margin)| *m < *margin)
                .map(|(k, _, _)| *k)
                .collect()
        };
        if !failed.is_empty() {
            failing.push(t.id.to_string());
        }
        policies.push(json!({
            "policy": t.id,
            "worlds": mine.len(),
            "skipped": skipped,
            "contrast": r3(mean(&mine.iter().map(|r| r["contrast"].as_f64().unwrap_or(0.0)).collect::<Vec<_>>())),
            "high": {
                "need": r3(side("high", "need")),
                "support_part": r3(side("high", "support_part")),
                "approval_pts": r3(side("high", "approval_pts")),
                "relief_pts": r3(side("high", "relief_pts")),
                "approval_end": r3(side("high", "approval_end")),
                "relief_end": r3(side("high", "relief_end")),
                "rent_pct": r3(side("high", "rent_pct")),
                "homes_pct": r3(side("high", "homes_pct")),
                "unemployment_pts": r3(side("high", "unemployment_pts")),
            },
            "low": {
                "need": r3(side("low", "need")),
                "support_part": r3(side("low", "support_part")),
                "approval_pts": r3(side("low", "approval_pts")),
                "relief_pts": r3(side("low", "relief_pts")),
                "approval_end": r3(side("low", "approval_end")),
                "relief_end": r3(side("low", "relief_end")),
                "rent_pct": r3(side("low", "rent_pct")),
                "homes_pct": r3(side("low", "homes_pct")),
                "unemployment_pts": r3(side("low", "unemployment_pts")),
            },
            "high_minus_low": {
                "support_part": { "mean": r3(mean(&sp)), "t": r3(t_stat(&sp)), "margin": cfg.margin_support },
                "approval_pts": { "mean": r3(mean(&ap)), "t": r3(t_stat(&ap)), "margin": cfg.margin_approval },
                "relief_pts": { "mean": r3(mean(&rl)), "t": r3(t_stat(&rl)), "margin": cfg.margin_relief },
            },
            "pass": failed.is_empty(),
            "failed": failed,
        }));
    }
    Ok((
        json!({
            "gate": "policy_responsiveness",
            "seeds": cfg.seeds,
            "first_seed": cfg.first_seed,
            "months": cfg.months,
            "policies": policies,
            "failing": failing,
            "rows": rows,
        }),
        failing,
    ))
}

/// The verdicts as a table.
pub fn text(v: &Value) -> String {
    let mut s = format!(
        "policy responsiveness: {} worlds from seed {}, {} months; approval and relief are means over the run (points), \
         t of the high-minus-low difference in brackets; the last month's beside them\n\
         {:<28} {:>3} {:>5} | {:>15} | {:>22} | {:>22} | {:>15} | {:>15} | verdict\n",
        v["seeds"],
        v["first_seed"],
        v["months"],
        "policy",
        "n",
        "need",
        "support hi/lo",
        "approval hi/lo (t)",
        "relief hi/lo (t)",
        "end appr hi/lo",
        "end relief hi/lo",
    );
    for p in v["policies"].as_array().into_iter().flatten() {
        let f = |side: &str, k: &str| p[side][k].as_f64().unwrap_or(0.0);
        let t = |k: &str| p["high_minus_low"][k]["t"].as_f64().unwrap_or(0.0);
        let fails: Vec<String> = p["failed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect();
        s.push_str(&format!(
            "{:<28} {:>3} {:>5} | {:>7.3}/{:>7.3} | {:>6.2}/{:>6.2} ({:>5.1}) | {:>6.2}/{:>6.2} ({:>5.1}) | {:>7.2}/{:>7.2} | {:>7.2}/{:>7.2} | {}\n",
            p["policy"].as_str().unwrap_or(""),
            p["worlds"],
            format!("{:.2}", p["contrast"].as_f64().unwrap_or(0.0)),
            f("high", "support_part"),
            f("low", "support_part"),
            f("high", "approval_pts"),
            f("low", "approval_pts"),
            t("approval_pts"),
            f("high", "relief_pts"),
            f("low", "relief_pts"),
            t("relief_pts"),
            f("high", "approval_end"),
            f("low", "approval_end"),
            f("high", "relief_end"),
            f("low", "relief_end"),
            if fails.is_empty() {
                "pass".to_string()
            } else {
                format!("FAIL {}", fails.join(","))
            }
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One small world, one policy, a short run: the gate runs, is
    /// deterministic, and reads the need term (no balance asserted).
    #[test]
    fn the_gate_runs_on_one_world_and_is_deterministic() {
        let content = crate::lab::load(&crate::lab::runner::content_root(), &[]).expect("content");
        let cfg = Config {
            seeds: 1,
            months: 2,
            only: vec!["policy.affordable_housing".into()],
            min_contrast: 0.0,
            ..Config::default()
        };
        let (a, _) = run(&content, &cfg).expect("runs");
        let (b, _) = run(&content, &cfg).expect("runs");
        assert_eq!(a, b);
        let rows = a["rows"].as_array().expect("rows");
        assert_eq!(rows.len(), 1);
        let r = &rows[0];
        assert!(
            r["high"]["need"].as_f64() >= r["low"]["need"].as_f64(),
            "{r}"
        );
        // Towns of comparable size, and a law in homes a year sized to
        // each: the same homes per resident.
        let people = |side: &str| r[side]["people"].as_f64().expect("people");
        let units = |side: &str| r[side]["params"]["units"].as_f64().expect("units");
        let (h, l) = (people("high"), people("low"));
        assert!(h.max(l) <= cfg.size_ratio * h.min(l), "{r}");
        assert!((units("high") / h - units("low") / l).abs() < 1e-9, "{r}");
        assert!(!text(&a).is_empty());
    }

    /// Need adds to a police law's approval (DEC-092, amended 2026-12-16):
    /// with the template's `need_support` the high-need town's approval
    /// beats the low-need town's by the margin; with it at 0 (need only
    /// scaling a value alignment that is negative on average) it does not.
    /// 16 seeds, approval high / low need: −0.73 / −0.90 at 0, +0.16 /
    /// −0.86 at the content's 0.75 (32 seeds: −0.91 / −0.92, +0.18 /
    /// −0.89).
    #[test]
    fn need_adds_to_a_police_laws_approval() {
        let content = crate::lab::load(&crate::lab::runner::content_root(), &[]).expect("content");
        let police = "policy.police_staffing";
        assert!(content.policies[police].need_support > 0.0);
        let cfg = Config {
            seeds: 8,
            only: vec![police.into()],
            ..Config::default()
        };
        let approval = |v: &Value| {
            let p = &v["policies"][0];
            p["high"]["approval_pts"].as_f64().unwrap_or(0.0)
                - p["low"]["approval_pts"].as_f64().unwrap_or(0.0)
        };
        let (with, failing) = run(&content, &cfg).expect("runs");
        assert!(failing.is_empty(), "{failing:?}: {}", text(&with));
        let mut scaled = (*content).clone();
        if let Some(t) = scaled.policies.get_mut(police) {
            t.need_support = 0.0;
        }
        let (without, _) = run(&Arc::new(scaled), &cfg).expect("runs");
        assert!(
            approval(&with) > approval(&without) + cfg.margin_approval,
            "{}\n{}",
            text(&with),
            text(&without)
        );
    }
}
