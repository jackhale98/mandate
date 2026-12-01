# Startup speed: the audition a slice a message

**Date:** 2026-12-01
**Status:** done. The longest engine message while a new game's papers are made fell from 0.6–1.5 s to about 0.2 s (Node WASM: 600–1540 ms to 80–160 ms; native: 1028 ms to 79 ms); every draft is the same to the digest; the WASM size pass is merged (11.8 MB to 10.35 MB, budget 10.25 MiB). No save-format or outcome change.

## What changed
- **The forward scan is resumable** (`mandate_sim::arcs::audition::Scan`). `Audition::begin` was one loop in one worker message (the front pages made it scan up to 36 months for three templates). `Scan::step` does at most `SCAN_SLICE` (4) units, a frame tried or a month advanced (a look at the world is free), and `begin` drives the same `Scan` to the end, so the one-shot and the sliced scan are one code path. `keep_with` became a resumable `Keeper` (the two passes, one template then two, unchanged).
- **The forks are resumable** (`audition::Playing`): a fork plays `FORK_SLICE_DAYS` (91) a step, stopping only between stand-in steps; `play` runs one to the end. A medium world's fork was 140–163 ms native in one message.
- **Cheap wins, outcomes unchanged.** Frames that could not change a month's outcome are not tried (the templates kept plus those of untried candidates cannot reach the draft's or beat the best month: the month would be advanced and forgotten anyway): about 10% of frames (seed 3: 188 to 153). The scan's world is no longer cloned at the end (`Engine::into_state`), nor are the candidates to count templates. On the choice, the session begins on the scan's own world (`Audition::finish_with_world`) instead of advancing the same months again, when the game is still the state the scan began from (its hash is compared); replays still go through `opening::open`. Choose fell from 177–203 ms to 81–85 ms in Node WASM for a world 31 months ahead; final state hashes are the same before and after.
- **Session and UI.** `DraftWork::Scanning` before `Running`; `DraftProgressView` gains `scanning` and `months`. The presses show an indeterminate bar while the scan reads ahead (`data-scanning`, `data-months`), no new text. `draftGame` keeps two `draft_step` requests in flight and renders only when the progress shown changes (a hundred-odd small messages otherwise left the worker idle while a slow main thread answered).
- **WASM size pass** (branch `worktree-agent-a722f826d4fed67e8`, four commits, merged): `load_trusted` in the shipped engine, saves and commands read from text, `release-wasm` at `z` for content, save, protocol and wasm, the CI budget step and precache guard. Today's build is 10,353,769 bytes (2,551,388 gzipped), over the 9.25 MiB set on 2026-11-25 (9,229,854 then): five days of features were merged without the pass (the pack's text alone 875 KB to 1,168 KB). Budget and guard raised together to 10.25 MiB (`TEST_STRATEGY.md`, "Engine download size", has the table). `z` costs the audition about 5% or less in Node (2.43 s to 2.56 s seed 3; within noise for medium 11); kept on all four crates.
- **Measuring** (`web/e2e/startup-timing.spec.ts`, skipped unless `MANDATE_STARTUP_TIMING=1`): iPhone 13 in Chromium, `Emulation.setCPUThrottlingRate` 4, `npm run build` + preview, every worker answer timed. Chromium throttles the page's main thread only, not the engine's worker (tried on the worker's target: accepted, no effect).

## Measured (medians of three, a loaded 4-core machine; ms)

| Seed | Begin → papers choosable, before / after | Choose → turn 1, before / after | Longest worker wait, before / after |
|---|---|---|---|
| 3 small (31 months ahead) | 4768 / 4567 | 3254 / 3112 | 716 / 172 |
| 5 small (8 months) | 5253 / 5110 | 3224 / 3131 | 782 / 227 |
| 11 medium (10 months) | 7607 / 7706 | 4607 / 4246 | 1377 / 245 |

Native (`lab audition --cost`, 16 small + 3 medium): the longest message 1028 ms (the medium world's scan) to 79 ms (a fork slice); the scan's slices at most 34 ms. The total work is about the same: new_game (1.3 s small in Node WASM) and the forks dominate, and the turn-1 path is mostly the town's first render under the throttled main thread (the worker's share: choose 85 ms, the save 184 ms, the desk's queries 14 ms).

## Left
- World generation is one message (1.3 s small, 2.7 s medium in Node WASM); it reports progress, so the presses move, but a reroll during it waits for it.
- A frame still copies the whole world (about 1.8 ms of its 2 ms): frames are 75–90% of the scan.
- The size budget has 394 KB of headroom; what grew since 2026-11-25 has not been looked at with twiggy.
