//! The night's recap (M6 checklist "While you were away", owner
//! 2026-12-09): what a turn's end held, told when the next turn's play
//! begins. Built on the skip's summary (`crate::skip`): the night is read by
//! the same observer, into the same items, with the same before-and-after
//! snapshot; the view (`mandate_protocol::recap`) adds the night's votes
//! from the bills' tallies and the player's mark from the log. Facts only
//! (DEC-054).
//!
//! This domain writes only `State::act.recaps`, at the end of every turn,
//! played or skipped, after the act's own hook. It keeps the last [`KEPT`]
//! nights, so the newspaper and the notebook can show them again.

use crate::skip::{SkipRun, Snapshot, SummaryItem};
use mandate_content::ContentBundle;
use serde::{Deserialize, Serialize};

/// Nights kept.
pub const KEPT: usize = 4;

/// One night: the turn it ended, the figures before and after, the span of
/// the log it read and what the observer found there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recap {
    /// The turn the night ended (`EventKind::TurnEnded`'s).
    pub turn: u32,
    pub start: Snapshot,
    pub end: Snapshot,
    /// The night's events: from `from` (inclusive) to `to` (exclusive).
    pub from: u32,
    pub to: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<SummaryItem>,
    /// The log events of the items that keep one (`SkipRun::events`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<u32>,
}

/// Start reading a night (before the turn's end runs): not state.
pub fn begin(state: &crate::State, content: &ContentBundle) -> SkipRun {
    crate::skip::night(state, content)
}

/// The night is over: read it and keep it (the oldest goes past
/// [`KEPT`]).
pub fn close(mut run: SkipRun, state: &mut crate::State, content: &ContentBundle) {
    if state.player.is_none() {
        return;
    }
    let from = run.cursor;
    crate::skip::observe(&mut run, state, content);
    let recap = Recap {
        turn: state.calendar.turn,
        end: crate::skip::snapshot(state, content),
        start: run.start,
        from,
        to: state.events.next_id().0,
        items: run.items,
        events: run.events,
    };
    let kept = &mut state.act.recaps;
    kept.push(recap);
    if kept.len() > KEPT {
        let extra = kept.len() - KEPT;
        kept.drain(..extra);
    }
}

/// The latest night's recap, if any.
pub fn latest(state: &crate::State) -> Option<&Recap> {
    state.act.recaps.last()
}
