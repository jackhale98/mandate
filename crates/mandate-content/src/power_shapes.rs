//! Power shapes (DEC-117, `POWER_SHAPES.md` §3): how power is held in a
//! town, as data. Each town draws one shape from those whose `when` holds
//! (the one condition language, DEC-098), by `weight`, with a keyed draw on
//! the town and its generation (DEC-041); it keeps it until its `when`
//! stops holding or its holders cannot be found. The shape says who holds
//! the pull (`holders`), how hard they lean on votes (`vote_scale`),
//! whether there is anything hidden to expose (`exposable`), and how people
//! who are wrong about it are wrong (`errors`, FALLIBLE_ANSWERS §3).
//!
//! Nothing here names an office or a body: the visible power is the
//! jurisdiction's executive from the constitution.

use crate::bundle::ContentBundle;
use crate::condition::{Condition, ConditionUse, Site};
use crate::types::ContentKey;
use crate::validate::{Issue, valid_key};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

fn one() -> f64 {
    1.0
}

fn yes() -> bool {
    true
}

/// One way power can be held in a town.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PowerShapeDef {
    /// `shape.<name>`.
    pub id: ContentKey,
    /// Fluent key of its name.
    pub name_key: String,
    /// The draw weight among the shapes whose `when` holds (> 0).
    pub weight: f64,
    /// When a town can have this shape (the one condition language; a
    /// town's situation, inside the simulation). Empty: always.
    #[serde(default)]
    pub when: Vec<Condition>,
    /// Who holds the pull.
    pub holders: HoldersDef,
    /// The holders' pull on a vote, × the broker's `vote_pull` (1: as a
    /// patron leans; 0: no pull on votes).
    #[serde(default = "one")]
    pub vote_scale: f64,
    /// Whether exposing a holder through the press can stand up (`false`:
    /// nothing is hidden, so the story has no legs).
    #[serde(default = "yes")]
    pub exposable: bool,
    /// The order a wrong answer about who runs the town names someone in
    /// (FALLIBLE_ANSWERS §3): the first that applies to the speaker and is
    /// not the truth.
    #[serde(default)]
    pub errors: Vec<ErrorDef>,
}

/// Who holds a shape's pull.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[schemars(tag = "type", !remote)]
pub enum HoldersDef {
    /// One person behind the scenes: the organisation leader with the most
    /// weight and stake, or the most senior officeholder (today's broker).
    Broker,
    /// The holder of the jurisdiction's executive office (the constitution's).
    Executive,
    /// The leaders of the two organisations with the largest stakes, of
    /// different occupations: the stronger first.
    Camps,
    /// The family name with the most people in posts or leading
    /// organisations: its members there, the most senior first (the head).
    Family,
    /// The owner of the town's paper: a leader of one of these occupations
    /// (the most influential).
    OutletOwner { occupations: Vec<ContentKey> },
    /// Nobody: a fractured body.
    Nobody,
}
mandate_core::internally_tagged!(HoldersDef, "type");

impl HoldersDef {
    pub fn key(&self) -> &'static str {
        match self {
            HoldersDef::Broker => "broker",
            HoldersDef::Executive => "executive",
            HoldersDef::Camps => "camps",
            HoldersDef::Family => "family",
            HoldersDef::OutletOwner { .. } => "outlet_owner",
            HoldersDef::Nobody => "nobody",
        }
    }
}

/// Whom a wrong answer names (FALLIBLE_ANSWERS §3, POWER_SHAPES §2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[schemars(tag = "type", !remote)]
pub enum ErrorDef {
    /// Their own boss: the leader of the place they work at.
    Boss,
    /// The person in town they think least of, below
    /// `talk_params.fallible.resent_below`.
    Resented,
    /// The holder of the jurisdiction's executive office.
    VisiblePower,
    /// Two camps: the other camp's leader (for someone on one side).
    RivalCamp,
    /// A family: the relative in a post they deal with, not the head.
    Relative,
    /// Someone in town of one of these occupations (the paper's editor).
    Occupation { occupations: Vec<ContentKey> },
    /// That nobody runs anything.
    Nobody,
}
mandate_core::internally_tagged!(ErrorDef, "type");

impl ErrorDef {
    pub fn key(&self) -> &'static str {
        match self {
            ErrorDef::Boss => "boss",
            ErrorDef::Resented => "resented",
            ErrorDef::VisiblePower => "visible_power",
            ErrorDef::RivalCamp => "rival_camp",
            ErrorDef::Relative => "relative",
            ErrorDef::Occupation { .. } => "occupation",
            ErrorDef::Nobody => "nobody",
        }
    }
}

/// Every shape: ids `shape.<name>`, a positive weight, known occupations,
/// a name key with an English entry, and its `when` allowed in a town's
/// situation inside the simulation. At least one shape holds always (an
/// empty `when`), so every town has one.
pub fn validate(b: &ContentBundle, issues: &mut Vec<Issue>) {
    if b.power_shapes.is_empty() {
        return;
    }
    if !b.power_shapes.iter().any(|s| s.when.is_empty()) {
        issues.push(Issue::error(
            "power_shapes",
            "at least one shape has no `when`, so every town has a shape",
        ));
    }
    for s in &b.power_shapes {
        let id = s.id.as_str();
        if !valid_key(id) || !id.starts_with("shape.") {
            issues.push(Issue::error(id, "shape ids look like `shape.name`"));
        }
        if !(s.weight.is_finite() && s.weight > 0.0) {
            issues.push(Issue::error(id, "a shape's weight is above 0"));
        }
        if !(s.vote_scale.is_finite() && (0.0..=2.0).contains(&s.vote_scale)) {
            issues.push(Issue::error(id, "vote_scale is within [0, 2]"));
        }
        let occs: Vec<&ContentKey> = match &s.holders {
            HoldersDef::OutletOwner { occupations } => occupations.iter().collect(),
            _ => Vec::new(),
        };
        let err_occs = s.errors.iter().flat_map(|e| match e {
            ErrorDef::Occupation { occupations } => occupations.iter().collect(),
            _ => Vec::new(),
        });
        for o in occs.into_iter().chain(err_occs) {
            if b.occupation(o).is_none() {
                issues.push(Issue::error(id, &format!("unknown occupation `{o}`")));
            }
        }
        crate::condition::check_all(
            b,
            &Site::new(id, ConditionUse::PowerShape, &[]),
            &s.when,
            issues,
        );
    }
}
