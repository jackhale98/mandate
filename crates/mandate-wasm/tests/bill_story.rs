#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! A bill's numbers tell one story (2026-12-17): the card says why a result
//! shows nothing yet, a sum paid below its rule says the rule's figure, and
//! a law's promise sits beside what it has done, in the card's own figures.

use mandate_protocol::*;
use mandate_sim::Command;
use mandate_sim::player::knowledge::Level;
use mandate_sim::policy::impact;
use mandate_sim::policy::{PolicyStatus, probe};
use mandate_sim::scheduler::Reads;
use mandate_testkit::{self as kit, no_arcs, world};

const LAWS: [&str; 3] = [
    "policy.upzoning",
    "policy.affordable_housing",
    "policy.hardship_fund",
];

fn all() -> Knows {
    Knows {
        level: Level::Detailed,
        source: "statistician",
        on: None,
        claims: Vec::new(),
    }
}

#[test]
fn the_card_says_why_nothing_shows_and_what_shows_later() {
    let c = no_arcs();
    for seed in [31, 2026] {
        let e = world(&c, seed);
        let home = kit::home(&e);
        let st = e.state();
        let r = Reads::of_state(st, &c);
        for id in LAWS {
            let t = c.policies.get(id).unwrap();
            let p = probe(t, home.0, &Default::default());
            let est = impact::estimate_for(&r, &st.policy, &p).unwrap();
            let v = impact_view(st, &c, &est, all());
            let lead: Vec<&ImpactLine> = v.lines.iter().filter(|l| l.lead).collect();
            assert!(!lead.is_empty(), "{seed} {id}: the card says something");
            for l in &lead {
                // Never "pays 0" or "0 homes started": nothing yet is said so.
                if l.outcome == "target" && l.form == "exact" {
                    assert!(l.lo.unwrap_or(0.0) > 0.0, "{seed} {id}: {} reads 0", l.key);
                }
                // A sum paid below its rule's figure names that figure.
                if l.key == "impact-target-paid" && l.form == "exact" {
                    let full: f64 = l
                        .args
                        .get("full_money")
                        .map_or(l.lo.unwrap(), |f| f.parse().unwrap());
                    assert!(
                        l.lo.unwrap() >= 0.95 * full
                            || l.args.get("funded").map(String::as_str) == Some("part"),
                        "{seed} {id}: pays {:?} of {full} unsaid",
                        l.lo
                    );
                }
            }
            // Where the card's horizon shows nothing for the purpose, a later
            // horizon leads too, and the purpose is said there.
            let at_focus = |l: &&&ImpactLine| l.horizon_months == v.horizon_months;
            let purpose_flat = lead.iter().filter(at_focus).any(|l| {
                l.outcome != "target"
                    && l.direction == "flat"
                    && (l.form == "none" || l.form == "words")
            });
            let later = lead.iter().any(|l| l.horizon_months > v.horizon_months);
            if purpose_flat && later {
                assert!(
                    lead.iter()
                        .any(|l| l.horizon_months > v.horizon_months && l.outcome != "target"),
                    "{seed} {id}: the later horizon names the purpose"
                );
            }
        }
    }
}

/// A world with [`LAWS`] passed at home on the first day and 780 days run,
/// and where each law stands among the instances.
fn passed(
    c: &std::sync::Arc<mandate_content::ContentBundle>,
    seed: u64,
) -> (mandate_sim::Engine, Vec<(&'static str, usize)>) {
    let mut e = world(c, seed);
    let home = kit::home(&e);
    let mut ids = Vec::new();
    for id in LAWS {
        let t = c.policies.get(id).unwrap().clone();
        let frozen = {
            let st = e.state();
            let r = Reads::of_state(st, c);
            let p = probe(&t, home.0, &Default::default());
            impact::estimate_for(&r, &st.policy, &p).map(|x| x.freeze())
        };
        let at = e.state().policy.instances.len();
        e.setup(|st| {
            let mut p = probe(&t, home.0, &Default::default());
            p.id = st.policy.ids.alloc();
            p.status = PolicyStatus::Enacted;
            p.introduced_on = Some(st.calendar.date);
            p.enacted_on = Some(st.calendar.date);
            p.estimate = frozen;
            st.policy.instances.push(p);
        });
        ids.push((id, at));
    }
    e.apply(Command::AdvanceDays { days: 780 }).unwrap();
    (e, ids)
}

#[test]
fn a_law_says_what_it_promised_beside_what_it_did() {
    let c = no_arcs();
    let ftl = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/base/locale/en/impact.ftl"
    ))
    .unwrap();
    // The first world where they are all still in force: a council that
    // passes one of them itself replaces the one passed here (one law of a
    // kind in force, 2026-12-23), and a law that ended promises nothing.
    let (e, ids) = (31..=40)
        .map(|seed| passed(&c, seed))
        .find(|(e, ids)| {
            let laws = &e.state().policy.instances;
            ids.iter().all(|(_, at)| laws[*at].active())
        })
        .expect("a world where the three laws stay in force");
    let st = e.state();
    let price = st.economy.national.price_level;
    for (id, at) in ids {
        let p = &st.policy.instances[at];
        let promise = promise_of(&e, p).unwrap_or_else(|| panic!("{id}: a promise"));
        assert!(
            ftl.contains(&format!("\n{} = ", promise.key)),
            "{id}: {} is in the locale",
            promise.key
        );
        let by = promise.args.get("by_key").unwrap();
        assert!(ftl.contains(&format!("\n{by} = ")), "{id}: {by}");
        match id {
            // The rule's figure at today's prices, as the card and the
            // slider say it, beside what the ledger paid at today's prices.
            "policy.hardship_fund" => {
                assert_eq!(promise.key, "promise-paid");
                let then: f64 = promise.args["then_money"].parse().unwrap();
                let rule = p.param("amount") * price;
                assert!((then - rule).abs() <= rule * 0.05, "{then} against {rule}");
                let now: f64 = promise.args["now_money"].parse().unwrap();
                let paid = p.ledger.get("paid_per_person").copied().unwrap_or(0.0) * price;
                assert!(
                    (now - paid).abs() <= paid * 0.05 + 0.5,
                    "{now} against {paid}"
                );
                assert_eq!(
                    promise.args["paid"],
                    if now > 0.0 { "some" } else { "none" }
                );
            }
            "policy.affordable_housing" => {
                assert_eq!(promise.key, "promise-target-homes-started");
                let now: f64 = promise.args["now"].parse().unwrap();
                let started = p.ledger.get("homes_started").copied().unwrap_or(0.0);
                assert!(
                    (now - started).abs() <= started * 0.05 + 0.5,
                    "{now} against {started}"
                );
            }
            // No count of its own: its homes, net, beside the ledger's.
            _ => assert_eq!(promise.key, "promise-homes"),
        }
    }
}
