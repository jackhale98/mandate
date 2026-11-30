# The engine's download size (note 28)

**Date:** 2026-11-25
**Status:** done. The stripped engine is 9,229,854 bytes raw (2,242,303 gzipped), from 10,583,418 (2,547,691); the precache guard and a CI budget are 9.25 MiB. No outcome moved.

## What the size was made of
Measured with twiggy on a build that keeps names (figures and method in `docs/development/TEST_STRATEGY.md`, "Engine download size"). About half the code is serde deserialisation of the content pack, saves and commands; 1.2 MB is the embedded pack's text; stable sorts about 0.6 MB; the simulation itself under 1 MB. **No lab, grader, audit, calibration, doctor or bot code was in the game's build**: it lives in `mandate-cli`, and `explain` and `dev-tools` were already off. What the game did not need was the content validator (0.4 MB, and 170 ms at every engine start) and a second deserialiser for the saved state (`from_value`).

## What changed
- `mandate_content::load_trusted`: `load` without `validate_bundle`. The shipped engine loads the embedded pack with it; a `dev-tools` build still calls `load`. Reading errors still fail.
- Saves, logged commands, the hazard-exposure migration and exchange overrides are read from text (`from_str`), not `from_value`; a migrated save is written back to text first. A save loads in 305 ms instead of 410 ms (seed 777, 40 turns).
- `release-wasm`: `mandate-content`, `mandate-save`, `mandate-protocol` and `mandate-wasm` at opt-level `z`, the rest at `s` (turn time unchanged; views about 4% slower). Rejected, with figures: `z` or `3` everywhere, `wasm-opt`.
- CI: the wasm job's "Engine size budget" step (9,699,328 bytes, prints raw and gzipped); the engine cache key includes `Cargo.toml`. `scripts/build-wasm.sh` prints both sizes. `web/vite.config.ts` precaches up to the same 9.25 MiB (was 14 MiB).

## Left
- Stable sorts (one driftsort per element type and comparator, about 0.6 MB) could shrink with `sort_unstable_by` where a comparator is total, but each change must be shown not to reorder equal elements; not done.
- The embedded pack could be stored deflated (about 0.7 MB raw, little gzipped); not done, since the download is gzipped.
