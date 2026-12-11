//! The whip's reasons say by how much (M6 note 29's open point): a member's
//! party line, their ward's view and the broker's pull each carry the
//! points that term adds to or takes from their chance of a yes (the chance
//! with it against the chance without it: `policy::LeanParts`), the
//! engine's own vote model, never the client's sum. A term that moves the
//! shown chance by no whole point (a member already at 0% or 100%) gives no
//! reason: never "+0 points" (small notes 8).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::ContentBundle;
use mandate_protocol::office_view;
use mandate_sim::Command;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::player::knowledge::{self, Level, Subject};
use mandate_sim::policy::{legislature_parts, yes_probability};
use mandate_sim::politics::PoliticianId;
use mandate_sim::world::NeighborhoodId;
use mandate_testkit::{self as kit, no_arcs, world};
use std::sync::Arc;

const SEED: u64 = 31;

/// What the whip count said, member by member, against the engine's terms.
#[derive(Default)]
struct Seen {
    /// Party and ward reasons given with their points.
    party: u32,
    ward: u32,
    /// Members whose ward is known and whose ward term moves their shown
    /// chance by no whole point: their ward reason is left out.
    ward_left_out: u32,
}

#[test]
fn the_whip_reasons_carry_the_points_each_term_moves() {
    let seen = whip_reasons(no_arcs());
    assert!(
        seen.ward > 0,
        "the ward's view is known: its points are given"
    );
    let _ = seen.party;
}

/// With the vote's slope made steep, most members sit at 0% or 100%: their
/// party, ward, broker and district terms move the shown chance by nothing,
/// and the count gives no such reason (it said "+0 points" before).
#[test]
fn a_term_that_moves_the_chance_by_no_point_gives_no_reason() {
    let mut c: ContentBundle = (*no_arcs()).clone();
    c.legislature.vote_sharpness *= 60.0;
    let seen = whip_reasons(Arc::new(c));
    assert!(
        seen.ward_left_out > 0,
        "some member with a known ward sits at 0% or 100%"
    );
}

fn whip_reasons(c: Arc<ContentBundle>) -> Seen {
    let mut e = world(&c, SEED);
    let c = e.content_arc();
    let template = c
        .policies
        .values()
        .find(|t| t.tier == mandate_content::TierKey::Local && t.unlock.is_none() && !t.retired)
        .unwrap()
        .id
        .clone();
    let bill = e
        .apply(e.route(PlayerCommand::DraftPolicy {
            template,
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
    // The player knows every neighbourhood's worries at home (ward reasons).
    let home = kit::home(&e);
    let hoods = e.state().world.municipalities[home.index()]
        .neighborhoods
        .clone();
    e.setup(|st| {
        for h in &hoods {
            knowledge::teach_one(
                st,
                Subject::HoodConcerns {
                    hood: NeighborhoodId(h.0),
                },
                Level::Known,
                knowledge::Source::Lab,
            );
        }
    });
    // In the chamber: the count member by member.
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
    let o = office_view(&e).unwrap();
    let b = o.bills.iter().find(|b| b.id == bill).unwrap();
    assert!(b.whip_exact && !b.whip.is_empty());
    // The engine's terms for each member.
    let st = e.state();
    let inst = st
        .policy
        .get(mandate_sim::policy::PolicyInstanceId(bill))
        .unwrap();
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
    let parts = legislature_parts(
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
        mandate_sim::policy::district::gains_of(st, &c, inst).as_ref(),
    );
    let points = |lean: f64, term: f64| {
        let d =
            yes_probability(&c.legislature, lean) - yes_probability(&c.legislature, lean - term);
        (
            mandate_core::math::round_half_away(d.abs() * 100.0) as u32,
            if d < 0.0 { "down" } else { "up" },
        )
    };
    let mut seen = Seen::default();
    for w in b
        .whip
        .iter()
        .filter(|w| !w.is_player && w.settled.is_none())
    {
        let (_, p) = parts
            .iter()
            .find(|(id, _)| *id == PoliticianId(w.politician))
            .unwrap();
        // The row's chance is the parts' lean.
        assert_eq!(w.yes_probability, yes_probability(&c.legislature, p.lean));
        // Their ward is known (every neighbourhood's worries are): its
        // reason is given exactly when it moves the chance by a point.
        if w.ward_number > 0 {
            let given = w.reasons.iter().any(|r| r.key == "whip-why-ward");
            let moves = points(p.lean, p.ward).0 > 0;
            assert_eq!(given, moves, "{}: {:?}", w.name, w.reasons);
            if !moves {
                seen.ward_left_out += 1;
            }
        }
        for r in &w.reasons {
            if let Some(n) = r.args.get("points") {
                assert_ne!(n, "0", "{}: a reason at +0 points: {r:?}", w.name);
            }
            let term = match r.key.as_str() {
                "whip-why-party" if r.args["line"] != "free" => {
                    seen.party += 1;
                    p.party
                }
                "whip-why-ward" => {
                    seen.ward += 1;
                    p.ward
                }
                "whip-why-broker" => p.broker,
                // What their district stands to gain (DEC-111 decision 8).
                "vote-reason-district-gains" | "vote-reason-district-loses" => p.district,
                _ => continue,
            };
            let (n, dir) = points(p.lean, term);
            assert_eq!(r.args["points"], n.to_string(), "{}: {:?}", w.name, r);
            assert_eq!(r.args["dir"], dir, "{}: {:?}", w.name, r);
        }
    }
    seen
}
