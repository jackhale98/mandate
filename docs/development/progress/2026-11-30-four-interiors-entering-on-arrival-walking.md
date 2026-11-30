# Four interiors, entering on arrival, walking off (round 9)

**Date:** 2026-11-30
**Status:** done. No engine outcome changes (presentation and one view value); no save change.

Design: DEC-088 (interiors are recipes, presentation only), M6_CHECKLIST "Queued by the owner on 2026-11-26" (four interiors), owner notes 6 and 7.

## The rooms

`content/base/interiors.jsonc` gains four recipes (version 1 each), named by their place kinds in `places.jsonc`:

- **The news office** (12×9): the editor's desk under the windows (`editor_desk`: the press and the leak, B5, and the place's agenda), the reporters' desks (two arrangements), a wall of front pages, the front desk (`front_desk`: advertising in a campaign, the paper).
- **The party office** (12×9): the chair's desk under the party's banner (`chairs_desk`: fundraising with the chair, by day and late; the party's scenes), the phone bank, the canvass map (`canvass_map`: internal polls), the accounts (`accounts`: the dip into the funds).
- **The community centre** (13×11): a stage with the top table and the lectern (`lectern`, "the meeting room": the public meeting; meeting nights, debates, an arc's hall), rows of chairs (two arrangements), the tea table under the hatch.
- **The union hall** (12×10): the branch banner over the steward's table on its platform (`stewards_table`: lobbying is had by talking; the plant arc's beats), benches or chairs, the tea urn (`tea_urn`: what people are saying).

Pixelkit: seven parts (`front_page`, `banner`, `paper_bundles`, `stacked_chairs`, `typewriter`, `desk_phone`, `tea_urn`), no palette colour, the existing rooms and their goldens unchanged (`PACK_VERSION` stays `mandate-p0.9`); the part cap in the test went from 70 to 75 for them (72 parts). The catalogue `interior_parts.json` regenerated. Goldens pinned for the four rooms.

## Interfaces

- `HotspotDef.agenda` (content type, schema regenerated): the place's agenda is had at this hotspot. The client lists there the view's visit verbs (an arc's visit beats among them), `decisions_here`, and the pocket's events held here today (`web/src/interior/offers.ts`).
- Spot roles `head` and `worker` (Rust `SPOT_ROLES`).
- `PlacePanelView.here_as`: someone who heads the organisation that is the place (an occupation with `leader`: editor, party chair, union steward, plant manager, farmer, business leader) is `presiding` there, so a room seats them at the head's desk. Was `works`. No office or name is read.
- Web: `goInto(location, canEnter)`, `walkTo(location)`, `streetWalk`, `quickMode`/`setQuickMode` in the store; `readQuickMode`/`writeQuickMode` (`mandate.quickMode`); a "Quick mode" toggle in the pocket's ⋯ menu; a "List" button in every room (the place's panel over it); `VerbTalk`'s `onOpen`.

## Notes 6 and 7

- **Note 6.** The town map already walked in. The Places tab and an event's "Go" now walk to a place with a room and enter it on arrival (`goInto` → the street's walk → `walkIn`); a place without a room, quick mode, or no street keeps the panel (`visit`). Specs that open panels from the Places tab now turn quick mode on (`e2e/pocket.ts`, `quickMode`).
- **Note 7.** The street already queued people changes during a framed conversation and sent the gone off towards their next place. The room now does the same: changes during a conversation wait until it ends, then whoever's routine took them elsewhere walks out of the door; changes behind a sheet happen once the room is seen again, from who was on screen.

## Tests

- `crates/mandate-content/tests/interiors.rs`: seven recipes, every kind names its room; a hotspot with only the agenda is valid, one with nothing is refused.
- `crates/mandate-wasm/tests/interior_views.rs`: the four views carry their recipe, heads preside and staff work; writes `web/src/interior/fixtures/places.json`.
- pixelkit: round 9's hotspots and heads, "offers nothing" with and without the agenda, goldens.
- vitest `src/interior/offers.test.ts` (recipes, cast, offers and agenda from the fixture), `src/interior/arrival.test.ts` (`goInto`, quick mode, `walkIn`).
- Playwright `e2e/interiors-round9.spec.ts` (desktop, phone at 390×844): the four rooms walked into (tap, town map, Places tab), the press at the editor's desk, fundraising with the chair, the dip's risk at the accounts, the public meeting at the lectern, the talk at the tea urn, quick mode and the List button, someone walking out after a conversation.

## Not done

- An arc's exchange scene (the plant's hall meeting) is opened from Today or the arc sheet, not from the lectern or the steward's table: the pocket's needs carry no place for it. A `place` on the scene need would let the agenda hotspot list it.
- Quick mode is a menu toggle for now; the Settings screen and the first-run offer (DEC-088) come with settings at the end of M6.
