# Draft variety: three different openings

**Date:** 2026-12-01
**Status:** done. A draft holds one opening of a kind (never a kind twice in the 19 probe worlds, where 6 of 19 drafts held two before), and the kinds spread across worlds. Each arc template names a `kind` in content. No save-format change; the draft (and the run log's scores) moved on purpose, so the draft and content-hash fixtures were re-recorded.

Design: `docs/design/STAGED_ARCS.md` §6.1, §6.4, §6.5 (N), §6.6, §12 correction 22; DEC-101 §5, DEC-041.

## The problem

"Different" meant three templates, and templates overlap in what they are about. A live check drew three careers with the same trio (the hall on the cuts list, flats planned for a plot, "X plans to build higher"): two papers about building homes. The buyer (a firm for a closed works) and the plant closure are kin too, as are the flood and the water.

## What changed

- **Kinds** (`ArcDef::kind`, optional; `ArcDef::kind()` falls back to the id, a kind of its own; validated as a plain id; schema regenerated). Chosen by what the paper is about, which is also what raises it:
  - `housing`: the zoning fight, the developer, the newcomers (all raised by the housing market; the newcomers' paper is "{town} grows faster than its homes");
  - `works`: the plant closure, the buyer (a works' fate and its jobs);
  - `budget`: the institution, the budget round, the fiscal hole (the town's money: the fiscal ladder or the budget calendar);
  - `hazard`: the flood, the water (the town's land and water doing harm);
  - `politics`: the rival, the favour (the player's own standing and debts; neither is drafted in the probe).
  The doctor's `arc-no-kind` warns of a framed arc without one.
- **The pick** (`mandate-sim/src/arcs/audition.rs`):
  - K keeps the best of each kind first, then of each template, then up to two of a template (`Keeper`, three passes).
  - The scan is done when K holds three kinds with a beat on turn 1 (was: three templates); with none in 36 months it takes the month with the most kinds, then templates (`Mix`), so it looks further before a draft repeats a kind.
  - The second pass plays the best of each kind first, ordered by E × V × P × N. When more kinds qualify than it plays (most worlds hold four), which it plays is a keyed draw (`draw_kinds`, `KEY_DRAFT` on `Stream::Misc`, the seed and the day the forks are taken from), each kind's best weighted by that product.
  - `choose`: one of a kind; the standing arc's swap only with a new kind; then the last resorts, then the relaxed other kinds, as before; then, only as the last resort, a second template of a kind already drafted (the qualified first). Never a template twice. `kinds_repeated(&Draft)` counts it.
  - N (`score::variety_by`): two templates of one kind count as one template against the device's recent openings, so a returning player who began a housing story finds the others no fresher. `score::variety` (the grader's) is unchanged.
- **Why a draw, not a commonness term.** The first try scaled N by how common a kind is in the world (the share of towns where it is found). It did nothing for the institution: it is found in 7–31% of a small world's towns, like the others. Its place in 15 (then 17, once kinds were enforced) of 19 drafts came from scoring a few hundredths above the rest in most worlds (first pass about 0.32 against water's 0.2–0.26 and the buyer's 0.27–0.30). A draw by quality keeps a good story likely and stops one that leads by a hair from taking a place in every world. It is a pure function of the world and the parameters (DEC-041).
- **The probe** (`mandate-cli lab audition --probe [--text]`): the 16 small and 3 medium worlds of `mandate-wasm/tests/draft.rs`, timed, with the template and kind mix, drafts short of three kinds, kinds repeated, months ahead and the cost. A world's JSON now carries each candidate's `kind`, the draft's kinds, `kinds_kept` and `kinds_repeated`.
- **Tests.** `audition.rs`: a draft holds one opening of a kind (fails on the old pick: zoning, the developer, the institution); K keeps a kind at a time first; the draw (keyed, by weight, never the weightless). `mandate-wasm/tests/draft.rs`: in all 19 worlds no draft holds a kind twice while K holds a third kind, and `kinds_repeated` agrees; the one-shot reference scan counts kinds. Doctor: `arc-no-kind` has a failing fixture.

## Measured (`lab audition --probe`, 16 small + 3 medium; release build, same machine, back to back)

| | before | after |
|---|---|---|
| templates drafted | zoning 15, institution 15, buyer 10, developer 8, water 6, plant 2, newcomers 1 | institution 14, water 14, zoning 11, buyer 10, plant 5, developer 2, newcomers 1 |
| drafts carrying each kind | housing 18, budget 15, works 12, hazard 6 | works 15, housing 14, budget 14, hazard 14 |
| drafts of three / fewer | 19 / 0 | 19 / 0 |
| drafts with a kind twice | 6 (small 5, 7, 12, 13, 14; medium 13) | 0 |
| worlds whose K holds fewer than three kinds at the scan's month | 2 (small 5, 13) | 0 (small 5 now opens 2 months on, small 13 4 months; were 0 and 3) |
| months ahead, median (max) | 0 (3) | 0 (4) |
| frames tried / forks (19 worlds) | 256 / 233 | 328 / 237 |
| audition, total over 19 worlds (two runs) | 26.0 s, 24.8 s | 23.7 s, 25.9 s |
| audition per world, median / max | 1178 / 2464 ms | 1196 / 2424 ms |
| longest message (a fork slice; scan slice max) | 127–141 ms (36 ms) | 89–130 ms (32–36 ms) |

The machine was shared with another builder's tests, so timings vary by about 10% run to run; the two builds were run back to back. The audition costs the same within that noise: the extra frames (72 over 19 worlds, about 2 ms each) are the scan looking further in the two worlds that held two kinds. The per-message slice is unchanged (`SCAN_SLICE`, `FORK_SLICE_DAYS`). The engine is 10,612,175 bytes (budget 10.25 MiB, 10,747,904).

## Re-recorded

- View fixtures (`MANDATE_WRITE_FIXTURES=1`, the six tests of the brief): the draft of seed 3 (now the institution, the water and the buyer; was zoning, the institution and the buyer), the career card's three (the content hash), and the proposal sheet's two, which were stale since arcs batch 2 (the steelworks' manager, now cast in the water arc, is heard of; the test passes either way). Pocket, scene and interior views unchanged.
- `scripts/repin.sh --check`: no pin moved (seeds, shape, geography, recorded fixtures, the spine proof with and without arcs). `mandate-wasm/tests/draft.rs`: `AHEAD` stays seed 13 (now 4 months ahead; seed 5 also looks ahead, 2), history in its comment.

## Open

- Weights are the score's own (E × V × P × N); whether the draw should lean harder on quality (a power of it) is the tuning pass's (`TUNING_QUEUE.md`, for the lead).
- The budget kind is drafted almost only as the institution (the budget round is a last resort, the fiscal hole has no frame). With four kinds in most worlds each lands in about three drafts of four.
- `politics` is never drafted: the rival needs a campaign and the favour a debt, neither of which a new career has.
- Seen in the phone screenshots (not this task's): the water's standfirst starts a sentence with a lower-case plant name ("the Albion flour mill has …") and, in seed 3 town 11, gives 17282 jobs on the line, which reads as more than the works holds (the `$jobs` the arc's facts take).
