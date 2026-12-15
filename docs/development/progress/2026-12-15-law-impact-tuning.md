# Law impact tuning

**Date:** 2026-12-15
**Status:** partly done. On the reworked gate, 4 of 7 laws pass at 32 seeds and 5 of 7 at 16; CI enforces the gate for parks, business grants and transit, the three that pass at both, and reports the other four. The budget round's carried and changed bars are enforced again. Police cannot pass without a design change (below).

The brief: tune the laws so that passing one visibly changes the town, and more so where the need it addresses is higher. Make the F7 responsiveness gate and the budget round's bars pass so they can be enforced again. Parameters only; code only where a mechanism is demonstrably broken. Elections, the vote model's record and challenger parameters, the knowledge gates and exchange scenes are out of scope (another agent tunes them in parallel).

## The gate was measuring the wrong thing (code change, `mandate-cli/src/responsiveness.rs`)

Three faults, each with evidence:

1. **Towns of any size were compared.** The pair was the world's neediest and least needy town, whatever their sizes. In 5 of 16 housing pairs the needy town was the capital: about 1.6M residents and 667k homes, where 300 homes are 0.05% of the stock. It was set against a town of about 20k homes, where the same 300 homes are 1.5%. The gate then credited the low-need town with more housing because it got thirty times more per head.
   - Now the pair is the widest need contrast among towns within a factor of two in residents (`Config::size_ratio`, 2.0).
2. **Laws were not sized per resident.** A template with a per-unit cost (`cost.per_unit` and `cost.param`) is now enacted at its default × the town's residents ÷ the pair's mean, so both towns get the same programme per head. Parameters with no per-unit cost (rates, levels, per-capita payments) are already per head.
3. **Only the last month was read.** The cost-of-living worry compares this year with last, so a lasting payment shows in it during its first year only. A reading in month 24 misses it.
   - Approval and relief are now means over the 24 months. The last month is still reported, beside the means.
   - Means also cut the noise: for parks approval, t of the high-minus-low difference is 8.1 on the mean against 5.0 on the endpoint.

The margins (0.25 points) and the rest of the gate are unchanged. The unit test also checks that the two towns are within the size ratio and that a sized law gets equal units per resident.

## Parameters (content)

| Parameter | Before | After | Why |
|---|---|---|---|
| `opinion.need.base` | 0.4 | 0.1 | less of a law's reaction where nobody needs it |
| `opinion.need.weight` | 1.8 | 2.5 | more where the need is |
| `opinion.need.waste.weight` | 0.25 | 2.0 | spending where there is no need reads as waste |
| `opinion.need.waste.per_head` | 150 | 100 | (validated range caps `weight` at 2) |
| `opinion.need.waste.below` | 0.3 | 0.35 | |
| `opinion.law_reaction_weight` | 0.6 | 2.0 | a law's reaction counts beside experience in government approval; at 0.6 the need term added 0.1–0.4 points by month 24 (awareness fades to about 0.12) |
| `opinion.experience.delivered.homes` | 120 | 60 | homes credit is need-blind and per stock, so it outweighed the need term (housing approval 3.04 high need vs 6.03 low, old gate); 20, 60 and 120 compared at 32 seeds: 60 passes housing and upzoning approval and keeps the budget round and bots ladder passing |
| `policy.parks` addresses | environment 1.0 | services 0.5, environment 0.5 | the environment worry follows regional pollution only, so a park never relieved it (relief 0.00 / 0.00); services counts every non-care service a law adds |
| `policy.affordable_housing` `implementation_months` | 12 | 6 | with 18 months to build, almost no homes were finished inside the gate's 24 months or a term's first half |
| `policy.upzoning` zoning `per_unit` | 0.25 | 0.5 | +0.15% homes over a term at 0.25; 1.0 was tried and was no better on relief |

Tried and dropped (each via `--set` or a twin run): `economy.housing.migration_rate` 0.002, `rent_response` 0.25, `construction_lag_months` 12, upzoning `per_unit` 1.0, hardship 600 a year (relief worse), hardship's jobs weight 0.6.

## Results

`mandate-cli responsiveness` (reworked gate; approval and relief in points, high / low need; ✓ passes both bars):

| Law | 16 seeds before | 16 seeds after | 32 seeds before | 32 seeds after |
|---|---|---|---|---|
| business grants | ✓ 1.77 / 0.23; 3.88 / 0.57 | ✓ 1.07 / −0.21; 3.41 / 1.10 | ✓ 1.90 / 0.29; 4.07 / 0.66 | ✓ 1.04 / −0.29; 3.69 / 0.83 |
| parks | 0.55 / 0.36; 0 / 0 | ✓ 0.76 / 0.21; 2.31 / 1.73 | 0.53 / 0.32; 0 / 0 | ✓ 0.86 / 0.20; 2.60 / 1.76 |
| transit | 0.09 / 0.09; 1.84 / 1.16 | ✓ 0.45 / −0.04; 2.15 / 1.29 | 0.08 / 0.01; 1.82 / 1.21 | ✓ 0.51 / −0.05; 2.72 / 1.35 |
| hardship fund | 0.32 / 0.27; 1.62 / 1.97 | 0.97 / −0.91; **1.83 / 1.68** | 0.45 / 0.22; 1.82 / 1.86 | ✓ 1.31 / −0.93; 2.17 / 1.72 |
| affordable housing | 1.22 / 1.44; 0.33 / 0.19 | ✓ 2.00 / 0.49; 0.46 / 0.15 | 0.91 / 1.36; 0.27 / 0.19 | 2.01 / 1.55; **0.45 / 0.28** |
| upzoning | 1.12 / 0.47; 0.20 / 0.08 | ✓ 1.45 / −0.39; 0.37 / 0.09 | 1.05 / 0.35; 0.19 / 0.08 | 0.97 / 0.12; **0.28 / 0.14** |
| police | 0.20 / 0.10; 5.40 / 1.69 | **−0.80 / −0.70**; 6.84 / 3.23 | 0.10 / −0.03; 5.67 / 2.86 | **−0.89 / −0.78**; 6.58 / 2.48 |

On the old gate, at 16 seeds, 2 of 7 laws passed (grants; upzoning, which then failed relief at 32).

`lab impact-report --seeds 32 --medium 8` (40 worlds; medians against the passive term where the style passed the law):

| | Before | After |
|---|---|---|
| affordable housing: homes, rent, unemployment (worlds) | +1.13%, +3.68%, −1.61 (10) | +1.53%, +2.48%, −1.21 (11) |
| upzoning: homes, unemployment (worlds) | +0.15%, 0.00 (13) | +0.70%, −0.74 (12) |
| business grants: unemployment (worlds) | 0.00 (8) | −0.28 (14) |
| housing style: homes, unemployment | +0.35%, 0.00 | +0.96%, −1.08 |
| engaged / legislator / spendthrift: unemployment | −0.03 / −0.12 / 0.00 | −0.37 / −0.30 / −0.69 |
| spendthrift: homes | +0.38% | +1.08% |
| worlds × measures noticeably apart from passive (all styles) | 693 | 796 |
| town divergence between styles (median; noticed measures) | 0.315 (3) | 0.324 (3) |

`budget_round` (8 seeds): carried 3 → 7, a budget changed 2 → 5, a favour owed 6 → 7, exits differ 8 → 8. The bars (4, 3) are enforced again.

`mandate-cli bots --seeds 16`: every enforced gate passes before and after. These are effort_matters, exploring_alone_never_wins, ladder_rote (0.736 / 0.94 → 0.724 / 0.88), corrupt_not_dominant (0.0 → −0.06) and proxy_not_optimal (0.599 vs 0.744 → 0.547 vs 0.724).

- Report-only gates failing before: idle_cap (0.25), ladder_learned (+0.008), knowledge_matters, skill_gap (share 0.013, wins 0), good_styles_vary (b).
- After: ladder_learned (−0.001), knowledge_matters, skill_gap (share 0.020, wins 0.06), good_styles_vary (a).
- idle_cap now passes (0.125).

## What does not pass, and why

- **Police approval (structural).** Police's value alignment is negative on average: blind support is about −0.13. F7 multiplies alignment by (base + weight × need), so the dislike grows where crime is worse, and approval can never be higher where the need is. Every retune of base and weight moves both towns together.
  - Fixing this needs a design change: either a DEC-092 amendment (need adds to support rather than scaling alignment) or need-aware delivered credit (V1, which may slip to M7). Not done here.
- **Hardship relief at 16 seeds (1.83 vs 1.68).** It passes at 32 (2.17 vs 1.72). Two reasons:
  - the cost-of-living worry compares this year with last, so a lasting payment relieves it in its first year only;
  - in the neediest towns the worry sits at its ceiling, so the payment moves nothing: relief was exactly 0.0 in 3 of 16 high-need towns.
- **Affordable housing and upzoning relief at 32 seeds.** New homes mostly fill with arrivals or replace private starts, and rents fall about 1% over a term. The housing worry barely moves in 24 months. The plant closures that differ between forks add ±10–30 points of noise to single worlds.

## Pins and tests that moved

`scripts/repin.sh` re-recorded:

- 10 seeds in `tests/seeds.json`;
- the state-shape fingerprint (no format change; the sample game's history moved);
- the town geography pin;
- the v18 and asks fixtures;
- the spine proof's pins.

The wasm fixture tests were re-written with `MANDATE_WRITE_FIXTURES=1`.

Three wasm tests needed more than a re-record:

- `draft.rs`: `AHEAD` was re-picked from 731 to 752, with a dated comment. Seed 731 now drafts as play begins; 752 is the first of 732–752 to look ahead.
- `law_marks.rs`, `a_homes_programme_with_an_area_builds_there_and_shows_there`: seed 3's council now passes a town-wide homes programme before play begins, so starts appeared in every district. The test repeals the town's existing homes programmes first, so the starts it measures are its own programme's. The claim it tests is unchanged.
- `unrendered_text.rs`: this seed's world now holds a memory about a post that is not a ward. Its `subject-office` line takes `$post`, which the web builds from the post's `label_key` (`CharacterSheet.tsx`, `subjectText`), so that argument is listed among the web-supplied ones.

Seeds re-picked in the worldgen arc tests, each with a dated comment and found by searching from the old seed upward:

| Test | Seed |
|---|---|
| `arc_pacing` `SEED` | 10 → 12 |
| `arcs` (flood) `SEED` | 1 → 3 |
| `arcs_batch1` `INSTITUTION_SEED` | 5 → 7 |
| `arcs_batch1` `DEVELOPER_SEED` | 26 → 57 |
| `arcs_batch2` `BUYER_SEED` | 114 → 137 |
| `arcs_batch5` `BRANCH_SEED` | 5 → 9 |
| `arcs_batch5` `LEANS_SEED` | 11 → 25 |
| `arcs_zoning` `ZONING_SEED` | 9 → 11 |
| `arcs_x4`, the favour debt | 5 → 7 |
| `fiscal`, the insolvent town | 3 → 7 |

E2E for the specs whose seeds moved (`--workers=1`): crisis-arcs, draft, law-marks, asks, plant-opening and negotiation-hearing pass. **gossip.spec.ts** (seed 19 → 21) fails, on phone in the full run and on both projects when rerun:

- The second key figure's row (person 93) sits in the "In office" fold.
- Its Talk button stays disabled (the store's `busy` flag) until the People tab re-renders with its folds shut, and the click then waits out the 3-minute timeout.
- Desktop passed once in the full run.
- A wait for the game to be idle at the start of `talkTo` did not fix it, so the change was reverted. This needs the UI owner.

## Commands

```text
mandate-cli responsiveness --seeds 16 --report-only --text   (and --seeds 32)
mandate-cli lab impact-report --seeds 32 --medium 8
mandate-cli bots --seeds 16
cargo test -p mandate-worldgen --test budget_round -- --nocapture
```
