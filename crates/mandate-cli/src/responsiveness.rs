//! The policy responsiveness lab gate (M6_ENGINE_CONTRACTS §2.22, task F7):
//! a law aimed at a need a town has should matter more than the same law
//! where the need is not.
//!
//! For each standard policy that names the worries it answers, in each of
//! `--seeds` small worlds: the town that needs it most and the town that
//! needs it least (residents' mean level of its addressed worries, the
//! need term's own reading) at month 1. The law is enacted at its defaults
//! in both towns of one fork and compared with an untouched fork after
//! `--months`:
//!
//! - **support:** its anticipated support with the need term against value
//!   alignment alone, in each town (the need part of support, no twin);
//! - **approval:** the change in approval of the town hall (points);
//! - **relief:** how far the addressed worries fell (points of level).
//!
//! A policy passes when, over the worlds, the high-need town's figure
//! beats the low-need town's by at least the margin on approval and on
//! relief (the support part is reported beside them). Policy families
//! bind to the town and are not enacted by the lab; they share the need
//! term's code (`mandate_sim::policy::need`) and are not gated here.
//! Margins are placeholders until the M6 tuning pass (TUNING_QUEUE).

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
    let mut base = g.fork()?;
    base.run_to(end, &[], &mut Vec::new());
    let mut rows = Vec::new();
    for t in covered(content, cfg) {
        let st = g.e.state();
        let read: Vec<(u32, Reading)> = towns
            .iter()
            .map(|m| (*m, reading(content, st, t, *m)))
            .collect();
        // Most and least need; ties to the lower town id.
        let hi = read
            .iter()
            .fold(None::<&(u32, Reading)>, |b, x| match b {
                Some(y) if y.1.level >= x.1.level => Some(y),
                _ => Some(x),
            })
            .ok_or("no towns")?;
        let lo = read
            .iter()
            .fold(None::<&(u32, Reading)>, |b, x| match b {
                Some(y) if y.1.level <= x.1.level => Some(y),
                _ => Some(x),
            })
            .ok_or("no towns")?;
        let contrast = hi.1.level - lo.1.level;
        if contrast < cfg.min_contrast || hi.0 == lo.0 {
            rows.push(json!({ "policy": t.id, "seed": seed, "skipped": "contrast", "contrast": r3(contrast) }));
            continue;
        }
        let mut x = g.fork()?;
        for town in [hi.0, lo.0] {
            x.intervene(&Intervention::Policy {
                template: t.id.to_string(),
                town,
                params: BTreeMap::new(),
            })?;
        }
        x.run_to(end, &[], &mut Vec::new());
        let (bs, xs) = (base.e.state(), x.e.state());
        let side = |m: u32, r: &Reading| {
            json!({
                "town": m,
                "need": r3(r.level),
                "support": r3(r.support),
                "blind": r3(r.blind),
                "support_part": r3(r.support - r.blind),
                "approval_pts": r3((approval(xs, m) - approval(bs, m)) * 100.0),
                "relief_pts": r3((worry(bs, t, m) - worry(xs, t, m)) * 100.0),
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
            },
            "low": {
                "need": r3(side("low", "need")),
                "support_part": r3(side("low", "support_part")),
                "approval_pts": r3(side("low", "approval_pts")),
                "relief_pts": r3(side("low", "relief_pts")),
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
        "policy responsiveness: {} worlds from seed {}, {} months\n\
         {:<28} {:>3} {:>6} | {:>17} | {:>17} | {:>17} | verdict\n",
        v["seeds"],
        v["first_seed"],
        v["months"],
        "policy",
        "n",
        "need",
        "support hi/lo",
        "approval hi/lo",
        "relief hi/lo"
    );
    for p in v["policies"].as_array().into_iter().flatten() {
        let f = |side: &str, k: &str| p[side][k].as_f64().unwrap_or(0.0);
        let fails: Vec<String> = p["failed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect();
        s.push_str(&format!(
            "{:<28} {:>3} {:>6} | {:>8.3}/{:>8.3} | {:>8.2}/{:>8.2} | {:>8.2}/{:>8.2} | {}\n",
            p["policy"].as_str().unwrap_or(""),
            p["worlds"],
            format!("{:.2}", p["contrast"].as_f64().unwrap_or(0.0)),
            f("high", "support_part"),
            f("low", "support_part"),
            f("high", "approval_pts"),
            f("low", "approval_pts"),
            f("high", "relief_pts"),
            f("low", "relief_pts"),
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
        assert!(!text(&a).is_empty());
    }
}
