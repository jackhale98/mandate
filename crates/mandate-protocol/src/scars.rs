//! Disasters you can see in the street (M6 checklist, "The player's impact",
//! item 3): the mark a sinkhole leaves on a neighbourhood's road, for the
//! town view's dress pass. Read-only: it reads the environment's damage
//! and the sinkhole's story, decides nothing, and writes nothing.
//!
//! The engine names the spot and the cue; the client places the spot as it
//! places a fault's (`road`, slot k of `slots`: a road cell near the
//! neighbourhood's streets, fixed for the run) and draws the cue. The slot is
//! the one after every road slot a fault kind uses, so a fault never stands
//! on the hole's cell.
//!
//! The cue follows the story (`content/base/arcs/sinkhole.jsonc`): the open
//! hole behind a cordon while the street waits (`dropped`, `street`, and a
//! street that was never decided, `condemned`, whose homes stand boarded);
//! works over it once the town pays to rebuild or fill it, while the damage
//! lasts; then a filled patch over the same galleries (`filled`, for good) or
//! a new road on firm ground (`settled`, `moved`, for [`NEW_ROAD_MONTHS`]).
//! With no story (a sinkhole outside the player's focus) the hole shows
//! while the damage lasts.

use crate::upkeep::FaultSpotView;
use mandate_core::SimDate;
use mandate_content::faults::SpotKind;
use mandate_sim::Engine;
use mandate_sim::arcs::ArcActor;
use mandate_sim::environment::HazardKind;
use mandate_sim::world::{Area, NeighborhoodId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The arc whose stages the sinkhole's cue follows.
pub const SINKHOLE_ARC: &str = "arc.sinkhole";
/// The arc's role bound to the district the ground gave way in.
const HOOD_ROLE: &str = "hood";
/// How long a street rebuilt on firm ground looks new, after its story ends.
pub const NEW_ROAD_MONTHS: u32 = 24;

/// The cues: the open hole behind a cordon; works over it; a filled patch;
/// a new road.
pub const CUE_OPEN: &str = "sinkhole_open";
pub const CUE_WORKS: &str = "sinkhole_works";
pub const CUE_FILLED: &str = "sinkhole_filled";
pub const CUE_ROAD: &str = "sinkhole_road";

/// The sinkhole's stages and exits (`arc.sinkhole`), and the cue each shows
/// (with the damage still unrepaired, and once it is), and whether the
/// homes about it stand boarded. A test keeps this list equal to the arc's
/// stages.
pub const SINKHOLE_STAGES: &[(&str, &str, Option<&str>, bool)] = &[
    ("dropped", CUE_OPEN, Some(CUE_OPEN), false),
    ("street", CUE_OPEN, Some(CUE_OPEN), false),
    ("settled", CUE_WORKS, Some(CUE_ROAD), false),
    ("moved", CUE_WORKS, Some(CUE_ROAD), false),
    ("filled", CUE_WORKS, Some(CUE_FILLED), false),
    ("condemned", CUE_OPEN, Some(CUE_OPEN), true),
];
/// The street stage's marks that say the town has answered (rebuild or
/// fill): works begin before the story's exit is taken.
const ANSWERED: &[&str] = &["moved", "filled"];

/// A disaster's mark on a neighbourhood's streets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TownScarView {
    /// `sinkhole`.
    pub kind: String,
    /// Where: a road spot, as a fault's.
    pub spot: FaultSpotView,
    /// The cue to draw now: `sinkhole_open`, `sinkhole_works`,
    /// `sinkhole_filled`, `sinkhole_road`.
    pub cue: String,
    /// The homes about it stand boarded (the street was condemned).
    pub boarded: bool,
}

/// The spot: the road slot after every road slot a fault kind uses.
fn spot(engine: &Engine) -> FaultSpotView {
    let slot = engine
        .content()
        .upkeep
        .faults
        .iter()
        .filter(|f| f.spot.kind == SpotKind::Road)
        .map(|f| u32::from(f.spot.slots))
        .max()
        .unwrap_or(0);
    FaultSpotView {
        kind: SpotKind::Road.key().into(),
        slot,
        slots: slot + 1,
    }
}

fn months_between(a: SimDate, b: SimDate) -> u32 {
    let (x, y) = (a.calendar(), b.calendar());
    (y.year * 12 + y.month).saturating_sub(x.year * 12 + x.month)
}

fn is_hood(actor: Option<ArcActor>, hood: NeighborhoodId) -> bool {
    matches!(actor, Some(ArcActor::Area { area: Area::Hood { id } }) if id == hood)
}

/// The mark on a neighbourhood's streets now, if any.
pub fn scar_in(engine: &Engine, hood: NeighborhoodId) -> Option<TownScarView> {
    let st = engine.state();
    let today = st.calendar.date;
    // Subsidence damage not yet repaired, and when it struck.
    let damage = st
        .environment
        .damage(hood)
        .filter(|d| d.hazard == HazardKind::Subsidence && d.damaged_pm > 0)
        .map(|d| d.struck);
    let stage = |id: &str| SINKHOLE_STAGES.iter().find(|s| s.0 == id);
    // The story: a live run about this district, else the latest that ended.
    let story: Option<(&str, bool)> = st
        .arcs
        .runs
        .iter()
        .rev()
        .find(|r| r.template == SINKHOLE_ARC && is_hood(r.actor(HOOD_ROLE), hood))
        .map(|r| {
            let cue = if ANSWERED.iter().any(|m| r.has_mark(m)) {
                CUE_WORKS
            } else {
                stage(&r.stage).map_or(CUE_OPEN, |s| s.1)
            };
            (cue, stage(&r.stage).is_some_and(|s| s.3))
        })
        .or_else(|| {
            let p = st.arcs.past.iter().rev().find(|p| {
                p.template == SINKHOLE_ARC
                    && is_hood(
                        p.cast.iter().find(|c| c.role == HOOD_ROLE).map(|c| c.actor),
                        hood,
                    )
            })?;
            let s = stage(&p.exit)?;
            // A new strike since the story ended is a new hole (a condemned
            // street's homes stay boarded).
            let cue = if damage.is_some_and(|struck| struck > p.ended) {
                CUE_OPEN
            } else if damage.is_some() {
                s.1
            } else if s.2 == Some(CUE_ROAD) && months_between(p.ended, today) >= NEW_ROAD_MONTHS {
                return None;
            } else {
                s.2?
            };
            Some((cue, s.3))
        });
    let (cue, boarded) = match (story, damage) {
        (Some(s), _) => s,
        (None, Some(_)) => (CUE_OPEN, false),
        (None, None) => return None,
    };
    Some(TownScarView {
        kind: "sinkhole".into(),
        spot: spot(engine),
        cue: cue.into(),
        boarded,
    })
}
