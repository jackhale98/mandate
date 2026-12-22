//! Need-aware reactions (M6_ENGINE_CONTRACTS §2.22, the DEC-092 addendum):
//! a group's reaction to a policy scales with how bad the worries it
//! answers are where the group lives, and a policy aimed at a need its
//! neighbourhood does not have reads as waste to those who mind the tax.
//!
//! A cohort's reaction = alignment × (`need.base` + `need.weight` × need) +
//! support × need − waste, clamped to −1..1, where need (0..1) is its
//! neighbourhood's level of the concerns the policy `addresses` (weighted; for hazard
//! protection, at least the neighbourhood's risk of the hazard: its
//! exposure × `need.hazard`). Waste = `waste.weight` × aversion to tax ×
//! yearly cost per resident ÷ `waste.per_head` ÷ (1 + need), fading to
//! nothing as need reaches `waste.below`. Support is the template's
//! `need_support` (DEC-092, amended 2026-12-16: need adds support of its
//! own, whatever the group's values; 0 by default, so need only scales
//! alignment). A policy that names no worries (an administrative one)
//! reacts as alignment alone.
//!
//! Every reader of a policy's anticipated support (`public_support`, the
//! votes, the monthly law reactions, previews and "Why?") goes through
//! [`Need`], so what is shown is what is rolled. Pure: reads the state it
//! is given, draws nothing.

use super::{PolicyInstance, annual_cost, cost_residents, probe};
use crate::environment::HoodExposure;
use crate::population::PopulationState;
use crate::world::{Jurisdiction, World};
use mandate_content::{
    ConcernDef, ContentBundle, HazardKey, MechanismDef, NeedParams, PolicyTemplate,
};
use mandate_core::math::{PortableFloat, clamp};
use std::collections::BTreeMap;

/// The narrowest spread of worries [`Need::fit`] divides by (a town whose
/// worries are all alike reads its laws' fit on this span, not on noise).
const FIT_SPAN: f64 = 0.05;

/// A policy's need, as each neighbourhood feels it, and what it costs a
/// resident: what turns value alignment into a reaction.
#[derive(Clone, Debug)]
pub struct Need<'a> {
    pub params: &'a NeedParams,
    pop: &'a PopulationState,
    /// Concern-registry indices and normalised weights (the template's
    /// `address_weights`).
    addresses: Vec<(usize, f64)>,
    /// Hazards the policy protects against (bound ones only).
    hazards: Vec<HazardKey>,
    exposure: &'a [HoodExposure],
    /// Yearly cost per resident of the jurisdiction, at price level 1.
    pub per_head: f64,
    /// What need adds of its own per unit (the template's `need_support`).
    pub support: f64,
    /// The concern registry: [`Need::fit`] reads a law's need among the
    /// worries some policy answers (empty: among every worry).
    concerns: &'a [ConcernDef],
    /// The attitude whose negative side is aversion to tax.
    tax: Option<usize>,
}

impl<'a> Need<'a> {
    /// The need of a bill or law `p` (or, without one, of the template at
    /// its defaults) for jurisdiction `at`.
    #[allow(clippy::too_many_arguments)]
    pub fn of(
        content: &'a ContentBundle,
        world: &World,
        exposure: &'a [HoodExposure],
        pop: &'a PopulationState,
        t: &PolicyTemplate,
        p: Option<&PolicyInstance>,
        at: Jurisdiction,
    ) -> Need<'a> {
        let residents: f64 = at
            .hoods(world)
            .into_iter()
            .map(|h| pop.hood_total(h) as f64)
            .sum();
        let probed;
        let inst = match p {
            Some(p) => p,
            None => {
                probed = probe(t, at.municipality().map_or(0, |m| m.0), &BTreeMap::new());
                &probed
            }
        };
        let payers = cost_residents(world, pop, inst, residents);
        let cost = annual_cost(t, inst, payers, 1.0, &|_| 0.0);
        let params = &content.opinion.need;
        Need {
            params,
            pop,
            addresses: t.address_weights.clone(),
            hazards: hazards_of(t),
            exposure,
            per_head: if residents > 0.0 {
                cost / residents
            } else {
                0.0
            },
            support: t.need_support,
            concerns: &content.concerns,
            tax: content.attitude_index(&params.waste.attitude),
        }
    }

    /// No need term: reactions are value alignment alone (tests, and
    /// readers with no policy to weigh).
    pub fn blind(params: &'a NeedParams, pop: &'a PopulationState) -> Need<'a> {
        Need {
            params,
            pop,
            addresses: Vec::new(),
            hazards: Vec::new(),
            exposure: &[],
            per_head: 0.0,
            support: 0.0,
            concerns: &[],
            tax: None,
        }
    }

    /// The population it reads.
    pub fn pop(&self) -> &'a PopulationState {
        self.pop
    }

    /// Whether the policy names any worry (else it is need-blind).
    pub fn applies(&self) -> bool {
        !self.addresses.is_empty() || !self.hazards.is_empty()
    }

    /// The neighbourhood's level (0..1) of the worries the policy
    /// answers; `None` for a policy that names none.
    pub fn level(&self, hood: usize) -> Option<f64> {
        if !self.applies() {
            return None;
        }
        let levels = self.pop.hood_concerns.get(hood).map(|c| &c.levels);
        let mut need = 0.0;
        for (i, w) in &self.addresses {
            let l = levels.and_then(|v| v.get(*i)).copied().unwrap_or(0.0);
            need += w * f64::from(l);
        }
        // Hazard protection is needed where the hazard is a risk, before
        // any disaster raises the worry.
        let risk = self.risk(hood);
        Some(clamp(need.pmax(risk), 0.0, 1.0))
    }

    /// The need a law answers where it applies (0..1; owner, 2026-12-16):
    /// its worries' level in each of `hoods`, weighted by residents. `None`
    /// for a policy that names no worry.
    pub fn answered(&self, hoods: &[usize]) -> Option<f64> {
        if !self.applies() {
            return None;
        }
        let (mut acc, mut w) = (0.0, 0.0);
        for &h in hoods {
            let n = self.pop.hood_total(h) as f64;
            acc += n * self.level(h).unwrap_or(0.0);
            w += n;
        }
        Some(if w > 0.0 { acc / w } else { 0.0 })
    }

    /// How well a law fits what `hoods` need (0..1; owner, 2026-12-16):
    /// where the need it answers ([`Need::answered`]) stands among their
    /// worries, each weighted by residents, from the least felt (0) to the
    /// most pressing (1). A law on the town's top worry fits it fully; one
    /// on a worry nobody there has, not at all. `None` for a policy that
    /// names no worry. Only worries some policy answers are ranked (tuning
    /// pass, 2026-12-17): a worry no law can answer (trust) would
    /// otherwise sit at the top of every town and hold every law's fit
    /// near the middle.
    pub fn fit(&self, hoods: &[usize]) -> Option<f64> {
        let answered = self.answered(hoods)?;
        let mut levels: Vec<f64> = Vec::new();
        let mut w = 0.0;
        for &h in hoods {
            let n = self.pop.hood_total(h) as f64;
            let Some(c) = self.pop.hood_concerns.get(h) else {
                continue;
            };
            if levels.len() < c.levels.len() {
                levels.resize(c.levels.len(), 0.0);
            }
            for (acc, l) in levels.iter_mut().zip(&c.levels) {
                *acc += n * f64::from(*l);
            }
            w += n;
        }
        let ranked = |i: usize| self.concerns.get(i).is_none_or(|c| c.answered);
        let levels: Vec<f64> = levels
            .into_iter()
            .enumerate()
            .filter(|(i, _)| ranked(*i))
            .map(|(_, l)| l)
            .collect();
        if w <= 0.0 || levels.is_empty() {
            return Some(0.0);
        }
        let low = levels.iter().fold(f64::INFINITY, |a, b| a.pmin(*b)) / w;
        let top = levels.iter().fold(0.0, |a: f64, b| a.pmax(*b)) / w;
        Some(clamp(
            (answered - low) / (top - low).pmax(FIT_SPAN),
            0.0,
            1.0,
        ))
    }

    /// The neighbourhood's risk of the hazards the policy protects
    /// against, as a worry level (0..1; 0 for other policies).
    pub fn risk(&self, hood: usize) -> f64 {
        let Some(e) = self.exposure.get(hood) else {
            return 0.0;
        };
        self.hazards
            .iter()
            .map(|h| {
                let pm = match h {
                    HazardKey::Flood => e.flood,
                    HazardKey::Storm => e.storm,
                    HazardKey::Wildfire => e.wildfire,
                    HazardKey::Subsidence => 0,
                };
                clamp(f64::from(pm) / 1000.0 * self.params.hazard, 0.0, 1.0)
            })
            .fold(0.0, |a: f64, b| a.pmax(b))
    }

    /// What alignment is multiplied by in a neighbourhood (1 for a policy
    /// that names no worry).
    pub fn factor(&self, hood: usize) -> f64 {
        match self.level(hood) {
            Some(n) => self.params.base + self.params.weight * n,
            None => 1.0,
        }
    }

    /// The support need adds of its own in a neighbourhood (reaction
    /// units, whatever the group's values): `support` × its need; 0 for a
    /// policy that names no worry.
    pub fn support_unit(&self, hood: usize) -> f64 {
        self.level(hood).map_or(0.0, |n| self.support * n)
    }

    /// The waste a neighbourhood sees in the policy per unit of aversion
    /// to tax ("why spend on this?"): 0 where it is needed, or where the
    /// policy names no worry.
    pub fn waste_unit(&self, hood: usize) -> f64 {
        let Some(n) = self.level(hood) else {
            return 0.0;
        };
        let w = &self.params.waste;
        if w.weight <= 0.0 || w.per_head <= 0.0 || self.per_head <= 0.0 {
            return 0.0;
        }
        let fade = if w.below > 0.0 {
            clamp(1.0 - n / w.below, 0.0, 1.0)
        } else {
            0.0
        };
        w.weight * self.per_head / w.per_head / (1.0 + n) * fade
    }

    /// A cohort's aversion to tax (0..1): the negative side of the waste
    /// attitude.
    pub fn aversion(&self, attitudes: &[f32]) -> f64 {
        self.tax
            .and_then(|i| attitudes.get(i))
            .map_or(0.0, |a| (-f64::from(*a)).pmax(0.0))
    }

    /// A cohort's reaction (−1..1) to the policy in its neighbourhood,
    /// from its value alignment.
    pub fn react(&self, alignment: f64, hood: usize, attitudes: &[f32]) -> f64 {
        if !self.applies() {
            return alignment;
        }
        clamp(
            alignment * self.factor(hood) + self.support_unit(hood)
                - self.waste_unit(hood) * self.aversion(attitudes),
            -1.0,
            1.0,
        )
    }

    /// The need over some neighbourhoods, for views: residents' mean level,
    /// the worry that weighs most there, the residents' mean waste per unit
    /// of aversion, and the share of the level that is hazard risk. `None`
    /// for a policy that names no worry.
    pub fn summary(&self, hoods: &[usize]) -> Option<NeedSummary> {
        if !self.applies() {
            return None;
        }
        let (mut level, mut waste, mut risk, mut w) = (0.0, 0.0, 0.0, 0.0);
        let mut by_concern = vec![0.0; self.addresses.len()];
        for &h in hoods {
            let n = self.pop.hood_total(h) as f64;
            if n <= 0.0 {
                continue;
            }
            level += n * self.level(h).unwrap_or(0.0);
            waste += n * self.waste_unit(h);
            risk += n * self.risk(h);
            let levels = self.pop.hood_concerns.get(h).map(|c| &c.levels);
            for (k, (i, wt)) in self.addresses.iter().enumerate() {
                let l = levels.and_then(|v| v.get(*i)).copied().unwrap_or(0.0);
                by_concern[k] += n * wt * f64::from(l);
            }
            w += n;
        }
        if w <= 0.0 {
            return None;
        }
        let mut top: Option<(usize, f64)> = None;
        for (k, v) in by_concern.iter().enumerate() {
            if top.is_none_or(|(_, b)| *v > b + 1e-12) {
                top = Some((self.addresses[k].0, *v));
            }
        }
        let level = level / w;
        Some(NeedSummary {
            level,
            factor: self.params.base + self.params.weight * level,
            waste: waste / w,
            concern: top.map(|(i, _)| i),
            hazard: risk / w + 1e-12 >= level && !self.hazards.is_empty(),
            band: band(self.params, level),
        })
    }
}

/// The need of a policy over some neighbourhoods, for previews and "Why?".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NeedSummary {
    /// Residents' mean level (0..1) of the worries it answers.
    pub level: f64,
    /// What alignment is multiplied by at that level.
    pub factor: f64,
    /// Residents' mean waste per unit of aversion to tax.
    pub waste: f64,
    /// The concern (registry index) that weighs most there.
    pub concern: Option<usize>,
    /// The need is the hazard's risk more than any worry.
    pub hazard: bool,
    /// `low` | `some` | `pressing` (`need.low`, `need.high`).
    pub band: &'static str,
}

/// The word for a need level.
pub fn band(p: &NeedParams, level: f64) -> &'static str {
    if level < p.low {
        "low"
    } else if level >= p.high {
        "pressing"
    } else {
        "some"
    }
}

/// The hazards a template's protection names (bound ones only).
fn hazards_of(t: &PolicyTemplate) -> Vec<HazardKey> {
    let mut v = Vec::new();
    for m in &t.mechanisms {
        if let MechanismDef::HazardProtection { hazard, .. } = m
            && let Some(h) = hazard.key()
            && !v.contains(&h)
        {
            v.push(h);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::concerns::HoodConcerns;

    fn params() -> NeedParams {
        NeedParams {
            base: 0.4,
            weight: 1.8,
            hazard: 1.5,
            waste: mandate_content::WasteParams {
                attitude: "tax_tolerance".into(),
                weight: 0.25,
                per_head: 150.0,
                below: 0.3,
                shown: 0.05,
            },
            low: 0.15,
            high: 0.5,
        }
    }

    fn need<'a>(p: &'a NeedParams, pop: &'a PopulationState, per_head: f64) -> Need<'a> {
        Need {
            params: p,
            pop,
            addresses: vec![(0, 1.0)],
            hazards: Vec::new(),
            exposure: &[],
            per_head,
            support: 0.0,
            concerns: &[],
            tax: Some(0),
        }
    }

    fn pop(levels: &[f32]) -> PopulationState {
        PopulationState {
            hood_concerns: levels
                .iter()
                .map(|l| HoodConcerns { levels: vec![*l] })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn the_same_values_react_more_where_the_need_is() {
        let p = params();
        let pop = pop(&[0.05, 0.7]);
        let n = need(&p, &pop, 0.0);
        let low = n.react(0.4, 0, &[0.0]);
        let high = n.react(0.4, 1, &[0.0]);
        assert!(high > 2.0 * low, "{low} {high}");
        assert!((n.factor(0) - 0.49).abs() < 1e-6);
    }

    #[test]
    fn waste_falls_on_the_tax_averse_where_the_need_is_low() {
        let p = params();
        let pop = pop(&[0.0, 0.6]);
        let n = need(&p, &pop, 300.0);
        // Averse (tax tolerance −0.8) against indifferent, in the town with
        // no need: the averse lose.
        let averse = n.react(0.2, 0, &[-0.8]);
        let neutral = n.react(0.2, 0, &[0.0]);
        assert!(averse < neutral - 0.3, "{averse} {neutral}");
        // Where the need is pressing, no one sees waste.
        assert_eq!(n.waste_unit(1), 0.0);
        assert_eq!(n.react(0.2, 1, &[-0.8]), n.react(0.2, 1, &[0.0]));
    }

    /// Need adds support of its own (DEC-092, amended 2026-12-16): a law
    /// the values dislike a little still wins more where it is needed
    /// than where it is not, which scaling alignment alone cannot do.
    #[test]
    fn need_adds_support_of_its_own() {
        let p = params();
        let pop = pop(&[0.1, 0.7]);
        let scaled = need(&p, &pop, 0.0);
        let (low, high) = (
            scaled.react(-0.13, 0, &[0.0]),
            scaled.react(-0.13, 1, &[0.0]),
        );
        assert!(high < low, "scaled alone, the dislike grows with need");
        let n = Need {
            support: 0.5,
            ..need(&p, &pop, 0.0)
        };
        let (low2, high2) = (n.react(-0.13, 0, &[0.0]), n.react(-0.13, 1, &[0.0]));
        assert!(high2 > low2, "{low2} {high2}");
        assert!((n.support_unit(1) - 0.35).abs() < 1e-6);
        assert!((high2 - high - 0.35).abs() < 1e-6);
        // A policy that names no worry gains nothing.
        let blind = Need::blind(&p, &pop);
        assert_eq!(blind.support_unit(1), 0.0);
    }

    #[test]
    fn a_policy_that_names_no_worry_is_alignment_alone() {
        let p = params();
        let pop = pop(&[0.9]);
        let n = Need::blind(&p, &pop);
        assert!(!n.applies());
        assert_eq!(n.react(0.37, 0, &[-1.0]), 0.37);
        assert!(n.summary(&[0]).is_none());
    }

    #[test]
    fn protection_is_needed_where_the_hazard_is() {
        let p = params();
        let pop = pop(&[0.0, 0.0]);
        let exposure = [
            HoodExposure::default(),
            HoodExposure {
                flood: 400,
                ..Default::default()
            },
        ];
        let n = Need {
            hazards: vec![HazardKey::Flood],
            exposure: &exposure,
            ..need(&p, &pop, 0.0)
        };
        assert_eq!(n.level(0), Some(0.0));
        assert!((n.level(1).unwrap_or(0.0) - 0.6).abs() < 1e-9);
    }

    /// A law's fit ranks the worries some policy answers (tuning pass,
    /// 2026-12-17): a worry no law can answer, however pressing, does not
    /// hold the best law's fit down.
    #[test]
    fn fit_ranks_only_the_worries_a_law_can_answer() {
        let src = mandate_content::bundle::read_dir_sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let content = mandate_content::load(&src)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .0;
        let at = |id: &str| {
            content
                .concerns
                .iter()
                .position(|c| c.id == id)
                .unwrap_or_else(|| panic!("{id}"))
        };
        // Trust is the worry still without a law (2026-12-22: street
        // repairs answer upkeep, which stood here).
        let (jobs, trust, housing, upkeep) = (
            at("concern.jobs"),
            at("concern.trust"),
            at("concern.housing"),
            at("concern.upkeep"),
        );
        assert!(content.concerns[jobs].answered && content.concerns[housing].answered);
        assert!(content.concerns[upkeep].answered, "street repairs do");
        assert!(!content.concerns[trust].answered, "no policy answers trust");
        // One district: trust the top worry (0.9), jobs next (0.6),
        // housing least (0.1); every other worry at 0.3.
        let mut levels = vec![0.3_f32; content.concerns.len()];
        levels[trust] = 0.9;
        levels[jobs] = 0.6;
        levels[housing] = 0.1;
        let pop = PopulationState {
            hoods: vec![crate::population::HoodPop {
                children: 100,
                children_by_community: Vec::new(),
                cohorts: Vec::new(),
                baseline_population: 100,
            }],
            hood_concerns: vec![HoodConcerns { levels }],
            ..Default::default()
        };
        let p = params();
        let law = Need {
            addresses: vec![(jobs, 1.0)],
            concerns: &content.concerns,
            ..need(&p, &pop, 0.0)
        };
        // Jobs is the top worry a law can answer: it fits fully.
        assert!((law.fit(&[0]).unwrap_or(0.0) - 1.0).abs() < 1e-6);
        // Ranked among every worry it sat between housing and trust.
        let every = Need {
            addresses: vec![(jobs, 1.0)],
            ..need(&p, &pop, 0.0)
        };
        assert!((every.fit(&[0]).unwrap_or(0.0) - 0.625).abs() < 1e-6);
    }
}
