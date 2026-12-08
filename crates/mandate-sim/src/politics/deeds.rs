//! What NPCs did (E4; ENGAGEMENT §4.5; DEC-033 B, DEC-030): a bounded log
//! of the deeds the NPCs' own AI takes, kept by the politics domain, that
//! the `npc_did` condition reads. A scheme (an arc with a `scheme`) advances
//! on these, so what it tells is what people really did, never what a
//! story invents.
//!
//! **Bounded and sorted.** At most [`NPC_DEEDS_CAP`] deeds, oldest first by
//! day (a deed of the same day after those already logged); the oldest go
//! first when it is full.
//!
//! **Where (DEC-098).** Each deed carries the jurisdiction it was done at,
//! and only deeds in the player's focus (`State::focus`) are kept: M7 widens
//! the focus, not this log. Nothing here names an office or a body, and it
//! never reads what the player knows: the log is the same whatever they
//! have learned (DEC-091).

use super::PoliticsState;
use crate::characters::CharacterId;
use crate::world::Jurisdiction;
use mandate_content::condition::NpcDeedKind;
use mandate_core::SimDate;
use serde::{Deserialize, Serialize};

/// How many deeds the log keeps.
pub const NPC_DEEDS_CAP: usize = 200;

/// One thing an NPC did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NpcDeed {
    pub on: SimDate,
    /// Who did it (a politician's character, or the power broker).
    pub by: CharacterId,
    pub deed: NpcDeedKind,
    /// Where it was done.
    pub at: Jurisdiction,
    /// The bill it was about (lobbied on, tabled).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<u32>,
    /// Whom it was done to or with: a colleague lobbied, the broker gone to,
    /// a candidate funded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<CharacterId>,
    /// Whom it was done against: the one a statement was about, the
    /// opponent of a candidate funded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<CharacterId>,
}

impl NpcDeed {
    /// A deed with nothing aimed at yet.
    pub fn new(on: SimDate, by: CharacterId, deed: NpcDeedKind, at: Jurisdiction) -> Self {
        NpcDeed {
            on,
            by,
            deed,
            at,
            policy: None,
            person: None,
            against: None,
        }
    }

    pub fn policy(mut self, p: u32) -> Self {
        self.policy = Some(p);
        self
    }

    pub fn person(mut self, c: CharacterId) -> Self {
        self.person = Some(c);
        self
    }

    pub fn against(mut self, c: CharacterId) -> Self {
        self.against = Some(c);
        self
    }
}

/// Log a deed if it was done in the player's focus (`focus`): after every
/// deed of its day or earlier, the oldest dropped beyond the cap.
pub fn record(st: &mut PoliticsState, focus: &[Jurisdiction], deed: NpcDeed) {
    if !focus.contains(&deed.at) {
        return;
    }
    let i = st.npc_deeds.partition_point(|d| d.on <= deed.on);
    st.npc_deeds.insert(i, deed);
    if st.npc_deeds.len() > NPC_DEEDS_CAP {
        let drop = st.npc_deeds.len() - NPC_DEEDS_CAP;
        st.npc_deeds.drain(..drop);
    }
}

/// The deeds done on or after `since`, oldest first.
pub fn since(st: &PoliticsState, since: SimDate) -> &[NpcDeed] {
    let i = st.npc_deeds.partition_point(|d| d.on < since);
    &st.npc_deeds[i..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::MunicipalityId;

    fn at(m: u32) -> Jurisdiction {
        Jurisdiction::town(MunicipalityId(m))
    }

    #[test]
    fn the_log_is_bounded_sorted_and_kept_for_the_focus_only() {
        let mut st = PoliticsState::default();
        let focus = [at(0)];
        // Outside the focus: never kept.
        record(
            &mut st,
            &focus,
            NpcDeed::new(SimDate(5), CharacterId(1), NpcDeedKind::File, at(1)),
        );
        assert!(st.npc_deeds.is_empty());
        for d in 0..(NPC_DEEDS_CAP as u32 + 50) {
            record(
                &mut st,
                &focus,
                NpcDeed::new(
                    SimDate(10 + d),
                    CharacterId(d),
                    NpcDeedKind::LobbyFor,
                    at(0),
                ),
            );
        }
        // A deed logged late for an earlier day goes in its place.
        record(
            &mut st,
            &focus,
            NpcDeed::new(SimDate(100), CharacterId(9999), NpcDeedKind::TalkTo, at(0)),
        );
        assert_eq!(st.npc_deeds.len(), NPC_DEEDS_CAP);
        assert!(st.npc_deeds.windows(2).all(|w| w[0].on <= w[1].on));
        let i = st
            .npc_deeds
            .iter()
            .position(|d| d.by == CharacterId(9999))
            .unwrap();
        assert_eq!(st.npc_deeds[i - 1].on, SimDate(100));
        assert_eq!(st.npc_deeds[i + 1].on, SimDate(101));
        assert!(
            since(&st, SimDate(250))
                .iter()
                .all(|d| d.on >= SimDate(250))
        );
    }
}
