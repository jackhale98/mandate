# Small fixes 2: crowded rooms, the history list, the scene's plain list

**Date:** 2026-12-01
**Status:** done. Web, plus one protocol view (the overview's recent events); no engine outcome, save or hash change.

From `M6_CHECKLIST.md`: "Interiors: crowded rooms on a phone", "The history list shows an event twice", and the settings entry's scene switch.

## What changed

- **Crowded rooms read on a phone** (`web/src/interior/labels.ts`, `interiorView.ts`, `interior.css`). The owner's direction: icons by default, names up close.
  - Each person shows a small icon over their head: the talk bubble, or the "!" when they have something for the player. It is 14 × 12 px on a 44 px target, and its accessible name is the tag's.
  - The full name shows for whoever the player stands by, anyone within two tiles (Chebyshev), and the person last walked up to (a tap on them anywhere). On a desktop, hovering an icon shows the name too. A name fades in over 160 ms, with no fade under reduced motion.
  - Hotspots are always named and placed first. Nothing is placed over a name.
    - A name that would overlap another label shows as the icon instead.
    - The name of the person the player stands by (or walks up to) is lifted clear, or hung under their feet.
    - An icon is moved lower, higher or to one side. With no room left it is not shown: the figure still takes the tap.
  - small-fixes-1's tap rules (`tap.ts`) are unchanged, and a hotspot is still always reachable. The List view and the screen-reader path name everyone (DEC-051).
- **The history list says an event once** (`mandate-protocol/src/views.rs`, `overview`).
  - The cause was the storyteller's spotlight, a `StoryDevelopment` of a `TownEvent`. Its line reads as the event, so the overview listed the vote twice.
  - The overview now skips a spotlight whose event it lists itself. The event's own line stays, at its own date, as the Why chain already does (`why::reads_as`).
- **The arc scene's plain list follows Settings** (`components/exchange/sceneStore.ts`, `SceneSheet.tsx`).
  - A scene opens as the plain list when quick mode is on or less motion is asked for, by Settings or by the device.
  - The scene's own switch overrides that for that scene, for the visit (`plainFor`, keyed by run and beat).
  - The old device-wide `mandate.scene.plain` key is no longer read.

## Interfaces

- Web: `layoutLabels`, `LabelLayout`, `PersonLabel`, `SpotLabel`, `ICON`, `NAME_REACH`, `tilesApart`, `overlaps` (labels.ts).
- Web: `usePlain`, `plainByDefault`, `sceneKey`, `SceneState.plainFor` (it replaces `plain`) in sceneStore.
- CSS classes: `interior-tag-icon`, `interior-tag-pop`. Spot tags always carry their name (no "•").
- Protocol: `overview().recent_events` leaves out a spotlight of an event it lists. No type change.

## Tests

- vitest: `interior/labels.test.ts` lays out the party office with a dozen people on a 390 px phone at 1×, 2× and 3×, from the door and mid-room. It checks that every hotspot is named, that nothing lies over a name, that names show only within reach, that there is an icon for everyone at 2× and 3×, that the person stood by or walked up to is named, and that a name is lifted clear of a hotspot's name. `SceneSheet.test.tsx` checks that the plain list follows quick mode and motion, and that the switch overrides one scene only.
- Rust: `mandate-wasm/tests/why.rs` `the_history_lists_a_spotlit_event_once`. It fails without the fix (the spotlight is listed).
- Playwright:
  - `interiors-round9` checks the party office's labels from the door and beside someone.
  - `why` checks that the overview lists each line once.
  - Desktop and phone runs of `interiors-round9`, `interiors`, `why`, `settings`, `exchange` and `markers`: 40 passed, 10 skipped (phone-only or screenshot-only cases).
- Screenshots (390 × 844): the party office from the door and beside someone; the history list where the duplicate was.

## Not done

- A change to the device's own motion preference while a scene is open applies when the scene is next drawn (as in the settings entry).
