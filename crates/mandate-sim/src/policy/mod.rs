//! Policy lifecycle (DEC-024 rev. 2): Draft → Under consideration → Enacted →
//! In effect → Ended. Procedures come from the constitution (DEC-017);
//! effects come only from typed mechanisms read by the domain models
//! (REQ-011).

use crate::events::{EventId, EventKind};
use crate::politics::{PoliticianId, PoliticsState, alignment, mean_attitudes};
use crate::population::PopulationState;
use crate::scheduler::{Outs, Reads};
use crate::spine::{Cause, Causes, Link, Process};
use crate::world::{ConstituencyId, Jurisdiction, World};
use mandate_content::{
    BudgetCategory, ClassKey, ConstitutionDef, ContentBundle, DecisionRule, HazardKey,
    LegislatureParams, MechanismDef, PartyLineParams, PolicyTemplate, RuleBase, StageDef, TierKey,
    Unsigned,
};
use mandate_core::CollectBTree;
use mandate_core::math::{clamp, sigmoid};
use mandate_core::{IdAllocator, SimDate, Stream, define_id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod backing;
pub mod claims;
pub mod delivery;
pub mod district;
pub mod drafting;
pub mod families;
pub mod impact;
pub mod need;
pub mod resolve;
pub mod tabled;
pub mod works;
use mandate_core::math::PortableFloat;
pub use resolve::{Resolved, law_args, resolve};

define_id!(
    /// A policy instance (a bill or law).
    PolicyInstanceId
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyStatus {
    Draft,
    UnderConsideration,
    Enacted,
    InEffect,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndReason {
    Defeated,
    Vetoed,
    Withdrawn,
    Repealed,
    Expired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Clause {
    /// A local project in a ward, bought with money for a member's vote.
    Earmark { ward: ConstituencyId },
    /// The law expires after this many years unless renewed.
    Sunset { years: u8 },
    /// Limit to one neighbourhood first (20% of cost and effect).
    Pilot { neighborhood: u32 },
    /// Where a policy family's bill applies (an option's `area`, DEC-092):
    /// per-capita costs count these residents, and area-aware mechanisms and
    /// side effects (hazard protection, disruption, grievance) fall on these
    /// neighbourhoods only.
    Area {
        neighborhoods: Vec<crate::world::NeighborhoodId>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VoteRecord {
    pub stage: u8,
    pub date: SimDate,
    pub yes: u32,
    pub no: u32,
    pub passed: bool,
    /// Signature stages record a veto as `passed = false` before any override.
    pub veto: bool,
    /// How it went by party (the night's recap, M6 "While you were away"):
    /// one tally per party among the members, independents last (`party`
    /// none), in party id order. Kept only for a vote at a jurisdiction in
    /// the player's focus or on a bill of theirs (save v60; absent
    /// elsewhere and before).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocs: Vec<BlocTally>,
    /// The members who voted against their party's line (a party that
    /// whipped the bill, not a free vote), in seat order, with how they
    /// voted (`true`: yes). Kept as `blocs` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crossed: Vec<(u32, bool)>,
    /// How the player voted, when they sat in the body (kept as `blocs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<bool>,
    /// The player sat in the body and cast no ballot ([`Ballot`]): absent,
    /// having declared no vote, or abstaining as they declared (owner,
    /// 2026-12-15: "If you don't vote you should just be absent"). Counted
    /// neither yes nor no: `yes + no` are the ballots cast. Kept for every
    /// vote; false before. On a signature stage (no tally: `yes + no` 0),
    /// the player held the signing office and neither signed nor vetoed by
    /// the day, so the constitution's rule for an unsigned bill decided it
    /// (owner, 2026-12-16; `StageDef::Sign::unsigned`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub absent: bool,
}

/// One party's votes in a tally (`VoteRecord::blocs`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocTally {
    /// The party's id; none for members of no party.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<u32>,
    /// The party's line on it: 1 yes, −1 no, 0 a free vote.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub line: i8,
    pub yes: u32,
    pub no: u32,
}

fn is_zero(x: &i8) -> bool {
    *x == 0
}

/// A vote's tally member by member, in seat order: (member, voted yes,
/// their party's pull on the bill, the lean units of `LeanParts::party`).
type Ballots = Vec<(PoliticianId, bool, f64)>;

/// Whether a member casts a ballot in a vote of a body on a bill (owner,
/// 2026-12-15: "If you don't vote you should just be absent"), or the
/// holder of the signing office signs (owner, 2026-12-16: a silent signer
/// is absent too). Every
/// member does, drawn from their lean, but the player: their seat votes
/// only as they declared (`politics.declared_votes`). Undeclared, they are
/// absent; a declared abstention casts no ballot either. Their own bill
/// they vote for (sponsors vote for their own bills). The tally, the whip's
/// forecast and the record all read this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ballot {
    /// The model's draw from the member's lean.
    Drawn,
    /// The player's declared yes (`true`) or no.
    Declared(bool),
    /// The player, who has declared no vote: absent.
    Absent,
    /// The player, who declared an abstention.
    Abstains,
}

impl Ballot {
    /// Whether the member casts a ballot at all.
    pub fn cast(self) -> bool {
        matches!(self, Ballot::Drawn | Ballot::Declared(_))
    }
}

/// A member's [`Ballot`] on a bill.
pub fn ballot_of(pol: &PoliticsState, member: PoliticianId, inst: &PolicyInstance) -> Ballot {
    if inst.sponsor == Some(member) || !pol.get(member).is_some_and(|p| p.is_player) {
        return Ballot::Drawn;
    }
    match pol.declared_votes.get(&(member.0, inst.id.0)).copied() {
        None => Ballot::Absent,
        Some(0) => Ballot::Abstains,
        Some(d) => Ballot::Declared(d > 0),
    }
}

/// The stages a bill still has to pass, the one it is at first.
fn stages_ahead<'a>(
    c: &'a ConstitutionDef,
    inst: &PolicyInstance,
) -> impl Iterator<Item = &'a StageDef> {
    c.tier(inst.tier)
        .and_then(|t| t.procedure("ordinance"))
        .map(|p| p.stages.as_slice())
        .unwrap_or_default()
        .iter()
        .skip(inst.stage as usize)
}

/// Whether a politician still has a say on a bill (playtest 2026-12-26: a
/// member could be argued with, and asked to vote, after their body had
/// voted): it is under consideration, and a stage still ahead of it is a
/// vote of a body they sit in or the signature of an office they hold. An
/// override is no stage of its own: it is settled on the day of the veto,
/// by the members as they stand.
pub fn has_say(
    c: &ConstitutionDef,
    pol: &PoliticsState,
    who: PoliticianId,
    inst: &PolicyInstance,
) -> bool {
    let at = inst.at();
    inst.status == PolicyStatus::UnderConsideration
        && stages_ahead(c, inst).any(|s| match s {
            StageDef::Vote { body, .. } => {
                crate::politics::members_of(pol, body, at).contains(&who)
            }
            StageDef::Sign { office, .. } => {
                crate::politics::holder_of(pol, office, at) == Some(who)
            }
        })
}

/// Whether a vote of a body is still ahead of a bill under consideration
/// (after the last one it waits only for a signature).
pub fn vote_ahead(c: &ConstitutionDef, inst: &PolicyInstance) -> bool {
    inst.status == PolicyStatus::UnderConsideration
        && stages_ahead(c, inst).any(|s| matches!(s, StageDef::Vote { .. }))
}

/// What a body's decision rules are taken of (`BodyDef.counts`, by the
/// body's id in the bill's tier; DEC-098): its seats or the ballots cast.
pub fn rule_base(c: &ConstitutionDef, tier: TierKey, body: &str) -> RuleBase {
    c.tier(tier)
        .and_then(|t| t.body(body))
        .map_or(RuleBase::Seats, |b| b.counts)
}

/// The party tallies, the members who crossed their party's line and the
/// player's vote (`VoteRecord::blocs`, `crossed`, `player`).
fn breakdown(
    pol: &PoliticsState,
    ballots: &Ballots,
    player: Option<PoliticianId>,
) -> (Vec<BlocTally>, Vec<(u32, bool)>, Option<bool>) {
    let mut blocs: Vec<BlocTally> = Vec::new();
    let mut crossed = Vec::new();
    let mut mine = None;
    for (id, yes, pull) in ballots {
        let party = pol.get(*id).and_then(|p| p.party).map(|p| p.0);
        let at = match blocs.iter().position(|b| b.party == party) {
            Some(i) => i,
            None => {
                blocs.push(BlocTally {
                    party,
                    line: 0,
                    yes: 0,
                    no: 0,
                });
                blocs.len() - 1
            }
        };
        // A party's members share its line (`party_line::npc_pull`).
        if blocs[at].line == 0 && pull.abs() > 1e-9 {
            blocs[at].line = if *pull > 0.0 { 1 } else { -1 };
        }
        if *yes {
            blocs[at].yes += 1;
        } else {
            blocs[at].no += 1;
        }
        if pull.abs() > 1e-9 && (*pull > 0.0) != *yes {
            crossed.push((id.0, *yes));
        }
        if Some(*id) == player {
            mine = Some(*yes);
        }
    }
    // Parties by id, independents last.
    blocs.sort_by_key(|b| (b.party.is_none(), b.party));
    (blocs, crossed, mine)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PolicyInstance {
    pub id: PolicyInstanceId,
    pub template: String,
    pub tier: TierKey,
    /// Municipality index for local policies.
    pub jurisdiction: u32,
    pub sponsor: Option<PoliticianId>,
    pub params: BTreeMap<String, f64>,
    pub clauses: Vec<Clause>,
    pub status: PolicyStatus,
    pub stage: u8,
    pub next_stage_on: Option<SimDate>,
    pub votes: Vec<VoteRecord>,
    pub introduced_on: Option<SimDate>,
    pub enacted_on: Option<SimDate>,
    /// 0..1 implementation progress; effectiveness ramps with it.
    pub progress: f32,
    /// Public awareness in the jurisdiction (0..1).
    pub awareness: f32,
    pub end_reason: Option<EndReason>,
    pub cause: Option<EventId>,
    /// Direct contributions recorded for "Why?" (REQ-011 attribution).
    pub ledger: BTreeMap<String, f64>,
    /// A policy family's bill (DEC-092): the proposal and the choices it was
    /// drafted with; `template` holds the family id. `None` for a standard
    /// bill (and not serialized, so standard bills read as before).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<families::FamilyDraft>,
    /// What the bill said it would do when it passed (DEC-111): the impact
    /// estimate at enactment, kept so the ledger can be read against it.
    /// `None` for a bill not yet passed, and for a law passed before save
    /// v28 or in a tier the impact table does not cover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate: Option<impact::FrozenEstimate>,
    /// What its sponsor, the parties and the paper claimed it would do, made
    /// as it was tabled (DEC-111 §4; `claims`), each scored once the law
    /// reaches the claim's horizon. `None` until tabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims: Option<Vec<claims::Claim>>,
    /// How well it fit what its town needed as it passed (0..1; owner,
    /// 2026-12-16): where the need it answers stood among the worries where
    /// it applies ([`need::Need::fit`]); what its delivery is weighed by in
    /// its sponsor's record. `None` for a law that names no worry, a bill
    /// not yet passed, or a law passed before save v67 (read as now).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<f32>,
}

impl PolicyInstance {
    /// The neighbourhoods of its `area` clause, if it has one.
    pub fn area(&self) -> Option<&[crate::world::NeighborhoodId]> {
        self.clauses.iter().find_map(|c| match c {
            Clause::Area { neighborhoods } => Some(neighborhoods.as_slice()),
            _ => None,
        })
    }
    /// The jurisdiction the bill or law belongs to (DEC-098).
    pub fn at(&self) -> crate::world::Jurisdiction {
        crate::world::Jurisdiction::of(self.tier, self.jurisdiction)
    }
    pub fn param(&self, id: &str) -> f64 {
        self.params.get(id).copied().unwrap_or(0.0)
    }
    pub fn pilot_scale(&self) -> f64 {
        if self
            .clauses
            .iter()
            .any(|c| matches!(c, Clause::Pilot { .. }))
        {
            0.2
        } else {
            1.0
        }
    }
    pub fn active(&self) -> bool {
        matches!(self.status, PolicyStatus::Enacted | PolicyStatus::InEffect)
    }
    /// The same law passed again: one template in one jurisdiction, or two
    /// bills of one proposal (DEC-092).
    pub fn same_law(&self, other: &PolicyInstance) -> bool {
        self.id != other.id
            && self.template == other.template
            && self.at() == other.at()
            && self.family.as_ref().map(|f| f.instance) == other.family.as_ref().map(|f| f.instance)
    }
    /// How far this law's programme already runs when it takes over from
    /// `old` (0..1): what `old` delivered, against what this one asks for
    /// (`funded`: the old law's funded share over this one's), so the effect
    /// neither drops nor jumps at the change.
    fn taken_over(&self, old: &PolicyInstance, funded: f64) -> f32 {
        let choices = |p: &PolicyInstance| p.family.as_ref().map(|f| f.choices.clone());
        if choices(self) != choices(old) {
            return 0.0;
        }
        let ratio = self
            .params
            .iter()
            .filter(|(_, new)| **new != 0.0)
            .map(|(k, new)| old.param(k) / new)
            .fold(old.pilot_scale() / self.pilot_scale(), |a, b| a.pmin(b));
        clamp(old.progress as f64 * ratio * funded, 0.0, 1.0) as f32
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Agency {
    /// Administrative competence (0..1): speed and quality of implementation.
    pub competence: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PolicyState {
    pub ids: IdAllocator,
    pub instances: Vec<PolicyInstance>,
    /// One municipal administration per municipality.
    pub agencies: Vec<Agency>,
    /// Policy families: decks, proposals, cooldowns (DEC-092).
    #[serde(default)]
    pub families: families::FamilyState,
    /// Works you can see (DEC-099).
    #[serde(default)]
    pub works: works::WorksState,
}

impl PolicyState {
    pub fn get(&self, id: PolicyInstanceId) -> Option<&PolicyInstance> {
        self.instances.get(id.index())
    }
    /// The law on the books that `p` replaces once it starts ([`supersede`]):
    /// the latest of its kind, enacted before it. A draft or a bill answers
    /// for the day it passes.
    pub fn replaces(&self, p: &PolicyInstance) -> Option<&PolicyInstance> {
        let when = |x: &PolicyInstance| (x.enacted_on, x.id);
        self.instances
            .iter()
            .filter(|o| o.active() && o.same_law(p) && (!p.active() || when(o) < when(p)))
            .max_by_key(|o| when(o))
    }
    pub fn get_mut(&mut self, id: PolicyInstanceId) -> Option<&mut PolicyInstance> {
        self.instances.get_mut(id.index())
    }
    pub fn in_municipality(&self, m: u32) -> impl Iterator<Item = &PolicyInstance> {
        self.instances
            .iter()
            .filter(move |p| p.tier == TierKey::Local && p.jurisdiction == m)
    }
    /// Bills and laws of every jurisdiction that contains town `m`: its
    /// own, its region's and the nation's (DEC-098; INDUSTRIES.md §10).
    pub fn over_town<'a>(
        &'a self,
        world: &World,
        m: u32,
    ) -> impl Iterator<Item = &'a PolicyInstance> + 'a {
        let region = world.municipalities.get(m as usize).map(|x| x.region.0);
        self.instances.iter().filter(move |p| match p.tier {
            TierKey::Local => p.jurisdiction == m,
            TierKey::Regional => Some(p.jurisdiction) == region,
            TierKey::National => true,
        })
    }
}

pub fn init(world: &World, rng: &mut mandate_core::SimRng) -> PolicyState {
    PolicyState {
        ids: IdAllocator::new(),
        instances: Vec::new(),
        families: Default::default(),
        works: Default::default(),
        agencies: world
            .municipalities
            .iter()
            .map(|_| Agency {
                competence: rng.range_f64(0.45, 0.9) as f32,
            })
            .collect(),
    }
}

// --- Costs and mechanism aggregation ----------------------------------------------------

pub fn category_index(c: BudgetCategory) -> usize {
    c as usize
}

/// The residents a bill's per-capita costs count: those of its `area`
/// (DEC-092), else of its jurisdiction.
pub fn cost_residents(
    world: &World,
    pop: &PopulationState,
    p: &PolicyInstance,
    jurisdiction: f64,
) -> f64 {
    match p.area() {
        Some(hoods) => hoods
            .iter()
            .filter(|h| h.index() < world.neighborhoods.len())
            .map(|h| pop.hood_total(h.index()) as f64)
            .sum(),
        None => jurisdiction,
    }
}

/// Annual income (nominal) from a bill's `revenue` mechanisms (DEC-092
/// families), for `residents` (its area's or jurisdiction's).
pub fn annual_revenue(
    t: &PolicyTemplate,
    p: &PolicyInstance,
    residents: f64,
    price_level: f64,
) -> f64 {
    let mut v = 0.0;
    for m in &t.mechanisms {
        if let MechanismDef::Revenue {
            per_capita,
            per_unit,
            param,
        } = m
        {
            v += per_capita * residents
                + per_unit * param.as_deref().map(|k| p.param(k)).unwrap_or(0.0);
        }
    }
    v * p.pilot_scale() * price_level
}

/// The share of a bill's annual cost it borrows (`borrow` mechanisms; at most 1).
pub fn borrow_share(t: &PolicyTemplate) -> f64 {
    t.mechanisms
        .iter()
        .map(|m| match m {
            MechanismDef::Borrow { share } => *share,
            _ => 0.0,
        })
        .sum::<f64>()
        .clamp(0.0, 1.0)
}

/// Annual cost (nominal) of an instance for a jurisdiction of `residents`.
/// A `plant_support` adds its cost for each job at the plant: `jobs_at`
/// gives an open plant's jobs by its place (`economy::plants::jobs_at`;
/// DEC-110 §7).
pub fn annual_cost(
    t: &PolicyTemplate,
    p: &PolicyInstance,
    residents: f64,
    price_level: f64,
    jobs_at: &dyn Fn(u32) -> f64,
) -> f64 {
    let c = &t.cost;
    let units = c.param.as_ref().map(|k| p.param(k)).unwrap_or(0.0);
    let mut base =
        c.per_capita * residents + c.per_capita_per_unit * units * residents + c.per_unit * units;
    for m in &t.mechanisms {
        if let MechanismDef::PlantSupport {
            plant: mandate_content::PlantRef::Place(place),
            param,
            per_job,
            ..
        } = m
        {
            base += per_job * p.param(param) * jobs_at(*place);
        }
    }
    let earmarks = p
        .clauses
        .iter()
        .filter(|x| matches!(x, Clause::Earmark { .. }))
        .count() as f64
        * 4.0
        * residents;
    (base * p.pilot_scale() + earmarks) * price_level
}

/// Aggregate effect of active policies on one municipality.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PolicyMods {
    /// Service index gain by budget category.
    pub services: [f64; 9],
    /// Annual transfer per adult by class (price level 1).
    pub transfer: [f64; 3],
    pub housing_units_per_year: f64,
    pub starts_multiplier: f64,
    /// The tightest cap on yearly (nominal) rent growth of a law in force
    /// (`rent_cap`), if any.
    pub rent_cap: Option<f64>,
    /// Wage subsidy share and job elasticity by sector, in registry order
    /// (empty when no policy applies).
    pub subsidy: Vec<f64>,
    pub subsidy_elasticity: Vec<f64>,
    /// Wage floor uplift for low-paid work (share).
    pub wage_floor: f64,
    pub flood_protection: f64,
    pub storm_protection: f64,
    pub wildfire_protection: f64,
    /// Change to the local property tax rate (share of value per year).
    pub property_tax_delta: f64,
    /// Disruption from programmes under construction (DEC-073 side effects).
    pub disruption: f64,
    /// Change in labour-force participation by class (share).
    pub labour_supply: [f64; 3],
    /// Structural jobs added by sector, in registry order (`sector_capacity`;
    /// empty when no policy adds any).
    pub capacity: Vec<f64>,
    /// Wage subsidy share and job elasticity by industry, in registry
    /// order (DEC-110 §7: a law on one industry; empty when none applies).
    pub industry_subsidy: Vec<f64>,
    pub industry_elasticity: Vec<f64>,
    /// Structural jobs added by industry, in registry order (empty when
    /// none).
    pub industry_capacity: Vec<f64>,
    /// Relief on a named plant's margin, by its place (`plant_support`).
    pub plant_support: BTreeMap<u32, f64>,
    /// Capacity a year added to what idle labour draws to the town's
    /// investing industries (`investment`).
    pub investment: f64,
    /// Money for street repairs, as a share of what the town's streets need
    /// a year (`repairs`): added to its Infrastructure line for upkeep.
    pub repairs: f64,
    /// Hazard protection of single neighbourhoods (an `area` clause,
    /// DEC-092): (flood, storm, wildfire), added to the town's.
    pub hood_protection: BTreeMap<u32, [f64; 3]>,
    /// Disruption felt in single neighbourhoods (an `area` clause).
    pub hood_disruption: BTreeMap<u32, f64>,
    /// Homes a year programmes with an `area` build in single
    /// neighbourhoods (DEC-116; shared evenly over the area), part of
    /// `housing_units_per_year`.
    pub hood_housing_units: BTreeMap<u32, f64>,
    /// Zoning of single neighbourhoods (an `area` clause, DEC-116): scales
    /// private starts there, instead of the town's `starts_multiplier`.
    pub hood_starts_multiplier: BTreeMap<u32, f64>,
}

impl PolicyMods {
    /// Protection against a hazard in a neighbourhood: the town's plus the
    /// neighbourhood's own (capped at 0.9).
    pub fn protection_at(&self, hazard: HazardKey, hood: u32) -> f64 {
        let i = match hazard {
            HazardKey::Flood => 0,
            HazardKey::Storm => 1,
            HazardKey::Wildfire => 2,
            // No law protects against the ground giving way.
            HazardKey::Subsidence => return 0.0,
        };
        let town = match hazard {
            HazardKey::Flood => self.flood_protection,
            HazardKey::Storm => self.storm_protection,
            HazardKey::Wildfire => self.wildfire_protection,
            HazardKey::Subsidence => 0.0,
        };
        match self.hood_protection.get(&hood) {
            Some(v) => (town + v[i]).pmin(0.9),
            None => town,
        }
    }

    /// Disruption felt in a neighbourhood beyond the town's.
    pub fn disruption_at(&self, hood: u32) -> f64 {
        self.hood_disruption.get(&hood).copied().unwrap_or(0.0)
    }
}

/// A side effect's size for an instance: `per_unit` × its parameter (or 1).
pub fn side_effect_amount(fx: &mandate_content::SideEffectDef, p: &PolicyInstance) -> f64 {
    use mandate_content::SideEffectDef as S;
    let per_unit = match fx {
        S::Disruption { per_unit, .. }
        | S::Grievance { per_unit, .. }
        | S::LabourSupply { per_unit, .. } => *per_unit,
    };
    per_unit * fx.param().map(|k| p.param(k)).unwrap_or(1.0)
}

pub fn class_index(c: ClassKey) -> usize {
    match c {
        ClassKey::Low => 0,
        ClassKey::Middle => 1,
        ClassKey::High => 2,
    }
}

/// The yearly rent growth a `rent_cap` at `level` allows (`None` at 0).
pub fn rent_cap_of(level: f64, loosest: f64, per_unit: f64) -> Option<f64> {
    (level >= 0.5).then(|| loosest + per_unit * (level.round() - 1.0))
}

/// What the laws in force over town `m` do there: a fold over every
/// jurisdiction that contains it (its own, its region's, the nation's;
/// DEC-098, INDUSTRIES.md §10), so a region's subsidy for an industry
/// reaches every plant in its towns. A law with an `area` acts only in the
/// towns its area touches; amounts a law sets for its whole jurisdiction
/// (homes, structural jobs, investment) are shared evenly among its towns;
/// a property tax change is the town's own laws' only (a region's levy is
/// not the town's rate). `funded(id)` returns the funded share (0..1) from
/// finance.
pub fn mods_for(
    st: &PolicyState,
    content: &ContentBundle,
    world: &World,
    m: u32,
    funded: &dyn Fn(u32) -> f64,
) -> PolicyMods {
    let mut out = PolicyMods {
        starts_multiplier: 1.0,
        subsidy: vec![0.0; content.sectors.len()],
        subsidy_elasticity: vec![0.0; content.sectors.len()],
        ..Default::default()
    };
    let in_town = |h: &crate::world::NeighborhoodId| {
        world
            .neighborhoods
            .get(h.index())
            .is_some_and(|n| n.municipality.0 == m)
    };
    for p in st
        .over_town(world, m)
        .filter(|p| p.status == PolicyStatus::InEffect)
    {
        let area = p.area();
        if area.is_some_and(|a| !a.iter().any(in_town)) {
            continue;
        }
        let Some(t) = resolve(content, st, p) else {
            continue;
        };
        let own = p.tier == TierKey::Local;
        // A whole jurisdiction's amount: this town's even share of it.
        let share = if own || area.is_some() {
            1.0
        } else {
            1.0 / world
                .municipalities
                .iter()
                .filter(|x| p.tier == TierKey::National || x.region.0 == p.jurisdiction)
                .count()
                .max(1) as f64
        };
        // A family option's effect factor scales every mechanism (DEC-092).
        let k = impact::scale(p, funded(p.id.0), t.effect_factor);
        // Side effects (DEC-073): disruption while building, labour supply once running.
        let building = impact::building(p, funded(p.id.0));
        for fx in &t.side_effects {
            let a = side_effect_amount(fx, p);
            match fx {
                mandate_content::SideEffectDef::Disruption { .. } => match area {
                    Some(hoods) => {
                        for h in hoods {
                            *out.hood_disruption.entry(h.0).or_default() += a * building;
                        }
                    }
                    None => out.disruption += a * building,
                },
                mandate_content::SideEffectDef::LabourSupply { class, .. } => {
                    out.labour_supply[class_index(*class)] += a * k
                }
                mandate_content::SideEffectDef::Grievance { .. } => {}
            }
        }
        for mech in &t.mechanisms {
            match mech {
                MechanismDef::Service {
                    category,
                    param,
                    per_unit,
                } => {
                    out.services[category_index(*category)] +=
                        impact::linear(*per_unit, p.param(param), k)
                }
                MechanismDef::Transfer { class, param } => {
                    let i = match class {
                        ClassKey::Low => 0,
                        ClassKey::Middle => 1,
                        ClassKey::High => 2,
                    };
                    out.transfer[i] += impact::flat(p.param(param), k);
                }
                MechanismDef::HousingSupply { param } => {
                    let units = impact::flat(p.param(param), k) * share;
                    out.housing_units_per_year += units;
                    // A programme with an area builds there (DEC-116).
                    if let Some(hoods) = area.filter(|a| !a.is_empty()) {
                        let each = units / hoods.len() as f64;
                        for h in hoods {
                            *out.hood_housing_units.entry(h.0).or_default() += each;
                        }
                    }
                }
                MechanismDef::Zoning { param, per_unit } => {
                    let f = 1.0 + impact::linear(*per_unit, p.param(param), k);
                    match area.filter(|a| !a.is_empty()) {
                        // Zoning with an area changes what may be built there.
                        Some(hoods) => {
                            for h in hoods {
                                *out.hood_starts_multiplier.entry(h.0).or_insert(1.0) *= f;
                            }
                        }
                        None => out.starts_multiplier *= f,
                    }
                }
                // A cap is a rule: in force in full once the law is (no ramp).
                MechanismDef::RentCap {
                    param,
                    loosest,
                    per_unit,
                } => {
                    if let Some(cap) = rent_cap_of(p.param(param), *loosest, *per_unit) {
                        out.rent_cap = Some(out.rent_cap.map_or(cap, |c: f64| c.pmin(cap)));
                    }
                }
                // One industry's wage bill (DEC-110 §7), else the sector's.
                MechanismDef::SectorSubsidy {
                    industry: Some(ind),
                    param,
                    elasticity,
                    ..
                } => {
                    if let Some(i) = content.industry_index(ind) {
                        let n = content.industries.len();
                        if out.industry_subsidy.is_empty() {
                            out.industry_subsidy = vec![0.0; n];
                            out.industry_elasticity = vec![0.0; n];
                        }
                        out.industry_subsidy[i] += impact::percent(p.param(param), k);
                        out.industry_elasticity[i] = *elasticity;
                    }
                }
                MechanismDef::SectorSubsidy {
                    sector,
                    param,
                    elasticity,
                    ..
                } => {
                    if let Some(i) = content.sector_index(sector) {
                        out.subsidy[i] += impact::percent(p.param(param), k);
                        out.subsidy_elasticity[i] = *elasticity;
                    }
                }
                MechanismDef::WageFloor { param } => {
                    out.wage_floor += impact::percent(p.param(param), k)
                }
                MechanismDef::LocalTaxRate { param } => {
                    // Tax changes take effect in full once enacted (no ramp,
                    // no funding); the town's own laws set its rate.
                    if own {
                        out.property_tax_delta +=
                            impact::tax_delta(p.param(param), p.pilot_scale());
                    }
                }
                MechanismDef::HazardProtection {
                    hazard,
                    param,
                    per_unit,
                } => {
                    let v = impact::linear(*per_unit, p.param(param), k);
                    match (hazard.key(), area) {
                        // Nothing protects against subsidence (refused
                        // by validation).
                        (Some(HazardKey::Subsidence), _) => {}
                        (Some(h), Some(hoods)) => {
                            let i = match h {
                                HazardKey::Flood => 0,
                                HazardKey::Storm => 1,
                                HazardKey::Wildfire | HazardKey::Subsidence => 2,
                            };
                            for x in hoods {
                                out.hood_protection.entry(x.0).or_default()[i] += v;
                            }
                        }
                        (Some(HazardKey::Flood), None) => out.flood_protection += v,
                        (Some(HazardKey::Storm), None) => out.storm_protection += v,
                        (Some(HazardKey::Wildfire), None) => out.wildfire_protection += v,
                        (None, _) => {}
                    }
                }
                // Structural jobs (DEC-092 families; the economy reads them),
                // in one industry (DEC-110 §7) or a sector.
                MechanismDef::SectorCapacity {
                    industry: Some(ind),
                    param,
                    per_unit,
                    ..
                } => {
                    if let Some(i) = content.industry_index(ind) {
                        if out.industry_capacity.is_empty() {
                            out.industry_capacity = vec![0.0; content.industries.len()];
                        }
                        out.industry_capacity[i] +=
                            impact::linear(*per_unit, p.param(param), k) * share;
                    }
                }
                MechanismDef::SectorCapacity {
                    sector,
                    param,
                    per_unit,
                    ..
                } => {
                    if let Some(i) = content.sector_index(sector) {
                        if out.capacity.is_empty() {
                            out.capacity = vec![0.0; content.sectors.len()];
                        }
                        out.capacity[i] += impact::linear(*per_unit, p.param(param), k) * share;
                    }
                }
                // Relief on one plant's margin (DEC-110 §7), where it stands.
                MechanismDef::PlantSupport {
                    plant: mandate_content::PlantRef::Place(place),
                    param,
                    per_unit,
                    ..
                } => {
                    if world
                        .places
                        .get(*place as usize)
                        .and_then(|x| world.neighborhoods.get(x.neighborhood.index()))
                        .is_some_and(|n| n.municipality.0 == m)
                    {
                        *out.plant_support.entry(*place).or_default() +=
                            impact::linear(*per_unit, p.param(param), k);
                    }
                }
                MechanismDef::PlantSupport { .. } => {}
                MechanismDef::Investment { param, per_unit } => {
                    out.investment += impact::linear(*per_unit, p.param(param), k) * share;
                }
                // Finance reads these (`borrow_share`, `annual_revenue`).
                MechanismDef::Borrow { .. } | MechanismDef::Revenue { .. } => {}
                MechanismDef::Repairs { param, per_unit } => {
                    out.repairs += impact::linear(*per_unit, p.param(param), k)
                }
            }
        }
    }
    // Services saturate: each unit on a line adds less (§2.22).
    for v in out.services.iter_mut() {
        *v = content.economy.returns.service(*v);
    }
    out.flood_protection = out.flood_protection.pmin(0.9);
    out.storm_protection = out.storm_protection.pmin(0.9);
    out.wildfire_protection = out.wildfire_protection.pmin(0.9);
    for v in out.hood_protection.values_mut() {
        for x in v.iter_mut() {
            *x = x.pmin(0.9);
        }
    }
    out
}

// --- Situational policies (DEC-077 §3) ------------------------------------------------

/// Does a condition hold in town `m`'s situation (a policy's unlock, a
/// family trigger)? The one evaluator (`crate::condition`) on the whole
/// state, with no slots bound. Read-only.
pub fn situation_holds(
    state: &crate::state::State,
    content: &ContentBundle,
    c: &mandate_content::Condition,
    m: u32,
) -> bool {
    crate::condition::on_state(state, content, |v| {
        let cx = crate::condition::Ctx::town(v, state, crate::world::MunicipalityId(m));
        crate::condition::holds(&cx, c, &mut crate::condition::Args::new())
    })
}

/// Is a template on the table in town `m`? Templates without an unlock
/// always are; a situational one while any of its conditions holds; a
/// retired one never (DEC-092 §2.19, §2.20: its laws continue, no one
/// drafts it).
pub fn unlocked(
    state: &crate::state::State,
    content: &ContentBundle,
    t: &PolicyTemplate,
    m: u32,
) -> bool {
    if t.retired {
        return false;
    }
    match &t.unlock {
        None => true,
        Some(u) => triggered(state, content, u, m),
    }
}

/// Does a situation trigger hold in town `m` (any of its conditions)?
pub fn triggered(
    state: &crate::state::State,
    content: &ContentBundle,
    t: &mandate_content::SituationTrigger,
    m: u32,
) -> bool {
    t.any.iter().any(|c| situation_holds(state, content, c, m))
}

/// A draft-shaped instance of a template with the given parameters
/// (validated: unknown ones ignored, missing ones at their default, values
/// clamped and snapped to the step), for previews of cost and side effects.
pub fn probe(t: &PolicyTemplate, m: u32, params: &BTreeMap<String, f64>) -> PolicyInstance {
    let params = t
        .params
        .iter()
        .map(|p| {
            let v = params
                .get(&p.id)
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(p.default);
            let snapped = p.min + ((v.clamp(p.min, p.max) - p.min) / p.step).round() * p.step;
            (p.id.clone(), clamp(snapped, p.min, p.max))
        })
        .collect();
    PolicyInstance {
        id: PolicyInstanceId(u32::MAX),
        template: t.id.clone(),
        tier: t.tier,
        jurisdiction: m,
        sponsor: None,
        params,
        clauses: Vec::new(),
        status: PolicyStatus::Draft,
        stage: 0,
        next_stage_on: None,
        votes: Vec::new(),
        introduced_on: None,
        enacted_on: None,
        progress: 0.0,
        awareness: 0.0,
        end_reason: None,
        cause: None,
        ledger: Default::default(),
        family: None,
        estimate: None,
        claims: None,
        fit: None,
    }
}

// --- Support and voting --------------------------------------------------------------------

/// Anticipated support (−1..1) among the voters of some neighbourhoods
/// (DEC-025 anticipated channel: value alignment scaled by need and less
/// the waste seen, §2.22 [`need`]; turnout-weighted).
pub fn public_support(t: &PolicyTemplate, need: &need::Need<'_>, hoods: &[usize]) -> f64 {
    let pop = need.pop();
    let mut acc = 0.0;
    let mut w = 0.0;
    for &h in hoods {
        let Some(hp) = pop.hoods.get(h) else { continue };
        for c in &hp.cohorts {
            let weight = c.count as f64 * c.turnout as f64;
            let a = alignment(&t.signature_weights, &c.attitudes);
            acc += need.react(a, h, &c.attitudes) * weight;
            w += weight;
        }
    }
    if w > 0.0 { acc / w } else { 0.0 }
}

/// Support broken down by class (low, middle, high) for "Why?" views.
pub fn support_by_class(t: &PolicyTemplate, need: &need::Need<'_>, hoods: &[usize]) -> [f64; 3] {
    let pop = need.pop();
    let mut acc = [0.0; 3];
    let mut w = [0.0; 3];
    for &h in hoods {
        let Some(hp) = pop.hoods.get(h) else { continue };
        for (k, c) in hp.cohorts.iter().enumerate() {
            let class = crate::population::class_of(k);
            let weight = c.count as f64 * c.turnout as f64;
            let a = alignment(&t.signature_weights, &c.attitudes);
            acc[class] += need.react(a, h, &c.attitudes) * weight;
            w[class] += weight;
        }
    }
    std::array::from_fn(|i| if w[i] > 0.0 { acc[i] / w[i] } else { 0.0 })
}

/// The need of a bill or law (or a template at its defaults) in
/// jurisdiction `at`, from the state ([`need::Need::of`]).
pub fn need_in<'a>(
    state: &'a crate::state::State,
    content: &'a ContentBundle,
    t: &PolicyTemplate,
    p: Option<&PolicyInstance>,
    at: Jurisdiction,
) -> need::Need<'a> {
    need::Need::of(
        content,
        &state.world,
        &state.environment.exposure,
        &state.population,
        t,
        p,
        at,
    )
}

/// [`need_in`] from a system's reads, with its population.
pub fn need_of<'a>(
    r: &Reads<'a>,
    pop: &'a PopulationState,
    t: &PolicyTemplate,
    p: Option<&PolicyInstance>,
    at: Jurisdiction,
) -> need::Need<'a> {
    need::Need::of(r.content, r.world, &r.environment().exposure, pop, t, p, at)
}

/// Net inclination of a politician toward a policy (positive = yes).
pub struct VoteInputs<'a> {
    pub template: &'a PolicyTemplate,
    pub instance: &'a PolicyInstance,
    pub ward_support: f64,
    /// The executive's (the signer's) public lean on the bill.
    pub signer_lean: f64,
    pub sway: f64,
    pub sponsor_is_player: bool,
    /// The member's opinion of the sponsor when the sponsor is the player
    /// (−100..100; DEC-031 relationship).
    pub player_opinion: f64,
    /// The member's loyalty (DEC-031): how much party discipline weighs.
    pub loyalty: f64,
    /// The pull of the member's party on this bill: the party line's score
    /// (`politics::party_line::npc_pull`), nothing in a free vote.
    pub party_pull: f64,
    /// A publicly declared vote overrides the model (+1 yes, −1 no, 0 abstain).
    pub declared: Option<i8>,
    /// Bill-specific idiosyncrasy (keyed RNG, stable per member and bill).
    pub noise: f64,
    /// The power broker leaning on the member (M6 note 27): their pull on a
    /// bill in their interest × how far this member goes along with them
    /// (`characters::town::broker_pull`, `compliance`); 0 otherwise.
    pub broker: f64,
    /// What the member's district stands to gain (DEC-111 decision 8,
    /// [`district`]): the whole jurisdiction's for the signer and a member
    /// with no district.
    pub district: district::DistrictGain,
}

pub fn vote_lean(
    k: &LegislatureParams,
    p: &crate::politics::Politician,
    v: &VoteInputs<'_>,
) -> f64 {
    vote_parts(k, p, v).lean
}

/// A member's lean on a bill and four of the terms it sums (M6 note 29:
/// the whip's reasons say by how much): their party's discipline, their
/// ward's support as they weigh it, the broker leaning on them, and what
/// their district stands to gain (DEC-111 decision 8). The terms are 0 for
/// a member who has declared their vote.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LeanParts {
    pub lean: f64,
    pub party: f64,
    pub ward: f64,
    pub broker: f64,
    /// `legislature.district_gain` × pragmatism × the district's gain, 0
    /// inside `legislature.gain_band`.
    pub district: f64,
    /// The district's gain and the term that weighs most (the reason's
    /// facts), whether or not it is weighed.
    pub gain: district::DistrictGain,
    /// Their own view of the bill: their values as they weigh them
    /// (`own_values` × (1 − pragmatism) × alignment) and their idiosyncrasy
    /// on it (the keyed noise). Playtest 2026-12-09: members voted against
    /// their party's line for reasons the whip never named.
    pub own: f64,
    /// The attitude their values and the bill meet on most (a registry
    /// index; the reason's issue), when their values weigh at all.
    pub own_issue: Option<usize>,
    /// Lobbying on the bill so far (anyone's, the player's included) and a
    /// goal of theirs leaning on the player's bills (`VoteInputs::sway`).
    pub sway: f64,
}

pub fn vote_parts(
    k: &LegislatureParams,
    p: &crate::politics::Politician,
    v: &VoteInputs<'_>,
) -> LeanParts {
    let own = alignment(&v.template.signature_weights, &p.attitudes);
    // Earmarks name a district: the member for it gains, others' grate.
    let district = p.role.constituency();
    let earmark = v
        .instance
        .clauses
        .iter()
        .any(|c| matches!(c, Clause::Earmark { ward } if district == Some(*ward)));
    let player = if v.sponsor_is_player {
        v.player_opinion / 100.0 * k.player_opinion
    } else {
        0.0
    };
    if let Some(d) = v.declared {
        // Abstaining is not a yes.
        return LeanParts {
            lean: if d > 0 { 3.0 } else { -3.0 },
            ..LeanParts::default()
        };
    }
    // Riders: sunsets and pilots lower the stakes; others' ward projects grate.
    let mut riders = 0.0;
    for c in &v.instance.clauses {
        riders += match c {
            Clause::Sunset { .. } => k.sunset,
            Clause::Pilot { .. } => k.pilot,
            Clause::Earmark { .. } | Clause::Area { .. } => 0.0,
        };
    }
    let foreign_earmarks = v
        .instance
        .clauses
        .iter()
        .filter(|c| matches!(c, Clause::Earmark { ward } if district.is_some_and(|w| w != *ward)))
        .count() as f64;
    riders += k.foreign_earmark * foreign_earmarks;
    let discipline = v.party_pull * (1.0 + k.loyalty_discipline * (2.0 * v.loyalty - 1.0));
    // Pragmatists weigh constituents and deals; ideologues their own values.
    let prag = p.pragmatism as f64;
    let ward = k.ward_support * prag * v.ward_support;
    // Members read the estimate: what their district stands to gain by
    // their next election (DEC-111 decision 8).
    let gain = v.district.gain;
    let district = if gain.abs() >= k.gain_band {
        k.district_gain * prag * gain
    } else {
        0.0
    };
    let values = k.own_values * (1.0 - prag) * own;
    LeanParts {
        lean: values
            + ward
            + k.executive * v.signer_lean
            + v.sway
            + player
            + discipline
            + riders
            + if earmark { k.own_earmark } else { 0.0 }
            + v.noise
            + v.broker
            + district,
        party: discipline,
        ward,
        broker: v.broker,
        district,
        gain: v.district,
        own: values + v.noise,
        // The issue is named only where their values, not their quirks,
        // carry the term's way.
        own_issue: main_issue(&v.template.signature_weights, &p.attitudes)
            .filter(|_| values * (values + v.noise) > 0.0),
        sway: v.sway,
    }
}

/// The attitude where a member's values and a bill weigh most (largest
/// product of the two), if any does.
fn main_issue(signature: &[f64], attitudes: &[f32]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, (s, a)) in signature.iter().zip(attitudes).enumerate() {
        let w = (s * f64::from(*a)).abs();
        if w > 1e-9 && best.is_none_or(|(_, b)| w > b + 1e-12) {
            best = Some((i, w));
        }
    }
    best.map(|(i, _)| i)
}

/// A member's opinion of a bill's sponsor when the sponsor is the player.
fn player_opinion(
    pol: &PoliticsState,
    member: PoliticianId,
    sponsor: Option<PoliticianId>,
    sponsor_is_player: bool,
) -> f64 {
    match sponsor {
        Some(s) if sponsor_is_player => crate::characters::opinion_between(pol, member, s) as f64,
        _ => 0.0,
    }
}

/// A politician's loyalty (their character's), 0.5 if unknown.
fn loyalty(pol: &PoliticsState, p: &crate::politics::Politician) -> f64 {
    pol.characters
        .get(p.character)
        .map(|c| c.loyalty as f64)
        .unwrap_or(0.5)
}

fn noise_for(k: &LegislatureParams, seed: u64, politician: u32, policy: u32) -> f64 {
    mandate_core::rng::keyed(
        seed,
        Stream::Npc,
        &[0xB111, politician as u64, policy as u64],
    )
    .normal(0.0, k.noise_sd)
}

/// The lean of each member of a body on a bill (also whip counts), in seat
/// order. `signer` is whoever signs the bill (the executive), whose public
/// lean pulls members along (`legislature.executive`); `broker` is the power
/// broker's pull on it, if it touches their interest
/// (`characters::town::broker_pull`), which each member feels as far as
/// they go along with the broker.
#[allow(clippy::too_many_arguments)]
pub fn member_leans(
    k: &LegislatureParams,
    pl: &PartyLineParams,
    r_world: &World,
    need: &need::Need<'_>,
    pol: &PoliticsState,
    seed: u64,
    t: &PolicyTemplate,
    inst: &PolicyInstance,
    members: &[PoliticianId],
    signer: Option<PoliticianId>,
    broker: Option<crate::characters::town::BrokerPull>,
    gains: Option<&district::Gains>,
) -> Vec<(PoliticianId, f64)> {
    member_parts(
        k, pl, r_world, need, pol, seed, t, inst, members, signer, broker, gains,
    )
    .into_iter()
    .map(|(id, x)| (id, x.lean))
    .collect()
}

/// [`member_leans`] with the terms the whip names ([`LeanParts`]).
#[allow(clippy::too_many_arguments)]
pub fn member_parts(
    k: &LegislatureParams,
    pl: &PartyLineParams,
    r_world: &World,
    need: &need::Need<'_>,
    pol: &PoliticsState,
    seed: u64,
    t: &PolicyTemplate,
    inst: &PolicyInstance,
    members: &[PoliticianId],
    signer: Option<PoliticianId>,
    broker: Option<crate::characters::town::BrokerPull>,
    gains: Option<&district::Gains>,
) -> Vec<(PoliticianId, LeanParts)> {
    let all: Vec<usize> = inst.at().hoods(r_world);
    let signer_lean = signer
        .and_then(|m| pol.get(m))
        .map(|m| {
            alignment(&t.signature_weights, &m.attitudes) * k.executive_own
                + public_support(t, need, &all) * k.executive_public
        })
        .unwrap_or(0.0);
    let sponsor_is_player = inst
        .sponsor
        .and_then(|s| pol.get(s))
        .is_some_and(|s| s.is_player);
    let sponsor_party = inst.sponsor.and_then(|s| pol.get(s)).and_then(|s| s.party);
    let governing = signer.and_then(|m| pol.get(m)).and_then(|m| m.party);
    members
        .iter()
        .filter_map(|id| pol.get(*id))
        .map(|p| {
            // A member weighs their own district's support, else the
            // jurisdiction's.
            let ward_support = match p.role.constituency() {
                Some(ward) => {
                    let hoods: Vec<usize> = r_world
                        .constituencies
                        .get(ward.index())
                        .map(|c| c.neighborhoods.iter().map(|h| h.index()).collect())
                        .unwrap_or_default();
                    public_support(t, need, &hoods)
                }
                None => public_support(t, need, &all),
            };
            let lean = if inst.sponsor == Some(p.id) {
                LeanParts {
                    lean: 1.0,
                    ..LeanParts::default()
                }
            } else {
                vote_parts(
                    k,
                    p,
                    &VoteInputs {
                        template: t,
                        instance: inst,
                        ward_support,
                        signer_lean,
                        // Goals (DEC-032) lean on the player's bills like lobbying does.
                        sway: pol.sway(p.id, inst.id.0) as f64
                            + crate::characters::goals::lean_on(
                                pol,
                                p.character,
                                sponsor_is_player,
                            ),
                        sponsor_is_player,
                        player_opinion: player_opinion(pol, p.id, inst.sponsor, sponsor_is_player),
                        loyalty: loyalty(pol, p),
                        party_pull: crate::politics::party_line::npc_pull(
                            pl,
                            pol,
                            p.party,
                            sponsor_party,
                            governing,
                            &t.signature_weights,
                            crate::politics::party_line::others_share(pol, members, p.party),
                        ),
                        declared: pol.declared_votes.get(&(p.id.0, inst.id.0)).copied(),
                        noise: noise_for(k, seed, p.id.0, inst.id.0),
                        broker: broker.map(|b| b.felt(pol, p.character)).unwrap_or(0.0),
                        district: gains.map(|g| g.member(r_world, p)).unwrap_or_default(),
                    },
                )
            };
            (p.id, lean)
        })
        .collect()
}

/// The leans of the bill's legislature (the body of its jurisdiction's
/// `ordinance` procedure's first vote; DEC-098), with its executive as the
/// signer and the broker's pull (`characters::town::broker_pull`): the
/// whip count.
#[allow(clippy::too_many_arguments)]
pub fn legislature_leans(
    k: &LegislatureParams,
    pl: &PartyLineParams,
    c: &ConstitutionDef,
    r_world: &World,
    need: &need::Need<'_>,
    pol: &PoliticsState,
    seed: u64,
    t: &PolicyTemplate,
    inst: &PolicyInstance,
    broker: Option<crate::characters::town::BrokerPull>,
    gains: Option<&district::Gains>,
) -> Vec<(PoliticianId, f64)> {
    legislature_parts(k, pl, c, r_world, need, pol, seed, t, inst, broker, gains)
        .into_iter()
        .map(|(id, x)| (id, x.lean))
        .collect()
}

/// [`legislature_leans`] with the terms the whip names ([`LeanParts`]).
#[allow(clippy::too_many_arguments)]
pub fn legislature_parts(
    k: &LegislatureParams,
    pl: &PartyLineParams,
    c: &ConstitutionDef,
    r_world: &World,
    need: &need::Need<'_>,
    pol: &PoliticsState,
    seed: u64,
    t: &PolicyTemplate,
    inst: &PolicyInstance,
    broker: Option<crate::characters::town::BrokerPull>,
    gains: Option<&district::Gains>,
) -> Vec<(PoliticianId, LeanParts)> {
    let at = inst.at();
    let members = crate::politics::legislature_of(pol, c, at);
    let signer = crate::politics::executive_of(pol, c, at);
    member_parts(
        k, pl, r_world, need, pol, seed, t, inst, members, signer, broker, gains,
    )
}

/// The lean of a bill's signer (whoever holds the signing office) on it.
#[allow(clippy::too_many_arguments)]
pub fn signer_lean(
    k: &LegislatureParams,
    pl: &PartyLineParams,
    r_world: &World,
    need: &need::Need<'_>,
    pol: &PoliticsState,
    seed: u64,
    t: &PolicyTemplate,
    inst: &PolicyInstance,
    signer: Option<PoliticianId>,
    gains: Option<&district::Gains>,
) -> f64 {
    let Some(m) = signer.and_then(|m| pol.get(m)) else {
        return 0.0;
    };
    if inst.sponsor == Some(m.id) {
        return 1.0;
    }
    let all: Vec<usize> = inst.at().hoods(r_world);
    let sponsor_is_player = inst
        .sponsor
        .and_then(|s| pol.get(s))
        .is_some_and(|s| s.is_player);
    vote_lean(
        k,
        m,
        &VoteInputs {
            template: t,
            instance: inst,
            ward_support: public_support(t, need, &all),
            signer_lean: 0.0,
            sway: pol.sway(m.id, inst.id.0) as f64,
            sponsor_is_player,
            player_opinion: player_opinion(pol, m.id, inst.sponsor, sponsor_is_player),
            loyalty: loyalty(pol, m),
            party_pull: crate::politics::party_line::npc_pull(
                pl,
                pol,
                m.party,
                inst.sponsor.and_then(|s| pol.get(s)).and_then(|s| s.party),
                m.party,
                &t.signature_weights,
                // One office signs: no body for the line to be held in.
                1.0,
            ),
            declared: pol.declared_votes.get(&(m.id.0, inst.id.0)).copied(),
            noise: noise_for(k, seed, m.id.0, inst.id.0),
            // The broker leans on the body's members, not the signer.
            broker: 0.0,
            district: gains.map(|g| g.whole(m)).unwrap_or_default(),
        },
    )
}

/// The lean of the bill's jurisdiction's executive (its `ordinance`
/// procedure's signer).
#[allow(clippy::too_many_arguments)]
pub fn executive_lean(
    k: &LegislatureParams,
    pl: &PartyLineParams,
    c: &ConstitutionDef,
    r_world: &World,
    need: &need::Need<'_>,
    pol: &PoliticsState,
    seed: u64,
    t: &PolicyTemplate,
    inst: &PolicyInstance,
    gains: Option<&district::Gains>,
) -> f64 {
    let signer = crate::politics::executive_of(pol, c, inst.at());
    signer_lean(k, pl, r_world, need, pol, seed, t, inst, signer, gains)
}

/// The leans of a body's members on a bill as a vote of its procedure
/// tallies them (the vote itself reads these, and the lab audits them):
/// the procedure's signer pulls members along, the power broker leans on
/// them where the bill touches their interest (M6 note 27), and each
/// weighs what their district stands to gain ([`district::gains`]). The
/// whip count ([`legislature_parts`] with the same gains) gives the same
/// leans for the bill's first body.
pub fn body_parts(
    r: &Reads<'_>,
    policy: &PolicyState,
    inst: &PolicyInstance,
    body: &str,
) -> Vec<(PoliticianId, LeanParts)> {
    let Some(c) = r.content.constitutions.get(&r.meta.constitution) else {
        return Vec::new();
    };
    let Some(t) = resolve(r.content, policy, inst) else {
        return Vec::new();
    };
    let pol = r.politics();
    let pop = r.population();
    let at = inst.at();
    let signer = c
        .tier(inst.tier)
        .and_then(|tier| tier.procedure("ordinance"))
        .and_then(|p| {
            p.stages.iter().find_map(|s| match s {
                StageDef::Sign { office, .. } => crate::politics::holder_of(pol, office, at),
                StageDef::Vote { .. } => None,
            })
        });
    let broker = crate::characters::town::broker_pull(r.content, pol, r.world, pop, &t, inst);
    let gains = district::gains(r, policy, inst);
    let need = need_of(r, pop, &t, Some(inst), at);
    member_parts(
        &r.content.legislature,
        &r.content.politics.party_line,
        r.world,
        &need,
        pol,
        r.meta.seed,
        &t,
        inst,
        crate::politics::members_of(pol, body, at),
        signer,
        broker,
        gains.as_ref(),
    )
}

/// Probability that a lean turns into a yes vote (shown as whip-count odds).
pub fn yes_probability(k: &LegislatureParams, lean: f64) -> f64 {
    sigmoid(lean * k.vote_sharpness)
}

/// The word for a chance of a yes (`yes`, `lean_yes`, `undecided`,
/// `lean_no`, `no`): the whip count's band, and a lobbying outcome's.
pub fn lean_word(p: f64) -> &'static str {
    match p {
        x if x >= 0.85 => "yes",
        x if x >= 0.6 => "lean_yes",
        x if x > 0.4 => "undecided",
        x if x > 0.15 => "lean_no",
        _ => "no",
    }
}

/// Probability that the mayor signs a bill, given their lean.
pub fn sign_probability(k: &LegislatureParams, lean: f64) -> f64 {
    yes_probability(k, lean + k.sign_bias)
}

/// Whether `yes` of `total` passes a vote under `rule`.
pub fn passes(rule: DecisionRule, yes: u32, total: u32) -> bool {
    match rule {
        DecisionRule::Majority => yes * 2 > total,
        DecisionRule::Supermajority { num, den } => {
            yes as u64 * den as u64 >= total as u64 * num as u64
        }
        DecisionRule::Unanimity => yes == total,
    }
}

// --- Systems ---------------------------------------------------------------------------------

/// The day a stage due on `due` is held, stepping on from `today`: the
/// first day after `today`, on or after `due`, that [`procedures`] runs
/// (its cadence, weekly). End turn's note on a vote the player would miss
/// reads it, so it names only votes held before the next turn.
pub fn held_on(due: SimDate, today: SimDate) -> SimDate {
    let mut d = if due > today { due } else { today.add_days(1) };
    while !mandate_core::time::Cadence::Weekly.hits(d) {
        d = d.add_days(1);
    }
    d
}

/// Weekly: run due procedure stages (votes, signatures, overrides).
pub fn procedures(st: &mut PolicyState, r: &Reads<'_>, out: &mut Outs<'_>) {
    // Bills brought for someone (`Effect::Table`): before the week's
    // stages, so a bill tabled today starts its deliberation today.
    tabled::apply(st, r, out);
    // What each bill before a body is claimed to do (DEC-111 §4): made
    // before the week's stages, so a bill is claimed before it is voted.
    claims::table(st, r, out);
    let pol = r.politics();
    let pop = r.population();
    let seed = r.meta.seed;
    let Some(constitution) = r.content.constitutions.get(&r.meta.constitution) else {
        return;
    };
    for i in 0..st.instances.len() {
        let due = {
            let p = &st.instances[i];
            p.status == PolicyStatus::UnderConsideration
                && p.next_stage_on.is_some_and(|d| d <= r.date)
        };
        if !due {
            continue;
        }
        let inst = st.instances[i].clone();
        let Some(t) = resolve(r.content, st, &inst) else {
            continue;
        };
        let Some(tier) = constitution.tier(inst.tier) else {
            continue;
        };
        let Some(proc_def) = tier.procedure("ordinance") else {
            continue;
        };
        let Some(stage) = proc_def.stages.get(inst.stage as usize) else {
            continue;
        };
        let rng = out.rng.get(Stream::Npc);
        let k = &r.content.legislature;
        let pl = &r.content.politics.party_line;
        // Each stage reads its own body and office (DEC-098): a vote tallies
        // the stage's body, a signature asks the stage's office's holder,
        // and an override tallies the override body. The procedure's
        // signer's lean pulls members along.
        let at = inst.at();
        let first_body = proc_def.stages.iter().find_map(|s| match s {
            StageDef::Vote { body, .. } => Some(body.as_str()),
            StageDef::Sign { .. } => None,
        });
        // The power broker leans on the members when the bill touches
        // their interest (M6 note 27): a cause of the vote.
        let broker = crate::characters::town::broker_pull(r.content, pol, r.world, pop, &t, &inst);
        // What each member's district stands to gain (DEC-111 decision 8):
        // the same pure function the whip count reads; the members' leans
        // are `body_parts`, which the whip count's equal.
        let gains = district::gains(r, st, &inst);
        let leans_of = |body: Option<&str>| -> Vec<(PoliticianId, f64, f64)> {
            body.map(|b| body_parts(r, st, &inst, b))
                .unwrap_or_default()
                .into_iter()
                .map(|(id, x)| (id, x.lean, x.party))
                .collect()
        };
        // Each member's vote, drawn in seat order (one draw each, as ever,
        // so the stream stays in step whoever is absent). The player's seat
        // votes only as they declared: undeclared, they are absent, and an
        // abstention casts no ballot (owner, 2026-12-15). Also whether the
        // player sat in the body and cast none.
        let tally = |rng: &mut mandate_core::SimRng,
                     leans: &[(PoliticianId, f64, f64)]|
         -> (Ballots, bool) {
            let mut ballots = Ballots::new();
            let mut sat_out = false;
            for (id, l, pull) in leans {
                let drawn = rng.chance(yes_probability(k, *l));
                match ballot_of(pol, *id, &inst) {
                    Ballot::Drawn => ballots.push((*id, drawn, *pull)),
                    Ballot::Declared(yes) => ballots.push((*id, yes, *pull)),
                    Ballot::Absent | Ballot::Abstains => sat_out = true,
                }
            }
            (ballots, sat_out)
        };
        // The count the body's rule is taken of: its seats, or the ballots
        // cast (`BodyDef.counts`).
        let total_of = |body: Option<&str>, seats: usize, ballots: &Ballots| -> u32 {
            body.map_or(RuleBase::Seats, |b| rule_base(constitution, inst.tier, b))
                .total(seats as u32, ballots.len() as u32)
        };
        // The recap's breakdown, kept where the player is looking (or on
        // their bill) so the state stays small.
        let player = r.player.map(|p| p.politician);
        let watched = r
            .player
            .is_some_and(|p| p.focus().contains(&at) || inst.sponsor == Some(p.politician));
        let record_of = |ballots: &Ballots, sat_out: bool, ok: bool, veto: bool| -> VoteRecord {
            let yes = ballots.iter().filter(|b| b.1).count() as u32;
            let (blocs, crossed, mine) = if watched {
                breakdown(pol, ballots, player)
            } else {
                (Vec::new(), Vec::new(), None)
            };
            VoteRecord {
                stage: inst.stage,
                date: r.date,
                yes,
                no: ballots.len() as u32 - yes,
                passed: ok,
                veto,
                blocs,
                crossed,
                player: mine,
                absent: sat_out,
            }
        };
        let count = |b: &Ballots| b.iter().filter(|x| x.1).count() as u32;
        let (passed, record) = match stage {
            StageDef::Vote { body, rule } => {
                let leans = leans_of(Some(body));
                let (ballots, sat_out) = tally(rng, &leans);
                let total = total_of(Some(body), leans.len(), &ballots);
                let ok = passes(*rule, count(&ballots), total);
                (ok, record_of(&ballots, sat_out, ok, false))
            }
            StageDef::Sign {
                office,
                override_body,
                override_rule,
                unsigned,
            } => {
                let holder = crate::politics::holder_of(pol, office, at);
                let need = need_of(r, pop, &t, Some(&inst), at);
                let lean = signer_lean(
                    k,
                    pl,
                    r.world,
                    &need,
                    pol,
                    seed,
                    &t,
                    &inst,
                    holder,
                    gains.as_ref(),
                );
                // A signature is one person's: no blocs.
                let signed = |yes: bool| VoteRecord {
                    stage: inst.stage,
                    date: r.date,
                    yes: yes as u32,
                    no: (!yes) as u32,
                    passed: yes,
                    veto: !yes,
                    blocs: Vec::new(),
                    crossed: Vec::new(),
                    player: None,
                    absent: false,
                };
                // The holder's draw, always (one each, as ever, so the
                // stream stays in step whoever holds the office). The
                // player signs or vetoes only as they declared: silent by
                // the day (or abstaining), they are absent, and the bill
                // goes on by the constitution's rule for an unsigned bill
                // (owner, 2026-12-16; `StageDef::Sign::unsigned`).
                let drawn = rng.chance(sign_probability(k, lean));
                let ballot = holder.map_or(Ballot::Drawn, |h| ballot_of(pol, h, &inst));
                let signs = match ballot {
                    Ballot::Drawn => Some(drawn),
                    Ballot::Declared(yes) => Some(yes),
                    Ballot::Absent | Ballot::Abstains => None,
                };
                if signs.is_none() {
                    // Neither signed nor vetoed: no tally, no override.
                    let law = *unsigned == Unsigned::BecomesLaw;
                    (
                        law,
                        VoteRecord {
                            yes: 0,
                            no: 0,
                            passed: law,
                            veto: !law,
                            absent: true,
                            ..signed(law)
                        },
                    )
                } else if signs == Some(true) {
                    (true, signed(true))
                } else if let Some(rule) = override_rule {
                    let body = override_body.as_deref().or(first_body);
                    let leans = leans_of(body);
                    let (ballots, sat_out) = tally(rng, &leans);
                    let total = total_of(body, leans.len(), &ballots);
                    let ok = passes(*rule, count(&ballots), total);
                    (ok, record_of(&ballots, sat_out, ok, true))
                } else {
                    (false, signed(false))
                }
            }
        };
        // A signature or veto is personal: the sponsor remembers the
        // signer (DEC-031; the politics domain applies it).
        // An absent signer's bill that became law unsigned was neither.
        if let StageDef::Sign { office, .. } = stage
            && let (Some(sponsor), Some(holder)) =
                (inst.sponsor, crate::politics::holder_of(pol, office, at))
            && sponsor != holder
            && !(record.absent && record.yes + record.no == 0 && record.passed)
        {
            out.effects.push(
                crate::scheduler::Effect::Memory {
                    holder: sponsor,
                    actor: holder,
                    kind: if record.veto {
                        crate::characters::MemoryKind::VetoedMyBill
                    } else {
                        crate::characters::MemoryKind::SignedMyBill
                    },
                    subject: Some(crate::characters::Subject::Policy { id: inst.id.0 }),
                },
                // The bill (its latest event), at this stage of the procedure.
                Cause::event_or(inst.cause, Link::Caused, Cause::Process(Process::Lawmaking)),
            );
        }
        // What the bill says it will do, as it passes its last stage
        // (DEC-111): kept with the law, so the ledger can later be read
        // against it. A pure function of published state: it draws nothing.
        let enacting = passed && (inst.stage as usize + 1) >= proc_def.stages.len();
        let frozen = if enacting {
            impact::inputs(r, st, at).map(|x| impact::estimate(&x, r.content, &t, &inst).freeze())
        } else {
            None
        };
        // And how well it fits what the town needs as it passes (owner,
        // 2026-12-16): what its delivery is weighed by in its sponsor's record.
        let fit = if enacting {
            need_of(r, pop, &t, Some(&inst), at)
                .fit(&law_hoods(r.world, &inst))
                .map(|n| n as f32)
        } else {
            None
        };
        let p = &mut st.instances[i];
        let veto = record.veto;
        p.votes.push(record.clone());
        if !passed {
            p.status = PolicyStatus::Ended;
            p.end_reason = Some(if veto {
                EndReason::Vetoed
            } else {
                EndReason::Defeated
            });
            p.next_stage_on = None;
            let ev = out.events.record(
                r.date,
                EventKind::PolicyFailed {
                    policy: p.id.0,
                    municipality: p.jurisdiction,
                    vetoed: veto,
                    yes: record.yes,
                    no: record.no,
                },
                with_broker(Causes::from(Cause::Process(Process::Lawmaking)), broker)
                    .and_event(p.cause, Link::Ended),
            );
            broker_standing(r.content, out, broker, false, ev);
            continue;
        }
        p.stage += 1;
        if (p.stage as usize) < proc_def.stages.len() {
            p.next_stage_on = Some(r.date.add_days(7));
        } else {
            p.status = PolicyStatus::Enacted;
            p.next_stage_on = None;
            p.enacted_on = Some(r.date);
            p.estimate = frozen;
            p.fit = fit;
            p.awareness =
                (p.awareness + r.content.legislature.enactment_awareness as f32).pmin(1.0);
            // The tally it passed by: a signature is no tally (it records
            // 1–0), so a law signed into force carries its body's last vote
            // (playtest 2026-12-09: "passed 1–0" on a fifteen-seat council).
            let (yes, no) = passed_by(&p.votes, &proc_def.stages);
            let ev = out.events.record(
                r.date,
                EventKind::PolicyEnacted {
                    policy: p.id.0,
                    municipality: p.jurisdiction,
                    yes,
                    no,
                    overrode_veto: veto,
                },
                with_broker(Causes::from(Cause::Process(Process::Lawmaking)), broker)
                    .and_event(p.cause, Link::Continues),
            );
            p.cause = Some(ev);
            broker_standing(r.content, out, broker, true, ev);
        }
    }
}

/// The neighbourhoods a bill or law applies to: its `area` clause's, else
/// its jurisdiction's.
pub fn law_hoods(world: &World, p: &PolicyInstance) -> Vec<usize> {
    match p.area().filter(|a| !a.is_empty()) {
        Some(a) => a.iter().map(|h| h.index()).collect(),
        None => p.at().hoods(world),
    }
}

/// The tally a bill passed by: its latest vote of a body (a `vote` stage,
/// or an override of a veto), never a signature's 1–0. `(0, 0)` for a bill
/// no body voted on.
pub fn passed_by(votes: &[VoteRecord], stages: &[StageDef]) -> (u32, u32) {
    votes
        .iter()
        .rev()
        .find(|v| v.veto || matches!(stages.get(v.stage as usize), Some(StageDef::Vote { .. })))
        .map_or((0, 0), |v| (v.yes, v.no))
}

/// A bill's outcome's causes, with the broker named when they leaned on
/// its members (M6 note 27): every procedure's votes are on the way to it.
fn with_broker(causes: Causes, broker: Option<crate::characters::town::BrokerPull>) -> Causes {
    match broker {
        Some(b) => causes.and(Cause::Actor(b.broker)),
        None => causes,
    }
}

/// A bill the broker leaned on was decided: their standing rises when it
/// went their way and falls when it did not (DEC-096 §4; politics applies).
fn broker_standing(
    content: &ContentBundle,
    out: &mut Outs<'_>,
    broker: Option<crate::characters::town::BrokerPull>,
    passed: bool,
    ev: crate::events::EventId,
) {
    let Some(b) = broker else { return };
    let k = &content.characters.broker;
    // Each camp that leaned wins or loses on its own side (DEC-117).
    for (who, pull) in std::iter::once((b.broker, b.pull)).chain(b.rival) {
        let delta = if passed == (pull > 0.0) {
            k.standing_win
        } else {
            -k.standing_loss
        };
        out.effects.push(
            crate::scheduler::Effect::BrokerStanding { broker: who, delta },
            Cause::caused_by(ev),
        );
    }
}

/// One law of a kind at a time: a law passed again replaces the one in force
/// once its own money is there (until then the old one runs on). Its
/// programme and its works carry over.
fn supersede(st: &mut PolicyState, r: &Reads<'_>) {
    let fin = r.finance();
    for i in 0..st.instances.len() {
        let share = fin.funded_share(st.instances[i].id.0);
        if !st.instances[i].active() || share <= 0.0 {
            continue;
        }
        while let Some(old) = st.replaces(&st.instances[i]).map(|o| o.id) {
            let (new, o) = (&st.instances[i], &st.instances[old.index()]);
            let progress = new
                .progress
                .pmax(new.taken_over(o, fin.funded_share(old.0) / share));
            let id = new.id;
            st.instances[i].progress = progress;
            let o = &mut st.instances[old.index()];
            o.status = PolicyStatus::Ended;
            o.end_reason = Some(EndReason::Repealed);
            works::hand_over(st, r.content, old, id);
        }
    }
}

/// Monthly: implementation progress, sunsets, awareness decay, attribution.
pub fn implementation(st: &mut PolicyState, r: &Reads<'_>, out: &mut Outs<'_>) {
    supersede(st, r);
    let fin = r.finance();
    let econ = r.economy();
    // Private starts last month in towns where a zoning law is in effect
    // (all starts less public programmes'), for the homes it adds.
    let zoned: BTreeMap<u32, f64> = st
        .instances
        .iter()
        .filter(|p| p.tier == TierKey::Local && p.status == PolicyStatus::InEffect)
        .filter(|p| {
            resolve(r.content, st, p).is_some_and(|t| {
                t.mechanisms
                    .iter()
                    .any(|m| matches!(m, MechanismDef::Zoning { .. }))
            })
        })
        .map(|p| p.jurisdiction)
        .collect_set()
        .into_iter()
        .filter_map(|m| {
            let e = econ.munis.get(m as usize)?;
            let public = mods_for(st, r.content, r.world, m, &|id| fin.funded_share(id))
                .housing_units_per_year;
            Some((m, (e.housing.last_starts - public / 12.0).pmax(0.0)))
        })
        .collect();
    for i in 0..st.instances.len() {
        let m = st.instances[i].jurisdiction as usize;
        let competence = st.agencies.get(m).map(|a| a.competence).unwrap_or(0.6) as f64;
        let Some(t) = resolve(r.content, st, &st.instances[i]) else {
            continue;
        };
        let p = &mut st.instances[i];
        p.awareness = (p.awareness * (1.0 - r.content.legislature.awareness_fade) as f32).pmax(0.0);
        match p.status {
            PolicyStatus::Enacted | PolicyStatus::InEffect => {
                let funded = fin.funded_share(p.id.0);
                if funded > 0.0 {
                    p.status = PolicyStatus::InEffect;
                    let months = t.implementation_months.max(1) as f64;
                    p.progress = clamp(
                        p.progress as f64 + impact::progress_step(funded, competence, months),
                        0.0,
                        1.0,
                    ) as f32;
                }
                // Sunset clauses.
                if let (Some(on), Some(years)) = (
                    p.enacted_on,
                    p.clauses.iter().find_map(|c| {
                        if let Clause::Sunset { years } = c {
                            Some(*years)
                        } else {
                            None
                        }
                    }),
                ) && on.days_until(r.date) >= years as u32 * 365
                {
                    p.status = PolicyStatus::Ended;
                    p.end_reason = Some(EndReason::Expired);
                    out.events.record(
                        r.date,
                        EventKind::PolicyExpired {
                            policy: p.id.0,
                            municipality: p.jurisdiction,
                        },
                        // Its own sunset clause.
                        Causes::from(Cause::Process(Process::Lawmaking))
                            .and_event(p.cause, Link::Ended),
                    );
                }
                // Attribution ledger (audit fix 5): direct counts, exact, and
                // what they added, estimated with the same coefficient for
                // every template (`economy.attribution`). The same scale as
                // the mechanisms' own (`mods_for`), a family option's
                // effect factor included.
                let k = impact::scale(p, funded, t.effect_factor);
                let e = econ.munis.get(m);
                // A sector's capacity, or one industry's (DEC-110 §7).
                let capacity = |key: &str| match r.content.industry_index(key) {
                    Some(k) => e
                        .and_then(|x| x.industries.iter().find(|s| s.k as usize == k))
                        .map_or(0.0, |s| s.capacity),
                    None => r
                        .content
                        .sector_index(key)
                        .and_then(|i| e.and_then(|x| x.sectors.get(i)))
                        .map_or(0.0, |x| x.capacity),
                };
                let books = impact::Books {
                    k,
                    lag: r.content.economy.construction_lag_months.max(1) as f64,
                    demolition: r.content.economy.housing.demolition_rate,
                    net: &r.content.economy.attribution,
                    capacity: &capacity,
                    private_starts: zoned.get(&p.jurisdiction).copied(),
                    rent_market: e.map(|x| {
                        impact::rent_market(
                            &r.content.economy,
                            x.housing.vacancy,
                            econ.national.inflation,
                        )
                    }),
                    returns: &r.content.economy.returns,
                    unemployment: e.map_or(0.0, |x| x.unemployment),
                };
                // One place books a month (`impact::book`): the estimate
                // before the vote runs the same arithmetic forward.
                for mech in &t.mechanisms {
                    impact::book(&mut p.ledger, mech, &p.params, &books);
                }
                p.ledger.insert("funded_pct".into(), funded * 100.0);
            }
            // What an ended law said when it passed is kept twelve years
            // from its enactment (as the spine keeps notable events).
            PolicyStatus::Ended
                if p.estimate.is_some()
                    && p.enacted_on
                        .is_none_or(|on| on.days_until(r.date) >= impact::KEPT_YEARS * 365) =>
            {
                p.estimate = None;
            }
            _ => {}
        }
    }
    // Claims whose horizon has come, read against the month just booked.
    claims::score(st, r, out);
}

/// Homes a law started this month: counted (a programme's own) or
/// estimated (private building a rule brought on, not booked as started).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HomesStarted {
    Exact(f64),
    Estimated(f64),
}

/// A month of a housing programme in its ledger: `started` homes join the
/// pipeline (`homes_building`), which completes over the construction lag
/// (a first-order estimate of the fixed lag); `homes_added` is what the
/// completions added to the stock, net of the private starts they displace
/// (`net`) and of demolition since. `homes_started` is exact.
pub fn record_homes(
    ledger: &mut BTreeMap<String, f64>,
    started: HomesStarted,
    lag: f64,
    demolition: f64,
    net: f64,
) {
    let started = match started {
        HomesStarted::Exact(n) => {
            *ledger.entry("homes_started".into()).or_default() += n;
            n
        }
        HomesStarted::Estimated(n) => n,
    };
    let building = ledger.get("homes_building").copied().unwrap_or(0.0) + started;
    let done = building / lag.pmax(1.0);
    ledger.insert("homes_building".into(), building - done);
    let added =
        ledger.get("homes_added").copied().unwrap_or(0.0) * (1.0 - demolition / 12.0) + done * net;
    ledger.insert("homes_added".into(), added);
}

/// What a law delivers now, from its ledger (audit fix 3): jobs added
/// (the sum of its `jobs_added_*` levels) and homes added a year (its
/// pipeline completing, net); and what it pays a year per adult by class
/// (at price level 1), the share by which it raises low incomes, and how far
/// a rent cap holds rents down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delivered {
    pub jobs: f64,
    pub homes_per_year: f64,
    pub paid: [f64; 3],
    pub low_income_share: f64,
    /// The share by which a rent cap holds rents below the market's (an
    /// estimate; tenants keep it).
    pub rent_held: f64,
}

pub fn delivered(
    content: &ContentBundle,
    t: &Resolved<'_>,
    p: &PolicyInstance,
    funded: f64,
) -> Delivered {
    if p.status != PolicyStatus::InEffect {
        return Delivered::default();
    }
    delivered_at(
        content,
        t,
        p,
        &p.ledger,
        impact::scale(p, funded, t.effect_factor),
    )
}

/// [`delivered`] read off a ledger at scale `k` ([`impact::scale`]): a
/// law's own now, or a bill's projected one at a horizon (members read
/// what it will deliver by their next election, `district`).
pub fn delivered_at(
    content: &ContentBundle,
    t: &Resolved<'_>,
    p: &PolicyInstance,
    ledger: &BTreeMap<String, f64>,
    k: f64,
) -> Delivered {
    let mut d = Delivered::default();
    let net = &content.economy.attribution;
    let lag = content.economy.construction_lag_months.max(1) as f64;
    d.jobs = ledger
        .iter()
        .filter(|(k, _)| k.starts_with("jobs_added_"))
        .map(|(_, v)| *v)
        .sum();
    d.homes_per_year =
        ledger.get("homes_building").copied().unwrap_or(0.0) / lag * 12.0 * net.homes_net;
    d.rent_held = ledger.get("rent_held_pct").copied().unwrap_or(0.0) / 100.0;
    for mech in &t.mechanisms {
        match mech {
            MechanismDef::Transfer { class, param } => {
                d.paid[class_index(*class)] += impact::flat(p.param(param), k);
            }
            MechanismDef::WageFloor { param } => {
                d.low_income_share += impact::percent(p.param(param), k) * net.wage_floor_net;
            }
            _ => {}
        }
    }
    d
}

/// Short form of a sector's content key for ledger keys:
/// `sector.retail` → `retail`, `sector.fish.farm` → `fish_farm`.
pub fn sector_key(key: &str) -> String {
    key.strip_prefix("sector.").unwrap_or(key).replace('.', "_")
}

/// Ward neighbourhoods as indices.
pub fn ward_hoods(world: &World, ward: ConstituencyId) -> Vec<usize> {
    world
        .constituencies
        .get(ward.index())
        .map(|c| c.neighborhoods.iter().map(|h| h.index()).collect())
        .unwrap_or_default()
}

pub fn attitudes_of(pop: &PopulationState, hoods: &[usize]) -> Vec<f32> {
    mean_attitudes(pop, hoods)
}
