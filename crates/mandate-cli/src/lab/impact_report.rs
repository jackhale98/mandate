//! `mandate-cli lab impact-report` (M6_CHECKLIST, "The player's impact",
//! item 1): how much the player's decisions change the town and the run.
//!
//! For each world (default 8 small and 4 medium, from `--first-seed`), the
//! game starts as a player's does: the audition drafts its openings
//! (`arcs::audition::audition`) and play begins on the first one offered
//! (`arcs::opening::open`). That state is forked once per decision style
//! and each fork plays one term of the player's post (its `term_years`,
//! read from the constitution by the post the frame seated the player in:
//! no office is named), turn by turn. Same world, same luck: only the
//! player's commands differ.
//!
//! The styles ([`STYLES`]): the stand-ins (`passive`, `engaged`,
//! `contrarian`); two single-cause councillors, the passive stand-in that
//! also keeps a bill of its cause before the body and does nothing else
//! (`housing`: affordable homes, then upzoning; `business`: small business
//! grants, then a property-rate cut), by the player's own commands
//! (`DraftPolicy`, `IntroducePolicy`), so that against `passive` the gap is
//! the laws' alone; the fiscal probes of `lab fiscal` (`spendthrift`, which
//! drafts the costliest bill and votes for every bill that costs money,
//! and `careful`, which drafts nothing and votes against them); and the
//! informed legislator bot (`legislator`).
//!
//! At the end of the term each fork is read as a player would see it (the
//! town's jobs, rents, homes, services, treasury, pollution, people and
//! worries; who holds power; the laws; the stories and the street) and
//! compared with the passive fork of the same world: per measure, the
//! median and spread of the gap over worlds; per world and pair of styles,
//! a divergence score ([`divergence`]). The same score between worlds
//! played in the same style is the variety between runs; and the term
//! probe's measures (stories per term, turns without a story, the longest
//! quiet stretch, stories that fall on the same turn in every world).
//!
//! Report-only: no threshold is asserted (owner, 2026-11-25: mechanisms
//! first, numbers at the end of M6). Everything is a pure function of the
//! arguments; runs go through [`runner::par_map`] (`MANDATE_LAB_THREADS`)
//! and come back in input order.
//!
//! ```text
//! lab impact-report                          8 small + 4 medium worlds, a term each, five styles
//! lab impact-report --seeds 2 --medium 0 --turns 26 --text
//! lab impact-report --styles passive,engaged,spendthrift,careful
//! ```

use super::metrics::{self, Tally};
use super::runner::{self, Driver, Game, month_start};
use mandate_content::ContentBundle;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::arcs::audition::{self, Params};
use mandate_sim::arcs::opening::{self, OpeningChoice};
use mandate_sim::events::EventKind;
use mandate_sim::policy::PolicyStatus;
use mandate_sim::standin::Kind;
use mandate_sim::state::State;
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Every style the report knows, and plays by default.
pub const STYLES: [&str; 8] = [
    "passive",
    "engaged",
    "contrarian",
    "housing",
    "business",
    "spendthrift",
    "careful",
    "legislator",
];

/// The style every other is compared with.
pub const BASELINE: &str = "passive";

/// An advocate's cause: the laws it keeps before the body, in order, with
/// their parameters (others at their defaults).
type Cause = &'static [(&'static str, &'static [(&'static str, f64)])];

const HOUSING: Cause = &[("policy.affordable_housing", &[]), ("policy.upzoning", &[])];
const BUSINESS: Cause = &[
    ("policy.small_business_grants", &[]),
    ("policy.property_tax", &[("points", -0.1)]),
];

/// Times an advocate drafts one law of its cause in a term (a defeated
/// bill is brought back, but not for ever).
const ADVOCATE_TRIES: u32 = 3;

/// How a style plays: its driver, and an advocate's cause.
fn style(name: &str) -> Result<(Driver, Option<Cause>), String> {
    Ok(match name {
        "passive" => (Driver::standin(Kind::Passive), None),
        "engaged" => (Driver::standin(Kind::Engaged), None),
        "contrarian" => (Driver::standin(Kind::Contrarian), None),
        "housing" => (Driver::standin(Kind::Passive), Some(HOUSING)),
        "business" => (Driver::standin(Kind::Passive), Some(BUSINESS)),
        "spendthrift" | "careful" => (
            Driver::Bot {
                strategy: name.into(),
            },
            None,
        ),
        "legislator" => (
            Driver::Bot {
                strategy: "explorer_legislator".into(),
            },
            None,
        ),
        // A stand-in with a play style for scenes (`engaged/absent`: the
        // engaged stand-in leaving every scene to an empty chair).
        s if mandate_sim::standin::parse_styled(s).is_some() => (
            Driver::StandIn {
                kind: s.to_string(),
            },
            None,
        ),
        s => {
            return Err(format!("unknown style `{s}`: {}", STYLES.join(", ")));
        }
    })
}

pub struct ReportArgs {
    /// Worlds: seed and size.
    pub worlds: Vec<(u64, WorldSize)>,
    pub styles: Vec<String>,
    /// Turns to play instead of the post's term (a short probe).
    pub turns: Option<u32>,
    /// A smaller audition (two candidates, one second pass, eight weeks):
    /// for tests, not the game's draft.
    pub quick: bool,
}

impl ReportArgs {
    /// `small` small worlds and `medium` medium ones, seeds from `first`.
    pub fn worlds(first: u64, small: u64, medium: u64) -> Vec<(u64, WorldSize)> {
        (first..first + small)
            .map(|s| (s, WorldSize::Small))
            .chain((first..first + medium).map(|s| (s, WorldSize::Medium)))
            .collect()
    }
}

fn size_key(s: WorldSize) -> &'static str {
    match s {
        WorldSize::Small => "small",
        WorldSize::Medium => "medium",
        WorldSize::Large => "large",
    }
}

fn r3(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    (x * 1000.0).round() / 1000.0
}

// --- The start ----------------------------------------------------------------------

/// A world as play begins on its first drafted opening.
struct Opened {
    seed: u64,
    size: WorldSize,
    state: State,
    /// The opening played (none: the draft offered none, and play begins
    /// on the world as generated).
    opening: Option<Value>,
    /// The term's length in years, from the player's post.
    term_years: u32,
    start: Reading,
}

/// Generate a world, audition it and begin play on its first opening.
fn open(
    content: &Arc<ContentBundle>,
    seed: u64,
    size: WorldSize,
    quick: bool,
) -> Result<Opened, String> {
    let mut e = generate(
        &WorldConfig {
            seed,
            size,
            scenario: None,
        },
        content.clone(),
    )
    .map_err(|e| e.to_string())?;
    let mut params = Params::for_state(e.state());
    if quick {
        params.candidates = 2;
        params.second_pass = 1;
        params.horizon_weeks = 8;
    }
    let draft = audition::audition(e.state(), content, params)?;
    let first = draft.offered().next().map(|a| {
        (
            OpeningChoice {
                months_ahead: draft.months_ahead,
                town: a.candidate.town.0,
                template: a.candidate.template.clone(),
            },
            a.candidate.kind.clone(),
        )
    });
    let opening = match first {
        Some((choice, kind)) => {
            let arrival = opening::open(&mut e, &choice)?;
            Some(json!({
                "template": choice.template,
                "kind": kind,
                "town": choice.town,
                "months_ahead": choice.months_ahead,
                "post": arrival.post.map(|p| p.id().to_string()),
                "first_beat": arrival.first_beat,
            }))
        }
        None => None,
    };
    let st = e.state();
    let term_years = term_years(st, content);
    let start = Reading::of(&e, content);
    Ok(Opened {
        seed,
        size,
        state: e.state().clone(),
        opening,
        term_years,
        start,
    })
}

/// The term of the player's post, from the constitution (4 if the player
/// holds no elected post).
fn term_years(st: &State, content: &ContentBundle) -> u32 {
    let Some(c) = content.constitutions.get(&st.meta.constitution) else {
        return 4;
    };
    mandate_sim::player::posts(st)
        .into_iter()
        .find_map(|p| mandate_sim::politics::elections::calendar_for(c, p).map(|x| x.1))
        .unwrap_or(4)
}

// --- What a player would notice -----------------------------------------------------

/// The home town and the run, read at one moment.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Reading {
    pub home: u32,
    pub unemployment: f64,
    pub labour_force: f64,
    pub rent: f64,
    pub rent_burden: f64,
    pub homes: f64,
    pub vacancy: f64,
    /// Homes due to complete (the building sites).
    pub pipeline: f64,
    pub population: u64,
    /// Services against need, as a shortfall (0: at need).
    pub service_shortfall: f64,
    /// Schools and health care against need, as a shortfall.
    pub care_shortfall: f64,
    /// Cash and debt against the town's yearly budget.
    pub cash: f64,
    pub debt: f64,
    /// The fiscal ladder's step (`finance::Step` key) and its rank.
    pub fiscal_step: String,
    pub fiscal_rank: u32,
    /// The home region's pollution.
    pub pollution: f64,
    /// Worries as residents feel them, the three largest first.
    pub top_worries: Vec<(String, f64)>,
    pub gov_approval: f64,
    /// The player's approval by neighbourhood (count-weighted), and the
    /// mean over the town's neighbourhoods.
    pub hood_approval: BTreeMap<u32, f64>,
    pub player_approval: f64,
    /// Homes and vacancy by neighbourhood (DEC-116).
    pub hood_homes: BTreeMap<u32, f64>,
    pub hood_vacancy: BTreeMap<u32, f64>,
    pub power: Power,
    /// Laws of the town in force (enacted or in effect), by template.
    pub laws_in_force: Vec<String>,
    pub street: Street,
}

/// Who holds power in the home town.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Power {
    /// The executive's holder and party.
    pub executive: Option<u32>,
    pub executive_party: Option<u32>,
    /// The legislature's largest party, its share of seats and whether it
    /// holds a majority.
    pub largest_party: Option<u32>,
    pub largest_share: f64,
    pub majority: bool,
    /// The player's post (constitution id), if any.
    pub player_post: Option<String>,
    pub player_active: bool,
}

/// The street as the dress pass reads it (`web/src/hub/layoutV2/dress.ts`:
/// its inputs, and the shares of built plots its rules give town-wide).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Street {
    /// Homes against the baseline, per mille.
    pub stock_pm: u32,
    /// Building sites: the pipeline against the stock, per mille.
    pub construction_pm: u32,
    /// Built plots shown boarded: 2 × (vacancy − 5%), at most half.
    pub boarded_share: f64,
    /// Neighbourhoods whose people fell more than 20% from the baseline
    /// (derelict plots), and the derelict share of their built plots.
    pub derelict_hoods: u32,
    pub derelict_share: f64,
    /// The town's places shut (works, shops) and opened during the run.
    pub places_closed: u32,
    pub places_new: u32,
    /// The kinds of the places shut and opened (`clinic`, `factory`).
    pub closed: Vec<String>,
    pub opened: Vec<String>,
    /// Named plants: running, on short time, under notice, closed.
    pub plants: [u32; 4],
    /// Faults on the streets not yet fixed.
    pub faults_open: u32,
}

fn party_of(st: &State, id: Option<mandate_sim::politics::PoliticianId>) -> Option<u32> {
    id.and_then(|i| st.politics.get(i))
        .and_then(|p| p.party)
        .map(|p| p.0)
}

impl Reading {
    pub fn of(e: &Engine, content: &ContentBundle) -> Reading {
        let st = e.state();
        let Some(home) = mandate_sim::player::home(st) else {
            return Reading::default();
        };
        let m = home.index();
        let at = Jurisdiction::town(home);
        let snap = metrics::snapshot(e, content, 0, &[home.0]);
        let town = snap.towns.get(m).cloned().unwrap_or_default();
        let reads = mandate_sim::scheduler::Reads::of_state(st, content);
        let pop = Some(&st.population);
        let fin = mandate_sim::finance::treasury(&st.finance, at);
        let budget = fin.map_or(1.0, |t| (t.budget_total().units() as f64).max(1.0));
        let step = fin.map_or(mandate_sim::finance::Step::Sound, |t| t.strain.step);
        let rank = mandate_sim::finance::Step::ALL
            .iter()
            .position(|s| *s == step)
            .unwrap_or(0) as u32;
        let mu = &st.world.municipalities[m];
        let pollution = st
            .environment
            .regions
            .get(mu.region.index())
            .map_or(0.0, |r| r.pollution);
        let mut worries: Vec<(String, f64)> = town.concerns.clone().into_iter().collect();
        worries.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        worries.truncate(3);
        let hood_approval: BTreeMap<u32, f64> = town
            .hoods
            .iter()
            .map(|h| (h.id, r3(h.player_approval)))
            .collect();
        let player_approval = if hood_approval.is_empty() {
            0.0
        } else {
            hood_approval.values().sum::<f64>() / hood_approval.len() as f64
        };
        let power = match content.constitutions.get(&st.meta.constitution) {
            Some(c) => {
                let exec = mandate_sim::politics::executive_of(&st.politics, c, at);
                let members = mandate_sim::politics::legislature_of(&st.politics, c, at);
                let mut seats: BTreeMap<u32, u32> = BTreeMap::new();
                for id in members {
                    if let Some(p) = party_of(st, Some(*id)) {
                        *seats.entry(p).or_default() += 1;
                    }
                }
                let largest = seats
                    .iter()
                    .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                    .map(|(p, n)| (*p, *n));
                let n = members.len().max(1) as f64;
                Power {
                    executive: exec.map(|p| p.0),
                    executive_party: party_of(st, exec),
                    largest_party: largest.map(|x| x.0),
                    largest_share: r3(largest.map_or(0.0, |x| f64::from(x.1) / n)),
                    majority: largest.is_some_and(|x| f64::from(x.1) * 2.0 > n),
                    player_post: mandate_sim::player::posts(st)
                        .first()
                        .map(|p| p.id().to_string()),
                    player_active: st.player.as_ref().is_some_and(|p| p.status.active()),
                }
            }
            None => Power::default(),
        };
        let mut laws_in_force: Vec<String> = st
            .policy
            .instances
            .iter()
            .filter(|p| p.at() == at)
            .filter(|p| matches!(p.status, PolicyStatus::Enacted | PolicyStatus::InEffect))
            .map(|p| p.template.clone())
            .collect();
        laws_in_force.sort();
        // The street.
        let econ = &st.economy.munis[m];
        let h = &econ.housing;
        let pipeline: f64 = h.pipeline.iter().sum();
        let baseline = st.town_baseline(home);
        let base_stock = baseline
            .as_ref()
            .map_or(h.stock, |b| f64::from(b.housing_stock));
        let pm = |num: f64, den: f64| {
            if den <= 0.0 {
                1000
            } else {
                (num.max(0.0) * 1000.0 / den).round() as u32
            }
        };
        let (mut derelict_hoods, mut derelict_w, mut pop_w) = (0u32, 0.0, 0.0);
        if let Some(b) = &baseline {
            for hb in &b.neighborhoods {
                let now = st.population.hood_total(hb.id.index()) as f64;
                let base = hb.population as f64;
                let fall = if base > 0.0 { 1.0 - now / base } else { 0.0 };
                // dress.ts: derelict after a fall of about 20%, up to 40%
                // of the built plots.
                if fall > 0.2 {
                    derelict_hoods += 1;
                    derelict_w += base * ((fall - 0.2) * 2.0).min(0.4);
                }
                pop_w += base;
            }
        }
        let (mut closed, mut opened) = (Vec::new(), Vec::new());
        for p in mu
            .places
            .iter()
            .filter_map(|id| st.world.places.get(id.index()))
        {
            if !p.is_open() {
                closed.push(p.kind.key().to_string());
            } else if p.opened.is_some() {
                opened.push(p.kind.key().to_string());
            }
        }
        closed.sort();
        opened.sort();
        let faults_open = mu
            .neighborhoods
            .iter()
            .flat_map(|hd| st.upkeep.in_hood(*hd))
            .filter(|f| !matches!(f.status, mandate_sim::upkeep::FaultStatus::Fixed { .. }))
            .count() as u32;
        let street = Street {
            stock_pm: pm(h.stock, base_stock),
            construction_pm: pm(pipeline, h.stock),
            boarded_share: r3(((h.vacancy - 0.05) * 2.0).clamp(0.0, 0.5)),
            derelict_hoods,
            derelict_share: r3(if pop_w > 0.0 { derelict_w / pop_w } else { 0.0 }),
            places_closed: closed.len() as u32,
            places_new: opened.len() as u32,
            closed,
            opened,
            plants: town.plants,
            faults_open,
        };
        Reading {
            home: home.0,
            unemployment: metrics::r6(town.unemployment),
            labour_force: town.labour_force.round(),
            rent: r3(town.rent),
            rent_burden: r3(town.rent_burden),
            homes: town.housing_stock.round(),
            vacancy: r3(town.vacancy),
            pipeline: pipeline.round(),
            population: town.population,
            service_shortfall: r3(mandate_sim::concerns::service_shortfall(&reads, pop, m)),
            care_shortfall: r3(mandate_sim::concerns::care_shortfall(&reads, pop, m)),
            cash: r3(fin.map_or(0.0, |t| t.cash.units() as f64) / budget),
            debt: r3(fin.map_or(0.0, |t| t.debt.units() as f64) / budget),
            fiscal_step: step.key().to_string(),
            fiscal_rank: rank,
            pollution: r3(pollution),
            top_worries: worries.into_iter().map(|(k, v)| (k, r3(v))).collect(),
            gov_approval: r3(town.gov_approval),
            hood_approval,
            player_approval: r3(player_approval),
            hood_homes: h
                .hoods
                .iter()
                .map(|x| (x.hood.0, x.stock.round()))
                .collect(),
            hood_vacancy: h.hoods.iter().map(|x| (x.hood.0, r3(x.vacancy))).collect(),
            power,
            laws_in_force,
            street,
        }
    }
}

// --- A term played ------------------------------------------------------------------

/// A story of the home town in the term: an arc run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Story {
    pub template: String,
    /// The turn it was raised (0: live as play began).
    pub raised: u32,
    /// Its exit and the turn it reached it (none: still running).
    pub exit: Option<String>,
    pub ended: Option<u32>,
}

/// An election the player stood in.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Race {
    pub turn: u32,
    pub post: String,
    pub won: bool,
    pub margin: f64,
    /// The engine's decomposition of the margin (election night's "Why it
    /// went this way"), in points, signed for the player: what each factor
    /// gave the player over the other side (clarity pass, 2026-12-15:
    /// how much of a race is party loyalty against the campaign).
    pub factors: BTreeMap<String, f64>,
}

/// One style's term in one world.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Term {
    pub seed: u64,
    pub size: String,
    pub style: String,
    pub turns: u32,
    /// The turn the career ended (no turn could end), if it did.
    pub career_over: Option<u32>,
    pub end: Reading,
    /// Laws the player sponsored that became law in the term.
    pub player_passed: Vec<String>,
    /// Laws of the town enacted in the term, by anyone.
    pub enacted: Vec<String>,
    /// The executive changed hands (its holder) or party in the term.
    pub executive_changed: bool,
    pub executive_party_changed: bool,
    pub largest_party_changed: bool,
    pub races: Vec<Race>,
    pub stories: Vec<Story>,
    /// Turns that ended with no story running in the home town and no
    /// story's event in it during the turn.
    pub quiet_turns: Vec<u32>,
    /// Exchange scenes of the home town that ended in the term: (played,
    /// left to an empty chair).
    pub scenes: (u32, u32),
    pub state_hash: String,
}

impl Term {
    /// The longest run of consecutive quiet turns, and the turn it began.
    pub fn longest_gap(&self) -> (u32, Option<u32>) {
        let (mut best, mut at) = (0u32, None);
        let (mut run, mut from) = (0u32, 0u32);
        let mut last = None;
        for &t in &self.quiet_turns {
            if last == Some(t.wrapping_sub(1)) {
                run += 1;
            } else {
                run = 1;
                from = t;
            }
            if run > best {
                best = run;
                at = Some(from);
            }
            last = Some(t);
        }
        (best, at)
    }
}

/// Keep a bill of the cause before the body: when the player has none
/// there, draft the first law of the cause the town lacks and may have,
/// and introduce it (the player's own commands; a refused one changes
/// nothing).
fn advocate(e: &mut Engine, cause: Cause, tries: &mut BTreeMap<&'static str, u32>) {
    let pick = {
        let st = e.state();
        let content = e.content();
        let Some(pl) = st.player.as_ref() else { return };
        if !pl.status.active() {
            return;
        }
        let me = pl.politician;
        let home = pl.home();
        let at = Jurisdiction::town(home);
        let pending = st
            .policy
            .instances
            .iter()
            .any(|p| p.sponsor == Some(me) && p.status == PolicyStatus::UnderConsideration);
        if pending {
            return;
        }
        cause.iter().find(|(t, _)| {
            tries.get(t).copied().unwrap_or(0) < ADVOCATE_TRIES
                && !st.policy.instances.iter().any(|p| {
                    p.at() == at
                        && p.template == *t
                        && !matches!(p.status, PolicyStatus::Ended | PolicyStatus::Draft)
                })
                && content
                    .policies
                    .get(*t)
                    .is_some_and(|d| mandate_sim::policy::unlocked(st, content, d, home.0))
        })
    };
    let Some((template, params)) = pick else {
        return;
    };
    *tries.entry(template).or_default() += 1;
    let cmd = e.route(PlayerCommand::DraftPolicy {
        template: template.to_string(),
        params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    });
    let created = e
        .apply(cmd)
        .ok()
        .and_then(|r| r.result)
        .and_then(|r| r.created);
    if let Some(id) = created {
        let cmd = e.route(PlayerCommand::IntroducePolicy { policy: id });
        let _ = e.apply(cmd);
    }
}

/// Play one style's term from a world's opening.
fn play(
    content: &Arc<ContentBundle>,
    w: &Opened,
    name: &str,
    turns: Option<u32>,
) -> Result<Term, String> {
    let (driver, cause) = style(name)?;
    let e = Engine::from_state(w.state.clone(), content.clone()).map_err(|e| e.to_string())?;
    let st = e.state();
    let start = st.calendar.date;
    let home = mandate_sim::player::home(st).unwrap_or(MunicipalityId(0));
    let at = Jurisdiction::town(home);
    let me = st.player.as_ref().map(|p| p.politician);
    let tally = Tally {
        last_event: st.events.iter().last().map(|x| x.id),
        last_election: st.politics.elections.last_election,
        ..Tally::default()
    };
    let mut cursor = st.events.iter().last().map(|x| x.id);
    let start_laws: BTreeSet<u32> = st
        .policy
        .instances
        .iter()
        .filter(|p| p.enacted_on.is_some())
        .map(|p| p.id.0)
        .collect();
    let mut stories: Vec<(u32, Story)> = st
        .arcs
        .at(at)
        .map(|r| {
            (
                r.id.0,
                Story {
                    template: r.template.to_string(),
                    raised: 0,
                    exit: None,
                    ended: None,
                },
            )
        })
        .collect();
    let start_turn = st.calendar.turn;
    let mut g = Game {
        e,
        content: content.clone(),
        driver: driver.clone(),
        start,
        start_turn,
        month: 0,
        tally,
        detail: vec![home.0],
        career: None,
    };
    g.set_driver(driver)?;
    let end = month_start(start, w.term_years * 12);
    let limit = turns.unwrap_or(u32::MAX);
    let mut tries = BTreeMap::new();
    let (mut turn, mut over, mut quiet) = (0u32, None, Vec::new());
    let mut scenes = (0u32, 0u32);
    while g.e.state().calendar.date < end && turn < limit {
        if let Some(c) = cause {
            advocate(&mut g.e, c, &mut tries);
        }
        if !g.step_turn() {
            over = Some(turn);
            break;
        }
        turn += 1;
        let st = g.e.state();
        let mut touched = false;
        for ev in st.events.iter().filter(|x| cursor.is_none_or(|c| x.id > c)) {
            match &ev.kind {
                EventKind::ArcRaised {
                    arc,
                    template,
                    at: a,
                } if *a == at => {
                    touched = true;
                    stories.push((
                        *arc,
                        Story {
                            template: template.clone(),
                            raised: turn,
                            exit: None,
                            ended: None,
                        },
                    ));
                }
                EventKind::ArcEnded {
                    arc, exit, at: a, ..
                } if *a == at => {
                    touched = true;
                    if let Some((_, s)) = stories.iter_mut().find(|(id, _)| id == arc) {
                        s.exit = Some(exit.clone());
                        s.ended = Some(turn);
                    }
                }
                EventKind::ArcExchangeEnded { at: a, outcome, .. } if *a == at => {
                    touched = true;
                    if outcome == "absent" {
                        scenes.1 += 1;
                    } else {
                        scenes.0 += 1;
                    }
                }
                EventKind::ArcStage { at: a, .. } | EventKind::ArcBeat { at: a, .. }
                    if *a == at =>
                {
                    touched = true;
                }
                _ => {}
            }
        }
        cursor = st.events.iter().last().map(|x| x.id).or(cursor);
        if !touched && st.arcs.at(at).next().is_none() {
            quiet.push(turn);
        }
        metrics::observe(&g.e, turn, &mut g.tally);
    }
    // A career that ended early: the town goes on to the term's end
    // without turns, so every style is read on the same day.
    if over.is_some() && turns.is_none() {
        let days = g.e.state().calendar.date.days_until(end);
        if days > 0 {
            let _ = g.e.apply(Command::AdvanceDays { days });
        }
        metrics::observe(&g.e, turn, &mut g.tally);
    }
    let st = g.e.state();
    let endr = Reading::of(&g.e, content);
    let laws_of = |pred: &dyn Fn(&mandate_sim::policy::PolicyInstance) -> bool| {
        let mut v: Vec<String> = st
            .policy
            .instances
            .iter()
            .filter(|p| p.at() == at && p.enacted_on.is_some() && !start_laws.contains(&p.id.0))
            .filter(|p| pred(p))
            .map(|p| p.template.clone())
            .collect();
        v.sort();
        v
    };
    let player_passed = laws_of(&|p| me.is_some() && p.sponsor == me);
    let enacted = laws_of(&|_| true);
    let races = g
        .tally
        .elections
        .iter()
        .filter(|r| r.player_ran)
        .map(|r| Race {
            turn: r.month,
            post: r.post.clone(),
            won: r.player_won,
            margin: r3(r.margin),
            factors: r
                .decomposition
                .iter()
                .map(|(k, m)| (k.clone(), r3(if r.player_won { *m } else { -*m } * 100.0)))
                .collect(),
        })
        .collect();
    let sp = &w.start.power;
    let ep = &endr.power;
    Ok(Term {
        seed: w.seed,
        size: size_key(w.size).into(),
        style: name.into(),
        turns: turn,
        career_over: over,
        player_passed,
        enacted,
        executive_changed: sp.executive != ep.executive,
        executive_party_changed: sp.executive_party != ep.executive_party,
        largest_party_changed: sp.largest_party != ep.largest_party,
        races,
        stories: stories.into_iter().map(|x| x.1).collect(),
        quiet_turns: quiet,
        scenes,
        state_hash: g.e.state_hash(),
        end: endr,
    })
}

// --- Comparing ----------------------------------------------------------------------

/// A town measure: its name, how it is read from a term (against the
/// start), and the least gap a player would notice.
struct Measure {
    key: &'static str,
    /// The term's change in this measure (end against start).
    change: fn(&Reading, &Reading) -> f64,
    /// The least gap a player would notice (the lab's judgement, not a
    /// tuned number: one point of unemployment, 5% on the rent, …).
    notice: f64,
}

fn rel(a: f64, b: f64) -> f64 {
    if b.abs() > 1e-9 { a / b - 1.0 } else { 0.0 }
}

/// The town measures, as changes over the term.
const MEASURES: [Measure; 17] = [
    Measure {
        key: "unemployment_pts",
        change: |e, s| (e.unemployment - s.unemployment) * 100.0,
        notice: 1.0,
    },
    Measure {
        key: "rent_pct",
        change: |e, s| rel(e.rent, s.rent) * 100.0,
        notice: 5.0,
    },
    Measure {
        key: "rent_burden_pts",
        change: |e, s| (e.rent_burden - s.rent_burden) * 100.0,
        notice: 2.0,
    },
    Measure {
        key: "homes_pct",
        change: |e, s| rel(e.homes, s.homes) * 100.0,
        notice: 2.0,
    },
    Measure {
        key: "vacancy_pts",
        change: |e, s| (e.vacancy - s.vacancy) * 100.0,
        notice: 1.0,
    },
    Measure {
        key: "population_pct",
        change: |e, s| rel(e.population as f64, s.population as f64) * 100.0,
        notice: 2.0,
    },
    Measure {
        key: "service_shortfall_pts",
        change: |e, s| (e.service_shortfall - s.service_shortfall) * 100.0,
        notice: 5.0,
    },
    Measure {
        key: "care_shortfall_pts",
        change: |e, s| (e.care_shortfall - s.care_shortfall) * 100.0,
        notice: 5.0,
    },
    Measure {
        key: "cash_pct_budget",
        change: |e, s| (e.cash - s.cash) * 100.0,
        notice: 10.0,
    },
    Measure {
        key: "debt_pct_budget",
        change: |e, s| (e.debt - s.debt) * 100.0,
        notice: 10.0,
    },
    Measure {
        key: "fiscal_steps",
        change: |e, s| f64::from(e.fiscal_rank) - f64::from(s.fiscal_rank),
        notice: 1.0,
    },
    Measure {
        key: "pollution_pct",
        change: |e, s| rel(e.pollution, s.pollution) * 100.0,
        notice: 10.0,
    },
    Measure {
        key: "player_approval",
        change: |e, s| e.player_approval - s.player_approval,
        notice: 0.1,
    },
    Measure {
        key: "gov_approval",
        change: |e, s| e.gov_approval - s.gov_approval,
        notice: 0.05,
    },
    Measure {
        key: "boarded_pts",
        change: |e, s| (e.street.boarded_share - s.street.boarded_share) * 100.0,
        notice: 5.0,
    },
    Measure {
        key: "construction_pm",
        change: |e, s| f64::from(e.street.construction_pm) - f64::from(s.street.construction_pm),
        notice: 10.0,
    },
    Measure {
        key: "places_changed",
        change: |e, s| {
            f64::from(e.street.places_closed + e.street.places_new)
                - f64::from(s.street.places_closed + s.street.places_new)
        },
        notice: 1.0,
    },
];

fn jaccard_distance(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    let union = a.union(b).count();
    if union == 0 {
        return 0.0;
    }
    1.0 - a.intersection(b).count() as f64 / union as f64
}

fn story_set(t: &Term) -> BTreeSet<String> {
    t.stories
        .iter()
        .map(|s| format!("{}:{}", s.template, s.exit.as_deref().unwrap_or("running")))
        .collect()
}

fn law_set(t: &Term) -> BTreeSet<String> {
    t.enacted.iter().cloned().collect()
}

/// How different two terms ended (each component 0 to 1; the score their
/// mean):
/// - `town`: per town measure, the gap between the two terms' changes
///   over the term against the least gap a player would notice, capped
///   at 1, averaged; with the count of measures at or over it;
/// - `power`: of who holds the executive (by party), the legislature's
///   largest party and the player's post: the share that differ; between
///   worlds, whether each changed hands in the term and the player's post;
/// - `laws`: the Jaccard distance of the laws the town enacted in the term;
/// - `stories`: the Jaccard distance of the stories run in the home town,
///   each with its exit.
pub fn divergence(
    a: &Term,
    sa: &Reading,
    b: &Term,
    sb: &Reading,
    same_world: bool,
) -> serde_json::Value {
    let (mut town, mut noticed) = (0.0, 0u32);
    for m in &MEASURES {
        let gap = ((m.change)(&a.end, sa) - (m.change)(&b.end, sb)).abs();
        town += (gap / m.notice).min(1.0);
        noticed += u32::from(gap >= m.notice);
    }
    // The top worry, as a measure of its own.
    let top = |r: &Reading| r.top_worries.first().map(|x| x.0.clone());
    let worry = u32::from(top(&a.end) != top(&b.end));
    town = (town + f64::from(worry)) / (MEASURES.len() + 1) as f64;
    noticed += worry;
    let (pa, pb) = (&a.end.power, &b.end.power);
    let power = if same_world {
        [
            pa.executive_party != pb.executive_party,
            pa.largest_party != pb.largest_party,
            pa.player_post != pb.player_post,
        ]
    } else {
        [
            a.executive_party_changed != b.executive_party_changed,
            a.largest_party_changed != b.largest_party_changed,
            pa.player_post.is_some() != pb.player_post.is_some(),
        ]
    };
    let power = power.iter().filter(|x| **x).count() as f64 / 3.0;
    let laws = jaccard_distance(&law_set(a), &law_set(b));
    let stories = jaccard_distance(&story_set(a), &story_set(b));
    let score = (town + power + laws + stories) / 4.0;
    json!({
        "score": r3(score),
        "town": r3(town),
        "town_noticed": noticed,
        "power": r3(power),
        "laws": r3(laws),
        "stories": r3(stories),
    })
}

/// Median, quartiles and range of a sample (nearest rank; empty: zeros).
fn spread(v: &[f64]) -> Value {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(f64::total_cmp);
    if s.is_empty() {
        return json!({ "n": 0 });
    }
    let q = |p: f64| s[((s.len() - 1) as f64 * p).round() as usize];
    json!({
        "n": s.len(),
        "median": r3(q(0.5)),
        "p25": r3(q(0.25)),
        "p75": r3(q(0.75)),
        "min": r3(s[0]),
        "max": r3(s[s.len() - 1]),
    })
}

fn median(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.to_vec();
    s.sort_by(f64::total_cmp);
    if s.is_empty() {
        0.0
    } else {
        s[(s.len() - 1) / 2]
    }
}

fn share(n: usize, of: usize) -> f64 {
    if of == 0 {
        0.0
    } else {
        r3(n as f64 / of as f64)
    }
}

// --- The report ---------------------------------------------------------------------

/// `lab impact-report`.
pub fn run(content: &Arc<ContentBundle>, a: &ReportArgs) -> Result<Value, String> {
    for s in &a.styles {
        style(s)?;
    }
    let threads = runner::threads();
    let opened: Vec<Result<Opened, String>> =
        runner::par_map(&a.worlds, threads, |(seed, size)| {
            open(content, *seed, *size, a.quick)
        });
    let opened: Vec<Opened> = opened.into_iter().collect::<Result<_, _>>()?;
    let jobs: Vec<(usize, String)> = (0..opened.len())
        .flat_map(|w| a.styles.iter().map(move |s| (w, s.clone())))
        .collect();
    let terms: Vec<Result<Term, String>> = runner::par_map(&jobs, threads, |(w, s)| {
        play(content, &opened[*w], s, a.turns)
    });
    let terms: Vec<Term> = terms.into_iter().collect::<Result<_, _>>()?;
    let ns = a.styles.len();
    // terms[w * ns + k]: world w, style k.
    let at = |w: usize, k: usize| &terms[w * ns + k];
    let base = a.styles.iter().position(|s| s == BASELINE);

    // Per world: the openings, and every pair of styles' divergence.
    let mut worlds = Vec::new();
    let mut pair_scores: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    let mut pair_parts: BTreeMap<(usize, usize), Vec<Value>> = BTreeMap::new();
    for (w, o) in opened.iter().enumerate() {
        let mut pairs = Vec::new();
        for i in 0..ns {
            for j in i + 1..ns {
                let d = divergence(at(w, i), &o.start, at(w, j), &o.start, true);
                pair_scores
                    .entry((i, j))
                    .or_default()
                    .push(d["score"].as_f64().unwrap_or(0.0));
                pair_parts.entry((i, j)).or_default().push(d.clone());
                pairs.push(json!({ "a": a.styles[i], "b": a.styles[j], "divergence": d }));
            }
        }
        worlds.push(json!({
            "seed": o.seed,
            "size": size_key(o.size),
            "opening": o.opening,
            "term_years": o.term_years,
            "start": o.start,
            "terms": (0..ns).map(|k| at(w, k)).collect::<Vec<_>>(),
            "pairs": pairs,
        }));
    }

    // Against the passive style, measure by measure, over worlds.
    let mut against = BTreeMap::new();
    if let Some(b) = base {
        for (k, s) in a.styles.iter().enumerate() {
            if k == b {
                continue;
            }
            let mut m = serde_json::Map::new();
            for x in &MEASURES {
                let gaps: Vec<f64> = (0..opened.len())
                    .map(|w| {
                        (x.change)(&at(w, k).end, &opened[w].start)
                            - (x.change)(&at(w, b).end, &opened[w].start)
                    })
                    .collect();
                let noticed = gaps.iter().filter(|g| g.abs() >= x.notice).count();
                let mut v = spread(&gaps);
                v["noticeable_worlds"] = json!(noticed);
                v["notice"] = json!(x.notice);
                m.insert(x.key.into(), v);
            }
            let n = opened.len();
            let differ = |f: &dyn Fn(&Term, &Term) -> bool| {
                share((0..n).filter(|w| f(at(*w, k), at(*w, b))).count(), n)
            };
            let homes_added: Vec<f64> = (0..n)
                .map(|w| at(w, k).end.homes - at(w, b).end.homes)
                .collect();
            // Where the style built most against passive (DEC-116): that
            // neighbourhood's homes and vacancy against passive's, beside
            // the town's (worlds where the style added homes somewhere).
            let mut local_homes = Vec::new();
            let mut local_vacancy = Vec::new();
            let mut town_homes = Vec::new();
            let mut town_vacancy = Vec::new();
            for w in 0..n {
                let (x, y) = (&at(w, k).end, &at(w, b).end);
                let best = x
                    .hood_homes
                    .iter()
                    .filter_map(|(h, v)| y.hood_homes.get(h).map(|b| (*h, rel(*v, *b))))
                    .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
                if let Some((h, gain)) = best.filter(|(_, g)| *g > 0.0) {
                    local_homes.push(gain * 100.0);
                    local_vacancy.push(
                        (x.hood_vacancy.get(&h).copied().unwrap_or(0.0)
                            - y.hood_vacancy.get(&h).copied().unwrap_or(0.0))
                            * 100.0,
                    );
                    town_homes.push(rel(x.homes, y.homes) * 100.0);
                    town_vacancy.push((x.vacancy - y.vacancy) * 100.0);
                }
            }
            let unemployed: Vec<f64> = (0..n)
                .map(|w| {
                    let (x, y) = (&at(w, k).end, &at(w, b).end);
                    // Fewer unemployed than the passive one's town.
                    y.unemployment * y.labour_force - x.unemployment * x.labour_force
                })
                .collect();
            against.insert(
                s.clone(),
                json!({
                    "measures": m,
                    "homes_added": spread(&homes_added),
                    "where_built_most": {
                        "worlds": local_homes.len(),
                        "hood_homes_pct": spread(&local_homes),
                        "hood_vacancy_pts": spread(&local_vacancy),
                        "town_homes_pct": spread(&town_homes),
                        "town_vacancy_pts": spread(&town_vacancy),
                    },
                    "fewer_unemployed_people": spread(&unemployed),
                    "top_worry_differs": differ(&|x, y| x.end.top_worries.first().map(|v| &v.0) != y.end.top_worries.first().map(|v| &v.0)),
                    "executive_party_differs": differ(&|x, y| x.end.power.executive_party != y.end.power.executive_party),
                    "largest_party_differs": differ(&|x, y| x.end.power.largest_party != y.end.power.largest_party),
                    "player_post_differs": differ(&|x, y| x.end.power.player_post != y.end.power.player_post),
                    "laws_in_force_differ": differ(&|x, y| x.end.laws_in_force != y.end.laws_in_force),
                    "stories_differ": differ(&|x, y| story_set(x) != story_set(y)),
                    "street_differs": differ(&|x, y| x.end.street != y.end.street),
                    "hood_approval_gap": spread(&(0..n).map(|w| {
                        let (x, y) = (&at(w, k).end.hood_approval, &at(w, b).end.hood_approval);
                        let gaps: Vec<f64> = x.iter().map(|(h, v)| (v - y.get(h).copied().unwrap_or(0.0)).abs()).collect();
                        if gaps.is_empty() { 0.0 } else { gaps.iter().sum::<f64>() / gaps.len() as f64 }
                    }).collect::<Vec<_>>()),
                }),
            );
        }
    }

    // Per style: what its terms came to, over worlds.
    let mut styles = BTreeMap::new();
    for (k, s) in a.styles.iter().enumerate() {
        let n = opened.len();
        let ts: Vec<&Term> = (0..n).map(|w| at(w, k)).collect();
        let mut change = serde_json::Map::new();
        for x in &MEASURES {
            let v: Vec<f64> = (0..n)
                .map(|w| (x.change)(&ts[w].end, &opened[w].start))
                .collect();
            change.insert(x.key.into(), spread(&v));
        }
        let mut passed: BTreeMap<String, u32> = BTreeMap::new();
        for t in &ts {
            for l in &t.player_passed {
                *passed.entry(l.clone()).or_default() += 1;
            }
        }
        let races: Vec<&Race> = ts.iter().flat_map(|t| &t.races).collect();
        let mut f: BTreeMap<String, (f64, f64)> = BTreeMap::new();
        for r in &races {
            for (k, m) in &r.factors {
                let e = f.entry(k.clone()).or_default();
                e.0 += m / races.len() as f64;
                e.1 += m.abs() / races.len() as f64;
            }
        }
        let race_factors: serde_json::Map<String, Value> = f
            .into_iter()
            .map(|(k, (m, a))| (k, json!({ "mean": r3(m), "mean_size": r3(a) })))
            .collect();
        let stories: Vec<f64> = ts.iter().map(|t| t.stories.len() as f64).collect();
        let quiet: Vec<f64> = ts
            .iter()
            .map(|t| t.quiet_turns.len() as f64 / f64::from(t.turns.max(1)))
            .collect();
        let gaps: Vec<f64> = ts.iter().map(|t| f64::from(t.longest_gap().0)).collect();
        // Variety: the same style in different worlds.
        let mut variety = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                let d = divergence(ts[i], &opened[i].start, ts[j], &opened[j].start, false);
                variety.push(d["score"].as_f64().unwrap_or(0.0));
            }
        }
        styles.insert(
            s.clone(),
            json!({
                "change_over_term": change,
                "laws_passed_by_player": passed,
                "worlds_with_a_law_passed": share(ts.iter().filter(|t| !t.player_passed.is_empty()).count(), n),
                "races": races.len(),
                "races_won": races.iter().filter(|r| r.won).count(),
                // Each factor's mean and mean size in the player's races, in
                // points signed for the player.
                "race_factors": race_factors,
                "in_office_at_end": share(ts.iter().filter(|t| t.end.power.player_post.is_some()).count(), n),
                "executive_party_changed": share(ts.iter().filter(|t| t.executive_party_changed).count(), n),
                "largest_party_changed": share(ts.iter().filter(|t| t.largest_party_changed).count(), n),
                "stories_per_term": spread(&stories),
                "quiet_turn_share": spread(&quiet),
                "longest_gap": spread(&gaps),
                "variety_between_worlds": spread(&variety),
            }),
        );
    }

    // Divergence by pair of styles, over worlds.
    let pairs: Vec<Value> = pair_scores
        .iter()
        .map(|((i, j), v)| {
            let parts = &pair_parts[&(*i, *j)];
            let comp = |k: &str| {
                spread(
                    &parts
                        .iter()
                        .map(|p| p[k].as_f64().unwrap_or(0.0))
                        .collect::<Vec<_>>(),
                )
            };
            json!({
                "a": a.styles[*i], "b": a.styles[*j],
                "score": spread(v),
                "town": comp("town"), "town_noticed": comp("town_noticed"),
                "power": comp("power"), "laws": comp("laws"), "stories": comp("stories"),
            })
        })
        .collect();
    let decisions: Vec<&Value> = pair_parts.values().flatten().collect();
    let between: Vec<Value> = (0..ns)
        .flat_map(|k| {
            let n = opened.len();
            let mut v = Vec::new();
            for i in 0..n {
                for j in i + 1..n {
                    v.push(divergence(
                        at(i, k),
                        &opened[i].start,
                        at(j, k),
                        &opened[j].start,
                        false,
                    ));
                }
            }
            v
        })
        .collect();
    let between: Vec<&Value> = between.iter().collect();
    let score = |ds: &[&Value]| -> Vec<f64> {
        ds.iter()
            .map(|d| d["score"].as_f64().unwrap_or(0.0))
            .collect()
    };
    let parts = |ds: &[&Value]| -> Value {
        let mut m = serde_json::Map::new();
        for k in ["score", "town", "town_noticed", "power", "laws", "stories"] {
            m.insert(
                k.into(),
                spread(
                    &ds.iter()
                        .map(|d| d[k].as_f64().unwrap_or(0.0))
                        .collect::<Vec<_>>(),
                ),
            );
        }
        Value::Object(m)
    };
    let (decisions_s, variety) = (score(&decisions), score(&between));

    Ok(json!({
        "worlds": a.worlds.iter().map(|(s, z)| format!("{s}:{}", size_key(*z))).collect::<Vec<_>>(),
        "styles": a.styles,
        "turns": a.turns,
        "baseline": BASELINE,
        "measures": MEASURES.iter().map(|m| json!({ "key": m.key, "notice": m.notice })).collect::<Vec<_>>(),
        "summary": {
            "divergence_between_styles": parts(&decisions),
            "divergence_between_worlds": parts(&between),
            "ratio": (!variety.is_empty() && median(&variety) > 0.0)
                .then(|| r3(median(&decisions_s) / median(&variety))),
        },
        "against_passive": against,
        // Each world's term in each style, in brief: twin styles (a
        // stand-in and the same with `/absent`) compared world by world.
        "terms": terms.iter().map(|t| json!({
            "seed": t.seed, "size": t.size, "style": t.style,
            "races": t.races.iter().map(|r| json!([r.turn, r.won, r.margin, r.factors])).collect::<Vec<_>>(),
            "in_office_at_end": t.end.power.player_post.is_some(),
            "career_over": t.career_over,
            // The town's strongest worry as the term ends.
            "top_worry": t.end.top_worries.first().map(|w| w.0.clone()),
            "scenes_played": t.scenes.0, "scenes_absent": t.scenes.1,
        })).collect::<Vec<_>>(),
        "by_style": styles,
        "pairs": pairs,
        "calendar": calendar(&a.styles, &terms, opened.len()),
        "per_world": worlds,
    }))
}

/// Stories that fall on the same turn across worlds: per style and
/// template raised in at least two worlds, the worlds it ran in, its
/// commonest raise turn and the share of those worlds that raised it
/// within a turn of it, and its exits.
fn calendar(styles: &[String], terms: &[Term], worlds: usize) -> Value {
    let ns = styles.len();
    let mut out = serde_json::Map::new();
    for (k, s) in styles.iter().enumerate() {
        let mut by: BTreeMap<&str, Vec<&Story>> = BTreeMap::new();
        for w in 0..worlds {
            for st in &terms[w * ns + k].stories {
                if st.raised > 0 {
                    by.entry(st.template.as_str()).or_default().push(st);
                }
            }
        }
        let mut rows = Vec::new();
        for (tpl, v) in by {
            let n_worlds: BTreeSet<usize> = (0..worlds)
                .filter(|w| {
                    terms[w * ns + k]
                        .stories
                        .iter()
                        .any(|x| x.template == tpl && x.raised > 0)
                })
                .collect();
            if n_worlds.len() < 2 {
                continue;
            }
            // The first raise in each world.
            let firsts: Vec<u32> = n_worlds
                .iter()
                .filter_map(|w| {
                    terms[w * ns + k]
                        .stories
                        .iter()
                        .filter(|x| x.template == tpl && x.raised > 0)
                        .map(|x| x.raised)
                        .min()
                })
                .collect();
            let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
            for t in &firsts {
                *counts.entry(*t).or_default() += 1;
            }
            let modal = counts
                .iter()
                .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                .map(|x| *x.0)
                .unwrap_or(0);
            let near = firsts.iter().filter(|t| t.abs_diff(modal) <= 1).count();
            let mut exits: BTreeMap<String, u32> = BTreeMap::new();
            for st in &v {
                *exits
                    .entry(st.exit.clone().unwrap_or_else(|| "running".into()))
                    .or_default() += 1;
            }
            rows.push(json!({
                "template": tpl,
                "worlds": n_worlds.len(),
                "runs": v.len(),
                "modal_turn": modal,
                "on_modal_turn": share(near, firsts.len()),
                "first_turns": firsts,
                "exits": exits,
            }));
        }
        out.insert(s.clone(), Value::Array(rows));
    }
    Value::Object(out)
}

// --- Text ---------------------------------------------------------------------------

fn f(v: &Value) -> String {
    match v.as_f64() {
        Some(x) if x.fract() == 0.0 => format!("{x}"),
        Some(x) if x.abs() >= 100.0 => format!("{x:.0}"),
        Some(x) => format!("{x:.2}"),
        None => "-".into(),
    }
}

fn med(v: &Value) -> String {
    format!("{} [{}..{}]", f(&v["median"]), f(&v["p25"]), f(&v["p75"]))
}

/// The report as tables.
pub fn text(v: &Value) -> String {
    let mut o = String::new();
    let styles: Vec<String> = v["styles"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    o.push_str(&format!(
        "impact report: {} worlds, styles {}\n",
        v["worlds"].as_array().map_or(0, |a| a.len()),
        styles.join(", ")
    ));
    let s = &v["summary"];
    o.push_str(&format!(
        "divergence, median [p25..p75]: {:<10}{:>22}{:>22}{:>22}{:>22}{:>22}\n",
        "", "score", "town", "power", "laws", "stories"
    ));
    for (k, label) in [
        ("divergence_between_styles", "between styles, same world"),
        ("divergence_between_worlds", "between worlds, same style"),
    ] {
        o.push_str(&format!("{label:<40}"));
        for c in ["score", "town", "power", "laws", "stories"] {
            o.push_str(&format!("{:>22}", med(&s[k][c])));
        }
        o.push('\n');
    }
    o.push_str(&format!(
        "ratio of the scores (styles / worlds): {}\n\n",
        f(&s["ratio"])
    ));
    o.push_str("change over the term, median [p25..p75], by style\n");
    o.push_str(&format!("{:<24}", "measure"));
    for st in &styles {
        o.push_str(&format!("{st:>26}"));
    }
    o.push('\n');
    let measures: Vec<String> = v["measures"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|m| m["key"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    for m in &measures {
        o.push_str(&format!("{m:<24}"));
        for st in &styles {
            o.push_str(&format!(
                "{:>26}",
                med(&v["by_style"][st]["change_over_term"][m])
            ));
        }
        o.push('\n');
    }
    o.push_str("\nagainst passive: gap median [p25..p75] (worlds where it is noticeable)\n");
    o.push_str(&format!("{:<24}", "measure"));
    let others: Vec<&String> = styles.iter().filter(|s| *s != BASELINE).collect();
    for st in &others {
        o.push_str(&format!("{st:>30}"));
    }
    o.push('\n');
    for m in &measures {
        o.push_str(&format!("{m:<24}"));
        for st in &others {
            let x = &v["against_passive"][st.as_str()]["measures"][m];
            o.push_str(&format!(
                "{:>30}",
                format!("{} ({})", med(x), f(&x["noticeable_worlds"]))
            ));
        }
        o.push('\n');
    }
    for k in [
        "homes_added",
        "fewer_unemployed_people",
        "hood_approval_gap",
    ] {
        o.push_str(&format!("{k:<24}"));
        for st in &others {
            o.push_str(&format!(
                "{:>30}",
                med(&v["against_passive"][st.as_str()][k])
            ));
        }
        o.push('\n');
    }
    // Where the style built most (DEC-116): that neighbourhood against
    // the town, with the worlds counted.
    for (k, label) in [
        ("hood_homes_pct", "built_most_hood_homes"),
        ("town_homes_pct", "built_most_town_homes"),
        ("hood_vacancy_pts", "built_most_hood_vac"),
        ("town_vacancy_pts", "built_most_town_vac"),
    ] {
        o.push_str(&format!("{label:<24}"));
        for st in &others {
            let x = &v["against_passive"][st.as_str()]["where_built_most"];
            o.push_str(&format!(
                "{:>30}",
                format!("{} ({})", med(&x[k]), f(&x["worlds"]))
            ));
        }
        o.push('\n');
    }
    for k in [
        "top_worry_differs",
        "executive_party_differs",
        "largest_party_differs",
        "player_post_differs",
        "laws_in_force_differ",
        "stories_differ",
        "street_differs",
    ] {
        o.push_str(&format!("{k:<24}"));
        for st in &others {
            o.push_str(&format!("{:>30}", f(&v["against_passive"][st.as_str()][k])));
        }
        o.push('\n');
    }
    o.push_str(
        "\nby style: share of worlds with a law the player passed, races run and won, share in \
         office at the end, share where the executive's or the largest party changed, then medians\n",
    );
    o.push_str(&format!(
        "{:<12}{:>8}{:>8}{:>8}{:>9}{:>9}{:>8}{:>22}{:>22}{:>22}{:>22}\n",
        "style",
        "w/ law",
        "races",
        "won",
        "office",
        "exec_chg",
        "maj_chg",
        "stories/term",
        "quiet share",
        "longest gap",
        "variety"
    ));
    for st in &styles {
        let b = &v["by_style"][st];
        o.push_str(&format!(
            "{:<12}{:>8}{:>8}{:>8}{:>9}{:>9}{:>8}{:>22}{:>22}{:>22}{:>22}\n",
            st,
            f(&b["worlds_with_a_law_passed"]),
            f(&b["races"]),
            f(&b["races_won"]),
            f(&b["in_office_at_end"]),
            f(&b["executive_party_changed"]),
            f(&b["largest_party_changed"]),
            med(&b["stories_per_term"]),
            med(&b["quiet_turn_share"]),
            med(&b["longest_gap"]),
            med(&b["variety_between_worlds"]),
        ));
        if let Some(p) = b["laws_passed_by_player"].as_object()
            && !p.is_empty()
        {
            let l: Vec<String> = p.iter().map(|(k, n)| format!("{k}×{n}")).collect();
            o.push_str(&format!("{:<12}passed: {}\n", "", l.join(", ")));
        }
    }
    o.push_str(
        "\ndivergence by pair: score, town (noticed measures), power, laws, stories (medians)\n",
    );
    if let Some(ps) = v["pairs"].as_array() {
        for p in ps {
            o.push_str(&format!(
                "{:<12} {:<12} {:>24} {:>8} ({:>4}) {:>8} {:>8} {:>8}\n",
                p["a"].as_str().unwrap_or(""),
                p["b"].as_str().unwrap_or(""),
                med(&p["score"]),
                f(&p["town"]["median"]),
                f(&p["town_noticed"]["median"]),
                f(&p["power"]["median"]),
                f(&p["laws"]["median"]),
                f(&p["stories"]["median"]),
            ));
        }
    }
    o.push_str("\nstories raised in two worlds or more: worlds, modal turn, share within a turn of it, exits\n");
    for st in &styles {
        if let Some(rows) = v["calendar"][st].as_array() {
            o.push_str(&format!("{st}\n"));
            for r in rows {
                let exits: Vec<String> = r["exits"]
                    .as_object()
                    .map(|m| m.iter().map(|(k, n)| format!("{k}×{n}")).collect())
                    .unwrap_or_default();
                o.push_str(&format!(
                    "  {:<36} {:>3} {:>5} {:>6}  {}\n",
                    r["template"].as_str().unwrap_or(""),
                    f(&r["worlds"]),
                    f(&r["modal_turn"]),
                    f(&r["on_modal_turn"]),
                    exits.join(", ")
                ));
            }
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> Arc<ContentBundle> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        super::super::load(&root, &[]).unwrap_or_else(|e| panic!("{e}"))
    }

    /// The report runs on one small world for a few turns, gives the same
    /// output twice, and a style compared with itself diverges in nothing.
    /// Report-only: no balance figure is asserted.
    #[test]
    fn the_report_runs_on_a_tiny_world_and_is_deterministic() {
        let c = content();
        let a = ReportArgs {
            worlds: vec![(3, WorldSize::Small)],
            styles: ["passive", "engaged", "housing"]
                .map(str::to_string)
                .to_vec(),
            turns: Some(4),
            quick: true,
        };
        let one = run(&c, &a).unwrap_or_else(|e| panic!("{e}"));
        let two = run(&c, &a).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(one.to_string(), two.to_string());
        assert_eq!(text(&one), text(&two));
        let w = &one["per_world"][0];
        assert_eq!(w["terms"].as_array().map(|t| t.len()), Some(3));
        for t in w["terms"].as_array().into_iter().flatten() {
            assert_eq!(t["turns"], 4, "{t}");
        }
        assert!(one["against_passive"]["engaged"]["measures"]["unemployment_pts"].is_object());
        // A term compared with itself diverges in nothing.
        let opened = open(&c, 3, WorldSize::Small, true).unwrap_or_else(|e| panic!("{e}"));
        let t = play(&c, &opened, "passive", Some(2)).unwrap_or_else(|e| panic!("{e}"));
        let d = divergence(&t, &opened.start, &t, &opened.start, true);
        assert_eq!(d["score"], 0.0, "{d}");
        assert!(style("nobody").is_err());
    }

    /// What the player does swings their race (the playtest of 2026-12-15,
    /// FIX 6): over 32 small worlds from seed 101 (the CLI's default), a
    /// term each, the engaged stand-in against the passive one (campaign and
    /// record) and against itself leaving every scene to an empty chair (the
    /// debate and the other scenes, where one was played). The player's
    /// signed margin moves at least 5 points with each, the scenes' at most
    /// 15 on average. Measured 2026-12-15: engaged − passive +60.9 points
    /// (mean, the race goes the other way in 20 of 32), scenes +14.2 (26
    /// worlds, 4 flips); party loyalty's share of a margin 20.7 points
    /// (mean size; over 40 in 5 of 32 races). Measured 2026-12-17, with
    /// party loyalty capped (`politics.vote.party_cap` 0.35): engaged −
    /// passive +63.1 (20 flips), scenes +14.7 (23 worlds); party loyalty
    /// 12.4 points (mean size, median 6.1) and decides 1 of 32 races (7
    /// before). A release run, about three
    /// minutes on 3 threads: `cargo test --release -p mandate-cli
    /// the_player_swings_the_race -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_player_swings_the_race() {
        let c = content();
        let a = ReportArgs {
            worlds: ReportArgs::worlds(101, 32, 0),
            styles: ["engaged", "engaged/absent", "passive"]
                .map(str::to_string)
                .to_vec(),
            turns: None,
            quick: false,
        };
        let v = run(&c, &a).unwrap_or_else(|e| panic!("{e}"));
        let mut terms: BTreeMap<(u64, String), (f64, u64)> = BTreeMap::new();
        for t in v["terms"].as_array().into_iter().flatten() {
            let Some(r) = t["races"].as_array().and_then(|r| r.first()) else {
                continue;
            };
            let won = r[1].as_bool().unwrap_or(false);
            let m = r[2].as_f64().unwrap_or(0.0) * 100.0;
            terms.insert(
                (
                    t["seed"].as_u64().unwrap_or(0),
                    t["style"].as_str().unwrap_or("").to_string(),
                ),
                (
                    if won { m } else { -m },
                    t["scenes_played"].as_u64().unwrap_or(0),
                ),
            );
        }
        let swing = |a: &str, b: &str, scenes: bool| -> (f64, usize) {
            let d: Vec<f64> = (101..133u64)
                .filter_map(|s| {
                    let x = terms.get(&(s, a.to_string()))?;
                    let y = terms.get(&(s, b.to_string()))?;
                    (!scenes || x.1 > 0).then_some(x.0 - y.0)
                })
                .collect();
            (d.iter().sum::<f64>() / d.len().max(1) as f64, d.len())
        };
        let (effort, n) = swing("engaged", "passive", false);
        let (scenes, k) = swing("engaged", "engaged/absent", true);
        println!("engaged - passive {effort:.1} ({n} worlds); scenes {scenes:.1} ({k} worlds)");
        assert!(n >= 24 && k >= 12, "{n} and {k} worlds compared");
        assert!(
            effort >= 5.0,
            "campaign and record swing {effort:.1} points"
        );
        assert!(
            (5.0..=15.0).contains(&scenes),
            "scenes swing {scenes:.1} points"
        );
    }
}
