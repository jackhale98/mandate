#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Secrets (E9; ENGAGEMENT §5): hidden facts about people in the player's
//! focus that the player can find out.
//!
//! - what the monthly step seeds is registered, cast and capped, and never
//!   about the player; an NPC's own hidden fact of an adopted kind is a
//!   secret, the player's never is;
//! - seeding reads live state, never the ledger: a world where the player
//!   knows a secret and one where they do not are the same world (K6);
//! - a dig rolls the odds it shows, and a find raises the secret a level
//!   with the next leads; asking around tells what the speaker knows as far
//!   as they are warm;
//! - a tip opens a scandal about the subject, as the reporter's story;
//! - a frame's secret (the plant on short time) gives the hidden stage a
//!   way in: heard of, the run's first beat is on offer.

use mandate_content::ContentBundle;
use mandate_sim::actions::{Action, PlayerCommand};
use mandate_sim::characters::CharacterId;
use mandate_sim::narrative::secrets::{self, SUBJECT};
use mandate_sim::narrative::{Actor, CastEntry};
use mandate_sim::player::knowledge::{self, Level, Source, Subject};
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, end_turn, run_of, shock_plant, world};
use std::sync::Arc;

fn content() -> Arc<ContentBundle> {
    Arc::new(kit::pack())
}

fn months(e: &mut Engine, n: u32) {
    for _ in 0..n * 4 {
        end_turn(e);
    }
}

fn held(e: &Engine, id: u32) -> Level {
    knowledge::knows(e.state(), &Subject::Secret { hidden: id })
}

/// A secret of `kind` about someone holding a post in the player's town
/// (not the player), made now; its id.
fn plant_debts(e: &mut Engine, c: &ContentBundle) -> (u32, CharacterId) {
    let st = e.state();
    let at = kit::town(e);
    let pol = &st.politics;
    let subject = mandate_sim::politics::officials_at(pol, at)
        .into_iter()
        .filter_map(|p| pol.get(p))
        .find(|p| !p.is_player)
        .map(|p| p.character)
        .expect("a colleague");
    let creditor = st
        .politics
        .characters
        .people
        .iter()
        .find(|p| p.politician.is_none() && p.named.is_some())
        .map(|p| p.id)
        .unwrap();
    let k = c.secrets.kind("secret.debts").unwrap().clone();
    let cast = vec![
        CastEntry {
            role: SUBJECT.into(),
            actor: Actor::Person { id: subject },
        },
        CastEntry {
            role: "creditor".into(),
            actor: Actor::Person { id: creditor },
        },
    ];
    let mut id = 0;
    e.setup(|s| {
        let h = secrets::make(
            s.meta.seed,
            s.calendar.date,
            &s.media,
            &s.politics,
            c,
            &k,
            cast,
            at,
            s.narrative.next_hidden,
        );
        id = s.narrative.hide(h);
    });
    (id, subject)
}

#[test]
fn what_is_seeded_is_registered_cast_capped_and_never_the_players() {
    let c = content();
    let mut seeded = 0;
    for seed in 1..=4 {
        let mut e = world(&c, seed);
        months(&mut e, 6);
        let st = e.state();
        let me = kit::me(&e);
        let cap = c.secrets.max_live_per_jurisdiction as usize;
        let mut per_town = std::collections::BTreeMap::new();
        for h in st.narrative.hidden.iter().filter(|h| h.secret.is_some()) {
            seeded += 1;
            let k = secrets::kind(&c, h).expect("a registered kind");
            assert!(c.fact_kind(&h.kind).is_some(), "{}", h.kind);
            assert!(
                k.fact == h.kind
                    || matches!(&k.seed, mandate_content::secrets::SecretSeed::Adopt { facts } if facts.contains(&h.kind))
            );
            let subject = secrets::person(h, SUBJECT).expect("a subject");
            assert_ne!(subject, me, "never the player's own");
            if secrets::live(h, &st.media) {
                *per_town.entry(h.town).or_insert(0usize) += 1;
            }
        }
        for (t, n) in per_town {
            assert!(n <= cap, "{t:?}: {n} live");
        }
    }
    assert!(seeded > 0, "some secret was seeded in four worlds");
}

#[test]
fn the_players_own_hidden_facts_are_never_secrets() {
    let c = content();
    let e = world(&c, 3);
    let st = e.state();
    let me = st.player.as_ref().unwrap().politician;
    let spec = mandate_content::HiddenSpec {
        kind: "bribe".into(),
        severity: mandate_content::Gravity::Crime,
        evidence: 0.5,
        discoverers: Vec::new(),
    };
    let mine = mandate_sim::media::fact(
        st.meta.seed,
        st.calendar.date,
        &st.media,
        &st.politics,
        &c,
        &spec,
        me,
        Vec::new(),
        mandate_sim::spine::Cause::Lab,
        99,
    );
    assert!(mine.secret.is_none());
    let other = mandate_sim::politics::officials_at(&st.politics, kit::town(&e))
        .into_iter()
        .find(|p| *p != me)
        .unwrap();
    let theirs = mandate_sim::media::fact(
        st.meta.seed,
        st.calendar.date,
        &st.media,
        &st.politics,
        &c,
        &spec,
        other,
        Vec::new(),
        mandate_sim::spine::Cause::Lab,
        100,
    );
    assert_eq!(theirs.secret.as_deref(), Some("secret.envelope"));
}

#[test]
fn knowing_a_secret_does_not_change_the_world() {
    let c = content();
    let mut a = world(&c, 5);
    let mut b = world(&c, 5);
    months(&mut a, 1);
    months(&mut b, 1);
    let (id, _) = plant_debts(&mut a, &c);
    let (id_b, _) = plant_debts(&mut b, &c);
    assert_eq!(id, id_b);
    b.setup(|s| {
        secrets::teach(s, &c, id, Level::Detailed, Source::Lab);
    });
    assert_eq!(held(&b, id), Level::Detailed);
    months(&mut a, 3);
    months(&mut b, 3);
    assert_eq!(a.state().narrative.hidden, b.state().narrative.hidden);
    assert_eq!(a.state().media.scandals, b.state().media.scandals);
    assert_eq!(a.state().politics, b.state().politics);
}

#[test]
fn a_dig_rolls_the_odds_it_shows_and_a_find_leads_on() {
    let c = content();
    let mut found = 0;
    let mut missed = 0;
    for seed in 1..=8 {
        let mut e = world(&c, seed);
        let (id, _) = plant_debts(&mut e, &c);
        e.setup(|s| {
            secrets::teach(s, &c, id, Level::Heard, Source::Lab);
        });
        assert!(secrets::diggable(e.state()).contains(&id));
        let odds = secrets::dig_odds(e.state(), &c, id);
        let leads_before = e.state().player.as_ref().unwrap().knowledge.leads.len();
        let cmd = e.route(PlayerCommand::Act {
            action: Action::Investigate { hidden: id },
            late_night: false,
        });
        let out = e.apply(cmd).unwrap().result.unwrap();
        assert_eq!(
            out.args.get("odds").cloned(),
            Some(format!("{}", (odds * 100.0).round() as i64)),
            "the odds shown are the odds rolled"
        );
        match out.outcome_key.as_str() {
            "outcome-investigate-found" => {
                found += 1;
                assert_eq!(held(&e, id), Level::Known);
                assert!(out.args.contains_key("detail_key"));
                // Every find leads somewhere: the next level's leads.
                let leads = &e.state().player.as_ref().unwrap().knowledge.leads;
                assert!(leads.len() >= leads_before);
                assert!(
                    leads
                        .iter()
                        .any(|l| l.subject == Subject::Secret { hidden: id }
                            && l.level == Level::Detailed)
                );
            }
            "outcome-investigate-nothing" => {
                missed += 1;
                assert_eq!(held(&e, id), Level::Heard);
            }
            k => panic!("{k}"),
        }
    }
    assert!(found > 0, "some dig finds something");
    let _ = missed;
}

#[test]
fn a_tip_breaks_the_story_about_its_subject() {
    let c = content();
    let mut e = world(&c, 2);
    let (id, subject) = plant_debts(&mut e, &c);
    e.setup(|s| {
        secrets::teach(s, &c, id, Level::Known, Source::Lab);
    });
    assert!(secrets::tippable(e.state()).contains(&id));
    let cmd = e.route(PlayerCommand::Act {
        action: Action::TipPress { hidden: id },
        late_night: false,
    });
    // Routed to a reporter at the paper.
    let Command::Player(p) = &cmd else {
        panic!("{cmd:?}")
    };
    assert!(
        matches!(p, PlayerCommand::Go { .. } | PlayerCommand::Talk { .. }),
        "{p:?}"
    );
    e.apply(cmd).unwrap();
    let st = e.state();
    let politician = st.politics.characters.get(subject).unwrap().politician;
    let s = st
        .media
        .scandals
        .iter()
        .find(|s| s.hidden == id)
        .expect("the tip broke a story");
    assert_eq!(Some(s.subject), politician);
    assert_eq!(s.by, mandate_content::Discoverer::Journalist);
    assert!(!secrets::tippable(st).contains(&id), "it is out");
    assert!(st.asks.deeds.iter().any(|d| matches!(
        d.deed,
        mandate_sim::asks::Deed::TipPress { hidden } if hidden == id
    )));
}

#[test]
fn asking_around_tells_what_they_know_as_far_as_they_are_warm() {
    let c = content();
    let mut e = world(&c, 4);
    let (id, _) = plant_debts(&mut e, &c);
    let st = e.state();
    let h = st
        .narrative
        .hidden
        .iter()
        .find(|h| h.id == id)
        .unwrap()
        .clone();
    let creditor = secrets::person(&h, "creditor").unwrap();
    let knows = secrets::known_by(st, &c, &h, creditor);
    assert_eq!(knows, Level::Detailed, "the creditor knows it all");
    let told = secrets::tells(st, &c, creditor, knows);
    assert!(told >= Level::Heard);
    assert_eq!(
        mandate_sim::actions::secrets::would_tell(st, &c, creditor),
        Some((id, told))
    );
    // The subject never tells.
    let subject = secrets::person(&h, SUBJECT).unwrap();
    assert_eq!(secrets::known_by(st, &c, &h, subject), Level::Unknown);
}

#[test]
fn a_frame_secret_gives_a_hidden_stage_a_way_in() {
    const PLANT: &str = "arc.plant_closure";
    let c = kit::only(&[PLANT]);
    let mut e = world(&c, 8);
    shock_plant(&mut e, 0.72, 30);
    for _ in 0..20 {
        if run_of(&e, PLANT).is_some() {
            break;
        }
        end_turn(&mut e);
    }
    let run = run_of(&e, PLANT)
        .expect("short time raised the arc")
        .clone();
    assert_eq!(run.stage, "short_time");
    let def = c.arc(PLANT).unwrap();
    let x = def
        .frame
        .as_ref()
        .unwrap()
        .secret
        .clone()
        .expect("a frame secret");
    let st = e.state();
    assert!(
        !mandate_sim::arcs::opening::first_beat(st, &c, &run)
            || secrets::held_for(st, &c, &run, &x).is_some(),
        "a hidden stage nobody has heard of has no way in"
    );
    let mut secret = None;
    e.setup(|s| secret = secrets::frame(s, &c, &run, &x));
    let id = secret.expect("the frame's secret");
    assert!(held(&e, id) >= Level::Heard);
    let st = e.state();
    let h = st.narrative.hidden.iter().find(|h| h.id == id).unwrap();
    assert_eq!(h.secret.as_deref(), Some("secret.planned_closure"));
    assert_eq!(secrets::person(h, SUBJECT), run.person("owner"));
    assert_eq!(secrets::held_for(st, &c, &run, &x), Some(id));
    assert!(
        mandate_sim::arcs::opening::first_beat(st, &c, &run),
        "heard of, the hidden stage has a way in"
    );
}
