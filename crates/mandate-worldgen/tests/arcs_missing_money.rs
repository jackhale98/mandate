#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The missing money (STAGED_ARCS §8 item 7; DEC-109, DEC-115, DEC-030):
//! money goes missing from a town's accounts, the audit finds it as the
//! budget year turns (or an inquiry sooner), and whoever signed for it
//! took it or lost it to an error, decided as it went missing.
//!
//! - The mechanism: a shortfall is a real loss the books carry (in a twin
//!   of a world, the year closes that much poorer); the audit finds it as
//!   the year turns; a theft is a hidden fact about the signer, an error
//!   none; an inquiry reports what it found, and a theft found comes out
//!   as a story; in a world left to run, money goes missing by itself.
//! - The arc: raised by a case at the player's home with its own people;
//!   a passive player and an engaged one reach different exits, a theft's
//!   and an error's, and the difference is in the world (the money
//!   recovered, the story out); the contrarian keeps it quiet.
//! - One hash: the engaged game twice, and through save and load.
//!
//! The case is the lab's (`finance::audit::plant`, as the grader plants
//! it), with whether it was taken forced, so that each exit is reached in
//! one world; the draw's own decision is the month's in a world left to
//! run.

use mandate_content::CaseFinding;
use mandate_sim::Engine;
use mandate_sim::arcs::beats;
use mandate_sim::events::EventKind;
use mandate_sim::finance::{FiscalNews, audit};
use mandate_sim::world::Jurisdiction;
use mandate_testkit::{self as kit, Kind, Policy, Scene, no_arcs, only, world};

const ARC: &str = "arc.missing_money";
/// A small world whose home town casts every role (a signer who is not
/// the player, a member to ask, the town hall).
const SEED: u64 = 3;
/// Turns enough for the longest path: the signs until the year turns
/// (about four months), the find and the turn (up to eleven weeks), then
/// the inquiry or a quiet half year.
const TURNS: u32 = 40;

/// Plant a case at the player's home: taken or lost to an error.
fn plant(e: &mut Engine, theft: bool) -> u32 {
    let c = e.content_arc();
    let at = kit::town(e);
    let mut id = None;
    e.setup(|st| id = audit::plant(st, &c, at, Some(theft)));
    id.expect("a case was planted")
}

/// The case as it stands.
fn case(e: &Engine, id: u32) -> audit::Shortfall {
    e.state()
        .finance
        .cases
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .unwrap()
}

/// The audit finds a case today (as it would as the year turns): the
/// matter starts at the find, with no signs to act on.
fn find(e: &mut Engine, id: u32) {
    e.setup(|st| {
        let today = st.calendar.date;
        if let Some(c) = st.finance.cases.iter_mut().find(|c| c.id == id) {
            c.found = Some(today);
        }
    });
}

/// A world with a case planted at home (found at once, or left for the
/// audit), played by a policy to the end.
fn played(theft: bool, found: bool, policy: Policy) -> (Engine, String, u32) {
    let c = only(&[ARC]);
    let mut e = world(&c, SEED);
    let id = plant(&mut e, theft);
    if found {
        find(&mut e, id);
    }
    let r = kit::raised(&mut e, ARC);
    assert_eq!(r.stage == "find", found, "{}", r.stage);
    let p = kit::play(&mut e, ARC, policy, TURNS);
    let exit = p.exit.unwrap_or_else(|| panic!("no exit in {TURNS} turns"));
    (e, exit, id)
}

/// The fiscal news of a kind at a jurisdiction, in the log.
fn news(e: &Engine, at: Jurisdiction, what: FiscalNews) -> usize {
    e.state()
        .events
        .iter()
        .filter(|ev| matches!(&ev.kind, EventKind::Fiscal { at: x, news, .. } if *x == at && *news == what))
        .count()
}

#[test]
fn a_case_in_the_accounts_raises_the_matter_with_its_own_people() {
    let c = only(&[ARC]);
    let mut e = world(&c, SEED);
    let id = plant(&mut e, true);
    let r = kit::raised(&mut e, ARC);
    assert!(["signs", "find"].contains(&r.stage.as_str()), "{}", r.stage);
    let st = e.state();
    // The suspect is whoever signed for it, never the player.
    let signed = case(&e, id).signed.unwrap();
    let suspect = r.person("suspect").unwrap();
    assert_eq!(st.politics.get(signed).unwrap().character, suspect);
    assert_ne!(Some(suspect), Some(kit::me(&e)));
    assert!(r.person("auditor").is_some());
    let Some(mandate_sim::arcs::ArcActor::Place { id: hall }) = r.actor("hall") else {
        panic!("no hall: {:?}", r.cast)
    };
    assert_eq!(st.world.places[hall.index()].kind.key(), "town_hall");
    let offered: Vec<String> = beats::offers(st, &c)
        .iter()
        .filter(|o| o.run == r.id)
        .map(|o| o.beat.beat.clone())
        .collect();
    // In the signs, the payments to look over (the early decision follows
    // a look); at the find, the audit and the auditor.
    let first: &[&str] = if r.stage == "signs" {
        &["payments"]
    } else {
        &["audit", "shows"]
    };
    for b in first {
        assert!(offered.contains(&b.to_string()), "{b}: {offered:?}");
    }
}

#[test]
fn a_theft_is_named_by_an_engaged_player_and_blamed_on_a_passive_one() {
    let (passive, p, pid) = played(true, false, Policy::PASSIVE);
    let (engaged, g, gid) = played(true, false, Policy::BEST);
    println!("theft, seed {SEED}: passive {p}, engaged {g}");
    assert_eq!(p, "blamed");
    assert_eq!(g, "named");
    // The engaged player's inquiry found it taken, the fact came out as a
    // story about the signer, and part of the money came back.
    let at = kit::town(&engaged);
    let won = case(&engaged, gid);
    assert_eq!(won.finding, Some(CaseFinding::Theft));
    assert!(won.recovered);
    assert_eq!(news(&engaged, at, FiscalNews::Recovered), 1);
    let h = audit::theft_fact(&engaged.state().narrative, engaged.content(), &won).unwrap();
    assert!(engaged.state().media.is_out(h.id), "the theft is out");
    assert!(
        engaged
            .state()
            .media
            .scandals
            .iter()
            .any(|s| s.hidden == h.id && Some(s.subject) == won.signed)
    );
    // The passive player's money stays gone.
    assert!(!case(&passive, pid).recovered);
    assert_eq!(news(&passive, at, FiscalNews::Recovered), 0);
    let marks = &kit::summary_of(&engaged, ARC).unwrap().marks;
    assert!(marks.contains(&"inquiry".to_string()), "{marks:?}");
}

#[test]
fn an_error_is_owned_by_an_engaged_player_and_blamed_on_a_passive_one() {
    let (passive, p, _) = played(false, false, Policy::PASSIVE);
    let (engaged, g, gid) = played(false, false, Policy::BEST);
    println!("error, seed {SEED}: passive {p}, engaged {g}");
    assert_eq!(p, "blamed");
    assert_eq!(g, "owned");
    let won = case(&engaged, gid);
    assert_eq!(won.finding, Some(CaseFinding::Error));
    assert!(!won.recovered);
    // No fact: nothing about the signer came out.
    assert!(audit::theft_fact(&engaged.state().narrative, engaged.content(), &won).is_none());
    let me = kit::me(&engaged);
    let suspect = kit::summary_of(&engaged, ARC)
        .unwrap()
        .cast
        .iter()
        .find(|x| x.role == "suspect")
        .map(|x| match x.actor {
            mandate_sim::arcs::ArcActor::Person { id } => id,
            _ => unreachable!(),
        })
        .unwrap();
    let op = |e: &Engine| mandate_sim::characters::opinion(&e.state().politics, suspect, me);
    assert!(
        op(&engaged) > op(&passive),
        "{} vs {}",
        op(&engaged),
        op(&passive)
    );
}

/// From the find (no signs to act on early), the turn's decision decides:
/// an engaged player calls the inquiry, a contrarian closes the file, and
/// a passive one is blamed.
#[test]
fn from_the_find_the_turn_decides_and_a_file_kept_quiet_leaks_or_is_buried() {
    let contrarian = Policy::new(Kind::Contrarian, Scene::Away);
    let (_, p, _) = played(true, true, Policy::PASSIVE);
    let (g_e, g, _) = played(true, true, Policy::BEST);
    let (t_e, t, _) = played(true, true, contrarian);
    let (x_e, x, _) = played(false, true, contrarian);
    let (_, ge, _) = played(false, true, Policy::BEST);
    println!(
        "from the find, seed {SEED}: theft passive {p}, engaged {g}, contrarian {t}; error engaged {ge}, contrarian {x}"
    );
    assert_eq!(p, "blamed");
    assert_eq!(g, "named");
    assert_eq!(ge, "owned");
    assert!(["leaked", "buried"].contains(&t.as_str()), "{t}");
    assert_eq!(x, "buried");
    for e in [&t_e, &x_e] {
        let marks = &kit::summary_of(e, ARC).unwrap().marks;
        assert!(marks.contains(&"covered".to_string()), "{marks:?}");
    }
    // The engaged player called it at the turn, not early.
    let marks = &kit::summary_of(&g_e, ARC).unwrap().marks;
    assert!(marks.contains(&"inquiry".to_string()), "{marks:?}");
}

#[test]
fn the_missing_money_is_one_hash_twice_and_through_save_and_load() {
    let c = only(&[ARC]);
    let play = |turns: u32| {
        let mut e = world(&c, SEED);
        plant(&mut e, true);
        kit::raised(&mut e, ARC);
        kit::play(&mut e, ARC, Policy::BEST, turns);
        e
    };
    let mut a = play(6);
    let b = play(6);
    assert_eq!(a.state_hash(), b.state_hash(), "twice");
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    assert_eq!(a.state_hash(), h.state_hash(), "loaded");
    kit::play(&mut a, ARC, Policy::BEST, 12);
    kit::play(&mut h, ARC, Policy::BEST, 12);
    assert_eq!(a.state_hash(), h.state_hash(), "after a load");
}

/// The shortfall is a real loss: in a twin of the world with no arcs, the
/// town with the case closes its year that much poorer, the audit finds it
/// as the year turns (one `missing` news), and the ladder reads the books
/// as they are.
#[test]
fn a_shortfall_is_a_real_loss_the_audit_finds_at_the_year_close() {
    let c = no_arcs();
    let mut with = world(&c, SEED);
    let without = world(&c, SEED);
    let at = kit::town(&with);
    let before = news(&with, at, FiscalNews::Missing);
    let id = plant(&mut with, false);
    let lost = case(&with, id).amount;
    let m = kit::home(&with).index();
    let money = |e: &Engine| {
        let t = &e.state().finance.local[m];
        t.cash - t.debt
    };
    assert_eq!(money(&without) - money(&with), lost, "booked at once");
    assert!(case(&with, id).found.is_none());
    assert_eq!(
        news(&with, at, FiscalNews::Missing),
        before,
        "nothing is news yet"
    );
    let mut without = without;
    for e in [&mut with, &mut without] {
        let year = e.state().calendar.date.calendar().year;
        while e.state().calendar.date.calendar().year == year {
            kit::end_turn(e);
        }
    }
    let found = case(&with, id).found.unwrap();
    assert_eq!(found.calendar().month, 1);
    assert_eq!(found.calendar().day, 1);
    // The audit's news, on the day (older news may have aged out of the log).
    assert!(with.state().events.iter().any(|ev| ev.date == found
        && matches!(&ev.kind, EventKind::Fiscal { at: x, news: FiscalNews::Missing, .. } if *x == at)));
    // The year closed poorer: the books carry the loss.
    let t = |e: &Engine| e.state().finance.local[m].last_year.clone();
    assert!(
        t(&with).spending > t(&without).spending,
        "{:?} vs {:?}",
        t(&with).spending,
        t(&without).spending
    );
    assert!(money(&with) < money(&without));
}

/// Left to run, money goes missing by itself somewhere (a rare monthly
/// draw for each treasury), one case at a time in a jurisdiction, and the
/// audit finds every case made before the year turned.
#[test]
fn left_to_run_money_goes_missing_somewhere_and_the_audit_finds_it() {
    let c = no_arcs();
    let mut e = world(&c, SEED);
    e.apply(mandate_sim::Command::AdvanceDays { days: 3 * 365 })
        .unwrap();
    let st = e.state();
    let cases = &st.finance.cases;
    println!("{} cases in three years", cases.len());
    assert!(!cases.is_empty());
    let year = st.calendar.date.calendar().year;
    for x in cases {
        if x.missing.calendar().year < year {
            assert!(x.found.is_some(), "case {} not found", x.id);
        }
        let days = c.economy.fiscal.audit.open_days;
        assert!(
            !cases
                .iter()
                .any(|y| y.id < x.id && y.at == x.at && y.missing.days_until(x.missing) <= days),
            "two open cases at once in {:?}",
            x.at
        );
    }
}
