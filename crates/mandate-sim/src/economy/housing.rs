//! Municipal housing markets: stock, households, vacancy, rents, prices,
//! construction.
//!
//! Rent clears vacancy: it rises while vacancy is below target. Households
//! answer rent: as a year's rent takes more of a middle-class income,
//! adults double up or form households later, so effective demand falls and
//! rent is bounded by incomes. Builders answer price over build cost and
//! vacancy; zoning scales private building and public programmes add homes
//! directly. The starting state is an equilibrium: at the target vacancy and
//! the neutral rate, starts equal the baseline and stay there. Parameters:
//! `EconomyParams::housing` (content).
//!
//! By neighbourhood (DEC-116): the stock, the pipeline, the households and
//! so the vacancy are kept per neighbourhood (`Housing::hoods`), and the
//! town's are their sums. Rent and price stay the town's (one market,
//! DEC-019). Builders answer the town's price and their own
//! neighbourhood's vacancy; what they build beyond replacing the stock
//! leans to land (`HousingParams::land`, by kind), and zoning with an
//! `area` scales building there only. A programme with an `area` builds
//! there; one without builds where builders would. Households are placed
//! by the adults living in each neighbourhood, and movers settle where
//! homes stand empty (`population::migration`), so a neighbourhood that
//! builds draws people to it.

use crate::world::{Municipality, NeighborhoodId, SettlementClass};
use mandate_content::{EconomyParams, HousingParams};
use mandate_core::math::PortableFloat;
use mandate_core::math::{clamp, pow};
use serde::{Deserialize, Serialize};

/// Numerical guard on vacancy (headship keeps it far inside in practice).
const VACANCY_BOUNDS: (f64, f64) = (-0.5, 0.6);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Housing {
    /// The town's dwellings: the sum of its neighbourhoods' once split.
    pub stock: f64,
    /// Households formed: adults over adults per household at the current
    /// rent burden (`households`).
    pub households: f64,
    pub vacancy: f64,
    /// Average monthly rent (nominal).
    pub rent: f64,
    /// Average dwelling price (nominal).
    pub price: f64,
    /// Completions due in each coming month (front = next month).
    pub pipeline: Vec<f64>,
    /// Baseline monthly starts (for the construction-demand index).
    pub base_starts: f64,
    pub last_starts: f64,
    /// Of last month's starts, those the town's laws made (2026-12-22): its
    /// programmes' homes, and what its zoning added to private building
    /// (below 0 where it held some back). Not written while there are none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub law_starts: f64,
    /// Local build cost at price level 1.0 (land and labour are local).
    pub build_cost: f64,
    /// Whole dwellings as play began (TOWN_GENERATION §4.2, §15 E1):
    /// recorded once by `economy::record_baselines`, never changed after.
    /// The town layout reserves land over it; no system reads it.
    pub baseline_stock: u32,
    /// The town's neighbourhoods' homes (DEC-116), in the town's
    /// neighbourhood order. Stock, households, pipeline and starts above
    /// are their sums. Empty only before the first split (a save from
    /// before it is split at its first month).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hoods: Vec<HoodHousing>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

/// One neighbourhood's homes (DEC-116).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoodHousing {
    pub hood: NeighborhoodId,
    pub stock: f64,
    /// Households living here: the town's, by the adults living here.
    pub households: f64,
    pub vacancy: f64,
    /// Completions due here in each coming month (front = next month).
    pub pipeline: Vec<f64>,
    /// Homes started here last month (private and public).
    pub last_starts: f64,
    /// Of them, public programmes' homes.
    pub public_starts: f64,
    /// Its share of the homes of the town's programmes with no `area` (last
    /// month's split; the shares sum to 1 over the town).
    pub public_share: f64,
}

impl Housing {
    /// A neighbourhood's homes, once the town is split.
    pub fn hood(&self, id: NeighborhoodId) -> Option<&HoodHousing> {
        self.hoods.iter().find(|h| h.hood == id)
    }

    /// Set the town's stock, households, pipeline and starts to the sums
    /// of its neighbourhoods' (nothing while it has none).
    pub fn total(&mut self) {
        if self.hoods.is_empty() {
            return;
        }
        self.stock = self.hoods.iter().map(|x| x.stock).sum();
        self.households = self.hoods.iter().map(|x| x.households).sum();
        self.last_starts = self.hoods.iter().map(|x| x.last_starts).sum();
        let n = self
            .hoods
            .iter()
            .map(|x| x.pipeline.len())
            .max()
            .unwrap_or(0);
        self.pipeline = (0..n)
            .map(|i| {
                self.hoods
                    .iter()
                    .map(|x| x.pipeline.get(i).copied().unwrap_or(0.0))
                    .sum()
            })
            .collect();
    }
}

/// A vacancy from households and stock (guarded).
fn vacancy_of(households: f64, stock: f64) -> f64 {
    clamp(
        1.0 - households / stock.pmax(1.0),
        VACANCY_BOUNDS.0,
        VACANCY_BOUNDS.1,
    )
}

/// The land for building of a neighbourhood kind (`HousingParams::land`).
pub fn land_of(p: &HousingParams, kind: crate::world::NeighborhoodKind) -> f64 {
    use crate::world::NeighborhoodKind as K;
    let l = &p.land;
    match kind {
        K::Core => l.core,
        K::Inner => l.inner,
        K::Waterfront => l.waterfront,
        K::Industrial => l.industrial,
        K::Suburb => l.suburb,
        K::Rural => l.rural,
    }
    .pmax(0.0)
}

/// Share a town's housing out to its neighbourhoods by the adults living
/// in each (as play begins, and for a save from before the split): each at
/// the town's vacancy, with its share of the pipeline and of the starts.
/// The town's figures become the sums.
pub fn split(h: &mut Housing, hoods: &[NeighborhoodId], adults: &[f64]) {
    if hoods.is_empty() {
        h.hoods.clear();
        return;
    }
    let sum: f64 = adults.iter().map(|a| a.pmax(0.0)).sum();
    let share = |i: usize| {
        if sum > 0.0 {
            adults.get(i).copied().unwrap_or(0.0).pmax(0.0) / sum
        } else {
            1.0 / hoods.len() as f64
        }
    };
    h.hoods = hoods
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let s = share(i);
            HoodHousing {
                hood: *id,
                stock: h.stock * s,
                households: h.households * s,
                vacancy: h.vacancy,
                pipeline: h.pipeline.iter().map(|x| x * s).collect(),
                last_starts: h.last_starts * s,
                public_starts: 0.0,
                public_share: s,
            }
        })
        .collect();
    h.total();
}

/// Whether a town's split names exactly these neighbourhoods, in order.
pub fn split_matches(h: &Housing, hoods: &[NeighborhoodId]) -> bool {
    h.hoods.len() == hoods.len() && h.hoods.iter().zip(hoods).all(|(x, id)| x.hood == *id)
}

/// The town's households, placed in its neighbourhoods by the adults
/// living in each (`adults` in the town's order).
pub fn place_households(h: &mut Housing, households: f64, adults: &[f64]) {
    h.households = households;
    if h.hoods.is_empty() {
        return;
    }
    let sum: f64 = adults.iter().map(|a| a.pmax(0.0)).sum();
    let stock: f64 = h.hoods.iter().map(|x| x.stock.pmax(0.0)).sum();
    let n = h.hoods.len() as f64;
    for (i, x) in h.hoods.iter_mut().enumerate() {
        let s = if sum > 0.0 {
            adults.get(i).copied().unwrap_or(0.0).pmax(0.0) / sum
        } else if stock > 0.0 {
            x.stock.pmax(0.0) / stock
        } else {
            1.0 / n
        };
        x.households = households * s;
    }
}

/// Damage to a town's homes: `fraction` of the town's, felt by each
/// neighbourhood × how hard it was hit against the town (`relative`, by
/// neighbourhood id; none given: evenly), at most 90% of a
/// neighbourhood's.
pub fn damage(h: &mut Housing, fraction: f64, relative: &[(u32, f64)]) {
    let f = clamp(fraction, 0.0, 0.5);
    if h.hoods.is_empty() {
        h.stock *= 1.0 - f;
        return;
    }
    for x in &mut h.hoods {
        let rel = if relative.is_empty() {
            1.0
        } else {
            relative
                .iter()
                .find(|(id, _)| *id == x.hood.0)
                .map_or(0.0, |(_, r)| r.pmax(0.0))
        };
        x.stock *= 1.0 - clamp(f * rel, 0.0, 0.9);
    }
    h.total();
}

/// Households `adults` form when a year's `rent` is set against a
/// middle-class income: fewer (doubling up) as the burden rises.
pub fn households(adults: f64, rent: f64, middle_income: f64, p: &HousingParams) -> f64 {
    let burden = (rent * 12.0 / middle_income.pmax(1.0)).pmax(1e-3);
    let ratio = burden / p.reference_burden.pmax(1e-3);
    let per = p.adults_per_household * pow(ratio, p.headship_elasticity);
    let [lo, hi] = p.adults_per_household_range;
    adults / clamp(per, lo, hi.pmax(lo)).pmax(0.1)
}

/// Prices, rent and build cost from geography; stock and households follow
/// in `settle_start` once incomes exist.
pub fn init(mu: &Municipality, adults: f64, e: &EconomyParams, wealth: f64) -> Housing {
    let p = &e.housing;
    let class_factor = match mu.class {
        SettlementClass::Metro => 1.7,
        SettlementClass::City => 1.25,
        SettlementClass::Town => 0.95,
        SettlementClass::Rural => 0.7,
    };
    let price = e.base_dwelling_price * class_factor * (1.0 + 0.3 * mu.geo.scenic) * wealth;
    let mut h = Housing {
        rent: price * p.rent_yield / 12.0,
        price,
        // Building is mildly profitable at the starting equilibrium.
        build_cost: price * p.build_cost_share,
        // Recorded as play begins, after the history burn-in.
        baseline_stock: 0,
        ..Housing::default()
    };
    // Until incomes are known, households form at the reference rate.
    let per = p.adults_per_household.pmax(0.1);
    size_stock(&mut h, adults / per, e);
    h
}

/// The starting equilibrium, once incomes are known: households at the
/// starting rent burden, a stock at the target vacancy, and baseline starts
/// that replace demolitions and house new households.
pub fn settle_start(h: &mut Housing, adults: f64, middle_income: f64, e: &EconomyParams) {
    let n = households(adults, h.rent, middle_income, &e.housing);
    size_stock(h, n, e);
}

fn size_stock(h: &mut Housing, households: f64, e: &EconomyParams) {
    let p = &e.housing;
    h.households = households;
    h.stock = households / (1.0 - e.target_vacancy);
    h.vacancy = e.target_vacancy;
    h.base_starts = h.stock * (p.demolition_rate + p.base_growth) / 12.0;
    h.last_starts = h.base_starts;
    h.pipeline = vec![h.base_starts; e.construction_lag_months as usize];
}

pub fn starts_index(h: &Housing) -> f64 {
    h.last_starts / h.base_starts.pmax(1e-9)
}

/// Building work against the baseline's: what construction hires by. The
/// market's own starts stand for the whole trade (offices, extensions and
/// repairs boom and slump with them). The homes a law adds are homes and no
/// more: they take `law_building` of that work each.
pub fn building_work(h: &Housing, p: &HousingParams) -> f64 {
    let base = h.base_starts.pmax(1e-9);
    let market = (h.last_starts - h.law_starts) / base;
    (pow(market.pmax(0.1), 0.6) + p.law_building * h.law_starts / base).pmax(0.0)
}

/// What the town's rules ask of its housing market this month.
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    /// Homes public programmes start a year (all of them, those with an
    /// `area` included).
    pub public_units_per_year: f64,
    /// Scales private starts town-wide (zoning).
    pub starts_multiplier: f64,
    /// The property tax rate in force (share of value a year).
    pub property_tax: f64,
    /// The most rent may rise in a year while a cap is in force.
    pub rent_cap: Option<f64>,
    /// Per neighbourhood, in the split's order (empty: every neighbourhood
    /// even, no local law).
    pub local: Vec<Local>,
}

/// What a neighbourhood brings to where homes are built (DEC-116).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Local {
    /// Its land for building (`HousingParams::land` of its kind).
    pub land: f64,
    /// Zoning of this neighbourhood alone (a law's `area`): scales private
    /// starts here.
    pub starts_multiplier: f64,
    /// Homes a year programmes with an `area` build here (part of
    /// `Rules::public_units_per_year`).
    pub public_units_per_year: f64,
}

impl Default for Local {
    fn default() -> Self {
        Local {
            land: 1.0,
            starts_multiplier: 1.0,
            public_units_per_year: 0.0,
        }
    }
}

impl Rules {
    /// No programmes, no zoning change, no cap, the content's tax rate.
    pub fn none(e: &EconomyParams) -> Self {
        Rules {
            public_units_per_year: 0.0,
            starts_multiplier: 1.0,
            property_tax: e.taxes.property,
            rent_cap: None,
            local: Vec::new(),
        }
    }
}

/// The month's rise in rent the market asks at a vacancy gap (target less
/// vacancy) and inflation. Above target, homes beyond need lower rents
/// less (`economy.returns.oversupply_damping`, §2.22).
pub fn rent_growth(gap: f64, inflation: f64, e: &EconomyParams) -> f64 {
    let fall = if gap < 0.0 {
        e.returns
            .rent_fall(e.target_vacancy - gap, e.target_vacancy)
    } else {
        1.0
    };
    gap * e.housing.rent_response * fall + inflation / 12.0
}

/// A cap of `cap` a year holds a month's rise of `growth`.
fn binds(growth: f64, cap: f64) -> bool {
    growth > cap / 12.0
}

/// Whether a rent cap of `cap` a year holds the town's rent now: the rise
/// the market asks at the town's vacancy (as of its last month) is more
/// than the cap allows (the rule `step` applies; the laws in the street
/// show a cap's notices only while it binds).
pub fn rent_cap_binds(h: &Housing, inflation: f64, e: &EconomyParams, cap: f64) -> bool {
    binds(rent_growth(e.target_vacancy - h.vacancy, inflation, e), cap)
}

pub fn step(
    h: &mut Housing,
    policy_rate: f64,
    inflation: f64,
    price_level: f64,
    e: &EconomyParams,
    rules: &Rules,
) {
    let p = &e.housing;
    // Completions arrive; new starts join the back of the pipeline. By
    // neighbourhood once split; the town's are the sums.
    if h.hoods.is_empty() {
        if !h.pipeline.is_empty() {
            h.stock += h.pipeline.remove(0);
        }
        h.stock *= 1.0 - p.demolition_rate / 12.0;
    } else {
        for x in &mut h.hoods {
            if !x.pipeline.is_empty() {
                x.stock += x.pipeline.remove(0);
            }
            x.stock *= 1.0 - p.demolition_rate / 12.0;
            x.vacancy = vacancy_of(x.households, x.stock);
        }
        h.total();
    }
    h.vacancy = vacancy_of(h.households, h.stock);
    let gap = e.target_vacancy - h.vacancy;
    // Rent clears vacancy, unless a cap holds it (excess demand then shows
    // as a shortage: households form at the capped rent).
    let growth = rent_growth(gap, inflation, e);
    let capped = rules.rent_cap.is_some_and(|c| binds(growth, c));
    h.rent *= 1.0
        + match rules.rent_cap {
            Some(c) if capped => c / 12.0,
            _ => growth,
        };
    // Price: the rent net of the property tax, capitalised at the user cost
    // of housing (the real rate, a risk premium and the tax), against the
    // neutral rate's and the content's tax rate (at which a year's rent is
    // `rent_yield` of the price). A higher tax lowers what a home is worth
    // at once. Expected prices keep up with inflation; the gap closes slowly.
    let real_rate = (policy_rate - inflation).pmax(-0.02);
    let user_cost = |r: f64, tax: f64| (r + p.risk_premium + tax.pmax(0.0)).pmax(0.02);
    let multiple = user_cost(e.neutral_real_rate, e.taxes.property)
        / user_cost(real_rate, rules.property_tax)
        / p.rent_yield;
    let target_price = h.rent * 12.0 * multiple;
    h.price *= 1.0 + inflation / 12.0;
    h.price += (target_price - h.price) * p.price_adjustment;
    // Builders: price over build cost (1 at the start) and vacancy; a
    // shortage under a binding cap promises them no higher rents.
    let q = h.price * p.build_cost_share / (h.build_cost * price_level).pmax(1.0);
    let neutral_rate = e.neutral_real_rate + e.inflation_target;
    let rate_factor = clamp(1.0 - (policy_rate - neutral_rate) * 8.0, 0.3, 1.6);
    // How far builders would go beyond the baseline at a vacancy gap: the
    // town's price over cost and the gap (a shortage under a binding cap
    // promises them no higher rents).
    let beyond = |gap: f64| {
        let vacancy_signal = if capped {
            gap * p.capped_vacancy_signal
        } else {
            gap
        };
        (q - 1.0) * p.starts_price_response + vacancy_signal * p.starts_vacancy_response
    };
    if h.hoods.is_empty() {
        // Zoning scales private building; public programmes add homes directly.
        let signal = 1.0 + beyond(gap);
        let market = h.base_starts * clamp(signal, 0.0, p.starts_max) * rate_factor;
        let starts = market * rules.starts_multiplier + rules.public_units_per_year / 12.0;
        h.pipeline.push(starts);
        h.last_starts = starts;
        h.law_starts = starts - market;
        return;
    }
    build(h, rules, &beyond, rate_factor, e);
}

/// A split town's starts (DEC-116). Builders replace each neighbourhood's
/// share of the stock (the baseline, by stock); what they build beyond it
/// (or hold back) answers the town's price and the neighbourhood's own
/// vacancy, leaning to land (normalised so the stock-weighted mean is 1).
/// Zoning scales it town-wide and, with an `area`, in a neighbourhood
/// alone. Programmes with an `area` build there; the others build where
/// builders would (stock × land × the local signal, × local zoning).
fn build(
    h: &mut Housing,
    rules: &Rules,
    beyond: &dyn Fn(f64) -> f64,
    rate_factor: f64,
    e: &EconomyParams,
) {
    let p = &e.housing;
    let n = h.hoods.len();
    let local = |i: usize| rules.local.get(i).copied().unwrap_or_default();
    let stock: f64 = h.hoods.iter().map(|x| x.stock.pmax(0.0)).sum();
    let share: Vec<f64> = h
        .hoods
        .iter()
        .map(|x| {
            if stock > 0.0 {
                x.stock.pmax(0.0) / stock
            } else {
                1.0 / n as f64
            }
        })
        .collect();
    let mean_land: f64 = (0..n).map(|i| share[i] * local(i).land).sum();
    let land = |i: usize| {
        if mean_land > 0.0 {
            local(i).land / mean_land
        } else {
            1.0
        }
    };
    let mut private = vec![0.0; n];
    // The homes the town's laws add: zoning's here, programmes' below.
    let mut laws = 0.0;
    let mut want = vec![0.0; n];
    for (i, x) in h.hoods.iter().enumerate() {
        let extra = beyond(e.target_vacancy - x.vacancy);
        let l = local(i);
        let here = h.base_starts
            * share[i]
            * clamp(1.0 + extra * land(i), 0.0, p.starts_max)
            * rate_factor;
        private[i] = here * rules.starts_multiplier * l.starts_multiplier;
        laws += private[i] - here;
        // Where a programme with no area builds: where builders would.
        want[i] = share[i] * (1.0 + extra).pmax(0.0) * land(i) * l.starts_multiplier.pmax(0.0);
    }
    let area_units: f64 = (0..n)
        .map(|i| local(i).public_units_per_year.pmax(0.0))
        .sum();
    let town_units = (rules.public_units_per_year - area_units).pmax(0.0);
    let wsum: f64 = want.iter().sum();
    for (i, x) in h.hoods.iter_mut().enumerate() {
        x.public_share = if wsum > 0.0 { want[i] / wsum } else { share[i] };
        let public =
            (town_units * x.public_share + local(i).public_units_per_year.pmax(0.0)) / 12.0;
        let starts = private[i] + public;
        x.pipeline.push(starts);
        x.last_starts = starts;
        x.public_starts = public;
        laws += public;
    }
    h.law_starts = laws;
    h.total();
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

    fn start(e: &EconomyParams, burden: f64) -> (Housing, f64) {
        let middle_income = 45_000.0;
        let mut h = Housing {
            rent: burden * middle_income / 12.0,
            ..Housing::default()
        };
        h.price = h.rent * 12.0 / e.housing.rent_yield;
        h.build_cost = h.price * e.housing.build_cost_share;
        settle_start(&mut h, 10_000.0, middle_income, e);
        (h, middle_income)
    }

    /// Building work follows the market's starts, and the homes a law adds
    /// only by `law_building` (2026-12-22): a programme hires for its homes,
    /// not for a boom in all the trade does.
    #[test]
    fn building_work_counts_a_laws_homes_as_homes() {
        let e = params();
        let law = e.housing.law_building;
        let (mut h, _) = start(&e, 0.19);
        let usual = h.last_starts - h.law_starts;
        let work = |h: &Housing| building_work(h, &e.housing);
        assert!((work(&h) - 1.0).abs() < 1e-6);
        // As many homes again: by the market, and by a law.
        h.last_starts = usual * 2.0;
        assert!((work(&h) - pow(2.0, 0.6)).abs() < 1e-6);
        h.law_starts = usual;
        assert!((work(&h) - (1.0 + law)).abs() < 1e-6);
        assert!(1.0 + law < pow(2.0, 0.6));
    }

    /// The step tells the homes laws add from the market's: a programme's,
    /// and what looser zoning lets builders start.
    #[test]
    fn a_laws_starts_are_told_from_the_markets() {
        let e = params();
        let (a, _) = start(&e, 0.19);
        let rules = Rules {
            public_units_per_year: 120.0,
            starts_multiplier: 1.5,
            ..Rules::none(&e)
        };
        let neutral = e.neutral_real_rate + e.inflation_target;
        let (mut none, mut law) = (a.clone(), a);
        step(&mut none, neutral, 0.0, 1.0, &e, &Rules::none(&e));
        step(&mut law, neutral, 0.0, 1.0, &e, &rules);
        assert_eq!(none.law_starts, 0.0);
        assert!((law.last_starts - law.law_starts - none.last_starts).abs() < 1e-9);
        assert!((law.law_starts - (none.last_starts * 0.5 + 10.0)).abs() < 1e-9);
    }

    /// At the target vacancy, neutral rates and steady incomes, the market
    /// stays put: vacancy at target, starts at the baseline, real rent flat.
    #[test]
    fn the_start_is_an_equilibrium() {
        let e = params();
        let neutral = e.neutral_real_rate + e.inflation_target;
        for burden in [0.12, 0.19, 0.3] {
            let (mut h, income) = start(&e, burden);
            // Adults grow as the baseline building assumes.
            let mut adults = 10_000.0;
            let r0 = h.rent;
            let mut pl = 1.0;
            for _ in 0..240 {
                adults += 10_000.0 * e.housing.base_growth / 12.0;
                pl *= 1.0 + e.inflation_target / 12.0;
                step(
                    &mut h,
                    neutral,
                    e.inflation_target,
                    pl,
                    &e,
                    &Rules::none(&e),
                );
                h.households = households(adults, h.rent, income * pl, &e.housing);
                assert!(
                    (starts_index(&h) - 1.0).abs() < 0.02,
                    "{}",
                    starts_index(&h)
                );
            }
            assert!(
                (h.vacancy - e.target_vacancy).abs() < 0.002,
                "{}",
                h.vacancy
            );
            assert!(
                (h.rent / pl / r0 - 1.0).abs() < 0.03,
                "{}",
                h.rent / pl / r0
            );
        }
    }

    /// A town that keeps gaining adults faster than it builds: rent rises
    /// but is bounded by incomes (households double up), vacancy is a real
    /// quantity, and builders answer the shortage.
    #[test]
    fn a_shortage_is_bounded_by_incomes() {
        let e = params();
        let neutral = e.neutral_real_rate + e.inflation_target;
        let (mut h, income) = start(&e, 0.19);
        let mut adults = 10_000.0;
        for _ in 0..360 {
            adults *= 1.0 + 0.02 / 12.0;
            step(&mut h, neutral, 0.0, 1.0, &e, &Rules::none(&e));
            h.households = households(adults, h.rent, income, &e.housing);
        }
        let burden = h.rent * 12.0 / income;
        assert!(burden < 0.5, "burden {burden}");
        assert!(starts_index(&h) > 1.5, "starts {}", starts_index(&h));
        assert!(h.vacancy > -0.02, "vacancy {}", h.vacancy);
    }

    /// A higher property tax lowers what a home is worth at once (the price
    /// follows rent net of the tax), so builders start fewer homes; the
    /// stock then falls behind, and vacancy with it.
    #[test]
    fn the_property_tax_reaches_prices_and_starts() {
        let e = params();
        let neutral = e.neutral_real_rate + e.inflation_target;
        let (mut a, _) = start(&e, 0.19);
        let mut b = a.clone();
        let taxed = Rules {
            property_tax: e.taxes.property + 0.001,
            ..Rules::none(&e)
        };
        for _ in 0..24 {
            step(&mut a, neutral, 0.0, 1.0, &e, &Rules::none(&e));
            step(&mut b, neutral, 0.0, 1.0, &e, &taxed);
        }
        assert!(b.price < a.price * 0.995, "{} vs {}", b.price, a.price);
        assert!(
            b.last_starts < a.last_starts,
            "{} vs {}",
            b.last_starts,
            a.last_starts
        );
        assert!(b.stock < a.stock);
    }

    /// F7 (§2.22): above target vacancy each further empty home lowers rent
    /// less than the one before, but a glut still lowers it against
    /// inflation; at or below target the market is as before.
    #[test]
    fn homes_beyond_need_lower_rents_less_but_still_lower_them() {
        let e = params();
        assert!(e.returns.oversupply_damping > 0.0);
        let t = e.target_vacancy;
        let infl = e.inflation_target;
        let g = |v: f64| rent_growth(t - v, infl, &e);
        let mut linear = e.clone();
        linear.returns.oversupply_damping = 0.0;
        assert_eq!(g(t * 0.5), rent_growth(t * 0.5, infl, &linear));
        let step = 0.02;
        let first = g(t) - g(t + step);
        let later = g(t + 0.2) - g(t + 0.2 + step);
        assert!(first > later && later > 0.0, "{first} {later}");
        assert!(g(0.3) < 0.0, "a glut still lowers rents: {}", g(0.3));
        assert!(g(0.3) > rent_growth(t - 0.3, infl, &linear));
    }

    /// A rent cap holds rent growth to the cap while demand presses (the
    /// shortage shows as vacancy below target), prices (what building
    /// returns) fall with it, and rent jumps once the cap lifts.
    #[test]
    fn a_rent_cap_holds_rents_and_they_catch_up() {
        let e = params();
        let neutral = e.neutral_real_rate + e.inflation_target;
        let (mut free, income) = start(&e, 0.19);
        let mut capped = free.clone();
        let cap = Rules {
            rent_cap: Some(0.0),
            ..Rules::none(&e)
        };
        let mut adults = 10_000.0;
        for _ in 0..36 {
            adults *= 1.0 + 0.03 / 12.0;
            let r0 = capped.rent;
            step(&mut free, neutral, 0.0, 1.0, &e, &Rules::none(&e));
            step(&mut capped, neutral, 0.0, 1.0, &e, &cap);
            assert!(capped.rent <= r0 * (1.0 + 1e-12));
            free.households = households(adults, free.rent, income, &e.housing);
            capped.households = households(adults, capped.rent, income, &e.housing);
        }
        assert!(capped.rent < free.rent);
        assert!(capped.vacancy < free.vacancy);
        // Returns fall with the rents builders may charge.
        assert!(capped.price < free.price);
        let before = capped.rent;
        step(&mut capped, neutral, 0.0, 1.0, &e, &Rules::none(&e));
        assert!(
            capped.rent / before - 1.0 > 0.003,
            "{}",
            capped.rent / before
        );
    }

    /// Zoning scales private building once builders are building.
    #[test]
    fn zoning_scales_private_starts() {
        let e = params();
        let neutral = e.neutral_real_rate + e.inflation_target;
        let (mut a, _) = start(&e, 0.19);
        let mut b = a.clone();
        step(&mut a, neutral, 0.0, 1.0, &e, &Rules::none(&e));
        let zoned = Rules {
            starts_multiplier: 1.5,
            ..Rules::none(&e)
        };
        step(&mut b, neutral, 0.0, 1.0, &e, &zoned);
        assert!((b.last_starts / a.last_starts - 1.5).abs() < 1e-9);
    }

    // --- By neighbourhood (DEC-116) ---------------------------------------------

    const HOODS: [NeighborhoodId; 3] = [NeighborhoodId(4), NeighborhoodId(5), NeighborhoodId(6)];
    const ADULTS: [f64; 3] = [5_000.0, 3_000.0, 2_000.0];

    /// A town of three neighbourhoods at the starting equilibrium.
    fn split_start(e: &EconomyParams) -> (Housing, f64) {
        let (mut h, income) = start(e, 0.19);
        split(&mut h, &HOODS, &ADULTS);
        (h, income)
    }

    /// Even land, no local law (the control: what a law with no area does).
    fn even(units: [f64; 3]) -> Vec<Local> {
        units
            .iter()
            .map(|u| Local {
                public_units_per_year: *u,
                ..Local::default()
            })
            .collect()
    }

    /// `months` of a town whose adults stay where they are, under `rules`.
    fn run(h: &mut Housing, e: &EconomyParams, income: f64, rules: &Rules, months: u32) {
        let neutral = e.neutral_real_rate + e.inflation_target;
        let adults: f64 = ADULTS.iter().sum();
        for _ in 0..months {
            step(h, neutral, 0.0, 1.0, e, rules);
            let n = households(adults, h.rent, income, &e.housing);
            place_households(h, n, &ADULTS);
        }
    }

    fn sums_hold(h: &Housing) {
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().pmax(1.0);
        assert!(close(h.stock, h.hoods.iter().map(|x| x.stock).sum()));
        assert!(close(
            h.households,
            h.hoods.iter().map(|x| x.households).sum()
        ));
        assert!(close(
            h.last_starts,
            h.hoods.iter().map(|x| x.last_starts).sum()
        ));
        for (i, p) in h.pipeline.iter().enumerate() {
            assert!(close(*p, h.hoods.iter().map(|x| x.pipeline[i]).sum()));
        }
        let shares: f64 = h.hoods.iter().map(|x| x.public_share).sum();
        assert!((shares - 1.0).abs() < 1e-9, "{shares}");
    }

    /// The split keeps the town's figures, and every month after it the
    /// town's stock, households, starts and pipeline are its
    /// neighbourhoods' sums, whatever the rules.
    #[test]
    fn the_town_is_the_sum_of_its_neighbourhoods() {
        let e = params();
        let (whole, income) = start(&e, 0.19);
        let (mut h, _) = split_start(&e);
        assert!((h.stock / whole.stock - 1.0).abs() < 1e-12);
        assert_eq!(h.pipeline.len(), whole.pipeline.len());
        sums_hold(&h);
        let rules = Rules {
            public_units_per_year: 900.0,
            starts_multiplier: 1.2,
            local: vec![
                Local {
                    land: 0.8,
                    starts_multiplier: 0.9,
                    public_units_per_year: 300.0,
                },
                Local {
                    land: 1.2,
                    ..Local::default()
                },
                Local::default(),
            ],
            ..Rules::none(&e)
        };
        for _ in 0..30 {
            run(&mut h, &e, income, &rules, 1);
            sums_hold(&h);
        }
        damage(&mut h, 0.05, &[(5, 2.0), (6, 0.5)]);
        sums_hold(&h);
    }

    /// A split town at rest stays at rest: every neighbourhood at the
    /// target vacancy, starts at the baseline, whatever its land (land
    /// steers building beyond replacement only).
    #[test]
    fn a_split_town_at_rest_stays_at_rest() {
        let e = params();
        let (mut h, income) = split_start(&e);
        let rules = Rules {
            local: vec![
                Local {
                    land: 0.5,
                    ..Local::default()
                },
                Local::default(),
                Local {
                    land: 2.0,
                    ..Local::default()
                },
            ],
            ..Rules::none(&e)
        };
        let neutral = e.neutral_real_rate + e.inflation_target;
        let mut adults = ADULTS;
        let mut pl = 1.0;
        for _ in 0..120 {
            for a in &mut adults {
                *a += *a * e.housing.base_growth / 12.0;
            }
            pl *= 1.0 + e.inflation_target / 12.0;
            step(&mut h, neutral, e.inflation_target, pl, &e, &rules);
            let n = households(adults.iter().sum(), h.rent, income * pl, &e.housing);
            place_households(&mut h, n, &adults);
            assert!(
                (starts_index(&h) - 1.0).abs() < 0.02,
                "{}",
                starts_index(&h)
            );
        }
        for x in &h.hoods {
            assert!((x.vacancy - e.target_vacancy).abs() < 0.003, "{x:?}");
        }
    }

    /// A programme with an area builds there: that neighbourhood's stock
    /// grows and its vacancy rises (its pressure falls) more than the
    /// others', and more than the same programme with no area gives it
    /// (the control, which builds where builders would).
    #[test]
    fn a_programme_with_an_area_builds_there() {
        let e = params();
        let (start, income) = split_start(&e);
        let units = 600.0;
        let area = Rules {
            public_units_per_year: units,
            local: even([0.0, 0.0, units]),
            ..Rules::none(&e)
        };
        let control = Rules {
            public_units_per_year: units,
            local: even([0.0; 3]),
            ..Rules::none(&e)
        };
        let (mut a, mut c) = (start.clone(), start.clone());
        run(&mut a, &e, income, &area, 48);
        run(&mut c, &e, income, &control, 48);
        let grew = |h: &Housing, i: usize| h.hoods[i].stock / start.hoods[i].stock - 1.0;
        // The area's neighbourhood (the smallest) against the others.
        assert!(
            grew(&a, 2) > grew(&a, 0) + 0.02,
            "{} vs {}",
            grew(&a, 2),
            grew(&a, 0)
        );
        assert!(grew(&a, 2) > grew(&a, 1) + 0.02);
        assert!(a.hoods[2].vacancy > a.hoods[0].vacancy + 0.01, "{a:?}");
        // Against the control: more homes there, less pressure there, the
        // town's total about the same.
        assert!(
            grew(&a, 2) > grew(&c, 2) + 0.02,
            "{} vs {}",
            grew(&a, 2),
            grew(&c, 2)
        );
        assert!(a.hoods[2].vacancy > c.hoods[2].vacancy + 0.01);
        assert!(
            (a.stock / c.stock - 1.0).abs() < 0.01,
            "{} vs {}",
            a.stock,
            c.stock
        );
        // Its homes were public starts there, none elsewhere.
        assert!(a.hoods[2].public_starts > 0.0);
        assert_eq!(a.hoods[0].public_starts, 0.0);
        // The control spread them by the neighbourhoods' stock and need.
        assert!(c.hoods.iter().all(|x| x.public_starts > 0.0));
    }

    /// Zoning with an area scales building there only.
    #[test]
    fn zoning_with_an_area_scales_building_there_only() {
        let e = params();
        let (mut a, _) = split_start(&e);
        let mut b = a.clone();
        let neutral = e.neutral_real_rate + e.inflation_target;
        step(&mut a, neutral, 0.0, 1.0, &e, &Rules::none(&e));
        let zoned = Rules {
            local: vec![
                Local {
                    starts_multiplier: 1.5,
                    ..Local::default()
                },
                Local::default(),
                Local::default(),
            ],
            ..Rules::none(&e)
        };
        step(&mut b, neutral, 0.0, 1.0, &e, &zoned);
        let r = |i: usize| b.hoods[i].last_starts / a.hoods[i].last_starts;
        assert!((r(0) - 1.5).abs() < 1e-9, "{}", r(0));
        assert!((r(1) - 1.0).abs() < 1e-9 && (r(2) - 1.0).abs() < 1e-9);
    }

    /// Building beyond replacement leans to land: with a shortage, the
    /// neighbourhood with more land starts more homes against its stock.
    #[test]
    fn building_beyond_replacement_leans_to_land() {
        let e = params();
        let (mut h, _) = split_start(&e);
        // A shortage everywhere, evenly.
        for x in &mut h.hoods {
            x.households = x.stock * (1.0 - e.target_vacancy + 0.02);
        }
        h.total();
        let rules = Rules {
            local: vec![
                Local {
                    land: 0.5,
                    ..Local::default()
                },
                Local::default(),
                Local {
                    land: 2.0,
                    ..Local::default()
                },
            ],
            ..Rules::none(&e)
        };
        let neutral = e.neutral_real_rate + e.inflation_target;
        step(&mut h, neutral, 0.0, 1.0, &e, &rules);
        let rate = |i: usize| h.hoods[i].last_starts / h.hoods[i].stock;
        assert!(
            rate(2) > rate(1) && rate(1) > rate(0),
            "{} {} {}",
            rate(0),
            rate(1),
            rate(2)
        );
    }

    /// A strike's damage falls where it hit (by the relative hit), and
    /// evenly with none given.
    #[test]
    fn damage_falls_where_the_strike_hit() {
        let e = params();
        let (mut h, _) = split_start(&e);
        let before: Vec<f64> = h.hoods.iter().map(|x| x.stock).collect();
        damage(&mut h, 0.1, &[(HOODS[1].0, 3.0)]);
        assert_eq!(h.hoods[0].stock, before[0]);
        assert!((h.hoods[1].stock / before[1] - 0.7).abs() < 1e-9);
        let (mut g, _) = split_start(&e);
        damage(&mut g, 0.1, &[]);
        assert!(
            g.hoods
                .iter()
                .zip(&before)
                .all(|(x, b)| (x.stock / b - 0.9).abs() < 1e-9)
        );
    }
}
