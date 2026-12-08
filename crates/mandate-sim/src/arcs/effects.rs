//! An arc's effects as effect requests (OVERVIEW §4.3, STAGED_ARCS §4.3).
//! The arcs domain writes nothing but its own state: what a beat, a stage
//! or an exit changes elsewhere is a request the owning system applies
//! (`Opinion`, `Favour`, `Record`: characters and politics; `Approval`,
//! `Displacement`: population; `PlayerTrack`: the player; `Recovery`: the
//! environment; `Budget`: finance), each with its cause. Only the run's
//! heat is changed here.
//!
//! The beats a player takes with a command (a visit, a reply) run outside
//! the scheduler and apply the same requests at once through the owners'
//! own functions ([`apply_now`]), as the asks' commands do.

use super::ArcRun;
use crate::narrative::cast::View;
use crate::scheduler::{Effect, Outs, Request};
use crate::spine::Cause;
use crate::world::{Area, NeighborhoodId};
use mandate_content::ContentBundle;
use mandate_content::arcs::{ArcEffect, DisplacedOf, GatedEffect};

/// What a list of effects asks for: requests to other domains, and a
/// change to the run's own heat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub requests: Vec<Effect>,
    pub heat: f32,
}

/// The effects whose gates hold now, as requests. A role the run could
/// not cast (an optional one) is skipped, as is anything about the player
/// when there is none.
pub fn resolve(v: &View<'_>, run: &ArcRun, effects: &[GatedEffect]) -> Asked {
    let mut out = Asked::default();
    if effects.is_empty() {
        return out;
    }
    let r = v.r;
    let people = run.narrative_cast();
    let me = v.me();
    for g in effects {
        if !super::step::holds(v, run, &people, &g.when) {
            continue;
        }
        if !g.unless.is_empty() && super::step::holds(v, run, &people, &g.unless) {
            continue;
        }
        match &g.effect {
            ArcEffect::Opinion {
                role,
                delta,
                memory,
                toward,
            } => {
                // Toward another cast person (never themselves), else the
                // player.
                let toward = match toward {
                    Some(t) => run.person(t).filter(|t| Some(*t) != run.person(role)),
                    None => me,
                };
                if let (Some(holder), Some(toward)) = (run.person(role), toward) {
                    out.requests.push(Effect::Opinion {
                        holder,
                        toward,
                        delta: *delta,
                        memory: memory
                            .as_deref()
                            .and_then(crate::asks::effects::memory_kind),
                    });
                }
            }
            ArcEffect::Approval {
                area,
                delta,
                classes,
            } => {
                if let Some(scope) = run.area(area) {
                    out.requests.push(Effect::Approval {
                        scope,
                        delta: *delta,
                        classes: classes.clone(),
                        communities: Vec::new(),
                    });
                }
            }
            ArcEffect::Favour {
                role,
                owed_to_player,
            } => {
                if let (Some(holder), Some(toward)) = (run.person(role), me) {
                    out.requests.push(Effect::Favour {
                        holder,
                        toward,
                        owed_to_player: *owed_to_player,
                    });
                }
            }
            ArcEffect::Record { delta } => {
                if let Some(pl) = v.player() {
                    out.requests.push(Effect::Record {
                        politician: pl.politician,
                        delta: *delta,
                    });
                }
            }
            ArcEffect::Standing { delta } => {
                if v.player().is_some() {
                    out.requests.push(Effect::PlayerTrack {
                        standing: *delta as f32,
                        viability: 0.0,
                        money: 0.0,
                        legal_floor: None,
                    });
                }
            }
            ArcEffect::Recovery {
                area,
                repair,
                months,
            } => {
                for h in run.area(area).map(|a| a.hoods(r.world)).unwrap_or_default() {
                    out.requests.push(Effect::Recovery {
                        neighborhood: h as u32,
                        factor: *repair,
                        months: *months,
                    });
                }
            }
            ArcEffect::Displacement {
                area,
                of: DisplacedOf::StillAway,
            } => {
                let Some(a) = run.area(area) else { continue };
                out.requests.extend(still_away(v, a));
            }
            ArcEffect::Budget { factor, category } => out.requests.push(Effect::Budget {
                at: run.at,
                category: category.map(crate::policy::category_index),
                factor: *factor,
            }),
            ArcEffect::Treasury { act } => out.requests.push(Effect::Treasury {
                at: run.at,
                change: crate::finance::TreasuryChange::Act { act: *act },
            }),
            ArcEffect::Heat { delta } => out.heat += *delta,
            // A cast person, or the worries of a cast area (each of its
            // neighbourhoods): what a beat teaches.
            ArcEffect::Learn { role, level } => {
                use crate::player::knowledge::{Source, Subject};
                if v.player().is_none() {
                    continue;
                }
                let source = Source::Action {
                    action: "arc".into(),
                    place: None,
                };
                match run.actor(role) {
                    Some(super::ArcActor::Person { id }) => out.requests.push(Effect::Learn {
                        subject: Subject::Person { person: id },
                        level: *level,
                        source,
                    }),
                    Some(super::ArcActor::Area { area }) => {
                        for h in area.hoods(r.world) {
                            out.requests.push(Effect::Learn {
                                subject: Subject::HoodConcerns {
                                    hood: NeighborhoodId(h as u32),
                                },
                                level: *level,
                                source: source.clone(),
                            });
                        }
                    }
                    _ => {}
                }
            }
            // The schemer's plans (E4): the scheme's ledger subject at the
            // run's jurisdiction.
            ArcEffect::LearnPlans { level } => {
                if v.player().is_none() {
                    continue;
                }
                let subject = v
                    .content()
                    .arc(&run.template)
                    .and_then(|d| super::scheme::plans_subject(d, run.at));
                if let Some(subject) = subject {
                    out.requests.push(Effect::Learn {
                        subject,
                        level: *level,
                        source: crate::player::knowledge::Source::Action {
                            action: "arc".into(),
                            place: None,
                        },
                    });
                }
            }
            // The plant at a place role: relief on its margin (the economy
            // applies it monthly, and its own rule decides the review).
            ArcEffect::PlantRelief {
                place,
                relief,
                months,
            } => {
                if let Some(super::ArcActor::Place { id }) = run.actor(place)
                    && let Some(p) = crate::economy::plants::at_place(r.economy(), id)
                    && p.is_open()
                {
                    out.requests.push(Effect::PlantRelief {
                        plant: p.id.0,
                        relief: *relief,
                        months: *months,
                    });
                }
            }
            ArcEffect::Repay { role } => {
                if let (Some(creditor), Some(debtor)) = (run.person(role), me) {
                    out.requests.push(Effect::Repay { debtor, creditor });
                }
            }
            // A measure of the role's own before the body (the policy
            // domain picks it from their values and the player's costs).
            ArcEffect::Table { role } => {
                if let Some(person) = run.person(role) {
                    out.requests.push(Effect::Table { person, at: run.at });
                }
            }
            // The creditor names the bill: the one `bill_costs` (with
            // `taken_up`) finds, so the call is on the bill the edge read.
            ArcEffect::CallIn { role } => {
                if let (Some(creditor), Some(debtor)) = (run.person(role), me)
                    && let Some((bill, _)) = crate::condition::costly_bill(v, creditor, true)
                {
                    out.requests.push(Effect::CallIn {
                        debtor,
                        creditor,
                        bill,
                    });
                }
            }
            // A place the town stops paying for closes where it stands
            // (the world applies it as the day ends, DEC-090 D3).
            ArcEffect::Close { place } => {
                if let Some(super::ArcActor::Place { id }) = run.actor(place)
                    && r.world.places.get(id.index()).is_some_and(|p| p.is_open())
                {
                    out.requests.push(Effect::PlaceStatus {
                        place: id.0,
                        open: false,
                    });
                }
            }
            // A firm's investment brought forward to the works waiting in
            // a town (a place role: its town; a town cast as a
            // jurisdiction). The economy applies it monthly, where a works
            // still waits, and its own rule decides what opens.
            ArcEffect::Invest { at, share } => {
                let town = match run.actor(at) {
                    Some(super::ArcActor::Place { id }) => r
                        .world
                        .places
                        .get(id.index())
                        .and_then(|p| r.world.neighborhoods.get(p.neighborhood.index()))
                        .map(|n| n.municipality),
                    Some(super::ArcActor::Jurisdiction {
                        at: crate::world::Jurisdiction::Municipality { id },
                    }) => Some(id),
                    _ => None,
                };
                if let Some(m) = town {
                    out.requests.push(Effect::Investment {
                        municipality: m.0,
                        share: *share,
                    });
                }
            }
            // An inquiry into the money missing from the jurisdiction's
            // accounts (finance applies it, and decides what it finds).
            ArcEffect::Inquiry => out.requests.push(Effect::Inquiry { at: run.at }),
            // The hidden fact of a kind about a cast person comes out (the
            // media open it as a story by their own rules).
            ArcEffect::Expose { role, kind, by } => {
                let subject = run
                    .person(role)
                    .and_then(|c| v.pol.characters.get(c))
                    .and_then(|c| c.politician);
                let fact = subject
                    .and_then(|p| crate::narrative::hidden_about(r.narrative(), p, kind))
                    .filter(|h| !r.media().is_out(h.id));
                let by = match by {
                    Some(b) => run.person(b),
                    None => me,
                };
                if let Some(h) = fact {
                    out.requests.push(Effect::Surface { hidden: h.id, by });
                }
            }
            // Being seen (or seen on the wrong side) in an area.
            ArcEffect::Awareness {
                area,
                delta,
                classes,
            } => {
                if v.player().is_some()
                    && let Some(scope) = run.area(area)
                {
                    out.requests.push(Effect::Awareness {
                        scope,
                        delta: *delta,
                        classes: classes.clone(),
                        communities: Vec::new(),
                    });
                }
            }
            // A place of a kind opens (the world applies it as the day
            // ends): in a cast area, a cast place's district, or a town
            // cast as a jurisdiction.
            ArcEffect::Open { kind, at } => {
                let Some(kind) = crate::world::PlaceKind::from_key(kind) else {
                    continue;
                };
                let hood = match run.actor(at) {
                    Some(super::ArcActor::Area { area }) => {
                        area.hoods(r.world).first().map(|h| *h as u32)
                    }
                    Some(super::ArcActor::Place { id }) => {
                        r.world.places.get(id.index()).map(|p| p.neighborhood.0)
                    }
                    Some(super::ArcActor::Jurisdiction {
                        at: crate::world::Jurisdiction::Municipality { id },
                    }) => ground_hood(r.world, id),
                    _ => None,
                };
                if let Some(neighborhood) = hood {
                    out.requests.push(Effect::PlaceOpen { kind, neighborhood });
                }
            }
            // A walkout at the works at a place role (the economy applies
            // it as the month turns), and a claim paid there.
            ArcEffect::Stoppage { place, months } => {
                if let Some(super::ArcActor::Place { id }) = run.actor(place)
                    && let Some(p) = crate::economy::plants::at_place(r.economy(), id)
                    && p.is_open()
                {
                    out.requests.push(Effect::Stoppage {
                        plant: p.id.0,
                        months: *months,
                    });
                }
            }
            ArcEffect::PayRise { place, share } => {
                if let Some(super::ArcActor::Place { id }) = run.actor(place)
                    && let Some(p) = crate::economy::plants::at_place(r.economy(), id)
                    && p.is_open()
                {
                    out.requests.push(Effect::PayRise {
                        plant: p.id.0,
                        share: *share,
                    });
                }
            }
            // Care against the spell of heat in the run's town.
            ArcEffect::Cooling { share } => {
                if let Some(m) = run.at.municipality() {
                    out.requests.push(Effect::HeatCare {
                        municipality: m.0,
                        share: *share,
                    });
                }
            }
            // The race the run's recount reads: counted again, watched,
            // petitioned against (politics applies, by the election law).
            ArcEffect::Recount => out.requests.push(Effect::Recount { at: run.at }),
            ArcEffect::Scrutiny => out.requests.push(Effect::Scrutiny { at: run.at }),
            ArcEffect::Petition => out.requests.push(Effect::Petition { at: run.at }),
            // A cast person's wing of their party.
            ArcEffect::FactionShift { role, delta } => {
                if let Some(p) = politician(v, run, role)
                    && let Some(party) = p.party.and_then(|x| v.pol.party(x))
                    && let Some(wing) = crate::politics::lean_at(v.pol, run.at, p.id)
                {
                    out.requests.push(Effect::FactionShift {
                        party: party.id.0,
                        wing: wing as u32,
                        delta: *delta,
                    });
                }
            }
            ArcEffect::Removal { role } => {
                if let Some(p) = politician(v, run, role).filter(|p| p.in_office()) {
                    out.requests.push(Effect::Removal {
                        politician: p.id,
                        barred: false,
                    });
                }
            }
            ArcEffect::Valence { role, delta } => {
                if let Some(p) = politician(v, run, role) {
                    out.requests.push(Effect::Valence {
                        politician: p.id,
                        delta: *delta,
                    });
                }
            }
            // The cast person's party group there, of a wing: each changes
            // their opinion of them.
            ArcEffect::Colleagues { role, delta, wing } => {
                let Some(p) = politician(v, run, role) else {
                    continue;
                };
                for c in super::cast::party_group(v, run.at, p.id, *wing) {
                    if let Some(holder) = v.pol.get(c).map(|x| x.character) {
                        out.requests.push(Effect::Opinion {
                            holder,
                            toward: p.character,
                            delta: *delta,
                            memory: None,
                        });
                    }
                }
            }
            // Not yet (`mandate_content::arcs::not_yet`): never raised.
            ArcEffect::GovApproval { .. } | ArcEffect::PlaceState { .. } => {}
        }
    }
    out
}

/// The politician a person role is cast to.
fn politician<'a>(
    v: &View<'a>,
    run: &ArcRun,
    role: &str,
) -> Option<&'a crate::politics::Politician> {
    let c = run.person(role)?;
    let p = v.pol.characters.get(c)?.politician?;
    v.pol.get(p)
}

/// A request politics applies as the next day begins when a player's
/// command asks for it (outside the scheduler, the arcs domain holds it
/// a day; politics' own appliers take it inside).
pub fn next_day(e: &Effect) -> bool {
    matches!(
        e,
        Effect::Recount { .. }
            | Effect::Scrutiny { .. }
            | Effect::Petition { .. }
            | Effect::FactionShift { .. }
            | Effect::Removal { .. }
            | Effect::Valence { .. }
    )
}

/// Where a town puts a new ground: its suburb, else its first district.
fn ground_hood(world: &crate::world::World, m: crate::world::MunicipalityId) -> Option<u32> {
    let hoods = &world.municipalities.get(m.index())?.neighborhoods;
    hoods
        .iter()
        .find(|h| {
            world
                .neighborhoods
                .get(h.index())
                .is_some_and(|n| n.kind == crate::world::NeighborhoodKind::Suburb)
        })
        .or(hoods.first())
        .map(|h| h.0)
}

/// Those still staying away from an area leave for good: a share of each
/// of its towns' residents equal to them (the population applies it to
/// the town's mobile adults, as it does after a disaster).
fn still_away(v: &View<'_>, area: Area) -> Vec<Effect> {
    let r = v.r;
    let pop = r.population();
    let mut by_town: Vec<(u32, u64)> = Vec::new();
    for h in area.hoods(r.world) {
        let Some(m) = r.world.neighborhoods.get(h).map(|n| n.municipality.0) else {
            continue;
        };
        let n = pop.displaced_from(NeighborhoodId(h as u32));
        match by_town.iter_mut().find(|x| x.0 == m) {
            Some(x) => x.1 += n,
            None => by_town.push((m, n)),
        }
    }
    by_town
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .filter_map(|(m, n)| {
            let total = pop.municipality_total(r.world, crate::world::MunicipalityId(m));
            (total > 0).then(|| Effect::Displacement {
                municipality: m,
                fraction: n as f64 / total as f64,
            })
        })
        .collect()
}

/// A request whose applier runs monthly: it would wait outside the state
/// between advances, so the arcs domain holds it until the month turns.
pub fn monthly(e: &Effect) -> bool {
    matches!(
        e,
        Effect::Displacement { .. }
            | Effect::PlantRelief { .. }
            | Effect::Investment { .. }
            | Effect::Stoppage { .. }
            | Effect::PayRise { .. }
    )
}

/// Post requests from inside the scheduler, each with its cause. Those for
/// a monthly applier are kept in `deferred` until the month's first day.
pub fn post(out: &mut Outs<'_>, deferred: &mut Vec<Request>, effects: Vec<Effect>, cause: Cause) {
    for effect in effects {
        if monthly(&effect) {
            deferred.push(Request { effect, cause });
        } else {
            out.effects.push(effect, cause);
        }
    }
}

/// Apply requests at once, outside the scheduler (a beat the player takes
/// with a command), through the functions the appliers use.
pub fn apply_now(
    state: &mut crate::State,
    content: &ContentBundle,
    effects: Vec<Effect>,
    cause: Cause,
) {
    let mut rest = Vec::new();
    for effect in effects {
        match effect {
            Effect::Recovery {
                neighborhood,
                factor,
                months,
            } => {
                state.events.note_effect(&cause);
                crate::environment::boost_repairs(
                    &mut state.environment,
                    state.calendar.date,
                    neighborhood,
                    factor,
                    months,
                );
            }
            Effect::Budget {
                at,
                category,
                factor,
            } => {
                state.events.note_effect(&cause);
                crate::finance::vote_budget(&mut state.finance, at, category, factor);
            }
            Effect::HeatCare {
                municipality,
                share,
            } => {
                state.events.note_effect(&cause);
                crate::environment::give_care(
                    &mut state.environment,
                    content,
                    state.calendar.date,
                    municipality,
                    share,
                );
            }
            Effect::Awareness {
                scope,
                delta,
                classes,
                communities,
            } => {
                state.events.note_effect(&cause);
                crate::population::apply_awareness(
                    &mut state.population,
                    &state.world,
                    scope,
                    delta,
                    &classes,
                    &communities,
                );
            }
            Effect::PlaceStatus { place, open } => {
                state.events.note_effect(&cause);
                let id = crate::world::PlaceId(place);
                if open {
                    state.world.reopen_place(id);
                } else {
                    let date = state.calendar.date;
                    state.world.close_place(id, date);
                }
            }
            Effect::PlaceOpen { kind, neighborhood } => {
                state.events.note_effect(&cause);
                let date = state.calendar.date;
                state
                    .world
                    .open_place_once(kind, crate::world::NeighborhoodId(neighborhood), date);
            }
            Effect::Surface { hidden, by } => {
                state.events.note_effect(&cause);
                crate::media::surface(state, hidden, by, cause);
            }
            Effect::Inquiry { at } => {
                state.events.note_effect(&cause);
                let (seed, today) = (state.meta.seed, state.calendar.date);
                crate::finance::audit::inquire(
                    &mut state.finance,
                    &mut state.events,
                    content,
                    seed,
                    today,
                    at,
                    cause,
                );
            }
            Effect::Promise { template, answer } => {
                state.events.note_effect(&cause);
                let _ = crate::asks::commands::promise_on_stage(
                    state,
                    content,
                    &template,
                    answer.as_deref(),
                    cause,
                );
            }
            // A treasury's lever is applied by finance inside the scheduler
            // (it records the treasury's news), and a bill brought for
            // someone by policy: held to the month's turn.
            e if monthly(&e)
                || next_day(&e)
                || matches!(e, Effect::Treasury { .. } | Effect::Table { .. }) =>
            {
                state.arcs.deferred.push(Request { effect: e, cause })
            }
            e => rest.push(Request { effect: e, cause }),
        }
    }
    crate::asks::effects::apply_now(state, content, rest);
}
