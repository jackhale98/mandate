//! Audit fix 8, part B: the mechanisms that now back three policy texts,
//! each shown in a twin on the home town (the same worlds as topic 1).
//!
//! - **Property tax → housing and rents** ("Homeowners feel it first;
//!   renters see it later in rents"): the property tax at its default
//!   (+0.1 points) against its twin; prices, starts, rents, the stock and
//!   the tax's revenue.
//! - **A rent freeze is a cap**: the emergency rent measure with its freeze
//!   (level 1) against the same measure with none (level 0), so the relief
//!   is in both arms and the difference is the cap; the law is lifted at
//!   month 36 in both, and rents catch up.
//! - **Borrowing costs rise with debt** ("the town's borrowing costs
//!   ease"): a fiscal hole (debt of 1.5 years of revenue) planted in both
//!   arms at month 1, the fiscal bridge enacted in one; the spread, interest
//!   and debt. Beside it, the share of towns paying their tier's spread in
//!   the untouched worlds.

use super::*;
use crate::lab::runner::{Driver, Game, Intervention, Setup, par_map, threads};
use mandate_sim::finance::Revenue;
use mandate_sim::world::MunicipalityId;
use std::collections::BTreeMap;

/// What the twins read from the home town each month.
#[derive(Clone, Copy, Debug, Default)]
struct Probe {
    price: f64,
    rent: f64,
    starts: f64,
    /// Homes started, a year at this month's pace.
    started: f64,
    stock: f64,
    vacancy: f64,
    households: f64,
    /// Property tax booked this month.
    property: f64,
    spread: f64,
    /// Interest booked this month.
    interest: f64,
    debt: f64,
    /// The year-to-date totals the monthly figures are differenced from.
    property_ytd: f64,
    interest_ytd: f64,
    adults: f64,
    /// Adults who moved in from other towns, over about a year.
    arrived: f64,
    /// A middle-class income, nominal.
    income: f64,
    unemployment: f64,
    construction: f64,
    jobs: f64,
    price_level: f64,
    pull: f64,
    /// The roads-and-upkeep worry as the town's residents feel it, and its
    /// place among their worries (1 the strongest).
    upkeep_worry: f64,
    upkeep_rank: f64,
    /// The Infrastructure line and what laws add, against need.
    upkeep_index: f64,
    /// The streets' mean condition, faults waiting, and faults repaired
    /// since the run began.
    condition: f64,
    waiting: f64,
    repaired: f64,
    /// What the town's streets need a year, per resident, at price level 1.
    need_per_head: f64,
}

fn probe(g: &Game, town: u32, last: &Probe) -> Probe {
    let st = g.e.state();
    let mut p = Probe::default();
    if let Some(e) = st.economy.munis.get(town as usize) {
        let h = &e.housing;
        p.price = h.price;
        p.rent = h.rent;
        p.starts = mandate_sim::economy::housing::starts_index(h);
        p.started = h.last_starts * 12.0;
        p.stock = h.stock;
        p.vacancy = h.vacancy;
        p.households = h.households;
        p.income = e.class_income[1];
        p.unemployment = e.unemployment;
        p.jobs = e.total_jobs();
        p.construction = st
            .economy
            .sector_keys
            .iter()
            .zip(&e.sectors)
            .filter(|(k, _)| k.as_str() == "sector.construction")
            .map(|(_, s)| s.jobs)
            .sum();
        p.pull = e.attractiveness;
    }
    p.price_level = st.economy.national.price_level;
    p.arrived = st
        .population
        .flows
        .get(town as usize)
        .map_or(0.0, |f| f.arrived as f64);
    p.adults = st
        .population
        .municipality_groups(&st.world, MunicipalityId(town))
        .iter()
        .sum();
    let mine = |h: mandate_sim::world::NeighborhoodId| {
        st.world
            .neighborhoods
            .get(h.index())
            .is_some_and(|n| n.municipality.0 == town)
    };
    if let (Some(i), Some(c)) = (
        g.content
            .concerns
            .iter()
            .position(|c| c.id == "concern.upkeep"),
        st.population.town_concerns.get(town as usize),
    ) {
        let felt = |i: usize| c.levels.get(i).copied().map_or(0.0, f64::from);
        p.upkeep_worry = felt(i);
        p.upkeep_rank = 1.0 + (0..c.levels.len()).filter(|k| felt(*k) > felt(i)).count() as f64;
    }
    let conditions: Vec<f64> = st
        .upkeep
        .hoods
        .iter()
        .filter(|h| mine(h.hood))
        .map(|h| f64::from(h.condition))
        .collect();
    p.condition = mean(&conditions);
    p.waiting = st
        .upkeep
        .faults
        .iter()
        .filter(|f| mine(f.hood) && !f.fixed())
        .count() as f64;
    p.repaired = st
        .events
        .iter()
        .filter(|e| {
            matches!(&e.kind, mandate_sim::events::EventKind::Fault {
                hood,
                stage: mandate_sim::upkeep::FaultStage::Fixed,
                ..
            } if mine(mandate_sim::world::NeighborhoodId(*hood)))
        })
        .count() as f64;
    if let Some((have, need)) = mandate_sim::upkeep::line(
        &mandate_sim::scheduler::Reads::of_state(st, &g.content),
        MunicipalityId(town),
        mandate_content::BudgetCategory::Infrastructure,
    ) {
        let residents = st
            .population
            .municipality_total(&st.world, MunicipalityId(town));
        p.upkeep_index = have / need.max(1.0);
        p.need_per_head = need / p.price_level.max(0.1) / (residents as f64).max(1.0);
    }
    if let Some(t) = st.finance.local.get(town as usize) {
        // Year-to-date figures restart each January.
        let ytd = t.revenue_ytd[Revenue::PropertyTax as usize].units() as f64;
        let interest = t.interest_ytd.units() as f64;
        let since = |now: f64, before: f64| if now >= before { now - before } else { now };
        p.property = since(ytd, last.property_ytd);
        p.interest = since(interest, last.interest_ytd);
        p.property_ytd = ytd;
        p.interest_ytd = interest;
        p.spread = mandate_sim::finance::spread(&g.content.economy.borrowing, t);
        p.debt = t.debt.units() as f64;
    }
    p
}

/// Run a game month by month to `months`, probing the town each month
/// (index 0 is the month the run starts from). `at(month, game)` may edit
/// the game before the month is stepped.
fn monthly(g: &mut Game, town: u32, months: u32, mut at: impl FnMut(u32, &mut Game)) -> Vec<Probe> {
    let mut out = vec![probe(g, town, &Probe::default())];
    while g.month < months {
        at(g.month, g);
        g.step_month();
        let p = probe(g, town, out.last().unwrap_or(&Probe::default()));
        out.push(p);
    }
    out
}

fn policy(template: &str, town: u32, params: &[(&str, f64)]) -> Intervention {
    Intervention::Policy {
        template: template.into(),
        town,
        params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

/// End the law the lab enacted (its instance id) at once.
fn lift(g: &mut Game, id: usize) {
    g.e.setup(|st| {
        if let Some(p) = st.policy.instances.get_mut(id) {
            p.status = mandate_sim::policy::PolicyStatus::Ended;
            p.end_reason = Some(mandate_sim::policy::EndReason::Repealed);
        }
    });
}

/// Mean and t of a column over worlds.
fn stat(v: &[f64]) -> Value {
    json!({ "mean": r3(mean(v)), "t": r1(t_stat(v)) })
}

fn sum_months(p: &[Probe], from: usize, to: usize, f: impl Fn(&Probe) -> f64) -> f64 {
    p.get(from..=to.min(p.len().saturating_sub(1)))
        .map(|s| s.iter().map(f).sum())
        .unwrap_or(0.0)
}

const START: u32 = 1;

/// The property tax twin: (month, metric) → per-world deltas.
fn property_tax(
    cx: &Ctx,
    s: &Option<String>,
    seed: u64,
) -> Result<Vec<(u32, String, f64)>, String> {
    let mut g = Game::new(&cx.content, &Setup::small(seed, s.as_deref()), Driver::Idle)?;
    g.run_to(START, &[], &mut Vec::new());
    let home = g.home();
    let mut b = g.fork()?;
    let pb = monthly(&mut b, home, 121, |_, _| {});
    let mut x = g.fork()?;
    x.intervene(&policy("policy.property_tax", home, &[]))?;
    let px = monthly(&mut x, home, 121, |_, _| {});
    let mut out = Vec::new();
    for m in [3u32, 6, 12, 24, 36, 60, 84, 120] {
        let i = (m - START) as usize;
        let (a, z) = (&pb[i], &px[i]);
        out.push((m, "price_pct".into(), pct(a.price, z.price)));
        out.push((m, "starts_index".into(), z.starts - a.starts));
        out.push((m, "rent_pct".into(), pct(a.rent, z.rent)));
        out.push((m, "stock_pct".into(), pct(a.stock, z.stock)));
        out.push((m, "vacancy_pts".into(), (z.vacancy - a.vacancy) * 100.0));
        // The tax's revenue over the year to this month.
        let from = i.saturating_sub(11).max(1);
        let rb = sum_months(&pb, from, i, |p| p.property);
        let rx = sum_months(&px, from, i, |p| p.property);
        out.push((m, "property_revenue_pct".into(), pct(rb, rx)));
    }
    Ok(out)
}

/// The rent cap twin: the measure with its freeze against the measure
/// without, lifted at month 36 in both.
fn rent_cap(cx: &Ctx, s: &Option<String>, seed: u64) -> Result<Vec<(u32, String, f64)>, String> {
    let mut g = Game::new(&cx.content, &Setup::small(seed, s.as_deref()), Driver::Idle)?;
    g.run_to(START, &[], &mut Vec::new());
    let home = g.home();
    let arm = |freeze: f64| -> Result<Vec<Probe>, String> {
        let mut x = g.fork()?;
        let id = x.e.state().policy.instances.len();
        x.intervene(&policy(
            "policy.emergency_rent",
            home,
            &[("freeze", freeze)],
        ))?;
        Ok(monthly(&mut x, home, 61, |m, g| {
            if m == LIFT {
                lift(g, id)
            }
        }))
    };
    let (pb, px) = (arm(0.0)?, arm(1.0)?);
    let mut out = Vec::new();
    for m in [6u32, 12, 24, 36, 37, 38, 40, 42, 48, 60] {
        let i = (m - START) as usize;
        let (a, z) = (&pb[i], &px[i]);
        out.push((m, "rent_pct".into(), pct(a.rent, z.rent)));
        out.push((m, "price_pct".into(), pct(a.price, z.price)));
        out.push((m, "starts_index".into(), z.starts - a.starts));
        out.push((m, "stock_pct".into(), pct(a.stock, z.stock)));
        out.push((m, "vacancy_pts".into(), (z.vacancy - a.vacancy) * 100.0));
        out.push((m, "households_pct".into(), pct(a.households, z.households)));
        // Rent growth over the month (the jump when the cap lifts).
        let g = |p: &[Probe]| pct(p[i - 1].rent, p[i].rent);
        out.push((m, "rent_growth_month_pts".into(), g(&px) - g(&pb)));
    }
    Ok(out)
}

const LIFT: u32 = 37;

/// The housing twins: a law that adds homes against the same town without
/// it, month by month: homes, those who take them, and what they earn.
fn homes(
    cx: &Ctx,
    s: &Option<String>,
    seed: u64,
    template: &str,
) -> Result<Vec<(u32, String, f64)>, String> {
    let mut g = Game::new(&cx.content, &Setup::small(seed, s.as_deref()), Driver::Idle)?;
    g.run_to(START, &[], &mut Vec::new());
    let home = g.home();
    let mut b = g.fork()?;
    let pb = monthly(&mut b, home, 61, |_, _| {});
    let mut x = g.fork()?;
    x.intervene(&policy(template, home, &[]))?;
    let px = monthly(&mut x, home, 61, |_, _| {});
    let mut out = Vec::new();
    for m in [6u32, 12, 18, 24, 30, 36, 48, 60] {
        let i = (m - START) as usize;
        let (a, z) = (&pb[i], &px[i]);
        let mut put = |k: &str, v: f64| out.push((m, k.to_string(), v));
        put("rent_pct", pct(a.rent, z.rent));
        put("price_pct", pct(a.price, z.price));
        put("stock_pct", pct(a.stock, z.stock));
        put("households_pct", pct(a.households, z.households));
        put("adults_pct", pct(a.adults, z.adults));
        put("arrived_pct", pct(a.arrived, z.arrived));
        put("income_pct", pct(a.income, z.income));
        put("vacancy_pts", (z.vacancy - a.vacancy) * 100.0);
        put(
            "unemployment_pts",
            (z.unemployment - a.unemployment) * 100.0,
        );
        put("construction_pct", pct(a.construction, z.construction));
        put("jobs_pct", pct(a.jobs, z.jobs));
        put("starts_index", z.starts - a.starts);
        if (z.started - a.started).abs() > 50.0 {
            put(
                "building_jobs_per_home",
                (z.construction - a.construction) / (z.started - a.started),
            );
        }
        put(
            "base_building_jobs_per_home",
            a.construction / a.started.max(1.0),
        );
        put(
            "base_construction_share_pct",
            a.construction / a.jobs.max(1.0) * 100.0,
        );
        put("price_level_pct", pct(a.price_level, z.price_level));
        put("pull", z.pull - a.pull);
        put("base_vacancy_pct", a.vacancy * 100.0);
        put("base_starts_index", a.starts);
        put("base_adults_growth_pct", pct(pb[0].adults, a.adults));
        put(
            "base_real_rent_pct",
            pct(pb[0].rent / pb[0].price_level, a.rent / a.price_level),
        );
    }
    Ok(out)
}

fn housing_program(
    cx: &Ctx,
    s: &Option<String>,
    seed: u64,
) -> Result<Vec<(u32, String, f64)>, String> {
    homes(cx, s, seed, "policy.affordable_housing")
}

fn upzoning(cx: &Ctx, s: &Option<String>, seed: u64) -> Result<Vec<(u32, String, f64)>, String> {
    homes(cx, s, seed, "policy.upzoning")
}

/// The repairs twin: the street-repairs law against the same town without
/// it: what it adds to the line, the streets it mends, and the worry.
fn street_repairs(
    cx: &Ctx,
    s: &Option<String>,
    seed: u64,
) -> Result<Vec<(u32, String, f64)>, String> {
    let mut g = Game::new(&cx.content, &Setup::small(seed, s.as_deref()), Driver::Idle)?;
    g.run_to(START, &[], &mut Vec::new());
    let home = g.home();
    let mut b = g.fork()?;
    let pb = monthly(&mut b, home, 61, |_, _| {});
    let mut x = g.fork()?;
    x.intervene(&policy("policy.street_repairs", home, &[]))?;
    let px = monthly(&mut x, home, 61, |_, _| {});
    let mut out = Vec::new();
    for m in [6u32, 12, 24, 36, 60] {
        let i = (m - START) as usize;
        let (a, z) = (&pb[i], &px[i]);
        let mut put = |k: &str, v: f64| out.push((m, k.to_string(), v));
        put("worry_pts", (z.upkeep_worry - a.upkeep_worry) * 100.0);
        // Where it was high: among the town's three strongest worries as
        // the law passed.
        if pb[0].upkeep_rank <= 3.0 {
            put(
                "worry_pts_where_high",
                (z.upkeep_worry - a.upkeep_worry) * 100.0,
            );
        }
        put("without_worry_pts", a.upkeep_worry * 100.0);
        put("line_pts", (z.upkeep_index - a.upkeep_index) * 100.0);
        put("without_line_pct", a.upkeep_index * 100.0);
        put("condition_pts", (z.condition - a.condition) * 100.0);
        put("faults_waiting", z.waiting - a.waiting);
        put("without_faults_waiting", a.waiting);
        put("faults_repaired", z.repaired - a.repaired);
        put("without_faults_repaired", a.repaired - pb[0].repaired);
        put("need_per_head", a.need_per_head);
    }
    Ok(out)
}

/// The borrowing twin: a fiscal hole in both arms, the fiscal bridge in one.
fn borrowing(cx: &Ctx, s: &Option<String>, seed: u64) -> Result<Vec<(u32, String, f64)>, String> {
    let mut g = Game::new(&cx.content, &Setup::small(seed, s.as_deref()), Driver::Idle)?;
    g.run_to(START, &[], &mut Vec::new());
    let home = g.home();
    let mut out = Vec::new();
    // Spread before the hole (a prudent town pays its tier's).
    let tier = cx.content.economy.borrowing.spreads[0];
    let before =
        g.e.state()
            .finance
            .local
            .get(home as usize)
            .map(|t| mandate_sim::finance::spread(&cx.content.economy.borrowing, t))
            .unwrap_or(0.0);
    out.push((
        0,
        "spread_above_tier_bp_before_hole".into(),
        (before - tier) * 1e4,
    ));
    g.e.setup(|st| {
        if let Some(t) = st.finance.local.get_mut(home as usize) {
            let revenue = if t.last_year.revenue.0 > 0 {
                t.last_year.revenue
            } else {
                t.budget_total()
            };
            t.debt += revenue.scale(1.5);
        }
    });
    let mut b = g.fork()?;
    let pb = monthly(&mut b, home, 61, |_, _| {});
    let mut x = g.fork()?;
    x.intervene(&policy("policy.fiscal_bridge", home, &[]))?;
    let px = monthly(&mut x, home, 61, |_, _| {});
    out.push((
        1,
        "spread_above_tier_bp_with_hole".into(),
        (pb[1].spread - tier) * 1e4,
    ));
    for m in [12u32, 24, 36, 60] {
        let i = (m - START) as usize;
        let (a, z) = (&pb[i], &px[i]);
        out.push((m, "spread_bp".into(), (z.spread - a.spread) * 1e4));
        out.push((
            m,
            "base_spread_above_tier_bp".into(),
            (a.spread - tier) * 1e4,
        ));
        out.push((m, "debt_pct".into(), pct(a.debt, z.debt)));
        let from = i.saturating_sub(11).max(1);
        let ib = sum_months(&pb, from, i, |p| p.interest);
        let ix = sum_months(&px, from, i, |p| p.interest);
        out.push((m, "interest_pct".into(), pct(ib, ix)));
    }
    Ok(out)
}

/// The share of towns paying exactly their tier's spread after `years` in
/// the untouched worlds, and the highest spread above it.
fn prudent(cx: &Ctx, s: &Option<String>, seed: u64, months: u32) -> Result<(f64, f64), String> {
    let mut g = Game::new(&cx.content, &Setup::small(seed, s.as_deref()), Driver::Idle)?;
    g.run_to(months, &[], &mut Vec::new());
    let b = &cx.content.economy.borrowing;
    let towns = &g.e.state().finance.local;
    let above: Vec<f64> = towns
        .iter()
        .map(|t| mandate_sim::finance::spread(b, t) - b.spreads[0])
        .collect();
    let at_tier = above.iter().filter(|x| **x <= 1e-12).count() as f64 / above.len().max(1) as f64;
    Ok((at_tier, above.iter().copied().fold(0.0, f64::max)))
}

fn table(rows: Vec<Vec<(u32, String, f64)>>) -> Value {
    let mut by: BTreeMap<(u32, String), Vec<f64>> = BTreeMap::new();
    for r in rows {
        for (m, k, v) in r {
            by.entry((m, k)).or_default().push(v);
        }
    }
    let mut o = serde_json::Map::new();
    for ((m, k), v) in by {
        let e = o.entry(format!("m{m:02}")).or_insert_with(|| json!({}));
        let mut x = stat(&v);
        x["p50"] = json!(r3(median(&v)));
        e[k] = x;
    }
    Value::Object(o)
}

/// Rents may stand higher in one town of many with a housing law, by
/// chance (a plant closes in one twin and not the other): at most one town
/// in ten may be more than this above its twin, in per cent. No exception
/// for a town growing fast (its adults up more than 3% in five years
/// without the law, the fastest tenth of 48 home towns, 2026-12-22): rents
/// fall further there, not less (`growth_pct` against the change:
/// correlation -0.4 at three years, -0.3 at five).
const RENT_LEEWAY_PCT: f64 = 0.5;

/// What a housing law leaves of rents, town by town: the median change at
/// three and five years, and the largest rise in any town.
fn rents(worlds: &[(Option<String>, u64)], rows: &[Vec<(u32, String, f64)>]) -> Value {
    let read = |r: &[(u32, String, f64)], m: u32, k: &str| {
        r.iter()
            .find(|(x, n, _)| *x == m && n == k)
            .map_or(0.0, |(_, _, v)| *v)
    };
    let mut towns = Vec::new();
    let (mut at36, mut at60, mut worst) = (Vec::new(), Vec::new(), 0.0_f64);
    let mut above = 0;
    for ((s, seed), r) in worlds.iter().zip(rows) {
        let (a, b) = (read(r, 36, "rent_pct"), read(r, 60, "rent_pct"));
        let growth = read(r, 60, "base_adults_growth_pct");
        worst = worst.max(a).max(b);
        at36.push(a);
        at60.push(b);
        above += usize::from(a.max(b) > RENT_LEEWAY_PCT);
        towns.push(json!({
            "world": short_scenario(s), "seed": seed, "rent_36_pct": r3(a), "rent_60_pct": r3(b),
            "growth_pct": r3(growth), "vacancy_pct": r3(read(r, 60, "base_vacancy_pct")),
        }));
    }
    let (m36, m60) = (median(&at36), median(&at60));
    json!({
        "pass": m36 <= 0.0 && m60 <= 0.0 && above * 10 <= towns.len(),
        "median_36_pct": r3(m36), "median_60_pct": r3(m60),
        "largest_rise_pct": r3(worst), "leeway_pct": RENT_LEEWAY_PCT, "towns_above_leeway": above,
        "towns": towns,
    })
}

/// The gate's housing check (owner, 2026-12-22: a housing program must not
/// leave rents higher than building nothing): the affordable housing law at
/// its defaults against the same towns without it.
pub fn rents_gate(cx: &Ctx, seeds: u64) -> Result<Value, String> {
    let cx = Ctx {
        content: cx.content.clone(),
        args: AuditArgs {
            seeds,
            ..cx.args.clone()
        },
    };
    let worlds = cx.worlds();
    let res = par_map(&worlds, threads(), |(s, seed)| {
        housing_program(&cx, s, *seed)
    });
    let rows: Result<Vec<_>, String> = res.into_iter().collect();
    Ok(rents(&worlds, &rows?))
}

pub fn run(cx: &Ctx) -> Result<Value, String> {
    let worlds = cx.worlds();
    type Twin = fn(&Ctx, &Option<String>, u64) -> Result<Vec<(u32, String, f64)>, String>;
    let mut out = serde_json::Map::new();
    let twins: [(&str, Twin); 6] = [
        ("street_repairs", street_repairs),
        ("housing_program", housing_program),
        ("upzoning", upzoning),
        ("property_tax", property_tax),
        ("rent_cap", rent_cap),
        ("borrowing", borrowing),
    ];
    for (name, f) in twins {
        if !cx.args.only.is_empty() && !cx.args.only.iter().any(|o| name.contains(o.as_str())) {
            continue;
        }
        let res = par_map(&worlds, threads(), |(s, seed)| f(cx, s, *seed));
        let rows: Result<Vec<_>, String> = res.into_iter().collect();
        let rows = rows?;
        if matches!(name, "housing_program" | "upzoning") {
            out.insert(format!("{name}_rents"), rents(&worlds, &rows));
        }
        out.insert(name.into(), table(rows));
    }
    if cx.args.only.is_empty() || cx.args.only.iter().any(|o| "prudent".contains(o.as_str())) {
        let res = par_map(&worlds, threads(), |(s, seed)| prudent(cx, s, *seed, 120));
        let rows: Result<Vec<_>, String> = res.into_iter().collect();
        let rows = rows?;
        let shares: Vec<f64> = rows.iter().map(|r| r.0).collect();
        let worst = rows.iter().map(|r| r.1).fold(0.0, f64::max);
        out.insert(
            "prudent_towns_at_year_10".into(),
            json!({ "share_at_tier_spread": r3(mean(&shares)), "highest_above_tier_bp": r1(worst * 1e4) }),
        );
    }
    out.insert(
        "params".into(),
        json!({ "seeds_per_scenario": cx.args.seeds, "scenarios": cx.scenarios().iter().map(short_scenario).collect::<Vec<_>>(), "enacted_at_month": START, "cap_lifted_at_month": LIFT }),
    );
    Ok(Value::Object(out))
}
