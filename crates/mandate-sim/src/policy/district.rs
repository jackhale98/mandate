//! Members read the estimate (DEC-111 decision 8, `IMPACT_ESTIMATE.md` §5):
//! a member weighs what their district stands to gain from a bill, beside
//! their values, the party line and deals.
//!
//! `gain_d` is the felt gain of the member's district: what the engine's
//! own approval model ([`crate::population`]'s experience terms) would make
//! each of its cohorts feel from the bill, read forward on the estimate's
//! projection ([`impact::project`]) to the last horizon before the member's
//! next election (the last one when they are not standing again), and
//! averaged over its likely voters (count × turnout). A member with no
//! district, and the signer, read the whole jurisdiction.
//!
//! The terms are those of approval, for what a law delivers (audit fix 3,
//! `population::Credit`): jobs added over the labour force (working ages),
//! homes added a year over the stock (low and middle classes; a programme
//! with an `area` in its own neighbourhoods), rent a cap holds down and
//! income paid or raised over each class's income, and the service gain;
//! less disruption while it builds and the grievances it runs with
//! (DEC-073). Values are left out: a member's own and their ward's are
//! terms of their own (`vote_parts`). Each cohort feels `tanh` of its sum
//! (−1..1), unslanted.
//!
//! Nothing is saved: a pure function of state and content, computed at
//! the vote and for whip counts alike, so the odds shown are the odds
//! rolled. It reads the estimate's published inputs ([`impact::inputs`]),
//! never a stream; a tier the estimate does not cover has no gains.

use super::{PolicyInstance, PolicyState, Resolved, class_index, impact};
use crate::politics::elections::{
    OFFICE_RETIRE_AGE, Outlook, SEAT_RETIRE_AGE, calendar_for, next_election_day, outlook,
};
use crate::politics::{Politician, PoliticianId, PoliticsState};
use crate::population::{AGE_BANDS, CLASSES, PopulationState, age_of, class_of};
use crate::scheduler::Reads;
use mandate_content::{ConstitutionDef, ContentBundle, MechanismDef, PostRef, SideEffectDef};
use mandate_core::SimDate;
use mandate_core::math::{PortableFloat, tanh};
use std::collections::BTreeMap;

const HORIZONS: [u32; 3] = impact::HORIZONS;

/// What a district gains or loses most by: the term of the felt gain that
/// weighs most (the reason's `outcome`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FeltBy {
    Jobs,
    Homes,
    Rent,
    Income,
    Services,
    /// Disruption while it builds.
    Works,
    /// A grievance it runs with (DEC-073).
    Burden,
}

impl FeltBy {
    pub const ALL: [FeltBy; 7] = [
        FeltBy::Jobs,
        FeltBy::Homes,
        FeltBy::Rent,
        FeltBy::Income,
        FeltBy::Services,
        FeltBy::Works,
        FeltBy::Burden,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FeltBy::Jobs => "jobs",
            FeltBy::Homes => "homes",
            FeltBy::Rent => "rent",
            FeltBy::Income => "income",
            FeltBy::Services => "services",
            FeltBy::Works => "works",
            FeltBy::Burden => "burden",
        }
    }
}

const TERMS: usize = FeltBy::ALL.len();

/// A district's felt gain at a horizon, and the term that weighs most in
/// its direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DistrictGain {
    /// −1..1, likely-voter weighted.
    pub gain: f64,
    pub by: Option<FeltBy>,
}

/// One neighbourhood's likely voters and what they feel at each horizon:
/// Σ v × felt, and Σ v × each term.
#[derive(Clone, Debug, Default, PartialEq)]
struct HoodFelt {
    voters: f64,
    felt: [f64; 3],
    terms: [[f64; TERMS]; 3],
}

/// A bill's felt gain by neighbourhood at the three horizons, and the
/// horizon each politician of its jurisdiction reads. Built per bill by
/// [`gains`]; not kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gains {
    hoods: BTreeMap<usize, HoodFelt>,
    /// The jurisdiction's neighbourhoods.
    all: Vec<usize>,
    horizon: BTreeMap<PoliticianId, usize>,
}

impl Gains {
    /// The felt gain over some neighbourhoods at a horizon (an index into
    /// [`impact::HORIZONS`]).
    pub fn over(&self, hoods: &[usize], horizon: usize) -> DistrictGain {
        let i = horizon.min(HORIZONS.len() - 1);
        let (mut v, mut f) = (0.0, 0.0);
        let mut terms = [0.0; TERMS];
        for h in hoods {
            let Some(x) = self.hoods.get(h) else { continue };
            v += x.voters;
            f += x.felt[i];
            for (t, y) in terms.iter_mut().zip(&x.terms[i]) {
                *t += y;
            }
        }
        if v <= 0.0 {
            return DistrictGain::default();
        }
        let gain = f / v;
        // The term that pulls hardest the way the district goes.
        let mut by = None;
        let mut best = 0.0;
        for (k, t) in terms.iter().enumerate() {
            let pull = t * gain.signum();
            if pull > best {
                best = pull;
                by = Some(FeltBy::ALL[k]);
            }
        }
        DistrictGain { gain, by }
    }

    /// The horizon a politician reads (the last before their next
    /// election; the last of all when they are not standing again).
    pub fn horizon_of(&self, p: PoliticianId) -> usize {
        self.horizon.get(&p).copied().unwrap_or(HORIZONS.len() - 1)
    }

    /// What a member weighs: their district's gain, or the jurisdiction's
    /// when they have none.
    pub fn member(&self, world: &crate::world::World, p: &Politician) -> DistrictGain {
        let h = self.horizon_of(p.id);
        match p.role.constituency() {
            Some(d) => self.over(&super::ward_hoods(world, d), h),
            None => self.over(&self.all, h),
        }
    }

    /// What the signer weighs: the whole jurisdiction.
    pub fn whole(&self, p: &Politician) -> DistrictGain {
        self.over(&self.all, self.horizon_of(p.id))
    }
}

/// The horizon a politician reads a bill at: the last of
/// [`impact::HORIZONS`] before their post's next election (the first when
/// that falls within a year, as the estimate's own focus does), or the
/// last when they are not standing again (term-limited, of retiring age,
/// or in a post the voters do not choose).
pub fn horizon_for(
    c: &ConstitutionDef,
    pol: &PoliticsState,
    p: &Politician,
    date: SimDate,
) -> usize {
    let last = HORIZONS.len() - 1;
    let Some(post) = p.role.post() else {
        return last;
    };
    let Some(def) = post.def(c) else {
        return last;
    };
    let retire = match def {
        PostRef::Body(_) => SEAT_RETIRE_AGE,
        PostRef::Office(_) => OFFICE_RETIRE_AGE,
    };
    if outlook(pol, p.id, date.calendar().year, def.term_limit(), retire) != Outlook::Usually {
        return last;
    }
    let Some((cal, term)) = calendar_for(c, post) else {
        return last;
    };
    let months = (date.days_until(next_election_day(cal, term, date)) as f64 / 30.44) as u32;
    HORIZONS.iter().rposition(|h| *h <= months).unwrap_or(0)
}

/// A bill's felt gains in its jurisdiction, as things stand (`inst.at()`,
/// DEC-098). `None` where the estimate covers no such tier or the
/// jurisdiction has no economy of its own (members then read nothing).
pub fn gains(r: &Reads<'_>, policy: &PolicyState, inst: &PolicyInstance) -> Option<Gains> {
    let t = super::resolve(r.content, policy, inst)?;
    let x = impact::inputs(r, policy, inst.at())?;
    let c = r.content.constitutions.get(&r.meta.constitution)?;
    let pol = r.politics();
    let at = inst.at();
    let mut g = felt(&x, r.content, &t, inst, r.population(), at.hoods(r.world));
    g.horizon = pol
        .politicians
        .iter()
        .filter(|p| p.role.post().is_some_and(|post| post.at() == at))
        .map(|p| (p.id, horizon_for(c, pol, p, r.date)))
        .collect();
    Some(g)
}

/// [`gains`] on a whole state (views, actions and NPCs' whip counts).
pub fn gains_of(
    state: &crate::state::State,
    content: &ContentBundle,
    inst: &PolicyInstance,
) -> Option<Gains> {
    gains(&Reads::of_state(state, content), &state.policy, inst)
}

/// What each neighbourhood of `all` would feel from the bill at each
/// horizon, by the approval model's experience terms (module docs).
fn felt(
    x: &impact::ImpactInputs,
    content: &ContentBundle,
    t: &Resolved<'_>,
    p: &PolicyInstance,
    pop: &PopulationState,
    all: Vec<usize>,
) -> Gains {
    let pr = impact::project(x, content, t, p);
    let op = &content.opinion;
    let xp = &op.experience;
    let w = &xp.delivered;
    let area: Option<Vec<usize>> = p
        .area()
        .filter(|a| !a.is_empty())
        .map(|a| a.iter().map(|h| h.index()).collect());
    let in_area = |h: usize| area.as_ref().is_none_or(|a| a.contains(&h));
    let local_homes = area.is_some() && !x.hood_stock.is_empty();
    // Each horizon's terms, town-wide or by neighbourhood: [age][class].
    type Terms = [[[f64; TERMS]; CLASSES]; AGE_BANDS];
    let mut town: [Terms; 3] = [[[[0.0; TERMS]; CLASSES]; AGE_BANDS]; 3];
    // Terms felt only in the bill's area (an `area` clause): payments,
    // homes built there, disruption and grievances.
    let mut local: [Terms; 3] = [[[[0.0; TERMS]; CLASSES]; AGE_BANDS]; 3];
    let mut homes_here: [f64; 3] = [0.0; 3];
    for i in 0..HORIZONS.len() {
        let d = super::delivered_at(content, t, p, &pr.ledger[i], pr.k[i]);
        let add = |terms: &mut Terms, by: FeltBy, age: Option<usize>, class: usize, v: f64| {
            for (a, row) in terms.iter_mut().enumerate() {
                if age.is_none_or(|lo| a >= lo) {
                    row[class][by as usize] += v;
                }
            }
        };
        // Jobs: one labour market, felt at working ages.
        let jobs = w.jobs * d.jobs / x.labour_force.pmax(1.0);
        for c in 0..CLASSES {
            for a in 0..AGE_BANDS - 1 {
                town[i][a][c][FeltBy::Jobs as usize] += jobs;
            }
        }
        // Homes and rent held down: the low and middle classes.
        let rent = x.rent * 12.0 * d.rent_held;
        for c in 0..2 {
            if !local_homes {
                add(
                    &mut town[i],
                    FeltBy::Homes,
                    None,
                    c,
                    w.homes * d.homes_per_year / x.stock.pmax(1.0),
                );
            }
            add(
                &mut town[i],
                FeltBy::Rent,
                None,
                c,
                w.income * rent / x.class_income[c].pmax(1.0),
            );
        }
        if local_homes {
            homes_here[i] = d.homes_per_year;
        }
        // Income paid or raised: the area's residents only, with an `area`.
        let income = if area.is_some() {
            &mut local[i]
        } else {
            &mut town[i]
        };
        for c in 0..CLASSES {
            add(
                income,
                FeltBy::Income,
                None,
                c,
                w.income * d.paid[c] * x.price_level / x.class_income[c].pmax(1.0),
            );
        }
        add(
            income,
            FeltBy::Income,
            None,
            0,
            w.income * d.low_income_share,
        );
        // The service gain, town-wide.
        let services: f64 = t
            .mechanisms
            .iter()
            .map(|m| match m {
                MechanismDef::Service {
                    param, per_unit, ..
                } => xp.services * impact::linear(*per_unit, p.param(param), pr.k[i]),
                // Money on the Infrastructure line, felt as the budget is
                // (`concerns::budget_index`).
                MechanismDef::Repairs { param, per_unit } => {
                    xp.service_budget
                        * crate::upkeep::line_share(content)
                        * impact::linear(*per_unit, p.param(param), pr.k[i])
                }
                _ => 0.0,
            })
            .sum();
        for c in 0..CLASSES {
            add(&mut town[i], FeltBy::Services, None, c, services);
        }
        // Side effects: disruption while it builds, grievances while it
        // runs (where an `area` puts them).
        let sides = if area.is_some() {
            &mut local[i]
        } else {
            &mut town[i]
        };
        for fx in &t.side_effects {
            let a = super::side_effect_amount(fx, p);
            match fx {
                SideEffectDef::Disruption { .. } => {
                    for c in 0..CLASSES {
                        add(
                            sides,
                            FeltBy::Works,
                            None,
                            c,
                            -xp.disruption * a * pr.building[i],
                        );
                    }
                }
                SideEffectDef::Grievance {
                    class,
                    min_age_band,
                    ..
                } => {
                    let lo = (*min_age_band as usize).min(AGE_BANDS - 1);
                    for c in 0..CLASSES {
                        if class.is_none_or(|k| class_index(k) == c) {
                            add(
                                sides,
                                FeltBy::Burden,
                                Some(lo),
                                c,
                                -op.law_reaction_weight * a * pr.running[i],
                            );
                        }
                    }
                }
                SideEffectDef::LabourSupply { .. } => {}
            }
        }
    }
    let mut hoods: BTreeMap<usize, HoodFelt> = BTreeMap::new();
    let n_area = area.as_ref().map_or(1, |a| a.len().max(1)) as f64;
    for &h in &all {
        let Some(cohorts) = pop.hoods.get(h).map(|x| &x.cohorts) else {
            continue;
        };
        let here = in_area(h) && area.is_some();
        let mut hf = HoodFelt::default();
        for (ci, co) in cohorts.iter().enumerate() {
            let v = co.count as f64 * co.turnout as f64;
            if v <= 0.0 {
                continue;
            }
            let (a, c) = (age_of(ci).min(AGE_BANDS - 1), class_of(ci).min(CLASSES - 1));
            hf.voters += v;
            for i in 0..HORIZONS.len() {
                let mut terms = town[i][a][c];
                if here {
                    for (t, l) in terms.iter_mut().zip(&local[i][a][c]) {
                        *t += l;
                    }
                    // Homes a programme with an `area` builds here (shared
                    // evenly), over this neighbourhood's homes.
                    if c < 2
                        && let Some(stock) = x.hood_stock.get(&(h as u32))
                    {
                        terms[FeltBy::Homes as usize] +=
                            w.homes * homes_here[i] / n_area / stock.pmax(1.0);
                    }
                }
                let sum: f64 = terms.iter().sum();
                hf.felt[i] += v * tanh(sum);
                for (k, t) in terms.iter().enumerate() {
                    hf.terms[i][k] += v * t;
                }
            }
        }
        hoods.insert(h, hf);
    }
    Gains {
        hoods,
        all,
        horizon: BTreeMap::new(),
    }
}
