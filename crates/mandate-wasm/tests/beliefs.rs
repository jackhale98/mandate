//! FA4 (FALLIBLE_ANSWERS §6.4–6.5, POWER_SHAPES §4): the views show what the
//! player believes, never the truth. The town card's believed shape and
//! holders, the notebook's claims with their sources (who said it, how
//! close they stand to power, when), the confidence word, refuted claims
//! marked with what showed them, the rival's believed plan and gossip about
//! a person. Also writes the fixtures the web reads
//! (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test beliefs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::*;
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::player::knowledge::{
    self as k, ClaimSource, ClaimValue, GossipFact, Level, Source, Subject,
};
use mandate_sim::world::MunicipalityId;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn content() -> Arc<mandate_content::ContentBundle> {
    let (c, _) = mandate_content::load(&mandate_content::embedded::sources()).unwrap();
    Arc::new(c)
}

fn game(c: &Arc<mandate_content::ContentBundle>, seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap()
}

fn town(e: &Engine) -> MunicipalityId {
    e.state().player.as_ref().unwrap().home()
}

fn me(e: &Engine) -> CharacterId {
    characters::player_character(e.state()).unwrap()
}

fn name(e: &Engine, id: CharacterId) -> String {
    let st = e.state();
    characters::profile(&st.politics, &st.world, id)
        .unwrap()
        .full_name()
}

const WHO_RUNS: &str = "topic.who_runs";

fn talk(person: CharacterId) -> Source {
    Source::Talk {
        person,
        topic: WHO_RUNS.into(),
    }
}

/// Forget who runs the town, the rival's plans and gossip (test setup).
fn forget(e: &mut Engine) {
    e.setup(|st| {
        let kl = &mut st.player.as_mut().unwrap().knowledge;
        kl.lab_omniscient = false;
        kl.entries.retain(|s, _| {
            !matches!(
                s,
                Subject::Broker { .. } | Subject::RivalPlans { .. } | Subject::Person { .. }
            )
        });
    });
}

/// Teach a subject at a level and record a claim from a source, dated
/// today (test setup, as a line that teaches a claim does).
fn claim(e: &mut Engine, s: &Subject, level: Level, v: ClaimValue, src: Source) {
    e.setup(|st| {
        let on = st.calendar.date;
        let circle = k::source_circle(&st.politics, &src);
        let kl = &mut st.player.as_mut().unwrap().knowledge;
        if kl.level(s) < level {
            kl.learn(s.clone(), level, on, src.clone());
        }
        // The player met whoever told them.
        if let Source::Talk { person, .. } = &src {
            let met = Subject::Person { person: *person };
            if kl.level(&met) < Level::Heard {
                kl.learn(met, Level::Heard, on, src.clone());
            }
        }
        kl.claim(
            s.clone(),
            v,
            ClaimSource {
                on,
                source: src,
                circle,
                first_hand: false,
            },
        );
    });
}

fn refute(e: &mut Engine, s: &Subject, v: &ClaimValue, action: &str) {
    e.setup(|st| {
        let on = st.calendar.date;
        st.player.as_mut().unwrap().knowledge.refute(
            s,
            v,
            on,
            Source::Action {
                action: action.into(),
                place: None,
            },
        );
    });
}

/// A world for the beliefs: its home town has a broker who is a person,
/// a townsperson who holds none of its power (the wrong answer), and
/// three speakers of independent circles (none of them a holder).
struct World {
    e: Engine,
    truth: CharacterId,
    wrong: CharacterId,
    other_wrong: CharacterId,
    speakers: [CharacterId; 3],
}

fn world(c: &Arc<mandate_content::ContentBundle>) -> World {
    world_where(c, |_| true)
}

/// [`world`], in the first town that also shows what the test is about.
fn world_where(c: &Arc<mandate_content::ContentBundle>, shows: fn(&Engine) -> bool) -> World {
    (1..60u64)
        .find_map(|seed| {
            let mut e = game(c, seed);
            forget(&mut e);
            if !shows(&e) {
                return None;
            }
            let st = e.state();
            let home = town(&e);
            let t = st.politics.characters.towns.get(home.index())?;
            let truth = t.broker?;
            let locals: Vec<CharacterId> = st
                .politics
                .characters
                .people
                .iter()
                .filter(|p| p.named.is_some())
                .map(|p| p.id)
                .filter(|id| {
                    *id != me(&e)
                        && !characters::town::is_holder(t, *id)
                        && characters::municipality_of(&st.politics, &st.world, *id) == Some(home.0)
                })
                .collect();
            let mut speakers: Vec<CharacterId> = Vec::new();
            for id in &locals {
                let c = k::circle_of(&st.politics, *id);
                if speakers
                    .iter()
                    .all(|s| k::circle_of(&st.politics, *s).independent(&c))
                {
                    speakers.push(*id);
                }
                if speakers.len() == 3 {
                    break;
                }
            }
            let rest: Vec<CharacterId> = locals
                .iter()
                .copied()
                .filter(|id| !speakers.contains(id))
                .collect();
            let (wrong, other_wrong) = (*rest.first()?, *rest.get(1)?);
            Some(World {
                e,
                truth,
                wrong,
                other_wrong,
                speakers: speakers.try_into().ok()?,
            })
        })
        .expect("a world with a broker, two wrong answers and three independent speakers")
}

/// The seat on the council the town's rival really means to run for.
fn rival_seat(e: &Engine) -> Option<mandate_sim::politics::Post> {
    match k::truth(&e.state().politics, &Subject::RivalPlans { town: town(e) }) {
        Some(ClaimValue::Stands { post }) => Some(post),
        _ => None,
    }
}

fn character(e: &Engine) -> TownCharacterView {
    town_places_view(e).unwrap().character.unwrap()
}

fn entry<'a>(n: &'a NotebookView, s: &Subject) -> &'a NotebookEntryView {
    let dto = SubjectDto::of(s);
    n.sections
        .iter()
        .flat_map(|x| &x.entries)
        .find(|x| x.subject == dto)
        .expect("the subject's notebook entry")
}

#[test]
fn the_views_show_the_belief_not_the_truth() {
    let c = content();
    let World {
        mut e,
        truth,
        wrong,
        other_wrong,
        speakers: [a, b, d],
    } = world(&c);
    let s = Subject::Broker { town: town(&e) };
    let truth_name = name(&e, truth);
    // One person names the wrong one.
    claim(
        &mut e,
        &s,
        Level::Known,
        ClaimValue::Person { person: wrong },
        talk(a),
    );
    let ch = character(&e);
    assert_eq!(ch.broker.as_ref().and_then(|p| p.id), Some(wrong.0));
    let power = ch.power.as_ref().expect("the believed shape");
    assert!(power.shape.is_some() && power.name_key.is_some());
    assert_eq!(power.holders.first().and_then(|p| p.id), Some(wrong.0));
    assert_eq!(power.confidence, Some(ConfidenceDto::OneSays));
    assert!(!power.belief.disagree);
    let only = &power.belief.claims[0];
    assert!(only.believed && only.refuted.is_none());
    assert_eq!(only.key, "claim-person");
    assert_eq!(only.args.get("name"), Some(&name(&e, wrong)));
    let src = &only.sources[0];
    assert_eq!(src.key, "learned-talk");
    assert_eq!(src.person.as_ref().and_then(|p| p.id), Some(a.0));
    assert!(
        ["near", "middling", "far"].contains(&src.closeness.as_deref().unwrap()),
        "closeness is a band: {:?}",
        src.closeness
    );
    // Nothing the town card or the notebook says names the truth.
    let n = notebook_view(&e).unwrap();
    let nb = entry(&n, &s);
    assert_eq!(nb.args.get("name"), Some(&name(&e, wrong)));
    assert_eq!(
        nb.belief.as_ref().unwrap().confidence,
        Some(ConfidenceDto::OneSays)
    );
    if truth_name != name(&e, wrong) {
        let card = serde_json::to_string(&ch.power).unwrap();
        assert!(!card.contains(&truth_name), "the truth leaked: {card}");
        let note = serde_json::to_string(nb).unwrap();
        assert!(!note.contains(&truth_name), "the truth leaked: {note}");
    }
    assert!(character_view(&e, wrong.0).unwrap().is_broker);
    assert!(!character_view(&e, truth.0).unwrap().is_broker);

    // Two independent people name the truth: the belief moves, people
    // agree, and the claims stand side by side.
    claim(
        &mut e,
        &s,
        Level::Known,
        ClaimValue::Person { person: truth },
        talk(b),
    );
    claim(
        &mut e,
        &s,
        Level::Known,
        ClaimValue::Person { person: truth },
        talk(d),
    );
    let power = character(&e).power.unwrap();
    assert_eq!(power.confidence, Some(ConfidenceDto::PeopleAgree));
    assert_eq!(power.holders.first().and_then(|p| p.id), Some(truth.0));
    assert!(power.belief.disagree, "two claims stand: they disagree");
    let [first, second] = &power.belief.claims[..] else {
        panic!("two claims");
    };
    assert!(first.believed && !second.believed);
    assert_eq!(first.person.as_ref().and_then(|p| p.id), Some(truth.0));
    assert_eq!(first.sources.len(), 2);
    assert_eq!(first.confidence, ConfidenceDto::PeopleAgree);
    assert_eq!(second.confidence, ConfidenceDto::OneSays);

    // Lobbying the wrong one showed them wrong: refuted, with what showed
    // it, listed last, and the disagreement is over.
    refute(
        &mut e,
        &s,
        &ClaimValue::Person { person: wrong },
        "broker.lobby",
    );
    claim(
        &mut e,
        &s,
        Level::Known,
        ClaimValue::Person {
            person: other_wrong,
        },
        talk(a),
    );
    refute(
        &mut e,
        &s,
        &ClaimValue::Person {
            person: other_wrong,
        },
        "broker.expose",
    );
    let b = character(&e).power.unwrap().belief;
    assert!(!b.disagree);
    assert!(b.claims[0].believed && b.claims[0].refuted.is_none());
    let keys: Vec<&str> = b
        .claims
        .iter()
        .filter_map(|c| c.refuted.as_ref().map(|r| r.key.as_str()))
        .collect();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&"refuted-broker-lobby") && keys.contains(&"refuted-broker-expose"));
    assert!(b.claims.iter().skip(1).all(|c| c.refuted.is_some()));
}

/// Every claim refuted: the player knows who it is not, and nothing more.
#[test]
fn a_belief_shown_wrong_leaves_no_shape() {
    let c = content();
    let World {
        mut e,
        wrong,
        speakers: [a, ..],
        ..
    } = world(&c);
    let s = Subject::Broker { town: town(&e) };
    let v = ClaimValue::Person { person: wrong };
    claim(&mut e, &s, Level::Known, v.clone(), talk(a));
    refute(&mut e, &s, &v, "broker.favour");
    let ch = character(&e);
    assert!(ch.broker.is_none(), "no one is believed");
    let p = ch.power.unwrap();
    assert!(p.shape.is_none() && p.confidence.is_none() && p.holders.is_empty());
    assert_eq!(p.belief.claims.len(), 1);
    assert_eq!(
        p.belief.claims[0].refuted.as_ref().map(|r| r.key.as_str()),
        Some("refuted-broker-favour")
    );
    assert!(!p.belief.claims[0].believed);
}

/// Believing nobody runs things reads as nobody in charge; a camp's two
/// leaders named by different people read as two camps; the executive's
/// holder as power in the open (each from the registry's ids).
#[test]
fn the_believed_shape_follows_the_claims() {
    let c = content();
    let shape_of = |kind: &str| {
        c.power_shapes
            .iter()
            .find(|d| d.holders.key() == kind)
            .map(|d| d.id.clone())
    };
    let World {
        mut e,
        speakers: [a, b, _],
        ..
    } = world(&c);
    let s = Subject::Broker { town: town(&e) };
    claim(&mut e, &s, Level::Known, ClaimValue::Nobody, talk(a));
    let p = character(&e).power.unwrap();
    assert_eq!(p.shape, shape_of("nobody"));
    assert!(p.holders.is_empty());
    let n = notebook_view(&e).unwrap();
    assert_eq!(
        entry(&n, &s).args.get("nobody").map(String::as_str),
        Some("true")
    );

    // The executive's holder, named: power in the open.
    let st = e.state();
    let cons = c.constitutions.get(&st.meta.constitution).unwrap();
    let exec = mandate_sim::politics::executive_of(
        &st.politics,
        cons,
        mandate_sim::world::Jurisdiction::town(town(&e)),
    )
    .and_then(|p| st.politics.get(p))
    .filter(|p| !p.is_player)
    .map(|p| p.character);
    if let Some(x) = exec {
        forget(&mut e);
        claim(
            &mut e,
            &s,
            Level::Known,
            ClaimValue::Person { person: x },
            talk(a),
        );
        let p = character(&e).power.unwrap();
        // Unless two kin hold posts (a family) the holder of the
        // executive reads as power in the open.
        assert!(
            p.shape == shape_of("executive") || p.shape == shape_of("family"),
            "{:?}",
            p.shape
        );
    }

    // Two people name the leaders of two organisations of different kinds.
    let st = e.state();
    let leaders = characters::town::leaders_in(&st.politics, &st.world, &c, town(&e));
    let occ = |id: CharacterId| {
        st.politics
            .characters
            .get(id)
            .and_then(|c| c.named.as_deref())
            .map(|n| n.occupation.clone())
    };
    let pair = leaders.iter().find_map(|x| {
        leaders
            .iter()
            .find(|y| occ(**y) != occ(*x))
            .map(|y| (*x, *y))
    });
    if let Some((x, y)) = pair {
        forget(&mut e);
        claim(
            &mut e,
            &s,
            Level::Known,
            ClaimValue::Person { person: x },
            talk(a),
        );
        claim(
            &mut e,
            &s,
            Level::Known,
            ClaimValue::Person { person: y },
            talk(b),
        );
        let p = character(&e).power.unwrap();
        assert_eq!(p.shape, shape_of("camps"));
        assert_eq!(p.holders.len(), 2);
        assert!(p.belief.disagree);
    }
}

/// The rival's plans and gossip read the claims too.
#[test]
fn the_rivals_plans_and_gossip_read_the_claims() {
    let c = content();
    let World {
        mut e,
        wrong,
        other_wrong,
        speakers: [a, b, _],
        ..
    } = world(&c);
    let home = town(&e);
    let s = Subject::RivalPlans { town: home };
    if e.state().politics.characters.towns[home.index()]
        .rival
        .is_some()
    {
        claim(&mut e, &s, Level::Known, ClaimValue::NotStanding, talk(a));
        let plan = character(&e).rival_plan.unwrap();
        assert_eq!(plan.key, "rival-plan-not-standing");
        assert!(plan.post.is_none());
        assert_eq!(
            plan.belief.as_ref().unwrap().confidence,
            Some(ConfidenceDto::OneSays)
        );
        // Another post, from two others: they say it, and it is believed.
        let other = e
            .state()
            .politics
            .politicians
            .iter()
            .filter_map(|p| p.role.post())
            .find(|p| p.at() != mandate_sim::world::Jurisdiction::town(home))
            .unwrap();
        for who in [b, wrong] {
            claim(
                &mut e,
                &s,
                Level::Known,
                ClaimValue::Stands { post: other },
                talk(who),
            );
        }
        let plan = character(&e).rival_plan.unwrap();
        assert_eq!(plan.key, "rival-plan-seat");
        assert_eq!(
            plan.post.as_ref().map(|p| p.label_key.clone()),
            Some(post_dto(&e, other).label_key)
        );
        assert!(plan.belief.as_ref().unwrap().disagree);
        let n = notebook_view(&e).unwrap();
        assert!(entry(&n, &s).args.contains_key("seat_key"));
    }

    // Gossip about a person: one fact each, side by side.
    let p = Subject::Person { person: wrong };
    claim(
        &mut e,
        &p,
        Level::Known,
        ClaimValue::Gossip {
            fact: GossipFact::Owes { other: other_wrong },
        },
        talk(a),
    );
    claim(
        &mut e,
        &p,
        Level::Known,
        ClaimValue::Gossip {
            fact: GossipFact::Hides,
        },
        talk(b),
    );
    let n = notebook_view(&e).unwrap();
    let g = entry(&n, &p).belief.as_ref().expect("gossip claims");
    assert!(g.disagree);
    let keys: Vec<&str> = g.claims.iter().map(|c| c.key.as_str()).collect();
    assert!(keys.contains(&"claim-gossip-owes") && keys.contains(&"claim-gossip-hides"));
    let owes = g
        .claims
        .iter()
        .find(|c| c.key == "claim-gossip-owes")
        .unwrap();
    assert_eq!(owes.args.get("other"), Some(&name(&e, other_wrong)));
    // A person nobody gossiped about has no belief to show.
    let n = notebook_view(&e).unwrap();
    assert!(
        n.sections
            .iter()
            .flat_map(|x| &x.entries)
            .filter(|x| matches!(x.subject, SubjectDto::Person { person } if person != wrong.0))
            .all(|x| x.belief.is_none())
    );
}

/// Asked in play, people's answers are the notebook's claims, with the
/// speakers as sources, and the town card shows whom the player believes.
#[test]
fn answers_heard_in_play_are_the_claims() {
    let c = content();
    let World { mut e, .. } = world(&c);
    let home = town(&e);
    let s = Subject::Broker { town: home };
    let people: Vec<CharacterId> = {
        let st = e.state();
        st.politics
            .characters
            .people
            .iter()
            .filter(|p| p.named.is_some() && p.id != me(&e))
            .filter(|p| characters::municipality_of(&st.politics, &st.world, p.id) == Some(home.0))
            .map(|p| p.id)
            .collect()
    };
    let mut asked = Vec::new();
    for person in people {
        let claims = |e: &Engine| {
            e.state()
                .player
                .as_ref()
                .unwrap()
                .knowledge
                .entry(&s)
                .map_or(0, |x| {
                    x.claims.iter().map(|c| c.sources.len()).sum::<usize>()
                })
        };
        let before = claims(&e);
        let Some(at) = characters::routines::whereabouts(e.state(), e.content(), person) else {
            continue;
        };
        e.setup(|st| st.player.as_mut().unwrap().location = at);
        let cmd = Command::Player(mandate_sim::actions::PlayerCommand::Talk {
            to: mandate_sim::talk::TalkTarget::Person { person },
            topic: WHO_RUNS.into(),
            about: None,
            late_night: false,
        });
        if e.apply(cmd).is_err() {
            e.apply(Command::EndTurn).unwrap();
            continue;
        }
        if claims(&e) > before {
            asked.push(person);
        }
        if asked.len() >= 3 {
            break;
        }
    }
    assert!(asked.len() >= 2, "people answered: {asked:?}");
    let n = notebook_view(&e).unwrap();
    let b = entry(&n, &s).belief.as_ref().expect("claims heard");
    let said: Vec<u32> = b
        .claims
        .iter()
        .flat_map(|c| &c.sources)
        .filter_map(|x| x.person.as_ref().and_then(|p| p.id))
        .collect();
    for p in &asked {
        assert!(said.contains(&p.0), "{p:?} is a source");
    }
    let believed = k::believed(e.state(), &s).map(|(v, _)| v);
    let ch = character(&e);
    match believed {
        Some(ClaimValue::Person { person }) if k::knows(e.state(), &s) >= Level::Heard => {
            assert_eq!(ch.broker.as_ref().and_then(|p| p.id), Some(person.0));
        }
        _ => {}
    }
}

/// Every key the belief views emit is in the English locale.
#[test]
fn belief_keys_are_in_the_locale() {
    let c = content();
    let ftl = c.locale_text("en");
    let has = |key: &str| {
        ftl.lines()
            .any(|l| l.split_once(" =").is_some_and(|(id, _)| id.trim() == key))
    };
    let mut keys: Vec<String> = [
        "claim-person",
        "claim-nobody",
        "claim-stands",
        "claim-not-standing",
        "claim-gossip-close-to",
        "claim-gossip-owes",
        "claim-gossip-hides",
        "closeness-near",
        "closeness-middling",
        "closeness-far",
        "refuted-broker-lobby",
        "refuted-broker-favour",
        "refuted-broker-oppose",
        "refuted-broker-expose",
        "refuted-filed",
        "refuted-other",
        "rival-plan-not-standing",
        "rival-seat-ward-other",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for conf in [
        ConfidenceDto::OneSays,
        ConfidenceDto::PeopleAgree,
        ConfidenceDto::Seen,
    ] {
        keys.push(conf.key());
    }
    keys.extend(c.power_shapes.iter().map(|d| d.name_key.clone()));
    let missing: Vec<&String> = keys.iter().filter(|x| !has(x)).collect();
    assert!(missing.is_empty(), "missing Fluent keys: {missing:?}");
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/components/fixtures/pocket")
}

/// The fixtures the web reads (`Beliefs.test.tsx`): a town whose who runs
/// things has a belief two people agree on, a claim one person makes, and
/// one shown wrong; the rival's plans with two claims; and gossip about a
/// person the player knows.
#[test]
fn fixtures_are_belief_views_the_engine_made() {
    let c = content();
    let World {
        mut e,
        truth,
        wrong,
        other_wrong,
        speakers: [a, b, d],
    } = world_where(&c, |e| rival_seat(e).is_some());
    let home = town(&e);
    let s = Subject::Broker { town: home };
    for (who, v) in [
        (a, ClaimValue::Person { person: wrong }),
        (b, ClaimValue::Person { person: truth }),
        (d, ClaimValue::Person { person: truth }),
        (
            a,
            ClaimValue::Person {
                person: other_wrong,
            },
        ),
    ] {
        claim(&mut e, &s, Level::Known, v, talk(who));
    }
    refute(
        &mut e,
        &s,
        &ClaimValue::Person {
            person: other_wrong,
        },
        "broker.lobby",
    );
    let r = Subject::RivalPlans { town: home };
    let post = rival_seat(&e).unwrap();
    claim(&mut e, &r, Level::Known, ClaimValue::NotStanding, talk(a));
    claim(
        &mut e,
        &r,
        Level::Known,
        ClaimValue::Stands { post },
        talk(b),
    );
    let p = Subject::Person { person: wrong };
    claim(
        &mut e,
        &p,
        Level::Known,
        ClaimValue::Gossip {
            fact: GossipFact::Owes { other: other_wrong },
        },
        talk(a),
    );
    claim(
        &mut e,
        &p,
        Level::Known,
        ClaimValue::Gossip {
            fact: GossipFact::Hides,
        },
        talk(b),
    );
    let files: Vec<(&str, serde_json::Value)> = vec![
        (
            "town-beliefs.json",
            serde_json::to_value(town_places_view(&e).unwrap()).unwrap(),
        ),
        (
            "notebook-beliefs.json",
            serde_json::to_value(notebook_view(&e).unwrap()).unwrap(),
        ),
        (
            "people-beliefs.json",
            serde_json::to_value(people_view(&e).unwrap()).unwrap(),
        ),
    ];
    let dir = fixture_dir();
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        std::fs::create_dir_all(&dir).unwrap();
        for (file, v) in &files {
            let mut text = serde_json::to_string_pretty(v).unwrap();
            text.push('\n');
            std::fs::write(dir.join(file), text).unwrap();
        }
    }
    let read = |file: &str| -> String {
        std::fs::read_to_string(dir.join(file)).unwrap_or_else(|_| {
            panic!("{file} is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test beliefs fixtures")
        })
    };
    let stale = "the fixture no longer reads as the view: write the fixtures again";
    let town: TownPlacesView = serde_json::from_str(&read("town-beliefs.json")).expect(stale);
    let _: NotebookView = serde_json::from_str(&read("notebook-beliefs.json")).expect(stale);
    let people: PeopleView = serde_json::from_str(&read("people-beliefs.json")).expect(stale);
    let power = town.character.unwrap().power.unwrap();
    assert!(power.belief.disagree);
    assert!(power.belief.claims.iter().any(|c| c.refuted.is_some()));
    assert_eq!(power.confidence, Some(ConfidenceDto::PeopleAgree));
    assert!(people.rows.iter().any(|r| r.id == wrong.0));
}
