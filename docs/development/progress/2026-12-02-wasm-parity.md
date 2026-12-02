# Native = WASM parity: the seed 333 report, checked over 800 worlds

**Date:** 2026-12-02
**Status:** done. The reported divergence does not reproduce at 2185a17. CI's parity check now covers 18 cases on the package the app ships, seed 333 small among them. Two platform-dependent spots in the engine were made portable, and the lint now covers them. No outcome, pin, fixture, seed or save moved.

## The report
"For seed 333 small, the shipped WASM (without dev-tools) gives a different state hash after new_game than native or a dev-tools WASM build. The worlds behaved alike in everything I measured, and CI's parity check (seed 777 medium) still holds."

## What was checked, at 2185a17
Builds: native release CLI (`run --hash-only`); native dev profile; the shipped engine as CI builds it (`scripts/build-wasm.sh`: `release-wasm`, no features), both as the Node build and as the web package (`--target web`, names stripped, loaded with `initSync`); a `dev-tools` build (`release-wasm --features dev-tools`, as `EXTENDING.md` says). Node 22.

| Check | Result |
|---|---|
| Seed 333 small after `new_game`: native release, native dev, shipped (Node), shipped (web, stripped), `dev-tools` | all `efce1a4f…9b72` |
| Seeds 1–400, small and medium, after `new_game`: native vs shipped | 800 of 800 equal |
| Seed 333, 96 new-game setups (no scenario and each scenario, each storyteller and none, local knowledge on and off, both sizes): shipped vs `dev-tools` | 96 of 96 equal |
| Seed 333 small after 1, 10, 60 turns; seeds 321–340 small after 20 turns: native vs shipped | all equal |
| Seeds 1, 333, 777 large after `new_game` | all equal |
| V8 Liftoff only and TurboFan only (`--liftoff-only`, `--no-liftoff`) | the same hashes |
| A progress callback, `recent_openings`, every view query and `idle_work` after `new_game` | the hash does not move |
| Negative zeros in the state of seed 333 small (native, decoded from a save) | none |

The one way found to get a different hash for seed 333 small is an old engine: the Node build left in the main checkout (`target/wasm-node`, built 2026-12-01 17:27) gives `c421054f…` for 333 small, but it also fails 777 medium at 60 turns (`295347e4…` against `e427adb6…`), so it is not the report's case either. Passing the default storyteller by id (`storyteller.classic`) rather than `null` also gives another hash (`360c3bed…`): the choice is kept in the state. Both are different inputs, not a determinism break.

The candidates in the brief, one by one: `dev-tools` changes only which loader runs (`load` validates, `load_trusted` does not; the bundle is built by the same `assemble` and `validate_bundle` takes it by shared reference) and adds two queries; `explain` adds a module. No `cfg` touches state or a draw. No float transcendental bypasses `libm`; no `mul_add`; Rust does not reassociate floats at any `opt-level`. The deflated pack inflates to the same bytes (the content hash is in the state, and it matches). No `HashMap`, pointer order or `cfg(target_…)` in engine crates.

## What changed
- `mandate_core::math::powi`: integer powers by square-and-multiply in a fixed order. `f64::powi`'s rounding is unspecified ("may differ between platforms or Rust versions"), and LLVM may fold it with the build machine's `pow`, so a build could change an outcome. The order is that of `__powidf2`, which `powi` calls today, so results are bit-for-bit those of before (a test checks 530 cases against the runtime `powi`). The two uses (an election's wasted-vote term, the broken-promise discount on asks) moved to it.
- `overheard`: a line's registry index keyed its draw as `usize::MAX as u64` when not found, which is 2^32−1 in the browser and 2^64−1 natively. Now `u64::MAX`. Every pooled line is in the registry, so no draw changed.
- `clippy.toml`: `f64::powi`, `f32::powi`, and the `f32` transcendentals and `mul_add` are disallowed in the engine (only the `f64` forms were).
- `scripts/wasm-parity.sh` (new) and `scripts/wasm-parity.mjs` (cases, `--pkg`): 16 new games (seeds 1, 2, 3, 42, 333, 777, 2026, 4040 at small and medium), 333 small at 20 turns, 777 medium at 60, all on the web package the app ships, the 60-turn case on the Node build too. CI's lab job and `scripts/check.sh full` run it. About 90 s on 4 cores, of which about 30 s native.

## After
| Check | Before | After |
|---|---|---|
| Seeds 1–400 × small, medium after `new_game`, native vs shipped | 800/800 equal | 800/800 equal (shipped = the web package) |
| Native hashes, before vs after the change | | 800/800 identical |
| 777 medium, 60 turns | `e427adb6…` | `e427adb6…` |
| 333 small, 60 turns | `ec042c50…` | `ec042c50…` |
| `scripts/wasm-parity.sh` | (one case) | 18 of 18 equal |

## Left
- Not reproduced: if the reporter still sees it, `mandate-cli replay <report> --wasm` on a bug report from that game names the first checkpoint where native and WASM part; the build's `content_hash` and engine version in the report show whether the package was stale.
- Two gaps stay open and unlinted: float `max`/`min` may return either zero for `+0.0` and `-0.0` (about 400 call sites in the engine; a portable `max`/`min` in `mandate_core::math` and a lint would close it, and may move pins wherever a negative zero is stored today), and NaN's sign differs across hardware (ARM phones give a positive NaN where x86 gives a negative one), which `total_cmp` sorts on. Neither was seen to move a hash here; only x86 was tested.
