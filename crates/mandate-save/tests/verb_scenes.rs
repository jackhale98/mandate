//! Interviews and speeches as exchange scenes (EXCHANGE_SCENES §17;
//! BEING_THERE §2): the press interview, the town hall meeting and a
//! campaign speech open a scene as the verb's result.
//!
//! - the verb keeps its slot, health and place; the scene is under way at
//!   once, and the same commands give the same world twice;
//! - the interview is two rounds across a desk, the paper's readers its
//!   room, and every line but `pass` carries the press's slip, shown on the
//!   line (shown = rolled);
//! - a line is on the round's topic: a line about another worry is not
//!   offered against a prompt that has one;
//! - the record speaks: a vote cast the way the room leans is a line;
//! - the press's conversation offers the interview, which opens the scene;
//! - a scene left unplayed is forfeited at the day's end (lost: it was
//!   begun), and few are kept;
//! - the answers differ (§17.3): at least three kinds a round, no two
//!   labels that read alike, one doorstep at most and no neighborhood named
//!   twice, before and after the player has heard the town out; and their
//!   odds come from state (the player's word, the questioner's skill).
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::ContentBundle;
use mandate_content::exchange::{Layout, MoveKind, Outcome, SourceKind};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::arcs::exchange::verbs::SceneVerb;
use mandate_sim::arcs::exchange::{self, ExchangeAct, Phase, SceneView};
use mandate_sim::places::{self, Location};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::sync::{Arc, OnceLock};

const SEEDS: [u64; 4] = [1, 2, 7, 31];

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| Arc::new(mandate_testkit::pack())).clone()
}

fn game(seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), content()).unwrap()
}

fn fork(e: &Engine) -> Engine {
    Engine::from_state(e.state().clone(), content()).unwrap()
}

/// A neighborhood of the player's home town.
fn hood(e: &Engine) -> u32 {
    let st = e.state();
    let m = st.player.as_ref().unwrap().home();
    st.world.hoods_of(m).next().unwrap() as u32
}

/// Where the verb is done, nearest first.
fn place_for(e: &Engine, verb: &SceneVerb) -> Location {
    let key = verb.key().key();
    places::best_for(e.state(), e.content(), key, false, verb.hood())
        .unwrap_or_else(|| panic!("nowhere to do `{key}`"))
}

/// Do the verb where it is done: the scene's run and beat.
fn open(e: &mut Engine, verb: SceneVerb) -> (u32, String) {
    let at = place_for(e, &verb);
    let out = e
        .apply(Command::Player(PlayerCommand::Go {
            location: at,
            then: Some(Box::new(PlayerCommand::Scene { verb })),
        }))
        .unwrap_or_else(|x| panic!("the verb: {x}"));
    let r = out.result.unwrap();
    assert!(r.outcome_key.ends_with("-open"), "{}", r.outcome_key);
    let run: u32 = r.args["run"].parse().unwrap();
    assert_eq!(r.created, Some(run));
    (run, r.args["beat"].clone())
}

fn view(e: &Engine, s: &(u32, String)) -> SceneView {
    exchange::view(e.state(), e.content(), s.0, &s.1).unwrap()
}

fn say(e: &mut Engine, s: &(u32, String), option: &str) {
    e.apply(Command::Player(PlayerCommand::Exchange {
        run: s.0,
        beat: s.1.clone(),
        act: ExchangeAct::Say {
            option: option.to_string(),
        },
    }))
    .unwrap_or_else(|x| panic!("say {option}: {x}"));
}

/// Play to the end, the first line each round.
fn play(e: &mut Engine, s: &(u32, String)) -> Vec<String> {
    let mut said = Vec::new();
    for _ in 0..6 {
        let v = view(e, s);
        if v.phase != Phase::UnderWay {
            break;
        }
        let o = v.options[0].id.clone();
        say(e, s, &o);
        said.push(o);
    }
    said
}

fn arg<'a>(args: &'a [(String, String)], k: &str) -> Option<&'a str> {
    args.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str())
}

#[test]
fn an_interview_keeps_the_verbs_time_and_place_and_plays_the_same_twice() {
    for seed in SEEDS {
        let mut a = game(seed);
        let mut b = fork(&a);
        let slots = a.state().player.as_ref().unwrap().slots_left();
        let cost = a.content().tuning.action_cost("press");
        let s = open(
            &mut a,
            SceneVerb::Interview {
                with: None,
                policy: None,
            },
        );
        let pl = a.state().player.as_ref().unwrap();
        assert_eq!(pl.slots_left(), slots - cost.slots, "the verb's slot");
        assert_eq!(
            Some(pl.location),
            Some(place_for(
                &b,
                &SceneVerb::Interview {
                    with: None,
                    policy: None
                }
            ))
        );
        let v = view(&a, &s);
        assert_eq!(v.layout, Layout::Interview);
        assert_eq!(v.rounds, 2);
        assert_eq!(v.phase, Phase::UnderWay, "begun at once");
        assert_eq!(v.prompt.as_ref().unwrap().source, SourceKind::TheMatter);
        assert!(v.other.is_some(), "someone across the desk");
        let said = play(&mut a, &s);
        assert_eq!(said.len(), 2, "two rounds");
        let done = view(&a, &s);
        assert_eq!(done.phase, Phase::Done);
        assert_ne!(done.result.as_ref().unwrap().outcome, Outcome::Absent);
        // The same commands, the same world.
        let t = open(
            &mut b,
            SceneVerb::Interview {
                with: None,
                policy: None,
            },
        );
        assert_eq!(s, t);
        for o in &said {
            say(&mut b, &t, o);
        }
        assert_eq!(a.state_hash(), b.state_hash(), "seed {seed}");
        // The paper's account follows: a story of how it went.
        for _ in 0..2 {
            a.apply(Command::EndTurn).unwrap();
            b.apply(Command::EndTurn).unwrap();
        }
        assert_eq!(a.state_hash(), b.state_hash(), "seed {seed}");
    }
}

#[test]
fn every_interview_line_but_pass_shows_the_slip_it_rolls() {
    for seed in SEEDS {
        let mut e = game(seed);
        let risk = mandate_sim::actions::press_gaffe_risk(e.state(), e.content());
        let s = open(
            &mut e,
            SceneVerb::Interview {
                with: None,
                policy: None,
            },
        );
        let v = view(&e, &s);
        assert!(!v.options.is_empty());
        for o in &v.options {
            let slip = o.notes.iter().find(|n| n.key == "exchange-risk-slip");
            if o.kind == MoveKind::Pass {
                assert!(slip.is_none(), "pass cannot slip");
                continue;
            }
            let pct = arg(&slip.expect("the slip is shown").args, "pct").unwrap();
            assert_eq!(pct, format!("{}", (risk * 100.0).round() as i64));
            assert!(
                o.chance <= 1.0 - risk + 1e-9,
                "{}: {} > {}",
                o.id,
                o.chance,
                1.0 - risk
            );
        }
    }
}

#[test]
fn a_line_is_on_the_rounds_topic() {
    for seed in SEEDS {
        let mut e = game(seed);
        let h = hood(&e);
        let s = open(
            &mut e,
            SceneVerb::TownHall {
                neighborhood: h,
                policy: None,
            },
        );
        let v = view(&e, &s);
        assert_eq!(v.layout, Layout::Crowd);
        let p = v.prompt.as_ref().unwrap();
        let Some(worry) = arg(&p.args, "worry_key") else {
            continue;
        };
        for o in &v.options {
            if let Some(w) = arg(&o.args, "worry_key")
                && !w.is_empty()
                && o.kind == MoveKind::Heard
            {
                assert_eq!(w, worry, "seed {seed}: `{}` answers another worry", o.id);
            }
        }
    }
}

#[test]
fn a_vote_cast_the_way_the_room_leans_is_a_line() {
    let mut found = 0;
    for seed in SEEDS {
        for side in [1i8, -1] {
            let e = game(seed);
            let mut st = e.state().clone();
            let me = st.player.as_ref().unwrap().politician;
            let home = st.player.as_ref().unwrap().home();
            let bills: Vec<u32> = st.policy.in_municipality(home.0).map(|p| p.id.0).collect();
            for b in bills {
                st.politics.declared_votes.insert((me.0, b), side);
            }
            let mut e = Engine::from_state(st, content()).unwrap();
            let h = hood(&e);
            let s = open(
                &mut e,
                SceneVerb::TownHall {
                    neighborhood: h,
                    policy: None,
                },
            );
            let v = view(&e, &s);
            found += v
                .options
                .iter()
                .filter(|o| o.kind == MoveKind::Record)
                .filter(|o| matches!(arg(&o.args, "record"), Some("vote_for" | "vote_against")))
                .count();
        }
    }
    assert!(found > 0, "no vote of the player's spoke in any room");
}

/// A law of the player's that has delivered speaks for itself (the
/// playtest of 2026-12-15: the record never spoke): when the room asks
/// about the worry it answers, its line is offered with what it did in its
/// own measure, and no prompt attacks it as a law still waiting to deliver.
#[test]
fn a_delivered_law_answers_with_its_effect() {
    let c = content();
    let mut found = 0;
    // Seed 3 for 2 (2026-12-16: once records weigh delivery, seed 2's room
    // asks about the environment, which no law's measure answers; in 3 it
    // asks about the cost of living). Seed 2 again from 2026-12-17: the
    // tuning pass (party loyalty capped) moved the worlds, and of 1, 3, 7
    // and 31 no room asks about a worry a law can answer; 2's does.
    for seed in [1, 2, 7, 31] {
        let mut e = game(seed);
        let st = e.state();
        let me = st.player.as_ref().unwrap().politician;
        let home = st.player.as_ref().unwrap().home();
        let date = st.calendar.date;
        // Not one the player's politician already put forward before play
        // began: that law, still to deliver, would answer to the same name.
        let own = |t: &str| {
            let mut laws = st.policy.instances.iter();
            laws.any(|p| p.sponsor == Some(me) && p.template == t)
        };
        let Some(mut law) = st
            .policy
            .in_municipality(home.0)
            .find(|p| !own(&p.template))
            .cloned()
        else {
            continue;
        };
        law.id = mandate_sim::policy::PolicyInstanceId(st.policy.instances.len() as u32);
        law.sponsor = Some(me);
        law.status = mandate_sim::policy::PolicyStatus::InEffect;
        law.enacted_on = Some(mandate_core::SimDate(date.0.saturating_sub(200)));
        law.progress = 1.0;
        let pid = law.id.0;
        let law_key = c
            .policies
            .get(&law.template)
            .map(|t| t.name_key.clone())
            .unwrap();
        let h = hood(&e);
        let s = open(
            &mut e,
            SceneVerb::TownHall {
                neighborhood: h,
                policy: None,
            },
        );
        for _ in 0..3 {
            let v = view(&e, &s);
            if v.phase != Phase::UnderWay {
                break;
            }
            // The law has delivered on the worry the room asks about: its
            // measure, in full (a prefix's reading named in full).
            let worry = v.prompt.as_ref().and_then(|pr| arg(&pr.args, "worry_key"));
            let reading = c
                .concerns
                .iter()
                .find(|x| Some(x.talk_key.as_deref().unwrap_or(&x.name_key)) == worry)
                .and_then(|x| c.exchange.worries.iter().find(|w| w.concern == x.id))
                .and_then(|w| w.readings.first())
                .map(|r| r.key.clone());
            // A prefix's reading (`jobs_added_`) sums the ledger's keys under
            // it (`jobs_added_retail`, as the impact writes them) and is named
            // without its `_` (2026-12-16: the ledger was written under the
            // bare name, which no prefix reads, and owner decisions 1, 2 and 5
            // moved seed 2's room onto jobs, a prefix's worry).
            let ledger_key = reading.as_ref().map(|k| {
                if k.ends_with('_') {
                    format!("{k}retail")
                } else {
                    k.clone()
                }
            });
            let reading = reading.map(|k| k.trim_end_matches('_').to_string());
            if let (Some(_), Some(key)) = (&reading, &ledger_key) {
                let mut l = law.clone();
                l.ledger = [(key.clone(), 1.0e6)].into_iter().collect();
                e.setup(|st| {
                    st.policy.instances.retain(|i| i.id.0 != pid);
                    st.policy.instances.push(l);
                });
            }
            let v = view(&e, &s);
            // No prompt says this law has not delivered.
            if let Some(pr) = &v.prompt {
                assert!(
                    !(pr.key.contains("failed_law")
                        && arg(&pr.args, "law_key") == Some(law_key.as_str())),
                    "seed {seed}: `{}` attacks a law that delivered",
                    pr.key
                );
            }
            if let Some(reading) = &reading {
                let line = v
                    .options
                    .iter()
                    .find(|o| o.id == format!("record:law.{pid}"))
                    .unwrap_or_else(|| {
                        panic!("seed {seed}: the law that answers `{reading}` is not offered")
                    });
                assert_eq!(line.kind, MoveKind::Record);
                assert_eq!(
                    arg(&line.args, "effect"),
                    Some(reading.as_str()),
                    "seed {seed}"
                );
                assert!(
                    line.notes
                        .iter()
                        .any(|n| n.key == "exchange-note-record-effect")
                );
                found += 1;
            }
            let o = v.options[0].id.clone();
            say(&mut e, &s, &o);
        }
    }
    assert!(found > 0, "no room asked about a worry a law can answer");
}

/// The player's record answers a question about the streets (2026-12-22):
/// their street repairs law, passed and run for a year by the game itself,
/// is a line where a room asks about roads and upkeep, with the share of
/// the repairs it pays for, and no question calls it a law still to deliver.
#[test]
fn a_repairs_law_answers_a_question_about_upkeep() {
    let c = content();
    let upkeep = c
        .concerns
        .iter()
        .position(|x| x.id == "concern.upkeep")
        .unwrap();
    let asks = c.concerns[upkeep].talk_key.clone().unwrap();
    let mut answered = 0;
    for seed in SEEDS {
        let mut e = game(seed);
        let home = e.state().player.as_ref().unwrap().home();
        let me = e.state().player.as_ref().unwrap().politician;
        let pid = e.state().policy.instances.len();
        e.setup(|st| {
            let t = &c.policies["policy.street_repairs"];
            let mut p = mandate_sim::policy::probe(t, home.0, &Default::default());
            p.id = st.policy.ids.alloc();
            p.sponsor = Some(me);
            p.status = mandate_sim::policy::PolicyStatus::Enacted;
            p.introduced_on = Some(st.calendar.date);
            p.enacted_on = Some(st.calendar.date);
            st.policy.instances.push(p);
        });
        e.apply(Command::AdvanceDays { days: 420 }).unwrap();
        let law = &e.state().policy.instances[pid];
        let paid = law.ledger.get("repairs_added_pct").copied();
        if paid.unwrap_or(0.0) < 1.0 || e.state().player.is_none() {
            continue; // the town could not fund it
        }
        // The streets are what the room minds most.
        e.setup(|st| {
            for h in st.population.hood_concerns.iter_mut() {
                for (i, l) in h.levels.iter_mut().enumerate() {
                    *l = if i == upkeep { 0.9 } else { *l * 0.2 };
                }
            }
        });
        let h = hood(&e);
        let s = open(
            &mut e,
            SceneVerb::TownHall {
                neighborhood: h,
                policy: None,
            },
        );
        for _ in 0..3 {
            let v = view(&e, &s);
            if v.phase != Phase::UnderWay {
                break;
            }
            let pr = v.prompt.as_ref().unwrap();
            assert!(
                !(pr.key.contains("failed_law")
                    && arg(&pr.args, "law_key") == Some("policy-street-repairs")),
                "seed {seed}: `{}`",
                pr.key
            );
            if arg(&pr.args, "worry_key") == Some(asks.as_str()) {
                let line = v
                    .options
                    .iter()
                    .find(|o| o.id == format!("record:law.{pid}"))
                    .unwrap_or_else(|| panic!("seed {seed}: the repairs law is not offered"));
                assert_eq!(arg(&line.args, "effect"), Some("repairs_added_pct"));
                answered += 1;
            }
            let o = v.options[0].id.clone();
            say(&mut e, &s, &o);
        }
    }
    assert!(answered > 0, "no room asked about the streets");
}

#[test]
fn the_press_conversation_offers_the_interview_and_it_opens_the_scene() {
    use mandate_sim::actions::verbs::{self, Verb};
    for seed in SEEDS {
        let mut e = game(seed);
        let at = verbs::places_for(e.state(), e.content(), "press", false)[0];
        e.apply(Command::Player(PlayerCommand::MoveTo { location: at }))
            .unwrap();
        let Some(person) = verbs::partner_at(e.state(), e.content(), Verb::Press, at) else {
            continue;
        };
        let choices = mandate_sim::talk::hooks::offered(e.state(), e.content(), person);
        let id = verbs::interview_choice(None);
        assert!(
            choices.iter().any(|c| c.id == id),
            "seed {seed}: no interview offered"
        );
        assert!(
            !verbs::listed("choice.press.general"),
            "the statement is not listed"
        );
        let out = e
            .apply(Command::Player(PlayerCommand::Talk {
                to: mandate_sim::talk::TalkTarget::Person { person },
                topic: id,
                about: None,
                late_night: false,
            }))
            .unwrap();
        let r = out.result.unwrap();
        assert_eq!(r.outcome_key, "exchange-interview-open");
        let run: u32 = r.args["run"].parse().unwrap();
        let v = view(&e, &(run, r.args["beat"].clone()));
        assert_eq!(
            v.other,
            Some(person),
            "across the desk from whom it was had with"
        );
    }
}

#[test]
fn a_scene_left_unplayed_is_forfeited_and_few_are_kept() {
    let mut e = game(7);
    let first = open(
        &mut e,
        SceneVerb::Interview {
            with: None,
            policy: None,
        },
    );
    e.apply(Command::EndTurn).unwrap();
    let v = view(&e, &first);
    assert_eq!(v.phase, Phase::Done);
    // Begun and walked out of: the rounds left are forfeited (§5.4).
    assert_eq!(v.result.unwrap().outcome, Outcome::Lost);
    for _ in 0..10 {
        open(
            &mut e,
            SceneVerb::Interview {
                with: None,
                policy: None,
            },
        );
        e.apply(Command::EndTurn).unwrap();
    }
    let kept = e.state().arcs.scenes.len();
    assert!(kept <= mandate_sim::arcs::SCENES_KEPT, "{kept} kept");
    assert!(e.state().arcs.scenes.iter().all(|r| r.exchange.is_none()));
}

/// What a label reads: its key and the values of the arguments its English
/// message uses (`$x` from `x` or `x_key`). Two lines that read alike give
/// the same text.
fn label_text(en: &str, o: &exchange::OptionView) -> String {
    let mut s = o.label_key.clone();
    for var in mandate_content::asks::message_vars(en, &o.label_key) {
        let val = arg(&o.args, &var)
            .or_else(|| arg(&o.args, &format!("{var}_key")))
            .unwrap_or("");
        s.push_str(&format!("|{var}={val}"));
    }
    s
}

/// The player has heard the whole town out, each neighborhood at its own
/// depth: the playtest's interview, where every line was a doorstep.
fn heard_the_town(e: &mut Engine) {
    use mandate_content::knowledge::Level;
    use mandate_sim::player::knowledge::{Source, Subject};
    e.setup(|st| {
        let on = st.calendar.date;
        let m = st.player.as_ref().unwrap().home();
        let hoods: Vec<usize> = st.world.hoods_of(m).collect();
        let pl = st.player.as_mut().unwrap();
        for (i, h) in hoods.into_iter().enumerate() {
            let level = [Level::Heard, Level::Known, Level::Detailed][i % 3];
            pl.knowledge.learn(
                Subject::HoodConcerns {
                    hood: mandate_sim::world::NeighborhoodId(h as u32),
                },
                level,
                on,
                Source::LocalOption,
            );
        }
    });
}

/// One round's set reads as different answers.
fn varied(en: &str, v: &SceneView, at: &str) {
    let kinds: std::collections::BTreeSet<MoveKind> = v.options.iter().map(|o| o.kind).collect();
    let ids: Vec<&String> = v.options.iter().map(|o| &o.id).collect();
    assert!(kinds.len() >= 3, "{at}: {} kinds: {ids:?}", kinds.len());
    let mut texts: Vec<String> = v.options.iter().map(|o| label_text(en, o)).collect();
    let n = texts.len();
    texts.sort();
    texts.dedup();
    assert_eq!(texts.len(), n, "{at}: two labels read alike: {ids:?}");
    let heard = v
        .options
        .iter()
        .filter(|o| o.kind == MoveKind::Heard)
        .count();
    assert!(heard <= 1, "{at}: {heard} doorsteps: {ids:?}");
    let mut places: Vec<&str> = v
        .options
        .iter()
        .filter_map(|o| arg(&o.args, "group"))
        .filter(|g| !g.is_empty())
        .collect();
    let named = places.len();
    places.sort_unstable();
    places.dedup();
    assert_eq!(
        places.len(),
        named,
        "{at}: a neighborhood named twice: {ids:?}"
    );
}

#[test]
fn an_interview_offers_different_answers_that_read_differently() {
    let en = content().locale_text("en");
    let mut new_kinds = std::collections::BTreeSet::new();
    for seed in 1..=8u64 {
        for travelled in [false, true] {
            let mut e = game(seed);
            if travelled {
                heard_the_town(&mut e);
            }
            let s = open(
                &mut e,
                SceneVerb::Interview {
                    with: None,
                    policy: None,
                },
            );
            for round in 1..=2 {
                let v = view(&e, &s);
                assert_eq!(v.phase, Phase::UnderWay);
                let at = format!("seed {seed}, travelled {travelled}, round {round}");
                varied(&en, &v, &at);
                new_kinds.extend(v.options.iter().map(|o| o.kind).filter(|k| {
                    matches!(k, MoveKind::Stance | MoveKind::Figures | MoveKind::Pivot)
                }));
                // A line that is not the safe one, where there is one.
                let o = v
                    .options
                    .iter()
                    .find(|o| o.kind != MoveKind::Pass)
                    .unwrap_or(&v.options[0])
                    .id
                    .clone();
                say(&mut e, &s, &o);
            }
            // The town hall meeting, the same day: one question, the same
            // rules.
            let h = hood(&e);
            let t = open(
                &mut e,
                SceneVerb::TownHall {
                    neighborhood: h,
                    policy: None,
                },
            );
            let at = format!("seed {seed}, travelled {travelled}, town hall");
            varied(&en, &view(&e, &t), &at);
        }
    }
    assert_eq!(
        new_kinds.len(),
        3,
        "stance, figures and pivot: {new_kinds:?}"
    );
}

#[test]
fn an_answers_odds_come_from_state() {
    let interview = SceneVerb::Interview {
        with: None,
        policy: None,
    };
    // The player's word: a stance stands as far as their name for
    // integrity goes.
    let mut compared = 0;
    // Seeds 1 to 8 until need added to a police law's approval (2026-12-16,
    // owner decision 2) moved the worlds: none of them offers a stance as
    // play begins now; 9 and 12 do.
    for seed in 1..=12u64 {
        let chance = |integrity: f32| {
            let mut e = game(seed);
            e.setup(|st| {
                let me = st.player.as_ref().unwrap().politician;
                st.politics.get_mut(me).unwrap().integrity = integrity;
            });
            let s = open(&mut e, interview.clone());
            view(&e, &s)
                .options
                .iter()
                .find(|o| o.kind == MoveKind::Stance)
                .map(|o| o.chance)
        };
        if let (Some(hi), Some(lo)) = (chance(0.95), chance(0.05)) {
            assert!(hi > lo, "seed {seed}: {hi} <= {lo}");
            compared += 1;
        }
    }
    assert!(compared > 0, "no world offered a stance");
    // A deflection is caught as a dodge by a sharper questioner.
    // In the first world whose opening question can be turned.
    let turned = |e: &Engine, s: &(u32, String)| {
        view(e, s)
            .options
            .iter()
            .find(|o| o.kind == MoveKind::Pivot)
            .map(|o| o.chance)
    };
    let (e, s) = (1..=12u64)
        .find_map(|seed| {
            let mut e = game(seed);
            let s = open(&mut e, interview.clone());
            turned(&e, &s).is_some().then_some((e, s))
        })
        .expect("no world offered a deflection");
    let pivot = |e: &Engine| turned(e, &s).expect("a deflection");
    let reporter = view(&e, &s).other.unwrap();
    let mut sharp = fork(&e);
    let mut dull = fork(&e);
    for (eng, skill) in [(&mut sharp, 1.0f32), (&mut dull, 0.0)] {
        eng.setup(|st| {
            let c = st.politics.characters.get_mut(reporter).unwrap();
            c.intrigue = skill;
            if let Some(n) = c.named.as_mut() {
                n.oratory = skill;
            }
        });
    }
    assert!(
        pivot(&dull) > pivot(&sharp),
        "{} <= {}",
        pivot(&dull),
        pivot(&sharp)
    );
    // And across worlds, a set's odds are not one number.
    let spread = (1..=8u64).any(|seed| {
        let mut e = game(seed);
        let s = open(&mut e, interview.clone());
        let mut odds: Vec<i64> = view(&e, &s)
            .options
            .iter()
            .filter(|o| o.kind != MoveKind::Pass)
            .map(|o| (o.chance * 100.0).round() as i64)
            .collect();
        odds.sort_unstable();
        odds.dedup();
        odds.len() >= 2
    });
    assert!(spread, "every line at the same odds in every world");
}
