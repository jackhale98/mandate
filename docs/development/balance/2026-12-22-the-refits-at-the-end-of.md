# The refits at the end of M6

**Date:** 2026-12-22
**Area:** everything fitted to the numbers (`TUNING_QUEUE.md`, "The pass", step 3), after the two model changes of the day: `balance/2026-12-22-a-housing-program-eases-rents.md` and `balance/2026-12-22-street-repairs-answer-the-upkeep.md`. "Before" is 00457e3.

## Parameter and change

| What | Before | After |
|---|---|---|
| `impact.jsonc` rows | fitted 2026-11-25, 1,440 twins | refitted, 1,536 twins (`lab impact calibrate --refit`: 8 seeds from 101, six worlds, default and maximum level) |
| `economy.attribution.homes_net` | 0.6 | **0.7** |
| Impact basis `repairs` | none | the share of the streets' need a law pays for, so the card reads what the law does to approval |
| `bots` `ENFORCED` | six gates | eight: `good_styles_vary_b` (0.6) returns and `secrets_not_decisive` (+1.0 point) joins, both at full thresholds |
| Start ratings, arc scorer, audition | constants | unchanged, measured again (below) |

**The refit tool lost rows.** `lab impact calibrate` skipped retired templates. Seven were retired into families since the first fit, and two mechanisms live only there now (`rent_cap`, `wage_floor`). A plain refit dropped their 60 rows and left the family cards with no estimate (`content validate` would have refused the file). The fit now uses every local template (`fit_templates`).

## Evidence

### The impact estimate (`audit estimate --seeds 4`, seeds 1 to 4, not those of the fit)

| | Before | After |
|---|---|---|
| Ranges that hold their twin (band 70 to 90%) | 73.5% | **81.9%** |
| Templates failing an enforced check | 6 of 8 | **4 of 9** |
| Cells failing coverage / size / level | 31 / 10 / 21 of 246 | 7 / 8 / 6 of 276 |
| Cells silent about a clear mean effect (report-only) | 42 of 246 | 47 of 276 |
| Wrong sign | 1 | 0 |

Rent under affordable housing, what the card's middle says against the twins' mean:

| Months | Before: says / twins | After: says / twins |
|---|---|---|
| 12 | −0.14% / +0.01% | −0.08% / 0.00% |
| 36 | −0.08% / +0.74% | −0.13% / −0.11% |
| 60 | −0.74% / +0.65% | −0.83% / −1.03% |

The `housing_supply` → `rent` coefficient is still positive (0.1, 2.2 and 0.34 at 12, 36 and 60 months; 12.2, 5.0 and 1.6 before). It is what is left after the law's spending, whose own rent coefficient is negative (−0.14 and −0.21 at 36 and 60). The sum of the two is what the card says, and it matches the twins. `zoning` → `rent` is −0.03, 0.71 and −0.57 (4.17, 4.0 and 0.22 before).

Twin over ledger (`homes_net`; the band is 0.67 to 1.5), three and five years, the fit's medians:

| | Before | After |
|---|---|---|
| Affordable housing | 0.98, 1.75 | 0.70, 1.45 |
| Upzoning | 1.53, 1.88 | 0.84, 1.37 |

`jobs_net` stays at 0.8: the median twin has 0.97 of the ledger's jobs at three years and 1.07 at five.

Four templates still fail an enforced check of the audit, which is report-only in `audit gate`. Small-business grants: tourism jobs 0.35 of the ledger at five years. Affordable housing, upzoning and the property tax: their worst cell holds 46%, 38% and 38% of the twins.

### The bots

| Gate | Enforced | 16: before | 16: after | 32: before | 32: after |
|---|---|---|---|---|---|
| `idle_cap` (≤ 0.15) | yes | 0.062 | 0.062 | 0.094 | 0.031 |
| `effort_matters` (best) | yes | 0.938 | 0.938 | 0.875 | 0.875 |
| `exploring_alone_never_wins` | yes | ✓ | 0.062 ✓ | ✓ | 0.031 ✓ |
| `ladder_rote` (`mixed` share, wins) | yes | 0.773, 0.938 | 0.759, 0.938 | 0.684, 0.812 | 0.689, 0.875 |
| `corrupt_not_dominant` | yes | −0.062 | 0.000 | −0.125 | −0.062 |
| `proxy_not_optimal` | yes | −0.321 | −0.364 | −0.301 | −0.358 |
| `secrets_not_decisive` (≤ +0.01) | **now yes** | ✓ | −0.008 ✓ | ✓ | −0.016 ✓ |
| `good_styles_vary_b` (≤ 0.6) | **now yes** | 10 of 16 | 8 of 16 ✓ | 25 of 32 | 17 of 32 ✓ |
| `ladder_learned` (≥ +0.01) | no | −0.0098 | +0.0078 | −0.0082 | −0.0028 |
| `knowledge_matters` (≥ +0.03) | no | +0.0106 | +0.0224 | +0.0163 | +0.0124 |
| `skill_gap` (share ≥ +0.03, wins ≥ +0.10) | no | +0.025, +0.000 | +0.025, +0.000 | +0.042, +0.063 | +0.022, +0.000 |

DEC-102 clause 7: skip-only first-election wins 0.375 / 0.250 at 16 / 32 seeds (0.438 / 0.344 before), against the best single-action routine's 0.688 / 0.500. The bar holds. Skip-only re-election is 0.00 / 0.125, the engaged newcomer's 1.00 / 0.93. Attending the stops is within 0.3 / 1.1 points of playing every turn for the informed style, and 4.2 / 3.4 for the stand-in (2.4 at 32 before).

**`idle_cap` at 16 seeds turns on near-tied races.** An idle player won 1 to 3 of the 16 as `law_building` went from 0.10 to 0.15, by shares of 0.504 to 0.560. 0.12 and 0.14 gave three wins and fail the cap; 0.15 gave one, but `explore_only` won another by half a point, which fails its gate. 0.10, 0.11 and 0.13 pass these two gates; only 0.13 was run through all of them, with its own fit. At 32 seeds 0.12 gives 0.094 and 0.13 gives 0.031, both inside the cap.

### Start ratings, arc scorer, audition

- **Start ratings** (`lab rate-start`, seeds 1 to 8, 16 runs each): win rates 1.00, 1.00, 1.00, 0.94, 0.00, 1.00, 0.94, 0.94 before; 0.94, 1.00, 0.44, 1.00, 0.44, 0.94, 0.75, 1.00 after. The rating is played, not fitted, so there is no constant to change.
- **Arc scorer** (`arcs grade --seeds 16`, report-only bars passed, of 27 arcs): `exits_differ` 16 → 16, `median_agency` 18 → 18, `engaged_exit_share` 8 → 9, `turn_within_a_chapter` 20 → 19. The coverage check fails before and after (10 and 11 endings no stand-in visits). New among them is `arc.layoffs:recovered`: the jobs crisis ends that way less often in worlds of its own making (the seed for its test moved from 16 to 87).
- **Audition** (`lab audition --probe`, 19 worlds): the drafts are the same with and without `Params::enforce_floors`, before and after. Every drafted opening meets the floors, each draft has three openings and no kind repeats. The switch stays off: turning it on changes nothing today.

### The other audits

| | Before | After |
|---|---|---|
| `audit stuck --seeds 16`: towns whose governing party never changes in 30 years | 22.1% | 23.1% |
| Crises in 30 years, 2,880 towns | 13,992 | 11,390 |
| Towns in a debt spiral | 1.8% | 2.8% |
| `audit turnover --seeds 16`: the party keeps the office | 73.1% of races | 72.3% |
| `sweep --seeds 8 --years 20` | passes | passes |

`audit gate --seeds 3` still fails on its policy part, for police staffing's effect on approval (−1.7, t −2.2), as before. The rent, belief and new `housing_rents` parts pass. `policies --check` and `--coverage`, and `determinism`, pass.

Fewer crises probably follow from the housing change, since a town hall's own program no longer sets off a building boom (not measured on its own). `law_building` leaves the market's own building cycle whole. A first design that also damped the market's cycle cut crises to 9,320 and raised the one-party towns to 29.3%, so it was dropped.

## Effect

Every enforced bot gate passes at 16 and 32 seeds, and two more are enforced. The impact estimate's ranges hold their twin more often, and its rent figures for a housing program agree with the twins. `ladder_learned`, `knowledge_matters` and `skill_gap` still fail at both counts and stay reported. Knowledge waits for the owner's decision 3. No constant was moved to pass them.
