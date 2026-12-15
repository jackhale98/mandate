//! The knowledge ledger (DEC-091; M6_ENGINE_CONTRACTS §1): what the player
//! knows of each subject (a town's or a neighbourhood's worries, the power
//! broker, a person, a proposal, a hidden place), when and how each level was
//! reached, dated readings of numbers, and leads.
//!
//! It is player-domain state. The only writers are the methods of
//! [`KnowledgeLedger`]: the player's own commands call them directly, other
//! systems post `Effect::Learn`, `Effect::Read` and `Effect::Lead`, which
//! [`apply_effect`] applies (OVERVIEW §4.3). Views and bots read it through
//! [`knows`] and [`Knowing`], never the ledger itself, so the lab switch and
//! player-less runs read as omniscient.
//!
//! The ledger draws no randomness: every write is a function of commands and
//! state (DEC-041). In K1 nothing reads it for outcomes yet.

use crate::characters::CharacterId;
use crate::narrative::DecisionId;
use crate::places::Location;
use crate::policy::PolicyInstanceId;
use crate::politics::PartyId;
use crate::state::State;
use crate::world::{ConstituencyId, MunicipalityId, NeighborhoodId, PlaceId};
use mandate_content::knowledge::{GrantDef, GrantSubject};
use mandate_content::{ContentBundle, ContentKey, TierKey};
use mandate_core::StableSort;
use mandate_core::{SimDate, define_id};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub use mandate_content::knowledge::Level;

define_id!(
    /// An open policy-family proposal (DEC-092). Declared here until the
    /// policy domain's families (F2b) own it; the serialized form (a plain
    /// `u32`) does not change when it moves.
    FamilyInstanceId
);

/// Something the player can know. Ordered (a `BTreeMap` key, DEC-041); typed ids.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    TownConcerns {
        town: MunicipalityId,
    },
    HoodConcerns {
        hood: NeighborhoodId,
    },
    Broker {
        town: MunicipalityId,
    },
    Person {
        person: CharacterId,
    },
    RivalPlans {
        town: MunicipalityId,
    },
    PolicySupport {
        town: MunicipalityId,
        policy: PolicyRef,
    },
    Proposal {
        proposal: FamilyInstanceId,
    },
    /// Transitional (until the M5d situational templates become families).
    Situational {
        town: MunicipalityId,
        template: ContentKey,
    },
    Place {
        place: PlaceId,
    },
    Layer {
        layer: ContentKey,
        town: MunicipalityId,
    },
    /// A hidden fact (DEC-034). Raw `u32` until hidden facts get a typed id.
    Secret {
        hidden: u32,
    },
    /// How an industry (a sector id) is doing in a town's economy: taking
    /// people on, steady, or letting them go (places with purpose, PL1).
    Sector {
        town: MunicipalityId,
        sector: ContentKey,
    },
    /// Pollution and hazards at a place (a works, a farm).
    Site {
        place: PlaceId,
    },
    /// The real need a place's service meets (DEC-092 §2.22): its
    /// neighbourhood's felt level of the concerns it addresses.
    Service {
        place: PlaceId,
    },
    /// What a bill of a policy would do in a jurisdiction (DEC-111 §4): the
    /// sizes of its estimate. The papers circulated to the body's members
    /// give `known` (read by the views from the posts the player holds);
    /// the claims made on a bill tabled there, `heard`; the statistician's
    /// note, read at a place with `town_data_detailed`, `detailed` (dated,
    /// kept in the notebook). The cost, who pays, when and the direction of
    /// every effect are never gated (DEC-091).
    BillImpact {
        at: crate::world::Jurisdiction,
        policy: PolicyRef,
    },
}
mandate_core::internally_tagged!(Subject, "type");

impl Subject {
    /// Snake-case type key (Fluent suffixes: `notebook-<key>`).
    pub fn key(&self) -> &'static str {
        match self {
            Subject::TownConcerns { .. } => "town_concerns",
            Subject::HoodConcerns { .. } => "hood_concerns",
            Subject::Broker { .. } => "broker",
            Subject::Person { .. } => "person",
            Subject::RivalPlans { .. } => "rival_plans",
            Subject::PolicySupport { .. } => "policy_support",
            Subject::Proposal { .. } => "proposal",
            Subject::Situational { .. } => "situational",
            Subject::Place { .. } => "place",
            Subject::Layer { .. } => "layer",
            Subject::Secret { .. } => "secret",
            Subject::Sector { .. } => "sector",
            Subject::Site { .. } => "site",
            Subject::Service { .. } => "service",
            Subject::BillImpact { .. } => "bill_impact",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum PolicyRef {
    Template { template: ContentKey },
    Proposal { proposal: FamilyInstanceId },
}
mandate_core::internally_tagged!(PolicyRef, "type");

/// How something was learned. Facts only: the UI words it (`learned-<type>`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Start {
        profile: ContentKey,
    },
    LocalOption,
    Primer {
        party: Option<PartyId>,
    },
    Migrated,
    Visit {
        place: PlaceId,
    },
    Overheard {
        place: PlaceId,
        line: ContentKey,
    },
    /// A player action (`canvass`, `lobby`, `town_hall`, …), where it was done.
    Action {
        action: String,
        place: Option<PlaceId>,
    },
    Met {
        person: CharacterId,
    },
    Service {
        place: PlaceId,
        service: String,
    },
    Story {
        story: u32,
    },
    Decision {
        decision: DecisionId,
    },
    Council {
        policy: PolicyInstanceId,
    },
    Sponsor {
        proposal: FamilyInstanceId,
        person: CharacterId,
    },
    /// A conversation (DEC-093).
    Talk {
        person: CharacterId,
        topic: ContentKey,
    },
    /// A policy family's proposal came onto the table (DEC-092): in the
    /// paper when public, and its lead.
    Proposal {
        proposal: FamilyInstanceId,
    },
    Lab,
    /// What brought the player to the opening they chose (E9: the frame's
    /// secret, DEC-101 §2).
    Frame {
        template: ContentKey,
    },
}
mandate_core::internally_tagged!(Source, "type");

impl Source {
    /// Snake-case type key (Fluent suffixes: `learned-<key>`).
    pub fn key(&self) -> &'static str {
        match self {
            Source::Start { .. } => "start",
            Source::LocalOption => "local_option",
            Source::Primer { .. } => "primer",
            Source::Migrated => "migrated",
            Source::Visit { .. } => "visit",
            Source::Overheard { .. } => "overheard",
            Source::Action { .. } => "action",
            Source::Met { .. } => "met",
            Source::Service { .. } => "service",
            Source::Story { .. } => "story",
            Source::Decision { .. } => "decision",
            Source::Council { .. } => "council",
            Source::Sponsor { .. } => "sponsor",
            Source::Talk { .. } => "talk",
            Source::Proposal { .. } => "proposal",
            Source::Lab => "lab",
            Source::Frame { .. } => "frame",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Learned {
    pub level: Level,
    pub on: SimDate,
    pub source: Source,
}

/// A dated reading of a numeric subject: values quantised to per mille, by
/// key (a concern id, `low`/`middle`/`high`, a neighbourhood id as a string).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub on: SimDate,
    pub source: Source,
    pub values: Vec<(String, i32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// How much was heard (heard of a name, told plainly, told the detail).
    /// On a subject people can be wrong about it does not imply the answer
    /// is true: the claims say what was heard (FALLIBLE_ANSWERS §6.2).
    pub level: Level,
    /// The first time each level was reached, lowest first (at most three).
    pub learned: Vec<Learned>,
    /// The latest reading, for numeric subjects at `detailed`.
    pub reading: Option<Reading>,
    /// The level the player has seen in the notebook (K5): levels reached
    /// above it are new. Left out of the save while `unknown`.
    #[serde(default, skip_serializing_if = "is_unknown")]
    pub seen: Level,
    /// What the player has been told on a subject people can be wrong
    /// about (who runs things, the rival's plans, gossip about a person),
    /// each with its sources (FALLIBLE_ANSWERS §6.1). Left out of the save
    /// while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<Claim>,
}

// --- Claims (FALLIBLE_ANSWERS §4, §6; DEC-091 amended) ----------------------------

/// What a claim says. Ordered, so a claim's value can be compared.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum ClaimValue {
    /// Who runs things: this person (a patron, a camp's leader, a family's
    /// member, the paper's owner, the visible power).
    Person { person: CharacterId },
    /// Who runs things: nobody does.
    Nobody,
    /// The rival's plans: they will stand for this post.
    Stands { post: crate::politics::Post },
    /// The rival's plans: they will not stand.
    NotStanding,
    /// Gossip about a person: one fact about them.
    Gossip { fact: GossipFact },
}
mandate_core::internally_tagged!(ClaimValue, "type");

impl ClaimValue {
    /// Snake-case type key (Fluent suffixes: `claim-<key>`).
    pub fn key(&self) -> &'static str {
        match self {
            ClaimValue::Person { .. } => "person",
            ClaimValue::Nobody => "nobody",
            ClaimValue::Stands { .. } => "stands",
            ClaimValue::NotStanding => "not_standing",
            ClaimValue::Gossip { .. } => "gossip",
        }
    }

    /// The person a claim names, if it names one.
    pub fn person(&self) -> Option<CharacterId> {
        match self {
            ClaimValue::Person { person } => Some(*person),
            _ => None,
        }
    }
}

/// One fact gossip can tell of a person (FALLIBLE_ANSWERS §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum GossipFact {
    /// They are close to this person.
    CloseTo { other: CharacterId },
    /// They owe this person.
    Owes { other: CharacterId },
    /// They have something to hide.
    Hides,
}
mandate_core::internally_tagged!(GossipFact, "type");

impl GossipFact {
    pub fn key(&self) -> &'static str {
        match self {
            GossipFact::CloseTo { .. } => "close_to",
            GossipFact::Owes { .. } => "owes",
            GossipFact::Hides => "hides",
        }
    }
}

/// The circle a source belongs to, for independence (§4): who said it,
/// where they work, and their party. Empty for a source that is no person
/// (a decision, the paper, what the player knew from the start).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Circle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<CharacterId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<PlaceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<PartyId>,
}

impl Circle {
    /// Two sources are independent: not the same person, not working at
    /// the same place, and not of the same party (the second did not just
    /// repeat the first). A source that is no person is independent of
    /// every person.
    pub fn independent(&self, o: &Circle) -> bool {
        let same = |a: Option<u32>, b: Option<u32>| a.is_some() && a == b;
        !(same(self.person.map(|x| x.0), o.person.map(|x| x.0))
            || same(self.place.map(|x| x.0), o.place.map(|x| x.0))
            || same(self.party.map(|x| x.0), o.party.map(|x| x.0)))
    }
}

/// One source of a claim: when, how, their circle, and whether the player
/// saw it first-hand (the holder admitting it at depth, the rival filing).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClaimSource {
    pub on: SimDate,
    pub source: Source,
    #[serde(default)]
    pub circle: Circle,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub first_hand: bool,
}

impl ClaimSource {
    /// What the player knew before play, or was briefed (the start, the
    /// local option, a party primer, a migrated save, the lab): counts as
    /// people agreeing.
    pub fn background(&self) -> bool {
        matches!(
            self.source,
            Source::Start { .. }
                | Source::LocalOption
                | Source::Primer { .. }
                | Source::Migrated
                | Source::Lab
        )
    }
}

/// An action showed a claim wrong: when, and what showed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refuted {
    pub on: SimDate,
    pub source: Source,
}

/// A claim the player has heard, with its sources.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Claim {
    pub value: ClaimValue,
    /// Oldest first.
    pub sources: Vec<ClaimSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refuted: Option<Refuted>,
}

/// How sure the player can be of a claim, in words (never a number,
/// FALLIBLE_ANSWERS §4 and §10.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// A single source, or several from one circle.
    OneSays,
    /// Two independent sources name it (or the player knew it before play).
    PeopleAgree,
    /// First-hand.
    Seen,
}

impl Confidence {
    /// Fluent suffix (`confidence-<key>`).
    pub fn key(self) -> &'static str {
        match self {
            Confidence::OneSays => "one_says",
            Confidence::PeopleAgree => "people_agree",
            Confidence::Seen => "seen",
        }
    }
}

impl Claim {
    /// How many independent sources say it (a background source counts as
    /// two: people agree).
    pub fn independent(&self) -> usize {
        let mut picked: Vec<Circle> = Vec::new();
        let mut n = 0;
        for s in &self.sources {
            if s.background() {
                n += 2;
                continue;
            }
            if picked.iter().all(|c| c.independent(&s.circle)) {
                picked.push(s.circle);
                n += 1;
            }
        }
        n
    }

    pub fn first_hand(&self) -> bool {
        self.sources.iter().any(|s| s.first_hand)
    }

    pub fn confidence(&self) -> Confidence {
        if self.first_hand() {
            Confidence::Seen
        } else if self.independent() >= 2 {
            Confidence::PeopleAgree
        } else {
            Confidence::OneSays
        }
    }

    /// When it was last heard.
    pub fn latest(&self) -> SimDate {
        self.sources.iter().map(|s| s.on).max().unwrap_or_default()
    }
}

impl Entry {
    /// What the player believes (§4): of the claims not refuted, a
    /// first-hand one first, then the most independent sources, then the
    /// most recently heard. Derived, never stored.
    pub fn belief(&self) -> Option<(&Claim, Confidence)> {
        self.claims
            .iter()
            .filter(|c| c.refuted.is_none())
            .max_by(|a, b| {
                (a.first_hand(), a.independent(), a.latest()).cmp(&(
                    b.first_hand(),
                    b.independent(),
                    b.latest(),
                ))
            })
            .map(|c| (c, c.confidence()))
    }
}

fn is_unknown(l: &Level) -> bool {
    *l == Level::Unknown
}

/// Where a lead points. A lead is guidance, never a requirement.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum LeadTarget {
    Place { place: PlaceId },
    PlaceKind { town: MunicipalityId, kind: String },
    Person { person: CharacterId },
    Streets { hood: NeighborhoodId },
}
mandate_core::internally_tagged!(LeadTarget, "type");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lead {
    pub subject: Subject,
    /// The level following the lead gives.
    pub level: Level,
    /// Fluent key (`lead-…`); its arguments come from the subject and target.
    pub key: String,
    pub to: LeadTarget,
    pub since: SimDate,
    pub source: Source,
}

/// A zone of local knowledge. Region and Nation arrive with M7–M8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Town { town: MunicipalityId },
}
mandate_core::internally_tagged!(Zone, "type");

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum LedgerOrigin {
    /// Not seeded yet (the serde default: older saves are seeded on load).
    #[default]
    Unseeded,
    Profile {
        profile: ContentKey,
    },
    /// The "Start with local knowledge" option (DEC-091, off by default).
    LocalOption {
        profile: ContentKey,
    },
    Migrated,
}
mandate_core::internally_tagged!(LedgerOrigin, "type");

impl LedgerOrigin {
    pub fn key(&self) -> &'static str {
        match self {
            LedgerOrigin::Unseeded => "unseeded",
            LedgerOrigin::Profile { .. } => "profile",
            LedgerOrigin::LocalOption { .. } => "local_option",
            LedgerOrigin::Migrated => "migrated",
        }
    }
}

/// A resolved grant: one subject raised to a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub subject: Subject,
    pub level: Level,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeLedger {
    pub origin: LedgerOrigin,
    pub zone: Option<Zone>,
    #[serde(with = "mandate_core::serde_util::map_as_pairs")]
    pub entries: BTreeMap<Subject, Entry>,
    /// Newest last; capped (`knowledge.leads_cap`), oldest dropped first.
    pub leads: Vec<Lead>,
    /// Places whose first-visit introduction has been given.
    pub visited: BTreeSet<PlaceId>,
    /// Lab only: every subject reads as `detailed` (baselines). Never set by the UI.
    #[serde(default)]
    pub lab_omniscient: bool,
    /// Where the player has seen people (S1, DEC-031 routines): the last
    /// few sightings of each, oldest first. Left out of the save while empty.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "mandate_core::serde_util::map_as_pairs"
    )]
    pub seen: BTreeMap<CharacterId, Vec<Sighting>>,
}

/// The player saw someone somewhere: the turn (its first day), the part of
/// the day, and the location.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sighting {
    pub on: SimDate,
    pub part: crate::characters::routines::DayPart,
    pub at: Location,
}

/// Sightings kept per person (the newest).
pub const SIGHTINGS_KEPT: usize = 4;

impl KnowledgeLedger {
    /// The level recorded for a subject (`Unknown` if none). Views and bots
    /// use [`knows`] instead, which honours the lab switch.
    pub fn level(&self, s: &Subject) -> Level {
        self.entries.get(s).map(|e| e.level).unwrap_or_default()
    }

    pub fn entry(&self, s: &Subject) -> Option<&Entry> {
        self.entries.get(s)
    }

    /// Raise to `level` if higher (never lowers). Records `Learned` for each
    /// newly reached level, drops leads the new level satisfies. Returns
    /// whether anything changed.
    pub fn learn(&mut self, s: Subject, level: Level, on: SimDate, src: Source) -> bool {
        let current = self.level(&s);
        if level <= current {
            return false;
        }
        self.leads.retain(|l| !(l.subject == s && l.level <= level));
        let e = self.entries.entry(s).or_default();
        let mut l = current;
        while l < level {
            l = l.next();
            e.learned.push(Learned {
                level: l,
                on,
                source: src.clone(),
            });
        }
        e.level = level;
        true
    }

    /// Record that a source claims `value` on a subject (FALLIBLE_ANSWERS
    /// §6): a new claim, or another source of the same one (a source with
    /// the same circle and kind is not added twice). The level is not
    /// touched. Returns whether anything changed.
    pub fn claim(&mut self, s: Subject, value: ClaimValue, src: ClaimSource) -> bool {
        let e = self.entries.entry(s).or_default();
        match e.claims.iter_mut().find(|c| c.value == value) {
            Some(c) => {
                if c.sources.iter().any(|x| {
                    x.circle == src.circle
                        && x.source == src.source
                        && x.first_hand == src.first_hand
                }) {
                    return false;
                }
                c.sources.push(src);
                true
            }
            None => {
                e.claims.push(Claim {
                    value,
                    sources: vec![src],
                    refuted: None,
                });
                true
            }
        }
    }

    /// An action showed a claim wrong (§5): mark it refuted, once. The
    /// true answer is not revealed. Returns whether it changed.
    pub fn refute(&mut self, s: &Subject, value: &ClaimValue, on: SimDate, src: Source) -> bool {
        let Some(c) = self
            .entries
            .get_mut(s)
            .and_then(|e| e.claims.iter_mut().find(|c| &c.value == value))
        else {
            return false;
        };
        if c.refuted.is_some() {
            return false;
        }
        c.refuted = Some(Refuted { on, source: src });
        true
    }

    /// What the player believes of a subject, recorded (no lab switch).
    pub fn belief(&self, s: &Subject) -> Option<(&ClaimValue, Confidence)> {
        self.entries
            .get(s)
            .and_then(|e| e.belief())
            .map(|(c, conf)| (&c.value, conf))
    }

    /// Store a dated reading; requires the subject at `known` or above and
    /// raises it to `detailed` (numbers need the identity first). Returns
    /// whether the reading was stored.
    pub fn read(&mut self, s: Subject, r: Reading) -> bool {
        if self.level(&s) < Level::Known {
            return false;
        }
        self.learn(s.clone(), Level::Detailed, r.on, r.source.clone());
        if let Some(e) = self.entries.get_mut(&s) {
            e.reading = Some(r);
        }
        true
    }

    /// Add a lead unless the subject is already at its level or the same
    /// (subject, level) lead exists; enforce the cap (oldest dropped first).
    /// Returns whether the lead was added.
    pub fn lead(&mut self, l: Lead, cap: usize) -> bool {
        if self.level(&l.subject) >= l.level
            || self
                .leads
                .iter()
                .any(|x| x.subject == l.subject && x.level == l.level)
        {
            return false;
        }
        self.leads.push(l);
        let over = self.leads.len().saturating_sub(cap);
        self.leads.drain(..over);
        true
    }

    /// Enter a new zone: set it and apply the primer's grants. Nothing is
    /// deleted (subjects are keyed by town, so a new town's start unknown).
    pub fn enter_zone(&mut self, z: Zone, grants: &[Grant], on: SimDate, src: Source) {
        self.zone = Some(z);
        for g in grants {
            self.learn(g.subject.clone(), g.level, on, src.clone());
        }
    }

    /// The player has looked at the notebook: every entry is seen at its
    /// current level (no longer new). Returns how many entries changed.
    pub fn mark_seen(&mut self) -> usize {
        let mut n = 0;
        for e in self.entries.values_mut() {
            if e.seen < e.level {
                e.seen = e.level;
                n += 1;
            }
        }
        n
    }

    /// Record a place's first visit. Returns whether it was the first.
    pub fn visit(&mut self, place: PlaceId) -> bool {
        self.visited.insert(place)
    }

    /// Record seeing someone (once per turn, part and location). Returns
    /// whether it was new.
    pub fn saw(&mut self, person: CharacterId, s: Sighting) -> bool {
        let v = self.seen.entry(person).or_default();
        if v.contains(&s) {
            return false;
        }
        v.push(s);
        let over = v.len().saturating_sub(SIGHTINGS_KEPT);
        v.drain(..over);
        true
    }

    /// Every sighting kept of someone, oldest first.
    pub fn sightings(&self, person: CharacterId) -> &[Sighting] {
        self.seen.get(&person).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Where the player last saw someone.
    pub fn last_seen(&self, person: CharacterId) -> Option<Sighting> {
        self.seen.get(&person).and_then(|v| v.last()).copied()
    }

    /// Where someone usually is, as far as the player has seen: a place and
    /// part of the day they were seen at on two different turns (the most
    /// recent such habit).
    pub fn usually(&self, person: CharacterId) -> Option<Sighting> {
        let v = self.seen.get(&person)?;
        v.iter()
            .rev()
            .find(|s| {
                v.iter()
                    .any(|o| o.at == s.at && o.part == s.part && o.on != s.on)
            })
            .copied()
    }

    fn apply(&mut self, grants: &[Grant], on: SimDate, src: &Source) {
        for g in grants {
            self.learn(g.subject.clone(), g.level, on, src.clone());
        }
    }
}

/// What the player knows of a subject; `Detailed` when there is no player
/// (lab runs) or the lab switch is on. Views and bots use this, never the
/// ledger directly.
pub fn knows(state: &State, s: &Subject) -> Level {
    level_of(state.player.as_ref(), s)
}

// --- Resolving grants ------------------------------------------------------------

/// What a grant's selectors refer to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub town: MunicipalityId,
    /// The player's home neighbourhood (`home`).
    pub home: Option<NeighborhoodId>,
    /// The player's ward (`ward`).
    pub ward: Option<ConstituencyId>,
    /// The place being introduced (`here`).
    pub here: Option<PlaceId>,
}

impl Scope {
    /// The player's town, home and ward.
    pub fn of_player(state: &State) -> Option<Scope> {
        let pl = state.player.as_ref()?;
        Some(Scope {
            town: pl.home(),
            home: crate::places::home_neighborhood(state),
            ward: Some(pl.district()),
            here: None,
        })
    }
}

/// Resolve content grants against the live state: every subject a grant
/// names, in content order, then subject order within a grant. The player
/// is never a subject of their own ledger.
pub fn resolve(
    state: &State,
    content: &ContentBundle,
    defs: &[GrantDef],
    scope: &Scope,
) -> Vec<Grant> {
    let me = crate::characters::player_character(state);
    let town = scope.town;
    let hoods_of_town = || -> Vec<NeighborhoodId> {
        state
            .world
            .hoods_of(town)
            .map(|h| NeighborhoodId(h as u32))
            .collect()
    };
    let here_place = scope
        .here
        .and_then(|p| state.world.places.get(p.index()))
        .filter(|p| p.municipality == town);
    // Who a place is known for (its regulars), whatever the time of day.
    let people_at = |place: PlaceId| -> Vec<CharacterId> {
        crate::characters::ambient::regulars_at(&state.politics, state, Location::Place { place })
    };
    let mut out = Vec::new();
    for g in defs {
        let mut subjects: Vec<Subject> = Vec::new();
        match g.subject {
            GrantSubject::TownConcerns => subjects.push(Subject::TownConcerns { town }),
            GrantSubject::RivalPlans => subjects.push(Subject::RivalPlans { town }),
            GrantSubject::HoodConcerns => {
                let hoods: Vec<NeighborhoodId> = match g.which.as_str() {
                    "home" => scope.home.into_iter().collect(),
                    "ward" => scope
                        .ward
                        .map(|w| {
                            crate::policy::ward_hoods(&state.world, w)
                                .into_iter()
                                .map(|h| NeighborhoodId(h as u32))
                                .collect()
                        })
                        .unwrap_or_default(),
                    "here" => here_place.map(|p| p.neighborhood).into_iter().collect(),
                    _ => hoods_of_town(),
                };
                subjects.extend(hoods.into_iter().map(|hood| Subject::HoodConcerns { hood }));
            }
            GrantSubject::Broker => {
                let broker = state
                    .politics
                    .characters
                    .towns
                    .get(town.index())
                    .and_then(|t| t.broker);
                let ok = match g.which.as_str() {
                    // Only if the broker is found at the place.
                    "here" => here_place
                        .zip(broker)
                        .is_some_and(|(p, b)| people_at(p.id).contains(&b)),
                    _ => true,
                };
                if ok {
                    subjects.push(Subject::Broker { town });
                }
            }
            GrantSubject::Council => {
                // Everyone holding the town's local-tier posts (DEC-098).
                {
                    let at = crate::world::Jurisdiction::town(town);
                    let people = crate::politics::officials_at(&state.politics, at)
                        .into_iter()
                        .filter_map(|id| state.politics.get(id))
                        .map(|p| p.character);
                    for person in people {
                        if Some(person) != me {
                            subjects.push(Subject::Person { person });
                        }
                    }
                }
            }
            GrantSubject::PeopleAt => {
                let places: Vec<PlaceId> = match g.which.as_str() {
                    "here" => here_place.map(|p| p.id).into_iter().collect(),
                    "town" => state
                        .world
                        .places
                        .iter()
                        .filter(|p| p.municipality == town)
                        .map(|p| p.id)
                        .collect(),
                    kind => state
                        .world
                        .places
                        .iter()
                        .filter(|p| p.municipality == town && p.kind.key() == kind)
                        .map(|p| p.id)
                        .collect(),
                };
                for p in places {
                    for person in people_at(p) {
                        if Some(person) != me {
                            subjects.push(Subject::Person { person });
                        }
                    }
                }
            }
            GrantSubject::PolicySupport => {
                // The standard menu: local templates that are always on the table.
                for t in content.policies.values() {
                    if t.tier == TierKey::Local && t.unlock.is_none() && !t.retired {
                        subjects.push(Subject::PolicySupport {
                            town,
                            policy: PolicyRef::Template {
                                template: t.id.clone(),
                            },
                        });
                    }
                }
            }
            GrantSubject::Sector => {
                let sector = here_place
                    .and_then(|p| content.place_kind(p.kind.key()))
                    .and_then(|k| k.sector.clone());
                if let (Some(p), Some(sector)) = (here_place, sector) {
                    subjects.push(Subject::Sector {
                        town: p.municipality,
                        sector,
                    });
                }
            }
            GrantSubject::Site => {
                subjects.extend(here_place.map(|p| Subject::Site { place: p.id }));
            }
            GrantSubject::Service => {
                let serves = here_place
                    .and_then(|p| content.place_kind(p.kind.key()))
                    .is_some_and(|k| !k.addresses.is_empty());
                if serves {
                    subjects.extend(here_place.map(|p| Subject::Service { place: p.id }));
                }
            }
            GrantSubject::HiddenPlaces => {
                // Being shown (or told of) a hidden place: those in the
                // neighbourhood of the place visited, or the town's of a kind.
                let hood = here_place.map(|p| p.neighborhood);
                subjects.extend(
                    state
                        .world
                        .places
                        .iter()
                        .filter(|p| p.municipality == town && p.is_open())
                        .filter(|p| is_hidden(content, p))
                        .filter(|p| match g.which.as_str() {
                            "here" => Some(p.neighborhood) == hood,
                            kind => p.kind.key() == kind,
                        })
                        .map(|p| Subject::Place { place: p.id }),
                );
            }
            GrantSubject::Proposals => {
                // Open family proposals in the town (DEC-092).
                for i in state
                    .policy
                    .families
                    .open_at(crate::world::Jurisdiction::town(town))
                {
                    subjects.push(Subject::Proposal { proposal: i.id });
                }
                // Situational templates on the table in the town (until F4
                // turns them into families).
                for t in content.policies.values() {
                    if t.tier == TierKey::Local
                        && t.unlock.is_some()
                        && crate::policy::unlocked(state, content, t, town.0)
                    {
                        subjects.push(Subject::Situational {
                            town,
                            template: t.id.clone(),
                        });
                    }
                }
            }
        }
        out.extend(subjects.into_iter().map(|subject| Grant {
            subject,
            level: g.level,
        }));
    }
    out
}

// --- Seeding --------------------------------------------------------------------

/// Seed the player's ledger as play begins (`Engine::mark_started`): the
/// zone is the player's town, then the start profile's grants (`None`: the
/// content's `default_start`), then the local option's if it is on. Replaces
/// whatever the ledger held, keeping the lab switch. Does nothing without a
/// player; an unknown profile is an error.
pub fn seed(
    state: &mut State,
    content: &ContentBundle,
    profile: Option<&str>,
    local_option: bool,
) -> Result<(), String> {
    let k = &content.knowledge;
    let id = profile.unwrap_or(&k.default_start);
    let Some(start) = k.start(id) else {
        return Err(format!("unknown start profile `{id}`"));
    };
    let Some(scope) = Scope::of_player(state) else {
        return Ok(());
    };
    let profile_grants = resolve(state, content, &start.grants, &scope);
    let option_grants = if local_option {
        resolve(state, content, &k.local_option, &scope)
    } else {
        Vec::new()
    };
    let on = state.calendar.date;
    let Some(pl) = state.player.as_mut() else {
        return Ok(());
    };
    let lab = pl.knowledge.lab_omniscient;
    let mut ledger = KnowledgeLedger {
        origin: if local_option {
            LedgerOrigin::LocalOption {
                profile: start.id.clone(),
            }
        } else {
            LedgerOrigin::Profile {
                profile: start.id.clone(),
            }
        },
        zone: Some(Zone::Town { town: scope.town }),
        lab_omniscient: lab,
        ..Default::default()
    };
    ledger.apply(
        &profile_grants,
        on,
        &Source::Start {
            profile: start.id.clone(),
        },
    );
    ledger.apply(&option_grants, on, &Source::LocalOption);
    let start_src = Source::Start {
        profile: start.id.clone(),
    };
    claim_truths(
        &mut ledger,
        &state.politics,
        &profile_grants,
        on,
        &start_src,
    );
    claim_truths(
        &mut ledger,
        &state.politics,
        &option_grants,
        on,
        &Source::LocalOption,
    );
    pl.knowledge = ledger;
    Ok(())
}

/// On load (`Engine::from_state`): a run from before the ledger (its origin
/// `Unseeded`) is seeded generously as `Migrated`: the default profile plus
/// the local option, plus `person known` for everyone with a relationship
/// edge to the player or a memory of them, and `person heard` for everyone
/// its decisions named (as opening one teaches). A run in progress never loses
/// what its player plainly knew. A seeded ledger is left as it is.
pub fn on_load(state: &mut State, content: &ContentBundle) {
    migrate_claims(state);
    let Some(pl) = state.player.as_ref() else {
        return;
    };
    if pl.knowledge.origin != LedgerOrigin::Unseeded {
        return;
    }
    let Some(scope) = Scope::of_player(state) else {
        return;
    };
    let k = &content.knowledge;
    let mut grants = k
        .start(&k.default_start)
        .map(|s| resolve(state, content, &s.grants, &scope))
        .unwrap_or_default();
    grants.extend(resolve(state, content, &k.local_option, &scope));
    if let Some(me) = crate::characters::player_character(state) {
        let ch = &state.politics.characters;
        let mut people: BTreeSet<CharacterId> = BTreeSet::new();
        for (holder, other) in ch.edges.keys() {
            if *other == me.0 {
                people.insert(CharacterId(*holder));
            } else if *holder == me.0 {
                people.insert(CharacterId(*other));
            }
        }
        for c in &ch.people {
            if c.id != me && c.memories.iter().any(|m| m.actor == me) {
                people.insert(c.id);
            }
        }
        people.remove(&me);
        // A decision names its cast (DEC-091 §1.3): the player has heard
        // of everyone the run's decisions named.
        let mut heard: BTreeSet<CharacterId> = BTreeSet::new();
        for d in &state.narrative.decisions {
            for e in &d.cast {
                if let crate::narrative::Actor::Person { id } = e.actor
                    && id != me
                    && !people.contains(&id)
                {
                    heard.insert(id);
                }
            }
        }
        grants.extend(people.into_iter().map(|person| Grant {
            subject: Subject::Person { person },
            level: Level::Known,
        }));
        grants.extend(heard.into_iter().map(|person| Grant {
            subject: Subject::Person { person },
            level: Level::Heard,
        }));
    }
    let on = state.calendar.date;
    let Some(pl) = state.player.as_mut() else {
        return;
    };
    let lab = pl.knowledge.lab_omniscient;
    let mut ledger = KnowledgeLedger {
        origin: LedgerOrigin::Migrated,
        zone: Some(Zone::Town { town: scope.town }),
        lab_omniscient: lab,
        ..Default::default()
    };
    ledger.apply(&grants, on, &Source::Migrated);
    claim_truths(&mut ledger, &state.politics, &grants, on, &Source::Migrated);
    pl.knowledge = ledger;
}

/// The party contact's primer for a zone, resolved against its town.
pub fn primer(state: &State, content: &ContentBundle, z: Zone) -> Vec<Grant> {
    let Zone::Town { town } = z;
    let scope = Scope {
        town,
        home: None,
        ward: None,
        here: None,
    };
    resolve(state, content, &content.knowledge.primer, &scope)
}

/// Move the player's knowledge into a new zone with the party primer
/// (DEC-091). M6 has no zone change in play: this is the API M7 uses, the
/// lab drives it, and nothing is deleted.
pub fn enter_zone(state: &mut State, content: &ContentBundle, z: Zone, party: Option<PartyId>) {
    let grants = primer(state, content, z);
    let on = state.calendar.date;
    if let Some(pl) = state.player.as_mut() {
        let src = Source::Primer { party };
        claim_truths(&mut pl.knowledge, &state.politics, &grants, on, &src);
        pl.knowledge.enter_zone(z, &grants, on, src);
    }
}

/// A place's first-visit introduction (for the arrival producer, K3): the
/// grants of `visit_all` and of the place kind's `visit_intro`, resolved for
/// that place. Empty for a place outside the player's zone town.
pub fn visit_intro(state: &State, content: &ContentBundle, place: PlaceId) -> Vec<Grant> {
    let Some(p) = state.world.places.get(place.index()) else {
        return Vec::new();
    };
    let Some(mut scope) = Scope::of_player(state) else {
        return Vec::new();
    };
    scope.town = p.municipality;
    scope.here = Some(place);
    let k = &content.knowledge;
    let mut out = resolve(state, content, &k.visit_all, &scope);
    if let Some(defs) = k.visit_intro.get(p.kind.key()) {
        out.extend(resolve(state, content, defs, &scope));
    }
    out
}

// --- Producers (K3; M6_ENGINE_CONTRACTS §1.3) ---------------------------------------
//
// The player's own commands write the ledger directly through these (the
// player domain writing its own state, Commands phase). Other systems post
// `Effect::Learn` / `Read` / `Lead`, and only when a player exists. Nothing
// here draws randomness, and nothing reads the ledger for outcomes.

/// What a player knows of a subject (`knows` for a player that may be
/// absent): `Detailed` without a player or with the lab switch on.
pub fn level_of(player: Option<&crate::player::PlayerState>, s: &Subject) -> Level {
    match player {
        None => Level::Detailed,
        Some(p) if p.knowledge.lab_omniscient => Level::Detailed,
        Some(p) => p.knowledge.level(s),
    }
}

/// Raise each grant in the player's ledger (dated today, from `src`).
/// Returns how many subjects changed; nothing without a player. A grant on
/// a subject people can be wrong about records the truth as a claim from
/// `src` (FALLIBLE_ANSWERS §9, FA1): what a decision, the paper, a place
/// or the player's own act shows is so. Conversations record what the
/// speaker believes instead (`talk`), never through here.
pub fn teach(state: &mut State, grants: impl IntoIterator<Item = Grant>, src: &Source) -> usize {
    let on = state.calendar.date;
    let grants: Vec<Grant> = grants.into_iter().collect();
    let truths: Vec<(Subject, ClaimValue)> = if matches!(src, Source::Talk { .. }) {
        Vec::new()
    } else {
        grants
            .iter()
            .filter(|g| g.level > Level::Unknown)
            .filter_map(|g| truth(&state.politics, &g.subject).map(|v| (g.subject.clone(), v)))
            .collect()
    };
    let circle = source_circle(&state.politics, src);
    let Some(pl) = state.player.as_mut() else {
        return 0;
    };
    for (s, v) in truths {
        pl.knowledge.claim(
            s,
            v,
            ClaimSource {
                on,
                source: src.clone(),
                circle,
                first_hand: false,
            },
        );
    }
    grants
        .into_iter()
        .filter(|g| {
            pl.knowledge
                .learn(g.subject.clone(), g.level, on, src.clone())
        })
        .count()
}

// --- What is true, and what the player believes (FALLIBLE_ANSWERS) ----------------

/// Who runs a town, from live state: the shape's leading holder, or
/// nobody under a shape with none (`None`: no town character yet).
pub fn broker_truth(
    pol: &crate::politics::PoliticsState,
    town: MunicipalityId,
) -> Option<ClaimValue> {
    let t = pol.characters.towns.get(town.index())?;
    match (t.broker, &t.shape) {
        (Some(person), _) => Some(ClaimValue::Person { person }),
        (None, Some(_)) => Some(ClaimValue::Nobody),
        (None, None) => None,
    }
}

/// A rival's plans, from live state: the seat they stand for in a running
/// race (filed), else the post they hold (they will defend it), else the
/// seat they last stood for, else not standing.
pub fn rival_plan(pol: &crate::politics::PoliticsState, rival: CharacterId) -> ClaimValue {
    let Some(p) = pol
        .characters
        .get(rival)
        .and_then(|c| c.politician)
        .and_then(|p| pol.get(p))
    else {
        return ClaimValue::NotStanding;
    };
    if let Some(r) = filed(pol, rival) {
        return ClaimValue::Stands { post: r };
    }
    if let Some(post) = p.role.post() {
        return ClaimValue::Stands { post };
    }
    if let Some(post) = p.last_post.map(|l| l.post) {
        return ClaimValue::Stands { post };
    }
    ClaimValue::NotStanding
}

/// The seat someone stands for in a running race (they filed: public).
pub fn filed(
    pol: &crate::politics::PoliticsState,
    who: CharacterId,
) -> Option<crate::politics::Post> {
    pol.elections
        .races
        .iter()
        .find(|r| {
            r.candidates
                .iter()
                .any(|c| pol.get(c.politician).is_some_and(|p| p.character == who))
        })
        .map(|r| r.seat)
}

/// The truth of a subject people can be wrong about (who runs a town, the
/// rival's plans); `None` for every other subject, or when there is none.
pub fn truth(pol: &crate::politics::PoliticsState, s: &Subject) -> Option<ClaimValue> {
    match s {
        Subject::Broker { town } => broker_truth(pol, *town),
        Subject::RivalPlans { town } => {
            let rival = pol.characters.towns.get(town.index())?.rival?;
            Some(rival_plan(pol, rival))
        }
        _ => None,
    }
}

/// A person's circle, for independence (§4): them, where they work, their party.
pub fn circle_of(pol: &crate::politics::PoliticsState, person: CharacterId) -> Circle {
    let c = pol.characters.get(person);
    Circle {
        person: Some(person),
        place: c.and_then(|c| c.named.as_deref()).and_then(|n| n.place),
        party: c
            .and_then(|c| c.politician)
            .and_then(|p| pol.get(p))
            .and_then(|p| p.party),
    }
}

/// The circle of a source: the person it names (a conversation, a meeting,
/// a sponsor), else none.
pub fn source_circle(pol: &crate::politics::PoliticsState, src: &Source) -> Circle {
    match src {
        Source::Talk { person, .. } | Source::Met { person } | Source::Sponsor { person, .. } => {
            circle_of(pol, *person)
        }
        _ => Circle::default(),
    }
}

/// Record a claim in the player's ledger, dated today. Returns whether it
/// changed; nothing without a player.
pub fn record_claim(
    state: &mut State,
    s: Subject,
    value: ClaimValue,
    src: Source,
    first_hand: bool,
) -> bool {
    let on = state.calendar.date;
    let circle = source_circle(&state.politics, &src);
    let Some(pl) = state.player.as_mut() else {
        return false;
    };
    pl.knowledge.claim(
        s,
        value,
        ClaimSource {
            on,
            source: src,
            circle,
            first_hand,
        },
    )
}

/// Mark a claim refuted in the player's ledger, dated today (§5).
pub fn refute(state: &mut State, s: &Subject, value: &ClaimValue, src: Source) -> bool {
    let on = state.calendar.date;
    state
        .player
        .as_mut()
        .is_some_and(|pl| pl.knowledge.refute(s, value, on, src))
}

/// What the player believes of a subject, with its confidence: the truth,
/// seen, without a player or with the lab switch on (K4: beliefs never
/// gate what happens; they decide what the player aims at). An entry at
/// `heard` or above that holds no claim at all (a level set before claims,
/// or by a path that records none) reads as the truth, as it did before
/// claims: one says at `heard`, people agree above.
pub fn believed(state: &State, s: &Subject) -> Option<(ClaimValue, Confidence)> {
    match state.player.as_ref() {
        Some(p) if !p.knowledge.lab_omniscient => {
            let k = &p.knowledge;
            let level = k.level(s);
            let unclaimed = k.entries.get(s).is_none_or(|e| e.claims.is_empty());
            if unclaimed && level >= Level::Heard {
                let conf = if level == Level::Heard {
                    Confidence::OneSays
                } else {
                    Confidence::PeopleAgree
                };
                return truth(&state.politics, s).map(|v| (v, conf));
            }
            k.belief(s).map(|(v, c)| (v.clone(), c))
        }
        _ => truth(&state.politics, s).map(|v| (v, Confidence::Seen)),
    }
}

/// Every truth claim the grants of a background source carry (the start,
/// the local option, a primer, a migrated ledger).
/// A save from before claims (§6.7): every entry on who runs things or the
/// rival's plans at `known` or better that holds no claim gets one claim
/// of the live truth, `Migrated` ("people agree"); one at `heard` gets none
/// (a rumour without a name). Since claims, every such entry holds one (a
/// source that is not talk claims the truth, a line its speaker's belief),
/// so this changes nothing in a save made since.
fn migrate_claims(state: &mut State) {
    let on = state.calendar.date;
    let Some(pl) = state.player.as_mut() else {
        return;
    };
    let grants: Vec<Grant> = pl
        .knowledge
        .entries
        .iter()
        .filter(|(s, e)| {
            matches!(s, Subject::Broker { .. } | Subject::RivalPlans { .. })
                && e.level >= Level::Known
                && e.claims.is_empty()
        })
        .map(|(s, e)| Grant {
            subject: s.clone(),
            level: e.level,
        })
        .collect();
    claim_truths(
        &mut pl.knowledge,
        &state.politics,
        &grants,
        on,
        &Source::Migrated,
    );
}

fn claim_truths(
    ledger: &mut KnowledgeLedger,
    pol: &crate::politics::PoliticsState,
    grants: &[Grant],
    on: SimDate,
    src: &Source,
) {
    for g in grants {
        if g.level == Level::Unknown {
            continue;
        }
        if let Some(v) = truth(pol, &g.subject) {
            ledger.claim(
                g.subject.clone(),
                v,
                ClaimSource {
                    on,
                    source: src.clone(),
                    circle: source_circle(pol, src),
                    first_hand: false,
                },
            );
        }
    }
}

/// What other systems taught the player (`Effect::Learn`, applied by the
/// player domain): a subject people can be wrong about records the truth
/// as a claim from that source (FA1).
pub fn learned_truth(
    ledger: &mut KnowledgeLedger,
    pol: &crate::politics::PoliticsState,
    s: &Subject,
    level: Level,
    on: SimDate,
    src: &Source,
) {
    if matches!(src, Source::Talk { .. }) {
        return;
    }
    claim_truths(
        ledger,
        pol,
        &[Grant {
            subject: s.clone(),
            level,
        }],
        on,
        src,
    );
}

/// The rival filed (§4: "you have seen it"): once they stand in a race,
/// the player sees the seat first-hand, and every other claim on their
/// plans is refuted by the filing (row 5 of §5: a player who prepared for
/// another race learns it here). Daily, the player domain's own write.
pub fn settle_rival_plans(
    ledger: &mut KnowledgeLedger,
    pol: &crate::politics::PoliticsState,
    town: MunicipalityId,
    on: SimDate,
) -> bool {
    let s = Subject::RivalPlans { town };
    let Some(rival) = pol.characters.towns.get(town.index()).and_then(|t| t.rival) else {
        return false;
    };
    let Some(seat) = filed(pol, rival) else {
        return false;
    };
    let seen = ClaimValue::Stands { post: seat };
    let Some(e) = ledger.entries.get(&s) else {
        return false;
    };
    if e.claims.iter().any(|c| c.value == seen && c.first_hand()) {
        return false;
    }
    let wrong: Vec<ClaimValue> = e
        .claims
        .iter()
        .filter(|c| c.value != seen && c.refuted.is_none())
        .map(|c| c.value.clone())
        .collect();
    let src = Source::Action {
        action: "filed".into(),
        place: None,
    };
    for v in &wrong {
        ledger.refute(&s, v, on, src.clone());
    }
    ledger.claim(
        s,
        seen,
        ClaimSource {
            on,
            source: src,
            circle: Circle::default(),
            first_hand: true,
        },
    );
    true
}

/// Raise one subject in the player's ledger. Returns whether it changed.
pub fn teach_one(state: &mut State, subject: Subject, level: Level, src: Source) -> bool {
    teach(state, [Grant { subject, level }], &src) > 0
}

/// Store a dated reading for a subject the player already knows (raising
/// it to `detailed`). Returns whether it was stored.
pub fn read_now(
    state: &mut State,
    subject: Subject,
    values: Vec<(String, i32)>,
    src: Source,
) -> bool {
    let on = state.calendar.date;
    let Some(pl) = state.player.as_mut() else {
        return false;
    };
    pl.knowledge.read(
        subject,
        Reading {
            on,
            source: src,
            values,
        },
    )
}

/// A neighbourhood's worries as felt there now, per mille by concern id,
/// strongest first (a `hood_concerns` reading).
pub fn hood_reading(
    state: &State,
    content: &ContentBundle,
    hood: NeighborhoodId,
) -> Vec<(String, i32)> {
    if state.world.neighborhoods.get(hood.index()).is_none() {
        return Vec::new();
    }
    crate::concerns::ranked(
        &state.population,
        content,
        &state.world,
        crate::concerns::Scope::Neighbourhood(hood),
        mandate_content::condition::Worry::Felt,
    )
    .into_iter()
    .filter_map(|(i, w)| {
        let c = content.concerns.get(i)?;
        Some((c.id.clone(), (w * 1000.0).round() as i32))
    })
    .collect()
}

/// A neighbourhood's worries learned first-hand (canvassing, a town hall):
/// `known` the first time; once known, a dated reading (`detailed`).
pub fn learn_hood(state: &mut State, content: &ContentBundle, hood: NeighborhoodId, src: Source) {
    let s = Subject::HoodConcerns { hood };
    let current = state.player.as_ref().map(|p| p.knowledge.level(&s));
    match current {
        None => {}
        Some(l) if l >= Level::Known => {
            let values = hood_reading(state, content, hood);
            read_now(state, s, values, src);
        }
        Some(_) => {
            teach_one(state, s, Level::Known, src);
        }
    }
}

/// The player's place, if they stand at one (the `place` of a source).
pub fn here(state: &State) -> Option<PlaceId> {
    match state.player.as_ref()?.location {
        Location::Place { place } => Some(place),
        _ => None,
    }
}

/// Where a player action was done (`Source::Action`).
pub fn action_source(state: &State, action: &str) -> Source {
    Source::Action {
        action: action.into(),
        place: here(state),
    }
}

/// Everyone holding a post in the player's focus (the members of its
/// bodies, then its office holders), as people (not the player; DEC-098).
pub fn council_people(state: &State) -> Vec<CharacterId> {
    let me = crate::characters::player_character(state);
    let pol = &state.politics;
    state
        .focus()
        .into_iter()
        .flat_map(|at| crate::politics::officials_at(pol, at))
        .filter_map(|id| pol.get(id))
        .map(|p| p.character)
        .filter(|c| Some(*c) != me)
        .collect()
}

/// Arriving at a place (`MoveTo`, or a `Go` landing there): the first visit
/// in the zone gives the place's introduction (`visit_all` and the kind's
/// `visit_intro`), once. Arrival teaches lightly (the owner, 2026-11-19):
/// introductions and names; anything deeper needs an action or a person.
/// Returns how many subjects changed.
/// The player notes who is where they are now (on arriving, after a
/// conversation): a sighting of each stored character present. Returns how
/// many were new.
pub fn note_sightings(state: &mut State, content: &ContentBundle) -> usize {
    let Some(at) = state.player.as_ref().map(|p| p.location) else {
        return 0;
    };
    let now = crate::characters::routines::Now::of(state, content);
    let me = crate::characters::player_character(state);
    let here: Vec<CharacterId> = crate::characters::routines::present(state, content, &now, at)
        .into_iter()
        .filter(|c| Some(*c) != me)
        .collect();
    let s = Sighting {
        on: now.date,
        part: now.part,
        at,
    };
    // Familiarity (DEC-114 §5): the first time this turn the player is
    // where someone is, more at an event with time to talk.
    let talk =
        crate::characters::calendar::at_location(&now, at).is_some_and(|h| h.def(content).talk);
    let first: Vec<CharacterId> = match state.player.as_ref() {
        Some(pl) => here
            .iter()
            .copied()
            .filter(|c| !pl.knowledge.sightings(*c).iter().any(|x| x.on == s.on))
            .collect(),
        None => return 0,
    };
    if let Some(me) = me {
        for c in first {
            crate::characters::familiar::met(&mut state.politics, content, c, me, talk);
        }
    }
    crate::characters::calendar::note_presence(state, content);
    let Some(pl) = state.player.as_mut() else {
        return 0;
    };
    here.into_iter().filter(|c| pl.knowledge.saw(*c, s)).count()
}

/// The policy a bill is of, as the ledger keys it: its template, or the
/// family proposal it was drafted from (DEC-092).
pub fn policy_ref(p: &crate::policy::PolicyInstance) -> PolicyRef {
    match &p.family {
        Some(d) => PolicyRef::Proposal {
            proposal: d.instance,
        },
        None => PolicyRef::Template {
            template: p.template.clone(),
        },
    }
}

/// The subject of what a bill would do, in its own jurisdiction (DEC-111 §4).
pub fn bill_impact(p: &crate::policy::PolicyInstance) -> Subject {
    Subject::BillImpact {
        at: p.at(),
        policy: policy_ref(p),
    }
}

/// The statistician's note (DEC-111 §4, `detailed`): at a place with
/// `town_data_detailed`, the player reads the note on every measure on the
/// table in that place's town: the standard menu, the open proposals and
/// every bill drafted or before the body there. Dated and kept in the
/// notebook. A read of public papers: nothing here decides what happens
/// (K6). Returns how many subjects changed.
pub fn read_bill_notes(state: &mut State, content: &ContentBundle, place: PlaceId) -> usize {
    let Some(p) = state.world.places.get(place.index()) else {
        return 0;
    };
    let at = crate::world::Jurisdiction::town(p.municipality);
    let mut refs: BTreeSet<PolicyRef> = BTreeSet::new();
    for t in content.policies.values() {
        if t.tier == at.tier()
            && !t.retired
            && crate::policy::unlocked(state, content, t, p.municipality.0)
        {
            refs.insert(PolicyRef::Template {
                template: t.id.clone(),
            });
        }
    }
    for i in state.policy.families.open_at(at) {
        refs.insert(PolicyRef::Proposal { proposal: i.id });
    }
    for b in &state.policy.instances {
        if b.at() == at
            && matches!(
                b.status,
                crate::policy::PolicyStatus::Draft
                    | crate::policy::PolicyStatus::UnderConsideration
            )
        {
            refs.insert(policy_ref(b));
        }
    }
    let grants: Vec<Grant> = refs
        .into_iter()
        .map(|policy| Grant {
            subject: Subject::BillImpact { at, policy },
            level: Level::Detailed,
        })
        .collect();
    teach(
        state,
        grants,
        &Source::Service {
            place,
            service: "town_data_detailed".into(),
        },
    )
}

pub fn arrive_at(state: &mut State, content: &ContentBundle, place: PlaceId) -> usize {
    let first = match state.player.as_mut() {
        Some(pl) => pl.knowledge.visit(place),
        None => return 0,
    };
    // Arriving at a hidden place (led there, or by its id) is finding it
    // (DEC-090 D7): it is never refused, and from now on it is listed.
    let found = state
        .world
        .places
        .get(place.index())
        .is_some_and(|p| is_hidden(content, p))
        && teach_one(
            state,
            Subject::Place { place },
            Level::Known,
            Source::Visit { place },
        );
    if !first {
        return usize::from(found);
    }
    let intro = visit_intro(state, content, place);
    usize::from(found) + teach(state, intro, &Source::Visit { place })
}

// --- Hidden places (DEC-090 D7, G2) -------------------------------------------------

/// Whether a place is of a hidden kind (`places.jsonc` `hidden`): left out
/// of the views until the ledger holds it at `known`. Ordinary places are
/// always known and are never ledger subjects for being found.
pub fn is_hidden(content: &ContentBundle, place: &crate::world::Place) -> bool {
    content
        .place_kind(place.kind.key())
        .is_some_and(|k| k.hidden.is_some())
}

/// The hidden places of a neighbourhood that walking its streets finds now
/// (DEC-090 D7, TOWN_GENERATION §11 "Walking"): those whose kind's `walk`
/// day parts hold (any, if empty; never with `no_walk`), and any the
/// player has heard of (a tip says where to look). Arriving on the streets
/// is the `MoveTo`/`Go` the map, the List view and quick mode all send, so
/// each finds the same (DEC-051); the client-side walk teaches nothing.
pub fn findable_on_streets(
    state: &State,
    content: &ContentBundle,
    hood: NeighborhoodId,
) -> Vec<PlaceId> {
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    let part = crate::characters::routines::day_part(state);
    state
        .world
        .places
        .iter()
        .filter(|p| p.neighborhood == hood && p.is_open())
        .filter_map(|p| {
            let h = content.place_kind(p.kind.key())?.hidden.as_ref()?;
            let have = pl.knowledge.level(&Subject::Place { place: p.id });
            let by_chance = !h.no_walk && (h.walk.is_empty() || h.walk.contains(&part));
            (have < Level::Known && (by_chance || have >= Level::Heard)).then_some(p.id)
        })
        .collect()
}

/// Arriving on a neighbourhood's streets (the arrival hook): the hidden
/// places walking finds there become `known`. Returns how many.
pub fn walk_streets(state: &mut State, content: &ContentBundle, hood: NeighborhoodId) -> usize {
    let found = findable_on_streets(state, content, hood);
    let src = Source::Action {
        action: "walk".into(),
        place: None,
    };
    found
        .into_iter()
        .filter(|place| {
            teach_one(
                state,
                Subject::Place { place: *place },
                Level::Known,
                src.clone(),
            )
        })
        .count()
}

// --- Effects (OVERVIEW §4.3) ------------------------------------------------------

/// Apply one knowledge effect request to the player's ledger (called by
/// `player::effects`, the player domain). Returns whether the ledger changed.
pub fn apply_effect(
    ledger: &mut KnowledgeLedger,
    e: crate::scheduler::Effect,
    on: SimDate,
    content: &ContentBundle,
) -> bool {
    use crate::scheduler::Effect;
    match e {
        Effect::Learn {
            subject,
            level,
            source,
        } => ledger.learn(subject, level, on, source),
        Effect::Read { subject, reading } => ledger.read(subject, reading),
        Effect::Lead { lead } => ledger.lead(lead, content.knowledge.leads_cap as usize),
        _ => false,
    }
}

// --- The read interface for bots --------------------------------------------------

/// Gated information for strategy code (lab bots play as the player): each
/// method returns `None` below the level the matching view would need, so a
/// bot never acts on what the player could not see. Truth decides outcomes;
/// this only decides what may be aimed at.
pub struct Knowing<'a> {
    state: &'a State,
    content: &'a ContentBundle,
}

impl<'a> Knowing<'a> {
    pub fn new(state: &'a State, content: &'a ContentBundle) -> Self {
        Knowing { state, content }
    }

    pub fn of(engine: &'a crate::Engine) -> Self {
        Knowing::new(engine.state(), engine.content())
    }

    /// The level of a subject (as `knows`).
    pub fn level(&self, s: &Subject) -> Level {
        knows(self.state, s)
    }

    /// The player's town (the zone of local knowledge).
    pub fn town(&self) -> Option<MunicipalityId> {
        self.state.player.as_ref().map(|p| p.home())
    }

    /// A scope's worries as felt there, strongest first (`concerns::ranked`):
    /// what the notebook, talk and every view tell of it.
    fn felt(&self, scope: crate::concerns::Scope<'_>) -> Vec<ContentKey> {
        crate::concerns::ranked(
            &self.state.population,
            self.content,
            &self.state.world,
            scope,
            mandate_content::condition::Worry::Felt,
        )
        .into_iter()
        .filter_map(|(i, _)| self.content.concerns.get(i).map(|c| c.id.clone()))
        .collect()
    }

    fn ranked(&self, level: Level, mut keys: Vec<ContentKey>) -> Option<Vec<ContentKey>> {
        match level {
            Level::Unknown => None,
            Level::Heard => {
                keys.truncate(1);
                Some(keys)
            }
            Level::Known => {
                keys.truncate(3);
                Some(keys)
            }
            Level::Detailed => Some(keys),
        }
    }

    /// The town's worries, strongest first: the top one at `heard`, three
    /// at `known`, all at `detailed`.
    pub fn town_concerns(&self) -> Option<Vec<ContentKey>> {
        let town = self.town()?;
        let level = self.level(&Subject::TownConcerns { town });
        let keys = self.felt(crate::concerns::Scope::town(town));
        self.ranked(level, keys)
    }

    /// A neighbourhood's worries, strongest first, as felt there: the top
    /// one at `heard`, three at `known`, all at `detailed`.
    pub fn concerns_of(&self, hood: NeighborhoodId) -> Option<Vec<ContentKey>> {
        self.state.world.neighborhoods.get(hood.index())?;
        let level = self.level(&Subject::HoodConcerns { hood });
        let keys = self.felt(crate::concerns::Scope::Neighbourhood(hood));
        self.ranked(level, keys)
    }

    /// Who the player believes runs their town, once told plainly
    /// (`known`): [`Knowing::believed_broker`]'s person.
    pub fn broker(&self) -> Option<CharacterId> {
        let town = self.town()?;
        if self.level(&Subject::Broker { town }) < Level::Known {
            return None;
        }
        self.believed_broker().map(|(b, _)| b)
    }

    /// Who the player believes runs their town, and how sure they can be
    /// (FALLIBLE_ANSWERS §6.3): derived from the claims, never stored. The
    /// truth, seen, without a player or with the lab switch on. `None`
    /// when they have no claim naming a person (or believe nobody does).
    pub fn believed_broker(&self) -> Option<(CharacterId, Confidence)> {
        let town = self.town()?;
        self.believed_broker_of(town)
    }

    /// [`Knowing::believed_broker`] for any town.
    pub fn believed_broker_of(&self, town: MunicipalityId) -> Option<(CharacterId, Confidence)> {
        let (v, c) = believed(self.state, &Subject::Broker { town })?;
        v.person().map(|p| (p, c))
    }

    /// What the player believes of any subject people can be wrong about.
    pub fn believed(&self, s: &Subject) -> Option<(ClaimValue, Confidence)> {
        believed(self.state, s)
    }

    /// A person's goals (goal content ids, DEC-032), at `detailed`.
    pub fn goals_of(&self, person: CharacterId) -> Option<Vec<ContentKey>> {
        if self.level(&Subject::Person { person }) < Level::Detailed {
            return None;
        }
        Some(
            self.state
                .politics
                .characters
                .goals
                .iter()
                .filter(|g| g.holder == person)
                .map(|g| g.goal.clone())
                .collect(),
        )
    }

    /// Town-wide support for a policy (−1..1): to 0.1 at `known`, exact at
    /// `detailed`. Family proposals read `None` until F2b.
    pub fn support_of(&self, policy: &PolicyRef) -> Option<f64> {
        let town = self.town()?;
        let level = self.level(&Subject::PolicySupport {
            town,
            policy: policy.clone(),
        });
        if level < Level::Known {
            return None;
        }
        let PolicyRef::Template { template } = policy else {
            return None;
        };
        let t = self.content.policies.get(template)?;
        let hoods: Vec<usize> = self.state.world.hoods_of(town).collect();
        let at = crate::world::Jurisdiction::town(town);
        let need = crate::policy::need_in(self.state, self.content, t, None, at);
        let v = crate::policy::public_support(t, &need, &hoods);
        Some(if level >= Level::Detailed {
            v
        } else {
            (v * 10.0).round() / 10.0
        })
    }

    /// A policy's support among the player's ward voters (−1..1), as the bill
    /// view shows it: to 0.25 below `known`, 0.1 at `known`, exact at
    /// `detailed`. Family proposals read `None` until F2b.
    pub fn ward_support_of(&self, policy: &PolicyRef) -> Option<f64> {
        let pl = self.state.player.as_ref()?;
        let PolicyRef::Template { template } = policy else {
            return None;
        };
        let t = self.content.policies.get(template)?;
        let level = self.level(&Subject::PolicySupport {
            town: pl.home(),
            policy: policy.clone(),
        });
        let hoods = crate::policy::ward_hoods(&self.state.world, pl.district());
        let at = crate::world::Jurisdiction::town(pl.home());
        let need = crate::policy::need_in(self.state, self.content, t, None, at);
        let v = crate::policy::public_support(t, &need, &hoods);
        let coarse = |step: f64| (v / step).round() * step;
        Some(match level {
            Level::Unknown | Level::Heard => coarse(0.25),
            Level::Known => coarse(0.1),
            Level::Detailed => v,
        })
    }

    /// Whether a local template is on the player's menu: the standard menu
    /// is never gated; a situational template must be on the table and seen
    /// properly (`known`, as the catalogue shows it).
    pub fn on_menu(&self, template: &mandate_content::PolicyTemplate) -> bool {
        if template.tier != TierKey::Local || template.retired {
            return false;
        }
        if template.unlock.is_none() {
            return true;
        }
        let Some(town) = self.town() else {
            return false;
        };
        self.proposals().contains(&Subject::Situational {
            town,
            template: template.id.clone(),
        })
    }

    /// Whether the player has had a place's first-visit introduction (their
    /// own memory; the lab switch does not pretend they have been).
    pub fn visited(&self, place: PlaceId) -> bool {
        self.state
            .player
            .as_ref()
            .is_some_and(|p| p.knowledge.visited.contains(&place))
    }

    /// How well the player knows a person.
    pub fn person(&self, person: CharacterId) -> Level {
        self.level(&Subject::Person { person })
    }

    /// The worry a neighbourhood feels most, once heard of.
    pub fn top_worry(&self, hood: NeighborhoodId) -> Option<ContentKey> {
        self.concerns_of(hood).and_then(|v| v.into_iter().next())
    }

    /// The proposals the player has seen properly (`known`), in subject order.
    pub fn proposals(&self) -> Vec<Subject> {
        let Some(town) = self.town() else {
            return Vec::new();
        };
        // Every situational template on the table (open families join in F2b).
        let on_table = self
            .content
            .policies
            .values()
            .filter(|t| {
                t.tier == TierKey::Local
                    && t.unlock.is_some()
                    && crate::policy::unlocked(self.state, self.content, t, town.0)
            })
            .map(|t| Subject::Situational {
                town,
                template: t.id.clone(),
            });
        match self.state.player.as_ref() {
            Some(p) if !p.knowledge.lab_omniscient => {
                let mut v: Vec<Subject> = on_table
                    .filter(|s| p.knowledge.level(s) >= Level::Known)
                    .collect();
                v.extend(
                    p.knowledge
                        .entries
                        .iter()
                        .filter(|(s, e)| {
                            matches!(s, Subject::Proposal { .. }) && e.level >= Level::Known
                        })
                        .map(|(s, _)| s.clone()),
                );
                v.stable_sort();
                v
            }
            _ => on_table.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(n: u32) -> SimDate {
        SimDate(n)
    }

    fn person(n: u32) -> Subject {
        Subject::Person {
            person: CharacterId(n),
        }
    }

    fn lead(s: Subject, level: Level, since: u32) -> Lead {
        Lead {
            subject: s,
            level,
            key: "lead-test".into(),
            to: LeadTarget::Person {
                person: CharacterId(9),
            },
            since: d(since),
            source: Source::Lab,
        }
    }

    #[test]
    fn levels_only_rise_and_record_each_step() {
        let mut k = KnowledgeLedger::default();
        assert_eq!(k.level(&person(1)), Level::Unknown);
        assert!(k.learn(person(1), Level::Known, d(5), Source::Lab));
        assert!(!k.learn(person(1), Level::Heard, d(6), Source::Migrated));
        assert!(!k.learn(person(1), Level::Known, d(6), Source::Migrated));
        assert_eq!(k.level(&person(1)), Level::Known);
        let e = k.entry(&person(1)).unwrap();
        assert_eq!(
            e.learned.iter().map(|l| l.level).collect::<Vec<_>>(),
            vec![Level::Heard, Level::Known]
        );
        assert!(k.learn(person(1), Level::Detailed, d(9), Source::Migrated));
        let e = k.entry(&person(1)).unwrap();
        assert_eq!(e.learned.len(), 3);
        assert_eq!(e.learned[2].on, d(9));
        assert_eq!(e.learned[2].source, Source::Migrated);
        assert!(!k.learn(person(2), Level::Unknown, d(9), Source::Lab));
        assert!(k.entry(&person(2)).is_none());
    }

    #[test]
    fn readings_need_the_identity_first() {
        let mut k = KnowledgeLedger::default();
        let s = Subject::HoodConcerns {
            hood: NeighborhoodId(3),
        };
        let r = Reading {
            on: d(10),
            source: Source::Lab,
            values: vec![("concern.jobs".into(), 640)],
        };
        assert!(!k.read(s.clone(), r.clone()));
        k.learn(s.clone(), Level::Heard, d(1), Source::Lab);
        assert!(!k.read(s.clone(), r.clone()));
        k.learn(s.clone(), Level::Known, d(2), Source::Lab);
        assert!(k.read(s.clone(), r.clone()));
        assert_eq!(k.level(&s), Level::Detailed);
        assert_eq!(k.entry(&s).unwrap().reading.as_ref(), Some(&r));
        // A later reading replaces the number; the level history stays.
        let r2 = Reading { on: d(40), ..r };
        assert!(k.read(s.clone(), r2.clone()));
        assert_eq!(k.entry(&s).unwrap().reading.as_ref(), Some(&r2));
        assert_eq!(k.entry(&s).unwrap().learned.len(), 3);
    }

    #[test]
    fn leads_are_unique_capped_and_dropped_when_satisfied() {
        let mut k = KnowledgeLedger::default();
        assert!(k.lead(lead(person(1), Level::Known, 1), 3));
        assert!(!k.lead(lead(person(1), Level::Known, 2), 3), "duplicate");
        assert!(k.lead(lead(person(1), Level::Detailed, 2), 3));
        k.learn(person(2), Level::Known, d(1), Source::Lab);
        assert!(
            !k.lead(lead(person(2), Level::Heard, 3), 3),
            "already known"
        );
        assert!(k.lead(lead(person(3), Level::Heard, 4), 3));
        assert!(k.lead(lead(person(4), Level::Heard, 5), 3));
        assert_eq!(k.leads.len(), 3, "the oldest is dropped");
        assert_eq!(k.leads[0].subject, person(1));
        assert_eq!(k.leads[0].level, Level::Detailed);
        // Learning satisfies the leads at or below the new level.
        k.learn(person(1), Level::Detailed, d(6), Source::Lab);
        assert!(k.leads.iter().all(|l| l.subject != person(1)));
        assert_eq!(k.leads.len(), 2);
    }

    #[test]
    fn entering_a_zone_keeps_what_was_known() {
        let mut k = KnowledgeLedger::default();
        let a = MunicipalityId(0);
        let b = MunicipalityId(1);
        k.zone = Some(Zone::Town { town: a });
        k.learn(Subject::Broker { town: a }, Level::Known, d(1), Source::Lab);
        let primer = [Grant {
            subject: Subject::Broker { town: b },
            level: Level::Heard,
        }];
        k.enter_zone(
            Zone::Town { town: b },
            &primer,
            d(2),
            Source::Primer { party: None },
        );
        assert_eq!(k.zone, Some(Zone::Town { town: b }));
        assert_eq!(k.level(&Subject::Broker { town: a }), Level::Known);
        assert_eq!(k.level(&Subject::Broker { town: b }), Level::Heard);
    }

    #[test]
    fn seeing_the_notebook_marks_each_entry_at_its_level() {
        let mut k = KnowledgeLedger::default();
        k.learn(person(1), Level::Heard, d(1), Source::Lab);
        k.learn(person(2), Level::Known, d(1), Source::Lab);
        assert_eq!(k.entry(&person(1)).unwrap().seen, Level::Unknown);
        // Unseen entries serialize as before (no `seen` field).
        assert!(!serde_json::to_string(&k).unwrap().contains("seen"));
        assert_eq!(k.mark_seen(), 2);
        assert_eq!(k.mark_seen(), 0);
        assert_eq!(k.entry(&person(2)).unwrap().seen, Level::Known);
        // Learning more makes it new again, above what was seen.
        k.learn(person(1), Level::Known, d(2), Source::Lab);
        let e = k.entry(&person(1)).unwrap();
        assert_eq!((e.seen, e.level), (Level::Heard, Level::Known));
        let back: KnowledgeLedger =
            serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        assert_eq!(back, k);
    }

    #[test]
    fn the_ledger_round_trips_through_json_in_order() {
        let mut k = KnowledgeLedger {
            origin: LedgerOrigin::Profile {
                profile: "start.x".into(),
            },
            zone: Some(Zone::Town {
                town: MunicipalityId(2),
            }),
            ..Default::default()
        };
        k.learn(
            person(5),
            Level::Known,
            d(1),
            Source::Met {
                person: CharacterId(5),
            },
        );
        k.learn(
            Subject::PolicySupport {
                town: MunicipalityId(2),
                policy: PolicyRef::Template {
                    template: "policy.transit".into(),
                },
            },
            Level::Heard,
            d(1),
            Source::Start {
                profile: "start.x".into(),
            },
        );
        k.learn(
            Subject::Secret { hidden: 7 },
            Level::Heard,
            d(3),
            Source::Story { story: 4 },
        );
        k.lead(lead(person(6), Level::Known, 3), 24);
        k.visit(PlaceId(11));
        let j = serde_json::to_string(&k).unwrap();
        let back: KnowledgeLedger = serde_json::from_str(&j).unwrap();
        assert_eq!(back, k);
        // The serde default is an unseeded, empty ledger (older saves).
        let empty: KnowledgeLedger = serde_json::from_str(
            r#"{"origin":{"type":"unseeded"},"zone":null,"entries":[],"leads":[],"visited":[]}"#,
        )
        .unwrap();
        assert_eq!(empty, KnowledgeLedger::default());
    }

    fn said(by: u32, place: Option<u32>, on: u32) -> ClaimSource {
        ClaimSource {
            on: d(on),
            source: Source::Talk {
                person: CharacterId(by),
                topic: "topic.who_runs".into(),
            },
            circle: Circle {
                person: Some(CharacterId(by)),
                place: place.map(PlaceId),
                party: None,
            },
            first_hand: false,
        }
    }

    fn named(n: u32) -> ClaimValue {
        ClaimValue::Person {
            person: CharacterId(n),
        }
    }

    /// FALLIBLE_ANSWERS §4: one says, people agree (independent sources:
    /// not the same person or place), seen (first-hand); the belief is
    /// the claim with the most, derived, and a refuted claim is no belief.
    #[test]
    fn claims_derive_the_belief_and_refute_only_one() {
        let broker = Subject::Broker {
            town: MunicipalityId(0),
        };
        let mut k = KnowledgeLedger::default();
        assert!(k.belief(&broker).is_none());
        assert!(k.claim(broker.clone(), named(5), said(1, Some(3), 1)));
        // The same source again adds nothing.
        assert!(!k.claim(broker.clone(), named(5), said(1, Some(3), 2)));
        assert_eq!(k.belief(&broker), Some((&named(5), Confidence::OneSays)));
        // A colleague of the first (same workplace) repeats them: still one.
        k.claim(broker.clone(), named(6), said(2, Some(3), 3));
        k.claim(broker.clone(), named(5), said(4, Some(3), 4));
        assert_eq!(k.entry(&broker).unwrap().claims[0].independent(), 1);
        // Someone independent agrees: people agree, and it leads.
        k.claim(broker.clone(), named(6), said(7, Some(8), 5));
        assert_eq!(
            k.belief(&broker),
            Some((&named(6), Confidence::PeopleAgree))
        );
        // A background source counts as people agreeing.
        let bg = ClaimSource {
            on: d(1),
            source: Source::Migrated,
            circle: Circle::default(),
            first_hand: false,
        };
        assert!(bg.background());
        // Refuting the belief leaves the other claim, untouched.
        assert!(k.refute(&broker, &named(6), d(9), Source::Lab));
        assert!(!k.refute(&broker, &named(6), d(10), Source::Lab));
        let e = k.entry(&broker).unwrap();
        assert!(
            e.claims
                .iter()
                .find(|c| c.value == named(5))
                .unwrap()
                .refuted
                .is_none()
        );
        assert_eq!(k.belief(&broker), Some((&named(5), Confidence::OneSays)));
        // First-hand beats any number of people.
        let mut seen = said(5, None, 11);
        seen.first_hand = true;
        k.claim(broker.clone(), named(9), seen);
        assert_eq!(k.belief(&broker), Some((&named(9), Confidence::Seen)));
        // Claims survive the save.
        let j = serde_json::to_string(&k).unwrap();
        let back: KnowledgeLedger = serde_json::from_str(&j).unwrap();
        assert_eq!(back, k);
        // A subject with no claims writes none.
        let mut plain = KnowledgeLedger::default();
        plain.learn(person(1), Level::Known, d(1), Source::Lab);
        assert!(!serde_json::to_string(&plain).unwrap().contains("claims"));
    }
}
