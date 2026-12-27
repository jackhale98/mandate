//! The challenger's start (DEC-101, amended 2026-12-09; DEC-077 §2) on the
//! wire:
//!
//! - every draft carries the challenger's opening, to be chosen outright
//!   (`DraftView.challenger`), whether or not it is one of the papers;
//!   the player would hold no post and run for one;
//! - chosen, the game begins the day after the race's campaign opens: the
//!   player holds no post, is on the ballot for the seat they filed for,
//!   the rival's arc is raised with a beat on turn 1, and the game is the
//!   one the audition read (`opening::open` gives its arrival);
//! - every view reads with a player who holds no post, turn by turn to
//!   election night, and after it the player holds the seat or the act
//!   has ended;
//! - the same seed and choice give the same game, through a save and a
//!   replay of the run file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::*;
use mandate_sim::Engine;
use mandate_sim::arcs::audition::{self, Params};
use mandate_sim::arcs::opening::{self, OpeningChoice};
use mandate_wasm::session::Session;

/// The world of the draft fixture (small).
const SEED: u64 = 3;

fn req(id: u32, body: RequestBody) -> String {
    serde_json::to_string(&Request {
        protocol_version: PROTOCOL_VERSION,
        request_id: id,
        body,
    })
    .unwrap()
}

fn raw(s: &mut Session, id: u32, body: RequestBody) -> String {
    s.handle_json(&req(id, body))
}

fn send(s: &mut Session, id: u32, body: RequestBody) -> ResponseBody {
    let r: Response = serde_json::from_str(&raw(s, id, body)).unwrap();
    match r.result {
        ResponseResult::Ok { body } => body,
        ResponseResult::Err { error } => panic!("request {id} failed: {}", error.message),
    }
}

fn session(seed: u64) -> Session {
    let mut s = Session::new().unwrap();
    send(
        &mut s,
        1,
        RequestBody::NewGame(NewGameParams {
            seed,
            size: WorldSizeDto::Small,
            scenario: None,
            storyteller: None,
            local_knowledge: false,
            recent_openings: Vec::new(),
        }),
    );
    s
}

fn draft(s: &mut Session) -> DraftView {
    match send(s, 2, RequestBody::Query(QueryDto::Draft)) {
        ResponseBody::Draft(d) => d,
        b => panic!("draft: {b:?}"),
    }
}

fn challenge(s: &mut Session) -> OverviewView {
    match send(s, 3, RequestBody::ChooseChallenger) {
        ResponseBody::GameStarted(o) => o,
        b => panic!("challenge: {b:?}"),
    }
}

/// Every view a player can ask for without naming something.
fn views() -> Vec<QueryDto> {
    vec![
        QueryDto::Overview,
        QueryDto::Office,
        QueryDto::Campaign,
        QueryDto::Map,
        QueryDto::MapLayers,
        QueryDto::Pocket,
        QueryDto::Town,
        QueryDto::TownMapLayers,
        QueryDto::Story,
        QueryDto::Newspaper,
        QueryDto::Notebook,
        QueryDto::TermReview,
        QueryDto::SkipSummary,
        QueryDto::Legacy,
        QueryDto::Asks,
        QueryDto::People,
        QueryDto::PromiseMenu,
        QueryDto::CareerCard,
        QueryDto::Recap { turn: None },
    ]
}

/// Every view answers (a view may refuse only as it refuses for anyone:
/// the term review and the skip summary before there is one).
fn read_all(s: &mut Session, when: &str) {
    for (i, q) in views().into_iter().enumerate() {
        let r: Response =
            serde_json::from_str(&raw(s, 10 + i as u32, RequestBody::Query(q.clone()))).unwrap();
        if let ResponseResult::Err { error } = r.result {
            let quiet = matches!(
                q,
                QueryDto::TermReview | QueryDto::SkipSummary | QueryDto::Recap { .. }
            ) && matches!(error.code, ErrorCode::BadRequest);
            assert!(quiet, "{when}: {q:?} failed: {}", error.message);
        }
    }
}

fn player_post(e: &Engine) -> Option<mandate_sim::politics::Post> {
    mandate_sim::player::posts(e.state()).first().copied()
}

#[test]
fn every_draft_carries_the_challenger_and_it_opens_on_a_campaign() {
    let mut s = session(SEED);
    let d = draft(&mut s);
    let c = d.challenger.clone().expect("no challenger in the draft");
    assert!(c.stands, "{c:?}");
    assert!(c.post.is_some(), "the challenger runs for no post");
    // A paper that stands is the challenger's.
    for o in d.openings.iter().filter(|o| o.stands) {
        assert_eq!(o.town, c.town);
        assert_eq!(o.template, c.template);
    }
    assert!(
        d.openings
            .iter()
            .filter(|o| !o.stands)
            .all(|o| c.opens.day_number > o.opens.day_number),
        "the race is not ahead of the draft"
    );
    let o = challenge(&mut s);
    let e = s.engine().unwrap();
    let st = e.state();
    assert_eq!(st.calendar.turn, 0);
    assert!(e.command_log().is_empty(), "the start logged commands");
    assert_eq!(st.calendar.day.0, c.opens.day_number);
    assert_eq!(mandate_sim::player::home(st).map(|h| h.0), Some(c.town));
    assert_eq!(player_post(e), None, "a challenger holds no post");
    assert!(
        mandate_sim::standin::campaigning(st),
        "the challenger is not on the ballot"
    );
    let me = st.player.as_ref().unwrap();
    let race = st
        .politics
        .elections
        .races
        .iter()
        .find(|r| r.candidates.iter().any(|x| x.politician == me.politician))
        .unwrap();
    assert!(race.incumbent != Some(me.politician));
    assert_eq!(post_dto(e, race.seat), c.post.clone().unwrap());
    // The rival's arc, raised, with something to do on turn 1.
    let run = st
        .arcs
        .runs
        .iter()
        .find(|r| r.template == c.template)
        .expect("no rival arc");
    let pocket = pocket_view(e).unwrap();
    let row = pocket
        .arcs
        .iter()
        .find(|r| r.id == run.id.0)
        .expect("no Today row for the race");
    assert!(row.open_beats > 0, "nothing to do in the race on turn 1");
    let _ = o;
    read_all(&mut s, "turn 1");
}

/// The audition's arrival is the game the player begins: opened on its
/// own from the world as play begins, in a few worlds.
#[test]
fn the_challenger_opens_as_the_audition_read_it() {
    for seed in [1, 3, 7] {
        let s = session(seed);
        let base = s.engine().unwrap();
        let d = audition::audition(
            base.state(),
            &base.content_arc(),
            Params::for_state(base.state()),
        )
        .unwrap();
        let a = d
            .challenger()
            .unwrap_or_else(|| panic!("seed {seed}: no challenger"));
        assert!(
            a.arrival.stands && a.arrival.first_beat,
            "seed {seed}: {:?}",
            a.arrival
        );
        let mut e = Engine::from_state(base.state().clone(), base.content_arc()).unwrap();
        let choice = OpeningChoice {
            months_ahead: d.months_ahead,
            town: a.candidate.town.0,
            template: a.candidate.template.clone(),
        };
        let got = opening::open(&mut e, &choice).unwrap();
        assert_eq!(
            got, a.arrival,
            "seed {seed}: not the arrival the audition read"
        );
        assert!(e.command_log().is_empty());
        assert_eq!(player_post(&e), None);
    }
}

/// From turn 1 to election night with a player who holds no post: every
/// view answers each turn; once the race is decided the player holds the
/// seat they ran for, or their act has ended.
#[test]
fn a_challenger_plays_to_election_night() {
    let mut s = session(SEED);
    let d = draft(&mut s);
    let want = d.challenger.unwrap().post.unwrap();
    challenge(&mut s);
    let day = {
        let st = s.engine().unwrap().state();
        let me = st.player.as_ref().unwrap().politician;
        st.politics
            .elections
            .races
            .iter()
            .find(|r| r.candidates.iter().any(|x| x.politician == me))
            .unwrap()
            .election_day
    };
    let mut turns = 0;
    while s.engine().unwrap().state().calendar.date <= day {
        // Knock on doors now and then, as a player would.
        send(&mut s, 40, RequestBody::Command(CommandDto::EndTurn));
        turns += 1;
        assert!(turns < 30, "election night never came");
        read_all(&mut s, &format!("turn {turns}"));
    }
    let e = s.engine().unwrap();
    let st = e.state();
    let held = player_post(e).map(|p| post_dto(e, p));
    let ended = st.act.records.iter().any(|r| r.ending.is_some()) || st.act.stepped_away.is_some();
    match held {
        Some(p) => assert_eq!(p, want, "won a post it did not run for"),
        None => assert!(
            ended || legacy_ended(&mut s),
            "lost, and the act did not end"
        ),
    }
    read_all(&mut s, "after election night");
}

fn legacy_ended(s: &mut Session) -> bool {
    match send(s, 90, RequestBody::Query(QueryDto::Legacy)) {
        ResponseBody::Legacy(l) => l.is_some_and(|l| l.ending.is_some()),
        _ => false,
    }
}

/// The same seed and choice give the same game: twice, through a save,
/// and replayed from the run file.
#[test]
fn the_same_seed_and_challenge_give_the_same_game_through_a_save() {
    let mut a = session(SEED);
    let mut b = session(SEED);
    let da = draft(&mut a);
    assert_eq!(da, draft(&mut b));
    challenge(&mut a);
    challenge(&mut b);
    assert_eq!(
        a.engine().unwrap().state_hash(),
        b.engine().unwrap().state_hash()
    );
    let save = a
        .export_save(&SaveRequestDto {
            run_id: "cd".repeat(16),
            revision: 1,
            parent_revision: None,
            device_id: "d".into(),
            saved_at: "2026-12-10T00:00:00Z".into(),
            run_mode: RunModeDto::Ironman,
        })
        .unwrap();
    let mut c = Session::new().unwrap();
    c.import_save(&save).unwrap();
    assert_eq!(
        c.engine().unwrap().state_hash(),
        a.engine().unwrap().state_hash()
    );
    for s in [&mut a, &mut b, &mut c] {
        send(s, 8, RequestBody::Command(CommandDto::EndTurn));
    }
    let h = a.engine().unwrap().state_hash();
    assert_eq!(b.engine().unwrap().state_hash(), h);
    assert_eq!(c.engine().unwrap().state_hash(), h);
    let core: serde_json::Value = serde_json::from_str(&a.report_core().unwrap()).unwrap();
    let log = &core["log"];
    let ch = da.challenger.as_ref().unwrap();
    assert_eq!(log["new_game"]["opening"]["town"], ch.town);
    assert_eq!(log["new_game"]["opening"]["template"], ch.template.as_str());
    assert_eq!(log["draft"]["chosen"], log["draft"]["challenger"]);
    let out: serde_json::Value =
        serde_json::from_str(&c.replay_report(&a.report_core().unwrap(), None).unwrap()).unwrap();
    assert!(out["divergence"].is_null(), "the replay parted: {out}");
    assert_eq!(out["state_hash"], h.as_str());
}
