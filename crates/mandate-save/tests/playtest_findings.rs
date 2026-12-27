//! What the simulated playthrough of 2026-12-26 found, as rules that stay
//! kept (DEC-122):
//!
//! - an offer of something else is never put forward against a question on a
//!   worry, and a bill or a law of the player's own is theirs to mention;
//! - a scene's line is worded once: what the choice shows is what is said;
//! - the rival opens as a rival, and has a case of their own to make;
//! - a colleague who has voted has no more say, and members talk each other
//!   round only so far;
//! - a skip stops once for an ask the player had been given, never for one
//!   that came since;
//! - the day played is never past an election still to be counted;
//! - a later meeting asks something else, or words it another way.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::ContentBundle;
use mandate_content::exchange::{MoveKind, SourceKind};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::arcs::exchange::verbs::SceneVerb;
use mandate_sim::arcs::exchange::{self, ExchangeAct, Phase, SceneView};
use mandate_sim::characters::{calendar, routines};
use mandate_sim::policy::{self, PolicyStatus};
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

/// The first campaign's debate, begun: the engine, the run and the beat.
fn debate(seed: u64) -> (Engine, u32, String) {
    let mut e = generate(
        &WorldConfig::new(seed, WorldSize::Small),
        mandate_testkit::only(&["arc.rival"]),
    )
    .unwrap();
    for _ in 0..60 {
        if let Some((run, beat, hall)) = exchange::view::open_scenes(e.state(), e.content())
            .into_iter()
            .next()
        {
            let (run, beat) = (run.0, beat.key());
            e.apply(Command::Player(PlayerCommand::Go {
                location: hall,
                then: Some(Box::new(PlayerCommand::Exchange {
                    run,
                    beat: beat.clone(),
                    act: ExchangeAct::Begin,
                })),
            }))
            .unwrap();
            return (e, run, beat);
        }
        e.apply(Command::EndTurn).unwrap();
    }
    panic!("seed {seed}: no debate");
}

fn view(e: &Engine, run: u32, beat: &str) -> SceneView {
    exchange::view(e.state(), e.content(), run, beat).unwrap()
}

fn say(e: &mut Engine, run: u32, beat: &str, option: &str) {
    e.apply(Command::Player(PlayerCommand::Exchange {
        run,
        beat: beat.into(),
        act: ExchangeAct::Say {
            option: option.into(),
        },
    }))
    .unwrap_or_else(|x| panic!("say {option}: {x}"));
}

/// Hold a town hall meeting and answer it with the first line: the key of
/// what was asked, and in which wording.
fn town_hall(e: &mut Engine) -> (String, u8) {
    let m = e.state().player.as_ref().unwrap().home();
    let hood = e.state().world.hoods_of(m).next().unwrap() as u32;
    let verb = SceneVerb::TownHall {
        neighborhood: hood,
        policy: None,
    };
    let at =
        mandate_sim::places::best_for(e.state(), e.content(), verb.key().key(), false, verb.hood())
            .unwrap();
    let out = e
        .apply(Command::Player(PlayerCommand::Go {
            location: at,
            then: Some(Box::new(PlayerCommand::Scene { verb })),
        }))
        .unwrap();
    let r = out.result.unwrap();
    let (run, beat) = (r.created.unwrap(), r.args["beat"].clone());
    let v = view(e, run, &beat);
    let first = v.options[0].id.clone();
    say(e, run, &beat, &first);
    let p = e.state().arcs.scenes.last().unwrap().played.last().unwrap();
    let q = &p.rounds[0].prompt;
    (q.attack.key(), q.variant)
}

// --- Finding 5: the subject, and the player's own work ----------------------------------

#[test]
fn a_promise_about_something_else_is_no_answer() {
    let c = content();
    let mut promises = 0;
    for seed in SEEDS {
        let (mut e, run, beat) = debate(seed);
        for _ in 0..4 {
            let v = view(&e, run, &beat);
            if v.phase != Phase::UnderWay {
                break;
            }
            let xs = e.state().arcs.run(mandate_sim::arcs::ArcId(run)).unwrap();
            let topic = xs
                .exchange
                .as_ref()
                .and_then(|x| x.prompt.as_ref())
                .and_then(|p| p.attack.subject.concern.clone());
            for o in v.options.iter().filter(|o| o.kind == MoveKind::Promise) {
                promises += 1;
                let id = o.id.split_once(':').unwrap().1;
                let about = c.promise(id).and_then(|p| p.answers.about());
                if let (Some(topic), Some(about)) = (&topic, about) {
                    assert_eq!(about, topic, "seed {seed}: {} on {topic}", o.id);
                }
            }
            say(&mut e, run, &beat, &v.options[0].id.clone());
        }
    }
    assert!(promises > 0, "no promise was offered in any debate");
}

#[test]
fn the_players_own_bill_and_new_law_can_be_spoken_of() {
    // A round about a worry that a standard measure answers: a bill of the
    // player's on it is theirs to mention.
    let on_a_worry = |seed: u64| {
        let (mut e, run, beat) = debate(seed);
        let c = e.content_arc();
        let p = c
            .exchange
            .resolved(mandate_content::TierKey::Local, &Default::default());
        while view(&e, run, &beat).phase == Phase::UnderWay {
            let topic = e
                .state()
                .arcs
                .run(mandate_sim::arcs::ArcId(run))
                .and_then(|r| r.exchange.as_ref())
                .and_then(|x| x.prompt.as_ref())
                .and_then(|p| p.attack.subject.concern.clone());
            let on = |t: &&mandate_content::PolicyTemplate| {
                let worry = mandate_sim::arcs::exchange::attacks::worry_of_template(
                    &c,
                    &p,
                    t,
                    topic.as_deref(),
                );
                !t.retired
                    && t.tier == mandate_content::TierKey::Local
                    && topic.is_some()
                    && worry == topic
            };
            if let Some(t) = c.policies.values().find(on) {
                return Some((e, run, beat, t.id.clone()));
            }
            let first = view(&e, run, &beat).options[0].id.clone();
            say(&mut e, run, &beat, &first);
        }
        None
    };
    let (mut e, run, beat, template) = SEEDS
        .into_iter()
        .find_map(on_a_worry)
        .expect("a round a measure answers");
    let me = e.state().player.as_ref().unwrap().politician;
    let date = e.state().calendar.date;
    let id = e.state().policy.instances.len() as u32;
    let mut with = |status: PolicyStatus| {
        e.setup(|s| {
            s.policy.instances.truncate(id as usize);
            let mut i = s.policy.instances[0].clone();
            i.id = policy::PolicyInstanceId(id);
            i.template = template.clone();
            i.family = None;
            i.params = Default::default();
            i.sponsor = Some(me);
            i.status = status;
            i.introduced_on = Some(date);
            i.enacted_on = (status == PolicyStatus::Enacted).then_some(date);
            i.ledger = Default::default();
            s.policy.instances.push(i);
        });
        view(&e, run, &beat)
            .options
            .iter()
            .map(|o| o.id.clone())
            .collect::<Vec<_>>()
    };
    let bill = with(PolicyStatus::UnderConsideration);
    assert!(bill.contains(&format!("record:bill.{id}")), "{bill:?}");
    let law = with(PolicyStatus::Enacted);
    assert!(law.contains(&format!("record:new.{id}")), "{law:?}");
    // Neither is offered as something to bring in: it is there already.
    for o in bill.iter().chain(&law) {
        assert_ne!(o, &format!("act:{template}"), "offered again");
    }
}

// --- Finding 6: the words on the choice are the words said -------------------------------

#[test]
fn what_the_choice_shows_is_what_is_said() {
    for seed in SEEDS {
        let (mut e, run, beat) = debate(seed);
        for i in 0..4 {
            let v = view(&e, run, &beat);
            if v.phase != Phase::UnderWay {
                break;
            }
            let o = v.options[i % v.options.len()].clone();
            say(&mut e, run, &beat, &o.id);
            let r = e.state().arcs.run(mandate_sim::arcs::ArcId(run)).unwrap();
            let last = r
                .exchange
                .as_ref()
                .map(|x| x.rounds.last())
                .unwrap_or_else(|| r.played.last().and_then(|p| p.rounds.last()))
                .unwrap();
            assert_eq!(last.option, o.id);
            assert!(
                o.say_key.ends_with(&format!("-{}", last.variant)),
                "seed {seed}: shown {} but said wording {}",
                o.say_key,
                last.variant
            );
        }
    }
}

// --- Finding 4: the rival ---------------------------------------------------------------

#[test]
fn the_rival_opens_as_a_rival_and_argues_for_themselves() {
    let mut cases = 0;
    for seed in SEEDS {
        let (e, run, beat) = debate(seed);
        let st = e.state();
        let me = st.player.as_ref().unwrap().politician;
        let r = st.arcs.run(mandate_sim::arcs::ArcId(run)).unwrap();
        let rival = r.person("rival").unwrap();
        let g = mandate_sim::talk::greeting(st, e.content(), rival).expect("a greeting");
        assert!(g.key.contains("-opponent-"), "seed {seed}: {}", g.key);
        // Nobody else is met as an opponent.
        let race = st
            .politics
            .elections
            .races
            .iter()
            .find(|r| r.candidates.iter().any(|c| c.politician == me))
            .unwrap();
        for p in st
            .politics
            .politicians
            .iter()
            .filter(|p| p.id != me && !race.candidates.iter().any(|c| c.politician == p.id))
        {
            if let Some(g) = mandate_sim::talk::greeting(st, e.content(), p.character) {
                assert!(!g.key.contains("-opponent-now"), "{}", g.key);
            }
        }
        let mut e = e;
        for _ in 0..4 {
            let v = view(&e, run, &beat);
            if v.phase != Phase::UnderWay {
                break;
            }
            let source = v.prompt.as_ref().unwrap().source;
            cases += u32::from(matches!(
                source,
                SourceKind::TheirRecord | SourceKind::TheirStand
            ));
            say(&mut e, run, &beat, &v.options[0].id.clone());
        }
    }
    assert!(cases > 0, "no rival made a case of their own in any debate");
}

// --- Finding 9: a council vote ------------------------------------------------------------

#[test]
fn a_line_holds_only_as_far_as_there_is_someone_to_hold_it_against() {
    use mandate_sim::politics::party_line::cohesion;
    let c = content();
    let k = &c.politics.party_line;
    assert!(k.unopposed < 1.0, "a party alone divides on the bill");
    assert_eq!(cohesion(k, 0.0), k.unopposed);
    assert_eq!(cohesion(k, k.opposed_at), 1.0);
    assert_eq!(cohesion(k, 1.0), 1.0);
    // Never looser for a stronger opposition.
    let steps: Vec<f64> = (0..=20).map(|n| cohesion(k, f64::from(n) / 20.0)).collect();
    assert!(steps.windows(2).all(|w| w[0] <= w[1]), "{steps:?}");
}

#[test]
fn a_member_who_has_voted_has_no_more_say() {
    let e = game(7);
    let c = e
        .content()
        .constitutions
        .get(&e.state().meta.constitution)
        .unwrap();
    let pol = &e.state().politics;
    let home = mandate_testkit::town(&e);
    let mut i = e.state().policy.instances[0].clone();
    i.jurisdiction = home.raw();
    i.tier = mandate_content::TierKey::Local;
    i.status = PolicyStatus::UnderConsideration;
    let stages = &c
        .tier(i.tier)
        .and_then(|t| t.procedure("ordinance"))
        .unwrap()
        .stages;
    let member = *mandate_sim::politics::legislature_of(pol, c, home)
        .iter()
        .find(|m| mandate_sim::politics::executive_of(pol, c, home) != Some(**m))
        .unwrap();
    let last_vote = stages
        .iter()
        .rposition(|s| matches!(s, mandate_content::StageDef::Vote { .. }))
        .unwrap();
    for n in 0..stages.len() {
        i.stage = n as _;
        let ahead = n <= last_vote;
        assert_eq!(policy::vote_ahead(c, &i), ahead, "stage {n}");
        assert_eq!(policy::has_say(c, pol, member, &i), ahead, "stage {n}");
    }
    i.stage = 0;
    i.status = PolicyStatus::Draft;
    assert!(!policy::vote_ahead(c, &i), "not before the body yet");
    assert!(!policy::has_say(c, pol, member, &i));
}

/// The council is not talked into one mind before the vote: members sway a
/// colleague only so far, and the power broker leans on them over
/// a bill once, whoever asks (six members in turn had them do it).
#[test]
fn a_member_is_leaned_on_only_so_far() {
    let c = content();
    // What there is to add up: the members' own pitches, the broker's word,
    // and a favor the player's side calls in.
    let most = c.npc.lobby_heard + c.characters.broker.lobby_sway + c.actions.lobby.trade_gain;
    let mut leaned = 0;
    for seed in SEEDS {
        let mut e = game(seed);
        for _ in 0..24 {
            e.apply(Command::EndTurn).unwrap();
        }
        let st = e.state();
        let me = st.player.as_ref().map(|p| p.politician.0);
        for ((who, bill), s) in st.politics.sway.iter().filter(|(k, _)| Some(k.0) != me) {
            leaned += u32::from(f64::from(s.abs()) > c.npc.lobby_heard + 1e-6);
            assert!(
                f64::from(s.abs()) <= most + 1e-6,
                "seed {seed}: {who} swayed {s} on {bill}"
            );
        }
    }
    assert!(leaned > 0, "the broker leaned on nobody");
}

// --- The day played, the later meeting --------------------------------------------

#[test]
fn the_day_played_is_never_past_an_election_to_come() {
    let mut on_election_turns = 0;
    for seed in SEEDS {
        let mut e = game(seed);
        for _ in 0..56 {
            let st = e.state();
            let span = calendar::Span::now(st, e.content());
            if let Some(d) = mandate_sim::player::next_election(st)
                && span.contains(d)
                && d > span.start
            {
                on_election_turns += 1;
                assert!(
                    st.calendar.day < d,
                    "seed {seed}: the day played {:?}, the vote {d:?}",
                    st.calendar.day
                );
                assert!(span.contains(st.calendar.day));
            }
            e.apply(Command::EndTurn).unwrap();
        }
    }
    assert!(on_election_turns > 0, "no turn held an election");
}

#[test]
fn a_part_of_the_day_says_how_far_off_it_is() {
    use mandate_content::routines::DayPart;
    let mut e = game(1);
    let cap = u32::from(e.state().player.as_ref().unwrap().slot_cap());
    assert_eq!(cap, 3, "a rested player's day");
    for used in 0..=cap {
        e.setup(|s| s.player.as_mut().unwrap().slots_used = used as u8);
        let now = routines::day_part(e.state());
        assert_eq!(routines::slots_until(e.state(), now), Some(0));
        let evening = routines::slots_until(e.state(), DayPart::Evening);
        assert_eq!(evening, 2u32.checked_sub(used), "with {used} spent");
    }
}

#[test]
fn a_later_meeting_asks_something_else_or_in_other_words() {
    for seed in SEEDS {
        let mut e = game(seed);
        let mut asked: Vec<(String, u8)> = Vec::new();
        for _ in 0..3 {
            asked.push(town_hall(&mut e));
            e.apply(Command::EndTurn).unwrap();
        }
        for (i, a) in asked.iter().enumerate() {
            assert!(
                !asked[..i].contains(a),
                "seed {seed}: the same question in the same words: {asked:?}"
            );
        }
        assert_ne!(asked[0].0, asked[1].0, "seed {seed}: {asked:?}");
    }
}
