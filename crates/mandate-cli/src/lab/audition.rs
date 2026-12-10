//! `mandate-cli lab audition --seed S [--size small|medium|large]`
//! (DEC-101 §5; STAGED_ARCS §6): the draft a new game would offer, with
//! every candidate's four terms, variety and weighted score, and why the
//! three were chosen.
//!
//! The audition is the engine's (`mandate_sim::arcs::audition`): this
//! only prints it. With `--cost` it also times it (the cost table of
//! §6.8): world generation, the scan (and its slices, one worker message
//! each in the game), each fork and the whole, and the
//! memory a state and a fork take. The figures are the lab's and vary by
//! machine; everything else is a pure function of the seed and the
//! arguments.
//!
//! With `--probe` it runs the draft probe instead of one world: the 16
//! small worlds and 3 medium the draft's tests use, each timed, and what
//! their drafts hold together ([`probe`]): templates and kinds drafted,
//! drafts short of three kinds, kinds repeated, months ahead, the cost.
//!
//! The wall clock (DEC-041 forbids it in the simulation) is read here
//! only to time the engine from outside, under `--cost`: no figure it
//! gives reaches a state, a draw or the draft.
#![allow(clippy::disallowed_types)]

use mandate_content::ContentBundle;
use mandate_sim::arcs::audition::{self, Auditioned, Draft, Params, SizeClass};
use mandate_sim::arcs::score::{Escalation, Pacing, Visibility};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Instant;

pub struct AuditionArgs {
    pub seed: u64,
    pub size: WorldSize,
    pub scenario: Option<String>,
    /// Overrides of the size's defaults.
    pub candidates: Option<usize>,
    pub second_pass: Option<usize>,
    pub horizon_weeks: Option<u32>,
    pub enforce_floors: bool,
    pub cost: bool,
}

fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn ms(t: Instant) -> f64 {
    (t.elapsed().as_secs_f64() * 1e5).round() / 100.0
}

fn size_class(s: WorldSize) -> SizeClass {
    match s {
        WorldSize::Small => SizeClass::Small,
        WorldSize::Medium => SizeClass::Medium,
        WorldSize::Large => SizeClass::Large,
    }
}

fn candidate(i: usize, a: &Auditioned, offered: Option<usize>) -> Value {
    let c = &a.candidate;
    let s = a.score.as_ref();
    let term = |e: &Escalation, v: &Visibility, p: &Pacing| {
        json!({
            "escalation": { "value": r3(e.value()), "stages": e.stages, "peak_heat": r3(f64::from(e.peak_heat)), "turned": e.turned },
            "visibility": { "value": r3(v.value()), "entries": v.entries, "seen": v.seen },
            "pacing": { "value": r3(p.value()), "beat_on_turn_1": p.beat_on_turn_1, "turns_to_turn": p.turned, "longest_gap": p.longest_gap, "turns_to_exit": p.exit, "horizon_turns": p.horizon },
        })
    };
    json!({
        "index": i,
        "offered": offered,
        "town": c.town.0,
        "template": c.template,
        "kind": c.kind,
        "title_key": c.title_key,
        "situation": match &c.situation {
            audition::Situation::Live { run, stage } => json!({ "live": { "run": run, "stage": stage } }),
            audition::Situation::Holds => json!("holds"),
        },
        "args": c.args,
        "arrival": { "run": a.arrival.run.map(|r| r.0), "first_beat": a.arrival.first_beat, "post": a.arrival.post.map(|p| format!("{p:?}")), "stands": a.arrival.stands, "opens": a.arrival.opens.0, "pitch_args": a.arrival.args },
        "opening": { "matter": c.opening.matter, "post": c.opening.post, "town_class": c.opening.town_class },
        "material": c.material,
        "second_pass": a.second_pass(),
        "error": a.error,
        "exits": a.forks.iter().map(|f| json!({ "who": f.kind.key(), "raised": f.trace.raised, "path": f.trace.entries.iter().map(|e| e.stage.clone()).collect::<Vec<_>>(), "exit": f.trace.exit_id() })).collect::<Vec<_>>(),
        "score": s.map(|s| {
            let mut t = term(&s.escalation, &s.visibility, &s.pacing);
            t["agency"] = match &s.agency {
                Some(a) => json!({ "value": r3(a.value()), "passive_engaged_exits_differ": a.passive_engaged_differ, "contrarian_engaged_exits_differ": a.contrarian_engaged_differ, "distance": r3(a.distance) }),
                None => Value::Null,
            };
            t["variety"] = json!(r3(s.variety));
            t["first_pass"] = json!(r3(s.first_pass));
            t["total"] = json!(r3(s.total));
            t["escalates"] = json!(s.escalates);
            t["floors"] = json!({ "agency": s.floors.agency, "visibility": s.floors.visibility, "first_beat": s.floors.first_beat });
            t
        }),
    })
}

/// The distinct kinds, in order of first appearance.
fn kinds<'a>(ks: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for k in ks {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

fn report(d: &Draft) -> Value {
    json!({
        "months_ahead": d.months_ahead,
        "found": d.found,
        "forks": d.forks,
        "fork_days": d.fork_days,
        "digest": audition::digest(d),
        "draft": d.offered().map(|a| json!({ "town": a.candidate.town.0, "template": a.candidate.template, "kind": a.candidate.kind, "total": a.score.as_ref().map(|s| r3(s.total)) })).collect::<Vec<_>>(),
        "kinds_repeated": audition::kinds_repeated(d),
        "kinds_kept": kinds(d.auditioned.iter().map(|a| a.candidate.kind.as_str())),
        // The challenger's opening (DEC-101 amended): its index among the
        // candidates, and whether it is among the three.
        "challenger": d.challenger,
        "challenger_offered": d.challenger_offered(),
        "challenger_days_ahead": d.challenger().map(|a| d.opens.days_until(a.arrival.opens)),
        "candidates": d.auditioned.iter().enumerate().map(|(i, a)| candidate(i, a, d.openings.iter().position(|x| *x == i))).collect::<Vec<_>>(),
    })
}

pub fn run(content: &Arc<ContentBundle>, a: &AuditionArgs) -> Result<Value, String> {
    let t0 = Instant::now();
    let e = generate(
        &WorldConfig {
            seed: a.seed,
            size: a.size,
            scenario: a.scenario.clone(),
        },
        content.clone(),
    )
    .map_err(|e| e.to_string())?;
    let worldgen_ms = ms(t0);
    let mut p = Params::for_size(size_class(a.size));
    if let Some(k) = a.candidates {
        p.candidates = k;
    }
    if let Some(k) = a.second_pass {
        p.second_pass = k;
    }
    if let Some(w) = a.horizon_weeks {
        p.horizon_weeks = w;
    }
    p.enforce_floors = a.enforce_floors;
    let params = json!({ "candidates": p.candidates, "second_pass": p.second_pass, "horizon_weeks": p.horizon_weeks, "scan_months": p.scan_months, "enforce_floors": p.enforce_floors });
    let hash_before = e.state_hash();
    let st = e.state();
    let t_scan = Instant::now();
    let found = audition::scan(st, content, &p.recent).len();
    let scan_ms = ms(t_scan);
    let t_all = Instant::now();
    // The forward scan a slice at a time, as the game's worker runs it
    // (one message each), each slice timed.
    let mut scan = audition::Scan::new(content, p);
    let mut slice_ms = Vec::new();
    loop {
        let t = Instant::now();
        let done = scan.step(st)?;
        slice_ms.push(ms(t));
        if done {
            break;
        }
    }
    let frames_tried = scan.frames_tried();
    let mut au = scan.audition(st)?;
    let begin_ms = ms(t_all);
    let mut fork_ms = Vec::new();
    loop {
        let t = Instant::now();
        let more = au.step();
        fork_ms.push(ms(t));
        if !more {
            break;
        }
    }
    let d = au.finish();
    let total_ms = ms(t_all);
    if e.state_hash() != hash_before {
        return Err("the audition changed the real state".into());
    }
    let mut out = json!({
        "seed": a.seed,
        "size": format!("{:?}", a.size).to_lowercase(),
        "home": mandate_sim::player::home(st).map(|m| m.0),
        "params": params,
        "found_at_start": found,
        "state_hash": hash_before,
        "audition": report(&d),
    });
    if a.cost {
        // The forks are played a slice a step (`FORK_SLICE_DAYS`).
        let forks = f64::from(d.forks.max(1));
        let fork_total: f64 = fork_ms.iter().sum();
        let fork_months = d.fork_days as f64 / 30.0;
        let state_bytes = serde_json::to_vec(st).map(|v| v.len()).unwrap_or(0);
        out["cost"] = json!({
            "worldgen_ms": worldgen_ms,
            "scan_ms": scan_ms,
            "begin_ms": begin_ms,
            "scan_slices": slice_ms.len(),
            "scan_slice_ms_max": slice_ms.iter().copied().fold(0.0, f64::max),
            "scan_frames_tried": frames_tried,
            "forks": d.forks,
            "fork_ms_mean": r3(fork_total / forks),
            "fork_slices": fork_ms.len(),
            "fork_slice_ms_max": fork_ms.iter().copied().fold(0.0, f64::max),
            "fork_month_ms": r3(fork_total / fork_months.max(1.0)),
            "audition_ms": total_ms,
            "state_json_bytes": state_bytes,
            "max_rss_kb": max_rss_kb(),
        });
    }
    Ok(out)
}

/// The process's peak resident memory (Linux; `None` elsewhere).
fn max_rss_kb() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines()
        .find(|l| l.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

/// One line a candidate, for `--text`.
pub fn text(v: &Value) -> String {
    let mut out = String::new();
    let a = &v["audition"];
    out.push_str(&format!(
        "seed {} ({}), home town {}: {} found, {} auditioned, {} forks, {} months ahead\n",
        v["seed"],
        v["size"].as_str().unwrap_or(""),
        v["home"],
        a["found"],
        a["candidates"].as_array().map_or(0, |x| x.len()),
        a["forks"],
        a["months_ahead"],
    ));
    out.push_str("  #  town  template               offer  E      V      P      A      N      total  esc  floors(A,V,1)\n");
    for c in a["candidates"].as_array().into_iter().flatten() {
        let s = &c["score"];
        let f = |k: &str| {
            s[k]["value"]
                .as_f64()
                .map_or("  -  ".to_string(), |x| format!("{x:.3}"))
        };
        out.push_str(&format!(
            "  {:<2} {:<5} {:<22} {:<6} {} {} {} {} {:.3}  {:.3}  {:<4} {}{}{}\n",
            c["index"],
            c["town"],
            format!(
                "{}{}",
                c["template"].as_str().unwrap_or(""),
                if c["arrival"]["stands"].as_bool().unwrap_or(false) {
                    " (stands)"
                } else {
                    ""
                }
            ),
            c["offered"]
                .as_u64()
                .map_or("-".into(), |x| (x + 1).to_string()),
            f("escalation"),
            f("visibility"),
            f("pacing"),
            f("agency"),
            s["variety"].as_f64().unwrap_or(0.0),
            s["total"].as_f64().unwrap_or(0.0),
            if s["escalates"].as_bool().unwrap_or(false) {
                "yes"
            } else {
                "no"
            },
            if s["floors"]["agency"].as_bool().unwrap_or(false) {
                "y"
            } else {
                "n"
            },
            if s["floors"]["visibility"].as_bool().unwrap_or(false) {
                "y"
            } else {
                "n"
            },
            if s["floors"]["first_beat"].as_bool().unwrap_or(false) {
                "y"
            } else {
                "n"
            },
        ));
    }
    if let Some(c) = v.get("cost") {
        out.push_str(&format!("  cost: {c}\n"));
    }
    out
}

/// The worlds of the draft probe: the 16 small worlds and 3 medium the
/// draft's tests check (`mandate-wasm/tests/draft.rs`).
pub fn probe_worlds() -> Vec<(u64, WorldSize)> {
    (1..=16)
        .map(|s| (s, WorldSize::Small))
        .chain([11, 12, 13].map(|s| (s, WorldSize::Medium)))
        .collect()
}

/// The draft probe (`lab audition --probe`): [`run`] with `--cost` over
/// [`probe_worlds`], and what the drafts hold together.
pub fn probe(content: &Arc<ContentBundle>, a: &AuditionArgs) -> Result<Value, String> {
    use std::collections::BTreeMap;
    let mut templates: BTreeMap<String, u32> = BTreeMap::new();
    let mut kinds_drafted: BTreeMap<String, u32> = BTreeMap::new();
    let mut worlds = Vec::new();
    let mut months = Vec::new();
    let mut short_kept = Vec::new();
    let mut short_drafts = Vec::new();
    let mut repeated = 0u64;
    let (mut challengers, mut challengers_offered) = (0u32, 0u32);
    let mut sizes: BTreeMap<usize, u32> = BTreeMap::new();
    let (mut audition_ms, mut longest, mut scan_longest) = (Vec::new(), 0.0f64, 0.0f64);
    let (mut frames, mut forks) = (0u64, 0u64);
    for (seed, size) in probe_worlds() {
        let v = run(
            content,
            &AuditionArgs {
                seed,
                size,
                scenario: a.scenario.clone(),
                candidates: a.candidates,
                second_pass: a.second_pass,
                horizon_weeks: a.horizon_weeks,
                enforce_floors: a.enforce_floors,
                cost: true,
            },
        )?;
        let au = &v["audition"];
        let name = format!("{}-{seed}", v["size"].as_str().unwrap_or(""));
        let draft = au["draft"].as_array().cloned().unwrap_or_default();
        let mut ks: Vec<String> = Vec::new();
        for o in &draft {
            let t = o["template"].as_str().unwrap_or("").to_string();
            let k = o["kind"].as_str().unwrap_or("").to_string();
            *templates.entry(t).or_default() += 1;
            if !ks.contains(&k) {
                *kinds_drafted.entry(k.clone()).or_default() += 1;
                ks.push(k);
            }
        }
        *sizes.entry(draft.len()).or_default() += 1;
        if ks.len() < 3 {
            short_drafts.push(name.clone());
        }
        if au["kinds_kept"].as_array().map_or(0, Vec::len) < 3 {
            short_kept.push(name.clone());
        }
        repeated += au["kinds_repeated"].as_u64().unwrap_or(0);
        let challenger = if au["challenger_offered"].as_bool().unwrap_or(false) {
            "offered"
        } else if au["challenger"].is_null() {
            "none"
        } else {
            "outright"
        };
        challengers += u32::from(challenger != "none");
        challengers_offered += u32::from(challenger == "offered");
        let m = au["months_ahead"].as_u64().unwrap_or(0);
        months.push(m);
        let c = &v["cost"];
        let f = |k: &str| c[k].as_f64().unwrap_or(0.0);
        audition_ms.push(f("audition_ms"));
        longest = longest
            .max(f("fork_slice_ms_max"))
            .max(f("scan_slice_ms_max"));
        scan_longest = scan_longest.max(f("scan_slice_ms_max"));
        frames += c["scan_frames_tried"].as_u64().unwrap_or(0);
        forks += c["forks"].as_u64().unwrap_or(0);
        worlds.push(json!({
            "world": name,
            "months_ahead": m,
            "draft": draft.iter().map(|o| o["template"].clone()).collect::<Vec<_>>(),
            "kinds": ks,
            "kinds_kept": au["kinds_kept"],
            "challenger": challenger,
            "challenger_days_ahead": au["challenger_days_ahead"],
            "audition_ms": f("audition_ms"),
        }));
    }
    let mut sorted = months.clone();
    sorted.sort_unstable();
    let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0);
    let mut ms_sorted = audition_ms.clone();
    ms_sorted.sort_by(f64::total_cmp);
    Ok(json!({
        "worlds": worlds,
        "templates": templates,
        "kinds": kinds_drafted,
        "draft_sizes": sizes,
        "drafts_short_of_three_kinds": short_drafts,
        "worlds_keeping_fewer_than_three_kinds": short_kept,
        "kinds_repeated": repeated,
        "challenger": { "worlds": challengers, "offered": challengers_offered },
        "months_ahead": { "median": median, "max": sorted.last().copied().unwrap_or(0) },
        "cost": {
            "audition_ms_total": r3(audition_ms.iter().sum()),
            "audition_ms_median": ms_sorted.get(ms_sorted.len() / 2).copied().unwrap_or(0.0),
            "audition_ms_max": ms_sorted.last().copied().unwrap_or(0.0),
            "longest_message_ms": longest,
            "scan_slice_ms_max": scan_longest,
            "frames_tried": frames,
            "forks": forks,
        },
    }))
}

/// The probe as a table, for `--text`.
pub fn probe_text(v: &Value) -> String {
    let mut out = String::new();
    for w in v["worlds"].as_array().into_iter().flatten() {
        let list = |k: &str| {
            w[k].as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" / ")
        };
        out.push_str(&format!(
            "  {:<10} m{:<3} {:<58} {:<28} {:<8} {:>7.0} ms\n",
            w["world"].as_str().unwrap_or(""),
            w["months_ahead"],
            list("draft"),
            list("kinds"),
            w["challenger"].as_str().unwrap_or(""),
            w["audition_ms"].as_f64().unwrap_or(0.0),
        ));
    }
    for k in [
        "templates",
        "kinds",
        "draft_sizes",
        "drafts_short_of_three_kinds",
        "worlds_keeping_fewer_than_three_kinds",
        "kinds_repeated",
        "challenger",
        "months_ahead",
        "cost",
    ] {
        out.push_str(&format!("{k}: {}\n", v[k]));
    }
    out
}
