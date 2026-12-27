#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The negotiation table and the hearing (EXCHANGE_SCENES §2.4, §6.2,
//! §6.3, §10.3), on the harness:
//!
//! - a favour called in puts the creditor across a table: what they want
//!   is the bill they called it in on, read from live state; the offers
//!   wait on the table; a deal declares the vote with the vote's own
//!   command (a yes repays the debt) and sets the terms' marks; a player
//!   who offers nothing strikes no deal, declares nothing and still owes;
//! - the plant's second turn is a table at the works after the hall, held
//!   in the same chapter; its offers are read from the run (a law in force,
//!   the steward's short time) and a deal is relief on the plant's margin;
//! - a story about a player who holds a vote raises the hearing: the
//!   members are the heads and the count decides; the questioner's file
//!   is the story, the player's denial on the record, what the questioner
//!   holds beyond the story, and whether the body keeps its confidence;
//! - one hash twice: the same commands from the same state give the same
//!   state.

use mandate_content::exchange::{MoveKind, Outcome, SourceKind};
use mandate_sim::arcs::exchange::{self, ExchangeAct, Group, Phase, SceneView};
use mandate_sim::arcs::{ArcId, BeatRef};
use mandate_sim::places::Location;
use mandate_sim::{Command, Engine, actions::PlayerCommand};
use mandate_testkit::{self as kit, Kind, Policy, Scene, me, only, run_of, shock_plant, world};

const FAVOUR: &str = "arc.favour_debt";
const PLANT: &str = "arc.plant_closure";
const HEARING: &str = "arc.hearing";

/// A scene on offer for a run of `template`.
fn open(e: &Engine, template: &str) -> Option<(ArcId, BeatRef, Location)> {
    exchange::view::open_scenes(e.state(), e.content())
        .into_iter()
        .find(|(run, _, _)| {
            e.state()
                .arcs
                .run(*run)
                .is_some_and(|r| r.template == template)
        })
}

fn view(e: &Engine, run: ArcId, beat: &BeatRef) -> SceneView {
    exchange::view(e.state(), e.content(), run.0, &beat.key()).unwrap()
}

fn begin(e: &mut Engine, run: ArcId, beat: &BeatRef, at: Location) {
    e.apply(Command::Player(PlayerCommand::Go {
        location: at,
        then: Some(Box::new(PlayerCommand::Exchange {
            run: run.0,
            beat: beat.key(),
            act: ExchangeAct::Begin,
        })),
    }))
    .unwrap_or_else(|x| panic!("begin: {x}"));
}

/// Play a begun scene to its end: each round the first line `pick` names
/// among those shown, else `pass`. Returns the lines said.
fn play(
    e: &mut Engine,
    run: ArcId,
    beat: &BeatRef,
    pick: &dyn Fn(&SceneView) -> Option<String>,
) -> Vec<String> {
    let mut said = Vec::new();
    for _ in 0..8 {
        let v = view(e, run, beat);
        if v.phase != Phase::UnderWay {
            break;
        }
        let option = pick(&v)
            .or_else(|| {
                v.options
                    .iter()
                    .find(|o| o.kind == MoveKind::Pass)
                    .map(|o| o.id.clone())
            })
            .unwrap_or_else(|| v.options[0].id.clone());
        said.push(option.clone());
        e.apply(Command::Player(PlayerCommand::Exchange {
            run: run.0,
            beat: beat.key(),
            act: ExchangeAct::Say { option },
        }))
        .unwrap_or_else(|x| panic!("{x}"));
    }
    said
}

fn outcome(e: &Engine, run: ArcId, beat: &BeatRef) -> Outcome {
    e.state()
        .arcs
        .run(run)
        .and_then(|r| r.played.iter().rev().find(|p| p.beat == *beat))
        .map(|p| p.outcome)
        .expect("the scene ended")
}

/// The first offer shown of these ids, in order.
fn offer(ids: &'static [&'static str]) -> impl Fn(&SceneView) -> Option<String> {
    move |v| {
        ids.iter()
            .find_map(|id| v.options.iter().find(|o| o.id == format!("offer:{id}")))
            .map(|o| o.id.clone())
    }
}

fn fork(e: &Engine) -> Engine {
    Engine::from_state(e.state().clone(), e.content_arc()).unwrap()
}

fn my_politician(e: &Engine) -> mandate_sim::politics::PoliticianId {
    e.state().player.as_ref().unwrap().politician
}

// --- The favour's table ----------------------------------------------------------------

/// A world where the player owes a member of the body a favour, played
/// with no levers until the creditor calls it in: the creditor and the
/// table on offer.
struct Called {
    e: Engine,
    creditor: mandate_sim::characters::CharacterId,
    run: ArcId,
    beat: BeatRef,
    at: Location,
}

fn called(seed: u64) -> Option<Called> {
    let c = only(&[FAVOUR]);
    let mut e = world(&c, seed);
    let town = kit::home(&e);
    let date = e.state().calendar.date;
    let mine = me(&e);
    let creditor = e
        .state()
        .politics
        .politicians
        .iter()
        .find(|p| !p.is_player && p.municipality() == town.0 && p.role.post().is_some())
        .map(|p| p.character)?;
    e.setup(|st| {
        mandate_sim::characters::owe(&mut st.politics, mine, creditor, "favour-lab", None, date);
    });
    kit::until_stage(
        &mut e,
        FAVOUR,
        "called_in",
        Policy::new(Kind::Passive, Scene::Away),
        40,
    );
    if run_of(&e, FAVOUR).is_none_or(|r| r.stage != "called_in") {
        return None;
    }
    let (run, beat, at) = open(&e, FAVOUR)?;
    // The creditor is the one the arc tells: a player who already owed a
    // member a favour may see that one called in first (seed 1 since the
    // elections tuning pass, 2026-12-15).
    let creditor = e
        .state()
        .arcs
        .run(run)
        .and_then(|r| r.person("creditor"))
        .unwrap_or(creditor);
    Some(Called {
        e,
        creditor,
        run,
        beat,
        at,
    })
}

/// The bill the creditor called the favour in on.
fn called_bill(e: &Engine, creditor: mandate_sim::characters::CharacterId) -> Option<u32> {
    let mine = me(e);
    e.state()
        .politics
        .characters
        .favours
        .iter()
        .find(|f| f.debtor == mine && f.creditor == creditor)
        .and_then(|f| f.called)
}

#[test]
fn a_called_favour_is_negotiated_across_a_table_and_a_deal_declares_the_vote() {
    let (mut tables, mut deals) = (0, 0);
    for seed in 1..=12u64 {
        let Some(Called {
            e,
            creditor,
            run,
            beat,
            at,
        }) = called(seed)
        else {
            continue;
        };
        tables += 1;
        let bill = called_bill(&e, creditor).expect("the call names a bill");
        let mine = me(&e);
        let pol = my_politician(&e);
        let owed = mandate_sim::characters::favours_owed(&e.state().politics, mine, creditor);
        assert!(owed > 0);

        // Passive at the table: nothing offered, nothing agreed, nothing
        // declared, and the debt still stands.
        let mut passive = fork(&e);
        begin(&mut passive, run, &beat, at);
        let v = view(&passive, run, &beat);
        assert_eq!(v.layout, mandate_content::exchange::Layout::Table);
        let t = v.table.as_ref().expect("a table");
        assert_eq!(t.wants[0].0, "exchange-table-want-vote");
        assert!(t.offered.is_empty());
        assert!(
            t.args.iter().any(|(k, _)| k == "law_key"),
            "the bill is named"
        );
        assert_eq!(
            v.prompt.as_ref().map(|p| p.source),
            Some(SourceKind::Demand),
            "seed {seed}: round 1 is the demand"
        );
        // One person across it, starting from what they are owed.
        assert!(
            matches!(v.groups[..], [ref g] if matches!(g.group, Group::Person { id } if id == creditor))
        );
        // The vote is on offer, with its cost, and conditional.
        let vote = v
            .options
            .iter()
            .find(|o| o.id == "offer:vote")
            .expect("the vote can be put on the table");
        assert!(vote.answers, "an offer answers the demand");
        assert!(vote.notes.iter().any(|n| n.key == "exchange-cost-table"));
        // Each term is said in its own words (DEC-122).
        for o in &v.options {
            if let Some(term) = o.id.strip_prefix("offer:") {
                assert!(
                    o.say_key.contains(&format!("-say-offer-{term}-")),
                    "{} is said as {}",
                    o.id,
                    o.say_key
                );
            }
        }
        play(&mut passive, run, &beat, &|_| None);
        assert_ne!(outcome(&passive, run, &beat), Outcome::Won);
        assert!(
            !passive
                .state()
                .politics
                .declared_votes
                .contains_key(&(pol.0, bill)),
            "seed {seed}: nothing declared"
        );
        assert_eq!(
            mandate_sim::characters::favours_owed(&passive.state().politics, mine, creditor),
            owed,
            "seed {seed}: the debt stands"
        );

        // Engaged: the vote and a word for the bill go on the table.
        let mut engaged = fork(&e);
        begin(&mut engaged, run, &beat, at);
        let said = play(
            &mut engaged,
            run,
            &beat,
            &offer(&["vote", "statement", "next"]),
        );
        assert_eq!(said[0], "offer:vote");
        let end = outcome(&engaged, run, &beat);
        let r = run_of(&engaged, FAVOUR).unwrap();
        let declared = engaged
            .state()
            .politics
            .declared_votes
            .get(&(pol.0, bill))
            .copied();
        println!("seed {seed}: {said:?} -> {end:?}, declared {declared:?}");
        if end == Outcome::Won {
            deals += 1;
            assert!(r.has_mark("dealt"), "{:?}", r.marks);
            assert_eq!(declared, Some(1), "seed {seed}: the vote is declared");
            // Over, the table still says what was asked and what was struck,
            // and names the bill though the favour is paid.
            let v = view(&engaged, run, &beat);
            let t = v.table.as_ref().expect("a table");
            assert_eq!(t.wants[0].0, "exchange-table-want-vote");
            assert!(!t.offered.is_empty());
            assert!(t.args.iter().any(|(k, _)| k == "law_key"), "seed {seed}");
            assert!(
                mandate_sim::characters::favours_owed(&engaged.state().politics, mine, creditor)
                    < owed,
                "seed {seed}: the debt is paid"
            );
        } else {
            assert_eq!(declared, None, "seed {seed}: no deal, no vote");
            assert!(!r.has_mark("dealt"));
        }

        // One hash twice.
        let mut again = fork(&e);
        begin(&mut again, run, &beat, at);
        play(
            &mut again,
            run,
            &beat,
            &offer(&["vote", "statement", "next"]),
        );
        assert_eq!(again.state_hash(), engaged.state_hash());
        if tables >= 3 && deals > 0 {
            break;
        }
    }
    assert!(tables > 0, "no favour was called in twelve worlds");
    assert!(deals > 0, "no table ended in a deal");
}

// --- The plant's works ------------------------------------------------------------------

/// A small world with a plant that can close at home (`arcs_x4`).
const PLANT_SEED: u64 = 8;

#[test]
fn the_plants_second_turn_is_a_table_at_the_works_and_a_deal_is_relief() {
    let c = only(&[PLANT]);
    let mut e = world(&c, PLANT_SEED);
    let plant = shock_plant(&mut e, 0.72, 30);
    // The hall is held (and lost) by a player who turns up cold; its clock
    // brings the works.
    kit::until_stage(
        &mut e,
        PLANT,
        "works",
        Policy::new(Kind::Passive, Scene::Best),
        80,
    );
    let r = run_of(&e, PLANT).expect("the run").clone();
    assert_eq!(r.stage, "works");
    assert!(r.played.iter().any(|p| p.beat.key() == "hall.meeting"));
    // The hall was this arc's first scene: its next is there to be held.
    let (run, beat, at) = open(&e, PLANT).expect("the works' table is on offer");
    assert_eq!(beat.key(), "works.table");
    // The manager wants the gap closed; a word in public is always there
    // to offer, short time only with the steward behind the player.
    let mut deal = fork(&e);
    let owner = r.person("owner").unwrap();
    let mine = me(&deal);
    let content = deal.content_arc();
    deal.setup(|st| {
        mandate_sim::characters::change_opinion(&mut st.politics, &content, owner, mine, 100.0);
    });
    begin(&mut deal, run, &beat, at);
    let v = view(&deal, run, &beat);
    let t = v.table.as_ref().unwrap();
    assert_eq!(t.wants[0].0, "exchange-works-want-relief");
    assert!(v.options.iter().any(|o| o.id == "offer:word"));
    assert!(!v.options.iter().any(|o| o.id == "offer:short_time"));
    let said = play(
        &mut deal,
        run,
        &beat,
        &offer(&["short_time", "law", "word"]),
    );
    let end = outcome(&deal, run, &beat);
    println!("works: {said:?} -> {end:?}");
    assert_eq!(
        end,
        Outcome::Won,
        "a manager who thinks well of the player deals"
    );
    // The terms and the deal are relief on this plant's margin, held until
    // the economy's month turns.
    let relief = deal
        .state()
        .arcs
        .deferred
        .iter()
        .filter(|q| {
            matches!(
                q.effect,
                mandate_sim::scheduler::Effect::PlantRelief { plant: p, .. } if p == plant.0
            )
        })
        .count();
    assert!(relief >= 2, "the word and the deal: {relief}");
    assert!(run_of(&deal, PLANT).unwrap().has_mark("works_dealt"));

    // An empty chair: the day passes with no deal.
    let mut away = fork(&e);
    for _ in 0..3 {
        kit::end_turn(&mut away);
    }
    if let Some(r) = away.state().arcs.run(run) {
        assert!(!r.has_mark("works_dealt"));
        assert!(
            r.played
                .iter()
                .any(|p| p.beat == beat && p.outcome == Outcome::Absent),
            "{:?}",
            r.played
                .iter()
                .map(|p| (p.beat.key(), p.outcome))
                .collect::<Vec<_>>()
        );
    }
}

// --- The hearing ------------------------------------------------------------------------

/// Put a running story about the player in their town (the media's own
/// shape, as the director's test does), with what the player said to the
/// paper.
fn story(e: &mut Engine, response: Option<mandate_content::ScandalResponseKind>) {
    e.setup(|s| {
        let me = s.player.as_ref().unwrap().politician;
        let town = s.player.as_ref().unwrap().home().0;
        let date = s.calendar.date;
        let id = s.media.scandals.len() as u32;
        s.media.scandals.push(mandate_sim::media::Scandal {
            id,
            hidden: 0,
            subject: me,
            kind: "back_room_deal".into(),
            severity: mandate_content::Gravity::Misconduct,
            evidence: 0.45,
            town,
            broke: date,
            by: mandate_content::Discoverer::Journalist,
            who: None,
            outlet: None,
            heat: 1.0,
            stories: 1,
            response,
            responded: response.map(|_| date),
            backfire_on: None,
            ended: None,
            leaked: false,
        });
    });
}

#[test]
fn a_story_brings_the_members_questions_and_the_count_decides() {
    let c = only(&[HEARING]);
    // No story, no hearing.
    let mut quiet = world(&c, 1);
    assert!(kit::raised_within(&mut quiet, HEARING, 4).is_none());

    let mut held = 0;
    for seed in 1..=6u64 {
        let mut e = world(&c, seed);
        story(&mut e, Some(mandate_content::ScandalResponseKind::Deny));
        if kit::raised_within(&mut e, HEARING, 4).is_none() {
            continue;
        }
        let (run, beat, at) = open(&e, HEARING).expect("the hearing is on offer");
        let start = fork(&e);
        begin(&mut e, run, &beat, at);
        let v = view(&e, run, &beat);
        assert_eq!(v.layout, mandate_content::exchange::Layout::Members);
        // The members are the heads, one each, the player not among them.
        assert!(!v.groups.is_empty() && v.groups.len() <= 5);
        assert!(
            v.groups
                .iter()
                .all(|g| matches!(g.group, Group::Member { id } if id != me(&e)))
        );
        let count = v.count.expect("a count");
        assert_eq!(usize::from(count.of), v.groups.len());
        assert!(count.needs * 2 > count.of);
        // The file: the story, then the denial on the record, then
        // fitness.
        assert_eq!(v.prompt.as_ref().unwrap().source, SourceKind::TheFact);
        let deny = v
            .options
            .iter()
            .find(|o| o.kind == MoveKind::Deny)
            .expect("deny");
        assert!(deny.chance > 0.0 && deny.chance < 1.0, "it may unravel");
        play(&mut e, run, &beat, &|v| {
            v.options
                .iter()
                .find(|o| matches!(o.kind, MoveKind::Own | MoveKind::Record))
                .map(|o| o.id.clone())
        });
        let done = view(&e, run, &beat);
        let sources: Vec<SourceKind> = done.played.iter().map(|r| r.prompt.attack.source).collect();
        assert_eq!(
            sources,
            [
                SourceKind::TheFact,
                SourceKind::Contradiction,
                SourceKind::Fitness
            ]
        );
        let end = outcome(&e, run, &beat);
        // The count decides: the heads with the player, against the lean.
        let p = done.result.as_ref().unwrap();
        let with = p
            .groups
            .iter()
            .filter(|(_, _, after)| f64::from(*after) >= 0.2)
            .count();
        let against = p
            .groups
            .iter()
            .filter(|(_, _, after)| f64::from(*after) <= -0.2)
            .count();
        let of = p.groups.len();
        let expect = if with * 2 > of {
            Outcome::Won
        } else if against * 2 > of {
            Outcome::Lost
        } else {
            Outcome::Split
        };
        assert_eq!(
            end, expect,
            "seed {seed}: {with} with, {against} against of {of}"
        );
        // The marks the exits read.
        let mark = match end {
            Outcome::Won => "cleared",
            Outcome::Split => "warned",
            Outcome::Lost => "censured",
            Outcome::Absent => "stayed_away",
        };
        assert!(run_of(&e, HEARING).is_none_or(|r| r.has_mark(mark)));

        // Without the denial, and with a note in the questioner's hands,
        // round 2 is what they hold.
        let mut other = fork(&start);
        let questioner = run_of(&other, HEARING)
            .unwrap()
            .person("questioner")
            .unwrap();
        other.setup(|s| {
            let date = s.calendar.date;
            for x in s.media.scandals.iter_mut() {
                x.response = None;
                x.responded = None;
            }
            s.media.knowledge.push(mandate_sim::media::Knowledge {
                hidden: 0,
                knower: mandate_sim::media::Knower::Person { id: questioner },
                evidence: 0.6,
                since: date,
            });
        });
        begin(&mut other, run, &beat, at);
        play(&mut other, run, &beat, &|_| None);
        let done = view(&other, run, &beat);
        assert_eq!(
            done.played[1].prompt.attack.source,
            SourceKind::EvidenceHeld
        );

        // One hash twice.
        let mut a = fork(&start);
        let mut b = fork(&start);
        for x in [&mut a, &mut b] {
            begin(x, run, &beat, at);
            play(x, run, &beat, &|v| {
                v.options
                    .iter()
                    .find(|o| o.kind == MoveKind::Deny)
                    .map(|o| o.id.clone())
            });
        }
        assert_eq!(a.state_hash(), b.state_hash());
        held += 1;
        if held >= 2 {
            break;
        }
    }
    assert!(held > 0, "no hearing in six worlds");
}
