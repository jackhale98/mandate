#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Fallible answers and power shapes (DEC-117, DEC-091 amended;
//! FALLIBLE_ANSWERS, POWER_SHAPES). Towns differ in how power is held, the
//! draw is the seed's; people can be wrong about who holds it, more often
//! the further they stand from it, and the same person gives the same
//! answer all month; acting on a wrong belief pays its price, does what
//! FALLIBLE_ANSWERS §5 says and refutes only the claim acted on.

use mandate_content::{ContentBundle, Source, bundle::read_dir_sources, load};
use mandate_sim::actions::broker::{self, Opening};
use mandate_sim::characters::{self, CharacterId, knows, town};
use mandate_sim::player::knowledge::{self, ClaimValue, Level, Subject};
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine, State};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

fn base_sources() -> Vec<Source> {
    read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()
}

fn base() -> Arc<ContentBundle> {
    Arc::new(load(&base_sources()).unwrap().0)
}

fn engine(c: &Arc<ContentBundle>, seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap()
}

fn home(st: &State) -> MunicipalityId {
    mandate_sim::player::home(st).unwrap()
}

fn talk_src(person: CharacterId) -> knowledge::Source {
    knowledge::Source::Talk {
        person,
        topic: "topic.who_runs".into(),
    }
}

/// Named people of the player's town who are not the player.
fn townsfolk(st: &State) -> Vec<CharacterId> {
    let m = home(st);
    let me = characters::player_character(st);
    st.politics
        .characters
        .people
        .iter()
        .filter(|p| p.named.is_some() && Some(p.id) != me)
        .filter(|p| characters::municipality_of(&st.politics, &st.world, p.id) == Some(m.0))
        .map(|p| p.id)
        .collect()
}

/// Someone in town who holds none of its power and is in no post.
fn outsider(st: &State) -> CharacterId {
    let t = &st.politics.characters.towns[home(st).index()];
    townsfolk(st)
        .into_iter()
        .find(|c| {
            !town::is_holder(t, *c)
                && st
                    .politics
                    .characters
                    .get(*c)
                    .is_some_and(|x| x.politician.is_none())
        })
        .expect("someone in town holds no power")
}

/// The player believes `who` runs their town, on the word of `n`
/// independent people (any truth claim they had is gone).
fn believe(e: &mut Engine, who: CharacterId, n: usize) {
    let st = e.state();
    let m = home(st);
    let mut speakers: Vec<CharacterId> = Vec::new();
    for c in townsfolk(st) {
        let circle = knowledge::circle_of(&st.politics, c);
        if c != who
            && speakers
                .iter()
                .all(|x| knowledge::circle_of(&st.politics, *x).independent(&circle))
        {
            speakers.push(c);
        }
    }
    speakers.truncate(n);
    assert_eq!(speakers.len(), n, "enough independent people in town");
    let s = Subject::Broker { town: m };
    e.setup(|st| {
        knowledge::teach_one(st, s.clone(), Level::Known, talk_src(who));
        if let Some(en) = st.player.as_mut().unwrap().knowledge.entries.get_mut(&s) {
            en.claims.clear();
        }
        for sp in &speakers {
            knowledge::record_claim(
                st,
                s.clone(),
                ClaimValue::Person { person: who },
                talk_src(*sp),
                false,
            );
        }
    });
}

/// A world whose town has a broker who is a person (the patron, an
/// executive, a camp, a family, a paper), and someone else in town.
fn world_with_broker(c: &Arc<ContentBundle>) -> (Engine, CharacterId) {
    for seed in 1..100 {
        let e = engine(c, seed);
        let st = e.state();
        if let Some(b) = st.politics.characters.towns[home(st).index()].broker
            && characters::player_character(st) != Some(b)
        {
            return (e, b);
        }
    }
    panic!("no small world in 1..100 has a broker");
}

#[test]
fn the_same_seed_draws_the_same_shapes_and_claims() {
    let c = base();
    let run = || {
        let mut e = engine(&c, 7);
        for _ in 0..6 {
            e.apply(Command::EndTurn).unwrap();
        }
        let st = e.state();
        let shapes: Vec<_> = st
            .politics
            .characters
            .towns
            .iter()
            .map(|t| t.shape.clone())
            .collect();
        let ledger = serde_json::to_string(&st.player.as_ref().unwrap().knowledge).unwrap();
        (shapes, ledger, e.state_hash())
    };
    let (a, b) = (run(), run());
    assert!(a.0.iter().all(|s| s.is_some()), "every town has a shape");
    assert_eq!(a, b);
}

#[test]
fn every_shape_is_drawn_somewhere_in_48_worlds() {
    let c = base();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for seed in 1..=48 {
        let e = engine(&c, seed);
        for t in &e.state().politics.characters.towns {
            let s = t.shape.as_ref().expect("every town has a shape");
            let def = c.power_shape(&s.id).expect("a known shape");
            // Holders as the shape says: none under nobody, a lead otherwise.
            assert_eq!(
                s.holders.is_empty(),
                matches!(
                    def.holders,
                    mandate_content::power_shapes::HoldersDef::Nobody
                ),
                "{}",
                s.id
            );
            assert_eq!(t.broker, s.holders.first().copied());
            seen.insert(s.id.clone());
        }
    }
    let all: BTreeSet<String> = c.power_shapes.iter().map(|s| s.id.clone()).collect();
    assert_eq!(seen, all, "every shape is drawn somewhere");
}

/// Wrong answers about who runs things over two years of months, by how
/// close the speaker stands to power.
#[test]
fn error_falls_with_closeness_and_holds_all_month() {
    let c = base();
    let mut near = (0u32, 0u32);
    let mut far = (0u32, 0u32);
    for seed in 1..=6 {
        let e = engine(&c, seed);
        let st0 = e.state();
        let m = home(st0);
        let s = Subject::Broker { town: m };
        let Some(truth) = knowledge::truth(&st0.politics, &s) else {
            continue;
        };
        let t = &st0.politics.characters.towns[m.index()];
        let speakers: Vec<CharacterId> = townsfolk(st0)
            .into_iter()
            .filter(|x| !town::is_holder(t, *x))
            .collect();
        let mut st = st0.clone();
        for month in 0..24u32 {
            st.calendar.date = st0.calendar.date.add_days(month * 30);
            for sp in &speakers {
                let close = knows::closeness(&st, &c, *sp, &s);
                // The accuracy is the content's line in closeness.
                let k = &c.talk.fallible;
                let acc = knows::accuracy(&st, &c, *sp, &s);
                assert!((acc - (k.base + close * k.slope).clamp(k.min, k.max)).abs() < 1e-12);
                let said = knows::belief(&st, &c, *sp, &s).unwrap();
                // The same answer every day of the month.
                let d = st.calendar.date.calendar();
                let mut later = st.clone();
                for day in 1..28 {
                    later.calendar.date = st.calendar.date.add_days(day);
                    let l = later.calendar.date.calendar();
                    if (l.year, l.month) == (d.year, d.month) {
                        assert_eq!(knows::belief(&later, &c, *sp, &s).unwrap(), said);
                    }
                }
                let bucket = if close >= 0.4 { &mut near } else { &mut far };
                bucket.0 += u32::from(said != truth);
                bucket.1 += 1;
            }
        }
    }
    assert!(near.1 > 50 && far.1 > 50, "near {near:?} far {far:?}");
    let rate = |x: (u32, u32)| f64::from(x.0) / f64::from(x.1);
    assert!(
        rate(near) < rate(far),
        "near {:.2} far {:.2}",
        rate(near),
        rate(far)
    );
}

/// A holder names themself (coy, never someone else); a wrong answer never
/// names a holder or the truth.
#[test]
fn a_wrong_answer_names_neither_a_holder_nor_the_truth() {
    let c = base();
    for seed in 1..=8 {
        let e = engine(&c, seed);
        let st = e.state();
        let m = home(st);
        let s = Subject::Broker { town: m };
        let Some(truth) = knowledge::truth(&st.politics, &s) else {
            continue;
        };
        let t = &st.politics.characters.towns[m.index()];
        for sp in townsfolk(st) {
            let said = knows::belief(st, &c, sp, &s).unwrap();
            if town::is_holder(t, sp) {
                assert_eq!(said, ClaimValue::Person { person: sp });
            } else if said != truth
                && let ClaimValue::Person { person } = said
            {
                // Only the other camp's leader or a relative who is not
                // the head holds some of it (POWER_SHAPES §2).
                let shape = t.shape.as_ref().map(|s| s.id.as_str());
                assert!(
                    !town::is_holder(t, person)
                        || matches!(shape, Some("shape.camps" | "shape.family")),
                    "seed {seed}"
                );
                assert_ne!(Some(person), characters::player_character(st));
            }
        }
    }
}

/// Mean approval of the player across the town's cohorts.
fn approval(st: &State) -> f64 {
    let (mut sum, mut n) = (0.0, 0.0);
    for h in st.world.hoods_of(home(st)) {
        for co in &st.population.hoods[h].cohorts {
            sum += f64::from(co.player_approval);
            n += 1.0;
        }
    }
    if n > 0.0 { sum / n } else { 0.0 }
}

fn at(st: &State) -> Jurisdiction {
    Jurisdiction::town(home(st))
}

#[test]
fn lobbying_the_wrong_person_spends_the_favour_and_moves_nobody() {
    let c = base();
    let (mut e, _) = world_with_broker(&c);
    let w = outsider(e.state());
    believe(&mut e, w, 1);
    let st = e.state();
    let me = characters::player_character(st).unwrap();
    assert_eq!(broker::known_brokers(st), vec![(at(st), w)]);
    // A bill before the body, in any interest.
    let bill = (0..st.policy.instances.len() as u32)
        .find(|i| broker::preview(st, &c, Opening::Lobby { policy: *i }, w, at(st)).is_some());
    let Some(bill) = bill else {
        // No bill pending in this world: the other rows still hold.
        return;
    };
    let p = broker::preview(st, &c, Opening::Lobby { policy: bill }, w, at(st)).unwrap();
    assert!(p.wrong && !p.sway.is_empty());
    let mut x = st.clone();
    let before: Vec<f32> = p
        .sway
        .iter()
        .map(|(id, _)| x.politics.sway(*id, bill))
        .collect();
    let owed = characters::favours_owed(&x.politics, me, w);
    broker::apply(&mut x, &c, Opening::Lobby { policy: bill }, &p, false);
    let after: Vec<f32> = p
        .sway
        .iter()
        .map(|(id, _)| x.politics.sway(*id, bill))
        .collect();
    assert_eq!(before, after, "no member moves");
    assert_eq!(characters::favours_owed(&x.politics, me, w), owed + 1);
}

#[test]
fn a_favour_to_the_wrong_person_is_owed_but_delivers_nothing() {
    let c = base();
    let (mut e, b) = world_with_broker(&c);
    let w = outsider(e.state());
    believe(&mut e, w, 1);
    let mut x = e.state().clone();
    let me = characters::player_character(&x).unwrap();
    let p = broker::preview(&x, &c, Opening::Favour, w, at(&x)).unwrap();
    assert!(p.wrong);
    let was = approval(&x);
    broker::apply(&mut x, &c, Opening::Favour, &p, false);
    assert_eq!(characters::favours_owed(&x.politics, w, me), 1);
    assert_eq!(characters::favours_owed(&x.politics, b, me), 0);
    assert_eq!(approval(&x), was);
}

#[test]
fn opposing_the_wrong_person_offends_them_and_leaves_the_broker_alone() {
    let c = base();
    let (mut e, b) = world_with_broker(&c);
    let w = outsider(e.state());
    believe(&mut e, w, 1);
    let mut x = e.state().clone();
    let me = characters::player_character(&x).unwrap();
    let p = broker::preview(&x, &c, Opening::Oppose, w, at(&x)).unwrap();
    assert!(p.wrong);
    let standing = town::standing(&x.politics, b);
    let op = characters::opinion(&x.politics, w, me);
    let members: Vec<(CharacterId, f32)> = mandate_sim::politics::officials_at(&x.politics, at(&x))
        .into_iter()
        .filter_map(|id| x.politics.get(id))
        .filter(|m| !m.is_player && m.character != w)
        .map(|m| {
            (
                m.character,
                characters::opinion(&x.politics, m.character, me),
            )
        })
        .collect();
    broker::apply(&mut x, &c, Opening::Oppose, &p, false);
    assert!(
        characters::opinion(&x.politics, w, me) < op,
        "they are offended"
    );
    assert_eq!(
        town::standing(&x.politics, b),
        standing,
        "the broker is untouched"
    );
    let fell = members
        .iter()
        .filter(|(m, was)| characters::opinion(&x.politics, *m, me) < *was)
        .count();
    assert!(
        members.is_empty() || fell > 0,
        "the members think the player foolish"
    );
}

#[test]
fn exposing_the_wrong_person_misfires_for_certain() {
    let c = base();
    let (mut e, _) = world_with_broker(&c);
    let w = outsider(e.state());
    believe(&mut e, w, 1);
    let mut x = e.state().clone();
    let p = broker::preview(&x, &c, Opening::Expose, w, at(&x)).unwrap();
    assert!(p.wrong);
    let was = approval(&x);
    // Rolled as standing up, it still falls apart.
    broker::apply(&mut x, &c, Opening::Expose, &p, false);
    assert!(approval(&x) < was);
}

#[test]
fn a_failed_opening_refutes_only_the_claim_acted_on() {
    let c = base();
    let (mut e, b) = world_with_broker(&c);
    let w = outsider(e.state());
    // Two people say it is `w`; one says it is the broker.
    believe(&mut e, w, 2);
    let m = home(e.state());
    let s = Subject::Broker { town: m };
    let other = townsfolk(e.state())
        .into_iter()
        .find(|x| *x != w && *x != b)
        .unwrap();
    e.setup(|st| {
        knowledge::record_claim(
            st,
            s.clone(),
            ClaimValue::Person { person: b },
            talk_src(other),
            false,
        );
    });
    assert_eq!(
        knowledge::believed(e.state(), &s).unwrap().0,
        ClaimValue::Person { person: w }
    );
    let mut x = e.state().clone();
    let p = broker::preview(&x, &c, Opening::Favour, w, at(&x)).unwrap();
    broker::apply(&mut x, &c, Opening::Favour, &p, false);
    let entry = &x.player.as_ref().unwrap().knowledge.entries[&s];
    for cl in &entry.claims {
        let acted_on = cl.value == (ClaimValue::Person { person: w });
        assert_eq!(cl.refuted.is_some(), acted_on, "{:?}", cl.value);
    }
    // The truth is not revealed; the remaining claim is now the belief.
    assert_eq!(
        knowledge::believed(&x, &s).unwrap().0,
        ClaimValue::Person { person: b }
    );
}

/// The rival files: what the player believed of their plans that is not
/// that seat is refuted, and the filing is seen.
#[test]
fn a_rival_filing_refutes_a_wrong_belief_about_their_plans() {
    let c = base();
    for seed in 1..=6 {
        let mut e = engine(&c, seed);
        let m = home(e.state());
        let Some(rival) = e.state().politics.characters.towns[m.index()].rival else {
            continue;
        };
        let s = Subject::RivalPlans { town: m };
        let speaker = townsfolk(e.state())
            .into_iter()
            .find(|x| *x != rival)
            .unwrap();
        e.setup(|st| {
            knowledge::teach_one(st, s.clone(), Level::Known, talk_src(speaker));
            if let Some(en) = st.player.as_mut().unwrap().knowledge.entries.get_mut(&s) {
                en.claims.clear();
            }
            knowledge::record_claim(
                st,
                s.clone(),
                ClaimValue::NotStanding,
                talk_src(speaker),
                false,
            );
        });
        for _ in 0..260 {
            e.apply(Command::EndTurn).unwrap();
            let st = e.state();
            if let Some(seat) = knowledge::filed(&st.politics, rival) {
                let entry = &st.player.as_ref().unwrap().knowledge.entries[&s];
                let wrong = entry
                    .claims
                    .iter()
                    .find(|x| x.value == ClaimValue::NotStanding)
                    .unwrap();
                assert!(wrong.refuted.is_some());
                let (v, conf) = knowledge::believed(st, &s).unwrap();
                assert_eq!(v, ClaimValue::Stands { post: seat });
                assert_eq!(conf, knowledge::Confidence::Seen);
                return;
            }
        }
    }
    panic!("no rival filed in six worlds' first five years");
}
