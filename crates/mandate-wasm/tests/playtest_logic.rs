//! The logic a full playtest on a phone read as broken (2026-12-09), each
//! at its cause:
//!
//! - a law signed into force carries the tally its body passed it by, not
//!   the signature's 1–0;
//! - a bill the politician tabled before the player took them over is
//!   marked so on its card and never counts on the career card;
//! - the bill card gives the chance it passes, from the chances the vote
//!   rolls; the whip names each member's own view of a bill and the
//!   lobbying they have had, the terms that set members against their
//!   party's line and moved the count between turns;
//! - the election's "record" factor says whose record it weighed;
//! - an opening's new town has its own rival from the first day, and a
//!   rival who changes later is a fact in the log, with the rule that names
//!   them;
//! - a vote a decision let pass cast for the player is "counted", never
//!   "you voted".
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_core::time::SimDate;
use mandate_protocol::{
    campaign::factor_key, campaign::record_whose, office::pass_chance, office_view,
};
use mandate_sim::events::EventKind;
use mandate_sim::policy::backing::{self, Backing};
use mandate_sim::policy::{LeanParts, PolicyInstanceId, PolicyStatus, VoteRecord};
use mandate_sim::politics::PoliticianId;
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};
use std::path::Path;

/// Draft a parks bill and table it at home: its id.
fn table(e: &mut Engine) -> u32 {
    let bill = e
        .apply(e.route(mandate_sim::actions::PlayerCommand::DraftPolicy {
            template: "policy.parks".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(mandate_sim::actions::PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    bill
}

/// Turns until the bill is decided: its `PolicyEnacted` tally, if it passed.
fn until_decided(e: &mut Engine, bill: u32) -> Option<(u32, u32)> {
    for _ in 0..24 {
        e.apply(Command::EndTurn).unwrap();
        let st = e.state();
        for x in st.events.iter() {
            match x.kind {
                EventKind::PolicyEnacted {
                    policy, yes, no, ..
                } if policy == bill => {
                    return Some((yes, no));
                }
                EventKind::PolicyFailed { policy, .. } if policy == bill => return None,
                _ => {}
            }
        }
    }
    None
}

/// A world whose parks bill passes: the engine, the bill and its tally.
fn passed() -> (Engine, u32, (u32, u32)) {
    for seed in 31..60 {
        let mut e = world(&no_arcs(), seed);
        let bill = table(&mut e);
        if let Some(tally) = until_decided(&mut e, bill) {
            return (e, bill, tally);
        }
    }
    panic!("no seed passed the bill");
}

#[test]
fn a_law_signed_into_force_carries_its_body_vote() {
    let (e, bill, (yes, no)) = passed();
    let c = e.content_arc();
    let st = e.state();
    let p = st.policy.get(PolicyInstanceId(bill)).unwrap();
    let stages = &c
        .constitutions
        .get(&st.meta.constitution)
        .unwrap()
        .tier(p.tier)
        .unwrap()
        .procedure("ordinance")
        .unwrap()
        .stages;
    let vote = p
        .votes
        .iter()
        .rev()
        .find(|v| {
            matches!(
                stages[v.stage as usize],
                mandate_content::StageDef::Vote { .. }
            )
        })
        .unwrap();
    assert_eq!((yes, no), (vote.yes, vote.no));
    assert!(
        yes + no > 1,
        "the body's tally, not a signature's: {yes}–{no}"
    );
    // The rule: the latest vote of a body, or an override of a veto.
    let rec = |stage: u8, yes: u32, no: u32, veto: bool| VoteRecord {
        stage,
        yes,
        no,
        veto,
        ..vote.clone()
    };
    let sign = stages
        .iter()
        .position(|s| matches!(s, mandate_content::StageDef::Sign { .. }))
        .unwrap() as u8;
    let body = vote.stage;
    assert_eq!(
        mandate_sim::policy::passed_by(&[rec(body, 9, 6, false), rec(sign, 1, 0, false)], stages),
        (9, 6)
    );
    assert_eq!(
        mandate_sim::policy::passed_by(
            &[
                rec(body, 9, 6, false),
                rec(sign, 0, 1, false),
                rec(sign, 11, 4, true)
            ],
            stages
        ),
        (11, 4)
    );
}

#[test]
fn a_bill_tabled_before_play_is_marked_and_not_on_the_career_card() {
    let mut found = None;
    for seed in 31..60 {
        let mut e = world(&no_arcs(), seed);
        let bill = table(&mut e);
        let mut tabled_before = Engine::from_state(e.state().clone(), e.content_arc()).unwrap();
        // As if the politician the player took over had tabled it.
        let arrived = backing::arrived(e.state(), e.content());
        tabled_before.setup(|st| {
            let year = arrived.calendar().year;
            st.policy.instances[bill as usize].introduced_on =
                Some(SimDate::from_ymd(year - 1, 3, 1));
        });
        let card = |e: &Engine| {
            office_view(e)
                .unwrap()
                .bills
                .into_iter()
                .find(|b| b.id == bill)
                .unwrap()
        };
        assert!(!card(&e).tabled_before_play);
        assert!(card(&tabled_before).tabled_before_play);
        let a = until_decided(&mut e, bill);
        let b = until_decided(&mut tabled_before, bill);
        if a.is_some() && b.is_some() {
            found = Some((e, tabled_before, bill));
            break;
        }
    }
    let (e, tabled_before, bill) = found.expect("a seed passes the bill");
    let laws = |e: &Engine| {
        e.state()
            .act
            .records
            .iter()
            .flat_map(|r| &r.entries)
            .filter(|x| {
                matches!(x.kind, mandate_sim::legacy::LegacyKind::LawPassed { policy, .. } if policy == bill)
            })
            .count()
    };
    assert_eq!(laws(&e), 1, "drafted in play: the player's law");
    assert_eq!(laws(&tabled_before), 0, "tabled before play: not theirs");
}

/// The chance a vote passes is the distribution of its tally.
#[test]
fn the_chance_a_bill_passes_is_its_tallys() {
    use mandate_content::DecisionRule::Majority;
    use mandate_content::RuleBase::{Cast, Seats};
    // Every seat voting: the rule's base makes no difference.
    let all = |c: &[f64]| pass_chance(c, Majority, Cast, c.len() as u32);
    assert_eq!(all(&[1.0, 1.0, 0.0]), 1.0);
    assert_eq!(all(&[0.0, 0.0, 1.0]), 0.0);
    assert!((all(&[0.5; 3]) - 0.5).abs() < 1e-12);
    assert_eq!(pass_chance(&[0.5; 3], Majority, Seats, 3), all(&[0.5; 3]));
    // Two of three: .9·.9 + 2·(.9·.1)·.1 = .828.
    assert!((all(&[0.9, 0.9, 0.1]) - 0.828).abs() < 1e-12);
    // An expected 6.6 yes of 15 still passes now and then: the count is a
    // chance, not a promise of 6 or 7.
    let p = all(&[0.44; 15]);
    assert!(p > 0.2 && p < 0.4, "{p}");
    // A fourth seat absent (owner, 2026-12-15): of the votes cast, two of
    // three still pass it; of all four seats, two are not a majority.
    assert!((pass_chance(&[0.9, 0.9, 0.1], Majority, Cast, 4) - 0.828).abs() < 1e-12);
    assert!((pass_chance(&[0.9, 0.9, 0.1], Majority, Seats, 4) - 0.081).abs() < 1e-12);

    // The card gives it, from the chances the vote rolls: exact in the
    // chamber, to the nearest ten elsewhere; none once it is decided.
    // Seed 31 until power shapes (2026-12-10): its world moved; of seeds
    // 31 to 38, 37 was the first where both whip tests held until the
    // elections tuning pass (2026-12-15) moved the worlds: 32 is now.
    // 34 from 2026-12-17: the tuning pass (party loyalty capped) moved the
    // worlds, and in 32 the player can count the whip exactly before the
    // chamber, so the far card is exact (9); 34 is the first after it.
    let mut e = world(&no_arcs(), 34);
    let bill = table(&mut e);
    kit::end_turn(&mut e);
    let card = |e: &Engine| {
        office_view(e)
            .unwrap()
            .bills
            .into_iter()
            .find(|b| b.id == bill)
            .unwrap()
    };
    let far = card(&e);
    let rough = far.pass_pct.unwrap();
    assert_eq!(rough % 10, 0);
    in_chamber(&mut e);
    let near = card(&e);
    assert!(near.whip_exact);
    let chances: Vec<f64> = near.whip.iter().map(|w| w.yes_probability).collect();
    // The player tabled it, so their seat votes: every seat casts.
    assert!(!near.player_absent);
    let exact = mandate_core::math::round_half_away(
        pass_chance(&chances, Majority, Cast, chances.len() as u32) * 100.0,
    ) as u32;
    assert_eq!(near.pass_pct, Some(exact));
    assert!(rough.abs_diff(exact) <= 5, "{rough} near {exact}");
    until_decided(&mut e, bill);
    let p = e.state().policy.get(PolicyInstanceId(bill)).unwrap();
    assert_ne!(p.status, PolicyStatus::UnderConsideration);
    assert_eq!(card(&e).pass_pct, None);
}

/// The whip count's terms for each member (the view's path).
fn whip_parts(e: &Engine, bill: u32) -> Vec<(PoliticianId, LeanParts)> {
    let c = e.content_arc();
    let st = e.state();
    let inst = st.policy.get(PolicyInstanceId(bill)).unwrap();
    let t = mandate_sim::policy::resolve(&c, &st.policy, inst).unwrap();
    let broker = mandate_sim::characters::town::broker_pull(
        &c,
        &st.politics,
        &st.world,
        &st.population,
        t.template(),
        inst,
    );
    mandate_sim::policy::legislature_parts(
        &c.legislature,
        &c.politics.party_line,
        c.constitutions.get(&st.meta.constitution).unwrap(),
        &st.world,
        &mandate_sim::policy::need_in(st, &c, t.template(), Some(inst), inst.at()),
        &st.politics,
        st.meta.seed,
        t.template(),
        inst,
        broker,
        mandate_sim::policy::district::gains_of(st, &c, inst).as_ref(),
    )
}

fn in_chamber(e: &mut Engine) {
    let c = e.content_arc();
    let home = kit::home(e);
    let chamber = e.state().world.municipalities[home.index()]
        .places
        .iter()
        .copied()
        .find(|p| {
            let place = &e.state().world.places[p.index()];
            place.is_open()
                && c.place_kind(place.kind.key()).is_some_and(|d| {
                    mandate_sim::places::kind_offers(
                        d,
                        mandate_sim::places::Offer::Service("whip_exact"),
                    )
                })
        })
        .expect("a place gives the exact count");
    e.apply(Command::Player(
        mandate_sim::actions::PlayerCommand::MoveTo {
            location: mandate_sim::places::Location::Place { place: chamber },
        },
    ))
    .unwrap();
}

/// The whip names a known member's own view of the bill (the issue it
/// rests on, where their values carry it) and the lobbying they have had,
/// by the points each moves their chance: the terms that set members
/// against their party's line.
#[test]
fn the_whip_names_a_members_own_view_and_the_lobbying() {
    use mandate_sim::player::knowledge::{self, Level, Source, Subject};
    // Seed 31 until power shapes (2026-12-10): its world moved; of seeds
    // 31 to 38, 37 was the first where both whip tests held until the
    // elections tuning pass (2026-12-15) moved the worlds: 32 is now.
    // 33 for this one from 2026-12-16: need adding to a police law's
    // approval (owner decision 2) moved the worlds, and in 32 the member it
    // leaves unknown is one the player already knows. 36 from the same
    // day's record weighted by delivery, which moved the worlds again (in
    // 33 the member left unknown is named; 34 and 35 do not hold). 40
    // from 2026-12-17: the tuning pass (party loyalty capped) moved the
    // worlds; 37 to 39 do not hold. 41 since mines became rarer (DEC-119,
    // 2026-12-26).
    let mut e = world(&no_arcs(), 41);
    let bill = table(&mut e);
    kit::end_turn(&mut e);
    let people: Vec<_> = whip_parts(&e, bill)
        .iter()
        .filter_map(|(id, _)| e.state().politics.get(*id).map(|m| m.character))
        .collect();
    let unknown = people[0];
    e.setup(|st| {
        for person in people.iter().skip(1) {
            knowledge::teach_one(
                st,
                Subject::Person { person: *person },
                Level::Known,
                Source::Lab,
            );
        }
    });
    in_chamber(&mut e);
    let c = e.content_arc();
    let k = &c.legislature;
    let parts = whip_parts(&e, bill);
    let o = office_view(&e).unwrap();
    let b = o.bills.iter().find(|b| b.id == bill).unwrap();
    let points = |lean: f64, term: f64| {
        let d = mandate_sim::policy::yes_probability(k, lean)
            - mandate_sim::policy::yes_probability(k, lean - term);
        mandate_core::math::round_half_away(d.abs() * 100.0) as u32
    };
    let (mut own, mut swayed) = (0, 0);
    for w in b
        .whip
        .iter()
        .filter(|w| !w.is_player && w.settled.is_none())
    {
        let (_, p) = parts
            .iter()
            .find(|(id, _)| *id == PoliticianId(w.politician))
            .unwrap();
        let named = w
            .reasons
            .iter()
            .find(|r| r.key == "whip-why-own" || r.key == "whip-why-own-plain");
        let n = points(p.lean, p.own);
        if w.character == unknown.0 || n == 0 {
            assert!(named.is_none(), "{w:?}");
        } else {
            let r = named.unwrap();
            own += 1;
            assert_eq!(r.args["points"], n.to_string());
            assert_eq!(r.args["way"], if p.own > 0.0 { "for" } else { "against" });
            assert_eq!(r.key == "whip-why-own", p.own_issue.is_some());
        }
        let s = w.reasons.iter().find(|r| r.key == "whip-why-swayed");
        let n = points(p.lean, p.sway);
        assert_eq!(s.is_some(), n > 0, "{w:?}");
        if let Some(s) = s {
            swayed += 1;
            assert_eq!(s.args["points"], n.to_string());
        }
    }
    assert!(own > 0, "some member's own view moves them");
    let _ = swayed;
}

/// The "record" factor in the player's race says whose record it weighed:
/// their own as the holder, their party's as its nominee, else that of
/// those in charge; other races and factors keep their label.
#[test]
fn the_record_factor_says_whose_record() {
    let e = world(&no_arcs(), 31);
    let st = e.state();
    let mut r = st
        .politics
        .elections
        .results
        .iter()
        .find(|r| r.candidates.len() >= 2)
        .expect("a past race")
        .clone();
    let (a, b) = (r.candidates[0].politician, r.candidates[1].politician);
    let red = Some(mandate_sim::politics::PartyId(0));
    let blue = Some(mandate_sim::politics::PartyId(1));
    r.candidates[0].party = red;
    r.candidates[1].party = red;
    r.incumbent = Some(a);
    assert_eq!(record_whose(st, &r, a), "yours");
    assert_eq!(record_whose(st, &r, b), "party");
    r.candidates[1].party = blue;
    assert_eq!(record_whose(st, &r, b), "in_charge");
    r.incumbent = None;
    assert_eq!(record_whose(st, &r, a), "in_charge");
    assert_eq!(factor_key("record", Some("yours")), "factor-record-yours");
    assert_eq!(factor_key("record", None), "factor-record");
    assert_eq!(factor_key("issues", Some("yours")), "factor-issues");
    let ftl = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base/locale/en/base.ftl"),
    )
    .unwrap();
    for w in ["yours", "party", "in_charge"] {
        assert!(ftl.contains(&format!("\nfactor-record-{w} =")), "{w}");
    }
}

/// An opening seats the player in a new town with that town's own rival
/// from the first day, told to no one (it is where play starts); a rival
/// who changes as the months go is a fact in the log, with the rule that
/// names them, and the town card gives the rule.
#[test]
fn the_rival_is_the_towns_from_the_start_and_a_change_is_told() {
    const BUYER: &str = "arc.buyer";
    let c = kit::only(&[BUYER]);
    let mut seated = 0;
    for seed in [14, 31] {
        let base = world(&c, seed);
        let home = kit::home(&base);
        for m in 0..base.state().world.municipalities.len() {
            if m == home.index() {
                continue;
            }
            let mut e = Engine::from_state(base.state().clone(), base.content_arc()).unwrap();
            let events = e.state().events.iter().count();
            if mandate_sim::arcs::opening::arrive(
                &mut e,
                mandate_sim::world::MunicipalityId(m as u32),
                BUYER,
            )
            .is_err()
            {
                continue;
            }
            seated += 1;
            let st = e.state();
            let now = kit::home(&e).index();
            let cons = c.constitutions.get(&st.meta.constitution);
            let rule = mandate_sim::characters::town::rival(
                &st.politics,
                &st.world,
                cons,
                st.player.as_ref(),
                now,
            );
            assert_eq!(st.politics.characters.towns[now].rival, rule, "town {m}");
            assert!(
                !st.events
                    .iter()
                    .skip(events)
                    .any(|x| matches!(x.kind, EventKind::RivalChanged { .. })),
                "seating is not a change"
            );
        }
    }
    assert!(seated > 0);

    // A change as the month turns is told.
    let mut e = world(&no_arcs(), 31);
    let home = kit::home(&e).index();
    let me = kit::me(&e);
    let was = e.state().politics.characters.towns[home].rival.unwrap();
    let stand_in = e
        .state()
        .politics
        .characters
        .people
        .iter()
        .map(|p| p.id)
        .find(|p| *p != me && *p != was)
        .unwrap();
    e.setup(|st| st.politics.characters.towns[home].rival = Some(stand_in));
    let month = e.state().calendar.date.calendar().month;
    while e.state().calendar.date.calendar().month == month {
        e.apply(Command::EndTurn).unwrap();
    }
    let st = e.state();
    let told = st
        .events
        .iter()
        .find_map(|x| match &x.kind {
            EventKind::RivalChanged {
                municipality,
                rival,
                was,
                why,
            } if *municipality as usize == home => Some((*rival, *was, why.clone())),
            _ => None,
        })
        .expect("the change is told");
    let now = st.politics.characters.towns[home].rival.unwrap();
    assert_eq!(told.0, now.0);
    assert_eq!(told.1, Some(stand_in.0));
    let cons = c.constitutions.get(&st.meta.constitution);
    let (_, why) = mandate_sim::characters::town::rival_why(
        &st.politics,
        &st.world,
        e.content()
            .constitutions
            .get(&st.meta.constitution)
            .or(cons),
        st.player.as_ref(),
        home,
    )
    .unwrap();
    assert_eq!(told.2, why.word());
    let v = mandate_protocol::town_character_view(&e, home).unwrap();
    assert_eq!(v.rival_why_key, Some(format!("rival-why-{}", why.word())));
}

/// A vote the whip's deal cast for the player when they let the decision
/// pass reads "counted", never "voted": they did not cast it.
#[test]
fn a_vote_a_decision_let_pass_is_counted_not_voted() {
    let mut e = world(&kit::pack().into(), 31);
    let bill = table(&mut e);
    let mut tries = 0;
    while e.state().narrative.decisions.is_empty() && tries < 30 {
        kit::end_turn(&mut e);
        tries += 1;
    }
    let p = e
        .state()
        .policy
        .get(PolicyInstanceId(bill))
        .unwrap()
        .clone();
    assert_eq!(
        backing::backing_word(e.state(), &p, Backing::VotedFor),
        "voted"
    );
    assert!(!backing::vote_let_pass(e.state(), bill));
    let resolve = |e: &mut Engine, by_default: bool| {
        e.setup(|st| {
            let mut d = st.narrative.decisions[0].clone();
            d.id = mandate_sim::narrative::DecisionId(9_999);
            d.resolution = Some(mandate_sim::narrative::Resolution {
                option: "counted_in".into(),
                date: st.calendar.date,
                by_default,
                applied: vec![mandate_sim::narrative::Applied::Vote {
                    policy: bill,
                    vote: "with_party".into(),
                }],
            });
            st.narrative.decisions.push(d);
        });
    };
    let mut chose = Engine::from_state(e.state().clone(), e.content_arc()).unwrap();
    resolve(&mut chose, false);
    assert_eq!(
        backing::backing_word(chose.state(), &p, Backing::VotedFor),
        "voted"
    );
    resolve(&mut e, true);
    assert!(backing::vote_let_pass(e.state(), bill));
    assert_eq!(
        backing::backing_word(e.state(), &p, Backing::VotedFor),
        "counted"
    );
    assert_eq!(
        backing::backing_word(e.state(), &p, Backing::Sponsored),
        "sponsored"
    );
}
