# Industries I3: openings (a works on a new plot, and its people)

**Date:** 2026-12-09
**Status:** done (M6 (b), industries note 17's I3; `docs/design/INDUSTRIES.md` §3 and "What I3 built"). Save v55 (v54 is held for story sifting, merging first: a no-op `held_for_merge` step at key 53). Outcomes moved on purpose: pins, seeds and fixtures re-recorded.

Design: DEC-110, `docs/design/INDUSTRIES.md` §3, §5, §9, §10, §11 row I3; DEC-041 (keyed draws, ids never reused), DEC-053 (schema), DEC-054 (keys only), DEC-098 (a works is a physical thing of a town: `MunicipalityId` and `PlaceId`; nothing reads the player's town); OVERVIEW §4.3 (requests).

## What was done

- **A works on a new plot** (`crates/mandate-sim/src/economy/plants.rs`: `invest`, `plot_room`, `plot_district`, `open_plot`, `placed`, `works_area`). Where no closed works waits and the town has land (fewer works places than `plots_per_town`), `plot_share` of what idle labour draws gathers in the town's pool; at the class's smallest plant the best-sited investing industry without a works here takes a plot in its district kind's least-built district. The economy asks the world (`Effect::WorksOpen`); the world opens the place with the next id as the day ends (`scheduler::apply_world`, now given the content) and hands it to `economy::plants::placed`, which records the plant (next id, capacity moved out of the unnamed firms, so totals stay exact), `PlantOpened { reopened: false }` caused by `Pressure::SlackLabour`, and asks for its people.
- **People at a place opened in play** (`crates/mandate-sim/src/characters/staff.rs`; `characters::seat` and `characters::employ` factored out of `seed_named`, draws unchanged). `Effect::StaffPlace` seats the place's people by the play-begins rule and keyed draws (manager by chance, steward), then `hired` hands of each occupation of its kind (`occupation.works_hand`, three at a factory, mill or mine), Named; staff bond to the leader. Nothing during history.
- **History.** The burn-in opens works on plots too; at its end every place's `opened` is cleared (`Engine::burn_in`), so they stand as play begins and are planned and peopled like the rest.
- **Content** (schema regenerated): `economy.industries.plots_per_town` [2, 4, 6, 8] and `plot_share` 0.5 (first guesses); `OccupationDef::hired`; `occupation.works_hand` (appended, `chance` 0) and `occupation-works_hand` in English. Headlines, event lines and the "Why?" line already existed (`headline-plant-opened`, `event-plant-opened`, `why-pressure-slack_labour`).
- **Worldgen** (`places::works_area`) reads the engine's rule.
- **Save v55** (`mandate-save`): the requests `works_open` and `staff_place`; migration `works_on_plots` at key 54 (nothing to carry); `held_for_merge` (no-op) at key 53 for story sifting's v54. `DATA_MODEL.md` updated.
- **Seed requirement** `works_opened_at_home_early` (`crates/mandate-seeds`): an idle small world where a works opens on a new plot at home within 40 turns, is listed, and is printed within 3 more.
- **Browser spec** `web/e2e/plant-opening.spec.ts` (390 × 844, scale 2): the street's plan gains a works place, the places list shows it, the paper prints "New … for …: N jobs" and its "Why?" opens. `PLANT_SHOTS=<dir>` writes the screenshots.

## Tests

`crates/mandate-worldgen/tests/industries_openings.rs` (4): a works opens on a new plot with its people (a new place of its industry's kind, in a district of the kind that hosts it, opened in the run, listed by its town; a running plant with the next id, not reopened, caused by slack labour; the steward and the hands seated, living in town; the industry's capacity is its firms plus its open plants); deterministic twice and through a JSON save, load and three more months; a reopened works keeps its place id (a new plant id, no place added); works opened in history stand as play begins, with people.

## Measured

See `docs/design/INDUSTRIES.md`, "What I3 built" (`audit industries`, before and after).

## Screenshots (phone, 390 × 844, scale 2)

`web/e2e/plant-opening.spec.ts` on seed 132 (`works_opened_at_home_early`): a hosiery works opens in Oakridge on turn 7 (`img/`):

- `plant-opening-street-390.png`: the new factory in the street, labelled, beside the player's home.
- `plant-opening-news-390.png`: the Oakridge Chronicle's "New hosiery works for Oakridge: 62 jobs".
- `plant-opening-why-390.png`: its "Why?": "A new hosiery works opened in Oakridge with 62 jobs", from "People in the town were out of work, and idle hands draw a new works".

## Saves, pins, fixtures, seeds

Outcomes change on purpose. More works stand as play begins, works open and close in play, and a new works brings new people.

- **Save v55.** The shape pin is now `(55, ddbe8d2822f9aa9b)`. Version 54 is held for story sifting: key 53 is a no-op `held_for_merge`, to be replaced at the merge.
- **`scripts/repin.sh`** re-recorded:
  - the spine proof's PINS and BEFORE_ARCS (all 16 games);
  - the v18 golden and the asks fixture;
  - the town geography (`ca405f22` → `f5b24c30`);
  - the seeds.

  `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm` re-recorded the web fixtures (card, draft, exchange, pocket, proposal, interior).
- **Seeds that moved in `tests/seeds.json`:** `player_race_for_the_executive_within_30_turns` 30 → 32, `town_worry_readings_differ` 43 → 62, `law_mark_at_home_early` 32 → 35, `homes_law_mark_at_home_early` 79 → 92, `grants_law_mark_at_home_early` 68 → 75, `works_site_at_home_early` 332 → 375, `recovery_patched` 1 → 6, `crisis_arc_ends_early` 3 → 13.
- **New: `works_opened_at_home_early`, seed 132.** The refresh searches 64 seeds past the cached one, and seeds 1 to 120 hold only one world where this happens, so 132 was found by a wider scan and written to the cache. Of seeds 121 to 320, 8 open a works on a new plot at home within the act, and the paper prints all 8.
- **Test seeds re-chosen**, each with a dated comment:

  | Test file | Seed | Old | New |
  |---|---|---|---|
  | `arc_pacing.rs` | `DEVELOPER_SEED` | 17 | 1 |
  | `arcs_batch1.rs` | `DEVELOPER_SEED` | 32 | 34 |
  | `arcs_batch1.rs` | `NEWCOMERS_SEED` | 10 | 18 |
  | `arcs_batch2.rs` | `BUYER_SEED` | 803 | 14 |
  | `arcs_batch2.rs` | `BUYER_FRAMED` | (2, 9) | (2, 11) |
  | `arcs_batch5.rs` | `RECOUNT_SEED` | 1 | 4 |
  | `arcs_batch5.rs` | `OVERTURN_SEED` | 3 | 6 |
  | `arcs_batch5.rs` | `BRANCH_SEED` | 11 | 12 |
  | `arcs_batch5.rs` | `LEANS_SEED` (was a literal) | 8 | 11 |
  | `arcs_zoning.rs` | `ZONING_SEED` | 1 | 2 |
  | `saves.rs`, the knowledge-ledger migration | — | 64 | 72 |
  | `draft.rs` (mandate-wasm) | `AHEAD` | 5 | 192 |

  For `AHEAD`, no world in seeds 1 to 1200 looks ahead without the strike: the team qualifies in every world as play begins. `session_ahead` now drops the team as well.
- **Two latent faults the new worlds exposed**, both fixed:
  - **A family law's event line had no `$plant` or `$hood`.** "Clean air at { $plant }" was missing its names in the event and in the paper's work story. `views::put_policy` now adds the proposal's names, as the bill view already does.
  - **A talk test failed on a namesake.** `talk.rs` `exchanges_leak_nothing_hidden` counted a townsperson who shares the player's name as a leak. It now passes over the player's own name, as it already passes over a cast member's namesake.

## Checks

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test`: passes for mandate-sim, -worldgen, -save, -content, -protocol, -seeds and -wasm.
- `mandate-cli content validate`: ok, with the 5 warnings already there before this change.
- `scripts/repin.sh --check`: every pin current.
- Web: `npm run typecheck`, `npm run lint` and `npm test` (660 passed) all pass. The engine views pin passes on a fresh node build. `e2e/plant-opening.spec.ts` (phone) passes.
- WASM (`scripts/build-wasm.sh`): 9,754,659 bytes raw and 2,737,114 gzipped, under the 9,961,472 budget.

## Left

- **The ratio for a random country alone is under the band.** Openings over closures are 0.335 there (3 seeds). Across all scenarios they are 0.416 on 18 worlds and 0.534 on 48. Tuning is I7's.
- **Towns hold more works,** up to `plots_per_town` places (8 in a metro). Every street tried laid out, but a small district with more works is worth a look in the street battery.
- **Only a works opened in play takes on hands.** Works standing at the start keep only the people they began with.
- **`works_opened_at_home_early` is a rare world** (about 1 in 25). A later change to outcomes may push it past the refresh's 64-seed window, and then it would need a wider scan by hand.
