//! NPC schemes (E4; ENGAGEMENT §4.5; DEC-033 B): arcs whose stages advance
//! on what an NPC really does through their own AI (DEC-030), read from the
//! NPC deeds log (`politics::deeds`) by `npc_did` edges. A scheme is an
//! arc with a `scheme` block (`mandate_content::arcs::SchemeDef`): it names
//! the schemer's role and the ledger subject that is knowing their plans.
//!
//! - **It runs whatever the player knows** (DEC-091): nothing here or in
//!   the step reads the ledger. It runs beside the places for arcs
//!   (`director.arcs_active`), so a scheme never keeps out a matter of the
//!   town, and is never kept out by one.
//! - **The player sees it as far as they know the plans** ([`plans_level`]):
//!   the arc's view is a lead below `known`; from `known`, the stage and
//!   the schemer's [`next_move`].
//! - **The next move is a view** over the template and the run as they
//!   stand (Into the Breach's telegraphed attack): the stage an edge on the
//!   schemer's own deed would take the run to, whom the deed would likely
//!   be aimed at, and the window it can come in. It adds no state and never
//!   changes what the scheme does.

use super::ArcRun;
use crate::characters::{self, CharacterId};
use crate::player::knowledge::{self, Level, Subject};
use crate::policy::PolicyStatus;
use crate::state::State;
use crate::world::Jurisdiction;
use mandate_content::Condition;
use mandate_content::arcs::{ArcDef, EdgeDef, PlansSubject, StageDef};
use mandate_content::condition::{ALLY_OPINION, DeedTarget, NpcDeedKind};
use mandate_core::SimDate;
use mandate_core::math::PortableFloat;

/// The ledger subject that is knowing a scheme's plans at a jurisdiction
/// (the subjects are a town's: the leading town of a wider tier is not
/// asked for, as schemes are local in M6). `None` for an arc that tells no
/// scheme.
pub fn plans_subject(def: &ArcDef, at: Jurisdiction) -> Option<Subject> {
    let town = at.municipality()?;
    Some(match def.scheme.as_ref()?.plans {
        PlansSubject::RivalPlans => Subject::RivalPlans { town },
        PlansSubject::Broker => Subject::Broker { town },
    })
}

/// What the player knows of a scheme's plans (`Detailed` without a player
/// or with the lab switch on, as every gate reads); `Unknown` for an arc
/// that tells no scheme.
pub fn plans_level(state: &State, def: &ArcDef, at: Jurisdiction) -> Level {
    plans_subject(def, at).map_or(Level::Unknown, |s| knowledge::knows(state, &s))
}

/// Whom the schemer's next deed would likely be aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveTarget {
    /// The player themself.
    Player,
    /// The player's bill before the body (the latest tabled).
    Bill { policy: u32 },
    /// Someone: a cast person, or the player's warmest ally there.
    Person { id: CharacterId },
}

/// The schemer's next move as the template and the run say it is likely
/// to come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextMove {
    /// The stage it would take the run to.
    pub stage: String,
    /// Its line: the stage's `move_key`, else its own key.
    pub key: String,
    /// What the schemer would do.
    pub deed: NpcDeedKind,
    pub target: Option<MoveTarget>,
    /// From: the edge's own days in the stage, never before today.
    pub from: SimDate,
    /// Until: the stage's own end on time (its days, or its clock), if it
    /// has one.
    pub until: Option<SimDate>,
}

/// The first `npc_did` (at any depth) in an edge's conditions that is the
/// schemer's own deed: done by them, or done with them.
fn schemer_deed<'c>(e: &'c EdgeDef, schemer: &str) -> Option<&'c Condition> {
    let mut all = Vec::new();
    mandate_content::condition::walk(&e.when, &mut all);
    all.into_iter().find(|c| {
        matches!(c, Condition::NpcDid { slot, with, .. }
            if slot.as_deref() == Some(schemer) || with.as_deref() == Some(schemer))
    })
}

/// The day a stage ends on time, whatever else happens: its first edge on
/// time alone (its days, or its clock).
fn until(stage: &StageDef, run: &ArcRun) -> Option<SimDate> {
    stage
        .next
        .iter()
        .filter(|e| e.on_time())
        .find_map(|e| match e.clock_within_days {
            Some(d) => run.clock.map(|c| SimDate(c.0.saturating_sub(d))),
            None => Some(run.since.add_days(e.after_days)),
        })
}

/// The schemer's next move in a run of a scheme, from the stage it is in:
/// the first edge (in the template's priority order) on a deed of the
/// schemer's that leads to a stage that is not an ending, else to one that
/// is. `None` for an arc that tells no scheme, or a stage with no such edge.
/// Reads the template, the run and the state as they are; writes nothing.
pub fn next_move(
    state: &State,
    content: &mandate_content::ContentBundle,
    run: &ArcRun,
) -> Option<NextMove> {
    let def = content.arc(&run.template)?;
    let sc = def.scheme.as_ref()?;
    let stage = def.stage(&run.stage)?;
    let edges: Vec<(&EdgeDef, &Condition, &StageDef)> = stage
        .next
        .iter()
        .filter_map(|e| Some((e, schemer_deed(e, &sc.schemer)?, def.stage(&e.to)?)))
        .collect();
    let (edge, cond, to) = edges
        .iter()
        .find(|(_, _, t)| t.exit.is_none())
        .or_else(|| edges.first())
        .copied()?;
    let Condition::NpcDid {
        deed, target, with, ..
    } = cond
    else {
        return None;
    };
    let today = state.calendar.date;
    let from = run.since.add_days(edge.after_days).max(today);
    let target = match with.as_deref().filter(|w| *w != sc.schemer) {
        Some(role) => run.person(role).map(|id| MoveTarget::Person { id }),
        None => likely(state, run, run.person(&sc.schemer), *target),
    };
    Some(NextMove {
        stage: to.id.clone(),
        key: to.move_key.clone().unwrap_or_else(|| to.key.clone()),
        deed: *deed,
        target,
        from,
        until: until(stage, run),
    })
}

/// Whom a deed aimed at `target` would likely be aimed at, at the run's
/// jurisdiction: the player; the player's latest bill before the body; the
/// holder of a post there who thinks best of the player (at least
/// `ALLY_OPINION`), never the schemer.
fn likely(
    state: &State,
    run: &ArcRun,
    schemer: Option<CharacterId>,
    target: DeedTarget,
) -> Option<MoveTarget> {
    let pl = state.player.as_ref()?;
    let me = state.politics.get(pl.politician)?.character;
    match target {
        DeedTarget::Any => None,
        DeedTarget::Player => Some(MoveTarget::Player),
        DeedTarget::PlayerBill => state
            .policy
            .instances
            .iter()
            .rev()
            .find(|b| {
                b.status == PolicyStatus::UnderConsideration
                    && b.sponsor == Some(pl.politician)
                    && b.at() == run.at
            })
            .map(|b| MoveTarget::Bill { policy: b.id.0 }),
        DeedTarget::PlayerAlly => crate::politics::officials_at(&state.politics, run.at)
            .into_iter()
            .filter_map(|p| state.politics.get(p))
            .filter(|p| !p.is_player && Some(p.character) != schemer)
            .map(|p| {
                let o = f64::from(characters::opinion(&state.politics, p.character, me));
                (p.character, o)
            })
            .filter(|(_, o)| *o >= ALLY_OPINION)
            .max_by(|a, b| a.1.pcmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(id, _)| MoveTarget::Person { id }),
    }
}
