#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The reach probe (report only; `cargo test --release -p mandate-worldgen
//! --test arc_reach -- --ignored --nocapture`, `ARC_REACH_SEEDS=32` for
//! more worlds): how often each story's `raise` holds at the player's home
//! over the first term, and how often it is raised there, in small worlds
//! played idle (the grader's worlds, `arcs grade`). For each template and
//! world: the turns its `raise` holds (each of its conditions apart), the
//! first turn it holds and the first it is raised, and on the turns it
//! holds but is not raised, why (`arcs::step::held`). The figures are in
//! `docs/development/progress/2026-12-02-arc-reach.md`; nothing here is a
//! gate.

use mandate_content::Condition;
use mandate_core::math::PortableFloat;
use mandate_sim::arcs::step::{self, Held};
use mandate_sim::condition::{self, Args, Ctx};
use mandate_sim::events::EventKind;
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{end_turn, pack, world};
use std::collections::BTreeMap;
use std::sync::Arc;

const TEMPLATES: [&str; 8] = [
    "arc.zoning",
    "arc.buyer",
    "arc.team",
    "arc.institution",
    "arc.fiscal_hole",
    "arc.developer",
    "arc.strike",
    "arc.heatwave",
];
/// A term of fortnightly turns.
const TURNS: u32 = 104;
/// The grader's wait (`arcs grade --wait-months 14`), in days.
const GRADER_DAYS: u32 = 14 * 30 + 6;

#[derive(Default, Clone)]
struct Row {
    /// Turns the whole `raise` holds, in the grader's window and in the term.
    holds_14: u32,
    holds: u32,
    /// Turns each condition holds (in order).
    each: Vec<u32>,
    first_holds: Option<u32>,
    first_raised: Option<u32>,
    raised_14: bool,
    raised: u32,
    /// Why it was not raised on turns its `raise` held.
    why: BTreeMap<String, u32>,
}

fn one(
    c: &mandate_content::ContentBundle,
    st: &mandate_sim::state::State,
    at: Jurisdiction,
    cs: &Condition,
) -> bool {
    condition::on_state(st, c, |v| {
        let cx = Ctx::new(v, None, Some(at));
        condition::holds(&cx, cs, &mut Args::new())
    })
}

/// Other reads of the same matters, counted as turns (in the grader's
/// window, in the term), and extremes of the figures the raises read.
#[derive(Default)]
struct Alt {
    turns: BTreeMap<&'static str, (u32, u32)>,
    ext: BTreeMap<&'static str, f64>,
}

impl Alt {
    fn count(&mut self, k: &'static str, holds: bool, in_14: bool) {
        let e = self.turns.entry(k).or_default();
        e.0 += u32::from(holds && in_14);
        e.1 += u32::from(holds);
    }
    fn min(&mut self, k: &'static str, x: f64) {
        let e = self.ext.entry(k).or_insert(f64::INFINITY);
        *e = e.pmin(x);
    }
    fn max(&mut self, k: &'static str, x: f64) {
        let e = self.ext.entry(k).or_insert(f64::NEG_INFINITY);
        *e = e.pmax(x);
    }
}

fn alternatives(
    c: &mandate_content::ContentBundle,
    st: &mandate_sim::state::State,
    at: Jurisdiction,
    in_14: bool,
    a: &mut Alt,
) {
    use mandate_sim::concerns::{self, Scope};
    let m = at.municipality().unwrap();
    let housing = c
        .concerns
        .iter()
        .position(|x| x.id == "concern.housing")
        .unwrap();
    let measured = mandate_content::condition::Worry::Measured;
    let town = concerns::ranked(&st.population, c, &st.world, Scope::town(m), measured);
    let place = concerns::place(&town, housing).map_or(99, |p| p.0 + 1);
    a.min("zoning.town_place", place as f64);
    let hoods: Vec<_> = st.world.municipalities[m.index()].neighborhoods.clone();
    let best_hood = hoods
        .iter()
        .map(|h| {
            let r = concerns::ranked(
                &st.population,
                c,
                &st.world,
                Scope::Neighbourhood(*h),
                measured,
            );
            concerns::place(&r, housing).map_or(99, |p| p.0 + 1)
        })
        .min()
        .unwrap_or(99);
    a.min("zoning.hood_place", best_hood as f64);
    let law = |tpls: &[&str]| {
        let cs: Condition = serde_json::from_value(serde_json::json!({
            "type": "law_in_force", "templates": tpls, "absent": true
        }))
        .unwrap();
        one(c, st, at, &cs)
    };
    let zoning_law = law(&["policy.upzoning", "policy.affordable_housing"]);
    a.count("zoning.town_top1", place == 1, in_14);
    a.count("zoning.town_top1+law", place == 1 && zoning_law, in_14);
    a.count("zoning.hood_top1", best_hood == 1, in_14);
    a.count("zoning.hood_top1+law", best_hood == 1 && zoning_law, in_14);
    a.count("zoning.town_top2+law", place <= 2 && zoning_law, in_14);
    let h = &st.economy.munis[m.index()].housing;
    a.min("developer.town_vac", h.vacancy);
    let hood_min = hood_min_vacancy(h); // HOODS
    a.min("developer.hood_vac", hood_min); // HOODS
    let up = law(&["policy.upzoning"]);
    a.count("developer.town", h.vacancy <= 0.03 && up, in_14);
    a.count("developer.hood", hood_min <= 0.03 && up, in_14); // HOODS
    condition::on_state(st, c, |v| {
        let yl = concerns::indicator(v.r, m.index(), mandate_content::Indicator::YoungLeaving);
        a.max("team.young_leaving", yl);
        let pool =
            mandate_sim::economy::plants::pool_share(&st.economy, c, &st.world, m).unwrap_or(-1.0);
        a.max("buyer.pool_share", pool);
    });
    let fiscal = |from: &str| {
        let cs: Condition =
            serde_json::from_str(&format!(r#"{{ "type": "fiscal", "from": "{from}" }}"#)).unwrap();
        one(c, st, at, &cs)
    };
    a.count("fiscal.services_cut", fiscal("services_cut"), in_14);
    a.count("fiscal.rates_up", fiscal("rates_up"), in_14);
    a.count("fiscal.borrowing", fiscal("borrowing"), in_14);
}

// HOODS
fn hood_min_vacancy(h: &mandate_sim::economy::housing::Housing) -> f64 {
    h.hoods
        .iter()
        .map(|x| x.vacancy)
        .fold(f64::INFINITY, f64::pmin)
}

fn probe(seed: u64) -> (BTreeMap<&'static str, Row>, Vec<String>, Alt) {
    let c = Arc::new(pack());
    let mut e = world(&c, seed);
    // `ARC_REACH_PLAY=engaged`: the engaged stand-in plays (else idle, as the grader).
    let mut career = (std::env::var("ARC_REACH_PLAY").as_deref() == Ok("engaged"))
        .then(|| mandate_sim::standin::Career::new(mandate_sim::standin::Kind::Engaged));
    let home = Jurisdiction::town(mandate_sim::player::home(e.state()).unwrap());
    let start = e.state().calendar.date;
    let mut rows: BTreeMap<&'static str, Row> = BTreeMap::new();
    let mut notes = Vec::new();
    let mut alt = Alt::default();
    for t in 0..TURNS {
        let from = e.state().calendar.date;
        if let Some(car) = career.as_mut() {
            if mandate_sim::standin::step(&mut e, car) == mandate_sim::standin::Stepped::Over {
                break;
            }
        } else {
            end_turn(&mut e);
        }
        let st = e.state();
        let in_14 = start.days_until(st.calendar.date) <= GRADER_DAYS;
        for tpl in TEMPLATES {
            let def = c.arc(tpl).unwrap();
            let row = rows.entry(tpl).or_insert_with(|| Row {
                each: vec![0; def.raise.len()],
                ..Row::default()
            });
            let raised_now = st.events.iter().any(|ev| {
                ev.date > from
                    && matches!(&ev.kind, EventKind::ArcRaised { template, at, .. } if template == tpl && *at == home)
            });
            if raised_now {
                row.raised += 1;
                row.first_raised.get_or_insert(t);
                row.raised_14 |= in_14;
            }
            let mut all = true;
            for (i, cs) in def.raise.iter().enumerate() {
                let h = one(&c, st, home, cs);
                all &= h;
                row.each[i] += u32::from(h);
            }
            if all {
                row.holds += 1;
                row.holds_14 += u32::from(in_14);
                row.first_holds.get_or_insert(t);
                if !raised_now {
                    let why = step::held(st, &c, home, tpl);
                    let k = match why {
                        Some(Held::Full) => {
                            // Who holds the places.
                            let mut live: Vec<String> = st
                                .arcs
                                .at(home)
                                .map(|r| {
                                    format!("{}:{}", r.template.trim_start_matches("arc."), r.stage)
                                })
                                .collect();
                            live.sort();
                            format!("Full[{}]", live.join("+"))
                        }
                        h => format!("{h:?}"),
                    };
                    *row.why.entry(k).or_default() += 1;
                }
            }
        }
        alternatives(&c, st, home, in_14, &mut alt);
        if t % 26 == 25 {
            notes.push(figures(&c, st, home));
        }
    }
    (rows, notes, alt)
}

/// A few of the home's figures the raises read.
fn figures(
    c: &mandate_content::ContentBundle,
    st: &mandate_sim::state::State,
    at: Jurisdiction,
) -> String {
    let m = at.municipality().unwrap();
    condition::on_state(st, c, |v| {
        let cx = Ctx::new(v, None, Some(at));
        let ranked = condition::ranked_worries(
            &cx,
            mandate_content::conversation::ConcernOf::Town,
            mandate_content::condition::Worry::Measured,
        );
        let housing = c
            .concerns
            .iter()
            .position(|x| x.id == "concern.housing")
            .unwrap();
        let place = ranked.iter().position(|i| *i == housing);
        let top: Vec<String> = ranked
            .iter()
            .take(3)
            .map(|i| c.concerns[*i].id.trim_start_matches("concern.").to_string())
            .collect();
        let levels = mandate_sim::concerns::levels_of(
            &st.population,
            c,
            &st.world,
            mandate_sim::concerns::Scope::town(m),
        );
        let h = &st.economy.munis[m.index()].housing;
        let hoods = hood_vacancy(h); // HOODS
        let rb = mandate_sim::concerns::indicator(
            v.r,
            m.index(),
            mandate_content::Indicator::RentBurden,
        );
        let yl = mandate_sim::concerns::indicator(
            v.r,
            m.index(),
            mandate_content::Indicator::YoungLeaving,
        );
        format!(
            "y{} housing#{:?} ({:.3}) top {:?} {:?} rent_burden {:.3} vac {:.3} {hoods} young_leaving {:.4}",
            st.calendar.date.calendar().year,
            place.map(|p| p + 1),
            levels.get(housing).copied().unwrap_or(0.0),
            top,
            ranked
                .iter()
                .take(3)
                .map(|i| format!("{:.3}", levels[*i]))
                .collect::<Vec<_>>(),
            rb,
            h.vacancy,
            yl,
        )
    })
}

// HOODS
fn hood_vacancy(h: &mandate_sim::economy::housing::Housing) -> String {
    let v: Vec<f64> = h.hoods.iter().map(|x| x.vacancy).collect();
    let lo = v.iter().copied().fold(f64::INFINITY, f64::pmin);
    let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::pmax);
    format!("hoods {lo:.3}..{hi:.3}")
}

/// A template's worlds: its `raise` held in the grader's window, in the
/// term; raised in the window, in the term; worlds each condition held;
/// turns held back, by reason.
type Total = (u32, u32, u32, u32, Vec<u32>, BTreeMap<String, u32>);

#[test]
#[ignore = "report only: the reach probe (a few minutes)"]
fn how_often_each_story_is_raised_at_home() {
    let n: u64 = std::env::var("ARC_REACH_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(16);
    let c = pack();
    let mut alt_total: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    let mut total: BTreeMap<&str, Total> = BTreeMap::new();
    for seed in 1..=n {
        let (rows, notes, alt) = probe(seed);
        println!("seed {seed}");
        println!("    alt {:?} ext {:?}", alt.turns, alt.ext);
        for (k, (a, b)) in &alt.turns {
            let e = alt_total.entry(k).or_insert((0, 0));
            e.0 += u32::from(*a > 0);
            e.1 += u32::from(*b > 0);
        }
        for n in &notes {
            println!("    {n}");
        }
        for (tpl, r) in &rows {
            println!(
                "  {:<16} holds {:>3} (14m {:>2}) each {:?} first {:?} raised {} first {:?} why {:?}",
                tpl.trim_start_matches("arc."),
                r.holds,
                r.holds_14,
                r.each,
                r.first_holds,
                r.raised,
                r.first_raised,
                r.why
            );
            let t = total.entry(tpl).or_insert_with(|| {
                (
                    0,
                    0,
                    0,
                    0,
                    vec![0; c.arc(tpl).unwrap().raise.len()],
                    BTreeMap::new(),
                )
            });
            t.0 += u32::from(r.holds_14 > 0);
            t.1 += u32::from(r.holds > 0);
            t.2 += u32::from(r.raised_14);
            t.3 += u32::from(r.raised > 0);
            for (i, x) in r.each.iter().enumerate() {
                t.4[i] += u32::from(*x > 0);
            }
            for (k, x) in &r.why {
                *t.5.entry(k.clone()).or_default() += x;
            }
        }
    }
    println!(
        "\nworlds of {n}: holds in 14 months / in the term; raised in 14 months / in the term; worlds each condition holds; turn-reasons held"
    );
    for (tpl, t) in &total {
        println!(
            "{:<16} holds {:>2} / {:>2}  raised {:>2} / {:>2}  each {:?}  why {:?}",
            tpl.trim_start_matches("arc."),
            t.0,
            t.1,
            t.2,
            t.3,
            t.4,
            t.5
        );
    }
    println!("\nother reads, worlds where they hold (14 months / term):");
    for (k, (a, b)) in &alt_total {
        println!("{k:<24} {a:>2} / {b:>2}");
    }
}
