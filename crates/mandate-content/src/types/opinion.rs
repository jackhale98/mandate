//! Balance blocks for opinion dynamics and local concerns (DEC-025, DEC-078 decision 1).

use super::*;

// --- Balance parameter blocks (DEC-078 decision 1) ---------------------------
// Numbers we expect to tune live here, one block per system; structural
// constants (midpoints, unit conversions, array sizes) stay in code. Ranges
// are validated in `validate::param_ranges`. The lab overrides any of them
// with `mandate-cli sweep|bots --set <kind>.<path>=<value>`.

/// Monthly opinion dynamics (DEC-025): experienced conditions and reactions
/// to laws and bills move approval of the local government and the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpinionParams {
    /// What residents experience, in approval units (tanh scale).
    pub experience: ExperienceWeights,
    /// Weight of a bill or law's anticipated reaction per unit of awareness.
    pub policy_reaction: f64,
    /// Weight of reactions to laws in government approval, beside experience.
    pub law_reaction_weight: f64,
    /// Monthly pull of government approval toward its target.
    pub gov_approval_rate: f64,
    /// Monthly pull of approval of the player toward reactions to their bills.
    pub player_approval_rate: f64,
    /// Sharpness of reactions to the player's bills.
    pub player_reaction_scale: f64,
    /// How a neighbourhood's own conditions turn its town's indicators into
    /// its own concern levels.
    pub local_concerns: LocalConcernParams,
    /// Trust in the town hall (audit fix 7).
    pub trust: TrustParams,
    /// Need-aware reactions (M6_ENGINE_CONTRACTS §2.22): how much a
    /// group's reaction to a policy depends on how bad the worries it
    /// answers are where the group lives. Neutral when left out.
    #[serde(default)]
    pub need: NeedParams,
}

/// Need-aware reactions (§2.22, DEC-092 addendum). A cohort's reaction to a
/// policy = alignment × (`base` + `weight` × need) − waste, where need is
/// its neighbourhood's level (0..1) of the worries the policy `addresses`
/// (weighted; hazard protection also counts the neighbourhood's risk of
/// the hazard). Waste ("why spend on this?") = `waste.weight` × the
/// cohort's aversion to tax (the negative side of `waste.attitude`) × the
/// policy's yearly cost per resident ÷ `waste.per_head` ÷ (1 + need),
/// fading to nothing as need reaches `waste.below`. A policy that names no
/// worries reacts as alignment alone. Placeholders until the M6 tuning
/// pass (owner, 2026-11-25).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NeedParams {
    pub base: f64,
    pub weight: f64,
    /// Hazard protection's need: the neighbourhood's risk (its town's hazard
    /// index × its exposure, 0..1) × this, as a worry level (0..1).
    pub hazard: f64,
    pub waste: WasteParams,
    /// The words "Why?" and previews use: need below `low` is low (few see
    /// the point), above `high` pressing.
    pub low: f64,
    pub high: f64,
}

impl Default for NeedParams {
    fn default() -> Self {
        NeedParams {
            base: 1.0,
            weight: 0.0,
            hazard: 0.0,
            waste: WasteParams::default(),
            low: 0.15,
            high: 0.5,
        }
    }
}

/// The waste term of need-aware reactions ([`NeedParams`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WasteParams {
    /// The attitude whose negative side is aversion to tax.
    pub attitude: String,
    pub weight: f64,
    /// Yearly cost per resident (price level 1) that counts as one unit.
    pub per_head: f64,
    /// The need at which waste is no longer felt.
    pub below: f64,
    /// The waste (per unit of aversion) from which views say the
    /// tax-minded call it a waste.
    pub shown: f64,
}

impl Default for WasteParams {
    fn default() -> Self {
        WasteParams {
            attitude: "tax_tolerance".into(),
            weight: 0.0,
            per_head: 100.0,
            below: 0.3,
            shown: 0.05,
        }
    }
}

/// A cohort's trust in the town hall (0..1; audit fix 7) moves each month
/// `rate` of the way toward its class's `base` + `record` × (its approval
/// of local government − the nation's mean) − `scandal` × the town's
/// scandals (`concerns::scandals`, the trust worry's indicator). Turnout
/// reads it as duty (`politics.turnout.trust_duty`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TrustParams {
    pub rate: f64,
    /// By income class, low to high.
    pub base: [f64; 3],
    pub record: f64,
    pub scandal: f64,
}

/// Neighbourhood concern levels: the town's indicators are measured per
/// town; each neighbourhood feels them through its own residents, homes and
/// surroundings. A neighbourhood's indicator is the town's × a relative
/// factor, scaled so the residents' weighted mean over the town is 1 (the
/// town's own figure is unchanged). Tax burden and budget stress are felt at
/// the town's level everywhere; a recent disaster by its impact (DEC-090 D8).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LocalConcernParams {
    /// Rent by neighbourhood kind, relative (every kind > 0). A district's
    /// rent burden is its rent over its residents' incomes (the mean of
    /// rent ÷ income across its income classes).
    pub rent: NeighborhoodLean,
    /// Elasticity of a district's rent to how much faster it has grown since
    /// play began than its town (residents against their baseline).
    pub rent_growth: f64,
    /// Exposure to the region's pollution by neighbourhood kind, before
    /// workplaces and water.
    pub pollution: NeighborhoodLean,
    /// Added exposure per polluting workplace (an industrial or extraction
    /// workplace in `workplaces`) in the district.
    pub pollution_workplace: f64,
    /// Added exposure per polluting workplace in a neighbouring district.
    pub pollution_next_door: f64,
    /// Added exposure × the district's flood exposure (0..1): the low land
    /// by the river or shore takes the runoff.
    pub pollution_floodplain: f64,
    /// Place kinds (snake-case keys) that employ a sector driver's workers.
    pub workplaces: BTreeMap<String, SectorDriver>,
    /// A district's extra share of a sector's workers per workplace of that
    /// sector in it (half for one next door).
    pub workplace_affinity: f64,
    /// A district's extra share of a sector's workers by its kind.
    pub sector_kinds: Vec<SectorKindLean>,
    /// Weight of a sector's decline since play began (1 − jobs ÷ its
    /// starting jobs) beside its cyclicality in who feels the town's job
    /// losses.
    pub job_loss_decline: f64,
    /// Share of the jobs a district's sectors lost since play began, beyond
    /// the town's average, that adds to its unemployment rate (0: by income
    /// class alone).
    pub jobs_sector_tilt: f64,
    /// How the first batch of new worries (DEC-106) read their signals.
    #[serde(default)]
    pub signals: WorrySignalParams,
}

/// How the signals of the first batch of new worries (DEC-106) are read:
/// scandals and cases (trust), who feels prices (cost of living) and who
/// uses schools and clinics (schools and health care).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorrySignalParams {
    /// Days a scandal or a conviction counts after it (fading to 0).
    pub scandal_days: u32,
    /// A scandal's weight by gravity: ethics, misconduct, crime.
    pub scandal_gravity: [f64; 3],
    /// Each open case (investigation, charges, a trial waiting).
    pub case_open: f64,
    /// Each conviction within `scandal_days` (fading).
    pub case_convicted: f64,
    /// How strongly each income class (low, middle, high) feels prices
    /// against wages (the share of income that goes on essentials).
    pub cost_of_living_class: [f64; 3],
    /// Weight of a child and of a resident aged 65 and over, beside 1 for
    /// every resident, in who relies on schools and clinics.
    pub care_children: f64,
    pub care_seniors: f64,
}

impl Default for WorrySignalParams {
    fn default() -> Self {
        WorrySignalParams {
            scandal_days: 365,
            scandal_gravity: [0.5, 1.0, 1.5],
            case_open: 0.5,
            case_convicted: 1.0,
            cost_of_living_class: [1.0, 1.0, 1.0],
            care_children: 0.0,
            care_seniors: 0.0,
        }
    }
}

/// Extra share of one sector driver's workers by neighbourhood kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SectorKindLean {
    pub driver: SectorDriver,
    pub kinds: NeighborhoodLean,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExperienceWeights {
    /// Per point of local unemployment rise beyond the national rise (a year).
    pub unemployment: f64,
    /// Per point of local unemployment above the nation's, now (the
    /// benchmarked level: a closure costs until the place recovers).
    pub unemployment_gap: f64,
    /// Per point of real rent growth (a year).
    pub rent_growth: f64,
    /// Per unit of service improvement from laws in effect.
    pub services: f64,
    /// Per unit of the town's budget against the level its budget rule aims
    /// for (1 at need): baseline services that programmes crowd out and
    /// taxes fund (audit fix 3).
    pub service_budget: f64,
    /// While a disaster is recent.
    pub disaster: f64,
    /// Months a disaster stays recent.
    pub disaster_months: u16,
    /// Per unit of construction disruption.
    pub disruption: f64,
    /// What laws deliver (audit fix 3), felt by those they reach; zero
    /// without laws.
    pub delivered: DeliveredWeights,
}

/// Credit for a law's delivered results, in approval units per unit of
/// what it delivers now (its ledger's net "added" quantities and what it pays).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliveredWeights {
    /// Per unit of jobs added (a share of the town's labour force), felt by
    /// working-age residents.
    pub jobs: f64,
    /// Per unit of income paid or raised (a share of the class's income),
    /// felt by that class.
    pub income: f64,
    /// Per unit of homes added in a year (a share of the stock), felt by
    /// the low and middle classes.
    pub homes: f64,
}
