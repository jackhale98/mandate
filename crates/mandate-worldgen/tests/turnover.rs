#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Audit fixes 4 and 7 (`docs/design/research/SIMULATION_AUDIT.md`): control
//! of an office can change hands when the record and the town's mood turn
//! (time for a change, a credible challenger, the player's coattails), and
//! the vote model's dead mechanisms do something (directional voting in a
//! polarised constituency; trust in the town hall brings voters out and
//! moves with the town hall's record). Every assertion is "it can happen"
//! or a direction, never a balance figure.

use mandate_content::{ContentBundle, bundle::read_dir_sources, load};
use mandate_sim::politics::elections::{Candidate, Race, expected_shares};
use mandate_sim::politics::{PartyId, PoliticianId, Post};
use mandate_sim::scheduler::Reads;
use mandate_sim::state::GamePhase;
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine, State};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn base() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        let src =
            read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        Arc::new(load(&src).unwrap().0)
    })
    .clone()
}

fn with(f: impl FnOnce(&mut ContentBundle)) -> Arc<ContentBundle> {
    let mut c = (*base()).clone();
    f(&mut c);
    Arc::new(c)
}

fn world(seed: u64, content: Arc<ContentBundle>) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), content).unwrap()
}

/// The town's office, its holder and the holder's party.
fn office(st: &State, m: usize) -> Option<(Post, PoliticianId, PartyId)> {
    let at = Jurisdiction::town(MunicipalityId(m as u32));
    let o = st.politics.offices.iter().find(|o| o.at == at)?;
    let id = o.holder?;
    let party = st.politics.get(id)?.party?;
    Some((
        Post::Office {
            office: o.office,
            at,
        },
        id,
        party,
    ))
}

/// A two-way race for town `m`'s office: its holder (who runs) against a
/// member of another party, both equally known, neither the player.
fn office_race(st: &State, m: usize) -> Option<Race> {
    let (seat, holder, party) = office(st, m)?;
    let player = st.player.as_ref().map(|p| p.politician);
    let rival = st
        .politics
        .politicians
        .iter()
        .find(|p| p.party.is_some_and(|x| x != party) && Some(p.id) != player)?;
    let hoods: Vec<u32> = seat
        .hoods(&st.world)
        .into_iter()
        .map(|h| h as u32)
        .collect();
    let n = hoods.len();
    let cand = |id: PoliticianId, party: Option<PartyId>| Candidate {
        politician: id,
        party,
        awareness: vec![0.5; n],
        awareness_start: vec![0.5; n],
        persuasion: vec![0.0; n],
        mobilisation: vec![0.0; n],
        contacts: vec![0.0; n],
        spent: 0.0,
    };
    Some(Race {
        seat,
        opened: st.calendar.date,
        election_day: st.calendar.date,
        hoods,
        incumbent: Some(holder),
        candidates: vec![cand(holder, Some(party)), cand(rival.id, rival.party)],
        partisan: true,
        shock: vec![0.0; 2],
        poll_bias_z: vec![0.0; 2],
    })
}

/// The holder's expected share with its party in its `terms`-th
/// consecutive term and the town's approval of its government set to
/// `approval` (every cohort).
fn holder_share(
    st: &State,
    c: &ContentBundle,
    race: &Race,
    terms: u8,
    approval: Option<f32>,
) -> f64 {
    let mut s = st.clone();
    if let Post::Office { office, at } = race.seat {
        for o in s.politics.offices.iter_mut() {
            if o.at == at && o.office == office {
                o.party_terms = terms;
            }
        }
    }
    if let Some(a) = approval {
        for h in &race.hoods {
            for co in s.population.hoods[*h as usize].cohorts.iter_mut() {
                co.gov_approval = a;
            }
        }
    }
    expected_shares(&s.politics, &Reads::of_state(&s, c), race)[0]
}

/// The nation's approval of local government (residents' mean).
fn national(st: &State) -> f32 {
    let (mut s, mut n) = (0.0, 0.0);
    for h in &st.population.hoods {
        for c in &h.cohorts {
            s += c.gov_approval as f64 * c.count as f64;
            n += c.count as f64;
        }
    }
    (s / n) as f32
}

#[test]
fn a_party_long_in_office_pays_for_its_time() {
    let c = base();
    let v = &c.politics.vote;
    assert!(
        v.change_per_term > 0.0,
        "the base pack has time for a change"
    );
    let e = world(2026, c.clone());
    let st = e.state();
    let race = office_race(st, 0).unwrap();
    let grace = v.change_grace_terms;
    let cap = grace + v.change_cap_terms;
    let first = holder_share(st, &c, &race, 1, None);
    let at_grace = holder_share(st, &c, &race, grace, None);
    let longer = holder_share(st, &c, &race, grace + 2, None);
    let at_cap = holder_share(st, &c, &race, cap, None);
    let beyond = holder_share(st, &c, &race, cap + 3, None);
    println!("terms 1 {first:.4}, grace {at_grace:.4}, +2 {longer:.4}, cap {at_cap:.4}");
    assert_eq!(first, at_grace, "no cost within the grace");
    assert!(
        longer < at_grace && at_cap < longer,
        "the cost grows a term at a time"
    );
    assert_eq!(at_cap, beyond, "and stops at the cap");
    // Switched off, terms change nothing.
    let off = with(|c| c.politics.vote.change_per_term = 0.0);
    assert_eq!(
        holder_share(st, &off, &race, 1, None),
        holder_share(st, &off, &race, cap, None)
    );
}

#[test]
fn a_long_ruling_party_with_poor_approval_can_lose() {
    let c = base();
    let v = &c.politics.vote;
    let long = v.change_grace_terms + v.change_cap_terms;
    let mut flipped = 0;
    let mut leading = 0;
    for seed in [2026u64, 7, 31] {
        let e = world(seed, c.clone());
        let st = e.state();
        let nat = national(st);
        for m in 0..st.world.municipalities.len() {
            let Some(race) = office_race(st, m) else {
                continue;
            };
            // A party in its first term, governing as well as the nation's.
            let fresh = holder_share(st, &c, &race, 1, Some(nat));
            if fresh <= 0.5 {
                continue;
            }
            leading += 1;
            // The same party long in office, and the town souring on it.
            let tired = holder_share(st, &c, &race, long, Some(nat - 0.15));
            assert!(tired < fresh, "town {m}: {tired} against {fresh}");
            if tired < 0.5 {
                flipped += 1;
            }
        }
    }
    println!(
        "{flipped} of {leading} leading governing parties lose when long in office and unpopular"
    );
    assert!(leading > 0);
    assert!(flipped > 0, "a long-ruling, unpopular party can lose");
}

#[test]
fn party_terms_count_consecutive_wins() {
    let c = base();
    let mut e = world(11, c);
    // Every held office starts counted.
    for o in &e.state().politics.offices {
        if o.holder.is_some() {
            assert!(o.party_terms >= 1);
        }
    }
    let before = |st: &State| -> Vec<(Option<PartyId>, u8)> {
        st.politics
            .offices
            .iter()
            .map(|o| {
                (
                    o.holder
                        .and_then(|id| st.politics.get(id))
                        .and_then(|p| p.party),
                    o.party_terms,
                )
            })
            .collect()
    };
    let start = e.state().politics.elections.last_election;
    let mut prev = before(e.state());
    let mut turns = 0;
    while e.state().politics.elections.last_election == start {
        prev = before(e.state());
        e.apply(Command::EndTurn).unwrap();
        turns += 1;
        assert!(turns < 120, "an election within four years");
    }
    let now = before(e.state());
    let (mut kept, mut changed) = (0, 0);
    for ((p0, t0), (p1, t1)) in prev.iter().zip(&now) {
        if p0.is_some() && p0 == p1 {
            assert_eq!(
                *t1,
                t0.max(&1) + 1,
                "a party that keeps the office adds a term"
            );
            kept += 1;
        } else {
            assert_eq!(*t1, 1, "a new party starts at one term");
            changed += 1;
        }
    }
    println!("offices kept {kept}, changed hands {changed}");
    assert!(kept + changed > 0);
}

/// Office candidates in the first campaign of play who sat on the town's
/// council when it opened, by whether their party held the office.
fn member_challengers(content: Arc<ContentBundle>) -> (usize, usize, Vec<f32>) {
    let mut e = world(2026, content);
    let mut turns = 0;
    while e.state().calendar.phase != GamePhase::Campaign {
        e.apply(Command::EndTurn).unwrap();
        turns += 1;
        assert!(turns < 120);
    }
    let st = e.state();
    let (mut opposition, mut governing) = (0, 0);
    let mut recruits = Vec::new();
    for race in st
        .politics
        .elections
        .races
        .iter()
        .filter(|r| r.seat.is_office())
    {
        let gov = race
            .incumbent
            .and_then(|id| st.politics.get(id))
            .and_then(|p| p.party);
        for cd in &race.candidates {
            if Some(cd.politician) == race.incumbent {
                continue;
            }
            let Some(p) = st.politics.get(cd.politician) else {
                continue;
            };
            let member = st
                .politics
                .bodies
                .iter()
                .any(|b| b.at == race.seat.at() && b.members.contains(&cd.politician));
            match (member, cd.party == gov) {
                (true, false) => opposition += 1,
                (true, true) => governing += 1,
                (false, false) if !p.is_player && p.years_in_office == 0 => {
                    recruits.push(p.oratory)
                }
                _ => {}
            }
        }
    }
    (opposition, governing, recruits)
}

#[test]
fn a_weak_governing_party_draws_a_credible_challenger() {
    // No weakness and no base chance: no member ever stands for the office.
    let none = with(|c| {
        let ch = &mut c.politics.vote.challenger;
        ch.member_runs = 0.0;
        ch.record_scale = 0.0;
        ch.per_term = 0.0;
        ch.quality = 0.0;
    });
    let (opp, gov, _) = member_challengers(none);
    assert_eq!((opp, gov), (0, 0));
    // Every governing party weak (any term beyond the grace, or approval
    // below the nation's): known members stand against it, and fresh
    // recruits are the better for it.
    let weak = with(|c| {
        let ch = &mut c.politics.vote.challenger;
        ch.member_runs = 0.0;
        ch.record_scale = 0.0;
        ch.per_term = 1.0;
        ch.quality = 1.0;
        c.politics.vote.change_grace_terms = 0;
    });
    let (opp, gov, recruits) = member_challengers(weak);
    println!("opposition members standing {opp}, governing {gov}, recruits {recruits:?}");
    assert!(
        opp > 0,
        "a weak governing party draws members of other parties"
    );
    assert_eq!(gov, 0, "its own members are not drawn by its weakness");
    assert!(recruits.iter().all(|o| *o >= 0.999), "{recruits:?}");
}

/// The other parties' candidates for the player's own seat in the first
/// campaign of play, the player's record held at `record` until then: how
/// many were names already known (a politician from before the campaign
/// opened), and each fresh recruit's oratory and integrity (one made when
/// it opened: ids are never reused). Several worlds. With `fresh`, nobody
/// out of office is ambitious enough to stand again, so every other party
/// recruits.
fn seat_challengers(
    content: Arc<ContentBundle>,
    record: f32,
    fresh: bool,
) -> (usize, Vec<(f32, f32)>) {
    let (mut known, mut recruits) = (0, Vec::new());
    for seed in [2026, 7, 31] {
        let mut e = world(seed, content.clone());
        let me = e.state().player.as_ref().unwrap().politician;
        let mut turns = 0;
        let mut newest = 0;
        while e.state().calendar.phase != GamePhase::Campaign {
            newest = e
                .state()
                .politics
                .politicians
                .iter()
                .map(|p| p.id.0)
                .max()
                .unwrap_or(0);
            e.setup(|s| {
                s.politics.get_mut(me).unwrap().record = record;
                if fresh {
                    for p in s.politics.politicians.iter_mut() {
                        if !p.in_office() {
                            p.ambition = 0.0;
                        }
                    }
                }
            });
            e.apply(Command::EndTurn).unwrap();
            turns += 1;
            assert!(turns < 120);
        }
        let st = e.state();
        let race = st
            .politics
            .elections
            .races
            .iter()
            .find(|r| r.incumbent == Some(me))
            .expect("the player defends their seat");
        let party = st.politics.get(me).and_then(|p| p.party);
        for cd in race.candidates.iter().filter(|c| c.party != party) {
            let p = st.politics.get(cd.politician).unwrap();
            if p.id.0 <= newest {
                known += 1;
            } else {
                recruits.push((p.oratory, p.integrity));
            }
        }
    }
    (known, recruits)
}

#[test]
fn a_seat_held_on_a_thin_record_draws_a_credible_challenger() {
    // Tuning pass, 2026-12-15: a sitting member's own record is their
    // weakness (`challenger.seat_record_scale`). Made weak (no record), the
    // other parties field a known name where they have one and recruits at
    // full quality where they do not.
    let content = with(|c| {
        c.politics.vote.challenger.seat_record_scale = 10.0;
        c.politics.vote.challenger.quality = 1.0;
    });
    let (known, recruits) = seat_challengers(content.clone(), 0.0, false);
    println!("thin record: known names {known}, recruits {recruits:?}");
    assert!(known > 0 && recruits.is_empty(), "{known} {recruits:?}");
    let (_, recruits) = seat_challengers(content.clone(), 0.0, true);
    println!("thin record, nobody known: recruits {recruits:?}");
    assert!(!recruits.is_empty());
    assert!(
        recruits.iter().all(|(o, i)| *o >= 0.999 && *i >= 0.999),
        "{recruits:?}"
    );
    // A sound record draws ordinary recruits.
    let (_, recruits) = seat_challengers(content, 1.0, true);
    println!("sound record: recruits {recruits:?}");
    assert!(
        recruits.iter().any(|(o, i)| *o < 0.999 || *i < 0.999),
        "{recruits:?}"
    );
    // And with the scale at 0, a thin record draws them too.
    let off = with(|c| {
        c.politics.vote.challenger.seat_record_scale = 0.0;
        c.politics.vote.challenger.quality = 1.0;
    });
    let (_, recruits) = seat_challengers(off, 0.0, true);
    assert!(
        recruits.iter().any(|(o, i)| *o < 0.999 || *i < 0.999),
        "{recruits:?}"
    );
}

#[test]
fn the_players_coattails_carry_their_partys_nominee() {
    let c = base();
    let e = world(2026, c.clone());
    let st = e.state();
    let me = st.player.as_ref().unwrap().politician;
    let mine = st.politics.get(me).unwrap().party.unwrap();
    // A race for the home town's office the player is not in: a nominee of
    // their party against one of another, neither holding it.
    let m = mandate_sim::player::home(st).unwrap().0 as usize;
    let mut race = office_race(st, m).unwrap();
    let pick = |own: bool| {
        st.politics
            .politicians
            .iter()
            .find(|p| p.id != me && p.party.is_some() && (p.party == Some(mine)) == own)
            .unwrap()
    };
    for (k, p) in [pick(true), pick(false)].into_iter().enumerate() {
        race.candidates[k].politician = p.id;
        race.candidates[k].party = p.party;
    }
    race.incumbent = None;
    let share = |c: &ContentBundle, approval: f32| {
        let mut s = st.clone();
        for h in &race.hoods {
            for co in s.population.hoods[*h as usize].cohorts.iter_mut() {
                co.player_awareness = 0.8;
                co.player_approval = approval;
            }
        }
        expected_shares(&s.politics, &Reads::of_state(&s, c), &race)[0]
    };
    let liked = share(&c, 0.5);
    let neutral = share(&c, 0.0);
    let disliked = share(&c, -0.5);
    println!("town {m}: the player's nominee {disliked:.4} / {neutral:.4} / {liked:.4}");
    assert!(liked > neutral && neutral > disliked);
    let off = with(|c| c.politics.vote.coattail_weight = 0.0);
    assert_eq!(share(&off, 0.5), share(&off, -0.5));
}

/// The expected share of a candidate who takes the voters' side on every
/// issue intensely (twice as far from the centre as the voters) against
/// one at the centre, in a ward whose cohorts are spread `spread` around
/// their mean on every attitude.
fn intense_share(st: &State, c: &ContentBundle, spread: f32) -> f64 {
    let mut s = st.clone();
    let at = Jurisdiction::town(MunicipalityId(0));
    let ward = at.constituencies(&s.world).next().unwrap().clone();
    let hoods: Vec<u32> = ward.neighborhoods.iter().map(|h| h.0).collect();
    let na = s.population.attitude_count();
    // Cohorts alternate either side of 0.2 on every attitude.
    for h in &hoods {
        for (i, co) in s.population.hoods[*h as usize]
            .cohorts
            .iter_mut()
            .enumerate()
        {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            for a in 0..na {
                co.attitudes[a] = 0.2 + side * spread;
            }
        }
    }
    let ids: Vec<PoliticianId> = s
        .politics
        .politicians
        .iter()
        .filter(|p| !p.is_player)
        .take(2)
        .map(|p| p.id)
        .collect();
    for (k, id) in ids.iter().enumerate() {
        let p = s.politics.get_mut(*id).unwrap();
        p.attitudes = vec![if k == 0 { 0.6 } else { 0.2 }; na];
        p.oratory = 0.5;
        p.integrity = 0.5;
        p.scandal = 0.0;
        p.home = u32::MAX;
    }
    let body = s.politics.bodies.iter().find(|b| b.at == at).unwrap().body;
    let n = hoods.len();
    let race = Race {
        seat: Post::Seat {
            body,
            at,
            constituency: Some(ward.id),
        },
        opened: s.calendar.date,
        election_day: s.calendar.date,
        hoods,
        incumbent: None,
        candidates: ids
            .iter()
            .map(|id| Candidate {
                politician: *id,
                party: None,
                awareness: vec![0.6; n],
                awareness_start: vec![0.6; n],
                persuasion: vec![0.0; n],
                mobilisation: vec![0.0; n],
                contacts: vec![0.0; n],
                spent: 0.0,
            })
            .collect(),
        partisan: false,
        shock: vec![0.0; 2],
        poll_bias_z: vec![0.0; 2],
    };
    expected_shares(&s.politics, &Reads::of_state(&s, c), &race)[0]
}

#[test]
fn directional_voting_engages_where_the_electorate_is_polarised() {
    let c = base();
    let v = &c.politics.vote;
    assert!(v.beta_high > v.beta_low);
    let e = world(2026, c.clone());
    let st = e.state();
    // β held at its calm value: directional voting switched off.
    let flat = with(|c| c.politics.vote.beta_high = c.politics.vote.beta_low);
    // A calm ward (spread under polarization_low): β is beta_low either way.
    let calm = (v.polarization_low * 0.5) as f32;
    assert_eq!(intense_share(st, &c, calm), intense_share(st, &flat, calm));
    // A polarised ward: β rises, and the intense candidate gains.
    let hot = (v.polarization_high * 1.5) as f32;
    let on = intense_share(st, &c, hot);
    let off = intense_share(st, &flat, hot);
    println!("intense candidate, polarised ward: {on:.4} with β rising, {off:.4} without");
    assert!(on > off);
}

fn mean_turnout(e: &Engine) -> f64 {
    let st = e.state();
    let last = st.politics.elections.last_election;
    let r: Vec<f64> = st
        .politics
        .elections
        .results
        .iter()
        .filter(|r| Some(r.date) == last)
        .map(|r| r.turnout as f64)
        .collect();
    r.iter().sum::<f64>() / r.len().max(1) as f64
}

#[test]
fn trust_in_the_town_hall_brings_voters_out() {
    let c = base();
    let mut e = world(2026, c.clone());
    let mut turns = 0;
    while e.state().calendar.phase != GamePhase::Campaign {
        e.apply(Command::EndTurn).unwrap();
        turns += 1;
        assert!(turns < 120);
    }
    let run = |trust: f32, content: Arc<ContentBundle>| {
        let mut s = e.state().clone();
        for h in s.population.hoods.iter_mut() {
            for co in h.cohorts.iter_mut() {
                co.trust = trust;
            }
        }
        let mut x = Engine::from_state(s, content).unwrap();
        let start = x.state().politics.elections.last_election;
        while x.state().politics.elections.last_election == start {
            x.apply(Command::EndTurn).unwrap();
        }
        mean_turnout(&x)
    };
    let low = run(0.3, c.clone());
    let high = run(0.8, c.clone());
    println!("turnout: trust 0.3 {low:.4}, trust 0.8 {high:.4}");
    assert!(high > low);
    let off = with(|c| c.politics.turnout.trust_duty = 0.0);
    assert_eq!(run(0.3, off.clone()), run(0.8, off));
}

/// Every cohort starts at the same trust; a month later, the mean trust
/// of cohorts whose approval of their town hall beats the nation's by 5
/// points, and of those that trail it by 5.
fn trust_by_record(content: Arc<ContentBundle>) -> (f64, f64) {
    let mut e = world(2026, content);
    e.setup(|s| {
        for h in s.population.hoods.iter_mut() {
            for co in h.cohorts.iter_mut() {
                co.trust = 0.55;
            }
        }
    });
    e.apply(Command::AdvanceDays { days: 35 }).unwrap();
    let st = e.state();
    let nat = national(st) as f64;
    let (mut above, mut below) = ((0.0, 0.0), (0.0, 0.0));
    for h in &st.population.hoods {
        for co in &h.cohorts {
            let w = co.count as f64;
            let t = if co.gov_approval as f64 > nat + 0.05 {
                &mut above
            } else if (co.gov_approval as f64) < nat - 0.05 {
                &mut below
            } else {
                continue;
            };
            t.0 += co.trust as f64 * w;
            t.1 += w;
        }
    }
    (above.0 / above.1, below.0 / below.1)
}

#[test]
fn trust_follows_the_town_halls_record() {
    let (a, b) = trust_by_record(base());
    println!("trust where approval beats the nation's {a:.4}, trails it {b:.4}");
    assert!(a > b);
    let (a, b) = trust_by_record(with(|c| c.opinion.trust.rate = 0.0));
    assert!(
        (a - b).abs() < 1e-4,
        "at rate 0 trust does not move: {a} {b}"
    );
}

/// The contact the player's party's nominee for the home town's office has
/// had, after the player canvasses a neighbourhood of their ward in the
/// first campaign (`None`: no such nominee in this world).
fn ticket_contact(content: Arc<ContentBundle>) -> Option<(f32, f32)> {
    use mandate_sim::actions::{Action, PlayerCommand};
    let mut e = world(2026, content);
    let mut turns = 0;
    while e.state().calendar.phase != GamePhase::Campaign {
        e.apply(Command::EndTurn).unwrap();
        turns += 1;
        assert!(turns < 120);
    }
    let hood = {
        let st = e.state();
        mandate_sim::policy::ward_hoods(&st.world, st.player.as_ref().unwrap().district())[0] as u32
    };
    let contact = |st: &State| -> Option<f32> {
        let me = st.player.as_ref()?.politician;
        let mine = st.politics.get(me)?.party?;
        let race = st.politics.elections.races.iter().find(|r| {
            r.seat.is_office()
                && r.hoods.contains(&hood)
                && !r.candidates.iter().any(|c| c.politician == me)
        })?;
        let c = race.candidates.iter().find(|c| c.party == Some(mine))?;
        Some(c.contacts.iter().sum())
    };
    let before = contact(e.state())?;
    let cmd = e.route(PlayerCommand::Act {
        action: Action::Canvass {
            neighborhood: hood,
            issue: None,
        },
        late_night: false,
    });
    e.apply(cmd).unwrap();
    Some((before, contact(e.state())?))
}

#[test]
fn the_player_campaigns_for_the_ticket() {
    let (before, after) = ticket_contact(base()).expect("a nominee of the player's party");
    println!("the party's nominee's contacts {before} -> {after}");
    assert!(
        after > before,
        "the player's canvass reaches their party's nominee"
    );
    let (before, after) = ticket_contact(with(|c| c.politics.campaign.ticket_share = 0.0)).unwrap();
    assert_eq!(before, after);
}
