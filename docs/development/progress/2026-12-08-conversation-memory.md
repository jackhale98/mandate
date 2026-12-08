# Conversations that remember (E13)

**Date:** 2026-12-08
**Status:** done. Lines carry a priority, can be said once, and can follow other lines. Two new conditions read what the player did and how their asks turned out, and `remembers` gives `$count`. There are 37 new reactive and story lines. Save v51 (a no-op step at key 50). The pins were re-recorded.

Design: ENGAGEMENT §4.8 and its E13 entry; DEC-041, DEC-053, DEC-054, DEC-097, DEC-098.

## What was built

### Lines (`mandate-content/src/conversation.rs`)
`TalkLineDef` gains three fields, all optional in content:
- `priority` (0–3, default 0): 0 for fallbacks and lines with no condition, 1 for conditioned lines, 2 for reactive lines (they must test `player_did`, `ask_outcome` or `remembers`), 3 for story beats;
- `once`: `none` (default), `speaker` (once per speaker) or `run` (once in the career);
- `after`: line ids that must have been heard first (from anyone).

Validation: priority at most 3; a fallback is priority 0 and never once; `after` names real lines, not itself, with no cycle; each deed a line tests has its `talk-deed-*` message and `talk-ask` exists when an ask is tested. `talk.heard_once_cap` (400) bounds the memory.

### Selection (`mandate-sim/src/talk/reply.rs`)
For each part:
1. gather the lines whose `when` holds;
2. drop spent once-lines and lines whose `after` is unmet;
3. apply the repetition guard across every priority;
4. keep the highest priority left and draw by weight with the existing keyed draw.

Openers and the greeting use the same rule. No new random draws, so the number of draws per part is unchanged.

### Memory (`mandate-sim/src/talk/state.rs`)
`TalkState.heard_once: Vec<HeardOnce { line, speaker, on }>` is sorted by (line, speaker) and bounded by the cap: the oldest goes first. It records lines that are `once` or named in some `after` (speaker set only for `once: speaker`). It is absent from saves while empty.

### Conditions (content `condition.rs`, sim `condition.rs`)
- `player_did { deed, within_days, scope }`: deed is vote, statement, town_hall, canvass, arrive, talk, introduce or casework. Scopes:
  - `speaker`: their bill, their casework, a talk with them, arriving at their workplace;
  - `speaker_home`: their neighbourhood;
  - `here`: the player's place, or else their neighbourhood.

  It gives `$deed_key`, `$days` and `$count`, plus `$law_key` and `$vote` for a vote and `$law_key` for a bill. It reads the deed log and today's deeds from the event log.
- `ask_outcome { slot, status: accepted|kept|broken, within_days }`: the latest ask the person made. Gives `$ask_key` (`talk-ask`, which selects on `$ask_template`, with a fallback for asks added later), `$ask_template` and `$days`.
- `remembers` now gives `$count`.

### Content
- Existing lines: conditioned non-fallbacks are now priority 1 (324 lines). In practice this changes only closers, where unconditioned closers no longer compete with conditioned ones.
- 37 new lines in `lines.jsonc` ("Conversations that remember") and `talk.ftl`:
  - 9 openers and 28 substance lines, all in small talk except one in favours;
  - story beats: the first kept ask, then the neighbours told; the broken ask, then mended.
- Of the 265 non-fallback substance lines, 28 (10.6%) are priority 2 or 3 (8.2% of all substance lines).
- No reactive line is in an informing topic or in support or pitch, where it would displace the lines that teach or answer.

### `mandate-cli talk --coverage`
C5's `talk` command never merged, so this is the current equivalent and carries only E13's columns. It plays bot careers on small worlds:
- `once_violations`: a gate, must be 0;
- `reactive_share` and `line_repeat_rate`: reported;
- `probe_reactive_share`: each turn, for everyone present the player has talked to before, the greeting and a small-talk reply, read without changing anything.

The probe exists because the bots never make small talk and the greeting is not logged.

## Results: 16 seeds × 5 years, strategies mixed and explorer_coalition
| | value |
|---|---|
| once_violations | **0** |
| reactive_share (logged talks) | 0.0: the bots talk on support (1,402 of 2,231 in a 4-seed run), fundraising and lobbying, never small talk |
| probe_reactive_share | **0.781** (mixed 0.93, explorer_coalition 0.769; 22,369 probes) |
| line_repeat_rate | 0.742 (mixed 0.928, explorer_coalition 0.623) |

The probe's reactive lines are led by `remember.kept` (25% of probes), `did.introduce.home` (15%), `remember.lobbied` (14%) and `remember.broke` (11%). The `remembers` lines have no window, so a long memory keeps them true, and the bots bring in many bills. This is reported, not tuned (end-of-M6 pass): a window or lower priority on the `remembers` lines would bring the share toward the 25% target.

## Tests
- `mandate-save/tests/talk_memory.rs`:
  - the highest priority wins after the guard;
  - a once-line is not repeated in its scope, and `after` waits;
  - once-lines in real talks;
  - each `player_did` scope;
  - `ask_outcome` accepted, kept and broken;
  - `$count`;
  - `heard_once` bounded.
- `talk_lines.rs::every_memory_line_renders_in_four_towns`: every priority ≥2 line renders in four towns with no missing argument.
- The state.rs unit test checks that `heard_once` stays sorted and bounded.

## Pins, determinism, size
- Outcomes move: closers now prefer conditioned lines, and the stand-in games of the draft and the spine proof talk. `scripts/repin.sh` re-recorded:
  - the spine proof (PINS and BEFORE_ARCS);
  - five test seeds;
  - the v18 fixture;
  - the shape fingerprint;
  - the card fixtures and `draft_3.json` (`MANDATE_WRITE_FIXTURES=1`): seed 3's draft now opens on another candidate. The draft test fails first at its known seed-`AHEAD` assertion (`draft.rs:223`, failing before this work), so the fixture was written with that assertion lifted locally (not committed).
- Other fixtures re-recorded the same way: `card/passage_impact`, `card/with_impact`, `exchange/*` and `pocket/character-former`.
- Two `mandate-wasm` tests now fail on namesakes in the changed worlds, not on anything this work says:
  - `talk.rs::exchanges_leak_nothing_hidden`: the unknown "Vic Achter" is a substring of the heard-of "Vic Achterfield";
  - `talk_note26.rs::no_nonsense_pairing_is_offered`, seed 11: speaker 1293 and subject 1117 are both "Toma Novak".

  Both tests are outside this task's files, so they are left for the lead.
- Native = WASM: `scripts/wasm-parity.sh` gives 18 cases equal and the node case equal. The web draft and card parity tests pass.
- `determinism --seed 2026 --turns 80`: run A = run B = save/load/continue.
- Engine: 9,629,791 bytes raw and 2,694,817 gzipped, against 9,592,901 and 2,683,914 on the base: +36,890 raw, +10,903 gzipped. The budget is 9,961,472.

## Left
- The web client shows lines as before (out of scope); `$ask_key` resolves through `_key` like other keys.
- The deed log keeps 120 deeds (`asks.deeds_kept`), and arrivals fill it, so a long window can miss older deeds.
- E12 should check `reactive_share` over player-like careers; for now the probe stands in.
