//! A record weighted by delivery (owner, 2026-12-16, decision 3: "the
//! record of work counts what the player's laws delivered, so knowing the
//! town pays at the ballot box"; `career.delivery`).
//!
//! Each month each law its sponsor has in effect adds `per_month` ×
//! delivery to their record, where delivery (0..1) = how far the law runs
//! ([`super::impact::scale`]: progress, funding, pilot size and a family
//! option's effect) × how well it fit what the town needed as it passed
//! ([`super::PolicyInstance::fit`], [`super::need::Need::fit`]: where the
//! need it answers stood among the worries where it applies, from the
//! least felt to the most pressing; a law that names no worry counts
//! `blind_fit`). A law aimed at what the town needs most and carried
//! through counts most; one passed regardless of need, or left unfunded,
//! little.
//!
//! Pure: reads the state it is given, draws nothing. The politics domain
//! applies it monthly (`politics::elections::monthly`) and the views show
//! the same figures, law by law.

use super::{PolicyInstance, PolicyInstanceId, PolicyState, PolicyStatus, resolve};
use crate::environment::HoodExposure;
use crate::finance::FinanceState;
use crate::politics::PoliticianId;
use crate::population::PopulationState;
use crate::world::World;
use mandate_content::ContentBundle;
use mandate_core::math::{PortableFloat, clamp};

/// One law's month in its sponsor's record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LawDelivery {
    pub policy: PolicyInstanceId,
    /// How far it runs (0..1).
    pub running: f64,
    /// How well it fit what the town needed (0..1), or `blind_fit`.
    pub fit: f64,
    /// It names no worry (its fit is `blind_fit`).
    pub blind: bool,
    /// Record it adds a month (0..1 scale).
    pub gain: f64,
}

/// What the state's parts a delivery reads.
pub struct Books<'a> {
    pub content: &'a ContentBundle,
    pub world: &'a World,
    pub exposure: &'a [HoodExposure],
    pub pop: &'a PopulationState,
    pub policy: &'a PolicyState,
    pub finance: &'a FinanceState,
}

impl<'a> Books<'a> {
    pub fn of(state: &'a crate::State, content: &'a ContentBundle) -> Self {
        Books {
            content,
            world: &state.world,
            exposure: &state.environment.exposure,
            pop: &state.population,
            policy: &state.policy,
            finance: &state.finance,
        }
    }

    /// One law's delivery, if it is in effect.
    pub fn law(&self, p: &PolicyInstance) -> Option<LawDelivery> {
        if p.status != PolicyStatus::InEffect {
            return None;
        }
        let t = resolve(self.content, self.policy, p)?;
        let d = &self.content.career.delivery;
        let running = clamp(
            super::impact::scale(p, self.finance.funded_share(p.id.0), t.effect_factor),
            0.0,
            1.0,
        );
        // As it passed; a law from before the fit was kept reads it now.
        let fit = match p.fit {
            Some(n) => Some(f64::from(n)),
            None => super::need::Need::of(
                self.content,
                self.world,
                self.exposure,
                self.pop,
                &t,
                Some(p),
                p.at(),
            )
            .fit(&super::law_hoods(self.world, p)),
        };
        let blind = fit.is_none();
        let fit = clamp(fit.unwrap_or(d.blind_fit), 0.0, 1.0);
        Some(LawDelivery {
            policy: p.id,
            running,
            fit,
            blind,
            gain: (d.per_month * running * fit).pmax(0.0),
        })
    }

    /// The laws `sponsor` has in effect, each with its month's delivery,
    /// oldest first.
    pub fn sponsor(&self, sponsor: PoliticianId) -> Vec<LawDelivery> {
        self.policy
            .instances
            .iter()
            .filter(|p| p.sponsor == Some(sponsor))
            .filter_map(|p| self.law(p))
            .collect()
    }
}
