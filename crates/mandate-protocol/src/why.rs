//! "Why did this happen?" (S1, the causal spine): the chain behind an event
//! as facts and keys. The event first, then what led to it, nearest first:
//! each step is an event with the engine's own text key and arguments, the
//! typed link that led on from it, and the causes it names (links to
//! earlier events and roots: the player's act, someone's own choice, a
//! scheduled process, a named pressure, or an explicit exogenous mark).
//!
//! Read-only. The client words nothing itself and computes nothing: it
//! lays the steps out. What the player may not see is left out here:
//!
//! - The director's levers and the days hidden facts become discoverable
//!   are diagnostics, never shown (as in the overview's event list). The
//!   chain passes through them: what they name is given to the step they
//!   led to, and the director's own hand in them is dropped. The
//!   storyteller's spotlight on an event the log holds (news of the town)
//!   reads as that event: its sentence once, and its causes.
//! - People are named only as the player knows them (the knowledge gate,
//!   DEC-091): someone's own choice as a root, and any name in a step's
//!   text arguments. The query takes any event id, so it must not be a way
//!   to read every name in the log. Every other kind of event is public
//!   record (laws, races, closures, disasters, scandals once they break,
//!   cases) or the player's own (their deeds, asks, decisions, warnings).
//! - A public result is public (DEC-108 §8): whoever a step of one of the
//!   [`PUBLIC_RESULTS`] kinds names is named here whatever the player
//!   knows of them, in the step's arguments and as its actor. The ledger
//!   is not written: everywhere else the player has still not heard of
//!   them.

use crate::{DateView, EventView, PersonRefView};
use mandate_core::CollectBTree;
use mandate_sim::Engine;
use mandate_sim::events::{DomainEvent, EventId, EventKind, EventLog};
use mandate_sim::spine::{Cause, Link, Process, Thread, kind_key};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// How an earlier event led to a later one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LinkDto {
    /// It brought this about directly.
    Caused,
    /// The same matter moving on (a bill introduced, then enacted).
    Continues,
    /// Someone acted because of it.
    Prompted,
    /// This made the earlier event known.
    Revealed,
    /// This closed what the earlier event opened.
    Ended,
}

impl From<Link> for LinkDto {
    fn from(l: Link) -> Self {
        match l {
            Link::Caused => LinkDto::Caused,
            Link::Continues => LinkDto::Continues,
            Link::Prompted => LinkDto::Prompted,
            Link::Revealed => LinkDto::Revealed,
            Link::Ended => LinkDto::Ended,
        }
    }
}

/// What an event names as a cause.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[ts(tag = "type")]
pub enum CauseView {
    /// An earlier event. `in_chain`: it is one of the steps given (else it
    /// lies beyond the depth asked for, or is no longer kept).
    Event {
        event: u32,
        link: LinkDto,
        in_chain: bool,
    },
    /// The player's own act: the command kind (`vote`, `introduce`,
    /// `take_bribe`, `let_pass`, …; the engine's `PlayerAct` keys).
    Player { act: String },
    /// Someone's own choice; `person` as the player knows them (`None`:
    /// no one they could name).
    Actor { person: Option<PersonRefView> },
    /// A scheduled process applying its standing rule (`lawmaking`,
    /// `elections`, `press`, `justice`, `asks`, `agenda`, `budget`, …).
    Process { process: String },
    /// A standing condition the engine's formula names (`world_demand`,
    /// `commodity_prices`, `depletion`, `competitiveness`, `labour_costs`,
    /// `track`, `external_demand`, `home_demand`, `input_costs`, `supply`,
    /// `water`, `slack_labour`, `worry`). External demand names the market
    /// and the good by their Fluent keys (DEC-110); a worry, the concern's
    /// key as said in a sentence (`talk-concern-housing`: "the rent").
    Pressure {
        pressure: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        market_key: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        good_key: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        concern_key: Option<String>,
    },
    /// The world as it was made.
    History,
    /// Exogenous by design (`world_economy`, `commodities`, `hazard`,
    /// `race`): uncaused inside the simulation, and saying so.
    Exogenous { shock: String },
    /// An earlier event the log no longer keeps.
    Forgotten,
    /// Recorded before the engine kept causes (an older save).
    Unknown,
}
mandate_core::internally_tagged!(CauseView, "type");

/// The link from a step to the later step it led to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhyLinkView {
    /// The later event (a step nearer the one asked about).
    pub event: u32,
    pub link: LinkDto,
}

/// One event of the chain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhyStepView {
    pub id: u32,
    /// The event's kind (`plant_closure`, `policy_enacted`, …).
    pub kind: String,
    pub date: DateView,
    /// The engine's text for the event (`event-…`) and its arguments.
    pub text_key: String,
    pub args: BTreeMap<String, String>,
    /// Links from the event asked about (which is 0).
    pub depth: u8,
    /// What it led to, and how (`None` for the event asked about).
    pub led_to: Option<WhyLinkView>,
    pub causes: Vec<CauseView>,
}

/// The player's act nearest behind the event (credit and blame).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhyPlayerView {
    pub act: String,
    /// The step that names it.
    pub event: u32,
    pub depth: u8,
}

/// The chain behind an event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhyView {
    pub event: u32,
    /// The event, then what led to it, nearest first.
    pub chain: Vec<WhyStepView>,
    /// More lies behind than the depth asked for.
    pub truncated: bool,
    pub player: Option<WhyPlayerView>,
    /// The links back this answer walked, and the most a query may ask
    /// for (a client offers "further back" while `depth < max_depth`).
    pub depth: u8,
    pub max_depth: u8,
    /// A law's account, when the event is one of its steps (introduced,
    /// enacted, ended, a claim scored) or a step of a works it builds:
    /// what it said it would do beside what it did (DEC-111 §6, task 8).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<crate::impact::AccountView>,
    /// A race's result: how much each factor added to (or took from) the
    /// winner's lead, as election night shows it (the playtest of
    /// 2026-12-15: after a skip, "You won" cited only the calendar and the
    /// part nobody controls).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<WhyRaceView>,
    /// A scene's result: what decided it, most telling first (a lost
    /// debate said only "you said your piece, and it stood").
    #[ts(as = "Option<Vec<crate::pocket::TextView>>", optional)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decided: Vec<crate::pocket::TextView>,
}

/// The factors of a race the event decided ([`WhyView::race`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhyRaceView {
    pub factors: Vec<crate::campaign::FactorView>,
    /// From the player's side when they lost (what cost them): the client
    /// shows each factor's margin times this.
    pub sign: i8,
}

/// A race's factors for its result event ([`WhyView::race`]).
fn race_of(engine: &Engine, e: &DomainEvent) -> Option<WhyRaceView> {
    let EventKind::RaceDecided {
        winner,
        post: Some(post),
        player_ran,
        player_won,
        ..
    } = &e.kind
    else {
        return None;
    };
    let st = engine.state();
    let me = st.player.as_ref()?.politician;
    let r = st
        .politics
        .elections
        .results
        .iter()
        .find(|r| r.date == e.date && r.seat == *post && r.winner.0 == *winner)?;
    let whose = (*player_ran).then(|| crate::campaign::record_whose(st, r, me));
    Some(WhyRaceView {
        factors: r
            .decomposition
            .iter()
            .map(|f| crate::campaign::FactorView {
                key: crate::campaign::factor_key(&f.factor, whose),
                factor: f.factor.clone(),
                margin: f64::from(f.margin),
            })
            .collect(),
        sign: if *player_ran && !*player_won { -1 } else { 1 },
    })
}

/// What decided a scene, as lines ([`WhyView::decided`]).
fn decided_of(e: &DomainEvent) -> Vec<crate::pocket::TextView> {
    let EventKind::ArcExchangeEnded { decided, .. } = &e.kind else {
        return Vec::new();
    };
    decided
        .iter()
        .map(|(k, n)| {
            let t = crate::pocket::TextView::new(format!("exchange-decided-{k}"));
            if k == "approval" {
                t.with(
                    "pts",
                    if *n > 0 {
                        format!("+{n}")
                    } else {
                        n.to_string()
                    },
                )
            } else {
                t.with("n", n.to_string())
            }
        })
        .collect()
}

/// The law an event is a step of, or a works of (DEC-111 §6).
fn law_of(kind: &EventKind) -> Option<u32> {
    match kind {
        EventKind::PolicyIntroduced { policy, .. }
        | EventKind::PolicyEnacted { policy, .. }
        | EventKind::PolicyFailed { policy, .. }
        | EventKind::PolicyExpired { policy, .. }
        | EventKind::PolicyWithdrawn { policy, .. }
        | EventKind::ClaimScored { policy, .. }
        | EventKind::Works { policy, .. } => Some(*policy),
        _ => None,
    }
}

/// The depth a chain is walked when none is asked for, and the most.
pub const WHY_DEPTH: u8 = 6;
pub const WHY_MAX_DEPTH: u8 = 12;

/// An event the player never reads here: a diagnostic, or a storyline's
/// step they have not learned of ([`crate::arcs::event_known`]).
fn hidden(engine: &Engine, e: &DomainEvent) -> bool {
    diagnostic(&e.kind) || !crate::arcs::event_known(engine, e)
}

/// Diagnostics the player never sees as events.
fn diagnostic(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::DirectorIntervention { .. } | EventKind::FactDiscoverable { .. }
    )
}

/// The kinds of event that are a public result (their `kind_key`s): the
/// people such a step names are public record, so they are named here
/// whatever the player has learned (DEC-108 §8). Everything else stays
/// under the knowledge gate (DEC-091).
///
/// - `race_decided`: the winner of an election.
/// - `policy_enacted`, `policy_failed`: a law's recorded vote.
/// - `scandal_broke`: the subject of a published story.
/// - `case_developed`: the subject of a court's ruling (charged, dropped,
///   acquitted, convicted).
pub const PUBLIC_RESULTS: [&str; 5] = [
    "race_decided",
    "policy_enacted",
    "policy_failed",
    "scandal_broke",
    "case_developed",
];

/// Whether an event is a public result ([`PUBLIC_RESULTS`]).
pub fn public_result(kind: &EventKind) -> bool {
    PUBLIC_RESULTS.contains(&kind_key(kind))
}

/// An event the player may ask "Why?" about, as a view carries it: one the
/// log still keeps and that is not hidden from them.
pub(crate) fn askable(engine: &Engine, id: EventId) -> Option<u32> {
    let log = &engine.state().events;
    log.get(id).filter(|e| !hidden(engine, e)).map(|e| e.id.0)
}

/// The latest event of a matter (a bill, an ask, a decision, a scandal, a
/// case), when it is of the kind a view shows as the matter's outcome.
pub(crate) fn thread_event(
    log: &EventLog,
    thread: Thread,
    is: impl Fn(&EventKind) -> bool,
) -> Option<u32> {
    let e = log.get(log.head(thread)?)?;
    (is(&e.kind) && !diagnostic(&e.kind)).then_some(e.id.0)
}

/// The latest event that holds `is`, looking back no further than `since`
/// (a view names an outcome by its day when no thread keeps it).
pub(crate) fn event_since(
    log: &EventLog,
    since: mandate_core::SimDate,
    is: impl Fn(&DomainEvent) -> bool,
) -> Option<u32> {
    log.iter()
        .rev()
        .take_while(|e| e.date >= since)
        .find(|e| is(e))
        .filter(|e| !diagnostic(&e.kind))
        .map(|e| e.id.0)
}

/// An event's causes as the player may see them: a link to a hidden event
/// is replaced by what that event names (its links keep the link type that
/// led into the hidden run; the director's hand in a hidden event is
/// dropped). A hidden event is never returned, however long the run of
/// them: past [`WHY_MAX_DEPTH`] hidden events in a row the walk stops
/// there and says so (`cut`).
fn visible_causes(engine: &Engine, id: EventId) -> (Vec<Cause>, bool) {
    let log = &engine.state().events;
    let mut out: Vec<Cause> = Vec::new();
    let mut cut = false;
    // The event, then the hidden events behind it, breadth-first: (event,
    // the link that led into the hidden run, hidden events still allowed).
    let mut through: Vec<(EventId, Option<Link>, u8)> = vec![(id, None, WHY_MAX_DEPTH)];
    let mut i = 0;
    while i < through.len() {
        let (at, via, left) = through[i];
        i += 1;
        let Some(e) = log.get(at) else { continue };
        for c in &e.causes {
            let c = match (*c, via) {
                // Inside a hidden event: its links carry the outer type.
                (Cause::Event(to, _), Some(link)) => Cause::Event(to, link),
                (Cause::Process(Process::Director), Some(_)) => continue,
                (c, _) => c,
            };
            match c {
                Cause::Event(to, link) if log.get(to).is_some_and(|x| hidden(engine, x)) => {
                    if through.iter().any(|t| t.0 == to) {
                        continue;
                    }
                    if left == 0 {
                        cut = true;
                        continue;
                    }
                    through.push((to, Some(link), left - 1));
                }
                c => {
                    if !out.contains(&c) {
                        out.push(c);
                    }
                }
            }
        }
    }
    (out, cut)
}

/// The full names of everyone the player has not heard of (DEC-091): no
/// step's arguments may carry one.
fn unknown_names(engine: &Engine, gate: &crate::knowledge::Gate<'_>) -> BTreeSet<String> {
    let st = engine.state();
    let pol = &st.politics;
    let heard = mandate_sim::player::knowledge::Level::Heard;
    pol.characters
        .people
        .iter()
        .filter(|c| gate.person(c.id) < heard)
        .filter_map(|c| mandate_sim::characters::profile(pol, &st.world, c.id))
        .map(|p| p.full_name())
        .filter(|n| !n.trim().is_empty())
        .collect()
}

/// The engine's text for an event, as the player may read it here: the
/// overview's line, with the name of anyone the player has not heard of
/// left empty (the unknown form, as in `PersonRefView`). The Why query
/// takes any event id, so it must not be a way to read every name. A
/// public result names whom it names ([`PUBLIC_RESULTS`]).
fn gated_event_view(e: &DomainEvent, engine: &Engine, unknown: &BTreeSet<String>) -> EventView {
    let mut v = crate::views::event_view(e, engine);
    if public_result(&e.kind) {
        return v;
    }
    for value in v.args.values_mut() {
        if unknown.contains(value.as_str()) {
            value.clear();
        }
    }
    v
}

/// The event a step reads as. The storyteller's spotlight on an event the
/// log holds (news of the town, `StoryDevelopment` of a `TownEvent`) is
/// that event made known: its sentence is the event's own, so the step
/// reads as the event (its sentence and its causes), and the chain says it
/// once. The spotlight's own hand (the director) is not a cause of what
/// happened, and is dropped, as in a hidden event.
fn reads_as(engine: &Engine, log: &EventLog, id: EventId) -> EventId {
    let Some(EventKind::StoryDevelopment { fact, .. }) = log.get(id).map(|e| &e.kind) else {
        return id;
    };
    let facts = &engine.state().narrative.facts;
    match facts.iter().find(|f| f.id == *fact).map(|f| &f.kind) {
        Some(mandate_sim::narrative::FactKind::TownEvent { event })
            if log.get(*event).is_some_and(|x| !hidden(engine, x)) =>
        {
            *event
        }
        _ => id,
    }
}

/// A step of the walk: the event shown (its id), the event it reads as
/// ([`reads_as`]), its depth, what it led to, its causes.
type Visited = (EventId, EventId, u8, Option<(EventId, Link)>, Vec<Cause>);

fn key<T: Serialize>(v: &T) -> String {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

/// Why an event happened, at most `depth` links back (default
/// [`WHY_DEPTH`], at most [`WHY_MAX_DEPTH`]). `None`: no such event, or
/// one the player never sees.
pub fn why_view(engine: &Engine, event: u32, depth: Option<u8>) -> Option<WhyView> {
    let st = engine.state();
    let log = &st.events;
    let start = log.get(EventId(event))?;
    if hidden(engine, start) {
        return None;
    }
    let max = depth.unwrap_or(WHY_DEPTH).clamp(1, WHY_MAX_DEPTH);
    let gate = crate::knowledge::Gate::of(engine);
    // Breadth-first over the visible graph: (event shown, read as, depth, led to).
    let src = reads_as(engine, log, start.id);
    let (first, mut truncated) = visible_causes(engine, src);
    let mut steps: Vec<Visited> = vec![(start.id, src, 0, None, first)];
    let mut i = 0;
    while i < steps.len() {
        let (at, _, d, _, causes) = steps[i].clone();
        i += 1;
        for c in &causes {
            let Cause::Event(to, link) = c else { continue };
            // (A hidden event is never among the causes: `visible_causes`.)
            let Some(next) = log.get(*to).filter(|x| !hidden(engine, x)) else {
                continue;
            };
            let src = reads_as(engine, log, next.id);
            if steps.iter().any(|s| s.0 == next.id || s.1 == src) {
                continue;
            }
            if d >= max {
                truncated = true;
                continue;
            }
            let (causes, cut) = visible_causes(engine, src);
            truncated |= cut;
            steps.push((src, src, d + 1, Some((at, *link)), causes));
        }
    }
    // A link names the step an event is shown as (a spotlight, the event it made known).
    let shown_as = |id: EventId| {
        let src = reads_as(engine, log, id);
        steps
            .iter()
            .find(|s| s.0 == id || s.1 == src)
            .map_or(src, |s| s.0)
    };
    let in_chain = |id: EventId| steps.iter().any(|s| s.0 == id || s.1 == id);
    let unknown = unknown_names(engine, &gate);
    let player = steps.iter().find_map(|(id, _, d, _, causes)| {
        causes
            .iter()
            .find_map(Cause::player_act)
            .map(|act| WhyPlayerView {
                act: key(&act),
                event: id.0,
                depth: *d,
            })
    });
    let chain = steps
        .iter()
        .filter_map(|(shown, src, d, led_to, causes)| {
            let e = log.get(*src)?;
            let EventView {
                date,
                text_key,
                args,
                ..
            } = gated_event_view(e, engine, &unknown);
            let id = shown.0;
            // Whom a public result names is named as its actor too.
            let named: BTreeSet<&str> = if public_result(&e.kind) {
                args.values().map(String::as_str).collect_set()
            } else {
                BTreeSet::new()
            };
            let named_here = |w: mandate_sim::characters::CharacterId| {
                mandate_sim::characters::profile(&st.politics, &st.world, w)
                    .map(|p| p.full_name())
                    .is_some_and(|n| !n.trim().is_empty() && named.contains(n.as_str()))
            };
            let causes = causes
                .iter()
                .filter_map(|c| {
                    Some(match c {
                        Cause::Event(to, link) => {
                            // A link the log no longer holds reads as forgotten.
                            if log.get(*to).is_none() {
                                CauseView::Forgotten
                            } else {
                                let to = shown_as(*to);
                                CauseView::Event {
                                    event: to.0,
                                    link: (*link).into(),
                                    in_chain: in_chain(to),
                                }
                            }
                        }
                        Cause::Player(act) => CauseView::Player { act: key(act) },
                        Cause::Actor(who) => CauseView::Actor {
                            person: if gate.person(*who)
                                >= mandate_sim::player::knowledge::Level::Heard
                            {
                                crate::person_ref_known(engine, &gate, *who)
                            } else if named_here(*who) {
                                crate::person_ref(engine, *who)
                            } else {
                                None
                            },
                        },
                        Cause::Process(p) => CauseView::Process { process: key(p) },
                        Cause::Pressure(p) => {
                            let (market_key, good_key) = match p {
                                mandate_sim::spine::Pressure::ExternalDemand { market, good } => {
                                    let econ = &st.economy;
                                    let c = engine.content();
                                    (
                                        econ.market_keys
                                            .get(market.index())
                                            .and_then(|k| c.market(k))
                                            .map(|d| d.name_key.clone()),
                                        econ.good_keys
                                            .get(good.index())
                                            .and_then(|k| c.good(k))
                                            .map(|d| d.name_key.clone()),
                                    )
                                }
                                _ => (None, None),
                            };
                            let concern_key = match p {
                                mandate_sim::spine::Pressure::Worry { concern } => engine
                                    .content()
                                    .concerns
                                    .get(usize::from(*concern))
                                    // Said in a sentence: "the rent".
                                    .map(|c| c.talk_key.clone().unwrap_or(c.name_key.clone())),
                                _ => None,
                            };
                            CauseView::Pressure {
                                pressure: p.key().to_string(),
                                market_key,
                                good_key,
                                concern_key,
                            }
                        }
                        Cause::History => CauseView::History,
                        Cause::Exogenous(s) => CauseView::Exogenous { shock: key(s) },
                        // A lab intervention is not a player's game.
                        Cause::Lab => return None,
                        Cause::Forgotten => CauseView::Forgotten,
                        Cause::Unknown => CauseView::Unknown,
                    })
                })
                .collect();
            Some(WhyStepView {
                id,
                kind: kind_key(&e.kind).to_string(),
                date,
                text_key,
                args,
                depth: *d,
                led_to: led_to.map(|(to, link)| WhyLinkView {
                    event: to.0,
                    link: link.into(),
                }),
                causes,
            })
        })
        .collect();
    let account = law_of(&start.kind).and_then(|id| crate::impact::account_of(engine, id));
    Some(WhyView {
        event,
        chain,
        truncated,
        player,
        depth: max,
        max_depth: WHY_MAX_DEPTH,
        account,
        race: race_of(engine, start),
        decided: decided_of(start),
    })
}
