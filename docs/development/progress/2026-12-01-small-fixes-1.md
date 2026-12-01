# Small fixes 1: hotspots, "Why?", scene places, budget room

**Date:** 2026-12-01
**Status:** done. One engine outcome change (asks teach the asker, pins re-recorded); no save format change.

From `M6_CHECKLIST.md`: the interiors' crowded hotspots, note 24's first three items, the four interiors' "Not done" (an arc's scene at its room), and two of the fiscal follow-ups.

## What changed

- **A hotspot is always reachable by a tap** (`web/src/interior/tap.ts`, `interiorView.ts`). A hotspot's tiles (and the wall above one on the back wall) win over a figure reaching over them; someone on the very tile still talks. A name tag over a hotspot its person is not at (more than a tile from it) gives the tap to the hotspot; the editor's tag over their own desk stays theirs. Markers are never hidden by tags and are drawn over them. `interiors-round9.spec.ts` taps the tile again (the `walkToHotspot` fallback and `crowded-hotspot` note are gone) and checks the marker is shown.
- **"Why?" from the storyteller's spotlight** (`mandate-protocol/src/why.rs`). News of a logged event (`StoryDevelopment` of a `TownEvent`) reads in the chain as the event: its sentence once, its kind and causes, under the id asked about; the storyteller's hand is dropped, as in a hidden event.
- **"Why?" beside its list** (`components/why`). `placeWhy` (whyModel) places the panel on a wide screen from what the control sits in: the main list moves over beside it; beside a sheet docked on the left; on the right of a dialog with room only there. Phones are unchanged.
- **An asker is someone the player has heard of** (`mandate-sim/src/asks/offers.rs`). An ask offered by a person posts a `Learn` effect (heard, source `Met`) to the player domain, caused by `AskOffered`; the ask's "Why?" names its asker.
- **An arc's scene at its room** (`mandate-protocol/src/pocket.rs`, `web/src/interior`). `NeedTargetDto::Scene` carries `place` (the scene's place as bound; no office named). An agenda hotspot lists the scene needs held at its place, with Go opening the scene as Today does.
- **Budget room wording** (`mandate-protocol/src/impact.rs`). With no room this year (`impact-room-none` with its gap line) `CostView.paid_key` is none: the room's line says how the bill is paid.
- **Seed** `proposal_with_budget_room_at_the_desk` (`mandate-seeds`, `tests/seeds.json`, seed 1); `fiscal.spec.ts` uses it and checks the no-room wording when it shows.

## Interfaces

- `NeedTargetDto::Scene { arc, beat, place: Option<LocationDto> }` (TS regenerated).
- `CostView.paid_key`: none when there is no room (documented on the field).
- Web: `tagTapTarget` (tap.ts); `placeWhy`, `WhyPlace`, `WhyOpener` (whyModel); `WhyOpen.place`, `openerOf` (whyStore); `HotspotContext.needs`, `HotspotOffers.scenes` (offers).

## Pins

The asks change moves the state hashes of the spine proof (event counts unchanged) and the v18 fixture: re-recorded with `scripts/repin.sh`. Seeds did not move.

## Tests

- vitest: `tap.test.ts` (party office accounts under a figure and a tag; the chamber desk under a tag), `offers.test.ts` (a scene at the lectern and the steward's table, none at the tea urn), `whyModel.test.ts` (`placeWhy`).
- Rust: `why.rs` `a_spotlit_event_is_said_once`, `an_asker_is_someone_the_player_has_heard_of`; `scene_views.rs` (the need's place is the scene's); `proposal_sheet.rs` `with_no_room_the_room_line_says_how_it_is_paid`. Each fails without its fix.
- Playwright: `interiors-round9`, `why` (the overview's line stays beside the panel at 1280 px; a spotlit law said once), `fiscal`, `proposals`, desktop and phone: 25 passed, 3 skipped (the wide-font cases are phone-only).
- A desk proposal with no room was seen in world 4 (six turns in, the living wage deal): "Costs 386.6K a year, 0.11% of the budget." then "This year's budget has no room left for it (386.6K a year). The rest comes from the next budget: services or the rates give way.", with no "Paid from the budget" line.

## Not done

- The rest of note 24 (decided bills listed nowhere, skip summaries without events, the story sheet's lines, old ask events).
