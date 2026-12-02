# Housing by neighbourhood

**Date:** 2026-12-02
**Status:** built (M6 checklist, "The player's impact", item 3; the follow-up of `progress/2026-12-02-laws-in-street.md`: "Per-neighbourhood housing, so building sites follow where the homes actually go"). DEC-116 proposed (DEC-019's one market per town kept). Save v43 after merging with story gaps (migration `hood_housing`: nothing carried; an older town is split at its first month).

Design: the owner's standing goal (the player feels their decisions change the town; each run feels different); IMPACT_REPORT.md finding 3 (a housing law adds 0.46% to the town's stock); DEC-041, DEC-053, DEC-054, DEC-092 (`area`), DEC-098, DEC-099. Mechanisms only: the new numbers (land by kind) are first guesses in `TUNING_QUEUE.md`.

## What existed

Housing was one market per town (`economy::housing::Housing`: stock, households, vacancy, rent, price, pipeline). Population is kept per neighbourhood; movers between towns followed a gravity model with the town's vacancy as room and then settled in its neighbourhoods by adults; nothing moved people between a town's neighbourhoods except the displaced (DEC-090 D8). A law's `area` reached hazard protection, disruption, grievances and payments; a homes programme's `area` was ignored (M6_ENGINE_CONTRACTS §2.5 listed `housing_supply` as area-aware), and the homes mark picked a district by a keyed draw.

## What was built

- **The split** (`economy::housing`): `Housing::hoods` holds each neighbourhood's stock, households, vacancy, pipeline, starts, public starts and its share of the town's programmes with no area (`HoodHousing`, in the town's neighbourhood order). The town's stock, households, pipeline and starts are their sums (`Housing::total`, every month). Split at world generation and, for an older save, at its first month, by the adults living in each (`housing::split`).
- **Rent and price stay the town's** (one market, DEC-019). A neighbourhood's pressure is its vacancy.
- **Where homes are built** (`housing::step`, `build`): builders replace each neighbourhood's share of the stock; what they build beyond it answers the town's price and the neighbourhood's own vacancy gap, leaning to land (`economy.housing.land` by kind, normalised over the town: a town at rest stays at rest). Zoning with an `area` scales building there only (`PolicyMods::hood_starts_multiplier`), without one town-wide. A programme with an `area` builds there, shared evenly (`PolicyMods::hood_housing_units`); one without builds where builders would (stock × land × local need × local zoning).
- **Who lives there:** the town's households are placed by the adults of each neighbourhood (`housing::place_households`); movers into a town settle by adults × the room empty homes offer (`population::settle`, the gravity model's room term per neighbourhood), so homes built draw people. A disaster's damage falls on the neighbourhoods it hit (by their relative hit, read from the population's `HoodDisaster` requests without taking them: `EffectQueue::peek`).
- **What reads it:** the homes law mark stands where the programme's homes start (`law_marks::homes_delivered`: its area, else each neighbourhood given at least half a site's homes a year by the last month's split, else the one given most); a door stands empty by its neighbourhood's vacancy; a programme with an `area` is credited by the area's residents (homes over the area's stock, `population::Credit::add_local_homes`); the `housing` condition takes a `slot` (an arc's role bound to an area: its homes standing empty and `$vacancy`, the arrivals still the town's), and the newcomers' story eases when its neighbourhood's homes stand empty again (the only arc edit); the developer's `$vacancy` stays the town's (its raise reads the town before a neighbourhood is cast, and its text names the town). The town view sends each neighbourhood's homes (`TownHoodStateView.housing`, optional: stock, vacancy, pipeline, rounded as the town's). `lab impact-report` reads homes and vacancy by neighbourhood and reports, for each style against passive, the neighbourhood where it built most against the town (`where_built_most`).
- `scripts/repin.sh` now records the save version beside the shape fingerprint (it kept the old number before).

## Tests

- `economy::housing` (six new): the split keeps the town's figures and the town stays the sum of its neighbourhoods under every rule and after damage; a split town at rest stays at rest whatever its land; a programme with an area builds there (that neighbourhood's homes and vacancy against the others' and against the same programme with no area); zoning with an area scales building there only; building beyond replacement leans to land; damage falls where the strike hit.
- `mandate-worldgen/tests/hood_housing.rs`: every town of a played world is the sum of its neighbourhoods for ten turns; movers settle where homes stand empty (one neighbourhood given a fifth more homes against the same world without them); a programme with an area changes that neighbourhood (against the same programme with no area, and none).
- `mandate-worldgen/tests/conditions.rs`: `housing` with a slot reads the area cast in it, not the town's; an unknown role or no run never holds.
- `mandate-wasm/tests/law_marks.rs`: a programme with an area starts its homes there and nowhere else, and its sites stand there; with no area, every site stands where its homes start and the neighbourhood given most has one, turn after turn, and the same programme with an area elsewhere shows there alone (the control); the same world gives the same sites.

## Measured

| Check | Before (87c23ee) | After |
|---|---|---|
| `determinism --seed 2026 --turns 80` | one hash `d982d622…` | one hash `1ad14362…` (twice and through save/load) |
| `bots --seeds 16`, enforced gates | all pass | all pass |
| `bots`, report-only | `ladder_learned` fails (explorer − mixed 0.0047), `knowledge_matters`, `skill_gap` fail | `ladder_learned` passes (0.0155); the other two still fail; idle wins 1 → 2 of 16 (`idle_cap` passes) |
| `audit gate` | pass | pass |
| Engine (`scripts/build-wasm.sh`) | 9,744,679 raw, 2,665,378 gzipped | 9,765,277 raw (+20,598), 2,672,426 gzipped; budget 9,961,472 |
| A 600-home programme for seed 3's smallest district, two years (`hood_housing` test) | (the town's stock only: +1.6%) | that district +28.3% homes, 18% of them empty; same programme with no area: +1.3%, 4.3% empty; none: −0.5%, 3.3%; the town +1.6% either way |
| `lab impact-report --seeds 32 --medium 8`, the housing style against passive (affordable homes and upzoning, no area) | homes +0.24% (median), rent 0.00%, 225 homes | homes +0.17%, rent 0.00%, 84 homes; where it built most (27 worlds): that district +0.31% against the town's +0.29%, vacancy +0.2 points in both |
| Same, change over the term, passive (median) | rent +17.6%, homes +1.41% | rent +15.4%, homes +1.50% |
| Divergence ratio (styles / worlds, 40 worlds) | 0.64 | 0.56 |

Reading: a law with an `area` now changes its neighbourhood a great deal (and for an oversized programme leaves many of its homes empty for a while: there are no moves between a town's neighbourhoods but arrivals, so they fill slowly). The standard menu's homes and zoning bills have no area: their homes go where builders would build, close to each neighbourhood's share of the stock, so the neighbourhood that gains most gains about what the town does. Town-wide, building beyond replacement now leans to land where adults grow, so towns build a little more and rents rise about two points less over a term in every style. The housing style's paired gains moved with which laws pass and when (politics differs between the runs: the player passed affordable homes in 19 worlds of 40 before and 17 after, upzoning in 14 and 16, not the same worlds nor at the same turns).

## Seeds and fixtures moved

The worlds move (the burn-in's towns build and settle differently), so every pin was re-recorded (`scripts/repin.sh`: the spine proof, shape v42 (v43 once merged with story gaps), the town geography, the v18 fixture, the asks and layout fixtures) and the web fixtures with `MANDATE_WRITE_FIXTURES=1` (career card, draft, exchange, pocket, proposal, interiors). Seeds re-picked by what each test needs, nothing loosened: `tests/seeds.json` (six requirements: `draft_paper_with_five_people` 15 → 38, `fiscal_arc_early` 13 → 20, `fresh_colleague_and_bill_before_council` 53 → 60, `homes_law_mark_at_home_early` 33 → 35, `law_mark_at_home_early` 21 → 30, `town_worry_readings_differ` 22 → 30); the zoning fight 9 → 22 (`arcs_zoning.rs`, `director_arcs.rs`); the institution 13 → 2; the flood 117 → 118; the developer's front page 15 → 27; the framed buyer (28, town 22) → (24, town 17); the flood beside the round 111 → 112; the draft that looks ahead 267 → 380. The new worries' twins now edit the neighbourhoods' homes (the town's are their sums). Playwright, the whole suite against a build of this branch (desktop and phone): 271 passed, 100 skipped, 1 failed: the draft spec's first test, which ran before its fixture was re-recorded; `draft.spec.ts` again on the new fixture: 6 passed, 2 skipped.

## Not done, and open

- A rent of the neighbourhood (a premium on local vacancy): rent stays the town's; a rent cap with an `area` still caps the town's rent.
- Moves between a town's neighbourhoods other than arrivals and the displaced: a neighbourhood that builds fills only as fast as people come to the town.
- The standard menu's homes and zoning bills cannot name a neighbourhood (only the rebuild family's option, the flood wall's levy and tests do); a "where" axis for them is a content and drafting task.
- The street's boarding and building sites still read the town's vacancy and pipeline (`web/src/hub/layoutV2/dress.ts`); the view now sends each neighbourhood's.
- The impact estimate and the ledger count a programme's homes against the town's stock, an area's included.
