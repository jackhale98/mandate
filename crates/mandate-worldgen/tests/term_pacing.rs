#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The term probe (report only; `cargo test -p mandate-worldgen --test
//! term_pacing -- --ignored --nocapture`): twelve small worlds, each begun
//! on its draft's best opening (`arcs::audition` + `arcs::opening::open`)
//! and played for one four-year term (104 fortnightly turns) by the
//! engaged stand-in, recording every turn which arcs ran at the player's
//! home. It prints, per world and in all: the stories a term, the turns
//! with none at home, the longest stretch without one, the first turn of
//! each calendar story (the budget round, the rival, the favour) and the
//! turn the opening's own run ended. The figures are in
//! `docs/development/progress/2026-12-02-term-pacing.md`; nothing here is
//! a gate (STAGED_ARCS §6's pacing bar is a tuning target, rule 11).

use mandate_sim::arcs::audition::{self, Params};
use mandate_sim::arcs::opening::{self, OpeningChoice};
use mandate_sim::standin::{self, Career, Kind};
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{pack, world};
use std::collections::BTreeMap;
use std::sync::Arc;

const SEEDS: std::ops::RangeInclusive<u64> = 1..=12;
const TURNS: u32 = 104;
const CALENDAR: [&str; 3] = ["arc.budget_round", "arc.rival", "arc.favour_debt"];

#[derive(Default)]
struct World {
    opening: String,
    opening_ended: Option<u32>,
    stories: usize,
    empty: u32,
    longest_gap: u32,
    first: BTreeMap<String, u32>,
    /// Stories a quiet home was given (`arc_quiet`).
    rescues: u32,
    /// How each calendar story told in the term ended (`template:exit`).
    exits: Vec<String>,
    log: Vec<String>,
}

fn probe(seed: u64) -> World {
    let c = Arc::new(pack());
    let base = world(&c, seed);
    let d = audition::audition(base.state(), &c, Params::for_state(base.state())).unwrap();
    // `TERM_PROBE_OPENINGS=arc.plant_closure,arc.developer,…` (one a seed,
    // from seed 1): that template's opening where the draft offers it, so
    // two builds are compared on the same stories.
    let want = std::env::var("TERM_PROBE_OPENINGS").ok().and_then(|s| {
        s.split(',')
            .nth(usize::try_from(seed).ok()?.checked_sub(1)?)
            .map(String::from)
    });
    let a = d
        .offered()
        .find(|a| want.as_deref() == Some(a.candidate.template.as_str()))
        .or_else(|| d.offered().next())
        .expect("an opening");
    let choice = OpeningChoice {
        months_ahead: d.months_ahead,
        town: a.candidate.town.0,
        template: a.candidate.template.clone(),
    };
    let mut e = base;
    let arrival = opening::open(&mut e, &choice).unwrap();
    let opening_run = arrival.run;
    let home = Jurisdiction::town(mandate_sim::player::home(e.state()).unwrap());
    let mut w = World {
        opening: choice.template.clone(),
        ..World::default()
    };
    let mut seen: Vec<u32> = Vec::new();
    let mut gap = 0;
    let mut career = Career::new(Kind::Engaged);
    for t in 0..TURNS {
        let from = e.state().calendar.date;
        let at_start: Vec<(u32, String)> = e
            .state()
            .arcs
            .at(home)
            .map(|r| (r.id.0, r.template.clone()))
            .collect();
        if standin::step(&mut e, &mut career) == standin::Stepped::Over {
            break;
        }
        let st = e.state();
        w.rescues += st
            .events
            .iter()
            .filter(|ev| ev.date > from)
            .filter(|ev| {
                matches!(&ev.kind, mandate_sim::events::EventKind::DirectorIntervention { lever, .. } if lever == "arc_quiet")
            })
            .count() as u32;
        let mut now: Vec<(u32, String)> = at_start;
        now.extend(st.arcs.at(home).map(|r| (r.id.0, r.template.clone())));
        now.extend(
            st.arcs
                .past
                .iter()
                .filter(|p| p.at == home && p.ended > from)
                .map(|p| (p.id.0, p.template.clone())),
        );
        now.sort();
        now.dedup();
        if let Some(r) = opening_run
            && w.opening_ended.is_none()
            && st.arcs.run(r).is_none()
        {
            w.opening_ended = Some(t);
        }
        if now.is_empty() {
            w.empty += 1;
            gap += 1;
            w.longest_gap = w.longest_gap.max(gap);
        } else {
            gap = 0;
        }
        for (id, tpl) in &now {
            if !seen.contains(id) {
                seen.push(*id);
                if CALENDAR.contains(&tpl.as_str()) {
                    w.first.entry(tpl.clone()).or_insert(t);
                }
            }
        }
        let short = |t: &str| {
            t.trim_start_matches("arc.")
                .chars()
                .take(4)
                .collect::<String>()
        };
        let mut line = now
            .iter()
            .map(|(_, t)| short(t))
            .collect::<Vec<_>>()
            .join("+");
        // Why each template is not raised at home, in a turn with none
        // (`TERM_PROBE_LOG=2`).
        if now.is_empty() && std::env::var("TERM_PROBE_LOG").as_deref() == Ok("2") {
            let c = e.content().clone();
            let why: Vec<String> = c
                .arcs
                .iter()
                .map(|d| {
                    let h = mandate_sim::arcs::step::held(e.state(), &c, home, &d.id);
                    format!("{}={h:?}", short(&d.id))
                })
                .collect();
            line = format!("[{}]", why.join(","));
        }
        w.log.push(line);
    }
    w.stories = seen.len();
    for p in &e.state().arcs.past {
        if p.at == home && seen.contains(&p.id.0) && CALENDAR.contains(&p.template.as_str()) {
            w.exits.push(format!(
                "{}:{}",
                p.template.trim_start_matches("arc."),
                p.exit
            ));
        }
    }
    w
}

#[test]
#[ignore = "report only: the term probe (a few minutes)"]
fn a_term_of_stories_at_home() {
    let mut all = Vec::new();
    for seed in SEEDS {
        let w = probe(seed);
        println!(
            "seed {seed:>2}: opening {:<22} ended {:>4} stories {:>2} empty {:>3} gap {:>2} quiet {} first {:?}",
            w.opening,
            w.opening_ended.map_or("-".into(), |t| t.to_string()),
            w.stories,
            w.empty,
            w.longest_gap,
            w.rescues,
            w.first
        );
        if std::env::var("TERM_PROBE_LOG").is_ok() {
            for (t, s) in w.log.iter().enumerate() {
                print!("{t}:{s} ");
            }
            println!();
        }
        all.push(w);
    }
    let n = all.len() as f64;
    let mean = |f: &dyn Fn(&World) -> f64| all.iter().map(f).sum::<f64>() / n;
    println!(
        "mean stories {:.1}, turns with none {:.1}% , longest gap mean {:.1} max {}",
        mean(&|w| w.stories as f64),
        100.0 * mean(&|w| f64::from(w.empty)) / f64::from(TURNS),
        mean(&|w| f64::from(w.longest_gap)),
        all.iter().map(|w| w.longest_gap).max().unwrap_or(0)
    );
    for tpl in CALENDAR {
        let firsts: Vec<u32> = all
            .iter()
            .filter_map(|w| w.first.get(tpl).copied())
            .collect();
        let mut distinct = firsts.clone();
        distinct.sort_unstable();
        distinct.dedup();
        println!(
            "{tpl}: first turn in {} worlds, range {:?}..{:?}, {} distinct: {firsts:?}",
            firsts.len(),
            firsts.iter().min(),
            firsts.iter().max(),
            distinct.len()
        );
    }
    let mut exits: BTreeMap<&str, u32> = BTreeMap::new();
    for x in all.iter().flat_map(|w| w.exits.iter()) {
        *exits.entry(x.as_str()).or_insert(0) += 1;
    }
    println!("calendar stories' exits: {exits:?}");
    println!(
        "openings ended before turn 2: {} of {}",
        all.iter()
            .filter(|w| w.opening_ended.is_some_and(|t| t < 2))
            .count(),
        all.len()
    );
}

/// Every opening drafted in 24 small worlds, played two turns by the
/// engaged stand-in: the run the player chose is still live after turn 1
/// (STAGED_ARCS correction 30).
#[test]
#[ignore = "report only: every drafted opening, two turns (a few minutes)"]
fn every_opening_lasts_past_its_first_turn() {
    let c = Arc::new(pack());
    let mut short = Vec::new();
    let mut n = 0;
    for seed in 1..=24u64 {
        let base = world(&c, seed);
        let d = audition::audition(base.state(), &c, Params::for_state(base.state())).unwrap();
        for a in d.offered() {
            n += 1;
            let mut e = mandate_sim::Engine::from_state(base.state().clone(), c.clone()).unwrap();
            let choice = OpeningChoice {
                months_ahead: d.months_ahead,
                town: a.candidate.town.0,
                template: a.candidate.template.clone(),
            };
            let run = opening::open(&mut e, &choice).unwrap().run.unwrap();
            let mut career = Career::new(Kind::Engaged);
            for t in 0..2 {
                standin::step(&mut e, &mut career);
                if e.state().arcs.run(run).is_none() {
                    let exit = e
                        .state()
                        .arcs
                        .past
                        .iter()
                        .find(|p| p.id == run)
                        .map(|p| p.exit.clone());
                    short.push(format!(
                        "seed {seed} {} ended on turn {t}: {exit:?}",
                        choice.template
                    ));
                    break;
                }
            }
        }
    }
    println!("{} of {n} openings ended before turn 2", short.len());
    for s in &short {
        println!("  {s}");
    }
    assert!(short.is_empty(), "{short:#?}");
}
