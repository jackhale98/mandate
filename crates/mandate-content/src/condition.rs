//! One condition language (DEC-098 §5, task U1; M6_ENGINE_CONTRACTS §2.4,
//! §3.3 and §4). Dilemma triggers, goal conditions, arc raises and
//! advances, policy unlocks, conversation topics, lines and voices,
//! overheard lines and visit verbs all write the same [`Condition`]: one
//! type here, one evaluator (`mandate_sim::condition`), and one validator
//! ([`check`]), whose table ([`ConditionUse::provides`] against
//! [`Condition::needs`]) says where each variant is allowed.
//!
//! **Spellings.** The narrative language named cast actors `role`; the
//! situation language named slots `slot`. They are one field, `slot`, and
//! `role` still parses (a serde alias, and the generated schema accepts
//! it). `live_crisis` is the old spelling of a `crisis` without a `kind`.
//! A `concern` with one `concern` (the dilemma spelling) and a `concern`
//! with `concerns` (the conversation spelling) are one worry condition
//! whose defaults follow the spelling ([`Condition::worry`]).
//!
//! **Tiers (DEC-098).** Each variant is tier-generic or local-only
//! ([`Condition::tier`]): a local-only one reads a town's state and never
//! holds for a region or the nation; a non-local item may use only
//! tier-generic conditions.
//!
//! **Arguments.** Each variant documents the Fluent arguments it provides
//! when it holds ([`Condition::provides`]); triggers ignore them, lines use
//! them.
//!
//! Adding a condition: `docs/development/EXTENDING.md`, "Adding a condition".

use crate::bundle::ContentBundle;
use crate::conversation::{AboutKind, ConcernOf, SubjectRef};
use crate::knowledge::Level;
use crate::narrative::{LawStatus, SubjectDef, TrackKey};
use crate::policy_family::SlotKind;
use crate::routines::DayPart;
use crate::types::{ContentKey, HazardKey, Indicator, Power, SectorDriver, TierKey};
use crate::validate::Issue;
use mandate_core::CollectBTree;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A condition on live state: the jurisdiction's situation, the player, a
/// person in a slot (a cast role, or a conversation's `speaker`, `about`,
/// `player`), a conversation, or where something is said or done.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[schemars(tag = "type", !remote, transform = old_spellings)]
pub enum Condition {
    // --- The town's situation (local-only) ------------------------------------------
    /// A live crisis in the town (`crises.jsonc`; of this kind, if given) at
    /// least `min_severity` severe: `$crisis_key` (the most severe such
    /// crisis). `live_crisis` is the old spelling without a kind.
    #[serde(alias = "live_crisis")]
    Crisis {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<ContentKey>,
        #[serde(default)]
        min_severity: f64,
    },
    /// An engine indicator of the town within [min, max].
    Indicator {
        indicator: Indicator,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// One worry condition, felt or measured, of the town or a
    /// neighbourhood: one of the listed concerns (`concern`, or any of
    /// `concerns`) is among the `top` strongest worries `of` the town
    /// (default), the speaker's home neighbourhood, the neighbourhood here,
    /// or any neighbourhood of the jurisdiction (`any_area`), `by` how residents feel them (`felt`, as the notebook ranks
    /// them) or by their measured levels (`measured`; the town's are its
    /// priorities, its three strongest, kept with its character). Defaults
    /// follow the spelling: with one `concern`, measured, top 3 (the dilemma
    /// spelling); with `concerns`, felt, top 1 (the conversation spelling).
    /// Gives `$concern_key` (the name) and `$concern_talk_key` (the noun
    /// phrase of talk) of the strongest listed worry that holds.
    Concern {
        #[serde(default, skip_serializing_if = "is_town")]
        of: ConcernOf,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        concern: Option<ContentKey>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        concerns: Vec<ContentKey>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        top: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<Worry>,
    },
    /// The town has a defining industry (with one of these drivers, if
    /// given): `$industry_key` (the sector as residents name it).
    Industry {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        drivers: Option<Vec<SectorDriver>>,
    },
    /// A plant closed in the town within this many months (the event log):
    /// `$industry_key` (the closed plant's sector), `$jobs`.
    PlantClosure { within_months: u16 },
    /// The town felt a drought within this many months (the environment's
    /// mark: a drought damages no homes, so `disaster` with a `hazard`
    /// never reads one; small notes 6).
    Drought { within_months: u16 },
    /// A disaster struck the town within this many months; with `hazard`,
    /// one of that kind whose damage is not yet repaired (the environment's
    /// footprint: a strike that damaged no home does not count). With
    /// `except` (and no `hazard`), the latest strike in that time that
    /// damaged homes (the footprint again: never a spell of heat or a drought) was of
    /// none of these kinds: a disaster another arc tells is left to it
    /// (STAGED_ARCS A6). Gives `$hazard` (`storm`, `wildfire`,
    /// `earthquake`, `flood`, `subsidence`) when the strike is
    /// known.
    Disaster {
        within_months: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hazard: Option<HazardKey>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        except: Vec<HazardKey>,
    },
    /// A law of one of these templates is in force or being built in the
    /// town (`absent`: none is).
    LawInForce {
        templates: Vec<ContentKey>,
        #[serde(default)]
        absent: bool,
    },
    /// The town has this water (`any`: also a waterfront neighbourhood here).
    Water { feature: WaterFeature },
    /// No water at all: no river, no coast, no waterfront here.
    Dry,
    /// The town has a power broker: `$broker`.
    Broker,
    /// The player has a named rival in the town: `$rival`.
    Rival,
    // --- How power is held (DEC-117, local-only) --------------------------------------
    /// The town's power shape (`power_shapes.jsonc`) is (or is not) one of
    /// these: `$shape_key`. The truth, so it frames and decides like any
    /// situation; it is never the player's belief.
    PowerShape {
        shapes: Vec<ContentKey>,
        #[serde(default = "yes")]
        is: bool,
    },
    /// The share of the seats of the town's legislature (the constitution's)
    /// held by one party within [min, max] (0..1): the party of the
    /// executive office's holder, or the largest party.
    SeatShare {
        party: SeatParty,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// At least `min` organisation leaders in the town (`stake`: any with a
    /// stake at all, or a stake in the town's industry or live crisis).
    #[serde(alias = "organizations")]
    Organisations {
        min: u32,
        #[serde(default)]
        stake: OrgStake,
    },
    /// At least `min` people of one family name hold posts or lead
    /// organisations in the town.
    KinInPosts { min: u32 },
    /// A paper of the town's own (not social media) reaches at least
    /// `reach_min` of its adults.
    Outlet { reach_min: f64 },
    /// Asked who runs things, the speaker would say that nobody does
    /// (their belief, FALLIBLE_ANSWERS §3; `is: false`: they would name
    /// someone). Needs a conversation.
    BelievesNobody {
        #[serde(default = "yes")]
        is: bool,
    },
    /// The rival's record of visible work within [min, max] (0..1): `$rival`.
    RivalRecord {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// A scandal running in the town (DEC-034) about this subject:
    /// `$subject` (their name), `$fact_key`.
    Scandal {
        #[serde(default)]
        about: HeardSubject,
    },
    /// A story about the town within the last eight weeks (an overheard line
    /// retells it: `$outlet_key`, `$headline_key` and the headline's own
    /// arguments, added by the protocol).
    Headline,
    /// The player's name recognition among the residents here within
    /// [min, max] (0..1): `$player`.
    PlayerAwareness {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// Approval of the player among the residents here (−1..1) within
    /// [min, max]; only where at least a fifth know them: `$player`.
    PlayerApproval {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The industry of the place here (its kind's `sector`) is shedding jobs
    /// in its town, at least `min` of the way to full shedding
    /// (`visit.outlook`: 0 just below `shedding`, 1 at `shed_full`):
    /// `$industry_key`.
    Shedding {
        #[serde(default)]
        min: f64,
    },
    /// Someone of one of these occupations is here now (people's routines;
    /// not the player).
    Present { occupations: Vec<ContentKey> },
    // --- Time and the calendar (tier-generic) ---------------------------------------
    /// It is one of these parts of the player's day.
    DayPart { parts: Vec<DayPart> },
    /// The jurisdiction is in this phase: a campaign for one of its posts is
    /// running (`campaign`), or none is (`governing`).
    Phase { phase: Phase },
    /// The player's next election is within this many days.
    ElectionWithin { days: u32 },
    /// At least this many months since play began.
    MonthsInPlay { min: u32 },
    // --- The player (tier-generic) --------------------------------------------------
    /// The player is (or is not) standing in a running campaign.
    Campaigning {
        #[serde(default = "yes")]
        is: bool,
    },
    /// The player holds one of these posts (DEC-098): role words (a body's
    /// `member_key` or an office's id, from the run's constitution), `any`
    /// (any post) or `none` (out of office). `role` is the one-word
    /// spelling (`{ "type": "office", "role": "councillor" }`).
    Office {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        posts: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<String>,
    },
    /// The player holds a post for this jurisdiction whose constitution
    /// lists this power (read through the constitution, never an office's
    /// name: `requires_power`).
    HoldsPower { power: Power },
    /// A track within [min, max].
    Track {
        track: TrackKey,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The player's campaign funds within [min, max] (currency units).
    Money {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The player answered `template` (with `option`, if given; a default
    /// that happened counts) between `min_days` and `max_days` ago
    /// (ENGAGEMENT §4.4: consequences of the player's own choices). Roles in
    /// `same_cast` are cast as they were in that decision.
    Answered {
        template: ContentKey,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        option: Option<String>,
        #[serde(default)]
        min_days: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_days: Option<u32>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        same_cast: Vec<String>,
    },
    /// The player sponsored a law of this status, between `min_age_days`
    /// and `max_age_days` old (since enacted; a pending bill since it was
    /// introduced): the law cast in `slot`, or any. `chance` is the share of
    /// such laws that count, a keyed draw per law and condition, so the same
    /// law always gives the same answer (ENGAGEMENT §4.4, §4.7).
    SponsoredLaw {
        #[serde(default)]
        status: LawStatus,
        #[serde(default)]
        min_age_days: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_age_days: Option<u32>,
        #[serde(default = "one")]
        chance: f64,
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
    },
    /// The player knows the subject at least this well (DEC-091; default
    /// `heard`), its roles from the cast. A subject naming several places
    /// holds if any is known. Framing only (refused where a condition
    /// decides whether something happens: the world does not wait for the
    /// player).
    Knows {
        subject: SubjectDef,
        #[serde(default = "heard")]
        min: Level,
    },
    /// The player's ledger (DEC-091) holds the subject, named from the
    /// conversation, within [min, max]: the subject's arguments. Framing
    /// only.
    PlayerKnows {
        subject: SubjectRef,
        #[serde(default)]
        min: Option<Level>,
        #[serde(default)]
        max: Option<Level>,
    },
    // --- A person in a slot (tier-generic unless noted) -----------------------------
    /// The person in the slot has one of these roles: occupation ids, or
    /// role words of the constitution's posts (a body's `member_key`, an
    /// office's id; DEC-098). With `is: false` it holds when they have none
    /// of these roles (so a general line can leave a role to its own lines).
    Occupation {
        #[serde(alias = "role")]
        slot: String,
        occupations: Vec<ContentKey>,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        is: bool,
    },
    /// The person in the slot has one of these traits.
    Trait {
        #[serde(alias = "role")]
        slot: String,
        traits: Vec<ContentKey>,
    },
    /// A personality axis of the person in the slot within [min, max] (0..1).
    Personality {
        #[serde(alias = "role")]
        slot: String,
        axis: String,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The person in the slot holds this goal (DEC-032).
    Goal {
        #[serde(alias = "role")]
        slot: String,
        goal: ContentKey,
    },
    /// Their opinion of the player within [min, max] (−100..100).
    Opinion {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// Their trust in the player within [min, max] (0..1).
    Trust {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// They remember the player doing one of these (memory kinds; the most
    /// salient): `$memory_key`, `$subject_key`, `$subject_kind`, `$year`.
    Remembers {
        #[serde(alias = "role")]
        slot: String,
        kinds: Vec<String>,
    },
    /// The player owes them a favour (or, `owed_to_player`, the reverse): `$n`.
    /// With `is: false`, none is owed (the debt was paid, or never was).
    Favour {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default)]
        owed_to_player: bool,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        is: bool,
    },
    /// The person in the slot has a bill before the body that the player
    /// can still vote on, and a yes would cost the player: their ward leans
    /// against it, their party's line is against it, or a promise they hold
    /// forbids it (the first bind that holds). Their bill is one they
    /// sponsor (in id order) and, with `taken_up`, one they take up: a bill
    /// of anyone's that they back (their values lean for it), the one they
    /// want most first. The first such bill that costs. `$law_key` (the
    /// bill's template), `$bind` (`seat`, `party` or `promise`).
    BillCosts {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        taken_up: bool,
    },
    /// They have (or have not) met the player before now: talked with them
    /// (a line of theirs in the conversation guard), or met them on an
    /// earlier day (a `met` memory). Meeting a passer-by today is not
    /// having met them before.
    Met {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "yes")]
        is: bool,
    },
    /// How well they know the player's face (DEC-114 §5): at least
    /// `at_least` (`face`, `nod`, `ours`), or, with `is: false`, less.
    /// Familiarity is a deed (presence, `BEING_THERE.md` §6.2), so it may
    /// choose a line; content names a word, never a number.
    Familiar {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "face")]
        at_least: Familiarity,
        #[serde(default = "yes")]
        is: bool,
    },
    /// They are (or are not) the town's power broker (local-only). When
    /// they are: `$broker`, `$broker_place`, `$stake_key`.
    IsBroker {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "yes")]
        is: bool,
    },
    /// They are (or are not) the player's rival in the town (local-only).
    /// When they are: `$rival`.
    IsRival {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "yes")]
        is: bool,
    },
    /// The person in the slot is (or is not) a former officeholder: out of
    /// office now, having held a post of the constitution before (M6 note
    /// 16; any tier). When they are: `$former_post_key` (their last post as
    /// talk names it, "a councillor", "the mayor"), `$former_role_key`
    /// (its role word, `role-<word>`) and `$former_years` (their years in
    /// elected office in all).
    FormerOfficeholder {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "yes")]
        is: bool,
    },
    /// The player's party line on the bill cast in `slot` runs against the
    /// mood of the player's ward.
    PartyLineAgainstWard {
        #[serde(alias = "role")]
        slot: String,
    },
    /// The player can still declare a vote on the bill cast in `slot`.
    CanVote {
        #[serde(alias = "role")]
        slot: String,
    },
    // --- A conversation (tier-generic) ----------------------------------------------
    /// The speaker would tell the player at least `min` about the subject
    /// (what they know, capped by discretion): the subject's arguments.
    Tells { subject: SubjectRef, min: Level },
    /// The speaker's voice (`talk_voices`) is one of these, so a line (an
    /// opener) follows the voice the closers use. Not allowed in a voice's
    /// own conditions.
    Voice { voices: Vec<ContentKey> },
    /// What the conversation is about (the `about` subject): one of these
    /// kinds (empty: any subject); for a place, one of `places` (place kinds;
    /// empty: any) and, if `workplace` is given, the speaker's own
    /// workplace (`true`) or not (`false`): where they work, or where their
    /// post sits; for a neighbourhood, if `home` is given, the speaker's home
    /// (`true`) or not, if `office` is given, inside the jurisdiction or
    /// district of a post the speaker holds (`true`) or not, if `works` is
    /// given, where the speaker works (`true`) or not, if `here` is given,
    /// where the conversation happens (`true`) or not, and if `tied` is
    /// given, any of those four (`true`) or none of them (`false`: somewhere
    /// the speaker has no reason to know). With `is: false` it holds when
    /// the subject is not that (or there is none).
    About {
        #[serde(default)]
        kinds: Vec<AboutKind>,
        #[serde(default)]
        places: Vec<String>,
        #[serde(default)]
        workplace: Option<bool>,
        #[serde(default)]
        home: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        office: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        works: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        here: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tied: Option<bool>,
        #[serde(default = "yes")]
        is: bool,
    },
    // --- A policy family's bound slots (local-only; F1, DEC-092) -------------------
    /// This concern is among the `top` worries (measured) of the
    /// neighbourhood bound to `slot`.
    HoodConcern {
        #[serde(alias = "role")]
        slot: String,
        concern: ContentKey,
        #[serde(default = "three")]
        top: u8,
    },
    /// The neighbourhood bound to `slot` is exposed to this hazard at least
    /// `min` (0..1; DEC-090 D8).
    HoodHazard {
        #[serde(alias = "role")]
        slot: String,
        hazard: HazardKey,
        min: f64,
    },
    /// The sector bound to `slot` has lost at least `min` of its jobs in the
    /// jurisdiction since the baseline (E1; a share, 0..1).
    SectorDecline {
        #[serde(alias = "role")]
        slot: String,
        min: f64,
    },
    /// The place bound to `slot` is open (DEC-090 D3).
    PlaceOpen {
        #[serde(alias = "role")]
        slot: String,
    },
    /// The place bound to `slot` has closed.
    PlaceClosed {
        #[serde(alias = "role")]
        slot: String,
    },
    // --- Staged arcs (DEC-109; tier-generic) ------------------------------------------
    /// A run of this arc is at one of these stages (any, if empty) in the
    /// jurisdiction: for overheard lines, topics and whatever holds while a
    /// stage does. With `here`, only where that role of the run is: its
    /// place, or a place or street in its area.
    Arc {
        arc: ContentKey,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        stages: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        here: Option<String>,
        /// Only a run with one of these marks (what was done in it).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<String>,
    },
    /// The run has (or has not) this mark. Inside an arc only.
    ArcMark {
        mark: String,
        #[serde(default = "yes")]
        is: bool,
    },
    /// The run finished a scene (DEC-112) whose outcome is one of
    /// `outcomes` (`won`, `split`, `lost`, `absent`; any, if empty) and
    /// whose result (Σ weight × change in lean, per mille) is within
    /// [`min_pm`, `max_pm`]: the scene the player played, read where the
    /// ending is decided. `beat` (`<stage>.<beat>`) names one scene of
    /// the arc; omitted, the latest. Inside an arc only.
    ArcScene {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        beat: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        outcomes: Vec<crate::exchange::Outcome>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_pm: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_pm: Option<i32>,
    },
    /// The run's heat within [min, max] (0..1). Inside an arc only.
    ArcHeat {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// Days since the run's current stage was entered, within [min, max].
    /// Inside an arc only.
    ArcDays {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The share of the residents of the area cast in `slot` who are
    /// staying elsewhere after a disaster, within [min, max] (0..1; without
    /// bounds it always holds): `$away` (people). Inside an arc only.
    Displaced {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The share of the homes damaged in the area cast in `slot` when the
    /// arc was raised that are repaired, within [min, max] (0..1; without
    /// bounds it always holds): `$homes` (damaged then), `$repaired`.
    /// Inside an arc only.
    Recovered {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The last run of this arc in the jurisdiction that reached a turn
    /// reached it at this stage (`is: false`: at another, or none has).
    /// Climax memory by variant: the same turn does not come two years
    /// running. Inside an arc only.
    ArcLastTurn {
        stage: String,
        #[serde(default = "yes")]
        is: bool,
    },
    // --- The budget and the body that votes it (DEC-109; tier-generic) --------------
    /// Days until the jurisdiction's budget year turns (its treasury closes
    /// its books), within [min, max]: the budget calendar.
    BudgetYear {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The balance of the jurisdiction's treasury over its last closed
    /// budget year, as a share of that year's revenue, within [min, max]
    /// (negative: it spent more than it took; no closed year reads 0;
    /// without bounds it always holds): `$books` (`short`, `over` or
    /// `level`: beyond a hundredth either way) and `$gap` (the share in
    /// whole per cent, never negative).
    BudgetBalance {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The jurisdiction's treasury on the fiscal ladder (DEC-115): its step
    /// at least `from` and at most `to` (either may be left out), and its
    /// debt over its yearly budget within [min, max]. Gives `$step` (the
    /// step's key), `$debt` (the debt in whole per cent of a year's
    /// budget), `$spread` (what lenders charge over the tier's own, in
    /// hundredths of a point), `$rate` and `$cut` (what the last budget
    /// year raised the rates and cut services by, in per cent) and
    /// `$laws` (the programmes that took the money).
    Fiscal {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<crate::types::FiscalStep>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<crate::types::FiscalStep>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
    },
    /// A case in the jurisdiction's accounts (finance; STAGED_ARCS §8 item
    /// 7): money that went missing within the audit's `open_days`, the
    /// latest such. `found`: the audit (or an inquiry) has found it, or
    /// (`false`) not yet; `inquiry`: an inquiry has been called; `finding`:
    /// what the inquiry found (`pending` while none has reported); what
    /// went missing as a share of a year's budget within [min, max]. A
    /// field left out always holds. Gives `$missing` (in thousands, whole),
    /// `$missing_share` (per cent of a year's budget, at least 1), `$found`
    /// and `$inquiry` (`yes` or `no`) and `$finding` (`pending`, `theft`,
    /// `error`).
    Case {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        found: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        inquiry: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finding: Option<CaseFinding>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
    },
    /// A hidden fact (DEC-030, DEC-034) of this `kind` about the person
    /// cast in `slot` (a politician): one exists (`is: false`: none does);
    /// with `out`, one that has come out in public (a story broke about
    /// it), or (`false`) one still hidden. It reads the facts as they are,
    /// never what the player knows. Gives `$fact_key`.
    HiddenFact {
        #[serde(alias = "role")]
        slot: String,
        kind: String,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        is: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        out: Option<bool>,
    },
    /// One party holds (or, `is: false`, none holds) more than half of the
    /// posts for the jurisdiction whose constitution lists this power; with
    /// `share`, at least that share of them (0.6: a majority with a seat
    /// to spare in a body of seven).
    BodyMajority {
        power: Power,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<f64>,
        #[serde(default = "yes")]
        is: bool,
    },
    /// The share of the holders of posts for the jurisdiction that list
    /// this power (the player not counted) who would back the player,
    /// within [min, max] (0..1; without bounds it always holds): those of
    /// the player's party, those whose opinion of the player is at least
    /// `opinion` (default 10), and those who owe the player a favour.
    /// `$backers` and `$members` (counts).
    BodySupport {
        power: Power,
        #[serde(default)]
        opinion: Option<f64>,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    /// The last race the player stood in is decided, and they won it (or,
    /// `won: false`, lost it). Never holds while they have stood in none.
    LastRace {
        #[serde(default = "yes")]
        won: bool,
    },
    /// The person in the slot stands (or, `is: false`, does not stand)
    /// against the player for the same post: in the race now running, or,
    /// with `race: "last"`, in the last one the player stood in, once it is
    /// decided. `won` asks who took that last race (`true`: the player;
    /// `false`: this person, not merely someone else), `within_days` how
    /// long ago at most, and `holds` whether the post is this person's
    /// today. Any tier: the race is read, never the kind of post.
    Opponent {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default, skip_serializing_if = "OpponentRace::is_now")]
        race: OpponentRace,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        won: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        within_days: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        holds: Option<bool>,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        is: bool,
    },
    /// The person in the slot sponsors a bill the player can still declare
    /// a vote on.
    SponsorsBill {
        #[serde(alias = "role")]
        slot: String,
    },
    /// The housing of the jurisdiction's towns (the economy's market and
    /// the population's flows; tier-generic): the share of their homes
    /// standing empty within [`min_vacancy`, `max_vacancy`] (0..1, by
    /// their stock), and the adults who moved in from other towns over the
    /// last year, as a share of their adults, within [`min_arrivals`,
    /// `max_arrivals`] (the `arrivals` indicator), and the households
    /// they make (at the towns' own adults to a household) over the homes
    /// standing empty at least `min_outrun` (1: a year's arrivals would
    /// fill every empty home). A bound left out always holds. Gives
    /// `$vacancy` (homes standing empty, per hundred, one decimal),
    /// `$empty` (homes standing empty) and `$arrivals` (adults who moved in
    /// over the last year). With `slot`, an arc's role bound to an area
    /// (a neighbourhood): the homes standing empty, `$vacancy` and `$empty`
    /// are that area's (DEC-116: homes are kept by neighbourhood); the
    /// arrivals and the outrun stay its towns'. With `tightest` (and no
    /// slot), the share standing empty is read in the neighbourhood of the
    /// jurisdiction's towns with the smallest share (a matter of the
    /// neighbourhood where homes are shortest, told there: an `area` role
    /// picked `tightest`); `$vacancy` and `$empty` stay the towns' (the
    /// text names the town), and `$area_vacancy` gives that
    /// neighbourhood's.
    Housing {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tightest: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_vacancy: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_vacancy: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_arrivals: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_arrivals: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_outrun: Option<f64>,
    },
    // --- Named plants (DEC-110; tier-generic) -----------------------------------------
    /// A named plant in one of these states (none given: any): with `slot`,
    /// the plant at the place cast in that role of an arc (the open one,
    /// else the last that closed there); without, any plant in the
    /// jurisdiction's towns. With `closes_within_days`, under notice with
    /// its date at most that many days off. `$plant_key`, `$stem`,
    /// `$works_key`, `$product_key`, `$jobs`, `$founded` (the year);
    /// closed, `$closed_year`; under notice also `$closes_day`,
    /// `$closes_month_key`, `$closes_year` (the date). With `strained`,
    /// whether the firm is under strain (`true`: its demand is under the
    /// line that puts a works on short time, or it is on short time or
    /// under notice already; `false`: a works running clear of it), as
    /// the economy reads it this month: whether it could pay a rise.
    Plant {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        status: Vec<PlantState>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        closes_within_days: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        strained: Option<bool>,
    },
    /// Investment gathering toward a works that waits for a firm (DEC-110
    /// §3, the economy's pool): a closed plant whose place no open plant
    /// has taken, of an industry that reopens by investment. With `slot`,
    /// in the town of the place cast in that role of an arc, or the town
    /// cast as a jurisdiction; without, the jurisdiction's towns (the one
    /// gathered furthest). The pool, as a share of the smallest plant the
    /// town's class opens, within [`min`, `max`] (1: a works opens at the
    /// month's turn). Never holds where no works waits. Gives
    /// `$invest_jobs` (the jobs the pool would make) and `$invest_share`
    /// (per hundred of a plant's size).
    Investment {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
    },
    /// A works opened (a plant, new or at a closed works; ids are never
    /// reused) in the town cast as a jurisdiction in `slot` since the arc's
    /// run was raised. Gives `$opened_jobs`.
    WorksOpened {
        #[serde(alias = "role")]
        slot: String,
    },
    // --- A town's club (STAGED_ARCS §8 item 10; tier-generic) ----------------------
    /// A town's club and its crowd: the adults of a town who would come to
    /// a match (the place registry's `club` kind's `attendance`), at least
    /// `min_crowd` and at most `max_crowd`, as a share of its adults
    /// within [`min_share`, `max_share`]; with `ground`, whether the town
    /// has a club ground open (`false`: the club has none of its own). In
    /// the jurisdiction's towns, the largest crowd that holds first. Never
    /// holds without a `club` kind with `attendance`. Gives `$crowd`
    /// (people at a match, to the nearest ten) and `$crowd_share` (per
    /// hundred adults).
    Club {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_crowd: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_crowd: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_share: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_share: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ground: Option<bool>,
    },
    // --- A town's unions (STAGED_ARCS §8 item 5; tier-generic) --------------------
    /// The strength of a town's unions (`economy.union`): the share of its
    /// jobs in organised sectors, less where it has no union hall open,
    /// within [`min`, `max`]. With `slot`, the town of the place cast in
    /// that role of an arc (or a town cast as a jurisdiction); without, the
    /// jurisdiction's towns, the strongest that holds first. Gives
    /// `$union_share` (per hundred).
    Union {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
    },
    // --- A heatwave (STAGED_ARCS §8 item 6; tier-generic) --------------------------
    /// A spell of heat in a town (the environment's `heat`), at one of
    /// these phases (none given: any): `forecast` (it has not begun),
    /// `on`, or `over` (ended within `environment::HEAT_OVER_DAYS`). With
    /// `min_care`/`max_care`, the care given against it (0..1, as the
    /// environment counts it). With `slot`, the town of the place cast in
    /// that role of an arc; without, the jurisdiction's towns, the latest
    /// spell first. Gives `$heat_day`, `$heat_month_key` (when it begins),
    /// `$heat_days` (how long it lasts), `$heat_old` (the town's residents
    /// aged 65 and over) and, once over, `$heat_deaths` (those it killed).
    Heatwave {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        phase: Vec<HeatPhase>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_care: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_care: Option<f64>,
    },
    // --- A count and a recount (STAGED_ARCS §8 item 11; tier-generic) -------------
    /// A race for a post of the jurisdiction declared inside the recount
    /// margin of its election law (the constitution's `recount.margin`:
    /// the winner's share over the runner-up's), the player standing in it
    /// not; the latest such race kept (the narrowest of a day first), and
    /// where its recount stands (`stage`, any if empty): `declared`
    /// (nothing asked, and the rule's `request_days` not yet run out),
    /// `asked` (a recount asked for, not yet held), `counted` (held, no
    /// court has ruled), `dismissed` (a petition dismissed), `ordered` (a
    /// re-run ordered, not yet held) or `rerun` (held). With `overturned`,
    /// whether the seat went to another than the count declared (by the
    /// recount or the re-run); with `disputed`, whether the ballots in
    /// dispute at the recount were at least the margin it found (`false`
    /// before one is held). Gives `$seat_area` (the neighbourhood the
    /// seat's district is named for, else the jurisdiction), `$post_key`
    /// (the post as talk names it), `$declared_votes`, `$runner_votes`,
    /// `$margin` (votes between them as declared), `$count_day`,
    /// `$count_month_key` (the recount's day, once asked), `$recount_margin`
    /// and `$doubtful` (votes between them and ballots in dispute, once
    /// counted), `$rerun_day`, `$rerun_month_key` (once ordered) and
    /// `$overturned` (`yes` or `no`).
    Recount {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        stage: Vec<RecountStage>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        overturned: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        disputed: Option<bool>,
    },
    // --- The party's own (STAGED_ARCS §7.3; tier-generic) ---------------------------
    /// A hidden fact (DEC-034) about a holder of a post of the jurisdiction
    /// of the player's party (never the player); with `slot`, about the
    /// person cast there. `out: false`: still hidden, and fated to be found
    /// (the media's own draw, settled as it happened) by the end of its
    /// window, which closes within `within_days` when given; `out: true`: a
    /// story about it has broken. Omitted, either. Reads the facts as they
    /// are, never what the player knows. Gives `$fact_key`.
    PartySecret {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        within_days: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        out: Option<bool>,
    },
    /// The party group of the person in the slot (the holders of posts of
    /// the jurisdiction of their party, they aside): the share whose
    /// opinion of them is at most `max` (default −10), within [`min_share`,
    /// `max_share`]. The player, when one of the group, counts as against
    /// them where the run carries `mark` (their vote; inside an arc only).
    /// Gives `$against` (those against), `$group_n` (the group) and
    /// `$needed` (more than half of it).
    GroupOpinion {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_share: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_share: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mark: Option<String>,
    },
    /// The person in the slot holds a post (any; `is: false`: none).
    HoldsPost {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "yes")]
        is: bool,
    },
    /// The person in the slot (a politician) faces charges (DEC-006): a case
    /// against them charged, adjourned or ended in a conviction (`is:
    /// false`: none is).
    Charges {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default = "yes")]
        is: bool,
    },
    // --- What NPCs did (E4; tier-generic) ------------------------------------------
    /// An NPC did something within the last `within_days` days, as the NPC
    /// deeds log keeps it (the politics domain; ENGAGEMENT §4.5, DEC-033 B:
    /// a scheme advances on what people really did through their own AI,
    /// never on what the player knows). `slot`: the person cast there did it
    /// (omitted: anyone). `deed`: what they did. `target`: whom or what it
    /// was aimed at (`player`, the player's bill, someone who thinks well of
    /// the player; omitted: anything). `with`: the person it was done to or
    /// with (lobbied, talked to, funded) is the one cast in that slot. `at`:
    /// where it was done (`same`, the default: the jurisdiction the
    /// conditions are about; `any`: anywhere the log keeps). Gives
    /// `$deed_person` (the name of whom it was done to or with) when it names
    /// someone.
    NpcDid {
        #[serde(default, alias = "role", skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        deed: NpcDeedKind,
        #[serde(default, skip_serializing_if = "DeedTarget::is_any")]
        target: DeedTarget,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        with: Option<String>,
        within_days: u32,
        #[serde(default, skip_serializing_if = "DeedAt::is_same")]
        at: DeedAt,
    },
    // --- Policy families (DEC-092; tier-generic) -----------------------------------
    /// An open proposal of this policy family is on the table in the
    /// jurisdiction: `$proposal_<slot>` for each of its place and
    /// neighbourhood slots (their names), `$proposal_<slot>_key` for its
    /// sector, crisis and hazard slots. People are never named.
    Proposal { family: ContentKey },
    // --- Composition ----------------------------------------------------------------
    /// Any one of these holds (the first that does gives the arguments).
    Any { of: Vec<Condition> },
    // --- Conversations that remember (ENGAGEMENT §4.8, E13; tier-generic) -------------
    /// The player did this within the last `within_days` days (the deed
    /// log), in this scope: `speaker` (it concerned the speaker: a vote or a
    /// statement on a bill they sponsor, a talk with them, casework on their
    /// ask, a visit to where they work), `speaker_home` (in the speaker's
    /// home neighbourhood: a canvass or town hall there, a visit to a place
    /// there, a vote on a bill sited there) or `here` (where this is said:
    /// the same, for the neighbourhood of here, and a visit to this very
    /// place). Gives `$deed_key` (the deed as a noun phrase of talk,
    /// `talk-deed-<deed>`), `$days` (since the latest), `$count` (how many in
    /// the window); a vote gives `$law_key` and `$vote` (`yes`, `no`,
    /// `abstain`), a bill introduced `$law_key`.
    PlayerDid {
        deed: DeedKind,
        within_days: u32,
        scope: DeedScope,
    },
    /// An ask from the person in the slot is accepted (and still open),
    /// kept or broken, that status reached within the last `within_days`
    /// days (the latest such ask). Gives `$ask_key` (the ask as a noun
    /// phrase of talk, `talk-ask`, which selects on `$ask_template`, the
    /// template's id without `ask.`) and `$days` (since then).
    AskOutcome {
        #[serde(alias = "role")]
        slot: String,
        status: AskOutcomeKind,
        within_days: u32,
    },
    // --- The event in focus (story sifting, W3.4; tier-generic) ---------------------
    /// The event in focus (a sifting pattern's step) is of one of these
    /// kinds (its tag, `plant_closure`); with `detail`, its detail is one of
    /// these (`sift::EVENT_KINDS` says what each kind's detail is: a race's
    /// `won`, `lost` or `npc`, an ask's outcome, a case's stage, a works'
    /// stage, a scandal's fact kind, a template). Only a sifting pattern
    /// has an event in focus.
    Event {
        kinds: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        detail: Vec<String>,
    },
    /// The event in focus names among its causes the player's act (`by:
    /// player`; one of `acts`, any if empty) or someone's own choice (`by:
    /// someone`; with `role`, the person bound to that role of the
    /// pattern). `is: false`: it names no such cause.
    EventBy {
        by: EventAgent,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        acts: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<String>,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        is: bool,
    },
    // --- Stories that happened (story sifting, W3.4; tier-generic) ------------------
    /// The person in the slot is one of the tellers of a match of a
    /// sifting pattern (one of `patterns`; any with a `talk`, if empty)
    /// whose last event is within the last `within_days` days: a story they
    /// were part of (the latest such). Gives `$sift_key` (the pattern's
    /// `talk-sift-<name>`), `$sift_pattern` (its id), `$days` (since its
    /// last event) and the match's facts: each bound role as `$<role>` (a
    /// person's name, once the player has heard of them; a town's name) or
    /// `$<role>_key` (a bill's name key).
    Sifted {
        #[serde(alias = "role")]
        slot: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        patterns: Vec<ContentKey>,
        within_days: u32,
    },
}
mandate_core::internally_tagged!(Condition, "type");

/// Whose doing an event is, for `event_by`.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum EventAgent {
    /// The player's act (a root `Player`).
    Player,
    /// Someone's own choice (a root `Actor`).
    Someone,
}

/// A kind of the player's deed (the deed log, ENGAGEMENT §3.6), as
/// conversation lines name it (`player_did`). Append-only.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum DeedKind {
    Vote,
    Statement,
    TownHall,
    Canvass,
    /// Went to a place.
    Arrive,
    Talk,
    Introduce,
    Casework,
}

impl DeedKind {
    pub const ALL: [DeedKind; 8] = [
        DeedKind::Vote,
        DeedKind::Statement,
        DeedKind::TownHall,
        DeedKind::Canvass,
        DeedKind::Arrive,
        DeedKind::Talk,
        DeedKind::Introduce,
        DeedKind::Casework,
    ];

    pub fn key(self) -> &'static str {
        match self {
            DeedKind::Vote => "vote",
            DeedKind::Statement => "statement",
            DeedKind::TownHall => "town_hall",
            DeedKind::Canvass => "canvass",
            DeedKind::Arrive => "arrive",
            DeedKind::Talk => "talk",
            DeedKind::Introduce => "introduce",
            DeedKind::Casework => "casework",
        }
    }

    /// The deed as a noun phrase of talk (`$deed_key`): `talk-deed-<deed>`.
    pub fn talk_key(self) -> String {
        format!("talk-deed-{}", self.key().replace('_', "-"))
    }
}

/// Whose or where a deed must be for `player_did`. Append-only.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum DeedScope {
    /// It concerned the speaker.
    Speaker,
    /// In the speaker's home neighbourhood.
    SpeakerHome,
    /// Where this is said.
    Here,
}

/// What became of an ask, for `ask_outcome`. Append-only.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum AskOutcomeKind {
    /// Accepted, and not yet kept or broken.
    Accepted,
    Kept,
    Broken,
}

fn three() -> u8 {
    3
}

/// What an NPC did (the NPC deeds log, E4; ENGAGEMENT §4.5): the deeds
/// their own AI takes (DEC-030), as `npc_did` reads them.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum NpcDeedKind {
    /// Worked on a colleague for a bill.
    LobbyFor,
    /// Worked on a colleague against a bill.
    LobbyAgainst,
    /// Spoke for someone in public.
    Endorse,
    /// Put money behind someone (against another).
    Fund,
    /// Said something in public against someone (a stand, an exposé, a
    /// rumour put about).
    Statement,
    /// Went to see someone to deal (the power broker).
    TalkTo,
    /// Tabled a bill.
    File,
}

impl NpcDeedKind {
    pub fn key(self) -> &'static str {
        match self {
            NpcDeedKind::LobbyFor => "lobby_for",
            NpcDeedKind::LobbyAgainst => "lobby_against",
            NpcDeedKind::Endorse => "endorse",
            NpcDeedKind::Fund => "fund",
            NpcDeedKind::Statement => "statement",
            NpcDeedKind::TalkTo => "talk_to",
            NpcDeedKind::File => "file",
        }
    }
}

/// Whom or what an NPC's deed was aimed at (`npc_did`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeedTarget {
    /// Anything.
    #[default]
    Any,
    /// The player: the one it was done to or with, or the one it was done
    /// against.
    Player,
    /// A bill the player sponsors.
    PlayerBill,
    /// Someone who thinks well of the player (an opinion of them at least
    /// `ALLY_OPINION`), never the doer.
    PlayerAlly,
}

impl DeedTarget {
    pub fn is_any(&self) -> bool {
        *self == DeedTarget::Any
    }

    pub fn key(self) -> &'static str {
        match self {
            DeedTarget::Any => "any",
            DeedTarget::Player => "player",
            DeedTarget::PlayerBill => "player_bill",
            DeedTarget::PlayerAlly => "player_ally",
        }
    }
}

/// The opinion of the player (−100..100) from which someone counts as their
/// ally for `npc_did`'s `player_ally`.
pub const ALLY_OPINION: f64 = 20.0;

/// Where an NPC's deed was done (`npc_did`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeedAt {
    /// The jurisdiction the conditions are about (an arc's, its cast's).
    #[default]
    Same,
    /// Anywhere the log keeps (the player's focus).
    Any,
}

impl DeedAt {
    pub fn is_same(&self) -> bool {
        *self == DeedAt::Same
    }
}

/// How well someone knows the player's face, in words (DEC-114 §5): the
/// bands of the relationship's familiarity (`characters.jsonc`
/// `familiarity`). Never shown as a number.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Familiarity {
    /// A stranger.
    #[default]
    Stranger,
    /// Knows the player's face: greets them by name.
    Face,
    /// A nod: says what is on their mind without being asked.
    Nod,
    /// One of ours: a regular who counts the player as one of their own.
    Ours,
}

impl Familiarity {
    /// The Fluent key of its words (`familiar-face`, ...); none for a stranger.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Familiarity::Stranger => None,
            Familiarity::Face => Some("familiar-face"),
            Familiarity::Nod => Some("familiar-nod"),
            Familiarity::Ours => Some("familiar-ours"),
        }
    }
}

/// Whose seats a `seat_share` condition counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatParty {
    /// The party of the executive office's holder.
    Executive,
    /// The party with the most seats.
    Largest,
}

/// Which leaders an `organisations` condition counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrgStake {
    /// Every leader whose organisation has a stake at all.
    #[default]
    Any,
    /// Leaders with a stake in the town's industry or live crisis.
    Town,
}

fn face() -> Familiarity {
    Familiarity::Face
}

fn yes() -> bool {
    true
}

fn is_yes(b: &bool) -> bool {
    *b
}

fn one() -> f64 {
    1.0
}

fn heard() -> Level {
    Level::Heard
}

fn is_town(of: &ConcernOf) -> bool {
    *of == ConcernOf::Town
}

/// A named plant's state in its review (DEC-110, `INDUSTRIES.md` §3).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PlantState {
    /// Working full time.
    Running,
    /// On short time.
    ShortTime,
    /// Under notice, with a date.
    Threatened,
    /// Shut.
    Closed,
}

impl PlantState {
    pub fn key(self) -> &'static str {
        match self {
            PlantState::Running => "running",
            PlantState::ShortTime => "short_time",
            PlantState::Threatened => "threatened",
            PlantState::Closed => "closed",
        }
    }
}

/// Where a spell of heat stands (`heatwave`).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum HeatPhase {
    /// Forecast: it has not begun.
    Forecast,
    /// The heat is on.
    On,
    /// It has ended, lately.
    Over,
}

/// Where a race's recount stands (`recount`).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RecountStage {
    /// Declared inside the margin; nothing asked, and there is still time.
    Declared,
    /// A recount is asked for and not yet held.
    Asked,
    /// The recount is held; no court has ruled.
    Counted,
    /// A court dismissed a petition: the count stands.
    Dismissed,
    /// A court ordered the election re-run; it is not yet held.
    Ordered,
    /// The re-run is held.
    Rerun,
}

impl RecountStage {
    pub fn key(self) -> &'static str {
        match self {
            RecountStage::Declared => "declared",
            RecountStage::Asked => "asked",
            RecountStage::Counted => "counted",
            RecountStage::Dismissed => "dismissed",
            RecountStage::Ordered => "ordered",
            RecountStage::Rerun => "rerun",
        }
    }
}

/// What an inquiry into a case in the accounts found (`case`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CaseFinding {
    /// No inquiry has reported yet.
    Pending,
    /// The money was taken.
    Theft,
    /// The money was lost to an error.
    Error,
}

impl CaseFinding {
    pub fn key(self) -> &'static str {
        match self {
            CaseFinding::Pending => "pending",
            CaseFinding::Theft => "theft",
            CaseFinding::Error => "error",
        }
    }
}

/// Water a town or neighbourhood can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WaterFeature {
    /// The town is on a river.
    River,
    /// The town is on the coast.
    Coast,
    /// A river, the coast, or a waterfront neighbourhood.
    Any,
}

/// Whose scandal a condition is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HeardSubject {
    #[default]
    Anyone,
    Player,
    Rival,
}

/// How a worry is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Worry {
    /// As residents feel it (their levels weighed by their attitudes), as
    /// the notebook ranks worries.
    Felt,
    /// By measured levels.
    Measured,
}

/// Which race an `opponent` condition reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OpponentRace {
    /// The one now running.
    #[default]
    Now,
    /// The last one the player stood in, once it is decided.
    Last,
}

impl OpponentRace {
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_now(&self) -> bool {
        *self == OpponentRace::Now
    }
}

/// A jurisdiction's phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// A campaign for one of its posts is running.
    Campaign,
    /// No campaign is running.
    Governing,
}

/// A worry condition with its defaults resolved ([`Condition::worry`]).
#[derive(Clone, Debug, PartialEq)]
pub struct WorryReading<'a> {
    pub of: ConcernOf,
    pub concerns: Vec<&'a ContentKey>,
    pub top: u8,
    pub by: Worry,
}

/// Whether a variant reads only what every tier has, or a town's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CondTier {
    /// Holds for any jurisdiction (the player, a person, the calendar, a
    /// conversation).
    Generic,
    /// Reads a town's state; never holds for a region or the nation.
    Local,
}

/// What a variant needs from where it is used (the validator's table).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// It reads what the player knows (or what a speaker would tell them):
    /// framing only, refused where a condition decides whether something
    /// happens (DEC-091, K6).
    pub ledger: bool,
    /// It reads a person in a slot (a cast role or a conversation's slot).
    pub slot: bool,
    /// It reads an actor cast in a role (a bill): a cast is needed.
    pub cast: bool,
    /// It reads the conversation (its speaker's view, its subject, its voice).
    pub talk: bool,
    /// It reads what only the whole game state holds (the event log,
    /// people's routines, the clock): never inside the simulation's
    /// systems (dilemmas, goals, arcs).
    pub state: bool,
    /// It reads where it is said or done (a place, a neighbourhood).
    pub here: bool,
    /// It reads a policy family's bound slot (a place, neighbourhood or
    /// sector): only a family's trigger or expiry binds them.
    pub family: bool,
    /// It reads an arc run (its marks, heat, days, or what a role of it is
    /// cast to): only inside an arc.
    pub arc: bool,
    /// It reads the event in focus (a sifting pattern's step).
    pub event: bool,
}

impl Condition {
    /// The type tag, as content writes it.
    pub fn key(&self) -> &'static str {
        use Condition as C;
        match self {
            C::Crisis { .. } => "crisis",
            C::Indicator { .. } => "indicator",
            C::Concern { .. } => "concern",
            C::Industry { .. } => "industry",
            C::PlantClosure { .. } => "plant_closure",
            C::Drought { .. } => "drought",
            C::Disaster { .. } => "disaster",
            C::LawInForce { .. } => "law_in_force",
            C::Water { .. } => "water",
            C::Dry => "dry",
            C::Broker => "broker",
            C::Rival => "rival",
            C::PowerShape { .. } => "power_shape",
            C::SeatShare { .. } => "seat_share",
            C::Organisations { .. } => "organisations",
            C::KinInPosts { .. } => "kin_in_posts",
            C::Outlet { .. } => "outlet",
            C::BelievesNobody { .. } => "believes_nobody",
            C::RivalRecord { .. } => "rival_record",
            C::Scandal { .. } => "scandal",
            C::Headline => "headline",
            C::PlayerAwareness { .. } => "player_awareness",
            C::PlayerApproval { .. } => "player_approval",
            C::Shedding { .. } => "shedding",
            C::Present { .. } => "present",
            C::DayPart { .. } => "day_part",
            C::Phase { .. } => "phase",
            C::ElectionWithin { .. } => "election_within",
            C::MonthsInPlay { .. } => "months_in_play",
            C::Campaigning { .. } => "campaigning",
            C::Office { .. } => "office",
            C::HoldsPower { .. } => "holds_power",
            C::Track { .. } => "track",
            C::Money { .. } => "money",
            C::Answered { .. } => "answered",
            C::SponsoredLaw { .. } => "sponsored_law",
            C::Knows { .. } => "knows",
            C::PlayerKnows { .. } => "player_knows",
            C::Occupation { .. } => "occupation",
            C::Trait { .. } => "trait",
            C::Personality { .. } => "personality",
            C::Goal { .. } => "goal",
            C::Opinion { .. } => "opinion",
            C::Trust { .. } => "trust",
            C::Remembers { .. } => "remembers",
            C::Favour { .. } => "favour",
            C::BillCosts { .. } => "bill_costs",
            C::Met { .. } => "met",
            C::Familiar { .. } => "familiar",
            C::PlayerDid { .. } => "player_did",
            C::AskOutcome { .. } => "ask_outcome",
            C::IsBroker { .. } => "is_broker",
            C::IsRival { .. } => "is_rival",
            C::FormerOfficeholder { .. } => "former_officeholder",
            C::PartyLineAgainstWard { .. } => "party_line_against_ward",
            C::CanVote { .. } => "can_vote",
            C::Tells { .. } => "tells",
            C::Voice { .. } => "voice",
            C::About { .. } => "about",
            C::HoodConcern { .. } => "hood_concern",
            C::HoodHazard { .. } => "hood_hazard",
            C::SectorDecline { .. } => "sector_decline",
            C::PlaceOpen { .. } => "place_open",
            C::PlaceClosed { .. } => "place_closed",
            C::Arc { .. } => "arc",
            C::ArcMark { .. } => "arc_mark",
            C::ArcScene { .. } => "arc_scene",
            C::ArcHeat { .. } => "arc_heat",
            C::ArcDays { .. } => "arc_days",
            C::Displaced { .. } => "displaced",
            C::Recovered { .. } => "recovered",
            C::ArcLastTurn { .. } => "arc_last_turn",
            C::BudgetYear { .. } => "budget_year",
            C::BudgetBalance { .. } => "budget_balance",
            C::Fiscal { .. } => "fiscal",
            C::Case { .. } => "case",
            C::HiddenFact { .. } => "hidden_fact",
            C::Housing { .. } => "housing",
            C::BodyMajority { .. } => "body_majority",
            C::BodySupport { .. } => "body_support",
            C::LastRace { .. } => "last_race",
            C::Opponent { .. } => "opponent",
            C::SponsorsBill { .. } => "sponsors_bill",
            C::Plant { .. } => "plant",
            C::Investment { .. } => "investment",
            C::WorksOpened { .. } => "works_opened",
            C::Club { .. } => "club",
            C::Union { .. } => "union",
            C::Heatwave { .. } => "heatwave",
            C::Recount { .. } => "recount",
            C::PartySecret { .. } => "party_secret",
            C::GroupOpinion { .. } => "group_opinion",
            C::HoldsPost { .. } => "holds_post",
            C::Charges { .. } => "charges",
            C::Proposal { .. } => "proposal",
            C::NpcDid { .. } => "npc_did",
            C::Event { .. } => "event",
            C::EventBy { .. } => "event_by",
            C::Sifted { .. } => "sifted",
            C::Any { .. } => "any",
        }
    }

    /// Tier-generic or local-only (DEC-098). An `any` is local-only if one
    /// of its alternatives is.
    pub fn tier(&self) -> CondTier {
        use Condition as C;
        match self {
            C::Crisis { .. }
            | C::Indicator { .. }
            | C::Concern { .. }
            | C::Industry { .. }
            | C::PlantClosure { .. }
            | C::Disaster { .. }
            | C::Drought { .. }
            | C::LawInForce { .. }
            | C::Water { .. }
            | C::Dry
            | C::Broker
            | C::Rival
            | C::RivalRecord { .. }
            | C::Scandal { .. }
            | C::Headline
            | C::PlayerAwareness { .. }
            | C::PlayerApproval { .. }
            | C::Shedding { .. }
            | C::Present { .. }
            | C::IsBroker { .. }
            | C::IsRival { .. }
            | C::PowerShape { .. }
            | C::SeatShare { .. }
            | C::Organisations { .. }
            | C::KinInPosts { .. }
            | C::Outlet { .. }
            | C::BelievesNobody { .. }
            | C::HoodConcern { .. }
            | C::HoodHazard { .. }
            | C::SectorDecline { .. }
            | C::PlaceOpen { .. }
            | C::PlaceClosed { .. } => CondTier::Local,
            C::Any { of } => {
                if of.iter().any(|c| c.tier() == CondTier::Local) {
                    CondTier::Local
                } else {
                    CondTier::Generic
                }
            }
            _ => CondTier::Generic,
        }
    }

    /// What this variant needs from where it is used (not its `any`
    /// alternatives: the validator checks each).
    pub fn needs(&self) -> Needs {
        use Condition as C;
        let mut n = Needs::default();
        match self {
            C::Knows { .. } => n.ledger = true,
            C::PlayerKnows { .. } | C::Tells { .. } => {
                n.ledger = true;
                n.talk = true;
            }
            C::Voice { .. } | C::About { .. } | C::BelievesNobody { .. } => n.talk = true,
            C::Concern { of, .. } => match of {
                ConcernOf::Speaker => n.talk = true,
                ConcernOf::Here => n.here = true,
                ConcernOf::Town | ConcernOf::AnyArea => {}
            },
            C::Occupation { .. }
            | C::Trait { .. }
            | C::Personality { .. }
            | C::Goal { .. }
            | C::Opinion { .. }
            | C::Trust { .. }
            | C::Remembers { .. }
            | C::Favour { .. }
            | C::BillCosts { .. }
            | C::Met { .. }
            | C::Familiar { .. }
            | C::SponsorsBill { .. }
            | C::Opponent { .. }
            | C::HiddenFact { .. }
            | C::IsBroker { .. }
            | C::IsRival { .. }
            | C::FormerOfficeholder { .. }
            | C::HoldsPost { .. }
            | C::Charges { .. } => n.slot = true,
            C::PartySecret { slot, .. } => n.slot = slot.is_some(),
            C::NpcDid { slot, with, .. } => n.slot = slot.is_some() || with.is_some(),
            // The player's vote is the run's mark.
            C::GroupOpinion { mark, .. } => {
                n.slot = true;
                n.arc = mark.is_some();
            }
            C::PartyLineAgainstWard { .. } | C::CanVote { .. } => {
                n.slot = true;
                n.cast = true;
            }
            C::SponsoredLaw { slot, .. } => {
                n.cast = slot.is_some();
                n.slot = slot.is_some();
            }
            C::Answered { same_cast, .. } => {
                n.cast = !same_cast.is_empty();
                n.slot = !same_cast.is_empty();
            }
            C::PlantClosure { .. } | C::DayPart { .. } => n.state = true,
            // The deed log is read from the whole state (today's deeds too);
            // the speaker's scopes read the conversation, `here` the place.
            C::PlayerDid { scope, .. } => {
                n.state = true;
                match scope {
                    DeedScope::Speaker | DeedScope::SpeakerHome => n.talk = true,
                    DeedScope::Here => n.here = true,
                }
            }
            C::AskOutcome { .. } | C::Sifted { .. } => {
                n.slot = true;
                n.state = true;
            }
            C::Event { .. } => n.event = true,
            C::EventBy { role, .. } => {
                n.event = true;
                n.slot = role.is_some();
            }
            C::Present { .. } | C::Shedding { .. } => {
                n.state = true;
                n.here = true;
            }
            C::Water {
                feature: WaterFeature::Any,
            }
            | C::Dry
            | C::PlayerAwareness { .. }
            | C::PlayerApproval { .. } => n.here = true,
            C::HoodConcern { .. }
            | C::HoodHazard { .. }
            | C::SectorDecline { .. }
            | C::PlaceOpen { .. }
            | C::PlaceClosed { .. } => n.family = true,
            C::ArcMark { .. }
            | C::ArcScene { .. }
            | C::ArcHeat { .. }
            | C::ArcDays { .. }
            | C::Displaced { .. }
            | C::Recovered { .. }
            | C::ArcLastTurn { .. } => n.arc = true,
            C::Arc { here, .. } => n.here = here.is_some(),
            // With a slot it reads a run's role.
            C::Plant { slot, .. }
            | C::Investment { slot, .. }
            | C::Housing { slot, .. }
            | C::Union { slot, .. }
            | C::Heatwave { slot, .. } => n.arc = slot.is_some(),
            // It reads the run's readings as it was raised.
            C::WorksOpened { .. } => n.arc = true,
            _ => {}
        }
        n
    }

    /// Whether a condition reads an arc run anywhere in it (`any` included).
    pub fn reads_arc(&self) -> bool {
        match self {
            Condition::Any { of } => of.iter().any(|c| c.reads_arc()),
            c => c.needs().arc,
        }
    }

    /// The family slot a slot-relative family condition names, and the kind
    /// of slot it needs.
    pub fn family_slot(&self) -> Option<(&str, SlotKind)> {
        use Condition as C;
        match self {
            C::HoodConcern { slot, .. } | C::HoodHazard { slot, .. } => {
                Some((slot, SlotKind::Neighborhood))
            }
            C::SectorDecline { slot, .. } => Some((slot, SlotKind::Sector)),
            C::PlaceOpen { slot } | C::PlaceClosed { slot } => Some((slot, SlotKind::Place)),
            _ => None,
        }
    }

    /// The slots (cast roles, or a conversation's slots) a condition names,
    /// not inside `any`.
    pub fn slots(&self) -> Vec<&str> {
        use Condition as C;
        match self {
            C::Occupation { slot, .. }
            | C::Trait { slot, .. }
            | C::Personality { slot, .. }
            | C::Goal { slot, .. }
            | C::Opinion { slot, .. }
            | C::Trust { slot, .. }
            | C::Remembers { slot, .. }
            | C::AskOutcome { slot, .. }
            | C::Favour { slot, .. }
            | C::BillCosts { slot, .. }
            | C::Met { slot, .. }
            | C::Familiar { slot, .. }
            | C::SponsorsBill { slot }
            | C::Opponent { slot, .. }
            | C::HiddenFact { slot, .. }
            | C::IsBroker { slot, .. }
            | C::IsRival { slot, .. }
            | C::FormerOfficeholder { slot, .. }
            | C::GroupOpinion { slot, .. }
            | C::HoldsPost { slot, .. }
            | C::Charges { slot, .. }
            | C::PartyLineAgainstWard { slot }
            | C::CanVote { slot }
            | C::HoodConcern { slot, .. }
            | C::HoodHazard { slot, .. }
            | C::SectorDecline { slot, .. }
            | C::PlaceOpen { slot }
            | C::PlaceClosed { slot }
            | C::Displaced { slot, .. }
            | C::Recovered { slot, .. } => vec![slot.as_str()],
            C::Knows { subject, .. } => subject.role().into_iter().collect(),
            C::Answered { same_cast, .. } => same_cast.iter().map(|s| s.as_str()).collect(),
            C::SponsoredLaw { slot, .. }
            | C::Plant { slot, .. }
            | C::Investment { slot, .. }
            | C::Housing { slot, .. }
            | C::Union { slot, .. }
            | C::Heatwave { slot, .. }
            | C::PartySecret { slot, .. } => slot.iter().map(|s| s.as_str()).collect(),
            C::WorksOpened { slot } | C::Sifted { slot, .. } => vec![slot.as_str()],
            C::EventBy { role, .. } => role.iter().map(|s| s.as_str()).collect(),
            C::NpcDid { slot, with, .. } => {
                slot.iter().chain(with.iter()).map(|s| s.as_str()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Every slot a condition names, `any` alternatives included.
    pub fn all_slots(&self) -> Vec<&str> {
        let mut out = self.slots();
        if let Condition::Any { of } = self {
            for c in of {
                out.extend(c.all_slots());
            }
        }
        out
    }

    /// The Fluent arguments a condition provides when it holds (for `any`,
    /// those every alternative provides); `None` where they are not static
    /// (a retold story brings its headline's own).
    pub fn provides(&self) -> Option<BTreeSet<String>> {
        use Condition as C;
        let set = |xs: &[&str]| Some(xs.iter().map(|x| x.to_string()).collect_set());
        match self {
            C::Crisis { .. } => set(&["crisis_key"]),
            C::Concern { .. } => set(&["concern_key", "concern_talk_key"]),
            C::Industry { .. } | C::Shedding { .. } => set(&["industry_key"]),
            C::PlantClosure { .. } => set(&["industry_key", "jobs"]),
            C::Disaster { except, .. } if !except.is_empty() => set(&["hazard"]),
            C::Broker => set(&["broker"]),
            C::Rival | C::RivalRecord { .. } => set(&["rival"]),
            C::PlayerAwareness { .. } | C::PlayerApproval { .. } => set(&["player"]),
            C::Scandal { .. } => set(&["subject", "fact_key"]),
            C::Headline => None,
            C::Remembers { .. } => {
                set(&["memory_key", "subject_key", "subject_kind", "year", "count"])
            }
            C::PlayerDid { deed, .. } => match deed {
                DeedKind::Vote => set(&["deed_key", "days", "count", "law_key", "vote"]),
                DeedKind::Introduce => set(&["deed_key", "days", "count", "law_key"]),
                _ => set(&["deed_key", "days", "count"]),
            },
            C::AskOutcome { .. } => set(&["ask_key", "ask_template", "days"]),
            // The match's facts are the pattern's own roles.
            C::Sifted { .. } => None,
            C::Favour { .. } => set(&["n"]),
            C::BillCosts { .. } => set(&["law_key", "bind"]),
            C::PowerShape { is: true, .. } => set(&["shape_key"]),
            C::IsBroker { is: true, .. } => set(&["broker", "broker_place", "stake_key"]),
            C::IsRival { is: true, .. } => set(&["rival"]),
            C::FormerOfficeholder { is: true, .. } => {
                set(&["former_post_key", "former_role_key", "former_years"])
            }
            C::Displaced { .. } => set(&["away"]),
            C::Recovered { .. } => set(&["homes", "repaired"]),
            C::BudgetBalance { .. } => set(&["books", "gap"]),
            C::Fiscal { .. } => set(&["step", "debt", "spread", "rate", "cut", "laws"]),
            C::Case { .. } => set(&["missing", "missing_share", "found", "inquiry", "finding"]),
            C::HiddenFact { is: true, .. } => set(&["fact_key"]),
            C::Housing { .. } => set(&["vacancy", "empty", "arrivals", "area_vacancy"]),
            C::Investment { .. } => set(&["invest_jobs", "invest_share"]),
            C::WorksOpened { .. } => set(&["opened_jobs"]),
            C::Club { .. } => set(&["crowd", "crowd_share"]),
            C::Union { .. } => set(&["union_share"]),
            C::Heatwave { .. } => set(&[
                "heat_day",
                "heat_month_key",
                "heat_days",
                "heat_old",
                "heat_deaths",
            ]),
            C::Recount { .. } => set(&[
                "seat_area",
                "post_key",
                "declared_votes",
                "runner_votes",
                "margin",
                "count_day",
                "count_month_key",
                "recount_margin",
                "doubtful",
                "rerun_day",
                "rerun_month_key",
                "overturned",
            ]),
            C::PartySecret { .. } => set(&["fact_key"]),
            // Only when the deed names someone.
            C::NpcDid { .. } => set(&[]),
            C::GroupOpinion { .. } => set(&["against", "group_n", "needed"]),
            C::BodySupport { .. } => set(&["backers", "members"]),
            C::Plant { .. } => set(&[
                "plant_key",
                "stem",
                "works_key",
                "product_key",
                "jobs",
                "founded",
                "closed_year",
                "closes_day",
                "closes_month_key",
                "closes_year",
            ]),
            C::Tells { subject, .. } | C::PlayerKnows { subject, .. } => set(subject.args()),
            // The family's own slots.
            C::Proposal { .. } => None,
            C::Any { of } => {
                let mut it = of.iter().map(|c| c.provides());
                let mut acc = it.next().flatten()?;
                for x in it {
                    acc = acc.intersection(&x?).cloned().collect();
                }
                Some(acc)
            }
            _ => set(&[]),
        }
    }

    /// A worry condition with its defaults resolved (`None` for any other
    /// condition): with one `concern`, measured and top 3; with `concerns`,
    /// felt and top 1; explicit `top` and `by` win.
    pub fn worry(&self) -> Option<WorryReading<'_>> {
        let Condition::Concern {
            of,
            concern,
            concerns,
            top,
            by,
        } = self
        else {
            return None;
        };
        let single = concern.is_some();
        Some(WorryReading {
            of: *of,
            concerns: concern.iter().chain(concerns.iter()).collect(),
            top: top.unwrap_or(if single { 3 } else { 1 }),
            by: by.unwrap_or(if single { Worry::Measured } else { Worry::Felt }),
        })
    }

    /// Whether a condition reads the player's ledger (or what a speaker
    /// would tell them) anywhere in it, `any` alternatives included.
    pub fn reads_knowledge(&self) -> bool {
        match self {
            Condition::Any { of } => of.iter().any(|c| c.reads_knowledge()),
            c => c.needs().ledger,
        }
    }
}

/// Every condition, depth first (`any` alternatives too).
pub fn walk<'a>(cs: &'a [Condition], out: &mut Vec<&'a Condition>) {
    for c in cs {
        out.push(c);
        if let Condition::Any { of } = c {
            walk(of, out);
        }
    }
}

// --- Where conditions are used: the validator's table -----------------------------------

/// Every place content writes conditions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConditionUse {
    /// A dilemma's triggers (the director, inside the simulation).
    DilemmaTrigger,
    /// An NPC goal's conditions (the politics domain).
    GoalCondition,
    /// A scene variant (framing; no content field yet).
    SceneVariant,
    /// An ask's trigger (E6–E8; no content field yet).
    Ask,
    /// A policy family's trigger or expiry (F1): its slots are bound.
    FamilyTrigger,
    /// A situational policy's unlock.
    PolicyUnlock,
    /// When a conversation topic is offered.
    TalkTopic,
    /// When a conversation line can be said.
    TalkLine,
    /// When a voice is a speaker's.
    TalkVoice,
    /// When an overheard line can be heard.
    Overheard,
    /// When a visit verb can be done.
    VisitVerb,
    /// A visit risk term.
    VisitRisk,
    /// An arc's `raise`, at a jurisdiction (no cast yet).
    ArcRaise,
    /// An arc stage's edge: the run's marks, heat and days, its roles.
    ArcEdge,
    /// When an arc's beat is offered, and what gates an effect.
    ArcGate,
    /// An arc's readings for its text.
    ArcFacts,
    /// A reply to an arc's choice in a conversation: the conversation's
    /// slots, and the run.
    ArcReply,
    /// Whether a town holds a calendar event (DEC-114): its situation, on
    /// the whole state.
    Calendar,
    /// Whether a town can have a power shape (DEC-117): its situation,
    /// inside the simulation (the town characters' monthly pass).
    PowerShape,
    /// A sifting pattern's step or an event beside its chain (W3.4): the
    /// event in focus, and the pattern's roles.
    Sift,
}

/// Which slots a use binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slots {
    /// None (a town's situation, a place).
    None,
    /// The item's cast roles.
    Cast,
    /// A conversation's `speaker`, `about`, `player`.
    Talk,
    /// A policy family's slots (places, neighbourhoods, people, sectors,
    /// crises, hazards).
    Family,
}

/// What a use provides (the other half of the validator's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provides {
    pub slots: Slots,
    /// Evaluated on the whole state (views, commands), not inside the
    /// simulation's systems.
    pub state: bool,
    /// A place or neighbourhood where it is said or done.
    pub here: bool,
    /// It decides whether something happens (DEC-091: the ledger is refused).
    pub decides: bool,
    /// An arc run is bound: its marks, heat and days, and its roles.
    pub arc: bool,
    /// An event is in focus (a sifting pattern): only what reads it is
    /// allowed, so a match is a function of the log.
    pub event: bool,
}

impl ConditionUse {
    pub const ALL: [ConditionUse; 20] = [
        ConditionUse::DilemmaTrigger,
        ConditionUse::GoalCondition,
        ConditionUse::SceneVariant,
        ConditionUse::Ask,
        ConditionUse::FamilyTrigger,
        ConditionUse::PolicyUnlock,
        ConditionUse::TalkTopic,
        ConditionUse::TalkLine,
        ConditionUse::TalkVoice,
        ConditionUse::Overheard,
        ConditionUse::VisitVerb,
        ConditionUse::VisitRisk,
        ConditionUse::ArcRaise,
        ConditionUse::ArcEdge,
        ConditionUse::ArcGate,
        ConditionUse::ArcFacts,
        ConditionUse::ArcReply,
        ConditionUse::Calendar,
        ConditionUse::PowerShape,
        ConditionUse::Sift,
    ];

    /// How content and messages name it.
    pub fn label(self) -> &'static str {
        match self {
            ConditionUse::DilemmaTrigger => "a dilemma's triggers",
            ConditionUse::GoalCondition => "a goal's conditions",
            ConditionUse::SceneVariant => "a scene variant",
            ConditionUse::Ask => "an ask's trigger",
            ConditionUse::FamilyTrigger => "a policy family's trigger",
            ConditionUse::PolicyUnlock => "a policy's unlock",
            ConditionUse::TalkTopic => "a topic's offer",
            ConditionUse::TalkLine => "a conversation line",
            ConditionUse::TalkVoice => "a voice's conditions",
            ConditionUse::Overheard => "an overheard line",
            ConditionUse::VisitVerb => "a visit verb",
            ConditionUse::VisitRisk => "a visit risk term",
            ConditionUse::ArcRaise => "an arc's raise",
            ConditionUse::ArcEdge => "an arc stage's edge",
            ConditionUse::ArcGate => "an arc's beat or effect",
            ConditionUse::ArcFacts => "an arc's facts",
            ConditionUse::ArcReply => "a reply to an arc's choice",
            ConditionUse::Calendar => "a calendar event's requirements",
            ConditionUse::PowerShape => "a power shape's conditions",
            ConditionUse::Sift => "a sifting pattern",
        }
    }

    pub fn provides(self) -> Provides {
        use ConditionUse as U;
        let p = |slots, state, here, decides| Provides {
            slots,
            state,
            here,
            decides,
            arc: false,
            event: false,
        };
        let arc = |slots, state, here| Provides {
            slots,
            state,
            here,
            decides: true,
            arc: true,
            event: false,
        };
        match self {
            // Inside the simulation's systems: the scheduler's reads only.
            U::DilemmaTrigger | U::GoalCondition | U::Ask => p(Slots::Cast, false, false, true),
            U::SceneVariant => p(Slots::Cast, true, true, false),
            U::FamilyTrigger => p(Slots::Family, true, false, true),
            U::PolicyUnlock | U::Calendar => p(Slots::None, true, false, true),
            U::TalkTopic | U::TalkLine | U::TalkVoice => p(Slots::Talk, true, true, false),
            U::Overheard => p(Slots::None, true, true, false),
            U::VisitVerb | U::VisitRisk => p(Slots::None, true, true, true),
            // Inside the simulation (the arcs system), at a jurisdiction;
            // the ledger never decides (STAGED_ARCS §2).
            U::ArcRaise | U::PowerShape => p(Slots::None, false, false, true),
            U::ArcEdge | U::ArcGate | U::ArcFacts => arc(Slots::Cast, false, false),
            // In a conversation (the whole state, its place).
            U::ArcReply => arc(Slots::Talk, true, true),
            // The pattern's roles are its slots; nothing but the event.
            U::Sift => Provides {
                slots: Slots::Cast,
                state: false,
                here: false,
                decides: true,
                arc: false,
                event: true,
            },
        }
    }

    /// Why `c` (not its `any` alternatives) is not allowed here, if it is
    /// not: the first need this use does not meet.
    pub fn refuses(self, c: &Condition) -> Option<String> {
        let n = c.needs();
        let p = self.provides();
        let what = self.label();
        let t = c.key();
        if p.event && !n.event && !matches!(c, Condition::Any { .. }) {
            return Some(format!(
                "a `{t}` condition in {what}: a pattern reads what happened (`event`, \
                 `event_by`), never the world as it is now"
            ));
        }
        if n.event && !p.event {
            return Some(format!(
                "`{t}` reads the event in focus; only a sifting pattern has one, and {what} has none"
            ));
        }
        if n.ledger && p.decides {
            return Some(format!(
                "a `{t}` condition in {what}: what the player knows frames what they are \
                 shown; it never decides whether something happens (DEC-091)"
            ));
        }
        if n.talk && p.slots != Slots::Talk {
            return Some(format!(
                "`{t}` reads a conversation (its speaker, subject or voice); {what} has none"
            ));
        }
        if n.arc && !p.arc {
            return Some(format!(
                "`{t}` reads an arc run (its marks, heat, days or roles); {what} has none"
            ));
        }
        if n.family && p.slots != Slots::Family {
            return Some(format!(
                "`{t}` reads a policy family's bound slot; only a family's trigger or expiry \
                 binds them, and {what} has none"
            ));
        }
        if n.cast && p.slots != Slots::Cast {
            return Some(format!(
                "`{t}` reads an actor cast in a role; {what} has no cast"
            ));
        }
        if n.slot && matches!(p.slots, Slots::None | Slots::Family) {
            return Some(format!(
                "this condition reads a slot (a conversation's speaker or subject, or a cast \
                 role); no slot is bound in {what}"
            ));
        }
        if n.state && !p.state {
            return Some(format!(
                "`{t}` reads what only the whole game state holds (the event log, people's \
                 routines, the clock); {what} is evaluated inside the simulation, where it never holds"
            ));
        }
        if n.here && !p.here {
            return Some(format!(
                "`{t}` reads where it is said or done (a place, a neighbourhood); {what} has none"
            ));
        }
        None
    }
}

/// Where a condition list is checked: the item, its use, its tier and the
/// slots bound there (a cast's role ids, or a conversation's slots).
#[derive(Clone, Copy, Debug)]
pub struct Site<'a> {
    pub owner: &'a str,
    pub at: ConditionUse,
    /// The item's tier (a non-local item uses tier-generic conditions only).
    pub tier: TierKey,
    pub slots: &'a [&'a str],
}

impl<'a> Site<'a> {
    pub fn new(owner: &'a str, at: ConditionUse, slots: &'a [&'a str]) -> Self {
        Site {
            owner,
            at,
            tier: TierKey::Local,
            slots,
        }
    }

    pub fn tier(mut self, tier: TierKey) -> Self {
        self.tier = tier;
        self
    }
}

// --- The one validator ----------------------------------------------------------------

/// Check a list of conditions (each, and `any` alternatives) where it is used.
pub fn check_all(b: &ContentBundle, site: &Site<'_>, cs: &[Condition], issues: &mut Vec<Issue>) {
    for c in cs {
        check(b, site, c, issues);
    }
}

/// Check one condition where it is used: allowed here (the table), tier,
/// slots that exist, and its own fields (real ids, sane ranges).
pub fn check(b: &ContentBundle, site: &Site<'_>, c: &Condition, issues: &mut Vec<Issue>) {
    let owner = site.owner;
    if let Some(why) = site.at.refuses(c) {
        issues.push(Issue::error(owner, &why));
        return;
    }
    if site.tier != TierKey::Local
        && c.tier() == CondTier::Local
        && !matches!(c, Condition::Any { .. })
    {
        issues.push(Issue::error(
            owner,
            &format!(
                "`{}` reads a town's state; a {} item uses only tier-generic conditions (DEC-098)",
                c.key(),
                match site.tier {
                    TierKey::Local => "local",
                    TierKey::Regional => "regional",
                    TierKey::National => "national",
                }
            ),
        ));
        return;
    }
    let cast = site.at.provides().slots == Slots::Cast;
    for s in c.slots() {
        if site.slots.contains(&s) {
            continue;
        }
        let msg = if cast {
            format!(
                "names unknown role `{s}` (roles: {})",
                site.slots.join(", ")
            )
        } else {
            format!(
                "unknown slot `{s}` here (expected {})",
                site.slots.join(", ")
            )
        };
        issues.push(Issue::error(owner, &msg));
    }
    fields(b, site, c, issues);
}

/// [min, max] within [lo, hi], with at least one bound.
fn range(
    owner: &str,
    what: &str,
    min: &Option<f64>,
    max: &Option<f64>,
    lo: f64,
    hi: f64,
    issues: &mut Vec<Issue>,
) {
    if min.is_none() && max.is_none() {
        issues.push(Issue::error(
            owner,
            &format!("a {what} condition needs a min or a max"),
        ));
    }
    for v in min.iter().chain(max.iter()) {
        if !(v.is_finite() && (lo..=hi).contains(v)) {
            issues.push(Issue::error(
                owner,
                &format!("a {what} bound {v} is outside [{lo}, {hi}]"),
            ));
        }
    }
    if let (Some(a), Some(z)) = (min, max)
        && a > z
    {
        issues.push(Issue::error(owner, &format!("{what} min is above max")));
    }
}

fn fields(b: &ContentBundle, site: &Site<'_>, c: &Condition, issues: &mut Vec<Issue>) {
    use Condition as C;
    let owner = site.owner;
    let err = |issues: &mut Vec<Issue>, m: String| issues.push(Issue::error(owner, &m));
    let warn = |issues: &mut Vec<Issue>, m: String| issues.push(Issue::warning(owner, &m));
    // A view of the player (or a favour, the broker, the rival) is someone
    // else's, never the player's own.
    let not_player = |slot: &str, issues: &mut Vec<Issue>| {
        if slot == "player" {
            issues.push(Issue::error(
                owner,
                "this condition is about someone's view of the player, not the player",
            ));
        }
    };
    let within = |m: &u16, issues: &mut Vec<Issue>| {
        if !(1..=120).contains(m) {
            issues.push(Issue::error(owner, "within_months must be 1–120"));
        }
    };
    match c {
        C::Crisis { kind, min_severity } => {
            // A pack may remove a crisis kind: the condition then never
            // holds (a warning).
            if let Some(k) = kind
                && b.crisis_index(k).is_none()
            {
                warn(
                    issues,
                    format!("unknown crisis `{k}` (the condition never holds)"),
                );
            }
            if !(min_severity.is_finite() && (0.0..=1.0).contains(min_severity)) {
                err(issues, "min_severity must be in [0, 1]".into());
            }
        }
        C::Indicator { min, max, .. } => {
            range(owner, "indicator", min, max, -1000.0, 1000.0, issues)
        }
        C::Concern {
            concern,
            concerns,
            top,
            ..
        } => {
            if concern.is_some() && !concerns.is_empty() {
                err(
                    issues,
                    "a concern condition names `concern` or `concerns`, not both".into(),
                );
            }
            if concern.is_none() && concerns.is_empty() {
                err(issues, "a concern condition needs concerns".into());
            }
            for k in concern.iter().chain(concerns.iter()) {
                // A pack may remove a concern: that alternative never holds.
                if b.concern_index(k).is_none() {
                    warn(
                        issues,
                        format!("unknown concern `{k}` (the condition never holds)"),
                    );
                }
            }
            if *top == Some(0) {
                err(issues, "concern `top` must be at least 1".into());
            }
        }
        C::Industry { drivers } => {
            if drivers.as_ref().is_some_and(|d| d.is_empty()) {
                err(
                    issues,
                    "industry `drivers`, when given, needs at least one driver".into(),
                );
            }
        }
        C::PlantClosure { within_months } | C::Drought { within_months } => {
            within(within_months, issues)
        }
        C::Disaster {
            within_months,
            hazard,
            except,
        } => {
            within(within_months, issues);
            if hazard.is_some() && !except.is_empty() {
                err(
                    issues,
                    "disaster: `except` reads any strike, so it goes without `hazard`".into(),
                );
            }
        }
        C::LawInForce { templates, .. } => {
            if templates.is_empty() {
                err(issues, "law_in_force needs templates".into());
            }
            for t in templates {
                if !b.policies.contains_key(t) && b.family(t).is_none() {
                    err(issues, format!("unknown policy or family `{t}`"));
                }
            }
        }
        C::RivalRecord { min, max } => range(owner, "rival_record", min, max, 0.0, 1.0, issues),
        C::PlayerAwareness { min, max } => {
            range(owner, "player_awareness", min, max, 0.0, 1.0, issues)
        }
        C::PlayerApproval { min, max } => {
            range(owner, "player_approval", min, max, -1.0, 1.0, issues)
        }
        C::Shedding { min } => {
            if !(min.is_finite() && (0.0..=1.0).contains(min)) {
                err(issues, "shedding `min` must be in [0, 1]".into());
            }
        }
        C::Present { occupations } => {
            if occupations.is_empty() {
                err(issues, "a present condition needs occupations".into());
            }
            for o in occupations {
                if b.occupation(o).is_none() {
                    err(issues, format!("unknown occupation `{o}`"));
                }
            }
        }
        C::DayPart { parts } => {
            if parts.is_empty() {
                err(issues, "a day_part condition needs parts".into());
            }
        }
        C::ElectionWithin { days } => {
            if *days == 0 || *days > 3650 {
                err(issues, "election_within days must be in 1..3650".into());
            }
        }
        C::Office { posts, role } => {
            if posts.is_empty() && role.is_none() {
                err(issues, "an office condition needs `posts` or `role`".into());
            }
            for w in posts.iter().chain(role.iter()) {
                if w != crate::OFFICE_ANY && w != crate::OFFICE_NONE && !b.is_role_word(w) {
                    err(
                        issues,
                        format!("unknown office word `{w}` (not a constitution role word)"),
                    );
                }
            }
        }
        C::Track { min, max, .. } => range(owner, "track", min, max, 0.0, 100.0, issues),
        C::Money { min, max } => range(owner, "money", min, max, -1e9, 1e9, issues),
        C::Answered {
            template,
            option,
            min_days,
            max_days,
            same_cast,
        } => match b.dilemma(template) {
            // A pack may remove the template: the condition never holds.
            None => warn(
                issues,
                format!("unknown dilemma `{template}` (the condition never holds)"),
            ),
            Some(t) => {
                if let Some(o) = option
                    && !t.options.iter().any(|x| &x.id == o)
                {
                    err(issues, format!("`{template}` has no option `{o}`"));
                }
                for r in same_cast {
                    if !t.roles.iter().any(|x| &x.id == r) {
                        err(
                            issues,
                            format!("same_cast role `{r}` is not a role of `{template}`"),
                        );
                    }
                }
                if *min_days > 3650 || max_days.is_some_and(|m| m < *min_days || m > 3650) {
                    err(
                        issues,
                        "answered days must be in 0..3650 with min ≤ max".into(),
                    );
                }
            }
        },
        C::SponsoredLaw {
            min_age_days,
            max_age_days,
            chance,
            ..
        } => {
            if *min_age_days > 3650 || max_age_days.is_some_and(|m| m < *min_age_days || m > 3650) {
                err(
                    issues,
                    "sponsored_law ages must be in 0..3650 with min ≤ max".into(),
                );
            }
            if !(chance.is_finite() && (0.0..=1.0).contains(chance)) {
                err(issues, "sponsored_law chance must be in [0, 1]".into());
            }
        }
        C::Knows { subject, min } => {
            crate::narrative::check_subject(owner, b, subject, issues);
            if *min == Level::Unknown {
                err(
                    issues,
                    "knows `min` must be heard, known or detailed".into(),
                );
            }
        }
        C::PlayerKnows { min, max, .. } => {
            if min.is_none() && max.is_none() {
                err(
                    issues,
                    "a player_knows condition needs a min or a max".into(),
                );
            }
            if let (Some(a), Some(z)) = (min, max)
                && a > z
            {
                err(issues, "player_knows min is above max".into());
            }
        }
        C::Occupation { occupations, .. } => {
            if occupations.is_empty() {
                err(issues, "an occupation condition needs roles".into());
            }
            for o in occupations {
                if b.occupation(o).is_none() && !b.is_role_word(o) {
                    err(issues, format!("unknown role `{o}`"));
                }
            }
        }
        C::Trait { traits, .. } => {
            if traits.is_empty() {
                err(issues, "a trait condition needs traits".into());
            }
            for t in traits {
                if b.trait_def(t).is_none() {
                    err(issues, format!("unknown trait `{t}`"));
                }
            }
        }
        C::Personality { axis, min, max, .. } => {
            if !crate::types::PERSONALITY_AXES.contains(&axis.as_str()) {
                err(issues, format!("unknown personality axis `{axis}`"));
            }
            range(owner, "personality", min, max, 0.0, 1.0, issues);
        }
        C::Goal { slot, goal } => {
            not_player(slot, issues);
            if b.goal(goal).is_none() {
                err(issues, format!("unknown goal `{goal}`"));
            }
        }
        C::Opinion { slot, min, max } => {
            not_player(slot, issues);
            range(owner, "opinion", min, max, -100.0, 100.0, issues);
        }
        C::Trust { slot, min, max } => {
            not_player(slot, issues);
            range(owner, "trust", min, max, 0.0, 1.0, issues);
        }
        C::PlayerDid { within_days, .. } => {
            if *within_days == 0 {
                err(
                    issues,
                    "a player_did condition needs `within_days` of at least 1".into(),
                );
            }
        }
        C::AskOutcome {
            slot, within_days, ..
        } => {
            not_player(slot, issues);
            if *within_days == 0 {
                err(
                    issues,
                    "an ask_outcome condition needs `within_days` of at least 1".into(),
                );
            }
        }
        C::Remembers { slot, kinds } => {
            not_player(slot, issues);
            if kinds.is_empty() {
                err(issues, "a remembers condition needs memory kinds".into());
            }
            for k in kinds {
                if !crate::types::MEMORY_KINDS.contains(&k.as_str()) {
                    err(issues, format!("unknown memory kind `{k}`"));
                }
            }
        }
        C::Favour { slot, .. }
        | C::BillCosts { slot, .. }
        | C::Met { slot, .. }
        | C::Familiar { slot, .. }
        | C::IsBroker { slot, .. }
        | C::IsRival { slot, .. }
        | C::FormerOfficeholder { slot, .. } => not_player(slot, issues),
        C::Tells { min, .. } => {
            if *min == Level::Unknown {
                err(
                    issues,
                    "a tells condition needs `heard`, `known` or `detailed` (unknown always holds)"
                        .into(),
                );
            }
        }
        C::Voice { voices } => {
            if voices.is_empty() {
                err(issues, "a voice condition needs voices".into());
            }
            for v in voices {
                if b.talk_voice(v).is_none() {
                    err(issues, format!("unknown voice `{v}`"));
                }
            }
        }
        C::About {
            kinds,
            places,
            workplace,
            home,
            office,
            works,
            here,
            tied,
            ..
        } => {
            let place_ok = kinds.is_empty() || kinds.contains(&AboutKind::Place);
            if (!places.is_empty() || workplace.is_some()) && !place_ok {
                err(
                    issues,
                    "an about condition with `places` or `workplace` needs the place kind".into(),
                );
            }
            for k in places {
                if b.place_kind(k).is_none() || crate::types::PSEUDO_PLACES.contains(&k.as_str()) {
                    err(issues, format!("unknown place kind `{k}`"));
                }
            }
            let ties = [home, office, works, here, tied];
            if ties.iter().any(|x| x.is_some())
                && !(kinds.is_empty() || kinds.contains(&AboutKind::Hood))
            {
                err(
                    issues,
                    "an about condition with `home`, `office`, `works`, `here` or `tied` needs the hood kind"
                        .into(),
                );
            }
        }
        C::HoodConcern { concern, top, .. } => {
            if b.concern_index(concern).is_none() {
                warn(
                    issues,
                    format!("unknown concern `{concern}` (the condition never holds)"),
                );
            }
            if *top == 0 {
                err(issues, "hood_concern `top` must be at least 1".into());
            }
        }
        C::HoodHazard { min, .. } | C::SectorDecline { min, .. } => {
            if !(min.is_finite() && (0.0..=1.0).contains(min)) {
                err(issues, format!("{} `min` must be in [0, 1]", c.key()));
            }
        }
        C::Arc {
            arc, stages, marks, ..
        } => match b.arcs.iter().find(|a| &a.id == arc) {
            // A pack may remove an arc: the condition then never holds.
            None => warn(
                issues,
                format!("unknown arc `{arc}` (the condition never holds)"),
            ),
            Some(a) => {
                for s in stages {
                    if a.stage(s).is_none() {
                        err(issues, format!("`{arc}` has no stage `{s}`"));
                    }
                }
                let set = a.sets_marks();
                for m in marks {
                    if !set.contains(m.as_str()) {
                        err(issues, format!("nothing in `{arc}` sets the mark `{m}`"));
                    }
                }
            }
        },
        C::ArcMark { mark, .. } => {
            if mark.is_empty() {
                err(issues, "an arc_mark condition names a mark".into());
            }
        }
        C::ArcScene { min_pm, max_pm, .. } => {
            if let (Some(lo), Some(hi)) = (min_pm, max_pm)
                && lo > hi
            {
                err(issues, "arc_scene: min_pm is at most max_pm".into());
            }
        }
        C::ArcHeat { min, max } => range(owner, "arc_heat", min, max, 0.0, 1.0, issues),
        C::ArcDays { min, max } => range(owner, "arc_days", min, max, 0.0, 3650.0, issues),
        C::Displaced { min, max, .. } | C::Recovered { min, max, .. } => {
            // Without bounds it is a reading (an arc's `facts`).
            if min.is_some() || max.is_some() {
                range(owner, c.key(), min, max, 0.0, 1.0, issues);
            }
        }
        C::ArcLastTurn { stage, .. } => {
            if stage.is_empty() {
                err(issues, "an arc_last_turn condition names a stage".into());
            }
        }
        C::PowerShape { shapes, .. } => {
            if shapes.is_empty() {
                err(issues, "a power_shape condition names a shape".into());
            }
            for x in shapes {
                if b.power_shape(x).is_none() {
                    warn(issues, format!("power_shape: unknown shape `{x}`"));
                }
            }
        }
        C::SeatShare { min, max, .. } => range(owner, "seat_share", min, max, 0.0, 1.0, issues),
        C::Organisations { min, .. } | C::KinInPosts { min } => {
            if *min == 0 || *min > 20 {
                err(issues, format!("{}: `min` is 1–20", c.key()));
            }
        }
        C::Outlet { reach_min } => {
            if !(reach_min.is_finite() && (0.0..=1.0).contains(reach_min)) {
                err(issues, "outlet: `reach_min` is within [0, 1]".into());
            }
        }
        C::BelievesNobody { .. } => {}
        C::BodyMajority { share, .. } => {
            if share.is_some_and(|s| !(0.5..=1.0).contains(&s)) {
                err(issues, "body_majority: `share` is 0.5..1".into());
            }
        }
        C::BudgetYear { min, max } => range(owner, "budget_year", min, max, 0.0, 3660.0, issues),
        C::BudgetBalance { min, max } => {
            if min.is_some() || max.is_some() {
                range(owner, "budget_balance", min, max, -10.0, 10.0, issues);
            }
        }
        C::Fiscal { from, to, min, max } => {
            if min.is_some() || max.is_some() {
                range(owner, "fiscal", min, max, 0.0, 100.0, issues);
            }
            if let (Some(a), Some(b)) = (from, to)
                && a > b
            {
                err(issues, "fiscal: `from` is a step at or below `to`".into());
            }
        }
        C::Case { min, max, .. } => {
            if min.is_some() || max.is_some() {
                range(owner, "case", min, max, 0.0, 1.0, issues);
            }
        }
        C::HiddenFact { kind, .. } => {
            if !crate::media::hidden_kinds(b).contains(kind) {
                err(
                    issues,
                    format!("hidden_fact: no act or option leaves a hidden fact of kind `{kind}`"),
                );
            }
        }
        C::Housing {
            slot,
            tightest,
            min_vacancy,
            max_vacancy,
            min_arrivals,
            max_arrivals,
            min_outrun,
        } => {
            if *tightest && slot.is_some() {
                err(
                    issues,
                    "housing: `tightest` reads every neighbourhood, `slot` one: not both".into(),
                );
            }
            if min_outrun.is_some() {
                range(
                    owner,
                    "housing outrun",
                    min_outrun,
                    &None,
                    0.0,
                    100.0,
                    issues,
                );
            }
            for (what, lo, hi) in [
                ("housing vacancy", min_vacancy, max_vacancy),
                ("housing arrivals", min_arrivals, max_arrivals),
            ] {
                if lo.is_some() || hi.is_some() {
                    range(owner, what, lo, hi, 0.0, 1.0, issues);
                }
            }
        }
        C::BodySupport {
            opinion, min, max, ..
        } => {
            if opinion.is_some_and(|o| !(-100.0..=100.0).contains(&o)) {
                err(issues, "body_support: `opinion` is −100..100".into());
            }
            if min.is_some() || max.is_some() {
                range(owner, "body_support", min, max, 0.0, 1.0, issues);
            }
        }
        C::Plant {
            status,
            closes_within_days,
            ..
        } => {
            if closes_within_days.is_some_and(|d| d > 3660) {
                err(issues, "plant: `closes_within_days` is at most 3660".into());
            }
            if closes_within_days.is_some()
                && !status.is_empty()
                && !status.contains(&PlantState::Threatened)
            {
                err(
                    issues,
                    "plant: `closes_within_days` reads a notice, so `status` allows `threatened`"
                        .into(),
                );
            }
        }
        C::Investment { min, max, .. } => {
            if min.is_some() || max.is_some() {
                range(owner, "investment", min, max, 0.0, 10.0, issues);
            }
        }
        C::WorksOpened { .. } => {}
        C::Union { min, max, .. } => {
            if min.is_some() || max.is_some() {
                range(owner, "union", min, max, 0.0, 1.0, issues);
            }
            if b.economy.union.organised.is_empty() {
                err(
                    issues,
                    "a `union` condition needs `economy.union.organised` sectors".into(),
                );
            }
        }
        C::Heatwave {
            min_care, max_care, ..
        } => {
            if min_care.is_some() || max_care.is_some() {
                range(owner, "heatwave care", min_care, max_care, 0.0, 1.0, issues);
            }
        }
        C::Recount { .. } => {
            let ruled = b
                .constitutions
                .values()
                .flat_map(|c| c.tiers.iter())
                .any(|t| {
                    t.elections
                        .iter()
                        .chain(t.posts().filter_map(|p| p.calendar()))
                        .any(|cal| cal.recount.is_some())
                });
            if !ruled {
                err(
                    issues,
                    "a `recount` condition needs a constitution whose election law has a `recount` rule"
                        .into(),
                );
            }
        }
        C::PartySecret { .. } | C::HoldsPost { .. } | C::Charges { .. } => {}
        C::GroupOpinion {
            max,
            min_share,
            max_share,
            ..
        } => {
            if let Some(m) = max
                && !(-100.0..=100.0).contains(m)
            {
                err(
                    issues,
                    format!("a `group_opinion` max must be in -100..100, got {m}"),
                );
            }
            if min_share.is_some() || max_share.is_some() {
                range(
                    owner,
                    "group_opinion share",
                    min_share,
                    max_share,
                    0.0,
                    1.0,
                    issues,
                );
            }
        }
        C::Club {
            min_crowd,
            max_crowd,
            min_share,
            max_share,
            ..
        } => {
            if min_crowd.is_some() || max_crowd.is_some() {
                range(
                    owner,
                    "club crowd",
                    min_crowd,
                    max_crowd,
                    0.0,
                    1.0e6,
                    issues,
                );
            }
            if min_share.is_some() || max_share.is_some() {
                range(owner, "club share", min_share, max_share, 0.0, 1.0, issues);
            }
            if b.place_kind("club")
                .and_then(|k| k.attendance.as_ref())
                .is_none()
            {
                err(
                    issues,
                    "a `club` condition needs a `club` place kind with `attendance`".into(),
                );
            }
        }
        C::Any { of } => {
            if of.is_empty() {
                err(issues, "an `any` condition needs alternatives".into());
            }
            for x in of {
                check(b, site, x, issues);
            }
        }
        C::Water { .. }
        | C::Dry
        | C::Broker
        | C::Rival
        | C::Scandal { .. }
        | C::Headline
        | C::Phase { .. }
        | C::MonthsInPlay { .. }
        | C::Campaigning { .. }
        | C::HoldsPower { .. }
        | C::LastRace { .. }
        | C::SponsorsBill { .. }
        | C::PartyLineAgainstWard { .. }
        | C::CanVote { .. }
        | C::PlaceOpen { .. }
        | C::PlaceClosed { .. } => {}
        C::Opponent {
            race,
            won,
            within_days,
            ..
        } => {
            if *race == OpponentRace::Now && (won.is_some() || within_days.is_some()) {
                err(
                    issues,
                    "opponent: `won` and `within_days` are about the last race (`race: \"last\"`)"
                        .into(),
                );
            }
            if within_days.is_some_and(|d| !(1..=3650).contains(&d)) {
                err(issues, "opponent: within_days must be 1–3650".into());
            }
        }
        C::NpcDid { within_days, .. } => {
            if !(1..=3650).contains(within_days) {
                err(issues, "npc_did: within_days must be 1–3650".into());
            }
        }
        C::Event { kinds, detail } => {
            use crate::sift::{Detail, event_kind};
            if kinds.is_empty() {
                err(issues, "an `event` condition needs kinds".into());
            }
            for k in kinds {
                match event_kind(k) {
                    None => err(issues, format!("event: unknown event kind `{k}`")),
                    Some(Detail::None) if !detail.is_empty() => {
                        err(issues, format!("event: a `{k}` has no detail to test"))
                    }
                    Some(Detail::Words(ws)) => {
                        for d in detail {
                            if !ws.contains(&d.as_str()) {
                                err(
                                    issues,
                                    format!(
                                        "event: `{d}` is no detail of a `{k}` (one of {})",
                                        ws.join(", ")
                                    ),
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        C::EventBy { by, acts, role, .. } => match by {
            EventAgent::Player => {
                if role.is_some() {
                    err(
                        issues,
                        "event_by: `role` is for `by: someone` (the player is `player`)".into(),
                    );
                }
                for a in acts {
                    if !crate::sift::PLAYER_ACTS.contains(&a.as_str()) {
                        err(issues, format!("event_by: unknown player act `{a}`"));
                    }
                }
            }
            EventAgent::Someone => {
                if !acts.is_empty() {
                    err(
                        issues,
                        "event_by: `acts` are the player's (`by: player`)".into(),
                    );
                }
            }
        },
        C::Sifted {
            patterns,
            within_days,
            ..
        } => {
            if !(1..=3650).contains(within_days) {
                err(issues, "sifted: within_days must be 1–3650".into());
            }
            for p in patterns {
                match b.sift_pattern(p) {
                    None => err(issues, format!("sifted: unknown sifting pattern `{p}`")),
                    Some(x) if x.talk.is_none() => err(
                        issues,
                        format!("sifted: `{p}` has no `talk`: nobody tells it"),
                    ),
                    Some(_) => {}
                }
            }
        }
        C::Proposal { family } => {
            if b.family(family).is_none() {
                err(
                    issues,
                    format!("proposal: unknown policy family `{family}`"),
                );
            }
        }
    }
}

// --- The schema accepts the old spellings ------------------------------------------------

/// The generated schema knows nothing of serde aliases: accept `role`
/// wherever `slot` is a field, and `live_crisis` as a `crisis` without a
/// kind, as the parser does.
fn old_spellings(schema: &mut schemars::Schema) {
    use serde_json::{Value, json};
    let Some(Value::Array(variants)) = schema.get_mut("oneOf") else {
        return;
    };
    let mut live = None;
    for v in variants.iter_mut() {
        let Some(o) = v.as_object_mut() else {
            continue;
        };
        let tag = o
            .get("properties")
            .and_then(|p| p.get("type"))
            .and_then(|t| t.get("const"))
            .and_then(|c| c.as_str())
            .map(str::to_string);
        if tag.as_deref() == Some("crisis") {
            let mut l = Value::Object(o.clone());
            if let Some(p) = l.get_mut("properties").and_then(|p| p.as_object_mut()) {
                p.remove("kind");
                p.insert(
                    "type".into(),
                    json!({ "const": "live_crisis", "type": "string" }),
                );
            }
            if let Some(m) = l.as_object_mut() {
                m.insert(
                    "description".into(),
                    json!("The old spelling of a `crisis` without a `kind`."),
                );
            }
            live = Some(l);
        }
        let slot = o.get("properties").and_then(|p| p.get("slot")).cloned();
        let Some(slot) = slot else {
            continue;
        };
        if let Some(p) = o.get_mut("properties").and_then(|p| p.as_object_mut()) {
            p.insert("role".into(), slot);
        }
        let required = o
            .get_mut("required")
            .and_then(|r| r.as_array_mut())
            .is_some_and(|r| {
                let had = r.iter().any(|x| x == "slot");
                r.retain(|x| x != "slot");
                had
            });
        if required {
            o.insert(
                "oneOf".into(),
                json!([{ "required": ["slot"] }, { "required": ["role"] }]),
            );
        }
    }
    if let Some(l) = live {
        variants.push(l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Condition {
        serde_json::from_str(s).unwrap_or_else(|e| panic!("{s}: {e}"))
    }

    #[test]
    fn old_spellings_parse() {
        assert_eq!(
            parse(r#"{ "type": "live_crisis", "min_severity": 0.3 }"#),
            Condition::Crisis {
                kind: None,
                min_severity: 0.3
            }
        );
        assert_eq!(
            parse(r#"{ "type": "opinion", "role": "holder", "min": 10 }"#),
            Condition::Opinion {
                slot: "holder".into(),
                min: Some(10.0),
                max: None
            }
        );
        assert!(
            serde_json::from_str::<Condition>(
                r#"{ "type": "opinion", "role": "a", "slot": "b", "min": 1 }"#
            )
            .is_err()
        );
    }

    #[test]
    fn worry_defaults_follow_the_spelling() {
        let d = parse(r#"{ "type": "concern", "concern": "concern.jobs" }"#);
        let w = d.worry().unwrap();
        assert_eq!((w.top, w.by, w.of), (3, Worry::Measured, ConcernOf::Town));
        let t = parse(r#"{ "type": "concern", "of": "speaker", "concerns": ["concern.jobs"] }"#);
        let w = t.worry().unwrap();
        assert_eq!((w.top, w.by, w.of), (1, Worry::Felt, ConcernOf::Speaker));
    }
}
