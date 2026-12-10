//! Scenes an everyday verb opens (EXCHANGE_SCENES §17; BEING_THERE §2):
//! the press interview, the town hall meeting, a campaign speech. The verb
//! keeps its own time, health and place (`action_costs`, the places that
//! offer it); its result is a scene played as an arc's is, on a run of the
//! verb's arc (`ArcDef::verb`) kept in `ArcsState::scenes`.
//!
//! The verb casts the run where the player stands: the reporter across the
//! desk and their paper, the neighborhood and whoever speaks from its floor,
//! the rival on the campaign trail. Nothing here rolls: the scene's draws
//! are its own keyed ones (`attacks::keyed`), on the run's id.
//!
//! Tier-generic (DEC-098): the run is at the player's home jurisdiction,
//! the paper is the outlet that covers it, and no office or body is named.

use super::state::ArcExchangeState;
use super::{Scene, play};
use crate::actions::ActionResult;
use crate::arcs::{ArcActor, ArcCastEntry, ArcId, ArcRun, BeatRef};
use crate::characters::CharacterId;
use crate::commands::EngineError;
use crate::places::Location;
use crate::scheduler::Effect;
use crate::spine::Cause;
use crate::state::State;
use crate::world::{Area, Jurisdiction, NeighborhoodId, PlaceId};
use mandate_content::ContentBundle;
use mandate_content::arcs::{ArcDef, BeatKind, SceneVerbKey};
use serde::{Deserialize, Serialize};

/// A verb whose result is a scene (`PlayerCommand::Scene`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum SceneVerb {
    /// Sit down with the press (at the paper, else where the press is
    /// met), optionally about a bill: `with` a reporter of the paper that
    /// covers the town (none: its first).
    Interview {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        with: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        policy: Option<u32>,
    },
    /// A public meeting in a neighborhood, optionally about a bill: the
    /// floor asks.
    TownHall {
        neighborhood: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        policy: Option<u32>,
    },
    /// A campaign speech on a neighborhood's streets, in a race that
    /// covers it.
    Speech { neighborhood: u32 },
}
mandate_core::internally_tagged!(SceneVerb, "type");

impl SceneVerb {
    pub fn key(&self) -> SceneVerbKey {
        match self {
            SceneVerb::Interview { .. } => SceneVerbKey::Press,
            SceneVerb::TownHall { .. } => SceneVerbKey::TownHall,
            SceneVerb::Speech { .. } => SceneVerbKey::Speech,
        }
    }

    pub fn hood(&self) -> Option<u32> {
        match self {
            SceneVerb::Interview { .. } => None,
            SceneVerb::TownHall { neighborhood, .. } | SceneVerb::Speech { neighborhood } => {
                Some(*neighborhood)
            }
        }
    }

    pub fn policy(&self) -> Option<u32> {
        match self {
            SceneVerb::Interview { policy, .. } | SceneVerb::TownHall { policy, .. } => *policy,
            SceneVerb::Speech { .. } => None,
        }
    }
}

/// The `base` reading that names an interview's outlet.
pub const OUTLET: &str = "outlet";
/// The `base` reading that names the bill a scene is about.
pub const BILL: &str = "bill";

/// The arc a verb's scene is (the first in load order).
pub fn template(content: &ContentBundle, key: SceneVerbKey) -> Option<&ArcDef> {
    content.arcs.iter().find(|a| a.verb == Some(key))
}

/// Its one beat, as a command names it (`<stage>.<beat>`).
pub fn beat_of(def: &ArcDef) -> Option<BeatRef> {
    def.stages.first().and_then(|s| {
        s.beats
            .iter()
            .find(|b| matches!(b.kind, BeatKind::Exchange(_)))
            .map(|b| BeatRef::new(&s.id, &b.id))
    })
}

/// A reading of the run as it was cast (`OUTLET`, `BILL`).
pub fn reading(run: &ArcRun, key: &str) -> Option<u32> {
    run.base
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| u32::try_from(*v).ok())
}

/// The outlet an interview is given to.
pub fn outlet_of<'s>(
    media: &'s crate::media::MediaState,
    run: &ArcRun,
) -> Option<&'s crate::media::Outlet> {
    reading(run, OUTLET).and_then(|id| media.outlet(id))
}

fn bad(msg: &str) -> EngineError {
    EngineError::InvalidCommand(msg.into())
}

fn person(role: &str, id: CharacterId) -> ArcCastEntry {
    ArcCastEntry {
        role: role.into(),
        actor: ArcActor::Person { id },
    }
}

fn hood(role: &str, id: u32) -> ArcCastEntry {
    ArcCastEntry {
        role: role.into(),
        actor: ArcActor::Area {
            area: Area::Hood {
                id: NeighborhoodId(id),
            },
        },
    }
}

/// Where the player stands, as a role: the place, or the streets of a
/// neighborhood (an area).
fn room(state: &State, fallback_hood: Option<u32>) -> Option<ArcCastEntry> {
    let here = state.player.as_ref()?.location;
    Some(match here {
        Location::Place { place } => ArcCastEntry {
            role: "room".into(),
            actor: ArcActor::Place { id: place },
        },
        Location::Street { neighborhood } => hood("room", neighborhood.0),
        Location::Home => hood("room", fallback_hood?),
    })
}

/// A named resident of a neighborhood to speak from its floor: the most
/// organised of them (who stands up at a meeting), the lowest id on a
/// tie. Never the player.
fn floor(state: &State, hood: u32) -> Option<CharacterId> {
    use mandate_core::math::PortableFloat;
    let me = crate::characters::player_character(state);
    let mut best: Option<(f32, CharacterId)> = None;
    for c in state
        .politics
        .characters
        .people
        .iter()
        .filter(|c| Some(c.id) != me && c.named.as_deref().is_some_and(|n| n.home == hood))
    {
        if best.is_none_or(|b| c.organising.pcmp(&b.0).is_gt()) {
            best = Some((c.organising, c.id));
        }
    }
    best.map(|b| b.1)
}

/// The run a verb's scene is, cast where the player stands, not yet in the
/// state (its id is the next the arcs will give).
pub(crate) fn cast(
    state: &State,
    content: &ContentBundle,
    verb: &SceneVerb,
) -> Result<ArcRun, EngineError> {
    let def = template(content, verb.key()).ok_or_else(|| bad("there is no scene like that"))?;
    let pl = state.player.as_ref().ok_or_else(|| bad("no player"))?;
    let home = pl.home();
    let at = Jurisdiction::town(home);
    let mut cast: Vec<ArcCastEntry> = Vec::new();
    let mut base: Vec<(String, u64)> = Vec::new();
    match verb {
        SceneVerb::Interview { with, .. } => {
            // The paper that covers the town, or the one the reporter
            // asked for writes for.
            let covers = |o: &&crate::media::Outlet| o.covers(&state.world, home.0);
            let outlet = match with {
                Some(w) => state
                    .media
                    .outlets
                    .iter()
                    .filter(covers)
                    .find(|o| o.journalists.contains(&CharacterId(*w)))
                    .ok_or_else(|| bad("they do not write for a paper here"))?,
                None => state
                    .media
                    .town_outlet(home.0)
                    .filter(|o| !o.journalists.is_empty())
                    .or_else(|| {
                        state
                            .media
                            .outlets
                            .iter()
                            .filter(covers)
                            .find(|o| !o.journalists.is_empty())
                    })
                    .ok_or_else(|| bad("no paper here has a reporter to talk to"))?,
            };
            let reporter = with
                .map(CharacterId)
                .or_else(|| outlet.journalists.first().copied())
                .ok_or_else(|| bad("no paper here has a reporter to talk to"))?;
            cast.push(person("reporter", reporter));
            let paper = match pl.location {
                Location::Place { place } => place,
                _ => outlet
                    .place
                    .ok_or_else(|| bad("go to where the press is met first"))?,
            };
            cast.push(ArcCastEntry {
                role: "paper".into(),
                actor: ArcActor::Place { id: paper },
            });
            base.push((OUTLET.into(), u64::from(outlet.id)));
        }
        SceneVerb::TownHall { neighborhood, .. } => {
            cast.push(hood("hood", *neighborhood));
            cast.extend(room(state, Some(*neighborhood)));
            if let Some(f) = floor(state, *neighborhood) {
                cast.push(person("floor", f));
            }
        }
        SceneVerb::Speech { neighborhood } => {
            cast.push(hood("hood", *neighborhood));
            cast.push(hood("room", *neighborhood));
            let rival = crate::condition::on_state(state, content, |v| {
                crate::narrative::cast::candidates(v, &mandate_content::Cast::Rival, &[], None)
                    .into_iter()
                    .find_map(|a| match a {
                        crate::narrative::Actor::Person { id } => Some(id),
                        _ => None,
                    })
            });
            if let Some(r) = rival {
                cast.push(person("rival", r));
            }
        }
    }
    if let Some(policy) = verb.policy() {
        base.push((BILL.into(), u64::from(policy)));
    }
    let stage = def
        .stages
        .first()
        .ok_or_else(|| bad("there is no scene like that"))?;
    let today = state.calendar.date;
    Ok(ArcRun {
        id: ArcId(state.arcs.ids.peek_next()),
        template: def.id.clone(),
        at,
        cast,
        stage: stage.id.clone(),
        since: today,
        started: today,
        began: today,
        clock: None,
        heat: def.heat.start.clamp(0.0, 1.0),
        marks: Vec::new(),
        done: Vec::new(),
        open: Vec::new(),
        base,
        root: None,
        turn: None,
        before: None,
        exchange: None,
        played: Vec::new(),
    })
}

/// A verb's scene ready to begin: its run, the scene's state, and what the
/// other side airs as round 1 opens (if anything).
pub(crate) type Prepared = (ArcRun, ArcExchangeState, Option<(Effect, Cause)>);

/// A verb's scene as it would begin (the audience bound, round 1 drawn),
/// without changing anything: the caller spends the verb's time after.
pub(crate) fn prepare(
    state: &State,
    content: &ContentBundle,
    verb: &SceneVerb,
) -> Result<Prepared, EngineError> {
    let run = cast(state, content, verb)?;
    let def = template(content, verb.key()).ok_or_else(|| bad("there is no scene like that"))?;
    let bref = beat_of(def).ok_or_else(|| bad("there is no scene like that"))?;
    let sc: Scene<'_> =
        super::scene(content, &run, &bref).ok_or_else(|| bad("there is no scene like that"))?;
    let (xs, aired) =
        play::start(state, content, &run, &sc).ok_or_else(|| bad("nobody is there to hear it"))?;
    Ok((run, xs, aired))
}

/// Put a prepared scene in the state and open it.
pub(crate) fn open(
    state: &mut State,
    content: &ContentBundle,
    run: ArcRun,
    xs: ArcExchangeState,
    aired: Option<(Effect, Cause)>,
) -> Result<ActionResult, EngineError> {
    let id = ArcId(state.arcs.ids.alloc_raw());
    debug_assert_eq!(id, run.id);
    let bref = xs.beat.clone();
    state.arcs.scenes.push(run);
    let run = state
        .arcs
        .run(id)
        .ok_or_else(|| bad("there is no scene like that"))?;
    let sc = super::scene(content, run, &bref).ok_or_else(|| bad("there is no scene like that"))?;
    let mut res = play::opened(state, content, id, &sc, xs, aired);
    res.created = Some(id.0);
    Ok(res)
}

/// A place id, for tests.
pub fn place_of(run: &ArcRun, role: &str) -> Option<PlaceId> {
    match run.actor(role)? {
        ArcActor::Place { id } => Some(id),
        _ => None,
    }
}
