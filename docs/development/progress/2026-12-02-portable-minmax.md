# Portable float max, min and ordering: the two gaps the parity work left

**Date:** 2026-12-02
**Status:** done. Both gaps closed and linted. No hash, pin, fixture, seed or save moved.

## The gaps
From docs/development/progress/2026-12-02-wasm-parity.md, "Left":
- `f64::max`/`min` (and `f32`) may return either zero when given `+0.0` and `-0.0`. Rust's documentation leaves it open; LLVM's `maxnum` does too, so the answer depends on the target's instruction, on how the select is lowered, and on whether the call was folded at compile time. A negative zero reaches the state hash and saves (JSON writes `-0.0`).
- A NaN's sign bit differs by hardware (x86 produces negative NaNs, ARM positive), and `total_cmp` orders by it: a negative NaN sorts before `-inf`, a positive one after `+inf`. A sort or a `max_by` that met a NaN would pick a different order on a phone. (A NaN itself never reaches the hash or a save with its sign: JSON writes `null`.)

## What changed
- `mandate_core::math::PortableFloat`, for `f64` and `f32`:
  - `pmax`/`pmin`: as std away from zeros and NaNs (bit for bit, tested); `-0.0 < +0.0`; a NaN loses to a number (as std); two NaNs give the canonical NaN.
  - `pcmp`: `total_cmp` after mapping every NaN to the canonical positive quiet NaN. Numbers order exactly as `total_cmp` orders them; every NaN is equal to every other and after `+inf`, whatever its sign or payload. Same signature as `total_cmp`, so `sort_by(f64::pcmp)` and `.max_by(|a, b| a.pcmp(b))` read as before.
  - Unit tests: zero signs both ways for `f32` and `f64` (also through `black_box`, so folding is not what is tested); agreement with std on a grid of non-zero numbers and infinities; NaNs of both signs and a payload NaN; `pcmp` against `total_cmp` on numbers, and NaNs last and equal.
- Call sites, mechanically (the method name at each span clippy reported, and one `use` per file): 459 `max`/`min` and 79 `total_cmp` in mandate-core, -content, -sim, -worldgen, -save, -protocol, plus `mandate-testkit` (one `total_cmp`) and five in `mandate-wasm`'s tests (three `max`, two `total_cmp`; its `src` had none), so the lint holds there without an exemption. Nothing else in those lines changed.
- `clippy.toml`: `f64`/`f32` `max`, `min` and `total_cmp` disallowed.
- Scope of the lint: every crate, tests included, except the lab. Clippy reads one configuration per package (the nearest), so `crates/mandate-cli/clippy.toml` is the workspace file without those six entries; its header says to keep the rest in step. The lab is a native tool and its figures (reports, bots' choices) are not the game's outcomes; it keeps about 105 std uses.
- `clamp` stays std: documented as comparisons only ("max if self is greater than max, min if less than min, otherwise self"), so it keeps the zero it is given on every target; a test pins that.

## Why a canonicalising comparator, not a proof that NaN cannot arise
`total_cmp` had 79 uses in the engine (sorts and `max_by`/`min_by` over scores, weights, margins, costs and terrain heights), most over values computed from divisions and content numbers. Proving each NaN-free would take a guard or an argument per site, and a later change to any input could break the argument silently. `pcmp` is sound whatever reaches it, orders every non-NaN input exactly as before (so no outcome can move where no NaN occurs), costs two `is_nan` tests per comparison, and the lint keeps new code on it. It does not make a NaN meaningful: a NaN score still sorts last, as it did on ARM.

## Results
| Check | Before (f30ce2f) | After |
|---|---|---|
| The 18 parity cases, native release CLI, f30ce2f against this branch | | 18 of 18 hashes identical |
| `determinism --seed 2026 --turns 80` | `9cd0100d…f40b` | `9cd0100d…f40b`, one hash (twice and save/load/continue) |
| `scripts/wasm-parity.sh` (this branch's web package and Node build) | 18 of 18 (per the parity entry) | 18 of 18 equal, and 1 of 1 on the Node build |
| `cargo test --workspace --all-features` | | 1307 passed, 13 ignored, 0 failed |
| Pins (spine proof, state-shape fingerprint, town geography, fixtures; in the tests above), `seeds check` | | none moved; 32 seed requirements fresh |

No hash moved on x86: either no `±0` pair met in a `max`/`min` there, or x86 already gave the zero `pmax`/`pmin` define, and no NaN met a sort.

## Left
- Only x86 native and V8 WASM were run; ARM was not available. The change makes ARM agree by construction, not by test.
- A NaN can still arise and be stored (as `null` in JSON, which does not load back as a float); that is a correctness question for the site that makes it, not a parity one.
- The lab (`mandate-cli`) keeps std `max`/`min`/`total_cmp`; two machines of different architecture could give different lab figures in a case that meets `±0` or a NaN.
