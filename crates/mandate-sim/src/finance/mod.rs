//! Public finance per jurisdiction (local, regional, national): revenues,
//! budgets by category, entitlements, deficits, and debt (brief §7.3).
//! Ledger amounts use fixed-point `Money` (DEC-041).

use crate::economy::EconomyState;
use crate::events::EventKind;
use crate::population::{CLASSES, PopulationState, group_index};
use crate::scheduler::{Outs, Reads};
use crate::spine::{Cause, Process};
use crate::world::{MunicipalityId, World};
use mandate_content::EconomyParams;
use mandate_core::CollectBTree;
use mandate_core::Money;
use serde::{Deserialize, Serialize};

pub mod audit;
mod ladder;
pub use ladder::{TreasuryChange, extra_spread, hole_line, step_of};
use ladder::{budget_news, culprits_of, ladder};
use mandate_core::math::PortableFloat;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Category {
    Administration,
    Education,
    Health,
    Safety,
    Infrastructure,
    Social,
    Housing,
    Environment,
    EconomicDevelopment,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::Administration,
        Category::Education,
        Category::Health,
        Category::Safety,
        Category::Infrastructure,
        Category::Social,
        Category::Housing,
        Category::Environment,
        Category::EconomicDevelopment,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Revenue {
    PropertyTax,
    SalesTax,
    IncomeTax,
    BusinessTax,
    Grants,
    Fees,
}

impl Revenue {
    pub const ALL: [Revenue; 6] = [
        Revenue::PropertyTax,
        Revenue::SalesTax,
        Revenue::IncomeTax,
        Revenue::BusinessTax,
        Revenue::Grants,
        Revenue::Fees,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TierKind {
    Local,
    Regional,
    National,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YearSummary {
    pub year: u32,
    pub revenue: Money,
    pub spending: Money,
    pub interest: Money,
    pub balance: Money,
    pub debt: Money,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Treasury {
    pub tier: TierKind,
    pub cash: Money,
    pub debt: Money,
    /// Discretionary annual budget by category (indexed like `Category::ALL`).
    pub budget: Vec<Money>,
    /// Budget at initialisation (anchor for the public-sector demand index).
    pub base_budget_total: Money,
    pub revenue_ytd: Vec<Money>,
    pub spending_ytd: Vec<Money>,
    pub interest_ytd: Money,
    pub last_year: YearSummary,
    /// Changes voted into the next budget ([`vote_budget`]); applied and
    /// cleared when the budget year turns. Not written while empty, so a
    /// treasury nobody voted on hashes as it did.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub voted: Vec<BudgetVote>,
    /// Where it stands on the fiscal ladder and what its last budget year
    /// did to close a gap (DEC-115). Not written while untouched.
    #[serde(default, skip_serializing_if = "Strain::is_clear")]
    pub strain: Strain,
}

/// The fiscal ladder's steps (DEC-115 §2; content's, so conditions read
/// them).
pub type Step = mandate_content::FiscalStep;

/// A treasury's strain (DEC-115): the step of the fiscal ladder it stands
/// on, what its last budget year did, the programmes that took the money,
/// and whether the tier above has taken it over. Finance's own record; the
/// steps are read from it by conditions and views, never recomputed there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Strain {
    #[serde(default)]
    pub step: Step,
    /// The highest step since it was last sound, or since it last held a
    /// better step for `fiscal.recover_days` (DEC-115, amended
    /// 2026-12-09): a step is news (an event) only the first time it is
    /// reached on the way down.
    #[serde(default)]
    pub peak: Step,
    /// While it stands at a step better than `peak`: the day it first did,
    /// and the worst step it has stood on since. Held `fiscal.recover_days`,
    /// `peak` is set back to that step, so a fresh slide is news again
    /// (`ladder::settle_peak`). Absent at its peak (save v63).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub better: Option<(mandate_core::SimDate, Step)>,
    /// What the last budget year did to close its gap: the local rate
    /// raised by (a share of the rate), services cut by (a share of the
    /// year before's budget), and what it left to be borrowed (a share of
    /// the new budget).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rate_rise: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cut: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gap: f64,
    /// The programmes that took the money at the last budget year (policy
    /// instance ids, costliest first, at most [`CULPRITS`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub culprits: Vec<u32>,
    /// The latest shock's event and day (a disaster's bill), and the debt
    /// over the budget just before it: what luck found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shock: Option<(crate::events::EventId, mandate_core::SimDate, f64)>,
    /// The latest event of the ladder (the next one continues it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<crate::events::EventId>,
    /// The day the tier above took it over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub administered: Option<mandate_core::SimDate>,
    /// The next budget is held at this × what the rule sets (a bailout's
    /// strings); 0: no hold.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hold: f64,
}

impl Strain {
    pub fn is_clear(&self) -> bool {
        *self == Strain::default()
    }
}

/// The programmes a strain names, at most.
pub const CULPRITS: usize = 3;

/// What a treasury's news is (an [`EventKind::Fiscal`] event).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FiscalNews {
    /// The budget year turned: rates raised, services cut, a gap left to
    /// borrowing (any of them).
    Budget,
    /// The ladder's next step was reached.
    Step,
    /// A disaster's bill.
    Shock,
    /// An asset sold.
    Sale,
    /// A bailout from the tier above, with strings.
    Bailout,
    /// It could not pay: the tier above took it over.
    Administered,
    /// Money found missing from its accounts (`audit`): by the audit as
    /// the budget year turned, or by an inquiry.
    Missing,
    /// An inquiry was called into the money missing.
    Inquiry,
    /// The inquiry found the money was taken.
    Taken,
    /// The inquiry found the money was lost to an error.
    Error,
    /// Part of what was taken was recovered.
    Recovered,
}

impl FiscalNews {
    pub fn key(self) -> &'static str {
        match self {
            FiscalNews::Budget => "budget",
            FiscalNews::Step => "step",
            FiscalNews::Shock => "shock",
            FiscalNews::Sale => "sale",
            FiscalNews::Bailout => "bailout",
            FiscalNews::Administered => "administered",
            FiscalNews::Missing => "missing",
            FiscalNews::Inquiry => "inquiry",
            FiscalNews::Taken => "taken",
            FiscalNews::Error => "error",
            FiscalNews::Recovered => "recovered",
        }
    }
}

impl Treasury {
    /// A treasury whose discretionary budget splits `annual` by its tier's
    /// shares (`economy.treasury_shares`, DEC-098: content, not code).
    fn new(tier: TierKind, annual: Money, e: &EconomyParams) -> Self {
        let t = &e.treasury_shares;
        let shares = match tier {
            TierKind::Local => &t.local,
            TierKind::Regional => &t.regional,
            TierKind::National => &t.national,
        };
        let budget: Vec<Money> = shares.iter().map(|s| annual.scale(*s)).collect();
        Treasury {
            tier,
            cash: annual.scale(0.05),
            debt: if tier == TierKind::National {
                annual.scale(1.2)
            } else {
                annual.scale(0.2)
            },
            base_budget_total: budget.iter().copied().sum(),
            budget,
            revenue_ytd: vec![Money::ZERO; Revenue::ALL.len()],
            spending_ytd: vec![Money::ZERO; Category::ALL.len()],
            interest_ytd: Money::ZERO,
            last_year: YearSummary::default(),
            voted: Vec::new(),
            strain: Strain::default(),
        }
    }

    pub fn budget_total(&self) -> Money {
        self.budget.iter().copied().sum()
    }

    fn earn(&mut self, src: Revenue, amount: Money) {
        self.revenue_ytd[src as usize] += amount;
        self.cash += amount;
    }

    fn spend(&mut self, cat: Category, amount: Money) {
        self.spending_ytd[cat as usize] += amount;
        self.cash -= amount;
    }

    /// Debt over a year's discretionary budget: the crisis registry's
    /// budget stress (`concerns`), and the ladder's measure (DEC-115).
    pub fn stress(&self) -> f64 {
        self.debt.units() as f64 / (self.budget_total().units() as f64).pmax(1.0)
    }

    /// Borrow to cover negative cash; repay debt from surplus cash.
    fn settle(&mut self, reserve: Money) {
        if self.cash.is_negative() {
            self.debt += -self.cash;
            self.cash = Money::ZERO;
        } else if self.cash > reserve && self.debt > Money::ZERO {
            let repay = (self.cash - reserve).min(self.debt);
            self.debt -= repay;
            self.cash -= repay;
        }
    }
}

/// Standing tax settings (DEC-024: changed through the budget procedure).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxRates {
    /// Property tax per municipality (share of dwelling value per year).
    pub property: Vec<f64>,
    /// Sales tax per region.
    pub sales: Vec<f64>,
    /// National income tax by class: low, middle, high.
    pub income: [f64; CLASSES],
    pub business: f64,
}

/// Funding for an enacted policy (authorization and appropriation are distinct, DEC-024).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Appropriation {
    pub municipality: u32,
    pub category: usize,
    /// Annual cost (nominal).
    pub annual_cost: f64,
    /// Share of the cost actually funded (0..1).
    pub funded_share: f64,
    /// Share of the cost borrowed rather than paid from the budget (a
    /// family bill's `borrow`, DEC-092): added to debt as it is spent.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub borrow_share: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Appropriation {
    /// The part of its funded cost paid from this year's budget.
    pub fn from_budget(&self) -> f64 {
        self.annual_cost * self.funded_share * (1.0 - self.borrow_share)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FinanceState {
    pub taxes: TaxRates,
    /// Keyed by policy instance id.
    pub appropriations: std::collections::BTreeMap<u32, Appropriation>,
    pub local: Vec<Treasury>,
    pub regional: Vec<Treasury>,
    pub national: Option<Treasury>,
    /// Per-capita grants (annual) from higher tiers.
    pub grant_national_to_regional: f64,
    pub grant_national_to_local: f64,
    pub grant_regional_to_local: f64,
    /// Structural national deficit target as a share of output.
    pub structural_deficit: f64,
    /// National mean wage and population at initialisation (budget indexation).
    pub base_mean_wage: f64,
    pub base_population: f64,
    /// Money missing from the accounts (`audit`): the cases, oldest
    /// first, and the next case's id. Not written while none has gone
    /// missing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cases: Vec<audit::Shortfall>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub next_case: u32,
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

impl FinanceState {
    pub fn funded_share(&self, policy: u32) -> f64 {
        self.appropriations
            .get(&policy)
            .map(|a| a.funded_share)
            .unwrap_or(0.0)
    }

    /// Annual cost of funded programmes in a municipality.
    pub fn programmes_cost(&self, m: u32) -> f64 {
        self.appropriations
            .values()
            .filter(|a| a.municipality == m)
            .map(|a| a.annual_cost * a.funded_share)
            .sum()
    }

    /// Public spending relative to baseline, averaged over the three tiers
    /// serving a municipality (drives public-sector jobs).
    pub fn public_spending_index(&self, m: usize) -> f64 {
        let ratio = |t: &Treasury| t.budget_total().0 as f64 / t.base_budget_total.0.max(1) as f64;
        let l = self.local.get(m).map(ratio).unwrap_or(1.0);
        let n = self.national.as_ref().map(ratio).unwrap_or(1.0);
        // Regional treasury index is looked up by the caller's region elsewhere;
        // use the mean regional ratio as an approximation.
        let r = if self.regional.is_empty() {
            1.0
        } else {
            self.regional.iter().map(ratio).sum::<f64>() / self.regional.len() as f64
        };
        (l + r + n) / 3.0
    }
}

struct Flows {
    property: Vec<f64>,
    sales_by_region: Vec<f64>,
    income_tax: f64,
    business_tax: f64,
    pensions: f64,
    benefits: f64,
    population_by_muni: Vec<f64>,
    population_by_region: Vec<f64>,
}

/// Annual flows implied by the current economy and population.
fn annual_flows(
    world: &World,
    pop: &PopulationState,
    econ: &EconomyState,
    e: &EconomyParams,
    tax: &TaxRates,
    tax_delta: &dyn Fn(usize) -> f64,
) -> Flows {
    let nm = world.municipalities.len().min(econ.munis.len());
    let mut f = Flows {
        property: vec![0.0; nm],
        sales_by_region: vec![0.0; world.regions.len()],
        income_tax: 0.0,
        business_tax: 0.0,
        pensions: 0.0,
        benefits: 0.0,
        population_by_muni: vec![0.0; nm],
        population_by_region: vec![0.0; world.regions.len()],
    };
    for m in 0..nm {
        let mu = &econ.munis[m];
        let region = world.municipalities[m].region.index();
        let groups = pop.municipality_groups(world, MunicipalityId(m as u32));
        let people = pop.municipality_total(world, MunicipalityId(m as u32)) as f64;
        f.population_by_muni[m] = people;
        f.population_by_region[region] += people;
        f.property[m] = mu.housing.stock
            * mu.housing.price
            * tax.property.get(m).copied().unwrap_or(e.taxes.property)
            + mu.housing.stock * mu.housing.price * tax_delta(m);
        f.sales_by_region[region] +=
            mu.consumption * tax.sales.get(region).copied().unwrap_or(e.taxes.sales);
        f.business_tax += mu.output * tax.business;
        for c in 0..CLASSES {
            let working: f64 = (0..3).map(|a| groups[group_index(a, c)]).sum();
            let seniors = groups[group_index(3, c)];
            f.income_tax += working * mu.class_income[c] * tax.income[c];
            f.pensions += seniors * e.pension_replacement * mu.mean_wage;
            f.benefits += working
                * (1.0 - mu.class_employment[c])
                * e.unemployment_replacement
                * mu.mean_wage;
        }
    }
    f
}

pub fn default_taxes(world: &World, e: &EconomyParams) -> TaxRates {
    TaxRates {
        property: vec![e.taxes.property; world.municipalities.len()],
        sales: vec![e.taxes.sales; world.regions.len()],
        income: e.taxes.income,
        business: e.taxes.business,
    }
}

pub fn init(
    world: &World,
    pop: &PopulationState,
    econ: &EconomyState,
    e: &EconomyParams,
) -> FinanceState {
    let taxes = default_taxes(world, e);
    let f = annual_flows(world, pop, econ, e, &taxes, &|_| 0.0);
    let (g_nr, g_nl, g_rl) = (900.0, 120.0, 200.0);
    let local = (0..f.property.len())
        .map(|m| {
            let rev = f.property[m] * 1.05 + f.population_by_muni[m] * (g_nl + g_rl);
            Treasury::new(TierKind::Local, Money::from_units(rev as i64), e)
        })
        .collect();
    let regional = (0..world.regions.len())
        .map(|r| {
            let rev = f.sales_by_region[r] + f.population_by_region[r] * (g_nr - g_rl);
            Treasury::new(
                TierKind::Regional,
                Money::from_units(rev.pmax(0.0) as i64),
                e,
            )
        })
        .collect();
    let total_pop: f64 = f.population_by_muni.iter().sum();
    let nat_rev = f.income_tax + f.business_tax;
    let nat_discretionary = (nat_rev - f.pensions - f.benefits - total_pop * (g_nr + g_nl)
        + 0.015 * econ.national.gdp.pmax(0.0))
    .pmax(0.0);
    FinanceState {
        taxes,
        appropriations: Default::default(),
        local,
        regional,
        national: Some(Treasury::new(
            TierKind::National,
            Money::from_units(nat_discretionary as i64),
            e,
        )),
        grant_national_to_regional: g_nr,
        grant_national_to_local: g_nl,
        grant_regional_to_local: g_rl,
        structural_deficit: 0.015,
        base_mean_wage: econ
            .munis
            .iter()
            .map(|m| m.mean_wage * m.total_jobs())
            .sum::<f64>()
            / econ
                .munis
                .iter()
                .map(|m| m.total_jobs())
                .sum::<f64>()
                .pmax(1.0),
        base_population: total_pop,
        cases: Vec::new(),
        next_case: 0,
    }
}

/// Monthly accrual of revenues, spending, entitlements, interest, and debt.
pub fn accrue(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    let world = r.world;
    let econ = r.economy();
    let e = &r.content.economy;
    let policy_state = r.policy();
    let content = r.content;
    let funded = |id: u32| fin.funded_share(id);
    let deltas: Vec<f64> = (0..world.municipalities.len())
        .map(|m| {
            crate::policy::mods_for(policy_state, content, world, m as u32, &funded)
                .property_tax_delta
        })
        .collect();
    let f = annual_flows(world, r.population(), econ, e, &fin.taxes, &|m| {
        deltas.get(m).copied().unwrap_or(0.0)
    });
    let rate = econ.national.policy_rate;
    let m12 = |v: f64| Money::from_units((v / 12.0) as i64);
    // Grants are indexed to prices × productivity so they keep their real value.
    let index = (econ.national.price_level * econ.national.productivity_index).pmax(0.1);
    let (g_nr, g_nl, g_rl) = (
        fin.grant_national_to_regional * index,
        fin.grant_national_to_local * index,
        fin.grant_regional_to_local * index,
    );

    for (m, t) in fin.local.iter_mut().enumerate() {
        let people = f.population_by_muni.get(m).copied().unwrap_or(0.0);
        t.earn(
            Revenue::PropertyTax,
            m12(f.property.get(m).copied().unwrap_or(0.0)),
        );
        t.earn(
            Revenue::Fees,
            m12(f.property.get(m).copied().unwrap_or(0.0) * 0.05),
        );
        t.earn(Revenue::Grants, m12(people * (g_nl + g_rl)));
    }
    for (rg, t) in fin.regional.iter_mut().enumerate() {
        let people = f.population_by_region.get(rg).copied().unwrap_or(0.0);
        t.earn(
            Revenue::SalesTax,
            m12(f.sales_by_region.get(rg).copied().unwrap_or(0.0)),
        );
        t.earn(Revenue::Grants, m12(people * g_nr));
        t.spend(Category::Administration, m12(people * g_rl)); // grants passed down
    }
    let total_pop: f64 = f.population_by_muni.iter().sum();
    let reserve_n;
    if let Some(n) = fin.national.as_mut() {
        n.earn(Revenue::IncomeTax, m12(f.income_tax));
        n.earn(Revenue::BusinessTax, m12(f.business_tax));
        n.spend(Category::Social, m12(f.pensions + f.benefits));
        n.spend(Category::Administration, m12(total_pop * (g_nr + g_nl)));
        reserve_n = n.budget_total().scale(0.02);
    } else {
        reserve_n = Money::ZERO;
    }
    // Programme appropriations for enacted local policies (DEC-024: funding is
    // a status distinct from enactment).
    let policy = r.policy();
    let price = econ.national.price_level;
    let active: std::collections::BTreeSet<u32> = policy
        .instances
        .iter()
        .filter(|p| p.active())
        .map(|p| p.id.0)
        .collect_set();
    fin.appropriations.retain(|id, _| active.contains(id));
    // Income from family bills' `revenue` mechanisms, by town (DEC-092).
    let mut income: Vec<(usize, f64)> = Vec::new();
    // Laws whose money goes to the law that replaces them this month.
    let mut replaced = std::collections::BTreeSet::new();
    for p in policy.instances.iter().filter(|p| p.active()) {
        if replaced.contains(&p.id.0) {
            continue;
        }
        let Some(t) = crate::policy::resolve(r.content, policy, p) else {
            continue;
        };
        let m = p.jurisdiction as usize;
        let town = f.population_by_muni.get(m).copied().unwrap_or(0.0);
        // Per-capita costs count the area's residents (an `area` clause).
        let residents = crate::policy::cost_residents(world, r.population(), p, town);
        let cost = crate::policy::annual_cost(&t, p, residents, price, &|pl| {
            crate::economy::plants::jobs_at(r.economy(), pl)
        });
        let borrow = crate::policy::borrow_share(&t);
        let revenue = crate::policy::annual_revenue(&t, p, residents, price);
        if revenue > 0.0 {
            income.push((m, revenue * p.progress as f64 * fin.funded_share(p.id.0)));
        }
        let category = t.category as usize;
        if let Some(a) = fin.appropriations.get_mut(&p.id.0) {
            a.annual_cost = cost;
            a.borrow_share = borrow;
        } else if let Some(treasury) = fin.local.get(m) {
            // New law: fund what fits in last year's room plus a 3% contingency.
            let old = policy.replaces(p).map(|o| o.id.0);
            let existing: f64 = fin
                .appropriations
                .iter()
                .filter(|(id, a)| a.municipality == p.jurisdiction && Some(**id) != old)
                .map(|(_, a)| a.from_budget())
                .sum();
            // A borrowed share needs no room in the budget.
            let needs = cost * (1.0 - borrow);
            let mut share = first_share(room(treasury, &e.fiscal), existing, needs);
            // A law that replaces one in force has at least that one's money
            // (`policy::supersede`). The old one runs on at the share it had
            // until then, and is charged for no more.
            if let Some((id, a)) = old.and_then(|id| Some((id, fin.appropriations.get_mut(&id)?))) {
                if needs > 0.0 {
                    share = share.pmax((a.from_budget() / needs).pmin(1.0));
                }
                if share > 0.0 {
                    a.annual_cost = 0.0;
                    replaced.insert(id);
                }
            }
            fin.appropriations.insert(
                p.id.0,
                Appropriation {
                    municipality: p.jurisdiction,
                    category,
                    annual_cost: cost,
                    funded_share: share,
                    borrow_share: borrow,
                },
            );
        }
    }
    for a in fin.appropriations.values() {
        if let Some(t) = fin.local.get_mut(a.municipality as usize) {
            if a.borrow_share > 0.0 {
                // The borrowed part is spent too, and added to the debt.
                let monthly = a.annual_cost * a.funded_share / 12.0;
                let borrowed = Money::from_units((monthly * a.borrow_share) as i64);
                let paid = Money::from_units((monthly * (1.0 - a.borrow_share)) as i64);
                t.spend(Category::ALL[a.category.min(Category::ALL.len() - 1)], paid);
                t.debt += borrowed;
            } else {
                let spend = Money::from_units((a.annual_cost * a.funded_share / 12.0) as i64);
                t.spend(
                    Category::ALL[a.category.min(Category::ALL.len() - 1)],
                    spend,
                );
            }
        }
    }
    for (m, v) in income {
        if let Some(t) = fin.local.get_mut(m) {
            t.earn(Revenue::Fees, Money::from_units((v / 12.0) as i64));
        }
    }

    // Money may go missing from the accounts (a real loss, settled below
    // with the month's bills).
    audit::monthly(fin, r, out);
    let borrowing = &r.content.economy.borrowing;
    let all = fin
        .local
        .iter_mut()
        .chain(fin.regional.iter_mut())
        .chain(fin.national.iter_mut());
    for t in all {
        for (i, cat) in Category::ALL.iter().enumerate() {
            let monthly = Money(t.budget[i].0 / 12);
            t.spend(*cat, monthly);
        }
        let interest = t.debt.scale((rate + spread(borrowing, t)) / 12.0);
        t.interest_ytd += interest;
        t.cash -= interest;
        let reserve = if t.tier == TierKind::National {
            reserve_n
        } else {
            t.budget_total().scale(e.fiscal.reserve)
        };
        t.settle(reserve);
    }
    ladder(fin, r, out);
}

/// The room a treasury has for a new law until its next budget: what last
/// year's revenue left after interest and the budget, plus a contingency
/// (`fiscal.contingency` of the budget).
pub fn room(t: &Treasury, f: &mandate_content::FiscalParams) -> f64 {
    let budget = t.budget_total().units() as f64;
    (t.last_year.revenue.units() as f64 - t.last_year.interest.units() as f64 - budget).pmax(0.0)
        + budget * f.contingency
}

/// The share of a new law's cost funded until the next budget year (the
/// funding rule as a pure function, shared with the impact estimate,
/// DEC-111): what fits in the treasury's `room` after the programmes
/// already paid from the budget (`existing`). `needs` is its yearly cost
/// less any borrowed share, which needs no room.
pub fn first_share(room: f64, existing: f64, needs: f64) -> f64 {
    if needs <= 0.0 {
        1.0
    } else {
        clamp((room - existing) / needs, 0.0, 1.0)
    }
}

/// The share every programme of a jurisdiction is funded at from a budget
/// year on: programmes may take `cap` of the `budget`
/// (`fiscal.programme_cap`); beyond that all are pro-rated. `full` is
/// their yearly cost from the budget in full.
pub fn capped_share(cap: f64, budget: f64, full: f64) -> f64 {
    if full <= 0.0 {
        1.0
    } else {
        clamp(cap * budget / full, 0.0, 1.0)
    }
}

/// The treasury of a jurisdiction (DEC-098): a town's, a region's, the
/// nation's.
pub fn treasury(fin: &FinanceState, at: crate::world::Jurisdiction) -> Option<&Treasury> {
    use crate::world::Jurisdiction as J;
    match at {
        J::Municipality { id } => fin.local.get(id.index()),
        J::Region { id } => fin.regional.get(id.index()),
        J::Nation => fin.national.as_ref(),
    }
}

/// The day a jurisdiction's budget year turns next after `date`. Every
/// treasury, whatever its tier, closes its books on 1 January
/// ([`new_budget_year`]); a tier with its own fiscal year would be read
/// here.
pub fn budget_year_turns(
    at: crate::world::Jurisdiction,
    date: mandate_core::SimDate,
) -> mandate_core::SimDate {
    let _ = at;
    mandate_core::SimDate::from_ymd(date.calendar().year + 1, 1, 1)
}

/// Bounds of one budget change asked for by another domain.
pub const BUDGET_FACTOR: [f64; 2] = [0.8, 1.25];
/// Changes voted for one budget year, at most.
pub const VOTES_CAP: usize = 8;

/// A change voted into a jurisdiction's next budget (DEC-109: the budget
/// round): one line of the discretionary budget (an index into
/// `Category::ALL`), or every line, × `factor` against what the baseline
/// rule would set.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BudgetVote {
    pub category: Option<u8>,
    pub factor: f64,
}

/// Vote a change into a jurisdiction's next budget: when its budget year
/// turns ([`new_budget_year`]) the baseline budget is set as ever, then
/// each voted change is applied to it, and the votes are spent. Finance's
/// own change: the applier of `Effect::Budget`, and the commands that ask
/// for it outside the scheduler.
pub fn vote_budget(
    fin: &mut FinanceState,
    at: crate::world::Jurisdiction,
    category: Option<usize>,
    factor: f64,
) {
    use crate::world::Jurisdiction as J;
    if !factor.is_finite() || category.is_some_and(|c| c >= Category::ALL.len()) {
        return;
    }
    let t = match at {
        J::Municipality { id } => fin.local.get_mut(id.index()),
        J::Region { id } => fin.regional.get_mut(id.index()),
        J::Nation => fin.national.as_mut(),
    };
    let Some(t) = t else { return };
    if t.voted.len() >= VOTES_CAP {
        return;
    }
    t.voted.push(BudgetVote {
        category: category.map(|c| c as u8),
        factor: clamp(factor, BUDGET_FACTOR[0], BUDGET_FACTOR[1]),
    });
}

/// Finance domain, daily: changes to the next budget, and to a treasury
/// (a disaster's bill, an asset sold, a bailout), other domains asked for.
pub fn effects(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    use crate::scheduler::Effect;
    for q in out.take(|e| {
        matches!(
            e,
            Effect::Budget { .. } | Effect::Treasury { .. } | Effect::Inquiry { .. }
        )
    }) {
        match q.effect {
            Effect::Inquiry { at } => {
                audit::inquire(fin, out.events, r.content, r.meta.seed, r.date, at, q.cause);
            }
            Effect::Budget {
                at,
                category,
                factor,
            } => vote_budget(fin, at, category, factor),
            Effect::Treasury { at, change } => ladder::change(fin, r, out, at, change, q.cause),
            _ => {}
        }
    }
}

/// What a treasury pays to borrow over the policy rate: its tier's spread,
/// rising with its debt against a year's revenue beyond what lenders
/// ignore (`economy.borrowing`). Never below the tier's: a prudent
/// jurisdiction pays what it always has.
pub fn spread(b: &mandate_content::BorrowingParams, t: &Treasury) -> f64 {
    let i = match t.tier {
        TierKind::Local => 0,
        TierKind::Regional => 1,
        TierKind::National => 2,
    };
    let base = b.spreads[i];
    // A year's revenue: last year's, else (in the first year) the budget.
    let revenue = if t.last_year.revenue.0 > 0 {
        t.last_year.revenue
    } else {
        t.budget_total()
    };
    let ratio = t.debt.units() as f64 / (revenue.units() as f64).pmax(1.0);
    base + clamp(
        (ratio - b.free_ratio[i]) * b.per_ratio,
        0.0,
        b.max_extra.pmax(0.0),
    )
}

/// Yearly: close the books and set next year's budgets.
///
/// Baseline fiscal policy (until governments are run by players and NPCs,
/// M3–M4): discretionary budgets are indexed to wages and population so public
/// services stay constant in real terms. Local budgets also respond to their
/// own revenue; the national budget has a mild debt brake.
pub fn new_budget_year(fin: &mut FinanceState, r: &Reads<'_>, out: &mut Outs<'_>) {
    // The audit closes the year's books: what went missing and was not
    // found sooner is found now.
    audit::year_close(fin, r, out);
    let year = r.date.calendar().year.saturating_sub(1);
    let econ = r.economy();
    let gdp = econ.national.gdp;
    // Real public services held constant: index to prices × productivity.
    let wage_index = (econ.national.price_level * econ.national.productivity_index).pmax(0.1);
    let pop_index = (r.population().total() as f64 / fin.base_population.pmax(1.0)).pmax(0.1);
    let f = &r.content.economy.fiscal;
    // The new budget adopts every enacted programme (DEC-024: appropriation is
    // yearly). Programmes may take `fiscal.programme_cap` of a town's
    // budget; beyond that all are pro-rated. Baseline services make room
    // below.
    for m in 0..fin.local.len() {
        let budget = fin.local[m].budget_total().units() as f64;
        let full: f64 = fin
            .appropriations
            .values()
            .filter(|a| a.municipality as usize == m)
            .map(|a| a.annual_cost * (1.0 - a.borrow_share))
            .sum();
        // An administrator funds the programmes only as far as
        // `fiscal.administered_programmes` of the budget.
        let cap = if fin.local[m].strain.administered.is_some() {
            f.administered_programmes
        } else {
            f.programme_cap
        };
        let share = capped_share(cap, budget, full);
        for a in fin
            .appropriations
            .values_mut()
            .filter(|a| a.municipality as usize == m)
        {
            a.funded_share = share;
        }
    }
    let programme_cost_by_idx: std::collections::BTreeMap<usize, f64> = (0..fin.local.len())
        .map(|m| (m, fin.programmes_cost(m as u32)))
        .collect_map();
    // The programmes that take the money, costliest first (DEC-115: "Why?"
    // on a cut, a rate rise or new borrowing names them).
    let culprits: Vec<Vec<u32>> = (0..fin.local.len())
        .map(|m| culprits_of(fin, m as u32))
        .collect();
    let mut national_gap: Option<f64> = None;
    let mut local_short: Vec<(TierKind, usize, f64)> = Vec::new();
    let n_local = fin.local.len();
    let n_regional = fin.regional.len();
    let all = fin
        .local
        .iter_mut()
        .chain(fin.regional.iter_mut())
        .chain(fin.national.iter_mut());
    for (k, t) in all.enumerate() {
        let idx = if k < n_local {
            k
        } else if k < n_local + n_regional {
            k - n_local
        } else {
            0
        };
        let revenue: Money = t.revenue_ytd.iter().copied().sum();
        let spending: Money = t.spending_ytd.iter().copied().sum();
        t.last_year = YearSummary {
            year,
            revenue,
            spending,
            interest: t.interest_ytd,
            balance: revenue - spending - t.interest_ytd,
            debt: t.debt,
        };
        let mut target = wage_index * pop_index;
        match t.tier {
            TierKind::Local | TierKind::Regional => {
                // Sub-national governments feel their own revenue position.
                let cover = if spending.0 > 0 {
                    revenue.0 as f64 / spending.0 as f64
                } else {
                    1.0
                };
                target *= clamp(cover, 0.85, 1.1).sqrt();
            }
            TierKind::National => {
                // Debt brake: consolidation grows with debt above 60% of output.
                let debt_ratio = if gdp > 0.0 {
                    t.debt.units() as f64 / gdp
                } else {
                    0.0
                };
                if debt_ratio > 0.6 {
                    target *= 1.0 - (debt_ratio - 0.6).pmin(0.8) * 0.25;
                }
            }
        }
        let current = t.budget_total();
        let mut goal = t.base_budget_total.scale(target);
        if t.tier == TierKind::National {
            // Revenue-aware: the gap between discretionary needs and what
            // revenue supports (after entitlements, grants, interest, and a
            // 2% deficit allowance) is closed half by taxes, half by trims.
            let entitlements = t.spending_ytd[Category::Social as usize];
            let grants = (t.spending_ytd[Category::Administration as usize]
                - t.budget[Category::Administration as usize])
                .max(Money::ZERO);
            let allowance = Money::from_units((gdp * 0.02) as i64);
            let cap = revenue - entitlements - grants - t.interest_ytd + allowance;
            let gap = (goal - cap).units() as f64 / gdp.pmax(1.0);
            national_gap = Some(gap);
            if gap > 0.0 {
                let trimmed = goal - (goal - cap).scale(0.5);
                goal = trimmed.max(current.scale(0.95));
            }
        }
        if matches!(t.tier, TierKind::Local | TierKind::Regional) {
            // Balanced-budget baseline: spend no more than revenue after
            // interest and a planned debt paydown (`fiscal.paydown`);
            // shortfalls raise local taxes, cut services by at most
            // `fiscal.cut_step`, and leave the rest to be borrowed.
            let programmes = if t.tier == TierKind::Local {
                Money::from_units(programme_cost_by_idx.get(&idx).copied().unwrap_or(0.0) as i64)
            } else {
                Money::ZERO
            };
            // Cash in hand beyond the reserve (`fiscal.reserve_cap`) is
            // planned to be spent down (`fiscal.drawdown` of it a year): a
            // reserve softens a gap before rates or services give way.
            let spare = (t.cash - current.scale(f.reserve_cap)).max(Money::ZERO);
            // Funded programmes crowd out baseline services (a real tradeoff).
            let cap = revenue - t.interest_ytd - t.debt.scale(f.paydown) - pass_through_estimate(t)
                + spare.scale(f.drawdown)
                - programmes;
            t.strain.rate_rise = 0.0;
            t.strain.cut = 0.0;
            t.strain.gap = 0.0;
            t.strain.culprits = if t.tier == TierKind::Local {
                culprits.get(idx).cloned().unwrap_or_default()
            } else {
                Vec::new()
            };
            if cap < goal {
                local_short.push((
                    t.tier,
                    idx,
                    (goal - cap).units() as f64 / goal.units().max(1) as f64,
                ));
                // Services fall at most `cut_step` a year, and never below
                // `service_floor` of what they should be (what a town
                // must still provide): past both, the gap is borrowed.
                goal = cap
                    .max(current.scale(1.0 - f.cut_step))
                    .max(goal.scale(f.service_floor));
                if goal < current && current.0 > 0 {
                    t.strain.cut = (current - goal).units() as f64 / current.units() as f64;
                }
                if goal > cap && goal.0 > 0 {
                    t.strain.gap =
                        (goal - cap.max(Money::ZERO)).units() as f64 / goal.units() as f64;
                }
            }
            // A bailout's strings, or an administrator: the budget is held
            // under what the rule would set.
            if t.strain.hold > 0.0 {
                goal = goal.scale(t.strain.hold);
                t.strain.hold = 0.0;
            }
            // An administrator balances the books: no floor and no step, the
            // budget at what revenue leaves after the debt's paydown, and
            // held under that.
            if t.strain.administered.is_some() {
                goal = goal.min(cap.max(Money::ZERO)).scale(f.administered_hold);
                t.strain.gap = 0.0;
            }
        }
        if current.0 > 0 {
            for b in t.budget.iter_mut() {
                *b = b.scale_ratio(goal.0, current.0);
            }
        }
        // What was voted for this year, on top of the baseline.
        for vote in std::mem::take(&mut t.voted) {
            for (i, b) in t.budget.iter_mut().enumerate() {
                if vote.category.is_none_or(|c| usize::from(c) == i) {
                    *b = b.scale(vote.factor);
                }
            }
        }
        t.revenue_ytd.iter_mut().for_each(|v| *v = Money::ZERO);
        t.spending_ytd.iter_mut().for_each(|v| *v = Money::ZERO);
        t.interest_ytd = Money::ZERO;
    }
    // Tax adjustments (baseline fiscal rule until governments set taxes, M3).
    if let Some(gap) = national_gap {
        let step = clamp(gap * 0.5, -0.003, 0.006);
        let caps = [0.18, 0.32, 0.48];
        for (c, rate) in fin.taxes.income.iter_mut().enumerate() {
            *rate = clamp(*rate + step * [0.6, 1.0, 1.3][c], 0.02, caps[c]);
        }
    }
    for (tier, i, short) in local_short {
        let bump = 1.0 + clamp(short * f.rate_share, 0.0, f.rate_step);
        let rose = match tier {
            TierKind::Local => fin.taxes.property.get_mut(i).map(|rate| {
                let was = *rate;
                *rate = clamp(*rate * bump, 0.002, f.rate_cap.pmax(0.002));
                *rate / was.pmax(1e-9) - 1.0
            }),
            TierKind::Regional => fin.taxes.sales.get_mut(i).map(|rate| {
                let was = *rate;
                *rate = clamp(*rate * bump, 0.01, 0.15);
                *rate / was.pmax(1e-9) - 1.0
            }),
            TierKind::National => None,
        };
        let t = match tier {
            TierKind::Local => fin.local.get_mut(i),
            TierKind::Regional => fin.regional.get_mut(i),
            TierKind::National => None,
        };
        if let (Some(t), Some(rose)) = (t, rose) {
            t.strain.rate_rise = rose.pmax(0.0);
        }
    }
    // A town with more cash in hand than `fiscal.reserve_cap` of its budget
    // and no debt hands the surplus back through its rate (the same rule as
    // a rise, the other way): a balanced-budget town does not hoard, so a
    // reserve softens a hard year and no more (DEC-115 §3).
    for (i, t) in fin.local.iter().enumerate() {
        let budget = t.budget_total();
        let spare = t.cash - budget.scale(f.reserve_cap);
        if f.reserve_cap <= 0.0 || t.debt.0 > 0 || spare.0 <= 0 || t.strain.rate_rise > 0.0 {
            continue;
        }
        let revenue = t.last_year.revenue.units() as f64;
        if revenue <= 0.0 {
            continue;
        }
        let cut = clamp(
            spare.units() as f64 / revenue * f.rate_share,
            0.0,
            f.rate_step,
        );
        if let Some(rate) = fin.taxes.property.get_mut(i) {
            *rate = clamp(*rate * (1.0 - cut), 0.002, f.rate_cap.pmax(0.002));
        }
    }
    // The year's news, town by town and region by region: what closing the
    // gap took, and whom it took it for.
    budget_news(fin, r, out);
    ladder(fin, r, out);
    if let Some(n) = &fin.national {
        let debt_ratio = if gdp > 0.0 {
            n.debt.units() as f64 / gdp
        } else {
            0.0
        };
        out.events.record(
            r.date,
            EventKind::NationalBudget {
                year,
                balance: n.last_year.balance.units(),
                debt_pct_gdp: (debt_ratio * 100.0).round() as u32,
            },
            Cause::Process(Process::Budget),
        );
    }
}

/// Grants a regional treasury passes down to municipalities (booked as
/// Administration spending outside the discretionary budget).
fn pass_through_estimate(t: &Treasury) -> Money {
    if t.tier == TierKind::Regional {
        let admin_budget = t.budget[Category::Administration as usize];
        (t.spending_ytd[Category::Administration as usize] - admin_budget).max(Money::ZERO)
    } else {
        Money::ZERO
    }
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    mandate_core::math::clamp(x, lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> EconomyParams {
        let src = mandate_content::bundle::read_dir_sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),
        )
        .unwrap();
        mandate_content::load(&src).unwrap().0.economy
    }

    fn treasury(debt: i64, revenue: i64) -> Treasury {
        let mut t = Treasury::new(TierKind::Local, Money::from_units(revenue), &params());
        t.debt = Money::from_units(debt);
        t.last_year.revenue = Money::from_units(revenue);
        t
    }

    /// A prudent town pays its tier's spread; debt beyond what lenders
    /// ignore raises it, up to the cap.
    #[test]
    fn borrowing_costs_rise_with_debt() {
        let b = params().borrowing;
        let base = b.spreads[0];
        assert_eq!(spread(&b, &treasury(0, 1_000_000)), base);
        assert_eq!(spread(&b, &treasury(100_000, 1_000_000)), base);
        let one = spread(&b, &treasury(1_000_000, 1_000_000));
        assert!((one - (base + (1.0 - b.free_ratio[0]) * b.per_ratio)).abs() < 1e-12);
        let huge = spread(&b, &treasury(1_000_000_000, 1_000_000));
        assert!((huge - (base + b.max_extra)).abs() < 1e-12);
    }
}
