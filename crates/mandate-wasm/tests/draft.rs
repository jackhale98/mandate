//! The audition and the opening draft on the wire (DEC-101 §3 and §5;
//! STAGED_ARCS §6; tasks A7 and A8):
//!
//! - the same seed and parameters give the same draft, to the last score;
//!   the native view is pinned in a fixture the WASM build is checked
//!   against (`web/src/engine/draft.parity.test.ts`); a second query reads
//!   the draft made;
//! - an audition leaves the real state as it was: its hash, its command
//!   log, the next turn;
//! - nothing from a fork appears in any view: every view reads the same
//!   after a draft, each opening offered is a candidate as the scan read
//!   it from the unforked world, and the view names no score;
//! - every opening drafted is a matter that built in its passive fork;
//! - **the first-beat guarantee**: in every drafted opening the player has
//!   a beat of its arc on offer on turn 1 (16 small worlds and 3 medium);
//! - the same seed and choice give the same game, through a save and a
//!   replay of the run file; the run log keeps the scores;
//! - the forward scan a slice a message (`audition::Scan`) is the one-shot
//!   scan (16 small worlds and 3 medium), and the game the session begins
//!   on the scan's world is the one `opening::open` makes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::*;
use mandate_sim::Engine;
use mandate_sim::arcs::audition::{self, Audition, Params};
use mandate_sim::arcs::opening::{self, OpeningChoice};
use mandate_wasm::session::Session;
use std::path::{Path, PathBuf};

/// The world the fixture pins (small; its draft holds openings).
const SEED: u64 = 3;
/// A small world whose draft is found by advancing it (the scan looks
/// ahead before a draft holds three templates). Seed 3 did until arcs
/// batch 2 (2026-12-01), whose buyer and water fill its draft as the
/// world is generated; seed 13 drafts three months on (16 small worlds
/// probed: the only one that still looks ahead). Since draft variety
/// (2026-12-01: three kinds, not three templates) seed 13 drafts four
/// months on and seed 5 two; 13 is kept. Since arcs batch 3 (2026-12-01:
/// the team, a new kind, qualifies in most worlds as play begins) none of
/// the 16 small worlds looks ahead; seed 72 is the first after them that
/// does (two months on). Since audit fixes 4 and 7 (2026-12-02: the burn-in's
/// elections moved) seed 72 drafts as play begins, and none of 70 to 266
/// looks ahead; seed 267 does (two months on). Since housing by
/// neighbourhood (2026-12-02, DEC-116: the burn-in's towns moved) seed 267
/// drafts as play begins, and none of 268 to 379 looks ahead; seed 380
/// does (four months on). Since arcs batch 4 (2026-12-03: the strike
/// qualifies as play begins in almost every world) it is read on the pack
/// without the strike (`session_ahead`), where it drafts two months on.
/// Since the broker's NPC openings (2026-12-07: the burn-in moved) seed 380
/// drafts as play begins there; of seeds 1 to 80 and 300 to 700, seed 5
/// alone looks ahead (two months on). Since industries I3 (2026-12-09:
/// works open on new plots in the burn-in) none of seeds 1 to 1200 looks
/// ahead on the pack without the strike, as the team (`town_life`)
/// qualifies as play begins in every world probed; `session_ahead` drops
/// it too, and of seeds 1 to 200 seed 192 alone looks ahead there (four
/// months on). Re-picked after the I3/vote-impact/sifting merges
/// (2026-12-09): seed 192 drafts as play begins there, and of seeds 1 to
/// 33 and 601 to 627 seed 626 alone looks ahead (two months on). Since
/// power shapes (2026-12-10: the burn-in's votes moved) seed 626 drafts as
/// play begins there; of seeds 627 to 780 seed 686 is the first to look
/// ahead (two months on). Since F7's need-aware reactions and secrets
/// (E9, 2026-12-15: a frame's secret lets a plant on short time be
/// drafted, and secrets are seeded monthly) seed 686 drafts as play begins
/// there; seed 1001 is the first after 797 to look ahead (two months on).
/// Since the law-impact and elections tuning (2026-12-15: 1001 on the
/// law-impact side, 731 on the elections side) seed 1001 drafts as play
/// begins there; seed 1242 is the first after it to look ahead (six months
/// on). Since need added to a police law's approval (2026-12-16, owner
/// decision 2) seed 1242 drafts as play begins; of seeds 1243 to 1377 and
/// 1401 to 1428 none looks ahead, and of 1701 on seed 1727 is the first to
/// (two months on). Since the tuning pass of 2026-12-17 (party loyalty
/// capped: the burn-in's votes moved) seed 1727 drafts as play begins; of
/// seeds 1728 to 1937 none holds both tests, and seed 1938 looks ahead.
/// Since the housing fix and the street repairs law (2026-12-22) 1938 drafts
/// as play begins; 1951 is the first after it to look ahead. Since a law's
/// labour-supply effect counts once (2026-12-23) 1951 drafts as play begins;
/// 2045 is the first after it to look ahead (two months on).
/// Since mines became rarer (DEC-119, 2026-12-26) 2045 drafts as play begins;
/// 2050 is the first after it to look ahead (a month on).
/// Since votes lost and won by argument (DEC-122, 2026-12-27: the burn-in's
/// votes moved) 2050 drafts as play begins; 2051 looks ahead (four months on).
const AHEAD: u64 = 2051;

/// Step a world's audition a message at a time: the draft, the furthest
/// month the scan reached, and the messages taken.
fn step_draft(s: &mut Session) -> (DraftView, u32, u32) {
    let mut steps = 0;
    let mut months = 0;
    let mut scanned = false;
    let stepped = loop {
        steps += 1;
        match send(s, 4, RequestBody::Query(QueryDto::DraftStep)) {
            ResponseBody::DraftProgress(p) => {
                assert!(p.done <= p.total, "{p:?}");
                assert!(!(scanned && p.scanning), "the scan came back: {p:?}");
                scanned |= !p.scanning;
                if p.scanning {
                    assert!(p.months >= months, "{p:?}");
                    months = p.months;
                }
            }
            ResponseBody::Draft(d) => break d,
            b => panic!("draft step: {b:?}"),
        }
        assert!(steps < 1_000, "the audition never ends");
    };
    (stepped, months, steps)
}

fn req(id: u32, body: RequestBody) -> String {
    serde_json::to_string(&Request {
        protocol_version: PROTOCOL_VERSION,
        request_id: id,
        body,
    })
    .unwrap()
}

/// A response's JSON, ok or not (a view that is refused must be refused
/// the same way after an audition too).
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

fn session_sized(seed: u64, size: WorldSizeDto) -> Session {
    let mut s = Session::new().unwrap();
    send(
        &mut s,
        1,
        RequestBody::NewGame(NewGameParams {
            seed,
            size,
            scenario: None,
            storyteller: None,
            local_knowledge: false,
            recent_openings: Vec::new(),
        }),
    );
    s
}

fn session(seed: u64) -> Session {
    session_sized(seed, WorldSizeDto::Small)
}

/// A small world of the shipped pack without the strike, for the scan's
/// look-ahead: with the strike, some town of every world qualifies as play
/// begins (pay behind prices and a union hall), so every draft holds three
/// kinds at month 0 and no world looks ahead (arcs batch 4, 2026-12-03:
/// none of small seeds 1-1080, medium 1-50, large 1-20). Without it, seed
/// `AHEAD` drafts two months on, as it did before. Since industries I3
/// (2026-12-09) the team is dropped too: it qualifies as play begins in
/// every world probed, so no world looked ahead with it.
fn session_ahead(seed: u64) -> Session {
    let mut b = Session::new().unwrap().content().clone();
    b.arcs
        .retain(|a| a.id != "arc.strike" && a.id != "arc.team");
    let mut s = Session::with_content(std::sync::Arc::new(b));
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

fn choose(s: &mut Session, index: u32) -> OverviewView {
    match send(s, 3, RequestBody::ChooseOpening { index }) {
        ResponseBody::GameStarted(o) => o,
        b => panic!("choose: {b:?}"),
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
    ]
}

fn read_all(s: &mut Session) -> Vec<String> {
    views()
        .into_iter()
        .enumerate()
        .map(|(i, q)| raw(s, 10 + i as u32, RequestBody::Query(q)))
        .collect()
}

#[test]
fn an_audition_leaves_the_game_and_every_view_as_they_were() {
    let mut s = session(SEED);
    let mut twin = session(SEED);
    let before = read_all(&mut s);
    let hash = s.engine().unwrap().state_hash();
    let log = s.engine().unwrap().command_log().len();
    let d = draft(&mut s);
    assert!(!d.openings.is_empty(), "seed {SEED} drafts nothing");
    assert_eq!(s.engine().unwrap().state_hash(), hash);
    assert_eq!(s.engine().unwrap().command_log().len(), log);
    let after = read_all(&mut s);
    for (q, (b, a)) in views().iter().zip(before.iter().zip(&after)) {
        assert_eq!(b, a, "{q:?} changed after an audition");
    }
    // The next turn is the one the game would have played: no stream was
    // drawn from, nothing waits to be applied.
    send(&mut s, 50, RequestBody::Command(CommandDto::EndTurn));
    send(&mut twin, 50, RequestBody::Command(CommandDto::EndTurn));
    assert_eq!(
        s.engine().unwrap().state_hash(),
        twin.engine().unwrap().state_hash()
    );
}

#[test]
fn the_same_seed_gives_the_same_draft_made_once_and_the_fixture_is_the_engines() {
    // A slice a message (a month of the forward scan, a frame, a third of
    // a fork): progress, the scan's months never going back, then the
    // draft; in a world that looks ahead, the scan's months too.
    // On the pack without the strike and the team (`session_ahead`): with
    // them, every world has three kinds as play begins and none looks ahead.
    let (_, months, _) = step_draft(&mut session_ahead(AHEAD));
    assert!(months > 0, "seed {AHEAD}: the scan never looked ahead");
    let mut s = session(SEED);
    let (stepped, _, steps) = step_draft(&mut s);
    assert!(steps > 3, "the audition took {steps} messages");
    // A second query reads the draft made (one message, no fork played).
    let a = draft(&mut s);
    assert_eq!(a, stepped);
    match send(&mut s, 5, RequestBody::Query(QueryDto::DraftStep)) {
        ResponseBody::Draft(d) => assert_eq!(d, a),
        b => panic!("a made draft answers its view: {b:?}"),
    }
    // To the last score, from another session of the same seed.
    let e = s.engine().unwrap();
    let p = Params::for_state(e.state());
    let one = audition::audition(e.state(), &e.content_arc(), p.clone()).unwrap();
    let t = session(SEED);
    let e2 = t.engine().unwrap();
    let two = audition::audition(e2.state(), &e2.content_arc(), p).unwrap();
    assert_eq!(audition::digest(&one), audition::digest(&two));
    assert_eq!(one, two);
    fixture(&format!("draft_{SEED}"), &a);
}

#[test]
fn each_opening_offered_is_a_day_0_fact_and_a_matter_that_built() {
    let mut offered = 0;
    for seed in [1, 2, SEED] {
        let mut s = session(seed);
        let e = s.engine().unwrap();
        let content = e.content_arc();
        let p = Params::for_state(e.state());
        // What the scan read before any fork was played.
        let scanned: Vec<_> = Audition::begin(e.state(), &content, p.clone())
            .unwrap()
            .candidates()
            .cloned()
            .collect();
        let d = audition::audition(e.state(), &content, p).unwrap();
        for a in d.offered() {
            offered += 1;
            assert!(
                scanned.contains(&a.candidate),
                "seed {seed}: {} at town {} is not as the scan read it",
                a.candidate.template,
                a.candidate.town.0
            );
            assert!(
                a.arrival.first_beat,
                "seed {seed}: drafted without a beat on turn 1"
            );
            let pa = a
                .forks
                .iter()
                .find(|f| f.kind == mandate_sim::standin::Kind::Passive)
                .unwrap();
            assert!(
                audition::escalates(content.arc(&a.candidate.template), &pa.trace),
                "seed {seed}: {} at town {} was drafted and never built",
                a.candidate.template,
                a.candidate.town.0
            );
            assert!(a.score.as_ref().is_some_and(|x| x.escalates));
        }
        // A last resort (the budget round) is offered only once every
        // other template that qualified is (the owner's rule, 2026-11-26).
        if d.offered().any(|a| a.candidate.last_resort) {
            for a in d.auditioned.iter().filter(|a| {
                !a.candidate.last_resort
                    && a.second_pass()
                    && a.score.as_ref().is_some_and(|x| x.escalates)
            }) {
                assert!(
                    d.offered()
                        .any(|o| o.candidate.template == a.candidate.template),
                    "seed {seed}: a last resort drafted before {}",
                    a.candidate.template
                );
            }
        }
        // The view is the draft's candidates, each with its line, and
        // names no score.
        let v = draft(&mut s);
        let views: Vec<(u32, String)> = v
            .openings
            .iter()
            .map(|o| (o.town, o.template.clone()))
            .collect();
        let chosen: Vec<(u32, String)> = d
            .offered()
            .map(|a| (a.candidate.town.0, a.candidate.template.clone()))
            .collect();
        assert_eq!(views, chosen);
        let e = s.engine().unwrap();
        let w = &e.state().world;
        for o in &v.openings {
            // The front page's picture, where the frame names one: somewhere
            // in the opening's own town (a place of it or a neighbourhood),
            // which the client finds in the town's layout, made from the
            // same places (`web/src/screens/draft/townPrintDraw.ts`), with
            // its caption.
            let framed = content
                .arc(&o.template)
                .and_then(|d| d.frame.as_ref())
                .is_some_and(|f| f.picture.is_some());
            assert_eq!(o.picture.is_some(), framed, "seed {seed}: {}", o.template);
            assert_eq!(o.picture_caption_key.is_some(), o.picture.is_some());
            let town = match o.picture {
                Some(OpeningPictureDto::Place { id }) => {
                    w.places.get(id as usize).map(|p| p.municipality.0)
                }
                Some(OpeningPictureDto::Hood { id } | OpeningPictureDto::Plot { id }) => {
                    w.neighborhoods.get(id as usize).map(|h| h.municipality.0)
                }
                None => Some(o.town),
            };
            assert_eq!(
                town,
                Some(o.town),
                "seed {seed}: {} pictures another town",
                o.template
            );
            assert!(
                o.pitch_key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("pitch-"))
            );
            assert!(o.post.is_some(), "seed {seed}: an opening without a seat");
            assert!(o.args.contains_key("place"));
            // The front page: its standfirst, the paper the town reads (its
            // own, else its region's) and the people in the story, named as
            // the line names them.
            assert!(
                o.standfirst_key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("pitch-"))
            );
            let paper = o.paper.as_ref().expect("a paper covers every town");
            assert!(!paper.place.is_empty() && paper.kind != "social");
            assert!(!o.cast.is_empty(), "seed {seed}: nobody in the story");
            for c in &o.cast {
                assert!(!c.name.is_empty() && !c.role_key.is_empty());
                assert_eq!(
                    o.args.get(&c.role),
                    Some(&c.name),
                    "seed {seed}: {}",
                    c.role
                );
            }
            // Each optional role says whether it is cast (`<role>_cast`),
            // so the line can name them only when they are.
            let def = content.arc(&o.template).unwrap();
            for r in def.roles.iter().filter(|r| r.optional) {
                let cast = o.args.contains_key(&r.id);
                let flag = o.args.get(&format!("{}_cast", r.id)).map(String::as_str);
                assert_eq!(
                    flag,
                    Some(if cast { "yes" } else { "no" }),
                    "seed {seed}: {} `{}`",
                    o.template,
                    r.id
                );
            }
        }
        let json = serde_json::to_string(&v).unwrap();
        for word in [
            "score",
            "agency",
            "escalation",
            "visibility",
            "pacing",
            "total",
        ] {
            assert!(!json.contains(word), "the draft view names `{word}`");
        }
    }
    assert!(offered > 0, "no world drafted anything");
}

/// A draft found by advancing the world opens on the game's own future:
/// the same advance on the real game is the audition's world, to the
/// state's hash.
#[test]
fn the_world_a_draft_opens_on_is_the_games_own_future() {
    // On the pack without the strike and the team (`session_ahead`): with
    // them, every world has three kinds as play begins and none looks ahead.
    let mut s = session_ahead(AHEAD);
    let e = s.engine().unwrap();
    let content = e.content_arc();
    let d = audition::audition(e.state(), &content, Params::for_state(e.state())).unwrap();
    assert!(d.months_ahead > 0, "seed {AHEAD} drafts as play begins");
    for i in 0..d.months_ahead {
        send(
            &mut s,
            60 + i,
            RequestBody::Command(CommandDto::AdvanceDays {
                days: audition::SCAN_STEP_DAYS,
            }),
        );
    }
    let st = s.engine().unwrap().state();
    assert_eq!(st.calendar.date, d.opens);
    let found = audition::scan(st, &content, &[]);
    for a in d.offered() {
        if a.arrival.stands {
            // The challenger's race is found by its own rule on the same world.
            let race = audition::race_candidate(st, &content, &[]);
            assert_eq!(race.as_ref(), Some(&a.candidate));
            continue;
        }
        assert!(found.contains(&a.candidate), "{:?}", a.candidate);
    }
}

/// The first-beat guarantee (STAGED_ARCS A8's acceptance): every opening
/// of every draft, opened on the real game, has a beat of its arc on offer
/// on turn 1 that the player is shown (Today's row for the arc counts it,
/// and its sheet lists it), and the arrival is the one the audition read.
#[test]
fn a_beat_on_turn_1_in_every_drafted_opening() {
    let worlds: Vec<(u64, WorldSizeDto)> = (1..=16)
        .map(|s| (s, WorldSizeDto::Small))
        .chain([11, 12, 13].map(|s| (s, WorldSizeDto::Medium)))
        .collect();
    let mut openings = 0;
    let mut empty = Vec::new();
    let mut sizes = [0u32; 4];
    let mut mix: std::collections::BTreeMap<String, u32> = Default::default();
    let mut kinds_mix: std::collections::BTreeMap<String, u32> = Default::default();
    let mut repeats = Vec::new();
    for (seed, size) in worlds {
        let mut s = session_sized(seed, size);
        let d = {
            let e = s.engine().unwrap();
            audition::audition(e.state(), &e.content_arc(), Params::for_state(e.state())).unwrap()
        };
        if d.openings.is_empty() {
            empty.push(seed);
        }
        // Three openings of three templates (owner, 2026-11-30); never one
        // template twice. Two only where the forward scan found no third
        // template in 36 months (counted below).
        let mut templates: Vec<&str> = d.offered().map(|a| a.candidate.template.as_str()).collect();
        let n = templates.len();
        templates.sort_unstable();
        templates.dedup();
        assert_eq!(
            templates.len(),
            n,
            "seed {seed} ({size:?}): a template twice"
        );
        assert!(n >= 2, "seed {seed} ({size:?}): {n} openings");
        if n < 3 {
            let kept: Vec<&str> = d
                .auditioned
                .iter()
                .map(|a| a.candidate.template.as_str())
                .collect();
            assert!(
                kept.iter().all(|t| templates.contains(t)),
                "seed {seed} ({size:?}): a third template was kept and not drafted"
            );
        }
        // Three different openings (owner, 2026-12-01): never two of one
        // kind (two papers about building homes) while the candidates kept
        // hold a third kind; the scan looks further for one before it
        // settles for a kind twice (counted below).
        let mut kinds: Vec<&str> = d.offered().map(|a| a.candidate.kind.as_str()).collect();
        kinds.sort_unstable();
        kinds.dedup();
        if kinds.len() < n {
            let mut kept: Vec<&str> = d
                .auditioned
                .iter()
                .map(|a| a.candidate.kind.as_str())
                .collect();
            kept.sort_unstable();
            kept.dedup();
            assert!(
                kept.len() < 3,
                "seed {seed} ({size:?}): a kind twice in {:?} with {kept:?} kept",
                d.offered()
                    .map(|a| a.candidate.template.as_str())
                    .collect::<Vec<_>>()
            );
            assert!(
                kept.iter().all(|k| kinds.contains(k)),
                "seed {seed} ({size:?}): a kind was kept and not drafted"
            );
            repeats.push(seed);
        }
        assert_eq!(
            audition::kinds_repeated(&d),
            n - kinds.len(),
            "seed {seed} ({size:?})"
        );
        sizes[n.min(3)] += 1;
        for t in &templates {
            *mix.entry(t.to_string()).or_insert(0) += 1;
        }
        for k in &kinds {
            *kinds_mix.entry(k.to_string()).or_insert(0) += 1;
        }
        let base = s.engine().unwrap();
        let mut first_opened = None;
        for (i, a) in d.offered().enumerate() {
            openings += 1;
            let mut e = Engine::from_state(base.state().clone(), base.content_arc()).unwrap();
            let choice = OpeningChoice {
                months_ahead: d.months_ahead,
                town: a.candidate.town.0,
                template: a.candidate.template.clone(),
            };
            let got = opening::open(&mut e, &choice).unwrap();
            let what = format!("seed {seed} ({size:?}) opening {i}: {}", choice.template);
            assert_eq!(got, a.arrival, "{what}: not the arrival the audition read");
            assert!(
                e.command_log().is_empty(),
                "{what}: the opening logged commands"
            );
            assert_eq!(e.state().calendar.turn, 0, "{what}");
            assert_eq!(
                mandate_sim::player::home(e.state()).map(|h| h.0),
                Some(choice.town)
            );
            let run = got.run.unwrap();
            let pocket = pocket_view(&e).unwrap();
            let row = pocket
                .arcs
                .iter()
                .find(|r| r.id == run.0)
                .unwrap_or_else(|| panic!("{what}: no row for the arc on Today"));
            assert!(row.open_beats > 0, "{what}: nothing to do in it on turn 1");
            let sheet = arc_view(&e, run.0).unwrap();
            assert!(!sheet.beats.is_empty(), "{what}: its sheet lists no beat");
            if i == 0 {
                first_opened = Some(e.state_hash());
            }
        }
        // And through the wire: the first opening chosen. The session
        // begins on the scan's world rather than advancing again: the
        // same game, to the hash.
        if !d.openings.is_empty() {
            draft(&mut s);
            choose(&mut s, 0);
            assert_eq!(
                Some(s.engine().unwrap().state_hash()),
                first_opened,
                "seed {seed} ({size:?}): the game begun on the scan's world is not the one opened"
            );
            let pocket = match send(&mut s, 6, RequestBody::Query(QueryDto::Pocket)) {
                ResponseBody::Pocket(p) => p,
                b => panic!("{b:?}"),
            };
            assert!(
                pocket.arcs.iter().any(|r| r.open_beats > 0),
                "seed {seed}: turn 1 shows no beat of the opening"
            );
        }
    }
    eprintln!(
        "{openings} openings drafted; worlds with none: {empty:?}; drafts of three {}, of two {}; {mix:?}; kinds {kinds_mix:?}; a kind twice in {repeats:?}",
        sizes[3], sizes[2]
    );
    // Never fewer than two: 19 of 19 worlds draft three since arcs batch 1 (2026-12-01; 17 of 19 on 2026-11-30).
    assert!(sizes[3] >= 15, "{sizes:?}");
    assert!(openings >= 16, "only {openings} openings in 19 worlds");
}

/// The forward scan as it was written before it was sliced (2026-11-30):
/// one loop, in one worker message. Kept here as the reference the slices
/// are held to: months ahead, candidates found, those kept with their
/// arrivals, and the hash of the world the forks are taken from. Since
/// draft variety (2026-12-01) a month is enough when it holds three kinds,
/// and the best month is the one with the most kinds, then templates
/// (each counted up to the draft's size).
type Kept = Vec<(audition::Candidate, opening::Arrival)>;

fn one_shot_scan(
    state: &mandate_sim::state::State,
    content: &std::sync::Arc<mandate_content::ContentBundle>,
    params: &Params,
) -> (u32, usize, Kept, String) {
    use mandate_sim::state::State;
    fn mix<'a>(cs: impl Iterator<Item = &'a audition::Candidate>, n: usize) -> (usize, usize) {
        let mut kinds: Vec<&str> = Vec::new();
        let mut templates: Vec<&str> = Vec::new();
        for c in cs {
            if !kinds.contains(&c.kind.as_str()) {
                kinds.push(&c.kind);
            }
            if !templates.contains(&c.template.as_str()) {
                templates.push(&c.template);
            }
        }
        (kinds.len().min(n), templates.len().min(n))
    }
    let mut base: Option<Engine> = None;
    let mut months_ahead = 0;
    type Best = ((usize, usize), u32, usize, Kept, Option<State>);
    let mut best: Option<Best> = None;
    let mut chosen: Option<Option<State>> = None;
    let (found, kept) = loop {
        let st = base.as_ref().map_or(state, |e| e.state());
        let found = audition::scan(st, content, &params.recent);
        let n = found.len();
        let could = mix(
            audition::keep(found.clone(), params.candidates).iter(),
            params.draft,
        );
        let have = best.as_ref().map_or((0, 0), |b| b.0);
        let kept = if could.0 >= params.draft || could > have {
            audition::keep_with(found, params.candidates, |c| {
                audition::arrival(st, content, c, &audition::Framed)
            })
        } else {
            Vec::new()
        };
        let got = mix(kept.iter().map(|k| &k.0), params.draft);
        if got.0 >= params.draft {
            break (n, kept);
        }
        if got > have {
            let world = base.as_ref().map(|e| e.state().clone());
            best = Some((got, months_ahead, n, kept, world));
        }
        if months_ahead >= params.scan_months {
            match best.take() {
                Some((_, m, n, kept, world)) => {
                    months_ahead = m;
                    chosen = Some(world);
                    break (n, kept);
                }
                None => break (n, Vec::new()),
            }
        }
        let e =
            base.get_or_insert_with(|| Engine::from_state(state.clone(), content.clone()).unwrap());
        e.apply(mandate_sim::Command::AdvanceDays {
            days: audition::SCAN_STEP_DAYS,
        })
        .unwrap();
        months_ahead += 1;
    };
    let hash = match chosen {
        Some(Some(world)) => world.hash(),
        Some(None) => state.hash(),
        None => base.map_or_else(|| state.hash(), |e| e.state_hash()),
    };
    (months_ahead, found, kept, hash)
}

/// The forward scan a slice a message is the one-shot scan, for every
/// world the first-beat guarantee is checked on: the same months ahead,
/// candidates, arrivals and world. A slice is at most `SCAN_SLICE` frames
/// tried or months advanced (so a message is bounded), and frames that
/// could not change the month's outcome are not tried; the forks after it
/// are the audition's as before.
#[test]
fn the_sliced_scan_is_the_one_shot_scan() {
    let worlds: Vec<(u64, WorldSizeDto)> = (1..=16)
        .map(|s| (s, WorldSizeDto::Small))
        .chain([11, 12, 13].map(|s| (s, WorldSizeDto::Medium)))
        .collect();
    let mut ahead = Vec::new();
    let mut frames = Vec::new();
    for (seed, size) in worlds {
        let s = session_sized(seed, size);
        let e = s.engine().unwrap();
        let content = e.content_arc();
        let params = Params::for_state(e.state());
        let hash = e.state_hash();
        let (months, found, kept, world) = one_shot_scan(e.state(), &content, &params);
        let mut scan = audition::Scan::new(&content, params.clone());
        let mut slices = 0u32;
        while !scan.step(e.state()).unwrap() {
            slices += 1;
            assert!(slices < 10_000, "seed {seed}: the scan never ends");
        }
        let what = format!("seed {seed} ({size:?})");
        // No slice did more than its share: every month to `months` was
        // advanced, and every frame tried counted.
        let units = months + scan.frames_tried();
        assert!(
            (slices + 1) * audition::SCAN_SLICE >= units,
            "{what}: {slices} slices for {units} units"
        );
        frames.push(scan.frames_tried());
        let a = scan.audition(e.state()).unwrap();
        assert_eq!(a.months_ahead(), months, "{what}: months ahead");
        assert_eq!(a.found(), found, "{what}: candidates found");
        // The challenger's race is auditioned after the scan's kept (found by
        // `race_candidate` on the draft's world, framed on the eve of its campaign).
        let (race, got): (Kept, Kept) = a
            .kept()
            .map(|(c, x)| (c.clone(), x.clone()))
            .partition(|(_, x)| x.stands);
        assert_eq!(got, kept, "{what}: candidates kept and their arrivals");
        assert!(race.len() <= 1, "{what}: one race at most");
        if let Some((c, _)) = race.first() {
            assert_eq!(
                audition::race_candidate(a.world(), &content, &params.recent).as_ref(),
                Some(c),
                "{what}: the race is found on the draft's world"
            );
        }
        assert_eq!(
            a.world().hash(),
            world,
            "{what}: the world the forks are taken from"
        );
        // Only read.
        assert_eq!(e.state_hash(), hash, "{what}: the scan changed the game");
        ahead.push(months);
    }
    eprintln!("months ahead: {ahead:?}; frames tried: {frames:?}");
}

fn save_of(s: &Session) -> Vec<u8> {
    s.export_save(&SaveRequestDto {
        run_id: "ab".repeat(16),
        revision: 1,
        parent_revision: None,
        device_id: "d".into(),
        saved_at: "2026-11-26T00:00:00Z".into(),
        run_mode: RunModeDto::Ironman,
    })
    .unwrap()
}

/// The same seed and choice give the same game: twice, through a save,
/// and replayed from the run file (which keeps the choice and the scores,
/// not the days the opening stepped).
#[test]
fn the_same_seed_and_choice_give_the_same_game_through_a_save() {
    let mut a = session(SEED);
    let mut b = session(SEED);
    let da = draft(&mut a);
    assert_eq!(da, draft(&mut b));
    let last = (da.openings.len() - 1) as u32;
    choose(&mut a, last);
    choose(&mut b, last);
    let want = &da.openings[last as usize];
    let st = a.engine().unwrap().state();
    assert_eq!(mandate_sim::player::home(st).map(|h| h.0), Some(want.town));
    assert_eq!(
        a.engine().unwrap().state_hash(),
        b.engine().unwrap().state_hash()
    );
    // A second choice, or a draft after the choice, is refused.
    let again: Response =
        serde_json::from_str(&raw(&mut a, 7, RequestBody::ChooseOpening { index: 0 })).unwrap();
    assert!(matches!(again.result, ResponseResult::Err { .. }));
    // Through a save: the same game, and the same next turn.
    let mut c = Session::new().unwrap();
    c.import_save(&save_of(&a)).unwrap();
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
    // The run file: the choice and the scores, and a replay from it.
    let core: serde_json::Value = serde_json::from_str(&a.report_core().unwrap()).unwrap();
    let log = &core["log"];
    assert_eq!(log["new_game"]["opening"]["town"], want.town);
    assert_eq!(
        log["new_game"]["opening"]["template"],
        want.template.as_str()
    );
    assert!(
        log["draft"]["candidates"]
            .as_array()
            .is_some_and(|c| !c.is_empty())
    );
    assert!(log["draft"]["candidates"][0]["total"].is_number());
    let out: serde_json::Value =
        serde_json::from_str(&c.replay_report(&a.report_core().unwrap(), None).unwrap()).unwrap();
    assert!(out["divergence"].is_null(), "the replay parted: {out}");
    assert_eq!(out["state_hash"], h.as_str());
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/components/fixtures/draft")
}

fn fixture(name: &str, v: &DraftView) {
    let path = fixture_dir().join(format!("{name}.json"));
    let json = serde_json::to_string_pretty(v).unwrap() + "\n";
    if std::env::var("MANDATE_WRITE_FIXTURES").is_ok() {
        std::fs::create_dir_all(fixture_dir()).unwrap();
        std::fs::write(&path, json).unwrap();
    } else {
        let on_disk = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{} missing: write the fixtures", path.display()));
        let back: DraftView = serde_json::from_str(&on_disk)
            .unwrap_or_else(|e| panic!("{} no longer reads as today's view: {e}", path.display()));
        assert_eq!(&back, v, "{} is stale: write the fixtures", path.display());
    }
}
