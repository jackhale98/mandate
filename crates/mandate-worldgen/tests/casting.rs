#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! Casting variety (small notes 7):
//!
//! - the characters domain makes Named residents and retirees in every
//!   neighbourhood of the player's town (ambient passers-by the town never
//!   seeds), with new ids, so role lists that name them work as written;
//! - a run's person roles cast from a list of occupations are drawn, keyed
//!   on the run and the role: the same run casts the same people, runs
//!   differ, and the list's first occupation is the likeliest;
//! - someone cast lately is drawn less often, never left out.

use mandate_sim::arcs::{ArcActor, ArcId};
use mandate_sim::characters::CharacterId;
use mandate_sim::narrative::cast::View;
use mandate_sim::scheduler::Reads;
use mandate_testkit::{self as kit, pack, world};
use std::collections::BTreeMap;
use std::sync::Arc;

const SEEDS: [u64; 3] = [1, 2, 3];

fn occupation_of(e: &mandate_sim::Engine, id: CharacterId) -> String {
    e.state()
        .politics
        .characters
        .get(id)
        .and_then(|c| c.named.as_deref())
        .map(|n| n.occupation.clone())
        .unwrap_or_default()
}

#[test]
fn residents_and_retirees_are_made_in_every_neighbourhood() {
    let c = Arc::new(pack());
    let p = c.characters.casting.clone();
    for seed in SEEDS {
        let mut e = world(&c, seed);
        let before = e
            .state()
            .politics
            .characters
            .people
            .iter()
            .map(|x| x.id.0)
            .max()
            .unwrap_or(0);
        kit::end_turn(&mut e);
        let st = e.state();
        let home = kit::home(&e);
        for h in st.world.hoods_of(home) {
            for occ in &p.made {
                let here: Vec<CharacterId> = st
                    .politics
                    .characters
                    .people
                    .iter()
                    .filter(|x| {
                        x.named
                            .as_deref()
                            .is_some_and(|n| n.home as usize == h && &n.occupation == occ)
                    })
                    .map(|x| x.id)
                    .collect();
                assert!(
                    here.len() >= usize::from(p.made_per_hood),
                    "seed {seed}: hood {h} has {} of {occ}",
                    here.len()
                );
                assert!(here.len() <= usize::from(p.made_max_per_hood));
                assert!(
                    here.iter().any(|x| x.0 > before),
                    "seed {seed}: made with new ids"
                );
            }
        }
        // Ids stay unique.
        let mut ids: Vec<u32> = st
            .politics
            .characters
            .people
            .iter()
            .map(|x| x.id.0)
            .collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }
}

/// The neighbour of the zoning fight (`retiree, resident, clergy,
/// shopkeeper`, near its district) as runs `0..n` would cast it, with
/// `recent` cast lately.
fn neighbours(e: &mandate_sim::Engine, recent: &[CharacterId], n: u32) -> Vec<CharacterId> {
    let c = e.content().clone();
    let def = c.arc("arc.zoning").unwrap();
    let at = kit::town(e);
    let r = Reads::of_state(e.state(), &c);
    let mut v = View::new(&r, &e.state().politics);
    v.recent = recent.to_vec();
    (0..n)
        .filter_map(|id| mandate_sim::arcs::cast::cast_run(&v, at, def, ArcId(id)))
        .filter_map(|cast| {
            cast.iter()
                .find(|x| x.role == "neighbour")
                .and_then(|x| match x.actor {
                    ArcActor::Person { id } => Some(id),
                    _ => None,
                })
        })
        .collect()
}

#[test]
fn a_runs_people_are_drawn_leaning_to_the_list() {
    let c = Arc::new(pack());
    for seed in SEEDS {
        let mut e = world(&c, seed);
        kit::end_turn(&mut e);
        let picks = neighbours(&e, &[], 200);
        if picks.is_empty() {
            continue;
        }
        assert_eq!(picks.len(), 200, "seed {seed}: every run casts");
        // The same run casts the same neighbour.
        assert_eq!(picks, neighbours(&e, &[], 200));
        let mut by_occ: BTreeMap<String, u32> = BTreeMap::new();
        let mut people: BTreeMap<CharacterId, u32> = BTreeMap::new();
        for p in &picks {
            *by_occ.entry(occupation_of(&e, *p)).or_default() += 1;
            *people.entry(*p).or_default() += 1;
        }
        println!("seed {seed}: {by_occ:?}");
        assert!(people.len() > 1, "seed {seed}: one neighbour every time");
        // The leaning is a person's: two residents together may be cast more
        // than the one retiree (seed 2 since DEC-122), neither of them is.
        let top = *people.iter().max_by_key(|x| *x.1).unwrap().0;
        assert_eq!(
            occupation_of(&e, top),
            "occupation.retiree",
            "seed {seed}: {by_occ:?}"
        );

        // Someone cast lately is drawn less often, but still drawn.
        let (fav, n) = people
            .iter()
            .max_by_key(|x| *x.1)
            .map(|(a, b)| (*a, *b))
            .unwrap();
        let after = neighbours(&e, &[fav], 200);
        let m = after.iter().filter(|x| **x == fav).count() as u32;
        assert!(m < n, "seed {seed}: {m} of 200 lately cast against {n}");
        assert!(m > 0, "seed {seed}: down-weighted, never left out");
    }
}
