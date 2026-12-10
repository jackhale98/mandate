#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The power broker, the rest (M6 note 27, DEC-030, DEC-096): NPC
//! politicians take the openings by the player's previews; the broker's
//! standing rises and falls and the role changes hands; the broker works
//! against those they oppose in the open, with money for their rivals and
//! rumours; each is a fact the log carries. Deterministic through saves.

use mandate_content::{ContentBundle, bundle::read_dir_sources, load};
use mandate_sim::actions::broker::{self, Opening};
use mandate_sim::characters::{self, CharacterId, town};
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::npc::Inputs;
use mandate_sim::politics::PoliticianId;
use mandate_sim::spine::Cause;
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::Arc;

fn base() -> Arc<ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    Arc::new(load(&src).unwrap().0)
}

fn engine(c: &Arc<ContentBundle>, seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap()
}

fn home(e: &Engine) -> MunicipalityId {
    mandate_sim::player::home(e.state()).unwrap()
}

/// The player's town's broker and an NPC member of its legislature who is
/// not the broker (the first such world from seed 1: deterministic).
fn world(c: &Arc<ContentBundle>) -> (Engine, CharacterId, PoliticianId) {
    for seed in 1..80 {
        let e = engine(c, seed);
        let st = e.state();
        let at = Jurisdiction::town(home(&e));
        let Some(b) = town::broker_of(&st.politics, &st.world, &st.population, at) else {
            continue;
        };
        let npc = mandate_sim::politics::officials_at(&st.politics, at)
            .into_iter()
            .find(|p| {
                st.politics
                    .get(*p)
                    .is_some_and(|x| !x.is_player && x.character != b)
            });
        if let Some(npc) = npc {
            return (e, b, npc);
        }
    }
    panic!("no small world in 1..80 has a broker and an NPC member");
}

/// The newest event so far: `EventLog::after` excludes the id it is given,
/// so a cursor taken with `next_id` would miss the first event recorded.
fn mark(e: &Engine) -> EventId {
    EventId(e.state().events.next_id().0.saturating_sub(1))
}

fn char_of(e: &Engine, p: PoliticianId) -> CharacterId {
    e.state().politics.get(p).unwrap().character
}

#[test]
fn an_npc_does_the_broker_a_favour_as_the_player_would() {
    let c = base();
    let (mut e, b, npc) = world(&c);
    let at = Jurisdiction::town(home(&e));
    let me = char_of(&e, npc);
    let p = broker::preview_by(e.state(), &c, me, Opening::Favour, b, at).expect("open");
    assert_eq!(p.actor, me);
    assert!(p.broker_owes);
    let op = characters::opinion(&e.state().politics, b, me);
    let owed = characters::favours_owed(&e.state().politics, b, me);
    let scandal = e.state().politics.get(npc).unwrap().scandal;
    e.setup(|s| broker::apply(s, &c, Opening::Favour, &p, false));
    let st = e.state();
    assert_eq!(characters::favours_owed(&st.politics, b, me), owed + 1);
    assert!(characters::opinion(&st.politics, b, me) > op);
    // Approval among those who resent the broker, as scandal valence: the
    // preview's figure, × the share of classes it reaches.
    let k = &c.characters.broker;
    let expect: f64 = p
        .approval
        .iter()
        .map(|(d, cl)| -d * cl.len() as f64 / 3.0 * k.npc_valence_per_approval)
        .sum();
    let now = st.politics.get(npc).unwrap().scandal;
    assert!(
        ((now - scandal) as f64 - expect.clamp(-(scandal as f64), 1.0)).abs() < 1e-6,
        "{now} - {scandal} vs {expect}"
    );
    // A fact the log carries, caused by the NPC.
    let ev = st
        .events
        .iter()
        .rev()
        .find(|x| matches!(x.kind, EventKind::BrokerDealt { .. }))
        .expect("the deal is logged");
    match &ev.kind {
        EventKind::BrokerDealt {
            politician,
            broker,
            opening,
            ..
        } => {
            assert_eq!(
                (*politician, *broker, opening.as_str()),
                (npc.0, b.0, "favour")
            );
        }
        _ => unreachable!(),
    }
    assert!(ev.causes.contains(&Cause::Actor(me)));
}

#[test]
fn a_stand_against_the_broker_costs_them_standing_and_cools_them() {
    let c = base();
    let (mut e, b, npc) = world(&c);
    let at = Jurisdiction::town(home(&e));
    let me = char_of(&e, npc);
    let p = broker::preview_by(e.state(), &c, me, Opening::Oppose, b, at).expect("open");
    assert_eq!(p.standing, -c.characters.broker.standing_opposed);
    let before = town::standing(&e.state().politics, b);
    let op = characters::opinion(&e.state().politics, b, me);
    e.setup(|s| broker::apply(s, &c, Opening::Oppose, &p, false));
    let st = e.state();
    assert!((town::standing(&st.politics, b) - (before + p.standing)).abs() < 1e-6);
    assert!(characters::opinion(&st.politics, b, me) < op);
    // Not again within the cooldown, for them as for the player.
    assert!(broker::preview_by(st, &c, me, Opening::Oppose, b, at).is_none());
    assert!(broker::preview_by(st, &c, me, Opening::Expose, b, at).is_none());
}

#[test]
fn the_npc_ai_names_the_opening_its_wants_call_for() {
    let c = base();
    let (mut e, b, npc) = world(&c);
    let at = Jurisdiction::town(home(&e));
    let me = char_of(&e, npc);
    // Indifferent, with no bill and no race: nothing to take.
    e.setup(|s| {
        characters::change_opinion(&mut s.politics, &c, me, b, 0.0);
    });
    let quiet = Inputs::default();
    let none = broker::npc_best(e.state(), &c, npc, at, &quiet);
    assert!(none.is_none_or(|(o, _)| o == Opening::Favour), "{none:?}");
    // Loathing the broker: a stand, worth how far they loathe them.
    e.setup(|s| {
        characters::change_opinion(&mut s.politics, &c, me, b, -300.0);
    });
    let (o, w) = broker::npc_best(e.state(), &c, npc, at, &quiet).expect("a stand");
    assert!(matches!(o, Opening::Oppose | Opening::Expose), "{o:?}");
    let loathing = -(characters::opinion(&e.state().politics, me, b) as f64) / 100.0;
    assert!((w - loathing.clamp(0.0, 1.0)).abs() < 1e-9);
    // The AI scores it: the `broker` action is feasible and positive.
    let mut x = mandate_sim::npc::inputs(e.state(), &c, npc);
    x.broker = Some(o);
    x.broker_opening = w;
    let scored = mandate_sim::npc::score(&c, "pragmatist", &x);
    assert!(
        scored
            .iter()
            .any(|(a, s)| *a == mandate_content::AiAction::Broker && *s > 0.0),
        "{scored:?}"
    );
    // Taking it applies the same preview.
    let mut taken = false;
    e.setup(|s| taken = broker::npc_take(s, &c, npc, at, o));
    assert!(taken);
    assert!(broker::preview_by(e.state(), &c, me, o, b, at).is_none());
}

#[test]
fn a_broker_who_loses_standing_loses_the_role() {
    let c = base();
    let (mut e, b, _) = world(&c);
    let m = home(&e);
    e.setup(|s| town::add_standing(&mut s.politics, b, -50.0));
    // The next month's town character names someone else, and the log says so.
    let first = mark(&e);
    e.apply(Command::AdvanceDays { days: 32 }).unwrap();
    let st = e.state();
    let now = st.politics.characters.towns[m.index()].broker;
    assert!(now.is_some() && now != Some(b), "{now:?} vs {b:?}");
    let changed = st.events.after(first).iter().find(|x| {
        matches!(x.kind, EventKind::BrokerChanged { municipality, was, .. }
            if municipality == m.0 && was == Some(b.0))
    });
    assert!(changed.is_some(), "a broker_changed event in town {}", m.0);
    // Standing fades monthly.
    assert!(town::standing(&st.politics, b) > -50.0);
}

/// Into the first campaign of a world, with the broker of the first race
/// that has two candidates turned against one of them.
fn opposed_race(
    c: &Arc<ContentBundle>,
    seed: u64,
) -> Option<(Engine, usize, CharacterId, PoliticianId)> {
    let mut e = engine(c, seed);
    let mut days = 0;
    while e.state().politics.elections.races.is_empty() && days < 1500 {
        e.apply(Command::AdvanceDays { days: 7 }).unwrap();
        days += 7;
    }
    let st = e.state();
    let (ri, b, target) = st
        .politics
        .elections
        .races
        .iter()
        .enumerate()
        .find_map(|(i, r)| {
            let b = town::broker_of(&st.politics, &st.world, &st.population, r.seat.at())?;
            let t = r.candidates.iter().find(|x| {
                st.politics
                    .get(x.politician)
                    .is_some_and(|p| !p.is_player && p.character != b)
            })?;
            (r.candidates.len() >= 2
                && !r
                    .candidates
                    .iter()
                    .any(|x| st.politics.get(x.politician).unwrap().character == b))
            .then_some((i, b, t.politician))
        })?;
    let tc = st.politics.get(target).unwrap().character;
    e.setup(|s| {
        characters::change_opinion(&mut s.politics, c, b, tc, -300.0);
    });
    Some((e, ri, b, target))
}

#[test]
fn the_broker_funds_the_rival_of_someone_they_oppose() {
    let c = base();
    let mut quiet = (*c).clone();
    quiet.characters.broker.rival_money = 0.0;
    let quiet = Arc::new(quiet);
    for seed in 1..40 {
        let Some((mut a, ri, b, target)) = opposed_race(&c, seed) else {
            continue;
        };
        let st = a.state();
        let Some((ob, against, funded)) = mandate_sim::politics::elections::opposed(
            &st.politics,
            &st.world,
            &st.population,
            &c,
            ri,
        ) else {
            continue;
        };
        assert_eq!(ob, b);
        let race = &st.politics.elections.races[ri];
        assert_eq!(race.candidates[against].politician, target);
        let who = race.candidates[funded].politician;
        if st.politics.get(who).unwrap().is_player {
            continue;
        }
        // A world where the broker already worked against them this
        // campaign has told it (once): the test needs one that has not
        // (re-picked as power shapes moved the worlds, 2026-12-10).
        let told_before = st.events.iter().any(|x| {
            matches!(x.kind, EventKind::BrokerFundedRival { broker, politician, against, .. }
                if broker == b.0 && politician == who.0 && against == target.0)
        });
        if told_before {
            continue;
        }
        let mut z = Engine::from_state(a.state().clone(), quiet.clone()).unwrap();
        let first = mark(&a);
        a.apply(Command::AdvanceDays { days: 7 }).unwrap();
        z.apply(Command::AdvanceDays { days: 7 }).unwrap();
        let worth = |e: &Engine| {
            let st = e.state();
            let r = &st.politics.elections.races[ri];
            let cand = r.candidates.iter().find(|x| x.politician == who).unwrap();
            st.politics.get(who).unwrap().funds + cand.spent
        };
        assert!(worth(&a) > worth(&z), "seed {seed}");
        let told: Vec<_> = a
            .state()
            .events
            .after(first)
            .iter()
            .filter(|x| {
                matches!(x.kind, EventKind::BrokerFundedRival { broker, politician, against, .. }
                if broker == b.0 && politician == who.0 && against == target.0)
            })
            .collect();
        assert_eq!(told.len(), 1, "told once (seed {seed})");
        // Told once a campaign, not every week.
        let mid = mark(&a);
        a.apply(Command::AdvanceDays { days: 7 }).unwrap();
        assert!(
            !a.state().events.after(mid).iter().any(|x| matches!(
                x.kind,
                EventKind::BrokerFundedRival { politician, .. } if politician == who.0
            )) || a.state().politics.elections.races.is_empty()
        );
        // The one worked against knows, and thinks less of the broker.
        let tc = a.state().politics.get(target).unwrap().character;
        assert!(characters::opinion(&a.state().politics, tc, b) < 0.0);
        return;
    }
    panic!("no small world in 1..40 had a race the broker could work against");
}

#[test]
fn the_broker_spreads_rumours_about_those_they_oppose() {
    let c = base();
    let mut loud = (*c).clone();
    loud.characters.broker.rumour_chance = 1.0;
    let loud = Arc::new(loud);
    let (e, b, npc) = world(&c);
    let mut e = Engine::from_state(e.state().clone(), loud.clone()).unwrap();
    let me = char_of(&e, npc);
    // Make the NPC the one the broker thinks least of.
    e.setup(|s| {
        characters::change_opinion(&mut s.politics, &loud, b, me, -300.0);
    });
    let first = mark(&e);
    e.apply(Command::EndTurn).unwrap();
    let st = e.state();
    let ev = st
        .events
        .after(first)
        .iter()
        .find(|x| match x.kind {
            EventKind::RumourSpread { politician, .. }
            | EventKind::ScandalBroke { politician, .. } => politician == npc.0,
            _ => false,
        })
        .expect("a rumour or a secret came out about them");
    assert!(ev.causes.contains(&Cause::Actor(b)), "{:?}", ev.causes);
    // The leak is a hidden fact of the broker's, naming the target.
    let leak = st
        .narrative
        .hidden
        .iter()
        .rev()
        .find(|h| h.cause == Some(Cause::Actor(b)))
        .expect("the broker's act is hidden");
    assert!(
        leak.actors
            .contains(&mandate_sim::narrative::Actor::Person { id: me })
    );
    // Not again while one about them is still spreading.
    let at = Jurisdiction::town(home(&e));
    e.setup(|s| {
        if !s.media.rumours.iter().any(|u| u.about == npc) {
            // The first came out as a scandal: spread a rumour now.
            broker::rumour_turn(s, &loud, at, 1.0);
        }
        for u in s.media.rumours.iter_mut().filter(|u| u.about == npc) {
            u.weeks = 0;
            u.corrected = None;
        }
    });
    let count = |e: &Engine| {
        e.state()
            .media
            .rumours
            .iter()
            .filter(|u| u.about == npc)
            .count()
    };
    let before = count(&e);
    if before > 0 {
        e.setup(|s| broker::rumour_turn(s, &loud, at, 1.0));
        assert_eq!(count(&e), before);
    }
}

/// NPC turns that take the openings and the broker's moves replay exactly,
/// and survive save → load.
#[test]
fn broker_moves_are_deterministic_through_saves() {
    let c = base();
    let run = || {
        let (mut e, _, _) = world(&c);
        for _ in 0..12 {
            e.apply(Command::EndTurn).unwrap();
        }
        e
    };
    let mut a = run();
    let z = run();
    assert_eq!(a.state_hash(), z.state_hash());
    let json = serde_json::to_string(a.state()).unwrap();
    let state: mandate_sim::State = serde_json::from_str(&json).unwrap();
    let mut h = Engine::from_state(state, c.clone()).unwrap();
    for _ in 0..12 {
        a.apply(Command::EndTurn).unwrap();
        h.apply(Command::EndTurn).unwrap();
    }
    assert_eq!(a.state_hash(), h.state_hash());
}

/// The content with this task's mechanisms switched off: the NPC AI's
/// `broker` action, the broker's standing, rival money and rumours.
fn without(c: &ContentBundle) -> ContentBundle {
    let mut off = c.clone();
    for a in off.politics.ai.actions.iter_mut() {
        if a.action == mandate_content::AiAction::Broker {
            a.weight = 0.0;
        }
    }
    let k = &mut off.characters.broker;
    k.standing_win = 0.0;
    k.standing_loss = 0.0;
    k.standing_exposed = 0.0;
    k.standing_opposed = 0.0;
    k.rival_money = 0.0;
    k.rumour_chance = 0.0;
    k.standing_hold = 0.0;
    off
}

/// Who holds each post, by name (post key → name), sorted.
fn holders(e: &Engine) -> Vec<(String, String)> {
    let st = e.state();
    let mut v: Vec<(String, String)> = st
        .politics
        .politicians
        .iter()
        .filter_map(|p| Some((format!("{:?}", p.role.post()?), p.full_name())))
        .collect();
    v.sort();
    v
}

/// The probe for the acceptance figures (report only): 16 small worlds (as the bots),
/// the player idle for `MANDATE_PROBE_TURNS` turns (default 100, about four
/// years). Counts what NPCs and brokers did, and how far who holds what
/// differs from the same seeds with these mechanisms off.
/// `cargo test -p mandate-worldgen --test broker_rest -- --ignored --nocapture probe`
#[test]
#[ignore]
fn probe() {
    let c = base();
    let off = Arc::new(without(&c));
    let turns: u32 = std::env::var("MANDATE_PROBE_TURNS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    println!(
        "seed  lobby favour oppose expose  changed (off) funded rumours  start-diff end-diff played-diff posts"
    );
    let (mut with_deals, mut with_change, mut sum_end, mut sum_posts, mut sum_played) =
        (0, 0, 0, 0, 0);
    for seed in 1..=16u64 {
        let run = |mut e: Engine| {
            let start = holders(&e);
            let first = mark(&e);
            for _ in 0..turns {
                if e.apply(Command::EndTurn).is_err() {
                    break;
                }
            }
            (e, start, first)
        };
        let world = |content: &Arc<ContentBundle>| {
            generate(&WorldConfig::new(seed, WorldSize::Small), content.clone()).unwrap()
        };
        let a = world(&c);
        // The same starting world, played with the mechanisms off.
        let y = Engine::from_state(a.state().clone(), off.clone()).unwrap();
        let (a, a0, first) = run(a);
        let (y, _, _) = run(y);
        // A world generated and played with them off (its history differs too).
        let (z, z0, zfirst) = run(world(&off));
        let mut n = [0u32; 4];
        let (mut changed, mut funded, mut rumours) = (0, 0, 0);
        let st = a.state();
        for ev in st.events.iter() {
            match &ev.kind {
                EventKind::BrokerDealt { opening, .. } if ev.id >= first => {
                    let i = ["lobby", "favour", "oppose", "expose"]
                        .iter()
                        .position(|x| x == opening)
                        .unwrap_or(0);
                    n[i] += 1;
                }
                EventKind::BrokerChanged { .. } if ev.id >= first => changed += 1,
                EventKind::BrokerFundedRival { .. } if ev.id >= first => funded += 1,
                // A rumour a broker spread (the player's leak is the
                // player's act, not an actor's).
                EventKind::RumourSpread { .. }
                    if ev.id >= first && ev.causes.iter().any(|x| matches!(x, Cause::Actor(_))) =>
                {
                    rumours += 1
                }
                _ => {}
            }
        }
        let changed_off = z
            .state()
            .events
            .iter()
            .filter(|x| x.id >= zfirst && matches!(x.kind, EventKind::BrokerChanged { .. }))
            .count();
        let diff = |x: &[(String, String)], y: &[(String, String)]| {
            x.iter().filter(|p| !y.contains(p)).count()
        };
        let (h, hz) = (holders(&a), holders(&z));
        let end = diff(&h, &hz);
        let played = diff(&h, &holders(&y));
        println!(
            "{seed:>4}  {:>5} {:>6} {:>6} {:>6}  {changed:>7} {changed_off:>5} {funded:>6} {rumours:>7}  {:>10} {end:>8} {played:>11} {:>5}",
            n[0],
            n[1],
            n[2],
            n[3],
            diff(&a0, &z0),
            h.len()
        );
        with_deals += (n.iter().sum::<u32>() > 0) as u32;
        with_change += (changed > 0) as u32;
        sum_end += end;
        sum_played += played;
        sum_posts += h.len();
    }
    println!(
        "worlds with NPC openings: {with_deals}/16; with a change of broker: {with_change}/16; posts held by someone else at the end: {sum_end}/{sum_posts} (generated and played without), {sum_played}/{sum_posts} (the same start, played without)"
    );
}
