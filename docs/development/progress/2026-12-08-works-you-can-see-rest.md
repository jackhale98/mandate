# Works you can see, rest: news in Today, "See it", a park, a reservoir and berths, lit and moving sites

**Date:** 2026-12-08
**Status:** built (M6 checklist, "Works you can see, rest"; follows `2026-12-02-works-visible.md`). The steps of a works project are logged on its own thread. Today lists a works of the player's patch whose news is recent, and "See it" walks the player to it, as it does for faults. The art kit draws a park, a reservoir and berths. The street draws the kit's lit cabins, idle loops and shadows. A flood wall stands where the flood reaches. Save v50 at the merge (the new `works` event, which an older build cannot read). One pin moved, for a stated reason (see "Measured").

Design: DEC-099 (works you can see); DEC-054 (the engine sends facts and keys, the web draws); DEC-041 (determinism: stable sorts, ordered maps, the look keyed on the world and the works); DEC-053 (content and locale validated). DEC-098: a works is keyed by its `Jurisdiction`, no office is named, and nothing reads `player.municipality`.

## What was built

- **The log** (`mandate-sim/src/policy/works.rs`, `events.rs` `EventKind::Works`, `spine/mod.rs`). Each step of a works is an event on the works' own thread (`Thread::Works`, `Process::Works`):
  - approved, began, stalled (with its cause: funding, the law ended, the contractor), resumed, opened, abandoned;
  - each carries its kind, neighbourhood, `Jurisdiction` and law;
  - each names its cause: approved → the law; began, resumed and opened → the budget; stalled → the law's end, the money or the contractor; abandoned → the works process.

  Approval opens the thread, opening or abandonment closes it. Began and resumed are routine; the other steps are notable. "Why?" walks the chain (`why.ftl`). Locale lines are in `works.ftl` (`event-works-*`, `ui-works-*`).
- **Today, "In the streets"** (`mandate-protocol/src/pocket.rs` `works_news`, `WorksNewsView` on `PocketView.works`). It lists the works of the player's patch (their focus) or of a law they backed whose latest news is at most 28 days old. Newest first, at most four.
  - Each row has the news line, the stage now (with percent built) and the player's hand (sponsored or voted).
  - "See it" leads to the streets the site stands on, or nothing if the player is already there. "Why?" asks about the latest event.
  - No knowledge gate: a works is on the street for anyone to see.

  Web: `components/works/WorksNews.tsx` (in `Pocket.tsx`). `gameStore.seeWorks` closes the sheets and walks the street. `TownStreet` walks to the works' cells by id (`townLayout` `worksCells`, `townScene` `goToWorks`, `hubView` `placeAtWorks`). The arrival moves the engine to those streets.
- **The kit: a park, a reservoir, berths** (`tools/pixelkit/art/mandate/works.ts`, `worksParts.ts`, `worksCompose.ts`, `worksScenes.ts`). 51 parts (11 new):
  - trees (young, grown, dead), a bench, a lit lamp post, bollards, a boat in two bobbing frames (lit), and a lit valve tower with its shadow.
  - New ground roles: the park's grounds, the reservoir's basin (a levee ring by stage) and the berths' apron.
  - New wear: young trees die as the site idles. Cleared rules cover all three.
  - Goldens: parts `c68d8bbf`, sites `a6f89ddd`. These are new parts and sites; none of the existing ones changed.
- **Where they stand** (`mandate-protocol/src/law_marks.rs`, `web/src/hub/layoutV2/worksSites.ts`).
  - `park` → `park` on a plot. `reservoir` → `reservoir` on a new `basin` ground: the nearest free rectangle of open, unpaved ground (5×4, else smaller) within 10 cells of the place it serves or the neighbourhood's streets. `port_berths` → `berths` on a new `quay` ground: a straight run of land beside water nearest the place it serves, the boats on the water side.
  - Market stalls have no kit kind and keep their cue.
  - **A flood wall where the flood reaches:** a bank run now prefers the stretch nearest the neighbourhood's three lowest-lying homes (`floodReach`). The engine keeps flood damage by neighbourhood, not by cell, so the street reads the lowest homes as where the water comes first.
  - No works stands on the plan's furniture: square stalls, benches, lamps and trees.
- **Lit, moving, shadowed** (`web/src/hub/render/pixelkitArt.ts`, `townRenderer.ts`, `art.ts`).
  - Works sprites carry every frame, their emissive layers and a shadow footprint. The renderer casts the works' shadows with the buildings'.
  - The kit's idle loops play at 2 frames a second: the excavator and smoke, the boats. They hold still under reduced motion.
  - Lit parts glow at dusk: site cabins, lamps, the valve tower and the boats.
  - Looping statics are drawn after the baked chunk, with what stands in front of them drawn again.
- **The hub spike** (`web/spikes/hub/town/main.ts`): `dress=works&works=<form>&stage=…` lays a works the kit draws on the first neighbourhood with ground for it. `__hub.showWorks(zoom)` centres on it. This is for previews and screenshots.

## Tests

- `mandate-wasm/tests/works_news.rs` (new, two tests). In the first, the player drafts a works bill, it is enacted and funded, and each step is logged with its causes. Today shows the works approved, then building with its percent, then the "opened" row with the player's hand. "See it" names the site's streets, and moving there sets `here`. The town state's site has the same works id. "Why?" on the opening leads back to the law. The second: a stall is news with its cause, and only in the player's patch. A works in another town is not listed.
- `mandate-wasm/tests/law_marks.rs`: park → (park, plot), reservoir → (reservoir, basin), port_berths → (berths, quay), market stalls → none. `why.rs`: the works thread.
- `web/src/components/works/WorksNews.test.tsx` (new, four tests): the row's words, "See it" walking to the site, here/stages, and absence.
- `web/src/hub/layoutV2/worksSites.test.ts`: the new grounds (a park on a plot, a reservoir's basin on open, unpaved land, berths beside water with the boats on its side, berths and a reservoir at a place) across eight fixture towns, each found at least once. Every flood wall checks its reach: its run is as near the lowest homes as any of its length. Every stage's look is checked for the new kinds.
- `web/src/hub/render/pixelkitArt.test.ts`: a site cabin lit while building; a park's trees casting shadows and its lamp lit; boats rocking (frames, lights); the renderer stepping loops with time and holding still under reduced motion.
- `tools/pixelkit` `test/works.test.ts`: the three kinds through every stage, the cleared rules, 51 parts, and the goldens.
- `web/e2e/works-news.spec.ts` (new): a real world, seed `works_site_at_home_early` (no new seed requirement). The flood wall approved at turn 9 is listed in Today's "In the streets" with "See it". Tapping it closes the sheets and walks the player to the site's cells. At turn 11 the row says building began. On the phone project the page runs in an iPhone 13 viewport.

## Measured

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test` (crate by crate, for the shared disk; `mandate-content` with its `fs` feature, as the workspace builds it) | 1,365 passed, 0 failed, 14 ignored. Pins: only the spine proof's seed 7 "corrupt" game moved (PINS and BEFORE_ARCS): the new works events take event ids, and a canvass's doorstep roll is keyed by its deed's event id, so one canvass brings no casework ask and the game follows from there (with the works events suppressed every pin holds). The seeds, the state shape (v47), the geography and the recorded fixtures held. Re-recorded: the career-card and pocket fixtures (the content pack's hash, and the pocket's new `works` list) |
| `mandate-cli content validate`; `seeds check` | ok; 37 requirements, all fresh (none new) |
| `tools/pixelkit` `npm run check` | 105 passed |
| `web` `npx tsc -b --force`, lint, `npm test`, `npm run build` | clean; 636 passed, 3 skipped; built |
| `works-news.spec.ts`, `works-sites.spec.ts`, `law-marks.spec.ts` (desktop and phone) | 10 passed |
| Engine (`scripts/build-wasm.sh`), base → after | 9,498,282 → 9,515,501 bytes raw (+17,219); 2,649,595 → 2,655,690 gzipped (+6,095) |

In the browser (iPhone 13, seed `works_site_at_home_early`):
- Turn 9: Today's "In the streets" reads "A new flood wall for Crossend…, Approved, waiting for the money", with "See it". Tapping it walks the player to the bank, where the site board stands.
- Turn 11: the row says work began. The bank shows the cabin, the excavator, workers, the board and a hazard sign by the water.

The hub spike's preview (`dress=works`, seed 4242) shows a flood wall, a park, a reservoir and berths each building and open: young trees, then grown trees with benches, a lit lamp and the plaque; the basin's levee ring and valve tower; the berths' apron, bollards and rocking boats.

## Not done, and open

- **No browser test sees an opening.** An idle world's act ends (turn 27) before any works opens (a flood wall builds for 18 months). The opening's Today row and "See it" are tested through the engine (`works_news.rs`) and the component (`WorksNews.test.tsx`). The phone shots of open sites come from the spike's preview, not from a played game.
- **The save version was not bumped.** `EventKind::Works` is a new event variant in the log, but the save fingerprint test is unchanged at v47. An old build that reads a new save would reject the new event. The recount event bumped the version for the same reason. At the merge the lead took that rule: v50, with the no-op step `(49, works_news)`.
- **"Where the flood reached" is a proxy.** It means the lowest-lying homes. Flood damage by cell, or a flood's own reach in the engine, would let the street read it.
- **The ribbon and the opening day.** The kit's ribbon stands at stage 4 (nearly built). An opening-day ceremony (people, the player) is not drawn.
