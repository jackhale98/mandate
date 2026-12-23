#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Audit of 2026-12-23: one law of a kind at a time (a law passed again
//! replaces the one in force, with no gap and no double charge), and a law's
//! labour-supply side effect counts once, not every month.

use mandate_content::{ContentBundle, bundle::read_dir_sources, load};
use mandate_sim::policy::{
    EndReason, PolicyInstanceId, PolicyMods, PolicyStatus, impact, mods_for, probe, resolve,
};
use mandate_sim::scheduler::Reads;
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::{Arc, OnceLock};

const TAX: &str = "policy.property_tax";
const TRANSIT: &str = "policy.transit_frequency";
const HARDSHIP: &str = "policy.hardship_fund";

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        let src =
            read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        Arc::new(load(&src).unwrap().0)
    })
    .clone()
}

/// A small world whose home town has no law of its own yet.
fn world(seed: u64) -> Engine {
    let mut e = generate(&WorldConfig::new(seed, WorldSize::Small), content()).unwrap();
    let m = home(&e);
    e.setup(|st| {
        for p in &mut st.policy.instances {
            if p.jurisdiction == m {
                p.status = PolicyStatus::Ended;
            }
        }
    });
    e
}

fn home(e: &Engine) -> u32 {
    mandate_sim::player::home(e.state()).unwrap().0
}

/// Pass a law in the player's town today, with one parameter set.
fn enact(e: &mut Engine, template: &str, param: &str, value: f64) -> PolicyInstanceId {
    let t = content().policies.get(template).unwrap().clone();
    let m = home(e);
    let mut id = PolicyInstanceId(0);
    e.setup(|st| {
        let mut p = probe(&t, m, &[(param.to_string(), value)].into());
        p.id = st.policy.ids.alloc();
        p.status = PolicyStatus::Enacted;
        p.introduced_on = Some(st.calendar.date);
        p.enacted_on = Some(st.calendar.date);
        id = p.id;
        st.policy.instances.push(p);
    });
    id
}

fn days(e: &mut Engine, n: u32) {
    e.apply(Command::AdvanceDays { days: n }).unwrap();
}

fn mods(e: &Engine) -> PolicyMods {
    let st = e.state();
    mods_for(&st.policy, &content(), &st.world, home(e), &|i| {
        st.finance.funded_share(i)
    })
}

fn in_force(e: &Engine, template: &str) -> Vec<PolicyInstanceId> {
    e.state()
        .policy
        .instances
        .iter()
        .filter(|p| p.jurisdiction == home(e) && p.template == template && p.active())
        .map(|p| p.id)
        .collect()
}

/// Five equal cuts are one cut: the latest law stands, the others ended.
#[test]
fn a_law_passed_again_does_not_add_up() {
    let mut e = world(11);
    let laws: Vec<_> = (0..5)
        .map(|_| {
            let id = enact(&mut e, TAX, "points", -0.3);
            days(&mut e, 30);
            id
        })
        .collect();
    days(&mut e, 90);
    assert_eq!(in_force(&e, TAX), vec![laws[4]]);
    let delta = mods(&e).property_tax_delta;
    assert!((delta + 0.003).abs() < 1e-9, "{delta}");
    for id in &laws[..4] {
        let p = e.state().policy.get(*id).unwrap();
        assert_eq!(p.end_reason, Some(EndReason::Repealed));
    }
    // And a later law of the kind changes the rate, rather than adding to it.
    enact(&mut e, TAX, "points", 0.1);
    days(&mut e, 90);
    let delta = mods(&e).property_tax_delta;
    assert!((delta - 0.001).abs() < 1e-9, "{delta}");
}

/// Laws a save already holds twice (from before the rule) come down to one.
#[test]
fn laws_already_stacked_come_down_to_the_latest() {
    let mut e = world(11);
    let ids: Vec<_> = (0..3).map(|_| enact(&mut e, TAX, "points", -0.3)).collect();
    e.setup(|st| {
        for id in &ids {
            st.policy.get_mut(*id).unwrap().status = PolicyStatus::InEffect;
        }
    });
    days(&mut e, 90);
    assert_eq!(in_force(&e, TAX), vec![ids[2]]);
}

/// A programme raised by a new law never drops on the way, and the town
/// never pays for both.
#[test]
fn a_programme_carries_over_to_the_law_that_replaces_it() {
    let mut e = world(11);
    enact(&mut e, TRANSIT, "level", 2.0);
    days(&mut e, 420);
    let service = |e: &Engine| mods(e).services.iter().sum::<f64>();
    let before = service(&e);
    assert!(before > 0.0);
    let new = enact(&mut e, TRANSIT, "level", 4.0);
    for _ in 0..14 {
        days(&mut e, 10);
        let now = service(&e);
        assert!(now > before * 0.97, "a dip on the way: {before} -> {now}");
        let st = e.state();
        let charged = st
            .finance
            .appropriations
            .iter()
            .filter(|(id, a)| {
                a.annual_cost > 0.0
                    && st.policy.get(PolicyInstanceId(**id)).unwrap().template == TRANSIT
                    && a.municipality == home(&e)
            })
            .count();
        assert_eq!(charged, 1, "one transit law is paid for");
    }
    assert_eq!(in_force(&e, TRANSIT), vec![new]);
    days(&mut e, 420);
    assert!(service(&e) > before * 1.2, "{} -> {}", before, service(&e));
}

/// A town with no room for a larger programme: the new law still has the old
/// one's money, so asking for more never delivers less.
#[test]
fn a_larger_law_in_a_poor_town_delivers_no_less() {
    let mut e = world(11);
    enact(&mut e, TRANSIT, "level", 2.0);
    days(&mut e, 420);
    let service = |e: &Engine| mods(e).services.iter().sum::<f64>();
    let before = service(&e);
    let m = home(&e) as usize;
    let poor = |e: &mut Engine| {
        e.setup(|st| {
            let year = &mut st.finance.local[m].last_year;
            year.revenue = year.spending.scale(0.5);
        });
    };
    poor(&mut e);
    // The estimate before the vote says the same.
    let shown = {
        let c = content();
        let st = e.state();
        let at = Jurisdiction::town(MunicipalityId(m as u32));
        let x = impact::inputs(&Reads::of_state(st, &c), &st.policy, at).unwrap();
        let bill = probe(
            c.policies.get(TRANSIT).unwrap(),
            m as u32,
            &[("level".to_string(), 5.0)].into(),
        );
        let t = resolve(&c, &st.policy, &bill).unwrap();
        impact::project(&x, &c, &t, &bill).cost.funded_first
    };
    let new = enact(&mut e, TRANSIT, "level", 5.0);
    for _ in 0..9 {
        poor(&mut e);
        days(&mut e, 10);
        let now = service(&e);
        assert!(now > before * 0.97, "a dip on the way: {before} -> {now}");
    }
    let share = e.state().finance.funded_share(new.0);
    assert!(share > 0.0 && share < 0.9, "there is no room: {share}");
    assert!(
        (share - shown).abs() < 0.02,
        "shown {shown}, funded {share}"
    );
    assert_eq!(in_force(&e, TRANSIT), vec![new]);
}

/// A law of another kind, or the same kind in another town, is left alone.
#[test]
fn only_the_same_law_in_the_same_town_is_replaced() {
    let mut e = world(11);
    let tax = enact(&mut e, TAX, "points", -0.1);
    let transit = enact(&mut e, TRANSIT, "level", 2.0);
    let elsewhere = enact(&mut e, TAX, "points", -0.1);
    let other = (home(&e) + 1) % e.state().world.municipalities.len() as u32;
    e.setup(|st| st.policy.get_mut(elsewhere).unwrap().jurisdiction = other);
    days(&mut e, 120);
    for id in [tax, transit, elsewhere] {
        assert!(e.state().policy.get(id).unwrap().active());
    }
}

/// A law that keeps 1% of low-paid workers out of the labour force shrinks
/// the jobs that scale with it by about that much, once. (It compounded:
/// each month grew them again by the whole effect.)
#[test]
fn labour_supply_counts_once() {
    let run = |law: bool| {
        let mut e = world(11);
        if law {
            enact(&mut e, HARDSHIP, "amount", 2000.0);
        }
        days(&mut e, 5 * 365);
        let m = home(&e) as usize;
        let c = content();
        let mu = &e.state().economy.munis[m];
        let public: f64 = mu
            .sectors
            .iter()
            .zip(&c.sectors)
            .filter(|(_, d)| matches!(d.driver, mandate_content::SectorDriver::Public))
            .map(|(s, _)| s.capacity)
            .sum();
        (public, mu.labour_force, mods(&e).labour_supply[0])
    };
    let (jobs0, lf0, _) = run(false);
    let (jobs1, lf1, effect) = run(true);
    assert!(effect < -0.002, "the law's effect is on: {effect}");
    let (jobs, lf) = (jobs1 / jobs0, lf1 / lf0);
    assert!((jobs - lf).abs() < 0.01, "jobs x{jobs}, labour force x{lf}");
}
