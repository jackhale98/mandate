//! Politics parameters (DEC-027 to DEC-030, DEC-071): NPC utility AI, votes, turnout, polls, campaigns, party id.

use super::*;

// --- Politics parameters (DEC-027 to DEC-030, DEC-071) -----------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PoliticsParams {
    /// Parties generated per world under plurality rules (two majors plus minors).
    pub party_count: u8,
    pub party_names: PartyNameParts,
    pub vote: VoteParams,
    pub turnout: TurnoutParams,
    pub polls: PollParams,
    pub campaign: CampaignParams,
    pub party_id: PartyIdParams,
    pub ai: AiParams,
    /// How a party takes a position on a bill (the party line, DEC-027).
    pub party_line: PartyLineParams,
    /// How well votes are counted, as a recount finds (STAGED_ARCS §8 item
    /// 11): the model a constitution's recount rule is read against.
    pub count: CountParams,
}

/// The count-error model (STAGED_ARCS §8 item 11). A count as declared is
/// what the tally gave; a recount reads each candidate's pile again and
/// finds it out by a keyed draw, a normal share of the pile (`error_sd`)
/// held within `error_max` either way; a share of all the ballots
/// (`doubtful_sd`, a half-normal, within `error_max`) is in dispute at the
/// recount, times `1 + scrutiny` where a side had scrutineers there to
/// challenge them. `error_max` is under every recount rule's `margin`
/// (validated), so a recount can change no result declared by more than
/// the margin. A re-run moves each candidate's share by a keyed normal
/// draw (`rerun_sd`), at `rerun_turnout` of the first poll's turnout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CountParams {
    pub error_sd: f64,
    pub error_max: f64,
    pub doubtful_sd: f64,
    pub scrutiny: f64,
    pub rerun_sd: f64,
    pub rerun_turnout: f64,
}

/// The party line: one rule for the player's whip and for NPC members
/// (DEC-030). `score` = `platform` × the bill's fit with the party's
/// platform (−1..1) + a term for who sponsors it; inside ±`free_band` the
/// vote is free.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartyLineParams {
    /// Weight of the bill's fit with the party's platform.
    pub platform: f64,
    /// Sponsor terms: a bill from the party's own member, from the party that
    /// governs (holds the signing office), and from any other party.
    pub own_sponsor: f64,
    pub governing_sponsor: f64,
    pub other_sponsor: f64,
    /// A score inside ±this is a free vote.
    pub free_band: f64,
    /// How hard a whipped NPC member is pulled: lean = this × score × the
    /// member's loyalty factor.
    pub npc_pull: f64,
    /// A line binds only as hard as there is someone to hold it against
    /// (playtest 2026-12-26, finding 9): the share of `npc_pull` that is left
    /// in a body where every member is of the one party, and the share of
    /// the seats held by others at which the line pulls in full (between
    /// the two, in proportion).
    pub unopposed: f64,
    pub opposed_at: f64,
}

// --- NPC utility AI (DEC-030, DEC-071 §8) ---------------------------------------

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum AiAction {
    Canvass,
    TownHall,
    Advertise,
    Fundraise,
    Lobby,
    ProposeBill,
    /// Take an opening the power broker offers (M6 note 27, DEC-030).
    Broker,
    Rest,
}

/// Normalised (0..1) inputs the engine computes for an NPC each decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AiInput {
    /// 1 while the NPC is a candidate in an open race.
    Campaigning,
    /// 0 at the start of the campaign, 1 on election eve.
    ElectionNear,
    /// 1 for a dead heat (from polls when published, else party strength).
    RaceCloseness,
    /// 1 − the NPC's mean awareness among the race's voters.
    Unknown,
    /// Campaign funds relative to a few weeks of advertising.
    Funds,
    /// Strength of the NPC's view on the most important pending bill.
    BillStake,
    /// 1 when that bill's vote is on a knife edge.
    BillCloseness,
    /// Appeal of the NPC's best policy idea (own values and constituents).
    Agenda,
    /// 1 if the NPC has no bill of their own pending.
    NoOwnBill,
    /// 1 when the council has few bills pending.
    CouncilFree,
    /// Worth of the NPC's best opening with the power broker
    /// (`characters.broker.npc_*`).
    BrokerOpening,
    /// Always 1.
    Constant,
}

/// Response curve mapping an input (0..1) to a score (0..1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[schemars(tag = "type", !remote)]
pub enum Curve {
    /// m·x + b, clamped to 0..1.
    Linear { m: f64, b: f64 },
    /// 1 / (1 + e^(−k (x − x0))).
    Logistic { k: f64, x0: f64 },
    /// `lo` below `x`, `hi` at or above.
    Step { x: f64, lo: f64, hi: f64 },
}
mandate_core::internally_tagged!(Curve, "type");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Consideration {
    pub input: AiInput,
    pub curve: Curve,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiActionDef {
    pub action: AiAction,
    pub weight: f64,
    pub considerations: Vec<Consideration>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiProfileMult {
    pub action: AiAction,
    pub mult: f64,
}

/// Strategic profile (brief §9.4): multiplies action scores.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiProfile {
    pub id: String,
    pub mults: Vec<AiProfileMult>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiParams {
    /// Choose by weighted chance among the best `top_n` scores.
    pub top_n: u8,
    pub actions: Vec<AiActionDef>,
    pub profiles: Vec<AiProfile>,
}

/// Words for generated party names: an attitude-led adjective plus a noun.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartyNameParts {
    pub nouns: Vec<String>,
    pub by_attitude: Vec<AttitudeWords>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AttitudeWords {
    /// An attitude key, e.g. `redistribution`.
    pub attitude: String,
    pub pro: Vec<String>,
    pub anti: Vec<String>,
}

/// Per-cohort vote utility (DEC-028, DEC-071 §1–2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoteParams {
    pub issue_weight: f64,
    /// Directional share β at low and high polarisation.
    pub beta_low: f64,
    pub beta_high: f64,
    /// Mean attitude standard deviation mapped to β_low and β_high.
    pub polarization_low: f64,
    pub polarization_high: f64,
    pub party_weight: f64,
    /// Loyalty counts up to a point (tuning pass, 2026-12-17): a cohort's
    /// attachment to a candidate's party counts at most this much (0..1;
    /// 1 is no cap) before `party_weight`, so the most attached
    /// neighbourhoods do not hand a safe seat to its party whatever the
    /// candidates do.
    pub party_cap: f64,
    pub valence_weight: f64,
    /// The record: utility per unit of (approval of the government − the
    /// nation's mean approval +
    /// `retro_economy_weight` × the benchmarked economy), before the
    /// executive and media multipliers.
    pub retrospective_weight: f64,
    /// Retrospective weight multiplier for executive offices.
    pub executive_multiplier: f64,
    pub home_ward_bonus: f64,
    /// Share of retrospective blame partisans forgive their own side.
    pub partisan_discount: f64,
    /// Awareness floor for an incumbent within their constituency.
    pub incumbent_awareness: f64,
    /// Awareness of a fresh challenger before campaigning.
    pub challenger_awareness: f64,
    /// Per-candidate race shock (utility units).
    pub race_shock_sd: f64,
    /// National swing per party shared by every race in an election.
    pub national_swing_sd: f64,
    /// Wasted-vote penalty for candidates whose party is weak locally (Duverger).
    pub strategic_weight: f64,
    /// Minor parties contest only where their attachment share reaches this.
    pub minor_party_threshold: f64,
    /// An incumbent's record of visible work (DEC-076). Below the baseline,
    /// opponents campaign on it and every voter hears (`record_penalty` per
    /// point, not discounted by awareness); above it, voters who know the
    /// incumbent reward it a little (`record_bonus`).
    pub record_penalty: f64,
    pub record_bonus: f64,
    pub record_baseline: f64,
    /// Below this Standing the party will not renominate its own officeholder.
    pub renomination_standing: f64,
    /// Issue salience (DEC-078 decision 3): every attitude's raw salience in
    /// a town is this base plus each concern's level × |its weight on the
    /// attitude|; the vector is then scaled to a mean of 1, so the issue
    /// weight keeps its meaning. A larger base mutes local priorities.
    pub salience_base: f64,
    /// Perceived position on a partisan ballot: the candidate's own views and
    /// their party's platform, blended with these weights.
    pub perceived_own_weight: f64,
    pub perceived_party_weight: f64,
    /// Valence: weight of oratory and of integrity (each around its midpoint).
    pub valence_oratory: f64,
    pub valence_integrity: f64,
    /// Share of the incumbent's record carried by the governing party's new nominee.
    pub governing_party_record: f64,
    /// Weight of the town's benchmarked economy in retrospection, beside
    /// approval of the local government.
    pub retro_economy_weight: f64,
    /// Retrospective signal per point of local unemployment change beyond the
    /// national change over a year (clamped to ±1).
    pub retro_unemployment_scale: f64,
    /// Weight of the town's unemployment rate now above the nation's, beside
    /// the year's change, in the benchmarked economy.
    pub retro_level_weight: f64,
    /// Media attention on a town's record: a base, plus its share of the region's people.
    pub media_base: f64,
    pub media_town_share: f64,
    /// Weight of voters' approval of the player in the player's own races.
    pub player_approval_weight: f64,
    /// Local viability of a candidate without a party.
    pub independent_viability: f64,
    /// Starting awareness: the player as incumbent and other sitting
    /// officeholders in town (shares of `incumbent_awareness`), the bonus in a
    /// candidate's home neighbourhood, and the cap.
    pub player_incumbent_awareness: f64,
    pub officeholder_awareness: f64,
    pub home_awareness_bonus: f64,
    pub awareness_cap: f64,
    /// Name recognition has diminishing returns: awareness up to
    /// `awareness_known` counts in full, each point beyond it
    /// `awareness_beyond` of a point (being known is what matters).
    pub awareness_known: f64,
    pub awareness_beyond: f64,
    /// Time for a change (audit fix 4): in a race for an office, the
    /// candidate of the party that holds it pays this much utility per
    /// consecutive term the party has won beyond `change_grace_terms`, at
    /// most `change_cap_terms` terms' worth, from every voter but in
    /// proportion to how little they are attached to that party.
    pub change_per_term: f64,
    pub change_grace_terms: u8,
    pub change_cap_terms: u8,
    /// The player's coattails (audit fix 4): in a race for an office where
    /// the player is not a candidate, their party's nominee gains this ×
    /// each cohort's awareness × approval of the player (negative when the
    /// player is disliked).
    pub coattail_weight: f64,
    /// Who stands against a party that holds an office (audit fix 4).
    pub challenger: ChallengerParams,
    /// A member's challenge to their own party's holder (DEC-015; owner,
    /// 2026-12-16, decision 4).
    pub primary: PrimaryParams,
}

/// A challenge to the party's sitting holder for an office, decided by the
/// office's candidate selection (DEC-015, `OfficeDef::candidate_selection`)
/// the day the campaign opens. The challenger's chance is the logistic of
/// `edge` + `record` × (their record − the holder's) + `standing` ×
/// (their Standing − 50) ÷ 100 + `discontent` × (the nation's approval of
/// local government − the jurisdiction's) + `scandal` × (the holder's
/// scandal − theirs): the odds shown are the odds rolled. A challenger who
/// loses pays `loss_standing` with the party.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrimaryParams {
    pub open_primary: PrimaryWeights,
    pub party_members: PrimaryWeights,
    pub party_leadership: PrimaryWeights,
    pub loss_standing: f64,
}

/// What one selectorate weighs in a challenge ([`PrimaryParams`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrimaryWeights {
    /// The holder's edge (negative: the challenger starts behind).
    pub edge: f64,
    pub record: f64,
    pub standing: f64,
    pub discontent: f64,
    pub scandal: f64,
}

impl PrimaryParams {
    /// The weights of a selection method.
    pub fn weights(&self, how: CandidateSelection) -> &PrimaryWeights {
        match how {
            CandidateSelection::OpenPrimary => &self.open_primary,
            CandidateSelection::PartyMembers => &self.party_members,
            CandidateSelection::PartyLeadership => &self.party_leadership,
        }
    }
}

/// A credible challenger appears when the governing party is weak (audit
/// fix 4). Its weakness `w` (0..1) = `record_scale` × (the nation's
/// approval of local government − the jurisdiction's) + `per_term` × its
/// consecutive terms beyond `change_grace_terms`, clamped. Then an
/// ambitious member of another party runs for the office with chance
/// `member_runs` + (1 − `member_runs`) × w (instead of `member_runs`), and
/// a fresh recruit's oratory and integrity move `quality` × w of the way to 1.
///
/// A seat's sitting member is weak by their own record (tuning pass,
/// 2026-12-15): w = `seat_record_scale` × (`record_baseline` − record),
/// clamped. Each other party then brings back a former officeholder (a
/// known name) with chance 0.6 + 0.4 × w, and a recruit moves `quality` × w
/// of the way to 1, as for an office.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChallengerParams {
    pub record_scale: f64,
    pub per_term: f64,
    pub member_runs: f64,
    pub quality: f64,
    pub seat_record_scale: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TurnoutParams {
    /// Turnout multiplier for a standalone local election.
    pub standalone: f64,
    pub concurrent: f64,
    /// Weight on last election's turnout (habit).
    pub habit: f64,
    /// Extra turnout from a fully mobilised neighbourhood.
    pub mobilisation_max: f64,
    /// After an election, each cohort's habit is its neighbourhood's turnout ×
    /// (`habit_base` + `habit_propensity` × its own turnout propensity).
    pub habit_base: f64,
    pub habit_propensity: f64,
    /// Duty (audit fix 7): a cohort's propensity scales by 1 +
    /// `trust_duty` × (its trust in the town hall − `trust_mid`); those who
    /// think "they are all the same" stay at home.
    pub trust_duty: f64,
    pub trust_mid: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PollParams {
    pub pollsters: Vec<String>,
    pub sample_size: u32,
    /// House-effect standard deviation (share points, 0..1 scale).
    pub house_sd: f64,
    /// Election-wide shared error on election eve (share, 0..1 scale).
    pub shared_sd: f64,
    /// Shared error multiplier at the start of the campaign.
    pub early_multiplier: f64,
    pub every_days: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignParams {
    pub persuasion_half_life_days: f64,
    pub awareness_per_canvass: f64,
    pub persuasion_per_canvass: f64,
    pub mobilisation_per_canvass: f64,
    /// Each repeated contact in a neighbourhood is worth this fraction of the last.
    pub diminishing: f64,
    pub ad_cost: i64,
    pub awareness_per_ad: f64,
    /// NPC campaign effort in abstracted races (contacts per week per candidate).
    pub npc_contacts_per_week: f64,
    /// Abstracted NPC effort scales with `npc_effort_base` + oratory.
    pub npc_effort_base: f64,
    /// Share of recent contacts remembered each week (diminishing returns recover).
    pub contact_memory: f64,
    /// Each further ad in a turn is worth this fraction of the last.
    pub ad_saturation: f64,
    /// Persuasion of one ad buy, as a share of one canvass contact's.
    pub ad_persuasion_share: f64,
    /// The player campaigns for the ticket (audit fix 4): their contact in
    /// a neighbourhood also reaches their party's nominee for an office
    /// there, at this share, when the player is not a candidate for it.
    pub ticket_share: f64,
}

/// Mover–stayer party attachment (DEC-071 §3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartyIdParams {
    /// Share of adults attached to any party, by age band (young → old).
    pub attached_by_age: [f64; 4],
    /// Durable share of attachment.
    pub stayer_share: f64,
    /// Yearly pull of the mover share toward current evaluations.
    pub mover_rate: f64,
    /// Sharpness of attachment by ideological distance.
    pub sharpness: f64,
    /// Credit or blame for the party running the town hall: attachment to it
    /// scales by 1 + (approval − the nation's mean approval) × this (audit
    /// fix 4: an ordinary year earns the governing party nothing).
    pub governing_credit: f64,
}
