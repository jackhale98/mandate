# Front pages: follow-ups (the picture's centre, the water picture, the iPhone SE)

**Date:** 2026-12-01
**Status:** done. Web (the draft's picture and its CSS), one engine test, docs. No engine behaviour, protocol shape, content or save change, so there is nothing to re-record. The protocol's doc comment for `OpeningView.picture` changed, so its generated TS comment changed with it.

Follow-ups to the front pages' pictures (`df6a341`, "A front page's picture should show its story" in `M6_CHECKLIST.md`).

## What changed

- **The picture centres on the building** (`web/src/screens/draft/townPrintDraw.ts`).
  - Before, the camera stood on the cell in front of the door, so the building sat in the top half of the picture and the lower half was pavement.
  - `focusPoint` now gives the camera's point in tiles: the middle of the building the picture shows, its footprint with the roof row drawn above it. For a works 4 tiles deep that is 3 rows above its front cell, about half the building's height above the door.
  - The same holds for a neighbourhood's plot being built on or boarded up, and for the town hall when the story has no spot. A neighbourhood with no such plot, and the start cell, are a street, centred at the middle of the cell.
  - `focusCell` keeps its contract (the cell the story is reached at, and whether it is the story's own spot); both read one choice (`focusOf`). Unit tests cover both.
- **The water picture: not reproduced; guarded.** See below.
- **An iPhone SE fits a paper** (`web/src/screens/front.css`).
  - The short-screen rules now apply on a short phone (height ≤ 640 px, as before) and also on a 375 px phone up to 720 px tall. That covers an SE in the browser (667) and under Safari's bars (548–568). An iPhone 13 (390 × 664 under its bars) keeps the full page.
  - On those screens: a tighter masthead and padding, a smaller headline and standfirst, and a 3 : 1 picture with no caption line (the caption stays the canvas's accessible name).
  - The cast is one row: each face sits above the name and role. A long name or role breaks within its own column (`overflow-wrap: anywhere`, hyphenated where the browser can).
  - `draft.spec.ts` gains an SE test (phone project, 375 × 667): every paper is at most 560 px, and so is the first paper with its cast copied up to five people with long names. The cast stays one row, no name spills from its column, every button is at least 44 px and there is no sideways scroll.
  - The main test now also checks that each of seed 3's papers pictures its story's own spot (`data-pictured="1"`), on both projects.
- **`data-pictured` is set once the picture is drawn** (`Draft.tsx`). Until then the caption is the centre's, as a fallback's would be, so a paper still drawing no longer reads as one that fell back.
- **Paperwork.**
  - `M6_CHECKLIST.md`: the picture item is marked done.
  - `TUNING_QUEUE.md`: the draft's draw among arc kinds is added.
  - `interiors-round9.spec.ts`: a comment said the engine's "!" may mark everyone the player knows at the start of a game. Since the news-marker change it is rare, which is why the test sets both kinds by hand. Only the comment changed.

## The water picture

Seen live: one water opening's paper came back with `data-pictured="0"`, the town hall and the generic caption. The seed was not known.

**Probe.** `web/src/screens/draft/pictureProbe.test.ts` runs only with `PICTURE_PROBE=1`. It drafts worlds through the Node WASM build and plans each opening's town exactly as the draft screen does:

1. the `municipality` view's places, the town's geography and its state;
2. layout v2 and the dress pass;
3. `focusCell`.

It then lists any picture not found.

| worlds | openings | water openings | pictures not found |
|---|---|---|---|
| seeds 1–20, small and medium | 120 | 31 | 0 |
| 16 random 64-bit seeds (as `randomSeed()` draws), small and medium, each draft told the last one's openings (a returning device) | 96 | 24 | 0 |
| 4 large worlds | 12 | 4 | 0 |
| **total** | **228** | **59** | **0** |

The water's site was a factory in 50 of them, a mine in 6 and a port in 3. Each was in the opening's town and had a building in the layout.

**What the code says.**

- The water's `site` is cast from the economy's plants whose place lies in the town (`cast.rs`, `ArcCast::Plant`).
- The engine opens no place during play (`World::open_place` has no caller outside a test), so the draft's world and the base world have the same places.
- The `municipality` view lists every place of the town.
- Layout v2 places every place or throws (`plots.ts`: no room, or "cannot be reached", then a retry with more room). It drops only fillers.
- The dress pass keeps a place's id on its building, boarded or not.

So a place picture always has its building. When the layout cannot be made at all, the paper has no picture (`data-drawn="0"`), not the town hall.

**In the browser**, the same check as the live one: iPhone 13, random medium worlds, each paper scrolled to and given 30 s to draw, then its `data-pictured` read. It found 12 papers in 4 worlds, 4 of them water, all pictured.

**The likely explanations**, neither confirmed:

- **A paper not yet drawn.** Until the town is drawn, a paper shows the generic caption with `data-pictured="0"`, the same as a fallback. The second and third papers draw after the first, so on a slow phone they can still be drawing. The live check read `data-pictured` after waiting up to 30 s for `data-drawn="1"`, and carried on if the wait timed out, so on a loaded machine an undrawn paper read as a fallback. This is now told apart: `data-pictured` is absent until drawn.
- **A stale engine build.** An engine from before the picture commit sends no `picture`, so the paper falls back to the town hall. That would hit every paper, though, not just one.

Nothing was found that needed `cast.rs` or the economy, so the engine keeps sending the picture.

**Guards added.**

- `mandate-wasm/tests/draft.rs`: in seeds 1, 2 and 3 an opening has a picture exactly when its frame names one, the picture has its caption, and the picture is in the opening's own town (a place of it or one of its neighbourhoods).
- `draft.spec.ts`: each of seed 3's three papers (the hall, the flour mill, the steelworks) is pictured, on a desktop and a phone.

## Measured

Paper height, seed 3, small. Papers in a row stretch to the tallest, so this is the tallest of the three.

| screen | before | after |
|---|---|---|
| iPhone SE, 375 × 667 (3 people) | 606 px | 481 px |
| iPhone SE, 375 × 667, seed 1 (a paper of 4) | n/a | 472 px |
| iPhone SE, 375 × 667, seed 7 (a paper of 5) | n/a | 500 px |
| iPhone 13 under Safari's bars, 390 × 664 (seed 3 / 1 / 7) | not changed | 612 / 615 / 638 px (bar 664) |

The smallest button on the draft is 44 px at both sizes.

## Interfaces

- Web: `focusPoint(map, focus)` in `townPrintDraw.ts` (new); `focusCell` unchanged. The draft's `paper-photo` sets `data-pictured` only once drawn.
- No protocol shape, content, Fluent or save change. The doc comment of `OpeningView.picture` was regenerated (`web/src/engine/protocol/OpeningView.ts`).

## Open

- `mandate-content`'s `FramePicture` doc comment still says "pictured at its door". It feeds the content schema's description, so changing it means regenerating the schema; left for the next content-schema change.
