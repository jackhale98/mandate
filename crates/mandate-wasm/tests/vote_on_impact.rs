//! Members read the estimate (DEC-111 decision 8, `IMPACT_ESTIMATE.md` §5):
//! a member's lean gains what their district stands to gain by their next
//! election. The whip count shows the odds the vote rolls (the same pure
//! function of state and content, nothing saved), and names the district
//! and the outcome that weighs most for a member the player knows.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::office_view;
use mandate_sim::Command;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::player::knowledge::{self, Level, Source, Subject};
use mandate_sim::policy::{
    LeanParts, PolicyInstanceId, body_parts, district, legislature_parts, yes_probability,
};
use mandate_sim::politics::PoliticianId;
use mandate_testkit::{self as kit, no_arcs, world};

const SEED: u64 = 31;

/// A parks bill tabled by the player at home (a service gain the whole
/// town feels once it is built), its id, and a member of retiring age who
/// reads it at five years: the others stand again within three years here
/// and read the first year, before the parks are funded in full.
fn weighed_bill() -> (mandate_sim::Engine, u32, PoliticianId) {
    weighed_bill_in(&no_arcs())
}

fn weighed_bill_in(
    c: &std::sync::Arc<mandate_content::ContentBundle>,
) -> (mandate_sim::Engine, u32, PoliticianId) {
    let mut e = world(c, SEED);
    let bill = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template: "policy.parks".into(),
            params: Default::default(),
        }))
        .unwrap()
        .result
        .unwrap()
        .created
        .unwrap();
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: bill }))
        .unwrap();
    kit::end_turn(&mut e);
    let st = e.state();
    let sponsor = st.policy.get(PolicyInstanceId(bill)).unwrap().sponsor;
    let elder = vote_parts(&e, bill)
        .iter()
        .map(|(id, _)| *id)
        .find(|id| Some(*id) != sponsor && !st.politics.get(*id).unwrap().is_player)
        .unwrap();
    let year = st.calendar.date.calendar().year;
    e.setup(|st| {
        let at = st
            .politics
            .politicians
            .iter()
            .position(|p| p.id == elder)
            .unwrap();
        st.politics.politicians[at].birth_year =
            year - mandate_sim::politics::elections::SEAT_RETIRE_AGE - 2;
    });
    (e, bill, elder)
}

/// The whip count's terms for each member (the view's path).
fn whip_parts(e: &mandate_sim::Engine, bill: u32) -> Vec<(PoliticianId, LeanParts)> {
    let c = e.content_arc();
    let st = e.state();
    let inst = st.policy.get(PolicyInstanceId(bill)).unwrap();
    let t = mandate_sim::policy::resolve(&c, &st.policy, inst).unwrap();
    let constitution = c.constitutions.get(&st.meta.constitution).unwrap();
    let broker = mandate_sim::characters::town::broker_pull(
        &c,
        &st.politics,
        &st.world,
        &st.population,
        t.template(),
        inst,
    );
    legislature_parts(
        &c.legislature,
        &c.politics.party_line,
        constitution,
        &st.world,
        &mandate_sim::policy::need_in(st, &c, t.template(), Some(inst), inst.at()),
        &st.politics,
        st.meta.seed,
        t.template(),
        inst,
        broker,
        district::gains_of(st, &c, inst).as_ref(),
    )
}

/// The terms the vote tallies (`policy::procedures` reads `body_parts`).
fn vote_parts(e: &mandate_sim::Engine, bill: u32) -> Vec<(PoliticianId, LeanParts)> {
    let c = e.content_arc();
    let st = e.state();
    let inst = st.policy.get(PolicyInstanceId(bill)).unwrap();
    let constitution = c.constitutions.get(&st.meta.constitution).unwrap();
    let body = constitution
        .tier(inst.tier)
        .and_then(|t| t.procedure("ordinance"))
        .and_then(|p| {
            p.stages.iter().find_map(|s| match s {
                mandate_content::StageDef::Vote { body, .. } => Some(body.clone()),
                mandate_content::StageDef::Sign { .. } => None,
            })
        })
        .unwrap();
    body_parts(
        &mandate_sim::scheduler::Reads::of_state(st, &c),
        &st.policy,
        inst,
        &body,
    )
}

#[test]
fn the_whip_count_and_the_vote_use_the_same_lean() {
    let (e, bill, elder) = weighed_bill();
    let c = e.content_arc();
    let whip = whip_parts(&e, bill);
    let vote = vote_parts(&e, bill);
    assert!(!whip.is_empty());
    assert_eq!(whip, vote, "the whip count's terms are the vote's");
    // Members weigh their district's gain: some lean moves by it.
    let weighed: Vec<&LeanParts> = vote
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.district != 0.0)
        .collect();
    assert!(!weighed.is_empty(), "{vote:?}");
    let (_, theirs) = vote.iter().find(|(id, _)| *id == elder).unwrap();
    assert_ne!(
        theirs.district, 0.0,
        "the member of retiring age reads five years"
    );
    for p in &weighed {
        assert!(p.gain.gain.abs() >= c.legislature.gain_band);
        assert!(p.gain.by.is_some(), "{p:?}");
    }
    // The view's odds are the rolled odds.
    let o = office_view(&e).unwrap();
    let b = o.bills.iter().find(|b| b.id == bill).unwrap();
    for w in &b.whip {
        let (_, p) = vote
            .iter()
            .find(|(id, _)| *id == PoliticianId(w.politician))
            .unwrap();
        assert_eq!(w.yes_probability, yes_probability(&c.legislature, p.lean));
    }
    // Nothing is kept: the gains are a pure function of state and content.
    let st = e.state();
    let inst = st.policy.get(PolicyInstanceId(bill)).unwrap();
    assert_eq!(
        district::gains_of(st, &c, inst),
        district::gains_of(&st.clone(), &c, inst)
    );
}

#[test]
fn the_district_term_is_pragmatism_times_the_gain_outside_the_band() {
    let (e, bill, elder) = weighed_bill();
    let c = e.content_arc();
    let k = &c.legislature;
    let st = e.state();
    // Who stands again reads the last horizon before their election; who
    // does not, the last of all.
    let inst = st.policy.get(PolicyInstanceId(bill)).unwrap();
    let gains = district::gains_of(st, &c, inst).unwrap();
    assert_eq!(gains.horizon_of(elder), 2);
    for (id, p) in vote_parts(&e, bill) {
        let m = st.politics.get(id).unwrap();
        let declared = st.politics.declared_votes.contains_key(&(id.0, bill));
        if declared
            || p == (LeanParts {
                lean: 1.0,
                ..LeanParts::default()
            })
        {
            continue;
        }
        let want = if p.gain.gain.abs() >= k.gain_band {
            k.district_gain * m.pragmatism as f64 * p.gain.gain
        } else {
            0.0
        };
        assert!((p.district - want).abs() < 1e-12, "{p:?} against {want}");
    }
}

#[test]
fn the_whip_names_the_district_and_what_weighs_most_for_members_the_player_knows() {
    // A district that weighs more than the base content's: the one member
    // here it moves sits near 100%, where it moves the chance by no point and
    // the count gives no reason (small notes 8).
    let mut c: mandate_content::ContentBundle = (*no_arcs()).clone();
    c.legislature.district_gain *= 20.0;
    let (mut e, bill, _) = weighed_bill_in(&std::sync::Arc::new(c));
    // Who the player knows: every member of the body.
    let people: Vec<mandate_sim::characters::CharacterId> = whip_parts(&e, bill)
        .iter()
        .filter_map(|(id, _)| e.state().politics.get(*id).map(|m| m.character))
        .collect();
    e.setup(|st| {
        for person in &people {
            knowledge::teach_one(
                st,
                Subject::Person { person: *person },
                Level::Known,
                Source::Lab,
            );
        }
    });
    // In the chamber: the count member by member.
    let c = e.content_arc();
    let home = kit::home(&e);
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
    e.apply(Command::Player(PlayerCommand::MoveTo {
        location: mandate_sim::places::Location::Place { place: chamber },
    }))
    .unwrap();
    let parts = vote_parts(&e, bill);
    let o = office_view(&e).unwrap();
    let b = o.bills.iter().find(|b| b.id == bill).unwrap();
    let mut named = 0;
    for w in b
        .whip
        .iter()
        .filter(|w| !w.is_player && w.settled.is_none())
    {
        let (_, p) = parts
            .iter()
            .find(|(id, _)| *id == PoliticianId(w.politician))
            .unwrap();
        let r = w
            .reasons
            .iter()
            .find(|r| r.key.starts_with("vote-reason-district-"));
        match r {
            Some(r) => {
                named += 1;
                assert_ne!(p.district, 0.0);
                let key = if p.gain.gain > 0.0 {
                    "vote-reason-district-gains"
                } else {
                    "vote-reason-district-loses"
                };
                assert_eq!(r.key, key);
                assert_eq!(
                    r.args["outcome_key"],
                    format!("vote-reason-by-{}", p.gain.by.unwrap().key())
                );
                assert!(r.args.contains_key("district_key"), "{r:?}");
                let d = yes_probability(&c.legislature, p.lean)
                    - yes_probability(&c.legislature, p.lean - p.district);
                let n = mandate_core::math::round_half_away(d.abs() * 100.0) as u32;
                assert_eq!(r.args["points"], n.to_string());
            }
            // No reason: the district moves their chance by no point
            // (none at all, or they are at 0% or 100% either way).
            None => {
                let d = yes_probability(&c.legislature, p.lean)
                    - yes_probability(&c.legislature, p.lean - p.district);
                let n = mandate_core::math::round_half_away(d.abs() * 100.0) as u32;
                assert_eq!(n, 0, "{}: {:?}", w.name, w.reasons);
            }
        }
    }
    assert!(named > 0, "a known member's district reason is shown");
}
