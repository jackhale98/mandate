//! The town map's asks and upkeep layers (DEC-086, M6 note 11):
//!
//! - asks: every open ask or promise is placed where it comes from (the
//!   asker's neighbourhood, or a constituency's neighbourhoods for a
//!   promise), each neighbourhood classed by how many come from it and naming
//!   them, with how each stands; one from no neighbourhood (the party) is
//!   listed apart; an ended ask is on neither;
//! - upkeep: each neighbourhood is classed by its condition against where
//!   fault kinds open (the content's `raise.below`), and names the faults on
//!   its streets; a neighbourhood whose condition is not kept has no class;
//! - the query writes nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_core::math::PortableFloat;
use mandate_protocol::*;
use mandate_sim::asks::{Ask, AskId, AskStatus, Asker, History, Need};

use mandate_sim::narrative::{Actor, CastEntry};
use mandate_sim::world::NeighborhoodId;
use mandate_sim::{Engine, State};
use mandate_testkit::{self as kit, no_arcs, world};

const SEEDS: [u64; 2] = [7, 2026];

fn shaded<'a>(v: &'a TownMapLayersView, source: &str) -> &'a TownShadeOptionView {
    let l = v.layers.iter().find(|l| l.source == source).unwrap();
    assert_eq!(l.scale, TownLayerScaleView::Sequential, "{source}");
    match &l.data {
        TownLayerDataView::Shaded {
            options,
            param,
            knowledge,
            ..
        } => {
            assert_eq!(param, &None, "{source}: one choice, no parameter");
            assert!(knowledge.is_empty(), "{source}: not gated");
            assert_eq!(options.len(), 1, "{source}");
            &options[0]
        }
        other => panic!("{other:?}"),
    }
}

fn hoods(st: &State) -> Vec<NeighborhoodId> {
    let town = mandate_sim::player::home(st).unwrap();
    st.world.municipalities[town.index()].neighborhoods.clone()
}

/// A named resident of the home town (the asker).
fn resident(st: &State) -> mandate_sim::characters::CharacterId {
    let home = mandate_sim::player::home(st).map(|m| m.0);
    st.politics
        .characters
        .people
        .iter()
        .filter(|c| c.named.is_some())
        .find(|c| mandate_sim::characters::municipality_of(&st.politics, &st.world, c.id) == home)
        .map(|c| c.id)
        .unwrap()
}

fn put(
    e: &mut Engine,
    template: &str,
    promise: bool,
    asker: Asker,
    cast: Vec<CastEntry>,
    needs: Vec<Need>,
    status: AskStatus,
) -> AskId {
    let date = e.state().calendar.date;
    let mut id = AskId(0);
    e.setup(|st| {
        id = st.asks.ids.alloc();
        st.asks.asks.push(Ask {
            arc: None,
            id,
            template: template.into(),
            promise,
            asker,
            cast,
            needs,
            step: 0,
            done: Vec::new(),
            public: promise,
            big: false,
            opened: date,
            respond_by: date.add_days(7),
            due: date.add_days(40),
            status,
            history: History::None,
            race: None,
            answer: None,
            tries: 0,
        });
    });
    id
}

#[test]
fn an_ask_is_placed_where_it_comes_from() {
    for seed in SEEDS {
        let mut e = world(&no_arcs(), seed);
        e.setup(|st| st.asks.asks.clear());
        let st = e.state();
        let hs = hoods(st);
        assert!(hs.len() >= 3, "seed {seed}");
        let who = resident(st);
        let date = st.calendar.date;
        // A constituency of the home town (its first district).
        let town = mandate_sim::player::home(st).unwrap();
        let ward = st
            .world
            .constituencies
            .iter()
            .find(|c| c.neighborhoods.iter().all(|h| hs.contains(h)) && !c.neighborhoods.is_empty())
            .map(|c| (c.id, c.neighborhoods.clone()));
        let _ = town;
        // From a person: their neighbourhood. Offered.
        put(
            &mut e,
            "ask.casework",
            false,
            Asker::Person { id: who },
            vec![
                CastEntry {
                    role: "asker".into(),
                    actor: Actor::Person { id: who },
                },
                CastEntry {
                    role: "asker_hood".into(),
                    actor: Actor::Neighborhood { id: hs[0].0 },
                },
            ],
            vec![Need::Casework],
            AskStatus::Offered,
        );
        // From a person in another neighbourhood, accepted.
        put(
            &mut e,
            "ask.casework",
            false,
            Asker::Person { id: who },
            vec![CastEntry {
                role: "asker_hood".into(),
                actor: Actor::Neighborhood { id: hs[1].0 },
            }],
            vec![Need::Casework],
            AskStatus::Accepted { on: date },
        );
        // From the party: from no one neighbourhood, listed apart.
        let party = e.state().politics.parties[0].id;
        put(
            &mut e,
            "ask.party_budget",
            false,
            Asker::Party { id: party },
            Vec::new(),
            vec![Need::Casework],
            AskStatus::Accepted { on: date },
        );
        // Ended: on neither.
        put(
            &mut e,
            "ask.casework",
            false,
            Asker::Person { id: who },
            vec![CastEntry {
                role: "asker_hood".into(),
                actor: Actor::Neighborhood { id: hs[2].0 },
            }],
            vec![Need::Casework],
            AskStatus::Kept { on: date },
        );
        // A promise to a constituency's voters: each of its neighbourhoods.
        if let Some((id, _)) = &ward {
            put(
                &mut e,
                "promise.town_halls",
                true,
                Asker::Constituency { id: *id },
                Vec::new(),
                Vec::new(),
                AskStatus::Accepted { on: date },
            );
        }

        let hash = e.state_hash();
        let v = town_map_layers_view(&e).unwrap();
        assert_eq!(town_map_layers_view(&e).unwrap(), v);
        assert_eq!(e.state_hash(), hash, "a query writes nothing");
        let o = shaded(&v, "asks");
        assert_eq!(o.cells.len(), v.hoods.len());
        assert_eq!(
            o.unknown, 0,
            "seed {seed}: the player's own asks are all known"
        );
        assert_eq!(
            o.bins.iter().map(|b| b.count).sum::<u32>() as usize,
            v.hoods.len()
        );
        let keys = [
            "town-map-asks-none",
            "town-map-asks-one",
            "town-map-asks-several",
        ];
        for (h, cell) in hs.iter().zip(&o.cells) {
            let mut want: Vec<(&str, &str)> = Vec::new();
            // In the order the asks were made.
            if *h == hs[0] {
                want.push(("ask-casework", "offered"));
            }
            if *h == hs[1] {
                want.push(("ask-casework", "accepted"));
            }
            if ward.as_ref().is_some_and(|(_, w)| w.contains(h)) {
                want.push(("promise-town-halls", "promise"));
            }
            let got: Vec<(&str, &str)> = cell
                .items
                .iter()
                .map(|i| (i.args["item_key"].as_str(), i.args["stands"].as_str()))
                .collect();
            assert_eq!(got, want, "seed {seed}, hood {}", h.0);
            let class = want.len().min(2);
            assert_eq!(cell.class, Some(class as u8), "seed {seed}, hood {}", h.0);
            assert_eq!(cell.label_key.as_deref(), Some(keys[class]));
            for i in &cell.items {
                assert_eq!(i.key, "town-map-ask");
                assert!(i.args.contains_key("days"), "how long is left");
            }
        }
        assert_eq!(
            o.elsewhere
                .iter()
                .map(|i| i.args["item_key"].as_str())
                .collect::<Vec<_>>(),
            ["ask-party-budget"],
            "seed {seed}: the party's ask about nothing here"
        );
    }
}

#[test]
fn the_streets_are_classed_by_condition_with_their_faults() {
    for seed in SEEDS {
        let mut e = world(&no_arcs(), seed);
        for _ in 0..4 {
            kit::end_turn(&mut e);
        }
        let hs = hoods(e.state());
        assert!(
            !e.state().upkeep.hoods.is_empty(),
            "seed {seed}: upkeep keeps the focus"
        );
        // One neighbourhood in each state, and one whose condition is not kept.
        let c = e.content_arc();
        let below: Vec<f64> = c.upkeep.faults.iter().map(|f| f.raise.below).collect();
        let hi = below.iter().copied().fold(f64::MIN, PortableFloat::pmax);
        let lo = below.iter().copied().fold(f64::MAX, PortableFloat::pmin);
        let set = [
            (hs[0], hi + 0.05),
            (hs[1], (hi + lo) / 2.0),
            (hs[2], lo - 0.05),
        ];
        e.setup(|st| {
            for (h, c) in set {
                if let Some(u) = st.upkeep.hoods.iter_mut().find(|u| u.hood == h) {
                    u.condition = c as f32;
                }
            }
            if hs.len() > 3 {
                st.upkeep.hoods.retain(|u| u.hood != hs[3]);
            }
        });
        let hash = e.state_hash();
        let v = town_map_layers_view(&e).unwrap();
        assert_eq!(e.state_hash(), hash, "a query writes nothing");
        let o = shaded(&v, "upkeep");
        assert!(o.elsewhere.is_empty());
        let keys = [
            "town-map-upkeep-good",
            "town-map-upkeep-worn",
            "town-map-upkeep-poor",
        ];
        let st = e.state();
        for (h, cell) in hs.iter().zip(&o.cells) {
            let Some(cond) = st.upkeep.condition(*h).map(f64::from) else {
                assert_eq!(cell.class, None, "seed {seed}: not kept, not placed");
                assert_eq!(cell.label_key, None);
                continue;
            };
            let class = if cond >= hi {
                0
            } else if cond >= lo {
                1
            } else {
                2
            };
            assert_eq!(
                cell.class,
                Some(class as u8),
                "seed {seed}, hood {}: {cond}",
                h.0
            );
            assert_eq!(cell.label_key.as_deref(), Some(keys[class]));
            // Its faults, in id order, each named and how it stands.
            let want: Vec<(String, String)> = st
                .upkeep
                .in_hood(*h)
                .map(|f| {
                    let def = c.fault(&f.kind).unwrap();
                    (format!("{}name", def.text), f.status.key().to_string())
                })
                .collect();
            let got: Vec<(String, String)> = cell
                .items
                .iter()
                .map(|i| (i.args["item_key"].clone(), i.args["stands"].clone()))
                .collect();
            assert!(cell.items.iter().all(|i| i.key == "town-map-fault"));
            assert_eq!(got, want, "seed {seed}, hood {}", h.0);
        }
        for (k, want) in [(0u8, 1usize), (1, 1), (2, 1)] {
            assert!(
                o.cells.iter().filter(|c| c.class == Some(k)).count() >= want,
                "seed {seed}: class {k}"
            );
        }
        assert_eq!(
            o.unknown as usize,
            o.cells.iter().filter(|c| c.class.is_none()).count()
        );
        assert_eq!(o.unknown, u32::from(hs.len() > 3), "seed {seed}");
    }
}
