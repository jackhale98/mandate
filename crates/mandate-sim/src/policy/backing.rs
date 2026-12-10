//! What the player did for a law or a story (M6 checklist, "The player's
//! impact", item 3): the acts the career card and the turn's passage credit
//! them with. Read-only bookkeeping that is already kept, never inferred:
//!
//! - a law the player **sponsored**: its sponsor is the player's politician
//!   and it was introduced since the player arrived (a bill the politician
//!   tabled before the player took them over is not the player's);
//! - a law the player **voted for**: the player declared a vote for it
//!   (`politics.declared_votes`, written only by the player's own
//!   `CastVote`, or their proxy's in a time skip);
//! - a story the player **had a hand in**: a beat of its run the player
//!   did (an `ArcBeat` done, or an exchange round, whose nearest root is
//!   one of the player's commands other than letting a decision pass), or
//!   an exit the log links to a law the player backed. The log keeps a
//!   beat four years (`spine::prune::ROUTINE_DAYS`); the Legacy record
//!   notes each run the player did a beat of as it reads the turn
//!   (`ActState::hands`), so the credit lasts the run ([`had_hand`]).
//!
//! Only laws enacted since the player arrived count. Nothing here decides
//! what a law did: that is the policy's ledger and the state it changed.

use super::{PolicyInstance, PolicyStatus};
use crate::events::{DomainEvent, EventKind, EventLog};
use crate::spine::{Cause, PlayerAct, graph};
use crate::state::State;
use mandate_content::ContentBundle;
use mandate_core::SimDate;

/// How the player backed a law.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Backing {
    Sponsored,
    VotedFor,
}

impl Backing {
    /// `sponsored` or `voted`: the stable key views use.
    pub fn key(self) -> &'static str {
        match self {
            Backing::Sponsored => "sponsored",
            Backing::VotedFor => "voted",
        }
    }
}

/// The day the player arrived: their first act's start, else the day play
/// began (a world with no Legacy record yet).
pub fn arrived(st: &State, content: &ContentBundle) -> SimDate {
    st.act
        .records
        .first()
        .map(|r| r.began)
        .unwrap_or_else(|| crate::environment::play_began(&st.meta, content))
}

/// How the player backed a law enacted since `since`, if they did.
pub fn backing(st: &State, since: SimDate, p: &PolicyInstance) -> Option<Backing> {
    backing_in(&st.politics, st.player.as_ref()?.politician, since, p)
}

/// [`backing`] from the politics domain alone, for the player's
/// politician `me` (the press reads it inside the scheduler).
pub fn backing_in(
    pol: &crate::politics::PoliticsState,
    me: crate::politics::PoliticianId,
    since: SimDate,
    p: &PolicyInstance,
) -> Option<Backing> {
    if !p.enacted_on.is_some_and(|d| d >= since) {
        return None;
    }
    if p.sponsor == Some(me) && p.introduced_on.is_some_and(|d| d >= since) {
        return Some(Backing::Sponsored);
    }
    (pol.declared_votes.get(&(me.0, p.id.0)).copied() == Some(1)).then_some(Backing::VotedFor)
}

/// Whether the player's vote on a bill was cast by a decision they let
/// pass: its default option voted for them (the whip's deal "counts you
/// in"). The vote stands on the record as theirs, but they never cast it,
/// so a view says it was counted, not that they voted (playtest
/// 2026-12-09: "You voted for it" when the player had not voted).
pub fn vote_let_pass(st: &State, policy: u32) -> bool {
    st.narrative.decisions.iter().any(|d| {
        d.resolution.as_ref().is_some_and(|r| {
            r.by_default
                && r.applied.iter().any(
                    |a| matches!(a, crate::narrative::Applied::Vote { policy: p, .. } if *p == policy),
                )
        })
    })
}

/// The word a view names the player's backing of a law by: `sponsored`,
/// `voted`, or `counted` (a vote a decision let pass cast for them,
/// [`vote_let_pass`]).
pub fn backing_word(st: &State, p: &PolicyInstance, how: Backing) -> &'static str {
    match how {
        Backing::VotedFor if vote_let_pass(st, p.id.0) => "counted",
        _ => how.key(),
    }
}

/// Every law the player backed since they arrived, in id order: enacted,
/// in force, or ended since.
pub fn backed_laws<'a>(
    st: &'a State,
    content: &ContentBundle,
) -> Vec<(&'a PolicyInstance, Backing)> {
    let since = arrived(st, content);
    st.policy
        .instances
        .iter()
        .filter(|p| {
            matches!(
                p.status,
                PolicyStatus::Enacted | PolicyStatus::InEffect | PolicyStatus::Ended
            )
        })
        .filter_map(|p| backing(st, since, p).map(|b| (p, b)))
        .collect()
}

/// Links a walk from a beat may take to reach the player's command (a
/// decision's beat: the answer, then the command).
const HAND_DEPTH: u8 = 2;

/// The arc run an event is the player's beat of, if it is one: a beat
/// done (or an exchange round said) whose nearest root within
/// [`HAND_DEPTH`] links is one of the player's commands, letting a
/// decision pass excepted. Read while the event's causes are in the log.
pub fn hand_of(log: &EventLog, e: &DomainEvent) -> Option<u32> {
    let arc = match &e.kind {
        EventKind::ArcBeat { arc, ok: true, .. } => *arc,
        EventKind::ArcExchange { arc, option, .. } if !option.is_empty() => *arc,
        _ => return None,
    };
    graph::nearest_player_act(log, e.id, HAND_DEPTH)
        .is_some_and(|b| b.act != PlayerAct::LetPass)
        .then_some(arc)
}

/// Whether the player did a beat of an arc run that the log still keeps.
pub fn hand_in_arc(log: &EventLog, arc: u32) -> bool {
    log.iter().any(|e| {
        matches!(&e.kind, EventKind::ArcBeat { arc: a, .. } | EventKind::ArcExchange { arc: a, .. } if *a == arc)
            && hand_of(log, e) == Some(arc)
    })
}

/// Whether the player did a beat of an arc run, this run: as the Legacy
/// record noted it (`ActState::hands`, kept for the run), else as the log
/// still shows it (a beat of the turn not yet read into the record).
pub fn had_hand(st: &State, arc: u32) -> bool {
    st.act.hands.binary_search(&arc).is_ok() || hand_in_arc(&st.events, arc)
}

/// The law the player backed whose enactment an event names among its
/// direct causes (an arc's exit that read the law), if any.
pub fn backed_law_behind<'a>(
    st: &'a State,
    content: &ContentBundle,
    causes: &[Cause],
) -> Option<(&'a PolicyInstance, Backing)> {
    let laws = backed_laws(st, content);
    causes.iter().find_map(|c| {
        let (id, _) = c.event()?;
        match st.events.get(id).map(|e| &e.kind) {
            Some(EventKind::PolicyEnacted { policy, .. }) => {
                laws.iter().find(|(p, _)| p.id.0 == *policy).copied()
            }
            _ => None,
        }
    })
}
