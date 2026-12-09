//! The town map's bill-impact layer (DEC-111, `IMPACT_ESTIMATE.md` §6 and
//! §10 task 5; M6 note 11): one choice per bill before the home legislature,
//! each neighbourhood classed by the felt gain its members read
//! (`policy::district`) at the horizon the bill's card reads.
//!
//! - every pending bill at home with an estimate is a choice, by id, and a
//!   law or a bill elsewhere is not;
//! - every neighbourhood has the class of its own felt gain (the same pure
//!   function the vote reads), loss to gain about `legislature.gain_band`;
//! - the legend counts every neighbourhood once and none is unknown;
//! - the query writes nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::*;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::policy::{PolicyInstanceId, PolicyStatus, district, impact};
use mandate_testkit::{self as kit, no_arcs, world};

const SEEDS: [u64; 3] = [31, 7, 2026];

/// A world with the player's own housing bill tabled at home, and its id.
fn with_bill(seed: u64) -> (mandate_sim::Engine, u32) {
    let mut e = world(&no_arcs(), seed);
    let bill = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template: "policy.affordable_housing".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    kit::end_turn(&mut e);
    (e, bill)
}

fn bill_layer(v: &TownMapLayersView) -> (&[TownShadeOptionView], &[Vec<String>]) {
    let l = v
        .layers
        .iter()
        .find(|l| l.source == "bill_impact")
        .expect("the registry has a bill-impact layer");
    assert_eq!(l.scale, TownLayerScaleView::Diverging);
    match &l.data {
        TownLayerDataView::Shaded {
            options,
            details,
            param,
            ..
        } => {
            assert_eq!(param.as_deref(), Some("bill"));
            (options, details)
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn each_pending_bill_at_home_is_a_choice_and_nothing_else_is() {
    for seed in SEEDS {
        let (e, bill) = with_bill(seed);
        let st = e.state();
        let c = e.content_arc();
        let at = mandate_sim::world::Jurisdiction::town(mandate_sim::player::home(st).unwrap());
        let r = mandate_sim::scheduler::Reads::of_state(st, &c);
        let want: Vec<String> = st
            .policy
            .instances
            .iter()
            .filter(|p| {
                p.at() == at
                    && matches!(
                        p.status,
                        PolicyStatus::Draft | PolicyStatus::UnderConsideration
                    )
                    && impact::estimate_for(&r, &st.policy, p).is_some()
            })
            .map(|p| p.id.0.to_string())
            .collect();
        let v = town_map_layers_view(&e).unwrap();
        let (options, details) = bill_layer(&v);
        let got: Vec<String> = options.iter().map(|o| o.id.clone()).collect();
        assert_eq!(got, want, "seed {seed}");
        assert!(
            got.contains(&bill.to_string()),
            "seed {seed}: the player's bill"
        );
        assert_eq!(details.len(), v.hoods.len(), "seed {seed}");
        for o in options {
            assert_eq!(o.scale, TownLayerScaleView::Diverging);
            assert_eq!(o.bins.len(), 5, "seed {seed}: loss to gain");
            assert_eq!(o.cells.len(), v.hoods.len(), "seed {seed}");
            assert_eq!(o.unknown, 0, "seed {seed}: shown at full knowledge");
            assert_eq!(
                o.bins.iter().map(|b| b.count).sum::<u32>() as usize,
                v.hoods.len(),
                "seed {seed}: every neighbourhood counted once"
            );
            assert!(!o.label_key.is_empty());
        }
    }
}

#[test]
fn a_neighbourhood_has_the_class_of_its_own_felt_gain() {
    let mut seen = [0usize; 5];
    for seed in SEEDS {
        let (e, bill) = with_bill(seed);
        let st = e.state();
        let c = e.content_arc();
        let inst = st.policy.get(PolicyInstanceId(bill)).unwrap();
        let r = mandate_sim::scheduler::Reads::of_state(st, &c);
        let focus = impact::estimate_for(&r, &st.policy, inst).unwrap().focus;
        let gains = district::gains_of(st, &c, inst).unwrap();
        let band = c.legislature.gain_band;
        let v = town_map_layers_view(&e).unwrap();
        let (options, _) = bill_layer(&v);
        let o = options.iter().find(|o| o.id == bill.to_string()).unwrap();
        for (h, cell) in v.hoods.iter().zip(&o.cells) {
            let g = gains.over(&[h.id as usize], focus);
            let class = cell.class.unwrap() as usize;
            seen[class] += 1;
            let want = if g.gain.abs() < band {
                2
            } else if g.gain.abs() < 2.0 * band {
                if g.gain < 0.0 { 1 } else { 3 }
            } else if g.gain < 0.0 {
                0
            } else {
                4
            };
            assert_eq!(class, want, "seed {seed}, hood {}: gain {}", h.id, g.gain);
            assert_eq!(
                cell.label_key.as_deref(),
                Some(
                    [
                        "town-map-impact-loses-much",
                        "town-map-impact-loses",
                        "town-map-impact-even",
                        "town-map-impact-gains",
                        "town-map-impact-gains-much"
                    ][class]
                )
            );
            // What weighs most is said where it moves the class, never where it does not.
            if class == 2 {
                assert_eq!(cell.detail_key, None);
            } else if let Some(by) = g.by {
                assert_eq!(
                    cell.detail_key.as_deref(),
                    Some(format!("town-map-impact-by-{}", by.key()).as_str())
                );
            }
        }
    }
    eprintln!("classes seen, loss to gain: {seen:?}");
}

#[test]
fn a_law_is_no_choice_and_the_query_writes_nothing() {
    let (mut e, bill) = with_bill(SEEDS[0]);
    let hash = e.state_hash();
    let before = town_map_layers_view(&e).unwrap();
    assert_eq!(town_map_layers_view(&e).unwrap(), before);
    assert_eq!(e.state_hash(), hash, "a query writes nothing");
    // Once the bill is no longer before the body, it leaves the layer.
    e.setup(|st| {
        let p = st
            .policy
            .instances
            .iter_mut()
            .find(|p| p.id.0 == bill)
            .unwrap();
        p.status = PolicyStatus::Ended;
    });
    let v = town_map_layers_view(&e).unwrap();
    let (options, _) = bill_layer(&v);
    assert!(options.iter().all(|o| o.id != bill.to_string()));
}
