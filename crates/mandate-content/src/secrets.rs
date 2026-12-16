//! Secrets (E9; `docs/design/research/ENGAGEMENT.md` §5) and the one
//! fact-kinds registry (DEC-098 §4).
//!
//! **Fact kinds** (`fact_kinds.jsonc`, `kind: "fact_kinds"`): every kind of
//! thing done out of sight that can become a scandal or a secret, with its
//! Fluent name and, for a misdeed, its severity (a private matter has none).
//! Whatever leaves a hidden fact (the shady acts and NPC acts in
//! `media.jsonc`, a dilemma's or an arc's `hidden` effect, a secret kind)
//! names a registered kind: validation enforces it, and the views word a
//! fact by its kind's `name_key` ([`ContentBundle::fact_key`]). Mods add
//! misdeeds as data.
//!
//! **Secrets** (`secrets.jsonc`, `kind: "secrets"`): a secret is a hidden
//! fact about someone in the player's focus that the player can find out.
//! Each kind says what it is (`fact`), how it comes to be (`seed`: adopted
//! from hidden facts other systems leave, or seeded from live state: a
//! holder of a post in debt, a works on short time whose owner has a plan),
//! who knows it (`knows`, for conversations) and where it leads (`leads`:
//! every find leads somewhere, after Outer Wilds; at least one, enforced).
//! Kinds cast by post and by place, never by an office's word (DEC-098).

use crate::bundle::ContentBundle;
use crate::condition::PlantState;
use crate::knowledge::Level;
use crate::media::Gravity;
use crate::validate::{Issue, fluent_keys, valid_key};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A kind of fact done out of sight (`fact_kinds.jsonc`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FactKindDef {
    /// The kind, lower-case with `_` (`bribe`, `planned_closure`): what a
    /// hidden fact's `kind` holds.
    pub id: String,
    /// Fluent: the fact as a noun phrase (`fact-*`).
    pub name_key: String,
    /// How grave it is when it is a misdeed. None: a private matter, with
    /// no legal path (it can still be news).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<Gravity>,
}

/// The secrets block (`secrets.jsonc`): the rules and the kinds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretsDef {
    /// At most this many secrets not yet out per jurisdiction: seeding
    /// stops there.
    pub max_live_per_jurisdiction: u32,
    /// A seeded secret's evidence window, in days from the day it is
    /// seeded: when it can come out (the director times it inside).
    pub window_days: [u32; 2],
    /// The evidence a seeded secret leaves (0..1): what the media's odds
    /// of finding it read, as an act's does.
    pub evidence: f64,
    /// Digging into a secret (`Action::Investigate`).
    pub dig: DigParams,
    /// What someone who knows tells the player who asks.
    pub tell: TellParams,
    /// The chance the subject learns who tipped off the press (rolled as
    /// shown; they remember it, `exposed_me`).
    pub source_exposed: f64,
    /// The kinds, in order.
    pub kinds: Vec<SecretKindDef>,
}

impl Default for SecretsDef {
    fn default() -> Self {
        SecretsDef {
            max_live_per_jurisdiction: 0,
            window_days: [90, 365],
            evidence: 0.0,
            dig: DigParams {
                base: 0.0,
                intrigue: 0.0,
                known: 0.0,
                max: 0.0,
            },
            tell: TellParams {
                known_opinion: 0.0,
                detailed_trust: 1.0,
                gossip: 0.0,
            },
            source_exposed: 0.0,
            kinds: Vec::new(),
        }
    }
}

impl SecretsDef {
    pub fn kind(&self, id: &str) -> Option<&SecretKindDef> {
        self.kinds.iter().find(|k| k.id == id)
    }

    /// The kind that adopts hidden facts of `fact`, if one does.
    pub fn adopting(&self, fact: &str) -> Option<&SecretKindDef> {
        self.kinds.iter().find(|k| match &k.seed {
            SecretSeed::Adopt { facts } => facts.iter().any(|f| f == fact),
            _ => false,
        })
    }
}

/// Digging into a secret: the chance is `base + intrigue × the player's
/// intrigue (0..1) + known` (when it is held at `known` already), at most
/// `max`. Shown before it is rolled (DEC-073).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DigParams {
    pub base: f64,
    pub intrigue: f64,
    pub known: f64,
    pub max: f64,
}

/// How far someone who knows a secret goes with the player: cool or
/// neutral, a rumour (`heard`); warm (their opinion of the player at least
/// `known_opinion`), what they know up to `known`; trusting (trust at least
/// `detailed_trust`), all they know. Never past the kind's `knows` level.
///
/// Someone with no secret to tell may still pass on gossip about a person
/// they know (DEC-091, amended 2026-12-16: "gossip pays sometimes"), with
/// the chance `gossip`: a keyed draw on them and the week, so asking again
/// that week hears the same.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TellParams {
    pub known_opinion: f64,
    pub detailed_trust: f64,
    /// The chance someone with no secret to tell passes on what they
    /// believe of a person they know (0..1; 0, the default, never).
    #[serde(default)]
    pub gossip: f64,
}

/// A kind of secret.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretKindDef {
    /// `secret.<name>`.
    pub id: String,
    /// The fact kind it is (`fact_kinds.jsonc`).
    pub fact: String,
    /// Fluent (`secret-*`): the notebook's line, with the cast's names
    /// (`subject`, and each other role) as arguments; what is known of it
    /// at `known` and at `detailed` is `<name_key>-known` and
    /// `<name_key>-detailed`, with the same arguments.
    pub name_key: String,
    pub seed: SecretSeed,
    /// Who knows it, for conversations.
    #[serde(default)]
    pub knows: Vec<SecretKnows>,
    /// Where it leads: whom to ask, where to dig. At least one.
    pub leads: Vec<SecretLead>,
}

/// How secrets of a kind come to be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SecretSeed {
    /// Hidden facts of these kinds, whoever leaves them (an NPC's own act,
    /// a dilemma's option, an arc), are this secret. Casts `subject`.
    Adopt { facts: Vec<String> },
    /// Monthly, a holder of a post in the focus (by `officials_at`, never
    /// an office's word) with integrity at most `max_integrity` and
    /// ambition at least `min_ambition` is in debt, with chance `chance`
    /// (keyed per person and month). Casts `subject` and `creditor` (a
    /// Named person of one of `creditors`' occupations in the town).
    Holder {
        max_integrity: f64,
        min_ambition: f64,
        chance: f64,
        creditors: Vec<String>,
    },
    /// A works of the focus in one of `status`: whoever runs it (one of
    /// `managers`' occupations working there) has a plan for it. Casts
    /// `subject` and, where one works there, `steward` (one of
    /// `stewards`'). Out once the works is no longer in that state.
    Plant {
        status: Vec<PlantState>,
        managers: Vec<String>,
        #[serde(default)]
        stewards: Vec<String>,
    },
}

impl SecretSeed {
    /// The roles a seed casts (`subject` always).
    pub fn roles(&self) -> &'static [&'static str] {
        match self {
            SecretSeed::Adopt { .. } => &["subject"],
            SecretSeed::Holder { .. } => &["subject", "creditor"],
            SecretSeed::Plant { .. } => &["subject", "steward"],
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            SecretSeed::Adopt { .. } => "adopt",
            SecretSeed::Holder { .. } => "holder",
            SecretSeed::Plant { .. } => "plant",
        }
    }
}

/// Who knows a secret, and up to what level.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SecretKnows {
    /// The person cast in `role`, up to `level`; with `workplace`, also
    /// everyone whose own place is where they work, who have `heard`.
    Role {
        role: String,
        level: Level,
        #[serde(default)]
        workplace: bool,
    },
    /// The Named people of the town with one of these occupations (the
    /// diner's owner hears everything), up to `level`.
    Occupation {
        occupations: Vec<String>,
        level: Level,
    },
}

impl SecretKnows {
    pub fn level(&self) -> Level {
        match self {
            SecretKnows::Role { level, .. } | SecretKnows::Occupation { level, .. } => *level,
        }
    }
}

/// Where a secret leads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SecretLead {
    /// Ask the person cast in `role`.
    Person { role: String },
    /// Dig at a place of this kind in the town (a place kind's `key`; it
    /// offers `investigate`).
    Place { kind: String },
}

impl ContentBundle {
    /// The registered fact kind.
    pub fn fact_kind(&self, id: &str) -> Option<&FactKindDef> {
        self.fact_kinds.iter().find(|k| k.id == id)
    }

    /// A fact kind's Fluent name: the registry's, else `fact-<kind>` with
    /// `-` for `_` (an unregistered kind fails validation).
    pub fn fact_key(&self, kind: &str) -> String {
        self.fact_kind(kind)
            .map(|k| k.name_key.clone())
            .unwrap_or_else(|| format!("fact-{}", kind.replace('_', "-")))
    }
}

fn kind_ok(k: &str) -> bool {
    !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c == '_')
}

/// The fact-kinds registry and the secret kinds.
pub(crate) fn validate(b: &ContentBundle, issues: &mut Vec<Issue>) {
    let en = fluent_keys(&b.locale_text("en"));
    let mut err = |owner: &str, m: String| issues.push(Issue::error(owner, &m));
    for (i, k) in b.fact_kinds.iter().enumerate() {
        if !kind_ok(&k.id) {
            err(
                "fact_kinds",
                format!("fact kind `{}` is lower-case letters and `_`", k.id),
            );
        }
        if b.fact_kinds[..i].iter().any(|x| x.id == k.id) {
            err(
                "fact_kinds",
                format!("fact kind `{}` is registered twice", k.id),
            );
        }
        if !k.name_key.starts_with("fact-") {
            err(
                "fact_kinds",
                format!("`{}`: a fact's name is a `fact-*` key", k.id),
            );
        }
        if !en.contains(k.name_key.as_str()) {
            err(
                "fact_kinds",
                format!("missing Fluent key `{}` in locale en", k.name_key),
            );
        }
    }
    // Every kind of fact content leaves names a registered kind.
    for k in crate::media::hidden_kinds(b) {
        if b.fact_kind(&k).is_none() {
            err(
                "fact_kinds",
                format!("hidden fact kind `{k}` is not registered in fact_kinds"),
            );
        }
    }
    let s = &b.secrets;
    let pct = |x: f64| (0.0..=1.0).contains(&x);
    if s.window_days[0] == 0 || s.window_days[1] < s.window_days[0] || s.window_days[1] > 3650 {
        err("secrets", "window_days is [first, last] in 1..=3650".into());
    }
    if !(pct(s.dig.base) && pct(s.dig.intrigue) && pct(s.dig.known) && pct(s.dig.max)) {
        err(
            "secrets",
            "dig: base, intrigue, known and max are in [0, 1]".into(),
        );
    }
    if !pct(s.source_exposed)
        || !pct(s.tell.detailed_trust)
        || !pct(s.tell.gossip)
        || !pct(s.evidence)
    {
        err(
            "secrets",
            "source_exposed, evidence, tell.detailed_trust and tell.gossip are in [0, 1]".into(),
        );
    }
    if !(-100.0..=100.0).contains(&s.tell.known_opinion) {
        err("secrets", "tell.known_opinion is in [-100, 100]".into());
    }
    let occupations: Vec<&str> = b.occupations.iter().map(|o| o.id.as_str()).collect();
    for (i, k) in s.kinds.iter().enumerate() {
        let owner = k.id.as_str();
        if !valid_key(owner) || !owner.starts_with("secret.") {
            err(owner, "a secret kind's id is `secret.<name>`".into());
        }
        if s.kinds[..i].iter().any(|x| x.id == k.id) {
            err(owner, "a secret kind is defined twice".into());
        }
        if b.fact_kind(&k.fact).is_none() {
            err(
                owner,
                format!("fact `{}` is not a registered fact kind", k.fact),
            );
        }
        if !k.name_key.starts_with("secret-") {
            err(owner, "a secret's line is a `secret-*` key".into());
        }
        for key in [
            k.name_key.clone(),
            format!("{}-known", k.name_key),
            format!("{}-detailed", k.name_key),
        ] {
            if !en.contains(key.as_str()) {
                err(owner, format!("missing Fluent key `{key}` in locale en"));
            }
        }
        // Every find leads somewhere (ENGAGEMENT §5.2).
        if k.leads.is_empty() {
            err(
                owner,
                "a secret kind leads somewhere: give it at least one lead".into(),
            );
        }
        let roles = k.seed.roles();
        let role_ok = |r: &str| roles.contains(&r);
        for l in &k.leads {
            match l {
                SecretLead::Person { role } if !role_ok(role) => err(
                    owner,
                    format!("lead: a `{}` seed casts no `{role}`", k.seed.key()),
                ),
                SecretLead::Place { kind } => match b.places.iter().find(|p| &p.key == kind) {
                    None => err(owner, format!("lead: no place kind `{kind}`")),
                    Some(p) if !p.actions.iter().any(|a| a == "investigate") => err(
                        owner,
                        format!("lead: `{kind}` offers no `investigate` (nobody could dig there)"),
                    ),
                    _ => {}
                },
                _ => {}
            }
        }
        let occ = |list: &[String], what: &str, issues: &mut dyn FnMut(String)| {
            for o in list {
                if !occupations.contains(&o.as_str()) {
                    issues(format!("{what}: no occupation `{o}`"));
                }
            }
        };
        let mut bad: Vec<String> = Vec::new();
        for w in &k.knows {
            match w {
                SecretKnows::Role { role, .. } if !role_ok(role) => bad.push(format!(
                    "knows: a `{}` seed casts no `{role}`",
                    k.seed.key()
                )),
                SecretKnows::Occupation { occupations: o, .. } => {
                    if o.is_empty() {
                        bad.push("knows: name the occupations".into());
                    }
                    occ(o, "knows", &mut |m| bad.push(m));
                }
                _ => {}
            }
            if w.level() == Level::Unknown {
                bad.push("knows: a level above `unknown`".into());
            }
        }
        match &k.seed {
            SecretSeed::Adopt { facts } => {
                if facts.is_empty() {
                    bad.push("adopt: name at least one fact kind".into());
                }
                for f in facts {
                    if b.fact_kind(f).is_none() {
                        bad.push(format!("adopt: `{f}` is not a registered fact kind"));
                    }
                    if s.kinds[..i].iter().any(|x| match &x.seed {
                        SecretSeed::Adopt { facts } => facts.contains(f),
                        _ => false,
                    }) {
                        bad.push(format!("adopt: `{f}` is adopted by another kind"));
                    }
                }
            }
            SecretSeed::Holder {
                max_integrity,
                min_ambition,
                chance,
                creditors,
            } => {
                if !(pct(*max_integrity) && pct(*min_ambition) && pct(*chance)) {
                    bad.push("holder: max_integrity, min_ambition and chance in [0, 1]".into());
                }
                if creditors.is_empty() {
                    bad.push("holder: name the creditors' occupations".into());
                }
                occ(creditors, "holder.creditors", &mut |m| bad.push(m));
            }
            SecretSeed::Plant {
                status,
                managers,
                stewards,
            } => {
                if status.is_empty() || status.contains(&PlantState::Closed) {
                    bad.push("plant: a status a works can be in while it has a plan".into());
                }
                if managers.is_empty() {
                    bad.push("plant: name the managers' occupations".into());
                }
                occ(managers, "plant.managers", &mut |m| bad.push(m));
                occ(stewards, "plant.stewards", &mut |m| bad.push(m));
            }
        }
        for m in bad {
            err(owner, m);
        }
    }
}

/// Fluent keys the registries name, by owner.
pub fn fluent_refs(b: &ContentBundle) -> Vec<(&str, &str)> {
    b.fact_kinds
        .iter()
        .map(|k| ("fact_kinds", k.name_key.as_str()))
        .chain(
            b.secrets
                .kinds
                .iter()
                .map(|k| (k.id.as_str(), k.name_key.as_str())),
        )
        .collect()
}
