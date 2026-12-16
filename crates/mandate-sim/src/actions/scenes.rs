//! Verbs whose result is a scene (EXCHANGE_SCENES §17; BEING_THERE §2):
//! `PlayerCommand::Scene`. The verb's own checks, time, health and place
//! (`places::check_at` read it by its action key), and what the verb always
//! did whatever the room makes of it: the record it adds, the neighborhood
//! heard, the campaign reached, the ask's deed. How it lands is the scene's:
//! no gaffe roll and no hostile roll here, the scene's lines carry those
//! odds (`ArcExchangeDef::slip`), and its end asks the owners for approval,
//! recognition and opinion.
//!
//! Automated players (bots, the proxy, stand-ins) keep the one-action
//! verbs (`Act { Press }`, `Act { TownHall }`).

use super::*;
use crate::arcs::exchange::verbs::{self, SceneVerb};

pub(crate) fn scene(
    state: &mut State,
    content: &ContentBundle,
    pl: &crate::player::PlayerState,
    m: u32,
    verb: &SceneVerb,
) -> Result<ActionResult, EngineError> {
    match verb {
        SceneVerb::Interview { policy, .. } => {
            if let Some(id) = policy {
                local_policy(state, *id)?;
            }
        }
        SceneVerb::TownHall {
            neighborhood,
            policy,
        } => {
            let h = state
                .world
                .neighborhoods
                .get(*neighborhood as usize)
                .ok_or_else(|| bad("no such neighborhood"))?;
            if h.municipality.0 != m {
                return Err(bad("that neighborhood is not in your town"));
            }
            if let Some(id) = policy {
                local_policy(state, *id)?;
            }
        }
        SceneVerb::Speech { neighborhood } => {
            let me = pl.politician;
            let on_trail = state.politics.elections.races.iter().any(|r| {
                r.candidates.iter().any(|c| c.politician == me) && r.hoods.contains(neighborhood)
            });
            if !on_trail {
                return Err(bad(
                    "a speech is made on the campaign trail, in a neighborhood your race covers",
                ));
            }
        }
    }
    let key = verb.key().key();
    if pl.slots_left() < content.tuning.action_cost(key).slots {
        return Err(bad("not enough time left this turn"));
    }
    // Built before anything is spent: a room nobody binds costs nothing.
    let (run, xs, aired) = verbs::prepare(state, content, verb)?;
    spend(state, content, key, false)?;
    let oratory = state
        .politics
        .get(pl.politician)
        .map_or(0.5, |x| f64::from(x.oratory));
    let gain = &content.career.record_gain;
    match verb {
        SceneVerb::Interview { policy, .. } => {
            crate::politics::add_presence(
                content,
                &mut state.politics,
                pl.politician,
                gain.press as f32,
            );
            let fx = &content.actions.press;
            bill_heard(state, *policy, fx.bill_awareness);
            campaign_contact(state, content, None, fx.contact);
            crate::asks::record_deed(
                state,
                crate::asks::Deed::Statement {
                    about: match policy {
                        Some(id) => crate::asks::StatementAbout::Bill { policy: *id },
                        None => crate::asks::StatementAbout::General,
                    },
                },
            );
        }
        SceneVerb::TownHall {
            neighborhood,
            policy,
        } => {
            crate::politics::add_presence(
                content,
                &mut state.politics,
                pl.politician,
                gain.town_hall as f32,
            );
            let fx = &content.actions.town_hall;
            bill_heard(state, *policy, fx.bill_awareness * (0.5 + oratory));
            campaign_contact(
                state,
                content,
                Some(*neighborhood),
                fx.contact_base + fx.contact_oratory * oratory,
            );
            // A meeting hears the neighborhood out (DEC-091); with a bill,
            // who supports it.
            let src = knowledge::action_source(state, "town_hall");
            knowledge::learn_hood(state, content, NeighborhoodId(*neighborhood), src.clone());
            if let Some(t) = policy
                .and_then(|id| state.policy.instances.get(id as usize))
                .map(|p| p.template.clone())
            {
                knowledge::teach_one(
                    state,
                    knowledge::Subject::PolicySupport {
                        town: MunicipalityId(m),
                        policy: knowledge::PolicyRef::Template { template: t },
                    },
                    Level::Known,
                    src,
                );
            }
            crate::asks::record_deed(
                state,
                crate::asks::Deed::TownHall {
                    hood: NeighborhoodId(*neighborhood),
                },
            );
        }
        SceneVerb::Speech { neighborhood } => {
            let fx = &content.actions.town_hall;
            campaign_contact(
                state,
                content,
                Some(*neighborhood),
                fx.contact_base + fx.contact_oratory * oratory,
            );
        }
    }
    let res = verbs::open(state, content, run, xs, aired)?;
    let date = state.calendar.date;
    let action_key = format!("action-{}", key.replace('_', "-"));
    if let Some(p) = state.player.as_mut() {
        p.log(
            date,
            &action_key,
            &res.outcome_key,
            res.args
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        );
    }
    Ok(res)
}

/// A bill talked about is a bill more people have heard of.
fn bill_heard(state: &mut State, policy: Option<u32>, by: f64) {
    if let Some(id) = policy
        && let Some(p) = state.policy.instances.get_mut(id as usize)
    {
        p.awareness = clamp(f64::from(p.awareness) + by, 0.0, 1.0) as f32;
    }
}
