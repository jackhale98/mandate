# What swings the player's race

**Date:** 2026-12-16
**Area:** elections (`politics.vote`, `politics.campaign`, `exchange_params.world`). The playtest of 2026-12-15, FIX 6.

## Parameter and change

None applied. The weights were measured, and two candidates were tried. Neither is applied (AGENT_CONTEXT rule 11). Both are proposed for the end-of-M6 pass in `TUNING_QUEUE.md`.

- `politics.vote.party_weight`: 1.4 → 1.0 (tried).
- `politics.campaign.persuasion_per_canvass`: 0.03 → 0.06 and 0.09 (tried).

## Evidence

The command was `mandate-cli lab impact-report --seeds 32 --medium 0 --styles engaged,engaged/absent,passive`: 32 small worlds from seed 101, a term each, on the clarity branch. `impact-report` now lists each race's factors, signed for the player (`terms[].races[][3]`, and `by_style.<style>.race_factors`).

What makes up the player's margin, in points. "Mean size" is the mean absolute value of a factor in the player's race:

| Style | Party | Record | Campaign | Valence | Issues | Shock | Races won |
|---|---|---|---|---|---|---|---|
| engaged | 20.7 | 31.5 | 2.6 | 4.6 | 6.4 | 7.7 | 25 / 32 |
| engaged/absent | 20.8 | 34.0 | 2.5 | 4.7 | 6.6 | 7.9 | 21 / 32 |
| passive | 23.2 | 50.6 | 3.7 | 5.1 | 7.7 | 9.7 | 5 / 32 |

Party loyalty is the second factor, not the first:

- Its median is 10 to 17 points and its 90th percentile 46 to 52. It is over 40 points in 4 to 6 of 32 races (the playtest's +47 was one of these).
- It decides 5 to 7 of 32 races: without it, they would go the other way.

What the player's play swings: the signed margin, from one style to the other in the same world.

- **Campaign and record** (engaged against passive): +60.9 points on average (median +59.8). The race goes the other way in 20 of 32 worlds. In the six worlds where party loyalty is over 30 points, the swing is still +37 to +52 points.
- **Scenes** (engaged against `engaged/absent`, in the 26 worlds with a scene played): +14.2 points (median +13.5). The race goes the other way in 4 of 26.
- **The campaign factor alone** is 2 to 4 points. It is net of the opponents' campaigning: each side's canvassing mostly cancels the other's.

The candidates:

| Change | Party p90 | Decided by party (engaged) | Engaged wins | Engaged − passive | Scenes |
|---|---|---|---|---|---|
| none | 50.9 | 5 | 25 / 32 | +60.9 (20 flips) | +14.2 (4 flips) |
| `party_weight` 1.0 | 34.5 | 6 | 19 / 31 | +56.5 (17 flips) | +13.7 (4 flips) |
| `persuasion_per_canvass` 0.06 | n/a | n/a | 23 / 32 | +63.7 (19 flips) | +12.5 (3 flips) |
| `persuasion_per_canvass` 0.09 | n/a | n/a | 19 / 32 | +55.9 (16 flips) | +16.1 (2 flips) |

## Effect

The current weights already let the player's play swing the race by more than the target of 5 to 15 points:

- the record and the campaign together: about 60 points;
- the scenes: 14 points.

Party loyalty is large only in the few safe seats.

- **`party_weight` 1.0** trims those safe seats (p90 51 → 34 points). It also costs the engaged player 6 of 31 wins, a balance change beyond this fix.
- **`persuasion_per_canvass`** does not raise the campaign factor. Opponents canvass too, and the engaged player wins less.

What the playtest saw is a matter of explanation, not of weights. A loss read as "party loyalty" with nothing the player did beside it. This pass answers it with:

- the race's factors on every Why? (`WhyView.race`);
- weekly polls from the campaign's first day;
- the scene's "What decided it".

The test `lab::impact_report::tests::the_player_swings_the_race` (ignored, release) holds the spread: engaged − passive at least 5 points, and the scenes 5 to 15.
