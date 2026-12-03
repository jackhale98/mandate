# Mark follow-ups: a story's credit for the run; the pocket's border check restored

**Date:** 2026-12-02
**Status:** done. Two follow-ups of `2026-12-02-your-mark.md` ("Not done": a story's credit needs its beats in the log) and `2026-12-02-deflake.md` ("Left": the pocket check of M6_CHECKLIST note 25). Save v44; no outcome changes.

Design: DEC-054 (facts and keys), DEC-041 (determinism), DEC-109 (arcs), DEC-098 (no office named; the player's focus asked for).

## A story's credit for the whole run

**Before.** The card's "What you changed" and the turn's "Your mark" credited a story to the player when its exit read a law of theirs, or when the log still held a beat of the run the player did (`policy::backing::hand_in_arc`). A beat is `Routine` and leaves the log after four years (`spine::prune::ROUTINE_DAYS`), so on a long run's card such a story was dropped. The exit itself stays: the Legacy record's `ArcEnded` entry holds the event (and the chain behind it, a law's enactment included) for the act, and an exit is `Notable` (twelve years) anyway.

**Where the part is recorded.** On the act, not the arc's summary: `ActState::hands`, the arc runs the player did a beat of, sorted, written by the Legacy record (`legacy::observe`) as it reads each turn's events. Three reasons:

- `arcs.past` keeps the last 40 summaries (`PAST_CAP`), so a part kept there would not last the run either, and keeping credited summaries past the cap would change what `ArcsState::last_turn` reads (arc mechanics);
- the arcs system reads no log (`Reads` has none), and the part is a fact of the log's causes (the beat's nearest root is a player command, letting a decision pass excepted);
- the Legacy record is the one reader that sees every event before pruning (nothing past its cursor goes by age), so it notes the part as it happens ("when the player acts in it"), whatever the run's length.

**Changed.**

- `policy::backing`: `hand_of(log, event)` (the arc an event is the player's beat of, if one); `hand_in_arc` uses it; `had_hand(state, arc)`: the record's note, else the beats the log keeps (a beat of the turn not yet read, or a save from before v44).
- `legacy::observe`: notes `hand_of` of each event it reads into `ActState::hands`.
- `mandate_protocol::mark`: story lines ask `had_hand`.
- Save v44 (`ActState::hands`, absent while empty); migration `arc_hands` (nothing to carry: an older save credits the beats its log still keeps). The state-shape fingerprint is unchanged (the sample game does no beat).

## The pocket follows a walk by keys across a border (note 25)

Restored in `keyboard-walk.spec.ts`, "held arrows walk the player; …": having walked across a border, the pocket names the neighbourhood the label names. As restored:

- the border is one leading **out of home's neighbourhood** (`findBorder(page, true)`): the original's branch for a walk into home's own neighbourhood expected "Home", which is wrong when the engine had already followed an earlier walk onto other streets, so the branch is gone rather than loosened;
- it waits for the street to send its move (`walkedByKeys` cleared, the rest rule), not a fixed 1.2 s, then opens the pocket and waits for the engine's answer (up to 10 s), and checks the label still names the far side.

The race behind the flake was the one the deflake work fixed (the late answer to the street's own move stood the player back across the border; `ownMove`).

## Tests

- `mandate-wasm/tests/player_mark.rs`: new `a_story_the_player_had_a_hand_in_is_credited_on_the_card_for_the_whole_run` (the sinkhole seen through by the engaged stand-in; the record notes the run at the turn's end; passive turns until the log keeps no beat of it and the exit is more than four years old; the card after stepping away names it by its headline, "You had a hand in how it ended", dated the day it ended). Fails with the log-only check (no story line on the card). `a_passive_player_s_card_names_nothing` also checks the record notes no run.

## Measured

| Check | Result |
|---|---|
| `cargo test -p mandate-wasm --all-features --test player_mark` | 6 passed (the new test fails with the log-only check: no story line on the card) |
| `cargo test --workspace --all-features --no-fail-fast` | 1,320 passed, 0 failed, 14 ignored (run in two parts: the first hit its 90-minute limit on a machine at load 15 to 27, after 1,290; the rest of `mandate-worldgen`'s tests run after) |
| `scripts/repin.sh` | the spine proof's state hash moved for the four games whose player does a story's beat (2026 mixed, 2026 mixed+prison, 7 corrupt, 31 explorer_legislator); every event stream hash and count unchanged, so no outcome moved; idle games, seeds, shape fingerprint, geography and fixtures unchanged |
| state-shape fingerprint | `770991cb8ca7cecf`, unchanged; version 43 → 44 |
| `determinism --seed 2026 --turns 80` | one hash (`9918d6b4…`) twice and through save and load |
| clippy `--workspace --all-targets -- -D warnings`, `cargo fmt --check` | clean (`--all-features` too) |
| Engine (`scripts/build-wasm.sh`) | 9,871,216 bytes raw, 2,703,635 gzipped (+1,336 raw over the base build); budget 9,961,472 |
| `keyboard-walk.spec.ts --repeat-each 20 --workers 4`, both projects, a build of this branch | twice (before and after merging be3894c): 80 passed each time, 0 failed (the phone project skips the spec: keyboard walking is desktop-only); load average 9 to 27 on 4 cores with cargo tests running |
| the restored test alone, `-g "held arrows" --repeat-each 40 --workers 4` | 40 passed, 0 failed (load 12 to 14) |
| restored check, total | 80 runs, 0 failures |

The restored check does not itself reproduce the race at this load: against a build without the `ownMove` guard it passed 20 of 20 (it waits for the label to name the near side before walking, which gives an earlier move time to be answered). The deflake work's own test ("walking on before the engine answers …") is the one that fails without the guard (10 of 10).

## Not done

- The door check of note 25 ("walk up to a door, Enter, the place panel opens", `test.fixme`) is still set aside.
- A beat is credited for the run, but a story still needs its exit in the player's focus when the card is read (as before).
- The full browser suite was not run: nothing a spec reaches moved (the card's story line differs only in runs longer than four years after a story; the card and passage fixtures are unchanged).
- AGENT_CONTEXT, OVERVIEW, EXTENDING and TEST_STRATEGY still say save v43 (outside this task's files).
