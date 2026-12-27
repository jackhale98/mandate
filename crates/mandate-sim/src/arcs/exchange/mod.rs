//! Exchange scenes (DEC-112; `docs/design/EXCHANGE_SCENES.md`): an arc's
//! turn is played. The eighth beat kind of a staged arc: a scene of a few
//! rounds in which the other side puts a true thing to the player, the
//! player answers with a line they have earned, and the people who matter
//! lean a little one way or the other.
//!
//! **It is not a minigame.** Every quantity it reads is one the game
//! already keeps (a law's ledger, a worry's rank in a place, promises,
//! declared votes, what the player knows, opinions, the run's heat), and
//! everything it changes outside the arcs' own state is an effect request
//! to the owner, with the round's event as its cause.
//!
//! **Shown = rolled.** [`landing::land`] is the one function that says what
//! a line does. The view calls it (at the ends of what the player does not
//! know) and the command calls it; there is no second formula.
//!
//! **Beats write; transitions read.** A scene ends won, split, lost or
//! absent, sets marks and posts requests. It never names a stage or an
//! exit.
//!
//! - [`state`]: what is saved on the run.
//! - [`audience`]: groups bound from live state, and how much each cares.
//! - [`attacks`]: the other side: sources, the deck, the round's draw.
//! - [`moves`]: the player's lines, the ones shown, the locked one.
//! - [`landing`]: the formula.
//! - [`table`]: a negotiation: what is wanted, the offers, the deal.
//! - [`play`]: the command (begin, say, leave), the empty chair, the end.
//! - [`view`]: what a player sees before choosing, as far as they know it.
//!
//! Tier-generic (DEC-098): a scene is on a run, a run is keyed by a
//! jurisdiction, the audience is bound by source there, and no code here
//! names an office, a body, a ward, a market or an industry.

pub mod attacks;
pub mod audience;
pub mod landing;
pub mod moves;
pub mod play;
pub mod state;
pub mod table;
pub mod verbs;
pub mod view;

pub use play::{ExchangeAct, apply};
pub use state::{
    AnswerHeld, ArcExchangeState, Attack, ExchangePlayed, Group, GroupLean, PromptNow, RoundPlayed,
    Subject, What,
};
pub use view::{OptionView, Phase, RoundNote, SceneView, view, view_known};

use crate::arcs::{ArcRun, BeatRef};
use crate::places::Location;
use mandate_content::ContentBundle;
use mandate_content::arcs::{ArcBeat, ArcDef, BeatKind, StageDef};
use mandate_content::exchange::{ArcExchangeDef, ExchangeParams};
use mandate_core::SimDate;

/// A scene's content, resolved for a run.
pub struct Scene<'c> {
    pub arc: &'c ArcDef,
    pub stage: &'c StageDef,
    pub beat: &'c ArcBeat,
    pub def: &'c ArcExchangeDef,
    pub bref: BeatRef,
    /// The constants as this scene in this tier sees them.
    pub params: ExchangeParams,
}

/// A beat as a command names it: `<stage>.<beat>`, or the beat's id alone
/// (of the run's current stage).
pub fn beat_ref(run: &ArcRun, beat: &str) -> BeatRef {
    match beat.split_once('.') {
        Some((stage, id)) => BeatRef::new(stage, id),
        None => BeatRef::new(&run.stage, beat),
    }
}

/// The exchange a beat of a run is, if it is one.
pub fn scene<'c>(content: &'c ContentBundle, run: &ArcRun, bref: &BeatRef) -> Option<Scene<'c>> {
    let arc = content.arc(&run.template)?;
    let stage = arc.stage(&bref.stage)?;
    let beat = stage.beat(&bref.beat)?;
    let BeatKind::Exchange(def) = &beat.kind else {
        return None;
    };
    Some(Scene {
        arc,
        stage,
        beat,
        def,
        bref: bref.clone(),
        params: content.exchange.resolved(run.at.tier(), &def.params),
    })
}

/// Whether a template has a scene at all.
pub fn has_scene(arc: &ArcDef) -> bool {
    arc.beats()
        .any(|(_, b)| matches!(b.kind, BeatKind::Exchange(_)))
}

/// The last day the scene can be begun: the day before the stage's clock
/// runs out (the empty chair is on the clock's day).
pub fn last_day(run: &ArcRun) -> Option<SimDate> {
    run.clock.map(|c| SimDate(c.0.saturating_sub(1)))
}

/// The scene's day has passed.
pub fn day_passed(run: &ArcRun, today: SimDate) -> bool {
    run.clock.is_some_and(|c| today >= c)
}

/// How the scene of the run's stage stands, for the stage's text (`$held`):
/// `no` while it is ahead, its outcome once it was held (`absent`: the
/// player never came), `passed` when its day went by with nobody expected.
/// `None` for a stage with no scene.
pub fn held(content: &ContentBundle, run: &ArcRun) -> Option<&'static str> {
    let stage = content.arc(&run.template)?.stage(&run.stage)?;
    let beat = stage
        .beats
        .iter()
        .find(|b| matches!(b.kind, BeatKind::Exchange(_)))?;
    let bref = BeatRef::new(&stage.id, &beat.id);
    Some(match run.played.iter().rev().find(|p| p.beat == bref) {
        Some(p) => p.outcome.key(),
        None if run.is_done(&bref) => "passed",
        None => "no",
    })
}

/// The run's clock while something still waits on it. Where no edge of the
/// stage reads the clock, it is only the day its scene must be held by, and
/// there is none once the scene is over.
pub fn clock_ahead(content: &ContentBundle, run: &ArcRun) -> Option<SimDate> {
    let turns_on_it = content
        .arc(&run.template)
        .and_then(|d| d.stage(&run.stage))
        .is_some_and(|s| s.next.iter().any(|e| e.clock_within_days.is_some()));
    run.clock
        .filter(|_| turns_on_it || held(content, run).is_none_or(|h| h == "no"))
}

/// Where a scene is held: the cast place, or a neighborhood's streets (a
/// verb's scene held outdoors: a speech).
pub fn place(run: &ArcRun, def: &ArcExchangeDef) -> Option<Location> {
    match run.actor(&def.at)? {
        crate::arcs::ArcActor::Place { id } => Some(Location::Place { place: id }),
        crate::arcs::ArcActor::Area {
            area: crate::world::Area::Hood { id },
        } => Some(Location::Street { neighborhood: id }),
        _ => None,
    }
}
