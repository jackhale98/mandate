# NPC schemes in parallel and the next-move view (E4)

**Date:** 2026-12-08
**Status:** ENGAGEMENT E4 built. NPC schemes are staged arcs that move on what NPCs really did: a bounded NPC deeds log and the `npc_did` condition. Two schemes ship, the rival's and the broker's. Each runs beside the other arcs, outside the director's cap. Once the player knows the schemer's plans at `known`, the arc view and the story show the scheme's next move. Below `known` the player sees a lead. Save v53, with a no-op step at key 52. The ≥75% gate is met, but only by the broker's scheme. The rival's scheme is raised in 1 career of 12 and advances in none. Numbers and the reason are below.

Design: `docs/design/ENGAGEMENT.md` §4.5 and E4; `docs/design/STAGED_ARCS.md`; DEC-033 B, DEC-041, DEC-053, DEC-054, DEC-091, DEC-096, DEC-098, DEC-109.

## What was built

- **The NPC deeds log** (`mandate-sim/src/politics/deeds.rs`; `PoliticsState::npc_deeds`, save v53).
  - Each entry is a deed: `NpcDeed { on, by, deed, at: Jurisdiction, policy, person, against }`.
  - Deeds are recorded only where the player's focus is (`state.focus()`).
  - The log is sorted by day and capped at 200, dropping the oldest first.
  - The NPC/politics domain writes it:
    - the AI's lobbying (`lobby_for` / `lobby_against`, with the bill and the colleague);
    - bills tabled (`file`);
    - the AI's broker action: `talk_to` the broker, or a `statement` against them;
    - the broker's rumour (a `statement` against its target);
    - the broker's backing (`endorse`, once a race) and their money behind a rival (`fund`).
  - It does not read E13's player deed log.
- **`npc_did`** (`Condition::NpcDid`): fields `slot` / `role`, `deed`, `target`, `with`, `within_days` and `at`.
  - `target` is `any`, `player`, `player_bill` or `player_ally`, where an ally's opinion of the player is ≥ 20.
  - `at` is `same` (the default) or `any`.
  - It matches the latest deed in the window. The player's own deeds never match.
  - On a match it names the person the deed was aimed at (`deed_person`).
- **Schemes** (`ArcDef::scheme { schemer, plans }`, `StageDef::move_key`, the beat effect `learn_plans`).
  - The schemer must be a required person role.
  - A scheme is never standing or an opportunity.
  - It is not counted against `director.arcs_active` and does not hold the director's quiet.
  - `learn_plans` is the one way a scheme teaches: it posts `Effect::Learn` for the plans' subject.
- **The rival's scheme** (`content/base/arcs/rival_scheme.jsonc`):
  - *watching* → *against* (lobbying against the player's bill) or *courting* (lobbying the player's ally) → *bid* (a bill or the broker), between campaigns.
  - Exits: *called_out*, *held*, *outflanked*, and the hidden *overtaken* and *dropped*.
- **The broker's scheme** (`content/base/arcs/broker_scheme.jsonc`):
  - *dealing* → *favours* (members go to the broker) → *pressure* (a rumour, money or backing).
  - Exits: *kept*, *tipped*, and the hidden *dropped* and *settled*.
- **The next-move view** (`mandate-sim/src/arcs/scheme.rs::next_move`; protocol `ArcNextMoveView` on `ArcView.next` and `StorylineView.next`).
  - The first edge out of the current stage that reads the schemer's own deed gives the move: the stage, the `move_key` line, the deed, and the likely target.
  - The likely target is the edge's `with`. Otherwise it is the player, their latest bill under consideration, or their warmest official ally there.
  - The window runs from the edge's days in the stage (never before today) until the stage's time edge.
  - The view is gated on the ledger: from `known` the move shows; below it, a lead. It stores nothing and changes nothing.
  - A scheme's arc level starts from the plans' level, and an ended scheme is on record only from `known`.
  - `arc_stories` now gates storylines the same way, live or ended. Hidden stages are left out below `detailed`, except a scheme's, which are what the player knows of it. A scheme's title takes the run's own arguments, so it names the schemer.
- **Web:**
  - The arc sheet has a "What they will likely do next" section (`arc-next-move`, styled in `notebook.css`). It shows the move as a sentence, which wraps in full at 320 px, then "Likely <from> – <until>" and whom the move is aimed at.
  - A known scheme's card in the story sheet has the same line (`story-next-move`).
- **Legacy:** an arc that ends in a hidden exit is not put on the career record (`legacy.rs`).

## Measured (`mandate-cli story --metrics --seed 1 --seeds 12 --years 5`, the mixed bot)

- **A scheme stage outside a campaign:** 12/12 careers (100%), against a gate of ≥75%. All of these are the broker's scheme (*dealing* → *favours* → *pressure*). A scheme was live outside a campaign in 12/12 too.
- **Scheme stages a career:** median 9 (7–11). The deeds log reached its cap of 200 in every career.
- **Deeds a career** (seed 1): 81 `lobby_for`, 91 `lobby_against`, 74 `talk_to`, 22 `endorse`.
- **The rival's scheme** was raised in 1/12 careers (seed 3, *watching*) and advanced in none. The named rival is usually the runner-up and holds no post between campaigns, so takes no NPC turns. The rival's own deeds were 1–3 `talk_to` a career. Not tuned, per the brief. See the follow-up below.
- `arc_templates_raised`: median 10.5 (6–15). The director's "6 storylines" and its start draw are as they were.

## Tests

- `mandate-save/tests/schemes.rs`:
  - K6: a player who knows both schemers' plans and one who knows nothing produce the same world, minus the ledger, and the same scheme stages on the same days. Seeds 5, 61 and 2026, 720 days each.
  - Run A = run B = save, load and continue, with deeds and schemes in the save.
  - The log is bounded and sorted.
- `mandate-wasm/tests/schemes.rs`:
  - Plans unknown: no view and no storyline.
  - Heard: a lead, with no move and no story.
  - Known and detailed: the move, matching its stage, its line, its deed and its window, in the arc view and the storyline.
  - Asking for the views writes nothing.
  - The web fixtures `arc-scheme.json`, `arc-scheme-heard.json` and `story-scheme.json`.
- `mandate-sim` `politics::deeds` unit test.
- `mandate-worldgen/tests/conditions.rs`: `npc_did` is evaluated in the synthetic state. An empty log holds nothing. The schemer's statement against the player holds. Another kind, or the player's bill, does not. `at: any` holds.
- Tests moved by the change:
  - `story_gaps.rs` "a quiet home": a scheme run neither fills the place nor breaks its quiet, as the director reads it.
  - `arc_pacing.rs`: the developer's seed was re-chosen by search, 2 → 10, with a dated comment.
  - `tests/seeds.json`: `seeds refresh` moved `draft_paper_with_five_people` 138 → 175 and `favour_called_on_a_bill_taken_up` 20 → 24.
- Re-recorded with `scripts/repin.sh`:
  - the save fingerprint, `(53, "f68fc023ff4a2abd")`;
  - the v18 golden;
  - the spine proof's `PINS`.
  - The proof's no-arc games (`BEFORE_ARCS`) keep every event-stream digest. Only their state digests moved, because of the deeds log. The log alone changes nothing that happens.
- Web:
  - `ArcSheet.test.tsx`: the next move, and the lead with no move.
  - `StorySheet.test.tsx`: the next move on a scheme's card only.
- Screenshots at the iPhone 13's size (390 px, 3x) and at 320 px: `docs/development/progress/img/scheme-*.png`, from `web/e2e/scheme-shots.spec.ts` with `SCHEME_SHOTS=<dir>`. The story and arc answers in them are the engine's fixtures, swapped in, because a known scheme takes a career to reach.

## WASM

The web engine is 9,636,884 bytes raw (2,698,501 gzipped). The base commit 8f8a65a, built the same way, is 9,592,901 bytes, so this change adds 43,983 bytes. That leaves 324,588 bytes under the 9,961,472-byte budget.

## Save

v53. The migration step at key 52 (`npc_deeds`) is a no-op. Keys 50 and 51 hold placeholder no-op steps (`held_for_merge`) on this branch only: the v51 and v52 branches own those formats, and without the placeholders no older save, the v17 and v18 fixtures included, could reach v53. At the merge, their steps replace these two lines.

## Left

- The rival's scheme rarely runs, because the rival takes no turns out of office. Either the named rival should act between campaigns, or the scheme should cast an `oppose_player` NPC who holds a post. That is a balance and AI change for the M6 tuning pass.
- The P1 content of ENGAGEMENT §4.5 (a stake and a bill touching it) is not built. The broker's scheme tells the moves the broker already makes.
