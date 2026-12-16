//! Story sifting (W3.4, `docs/design/CAUSAL_SPINE.md` §8): patterns, as
//! data, that find stories which really happened in the causal graph.
//!
//! A pattern is a chain of steps: an event whose conditions hold (the event
//! in focus: its kind, its detail, who did it), then another reached from
//! it within `within` links, the last of type `via` when given. As it
//! matches it binds roles (a person, a town, a bill) from the events'
//! facets, so a later step can require the same one: a role bound twice
//! must bind the same thing. What the engine does not link (a closure and
//! a race lost through approval) is joined `beside` the chain: an event
//! after a step, within a window, binding the same roles. The spine never
//! pretends that link exists.
//!
//! The role `player` is always bound: the player's own person.
//!
//! Consumers (the press, conversation callbacks) ask the engine for the
//! matches since a cursor (`mandate-sim` `spine::sift`). A match is facts
//! and keys: its events, its bindings, and the Fluent keys named from the
//! pattern's id (`headline-sift-<name>`, `story-sift-<name>`,
//! `talk-sift-<name>`).
//!
//! The steps' conditions read only the event in focus (`event`, `event_by`):
//! a match is a function of the log, never of the world as it is now, so it
//! is the same whenever it is asked for.

use crate::bundle::ContentBundle;
use crate::condition::{Condition, ConditionUse, Site};
use crate::types::ContentKey;
use crate::validate::{Issue, fluent_keys, valid_key};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The role every pattern has: the player's own person.
pub const PLAYER_ROLE: &str = "player";
/// The most steps a chain may have.
pub const MAX_STEPS: usize = 8;
/// The most links a step may be from the one before.
pub const MAX_WITHIN: u8 = 8;

/// How an earlier event led to a later one (the spine's `Link`).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SiftLink {
    Caused,
    Continues,
    Prompted,
    Revealed,
    Ended,
}

/// What a role stands for.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SiftRoleKind {
    /// Someone (a character).
    Person,
    /// A town, a region or the nation (a jurisdiction).
    Town,
    /// A bill or a law.
    Bill,
}

/// What of an event a role is bound to.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum EventFacet {
    /// The person the event is about (the politician a scandal, a case, a
    /// rumour or a race is about; a bill's sponsor; a broker's deal's
    /// politician), else whoever chose it (`actor`).
    Person,
    /// Whoever chose it: the first `Actor` among its causes (the asker of
    /// an ask, a schemer), else the player when it names the player's act.
    Actor,
    /// The jurisdiction it happened in (its town, or the jurisdiction it
    /// names).
    Town,
    /// The bill or law it is about.
    Bill,
}

impl EventFacet {
    /// The kind of role it can bind.
    pub fn kind(self) -> SiftRoleKind {
        match self {
            EventFacet::Person | EventFacet::Actor => SiftRoleKind::Person,
            EventFacet::Town => SiftRoleKind::Town,
            EventFacet::Bill => SiftRoleKind::Bill,
        }
    }
}

/// A role a pattern binds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiftRole {
    pub id: String,
    pub kind: SiftRoleKind,
}

fn one() -> u8 {
    1
}

/// One step of the chain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiftStep {
    /// What must hold of the event (all of them): `event` and `event_by`
    /// conditions, or an `any` of them.
    pub test: Vec<Condition>,
    /// At most this many links on from the step before (1: the next event
    /// on the chain). Unused on the first step.
    #[serde(default = "one")]
    pub within: u8,
    /// The last of those links is of this type. Unused on the first step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<SiftLink>,
    /// Roles bound from the event: role id → facet. A role bound already
    /// must be bound to the same thing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bind: BTreeMap<String, EventFacet>,
}

/// An event beside the chain: not linked to it, after one of its steps,
/// within a window, binding the same roles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiftBeside {
    pub test: Vec<Condition>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bind: BTreeMap<String, EventFacet>,
    /// The step (0-based) it comes after; the chain's last when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u8>,
    /// Within this many days of that step's event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within_days: Option<u32>,
    /// Within this many terms of it: the term of the post the event names
    /// (a race's), else the longest term of the run's constitution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within_terms: Option<u8>,
}

/// How the press tells a match (`headline-sift-<name>`, and the line
/// under it, `story-sift-<name>`, which selects on `$framing`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiftPress {
    /// The person role the story is about (its subject).
    pub about: String,
    /// Its newsworthiness to the town paper (against the coverage's
    /// `min_score`).
    pub score: f64,
    /// How long, in days after the match's last event, it is still news:
    /// a match the paper had no room for (its outlet ran a sifted story
    /// that week) is offered again each week until then. 1 to 365.
    #[serde(default = "default_press_days")]
    pub within_days: u32,
}

/// Four weeks: a match the town paper had no room for waits a few weeks.
fn default_press_days() -> u32 {
    28
}

/// Who may mention a match in talk (`talk-sift-<name>`): people bound to
/// these person roles, by the `sifted` condition of a line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiftTalk {
    pub tellers: Vec<String>,
}

/// A sifting pattern (`sift.jsonc`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiftPatternDef {
    /// Content id, `sift.<name>`.
    pub id: ContentKey,
    /// The roles it binds (besides `player`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<SiftRole>,
    pub steps: Vec<SiftStep>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beside: Vec<SiftBeside>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press: Option<SiftPress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub talk: Option<SiftTalk>,
}

impl SiftPatternDef {
    /// The name after `sift.`, with `-` for `_` (the Fluent keys' stem).
    pub fn stem(&self) -> String {
        self.id
            .as_str()
            .strip_prefix("sift.")
            .unwrap_or(self.id.as_str())
            .replace('_', "-")
    }

    pub fn headline_key(&self) -> String {
        format!("headline-sift-{}", self.stem())
    }

    pub fn story_key(&self) -> String {
        format!("story-sift-{}", self.stem())
    }

    pub fn talk_key(&self) -> String {
        format!("talk-sift-{}", self.stem())
    }

    /// The kind of a role (`player` is a person).
    pub fn role_kind(&self, role: &str) -> Option<SiftRoleKind> {
        if role == PLAYER_ROLE {
            return Some(SiftRoleKind::Person);
        }
        self.roles.iter().find(|r| r.id == role).map(|r| r.kind)
    }
}

impl ContentBundle {
    pub fn sift_pattern(&self, id: &str) -> Option<&SiftPatternDef> {
        self.sift_patterns.iter().find(|p| p.id == id)
    }
}

/// What an event kind's `detail` is, for the `event` condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// It has none.
    None,
    /// One of these words.
    Words(&'static [&'static str]),
    /// A content id or a key of its own (a template, a reason): any word.
    Open,
}

/// Every event kind (its serde tag, as `mandate-sim` `spine::kind_key`
/// names it) and its detail. Append-only; a `mandate-sim` test checks it
/// against the engine's kinds.
pub const EVENT_KINDS: &[(&str, Detail)] = &[
    ("game_started", Detail::None),
    ("history_began", Detail::None),
    ("year_began", Detail::None),
    ("turn_ended", Detail::None),
    ("calendar_event", Detail::Open),
    ("global_recession_began", Detail::None),
    ("global_recovery_began", Detail::None),
    ("commodity_shock", Detail::None),
    ("plant_closure", Detail::Open),
    ("plant_short_time", Detail::Open),
    ("plant_threatened", Detail::Open),
    ("plant_reviewed", Detail::Words(&["notice", "full_time"])),
    ("plant_reprieved", Detail::Open),
    ("plant_opened", Detail::Words(&["new", "reopened"])),
    ("industry_shock", Detail::Open),
    ("interest_rate_move", Detail::None),
    (
        "disaster",
        Detail::Words(&[
            "flood",
            "drought",
            "wildfire",
            "storm",
            "earthquake",
            "subsidence",
            "heatwave",
        ]),
    ),
    ("heat_forecast", Detail::None),
    ("national_budget", Detail::None),
    ("policy_introduced", Detail::None),
    ("policy_enacted", Detail::Words(&["passed", "over_veto"])),
    ("policy_failed", Detail::Words(&["voted_down", "vetoed"])),
    ("policy_expired", Detail::None),
    ("policy_withdrawn", Detail::None),
    ("claim_scored", Detail::None),
    ("campaign_opened", Detail::None),
    ("polls_published", Detail::None),
    ("race_decided", Detail::Words(&["won", "lost", "npc"])),
    ("recount", Detail::Open),
    ("election_held", Detail::None),
    ("player_deselected", Detail::None),
    ("nomination_refused", Detail::Open),
    ("decision_opened", Detail::Open),
    ("decision_resolved", Detail::Open),
    ("decision_lapsed", Detail::Open),
    ("chapter_began", Detail::Open),
    ("storyline_stage", Detail::Open),
    ("story_development", Detail::None),
    ("track_warning", Detail::Open),
    ("director_intervention", Detail::Open),
    ("fact_discoverable", Detail::None),
    ("scandal_broke", Detail::Open),
    ("case_opened", Detail::None),
    (
        "case_developed",
        Detail::Words(&[
            "investigation",
            "charged",
            "adjourned",
            "dropped",
            "acquitted",
            "convicted",
        ]),
    ),
    ("player_imprisoned", Detail::None),
    ("player_released", Detail::None),
    ("career_ended", Detail::Open),
    ("rumour_spread", Detail::None),
    ("rumour_corrected", Detail::None),
    ("broker_changed", Detail::None),
    ("broker_dealt", Detail::Open),
    ("broker_funded_rival", Detail::None),
    (
        "player_deed",
        Detail::Words(&[
            "vote",
            "statement",
            "town_hall",
            "canvass",
            "arrive",
            "talk",
            "introduce",
            "casework",
            "leak",
            "investigate",
            "tip_press",
        ]),
    ),
    ("ask_offered", Detail::Open),
    ("ask_accepted", Detail::Open),
    (
        "ask_resolved",
        Detail::Words(&["kept", "broken", "declined", "void"]),
    ),
    ("rules_updated", Detail::None),
    ("proposal_opened", Detail::Open),
    ("proposal_lapsed", Detail::Open),
    ("arc_raised", Detail::Open),
    ("arc_stage", Detail::Open),
    ("arc_beat", Detail::Open),
    ("arc_ended", Detail::Open),
    ("arc_exchange", Detail::Open),
    (
        "arc_exchange_ended",
        Detail::Words(&["won", "split", "lost", "absent"]),
    ),
    (
        "fault",
        Detail::Words(&["opened", "expedited", "repairing", "delayed", "fixed"]),
    ),
    (
        "works",
        Detail::Words(&[
            "approved",
            "began",
            "stalled",
            "resumed",
            "opened",
            "abandoned",
        ]),
    ),
    ("fiscal", Detail::Open),
    ("rival_changed", Detail::None),
    // A challenge to the party's holder (owner, 2026-12-16): the player's side.
    ("primary_held", Detail::Words(&["won", "lost"])),
];

/// The detail rule of an event kind (`None`: no such kind).
pub fn event_kind(key: &str) -> Option<Detail> {
    EVENT_KINDS.iter().find(|(k, _)| *k == key).map(|(_, d)| *d)
}

/// The player's acts, as `event_by` names them (the spine's `PlayerAct`,
/// snake case). Append-only; a `mandate-sim` test checks it.
pub const PLAYER_ACTS: &[&str] = &[
    "start",
    "vote",
    "file",
    "draft",
    "amend",
    "introduce",
    "withdraw",
    "move",
    "meet",
    "answer",
    "let_pass",
    "talk",
    "respond_ask",
    "promise",
    "lobby",
    "trade_favor",
    "town_hall",
    "press",
    "canvass",
    "fundraise",
    "rest",
    "advertise",
    "take_bribe",
    "dip_funds",
    "leak_file",
    "visit",
    "casework",
    "exchange",
    "investigate",
    "tip_press",
];

/// Shape and reference rules the schema cannot express: steps and roles,
/// bindings of the right kind, conditions that read the event, the keys.
pub fn validate(b: &ContentBundle, issues: &mut Vec<Issue>) {
    let en = fluent_keys(&b.locale_text("en"));
    for (i, p) in b.sift_patterns.iter().enumerate() {
        let id = p.id.as_str();
        let mut errs: Vec<String> = Vec::new();
        if !valid_key(id) || !id.starts_with("sift.") {
            errs.push("a sifting pattern id must be a key starting with `sift.`".into());
        }
        if b.sift_patterns[..i].iter().any(|x| x.id == p.id) {
            errs.push("duplicate sifting pattern id".into());
        }
        for (j, r) in p.roles.iter().enumerate() {
            if r.id == PLAYER_ROLE {
                errs.push("`player` is bound always; it is not declared".into());
            } else if !valid_key(&r.id) || r.id.contains('.') {
                errs.push(format!("role id `{}` must be a plain key", r.id));
            }
            if p.roles[..j].iter().any(|x| x.id == r.id) {
                errs.push(format!("duplicate role `{}`", r.id));
            }
        }
        if p.steps.is_empty() || p.steps.len() > MAX_STEPS {
            errs.push(format!("a pattern has 1 to {MAX_STEPS} steps"));
        }
        let mut bound: Vec<String> = Vec::new();
        let mut binds =
            |what: String, bind: &BTreeMap<String, EventFacet>, errs: &mut Vec<String>| {
                for (role, facet) in bind {
                    match p.role_kind(role) {
                    None => errs.push(format!("{what} binds unknown role `{role}`")),
                    Some(k) if k != facet.kind() => errs.push(format!(
                        "{what} binds `{role}` (a {k:?}) to an event's {facet:?}, which is a {:?}",
                        facet.kind()
                    )),
                    Some(_) => {}
                }
                    bound.push(role.clone());
                }
            };
        for (j, s) in p.steps.iter().enumerate() {
            if s.test.is_empty() {
                errs.push(format!("step {j} needs a test"));
            }
            if j == 0 && (s.within != 1 || s.via.is_some()) {
                errs.push(
                    "the first step has no `within` or `via`: nothing comes before it".into(),
                );
            }
            if !(1..=MAX_WITHIN).contains(&s.within) {
                errs.push(format!("step {j}: `within` is 1 to {MAX_WITHIN} links"));
            }
            binds(format!("step {j}"), &s.bind, &mut errs);
        }
        for (j, x) in p.beside.iter().enumerate() {
            if x.test.is_empty() {
                errs.push(format!("beside {j} needs a test"));
            }
            if x.after.is_some_and(|a| a as usize >= p.steps.len()) {
                errs.push(format!("beside {j}: `after` names no step"));
            }
            match (x.within_days, x.within_terms) {
                (Some(d), None) if (1..=7300).contains(&d) => {}
                (None, Some(t)) if (1..=3).contains(&t) => {}
                (Some(_), Some(_)) | (None, None) => errs.push(format!(
                    "beside {j} needs one window: `within_days` or `within_terms`"
                )),
                _ => errs.push(format!(
                    "beside {j}: `within_days` is 1 to 7300, `within_terms` 1 to 3"
                )),
            }
            if x.bind.is_empty() {
                errs.push(format!(
                    "beside {j} binds no role: only a role it shares joins it to the chain"
                ));
            }
            binds(format!("beside {j}"), &x.bind, &mut errs);
        }
        for r in &p.roles {
            if !bound.contains(&r.id) {
                errs.push(format!("role `{}` is never bound", r.id));
            }
        }
        if let Some(press) = &p.press {
            if p.role_kind(&press.about) != Some(SiftRoleKind::Person) {
                errs.push(format!(
                    "press: `about` must be a person role, not `{}`",
                    press.about
                ));
            }
            if !(press.score.is_finite() && (0.0..=10.0).contains(&press.score)) {
                errs.push("press: `score` is 0 to 10".into());
            }
            if !(1..=365).contains(&press.within_days) {
                errs.push("press: `within_days` is 1 to 365".into());
            }
            for k in [p.headline_key(), p.story_key()] {
                if !en.contains(&k) {
                    errs.push(format!("missing Fluent key `{k}` in locale en"));
                }
            }
        }
        if let Some(talk) = &p.talk {
            if talk.tellers.is_empty() {
                errs.push("talk: name the roles who may tell it".into());
            }
            for t in &talk.tellers {
                if t == PLAYER_ROLE || p.role_kind(t) != Some(SiftRoleKind::Person) {
                    errs.push(format!(
                        "talk: teller `{t}` must be a person role (not the player)"
                    ));
                }
            }
            if !en.contains(&p.talk_key()) {
                errs.push(format!(
                    "missing Fluent key `{}` in locale en",
                    p.talk_key()
                ));
            }
        }
        for e in errs {
            issues.push(Issue::error(id, &e));
        }
        let mut slots: Vec<&str> = vec![PLAYER_ROLE];
        slots.extend(p.roles.iter().map(|r| r.id.as_str()));
        let site = Site::new(id, ConditionUse::Sift, &slots);
        for s in &p.steps {
            crate::condition::check_all(b, &site, &s.test, issues);
        }
        for x in &p.beside {
            crate::condition::check_all(b, &site, &x.test, issues);
        }
    }
}
