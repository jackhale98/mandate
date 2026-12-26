#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Audit fixes 3, 5 and 8 (SIMULATION_AUDIT "After fix 3"): approval credits
//! what laws deliver, the services worry reads service levels, the housing
//! ledger splits started from added, and the pollution inspection does
//! something.

use mandate_content::{ContentBundle, Indicator, bundle::read_dir_sources, load};
use mandate_core::math::PortableFloat;
use mandate_sim::policy::{PolicyStatus, probe};
use mandate_sim::scheduler::Reads;
use mandate_sim::world::MunicipalityId;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        let src =
            read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        Arc::new(load(&src).unwrap().0)
    })
    .clone()
}

fn world(seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), content()).unwrap()
}

fn home(e: &Engine) -> u32 {
    mandate_sim::player::home(e.state()).unwrap().0
}

fn home_of(st: &mandate_sim::State) -> usize {
    mandate_sim::player::home(st).unwrap().index()
}

/// Enact a template at its defaults in the player's town, as a passed law.
fn enact(e: &mut Engine, template: &str) -> usize {
    let c = content();
    let t = c.policies.get(template).unwrap().clone();
    let m = home(e);
    let id = e.state().policy.instances.len();
    e.setup(|st| {
        // The council's own bill for the same law, passing later, would
        // replace this one (2026-12-23): it is off the table.
        for q in st.policy.instances.iter_mut() {
            if q.jurisdiction == m
                && q.template == template
                && q.status == PolicyStatus::UnderConsideration
            {
                q.status = PolicyStatus::Ended;
                q.end_reason = Some(mandate_sim::policy::EndReason::Defeated);
            }
        }
        let mut p = probe(&t, m, &Default::default());
        p.id = st.policy.ids.alloc();
        p.status = PolicyStatus::Enacted;
        p.introduced_on = Some(st.calendar.date);
        p.enacted_on = Some(st.calendar.date);
        st.policy.instances.push(p);
    });
    id
}

fn months(e: &mut Engine, n: u32) {
    e.apply(Command::AdvanceDays { days: 30 * n }).unwrap();
}

fn shortfall(e: &Engine) -> f64 {
    let c = content();
    let r = Reads::of_state(e.state(), &c);
    mandate_sim::concerns::indicator(&r, home(e) as usize, Indicator::ServiceShortfall)
}

/// The services worry reads services delivered against need: a cut to the
/// town's budget raises it, a services law in effect lowers it.
#[test]
fn the_services_worry_reads_service_levels() {
    let mut e = world(11);
    let m = home(&e) as usize;
    let before = shortfall(&e);
    let saved = e.state().finance.local[m].budget.clone();
    e.setup(|st| {
        for b in st.finance.local[m].budget.iter_mut() {
            *b = b.scale(0.8);
        }
    });
    let cut = shortfall(&e);
    assert!(cut > before + 0.15, "{before} -> {cut}");
    e.setup(|st| st.finance.local[m].budget = saved);
    assert_eq!(shortfall(&e), before);
    let id = enact(&mut e, "policy.transit_frequency");
    months(&mut e, 14);
    let st = e.state();
    assert_eq!(st.policy.instances[id].status, PolicyStatus::InEffect);
    let c = content();
    let r = Reads::of_state(st, &c);
    let mods = mandate_sim::policy::mods_for(&st.policy, &c, &st.world, m as u32, &|i| {
        st.finance.funded_share(i)
    });
    // Schools and health care read their own lines and laws (DEC-106).
    let care = [
        mandate_content::BudgetCategory::Education,
        mandate_content::BudgetCategory::Health,
    ]
    .map(mandate_sim::policy::category_index);
    let gains: f64 = mods
        .services
        .iter()
        .enumerate()
        .filter(|(i, _)| !care.contains(i))
        .map(|(_, g)| g)
        .sum();
    let budget = mandate_sim::concerns::services_index(&r, Some(&st.population), m);
    assert!(gains > 0.05, "gains {gains}");
    assert!((shortfall(&e) - (1.0 - budget - gains)).abs() < 1e-9);
}

/// The roads-and-upkeep worry reads what is paid for repairs: a street
/// repairs law in effect adds its share of what the streets need to the
/// Infrastructure line, for the worry and for the crews alike, and no
/// other law does (transit is on the same line and mends no road).
#[test]
fn a_repairs_law_pays_for_upkeep_and_transit_does_not() {
    let c = content();
    let upkeep = |e: &Engine| {
        let r = Reads::of_state(e.state(), &c);
        let m = MunicipalityId(home(e));
        let fund = mandate_sim::upkeep::monthly_fund(
            &r,
            m,
            mandate_content::BudgetCategory::Infrastructure,
        );
        let short = mandate_sim::concerns::indicator(&r, m.index(), Indicator::UpkeepShortfall);
        (short, fund, mandate_sim::upkeep::repairs(&r, m))
    };
    // In force in full from the day, on the same budget: what the law does
    // and nothing else.
    let in_force = |template: &str| {
        let mut e = world(11);
        e.setup(|st| {
            // Short of the streets' need by a third, clear of the cap.
            let m = home_of(st);
            let i = mandate_sim::policy::category_index(
                mandate_content::BudgetCategory::Infrastructure,
            );
            let b = &mut st.finance.local[m].budget[i];
            *b = b.scale(0.65);
            // None of the laws its history passed (one may be this one).
            for p in st.policy.instances.iter_mut() {
                if p.jurisdiction as usize == m {
                    p.status = PolicyStatus::Ended;
                }
            }
        });
        let before = upkeep(&e);
        let id = enact(&mut e, template);
        e.setup(|st| {
            let p = &mut st.policy.instances[id];
            p.status = PolicyStatus::InEffect;
            p.progress = 1.0;
            let paid = mandate_sim::finance::Appropriation {
                municipality: p.jurisdiction,
                category: mandate_sim::policy::category_index(
                    mandate_content::BudgetCategory::Infrastructure,
                ),
                annual_cost: 1.0,
                funded_share: 1.0,
                borrow_share: 0.0,
            };
            st.finance.appropriations.insert(p.id.0, paid);
        });
        (before, upkeep(&e))
    };
    let (before, after) = in_force("policy.street_repairs");
    let t = c.policies.get("policy.street_repairs").unwrap();
    let share = t.mechanisms.iter().map(|m| match m {
        mandate_content::MechanismDef::Repairs { per_unit, .. } => per_unit * t.params[0].default,
        _ => 0.0,
    });
    let share: f64 = share.sum();
    assert!(share > 0.05);
    assert!(
        (after.2 - before.2 - share).abs() < 1e-9,
        "{before:?} {after:?}"
    );
    assert!(
        (before.0 - after.0 - share).abs() < 1e-9,
        "{before:?} {after:?}"
    );
    assert!(after.1 > before.1 * 1.05, "{before:?} {after:?}");
    let (before, after) = in_force("policy.transit_frequency");
    assert_eq!(before, after);
}

/// The repairs law's price is honest: a level costs a resident about what
/// that share of the streets' need does.
#[test]
fn a_repairs_law_costs_what_it_buys() {
    let c = content();
    let t = c.policies.get("policy.street_repairs").unwrap();
    let mandate_content::MechanismDef::Repairs { per_unit, .. } = &t.mechanisms[0] else {
        panic!("a repairs law");
    };
    let mut needs = Vec::new();
    for seed in 11..=16 {
        let e = world(seed);
        let st = e.state();
        let r = Reads::of_state(st, &c);
        let m = MunicipalityId(home(&e));
        let (_, need) =
            mandate_sim::upkeep::line(&r, m, mandate_content::BudgetCategory::Infrastructure)
                .unwrap();
        needs.push(
            need / st.economy.national.price_level
                / st.population.municipality_total(&st.world, m) as f64,
        );
    }
    let need = needs.iter().sum::<f64>() / needs.len() as f64;
    let worth = per_unit * need;
    let cost = t.cost.per_capita_per_unit;
    assert!(
        (0.8..=1.25).contains(&(cost / worth)),
        "a level costs {cost} a head and buys {worth:.1} ({needs:?})"
    );
}

/// A housing program leaves rents no higher than building nothing (owner,
/// 2026-12-22): the same towns with the law and without it, at three and
/// five years, by the median town. The building it pays for used to hire
/// so many that incomes, households and rents rose before a home was
/// finished (`housing.law_building`). `audit gate` holds the same on
/// every world. Ten towns: most see no change at three years, so in five the
/// median is as often a hair above nothing as below it.
#[test]
fn a_housing_program_does_not_raise_rents() {
    let rent = |e: &Engine| e.state().economy.munis[home(e) as usize].housing.rent;
    let mut change = [Vec::new(), Vec::new()];
    for seed in 11..=20 {
        let mut without = world(seed);
        let mut with = world(seed);
        enact(&mut with, "policy.affordable_housing");
        for (i, n) in [36, 24].into_iter().enumerate() {
            months(&mut without, n);
            months(&mut with, n);
            change[i].push(rent(&with) / rent(&without) - 1.0);
        }
    }
    for v in &mut change {
        v.sort_by(|a, b| a.pcmp(b));
        assert!(v[v.len() / 2] <= 0.0, "median rent against the twin: {v:?}");
    }
}

/// Credit for delivered results is zero without laws and reaches the class
/// a transfer pays; the hardship fund's credit is felt by the low class only.
#[test]
fn delivered_credit_reaches_those_paid() {
    let mut e = world(12);
    let m = home(&e);
    // Strip the town's laws so the credit is this law's alone.
    e.setup(|st| {
        for p in st.policy.instances.iter_mut() {
            if p.jurisdiction == m {
                p.status = PolicyStatus::Ended;
            }
        }
    });
    let c = content();
    let credit = |e: &Engine| {
        let st = e.state();
        let r = Reads::of_state(st, &c);
        mandate_sim::population::delivered_credit(
            &r,
            &st.policy,
            &st.finance,
            &st.economy.munis[m as usize],
            m,
        )
        .0
    };
    assert_eq!(credit(&e), mandate_sim::population::Credit::default());
    enact(&mut e, "policy.hardship_fund");
    months(&mut e, 6);
    let k = credit(&e);
    assert!(k.by_class[0] > 0.01, "{k:?}");
    assert_eq!(k.by_class[1], 0.0);
    assert_eq!(k.by_class[2], 0.0);
    assert_eq!(k.jobs, 0.0);
    // A senior of the low class feels the payment; no one feels jobs.
    assert_eq!(k.felt(3, 0), k.by_class[0]);
}

/// The housing ledger counts homes started exactly and estimates what they
/// added: completions over the construction lag, net of displaced private
/// building and of demolition, so added stays below started.
#[test]
fn the_housing_ledger_splits_started_from_added() {
    let mut e = world(13);
    let id = enact(&mut e, "policy.affordable_housing");
    months(&mut e, 36);
    let l = &e.state().policy.instances[id].ledger;
    let started = l.get("homes_started").copied().unwrap_or(0.0);
    let building = l.get("homes_building").copied().unwrap_or(0.0);
    let added = l.get("homes_added").copied().unwrap_or(0.0);
    let net = content().economy.attribution.homes_net;
    assert!(started > 200.0, "{l:?}");
    assert!(
        added > 0.0 && added < (started - building) * net + 1e-6,
        "{l:?}"
    );
    assert!(!l.contains_key("homes_built"));
}

/// The inspection: the region's pollution falls at once by the content's
/// share × the town's share of the region's polluting jobs, and the town's
/// largest polluting sector loses output for the months asked, then not.
#[test]
fn an_inspection_cuts_pollution_and_output_for_a_while() {
    let c = content();
    for seed in 1..=20u64 {
        let mut e = world(seed);
        let m = home(&e) as usize;
        let region = e.state().world.municipalities[m].region.index();
        let before = e.state().environment.regions[region].pollution;
        let shocks = e.state().economy.munis[m].shocks.len();
        let mut sector = None;
        e.setup(|st| {
            sector = mandate_sim::narrative::resolve::inspect(
                st,
                &c,
                0.15,
                0.08,
                12,
                mandate_sim::spine::Cause::Lab,
            );
        });
        let Some(_) = sector else { continue };
        let st = e.state();
        let after = st.environment.regions[region].pollution;
        assert!(
            after < before && after >= before * 0.85,
            "{before} -> {after}"
        );
        let mu = &st.economy.munis[m];
        assert_eq!(mu.shocks.len(), shocks + 1);
        let s = mu.shocks.last().unwrap().clone();
        assert!((s.factor - 0.92).abs() < 1e-9 && s.months_left == 12);
        // Not a disaster: the town is not marked as struck.
        assert_ne!(mu.months_since_disaster, 0);
        months(&mut e, 14);
        assert!(
            e.state().economy.munis[m]
                .shocks
                .iter()
                .all(|x| x.sector != s.sector || x.factor != s.factor)
        );
        return;
    }
    panic!("no home town with polluting jobs in seeds 1–20");
}
