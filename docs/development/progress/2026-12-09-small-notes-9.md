# Small notes 9

**Date:** 2026-12-09
**Status:** done. No save change. Design: DEC-041, DEC-054, DEC-098; STAGED_ARCS §8 item 10 (the team).

## 1. The night between turns plays once

Owner (iPhone): ending a turn inside a building, then leaving it, played the whole time-change animation a second time.

**Cause.** The street (`HubView`) is paused while something covers it: a room, the town map, a modal, a sheet over most of a phone's screen, Settings. Its `DayClock` eases only on the frames it draws, so the passage's eases (dusk, night, the next morning) asked for while the room was up waited, and played in full when the street was uncovered. It shows whenever the street's time was not already the morning (a slot spent before the turn ended).

**Fix** (`web/src/components/TownStreet.tsx`). While the street is covered during a passage (or once one has ended behind a cover), each new time is taken at once, and an ease in progress when it was covered is finished at once; uncovering clears this. An action's ease behind a sheet still plays when the sheet closes (the light moving forward is how a spent slot shows; `walkable-town.spec.ts` relies on it). The interior and the town map already showed the passage themselves (the map sets its first overlay at once; a reload starts the street at the turn's time).

**Test.** `web/e2e/passage-once.spec.ts` (phone and desktop): rest at home, walk into the town hall, end the turn there; one passage card is put on the page; out on the street the light holds still at the morning; open and close the map, go in and out again: still one; reload and Continue: no passage, the street at the morning. Without the fix it fails on the way out ("the street's clock at 689.9 (turn's time 525)").

## 2. The pitch at the park

The team story ("the club at the park") cast a park as its `pitch`, but nothing in town looked like one.

- **Engine fact.** `TownPlaceStateView.pitch: Option<bool>` (`crates/mandate-protocol/src/town.rs`, optional, written only when true) and `club_pitch(engine, town)`: where the town's club plays, its own ground (an open `club` place, after the story's `home` exit) or else the first open park by id, which is the park the team's `pitch` role casts (`place` cast: kind order, then id). None without a crowd to come to a match (`places::crowd` < 1). Always, not only while the story is live: the club plays there between stories too, and the story's own wording ("The pitch at the park … is just a pitch again") treats the pitch as standing. No content or Fluent change.
- **Dress pass.** `placePitches` (`web/src/hub/layoutV2/dressing.ts`, used by `dress.ts`): the largest pitch (9×5 down to 5×3 cells) on open park, grass or field ground nearest the place, in its district first, clear of plots, roofs, setbacks, fronts, street ends, connectors, the green spots faults and law marks use, and law marks placed; trees, benches and planters on it are cleared. If no room within 10 cells, the nearest room in town. Pitch cells are dressed grass and walkable; the goals are props.
- **Art.** `tools/pixelkit/art/mandate/pitch.ts`: `composePitch` (mown stripes; chalk touchlines, halfway line, centre circle and spot, penalty and goal areas, spots) from the palette's ramps, drawn as works ground under the statics (`PixelkitArt.works`); `pitch_goal` prop (west and east variants, net and frame). Goldens added for the two goals only. The town map draws it flat (`townMapRenderer.ts` `pitch`).
- **Where it shows.** The street, the town map, and the front-page picture of the draft (the team's `frame.picture` is the `pitch` role; the picture is drawn from the dressed town). The "Watch a match from the touchline" visit is at the pitch place, so the walk there ends at the pitch; the visit and the scene have no picture of their own.

**Tests.** `crates/mandate-wasm/tests/pitch.rs`: the flagged place is the park the team's `pitch` role binds, before and while the story is live; every town has exactly one pitch when `club_pitch` names one. `web/src/hub/layoutV2/pitches.test.ts`: every park in the fixture towns gets a pitch, on allowed ground, walkable, with its goals, not on spot cells, deterministic, town checks clean. `tools/pixelkit/test/pitch.test.ts`: markings and stripes inside the rect, chalk symmetric, goals mirrored.

## Screenshots (390 px, scale 2)

`web/e2e/small-notes-9-shots.spec.ts` (`SHOTS=<dir>`, phone project, seed 31337): `img/small-notes-9-pitch-street-390.png` (the street centred on the pitch), `img/small-notes-9-pitch-map-390.png` (the town map, whole) and `img/small-notes-9-pitch-map-zoomed-390.png` (zoomed on the pitch).

## Follow-up

- The visit and the match scene could frame the pitch in a picture of their own.
- A town whose parks are all crowded out still gets its pitch at the nearest open ground in town, which may be some way from the park.
