# Fallible answers: the follow-ups (repeating gossip, the broker argument, gossip that says its fact, a speech checked whole)

**Date:** 2026-12-11
**Status:** done. The last row of FALLIBLE_ANSWERS §5 is built: the player can pass gossip on. Lobbying's broker argument now works on the player's belief, not the truth, so a wrong belief is offered alike and fails as §5's first row says. A gossip line now says the fact it claims. A campaign speech is played on the wire and checked whole, round by round. These are the follow-ups from `2026-12-10-fallible-power-shapes.md` and `2026-12-10-fa4-fa5.md`.

Built on 4195cf7. **Save v65** (v64 is another branch's, so the lead renumbers on merge): a new memory kind, `gossiped_about_me`, which an older build cannot read, and `CharactersState::passed`, which is absent while empty. The steps `(63, gossip_passed)` and `(64, gossip_passed)` carry nothing. The shape fingerprint did not move. WASM is 8,618,410 bytes raw and 2,687,052 gzipped.

## Repeating gossip (FALLIBLE_ANSWERS §5, the last row)

- **The shape.** On a phone a conversation's topics are already one screen, so gossip gets one row, "Pass on what you heard…" (`ui-dlg-gossip`). It opens a step with at most `gossip_offers` pieces, newest heard first. Each piece reads "Ada Hale owes Rob Vance a favor", and its cost line says how sure the player is and the chance that person hears it came from them ("only one person says so · 25% chance Ada Hale hears it came from you"). The pieces have no odds tag, since nothing is rolled for success. The design is recorded in FALLIBLE_ANSWERS §5.
- **Engine.** The talk hook is `actions/gossip.rs` (owner `gossip`, id `choice.gossip.<person>`).
  - **What is offered** reads only the player's ledger. A piece is a gossip claim that has not been shown wrong. The listener must know of the person, must not be the person or named in the claim, must not be who told it to the player, and must not have had it from the player before.
  - **How the listener takes it** follows §3–§4:
    - *Known*: the listener already says the same, or moves in the source's circle.
    - *Doubted*: the listener believes otherwise and is at least `gossip_doubt` close to the person.
    - *Taken*: anyone else. They hold it as a claim with the player as source (`CharactersState::passed`, capped at 64), think less of the person, and say it when asked (`knows::belief`). When the player hears it back, it counts in the original source's circle (`knows::echo_circle`), not as a second independent source.
  - **Whether the person hears.** A keyed draw on `Stream::Dialogue`, `KEY_HEARD = 0x6055_1901` (DEC-041), with chance `gossip_heard_base`, plus `gossip_heard_tie` when the listener has dealings with them. The chance never reads the truth. If they hear, they resent the player and the gossip's source (a `gossiped_about_me` memory). If the gossip is wrong, they deny it and the claim is refuted (`refuted-gossip`, "Shown wrong: they denied it when word got back"). The truth is never shown.
  - **True gossip** that the listener takes up or already knew warms them to the player (`gossip_true_opinion`).
  - Every opinion change is an effect request whose cause is the player's talk.
- **Params.** New, all placeholders: `talk_params.fallible.gossip_heard_base` 0.25, `gossip_heard_tie` 0.35, `gossip_doubt` 0.5, `gossip_true_opinion` 3 and `gossip_offers` 3. The memory's numbers are in `characters.jsonc`. A row is added to TUNING_QUEUE.

![Pass on what you heard: the pieces, with how sure and the chance of being found out (390 px)](img/fa6-gossip.png)
![The listener's answer and the outcome (390 px)](img/fa6-gossip-outcome.png)

## A gossip line says its fact

The gossip lines (`talk-mind-gossip*`) now say what they claim, as `{ $gossip }`. That is one of three sentences: `talk-gossip-close-to` and `talk-gossip-owes`, which name `$gossip_other`, and `talk-gossip-hides`. A speaker with nothing to claim of the person says `talk-gossip-nothing` ("That's all I'd say for certain.") and records no claim. The content validator counts `gossip_key` as given for a line that claims something of a person. `talk::claim_of` gives a line's claim and its words in one place: `prepare` uses it, and so does the render test in `mandate-save/tests/talk_lines.rs`.

## The broker argument on the belief

`lobbying::believed_broker` is the person the player believes runs the bill's town, at `known` or better.
- **Offer.** The argument is offered when that person's public stake (`town::stake_of`, `town::interest`) leans the bill's way. It never asks whether they really hold power, so a right and a wrong belief are offered alike, with the same odds. The cost line carries the confidence word (`lobby-cost-belief`).
- **A wrong belief.** Nothing is rolled. The time is spent, the member does not move, and they say they cannot help (`lobby-reply-broker-wrong`). The outcome says the named person has no pull (`outcome-lobby-broker-wrong`), and only that claim is refuted (`refuted-lobby-broker`).
- NPCs still never use this argument.

![The broker argument in a lobbying conversation, with its confidence (390 px)](img/fa6-broker.png)

## A speech checked whole

`crates/mandate-wasm/tests/speech_scene.rs` plays a campaign speech on the wire:
- It uses seeds 3, 4 and 7, takes the challenger's start, goes to a neighborhood the race covers, and gives the speech to its end.
- Each round checks every sentence of the scene: title, opening, prompt, option labels and notes, and the result. Each key must be in the English locale, and every top-level `{ $x }` must have an argument in the view, including nested `x_key` messages.
- Before this, the speech was checked only by the shared rules, because no test world campaigns at the start.

## Tests

- `crates/mandate-worldgen/tests/gossip.rs` (new):
  - a gossip line's sentence matches its claim;
  - what is offered reads the belief, never the truth;
  - wrong gossip that gets back is resented and refuted, and the source is remembered;
  - true gossip that is taken up spreads, is no second source when heard back, and warms the listener;
  - the broker argument is offered alike for a holder and for someone who holds nothing, and a wrong one moves nobody and refutes.
- `crates/mandate-wasm/tests/speech_scene.rs` (new).
- `web/src/components/talk/TalkSheet.test.tsx`: the gossip step.
- `web/e2e/gossip.spec.ts` (new) plays gossip passed on from one key figure to the next in a small world:
  - It follows the seed requirement `gossip_to_pass_on` (seed 2): the Notebook's key figures, each asked "What's on your mind?" twice, since a worry or an ask comes first.
  - With `SHOTS=<dir>` on the phone project (scale 2) it also writes the screenshots. The broker shot drafts small business grants with local knowledge: seed 31337 shows the argument, while a parks bill touches no one's stake in any world probed.

## Re-recorded

- `tests/seeds.json`: the new requirement.
- The fingerprint's version is now 65.
- The spine proof's `(7, corrupt)` events hash: the corrupt stand-in talks, and a gossip line's events now carry `gossip_key`. Its state hash did not move.
- The career card fixtures: content hash.

## Found, not fixed (on 4195cf7 already)

- `mandate-wasm` `knowledge::never_gated_with_an_empty_ledger` fails. Small notes 9's `found` lots are listed by the omniscient view and not with an empty ledger.
- `cargo clippy --all-targets` stops on `f32::total_cmp` in `crates/mandate-protocol/src/recap.rs:1000` and `crates/mandate-wasm/tests/small_notes_9.rs:357`. With both patched locally (not committed), the workspace is clean.
- Re-recording with `MANDATE_WRITE_FIXTURES=1` also moves `web/src/components/fixtures/pocket/{people,town}.json` and `web/src/interior/fixtures/places-round10.json` (plant place names, from small notes 9). They are left as they were.
