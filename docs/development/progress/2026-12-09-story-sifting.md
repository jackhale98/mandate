# Story sifting, first patterns (W3.4)

**Date:** 2026-12-09
**Status:** done, except the director (a follow-up, below). Patterns are content (`content/base/sift.jsonc`, kind `sift_patterns`), validated with the one condition language, and matched over the causal spine's log. The press runs a sifted story; a person bound in a match mentions it in their greeting; "Why?" on a sifted story opens the chain of its match. Save v55 (v54 held for vote-on-impact; renumbered at merge). The pins were re-recorded: outcomes change on purpose (the press runs more stories).

Design: CAUSAL_SPINE.md §8 items 1–4; IMPLEMENTATION_PLAN W3.4; DEC-041, DEC-053, DEC-054, DEC-091/108 §8, DEC-098.

## The content type (`mandate-content/src/sift.rs`)

```jsonc
{ "id": "sift.word_kept",
  "roles": [ { "id": "asker", "kind": "person" } ],           // person | town | bill; `player` is bound from the start
  "steps": [                                                 // 1–8, a chain along the spine
    { "test": [ { "type": "event", "kinds": ["ask_offered"] } ], "bind": { "asker": "actor" } },
    { "test": [ { "type": "event", "kinds": ["ask_accepted"] }, { "type": "event_by", "by": "player" } ],
      "via": "continues" },                                  // `within` (hops, default 1) and `via` (a link type)
    { "test": [ { "type": "event", "kinds": ["ask_resolved"], "detail": ["kept"] } ], "via": "ended" } ],
  "beside": [ ],                                             // not linked: same role, within days or terms
  "press": { "about": "player", "score": 0.5 },              // optional: headline-sift-<stem>, story-sift-<stem>
  "talk": { "tellers": ["asker"] } }                         // optional: talk-sift-<stem>
```

- **Steps as data.** A step's `test` is a list of `Condition`s read with the event as its focus. Three conditions are new:
  - `event`: its kind (`kind_key`), and optionally a detail word (a race `won`/`lost`, an ask's outcome, a works' stage, a case's stage, a career's end);
  - `event_by`: chosen by the player (optionally one of these acts) or by someone (optionally binding them to a role, or requiring the one bound);
  - `sifted` (talk lines): the speaker is bound, as a teller, in a recent match of these patterns.
  `ConditionUse::Sift` provides the event and refuses state conditions ("a pattern reads what happened, never the world as it is now"); every other use refuses `event`/`event_by`.
- **Bindings.** `bind` maps a role to an event facet: `person` (the politician the event names, else its actor), `actor` (the first `Actor` cause, else the player for a player act), `town` (the municipality or jurisdiction it names, a fault's hood's town), `bill` (the policy it names). A role bound again must bind the same thing.
- **Beside the chain.** `beside` entries are events after the chain, within `within_days` (1–7300) or `within_terms` (1–3, the term of the post the event names, else the constitution's longest), sharing at least one bound role. The spine invents no link; the match records which events were the chain (`chain`).
- **Validation.** Ids, roles and their kinds, binds, windows, the Fluent keys, tellers, and the conditions (through `check_all`) are content errors. Unit test: `spine::sift_tests::bad_patterns_are_content_errors`.

## The sim API (`mandate-sim/src/spine/sift.rs`)

- `Sifter::new(&log, &content, Lens::of_state(st, content))` builds the forward index once.
- `since(EventId) -> Vec<SiftMatch>`: every pattern's matches whose last event is after the cursor, in content order.
- `pattern(index, Option<EventId>, limit)`, `verify(index, &events) -> Option<SiftMatch>` (the audit).
- `SiftMatch { pattern, events, chain, bound: Vec<(role, Bound)> }`; `Bound` is `Person { id }`, `Town { at: Jurisdiction }` or `Bill { id }`.
- `facts(&bound, st, content, named) -> BTreeMap`: `$role` (a name only when `named`, a town's name) and `$role_key` for a bill. No prose.
- `graph::matches` is unchanged and its tests pass; `graph::within` is now `pub(crate)`.

**Save choice: derived from the log.** A match is a pure function of the log, the content and who people are. Sifting stores nothing. The press's cursor is its existing `media.last_event` (saved). The talk callback is derived at talk time from the last `within_days`. The one saved-shape change is the new `StorySource::Sifted { pattern, events, chain, bound }`, hence v55 with the no-op `held_for_merge` (53) and `story_sifting` (54) steps. A match over events the log has pruned is not found; prune holds every event a sifted story cites.

## Consumers

- **The press** (`media.rs`, `sifted`, weekly in `cover`): new matches since `last_event` of patterns with `press` and a score ≥ `coverage.min_score` run in the town outlet of the match's first bound town (else the player's home), at most one per outlet a week. They run beside the outlet's capacity, with impact and awareness 0 (no perception effect: a story, not a scandal), and framing clamp(0.6 − 1.2·hostility). `story_cause` is the chain's end, `audit_story` checks the chain is kept and in id order.
- **The protocol** (`mandate-protocol/src/media.rs`): `article` gives `headline-sift-<stem>` and `story-sift-<stem>` (selects on `$framing`) with the match's facts. The subject is named; anyone else only once the player has heard of them (DEC-091). `story_event` (Why?) is the chain's last event.
- **Talk callbacks** (`condition.rs`, `sifted`): three priority-3 opener lines, `once: speaker`, keyed by pattern (`line.open.sift.*`, `talk-sift-*`). The greeting of the first talk of a day says them.
- **The director: not built** (follow-up). It would read `Sifter::since` with its own cursor; it needs a place in the director's state, so a save change.

## Patterns and measured counts

Seven patterns. The engaged stand-in and the same with an envelope every nine turns ("shady"), 12 small worlds × 156 turns, the live log sifted each week from a cursor (so the log forgets as it would): `SIFT_SEEDS=12 SIFT_TURNS=156 cargo test -p mandate-worldgen --test sift measure -- --ignored --nocapture`.

| Pattern | Kind | Engaged: matches (seeds) | stories | callbacks | Shady: matches (seeds) | stories | callbacks |
|---|---|---|---|---|---|---|---|
| `sift.favour_repaid` | ported | 0 (0) | 0 | 0 | 0 (0) | 0 | 0 |
| `sift.bribe_ended_career` | ported | 0 (0) | 0 | – | 0 (0) | 0 | – |
| `sift.word_kept` | new | 38 (12) | – | 38 | 27 (12) | – | 27 |
| `sift.promise_reelected` | new, beside | 25 (9) | 13 | 25 | 16 (9) | 10 | 16 |
| `sift.closure_cost_seat` | new, beside | 0 (0) | 0 | – | 0 (0) | 0 | – |
| `sift.law_works_opened` | new | 0 (0) | 0 | – | 0 (0) | 0 | – |
| `sift.fall_from_grace` | new | 13 (9) | 13 | – | 32 (11) | 30 | – |

**Never fired (reported, not tuned):**
- `favour_repaid`: an exploration run of the links real games record found no closure that prompts an ask (`plant_closure -prompted-> ask_offered`).
- `bribe_ended_career`: the full chain (bribe, story, case, conviction, the career ended by it) did not complete in three years for the shady player; not diagnosed further.
- `closure_cost_seat`: needs a player race lost within a term of a closure in the same town; rare in three years.
- `law_works_opened`: needs a player bill with works that opens within three years; none did.

Each has a built-chain test, so the pattern is right when the game produces its chain.

## Tests

- `mandate-sim` `spine::sift_tests`: both ported patterns match the chains the Rust predicates did, with the same noise rejected; bindings; beside-chain within a term with no link invented; the content's kind and act tables match the engine's; bad patterns are content errors.
- `mandate-worldgen/tests/sift.rs`: built chains on a generated world for `fall_from_grace`, `promise_reelected`, `law_works_opened`; determinism (the same seed twice, same matches and bindings); a sifted story runs, audits and verifies, and a teller's greeting is `line.open.sift.*` with every variable rendered; facts name only the heard-of; the measurement (ignored).
- `mandate-wasm/tests/sift.rs`: a sifted article has its pattern's keys, every placeholder resolves, and Why? opens at the chain's last event and walks back through the chain.
- `mandate-wasm/tests/sift.rs` also writes the screenshot fixtures (below) and checks they still parse as the views.
- Existing tests extended: `mandate-worldgen/tests/conditions.rs` evaluates `event`, `event_by` (never of the world) and `sifted` (the asker after a word kept; not someone else, not the player); `mandate-save/tests/talk_lines.rs` (`every_memory_line_renders_in_four_towns`) records the chains in each speaker's log so the three callback lines render with their arguments.
- `mandate-save`: the shape fingerprint at v55.

## Checks

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test` for mandate-content, -sim, -protocol, -save, -worldgen, -cli and -wasm: pass.
- `content validate`: ok, 5 warnings, all on existing arcs. The schema is regenerated (`content schema`).
- `scripts/repin.sh`: the spine proof's state hashes moved (event counts unchanged: sifting records no event, the press runs more stories) and the shape version is 55 (its fingerprint did not move). Seeds stayed fresh. `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm` re-recorded the career-card fixtures (the content hash and the run code).
- Web: typecheck, lint and build clean. `vitest`: 659 passed, 3 skipped, and `card.parity` failed on the stale card fixtures; after they were re-recorded, `card.parity` and `engineViews` pass against the node build.

## Screenshots

`SIFT_SHOTS=<dir> npx playwright test e2e/sift-shots.spec.ts --project phone` (390 px, scale 2). The paper and the talk panel are the engine's own views of a career (`web/src/components/fixtures/pocket/{newspaper,talk}-sift.json`, written by `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test sift`), swapped in as the worker answers, as `scheme-shots` does.

- `img/sift-press-390.png`: "Maud Bakr kept a promise, and Mireenwick returned the favour" (`sift.promise_reelected`), with its Why?.
- `img/sift-talk-390.png`: Ilka Zeller's greeting, "I asked, you promised, and it got done…" (`sift.word_kept`).

## Engine size

`scripts/build-wasm.sh`, web package: **9,793,972 bytes raw** (budget 9,961,472), 2,744,037 gzipped.

## Follow-ups

- The director as a consumer (its own cursor in its state; a save change).
- A match the press does not run (its outlet already ran one that week) is not offered again: the cursor moves on.
- Each week's sift builds the forward index and scans the kept log for each pattern's first step; fine at today's log bound, worth an incremental index if patterns grow to dozens.
- The four patterns that never fired wait for the tuning pass or for the links they need.
