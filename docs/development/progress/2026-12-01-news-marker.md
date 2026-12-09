# The news marker: the "!" is rare

**Date:** 2026-12-01
**Status:** done. Engine (talk state, protocol view), save v38, web e2e and docs.

Owner's direction (2026-12-01): the "!" over a person, in the street and in rooms, is only for people with something for the player (an ask, or a part in a story), so that it is rare and means something. Until now `PersonRefView.has_news` was true for any topic that tells things not asked this week, which at turn 0 is everyone the player knows: a room was all "!" (`small-fixes-3/party_office.png`).

## What changed

- **The rule** (`mandate-protocol` `characters::news`, the same field, so the street and rooms both follow it). A person has the "!" for, in order (`News`):
  - `Ask`: an open ask of theirs to the player (an offer waiting on an answer, or a promise not yet kept), or a promise whose next step is a word with them (`Need::Talk`);
  - `Arc`: a cast role in a live arc the player knows of (`arc_level` `known` or better, STAGED_ARCS §2). A talk beat's speaker is a cast role (`BeatKind::Talk { with }`), so this covers who holds its conversation beats;
  - `Lead`: a lead in the notebook points to them (unchanged);
  - `Topic`: news. On a topic that tells things (`inform`, no subject needed) and that the player has asked them before, they could now tell something they could not then, and the player does not know it. Someone never asked, or asked with nothing changed since, has none; a new week is not news. Passers-by never.
  - The open question's "familiar and has something on their mind" reason is gone: an ask of theirs is `Ask`; their worry or gossip is not "for you".
- **What a topic could tell** (`mandate-sim` `talk::told_now`): the subjects of the deepest real substance lines that hold now (no subject, no flattery), each at the level the speaker would tell it; empty when only the safe answers hold. Pure, so the view and the conversation agree.
- **Saved: last asked** (`TalkState::told`): per person, per topic that tells things, the day it was last asked and what it could tell then; one entry a (person, topic), replaced on each ask. Recorded after the conversation, so warming them in it is not news. `talk::news_on` compares it with now. Not written while empty, so a game that talks to nobody serializes as before.
- **Save v38** (`told_marker`, nothing to carry): an older save loads with nobody asked, so no "!" for news until someone is asked again. The shape fingerprint is unchanged (its sample game talks to nobody).

## Measurement

`crates/mandate-wasm/tests/markers.rs` `news_is_rare` (`MARKERS_PRINT=1` prints it): 8 Small worlds (seeds 1–8), the share of the people the player knows (`known` or better) with the "!", for a player who only ends turns, and for one who each turn asks up to three people in the party office everything that tells things and takes the arcs' levers (the engaged stand-in). And the party office at turn 0, with the player there.

| | turn 0 | turn 5 | turn 20 |
|---|---|---|---|
| Before, passive | 55/55 (100%) | 55/55 (100%) | 55/55 (100%) |
| Before, talks | 55/55 (100%) | 102/102 (100%) | 203/203 (100%) |
| After, passive | 0/55 (0%) | 1/55 (1.8%) | 1/55 (1.8%) |
| After, talks | 0/55 (0%) | 4/102 (3.9%) | 29/203 (14.3%) |

- The party office at turn 0: before 29/29 people with the "!", after 0/29.
- After, by reason (talks, turn 20): arc 27, ask 7, lead 0, topic 0 (a person may have two). At most 5 in one town.
- The test holds every share at or under 25% and requires some "!" for a player who plays.
- Topic news did not arise in these runs: what a topic can tell changes when the speaker's trust rises, when they come to know the broker, or when a new worry reaches a level the player has not heard. `news_is_new_since_asked_or_a_lead` proves the mechanism directly.

## Tests

- `markers.rs`: `news_is_new_since_asked_or_a_lead` (never asked: the dot; asked: nothing new; a lead; new since asked and not known: `Topic`; known from elsewhere: none; asked again: none; a new week: none), `strangers_and_the_player_have_none`, `news_is_rare`.
- `mandate-sim` `talk::state` tests: `told` is one entry a topic, round-trips, and is not written while empty. `mandate-save` `talk.rs`: `told` survives a save.
- Playwright `markers.spec`: each visible tag's marker matches the words and its shape. A room's quiet dot (`data-icon="dot"`: plain, round, no bubble) is accepted for someone to talk to; a bubble's glyph is "!" exactly for `news`. In a room each tag's marker is the one the engine's view gave that person (`__interior.people`). The room at the start of a game shows dots and is not all "!".
- `interiors.spec` "each room … (screenshots)": the door transition is slowed through the veil's own style (CSSOM, set by a MutationObserver as the veil appears), not `page.addStyleTag`, which the page's CSP refuses. The CSP is unchanged.

- Screenshots (phone, 390 × 844): the party office at turn 0, all dots (`party_office.png`, before: all "!"); a street with a few people, all "can talk" bubbles (`street-markers-phone-*.png`); the door transition now taken (`phone-door-transition.png`).
- Re-recorded web fixtures (`MANDATE_WRITE_FIXTURES=1`, pocket, proposal and room views): only `has_news` moved, true to false (47 people).

## Not done

- A change in the facts of a subject the player already knows at that level (a new top worry, the same "known") is not news: the record keeps subjects and levels, not the facts named. **Decided 2026-12-09 (owner): a new top worry is news** (`docs/design/UI.md`, the street's markers); queued in M6_CHECKLIST (b).
- `interiors-round9.spec`'s comment "the engine's "!" may mark everyone the player knows at the start of a game" is now stale (outside this brief); its forced mix of dots and "!" still tests the two kinds.
