//! Office views (M3): the player's desk, bills with whip counts, the council,
//! the policy catalogue, and town opinion. Estimates shown here are what the
//! player can know (whip counts are probabilities, REQ-013).

use crate::knowledge::{Gate, KnowledgeLevelDto, gate_concerns, gate_ward_support};
use crate::views::DateView;
use mandate_content::{ParamDef, TierKey};
use mandate_core::CollectBTree;
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use mandate_sim::actions::{lobbying, player_powers};
use mandate_sim::player::knowledge::{Level, Subject};
use mandate_sim::policy::{
    Ballot, Clause, LeanParts, PolicyInstance, PolicyStatus, ballot_of, executive_lean,
    legislature_parts, public_support, sign_probability, yes_probability,
};
use mandate_sim::politics::Politician;
use mandate_sim::world::{ConstituencyId, MunicipalityId};
use mandate_sim::{Engine, State};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A simulated downside of a policy (DEC-073), for display.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SideEffectView {
    /// `disruption` | `grievance` | `labour_supply`
    pub kind: String,
    /// Who it touches: `low` | `middle` | `high` | `all`.
    pub group: String,
    /// Only older residents (45+).
    pub older: bool,
    /// Size at these parameters (positive = harm).
    pub amount: f64,
    /// The size in words: `small` | `moderate` | `large` | `relief`.
    pub size: String,
}

/// The size of a side effect in words (DEC-073: trade-offs before the choice).
pub fn side_effect_size(amount: f64) -> &'static str {
    let v = amount.abs();
    if amount < 0.0 {
        "relief"
    } else if v < 0.04 {
        "small"
    } else if v < 0.12 {
        "moderate"
    } else {
        "large"
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActionCostView {
    pub action: String,
    pub slots: u32,
    pub health: f64,
}

pub fn side_effects_view(
    t: &mandate_content::PolicyTemplate,
    p: &PolicyInstance,
) -> Vec<SideEffectView> {
    use mandate_content::{ClassKey, SideEffectDef as S};
    let class = |c: Option<ClassKey>| match c {
        Some(ClassKey::Low) => "low",
        Some(ClassKey::Middle) => "middle",
        Some(ClassKey::High) => "high",
        None => "all",
    };
    t.side_effects
        .iter()
        .map(|fx| {
            let amount = mandate_sim::policy::side_effect_amount(fx, p);
            let (group, older, amount) = match fx {
                S::Disruption { .. } => ("all", false, amount),
                S::Grievance {
                    class: c,
                    min_age_band,
                    ..
                } => (class(*c), *min_age_band >= 2, amount),
                // Fewer people working is the harm.
                S::LabourSupply { class: c, .. } => (class(Some(*c)), false, -amount),
            };
            SideEffectView {
                kind: fx.key().into(),
                group: group.into(),
                older,
                amount,
                size: side_effect_size(amount).into(),
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TracksView {
    pub viability: f64,
    pub legal_jeopardy: f64,
    pub threat: f64,
    pub standing: f64,
    pub health: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActionLogView {
    pub date: DateView,
    pub action_key: String,
    pub outcome_key: String,
    pub args: std::collections::BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerView {
    pub politician: u32,
    pub name: String,
    pub party: Option<u32>,
    /// Fluent key of the title of the player's first post (`role-<word>`),
    /// or `role-private` out of office: derived from `posts`.
    pub role_key: String,
    /// The constitution posts the player holds (DEC-098; one in M6, none
    /// out of office).
    pub posts: Vec<crate::post::PostDto>,
    pub municipality: String,
    pub municipality_id: u32,
    pub ward_number: u32,
    pub ward_id: u32,
    pub slots_total: u32,
    pub slots_left: u32,
    pub late_night_available: bool,
    pub mandate: f64,
    pub money: f64,
    pub staff: u32,
    pub tracks: TracksView,
    pub can_propose: bool,
    pub recent_actions: Vec<ActionLogView>,
    /// Slots this turn after exhaustion (health below 35 / 15 costs a slot).
    pub slot_cap: u32,
    pub press_gaffe_risk: f64,
    pub ads_left: u32,
    pub ad_cost: f64,
    pub action_costs: Vec<ActionCostView>,
    /// Visible work in office (0..100), DEC-076.
    pub record: f64,
    /// Below this Standing the party will not renominate the player.
    pub renomination_standing: f64,
    /// Shady actions with their payoff and risk line (DEC-034, DEC-073).
    pub shady: Vec<crate::media::ShadyOfferView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParamView {
    pub id: String,
    pub name_key: String,
    pub unit_key: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
    /// A sum a law pays out: the value is in the starting year's money and
    /// the law pays it × the price level, given here (playtest 2026-12-15:
    /// "400 per year" on the slider, "Pays 620" on the card). None for
    /// any other parameter.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SupportView {
    /// −1..1 by class and overall (turnout-weighted): to 0.1 when the
    /// player knows who supports it, exact in detail, `None` below that
    /// (DEC-091).
    pub low: Option<f64>,
    pub middle: Option<f64>,
    pub high: Option<f64>,
    pub overall: Option<f64>,
    /// The overall figure in a word, always shown: `popular` | `divisive` |
    /// `unpopular` (Fluent `support-band-<band>`).
    pub band: String,
    /// What the player knows of this policy's support.
    pub level: crate::knowledge::KnowledgeLevelDto,
    /// How much the place needs what it answers, the part of the support
    /// that is need (§2.22): from `known`; `None` for a policy that names
    /// no worry.
    #[serde(default)]
    pub need: Option<SupportNeedView>,
}

/// The need part of a policy's support (M6_ENGINE_CONTRACTS §2.22): how
/// much the neighbourhoods weighed need what it answers, in a line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SupportNeedView {
    /// `low` | `some` | `pressing`.
    pub band: String,
    /// The line's Fluent key (`need-low`, `need-low-waste`, `need-some`,
    /// `need-pressing`, `need-hazard-low`, …); it takes `$concern`.
    pub key: String,
    /// The worry it answers that weighs most there (its `talk_key`, a
    /// noun phrase), for `$concern`.
    pub concern_key: Option<String>,
    /// The need is the hazard's risk more than any worry.
    pub hazard: bool,
    /// Those who mind the tax call it a waste here.
    pub waste: bool,
    /// The residents' mean need (0..1) and what it multiplies their values'
    /// support by: at `detailed` only.
    pub level: Option<f64>,
    pub factor: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TemplateView {
    pub id: String,
    pub name_key: String,
    pub desc_key: String,
    /// Budget category in snake case.
    pub category: String,
    pub params: Vec<ParamView>,
    pub implementation_months: u32,
    pub secondary_keys: Vec<String>,
    pub support: SupportView,
    pub est_cost_default: f64,
    pub side_effects: Vec<SideEffectView>,
    /// A situational policy (DEC-077 §3): offered only while the town's
    /// situation calls for it.
    pub situational: bool,
    /// On the table now (always true for a policy that is not situational).
    pub available: bool,
    /// Fluent key of the circumstances a situational policy answers.
    pub unlock_reason_key: Option<String>,
    /// What the player knows of a situational policy (DEC-091; `None` for
    /// the standard menu, which is never gated). Below `known` the entry is
    /// a stub: its name, reason and lead, with no parameters, cost or side
    /// effects, and it cannot be drafted from here.
    pub knowledge: Option<crate::knowledge::KnowledgeView>,
}

/// What a draft with these parameters would cost and do, computed by the
/// engine for the catalogue's sliders and the proposal sheet
/// (`QueryDto::PolicyPreview`; a family proposal's in `family`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PolicyPreviewView {
    /// The template id, or the proposal's family id.
    pub template: String,
    /// The parameters as the engine reads them (clamped, snapped to the step).
    pub params: Vec<ParamValue>,
    /// Estimated annual cost in its jurisdiction (nominal currency).
    pub est_annual_cost: f64,
    /// That cost as a share of the jurisdiction's annual budget.
    pub budget_share: f64,
    pub side_effects: Vec<SideEffectView>,
    pub support: SupportView,
    /// A standard or situational template: on the table now. A proposal:
    /// the package as chosen can be drafted (the proposal open, the
    /// options compatible); whether the player may is
    /// `family.proposal.can_draft`.
    pub available: bool,
    /// What it would probably do (DEC-111); none where the impact table
    /// covers no such tier, or for a proposal the player only heard of.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impact: Option<crate::impact::ImpactView>,
    /// A family proposal's sheet (DEC-092 §2.12): its axes with every
    /// option's cost, support and impact, the sponsors' versions and
    /// prices, and who may draft it. `None` for a template.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<crate::proposals::FamilyPreviewView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WhipView {
    pub politician: u32,
    pub name: String,
    pub party: Option<u32>,
    pub ward_number: u32,
    /// `yes` | `lean_yes` | `undecided` | `lean_no` | `no`
    pub lean: String,
    pub yes_probability: f64,
    pub is_player: bool,
    /// What the player knows of this member (`name` is empty below `heard`).
    pub level: crate::knowledge::KnowledgeLevelDto,
    /// Their character: "Talk to them" opens the conversation on the bill
    /// (M6 note 29), without a walk (DEC-051).
    pub character: u32,
    /// Committed, so lobbying is over: `sponsor` | `yes` | `no` |
    /// `abstain`; for the player's own seat before they declare, `absent`
    /// (owner, 2026-12-15: it casts no ballot).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled: Option<String>,
    /// Lobbying exchanges with them on this bill left this week.
    pub exchanges_left: u32,
    /// They can bring others round (an ally of the player, or the whip of
    /// the player's party).
    pub brings_others: bool,
    /// Why they stand where they stand, as far as the player knows: Fluent
    /// keys `whip-why-<reason>` and their arguments.
    pub reasons: Vec<ReasonView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VoteView {
    pub date: DateView,
    pub stage: u32,
    pub yes: u32,
    pub no: u32,
    pub passed: bool,
    pub veto: bool,
    /// The player sat in the body and cast no ballot (absent, or
    /// abstaining as declared): `VoteRecord::absent`.
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub absent: bool,
    /// A signature stage the player, holding the signing office, neither
    /// signed nor vetoed by the day (owner, 2026-12-16): the constitution's
    /// rule for an unsigned bill decided it (`passed`: it became law; else
    /// a pocket veto). `absent` is set too.
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unsigned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[ts(tag = "type")]
pub enum ClauseDto {
    Earmark { ward: u32 },
    Sunset { years: u32 },
    Pilot { neighborhood: u32 },
}
mandate_core::internally_tagged!(ClauseDto, "type");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParamValue {
    pub id: String,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LedgerEntry {
    /// Fluent key suffix, e.g. `homes_started` → `ledger-homes_started`.
    pub key: String,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BillView {
    pub id: u32,
    pub template: String,
    pub name_key: String,
    /// The name's arguments: a bill drafted from a family proposal is
    /// named by it ("Clean air at { $plant }"), with its slots' names as the
    /// player knows them (`family.args`); empty for a standard bill. Every
    /// line that names the bill renders `name_key` with these.
    pub name_args: std::collections::BTreeMap<String, String>,
    /// `draft` | `under_consideration` | `enacted` | `in_effect` | `ended`
    pub status: String,
    /// `defeated` | `vetoed` | `withdrawn` | `repealed` (a later law of its
    /// kind replaced it) | `expired`
    pub end_reason: Option<String>,
    /// A law of its kind is in force: this one replaces it when it starts
    /// (one law of a kind at a time).
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replaces: bool,
    pub params: Vec<ParamValue>,
    pub clauses: Vec<ClauseDto>,
    pub sponsor_is_player: bool,
    /// Empty when the player has not heard of the sponsor.
    pub sponsor_name: String,
    pub next_vote: Option<DateView>,
    /// Fluent key of the next stage, e.g. `stage-vote-council`.
    pub next_stage_key: Option<String>,
    pub est_annual_cost: f64,
    pub funded_pct: f64,
    pub progress: f64,
    pub awareness: f64,
    /// Member by member, with yes chances and lobbying odds: only in the
    /// council chamber (DEC-079 rule 4). Elsewhere it is empty and
    /// `expected_yes` is rounded ("about N of M").
    pub whip: Vec<WhipView>,
    pub whip_exact: bool,
    pub expected_yes: f64,
    pub seats: u32,
    pub needed: u32,
    /// The chance it passes its next vote as things stand, in whole
    /// percent: the members' chances of a yes tallied as the vote tallies
    /// them, each an independent draw ([`pass_chance`]). Exact in the
    /// chamber, else to the nearest ten. `None` unless its next stage is a
    /// vote.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass_pct: Option<u32>,
    /// What the player's own ballot is worth on its next vote, while they
    /// can still cast it (playtest 2026-12-26, finding 9): `close` (it may
    /// decide it), `passes` or `fails` (settled by the others as things
    /// stand, so a vote for the record). `None` in between, and when no vote
    /// of theirs is ahead.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vote_weight: Option<String>,
    /// Every vote on it has been taken and it waits for a signature: no
    /// member is left to talk round, and it can no longer be amended.
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub awaiting_signature: bool,
    /// The player sits in the body and has declared no vote, so the
    /// forecast (`expected_yes`, `needed`, `pass_pct`) counts their seat
    /// absent, as the vote will (owner, 2026-12-15).
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub player_absent: bool,
    /// What the body's rule is taken of (`BodyDef.counts`): `seats` (an
    /// absent member counts against it as a no would) | `cast` (an absent
    /// member counts neither way).
    pub counts: String,
    /// The player's bill, tabled before play began by the politician they
    /// took over: theirs on the record, never drafted in play (it counts
    /// for nothing on the career card).
    pub tabled_before_play: bool,
    /// Who signs or vetoes the bill (the office of its procedure's `sign`
    /// stage, DEC-098) and how they lean; `None` when no office signs.
    pub signer: Option<SignerView>,
    pub votes: Vec<VoteView>,
    pub ledger: Vec<LedgerEntry>,
    pub support: SupportView,
    /// The player's declared vote: `yes` | `no` | `abstain`.
    pub my_vote: Option<String>,
    /// Whether the player may declare a vote now.
    pub can_vote: bool,
    /// The player holds the office that signs this bill (not its
    /// sponsor): their declared vote is a signature (`yes`) or a veto
    /// (`no`), and an abstention leaves it unsigned.
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub player_signs: bool,
    /// Pending, and the player who signs it has neither signed nor vetoed:
    /// they are absent, and by the day it goes on by the constitution's
    /// rule for an unsigned bill (owner, 2026-12-16): `becomes_law` |
    /// `pocket_veto`.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signer_absent: Option<String>,
    /// The party line for the player: `yes` | `no` | `free`.
    pub party_line: String,
    /// Why the line is what it is: Fluent key `party-reason-<why>` and its
    /// args (`issue`: the Fluent key `party-issue-<attitude>` of the issue behind
    /// it). `None` when the player has no party.
    pub party_line_reason: Option<ReasonView>,
    /// Support for the bill among the player's ward voters (−1..1): to 0.25
    /// below `known` (`support.level`), 0.1 at `known`, exact in detail.
    pub ward_support: f64,
    /// The same figure in words and shares (as coarse as `ward_support`):
    /// `strongly_against` | `against` | `leans_against` | `split` |
    /// `leans_for` | `for` | `strongly_for` (Fluent `ward-lean-<lean>`).
    pub ward_lean: String,
    /// Share of ward voters for and against, in percent (the two sum to
    /// 100): to 5 points unless the player knows the detail.
    pub ward_for_pct: u32,
    pub ward_against_pct: u32,
    /// How sure the estimate is: `rough` | `fair` | `exact`
    /// (Fluent `ward-certainty-<certainty>`).
    pub ward_certainty: String,
    /// The player owes the sponsor a favour.
    pub owe_sponsor: bool,
    /// Knowledge in words (DEC-113): one sentence, only where a gap or an
    /// old reading bears on a bill that is the player's to move or vote on
    /// (`crate::notebook`).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<crate::pocket::TextView>,
    pub side_effects: Vec<SideEffectView>,
    /// The event that decided it (enacted, failed, expired, withdrawn), to
    /// ask "Why?" about (`QueryDto::Why`); none for a draft or a bill
    /// still before the body, or once the log no longer keeps it.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome_event: Option<u32>,
    /// What it would do if it passed now (DEC-111): for a draft or a bill
    /// before the body, in a tier the impact table covers.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impact: Option<crate::impact::ImpactView>,
    /// The power broker is leaning on the members `for` it or `against` it
    /// (M6 note 27; the whip's odds include it): for a bill still before
    /// the body, once the player knows who the broker is.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broker_pull: Option<String>,
    /// A bill drafted from a policy-family proposal (DEC-092): its
    /// proposal, choices and the arguments its keys take. `None` for a
    /// standard bill.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<crate::proposals::BillFamilyView>,
}

/// The chance a vote passes under `rule` when each member who casts a
/// ballot votes yes with their own chance, independently (the tally's
/// draws): the distribution of the yes count, summed from the first count
/// that passes. `chances` are the ballots cast; the rule is taken of
/// `base` (`RuleBase::Seats`: all `seats`, the absent included; `Cast`:
/// the ballots).
pub fn pass_chance(
    chances: &[f64],
    rule: mandate_content::DecisionRule,
    base: mandate_content::RuleBase,
    seats: u32,
) -> f64 {
    let n = chances.len();
    let mut dist = vec![0.0; n + 1];
    dist[0] = 1.0;
    for (i, p) in chances.iter().enumerate() {
        let p = p.clamp(0.0, 1.0);
        for k in (0..=i + 1).rev() {
            let stay = dist[k] * (1.0 - p);
            let up = if k > 0 { dist[k - 1] * p } else { 0.0 };
            dist[k] = stay + up;
        }
    }
    let total = base.total(seats, n as u32);
    dist.iter()
        .enumerate()
        .filter(|(yes, _)| mandate_sim::policy::passes(rule, *yes as u32, total))
        .map(|(_, x)| x)
        .sum::<f64>()
        .clamp(0.0, 1.0)
}

/// A ballot that turns a vote at least this often is worth calling close.
pub const VOTE_CLOSE: f64 = 0.15;
/// One that turns it less often than this is for the record.
pub const VOTE_SETTLED: f64 = 0.05;

/// What one more ballot is worth beside the others' chances: how often a yes
/// carries the bill where a no does not ([`BillView::vote_weight`]).
fn vote_weight(
    others: &[f64],
    rule: mandate_content::DecisionRule,
    base: mandate_content::RuleBase,
    seats: u32,
) -> Option<&'static str> {
    let with = |mine: f64| {
        let mut c = others.to_vec();
        c.push(mine);
        pass_chance(&c, rule, base, seats)
    };
    let (yes, no) = (with(1.0), with(0.0));
    if yes - no >= VOTE_CLOSE {
        Some("close")
    } else if yes - no < VOTE_SETTLED {
        Some(if yes + no >= 1.0 { "passes" } else { "fails" })
    } else {
        None
    }
}

/// A Fluent key and its arguments (a reason the engine states as a fact).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReasonView {
    pub key: String,
    pub args: std::collections::BTreeMap<String, String>,
}

/// A ward's view in words, shares and how sure it is, from the gated net
/// support (−1..1) and the level it was gated at.
pub fn ward_words(level: Level, net: f64) -> (&'static str, u32, u32, &'static str) {
    let lean = match net {
        x if x <= -0.6 => "strongly_against",
        x if x <= -0.3 => "against",
        x if x <= -0.1 => "leans_against",
        x if x < 0.1 => "split",
        x if x < 0.3 => "leans_for",
        x if x < 0.6 => "for",
        _ => "strongly_for",
    };
    let share = ((1.0 + net.clamp(-1.0, 1.0)) * 50.0).clamp(0.0, 100.0);
    let (pct, certainty) = match level {
        Level::Detailed => (share.round(), "exact"),
        Level::Known => ((share / 5.0).round() * 5.0, "fair"),
        _ => ((share / 5.0).round() * 5.0, "rough"),
    };
    (lean, pct as u32, 100 - pct as u32, certainty)
}

/// The office that signs or vetoes a bill, and its holder's inclination.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SignerView {
    pub office: crate::post::PostDto,
    /// `sign` | `lean_sign` | `undecided` | `lean_veto` | `veto` (Fluent
    /// `signer-<lean>`). When the player holds the office and the bill is
    /// pending: what they declared (`sign`, `veto`), else `absent` (owner,
    /// 2026-12-16: a silent signer is absent).
    pub lean: String,
}

/// A body of a jurisdiction (DEC-017, DEC-098) and its members, in seat
/// order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BodyView {
    /// The body's constitution id.
    pub id: String,
    /// The constitution's Fluent key for the body (`name_key`).
    pub label_key: String,
    /// Fluent key of a member's title: `role-<member_key>`.
    pub role_key: String,
    pub at: crate::post::JurisdictionDto,
    /// The jurisdiction's legislature: the body of its `ordinance`
    /// procedure's first vote (bills are whipped there).
    pub legislature: bool,
    pub members: Vec<MemberView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MemberView {
    pub id: u32,
    pub name: String,
    pub party: Option<u32>,
    pub role_key: String,
    pub ward_number: Option<u32>,
    pub is_player: bool,
    /// Their character (open their sheet with `QueryDto::Character`).
    pub character: u32,
    /// Their opinion of the player (−100..100; DEC-031 relationship).
    pub opinion_of_player: f64,
    /// Favours: positive = they owe the player; negative = the player owes them.
    pub favors: i32,
    /// The member's two strongest convictions (attitude keys with sign),
    /// once the player knows them (DEC-091; empty below `known`).
    pub convictions: Vec<String>,
    /// How readily they trade votes, in detail only.
    pub pragmatism: Option<f64>,
    /// What the player knows of this member (`name` is empty below `heard`;
    /// role and ward are public).
    pub level: crate::knowledge::KnowledgeLevelDto,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaceRef {
    pub id: u32,
    pub name: String,
    pub kind: String,
    /// A ward's neighbourhoods, by name (a rider says where its project
    /// goes, not only "Ward 3"); empty, and not written, for anything else.
    #[ts(as = "Option<Vec<String>>", optional)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub within: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConcernView {
    /// Concern content id, e.g. `concern.jobs` (DEC-078).
    pub id: String,
    /// Fluent key of its name, e.g. `concern-jobs`.
    pub name_key: String,
    /// How strongly it is felt (0..1.5; its level in the neighbourhoods in
    /// question, from their own conditions, adjusted for how their residents
    /// lean).
    pub weight: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TownView {
    /// Precise figures (at the town hall's statistics desk); otherwise the
    /// opinion figures are rounded to 5 points and concerns to 10 (DEC-079).
    pub detailed: bool,
    pub gov_approval: f64,
    pub player_awareness_ward: f64,
    pub player_approval_ward: f64,
    pub player_awareness_town: f64,
    pub player_approval_town: f64,
    /// As known (DEC-091): none, the top one, the top three to 0.1, or all
    /// (exact only at the statistics desk: the stricter of place and
    /// knowledge wins).
    pub concerns: Vec<ConcernView>,
    pub concerns_knowledge: crate::knowledge::KnowledgeView,
    pub neighborhoods: Vec<PlaceRef>,
    pub wards: Vec<PlaceRef>,
    /// Chance of a hostile town hall, aligned with `neighborhoods`.
    pub town_hall_risk: Vec<f64>,
}

/// A vote that decided a bill at home: passed, voted down, or vetoed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecidedBillView {
    /// The bill (`OfficeView::bills`), for its name.
    pub bill: u32,
    /// `enacted` | `defeated` | `vetoed`; Fluent `decided-<outcome>`.
    pub outcome: String,
    /// The recorded vote.
    pub yes: u32,
    pub no: u32,
    pub date: DateView,
    /// The event of the vote (`policy_enacted`, `policy_failed`), to ask
    /// "Why?" about (`QueryDto::Why`).
    pub event: u32,
}

/// How far back the chamber's "Decided lately" looks, and how many it lists.
pub const DECIDED_DAYS: u32 = 365;
pub const DECIDED_KEPT: usize = 6;

/// The home body's recent votes on bills, newest first (the log's
/// `policy_enacted` and `policy_failed` at home, while it keeps them).
fn decided_lately(
    engine: &Engine,
    town: MunicipalityId,
    bills: &[BillView],
) -> Vec<DecidedBillView> {
    use mandate_sim::events::EventKind as K;
    let st = engine.state();
    let since = st.calendar.date.0.saturating_sub(DECIDED_DAYS);
    let mut out = Vec::new();
    for e in st.events.iter().rev() {
        if e.date.0 < since || out.len() == DECIDED_KEPT {
            break;
        }
        let (bill, outcome, yes, no, at) = match &e.kind {
            K::PolicyEnacted {
                policy,
                municipality,
                yes,
                no,
                ..
            } => (*policy, "enacted", *yes, *no, *municipality),
            K::PolicyFailed {
                policy,
                municipality,
                vetoed,
                yes,
                no,
            } => {
                let o = if *vetoed { "vetoed" } else { "defeated" };
                (*policy, o, *yes, *no, *municipality)
            }
            _ => continue,
        };
        if at != town.0 || !bills.iter().any(|b| b.id == bill) {
            continue;
        }
        if let Some(event) = crate::why::askable(engine, e.id) {
            out.push(DecidedBillView {
                bill,
                outcome: outcome.into(),
                yes,
                no,
                date: DateView::of(e.date),
                event,
            });
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfficeView {
    pub player: PlayerView,
    pub catalog: Vec<TemplateView>,
    /// Policy-family proposals open in the player's focus jurisdictions
    /// that the player has heard of (DEC-092, DEC-091), in the order they
    /// opened: a stub below `known`.
    pub proposals: Vec<crate::proposals::ProposalView>,
    pub bills: Vec<BillView>,
    /// The home body's votes of the last [`DECIDED_DAYS`] days, newest
    /// first, at most [`DECIDED_KEPT`] (the chamber's "Decided lately",
    /// M6 note 24): each a bill of `bills` with the event that decided
    /// it, so its "Why?" shows once it is law or voted down.
    #[ts(as = "Option<Vec<DecidedBillView>>", optional)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decided: Vec<DecidedBillView>,
    /// The bodies of the player's focus jurisdictions, in constitution
    /// order, each with its members (DEC-098).
    pub bodies: Vec<BodyView>,
    /// The holder of the executive office (the office of the `ordinance`
    /// procedure's `sign` stage) of the player's home jurisdiction.
    pub executive: Option<MemberView>,
    /// Deprecated (R2): the legislature's members (`bodies`); removed in
    /// the next release.
    pub council: Vec<MemberView>,
    /// Deprecated (R2): `executive`; removed in the next release.
    pub mayor: Option<MemberView>,
    pub town: TownView,
    pub date: DateView,
}

/// Round to a step: the pocket's coarse figures (DEC-079 rule 4).
pub fn coarse(v: f64, step: f64) -> f64 {
    (v / step).round() * step
}

pub(crate) fn snake<T: std::fmt::Debug>(v: &T) -> String {
    let s = format!("{v:?}");
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn full_name(p: &Politician) -> String {
    format!("{} {}", p.given, p.family)
}

fn ward_number(st: &State, w: ConstituencyId) -> u32 {
    st.world
        .constituencies
        .get(w.index())
        .map(|c| c.number)
        .unwrap_or(0)
}

fn lean_label(p: f64) -> &'static str {
    mandate_sim::policy::lean_word(p)
}

fn member_view(gate: &Gate<'_>, engine: &Engine, p: &Politician) -> MemberView {
    let st = engine.state();
    let content = engine.content();
    let player = mandate_sim::characters::player_character(st);
    let level = gate.person(p.character);
    // Convictions iterate the attitude registry (DEC-075).
    let n = p.attitudes.len().min(content.attitudes.len());
    let mut idx: Vec<usize> = (0..n).collect();
    idx.stable_sort_by(|a, b| {
        p.attitudes[*b]
            .abs()
            .pcmp(&p.attitudes[*a].abs())
            .then(a.cmp(b))
    });
    let convictions = idx
        .iter()
        .take(if level >= Level::Known { 2 } else { 0 })
        .map(|&k| {
            format!(
                "{}{}",
                if p.attitudes[k] >= 0.0 {
                    "pro-"
                } else {
                    "anti-"
                },
                content.attitudes[k].key
            )
        })
        .collect();
    let role_key = crate::characters::label_role_key(engine, p.character);
    let ward = p.role.constituency().map(|w| ward_number(st, w));
    MemberView {
        id: p.id.0,
        name: gate.name(p.character, full_name(p)),
        party: p.party.map(|x| x.0),
        role_key,
        ward_number: ward,
        is_player: p.is_player,
        character: p.character.0,
        opinion_of_player: player
            .map(|me| mandate_sim::characters::opinion(&st.politics, p.character, me) as f64)
            .unwrap_or(0.0),
        favors: player
            .map(|me| mandate_sim::characters::favour_balance(&st.politics, p.character, me))
            .unwrap_or(0),
        convictions,
        pragmatism: (level >= Level::Detailed).then_some(p.pragmatism as f64),
        level: level.into(),
    }
}

/// A policy's support in its jurisdiction, as the player knows it
/// (DEC-091), with the need part (§2.22): a bill or law `p`, else the
/// template at its defaults in `town`.
fn support_view(
    gate: &Gate<'_>,
    content: &mandate_content::ContentBundle,
    t: &mandate_content::PolicyTemplate,
    st: &State,
    town: MunicipalityId,
    p: Option<&PolicyInstance>,
    hoods: &[usize],
) -> SupportView {
    let at = p.map_or(mandate_sim::world::Jurisdiction::town(town), |p| p.at());
    let need = mandate_sim::policy::need_in(st, content, t, p, at);
    crate::knowledge::support_with_need(gate.support(town, &t.id), content, t, &need, hoods)
}

/// A member's commitment on a bill, if they have made one.
fn settled_word(st: &State, m: &Politician, p: &PolicyInstance) -> Option<String> {
    if p.sponsor == Some(m.id) {
        return Some("sponsor".into());
    }
    st.politics
        .declared_votes
        .get(&(m.id.0, p.id.0))
        .map(|v| match v.signum() {
            1 => "yes",
            -1 => "no",
            _ => "abstain",
        })
        .map(String::from)
}

/// Why a member stands where they do on a bill, as far as the player knows
/// (M6 note 29): their commitment, their party's line, their ward's view
/// (once the player knows a neighbourhood's worries there), the broker's
/// pull (once the player knows the broker), favours either way and how they
/// see the player (never gated: about the player), and lobbying this week.
fn whip_reasons(
    engine: &Engine,
    gate: &Gate<'_>,
    m: &Politician,
    p: &PolicyInstance,
    t: &mandate_content::PolicyTemplate,
    broker: Option<mandate_sim::characters::town::BrokerPull>,
    parts: &LeanParts,
) -> Vec<ReasonView> {
    let st = engine.state();
    let content = engine.content();
    // By how much a term moves their chance of a yes, in whole points (the
    // chance with it against the chance without it), and which way: `up`
    // or `down` (Fluent `$points`, `$dir`). `None` when it moves the shown
    // chance by no whole point (a member already at 0% or 100%): a reason
    // that changes nothing they can see is left out, never "+0 points"
    // (small notes 8).
    let by = |term: f64| {
        let k = &content.legislature;
        let d = yes_probability(k, parts.lean) - yes_probability(k, parts.lean - term);
        let n = mandate_core::math::round_half_away(d.abs() * 100.0) as u32;
        (n > 0).then(|| {
            [
                ("points", n.to_string()),
                ("dir", if d < 0.0 { "down" } else { "up" }.to_string()),
            ]
        })
    };
    let mut out = Vec::new();
    let mut push = |key: &str, args: &[(&str, String)]| {
        out.push(ReasonView {
            key: format!("whip-why-{key}"),
            args: args
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect_map(),
        })
    };
    if let Some(w) = settled_word(st, m, p) {
        push("settled", &[("how", w)]);
        return out;
    }
    let constitution = content.constitutions.get(&st.meta.constitution);
    if let Some(party) = m.party {
        let sponsor_party = p
            .sponsor
            .and_then(|s| st.politics.get(s))
            .and_then(|s| s.party);
        let governing = constitution
            .and_then(|c| mandate_sim::politics::executive_of(&st.politics, c, p.at()))
            .and_then(|e| st.politics.get(e))
            .and_then(|e| e.party);
        if let Some(s) = mandate_sim::politics::party_line::member_stance(
            &content.politics.party_line,
            &st.politics,
            Some(party),
            sponsor_party,
            governing,
            &t.signature_weights,
        ) {
            match (s.line, by(parts.party)) {
                // A free vote has no pull to put in points.
                (0, _) => push("party", &[("line", "free".into())]),
                (line, Some([n, d])) => {
                    let line = if line > 0 { "yes" } else { "no" };
                    push("party", &[("line", line.into()), n, d]);
                }
                (_, None) => {}
            }
        }
    }
    if let Some(ward) = m.role.constituency() {
        let hoods = mandate_sim::policy::ward_hoods(&st.world, ward);
        let known = hoods.iter().any(|h| {
            gate.level(&Subject::HoodConcerns {
                hood: mandate_sim::world::NeighborhoodId(*h as u32),
            }) >= Level::Known
        });
        if known {
            let need = mandate_sim::policy::need_in(st, content, t, Some(p), p.at());
            let (lean, _, _, _) = ward_words(Level::Known, public_support(t, &need, &hoods));
            if let Some([n, d]) = by(parts.ward) {
                push("ward", &[("lean_key", format!("ward-lean-{lean}")), n, d]);
            }
        }
    }
    if let Some(b) = broker {
        let town = mandate_sim::characters::town::leading_town(&st.world, &st.population, p.at());
        // Only a pull the player believes in (FALLIBLE_ANSWERS §6.4).
        let known = town.is_some_and(|town| {
            let s = Subject::Broker { town };
            gate.level(&s) >= Level::Known
                && mandate_sim::player::knowledge::believed(st, &s).and_then(|(v, _)| v.person())
                    == Some(b.broker)
        });
        if known
            && b.broker != m.character
            && let Some([n, d]) = by(parts.broker)
        {
            let way = if b.pull > 0.0 { "for" } else { "against" };
            push(
                "broker",
                &[
                    ("way", way.into()),
                    n,
                    d,
                    (
                        "broker",
                        gate.name(
                            b.broker,
                            mandate_sim::characters::profile(&st.politics, &st.world, b.broker)
                                .map(|x| x.full_name())
                                .unwrap_or_default(),
                        ),
                    ),
                ],
            );
        }
    }
    if let Some(me) = mandate_sim::characters::player_character(st) {
        let owed = mandate_sim::characters::favour_balance(&st.politics, m.character, me);
        if owed > 0 {
            push("owes-you", &[("n", owed.to_string())]);
        } else if owed < 0 {
            push("you-owe", &[("n", (-owed).to_string())]);
        }
        let op = mandate_sim::characters::opinion(&st.politics, m.character, me) as f64;
        push(
            "opinion",
            &[(
                "band_key",
                format!("ui-talk-opinion-{}", crate::characters::opinion_band(op)),
            )],
        );
    }
    let talked = lobbying::exchanges_this_week(st, m.character, p.id.0);
    if talked > 0 {
        push("lobbied", &[("n", talked.to_string())]);
    }
    // The terms the count left unsaid (playtest 2026-12-09: members voted
    // against their party's line, and the count fell between turns, for
    // reasons it never named): their own view of the bill, for a member
    // the player knows (the issue it rests on, as their convictions are
    // shown), and the lobbying they have had on it, anyone's.
    let way = |x: f64| if x > 0.0 { "for" } else { "against" }.to_string();
    if gate.person(m.character) >= Level::Known
        && let Some([n, d]) = by(parts.own)
    {
        match parts.own_issue.and_then(|i| content.attitudes.get(i)) {
            Some(a) => push(
                "own",
                &[
                    ("way", way(parts.own)),
                    n,
                    d,
                    ("issue_key", format!("party-issue-{}", a.key)),
                ],
            ),
            None => push("own-plain", &[("way", way(parts.own)), n, d]),
        }
    }
    if let Some([n, d]) = by(parts.sway) {
        push("swayed", &[("way", way(parts.sway)), n, d]);
    }
    // What their district stands to gain or lose by their next election
    // (DEC-111 decision 8), and the outcome that weighs most: the engine's
    // fact, for a member the player knows.
    if parts.district != 0.0
        && gate.person(m.character) >= Level::Known
        && let Some(outcome) = parts.gain.by
        && let Some([n, d]) = by(parts.district)
    {
        let tier = match p.at().tier() {
            TierKey::Local => "local",
            TierKey::Regional => "regional",
            TierKey::National => "national",
        };
        let mut args: Vec<(&str, String)> = vec![
            ("outcome_key", format!("vote-reason-by-{}", outcome.key())),
            ("tier", tier.into()),
            n,
            d,
        ];
        match m.role.constituency() {
            Some(w) => {
                args.push(("district_key", "ui-post-seat".into()));
                args.push(("n", ward_number(st, w).to_string()));
            }
            None => args.push(("district_key", "vote-reason-whole".into())),
        }
        out.push(ReasonView {
            key: if parts.gain.gain > 0.0 {
                "vote-reason-district-gains"
            } else {
                "vote-reason-district-loses"
            }
            .into(),
            args: args
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect_map(),
        });
    }
    out
}

/// A bill's name's arguments as the player sees them: a family bill's
/// slots, as its bill view gives them (`BillView.name_args`); empty for a
/// standard bill.
pub(crate) fn bill_name_args(
    engine: &Engine,
    p: &PolicyInstance,
) -> std::collections::BTreeMap<String, String> {
    crate::proposals::bill_family(engine, p)
        .map(|f| f.args)
        .unwrap_or_default()
}

/// A bill's name as a line: its key with its arguments (a family bill's
/// slots), so it never renders a raw `{ $plant }`.
pub(crate) fn bill_title(b: &BillView) -> crate::pocket::TextView {
    crate::pocket::TextView::of(b.name_key.clone(), b.name_args.clone())
}

pub(crate) fn bill_view(engine: &Engine, p: &PolicyInstance) -> Option<BillView> {
    let st = engine.state();
    let family = crate::proposals::bill_family(engine, p);
    let content = engine.content();
    let gate = Gate::of(engine);
    let town = MunicipalityId(p.jurisdiction);
    let resolved = mandate_sim::policy::resolve(content, &st.policy, p)?;
    let t = resolved.template();
    let hoods: Vec<usize> = p.at().hoods(&st.world);
    let pending = p.status == PolicyStatus::UnderConsideration || p.status == PolicyStatus::Draft;
    let constitution = content.constitutions.get(&st.meta.constitution);
    // The power broker's pull on it (M6 note 27), shown once the player
    // knows who the broker is.
    let broker = mandate_sim::characters::town::broker_pull(
        content,
        &st.politics,
        &st.world,
        &st.population,
        t,
        p,
    );
    // What each member's district stands to gain (DEC-111 decision 8):
    // the function the vote itself reads, so the odds shown are rolled.
    let gains = pending
        .then(|| mandate_sim::policy::district::gains_of(st, content, p))
        .flatten();
    let leans = match (pending, constitution) {
        (true, Some(c)) => legislature_parts(
            &content.legislature,
            &content.politics.party_line,
            c,
            &st.world,
            &mandate_sim::policy::need_in(st, content, t, Some(p), p.at()),
            &st.politics,
            st.meta.seed,
            t,
            p,
            broker,
            gains.as_ref(),
        ),
        _ => Vec::new(),
    };
    // The player's seat casts no ballot until they declare (owner,
    // 2026-12-15): the forecast counts it absent, as the vote will
    // (`policy::ballot_of`), and a declared vote at its word.
    let ballots: Vec<Ballot> = leans
        .iter()
        .map(|(id, _)| ballot_of(&st.politics, *id, p))
        .collect();
    let whip: Vec<WhipView> = leans
        .iter()
        .zip(&ballots)
        .filter_map(|((id, parts), ballot)| {
            let m = st.politics.get(*id)?;
            let prob = match ballot {
                Ballot::Drawn => yes_probability(&content.legislature, parts.lean),
                Ballot::Declared(yes) => f64::from(u8::from(*yes)),
                Ballot::Absent | Ballot::Abstains => 0.0,
            };
            Some(WhipView {
                politician: id.0,
                name: gate.name(m.character, full_name(m)),
                level: gate.person(m.character).into(),
                party: m.party.map(|x| x.0),
                ward_number: m
                    .role
                    .constituency()
                    .map(|w| ward_number(st, w))
                    .unwrap_or(0),
                lean: match ballot {
                    Ballot::Absent => "absent",
                    Ballot::Abstains => "abstain",
                    Ballot::Drawn | Ballot::Declared(_) => lean_label(prob),
                }
                .into(),
                yes_probability: prob,
                is_player: m.is_player,
                character: m.character.0,
                settled: if *ballot == Ballot::Absent {
                    Some("absent".into())
                } else {
                    settled_word(st, m, p)
                },
                exchanges_left: if m.is_player {
                    0
                } else {
                    content
                        .actions
                        .lobby
                        .arguments
                        .exchanges
                        .saturating_sub(lobbying::exchanges_this_week(st, m.character, p.id.0))
                },
                brings_others: !m.is_player
                    && st.player.as_ref().is_some_and(|pl| {
                        lobbying::brings_others(st, content, pl.politician, *id, p.id.0)
                    }),
                reasons: if m.is_player {
                    Vec::new()
                } else {
                    whip_reasons(engine, &gate, m, p, t, broker, parts)
                },
            })
        })
        .collect();
    let seats = whip.len() as u32;
    let expected_yes: f64 = whip.iter().map(|w| w.yes_probability).sum();
    let player_absent = p.status == PolicyStatus::UnderConsideration
        && whip
            .iter()
            .zip(&ballots)
            .any(|(w, b)| w.is_player && *b == Ballot::Absent);
    // The chances of the members who cast a ballot (the tally's draws).
    let cast: Vec<f64> = whip
        .iter()
        .zip(&ballots)
        .filter(|(_, b)| b.cast())
        .map(|(w, _)| w.yes_probability)
        .collect();
    let stages_of = constitution
        .and_then(|c| c.tier(p.tier))
        .and_then(|t| t.procedure("ordinance"))
        .map(|proc| proc.stages.as_slice())
        .unwrap_or_default();
    // The legislature's vote (the whip's body): its rule and what the rule
    // is taken of, for `needed`.
    let first_vote = stages_of.iter().find_map(|s| match s {
        mandate_content::StageDef::Vote { body, rule } => Some((body.as_str(), *rule)),
        mandate_content::StageDef::Sign { .. } => None,
    });
    let base_of = |body: &str| {
        constitution.map_or(mandate_content::RuleBase::Seats, |c| {
            mandate_sim::policy::rule_base(c, p.tier, body)
        })
    };
    let first_base = first_vote.map_or(mandate_content::RuleBase::Seats, |(b, _)| base_of(b));
    let needed = first_vote.map_or(seats / 2 + 1, |(_, rule)| {
        let total = first_base.total(seats, cast.len() as u32);
        (0..=total)
            .find(|y| mandate_sim::policy::passes(rule, *y, total))
            .unwrap_or(total + 1)
    });
    let whip_exact = mandate_sim::places::player_has_service(st, content, "whip_exact");
    // The chance it passes its next vote as things stand: the members'
    // chances tallied as the vote tallies them (playtest 2026-12-09: an
    // expected 6.6 of 15 read as a near thing, and 4 votes as a betrayal).
    let next_is_vote = stages_of.get(p.stage as usize).and_then(|s| match s {
        mandate_content::StageDef::Vote { body, rule } => Some((base_of(body), *rule)),
        mandate_content::StageDef::Sign { .. } => None,
    });
    let pass_pct = match (p.status == PolicyStatus::UnderConsideration, next_is_vote) {
        (true, Some((base, rule))) if !whip.is_empty() => {
            let pct = pass_chance(&cast, rule, base, seats) * 100.0;
            // Exact in the chamber, else to the nearest ten (DEC-079 rule 4).
            Some(if whip_exact {
                mandate_core::math::round_half_away(pct) as u32
            } else {
                (mandate_core::math::round_half_away(pct / 10.0) * 10.0) as u32
            })
        }
        _ => None,
    };
    // The votes on it are taken; it waits for a signature.
    let awaiting_signature = p.status == PolicyStatus::UnderConsideration
        && constitution.is_some_and(|c| !mandate_sim::policy::vote_ahead(c, p));
    // Tabled before play began, by the politician the player took over
    // (`policy::backing`): the player's on the record, never drafted in
    // play (playtest 2026-12-09).
    let tabled_before_play = p.sponsor.is_some()
        && p.sponsor == st.player.as_ref().map(|pl| pl.politician)
        && p.introduced_on
            .is_some_and(|d| d < mandate_sim::policy::backing::arrived(st, content));
    let stages = constitution
        .and_then(|c| c.tier(p.tier))
        .and_then(|t| t.procedure("ordinance"))
        .map(|p| p.stages.clone())
        .unwrap_or_default();
    let next_stage_key = if p.status == PolicyStatus::UnderConsideration {
        stages.get(p.stage as usize).map(|s| match s {
            mandate_content::StageDef::Vote { body, .. } => format!("stage-vote-{body}"),
            mandate_content::StageDef::Sign { office, .. } => format!("stage-sign-{office}"),
        })
    } else {
        None
    };
    // The office of the procedure's `sign` stage for the bill's
    // jurisdiction, with its holder's inclination (certain once decided).
    let signer = constitution
        .and_then(|c| mandate_sim::politics::executive_post(c, p.at()))
        .map(|office| {
            let chance = match (pending, constitution) {
                (true, Some(c)) => sign_probability(
                    &content.legislature,
                    executive_lean(
                        &content.legislature,
                        &content.politics.party_line,
                        c,
                        &st.world,
                        &mandate_sim::policy::need_in(st, content, t, Some(p), p.at()),
                        &st.politics,
                        st.meta.seed,
                        t,
                        p,
                        gains.as_ref(),
                    ),
                ),
                (true, None) => sign_probability(&content.legislature, 0.0),
                (false, _) => 1.0,
            };
            SignerView {
                office: crate::post::post_dto(engine, office),
                lean: match chance {
                    x if x >= 0.85 => "sign",
                    x if x >= 0.6 => "lean_sign",
                    x if x > 0.4 => "undecided",
                    x if x > 0.15 => "lean_veto",
                    _ => "veto",
                }
                .into(),
            }
        });
    let sponsor = p.sponsor.and_then(|s| st.politics.get(s));
    let me = st.player.as_ref();
    let my_vote = me
        .and_then(|pl| st.politics.declared_votes.get(&(pl.politician.0, p.id.0)))
        .map(|d| {
            match d {
                1 => "yes",
                -1 => "no",
                _ => "abstain",
            }
            .to_string()
        });
    let powers = player_powers(st, content);
    // What their ballot is worth, while it is theirs to cast.
    let sits = whip.iter().any(|w| w.is_player);
    let vote_weight = next_is_vote
        .filter(|_| sits && my_vote.is_none() && p.status == PolicyStatus::UnderConsideration)
        .and_then(|(base, rule)| {
            let others: Vec<f64> = whip
                .iter()
                .filter(|w| !w.is_player)
                .map(|w| w.yes_probability)
                .collect();
            vote_weight(&others, rule, base, seats)
        });
    // The player's post in the bill's jurisdiction, if they hold one
    // (DEC-098: their posts, never where they live).
    let my_post = mandate_sim::player::posts(st)
        .into_iter()
        .find(|post| post.at() == p.at());
    let can_vote = p.status == PolicyStatus::UnderConsideration
        && me.is_some_and(|pl| {
            constitution
                .is_some_and(|c| mandate_sim::policy::has_say(c, &st.politics, pl.politician, p))
        })
        && p.sponsor != me.map(|pl| pl.politician)
        && my_post.is_some()
        && my_vote.is_none()
        && (powers.contains(&mandate_content::Power::ApproveOrdinance)
            || powers.contains(&mandate_content::Power::Veto));
    // The player holds the office of the procedure's signature (owner,
    // 2026-12-16): their vote signs or vetoes, and silent by the day they
    // are absent, as the procedure takes it (`policy::ballot_of`).
    let sign_stage = stages.iter().find_map(|s| match s {
        mandate_content::StageDef::Sign {
            office, unsigned, ..
        } => Some((office.as_str(), *unsigned)),
        mandate_content::StageDef::Vote { .. } => None,
    });
    let player_signs = me.is_some_and(|pl| {
        p.sponsor != Some(pl.politician)
            && sign_stage.is_some_and(|(office, _)| {
                mandate_sim::politics::holder_of(&st.politics, office, p.at())
                    == Some(pl.politician)
            })
    });
    let my_ballot = me.map(|pl| ballot_of(&st.politics, pl.politician, p));
    let signer_absent = sign_stage
        .filter(|_| {
            player_signs
                && p.status == PolicyStatus::UnderConsideration
                && matches!(my_ballot, Some(Ballot::Absent | Ballot::Abstains))
        })
        .map(|(_, unsigned)| unsigned.key().to_string());
    // The signer's lean, when it is the player: what they declared.
    let signer = signer.map(|mut s| {
        if player_signs && p.status == PolicyStatus::UnderConsideration {
            s.lean = match my_ballot {
                Some(Ballot::Declared(true)) => "sign",
                Some(Ballot::Declared(false)) => "veto",
                _ => "absent",
            }
            .into();
        }
        s
    });
    let support_level = gate.support(town, &t.id);
    // The district of the player's seat in the bill's jurisdiction; without
    // one there (an office, no post), the jurisdiction's own figure.
    let ward_support = me
        .map(|_| {
            let mine = match my_post.and_then(|post| post.constituency()) {
                Some(district) => mandate_sim::policy::ward_hoods(&st.world, district),
                None => hoods.clone(),
            };
            let need = mandate_sim::policy::need_in(st, content, t, Some(p), p.at());
            gate_ward_support(support_level, public_support(t, &need, &mine))
        })
        .unwrap_or(0.0);
    let owe_sponsor = p.sponsor.and_then(|s| st.politics.get(s)).is_some_and(|s| {
        !s.is_player
            && mandate_sim::characters::player_character(st).is_some_and(|me| {
                mandate_sim::characters::favours_owed(&st.politics, me, s.character) > 0
            })
    });
    let party_stance = mandate_sim::actions::party_stance(st, content, p.id.0);
    let (ward_lean, ward_for_pct, ward_against_pct, ward_certainty) =
        ward_words(support_level, ward_support);
    Some(BillView {
        impact: pending
            .then(|| crate::impact::impact_of(engine, p))
            .flatten(),
        outcome_event: crate::why::thread_event(
            &st.events,
            mandate_sim::spine::Thread::Bill(p.id.0),
            |k| {
                use mandate_sim::events::EventKind as K;
                matches!(
                    k,
                    K::PolicyEnacted { .. }
                        | K::PolicyFailed { .. }
                        | K::PolicyExpired { .. }
                        | K::PolicyWithdrawn { .. }
                )
            },
        ),
        side_effects: side_effects_view(t, p),
        my_vote,
        can_vote,
        vote_weight: vote_weight.filter(|_| can_vote).map(Into::into),
        awaiting_signature,
        player_signs,
        signer_absent,
        party_line: match party_stance.as_ref().map_or(0, |s| s.line) {
            1 => "yes",
            -1 => "no",
            _ => "free",
        }
        .into(),
        party_line_reason: party_stance.map(|s| {
            let mut args = std::collections::BTreeMap::new();
            if let Some(k) = s.reason.issue.and_then(|i| content.attitudes.get(i)) {
                args.insert("issue".to_string(), format!("party-issue-{}", k.key));
            }
            ReasonView {
                key: s.reason.key.to_string(),
                args,
            }
        }),
        ward_lean: ward_lean.into(),
        ward_for_pct,
        ward_against_pct,
        ward_certainty: ward_certainty.into(),
        ward_support,
        owe_sponsor,
        name_args: family.as_ref().map(|f| f.args.clone()).unwrap_or_default(),
        family,
        broker_pull: broker
            .filter(|b| {
                pending
                    && mandate_sim::player::knowledge::Knowing::of(engine).broker()
                        == Some(b.broker)
            })
            .map(|b| if b.pull > 0.0 { "for" } else { "against" }.to_string()),
        note: crate::notebook::bill_note(
            &gate,
            town,
            &t.id,
            (pending && p.sponsor.is_some() && p.sponsor == me.map(|pl| pl.politician)) || can_vote,
        ),
        id: p.id.0,
        template: p.template.clone(),
        name_key: t.name_key.clone(),
        status: snake(&p.status),
        end_reason: p.end_reason.map(|r| snake(&r)),
        replaces: p.status != PolicyStatus::Ended && st.policy.replaces(p).is_some(),
        params: p
            .params
            .iter()
            .map(|(k, v)| ParamValue {
                id: k.clone(),
                value: *v,
            })
            .collect(),
        clauses: p
            .clauses
            .iter()
            .filter_map(|c| {
                Some(match c {
                    Clause::Earmark { ward } => ClauseDto::Earmark { ward: ward.0 },
                    Clause::Sunset { years } => ClauseDto::Sunset {
                        years: *years as u32,
                    },
                    Clause::Pilot { neighborhood } => ClauseDto::Pilot {
                        neighborhood: *neighborhood,
                    },
                    // A family bill's area follows its choices (its view is F3's).
                    Clause::Area { .. } => return None,
                })
            })
            .collect(),
        sponsor_is_player: sponsor.is_some_and(|s| s.is_player),
        sponsor_name: sponsor
            .map(|s| gate.name(s.character, full_name(s)))
            .unwrap_or_default(),
        // The vote is held as its turn ends: on the day played when it falls
        // in this turn (DEC-114: the sitting is on the day played).
        next_vote: p
            .next_stage_on
            .map(|d| crate::calendar::TurnClock::of(engine).on(d).0),
        next_stage_key,
        est_annual_cost: mandate_sim::actions::estimate_cost(st, content, p),
        funded_pct: st.finance.funded_share(p.id.0) * 100.0,
        progress: p.progress as f64,
        awareness: p.awareness as f64,
        expected_yes: if whip_exact {
            expected_yes
        } else {
            expected_yes.round()
        },
        seats,
        needed,
        pass_pct,
        player_absent,
        counts: match first_base {
            mandate_content::RuleBase::Seats => "seats",
            mandate_content::RuleBase::Cast => "cast",
        }
        .into(),
        tabled_before_play,
        whip: if whip_exact && !awaiting_signature {
            whip
        } else {
            Vec::new()
        },
        whip_exact,
        signer,
        votes: p
            .votes
            .iter()
            .map(|v| VoteView {
                date: DateView::of(v.date),
                stage: v.stage as u32,
                yes: v.yes,
                no: v.no,
                passed: v.passed,
                veto: v.veto,
                absent: v.absent,
                unsigned: v.absent
                    && v.yes + v.no == 0
                    && matches!(
                        stages.get(v.stage as usize),
                        Some(mandate_content::StageDef::Sign { .. })
                    ),
            })
            .collect(),
        // Sums paid are booked in fixed money; the card's "Pays … a year" is
        // at today's prices, and so is this (playtest 2026-12-15).
        ledger: p
            .ledger
            .iter()
            .map(|(k, v)| LedgerEntry {
                key: k.clone(),
                value: if k == "paid_per_person" {
                    *v * st.economy.national.price_level
                } else {
                    *v
                },
            })
            .collect(),
        support: support_view(&gate, content, t, st, town, Some(p), &hoods),
    })
}

/// The engine's estimate for a draft of `template` with these parameters in
/// the player's home town: cost, share of the budget, side effects, support
/// and what it would do. With `proposal`, a family proposal's sheet instead
/// (`crate::proposals::family_preview`; `template` is then its family id,
/// or empty).
pub fn policy_preview_of(
    engine: &Engine,
    template: &str,
    params: &[ParamValue],
    proposal: Option<u32>,
    choices: &[crate::proposals::ChoiceValue],
) -> Option<PolicyPreviewView> {
    match proposal {
        Some(id) => crate::proposals::family_preview(engine, template, id, params, choices),
        None => policy_preview(engine, template, params),
    }
}

/// The engine's estimate for a draft of a standard or situational
/// `template` with these parameters in the player's home town.
pub fn policy_preview(
    engine: &Engine,
    template: &str,
    params: &[ParamValue],
) -> Option<PolicyPreviewView> {
    let st = engine.state();
    let content = engine.content();
    let t = content.policies.get(template)?;
    let m = mandate_sim::player::home(st)?;
    let given: std::collections::BTreeMap<String, f64> =
        params.iter().map(|p| (p.id.clone(), p.value)).collect_map();
    let probe = mandate_sim::policy::probe(t, m.0, &given);
    let residents = st.population.municipality_total(&st.world, m) as f64;
    let price = st.economy.national.price_level;
    let cost = mandate_sim::policy::annual_cost(t, &probe, residents, price, &|pl| {
        mandate_sim::economy::plants::jobs_at(&st.economy, pl)
    });
    let budget = st
        .finance
        .local
        .get(m.index())
        .map(|x| x.budget_total().units() as f64)
        .unwrap_or(0.0);
    let hoods: Vec<usize> = st.world.hoods_of(m).collect();
    let gate = Gate::of(engine);
    // A situational policy the player has only heard of is a stub: no
    // estimate of what it would do.
    let stub = t.unlock.is_some()
        && gate.level(&Subject::Situational {
            town: m,
            template: t.id.clone(),
        }) < Level::Known;
    Some(PolicyPreviewView {
        impact: (!stub)
            .then(|| crate::impact::impact_of(engine, &probe))
            .flatten(),
        family: None,
        template: t.id.clone(),
        params: t
            .params
            .iter()
            .map(|p| ParamValue {
                id: p.id.clone(),
                value: probe.param(&p.id),
            })
            .collect(),
        est_annual_cost: cost,
        budget_share: if budget > 0.0 { cost / budget } else { 0.0 },
        side_effects: side_effects_view(t, &probe),
        support: support_view(&gate, content, t, st, m, Some(&probe), &hoods),
        available: mandate_sim::policy::unlocked(st, content, t, m.0),
    })
}

fn weighted<F: Fn(&mandate_sim::population::Cohort) -> f64>(
    st: &State,
    hoods: &[usize],
    f: F,
) -> f64 {
    let mut acc = 0.0;
    let mut w = 0.0;
    for &h in hoods {
        for c in &st.population.hoods[h].cohorts {
            let weight = c.count as f64;
            acc += f(c) * weight;
            w += weight;
        }
    }
    if w > 0.0 { acc / w } else { 0.0 }
}

pub fn office_view(engine: &Engine) -> Option<OfficeView> {
    let st = engine.state();
    let content = engine.content();
    let pl = st.player.as_ref()?;
    let me = st.politics.get(pl.politician)?;
    let m = pl.home();
    let mu = st.world.municipalities.get(m.index())?;
    let hoods: Vec<usize> = st.world.hoods_of(m).collect();
    let ward_hoods = mandate_sim::policy::ward_hoods(&st.world, pl.district());
    let residents = st.population.municipality_total(&st.world, m) as f64;
    let price = st.economy.national.price_level;
    let gate = Gate::of(engine);
    // Retired templates (DEC-092 §2.19) are on no one's menu.
    let catalog = content
        .policies
        .values()
        .filter(|t| t.tier == TierKey::Local && !t.retired)
        .filter_map(|t| {
            // Situational policies are learned (DEC-091): omitted while
            // unknown, a stub once heard of, in full once known.
            let knowledge = t.unlock.as_ref().map(|_| {
                gate.view(&Subject::Situational {
                    town: m,
                    template: t.id.clone(),
                })
            });
            let level = knowledge.as_ref().map(|k| k.level);
            if level == Some(KnowledgeLevelDto::Unknown) {
                return None;
            }
            let stub = level == Some(KnowledgeLevelDto::Heard);
            let probe = mandate_sim::policy::probe(t, m.0, &Default::default());
            Some(TemplateView {
                id: t.id.clone(),
                name_key: t.name_key.clone(),
                desc_key: t.desc_key.clone(),
                category: snake(&t.category),
                params: if stub {
                    Vec::new()
                } else {
                    t.params
                        .iter()
                        .map(|p| param_view(p, &t.mechanisms, st.economy.national.price_level))
                        .collect()
                },
                implementation_months: t.implementation_months as u32,
                secondary_keys: t.secondary_keys.clone(),
                support: support_view(&gate, content, t, st, m, Some(&probe), &hoods),
                est_cost_default: if stub {
                    0.0
                } else {
                    mandate_sim::policy::annual_cost(t, &probe, residents, price, &|pl| {
                        mandate_sim::economy::plants::jobs_at(&st.economy, pl)
                    })
                },
                side_effects: if stub {
                    Vec::new()
                } else {
                    side_effects_view(t, &probe)
                },
                situational: t.unlock.is_some(),
                available: mandate_sim::policy::unlocked(st, content, t, m.0),
                unlock_reason_key: t.unlock.as_ref().map(|u| u.reason_key.clone()),
                knowledge,
            })
        })
        .collect();
    let mut bills: Vec<BillView> = st
        .policy
        .in_municipality(m.0)
        .filter_map(|p| bill_view(engine, p))
        .collect();
    bills.stable_sort_by_key(|b| (b.status == "ended", std::cmp::Reverse(b.id)));
    let constitution = content.constitutions.get(&st.meta.constitution);
    let at = mandate_sim::world::Jurisdiction::town(m);
    let detailed = mandate_sim::places::player_has_service(st, content, "town_data_detailed");
    let concerns_subject = Subject::TownConcerns { town: m };
    let concerns = gate_concerns(
        gate.level(&concerns_subject),
        concerns_for(st, content, mandate_sim::concerns::Scope::town(m)),
        detailed,
        usize::MAX,
    );
    let fine = |v: f64| if detailed { v } else { coarse(v, 0.05) };
    let can_propose =
        player_powers(st, content).contains(&mandate_content::Power::ProposeOrdinance);
    let posts: Vec<crate::post::PostDto> = mandate_sim::player::posts(st)
        .into_iter()
        .map(|p| crate::post::post_dto(engine, p))
        .collect();
    let bodies = bodies_view(engine, &gate);
    let executive = constitution
        .and_then(|c| mandate_sim::politics::executive_of(&st.politics, c, at))
        .and_then(|id| st.politics.get(id))
        .map(|p| member_view(&gate, engine, p));
    let legislature: Vec<MemberView> = bodies
        .iter()
        .find(|b| b.legislature && b.at == crate::post::jurisdiction_dto(&st.world, at))
        .map(|b| b.members.clone())
        .unwrap_or_default();
    Some(OfficeView {
        player: PlayerView {
            politician: me.id.0,
            name: full_name(me),
            party: me.party.map(|x| x.0),
            role_key: posts
                .first()
                .map(|p| p.role_key.clone())
                .unwrap_or_else(|| "role-private".into()),
            posts,
            municipality: mu.name.clone(),
            municipality_id: m.0,
            ward_number: ward_number(st, pl.district()),
            ward_id: pl.district().0,
            slots_total: pl.standard_slots as u32,
            slots_left: pl.slots_left() as u32,
            late_night_available: !pl.late_night_used,
            mandate: pl.mandate as f64,
            money: pl.money.units() as f64,
            staff: pl.staff as u32,
            tracks: TracksView {
                viability: pl.tracks.viability as f64,
                legal_jeopardy: pl.tracks.legal_jeopardy as f64,
                threat: pl.tracks.threat as f64,
                standing: pl.tracks.standing as f64,
                health: pl.tracks.health as f64,
            },
            can_propose,
            slot_cap: pl.slot_cap() as u32,
            press_gaffe_risk: mandate_sim::actions::press_gaffe_risk(st, content),
            ads_left: mandate_sim::actions::MAX_ADS_PER_TURN.saturating_sub(pl.ads_this_turn)
                as u32,
            ad_cost: content.politics.campaign.ad_cost as f64,
            record: me.record as f64 * 100.0,
            renomination_standing: content.politics.vote.renomination_standing,
            shady: crate::media::shady_offers(engine),
            action_costs: content
                .tuning
                .action_costs
                .iter()
                .map(|(k, c)| ActionCostView {
                    action: k.clone(),
                    slots: c.slots as u32,
                    health: c.health,
                })
                .collect(),
            recent_actions: pl
                .actions
                .iter()
                .rev()
                .take(8)
                .map(|a| ActionLogView {
                    date: DateView::of(a.date),
                    action_key: a.action.clone(),
                    outcome_key: a.outcome.clone(),
                    args: a.args.iter().cloned().collect(),
                })
                .collect(),
        },
        catalog,
        proposals: crate::proposals::proposals(engine),
        decided: decided_lately(engine, m, &bills),
        bills,
        bodies,
        mayor: executive.clone(),
        executive,
        council: legislature,
        town: TownView {
            detailed,
            gov_approval: fine(weighted(st, &hoods, |c| c.gov_approval as f64)),
            player_awareness_ward: fine(weighted(st, &ward_hoods, |c| c.player_awareness as f64)),
            player_approval_ward: fine(weighted(st, &ward_hoods, |c| c.player_approval as f64)),
            player_awareness_town: fine(weighted(st, &hoods, |c| c.player_awareness as f64)),
            player_approval_town: fine(weighted(st, &hoods, |c| c.player_approval as f64)),
            concerns,
            concerns_knowledge: gate.view(&concerns_subject),
            neighborhoods: mu
                .neighborhoods
                .iter()
                .map(|h| {
                    let n = &st.world.neighborhoods[h.index()];
                    PlaceRef {
                        id: h.0,
                        name: n.name.clone(),
                        kind: snake(&n.kind),
                        within: Vec::new(),
                    }
                })
                .collect(),
            wards: st
                .world
                .constituencies
                .iter()
                .filter(|c| c.tier == mandate_sim::world::Tier::Local && c.jurisdiction == m.0)
                .map(|c| PlaceRef {
                    id: c.id.0,
                    name: c.number.to_string(),
                    kind: "ward".into(),
                    within: c
                        .neighborhoods
                        .iter()
                        .filter_map(|h| st.world.neighborhoods.get(h.index()))
                        .map(|n| n.name.clone())
                        .collect(),
                })
                .collect(),
            town_hall_risk: mu
                .neighborhoods
                .iter()
                .map(|h| mandate_sim::actions::town_hall_risk(st, content, h.0))
                .collect(),
        },
        date: DateView::of(st.calendar.date),
    })
}

/// The bodies of the player's focus jurisdictions (DEC-098), in
/// constitution order, with their members in seat order.
fn bodies_view(engine: &Engine, gate: &Gate<'_>) -> Vec<BodyView> {
    let st = engine.state();
    let Some(c) = crate::post::constitution(engine) else {
        return Vec::new();
    };
    st.focus()
        .into_iter()
        .flat_map(|at| {
            let tier = c.tier(at.tier());
            let legislature = mandate_sim::politics::legislature(c, at.tier()).map(|b| &b.id);
            tier.into_iter()
                .flat_map(|t| t.bodies.iter())
                .filter(move |b| {
                    st.politics
                        .bodies
                        .iter()
                        .any(|x| x.at == at && x.body == b.id)
                })
                .map(move |b| BodyView {
                    id: b.id.clone(),
                    label_key: b.name_key.clone(),
                    role_key: format!("role-{}", b.member_key),
                    at: crate::post::jurisdiction_dto(&st.world, at),
                    legislature: legislature == Some(&b.id),
                    members: mandate_sim::politics::members_of(&st.politics, &b.id, at)
                        .iter()
                        .filter_map(|id| st.politics.get(*id))
                        .map(|p| member_view(gate, engine, p))
                        .collect(),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// What worries the residents of a scope (a town or any jurisdiction, a
/// district, a neighbourhood), strongest first, as they feel it: the one
/// ranking every view shows (`mandate_sim::concerns::ranked`, felt), so the
/// notebook, the town card, the pocket, the canvass and talk never
/// disagree. Concerns nobody worries about are left out.
pub fn concerns_for(
    st: &State,
    content: &mandate_content::ContentBundle,
    scope: mandate_sim::concerns::Scope<'_>,
) -> Vec<ConcernView> {
    let ranking = mandate_sim::concerns::ranked(
        &st.population,
        content,
        &st.world,
        scope,
        mandate_content::condition::Worry::Felt,
    );
    mandate_sim::concerns::top(&ranking, usize::MAX)
        .filter_map(|(i, w)| {
            let c = content.concerns.get(i)?;
            Some(ConcernView {
                id: c.id.clone(),
                name_key: c.name_key.clone(),
                weight: w,
            })
        })
        .collect()
}

/// A town's strongest concerns (at most `n`), for any town: the first of
/// `concerns_for` the whole town.
pub fn town_concerns(engine: &Engine, m: MunicipalityId, n: usize) -> Vec<ConcernView> {
    let mut v = concerns_for(
        engine.state(),
        engine.content(),
        mandate_sim::concerns::Scope::town(m),
    );
    v.truncate(n);
    v
}

/// A parameter as the sliders show it; a transfer's amount with today's
/// price level, as the economy pays it.
pub(crate) fn param_view(
    p: &ParamDef,
    mechanisms: &[mandate_content::MechanismDef],
    price_level: f64,
) -> ParamView {
    let paid = mechanisms.iter().any(
        |m| matches!(m, mandate_content::MechanismDef::Transfer { param, .. } if *param == p.id),
    );
    ParamView {
        id: p.id.clone(),
        name_key: p.name_key.clone(),
        unit_key: p.unit_key.clone(),
        min: p.min,
        max: p.max,
        step: p.step,
        default: p.default,
        today: paid.then_some(price_level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mandate_content::{DecisionRule, RuleBase};

    #[test]
    fn a_ballot_is_close_only_where_it_can_turn_the_vote() {
        let of = |others: &[f64]| {
            let seats = others.len() as u32 + 1;
            vote_weight(others, DecisionRule::Majority, RuleBase::Seats, seats)
        };
        // Nine seats: four sure of each side leave it to the player.
        let split = [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(of(&split), Some("close"));
        // Settled by the others either way: a vote for the record.
        assert_eq!(of(&[1.0; 8]), Some("passes"));
        assert_eq!(of(&[0.0; 8]), Some("fails"));
        // Leaning one way, and not beyond doubt: nothing is claimed.
        let mut lean = [0.9; 8];
        lean[..3].fill(0.12);
        let w = of(&lean);
        assert!(w.is_none() || w == Some("close"), "{w:?}");
    }
}
