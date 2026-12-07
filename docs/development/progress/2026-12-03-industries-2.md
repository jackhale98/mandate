# Industries 2: several works a town, stocks by industry, the audit, the headlines

**Date:** 2026-12-03
**Status:** done on `industries-2` (M6 note 17's rest; `docs/design/INDUSTRIES.md` I2–I9, "What industries 2 built"). Built: most of I2, I7, I8, and the notice, reprieve and opening headlines. Waiting, with reasons: the rest of I2 and I3, I4, I5, I6. Done before: I3's openings and a buyer's investment (2026-11-24, 2026-12-01), I9 (small notes 4). Save v44 kept (no state field added). Outcomes moved on purpose: pins, seeds and fixtures re-recorded.

Design: DEC-110, `docs/design/INDUSTRIES.md` §4, §5, §8, §11; DEC-041 (keyed draws), DEC-053 (schema), DEC-054 (keys and arguments only), DEC-075, DEC-098.

## What was done

- **Headlines** (`mandate-sim/src/media.rs`). A plant's notice (`PlantThreatened`), reprieve (`PlantReprieved`) and opening (`PlantOpened`) are town news beside its closure: the town's paper runs the event's own headline (`headline-plant-threatened`, `-reprieved`, `-opened`, and `headline-plant-reopened`, new), with the plant's name parts, product and industry as arguments, as the closure's did. The story audit accepts them.
- **I2, several works a town** (`economy/plants.rs::found_works`, called by worldgen after `economy::init`, before history; `mandate-worldgen/src/places.rs::works_area`). After the works a town began with are named (`place_all`), each town gets more named plants up to a keyed number by class (`economy.industries.plants_per_town`: rural 0–1, town 1–2, city 2–4, metro 3–6), each at a new place of its industry's kind (factory, mine, mill, farm; never a second port) in a district of the kind that hosts it (industrial; rural), largest first, at least the class's smallest plant and at most `max_town_share` of the town's jobs. One named works an industry in a town. New places are appended after every place the towns began with (no id moves) and stand as play begins, so their manager and steward are seeded with everyone else's.
- **I8** (`environment/mod.rs`, `economy/industries.rs::stock_jobs`, `concerns.rs`). Each regional stock is drawn by the jobs of the industries that name it (mining and oil and gas the minerals, forestry the timber, fishing the fish); an extraction sector with no industries draws all three as before. A named works that closed within `economy.industries.worry_months` (36) adds its jobs, over the town's labour force, to its own district's decline and job losses (half to the districts next door), so the closure's worry is highest there.
- **I7, `audit industries`** (`mandate-cli/src/audit/industries.rs`; `mandate-cli audit industries --seeds 8 --years 30`). Per industry: national jobs at the end over the start against 0.35–2.0 and its trend compounded, closures, how many are explained (plant, industry, factor and a `Pressure` cause) and blamed on a factor under 1, the factors, notices, reprieves, openings, and the months its world index sat at a bound. Across them: totals exact every month, one story does not dominate, openings over closures, capacity lost a year, rank persistence of each town's mix, defining industries. **Enforced** (`pass`): every closure explained, totals exact, no industry's median outside 0.35–2.0. The rest is report-only (dated) until the tuning pass.
- **Content.** `economy.jsonc` → `industries`: `plants_per_town`, `worry_months`; `industries.ftl`: `headline-plant-reopened`. Schema regenerated.

## Waiting, and why

- **I2's name affixes and district words** (a town named "…haven" by its fishing, a "Quayside" district): they rename towns and districts chosen before the economy exists, so they need worldgen's naming to read the siting scores first; worth doing with the layout's art round. **Layout fit** is shown by the layout tests on the re-dumped towns (below), not by a new engine check.
- **I3's new works on a plot** (investment where no closed works waits) needs a world request that hands the economy back the new place's id (the economy cannot write the world) and a choice about pooling investment when nothing waits (holding it back slowed recovery in I1, departure 11): a tuning question. **People at a place opened in play** (a club ground, a works on a plot) need the characters domain to seed one place after play begins; no place the economy opens in play is new today (a works reopens where it stood, with its people).
- **I4** (industry targets for laws, `plant_support`, mods by jurisdiction, two families): policy code, `content/base/policies` and `policy_families` are outside this brief; `family.plant_rescue` and `Effect::PlantRelief` already push on one plant.
- **I5, I6** (town and map views, layers, `Subject::Plant`, conditions, the plant sheet): `mandate-protocol` and `web/` are outside this brief.

## Tests

`mandate-worldgen/tests/industries_2.rs` (5): towns hold several works, each at a place of its industry's kind, one plant a place, a second works place in its district kind, cities and metros at two or more on average; generated before history, no town over its class's most and no two worldgen works of one industry; each stock drawn by the industries that name it (a quarry draws nothing); a closure felt most in its works' district (six worlds, against the twin where it stays open); a notice, its reprieve and a works reopening each printed by the town's paper.

## Measured

Before is `claude/bold-brown-shyeug` at cd57f8a with `audit industries` added (the same audit file); after is this branch. Six worlds × 8 seeds × 30 years, idle (`audit industries --seeds 8`, `audit stuck --seeds 8`).

| Check | Before | After |
|---|---|---|
| `audit industries` pass (closures explained, totals exact, no industry outside 0.35–2.0) | pass | pass |
| Named plants open as play begins (48 worlds) | 2,258 | 2,524 |
| Closures over 30 years, all explained | 1,255 | 1,376 |
| Openings over closures | 0.377 | 0.411 |
| Closures blamed on the industry's own index (world) | 72.2% | 74.2% |
| Closures blamed on the stock | 70 | 25 |
| Capacity lost to closures a year (of start jobs) | 0.2% | 0.3% |
| Jobs at year 30 over year 0: textiles, vehicles, metals, machinery, mining | 0.353, 0.447, 0.454, 0.622, 0.835 | 0.380, 0.435, 0.438, 0.539, 0.963 |
| Manufacturing, resources, agriculture at year 30 | 0.615, 0.889, 0.810 | 0.592, 0.914, 0.810 |
| Rank persistence of towns' mixes (median) | 0.929 | 0.929 |
| Defining industries per small world (median); largest share of towns | 6; 0.433 | 6; 0.433 |
| Electronics' worlds; shipbuilding's | 0; 3 | 0; 3 |
| Closures without recovery after ten years | 105 (8.4%) | 96 (7.0%) |
| Highest town unemployment; a town's jump a year after a closure (max, p95) | 16.6%; 8.9, 4.2 points | 19.4%; 10.8, 3.7 points |
| Towns drained, pinned at 25%, rent runaways | 0, 0, 0 | 0, 0, 0 |
| Debt spirals (verdict `weak` both) | 21 | 33 |
| Crisis spans; lasting ten years | 7,293; 51 | 7,125; 42 |

Gates on this branch: `determinism --seed 2026 --turns 80` one hash (`675eb5cc…`, twice and through save, load and continue); `bots --seeds 16` exit 0, every enforced gate passes (report-only `knowledge_matters`, `ladder_learned`, `skill_gap` fail as before); `audit gate` passes (`estimate` report-only as before). No gate made report-only.

## Layout fit and size

The layout's towns (`web/src/hub/fixtures/towns-v2.json`) re-dumped from this engine (`DUMP_GEO=1`) for a check: seed 4242's metro had four factories, seed 99's two, and every layout v2 test passed on them (`checkTownV2`'s validity, reachability, footprints, the property towns) except the pinned-hash snapshot (expected). But `townScene.test.ts`'s route bar ("almost never jog") counted 56 jogs over its towns against 51 allowed (Fenoport, the metro with four works). The dump is not kept (nothing asserts it against the engine; `repin.sh` leaves it alone), so the bar still reads the old towns: a layout item for the lead (several works fit; their streets jog more). The engine (`scripts/build-wasm.sh`): 9,884,632 → 9,892,490 bytes raw (+7,858), 2,711,137 → 2,713,499 gzipped; budget 9,961,472.

## Pins, seeds and fixtures

`scripts/repin.sh`: the 16 spine proof games, the sample game's shape fingerprint (`770991cb8ca7cecf` → `16d67acbb4f21210`; no struct changed, so save v44 is kept), the town geography (`56d80905` → `be9f4642`), the v18 and asks fixtures. `tests/seeds.json`: ten requirements found again (`law_lapses_in_first_skip` 59 → 63, `player_race_for_the_executive_within_30_turns` 29 → 30, `promises_reachable_by_skipping` 18 → 21, `town_worry_readings_differ` 30 → 36, `law_mark_at_home_early` 30 → 31, `homes_law_mark_at_home_early` 35 → 62, `grants_law_mark_at_home_early` 52 → 68, `works_site_at_home_early` 86 → 307, `player_homes_bill_builds_early` 6 → 9, `draft_paper_with_five_people` 38 → 74); `works_site_at_home_early` was past the 64 candidates `seeds refresh` tries, so it was found with a wider search once and written in (the cached seed holds, so `seeds check` passes). View fixtures re-written (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`).

Seeds hard-coded in worldgen tests, each re-picked as the first that holds every test that uses it (as earlier waves did; their comments say so): the zoning fight 22 → 2 (`arcs_zoning.rs`, `director_arcs.rs`), the newcomers 2 → 10, the developer's front page 2 → 7 (`arc_pacing.rs`), the buyer 103 → 206 and its framed opening (24, town 17) → (2, town 9), the team 3 → 11, the insolvent town 3 → 27 (`fiscal.rs`). `media.rs` (`the_director_shifts_when_never_whether`) compares fates only for facts made before the first fact the director timed differently comes out (after that the two worlds differ for reasons of their own: at seed 7 a journalist busy with that story in one world raised a later fact's chance in the other; whether it came out was the same); 53 facts are still compared. `conditions.rs` `every_variant_evaluates_in_a_synthetic_state` fails on the base too (`former_officeholder`, from small notes 4): not touched.

Two tests in `mandate-wasm` read worlds that moved, scoped to what they mean: `mandate-wasm/tests/proposal_sheet.rs` (its world search now asks for an option still open that costs otherwise, a bill the budget pays, and the living wage as before: the first proposal it found had none of these, and the next, clean air, has options named by its district (`opt-air-hood = { $hood }`) that the web sheet prints without the proposal's arguments, `{$hood}`: a web bug, `ProposalSheet.tsx`'s `Option` and `termsText` use `tr.t(o.name_key)`, left for the web's owner) and `mandate-wasm/tests/visits.rs` (twelve turns, not six, for everyone at a workplace to be seen there by day: seed 1's business leader is the broker, who spends market days at the market, and is first at the business association on turn 11).

## The browser suite

The full Playwright suite against this build (`PW_PORT`, this checkout's engine): 400 tests in two sittings (the first was stopped by the session's time limit at test 314 and the rest were run on their own). One spec moved with the worlds: `interiors-round9.spec.ts`'s party office (both projects) found nobody out on the floor to stand beside in seed 20260's town, as 4242's had after audit fixes 4 and 7; 4242 has someone again, so it is tried first (its comment says so), and the spec passes 8 of 8. `smoke.spec.ts`'s first test missed "Turn 0" by its 5-second wait once, under the full suite's load, and passes on its own (5 of 5). Everything else passed or was skipped as on the base (34 skipped). Typecheck, lint, the unit tests and the build pass.
