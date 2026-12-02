# Works, transit and clinic hours you can see; laws on the town map

**Date:** 2026-12-02
**Status:** built (M6 checklist, "The player's impact", item 3, "make it visible"; follow-ups of `2026-12-02-laws-in-street.md`). The works art kit's full sites (DEC-099, art round 8) are drawn in the street for works the kit knows, each on the ground it belongs on and by its stage; an approved works posts a notice; a transit service and clinic hours leave marks; the town map badges every neighbourhood's law marks and names them in its text. View, drawing and text only: no state, no outcome, no save change; no pin moved.

Design: the owner's standing goal (M6_CHECKLIST, "The player's impact"); DEC-099 (works you can see); DEC-054 (the engine decides kind, cue and place; the web draws); DEC-041 (the look keyed on the world and the works); DEC-098 (keyed by the town's `Jurisdiction`; no office named).

## What was built

- **Works sites** (`mandate-protocol/src/law_marks.rs`: `TownWorksSiteView` on `TownLawMarkView.works`, `WORKS_FORMS`, `works_form`). A works whose kind the kit draws in full carries its site: the kit's kind and the ground it belongs on (`flood_wall`/`levee` → `bank`, `community_centre`/`clinic`/`library`/`incubator` → `civic` on a `plot`, `housing` → `plot`, `road`/`road_scheme` → `road`), its stage (`approved`, `building`, `open` (ageing shows open), `stalled`, `abandoned`), whole percent built, months idle since the stall (an abandoned works counts the months to give one up), and a seed keyed on the world and the works. Other kinds (a park, market stalls, a reservoir, berths) keep their stage's cue. The table names works kinds (content ids a family's `works` clause builds), never a policy or an office; no family builds a road scheme, a levee or homes today.
- **Laying a site on the plan** (`web/src/hub/layoutV2/worksSites.ts`; `placeLawMarks` in `dressing.ts`; `TownMap.works`). Rules over the static plan, so a site never moves through its stages:
  - **bank:** the longest straight run (2 to 6 cells) of open land beside river, sea or lake water in the neighbourhood, nearest its streets; else such a run within 14 cells of its streets. The wall's pieces stand on the run; the yard, the board and the ribbon on the land behind it.
  - **plot:** a works at a place stands round the place's own building, which stays (hoarding, scaffold, cabin, crane, board; a plaque once open). A works on a neighbourhood site takes its first plot of land kept for building by fill rank (never one a homes programme holds); the plot stands reserved while approved, as a building site (solid) while built or idle, built once open; the yard beside it on open ground or reserved land.
  - **road:** a straight strip of carriageway (4 to 8 cells, orthogonal streets) nearest the neighbourhood's streets; the second lane closed, signs at its ends.
  - **fallback:** no such ground (a neighbourhood far from water, no land kept for building): the stage's cue on its green spot, as before.
- **Drawing** (`web/src/hub/render/worksArt.ts` `lookFor`; `PixelkitArt.works`; `TownRenderer`; `ArtProvider.works`). The kit's look for the stage (`worksLook`): approved, the site board alone; building, the kit's build stage by percent; open, the finished works and the sponsor's plaque; stalled and abandoned, the kit's stalled site decaying with the months idle. `composeWorks` lays it on the site; the provider paints its ground (tints and decals over the cells as drawn) as one image per site, and its standing parts and workers as images the renderer sorts in depth with buildings and props; the plot's building is not drawn while the works stand in for it (nor its lit windows). Lit cabins, idle loops (first frame only) and the works' shadows are not drawn yet.
- **New marks** (cues in `tools/pixelkit/art/mandate/faultCues.ts`; goldens: three new props, none changed):
  - `law_works_approved` (a planning notice on two stakes, survey pegs strung with tape) for an approved works the kit does not draw in full (before, an approved works showed nothing);
  - **transit** (`law_transit_stop`: a new stop flag, a timetable case, a "new" tag, a bench): a `service` on the infrastructure line from a law whose own line is infrastructure (transit frequency, night buses; a bed tax spent on the streets is not one), live (in force, implemented, funded), on the stop spot after every fault's, in its area else every district;
  - **clinic** (`law_clinic_hours`: a board with a green cross, a clock, the hours, a yellow strip for the late ones): a `service` on the health line from a family bill bound to a place (clinic hours: its clinic), before that place's door while funded; a health service bound to no place leaves none.
- **The town map** (`townMapRenderer.ts` `lawBadge`; `townMapView.ts`; `townMapScene.ts` `lawsByHood`; `TownMap.tsx`; `TownMap.laws` from the dress). A row of badges under each neighbourhood's name, one per kind of mark (works: hazard stripes; homes: a house; rent: a notice; grants: an awning; kept: a tree; transit: a stop flag; clinic: a cross), distinct by shape as well as colour. The text alternative: each neighbourhood's button reads "laws you can see here: works approved, not yet begun; greens kept, new planting" (works by stage), and the map's label says how many neighbourhoods show marks (`ui.ftl`, `ui-town-map-law*`).

## Tests

- `mandate-wasm/tests/law_marks.rs` (eleven, three new): every cue named once, the works' five stages map to cues, every works form is a kit kind on a known ground; a flood wall carries its site (`flood_wall`, `bank`) approved, then building (percent, the same seed for its life), then open at 100; a community centre (`civic`, `plot`) stalled when its law is repealed (idle months counted, no further progress), then abandoned (idle at least the months to give up); a transit service posts a timetable at a stop of every district (the slot after every fault's stop slots), none unfunded, back when funded, gone when repealed, only its area when it has one, none for parks; clinic hours on the door of the place the bill is bound to, nowhere else, gone unfunded and repealed. The park works test now expects the approved notice.
- `web/src/hub/layoutV2/worksSites.test.ts` (new): over the fixture towns of eight seeds, in every district: a flood wall's every piece stands on land beside water and on no plot, the same site at every stage, no cue for it, walking unchanged; where no bank lies within reach, the documented fallback (the cue on its green spot); a community centre takes the first reserved plot, the same through its stages, the plot reserved / building site / built by stage, its yard on no standing building, the town valid (T2); a road scheme only on carriageway; a works at a place keeps the place's building; a transit timetable on the stop spot after the faults'; no works hashes as before. Across the towns, banks, plots and roads were all found. Works looks by stage: approved is the board alone, abandoned decays further than stalled, a place's works never drop a lot, frame or facade.
- `web/src/hub/render/pixelkitArt.test.ts`: a works on its plot composed at every stage (approved: one sprite, nothing hidden; later: ground and parts, the plot's building hidden), drawn by the renderer.
- `dressing.test.ts`: the registry's law cues equal the art kit's and the engine's (now eleven).
- `web/e2e/works-sites.spec.ts` (new) and `law-marks.spec.ts` (a works the kit draws counts as seen): see "Measured" for the browser runs.

## Measured

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | 1,280 passed, 0 failed, 13 ignored; `mandate-wasm` `law_marks` 11 (8 before); three career-card fixtures re-recorded (their world code and build carry the content pack's hash, which the new `ui.ftl` lines change); no state pin moved |
| `mandate-cli content validate`; `seeds check` | ok; 32 requirements, all fresh (one new: `works_site_at_home_early`, seed 333: a flood wall approved at turn 9, building at turn 11) |
| `tools/pixelkit` `npm run check` | 105 passed; goldens: three new props, none changed |
| `web` typecheck, lint, `npm test` | clean; 611 passed, 7 skipped (592 before) |
| `works-sites.spec.ts`, `law-marks.spec.ts` (desktop and phone) | 8 passed |
| `npx playwright test` (the whole suite, desktop and phone, a build of this branch) | 274 passed, 100 skipped, 0 failed |
| Engine (`scripts/build-wasm.sh`), before (2185a17) → after | 9,781,019 → 9,784,675 bytes raw (+3,656); 2,675,070 → 2,677,273 gzipped; budget 9,961,472 (CI's "Engine size budget") |

In the browser (iPhone 13, seed 333): turn 9, the flood wall approved in the town centre stands as its site board on the bank; turn 11, building: the cabin, the excavator, workers, a hazard sign and the piles along the water's edge; the town map shows the works and planters badges under the town centre's name, and its button reads "laws you can see here: works approved, not yet begun; greens kept, new planting".

**The browser specs and the seed cache.** `law-marks.spec.ts` failed on the base commit too (no mark within 16 turns on the phone): its turn helper closed whatever a turn opened ("Close", "Not now", "Later"), and putting off a decision or declining an ask is a command, so the browser's world left the idle one `tests/seeds.json` describes (seed 333: planters town-wide at turn 5 idle, one district's at turn 9 with the dismissals). Both specs now let the night pass and answer nothing; the browser then follows the idle world turn for turn.

## Not done, and open

- Works the kit has no kind for (a park, market stalls, a reservoir, berths) still show one cue per stage; berths and a reservoir could use the kit's wall and levee runs, a park a planted ground kind.
- The kit's lit cabins, idle loops (the excavator, smoke) and the works' shadows are not drawn in the street.
- A flood wall's site is the longest straight run of bank in its neighbourhood, not the stretch the flood reached (the engine keeps flood damage by neighbourhood, not by cell).
- The kind-to-form table lives in the protocol; a `form` on the family's `works` clause in content would let the content say it.
- Transit is marked by its line (a law whose own line is infrastructure); a per-stop or per-route state in the engine would let the timetable stand only at stops a route serves.

**After merging with housing by neighbourhood (2026-12-02).** The worlds moved and seed 333 no longer qualifies for `works_site_at_home_early` (nor do the 64 seeds after it that `seeds refresh` tries). Over seeds 1–1500, 25 qualify; the first after 333 is 455 (a flood wall's site at turn 9), now the cached seed.
