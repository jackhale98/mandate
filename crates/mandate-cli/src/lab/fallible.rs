//! `mandate-cli lab fallible` (FA5): FALLIBLE_ANSWERS §8's measures and
//! POWER_SHAPES §6 item 5, over small worlds (`--seeds`, default 16, from
//! `--first-seed`; `--turns` of idle play first, default 12). Report-only
//! (rule 11): the effect sizes (`talk_params.fallible`, the shapes' weights
//! and `vote_scale`) wait for the M6 tuning pass; nothing here fails.
//!
//! - **Shapes:** the share of each power shape across every town of the
//!   worlds, and of the player's home towns.
//! - **Wrong answers by closeness:** every named person of the home town
//!   asked, in the engine's own words (`knows::belief`, the answer a line
//!   that teaches `speaker_belief` records), about who runs it, the
//!   rival's plans and gossip about the town's first people with something
//!   to say of them (a secret, a favour owed, a friend); wrong against
//!   the truth, by band of `knows::closeness` (far below ⅓, near from ⅔).
//!   The far should be wrong more often than the near.
//! - **Acting at "one person says" against waiting for "people agree":**
//!   a stand-in asks the town's people who runs things, through the
//!   `Talk` command, in the order a player meets them (the council first,
//!   then everyone else by id), until twelve have answered. A hasty one
//!   acts on the first person it believes; a patient one waits until people
//!   agree (or gives up). Each "pays for a wrong belief" when the person it
//!   acts on holds none of the town's power (`broker::holds_power`, what
//!   the openings' `Preview::wrong` reads), and the cost of waiting is the
//!   asks it took.
//! - **Each shape changes play:** at the first bill before the home town's
//!   body, with the player told the truth (`lab_omniscient`), a fork lobbies
//!   whoever leads the pull (the broker opening, one conversation) and
//!   forks lobby each member plainly, by commands; the yes votes the whip
//!   expects gained (Σ `lobbying::yes_chance`), the favours owed, the
//!   members the holders lean on and how hard (`broker_pull`). By shape.
//! - **No knowledge-gated option is best everywhere** (DEC-091 principle
//!   7): the share of worlds where the broker's one conversation gains more
//!   than the best member's.
//! - **K4 and determinism:** an idle player told everything and one told
//!   nothing make the same world but for the ledger, and the same world
//!   twice gives one hash.
//!
//! ```text
//! lab fallible --seeds 16 --turns 12 --text
//! ```

use mandate_content::ContentBundle;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::actions::broker::{self, Opening};
use mandate_sim::actions::lobbying::{self, Argument};
use mandate_sim::characters::{self, CharacterId, knows};
use mandate_sim::player::knowledge::{self as k, ClaimValue, Confidence, Subject};
use mandate_sim::policy::PolicyStatus;
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Asks before the stand-ins stop.
const MAX_ASKS: usize = 12;
/// Members lobbied plainly, each on its own fork.
const MAX_MEMBERS: usize = 9;
/// Worlds the K4 and determinism checks replay.
const CHECKED: usize = 4;

pub struct FallibleArgs {
    pub first_seed: u64,
    pub seeds: u64,
    pub turns: u32,
}

/// Answers by closeness band: asked, wrong.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Tally {
    pub asked: u32,
    pub wrong: u32,
}

/// One stand-in's choice: after how many answers it acted, and whether the
/// person it acted on holds none of the power (`None`: it never acted on
/// a person).
#[derive(Clone, Debug, Serialize)]
pub struct Acted {
    pub asks: u32,
    pub wrong: Option<bool>,
    /// It believed nobody runs things (no opening to take).
    pub nobody: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct StandIns {
    /// Answers heard (a claim recorded) before stopping.
    pub answers: u32,
    pub hasty: Option<Acted>,
    /// `None`: people never agreed within the asks.
    pub patient: Option<Acted>,
}

/// The first bill before the home town's body, lobbied by whoever leads
/// the pull and member by member.
#[derive(Clone, Debug, Serialize)]
pub struct Lobbying {
    pub bill: u32,
    /// The broker opening was offered (someone leads the pull, and the bill
    /// does not cut against their stake).
    pub broker_offered: bool,
    /// Yes votes the whip expects gained by the broker's one conversation.
    pub broker_votes: f64,
    /// Favours the player owes the broker after it.
    pub broker_favours: i64,
    /// Members the holders lean on for this bill, and the mean pull felt.
    pub members_pulled: u32,
    pub mean_pull: f64,
    /// Member by member: the best one conversation's gain, the mean, and
    /// the members tried.
    pub member_best: f64,
    pub member_mean: f64,
    pub members_tried: u32,
    /// Favours owed after the member lobbying (summed over the forks).
    pub member_favours: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct World {
    pub seed: u64,
    pub home: u32,
    /// Every town's shape id (`none`: no shape drawn).
    pub shapes: Vec<String>,
    pub home_shape: String,
    /// By subject (`broker`, `rival_plans`, `gossip`) and band.
    pub bands: BTreeMap<String, BTreeMap<String, Tally>>,
    pub standins: StandIns,
    pub lobbying: Option<Lobbying>,
}

fn shape_id(e: &Engine, town: usize) -> String {
    e.state()
        .politics
        .characters
        .towns
        .get(town)
        .and_then(|t| t.shape.as_ref())
        .map_or_else(|| "none".to_string(), |s| s.id.clone())
}

fn band(x: f64) -> &'static str {
    if x >= 2.0 / 3.0 {
        "near"
    } else if x >= 1.0 / 3.0 {
        "middling"
    } else {
        "far"
    }
}

fn me(e: &Engine) -> Option<CharacterId> {
    characters::player_character(e.state())
}

/// The named people of a town, other than the player, by id.
fn townsfolk(e: &Engine, town: MunicipalityId) -> Vec<CharacterId> {
    let st = e.state();
    let me = me(e);
    st.politics
        .characters
        .people
        .iter()
        .filter(|c| c.named.is_some() && Some(c.id) != me)
        .filter(|c| characters::municipality_of(&st.politics, &st.world, c.id) == Some(town.0))
        .map(|c| c.id)
        .collect()
}

/// Every named person of the home town asked about each subject people
/// can be wrong about, in the engine's words; wrong against the truth.
fn bands(
    e: &Engine,
    content: &ContentBundle,
    town: MunicipalityId,
) -> BTreeMap<String, BTreeMap<String, Tally>> {
    let st = e.state();
    let pol = &st.politics;
    let folk = townsfolk(e, town);
    let t = pol.characters.towns.get(town.index());
    let mut out: BTreeMap<String, BTreeMap<String, Tally>> = BTreeMap::new();
    let mut count = |subject: &str, x: f64, wrong: bool| {
        let t = out
            .entry(subject.to_string())
            .or_default()
            .entry(band(x).to_string())
            .or_default();
        t.asked += 1;
        t.wrong += u32::from(wrong);
    };
    let broker = Subject::Broker { town };
    let plans = Subject::RivalPlans { town };
    // Gossip about the town's first five people (id order) of whom there
    // is something to say.
    let about: Vec<CharacterId> = folk
        .iter()
        .copied()
        .filter(|p| knows::gossip_truth(st, *p).is_some())
        .take(5)
        .collect();
    for speaker in &folk {
        let speaker = *speaker;
        if let (Some(truth), Some(t)) = (k::truth(pol, &broker), t)
            && !characters::town::is_holder(t, speaker)
            && let Some(said) = knows::belief(st, content, speaker, &broker)
        {
            let x = knows::closeness(st, content, speaker, &broker);
            count("broker", x, said != truth);
        }
        if let Some(truth) = k::truth(pol, &plans)
            && t.and_then(|t| t.rival) != Some(speaker)
            && let Some(said) = knows::belief(st, content, speaker, &plans)
        {
            let x = knows::closeness(st, content, speaker, &plans);
            count("rival_plans", x, said != truth);
        }
        for person in &about {
            if *person == speaker {
                continue;
            }
            let s = Subject::Person { person: *person };
            if let Some(truth) = knows::gossip_truth(st, *person)
                && let Some(ClaimValue::Gossip { fact }) = knows::belief(st, content, speaker, &s)
            {
                let x = knows::closeness(st, content, speaker, &s);
                count("gossip", x, fact != truth);
            }
        }
    }
    out
}

/// What the player believes runs the town, how sure, and how many
/// answers the ledger holds.
fn belief(e: &Engine, s: &Subject) -> (Option<(ClaimValue, Confidence)>, usize) {
    let st = e.state();
    let n = st
        .player
        .as_ref()
        .and_then(|p| p.knowledge.entry(s))
        .map_or(0, |x| x.claims.iter().map(|c| c.sources.len()).sum());
    (k::believed(st, s), n)
}

fn acted(e: &Engine, town: MunicipalityId, asks: u32, v: &ClaimValue) -> Acted {
    match v.person() {
        Some(p) => Acted {
            asks,
            wrong: Some(!broker::holds_power(e.state(), Jurisdiction::town(town), p)),
            nobody: false,
        },
        None => Acted {
            asks,
            wrong: None,
            nobody: true,
        },
    }
}

/// Put the player where someone is now (lab setup, as a walk would) and
/// talk to them on a topic; a new turn when the day's time has run out.
fn talk_to(e: &mut Engine, person: CharacterId, topic: &str) -> bool {
    for _ in 0..2 {
        let Some(at) = characters::routines::whereabouts(e.state(), e.content(), person) else {
            return false;
        };
        if mandate_sim::places::validate_move(e.state(), at).is_err() {
            return false;
        }
        e.setup(|st| {
            if let Some(p) = st.player.as_mut() {
                p.location = at;
            }
        });
        let cmd = Command::Player(PlayerCommand::Talk {
            to: mandate_sim::talk::TalkTarget::Person { person },
            topic: topic.into(),
            about: None,
            late_night: false,
        });
        if e.apply(cmd).is_ok() {
            return true;
        }
        if e.apply(Command::EndTurn).is_err() {
            return false;
        }
    }
    false
}

/// The stand-ins: ask who runs things until twelve have answered; the
/// hasty one acts at the first person believed, the patient one once people
/// agree.
fn standins(mut e: Engine, town: MunicipalityId) -> StandIns {
    let s = Subject::Broker { town };
    e.setup(|st| {
        if let Some(p) = st.player.as_mut() {
            p.knowledge.lab_omniscient = false;
            p.knowledge.entries.remove(&s);
        }
    });
    let mut order = k::council_people(e.state());
    for id in townsfolk(&e, town) {
        if !order.contains(&id) {
            order.push(id);
        }
    }
    order.retain(|id| Some(*id) != me(&e));
    let mut out = StandIns {
        answers: 0,
        hasty: None,
        patient: None,
    };
    for person in order {
        if out.answers as usize >= MAX_ASKS || out.patient.is_some() {
            break;
        }
        let before = belief(&e, &s).1;
        if !talk_to(&mut e, person, "topic.who_runs") {
            continue;
        }
        let (now, n) = belief(&e, &s);
        if n <= before {
            continue;
        }
        out.answers += 1;
        let Some((v, conf)) = now else { continue };
        if out.hasty.is_none() {
            out.hasty = Some(acted(&e, town, out.answers, &v));
        }
        if conf >= Confidence::PeopleAgree {
            out.patient = Some(acted(&e, town, out.answers, &v));
        }
    }
    out
}

/// The yes votes the whip expects on a bill: Σ each member's chance.
fn votes(e: &Engine, policy: u32, members: &[mandate_sim::politics::PoliticianId]) -> f64 {
    members
        .iter()
        .filter_map(|m| lobbying::yes_chance(e.state(), e.content(), *m, policy))
        .sum()
}

fn fork(e: &Engine) -> Option<Engine> {
    Engine::from_state(e.state().clone(), e.content_arc()).ok()
}

/// Favours the player owes anyone.
fn owed(e: &Engine) -> i64 {
    let Some(me) = me(e) else { return 0 };
    e.state()
        .politics
        .characters
        .favours
        .iter()
        .filter(|f| f.debtor == me)
        .map(|f| i64::from(f.count))
        .sum()
}

/// A bill before the home town's body, not yet voted, if there is one.
fn open_bill(e: &Engine, town: MunicipalityId) -> Option<u32> {
    let at = Jurisdiction::town(town);
    e.state()
        .policy
        .instances
        .iter()
        .enumerate()
        .find(|(_, p)| p.status == PolicyStatus::UnderConsideration && p.at() == at)
        .map(|(i, _)| i as u32)
}

/// Lobby a bill by whoever leads the pull, and member by member, on forks
/// of a game whose player is told the truth.
fn lobby(e: &Engine, content: &ContentBundle, town: MunicipalityId, bill: u32) -> Option<Lobbying> {
    let mut base = fork(e)?;
    base.set_lab_omniscient(true);
    let at = Jurisdiction::town(town);
    let st = base.state();
    let cons = content.constitutions.get(&st.meta.constitution)?;
    let members: Vec<_> = mandate_sim::politics::legislature_of(&st.politics, cons, at)
        .iter()
        .copied()
        .filter(|m| st.politics.get(*m).is_some_and(|p| !p.is_player))
        .collect();
    let inst = st.policy.instances.get(bill as usize)?;
    let t = mandate_sim::policy::resolve(content, &st.policy, inst)?;
    let pull =
        characters::town::broker_pull(content, &st.politics, &st.world, &st.population, &t, inst);
    let felt: Vec<f64> = members
        .iter()
        .filter_map(|m| st.politics.get(*m))
        .map(|p| {
            pull.as_ref()
                .map_or(0.0, |b| b.felt(&st.politics, p.character).abs())
        })
        .collect();
    let pulled = felt.iter().filter(|x| **x > 1e-9).count() as u32;
    let mean_pull = if felt.is_empty() {
        0.0
    } else {
        felt.iter().sum::<f64>() / felt.len() as f64
    };
    let v0 = votes(&base, bill, &members);
    let f0 = owed(&base);
    // The broker opening: one conversation with whoever leads the pull.
    let lead = broker::believed_broker(base.state(), at).map(|x| x.1);
    let opening = Opening::Lobby { policy: bill };
    let offered =
        lead.is_some_and(|b| broker::preview(base.state(), content, opening, b, at).is_some());
    let (mut broker_votes, mut broker_favours) = (0.0, 0);
    if offered
        && let Some(b) = lead
        && let Some(mut f) = fork(&base)
        && talk_to(&mut f, b, &opening.id())
    {
        broker_votes = votes(&f, bill, &members) - v0;
        broker_favours = owed(&f) - f0;
    }
    // Member by member: each a fork, the plain pitch.
    let (mut best, mut sum, mut tried, mut favours) = (0.0f64, 0.0, 0u32, 0);
    for m in members.iter().take(MAX_MEMBERS) {
        let Some(c) = base.state().politics.get(*m).map(|p| p.character) else {
            continue;
        };
        let Some(mut f) = fork(&base) else { continue };
        if !talk_to(&mut f, c, &lobbying::choice_id(bill, Argument::Plain)) {
            continue;
        }
        let gain = votes(&f, bill, &members) - v0;
        best = best.max(gain);
        sum += gain;
        tried += 1;
        favours += owed(&f) - f0;
    }
    Some(Lobbying {
        bill,
        broker_offered: offered,
        broker_votes,
        broker_favours,
        members_pulled: pulled,
        mean_pull,
        member_best: best,
        member_mean: if tried > 0 {
            sum / f64::from(tried)
        } else {
            0.0
        },
        members_tried: tried,
        member_favours: favours,
    })
}

fn new_game(content: &Arc<ContentBundle>, seed: u64) -> Option<Engine> {
    generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        content.clone(),
    )
    .ok()
}

/// One world: idle play, watching for the first bill at home, then the
/// measures.
fn world(content: &Arc<ContentBundle>, seed: u64, turns: u32) -> Option<World> {
    let mut e = new_game(content, seed)?;
    e.set_lab_omniscient(false);
    let home = mandate_sim::player::home(e.state())?;
    let mut lobbying = None;
    for _ in 0..turns {
        if lobbying.is_none()
            && let Some(bill) = open_bill(&e, home)
        {
            lobbying = lobby(&e, content, home, bill);
        }
        if e.apply(Command::EndTurn).is_err() {
            break;
        }
    }
    if lobbying.is_none()
        && let Some(bill) = open_bill(&e, home)
    {
        lobbying = lobby(&e, content, home, bill);
    }
    let n = e.state().politics.characters.towns.len();
    let shapes = (0..n).map(|t| shape_id(&e, t)).collect();
    let bands = bands(&e, content, home);
    let standins = standins(fork(&e)?, home);
    Some(World {
        seed,
        home: home.0,
        shapes,
        home_shape: shape_id(&e, home.index()),
        bands,
        standins,
        lobbying,
    })
}

/// The state's hash without the player's ledger (K4: knowledge decides
/// what the player aims at, never what happens).
fn hash_without_ledger(e: &Engine) -> String {
    let mut st = e.state().clone();
    if let Some(p) = st.player.as_mut() {
        p.knowledge = Default::default();
    }
    st.hash()
}

fn idle(content: &Arc<ContentBundle>, seed: u64, turns: u32, omniscient: bool) -> Option<Engine> {
    let mut e = new_game(content, seed)?;
    e.set_lab_omniscient(omniscient);
    for _ in 0..turns {
        e.apply(Command::EndTurn).ok()?;
    }
    Some(e)
}

/// K4 and determinism on the first worlds: an idle player told everything
/// and one told nothing make the same world but for the ledger; the same
/// world played twice has one hash.
fn checks(content: &Arc<ContentBundle>, seeds: &[u64], turns: u32) -> Value {
    let rows = super::runner::par_map(seeds, 0, |seed| {
        let a = idle(content, *seed, turns, false)?;
        let b = idle(content, *seed, turns, true)?;
        let again = idle(content, *seed, turns, false)?;
        Some((
            *seed,
            hash_without_ledger(&a) == hash_without_ledger(&b),
            a.state_hash() == again.state_hash(),
        ))
    });
    let rows: Vec<_> = rows.into_iter().flatten().collect();
    json!({
        "worlds": rows.len(),
        "k4_holds": rows.iter().all(|r| r.1),
        "deterministic": rows.iter().all(|r| r.2),
        "seeds": rows.iter().map(|r| json!({ "seed": r.0, "k4": r.1, "deterministic": r.2 })).collect::<Vec<_>>(),
    })
}

fn share(n: u32, of: u32) -> f64 {
    if of == 0 {
        0.0
    } else {
        f64::from(n) / f64::from(of)
    }
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// How a stand-in did across worlds.
fn standin_summary(rows: &[&Acted]) -> Value {
    let on_person: Vec<&&Acted> = rows.iter().filter(|a| a.wrong.is_some()).collect();
    let wrong = on_person.iter().filter(|a| a.wrong == Some(true)).count() as u32;
    json!({
        "acted": rows.len(),
        "on_a_person": on_person.len(),
        "believed_nobody": rows.iter().filter(|a| a.nobody).count(),
        "paid_for_wrong": wrong,
        "wrong_share": share(wrong, on_person.len() as u32),
        "mean_asks": mean(&rows.iter().map(|a| f64::from(a.asks)).collect::<Vec<_>>()),
    })
}

pub fn run(content: &Arc<ContentBundle>, args: &FallibleArgs) -> Value {
    let seeds: Vec<u64> = (args.first_seed..args.first_seed + args.seeds).collect();
    let worlds: Vec<World> = super::runner::par_map(&seeds, 0, |s| world(content, *s, args.turns))
        .into_iter()
        .flatten()
        .collect();
    // Shapes across every town, and of the home towns.
    let mut towns: BTreeMap<String, u32> = BTreeMap::new();
    let mut homes: BTreeMap<String, u32> = BTreeMap::new();
    for w in &worlds {
        for s in &w.shapes {
            *towns.entry(s.clone()).or_default() += 1;
        }
        *homes.entry(w.home_shape.clone()).or_default() += 1;
    }
    let total_towns: u32 = towns.values().sum();
    let shares = |m: &BTreeMap<String, u32>, of: u32| -> Value {
        m.iter()
            .map(|(k, n)| (k.clone(), json!({ "n": n, "share": share(*n, of) })))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    // Wrong answers by subject and band.
    let mut by: BTreeMap<String, BTreeMap<String, Tally>> = BTreeMap::new();
    for w in &worlds {
        for (s, bands) in &w.bands {
            for (b, t) in bands {
                let x = by
                    .entry(s.clone())
                    .or_default()
                    .entry(b.clone())
                    .or_default();
                x.asked += t.asked;
                x.wrong += t.wrong;
            }
        }
    }
    let bands: Value = by
        .iter()
        .map(|(s, bands)| {
            let row: serde_json::Map<String, Value> = ["far", "middling", "near"]
                .iter()
                .map(|b| {
                    let t = bands.get(*b).cloned().unwrap_or_default();
                    (
                        (*b).to_string(),
                        json!({ "asked": t.asked, "wrong": t.wrong, "wrong_share": share(t.wrong, t.asked) }),
                    )
                })
                .collect();
            (s.clone(), Value::Object(row))
        })
        .collect::<serde_json::Map<_, _>>()
        .into();
    let falls = by.values().all(|b| {
        let s = |k: &str| b.get(k).map_or(0.0, |t| share(t.wrong, t.asked));
        let n = |k: &str| b.get(k).map_or(0, |t| t.asked);
        n("far") == 0 || n("near") == 0 || s("far") >= s("near")
    });
    // The stand-ins.
    let hasty: Vec<&Acted> = worlds
        .iter()
        .filter_map(|w| w.standins.hasty.as_ref())
        .collect();
    let patient: Vec<&Acted> = worlds
        .iter()
        .filter_map(|w| w.standins.patient.as_ref())
        .collect();
    let never_agreed = worlds
        .iter()
        .filter(|w| w.standins.patient.is_none())
        .count();
    // Each shape changes play.
    let mut play: BTreeMap<String, Vec<&Lobbying>> = BTreeMap::new();
    for w in &worlds {
        if let Some(l) = &w.lobbying {
            play.entry(w.home_shape.clone()).or_default().push(l);
        }
    }
    let by_shape: serde_json::Map<String, Value> = play
        .iter()
        .map(|(s, ls)| {
            let f = |g: &dyn Fn(&Lobbying) -> f64| mean(&ls.iter().map(|l| g(l)).collect::<Vec<_>>());
            (
                s.clone(),
                json!({
                    "worlds": ls.len(),
                    "broker_offered": share(ls.iter().filter(|l| l.broker_offered).count() as u32, ls.len() as u32),
                    "broker_votes": f(&|l| l.broker_votes),
                    "broker_favours": f(&|l| l.broker_favours as f64),
                    "members_pulled": f(&|l| f64::from(l.members_pulled)),
                    "mean_pull": f(&|l| l.mean_pull),
                    "member_best": f(&|l| l.member_best),
                    "member_mean": f(&|l| l.member_mean),
                    "member_favours": f(&|l| l.member_favours as f64),
                }),
            )
        })
        .collect();
    // A shape changes play when its lobbying differs from the patron's in
    // some figure (the broker's reach, its favours, or the pull).
    let key = |s: &str, f: &str| {
        by_shape
            .get(s)
            .and_then(|v| v.get(f))
            .and_then(Value::as_f64)
    };
    let patron = content
        .power_shapes
        .first()
        .map(|d| d.id.clone())
        .unwrap_or_default();
    let changes: serde_json::Map<String, Value> = by_shape
        .keys()
        .filter(|s| **s != patron)
        .map(|s| {
            let differs = [
                "broker_offered",
                "broker_votes",
                "broker_favours",
                "members_pulled",
                "mean_pull",
            ]
            .iter()
            .any(|f| match (key(s, f), key(&patron, f)) {
                (Some(a), Some(b)) => (a - b).abs() > 1e-6,
                _ => false,
            });
            (s.clone(), Value::Bool(differs))
        })
        .collect();
    let lobbied: Vec<&Lobbying> = worlds.iter().filter_map(|w| w.lobbying.as_ref()).collect();
    let gated_best = lobbied
        .iter()
        .filter(|l| l.broker_offered && l.broker_votes > l.member_best)
        .count() as u32;
    let firsts: Vec<u64> = seeds.iter().copied().take(CHECKED).collect();
    json!({
        "seeds": args.seeds,
        "first_seed": args.first_seed,
        "turns": args.turns,
        "worlds": worlds.len(),
        "shapes": { "towns": shares(&towns, total_towns), "homes": shares(&homes, worlds.len() as u32) },
        "wrong_by_closeness": bands,
        "error_falls_with_closeness": falls,
        "standins": {
            "hasty": standin_summary(&hasty),
            "patient": standin_summary(&patient),
            "patient_never_agreed": never_agreed,
        },
        "lobbying_by_shape": by_shape,
        "shape_changes_play": changes,
        "knowledge_gated_best": {
            "worlds_with_bill": lobbied.len(),
            "broker_best": gated_best,
            "best_everywhere": !lobbied.is_empty() && gated_best as usize == lobbied.len(),
        },
        "checks": checks(content, &firsts, args.turns.min(8)),
        "worlds_detail": worlds,
    })
}

/// The report as a table.
pub fn text(v: &Value) -> String {
    let mut s = String::new();
    let f = |x: &Value| x.as_f64().unwrap_or(0.0);
    s.push_str(&format!(
        "fallible answers and power shapes: {} worlds (seeds {}..), {} idle turns\n\n",
        v["worlds"], v["first_seed"], v["turns"]
    ));
    s.push_str("shapes            towns   share   homes   share\n");
    let towns = v["shapes"]["towns"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    for (id, t) in &towns {
        let h = &v["shapes"]["homes"][id];
        s.push_str(&format!(
            "{:<16} {:>6} {:>7.2} {:>7} {:>7.2}\n",
            id,
            t["n"],
            f(&t["share"]),
            h["n"].as_u64().unwrap_or(0),
            f(&h["share"])
        ));
    }
    s.push_str("\nwrong answers by closeness  far (asked, wrong)   middling            near\n");
    if let Some(m) = v["wrong_by_closeness"].as_object() {
        for (subject, b) in m {
            s.push_str(&format!("{subject:<26}"));
            for band in ["far", "middling", "near"] {
                let t = &b[band];
                s.push_str(&format!(
                    " {:>4} {:>4} {:>5.2}    ",
                    t["asked"],
                    t["wrong"],
                    f(&t["wrong_share"])
                ));
            }
            s.push('\n');
        }
    }
    s.push_str(&format!(
        "error falls with closeness: {}\n\n",
        v["error_falls_with_closeness"]
    ));
    s.push_str(
        "stand-ins (who runs things)  acted  on a person  paid for wrong  share  mean asks\n",
    );
    for who in ["hasty", "patient"] {
        let r = &v["standins"][who];
        s.push_str(&format!(
            "{:<28} {:>5} {:>12} {:>15} {:>6.2} {:>10.1}\n",
            who,
            r["acted"],
            r["on_a_person"],
            r["paid_for_wrong"],
            f(&r["wrong_share"]),
            f(&r["mean_asks"])
        ));
    }
    s.push_str(&format!(
        "patient: people never agreed in {} worlds\n\n",
        v["standins"]["patient_never_agreed"]
    ));
    s.push_str("lobbying by shape  worlds offered  votes favours pulled  pull  member best mean favours  changes play\n");
    if let Some(m) = v["lobbying_by_shape"].as_object() {
        for (shape, r) in m {
            s.push_str(&format!(
                "{:<18} {:>6} {:>7.2} {:>6.2} {:>7.2} {:>6.1} {:>5.2} {:>11.2} {:>5.2} {:>7.2}  {}\n",
                shape,
                r["worlds"],
                f(&r["broker_offered"]),
                f(&r["broker_votes"]),
                f(&r["broker_favours"]),
                f(&r["members_pulled"]),
                f(&r["mean_pull"]),
                f(&r["member_best"]),
                f(&r["member_mean"]),
                f(&r["member_favours"]),
                v["shape_changes_play"]
                    .get(shape)
                    .map_or("(base)".to_string(), |x| x.to_string())
            ));
        }
    }
    let g = &v["knowledge_gated_best"];
    s.push_str(&format!(
        "\nknowledge-gated option best: the broker's conversation beat the best member's in {} of {} worlds with a bill (best everywhere: {})\n",
        g["broker_best"], g["worlds_with_bill"], g["best_everywhere"]
    ));
    let c = &v["checks"];
    s.push_str(&format!(
        "K4 holds: {}; deterministic: {} ({} worlds)\n",
        c["k4_holds"], c["deterministic"], c["worlds"]
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> Arc<ContentBundle> {
        super::super::load(&super::super::runner::content_root(), &[]).unwrap()
    }

    /// One small world: the report has its parts and K4 holds.
    #[test]
    fn the_report_has_its_parts() {
        let v = run(
            &content(),
            &FallibleArgs {
                first_seed: 3,
                seeds: 1,
                turns: 2,
            },
        );
        assert_eq!(v["worlds"], 1);
        assert!(
            v["shapes"]["towns"]
                .as_object()
                .is_some_and(|m| !m.is_empty())
        );
        assert!(v["wrong_by_closeness"]["broker"].is_object());
        assert_eq!(v["checks"]["k4_holds"], true);
        assert_eq!(v["checks"]["deterministic"], true);
        assert!(!text(&v).is_empty());
    }
}
