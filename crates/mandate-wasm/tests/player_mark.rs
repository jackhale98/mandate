//! The player's mark (M6 checklist, "The player's impact", item 3, "make it
//! visible"): the career card and the turn's passage name what changed in
//! the town because of the player, from what the engine keeps for their
//! acts, and nothing they did not do.
//!
//! - a homes programme the player brought in with an area names the homes
//!   started in that district (its ledger's exact count), on the card and,
//!   as its first home starts, in the passage; the same programme voted for
//!   says so;
//! - the same law with no sponsor and no vote from the player is not
//!   theirs: no line;
//! - a passive player whose town passes laws has an empty card and passage;
//! - the player's own bill, drafted and introduced as the town hall's panel
//!   does, is named in the passage of the turn it passes, and on the card;
//! - a story the player had a hand in is still theirs on the card more
//!   than four years after it ended, when the log has forgotten its beats
//!   (the Legacy record noted the run, `ActState::hands`);
//! - every key a line names is in the English locale;
//! - the web builds against the first test's card and the passage's lines
//!   (`web/src/components/fixtures/card/with_impact.json`, `passage_impact.json`).
//!
//! The laws of the first tests are put on the statute book as the lab puts
//! them (as `law_marks.rs` does), with the player's sponsorship or vote set
//! as the commands would set it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_core::math::PortableFloat;
use mandate_protocol::{
    CardInputs, ImpactLineView, MARK_LINE_HOMES, PASSAGE_LINES, card_impact, career_card_view,
    impact_lines, overview, passage_impact,
};
use mandate_sim::policy::{Clause, PolicyInstance, PolicyInstanceId, PolicyStatus};
use mandate_sim::world::NeighborhoodId;
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};
use std::path::{Path, PathBuf};

/// A small world whose home town has several districts (`law_marks.rs`).
const SEED: u64 = 3;
/// Turns a test waits for a programme's first homes.
const WAIT: u32 = 24;

#[derive(Clone, Copy, PartialEq)]
enum By {
    Sponsor,
    Vote,
    Nobody,
}

/// Enact a homes programme of the home town now, backed as `by` says.
fn homes_law(e: &mut Engine, units: f64, area: Option<NeighborhoodId>, by: By) -> PolicyInstanceId {
    let town = kit::home(e);
    let me = e.state().player.as_ref().unwrap().politician;
    let mut id = PolicyInstanceId(0);
    e.setup(|st| {
        id = st.policy.ids.alloc();
        let date = st.calendar.date;
        st.policy.instances.push(PolicyInstance {
            id,
            template: "policy.affordable_housing".into(),
            tier: mandate_content::TierKey::Local,
            jurisdiction: town.0,
            sponsor: (by == By::Sponsor).then_some(me),
            params: [("units".to_string(), units)].into_iter().collect(),
            clauses: area
                .map(|h| {
                    vec![Clause::Area {
                        neighborhoods: vec![h],
                    }]
                })
                .unwrap_or_default(),
            status: PolicyStatus::Enacted,
            stage: 1,
            next_stage_on: None,
            votes: Vec::new(),
            introduced_on: Some(date),
            enacted_on: Some(date),
            progress: 0.0,
            awareness: 0.1,
            end_reason: None,
            cause: None,
            ledger: Default::default(),
            family: None,
            estimate: None,
            claims: None,
            fit: None,
        });
        if by == By::Vote {
            st.politics.declared_votes.insert((me.0, id.0), 1);
        }
    });
    id
}

/// Fund a law in full once the town has appropriated for it.
fn fund(e: &mut Engine, id: PolicyInstanceId) {
    e.setup(|st| {
        if let Some(a) = st.finance.appropriations.get_mut(&id.0) {
            a.funded_share = 1.0;
        }
    });
}

/// The home town's smallest district by homes (a programme there shows).
fn smallest(e: &Engine) -> NeighborhoodId {
    let st = e.state();
    let h = &st.economy.munis[kit::home(e).index()].housing;
    h.hoods
        .iter()
        .min_by(|a, b| a.stock.pcmp(&b.stock).then(a.hood.cmp(&b.hood)))
        .map(|x| x.hood)
        .unwrap()
}

fn homes_started(e: &Engine, id: PolicyInstanceId) -> f64 {
    e.state()
        .policy
        .get(id)
        .and_then(|p| p.ledger.get("homes_started").copied())
        .unwrap_or(0.0)
}

fn line_of(lines: &[ImpactLineView], id: PolicyInstanceId, kind: &str) -> Option<ImpactLineView> {
    lines
        .iter()
        .find(|l| l.law == Some(id.0) && l.kind == kind)
        .cloned()
}

/// End turns, funding the law, until its first homes have started; the
/// passage's lines of each turn. Panics if none start within [`WAIT`].
fn play_to_first_homes(e: &mut Engine, id: PolicyInstanceId) -> Vec<Vec<ImpactLineView>> {
    let mut passages = Vec::new();
    for _ in 0..WAIT {
        kit::end_turn(e);
        fund(e, id);
        passages.push(passage_impact(e));
        if homes_started(e, id) >= 1.0 {
            return passages;
        }
    }
    panic!("no homes started within {WAIT} turns");
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/components/fixtures/card")
}

/// A view the web builds against: written with `MANDATE_WRITE_FIXTURES`,
/// else checked against the file.
fn fixture<T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(
    name: &str,
    v: &T,
) {
    let path = fixture_dir().join(format!("{name}.json"));
    let json = serde_json::to_string_pretty(v).unwrap() + "\n";
    if std::env::var("MANDATE_WRITE_FIXTURES").is_ok() {
        std::fs::create_dir_all(fixture_dir()).unwrap();
        std::fs::write(&path, json).unwrap();
    } else {
        let on_disk = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{} missing: write the fixtures", path.display()));
        let back: T = serde_json::from_str(&on_disk)
            .unwrap_or_else(|e| panic!("{} no longer reads as today's view: {e}", path.display()));
        assert_eq!(&back, v, "{} is stale: write the fixtures", path.display());
    }
}

/// Every Fluent key a line names, with those its arguments name.
fn keys(lines: &[ImpactLineView]) -> Vec<String> {
    let mut out = Vec::new();
    for l in lines {
        for t in [&l.change, &l.cause] {
            out.push(t.key.clone());
            out.extend(
                t.args
                    .iter()
                    .filter(|(k, _)| k.ends_with("_key"))
                    .map(|(_, v)| v.clone()),
            );
        }
    }
    out
}

fn assert_in_locale(e: &Engine, lines: &[ImpactLineView]) {
    let ftl = e.content().locale_text("en");
    for k in keys(lines) {
        assert!(
            ftl.lines().any(|l| l.starts_with(&format!("{k} ="))),
            "{k} is not in the English locale"
        );
    }
}

#[test]
fn a_homes_law_the_player_brings_in_names_the_homes_started_in_its_district() {
    let mut e = world(&no_arcs(), SEED);
    let here = smallest(&e);
    let name = e.state().world.neighborhoods[here.index()].name.clone();
    let id = homes_law(&mut e, 600.0, Some(here), By::Sponsor);
    let passages = play_to_first_homes(&mut e, id);

    // The card: the homes started there, by the ledger's exact count, and
    // who brought the law in.
    let card = card_impact(&e);
    let homes = line_of(&card, id, MARK_LINE_HOMES).expect("the card names the homes");
    assert_eq!(homes.change.key, "mark-homes-district");
    assert_eq!(homes.change.args["district"], name);
    assert_eq!(homes.hood, Some(here.0));
    let started = homes_started(&e, id);
    assert_eq!(homes.count, (started + 0.5).floor() as u32);
    assert_eq!(homes.change.args["count"], homes.count.to_string());
    assert_eq!(homes.cause.key, "mark-by-sponsored");
    assert_eq!(homes.cause.args["policy_key"], "policy-affordable-housing");
    // The passage of the turn the first home started names it.
    assert!(
        passages
            .last()
            .is_some_and(|p| line_of(p, id, MARK_LINE_HOMES).is_some()),
        "{passages:?}"
    );
    assert!(passages.iter().all(|p| p.len() <= PASSAGE_LINES));
    assert_in_locale(&e, &card);
    // The passages' lines up to the first home, for the web's passage test
    // (`TurnPassage.test.tsx`).
    let told: Vec<ImpactLineView> = passages.iter().flatten().cloned().collect();
    assert_in_locale(&e, &told);
    fixture("passage_impact", &told);

    // The next turn with no new hundred passed is quiet about it.
    kit::end_turn(&mut e);
    fund(&mut e, id);
    if homes_started(&e, id) < 100.0 {
        assert!(line_of(&passage_impact(&e), id, MARK_LINE_HOMES).is_none());
    }

    // The overview carries the passage's lines; the card the card's.
    assert_eq!(overview(&e).impact.unwrap_or_default(), passage_impact(&e));
    e.apply(Command::StepAway).unwrap();
    let c = career_card_view(
        &e,
        &CardInputs {
            ratings: &[],
            opening_rating: None,
            opening: None,
            code: None,
        },
    )
    .expect("a card once the player steps away");
    assert_eq!(c.impact, card_impact(&e));
    assert!(line_of(&c.impact, id, MARK_LINE_HOMES).is_some());
    fixture("with_impact", &c);
}

#[test]
fn a_homes_law_the_player_voted_for_says_so_and_one_they_did_not_is_not_theirs() {
    // A world each: the second law of a kind would replace the first
    // (2026-12-23).
    let played = |by: By| {
        let mut e = world(&no_arcs(), SEED);
        let id = homes_law(&mut e, 300.0, None, by);
        for _ in 0..WAIT {
            kit::end_turn(&mut e);
            fund(&mut e, id);
            if homes_started(&e, id) >= 1.0 {
                break;
            }
        }
        assert!(homes_started(&e, id) >= 1.0);
        (e, id)
    };
    let (e, theirs) = played(By::Nobody);
    let lines = impact_lines(&e);
    assert!(
        lines.iter().all(|l| l.law != Some(theirs.0)),
        "a law the player did not back: {lines:?}"
    );
    let (e, voted) = played(By::Vote);
    let lines = impact_lines(&e);
    let homes = line_of(&lines, voted, MARK_LINE_HOMES).expect("the voted law's homes");
    // No area: across the town.
    assert_eq!(homes.change.key, "mark-homes-town");
    assert_eq!(homes.hood, None);
    assert_eq!(homes.cause.key, "mark-by-voted");
    assert_in_locale(&e, &lines);
}

#[test]
fn a_passive_player_s_card_names_nothing() {
    // An idle world whose town passes laws of its own (the law-marks seed).
    let seed = mandate_seeds::seed("law_mark_at_home_early");
    let mut e = world(&std::sync::Arc::new(kit::pack()), seed);
    let began = e.state().calendar.date;
    for _ in 0..mandate_seeds::requirements::LAW_MARK_TURNS {
        if e.state().act.over() {
            break;
        }
        kit::end_turn(&mut e);
        assert_eq!(passage_impact(&e), Vec::new());
        assert_eq!(overview(&e).impact, None);
    }
    let town = kit::home(&e).0;
    assert!(
        e.state()
            .policy
            .instances
            .iter()
            .any(|p| p.jurisdiction == town && p.enacted_on.is_some_and(|d| d >= began)),
        "the town passed no law: the test would prove nothing"
    );
    assert_eq!(impact_lines(&e), Vec::new());
    assert_eq!(e.state().act.hands, Vec::<u32>::new(), "no story's beat");
    if !e.state().act.over() {
        e.apply(Command::StepAway).unwrap();
    }
    let c = career_card_view(
        &e,
        &CardInputs {
            ratings: &[],
            opening_rating: None,
            opening: None,
            code: None,
        },
    )
    .unwrap();
    assert_eq!(c.impact, Vec::new());
}

#[test]
fn the_player_s_own_bill_is_named_the_turn_it_passes_and_on_the_card() {
    let seed = mandate_seeds::seed("player_homes_bill_builds_early");
    let (mut e, id, _turn) = mandate_seeds::requirements::player_homes_bill(
        seed,
        mandate_seeds::requirements::PLAYER_BILL_TURNS,
    )
    .unwrap();
    let id = PolicyInstanceId(id);
    let passage = passage_impact(&e);
    let line = passage
        .iter()
        .find(|l| l.law == Some(id.0))
        .expect("the passage names the bill");
    assert!(line.cause.key.starts_with("mark-by-sponsored"), "{line:?}");
    assert_eq!(overview(&e).impact.unwrap_or_default(), passage);
    assert_in_locale(&e, &passage);
    e.apply(Command::StepAway).unwrap();
    let c = career_card_view(
        &e,
        &CardInputs {
            ratings: &[],
            opening_rating: None,
            opening: None,
            code: None,
        },
    )
    .unwrap();
    assert!(
        c.impact.iter().any(|l| l.law == Some(id.0)),
        "{:?}",
        c.impact
    );

    // Played on: once paid for and under way, its first homes are news,
    // across the town (the bill has no area), and on the card.
    let (e, id, _turn) = mandate_seeds::requirements::player_homes_bill_homes(
        seed,
        mandate_seeds::requirements::PLAYER_HOMES_TURNS,
    )
    .unwrap();
    let id = PolicyInstanceId(id);
    let homes = line_of(&passage_impact(&e), id, MARK_LINE_HOMES).expect("the first homes");
    assert_eq!(homes.change.key, "mark-homes-town");
    assert_eq!(homes.cause.key, "mark-by-sponsored");
    assert!(homes.count >= 1);
    assert_eq!(line_of(&card_impact(&e), id, MARK_LINE_HOMES), Some(homes));
}

/// The sinkhole's arc alone, the ground giving way only where the test
/// plants it (as `scars.rs` plays it).
fn sinkhole_world() -> Engine {
    let mut b = (*kit::only(&[mandate_protocol::SINKHOLE_ARC])).clone();
    b.economy.hazards.subsidence.chance = 0.0;
    let mut e = world(
        &std::sync::Arc::new(b),
        mandate_seeds::seed("home_over_old_workings"),
    );
    let town = kit::home(&e).0;
    let max = e.content().director.chance.hazard_max_defer_days;
    e.setup(|st| {
        let drawn = mandate_core::SimDate(st.calendar.date.0.saturating_sub(max + 1));
        st.environment
            .deferred
            .push(mandate_sim::environment::DeferredHazard {
                municipality: town,
                kind: mandate_sim::environment::HazardKind::Subsidence,
                severity: 0.9,
                drawn,
                hold_event: None,
            });
    });
    kit::raised(&mut e, mandate_protocol::SINKHOLE_ARC);
    e
}

#[test]
fn a_story_the_player_saw_through_is_named_by_its_headline_and_one_left_alone_is_not() {
    // Engaged: the street is rebuilt (an exit with a Legacy line), and the
    // player took the story's levers.
    let mut e = sinkhole_world();
    let played = kit::play(
        &mut e,
        mandate_protocol::SINKHOLE_ARC,
        kit::Policy::BEST,
        40,
    );
    let exit = played.exit.expect("the run ended");
    assert!(["settled", "moved"].contains(&exit.as_str()), "{exit}");
    let lines = impact_lines(&e);
    let story = lines
        .iter()
        .find(|l| l.kind == mandate_protocol::MARK_LINE_STORY)
        .unwrap_or_else(|| panic!("no story line: {lines:?}"));
    assert_eq!(story.arc, played.run.map(|r| r.0));
    assert_eq!(story.change.key, "mark-story");
    assert_eq!(
        story.change.args["headline_key"],
        format!("headline-arc-sinkhole-{exit}")
    );
    assert_eq!(story.cause.key, "mark-by-story");
    assert!(
        card_impact(&e).contains(story),
        "a story's exit ranks first"
    );
    assert_in_locale(&e, &lines);

    // Left alone: the street is condemned (no Legacy line), and nothing is
    // the player's.
    let mut e = sinkhole_world();
    let played = kit::play(
        &mut e,
        mandate_protocol::SINKHOLE_ARC,
        kit::Policy::PASSIVE,
        40,
    );
    assert_eq!(played.exit.as_deref(), Some("condemned"));
    assert_eq!(impact_lines(&e), Vec::new());
}

#[test]
fn a_story_the_player_had_a_hand_in_is_credited_on_the_card_for_the_whole_run() {
    use mandate_sim::policy::backing;
    use mandate_sim::spine::prune::ROUTINE_DAYS;
    let mut e = sinkhole_world();
    let played = kit::play(
        &mut e,
        mandate_protocol::SINKHOLE_ARC,
        kit::Policy::BEST,
        40,
    );
    let exit = played.exit.expect("the run ended");
    assert!(["settled", "moved"].contains(&exit.as_str()), "{exit}");
    let arc = played.run.expect("a run").0;
    let ended = kit::summary_of(&e, mandate_protocol::SINKHOLE_ARC)
        .expect("its summary")
        .ended;
    // The turn's end read the beats into the record.
    kit::end_turn(&mut e);
    assert_eq!(e.state().act.hands, vec![arc], "the record noted the run");
    // On, passive, until the log has forgotten every beat of it (four
    // years): its credit then rests on the record alone.
    let mut turns = 0;
    while backing::hand_in_arc(&e.state().events, arc)
        || ended.days_until(e.state().calendar.date) <= ROUTINE_DAYS
    {
        kit::end_turn(&mut e);
        turns += 1;
        assert!(turns < 400, "the log still keeps a beat of the run");
    }
    if !e.state().act.over() {
        e.apply(Command::StepAway).unwrap();
    }
    let c = career_card_view(
        &e,
        &CardInputs {
            ratings: &[],
            opening_rating: None,
            opening: None,
            code: None,
        },
    )
    .unwrap();
    let story = c
        .impact
        .iter()
        .find(|l| l.kind == mandate_protocol::MARK_LINE_STORY)
        .unwrap_or_else(|| panic!("no story line on the card: {:?}", c.impact));
    assert_eq!(story.arc, Some(arc));
    assert_eq!(story.cause.key, "mark-by-story");
    assert_eq!(
        story.change.args["headline_key"],
        format!("headline-arc-sinkhole-{exit}")
    );
    assert_eq!(story.on, mandate_protocol::DateView::of(ended));
}
