//! Constitution primitives (DEC-017): tiers, bodies, offices, procedures, calendars, posts.

use super::*;
use mandate_core::StableSort;

// --- Constitution primitives (DEC-017) -----------------------------------------

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum TierKey {
    Local,
    Regional,
    National,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Power {
    ProposeOrdinance,
    ApproveOrdinance,
    Veto,
    Override,
    ProposeBudget,
    ApproveBudget,
    Appoint,
    SetLocalTaxes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[schemars(tag = "type", !remote)]
pub enum DecisionRule {
    Majority,
    Supermajority { num: u8, den: u8 },
    Unanimity,
}
mandate_core::internally_tagged!(DecisionRule, "type");

/// What a body's decision rules are taken of (its standing orders): a vote
/// of the body, and a veto override by it. Owner, 2026-12-15: "If you
/// don't vote you should just be absent." A member who casts no ballot (the
/// player, until they declare a vote, or after declaring an abstention) is
/// absent: counted neither yes nor no.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RuleBase {
    /// Every seat: an absent member counts against a bill as a no would
    /// (a majority of the whole body).
    #[default]
    Seats,
    /// The ballots cast: an absent member counts neither way (a majority
    /// of those voting).
    Cast,
}

impl RuleBase {
    /// The count the rule is taken of: `seats`, or the ballots `cast`.
    pub fn total(self, seats: u32, cast: u32) -> u32 {
        match self {
            RuleBase::Seats => seats,
            RuleBase::Cast => cast,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VotingRule {
    Plurality,
    TwoRound,
    RankedChoice,
    ListPr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Constituency {
    /// One seat per generated ward / district.
    Ward,
    /// The whole jurisdiction.
    AtLarge,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[schemars(tag = "type", !remote)]
pub enum Selection {
    Election {
        rule: VotingRule,
        constituency: Constituency,
    },
    AppointedBy {
        office: String,
    },
    ElectedByBody {
        body: String,
    },
}
mandate_core::internally_tagged!(Selection, "type");

/// A collective that holds seats (DEC-017): a council, an assembly, a
/// chamber. Its id is how procedures, content and saves refer to it (DEC-098:
/// no code names a body).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BodyDef {
    /// Unique across the constitution's tiers; at most [`PostKey::MAX`] bytes.
    pub id: String,
    pub name_key: String,
    /// The word for one member (`councillor`): Fluent `role-<member_key>`,
    /// and the role word content uses (topics, lines, conditions, nomination
    /// gates). Unique across the constitution, and never an office's id.
    pub member_key: String,
    pub selection: Selection,
    /// Seats of an at-large body (required when its constituency is
    /// `at_large`; a `ward` body has one seat per constituency).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seats: Option<u16>,
    pub term_years: u8,
    /// Its own election calendar (a chamber elected off the tier's cycle);
    /// default: the tier's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<ElectionCalendarDef>,
    pub decision: DecisionRule,
    /// What its decision rules count ([`RuleBase`]): its seats (default),
    /// or the ballots cast.
    #[serde(default, skip_serializing_if = "is_seats")]
    pub counts: RuleBase,
    pub powers: Vec<Power>,
    /// Where members work: a place kind (`places.jsonc` `key`).
    pub works_at: String,
}

fn is_seats(b: &RuleBase) -> bool {
    *b == RuleBase::Seats
}

/// A single-holder office (DEC-017). Its id is also its role word (`mayor`):
/// Fluent `role-<id>`, and the word content uses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfficeDef {
    /// Unique across the constitution's tiers; at most [`PostKey::MAX`] bytes.
    pub id: String,
    pub name_key: String,
    pub selection: Selection,
    pub term_years: u8,
    #[serde(default)]
    pub term_limit: Option<u8>,
    /// Its own election calendar (an office elected off the tier's cycle);
    /// default: the tier's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<ElectionCalendarDef>,
    /// How a party chooses its candidate for the office (DEC-015): who
    /// decides when a member challenges the party's sitting holder. None:
    /// the party backs its holder and takes no challenge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate_selection: Option<CandidateSelection>,
    pub powers: Vec<Power>,
    /// Where the holder works: a place kind (`places.jsonc` `key`).
    pub works_at: String,
}

/// Candidate selection (DEC-015): who chooses a party's candidate when a
/// member challenges its sitting holder (owner, 2026-12-16, decision 4).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CandidateSelection {
    /// The party's voters in the jurisdiction, at the ballot box.
    OpenPrimary,
    /// The party's members.
    PartyMembers,
    /// The party's leadership.
    PartyLeadership,
}

impl CandidateSelection {
    /// Its word in content and Fluent keys (`primary-method-<word>`).
    pub fn word(self) -> &'static str {
        match self {
            CandidateSelection::OpenPrimary => "open_primary",
            CandidateSelection::PartyMembers => "party_members",
            CandidateSelection::PartyLeadership => "party_leadership",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[schemars(tag = "type", !remote)]
pub enum StageDef {
    /// A vote of a body under a decision rule.
    Vote { body: String, rule: DecisionRule },
    /// An office signs or vetoes; a veto may be overridden by a body.
    Sign {
        office: String,
        override_body: Option<String>,
        override_rule: Option<DecisionRule>,
        /// What becomes of a bill its signer neither signs nor vetoes by
        /// the stage's day ([`Unsigned`]; default: it becomes law).
        #[serde(default)]
        unsigned: Unsigned,
    },
}
mandate_core::internally_tagged!(StageDef, "type");

/// What becomes of a bill the signing office's holder neither signs nor
/// vetoes by the stage's day (owner, 2026-12-16: a player who holds the
/// office and declares nothing is absent, as with votes; the bill goes on
/// by the constitution's rule for an unsigned bill).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Unsigned {
    /// It becomes law without the signature.
    #[default]
    BecomesLaw,
    /// It dies (a pocket veto), and no override is possible.
    PocketVeto,
}

impl Unsigned {
    /// Its word (`becomes_law` | `pocket_veto`), for views and Fluent keys.
    pub fn key(self) -> &'static str {
        match self {
            Unsigned::BecomesLaw => "becomes_law",
            Unsigned::PocketVeto => "pocket_veto",
        }
    }
}

/// The procedure ids the engine runs: every tier defines both (a contract
/// with the engine, DEC-098). Law-making follows `ordinance`; its first
/// `vote` stage names the tier's legislature and its `sign` stage the
/// tier's executive.
pub const ENGINE_PROCEDURES: [&str; 2] = ["ordinance", "budget"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcedureDef {
    /// `ordinance` or `budget` ([`ENGINE_PROCEDURES`]).
    pub id: String,
    /// Days between introduction and the first stage (deliberation).
    pub deliberation_days: u16,
    pub stages: Vec<StageDef>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TierDef {
    pub tier: TierKey,
    pub bodies: Vec<BodyDef>,
    pub offices: Vec<OfficeDef>,
    pub procedures: Vec<ProcedureDef>,
    /// Sub-national balanced-budget rule.
    #[serde(default)]
    pub balanced_budget: bool,
    /// When this tier's elections happen (its elected bodies and offices,
    /// unless one has its own `calendar`).
    #[serde(default)]
    pub elections: Option<ElectionCalendarDef>,
    /// Who takes over a treasury of this tier that cannot pay (DEC-115):
    /// none, and it borrows whatever it owes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insolvency: Option<InsolvencyDef>,
}

/// A treasury that cannot pay is taken over by a tier above (DEC-115,
/// DEC-098: by constitution ids, never an office's name in code).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsolvencyDef {
    /// The tier that steps in (a tier above this one).
    pub by: TierKey,
    /// The post of that tier that sends the administrator (an office's or
    /// a body's id): the role word the text names.
    pub administrator: String,
    /// Holders of posts of this tier with this power lose them the day the
    /// tier above steps in (the executive that ran the books).
    pub removes: Power,
}

/// Whether a tier votes on the same day as a higher tier (DEC-071: turnout).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ElectionTiming {
    Concurrent,
    Standalone,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElectionCalendarDef {
    pub month: u8,
    pub day: u8,
    /// Elections fall in years where `year % term_years == cycle_offset`.
    pub cycle_offset: u8,
    pub campaign_weeks: u8,
    pub timing: ElectionTiming,
    /// Party labels appear on the ballot (otherwise a nonpartisan race).
    pub partisan_ballot: bool,
    /// The election law's recount rule (STAGED_ARCS §8 item 11): who may
    /// ask for the votes to be counted again, and what a court does with a
    /// count too close to tell. Without one, a count stands as declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recount: Option<RecountRuleDef>,
}

/// A recount rule (the election law, as data): a candidate beaten by less
/// than `margin` of the votes cast may ask, within `request_days` of the
/// count, for the votes to be counted again; the recount is held
/// `count_days` after it is asked for. Once it is counted, a candidate may
/// petition a court within `petition_days`: the court orders the election
/// re-run where the ballots in dispute at the recount are at least the
/// margin between the two (the count cannot tell who won), and the seat is
/// fought again `rerun_days` after the order. Else it dismisses the
/// petition, and the count stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecountRuleDef {
    /// The largest margin a recount may be asked for, as a share of the
    /// votes cast (0..1): 0.01 is a point.
    pub margin: f64,
    pub request_days: u16,
    pub count_days: u16,
    pub petition_days: u16,
    pub rerun_days: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConstitutionDef {
    pub id: ContentKey,
    pub name_key: String,
    pub tiers: Vec<TierDef>,
    /// The career ladder: the summit and the acts (DEC-098; DEC-004).
    pub career: CareerLadderDef,
}

/// The career ladder (DEC-098; audit §7.5). Acts are not tiers: the summit
/// is one office, an act of its own. Validation checks that the player has
/// a path to the summit (DEC-017).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CareerLadderDef {
    /// The office (or body) at the top of a career.
    pub summit: String,
    /// The acts of a career, in order.
    pub acts: Vec<ActDef>,
}

/// One act of a career: every post of a tier (less `except`), or the named
/// posts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActDef {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<TierKey>,
    /// Posts of `tier` that belong to a later act (body or office ids).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except: Vec<String>,
    /// The act's posts (body or office ids), when it is not a whole tier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub posts: Vec<String>,
}

impl ActDef {
    /// Whether a post (body or office id) of tier `tier` belongs to this act.
    pub fn covers(&self, tier: TierKey, id: &str) -> bool {
        self.posts.iter().any(|p| p == id)
            || (self.tier == Some(tier) && !self.except.iter().any(|p| p == id))
    }
}

impl ConstitutionDef {
    pub fn tier(&self, t: TierKey) -> Option<&TierDef> {
        self.tiers.iter().find(|x| x.tier == t)
    }

    /// A body or an office by id, on whichever tier (ids are unique across
    /// tiers).
    pub fn post(&self, id: &str) -> Option<(TierKey, PostRef<'_>)> {
        self.tiers.iter().find_map(|t| {
            t.body(id)
                .map(PostRef::Body)
                .or_else(|| t.office(id).map(PostRef::Office))
                .map(|p| (t.tier, p))
        })
    }

    /// The role words of every post: each body's `member_key`, then each
    /// office's id, tier by tier.
    pub fn role_words(&self) -> Vec<&str> {
        self.tiers
            .iter()
            .flat_map(|t| {
                t.bodies
                    .iter()
                    .map(|b| b.member_key.as_str())
                    .chain(t.offices.iter().map(|o| o.id.as_str()))
            })
            .collect()
    }

    /// The post a role word names: a body (by its `member_key`) or an office.
    pub fn post_of_word(&self, word: &str) -> Option<(TierKey, PostRef<'_>)> {
        self.tiers.iter().find_map(|t| {
            t.bodies
                .iter()
                .find(|b| b.member_key == word)
                .map(PostRef::Body)
                .or_else(|| t.office(word).map(PostRef::Office))
                .map(|p| (t.tier, p))
        })
    }

    /// The act a post (body or office id) of `tier` belongs to.
    pub fn act_of(&self, tier: TierKey, id: &str) -> Option<&ActDef> {
        self.career.acts.iter().find(|a| a.covers(tier, id))
    }

    /// The derived career ladder (audit §7.5): tier by tier (local,
    /// regional, national), seats before offices within a tier.
    pub fn ladder(&self) -> Vec<(TierKey, PostRef<'_>)> {
        let mut tiers: Vec<&TierDef> = self.tiers.iter().collect();
        tiers.stable_sort_by_key(|t| t.tier);
        tiers
            .into_iter()
            .flat_map(|t| t.posts().map(move |p| (t.tier, p)))
            .collect()
    }
}

/// A body or an office of a constitution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PostRef<'a> {
    Body(&'a BodyDef),
    Office(&'a OfficeDef),
}

impl<'a> PostRef<'a> {
    pub fn id(self) -> &'a str {
        match self {
            PostRef::Body(b) => &b.id,
            PostRef::Office(o) => &o.id,
        }
    }
    /// The role word: a body's `member_key`, an office's id.
    pub fn word(self) -> &'a str {
        match self {
            PostRef::Body(b) => &b.member_key,
            PostRef::Office(o) => &o.id,
        }
    }
    pub fn name_key(self) -> &'a str {
        match self {
            PostRef::Body(b) => &b.name_key,
            PostRef::Office(o) => &o.name_key,
        }
    }
    pub fn selection(self) -> &'a Selection {
        match self {
            PostRef::Body(b) => &b.selection,
            PostRef::Office(o) => &o.selection,
        }
    }
    pub fn powers(self) -> &'a [Power] {
        match self {
            PostRef::Body(b) => &b.powers,
            PostRef::Office(o) => &o.powers,
        }
    }
    pub fn term_years(self) -> u8 {
        match self {
            PostRef::Body(b) => b.term_years,
            PostRef::Office(o) => o.term_years,
        }
    }
    /// A body has no term limit; an office may.
    pub fn term_limit(self) -> Option<u8> {
        match self {
            PostRef::Body(_) => None,
            PostRef::Office(o) => o.term_limit,
        }
    }
    /// How a party chooses its candidate for it, when a member challenges
    /// the holder (DEC-015): offices only.
    pub fn candidate_selection(self) -> Option<CandidateSelection> {
        match self {
            PostRef::Body(_) => None,
            PostRef::Office(o) => o.candidate_selection,
        }
    }
    /// The post's own election calendar, if it has one.
    pub fn calendar(self) -> Option<&'a ElectionCalendarDef> {
        match self {
            PostRef::Body(b) => b.calendar.as_ref(),
            PostRef::Office(o) => o.calendar.as_ref(),
        }
    }
    pub fn works_at(self) -> &'a str {
        match self {
            PostRef::Body(b) => &b.works_at,
            PostRef::Office(o) => &o.works_at,
        }
    }
    /// Chosen by the voters (an election, not an appointment).
    pub fn elected(self) -> bool {
        matches!(self.selection(), Selection::Election { .. })
    }
    /// Its election's constituency, if the voters choose it.
    pub fn constituency(self) -> Option<Constituency> {
        match self.selection() {
            Selection::Election { constituency, .. } => Some(*constituency),
            _ => None,
        }
    }
}

/// A constitution id (a body's or an office's) carried by a post, copied
/// freely: at most [`PostKey::MAX`] bytes, saved as a plain string.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PostKey {
    len: u8,
    bytes: [u8; PostKey::MAX],
}

impl PostKey {
    /// The longest body or office id (validation refuses longer ones).
    pub const MAX: usize = 31;

    /// `None` when `s` is empty or longer than [`PostKey::MAX`] bytes.
    pub fn new(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.is_empty() || b.len() > Self::MAX {
            return None;
        }
        let mut bytes = [0u8; Self::MAX];
        bytes[..b.len()].copy_from_slice(b);
        Some(Self {
            len: b.len() as u8,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or_default()
    }
}

impl PartialOrd for PostKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PostKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialEq<str> for PostKey {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<String> for PostKey {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other
    }
}

impl std::fmt::Debug for PostKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

impl std::fmt::Display for PostKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PostKey {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PostKey {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        PostKey::new(&s).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "`{s}` is not a body or office id (1 to {} bytes)",
                PostKey::MAX
            ))
        })
    }
}

impl TierDef {
    pub fn procedure(&self, id: &str) -> Option<&ProcedureDef> {
        self.procedures.iter().find(|p| p.id == id)
    }
    pub fn body(&self, id: &str) -> Option<&BodyDef> {
        self.bodies.iter().find(|b| b.id == id)
    }
    pub fn office(&self, id: &str) -> Option<&OfficeDef> {
        self.offices.iter().find(|o| o.id == id)
    }
    /// Every post of the tier: its bodies, then its offices.
    pub fn posts(&self) -> impl Iterator<Item = PostRef<'_>> {
        self.bodies
            .iter()
            .map(PostRef::Body)
            .chain(self.offices.iter().map(PostRef::Office))
    }
    /// The tier's legislature: the body of the `ordinance` procedure's first
    /// `vote` stage (by procedure, never by name; DEC-098).
    pub fn legislature(&self) -> Option<&BodyDef> {
        self.procedure("ordinance")?
            .stages
            .iter()
            .find_map(|s| match s {
                StageDef::Vote { body, .. } => self.body(body),
                StageDef::Sign { .. } => None,
            })
    }
    /// The tier's executive: the office of the `ordinance` procedure's
    /// `sign` stage.
    pub fn executive(&self) -> Option<&OfficeDef> {
        self.procedure("ordinance")?
            .stages
            .iter()
            .find_map(|s| match s {
                StageDef::Sign { office, .. } => self.office(office),
                StageDef::Vote { .. } => None,
            })
    }
    /// Which body or office holds a power (first match; REQ-009: no archetype names).
    pub fn holder_of(&self, p: Power) -> Option<&str> {
        self.offices
            .iter()
            .find(|o| o.powers.contains(&p))
            .map(|o| o.id.as_str())
            .or_else(|| {
                self.bodies
                    .iter()
                    .find(|b| b.powers.contains(&p))
                    .map(|b| b.id.as_str())
            })
    }
}
