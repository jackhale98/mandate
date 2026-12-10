//! `mandate-cli lab run|twin`: the experiment runner from the command line;
//! and `lab impact calibrate`, which fits the impact table (`impact.rs`).
//!
//! ```text
//! lab impact calibrate                 the full fit (hours): 16 seeds from 101, six worlds,
//!                                      default and maximum parameters, months 1 and 61, a town of each class
//! lab impact calibrate --refit         the run the shipped table records, again
//! lab impact calibrate --seeds 8 --enact-at 1 --towns home     a smaller fit
//! lab run  --seed 4 --scenario industrial_decline --driver idle --months 60 --sample 0,12,60
//! lab twin --seed 4 --at 1 --policy policy.affordable_housing@home --months 60 --sample 12,60
//! lab twin --seed 4 --at 6 --closure home:0.3 --months 36 --sample 12,36 --hoods
//! ```
//! Interventions (`twin`, or `run` with `--at`): `--policy <template>@<town|home>[,param=v…]`,
//! `--closure <town|home>:<share>`, `--disaster <town|home>:<hazard>:<severity>`,
//! `--recession <depth>:<months>`, `--shock <town|home>:<sector>:<factor>:<months>`,
//! `--set-at <path>=<value>` (repeatable; one intervention). With several,
//! `twin` branches once per intervention.

use super::runner::{self, Driver, Intervention, Plan, Setup};
use mandate_content::ContentBundle;
use mandate_worldgen::WorldSize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(clap::Args, Clone)]
pub struct LabCmd {
    /// `run`, `twin`, `fallible` (FA5: wrong answers by closeness, the
    /// stand-ins that act early or wait, the power shapes and what each
    /// changes in lobbying, K4: `--seeds`, `--first-seed`, `--turns`,
    /// `--text`; report-only), `impact` (with `calibrate`), `impact-report` (twin
    /// terms of one opening under several decision styles: `--seeds`,
    /// `--medium`, `--first-seed`, `--styles`, `--turns`, `--text`;
    /// report-only), `fiscal` (DEC-115: can a
    /// spendthrift break its town in a term, and a careful player never:
    /// `--seeds`, `--first-seed`, `--years`, default 4; report-only), `rate-start` (a start's rating, DEC-102 clause 6:
    /// `--seed`, `--post`, `--seeds-per-start`, `--after-months`,
    /// `--style`), `repetition` (repeats across a returning player's
    /// careers, DEC-100 item 1: `--careers`, `--seeds`, `--years`) or
    /// `audition` (the opening draft, DEC-101 §5: `--seed`, `--size`,
    /// `--candidates`, `--second-pass`, `--horizon-weeks`,
    /// `--enforce-floors`, `--cost`, `--text`; `--probe`: 19 worlds).
    pub mode: String,
    /// `rate-start`: the constitution id of the post the race is for (an
    /// office's or a body's); omitted: the opening, the player's own seat.
    #[arg(long)]
    pub post: Option<String>,
    /// `rate-start`: plays of the race per player, each under its own luck.
    #[arg(long, default_value_t = 8)]
    pub seeds_per_start: u32,
    /// `rate-start`: months the engaged stand-in plays before the race is
    /// rated (default: none for the opening; with `--post`, until the
    /// character's first election is over).
    #[arg(long)]
    pub after_months: Option<u32>,
    /// `rate-start`: the informed bot style that plays beside the stand-in.
    #[arg(long, default_value = super::rate::INFORMED)]
    pub style: String,
    /// `repetition`: consecutive careers per returning player.
    #[arg(long, default_value_t = 5)]
    pub careers: u32,
    /// `repetition`: returning players (default 2). `impact calibrate`:
    /// seeds per world, counted from `--first-seed` (default 16).
    #[arg(long)]
    pub seeds: Option<u64>,
    /// `repetition`: years a career is played.
    #[arg(long, default_value_t = 6)]
    pub years: u32,
    /// `impact`: `calibrate`.
    pub sub: Option<String>,
    #[arg(long, default_value_t = 101)]
    pub first_seed: u64,
    /// `impact calibrate`: only these worlds (`none`, or a scenario's short
    /// id; repeatable); default all.
    #[arg(long)]
    pub world: Vec<String>,
    /// `impact calibrate`: parameter levels, comma-separated (`default`, `max`).
    #[arg(long, default_value = "default,max")]
    pub levels: String,
    /// `impact calibrate`: months at which laws are enacted, comma-separated.
    #[arg(long, default_value = "1,61")]
    pub enact_at: String,
    /// `impact calibrate`: `home`, or `classes` (the home town and one town
    /// of each other settlement class).
    #[arg(long, default_value = "classes")]
    pub towns: String,
    /// `impact calibrate`: run again exactly what the shipped table records.
    #[arg(long)]
    pub refit: bool,
    /// `impact calibrate`: where to write the table (default: the pack's
    /// `impact.jsonc`; `-` prints it instead).
    #[arg(long)]
    pub out: Option<std::path::PathBuf>,
    #[arg(long, default_value_t = 1)]
    pub seed: u64,
    /// Scenario id (`industrial_decline`); omitted = a random country.
    #[arg(long)]
    pub scenario: Option<String>,
    /// `none` (days, no turns), `idle`, or a bot strategy.
    #[arg(long, default_value = "idle")]
    pub driver: String,
    #[arg(long, default_value_t = 60)]
    pub months: u32,
    /// Months to sample, comma-separated (default: every 12 and the end).
    #[arg(long)]
    pub sample: Option<String>,
    /// The month the intervention happens.
    #[arg(long, default_value_t = 1)]
    pub at: u32,
    #[arg(long)]
    pub policy: Vec<String>,
    #[arg(long)]
    pub closure: Vec<String>,
    #[arg(long)]
    pub disaster: Vec<String>,
    #[arg(long)]
    pub recession: Vec<String>,
    #[arg(long)]
    pub shock: Vec<String>,
    /// A fall in demand for one industry: `<town|home|all>:<industry>:<factor>:<months>`
    /// (`all:industry.fishing:0.6:24`).
    #[arg(long = "industry-shock")]
    pub industry_shock: Vec<String>,
    #[arg(long = "set-at")]
    pub set_at: Vec<String>,
    /// Include the home town's neighbourhoods.
    #[arg(long)]
    pub hoods: bool,
    /// `twin`: print both runs in full, not only the difference.
    #[arg(long)]
    pub full: bool,
    /// `audition`: the world's size (`small`, `medium`, `large`).
    #[arg(long, default_value = "small")]
    pub size: String,
    /// `audition`: K, the candidates forked (default by size: 8, 5, 3).
    #[arg(long)]
    pub candidates: Option<usize>,
    /// `audition`: candidates the engaged and contrarian stand-ins play
    /// (default 3; the design's is 5).
    #[arg(long)]
    pub second_pass: Option<usize>,
    /// `audition`: weeks each fork is played (default 39).
    #[arg(long)]
    pub horizon_weeks: Option<u32>,
    /// `audition`: drop candidates under the floors (default: reported only).
    #[arg(long)]
    pub enforce_floors: bool,
    /// `audition`: time it (the cost table; figures vary by machine).
    #[arg(long)]
    pub cost: bool,
    /// `audition`: a table instead of JSON.
    #[arg(long)]
    pub text: bool,
    /// `impact-report`: medium worlds, from `--first-seed` (default 4; small
    /// ones are `--seeds`, default 8).
    #[arg(long)]
    pub medium: Option<u64>,
    /// `impact-report`: the decision styles, comma-separated (default all:
    /// `passive,engaged,contrarian,housing,business,spendthrift,careful,legislator`).
    #[arg(long)]
    pub styles: Option<String>,
    /// `impact-report`: turns to play instead of the player's term.
    /// `fallible`: idle turns before the measures (default 12).
    #[arg(long)]
    pub turns: Option<u32>,
    /// `audition`: the draft probe instead of one world: 16 small worlds
    /// and 3 medium (seeds 1-16, 11-13), timed, with the mix of templates
    /// and kinds drafted, the drafts short of three kinds, months ahead
    /// and the cost (`--seed` and `--size` are ignored).
    #[arg(long)]
    pub probe: bool,
}

fn town(s: &str, home: u32) -> Result<u32, String> {
    if s == "home" {
        Ok(home)
    } else {
        s.parse().map_err(|_| format!("bad town `{s}`"))
    }
}

fn num(s: &str) -> Result<f64, String> {
    s.parse().map_err(|_| format!("bad number `{s}`"))
}

fn interventions(c: &LabCmd, home: u32) -> Result<Vec<Intervention>, String> {
    let mut v = Vec::new();
    for p in &c.policy {
        let (head, rest) = p.split_once(',').unwrap_or((p, ""));
        let (tpl, at) = head.split_once('@').unwrap_or((head, "home"));
        let mut params = BTreeMap::new();
        for kv in rest.split(',').filter(|x| !x.is_empty()) {
            let (k, val) = kv.split_once('=').ok_or(format!("bad param `{kv}`"))?;
            params.insert(k.to_string(), num(val)?);
        }
        v.push(Intervention::Policy {
            template: tpl.to_string(),
            town: town(at, home)?,
            params,
        });
    }
    for x in &c.closure {
        let (t, share) = x.split_once(':').ok_or("--closure <town>:<share>")?;
        v.push(Intervention::PlantClosure {
            town: town(t, home)?,
            sector: None,
            share: num(share)?,
        });
    }
    for x in &c.disaster {
        let p: Vec<&str> = x.split(':').collect();
        if p.len() != 3 {
            return Err("--disaster <town>:<hazard>:<severity>".into());
        }
        v.push(Intervention::Disaster {
            town: town(p[0], home)?,
            hazard: p[1].to_string(),
            severity: num(p[2])?,
        });
    }
    for x in &c.recession {
        let (d, m) = x.split_once(':').ok_or("--recession <depth>:<months>")?;
        v.push(Intervention::Recession {
            depth: num(d)?,
            months: num(m)? as u16,
        });
    }
    for x in &c.shock {
        let p: Vec<&str> = x.split(':').collect();
        if p.len() != 4 {
            return Err("--shock <town>:<sector>:<factor>:<months>".into());
        }
        v.push(Intervention::SectorShock {
            town: town(p[0], home)?,
            sector: p[1].to_string(),
            factor: num(p[2])?,
            months: num(p[3])? as u16,
        });
    }
    for x in &c.industry_shock {
        let p: Vec<&str> = x.split(':').collect();
        if p.len() != 4 {
            return Err("--industry-shock <town|all>:<industry>:<factor>:<months>".into());
        }
        v.push(Intervention::IndustryShock {
            town: if p[0] == "all" {
                None
            } else {
                Some(town(p[0], home)?)
            },
            industry: p[1].to_string(),
            factor: num(p[2])?,
            months: num(p[3])? as u16,
        });
    }
    if !c.set_at.is_empty() {
        let sets = c
            .set_at
            .iter()
            .map(|s| {
                let (k, val) = s.split_once('=').ok_or(format!("bad --set-at `{s}`"))?;
                let val: Value =
                    serde_json::from_str(val).unwrap_or_else(|_| Value::String(val.to_string()));
                Ok((k.to_string(), val))
            })
            .collect::<Result<Vec<_>, String>>()?;
        v.push(Intervention::Set { sets });
    }
    Ok(v)
}

pub fn run(content: Arc<ContentBundle>, c: LabCmd) -> Result<Value, String> {
    match c.mode.as_str() {
        "impact" => return super::impact::run(content, &c),
        // How much the player's decisions change the town and the run
        // (M6_CHECKLIST, "The player's impact"): twin terms of one opening
        // under several styles. Report-only.
        "impact-report" => {
            let styles = match &c.styles {
                Some(s) => s.split(',').map(|x| x.trim().to_string()).collect(),
                None => super::impact_report::STYLES
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            };
            let args = super::impact_report::ReportArgs {
                worlds: super::impact_report::ReportArgs::worlds(
                    c.first_seed,
                    c.seeds.unwrap_or(8),
                    c.medium.unwrap_or(4),
                ),
                styles,
                turns: c.turns,
                quick: false,
            };
            let v = super::impact_report::run(&content, &args)?;
            return Ok(if c.text {
                Value::String(super::impact_report::text(&v))
            } else {
                v
            });
        }
        "rate-start" => {
            return super::rate::rate_start(
                &content,
                &super::rate::RateArgs {
                    seed: c.seed,
                    post: c.post.clone(),
                    plays: c.seeds_per_start,
                    after_months: c.after_months,
                    style: c.style.clone(),
                },
            );
        }
        "audition" => {
            let size = match c.size.as_str() {
                "small" => WorldSize::Small,
                "medium" => WorldSize::Medium,
                "large" => WorldSize::Large,
                s => return Err(format!("unknown size `{s}`: small, medium or large")),
            };
            let args = super::audition::AuditionArgs {
                seed: c.seed,
                size,
                scenario: c.scenario.as_ref().map(|s| {
                    if s.contains('.') {
                        s.clone()
                    } else {
                        format!("scenario.{s}")
                    }
                }),
                candidates: c.candidates,
                second_pass: c.second_pass,
                horizon_weeks: c.horizon_weeks,
                enforce_floors: c.enforce_floors,
                cost: c.cost,
            };
            if c.probe {
                let v = super::audition::probe(&content, &args)?;
                return Ok(if c.text {
                    Value::String(super::audition::probe_text(&v))
                } else {
                    v
                });
            }
            let v = super::audition::run(&content, &args)?;
            return Ok(if c.text {
                Value::String(super::audition::text(&v))
            } else {
                v
            });
        }
        // DEC-115: a spendthrift and a careful probe, a term each
        // (`--seeds`, default 16, from `--first-seed`; `--years`, default
        // 4 here). Report-only.
        "fiscal" => {
            let years = if c.years == 6 { 4 } else { c.years };
            return Ok(super::fiscal::run(
                &content,
                c.first_seed,
                c.seeds.unwrap_or(16),
                years,
            ));
        }
        // FA5 (FALLIBLE_ANSWERS §8, POWER_SHAPES §6 item 5): wrong answers
        // by closeness, acting early against waiting, the shapes and what
        // each changes in lobbying, K4 (`--seeds`, default 16, from
        // `--first-seed`; `--turns`, default 12). Report-only.
        "fallible" => {
            let v = super::fallible::run(
                &content,
                &super::fallible::FallibleArgs {
                    first_seed: c.first_seed,
                    seeds: c.seeds.unwrap_or(16),
                    turns: c.turns.unwrap_or(12),
                },
            );
            return Ok(if c.text {
                Value::String(super::fallible::text(&v))
            } else {
                v
            });
        }
        "repetition" => {
            return super::repetition::repetition(
                &content,
                &super::repetition::RepetitionArgs {
                    careers: c.careers,
                    seeds: c.seeds.unwrap_or(2),
                    years: c.years,
                },
            );
        }
        _ => {}
    }
    let scenario = c.scenario.as_ref().map(|s| {
        if s.contains('.') {
            s.clone()
        } else {
            format!("scenario.{s}")
        }
    });
    let samples: Vec<u32> = match &c.sample {
        Some(s) => s
            .split(',')
            .map(|x| x.trim().parse().map_err(|_| format!("bad month `{x}`")))
            .collect::<Result<_, String>>()?,
        None => (0..=c.months)
            .filter(|m| m % 12 == 0 || *m == c.months)
            .collect(),
    };
    let plan = Plan {
        setup: Setup {
            seed: c.seed,
            size: WorldSize::Small,
            scenario,
        },
        driver: Driver::parse(&c.driver),
        months: c.months,
        samples,
        home_hoods: c.hoods,
    };
    let home = runner::start(&content, &plan)?.home();
    let ivs = interventions(&c, home)?;
    match c.mode.as_str() {
        "run" => {
            let iv = ivs.into_iter().next().map(|x| (c.at, x));
            Ok(serde_json::to_value(runner::run(&content, &plan, iv)?).unwrap_or_default())
        }
        "twin" => {
            let t = runner::twins(&content, &plan, c.at, &ivs)?;
            if c.full {
                return Ok(serde_json::to_value(&t).unwrap_or_default());
            }
            Ok(json!({
                "plan": plan,
                "home": home,
                "base_hash": t.base.state_hash,
                "branches": t.treated.iter().zip(&t.diff).map(|(r, d)| json!({
                    "intervention": r.intervention,
                    "state_hash": r.state_hash,
                    "diff": d.iter().map(|(m, x)| json!({ "month": m, "changed": x })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            }))
        }
        m => Err(format!(
            "lab mode `{m}`: use run, twin, fallible, impact, rate-start, repetition or audition"
        )),
    }
}
