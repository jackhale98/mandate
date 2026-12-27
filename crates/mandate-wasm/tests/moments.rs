#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! The big moments (DEC-121), as the client is told them: a crisis's ending
//! and the player's first law come with someone to say what it came to, and
//! election night is counted in parts of the real totals before the result.

use mandate_content::ContentBundle;
use mandate_content::arcs::ArcRank;
use mandate_protocol::campaign::campaign_view;
use mandate_protocol::moments::MomentView;
use mandate_protocol::recap::recap_view;
use mandate_sim::Engine;
use mandate_sim::environment::HazardKind;
use mandate_sim::standin::{self, Career, Kind, Stepped};
use mandate_testkit::{self as kit, end_turn, exit_of, only, pack, world};
use std::sync::Arc;

fn moments(e: &Engine) -> Vec<MomentView> {
    recap_view(e, None).map(|r| r.moments).unwrap_or_default()
}

/// Every ending of every crisis is told by one of its people (the
/// validator's rule, over the base pack).
#[test]
fn every_crisis_has_someone_to_tell_how_it_ended() {
    let b = pack();
    let mut told = 0;
    for a in b.arcs.iter().filter(|a| a.rank == ArcRank::Crisis) {
        for s in a.stages.iter() {
            if let Some(x) = &s.exit {
                assert!(x.moment.is_some(), "{} `{}`", a.id, s.id);
                told += 1;
            }
        }
    }
    println!("{told} endings of crises told");
    assert!(told >= 30);
}

/// Nobody did anything about the heat: the turn it ends in opens on the
/// nurse, with the toll in the record's own line, and once.
#[test]
fn a_heatwaves_toll_is_told_by_the_nurse() {
    let c = only(&["arc.heatwave"]);
    let mut e = world(&c, 1);
    kit::plant_hazard(&mut e, HazardKind::Heatwave, 0.9);
    let run = kit::raised(&mut e, "arc.heatwave");
    let nurse = run.person("nurse").unwrap();
    let mut seen = Vec::new();
    for _ in 0..20 {
        end_turn(&mut e);
        seen.extend(moments(&e).into_iter().filter(|m| m.kind == "ending"));
    }
    assert_eq!(exit_of(&e, "arc.heatwave").as_deref(), Some("toll"));
    assert_eq!(seen.len(), 1, "told once: {seen:?}");
    let m = &seen[0];
    assert_eq!(m.text.key, "arc-heatwave-toll");
    assert_eq!(m.person.as_ref().unwrap().id, Some(nurse.0));
    let line = m.line.as_ref().unwrap();
    assert_eq!(line.key, "moment-arc-heatwave-toll");
    let dead: u32 = m.text.args["heat_deaths"].parse().unwrap();
    assert!(dead > 0);
    assert_eq!(line.args["heat_deaths"], m.text.args["heat_deaths"]);
    assert!(m.headline.is_some());
}

/// A career played by the engaged stand-in: what it is told.
fn career(c: &Arc<ContentBundle>, seed: u64, turns: u32, mut at: impl FnMut(&Engine)) {
    let mut e = world(c, seed);
    let mut car = Career::new(Kind::Engaged);
    for _ in 0..turns {
        let over = standin::step(&mut e, &mut car);
        at(&e);
        if over == Stepped::Over || e.state().player.is_none() {
            break;
        }
    }
}

#[test]
fn the_first_law_is_told_once_by_a_member_who_voted_for_it() {
    let c = Arc::new(pack());
    let mut told = 0;
    for seed in 1..=4u64 {
        let mut laws: Vec<MomentView> = Vec::new();
        career(&c, seed, 30, |e| {
            for m in moments(e).into_iter().filter(|m| m.kind == "law") {
                let Some(p) = &m.person else {
                    laws.push(m);
                    continue;
                };
                let st = e.state();
                let me = st.player.as_ref().unwrap().politician;
                assert_ne!(
                    st.politics.get(me).map(|x| x.character.0),
                    p.id,
                    "seed {seed}: never the player"
                );
                assert!(m.line.is_some());
                laws.push(m);
            }
        });
        assert!(laws.len() <= 1, "seed {seed}: {laws:?}");
        for l in &laws {
            println!("seed {seed}: {} {:?}", l.text.key, l.line);
            assert!(l.text.args.contains_key("policy_key"));
        }
        told += laws.len();
    }
    assert!(told > 0);
}

#[test]
fn election_night_counts_the_real_votes_and_the_opponent_speaks() {
    let c = Arc::new(pack());
    let mut nights = 0;
    for seed in 1..=4u64 {
        let mut last = None;
        career(&c, seed, 30, |e| {
            let v = campaign_view(e).unwrap();
            let day = v.last_election.as_ref().map(|d| d.day_number);
            if day == last {
                return;
            }
            last = day;
            let Some(r) = v.results.iter().find(|r| r.player_ran) else {
                assert!(v.night.is_empty());
                return;
            };
            if r.candidates.len() < 2 {
                assert!(r.count.is_none());
                return;
            }
            nights += 1;
            let count = r.count.as_ref().unwrap();
            assert!(count.rows[0].is_player);
            assert_eq!(count.rows.len(), r.candidates.len());
            let mut before = vec![0; count.rows.len()];
            for s in &count.steps {
                assert!((s.shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
                for (i, row) in count.rows.iter().enumerate() {
                    let all = r
                        .candidates
                        .iter()
                        .find(|c| c.name == row.name)
                        .unwrap()
                        .votes;
                    assert!(before[i] <= s.votes[i] && s.votes[i] <= all);
                    before[i] = s.votes[i];
                }
            }
            // The same night reads the same way twice.
            assert_eq!(campaign_view(e).unwrap().results, v.results);
            let said = &v.night[0];
            assert_eq!(said.who, "opponent");
            let side = if r.player_won { "concede" } else { "win" };
            assert!(
                said.line.key.starts_with(&format!("night-{side}-")),
                "{:?}",
                said.line
            );
            println!(
                "seed {seed}: won {} {:?} then {:?}",
                r.player_won,
                said.line,
                v.night.get(1).map(|n| &n.line.key)
            );
        });
    }
    assert!(nights >= 4, "{nights}");
}
