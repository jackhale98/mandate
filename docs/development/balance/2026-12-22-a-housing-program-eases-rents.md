# A housing program eases rents

**Date:** 2026-12-22
**Area:** construction jobs and the housing market (`economy.housing`), the audit's twins and gate. Owner, 2026-12-22 (`M6_CHECKLIST.md`): a housing program never leaves rents higher than building nothing would, unless the town is growing fast; a check holds it.

## Parameter and change

| Key | Before | After | Why |
|---|---|---|---|
| `economy.housing.law_building` (new) | none (a law's homes counted as the market's) | **0.13** | The building work each home a law adds takes, against the baseline's for each home started. |

Construction hires by `housing::building_work`: `(market starts index)^0.6 + law_building × (law starts ÷ baseline)`. The market's starts still move all of construction, as before: extensions, offices and repairs boom and slump with them. A law's homes are homes and no more. They are a program's homes, and what looser zoning lets builders start.

The market needs telling apart from the laws, so the state keeps the laws' starts (`Housing::law_starts`, absent when none; save v68, nothing to migrate). Nothing draws a new random number.

## Evidence

### The cause: the builders, not the new homes

Twins: the same seed and world, with the law from month 1 and without it, home towns of six worlds (`audit twins --only housing_program`, `--only upzoning`). Before the change, 24 twins, a program of 300 homes a year:

1. The program raises the starts index by 0.5 to 0.6 while it builds.
2. All of construction followed that index, so construction jobs rose 31 to 38%: about five jobs for each extra home started in a year. All jobs in the town rose about 1.9%.
3. Unemployment fell 1.0 point and the middle income rose 1.2 to 1.7%.
4. Fewer adults doubled up, so there were more households. Vacancy fell 0.4 points before a home was finished, and rent went up.

What it is not:

- **Newcomers.** With migration switched off the rise is the same (+0.68% at three years, +0.66% at five). The guess in the brief is refuted.
- **The price level.** It differs by about 0.01%.
- **The estimate's fit.** The twins themselves show the rise. The table reported it correctly.

### Rent against the twin (mean / median, %)

| Run | Program, 36 months | Program, 60 | Upzoning, 36 | Upzoning, 60 |
|---|---|---|---|---|
| Before (24 twins) | +0.72 / +0.42 | +0.71 / +0.30 | +0.77 / +0.53 | +0.22 / −0.03 |
| 0.40 (24) | +0.31 / +0.17 | −0.23 / −0.27 | +0.30 / +0.14 | −0.34 / −0.59 |
| 0.25 (24) | +0.09 / +0.03 | −0.53 / −0.52 | +0.21 / +0.29 | −0.57 / −0.78 |
| 0.15 (48) | −0.10 / −0.08 | −1.01 / −0.97 | +0.05 / +0.04 | −1.00 / −1.05 |
| **0.13 (48, the build as shipped)** | **−0.07 / −0.06** | **−0.95 / −0.90** | +0.08 / +0.15 | −0.76 / −0.69 |
| 0.10 (24) | −0.17 / −0.13 | −1.13 / −1.03 | −0.01 / +0.08 | −1.03 / −0.94 |

At 0.13 a program hires a little under one builder for each extra home a year, and construction jobs rise 5% where they rose 31 to 38%. That is a judgment of what a home takes, not a fitted number. At 0.10 the private building a program displaces takes more builders with it: the town ends the five years with 3% fewer construction jobs and 0.5% fewer jobs in all (0.3% and 0.2% at 0.13). Between 0.10 and 0.15 rents do not choose, so the enforced bot gates did: 0.12, 0.14 and 0.15 each fail one at 16 seeds, on one or two near-tied races (`balance/2026-12-22-the-refits-at-the-end-of.md`).

### What was tried first, and dropped

Making all of construction follow home starts only in part (a tenth) gave the same rents. It also took the building cycle out of every town, with a law or without one: a third fewer crises in 30 years (`audit stuck`, 13,992 → 9,320 at 16 seeds), more towns that never change party (22.1% → 29.3%), and almost no neighborhood short enough of homes for the developer's story (1 of 32 worlds in 14 months, against 9 where all of construction follows starts). So the change is to a law's homes alone.

### Towns that grow fast

"Growing fast" is measured without the law: adults up more than 3% in five years, the fastest tenth of the 48 home towns. Those towns need no exception. With the program their rents end 0.5 to 1.5% lower at five years, and at three between 0.4% lower and 0.1% higher. Rents fall further where a town grows faster (correlation −0.4 at three years, −0.3 at five), because a program relieves a tight town more. So the check has no exemption.

A single town can still end above its twin: 19 of 48 at three years (by at most 0.44%) and 2 of 48 at five (by at most 0.34%). Upzoning leaves the median town 0.15% above its twin at three years (0.53% before) and 0.69% below at five.

## Effect

- `audit gate` holds it: `housing_rents` runs a program on the home towns of six worlds at three seeds. The program's median rent must be no more than its twin's at 36 and 60 months. At most one town in ten may end more than 0.5% above (none of the 48 does now). (No upzoning in the gate: its median stands 0.15% above at 36 months.)
- `a_housing_program_does_not_raise_rents` (`worldgen/tests/delivered.rs`) holds it on five seeds in `cargo test`.
- The card says so: `secondary-housing-rents` said that homes "do not bring rents down"; it now says that rents ease only a little.

## Checked after the merge, on worlds not used to choose the value

0.13 was chosen on seeds 1 to 16, the seeds the gate uses, so it was run again to seed 64 (`bots --seeds 64 --detail idle --detail explore_only --detail mixed --set economy.housing.law_building=…`). First elections won on seeds 33 to 64, of 32:

| `law_building` | `idle` | `explore_only` | `mixed` |
|---|---|---|---|
| 0.12 | 3 | 3 | 29 |
| **0.13** | **2** | **2** | **29** |
| 0.15 | 2 | 2 | 31 |

All three are inside `idle_cap` (0.15) there. The gate at 16 seeds is what is fragile (one race is 0.0625), not the value.
