# Tuning baseline

**Date:** 2026-12-17
**Area:** the end-of-M6 tuning pass, step 1 (`TUNING_QUEUE.md`, "The pass, in order"): the audit and the bots before any number moves. Owner, 2026-12-17: "go ahead with the tuning queue".

## Parameter and change

None. This is the record the pass's changes are read against.

The build was the release build of `20f0669` (the owner's answers of 2026-12-16 and 2026-12-17 recorded, the delivery-weighted record and primaries merged). Every figure below comes from the base pack as committed there.

## Evidence

### Bots (`mandate-cli bots --seeds 16`, `--seeds 32`)

The gate ladder:

| Gate | Enforced | 16 seeds | 32 seeds |
|---|---|---|---|
| `idle_cap` (idle wins ≤ 0.15) | yes | 0.000 ✓ | 0.000 ✓ |
| `effort_matters` (best win rate) | yes | 0.938 ✓ | 0.750 ✓ |
| `exploring_alone_never_wins` (explore-only; rote median) | yes | 0.000; 0.688 ✓ | 0.000; 0.531 ✓ |
| `ladder_rote` (`mixed` share, wins) | yes | 0.735, 0.875 ✓ | 0.647, 0.750 ✓ |
| `ladder_learned` (explorer − mixed ≥ +0.01) | no | −0.0014 ✗ | −0.0102 ✗ |
| `knowledge_matters` (omniscient − blind `mixed` ≥ +0.03) | no | +0.0125 ✗ | +0.0095 ✗ |
| `skill_gap` (informed − rote: share ≥ +0.03, wins ≥ +0.10) | no | +0.059, +0.063 ✗ | +0.050, +0.000 ✗ |
| `good_styles_vary_b` (no style best in > 0.6 of worlds) | no | `explorer_coalition` 14 of 16 ✗ | 27 of 32 ✗ |
| `corrupt_not_dominant` (corrupt − best honest ≤ +0.10) | yes | −0.188 ✓ | −0.062 ✓ |
| `proxy_not_optimal` (directed − informed median) | yes | −0.313 ✓ | −0.301 ✓ |
| `secrets_not_decisive` (hunter − mixed ≤ +0.01) | no | −0.017 ✓ | −0.014 ✓ |

Win rates (first re-election), 16 / 32 seeds: idle 0.000 / 0.000; canvass 0.250 / 0.219; media 0.125 / 0.125; asks only 0.688 / 0.531; directed (skip only) 0.375 / 0.281; legislator 0.812 / 0.688; corrupt 0.750 / 0.688; `mixed` 0.875 / 0.750; the four informed styles 0.875–0.938 / 0.750.

Records on election day, 32 seeds: `mixed` 0.869, omniscient `mixed` 0.881, explorer 0.661, idle 0.117.

DEC-102 clause 7, the bots' `skips` section, 16 / 32 seeds:

- skip-only first-election wins 0.375 / 0.281, against the best single-action routine (asks only) 0.688 / 0.531: the bar holds;
- skip-only re-election 0.167 / 0.111, against the engaged newcomer's 0.786 / 0.875: clearly below (the clause's "about 40–45% against 60–70%" bands are not met at either end: both sit further apart);
- attending the stops against playing every turn: informed −0.7 / −0.9 points of share, the stand-in −3.6 / −2.6.

### What swings the player's race (`lab impact-report --seeds 32 --medium 0 --styles engaged,engaged/absent,passive`)

Party loyalty in the player's race, in points of margin signed for the player:

| Style | Races won | Mean size | Median | p90 | Over 40 | Decided by it |
|---|---|---|---|---|---|---|
| engaged | 24 / 32 | 18.7 | 12.3 | 41.4 | 4 | 7 |
| engaged/absent | 20 / 32 | 20.3 | 16.0 | 41.0 | 5 | 6 |
| passive | 3 / 32 | 22.9 | 16.5 | 46.5 | 7 | 4 |

"Decided by it": without the factor the race would go the other way. The engaged player's record decides 6 races.

- Engaged − passive: +58.5 points (median +59.6); the race goes the other way in 21 of 32. `the_player_swings_the_race` asks for at least +5.
- Scenes (engaged − `engaged/absent`, 27 worlds with a scene): +11.9 points; 4 flips. The test's band is 5 to 15.
- Party loyalty works for the player, not against them. It is positive in 26 of the engaged player's 32 races, and never below −16.4 points. In all seven races it decides, it carries a player whose own record term is negative (−10 to −29 points).
- The races the player cannot move are decided by the record term, not by loyalty. In 6 of 32 worlds the engaged player loses by 47 to 94 points, with a record term of −40 to −139 points. That term is mostly the town government's approval against the nation's, which the player's own play shifts by little (engaged − passive −8.8 to +21.1 points there).

### The audit

- **`audit gate`: fails** (exit 1), on its policy part. `policy.police_staffing` is `broken`: residents' approval −1.86 points (t −8.5) against a claim of better services. Every other template is `works` (wage floor) or `weak`. The believe part passes (migration `weak`), and so does rent. The estimate part is report-only and fails, as before.
- **`audit stuck --seeds 16`** (2,880 towns, 30 years, idle player): the executive's party never changes in **23.6%** of towns (`broken`; the proposed bar is ≤ 20%). Debt spiral 2.1% (`weak`). Closures without recovery in ten years: 300 of 3,862 (`works`). No unemployment pinned, no drained town, no rent runaway.
- **`audit turnover --seeds 16`**: the governing party keeps the office in 74.1% of 23,040 races. It keeps it in 63.5% of races in its first 4.5 years, and in 93.9% after 16.5 years. It keeps 50.2% where its approval trails the nation's and 91.1% where it leads by 6.8 points or more. The median margin is 39.5 points, and races average 2.05 candidates. Mean factors in a held race, in points of the margin: party 23.8, record 17.5, campaign 6.8, issues 3.8, change −8.4.
- **`audit policy`** (8 seeds a scenario, home town, 60 months): `works` flood defences, wage floor and property tax. `broken`: affordable housing (rent +1.0%, t 3.8), closure response (the labour supply side effect +1.0%), police staffing and rebuild fund. The other 8 are `weak`. Party unity 0.85 (`works`).
- **`audit believe`**: incumbency, plant closures, recessions by sector, rent and retrospection `work`. Migration is `weak`, turnout by age and class `broken`.

### DEC-076's targets

The bots measure the first re-election, not a whole career. The original calibration (DEC-076 §"Doing nothing") was idle 9%, ads-only 22% and active strategies 75–84%. Today, at 32 seeds: idle 0%, media (ads) 12.5%, and active strategies 69–75%. That is the low end of the band, below it for the legislator and corrupt routines.

No command measures the career-level targets: a full win at 5–10%, brutal early ends under 15%, story-rich runs at 80% or more, and no single ending above 50%. TEST_STRATEGY says the nightly run reports them, but neither `bots` nor the nightly workflow computes them.

## Effect

The baseline for the pass.

- Every enforced bot gate passes at both seed counts.
- `ladder_learned`, `knowledge_matters`, `skill_gap` and `good_styles_vary_b` fail at both.
- `audit gate` fails on the police law, outside the vote model.
- One-party towns are 3.6 points over the proposed bar.
