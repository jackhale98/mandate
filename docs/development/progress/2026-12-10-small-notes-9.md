# Small notes 9 (b): place names, "Go to" the floor, the bar's days, the recap's lobbying

**Date:** 2026-12-10
**Status:** done. Save v63 (a one-line, no-op migration: `Snapshot::day`, absent before). Design: DEC-054, DEC-088 (amended 2026-12-09), DEC-098, DEC-114. (A different batch, `2026-12-09-small-notes-9.md`, has the same number; the lead renumbers on merge.)

## 1. Hidden places and duplicate "Factory" labels (from `2026-12-09-hidden-places.md`)

**Fault.** Seed 1 (Harbourvale): Westfield's two unnamed plants both read "Factory" (now "Hollindale steelworks" and "Hollindale tool works") in Places, on the town map's hotspots and on the street's signs. A hidden place once found (the works yard, the back room) was drawn on the map with its `looks_like` look lost (the plain "shop" art) and in the street with a generic front and the home glyph.

**Engine (no prose).** `LocationView` gains `name_key`/`name_args` (optional): an unnamed place that is a plant is named by the plant's own name as a label, `place-plant-<form>` (`{ $stem } { $works }`, `{ $stem }’s { $works }`, `Old { $works }`; no article, unlike the sentence form `plant-name-*`), args `stem` and `works_key` (`places::place_name_key`). `location_view` takes the `Engine` for it (callers updated). `TownPlacesView.found` and `MunicipalityView.found` list the hidden places found (`knowledge::found_lots`), so the layout keeps drawing them in the building they look like.

**Web.** `placeName` reads `name_key` (Places, the map's hotspots and its aria, the place sheet, the street's quiet line); the street's signs read the town's list (`signName`); a named plant shows its kind under the name as a named place does. A found hidden place keeps its plot and is dressed `look = looks_like` (`townInput` `foundOf`, `dress.ts`, `art.ts`, `townMapRenderer.ts`), with its own glyphs (`placeholderArt.ts`).

## 2. Introduce and withdraw read "Go to …" (from `2026-12-09-walk-first.md`)

**Fault.** In the default mode a bill's "Introduce to council" and "Withdraw" on a panel away from the floor walked there and did nothing, under their own label. **Fix.** `goFirst(pocket, office, quick, cmd)` (`state/routing.ts`) says where a button walks first; `BillAct` (`BillCard.tsx`) and the proposal sheet's Introduce after drafting read "🚶 Go to { place }" (aria: "Go to { place } and introduce the bill there", new keys `ui-introduce-there`, `ui-withdraw-there`) and call `visit`; quick mode, or at the floor already, the plain label and the action.

## 3. The calendar's date jumped

**Cause.** DEC-114: the bar shows the turn's day played (`calendar.day`), but the skip's progress, the skip summary and the recap named `calendar.date` (the turn's first day): a span read as starting days before the bar's date ("backward"), and its end was not the date the bar then showed. Days played are 1–27 days apart by design (the passage already says "N days later"). **Fix.** `Snapshot::day` (the day played at the snapshot; `shown()` falls back to `date`), `SkipProgress.from_day/day`; `SkipProgressView`, `SkipSummaryView` and `RecapView` name days played. `end_one_turn` chooses the next day before the recap closes the night. Save v63.

## 4. The recap: others' lobbying and the town's stories (from `2026-12-10-recap.md`)

- **Lobbying** (group `lobby`, after the votes): from the NPCs' deeds, others' lobbying for or against the player's bills, then bills before a body the player votes in; one line per bill and side: who led it, how many others joined, how many members were worked on ("Cosmo Hartwood and 6 others lobbied 6 members for your bill, Affordable housing program."); the player's bills first; at most `LOBBY_LINES` (2); the line goes to the lead. A vote's reasons add "Others had lobbied N members for it and M against it." (`RecapVoteView.others_for/against`).
- **The town's stories:** after up to three about the player, the home town's heaviest stories about others that night (the paper's own score), at most `TOWN_PRESS_LINES` (2).
- The sheet's layout is unchanged (first six items, "More"); the new group heading is `ui-recap-group-lobby`.

## Tests

- `crates/mandate-wasm/tests/small_notes_9.rs`: two works of one kind have their own label keys and no duplicate labels; a hidden place found moves from `hidden` to `found` (town and map views); the recap's night runs between the days the bar showed; a skip's summary, progress and nights name the bar's days and join; the lobbying lines are backed by the deeds (count, members, lobbyists, the player's bill first) and a vote counts others' lobbying; the town's stories are the heaviest about others at home; the new keys render whole.
- Web unit: `places/labels.test.ts` (plant labels, street signs), `hub/townInput.test.ts` (a found place keeps its plot and look), `state/routing.test.ts` (`goFirst`), `recap/RecapSheet.test.tsx` (the lobbying group and a town story).
- e2e: `web/e2e/small-notes-9b.spec.ts` (phone and desktop): distinct works in Places and on the map; Introduce in quick mode, "Go to …" in the default mode, walking there acts nothing; the recap names others' lobbying of the player's bill.

Re-recorded (`scripts/repin.sh`): the state-shape fingerprint (v63), the v18 save fixture, the spine proof's state hashes (`PINS`, `BEFORE_ARCS`: the event hashes did not move; the state's snapshots now keep `day`); the web fixtures written by `mandate-wasm` tests (`MANDATE_WRITE_FIXTURES=1`). `tests/seeds.json` did not move.

Engine size (`scripts/build-wasm.sh`): 8,585,237 bytes raw (2,673,108 gzipped) on the base, 8,592,859 (2,675,686) after: 7,622 raw and 2,578 gzipped more.

## Screenshots (390 px, scale 2)

`web/e2e/small-notes-9b-shots.spec.ts` (`SHOTS=<dir> SHOTS_TAG=before|after`, phone project): `img/sn9-places-{before,after}.png`, `img/sn9-map-{before,after}.png`, `img/sn9-introduce-{before,after}.png`, `img/sn9-recap-{before,after}.png`.

## Follow-up

- The recap note's "lobbying through a third party" may also mean the broker lobbying for the player; its sway is not attributable per member, so it is not counted.
- Filing buttons on panels away from the desk (the walk-first note's other case) keep their label.
