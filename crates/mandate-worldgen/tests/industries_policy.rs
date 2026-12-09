//! Industry policy (INDUSTRIES.md §7, §10; task I4):
//!
//! - a law is read in every town of the jurisdiction that makes it: a
//!   regional law on one industry reaches each town of its region and no
//!   other, a national one every town (`policy::mods_for` folds over every
//!   jurisdiction containing the town);
//! - a law on one industry moves that industry, not the rest of its sector;
//! - a plant under review feels a law's `plant_support` in its margin: the
//!   same plant, the same months, served a notice without the law, back on
//!   full time with it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mandate_content::{ContentBundle, CostDef, MechanismDef, PlantRef, PolicyTemplate, TierKey};
use mandate_core::SimDate;
use mandate_sim::economy::industries;
use mandate_sim::economy::plants::{self, PlantId, PlantStatus, ReviewOutcome};
use mandate_sim::events::EventKind;
use mandate_sim::finance::Appropriation;
use mandate_sim::policy::{self, PolicyInstanceId, PolicyStatus};
use mandate_sim::{Command, Engine};
use mandate_testkit as kit;
use std::collections::BTreeMap;
use std::sync::Arc;

const AID: &str = "policy.test_industry_aid";
const RESCUE: &str = "policy.test_plant_support";

fn free() -> CostDef {
    CostDef {
        per_capita: 0.0,
        per_capita_per_unit: 0.0,
        per_unit: 0.0,
        param: None,
    }
}

/// The base pack, no arcs, with two test laws: aid to one industry (any
/// tier), and support on one plant's margin.
fn content(industry: &str, tier: TierKey, place: u32) -> Arc<ContentBundle> {
    let mut b = (*kit::no_arcs()).clone();
    let base = b.policies.get("policy.tech_incubator").unwrap().clone();
    let sector = b.industry(industry).unwrap().sector.clone();
    let aid = PolicyTemplate {
        id: AID.into(),
        tier,
        retired: false,
        cost: free(),
        side_effects: Vec::new(),
        mechanisms: vec![MechanismDef::SectorSubsidy {
            sector,
            industry: Some(industry.into()),
            param: "pct".into(),
            elasticity: 1.2,
        }],
        ..base.clone()
    };
    let rescue = PolicyTemplate {
        id: RESCUE.into(),
        tier: TierKey::Local,
        retired: false,
        cost: free(),
        side_effects: Vec::new(),
        mechanisms: vec![MechanismDef::PlantSupport {
            plant: PlantRef::Place(place),
            param: "pct".into(),
            per_unit: 0.02,
            per_job: 0.0,
        }],
        ..base
    };
    b.policies.insert(AID.into(), aid);
    b.policies.insert(RESCUE.into(), rescue);
    Arc::new(b)
}

/// Enact a law of `template` in jurisdiction `j` of its tier, running and
/// fully funded from today, its parameter at `pct`.
fn in_effect(e: &mut Engine, template: &str, j: u32, pct: f64) -> PolicyInstanceId {
    let t = e.content().policies.get(template).unwrap().clone();
    let params = BTreeMap::from([("pct".to_string(), pct)]);
    let mut id = PolicyInstanceId(0);
    e.setup(|st| {
        let date = st.calendar.date;
        let mut p = policy::probe(&t, j, &params);
        p.id = st.policy.ids.alloc();
        p.status = PolicyStatus::InEffect;
        p.introduced_on = Some(date);
        p.enacted_on = Some(date);
        p.progress = 1.0;
        id = p.id;
        st.policy.instances.push(p);
        st.finance.appropriations.insert(
            id.0,
            Appropriation {
                municipality: j,
                category: t.category as usize,
                annual_cost: 0.0,
                funded_share: 1.0,
                borrow_share: 0.0,
            },
        );
    });
    id
}

fn month(e: &mut Engine) {
    let next = industries::add_months(e.state().calendar.date, 1);
    let days = e.state().calendar.date.days_until(next).max(1);
    e.apply(Command::AdvanceDays { days }).unwrap();
}

/// Jobs in industry `k` in town `m`.
fn jobs(e: &Engine, m: usize, k: usize) -> f64 {
    e.state().economy.munis[m]
        .industries
        .iter()
        .filter(|x| x.k as usize == k)
        .map(|x| x.jobs)
        .sum()
}

fn aid_in(e: &Engine, m: u32, k: usize) -> f64 {
    let st = e.state();
    let mods = policy::mods_for(&st.policy, e.content(), &st.world, m, &|id| {
        st.finance.funded_share(id)
    });
    mods.industry_subsidy.get(k).copied().unwrap_or(0.0)
}

/// A small world with a region of two towns or more that share a
/// manufacturing industry, and that region, its towns and the industry.
fn region_with_shared_industry() -> (u64, u32, Vec<usize>, String) {
    let c = kit::no_arcs();
    for seed in 1..=12u64 {
        let e = kit::world(&c, seed);
        let st = e.state();
        let regions: std::collections::BTreeSet<u32> =
            st.world.municipalities.iter().map(|m| m.region.0).collect();
        for r in regions {
            let towns: Vec<usize> = (0..st.world.municipalities.len())
                .filter(|&m| st.world.municipalities[m].region.0 == r)
                .collect();
            if towns.len() < 2 {
                continue;
            }
            let shared = c.industries.iter().enumerate().find(|(k, d)| {
                d.sector == "sector.manufacturing" && towns.iter().all(|&m| jobs(&e, m, *k) > 20.0)
            });
            if let Some((_, d)) = shared {
                return (seed, r, towns, d.id.clone());
            }
        }
    }
    panic!("no small world of twelve has a region whose towns share an industry");
}

/// A regional law on one industry is read in every town of its region and
/// in no other; a national one in every town. Its sector's own subsidy
/// stays empty: the law names the industry, not the sector.
#[test]
fn a_law_on_an_industry_reaches_every_town_of_its_jurisdiction() {
    let (seed, region, towns, ind) = region_with_shared_industry();
    let c = content(&ind, TierKey::Regional, 0);
    let k = c.industry_index(&ind).unwrap();
    let sector = c.sector_index(&c.industry(&ind).unwrap().sector).unwrap();
    let w = kit::world(&kit::no_arcs(), seed);
    let mut e = Engine::from_state(w.state().clone(), c.clone()).unwrap();
    in_effect(&mut e, AID, region, 10.0);
    let n = e.state().world.municipalities.len();
    for m in 0..n {
        let got = aid_in(&e, m as u32, k);
        if towns.contains(&m) {
            assert!(
                (got - 0.10).abs() < 1e-9,
                "town {m} of the region reads {got}"
            );
        } else {
            assert_eq!(got, 0.0, "town {m} outside the region reads the law");
        }
        let st = e.state();
        let mods = policy::mods_for(&st.policy, &c, &st.world, m as u32, &|id| {
            st.finance.funded_share(id)
        });
        assert_eq!(mods.subsidy[sector], 0.0, "the sector is not subsidised");
    }
    // The same law made nationally: every town.
    let c = content(&ind, TierKey::National, 0);
    let mut e = Engine::from_state(w.state().clone(), c).unwrap();
    in_effect(&mut e, AID, 0, 10.0);
    for m in 0..n {
        assert!((aid_in(&e, m as u32, k) - 0.10).abs() < 1e-9, "town {m}");
    }
}

/// Twins, a year apart: with a regional law on one industry its jobs grow
/// in every town of the region, and the rest of its sector there moves
/// less than a quarter as much.
#[test]
fn a_law_on_one_industry_moves_it_and_not_its_sector() {
    let (seed, region, towns, ind) = region_with_shared_industry();
    let c = content(&ind, TierKey::Regional, 0);
    let k = c.industry_index(&ind).unwrap();
    let others: Vec<usize> = c
        .industries
        .iter()
        .enumerate()
        .filter(|(i, d)| *i != k && d.sector == "sector.manufacturing")
        .map(|(i, _)| i)
        .collect();
    let w = kit::world(&kit::no_arcs(), seed);
    let mut with = Engine::from_state(w.state().clone(), c.clone()).unwrap();
    let mut without = Engine::from_state(w.state().clone(), c).unwrap();
    in_effect(&mut with, AID, region, 10.0);
    for _ in 0..12 {
        month(&mut with);
        month(&mut without);
    }
    for &m in &towns {
        let a = jobs(&with, m, k);
        let b = jobs(&without, m, k);
        let lift = (a - b) / b;
        assert!(lift > 0.02, "town {m}: {ind} {b:.1} -> {a:.1}");
        let rest = |e: &Engine| others.iter().map(|&i| jobs(e, m, i)).sum::<f64>();
        let (ra, rb) = (rest(&with), rest(&without));
        let drift = if rb > 0.0 { (ra - rb).abs() / rb } else { 0.0 };
        assert!(
            drift < lift / 4.0,
            "town {m}: the rest of the sector moved {drift:.4} beside {lift:.4}"
        );
    }
}

// --- A plant under review ------------------------------------------------------------------

/// The largest running plant of an industry that closes, in a town with
/// nothing else under review and no notice on record.
fn quiet_plant(c: &Arc<ContentBundle>) -> (u64, plants::Plant) {
    for seed in 1..=12u64 {
        let e = kit::world(c, seed);
        let st = e.state();
        let pick = st
            .economy
            .plants
            .iter()
            .filter(|p| p.status == PlantStatus::Running)
            .filter(|p| c.industry(&p.industry).is_some_and(|d| d.plants.closes))
            .filter(|p| {
                let m = p.municipality;
                st.economy.munis[m.index()].last_notice.is_none()
                    && plants::of_town(&st.economy, m).all(|x| x.status == PlantStatus::Running)
            })
            .max_by(|a, b| {
                a.capacity
                    .partial_cmp(&b.capacity)
                    .unwrap()
                    .then(b.id.cmp(&a.id))
            })
            .cloned();
        if let Some(p) = pick {
            return (seed, p);
        }
    }
    panic!("no world of twelve has a quiet plant that can close");
}

fn months_before(d: SimDate, n: u32) -> SimDate {
    let c = d.calendar();
    let months = c.year * 12 + (c.month - 1) - n;
    SimDate::from_ymd(months / 12, months % 12 + 1, 1)
}

/// On short time `months` ago, its margin-adjusted demand held at `level`
/// (a relief, as a request would put it).
fn on_short_time(e: &mut Engine, plant: PlantId, months: u32, level: f64) {
    let c = e.content_arc();
    let facts = {
        let st = e.state();
        plants::facts(&st.economy, &st.world, &c, plant).unwrap()
    };
    let date = e.state().calendar.date;
    e.setup(|st| {
        let pl = &mut st.economy.plants[plant.index()];
        let base = facts.demand / (1.0 + pl.margin as f64 + pl.relief as f64);
        pl.status = PlantStatus::ShortTime {
            since: months_before(date, months),
        };
        pl.strain = 0;
        pl.turn = 0;
        pl.relief = (level / base - 1.0 - pl.margin as f64) as f32;
        pl.relief_months = 24;
    });
}

/// The review's outcome and the demand it read, within three months.
fn reviewed(e: &mut Engine, plant: PlantId) -> (ReviewOutcome, u32) {
    for _ in 0..3 {
        month(e);
        let got = e.state().events.iter().find_map(|ev| match &ev.kind {
            EventKind::PlantReviewed {
                plant: p,
                outcome,
                demand_pct,
                ..
            } if *p == plant.0 => Some((*outcome, *demand_pct)),
            _ => None,
        });
        if let Some(x) = got {
            return x;
        }
    }
    panic!("the plant was not reviewed");
}

/// Twins at a review, demand read between the notice and review lines:
/// without a law the review serves a notice; with a law's support on the
/// plant (twelve points of margin) it reads over the line and the plant
/// returns to full time.
#[test]
fn a_plant_under_review_feels_plant_support_in_its_margin() {
    let base = kit::no_arcs();
    let (seed, plant) = quiet_plant(&base);
    let p = base.economy.industries.clone();
    let months = p.review_months as u32 - 1;
    let c = content(&plant.industry, TierKey::Local, plant.place.0);
    let w = Engine::from_state(kit::world(&base, seed).state().clone(), c).unwrap();
    // Calibrate the level once (the review reads demand proportional to it).
    let want = (p.notice_line + p.review_line) / 2.0;
    let mut f = Engine::from_state(w.state().clone(), w.content_arc()).unwrap();
    on_short_time(&mut f, plant.id, months, want);
    let (_, pct) = reviewed(&mut f, plant.id);
    let level = want * want * 100.0 / pct.max(1) as f64;

    let mut without = Engine::from_state(w.state().clone(), w.content_arc()).unwrap();
    on_short_time(&mut without, plant.id, months, level);
    let (out, read) = reviewed(&mut without, plant.id);
    assert_eq!(out, ReviewOutcome::Notice, "read {read}");

    let mut with = Engine::from_state(w.state().clone(), w.content_arc()).unwrap();
    on_short_time(&mut with, plant.id, months, level);
    in_effect(&mut with, RESCUE, plant.municipality.0, 6.0);
    {
        let st = with.state();
        let mods = policy::mods_for(
            &st.policy,
            with.content(),
            &st.world,
            plant.municipality.0,
            &|id| st.finance.funded_share(id),
        );
        assert!((mods.plant_support[&plant.place.0] - 0.12).abs() < 1e-9);
        // Another town does not read it.
        let other = (plant.municipality.0 + 1) % st.world.municipalities.len() as u32;
        let elsewhere = policy::mods_for(&st.policy, with.content(), &st.world, other, &|id| {
            st.finance.funded_share(id)
        });
        assert!(elsewhere.plant_support.is_empty());
    }
    let (out, lifted) = reviewed(&mut with, plant.id);
    assert!(
        lifted > read,
        "support lifts the demand read: {read} -> {lifted}"
    );
    assert_eq!(out, ReviewOutcome::FullTime, "read {lifted}");
    assert_eq!(
        with.state().economy.plants[plant.id.index()].status,
        PlantStatus::Running
    );
}
