//! Conversation state (player domain, M6_ENGINE_CONTRACTS §3.7): the
//! repetition guard's memory of lines used, the log of recent exchanges,
//! and the half slot left over from a conversation.

use super::AboutRef;
use crate::characters::CharacterId;
use crate::player::knowledge::{Lead, Level, Subject};
use crate::world::PlaceId;
use mandate_content::conversation::{TalkLineDef, TalkOnce, TalkPart};
use mandate_content::{ContentBundle, ContentKey};
use mandate_core::{IdAllocator, SimDate, define_id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

define_id!(
    /// One conversation (an exchange) the player had.
    ExchangeId
);

/// A line someone used with the player (or heard at a place), and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsedLine {
    pub line: ContentKey,
    pub on: SimDate,
}

/// One part of a reply as spoken: the line, its Fluent key, and the
/// arguments it was spoken with (names and numbers captured then, so the
/// exchange reads the same later; facts, not prose).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpokenLine {
    pub part: TalkPart,
    pub line: ContentKey,
    pub key: String,
    pub args: Vec<(String, String)>,
}

/// A conversation the player had.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Exchange {
    pub id: ExchangeId,
    pub on: SimDate,
    pub speaker: CharacterId,
    pub place: Option<PlaceId>,
    pub topic: ContentKey,
    pub about: Option<AboutRef>,
    /// The reply, in order (opener, quote, substance, closer).
    pub parts: Vec<SpokenLine>,
    /// What the player learned from it (only what was new).
    pub learned: Vec<(Subject, Level)>,
    /// Leads it opened.
    pub leads: Vec<Lead>,
    /// The speaker's discretion cap at the time (a repeat teaches only if
    /// it rose: the relationship changed).
    pub cap: Level,
    /// Asked the same thing of the same person earlier this week.
    pub repeat: bool,
    /// How the speaker's opinion of the player moved (−: cooler, +: warmer).
    pub opinion: f32,
    /// A mechanic's outcome key (`outcome-talk-…`) and its arguments.
    pub outcome: Option<String>,
    pub outcome_args: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TalkState {
    pub ids: IdAllocator,
    /// The repetition guard: lines each person has used with the player,
    /// newest last, at most `talk_params.memory_lines` per person.
    #[serde(with = "mandate_core::serde_util::map_as_pairs")]
    pub used: BTreeMap<CharacterId, Vec<UsedLine>>,
    /// The same guard for overheard talk, per place (DEC-093: chatter
    /// follows the same rule). Recorded on arrival by the overheard producer.
    #[serde(with = "mandate_core::serde_util::map_as_pairs")]
    pub heard_at: BTreeMap<PlaceId, Vec<UsedLine>>,
    /// Recent exchanges, oldest first (capped at `talk_params.log_cap`):
    /// the notebook's "where and when".
    pub log: Vec<Exchange>,
    /// The turn in which a conversation left half a slot unspent (the next
    /// conversation that turn uses it). A turn stamp, so a new turn needs
    /// no reset.
    pub half_slot: Option<u32>,
    /// Per person, what each topic that tells things could tell when the
    /// player last asked it of them ([`super::told_now`]): the name tag's
    /// "!" for news is what they could tell now that is not in it (owner,
    /// 2026-12-01). One entry a (person, topic), replaced on each ask;
    /// absent while nobody has been asked (save v38).
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "mandate_core::serde_util::map_as_pairs"
    )]
    pub told: BTreeMap<CharacterId, Vec<Told>>,
    /// Lines the player has heard that are said only once or that other
    /// lines follow (ENGAGEMENT §4.8): sorted by (line, speaker), the
    /// speaker given only for a line said once by each speaker. Bounded at
    /// `talk_params.heard_once_cap` (the oldest goes first, so after years
    /// a once-only line may return). Absent while empty (save v51).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heard_once: Vec<HeardOnce>,
}

/// A line remembered as heard (`TalkState::heard_once`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeardOnce {
    pub line: ContentKey,
    /// Who said it, for a line said once by each speaker (`None`: anyone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<CharacterId>,
    pub on: SimDate,
}

/// What a topic that tells things could tell when the player last asked it
/// of someone: each subject at the level they would tell it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Told {
    pub topic: ContentKey,
    pub on: SimDate,
    pub tells: Vec<(Subject, Level)>,
    /// The worry named for each worry subject it told (the town's, a
    /// neighbourhood's: its felt top worry then, `super::worry_named`), so
    /// a new top worry is news even at a level the player holds (owner,
    /// 2026-12-09). Absent while none (save v63).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub worries: Vec<(Subject, ContentKey)>,
}

impl TalkState {
    /// An exchange by id.
    pub fn exchange(&self, id: ExchangeId) -> Option<&Exchange> {
        self.log.iter().find(|e| e.id == id)
    }

    /// Lines a person has used with the player, newest last.
    pub fn used_by(&self, person: CharacterId) -> &[UsedLine] {
        self.used.get(&person).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// What a topic could tell when the player last asked it of a person.
    pub fn told(&self, person: CharacterId, topic: &str) -> Option<&Told> {
        self.told.get(&person)?.iter().find(|t| t.topic == topic)
    }

    /// Remember what a topic could tell as the player asked it of a person
    /// (the entry for the pair is replaced).
    pub fn record_told(&mut self, person: CharacterId, told: Told) {
        let v = self.told.entry(person).or_default();
        v.retain(|t| t.topic != told.topic);
        v.push(told);
    }

    /// Exchanges with a person in a week (day number / 7), oldest first.
    pub fn this_week(&self, person: CharacterId, week: u32) -> impl Iterator<Item = &Exchange> {
        self.log
            .iter()
            .filter(move |e| e.speaker == person && e.on.0 / 7 == week)
    }

    /// Remember the lines a person just used (capped, oldest dropped first).
    pub fn record_used(
        &mut self,
        person: CharacterId,
        lines: &[ContentKey],
        on: SimDate,
        cap: usize,
    ) {
        let v = self.used.entry(person).or_default();
        for l in lines {
            v.retain(|u| &u.line != l);
            v.push(UsedLine {
                line: l.clone(),
                on,
            });
        }
        let over = v.len().saturating_sub(cap.max(1));
        v.drain(..over);
    }

    /// Record the overheard lines drawn at a place this week (the overheard
    /// producer calls this on arrival; capped like `used`).
    pub fn record_heard(&mut self, place: PlaceId, lines: &[ContentKey], on: SimDate, cap: usize) {
        let v = self.heard_at.entry(place).or_default();
        for l in lines {
            if v.iter().any(|u| &u.line == l && u.on.0 / 7 == on.0 / 7) {
                continue;
            }
            v.retain(|u| &u.line != l);
            v.push(UsedLine {
                line: l.clone(),
                on,
            });
        }
        let over = v.len().saturating_sub(cap.max(1));
        v.drain(..over);
    }

    /// Overheard lines heard at a place before a week (the draw avoids them
    /// while alternatives exist; views and commands agree).
    pub fn heard_before(&self, place: PlaceId, week: u32) -> Vec<&ContentKey> {
        self.heard_at
            .get(&place)
            .map(|v| {
                v.iter()
                    .filter(|u| u.on.0 / 7 < week)
                    .map(|u| &u.line)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether the player has heard this line (from anyone).
    pub fn heard(&self, line: &str) -> bool {
        let i = self.heard_once.partition_point(|h| h.line.as_str() < line);
        self.heard_once.get(i).is_some_and(|h| h.line == line)
    }

    /// Whether a line said only once has been said in its scope (by this
    /// speaker, or by anyone in the run).
    pub fn spent(&self, line: &TalkLineDef, speaker: CharacterId) -> bool {
        match line.once {
            TalkOnce::None => false,
            TalkOnce::Run => self.heard(&line.id),
            TalkOnce::Speaker => self.find(&line.id, Some(speaker)).is_ok(),
        }
    }

    /// Whether a line may be said now as far as memory goes: not spent, and
    /// every line it follows heard.
    pub fn allows(&self, line: &TalkLineDef, speaker: CharacterId) -> bool {
        !self.spent(line, speaker) && line.after.iter().all(|a| self.heard(a))
    }

    fn find(&self, line: &str, speaker: Option<CharacterId>) -> Result<usize, usize> {
        self.heard_once
            .binary_search_by(|h| (h.line.as_str(), h.speaker).cmp(&(line, speaker)))
    }

    /// Remember a line as heard (kept sorted; over `cap`, the oldest goes).
    pub fn record_heard_once(
        &mut self,
        line: &str,
        speaker: Option<CharacterId>,
        on: SimDate,
        cap: usize,
    ) {
        match self.find(line, speaker) {
            Ok(i) => self.heard_once[i].on = on,
            Err(i) => self.heard_once.insert(
                i,
                HeardOnce {
                    line: line.to_string(),
                    speaker,
                    on,
                },
            ),
        }
        while self.heard_once.len() > cap.max(1) {
            // The oldest; of equals, the first in (line, speaker) order.
            let Some((i, _)) = self
                .heard_once
                .iter()
                .enumerate()
                .min_by_key(|(i, h)| (h.on, *i))
            else {
                break;
            };
            self.heard_once.remove(i);
        }
    }

    /// Remember the lines a speaker just said that memory needs: those said
    /// only once and those other lines follow (`TalkLineDef::remembered_once`).
    pub fn record_said(
        &mut self,
        content: &ContentBundle,
        speaker: CharacterId,
        lines: &[ContentKey],
        on: SimDate,
    ) {
        let cap = content.talk.heard_once_cap as usize;
        for id in lines {
            let Some(l) = content.talk_lines.iter().find(|l| &l.id == id) else {
                continue;
            };
            if !l.remembered_once(content) {
                continue;
            }
            let who = (l.once == TalkOnce::Speaker).then_some(speaker);
            self.record_heard_once(id, who, on, cap);
        }
    }

    pub(crate) fn push(&mut self, e: Exchange, cap: usize) {
        self.log.push(e);
        let over = self.log.len().saturating_sub(cap.max(1));
        self.log.drain(..over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn used_lines_are_capped_and_newest_last() {
        let mut t = TalkState::default();
        let p = CharacterId(3);
        let k = |s: &str| s.to_string();
        t.record_used(p, &[k("a"), k("b"), k("c")], SimDate(1), 3);
        t.record_used(p, &[k("a"), k("d")], SimDate(2), 3);
        let v: Vec<&str> = t.used_by(p).iter().map(|u| u.line.as_str()).collect();
        assert_eq!(v, ["c", "a", "d"]);
        t.record_heard(PlaceId(1), &[k("x")], SimDate(3), 4);
        t.record_heard(PlaceId(1), &[k("x"), k("y")], SimDate(4), 4);
        assert_eq!(t.heard_at[&PlaceId(1)].len(), 2);
        assert!(t.heard_before(PlaceId(1), 0).is_empty());
        assert_eq!(t.heard_before(PlaceId(1), 1).len(), 2);
    }

    #[test]
    fn heard_once_stays_sorted_and_bounded() {
        let mut t = TalkState::default();
        let (a, b) = (Some(CharacterId(2)), Some(CharacterId(1)));
        t.record_heard_once("line.c", None, SimDate(1), 4);
        t.record_heard_once("line.a", a, SimDate(2), 4);
        t.record_heard_once("line.a", b, SimDate(3), 4);
        t.record_heard_once("line.b", None, SimDate(4), 4);
        // Again: the date moves, nothing is added.
        t.record_heard_once("line.c", None, SimDate(5), 4);
        let keys: Vec<(&str, Option<CharacterId>)> = t
            .heard_once
            .iter()
            .map(|h| (h.line.as_str(), h.speaker))
            .collect();
        assert_eq!(
            keys,
            [
                ("line.a", b),
                ("line.a", a),
                ("line.b", None),
                ("line.c", None)
            ]
        );
        assert!(t.heard("line.a") && t.heard("line.c") && !t.heard("line.d"));
        // Over the cap the oldest goes (line.a by speaker 2, day 2).
        t.record_heard_once("line.0", None, SimDate(6), 4);
        assert_eq!(t.heard_once.len(), 4);
        assert!(t.find("line.a", a).is_err());
        assert!(t.find("line.a", b).is_ok());
        assert!(
            t.heard_once
                .windows(2)
                .all(|w| (&w[0].line, w[0].speaker) < (&w[1].line, w[1].speaker))
        );
        for i in 0..50u32 {
            t.record_heard_once(&format!("line.x{i}"), None, SimDate(10 + i), 4);
        }
        assert_eq!(t.heard_once.len(), 4);
        assert!(t.heard_once.windows(2).all(|w| w[0].line < w[1].line));
        let j = serde_json::to_string(&t).unwrap();
        let back: TalkState = serde_json::from_str(&j).unwrap();
        assert_eq!(back, t);
        assert!(
            !serde_json::to_string(&TalkState::default())
                .unwrap()
                .contains("heard_once"),
            "absent while empty"
        );
    }

    #[test]
    fn talk_state_round_trips() {
        let mut t = TalkState::default();
        t.record_used(CharacterId(1), &["line.a".into()], SimDate(4), 12);
        t.half_slot = Some(7);
        let empty = serde_json::to_string(&t).unwrap();
        assert!(!empty.contains("told"), "not written while empty");
        t.record_told(
            CharacterId(1),
            Told {
                topic: "topic.who_runs".into(),
                on: SimDate(4),
                tells: vec![(
                    Subject::Broker {
                        town: crate::world::MunicipalityId(0),
                    },
                    Level::Heard,
                )],
                worries: Vec::new(),
            },
        );
        t.record_told(
            CharacterId(1),
            Told {
                topic: "topic.who_runs".into(),
                on: SimDate(5),
                tells: Vec::new(),
                worries: Vec::new(),
            },
        );
        assert_eq!(t.told[&CharacterId(1)].len(), 1, "one entry a topic");
        assert_eq!(
            t.told(CharacterId(1), "topic.who_runs").unwrap().on,
            SimDate(5)
        );
        let j = serde_json::to_string(&t).unwrap();
        let back: TalkState = serde_json::from_str(&j).unwrap();
        assert_eq!(back, t);
    }
}
