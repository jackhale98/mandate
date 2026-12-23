# A reckless council can break the town again

**Date:** 2026-12-23
**Area:** what the labour-supply fix and the one-law rule unsettled (`progress/2026-12-23-audit-fixes-saves-crashes-and-stacked.md`): the town's money, the flood's hall, the impact estimate, and the two gates put on report. "Before" is ce696b5.

## Parameter and change

| What | Before | After |
|---|---|---|
| `economy.fiscal.programme_cap` (the share of a budget programmes may take before they are cut pro rata) | 0.5 | **0.7** |
| `arcs/flood.jsonc`: repaired share at the deadline that counts as `rebuilt` | 0.72 | **0.65** |
| `impact.jsonc` | fitted 2026-12-22 | refitted (`lab impact calibrate --refit`, 1,536 twins) |
| `responsiveness` | compared any two towns of like size | leaves out towns that already have the law: passed again it replaces itself and shows nothing |
| `bots` `ENFORCED` | seven gates | eight: `good_styles_vary_b` returns at 0.6 |
| CI, policy responsiveness | transit reported | transit enforced again |

## Evidence

### The town's money (`lab fiscal`, four years)

| Worlds | Spendthrift breaks its town: before | after | Careful player: before, after |
|---|---|---|---|
| 101 to 148 | 7 of 48 | **18 of 48** | 0, 0 |
| 201 to 232 (not used to choose) | 6 of 32 | **17 of 32** | 0, 0 |

Towns nobody plays that end in the hole: 2 of 1,440 before and after (101 to 148). The first break comes in month 21 or later, so it still takes years.

The target, "most worlds", is met in the second set and not in the first, so `fiscal_spendthrift_breaks` **stays report-only, its threshold unchanged**. More tuning of the money is not the answer. In 101 to 148, of the 19 worlds where programmes end above half the budget, 14 break. In 25 of the rest they end under 0.35 and 3 break: the council turned the bills down, or the player lost the seat. Tried on top of 0.7, each at 14 to 19 of 48: `contingency` 0.06 and 0.1, `service_floor` 0.93 and 0.95, `rate_step` 0.02 and 0.025, `lenders` 0.01. `rate_step` 0.02 and `service_floor` 0.95 also put more unplayed towns in the hole (20 and 8). On 32 worlds, 0.6 gave 13 and 0.8 the same 17.

### The flood's hall (a planted flood, small worlds 41 to 140)

| | Before the labour fix (7867132) | After it | Cap 0.7 | Cap 0.7, 0.65 |
|---|---|---|---|---|
| The hall changes the ending | 21 | 13 | 18 | **27** |
| Recovered, player at the hall | 35 | 30 | 31 | 51 |
| Recovered, nobody there | 16 | 17 | 13 | 24 |

The drop from 21 to 13 is itself within chance (z 1.5); the earlier 11 to 4 was over 40 worlds. 0.6 and 0.5 change no more endings than 0.65. The ending's text states how many homes are repaired, so it stays true.

### The impact estimate (`audit estimate --seeds 4`, worlds not in the fit, new numbers)

| | Old table | Refitted |
|---|---|---|
| Ranges that hold their twin (band 70 to 90%) | 81.8% | 80.6% |
| Laws failing an enforced check | 6 | **5** |

Parks and transit no longer fail; the hardship fund now does. Affordable housing, upzoning, the property tax and small-business grants fail with both. `homes_net` and `jobs_net` stay: the median twin over the ledger is 0.67 and 1.44 for homes and 0.88 and 0.85 for jobs, at three and five years.

### The gates

| Gate | Enforced | 16: before | 16: after | 32: after |
|---|---|---|---|---|
| `good_styles_vary_b` (≤ 0.6) | **again** | 0.625 | 0.4375 | 0.594 |
| the seven others enforced | yes | pass | pass | pass |
| `ladder_learned` (explorer less mixed ≥ 0.01) | no | −0.008 | 0.000 | −0.005 |
| `skill_gap`, `knowledge_matters` | no | fail | fail | fail |

`good_styles_vary_b` at 32 worlds is 19 of 32, one world from failing. It was 0.594 there with the old cap too: the 16-world failure was partly the small sample.

Transit, relief where the need is high against low (margin 0.25):

| Worlds | Before | Filter alone | Filter and cap 0.7 |
|---|---|---|---|
| 16 | 1.35 / 1.49 (t −0.2) | 2.06 / 2.31 (t −0.5) | 2.29 / 1.85 (t 0.8), passes |
| 48 | 1.81 / 1.60 (t 0.6) | 2.77 / 2.11 (t 2.1) | 2.88 / 2.20 (t 2.5), passes |

It passes at 32 as well. At 16 worlds the difference is still noisy, so a later change may trip it by chance: judge it at 48.

### What is fitted to the numbers, measured again

- **Storyline grader** (`arcs grade --seeds 16`, report-only bars passed, of 27 storylines): `exits_differ` 18 and 18, `median_agency` 19 and 18, `engaged_exit_share` 9 and 11, `turn_within_a_chapter` 19 and 19, before and after. The coverage check fails with both (11 endings or stages unvisited, then 13). The difference is the newcomers' story, raised in 1 of 16 worlds each time.
- **Opening draft** (`lab audition --probe`, 19 worlds): three openings each and no kind repeated, before and after. The strike is offered in 16 of 19 (13 before).
- **`audit gate`** (nightly, not blocking): its policy part fails for police staffing's effect on approval, and passed on the old content. At 24 worlds the effect is −0.5 points (t −1.0) against −0.8 (t −1.9) before: three worlds are too few to judge it, as the queue says.
- **Start ratings** are played, not fitted: no constant to change, and they were not compared.
- **Thirty years of towns nobody plays** (`audit stuck --seeds 16`): towns in a debt spiral 5.2% → 5.5%, fiscal holes lasting ten years 18 → 13, towns whose governing party never changes 17.9% → 18.0%. Every verdict is the same, as in `audit believe --seeds 8`.

## Effect

A council that keeps passing the dearest bills can now ruin its town in about two games in five, where it was one in six, and a careful one never does. Turning up to the flood's hall decides the ending in about a quarter of floods.

Left for the owner: whether "most worlds" should be asked only of worlds where the spendthrift gets its bills through.
