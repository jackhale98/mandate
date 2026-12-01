//! `mandate-cli lab fiscal` (DEC-115): can a town be broken, and only by
//! its own spending? Two probes play the same small worlds for a term
//! (`--years`, default 4): `spendthrift` drafts the costliest bill it may
//! and votes for every bill that costs money; `careful` drafts nothing and
//! votes against them (`bots::FISCAL`). For each world and probe it reports
//! the home town's treasury month by month, folded: the most it owed
//! against its budget, the worst step of the fiscal ladder it reached
//! (`finance::Step`), when the fiscal hole began and whether the tier above
//! took the town over.
//!
//! The gate it prints, `fiscal_spendthrift_breaks` (the spendthrift's town
//! reaches the fiscal hole within the term in most worlds, and the careful
//! one in none), is report-only until the M6 tuning pass sets the numbers
//! (`docs/development/TUNING_QUEUE.md`): it fails nothing.
//!
//! ```text
//! lab fiscal --seeds 16 --years 4
//! ```

use super::runner::{self, Driver, Game, Setup};
use mandate_content::ContentBundle;
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::Arc;

/// One probe's term in one world.
#[derive(Clone, Debug, Serialize)]
pub struct Term {
    pub seed: u64,
    pub probe: String,
    pub home: u32,
    /// The most the town owed against its yearly budget.
    pub max_stress: f64,
    /// The worst step of the ladder it reached (`finance::Step` key).
    pub worst_step: String,
    /// The month the fiscal hole began, if it did.
    pub hole_month: Option<u32>,
    /// The month the tier above took the town over, if it did.
    pub administered_month: Option<u32>,
    /// Bills of the town that became law in the term.
    pub laws: u32,
    /// Programmes' yearly cost against the budget, at the end.
    pub programmes_share: f64,
    /// The town's property rate, at the start and the end (per mille).
    pub rate_start: f64,
    pub rate_end: f64,
    /// Cash in hand against the budget, at the start and the end.
    pub cash_start: f64,
    pub cash_end: f64,
    /// Last year's revenue against the budget, at the start and the end.
    pub revenue_start: f64,
    pub revenue_end: f64,
    /// Whether the player still held a post at the end.
    pub in_office: bool,
    /// The home town was already in the fiscal hole as play began (its
    /// history, not the probe): not counted as broken by the probe.
    pub inherited: bool,
    /// Every town of the world at the end: how many, in the hole or
    /// worse, and taken over (NPC councils' spending as much as the
    /// player's).
    pub towns: u32,
    pub towns_in_hole: u32,
    pub towns_administered: u32,
}

impl Term {
    /// The town broke in the term: the fiscal hole, or worse, from a start
    /// out of it.
    pub fn broke(&self) -> bool {
        !self.inherited && (self.hole_month.is_some() || self.administered_month.is_some())
    }
}

fn reading(g: &Game, home: u32) -> (f64, String, bool, bool, f64, f64) {
    let st = g.e.state();
    let at = mandate_sim::world::Jurisdiction::town(mandate_sim::world::MunicipalityId(home));
    let fin = &st.finance;
    let t = mandate_sim::finance::treasury(fin, at);
    let budget = t.map_or(1.0, |t| (t.budget_total().units() as f64).max(1.0));
    let stress = t.map_or(0.0, |t| t.debt.units() as f64 / budget);
    let step = t.map_or(mandate_sim::finance::Step::Sound, |t| t.strain.step);
    let hole = st
        .politics
        .characters
        .towns
        .get(home as usize)
        .is_some_and(|t| t.crises.iter().any(|c| &*c.kind == "crisis.fiscal_hole"));
    let administered = t.is_some_and(|t| t.strain.administered.is_some());
    let programmes = fin.programmes_cost(home) / budget;
    let rate = fin
        .taxes
        .property
        .get(home as usize)
        .copied()
        .unwrap_or(0.0)
        * 1000.0;
    (
        stress,
        step.key().to_string(),
        hole,
        administered,
        programmes,
        rate,
    )
}

/// Play one probe for `years` in one world.
pub fn term(content: &Arc<ContentBundle>, seed: u64, probe: &str, years: u32) -> Term {
    let driver = Driver::Bot {
        strategy: probe.to_string(),
    };
    let mut g = match Game::new(content, &Setup::small(seed, None), driver) {
        Ok(g) => g,
        Err(_) => {
            return Term {
                seed,
                probe: probe.into(),
                home: 0,
                max_stress: 0.0,
                worst_step: "sound".into(),
                hole_month: None,
                administered_month: None,
                laws: 0,
                programmes_share: 0.0,
                rate_start: 0.0,
                rate_end: 0.0,
                cash_start: 0.0,
                cash_end: 0.0,
                revenue_start: 0.0,
                revenue_end: 0.0,
                in_office: false,
                inherited: false,
                towns: 0,
                towns_in_hole: 0,
                towns_administered: 0,
            };
        }
    };
    let home = g.home();
    let enacted_before = laws_of(&g, home);
    let (_, _, _, _, _, rate_start) = reading(&g, home);
    let mut out = Term {
        seed,
        probe: probe.into(),
        home,
        max_stress: 0.0,
        worst_step: "sound".into(),
        hole_month: None,
        administered_month: None,
        laws: 0,
        programmes_share: 0.0,
        rate_start,
        rate_end: rate_start,
        cash_start: round3(cash_share(&g, home)),
        cash_end: 0.0,
        revenue_start: round3(revenue_share(&g, home)),
        revenue_end: 0.0,
        in_office: true,
        inherited: false,
        towns: 0,
        towns_in_hole: 0,
        towns_administered: 0,
    };
    out.inherited =
        reading(&g, home).2 || reading(&g, home).0 >= mandate_sim::finance::hole_line(content);
    let mut worst = mandate_sim::finance::Step::Sound;
    for month in 1..=years * 12 {
        g.step_month();
        let (stress, step, hole, administered, programmes, rate) = reading(&g, home);
        out.max_stress = out.max_stress.max(stress);
        if let Some(s) = mandate_sim::finance::Step::parse(&step)
            && s > worst
        {
            worst = s;
        }
        if hole && out.hole_month.is_none() {
            out.hole_month = Some(month);
        }
        if administered && out.administered_month.is_none() {
            out.administered_month = Some(month);
        }
        out.programmes_share = programmes;
        out.rate_end = rate;
    }
    out.worst_step = worst.key().into();
    out.laws = laws_of(&g, home).saturating_sub(enacted_before);
    out.in_office = !mandate_sim::player::posts(g.e.state()).is_empty();
    let fin = &g.e.state().finance;
    out.towns = fin.local.len() as u32;
    out.towns_in_hole = fin
        .local
        .iter()
        .filter(|t| t.strain.step >= mandate_sim::finance::Step::Hole)
        .count() as u32;
    out.towns_administered = fin
        .local
        .iter()
        .filter(|t| t.strain.administered.is_some())
        .count() as u32;
    out.max_stress = (out.max_stress * 1000.0).round() / 1000.0;
    out.programmes_share = (out.programmes_share * 1000.0).round() / 1000.0;
    out.cash_end = round3(cash_share(&g, home));
    out.revenue_end = round3(revenue_share(&g, home));
    out.rate_start = (out.rate_start * 1000.0).round() / 1000.0;
    out.rate_end = (out.rate_end * 1000.0).round() / 1000.0;
    out
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// The town's cash in hand against its yearly budget.
fn cash_share(g: &Game, home: u32) -> f64 {
    let at = mandate_sim::world::Jurisdiction::town(mandate_sim::world::MunicipalityId(home));
    mandate_sim::finance::treasury(&g.e.state().finance, at).map_or(0.0, |t| {
        t.cash.units() as f64 / (t.budget_total().units() as f64).max(1.0)
    })
}

/// The town's revenue last year against its yearly budget.
fn revenue_share(g: &Game, home: u32) -> f64 {
    let at = mandate_sim::world::Jurisdiction::town(mandate_sim::world::MunicipalityId(home));
    mandate_sim::finance::treasury(&g.e.state().finance, at).map_or(0.0, |t| {
        t.last_year.revenue.units() as f64 / (t.budget_total().units() as f64).max(1.0)
    })
}

/// Laws of the town ever enacted (in force or ended).
fn laws_of(g: &Game, home: u32) -> u32 {
    let at = mandate_sim::world::Jurisdiction::town(mandate_sim::world::MunicipalityId(home));
    g.e.state()
        .policy
        .instances
        .iter()
        .filter(|p| p.at() == at && p.enacted_on.is_some())
        .count() as u32
}

/// The share of worlds a spendthrift breaks its town in (at least), and
/// the most a careful one may (none), for the report-only gate.
pub const SPENDTHRIFT_BREAKS: f64 = 0.5;

/// `lab fiscal`: every world, both probes, and the gate (report-only).
pub fn run(content: &Arc<ContentBundle>, first_seed: u64, seeds: u64, years: u32) -> Value {
    let jobs: Vec<(u64, &str)> = (first_seed..first_seed + seeds)
        .flat_map(|s| crate::bots::FISCAL.iter().map(move |p| (s, *p)))
        .collect();
    let terms = runner::par_map(&jobs, runner::threads(), |(seed, probe)| {
        term(content, *seed, probe, years)
    });
    let count =
        |p: &str, f: &dyn Fn(&Term) -> bool| terms.iter().filter(|t| t.probe == p && f(t)).count();
    let n = seeds.max(1) as f64;
    let spend_broke = count("spendthrift", &Term::broke);
    let careful_broke = count("careful", &Term::broke);
    let administered = |p: &str| count(p, &|t: &Term| t.administered_month.is_some());
    let pass = spend_broke as f64 / n > SPENDTHRIFT_BREAKS && careful_broke == 0;
    json!({
        "seeds": seeds,
        "first_seed": first_seed,
        "years": years,
        "spendthrift_broke": spend_broke,
        "spendthrift_administered": administered("spendthrift"),
        "careful_broke": careful_broke,
        "careful_administered": administered("careful"),
        // Report-only (DEC-115; TUNING_QUEUE): numbers are set in the M6
        // tuning pass. Printed, never enforced.
        "fiscal_spendthrift_breaks": pass,
        "fiscal_spendthrift_breaks_enforced": false,
        "terms": terms,
    })
}
