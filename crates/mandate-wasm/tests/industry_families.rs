//! The industry families of the base pack (INDUSTRIES.md §7; task I4),
//! played: a works in trouble opens a rescue deal bound to it and its
//! industry, and a closed works opens a bid for inward investment. Each is
//! drafted at the town hall and passed; the proposal's and the bill's
//! arguments name the industry; the law reaches the works' margin (its
//! `plant_support`), or the town's investment (`investment`), and nothing
//! of the sector beyond the industry.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::{ContentBundle, MechanismDef, PlantRef};
use mandate_protocol::{bill_family, office_view};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::economy::industries::Factor;
use mandate_sim::economy::plants::{self, Plant, PlantStatus};
use mandate_sim::places::Location;
use mandate_sim::player::knowledge::{self, Level, Subject};
use mandate_sim::policy::families::{Bound, FamilyInstanceId};
use mandate_sim::policy::{self, PolicyInstanceId, PolicyStatus};
use mandate_sim::world::{Jurisdiction, PlaceKind};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::BTreeMap;
use std::sync::Arc;

const RESCUE: &str = "family.plant_rescue";
const INVEST: &str = "family.inward_investment";

/// The base pack, with room for every proposal that opens (the cap on open
/// proposals would otherwise decide which of them a test sees).
fn content() -> Arc<ContentBundle> {
    let mut b = mandate_content::load(&mandate_content::embedded::sources())
        .unwrap_or_else(|e| panic!("{e:#?}"))
        .0;
    b.policy_family_params.max_open_per_jurisdiction = 64;
    Arc::new(b)
}

fn game(c: &Arc<ContentBundle>, seed: u64) -> Engine {
    generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap()
}

fn home(e: &Engine) -> Jurisdiction {
    Jurisdiction::town(e.state().player.as_ref().unwrap().home())
}

/// The home town's largest open works of a kind the families bind that can
/// close (a world of the first seed that has one).
fn game_with_works(c: &Arc<ContentBundle>) -> (Engine, Plant) {
    for seed in 1..=20u64 {
        let e = game(c, seed);
        let st = e.state();
        let town = st.player.as_ref().unwrap().home();
        let pick = st
            .economy
            .plants
            .iter()
            .filter(|p| p.municipality == town && p.status == PlantStatus::Running)
            .filter(|p| c.industry(&p.industry).is_some_and(|d| d.plants.closes))
            .filter(|p| {
                matches!(
                    st.world.places[p.place.index()].kind,
                    PlaceKind::Factory
                        | PlaceKind::Mill
                        | PlaceKind::Mine
                        | PlaceKind::Quarry
                        | PlaceKind::OilField
                )
            })
            .max_by(|a, b| {
                a.capacity
                    .partial_cmp(&b.capacity)
                    .unwrap()
                    .then(b.id.cmp(&a.id))
            })
            .cloned();
        if let Some(p) = pick {
            return (e, p);
        }
    }
    panic!("no world of twenty has a works at home");
}

/// Put `family` in the home deck, set the works' status, and play a month:
/// the proposal that opened.
fn opened(e: &mut Engine, family: &str, plant: &Plant, status: PlantStatus) -> FamilyInstanceId {
    let at = home(e);
    e.setup(|st| {
        let deck = st.policy.families.decks.entry(at).or_default();
        if !deck.iter().any(|f| f == family) {
            deck.push(family.into());
        }
        st.economy.plants[plant.id.index()].status = status;
    });
    e.apply(Command::AdvanceDays { days: 31 }).unwrap();
    e.state()
        .policy
        .families
        .instances
        .iter()
        .find(|i| i.is_open() && i.family == family && i.at == at)
        .map(|i| i.id)
        .unwrap_or_else(|| panic!("{family} did not open"))
}

/// The player knows the proposal and stands in the town hall.
fn ready_to_draft(e: &mut Engine, proposal: FamilyInstanceId) {
    e.setup(|s| {
        knowledge::teach_one(
            s,
            Subject::Proposal { proposal },
            Level::Known,
            knowledge::Source::Lab,
        );
        let town = s.player.as_ref().unwrap().home();
        let hall = s
            .world
            .places
            .iter()
            .find(|p| p.municipality == town && p.kind == PlaceKind::TownHall)
            .map(|p| p.id)
            .expect("a town hall");
        s.player.as_mut().unwrap().location = Location::Place { place: hall };
    });
}

/// Draft with `choices` and pass it, funded in full and running.
fn passed(e: &mut Engine, id: FamilyInstanceId, choices: &[(&str, &str)]) -> PolicyInstanceId {
    ready_to_draft(e, id);
    let out = e
        .apply(Command::Player(PlayerCommand::DraftFamily {
            proposal: id.0,
            choices: choices
                .iter()
                .map(|(a, o)| (a.to_string(), o.to_string()))
                .collect(),
            params: BTreeMap::new(),
            sponsor: None,
        }))
        .unwrap_or_else(|e| panic!("draft: {e}"));
    let bill = PolicyInstanceId(out.result.unwrap().created.unwrap());
    e.setup(|s| {
        let date = s.calendar.date;
        let p = s.policy.get_mut(bill).unwrap();
        p.status = PolicyStatus::Enacted;
        p.enacted_on = Some(date);
    });
    for _ in 0..4 {
        e.setup(|s| {
            if let Some(a) = s.finance.appropriations.get_mut(&bill.0) {
                a.funded_share = 1.0;
            }
        });
        e.apply(Command::AdvanceDays { days: 31 }).unwrap();
    }
    let p = e.state().policy.get(bill).unwrap();
    assert_eq!(p.status, PolicyStatus::InEffect, "{:?}", p.status);
    bill
}

fn mods(e: &Engine) -> policy::PolicyMods {
    let st = e.state();
    let m = st.player.as_ref().unwrap().home().0;
    policy::mods_for(&st.policy, e.content(), &st.world, m, &|id| {
        st.finance.funded_share(id)
    })
}

/// A works under notice opens the rescue deal, bound to that works and
/// its industry; the proposal and the bill name the industry; the deal
/// (reaching the industry) passes and puts support on the works' margin
/// and aid on its industry, not on its sector.
#[test]
fn a_works_in_trouble_opens_a_rescue_that_names_its_industry_and_passes() {
    let c = content();
    let (mut e, plant) = game_with_works(&c);
    let since = e.state().calendar.date;
    let closes_on = mandate_sim::economy::industries::add_months(since, 6);
    let id = opened(
        &mut e,
        RESCUE,
        &plant,
        PlantStatus::Threatened { since, closes_on },
    );
    let inst = e.state().policy.families.get(id).unwrap().clone();
    let bound = |slot: &str| {
        inst.bindings
            .iter()
            .find(|b| b.slot == slot)
            .map(|b| b.bound.clone())
    };
    // The works furthest under its lines of those in trouble: ours, or
    // one the town already had on short time or under notice.
    let Some(Bound::Place { place }) = bound("plant") else {
        panic!("{:?}", inst.bindings)
    };
    let plant = plants::at_place(&e.state().economy, place).unwrap().clone();
    assert!(
        matches!(
            plant.status,
            PlantStatus::ShortTime { .. } | PlantStatus::Threatened { .. }
        ),
        "{:?}",
        plant.status
    );
    let def = c.industry(&plant.industry).unwrap();
    assert_eq!(
        bound("industry"),
        Some(Bound::Industry {
            industry: plant.industry.clone()
        })
    );
    assert_eq!(inst.args.get("industry_key"), Some(&def.name_key));
    let talk = def.talk_key.clone().unwrap_or_else(|| def.name_key.clone());
    assert_eq!(inst.args.get("industry_talk_key"), Some(&talk));

    // The view names the industry (a known proposal at the desk).
    ready_to_draft(&mut e, id);
    let view = office_view(&e)
        .unwrap()
        .proposals
        .into_iter()
        .find(|p| p.id == id.0)
        .expect("the rescue at the desk");
    assert_eq!(view.args.get("industry_key"), Some(&def.name_key));
    assert!(
        view.bindings
            .iter()
            .any(|b| b.name_key.as_ref() == Some(&def.name_key)),
        "{:?}",
        view.bindings
    );

    let bill = passed(&mut e, id, &[("reach", "industry")]);
    let p = e.state().policy.get(bill).unwrap().clone();
    let fam = bill_family(&e, &p).expect("a family bill");
    assert_eq!(fam.args.get("industry_key"), Some(&def.name_key));
    // Composed: the works by its place, the industry by its key, its sector filled.
    let t = policy::resolve(e.content(), &e.state().policy, &p).unwrap();
    assert!(t.mechanisms.iter().any(|m| matches!(
        m,
        MechanismDef::PlantSupport { plant: PlantRef::Place(x), .. } if *x == plant.place.0
    )));
    assert!(t.mechanisms.iter().any(|m| matches!(
        m,
        MechanismDef::SectorSubsidy { sector, industry: Some(i), .. }
            if *i == plant.industry && *sector == def.sector
    )));
    let k = c.industry_index(&plant.industry).unwrap();
    let s = c.sector_index(&def.sector).unwrap();
    let m = mods(&e);
    assert!(m.plant_support.get(&plant.place.0).copied().unwrap_or(0.0) > 0.0);
    assert!(m.industry_subsidy[k] > 0.0);
    assert_eq!(m.subsidy[s], 0.0, "the sector is not subsidised");
    // The bill's yearly cost counts the jobs at the works.
    assert!(e.state().finance.appropriations[&bill.0].annual_cost > 0.0);
}

/// A closed works opens the bid for inward investment, bound to it; it is
/// drafted, passes, and draws investment to the town.
#[test]
fn a_closed_works_opens_a_bid_for_investment_that_passes() {
    let c = content();
    let (mut e, plant) = game_with_works(&c);
    let since = e.state().calendar.date;
    let id = opened(
        &mut e,
        INVEST,
        &plant,
        PlantStatus::Closed {
            since,
            factor: Factor::World,
        },
    );
    let inst = e.state().policy.families.get(id).unwrap().clone();
    assert!(
        inst.bindings
            .iter()
            .any(|b| b.slot == "works" && b.bound == Bound::Place { place: plant.place }),
        "{:?}",
        inst.bindings
    );
    assert_eq!(mods(&e).investment, 0.0);
    passed(&mut e, id, &[]);
    assert!(mods(&e).investment > 0.0);
}
