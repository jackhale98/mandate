# Small fixes 3: two kinds of icon, the room fills the phone

**Date:** 2026-12-01
**Status:** done. Web only (`web/src/interior`); no engine, protocol or save change.

From `M6_CHECKLIST.md`: "Interiors: two kinds of icon" and "Interiors: the room fills the phone", the owner's follow-ups to small-fixes-2.

## What changed

- **Two kinds of icon** (`interior/labels.ts`, `interiorView.ts`, `interior.css`).
  - Anyone shows a small plain round dot: light, half see-through, a thin dark ring, no glyph. It keeps the 44 px target (now centred on the icon whatever its size) and the tag's accessible name ("…, can talk").
  - The "!" bubble (accent) is only for someone with something for the player: the engine's `has_news`, the street tag's "!" marker (`iconKind`).
  - The two differ in shape (a round dot, a speech bubble with "!") and size, not only colour. The room's labels look the same in both themes.
  - On a desktop, hovering a dot opens the full tag (bubble and name), as hovering the "!" does.
  - **Finding.** At the start of a game, `has_news` is true for nearly everyone the player knows: any Inform topic not asked this week counts. In the party office at turn 0 every icon is still the "!" (`party_office.png`). The icon follows the signal, so the room reads as intended once the engine narrows `has_news` (or adds a stricter "for you" signal: an ask, an arc role). That is engine work, outside this brief. `party_office-icons.png` shows both kinds side by side.
- **The room fills the phone** (`interior/scale.ts`, `interiorView.ts`).
  - The room is drawn at one art pixel a pixel into an offscreen canvas, then scaled onto the view in one nearest-neighbour blit. This gives no seams at any scale, and an integer scale draws exactly as before.
  - `roomZoom` picks the scale.
    - A whole number of device px per art px is used when it fills at least 95% of the room's exact fit. The 8 px frame beside the walls may be cropped; the floor and walls never are.
    - Otherwise, on a screen of 2 or more device px per CSS px, the exact fit, nearest-neighbour. An art pixel is then N or N + 1 device px, at most half a CSS px apart. That is not seen, and the street already draws at CSS px scaled by such ratios.
    - At 1× (a desktop) the 1-and-2 px stripes would show, so the scale stays a whole number there. It never goes over 4 CSS px per art px, so a large desktop keeps a sensible size.
  - On a 390 px phone at 2.625× the party office goes from 4 to 5 (from 81% of the width to edge to edge, with 1.6 art px of frame cropped each side). The community centre (224 px wide) uses the exact fit, 4.57.
  - The alternative was a bigger integer scale with the camera following the player. It was not taken: on the phone, filling the height needs 3.3 CSS px per art px, which shows about 56% of the room's width. Hotspots at the edges (the canvass map, the accounts) would be off screen, and the room would no longer be one screen (DEC-088). The rooms are about square and the phone's view is tall (390 × 680), so about 140 px stays above and below the room.
  - People grow with the room. Icons grow too (`iconSizes`: × room scale / 1.5, at most × 1.5), and so does how far an icon may drop onto a head when there is no room over it (`iconDrop`). Tap hit-testing (`tap.ts` through `roomPoint`), label placement (`toScreen`) and the dialogue framing all use the same scale.

## Interfaces

- Web: `iconKind`, `IconKind`, `ICONS` (replaces `ICON`), `iconSizes`, `iconDrop`, `PersonLabel.icon`, `PersonLabel.drop` (labels.ts); `roomZoom`, `INTEGER_SHARE`, `MAX_CSS_PER_ART` (scale.ts).
- DOM and CSS: a person tag carries `data-icon="dot|alert"`; the stage's label layer sets `--interior-dot`, `--interior-alert-w` and `--interior-alert-h`.

## Tests

- vitest:
  - `labels.test.ts` checks the icon kind for each marker, that the shapes and sizes differ, and that a crowded party office lays out dots and "!"s at their sizes. Its layouts now use the view's scale and icon sizes.
  - `scale.test.ts` checks the four rooms on six phone sizes: edge to edge (at least 95% of the width; the old scale gave 81–89%), floor and walls whole. It also checks the integer scale where it nearly fills (party office 5 at 2.625×, 6 at 3×), the exact fit only at 2× or more, desktops at a whole number and at most 4 CSS px per art px, and that icons grow within limits.
- Playwright (`interiors-round9`):
  - `expectIconKinds` checks the party office's icons: a dot is plain and round, a "!" has its bubble, the dot is smaller each way, each has a name and a 44 × 44 target. It runs on the room as the engine sends it and with both kinds forced side by side.
  - `expectRoomFills` checks each of the four rooms: on the phone it is at least 95% of the stage's width with the floor and walls whole; on a desktop it is at most 4 CSS px per art px. Taps on hotspots and people in all four rooms still land.
- Screenshots (390 × 844): the party office from the door, with both kinds of icon, and beside someone; the community centre; the union hall.

## Not done

- Narrowing the engine's `has_news` so that the "!" marks fewer people at the start of a game (engine, outside this brief).
- `interiors.spec`'s screenshot-only test (run only with `INTERIOR_SCREENS`) fails before this change too. `page.addStyleTag` is blocked by the built pages' CSP.
