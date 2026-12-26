//! Offices from the constitution (DEC-098, R1): a campaign saved midway holds
//! its election, a save with a post the constitution lacks is refused, and a
//! constitution whose bodies and offices have other names plays an election
//! and a bill with a veto and an override.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{Source, bundle::read_dir_sources, load};
use mandate_save::*;
use mandate_sim::Command;
use mandate_sim::politics::{Post, Role};
use mandate_sim::world::Jurisdiction;
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::Arc;

fn sources() -> Vec<Source> {
    read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()
}

fn content() -> Arc<mandate_content::ContentBundle> {
    Arc::new(load(&sources()).unwrap().0)
}

fn req() -> SaveRequest {
    SaveRequest {
        run_id: "00112233445566778899aabbccddeeff".into(),
        revision: 1,
        parent_revision: None,
        device_id: "test-device".into(),
        saved_at: "2026-01-01T00:00:00Z".into(),
        protocol_version: 1,
        run_mode: RunMode::Ironman,
    }
}

fn game(c: &Arc<mandate_content::ContentBundle>) -> mandate_sim::Engine {
    generate(
        &WorldConfig {
            seed: 3,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap()
}

/// A game saved mid-campaign holds its election under the constitution's
/// posts, exactly as the game that was not saved, and every holder's role
/// names the post they hold.
#[test]
fn a_campaign_saved_midway_holds_its_election() {
    let c = content();
    let mut e = game(&c);
    let before = e.state().politics.elections.last_election;
    for _ in 0..400 {
        if !e.state().politics.elections.races.is_empty() {
            break;
        }
        e.apply(Command::EndTurn).unwrap();
    }
    assert!(!e.state().politics.elections.races.is_empty(), "a campaign");
    let (bytes, meta) = encode(e.state(), &req()).unwrap();
    assert_eq!(meta.format_version, SAVE_FORMAT_VERSION);
    let (state, _) = decode(&bytes).unwrap();
    let mut loaded = mandate_sim::Engine::from_state(state, c.clone()).unwrap();
    for _ in 0..40 {
        if loaded.state().politics.elections.last_election != before {
            break;
        }
        for g in [&mut e, &mut loaded] {
            g.apply(Command::EndTurn).unwrap();
        }
    }
    assert_eq!(loaded.state_hash(), e.state_hash());
    let st = loaded.state();
    let held = st.politics.elections.last_election.unwrap();
    assert_ne!(Some(held), before, "the election was held");
    let results: Vec<_> = st
        .politics
        .elections
        .results
        .iter()
        .filter(|r| r.date == held)
        .collect();
    assert!(!results.is_empty());
    for r in &results {
        match r.seat {
            Post::Seat { body, .. } => assert_eq!(body.as_str(), "council"),
            Post::Office { office, .. } => assert_eq!(office.as_str(), "mayor"),
        }
    }
    for b in &st.politics.bodies {
        for id in &b.members {
            let role = st.politics.get(*id).unwrap().role;
            assert!(
                matches!(role, Role::Seat { body, at, .. } if body == b.body && at == b.at),
                "{role:?}"
            );
        }
    }
}

/// A save made under other rules, whose politicians hold a post this
/// constitution lacks, is refused on load, not run without it.
#[test]
fn a_post_the_constitution_lacks_refuses_the_save() {
    let c = content();
    let mut state = game(&c).state().clone();
    state.meta.content_hash = "other rules".into();
    let id = state.politics.offices[0].holder.unwrap();
    let at = state.politics.offices[0].at;
    state.politics.get_mut(id).unwrap().role = Role::Office {
        office: mandate_content::PostKey::new("doge").unwrap(),
        at,
    };
    let err = mandate_sim::Engine::from_state(state, c)
        .err()
        .expect("refused");
    assert!(err.to_string().contains("doge"), "{err}");
}

/// The base pack with its local posts renamed: the council is a `moot` of
/// `alderman`s, the mayor a `reeve`. Role words in content follow (they
/// name posts through the constitution); grant subjects and Fluent keys
/// do not change.
fn renamed() -> Arc<mandate_content::ContentBundle> {
    let mut src = sources();
    for s in src.iter_mut() {
        let p = s.path.replace('\\', "/");
        // Interior spot roles ("councillor" desks) are presentation words of
        // the art pack, not role words.
        if p.contains("locale/") || p.ends_with("interiors.jsonc") {
            // A renamed post needs its holder's label (`role-<word>`).
            if p.ends_with("en/base.ftl") {
                s.text
                    .push_str("\nrole-alderman = Alderman\nrole-reeve = Reeve\n");
            }
            continue;
        }
        // The role words.
        let mut t = s.text.clone();
        t = t.replace("\"councillor\"", "\"alderman\"");
        t = t.replace("\"mayor\"", "\"reeve\"");
        if p.contains("constitutions/") {
            t = t.replace("\"council\"", "\"moot\"");
        }
        s.text = t;
    }
    let (b, warnings) = load(&src).unwrap_or_else(|e| {
        panic!(
            "renamed content loads: {}",
            e.iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    assert!(
        warnings.iter().all(|w| !w.to_string().contains("error")),
        "{warnings:?}"
    );
    Arc::new(b)
}

/// A constitution whose local body and office have other ids plays a local
/// election: races are for its posts, winners hold them, the player sits
/// in its body; then a bill passes its body, is vetoed by the renamed
/// office's holder, and the body overrides the veto.
#[test]
fn renamed_constitution_plays_an_election_and_overrides_a_veto() {
    use mandate_sim::actions::PlayerCommand;
    let c = renamed();
    let k = c.constitutions.values().next().unwrap();
    assert!(
        k.tier(mandate_content::TierKey::Local)
            .unwrap()
            .body("moot")
            .is_some()
    );
    let mut e = generate(
        &WorldConfig {
            seed: 11,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap();
    let pl = e.state().player.clone().unwrap();
    let town = Jurisdiction::town(pl.home());
    let me = e.state().politics.get(pl.politician).unwrap().role;
    assert!(
        matches!(me, Role::Seat { body, at, .. } if body.as_str() == "moot" && at == town),
        "{me:?}"
    );
    // The election: every race is for a renamed post.
    for _ in 0..60 {
        e.apply(Command::EndTurn).unwrap();
    }
    let st = e.state();
    let held = st.politics.elections.last_election.expect("an election");
    let mine: Vec<_> = st
        .politics
        .elections
        .results
        .iter()
        .filter(|r| r.date == held && r.seat.at() == town)
        .collect();
    assert!(mine.iter().any(|r| r.seat.id() == "reeve"));
    assert!(mine.iter().any(|r| r.seat.id() == "moot"));
    for r in &mine {
        let holder = mandate_sim::politics::holder_of_post(&st.politics, &st.world, r.seat);
        assert_eq!(holder, Some(r.winner), "{:?}", r.seat);
    }
    // A bill: the player drafts and introduces one; every other member
    // declares for it and the reeve against.
    if !e.state().politics.get(pl.politician).unwrap().in_office() {
        // The player lost: seat them again for the bill (a lab setup).
        let seat = mine.iter().find(|r| r.seat.id() == "moot").unwrap().seat;
        let w = mine.iter().find(|r| r.seat == seat).unwrap().winner;
        e.setup(|s| {
            mandate_sim::politics::seat_holder(&mut s.politics, &s.world, seat, pl.politician);
            s.politics.get_mut(pl.politician).unwrap().role = seat.into();
            s.politics.get_mut(w).unwrap().role = Role::Private { home: pl.home() };
        });
    }
    let template = c
        .policies
        .values()
        .find(|t| {
            t.tier == mandate_content::TierKey::Local
                && t.unlock.is_none()
                && t.requires == mandate_content::Power::ProposeOrdinance
        })
        .unwrap()
        .id
        .clone();
    let drafted = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template,
            params: Default::default(),
        }))
        .unwrap();
    let bill = drafted.result.unwrap().created.unwrap();
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    let k = c.constitutions.values().next().unwrap().clone();
    e.setup(|s| {
        let members = mandate_sim::politics::legislature_of(&s.politics, &k, town).to_vec();
        let reeve = mandate_sim::politics::executive_of(&s.politics, &k, town).unwrap();
        for m in members {
            s.politics.declared_votes.insert((m.0, bill), 1);
        }
        s.politics.declared_votes.insert((reeve.0, bill), -1);
    });
    for _ in 0..12 {
        e.apply(Command::EndTurn).unwrap();
        let p = &e.state().policy.instances[bill as usize];
        if p.status != mandate_sim::policy::PolicyStatus::UnderConsideration {
            break;
        }
    }
    let p = &e.state().policy.instances[bill as usize];
    let veto = p.votes.iter().find(|v| v.veto).expect("the reeve vetoed");
    assert!(veto.passed, "the moot overrode the veto: {:?}", p.votes);
    assert!(matches!(
        p.status,
        mandate_sim::policy::PolicyStatus::Enacted | mandate_sim::policy::PolicyStatus::InEffect
    ));
}
