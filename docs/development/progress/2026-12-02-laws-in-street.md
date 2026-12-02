# Laws you can see in the street

**Date:** 2026-12-02
**Status:** built (M6 checklist, "The player's impact", item 3, "make it visible"). The street draws the marks the town's laws leave, from the state each law changed: works by their stage, a homes programme's building sites, tenants' notices, grants' shop fronts, kept greens. Large counts in the text take the locale's thousands separator. View, drawing and text only: no state, no outcome, no save change; no pin moved.

Design: the owner's standing goal (M6_CHECKLIST, "The player's impact": "the player feels they are impacting the world"); `IMPACT_REPORT.md` finding 7 ("the street does not show most of it"); DEC-099 (works you can see), DEC-054 (facts, not prose), DEC-041, DEC-098; the visible disasters (`progress/2026-12-02-visible-disasters.md`) as the pattern.

## Audit: what laws showed in the street before

Nothing a law does was drawn. The dress pass reads the town's housing stock and pipeline (town-wide, in thousandths: a 300-home law is 0.4% of the stock), its vacancy, its closed places and its faults. Works projects (DEC-099; `policy::works`, approved by the families that build one) were kept by neighbourhood with their stage, progress and condition, but no view sent them and nothing drew them (the works art kit, `worksCompose`, is not wired into the street). The only places a run changed were the community centre (an arc's exit), a reopened works (the buyer's exit) and the plants.

What the engine keeps per neighbourhood that a law moves: works projects (their site and stage), and a law's `area` clause (the neighbourhoods its option names). Everything else a law changes is kept town-wide: the housing stock and its pipeline, the rent cap, sector jobs, the service lines. So the marks are:

| Mark | Laws (by mechanism, not by id) | From the state | Where |
|---|---|---|---|
| **works** | every family whose option builds one (park, community centre, flood wall, market stalls, incubator, berths) | the project's stage: hoarding and a crane while built (`law_works_site`), a plaque and bunting once open (`law_works_open`), bare gapped hoarding when stalled (`law_works_stalled`), panels down in the weeds when abandoned (`law_works_abandoned`); nothing while only approved | at its place's door, else a green spot of its neighbourhood |
| **homes** | `housing_supply` (affordable homes, a rebuild) | the homes a year it delivers now (in force × implementation × funding): one building site per 150, at most four, and the board (`law_homes_board`) | its area, else one district where people live, by a keyed draw on the law (fixed for its life); sites on land kept for building (reserved plots, by fill rank) |
| **rent** | `rent_cap` (rent relief's freeze; the retired emergency rent) | the cap in force | notices (`law_rent_notice`) on homes' doors: two in its area, else one in every district |
| **grants** | `sector_subsidy` of a trade that faces the street (local services, visitors: small business grants) | the subsidy paid now (in force, funded): a shop front per point, at most three | where the trade's workplaces lean (`opinion.local_concerns`: core and inner for shops, waterfront and core and hotels for visitors), on shop fronts (`law_grant_open`) |
| **kept** | `service` on the environment line, from a law that builds no works (parks spending, clean air) | the money flowing (in force, funded) | planters (`law_planters`) on a green spot of its area, else of every district |

Laws with nothing physical to show leave no mark: transfers (the hardship fund, closure stipends), taxes, levies and the fiscal bridge, wage floors (the living-wage deal), the safety, health, transport and social service lines (police staffing, clinic hours, transit frequency, night buses), zoning (upzoning: its building already shows as the town's building sites), and subsidies to works and farms (plant rescue, farm water: the plant shows its own state).

Only laws enacted since play began leave a mark: the street the player first walks is the town's baseline, laws of the years before included (seed 3's town starts with parks spending and grants in force; neither is marked).

## What was built

- **The view** (`mandate-protocol/src/law_marks.rs`; `TownHoodStateView.marks`, optional, not written when a neighbourhood has none). `TownLawMarkView { kind, law, policy, cue, spot?, place?, count }`: the law (policy instance) it comes from, the cue to draw now, and where: a green spot named as a fault's (the slots after every fault kind's green slots: the planters first, then works on a neighbourhood site), a place, or a count of building sites, doors or shop fronts that the client lays on the plan. Read-only, keyed by the town's `Jurisdiction` (DEC-098), mechanisms read from the resolved template (no policy or office named). One mark of a kind per neighbourhood (a second rent cap adds nothing to see), works each their own.
- **The street** (`web/src/hub/layoutV2/dressing.ts` `dressLawMarks`, `placeLawMarks`; `dress.ts`; `townGeoAdapter.ts`; `gameTown.ts` `dressKey`). Each mark stands by a rule over the plan alone: on its green spot, before its place's door, on the district's reserved plots by fill rank (turned to building sites: only land kept for building, never a standing home), or on standing homes' and shops' doorsteps nearest the streets; never on a fault's or a disaster's cell. Nothing blocks walking. `TownProp.law` names the neighbourhood; `dressHash` reads it only when present, so a map with no mark hashes as before.
- **Art** (`tools/pixelkit/art/mandate/faultCues.ts`, works legend, no new colour): the eight cues above. Review sheet: `node --import ./bin/hooks.mjs art/mandate/disasterSheets.ts --laws`. Goldens: eight new props, every existing golden unchanged.
- **Numbers in the text** (`web/src/i18n/fluent.ts` `fluentArgs`): every argument that is a whole number (a number from the UI, or a string of digits from the engine) is passed to Fluent as a number, so it is formatted for the locale ("16,857 jobs") and plurals select on it; arguments that are labels made of digits (`year`, `*_year`, `seed`, `id`, `*_id`, `number`, `clock_*`, `date`) are passed as text ("2031", ward 1204); strings that are not plain whole numbers (money the UI formatted, "+3", "4.5", "007") pass unchanged, so nothing is formatted twice.
- **Seeds** (`tests/seeds.json`, `mandate-seeds`): `law_mark_at_home_early` (a law passed since play began leaves a mark in the player's town within 16 idle turns), `homes_law_mark_at_home_early` and `grants_law_mark_at_home_early` (a mark of that kind within 16). No seed of the 64 the search tries shows two kinds within 24 idle turns, so each kind has its own world.

## Tests

- `mandate-wasm/tests/law_marks.rs` (eight): every cue is named once and the works' stages map to cues; the street as play begins is the baseline (laws from before play leave none); a homes programme shows sites in its area only, two for 300 homes a year once ramped up, none when unfunded, back when funded, gone when repealed; with no area, one district where people live, the same for its life and in the same world again; a rent cap posts two notices in its area and none elsewhere, one in every district town-wide, none with no cap, gone when repealed; grants dress shop fronts in the districts the trade leans to and none in a suburb, rural or industrial district without a hotel, gone when repealed; parks spending keeps its area's green (on the slot after the faults'), gone when repealed; works show nothing while approved, a site while built (in their neighbourhood only, the law's planters not shown), a plaque once open; a law repealed while its works are built leaves them stalled, then abandoned.
- `web/src/hub/layoutV2/dressing.test.ts`: the registry's law cues are the art kit's and the engine's; the view is read for marks only; in the fixture towns of three seeds, every district's planters and works keep one green cell through every stage, never a fault's; a homes programme's sites are reserved plots only, by fill rank, more for more, the board before the first; notices and shop fronts stand on doorsteps of the district, never on a fault's or a flood's cue, at most as many as asked, and change no plot; a works at a place stands before its door; every law in every district at once is still a valid town; no law hashes as before.
- `web/src/i18n/fluent.test.ts`: counts and amounts group ("16,857", "1,250,000", "-1,200", "2,400 homes"), plurals still select, small numbers unchanged; years, ward numbers, seeds and ids as written; preformatted money and signed or decimal figures untouched.
- `tools/pixelkit/test/faultCues.test.ts`: the law cues are drawn, listed, unlit, the works' stages and every law cue told apart by shape (IoU < 0.85, against each other and the cues sharing their spots), and the engine's list names the same cues; with every other cue: palette, colours, outline, foot on the cell, size.
- `web/e2e/law-marks.spec.ts` (desktop, and the phone project as an iPhone 13: 390 × 664, touch, device scale 3): a seed's town shows no mark as play begins; turns are ended until the state reports a law's mark; the street draws it with the engine's cue in its neighbourhood; the player walks there with a tap; it is photographed and keeps its cell the next turn; in two more worlds a homes programme (its building sites in its district) and grants are found and photographed.

## Measured

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy -p mandate-protocol -p mandate-wasm -p mandate-seeds --all-targets -- -D warnings` | clean |
| `cargo test -p mandate-protocol -p mandate-wasm -p mandate-seeds` | 595 passed, 0 failed; no fixture changed (a view with no mark is written as before) |
| `mandate-cli seeds refresh` | three new requirements (21, 33, 52); the other 27 unchanged |
| `tools/pixelkit` `npm run check` | 105 passed; goldens: eight new props, none changed |
| `web` typecheck, lint, `npm test` | clean; 592 passed, 7 skipped; no snapshot moved |
| `law-marks.spec.ts`, `visible-disasters.spec.ts` (desktop and phone) | 10 passed |
| Engine (`scripts/build-wasm.sh`), before (08f7e09) → after | 9,725,789 → 9,742,802 bytes raw (+17,013); 2,659,774 → 2,664,442 gzipped; budget 9,961,472 (CI's "Engine size budget" step and `maximumFileSizeToCacheInBytes` in `web/vite.config.ts`) |

In the browser (iPhone 13): seed 21's town shows planters on a green of its centre at turn 5 (parks spending passed since play began); seed 33's a homes programme's two building sites and its board at turn 5; seed 52's grants on a shop front by the town hall at turn 9. What idle worlds pass early (seeds 1–60, 24 turns): parks spending in 6, grants in 2, a homes programme in 1; no NPC passed a rent cap or a family with works in that time (those come from the player's own bills, and from the Rust tests).

## Not done, and open

- Housing, rent, jobs and the service lines are kept town-wide, so a homes programme's district is a keyed pick (or its area), not where the stock grew, and a town-wide rent cap or parks budget marks every district. Per-neighbourhood housing would let the sites follow the homes.
- The rent cap's notices show while the cap is in force, whether or not it binds (the housing market keeps no "capped" flag).
- Grants show while the subsidy is paid, not where a business opened (the engine opens no business); the shop fronts are the plan's.
- The works art kit (`worksCompose`: decks, wall runs, frames, decay by months) is still not wired into the street; works show as one cue per stage on a green spot or at a place's door, and a flood wall stands on the green, not on its bank.
- Transport (night buses, transit frequency), policing and clinic hours have no mark: a timetable at the stops or a clinic's late sign would need a per-stop or per-place state.
- A mark from a law repealed goes at once (its state reverts in the month); building sites do not leave finished homes behind beyond what the town's stock already draws.
- The town map (overview) and the text alternative name no law's mark.
