# Industries I4: industry policy

**Date:** 2026-12-09
**Status:** done (M6 (b), industries note 17's I4; `docs/design/INDUSTRIES.md` §7, §10 and "What I4 built"), except two gates: the WASM size budget (the engine is over it, below) and `audit industries`, which fails on textiles (below). Save v57. Outcomes moved on purpose: pins and fixtures re-recorded.

Design: DEC-110, `docs/design/INDUSTRIES.md` §7, §10, §11 row I4; DEC-092 (families), DEC-098 (laws keyed by jurisdiction, offices from the constitution), DEC-041 (no new state but one enum variant; no draws), DEC-053 (schema), DEC-054 (keys only).

## What was done

- **Industry targets** (`mandate-content/src/types/policy.rs`): `sector_subsidy` and `sector_capacity` take `industry` (an id, or `@slot` in a family); the sector is the industry's own, filled as the pack loads (`bundle.rs`) or a family bill is composed (`policy/resolve.rs`). `PolicyMods` gains `industry_subsidy`, `industry_elasticity`, `industry_capacity`; the economy adds an industry's support to its sector's (`economy/industries.rs`).
- **`plant_support`** (relief on one works' margin, costed per job at the works) and **`investment`** (jobs a year into the town's investment pool). The closure rule reads `m = effective × (1 + margin + relief + support)` (`economy/plants.rs`, `Step.support`); `plants::jobs_at` prices the cost. Content refuses `plant_support` outside a family and an unknown industry (`validate/policy.rs`); `impact.jsonc` lists both as arithmetic.
- **Mods by jurisdiction** (`policy/mod.rs`): `mods_for(st, content, world, m, funded)` folds over the town's own laws, its region's and the nation's (`PolicyState::over_town`); a law with an area only where it reaches; a whole jurisdiction's amounts shared evenly among its towns; a local tax rate from the town's own laws only. Every caller passes the world.
- **`BindDef::Industry { of_slot, defining, threatened }`** and `BindDef::Place.plant` (works by plant status; `most_at_risk` then ranks by how far under its lines). `Bound::Industry` (save v57). Arguments `<slot>_key` and `<slot>_talk_key` on the proposal and its bills (`ProposalView.args`, `BillFamilyView.args`).
- **The browser renders a family's key arguments** (`web/src/i18n/fluent.ts`, outside the task's files; a test in `fluent.test.ts`): the content check requires `$hazard_key`, `$industry_talk_key` (its test holds it), while the client passed a key's text only as `$hazard` (DEC-054), so such text printed a raw `{ $… }`; found by the screenshots. The client now passes both names.
- **Families** (`content/base/policy_families/industry.jsonc`, new): `family.plant_rescue` (moved from `economy.jsonc` and rebuilt round `plant_support`, with a reach axis whose second option subsidises the works' industry) and `family.inward_investment` (`investment`, offered as serviced land or a rates holiday). `family.closure_response`'s rehire subsidy binds the closed works' industry. English in `families.ftl`; `ledger-plant_support_pts`, `ledger-investment_jobs` in `base.ftl`.
- **Docs**: `INDUSTRIES.md` ("What I4 built", with the departures), `DATA_MODEL.md` (v57), `M6_CHECKLIST.md`, three `TUNING_QUEUE.md` rows.

## Tests

- `crates/mandate-worldgen/tests/industries_policy.rs` (3): a regional law on one industry is read in every town of its region and no other, a national one in every town, and the sector's subsidy stays empty; twins a year apart, the industry's jobs rise in every town of the region and the rest of its sector moves less than a quarter as much; a works at its review between the notice and review lines is served a notice without the law and returns to full time with 12 points of support.
- `crates/mandate-wasm/tests/industry_families.rs` (2): the rescue opens on a works under notice, bound to it and its industry, names the industry in the proposal's and the bill's arguments, is drafted and passed, puts support on the works and aid on its industry (not its sector) and is costed by its jobs; a closed works opens the bid for investment, which is drafted, passes and draws investment.
- `crates/mandate-content/tests/policy_families.rs`: `industry_slots_and_targets_validate`.
- `mandate-cli policies --coverage` and `--check` pass; `content validate` ok (5 warnings, as before).
- **`audit industries` fails** (48 worlds, 30 years, idle): textiles ends at 0.335 of its jobs against a band of 0.35 (the integration head: 0.356, a pass). Measured with the same build: both new families off by a patch, 0.358 (passes); inward investment alone off, 0.336; every law kept to its own town, 0.335. So it is the rebuilt rescue, which councils pass in these runs: nine of 45 worlds' textiles ratios move, mostly down (the median world, `industrial_decline` seed 7, 0.369 → 0.336; two worlds with one small mill lose it). Closures explained and totals exact pass. Not tuned (numbers wait for the M6 pass; `TUNING_QUEUE.md`), no assertion changed.
- `doctor::pool::every_pool_dilemma_comes_up_and_names_what_it_reads` (`mandate-cli`) fails on `dilemma.port_berths` (no port expansion in 32 careers). It fails the same way on the integration head (`af29317`, checked): not this branch's.

## WASM size

`scripts/build-wasm.sh` (profile `release-wasm`, name section removed): **9,959,204 → 9,987,047 bytes** (+27,843; 2,811,488 gzipped; the integration head was 2,268 under the 9,961,472 budget, now 25,575 over). By `twiggy diff` on the named builds: serde's code for the new mechanism variants and fields, `BindDef::Industry`, `Bound::Industry` and `PlantRef` about 11 KB; the binder (`Binder::bind` +2.4 KB, `towns`, `binding_args`), `mods_for` (+1.4 KB), composition and the impact book about 10 KB; read-only data +2.9 KB (the content pack +1.7 KB deflated). The budget was not raised: `npm run build` fails on it (the precache limit is the same 9.5 MiB). The screenshots below were taken from a build with that limit raised locally and put back.

## Screenshots (phone, 390 × 844, scale 2)

Seed 30, small, local knowledge, turn 3: the rescue deal for Thorne's steelworks in Oakermoor, under notice, at the town hall's desk (`img/`):

- `i4-rescue-desk-390.png`: the desk lists it ("while Thorne's steelworks is short of orders").
- `i4-rescue-sheet-390.png`: its sheet: "Only the steel and the foundries are touched, not every works in town."
- `i4-rescue-reach-390.png`: "Who it helps", the option "The works and all of the steel and the foundries" chosen.
- `i4-rescue-drafted-390.png`: drafted.

Taken by a throwaway spec (not committed: it would need a seed requirement in `mandate-seeds`).

## Saves, pins, fixtures

- **Save v57**: `Bound::Industry`; migration `industry_slots` at key 56 (nothing to carry). Shape pin re-recorded.
- **`scripts/repin.sh`**: seeds unchanged; the spine proof's 16 pins moved (event counts up 2% to 8%; not broken down by kind, but the rescue now binds a works and its industry, and laws reach plants and industries they did not); `v18_campaign_continued.mndt` and `asks.fixture.json` re-recorded (the latter was stale before this branch: the region and nation arguments of an ask's text).
- **`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`**: the web fixtures re-recorded.

## Left

- The WASM budget (owner: raise it, or a size task).
- `audit industries`' textiles band: the rescue's numbers, at the tuning pass.
- `dilemma.port_berths` never comes up in the pool test (pre-existing).
- Funding a regional or national law: finance funds each law from `fin.local[p.jurisdiction]`, a town's treasury, whatever the tier.
- The audit's §7 twin checks over eight seeds and each industry class (`audit industries`).
- The bill view's "needs +0.06; this bill gives +0.04".
- The impact line under a rescue's options: the estimate counts the deal's cost but not the jobs `plant_support` keeps (it is arithmetic in `impact.jsonc`), so "This works alone" reads "Fewer jobs overall"; the industry option's line names the sector ("130 jobs supported in Manufacturing"), not the industry. Seen in the screenshots.
- Pre-existing, found here: the client gives no arguments to an option's description or a secondary effect, so `opt-rebuild-higher-desc`, `secondary-port-lorries` and `secondary-wall-river-view` still show a raw `{ $… }` in the browser (the content check does not know which keys take arguments). DEC-054 says key arguments arrive without their suffix and the family check requires it: one of the two should change.
