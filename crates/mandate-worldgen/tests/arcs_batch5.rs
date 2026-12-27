#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The fifth batch of the staged arcs (STAGED_ARCS §8 item 11 and §7.3;
//! DEC-109): the recount and the party row. For each, in a world the lab
//! plants its cause in (each arc alone, the harness's `only`):
//!
//! - it is raised by simulated state with its own people and places, and
//!   its first stage offers something to do;
//! - a passive player and an engaged one (every lever, the stand-in's)
//!   reach different exits, with the difference in simulated state, and
//!   every exit is reached;
//! - one hash: the engaged game twice, and through save and load.
//!
//! And the engine pieces each needs: the count-error model (a keyed draw on
//! the race) and the recount rule of the constitution's election law, which
//! never turns over a race outside its margin; and a politician's lean
//! within their party's group, which the row casts and shifts by.
//!
//! Seeds are worlds the lab plants the cause in at the player's home, as
//! measured on 2026-12-07 with the base pack (the grader's `arcs grade
//! --seeds 16`); a world that moves is chosen again by what the test
//! needs, never by loosening what it asserts.

use mandate_sim::Engine;
use mandate_sim::arcs::{ArcActor, beats};
use mandate_sim::politics::{self, PoliticianId, recount};
use mandate_testkit::{self as kit, Policy, only, world};

/// Turns enough for either arc's longest path (the row's whispers last up
/// to three months, then three stages of up to three weeks each).
const TURNS: u32 = 40;

/// The beat ids a run of `template` offered on the day it was raised.
fn offered(e: &Engine, template: &str) -> Vec<String> {
    let c = e.content().clone();
    let r = kit::run_of(e, template).unwrap();
    beats::offers(e.state(), &c)
        .iter()
        .filter(|o| o.run == r.id)
        .map(|o| o.beat.beat.clone())
        .collect()
}

/// One hash: the engaged game played twice from the same world, and the
/// same game through a save (the state as JSON) and a load.
fn one_hash(template: &str, seed: u64, prepare: &dyn Fn(&mut Engine)) {
    let c = only(&[template]);
    let play = |turns: u32| {
        let mut e = world(&c, seed);
        prepare(&mut e);
        kit::raised(&mut e, template);
        kit::play(&mut e, template, Policy::BEST, turns);
        e
    };
    let mut a = play(3);
    let b = play(3);
    assert_eq!(a.state_hash(), b.state_hash(), "{template}: twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: loaded");
    kit::play(&mut a, template, Policy::BEST, 10);
    kit::play(&mut h, template, Policy::BEST, 10);
    assert_eq!(a.state_hash(), h.state_hash(), "{template}: after a load");
}

/// A cast person's politician.
fn politician_of(e: &Engine, r: &mandate_sim::arcs::ArcRun, role: &str) -> PoliticianId {
    let id = r.person(role).unwrap_or_else(|| panic!("no {role}"));
    e.state()
        .politics
        .characters
        .get(id)
        .and_then(|c| c.politician)
        .unwrap()
}

// --- The recount -------------------------------------------------------------------------

const RECOUNT: &str = "arc.recount";
/// The grader's planted leads (`arcs_grade::PLANT_GAPS`): inside the
/// count's error, at its edge, past its largest error (0.004).
const INSIDE: f64 = 0.0005;
const EDGE: f64 = 0.0015;
const PAST: f64 = 0.005;
/// A world whose planted race (at the edge) stands at the count for a
/// passive player and goes to a re-run for an engaged one, who watched
/// the count (the grader's seed 1; until industries I3, 2026-12-09, moved
/// the worlds: seed 4 is the first after it that holds).
const RECOUNT_SEED: u64 = 4;
/// A world whose planted race (inside the error) turns over at the count
/// (the grader's seed 3; 11 since members read the impact estimate,
/// 2026-12-08, and 6 on industries I3's side; re-picked after the I3/vote-impact/sifting merges (2026-12-09): seed 11 is the first
/// that holds).
const OVERTURN_SEED: u64 = 11;

/// The town's latest race is decided again today by a lead of `gap`.
fn close_race(e: &mut Engine, gap: f64) {
    let at = kit::town(e);
    e.setup(|st| assert!(recount::plant(st, at, gap), "a race to plant"));
}

/// The planted race's result (the latest at home).
fn race(e: &Engine) -> politics::elections::RaceResult {
    let at = kit::town(e);
    e.state()
        .politics
        .elections
        .results
        .iter()
        .rev()
        .find(|r| r.seat.at() == at)
        .cloned()
        .unwrap()
}

#[test]
fn a_close_race_raises_the_recount_with_its_own_people() {
    let c = only(&[RECOUNT]);
    let mut e = world(&c, RECOUNT_SEED);
    close_race(&mut e, EDGE);
    let res = race(&e);
    let r = kit::raised(&mut e, RECOUNT);
    assert_eq!(r.stage, "count");
    // The winner the count declared and the runner-up, from the race.
    let (_, w, ru) = recount::margin(&res).unwrap();
    assert_eq!(
        politician_of(&e, &r, "declared"),
        res.candidates[w].politician
    );
    assert_eq!(
        politician_of(&e, &r, "runner_up"),
        res.candidates[ru].politician
    );
    assert!(matches!(r.actor("district"), Some(ArcActor::Area { .. })));
    assert!(matches!(r.actor("hall"), Some(ArcActor::Place { .. })));
    // Nothing is drawn until someone asks.
    assert!(e.state().politics.elections.recounts.is_empty());
    let o = offered(&e, RECOUNT);
    for b in ["call", "plan"] {
        assert!(o.contains(&b.to_string()), "{b}: {o:?}");
    }
}

#[test]
fn the_count_stands_for_a_passive_player_and_an_engaged_one_has_it_run_again() {
    let c = only(&[RECOUNT]);
    let prepare = |e: &mut Engine| close_race(e, EDGE);
    let played = kit::exits(
        &c,
        RECOUNT_SEED,
        RECOUNT,
        &prepare,
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {RECOUNT_SEED}: passive {p}, engaged {g}");
    assert_eq!(p, "confirmed");
    assert_eq!(g, "rerun");
    // The difference is in the world: the same count (the same keyed
    // draw), with more ballots set aside where the engaged player's
    // scrutineers watched; a court that ordered the race run again; and
    // the race's result is the re-run's (fewer voting).
    let play = |policy: Policy| {
        let mut e = world(&c, RECOUNT_SEED);
        prepare(&mut e);
        kit::raised(&mut e, RECOUNT);
        kit::play(&mut e, RECOUNT, policy, TURNS);
        e
    };
    let (passive, engaged) = (play(Policy::PASSIVE), play(Policy::BEST));
    let x = |e: &Engine| {
        e.state()
            .politics
            .elections
            .recounts
            .last()
            .cloned()
            .unwrap()
    };
    let (a, b) = (x(&passive), x(&engaged));
    assert_eq!(a.counted, b.counted, "one draw, whoever watched");
    assert!(!a.scrutiny && b.scrutiny);
    assert!(b.doubtful > a.doubtful, "{} > {}", b.doubtful, a.doubtful);
    assert!(a.ruling.is_none());
    assert!(matches!(b.ruling, Some((_, true))) && b.rerun_held);
    let votes = |e: &Engine| race(e).candidates.iter().map(|c| c.votes).sum::<u64>();
    assert_eq!(votes(&passive), a.counted.iter().sum::<u64>());
    assert!(votes(&engaged) < votes(&passive), "fewer vote again");
}

#[test]
fn a_recount_inside_the_count_error_can_turn_the_race_over() {
    let c = only(&[RECOUNT]);
    let mut e = world(&c, OVERTURN_SEED);
    close_race(&mut e, INSIDE);
    let res = race(&e);
    let r = kit::raised(&mut e, RECOUNT);
    let runner_up = politician_of(&e, &r, "runner_up");
    let p = kit::play(&mut e, RECOUNT, Policy::PASSIVE, TURNS);
    assert_eq!(p.exit.as_deref(), Some("overturned"));
    let st = e.state();
    let x = st.politics.elections.recounts.last().unwrap();
    assert!(x.overturned);
    // The post passed to the runner-up, and the result says so.
    assert_eq!(race(&e).winner, runner_up);
    assert_eq!(
        politics::holder_of_post(&st.politics, &st.world, res.seat),
        Some(runner_up)
    );
}

#[test]
fn the_count_never_turns_over_a_race_past_its_error_or_outside_the_margin() {
    let c = only(&[RECOUNT]);
    // Past the count's largest error, the engaged player has it counted
    // (and watched): the declared winner keeps it at the count, whatever
    // the court does after.
    for seed in [2u64, 5, 8, 11, 14] {
        let mut e = world(&c, seed);
        close_race(&mut e, PAST);
        kit::raised(&mut e, RECOUNT);
        kit::play(&mut e, RECOUNT, Policy::BEST, TURNS);
        let x = e
            .state()
            .politics
            .elections
            .recounts
            .last()
            .cloned()
            .unwrap();
        assert!(!x.counted.is_empty(), "seed {seed}: counted");
        assert!(!x.overturned, "seed {seed}: {x:?}");
    }
    // Outside the law's margin: not raised, never recounted, the result
    // as it was.
    for seed in 1..=4u64 {
        let mut e = world(&c, seed);
        close_race(&mut e, 0.02);
        let before = race(&e);
        assert!(
            kit::raised_within(&mut e, RECOUNT, 4).is_none(),
            "seed {seed}"
        );
        assert!(e.state().politics.elections.recounts.is_empty());
        let after = race(&e);
        assert_eq!(
            before
                .candidates
                .iter()
                .map(|c| c.votes)
                .collect::<Vec<_>>(),
            after.candidates.iter().map(|c| c.votes).collect::<Vec<_>>()
        );
        assert_eq!(before.winner, after.winner);
    }
}

#[test]
fn the_recount_is_one_hash_twice_and_through_save_and_load() {
    one_hash(RECOUNT, RECOUNT_SEED, &|e| close_race(e, EDGE));
}

// --- The party row -----------------------------------------------------------------------

const ROW: &str = "arc.party_row";
/// A world whose branch keeps the accused for a passive player and drops
/// them for an engaged one (the grader's seed 3).
const ROW_SEED: u64 = 3;
/// A world where the branch splits on the player: a passive player sees the
/// accused stay, an engaged one sees them go (re-chosen at the merge with
/// industries and why-left, where seed 3 has both players see them go; 2
/// until the broker's NPC openings, 2026-12-07, moved the worlds, where it
/// has no colleague to plant a secret on; seed 11 until members read the
/// impact estimate, 2026-12-08; 1 on that side and 12 on industries I3's;
/// re-picked after the I3/vote-impact/sifting merges (2026-12-09): seed 5
/// was the first that held until the law-impact and elections tuning,
/// 2026-12-15, moved the worlds: 9 on the law-impact side (of seeds 6 to 9,
/// the first that held) and 1 on the elections side; re-picked after the
/// merge of both (2026-12-15): of seeds 10 to 32, 32 was the first that
/// held until the clarity and owner decisions merge, 2026-12-16, moved the worlds (owner decisions 1, 2 and 5; a rumour corrected once):
/// of seeds 33 to 51, 51 is the first that holds).
/// 51 until the housing fix and the street repairs law (2026-12-22); 52 holds.
/// 52 until a law's labour-supply effect counts once and a law
/// passed again replaces the one in force (2026-12-23):
/// of 53 to 76, 76 is the first that holds.
/// 76 until mines became rarer (DEC-119, 2026-12-26): of 77 on, 81 is the
/// first that holds.
/// 81 until the council weighs its votes (DEC-122, 2026-12-27): 2 is the first
/// that holds (and 24 and 25).
const BRANCH_SEED: u64 = 2;

/// A colleague of the player's party with a secret fated to come out; its
/// subject.
fn secret(e: &mut Engine) -> PoliticianId {
    let at = kit::town(e);
    let c = e.content_arc();
    let mut fact = None;
    e.setup(|st| fact = mandate_sim::narrative::plant_secret(st, &c, at));
    let fact = fact.expect("a colleague to plant a secret on");
    let st = e.state();
    st.narrative
        .hidden
        .iter()
        .find(|h| h.id == fact)
        .and_then(|h| h.subject)
        .unwrap()
}

#[test]
fn a_secret_fated_to_come_out_raises_the_row_with_its_own_people() {
    let c = only(&[ROW]);
    let mut e = world(&c, ROW_SEED);
    let subject = secret(&mut e);
    let r = kit::raised(&mut e, ROW);
    assert_eq!(r.stage, "whispers");
    let at = kit::town(&e);
    let accused = politician_of(&e, &r, "accused");
    assert_eq!(accused, subject);
    // The challenger is of the accused's party and leans to another wing
    // of its group; the colleague to theirs.
    let pol = &e.state().politics;
    let party = |p: PoliticianId| pol.get(p).unwrap().party;
    let lean = |p: PoliticianId| politics::lean_at(pol, at, p);
    let challenger = politician_of(&e, &r, "challenger");
    assert_eq!(party(challenger), party(accused));
    assert_ne!(lean(challenger), lean(accused));
    if r.person("colleague").is_some() {
        let colleague = politician_of(&e, &r, "colleague");
        assert_eq!(party(colleague), party(accused));
        assert_eq!(lean(colleague), lean(accused));
    }
    // Hidden: nothing printed yet, but there is someone to ask.
    let o = offered(&e, ROW);
    assert!(o.contains(&"working".to_string()), "{o:?}");
}

/// A world whose every colleague of the player's party is nearest the same
/// wing (the grader's seed 1 until the broker's NPC openings, 2026-12-07,
/// moved the worlds; seed 8 until industries I3, 2026-12-09, moved them
/// again; seed 11 was the first after it that had one until the law-impact
/// tuning, 2026-12-15, moved the worlds: of seeds 12 to 25, 25 was the
/// first that held (11 still did on the elections tuning's side) until the
/// merge of both, 2026-12-15, moved them: of 26 and 27, 27 was the first
/// that held until the clarity and owner decisions merge, 2026-12-16, moved the worlds (owner decisions 1, 2 and 5; a rumour corrected once):
/// 28 is the next, and holds).
/// 28 until the housing fix and the street repairs law (2026-12-22); of 29
/// and 30, 30 is the first that holds.
/// 30 until a law's labour-supply effect counts once and a law
/// passed again replaces the one in force (2026-12-23):
/// of 31 and 32, 32 is the first that holds.
/// 32 until the balance pass of the same day (programmes may take 0.7 of a
/// budget); 33 is the next, and holds.
const LEANS_SEED: u64 = 33;

#[test]
fn a_group_that_leans_one_way_still_has_two_sides() {
    // In a world whose every colleague of the player's party is nearest
    // the same wing (`LEANS_SEED`), each leans to one side or the other of
    // the group's middle.
    let c = only(&[ROW]);
    let e = world(&c, LEANS_SEED);
    let at = kit::town(&e);
    let st = e.state();
    let pol = &st.politics;
    let me = st.player.as_ref().unwrap().politician;
    let mine = pol.get(me).unwrap().party.unwrap();
    let group: Vec<PoliticianId> = politics::officials_at(pol, at)
        .into_iter()
        .filter(|id| pol.get(*id).unwrap().party == Some(mine))
        .collect();
    assert!(group.len() >= 3);
    let party = pol.party(mine).unwrap();
    let nearest: Vec<_> = group
        .iter()
        .map(|id| party.wing_of(&pol.get(*id).unwrap().attitudes))
        .collect();
    assert!(nearest.windows(2).all(|w| w[0] == w[1]), "{nearest:?}");
    let leans: Vec<_> = group
        .iter()
        .map(|id| politics::lean_at(pol, at, *id))
        .collect();
    assert!(leans.iter().any(|l| *l != leans[0]), "{leans:?}");
}

#[test]
fn a_passive_player_sees_the_branch_keep_them_and_an_engaged_one_votes_them_out() {
    let c = only(&[ROW]);
    let prepare = |e: &mut Engine| {
        secret(e);
    };
    let played = kit::exits(
        &c,
        BRANCH_SEED,
        ROW,
        &prepare,
        &[Policy::PASSIVE, Policy::BEST],
        TURNS,
    );
    let (p, g) = (
        played[0].exit.clone().unwrap(),
        played[1].exit.clone().unwrap(),
    );
    println!("seed {BRANCH_SEED}: passive {p}, engaged {g}");
    assert_eq!(p, "stayed");
    assert_eq!(g, "went");
    // The difference is in the world: the engaged player's accused holds
    // no post, and their wing has lost weight in the party where the
    // passive player's has gained it.
    let play = |policy: Policy| {
        let mut e = world(&c, BRANCH_SEED);
        let accused = secret(&mut e);
        let r = kit::raised(&mut e, ROW);
        let wing = politics::lean_at(&e.state().politics, r.at, accused).unwrap();
        kit::play(&mut e, ROW, policy, TURNS);
        let pol = &e.state().politics;
        let a = pol.get(accused).unwrap();
        let party = pol.party(a.party.unwrap()).unwrap();
        let total: f32 = party.factions.iter().map(|f| f.strength).sum();
        (a.in_office(), party.factions[wing].strength / total)
    };
    let (kept, weight_kept) = play(Policy::PASSIVE);
    let (gone, weight_gone) = play(Policy::BEST);
    assert!(kept && !gone);
    assert!(weight_gone < weight_kept, "{weight_gone} < {weight_kept}");
}

#[test]
fn a_cautious_colleague_warned_goes_quietly_before_the_story() {
    let c = only(&[ROW]);
    let prepare = |e: &mut Engine| {
        let accused = secret(e);
        e.setup(|st| {
            let ch = st.politics.get(accused).unwrap().character;
            st.politics.characters.get_mut(ch).unwrap().boldness = 0.2;
        });
    };
    let played = kit::exits(&c, ROW_SEED, ROW, &prepare, &[Policy::BEST], TURNS);
    assert_eq!(played[0].exit.as_deref(), Some("quiet"));
    let mut e = world(&c, ROW_SEED);
    prepare(&mut e);
    let r = kit::raised(&mut e, ROW);
    let accused = politician_of(&e, &r, "accused");
    kit::play(&mut e, ROW, Policy::BEST, TURNS);
    let st = e.state();
    assert!(!st.politics.get(accused).unwrap().in_office());
    let run = st.arcs.past.last().unwrap();
    assert!(run.marks.contains(&"warned".to_string()));
    // Gone before anything was printed.
    assert!(!st.events.iter().any(|ev| matches!(&ev.kind,
            mandate_sim::events::EventKind::ArcStage { stage, .. } if stage == "story")),);
}

#[test]
fn a_case_that_charges_them_overtakes_the_branch() {
    let c = only(&[ROW]);
    let mut e = world(&c, ROW_SEED);
    let accused = secret(&mut e);
    let fact = e.state().narrative.hidden.last().unwrap().id;
    let r = kit::raised(&mut e, ROW);
    // The story breaks; then prosecutors charge them.
    for _ in 0..TURNS {
        if kit::run_of(&e, ROW).is_none_or(|x| x.stage != "whispers") {
            break;
        }
        kit::end_turn(&mut e);
    }
    assert_eq!(
        kit::run_of(&e, ROW).map(|x| x.stage.as_str()),
        Some("story")
    );
    let town = kit::home(&e).0;
    e.setup(|st| {
        let date = st.calendar.date;
        st.justice.cases.push(mandate_sim::justice::Case {
            id: 9999,
            scandal: 0,
            hidden: fact,
            subject: accused,
            kind: "donor_deal".into(),
            severity: mandate_content::Gravity::Misconduct,
            evidence: 0.5,
            town,
            by: mandate_content::Discoverer::Journalist,
            opened: date,
            stage: mandate_sim::justice::Stage::Charged,
            next_on: date.add_days(30),
            response: None,
            responded: None,
            ally: None,
            history: Vec::new(),
            sentence: None,
        });
    });
    kit::end_turn(&mut e);
    assert_eq!(kit::exit_of_run(&e, r.id).as_deref(), Some("charged"));
}

#[test]
fn the_row_is_one_hash_twice_and_through_save_and_load() {
    one_hash(ROW, ROW_SEED, &|e| {
        secret(e);
    });
}
