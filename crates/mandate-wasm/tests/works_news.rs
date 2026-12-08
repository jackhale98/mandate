//! Works you can see, rest (DEC-099 §4; M6 checklist, "Works you can see,
//! rest"): a works the player pushed is news. Each step of a works project
//! is logged (`EventKind::Works`, the works' own thread on the spine) with
//! what led to it; Today lists a works of the player's patch whose news is
//! recent (`PocketView.works`) with "See it" (the streets its site stands
//! on, the site the street lays by the same works id) and "Why?" (its
//! event).
//!
//! The player drafts a family bill that builds a works (as the town hall's
//! panel does), and it is enacted at once; the test funds it in full, as
//! the policy families' tests do, so the works is built in its months.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::{MARK_WORKS, WorksNewsView, pocket_view, town_state_view, why_view};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::events::EventKind;
use mandate_sim::places::Location;
use mandate_sim::player::knowledge::{self, Level, Subject};
use mandate_sim::policy::families::FamilyInstanceId;
use mandate_sim::policy::works::{WorksNews, WorksStage};
use mandate_sim::policy::{PolicyInstanceId, PolicyStatus};
use mandate_sim::spine::{Cause, Thread};
use mandate_sim::world::{Jurisdiction, PlaceKind};
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};
use std::collections::BTreeMap;

/// Families whose bill builds a works in a neighbourhood the kit draws.
const FAMILIES: [&str; 2] = ["family.community_centre", "family.flood_wall"];
/// Turns to wait for the works to open (a year and a half of building, and
/// the budget year's money).
const OPEN_TURNS: u32 = 80;

/// An open proposal of a works family in the player's town (searching
/// seeds), with its engine.
fn game_with_works() -> (Engine, FamilyInstanceId, u64) {
    let c = no_arcs();
    for seed in 1..60 {
        let mut e = world(&c, seed);
        for _ in 0..4 {
            kit::end_turn(&mut e);
        }
        let town = kit::town(&e);
        let open = e
            .state()
            .policy
            .families
            .instances
            .iter()
            .find(|i| i.is_open() && i.at == town && FAMILIES.contains(&i.family.as_str()))
            .map(|i| i.id);
        if let Some(id) = open {
            return (e, id, seed);
        }
    }
    panic!("no seed opens a works family at home");
}

/// The player knows the proposal, stands in the town hall, drafts it, and
/// it is law now.
fn pushed(e: &mut Engine, proposal: FamilyInstanceId) -> PolicyInstanceId {
    e.setup(|s| {
        knowledge::teach_one(
            s,
            Subject::Proposal { proposal },
            Level::Known,
            knowledge::Source::Lab,
        );
        let town = s.player.as_ref().unwrap().home();
        let hall = s
            .world
            .places
            .iter()
            .find(|p| p.municipality == town && p.kind == PlaceKind::TownHall)
            .map(|p| p.id)
            .expect("a town hall");
        s.player.as_mut().unwrap().location = Location::Place { place: hall };
    });
    let out = e
        .apply(Command::Player(PlayerCommand::DraftFamily {
            proposal: proposal.0,
            choices: BTreeMap::new(),
            params: BTreeMap::new(),
            sponsor: None,
        }))
        .unwrap();
    let bill = PolicyInstanceId(out.result.unwrap().created.unwrap());
    // Introduced as the panel routes it (the bill's thread opens), then
    // passed at once.
    let introduce = e.route(PlayerCommand::IntroducePolicy { policy: bill.0 });
    e.apply(introduce).unwrap();
    let me = e.state().player.as_ref().unwrap().politician;
    e.setup(|s| {
        let date = s.calendar.date;
        let p = s.policy.get_mut(bill).unwrap();
        assert_eq!(p.sponsor, Some(me), "the player's own bill");
        p.status = PolicyStatus::Enacted;
        p.introduced_on.get_or_insert(date);
        p.enacted_on = Some(date);
    });
    bill
}

fn fund(e: &mut Engine, bill: PolicyInstanceId) {
    e.setup(|s| {
        if let Some(a) = s.finance.appropriations.get_mut(&bill.0) {
            a.funded_share = 1.0;
        }
    });
}

/// The works news of Today about one works.
fn news(e: &Engine, works: u32) -> Option<WorksNewsView> {
    pocket_view(e)
        .unwrap()
        .works
        .into_iter()
        .find(|w| w.id == works)
}

/// The works' events, in order: (news, its causes).
fn logged(e: &Engine, works: u32) -> Vec<(WorksNews, Vec<Cause>)> {
    e.state()
        .events
        .iter()
        .filter_map(|x| match &x.kind {
            EventKind::Works {
                works: w, stage, ..
            } if *w == works => Some((*stage, x.causes.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn a_works_the_player_pushed_is_news_until_it_opens_and_see_it_finds_its_site() {
    let (mut e, proposal, seed) = game_with_works();
    let bill = pushed(&mut e, proposal);
    let mut opened = None;
    let mut seen_building = false;
    for _ in 0..OPEN_TURNS {
        kit::end_turn(&mut e);
        fund(&mut e, bill);
        // No contractor fails it here (that stall is the other test's kind).
        e.setup(|s| {
            for w in s
                .policy
                .works
                .projects
                .iter_mut()
                .filter(|w| w.policy == bill)
            {
                w.contractor_risk = 0.0;
            }
        });
        let Some(w) = e
            .state()
            .policy
            .works
            .projects
            .iter()
            .find(|w| w.policy == bill)
            .cloned()
        else {
            continue;
        };
        assert!(
            !w.stage.is_stalled(),
            "seed {seed}: funded in full, it never stalls: {:?}",
            w.stage
        );
        let n = news(&e, w.id.0);
        if w.stage == WorksStage::Building {
            // While building, Today says so with its percent (its latest news:
            // approved or begun, while recent).
            if let Some(n) = &n {
                assert_eq!(n.stage, "building");
                assert!(n.progress < 100);
                seen_building = true;
            }
        }
        if matches!(w.stage, WorksStage::Open { .. }) {
            opened = Some((w, n.expect("Today names the works the turn it opens")));
            break;
        }
    }
    let (w, n) = opened.unwrap_or_else(|| panic!("seed {seed}: the works opened"));
    assert!(seen_building, "Today told of it while it was built");

    // The log: approved (caused by the law), begun (the money), opened.
    let log = logged(&e, w.id.0);
    let steps: Vec<WorksNews> = log.iter().map(|x| x.0).collect();
    assert_eq!(
        steps,
        vec![WorksNews::Approved, WorksNews::Began, WorksNews::Opened],
        "seed {seed}"
    );
    let approved = &log[0].1;
    let bill_events: Vec<u32> = e
        .state()
        .events
        .iter()
        .filter(|x| {
            mandate_sim::spine::thread(&x.kind, x.date).map(|t| t.0) == Some(Thread::Bill(bill.0))
        })
        .map(|x| x.id.0)
        .collect();
    assert!(
        approved
            .iter()
            .any(|c| c.event().is_some_and(|(id, _)| bill_events.contains(&id.0))),
        "approved because the law passed: {approved:?}"
    );
    assert!(log.iter().all(|(_, c)| !c.is_empty()));

    // Today: the opening, the player's own law, "See it" to its streets.
    assert_eq!(n.news, "opened");
    assert_eq!(n.text.key, "event-works-opened");
    assert_eq!(n.mine.as_deref(), Some("sponsored"));
    assert_eq!(n.stage, "open");
    assert_eq!(n.progress, 100);
    assert_eq!(n.hood, w.hood.0);
    let see = n.see.as_ref().expect("its streets can be walked to");
    assert_eq!(
        see.location,
        mandate_protocol::LocationDto::of(Location::Street {
            neighborhood: w.hood
        })
    );
    // The web's fixture (`WorksNews.test.tsx`): Today's works the turn it
    // opened. Written with `MANDATE_WRITE_FIXTURES=1`; else it must still
    // read as today's view.
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/components/fixtures/pocket/works.json");
    let today = pocket_view(&e).unwrap().works;
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        let mut text = serde_json::to_string_pretty(&today).unwrap();
        text.push('\n');
        std::fs::write(&file, text).unwrap();
    }
    let on_disk: Vec<WorksNewsView> = serde_json::from_str(
        &std::fs::read_to_string(&file).expect("MANDATE_WRITE_FIXTURES=1 writes works.json"),
    )
    .expect("the fixture no longer reads as the view: write the fixtures again");
    assert!(on_disk.iter().any(|x| x.news == "opened"));
    let head = e.state().events.head(Thread::Works(w.id.0)).unwrap();
    assert_eq!(n.event, head.0, "\"Why?\" asks about its opening");
    assert!(why_view(&e, n.event, None).is_some());

    // The street lays a site for the same works: "See it" walks there.
    let town = town_state_view(&e, kit::home(&e).0).unwrap();
    let site = town
        .neighborhoods
        .iter()
        .filter(|h| h.id == w.hood.0)
        .flat_map(|h| h.marks.clone().unwrap_or_default())
        .filter(|m| m.kind == MARK_WORKS)
        .find_map(|m| m.works)
        .expect("the kit draws its site");
    assert_eq!(site.id, n.id);
    assert_eq!(site.stage, "open");

    // Walking there, the player is on its streets.
    e.apply(Command::Player(PlayerCommand::MoveTo {
        location: Location::Street {
            neighborhood: w.hood,
        },
    }))
    .unwrap();
    assert!(news(&e, w.id.0).unwrap().here);

    // Not a reason anyone needs the player: no "Needs you" row for it.
    let p = pocket_view(&e).unwrap();
    assert!(p.needs_you.iter().all(|x| x.title_key != n.text.key));

    // News fades: four turns on, Today no longer lists it.
    for _ in 0..4 {
        kit::end_turn(&mut e);
    }
    assert!(news(&e, w.id.0).is_none(), "old news leaves Today");
}

/// A works outside the player's patch and not of their law is not in
/// Today; one stalled by its law's end says why.
#[test]
fn a_stall_is_news_with_its_cause_and_only_in_the_players_patch() {
    let (mut e, proposal, seed) = game_with_works();
    let bill = pushed(&mut e, proposal);
    let mut id = None;
    for _ in 0..12 {
        kit::end_turn(&mut e);
        fund(&mut e, bill);
        id = e
            .state()
            .policy
            .works
            .projects
            .iter()
            .find(|w| w.policy == bill && w.stage == WorksStage::Building)
            .map(|w| w.id);
        if id.is_some() {
            break;
        }
    }
    let id = id.unwrap_or_else(|| panic!("seed {seed}: building began"));
    e.setup(|s| {
        let p = s.policy.get_mut(bill).unwrap();
        p.status = PolicyStatus::Ended;
        p.end_reason = Some(mandate_sim::policy::EndReason::Repealed);
    });
    for _ in 0..3 {
        kit::end_turn(&mut e);
    }
    let n = news(&e, id.0).expect("a stall is news");
    assert_eq!(n.news, "stalled");
    assert_eq!(n.text.key, "event-works-stalled-law");
    assert_eq!(n.stage, "stalled");
    let log = logged(&e, id.0);
    assert_eq!(log.last().map(|x| x.0), Some(WorksNews::Stalled));

    // Moved out of the player's patch (another town's works, not their
    // law): not in Today.
    let other = e
        .state()
        .world
        .municipalities
        .iter()
        .map(|m| m.id)
        .find(|m| *m != kit::home(&e))
        .unwrap();
    e.setup(|s| {
        let w = s
            .policy
            .works
            .projects
            .iter_mut()
            .find(|w| w.id == id)
            .unwrap();
        w.at = Jurisdiction::town(other);
        s.policy.get_mut(bill).unwrap().sponsor = None;
    });
    assert!(news(&e, id.0).is_none());
}
