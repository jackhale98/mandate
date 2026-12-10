# Walk first: the town is the default, quick mode fully quick

**Date:** 2026-12-09
**Status:** done. UI only: no engine, protocol or save change. Design: DEC-088 (amended 2026-12-09), DEC-051, DEC-079, DEC-097 §2, BEING_THERE §2. Plan: the lead's walk-first audit (2026-12-09, not committed), Tasks A and B together.

## What changed

The default way to play is the town. A menu informs and points somewhere; its "Go", "See it" or "Go to them" walks the player there and goes in (or stands them at the person), and the action is taken there. Quick mode (Settings) keeps the lists' own actions.

**One place decides (the store, `web/src/state/gameStore.ts`).**
- `visit(location, then?)`: the default mode with the street shown walks the **action walk** (brisk, about 2.5 s whatever the distance, at most 4 s, skippable on the Walking card: the same `walking` mechanism `perform` used), then goes in: the room when the street can draw it, else the panel. A neighbourhood's streets open their panel on arrival; the street's own **List** opens it again. `then` runs on arrival (a talk, a scene), and then no panel opens where there is no room. Quick mode, or no street: there at once and the panel, as before. A newer walk takes over an older one.
- `goInto(location)` is `visit` (the Places tab, the calendar). The town map's tap is `visit` too, so map walks are brisk and skippable, and quick mode's map tap gives the panel.
- `perform(cmd)`: away from where it is done, the default mode now goes there (`visit`) and acts nothing; rest, advertise and dip into funds (`oneTap`) keep today's short walk then the action. Quick mode is unchanged.
- `goToPerson(to, { at?, quick? })` (new): here, the talk opens; elsewhere, the default mode walks to them (`at`, else where the engine's talk view routes) and the talk opens there; nowhere to walk, the talk panel says why. Quick mode: the talk from the list (going to `at` at once, as the verb talks did), or `quick: "place"` for their place's panel (People's and the map's Go, as before).
- `goToScene(arc, beat)` (new): the default mode walks to the scene's place and opens the scene there; quick mode opens it at once.
- `goToTalk` (the talk sheet's "Go to …"): walks there and reopens the talk on arrival (it moved without a walk before).
- `walkIn` honours quick mode: a door tapped in the street opens the panel, not the room (the audit's side finding).
- `seeWorks` (Today's works "See it") uses the action walk too (`walkWorks`; `HubView.goToWorks` takes `withinSeconds`).
- A walk cut short (Skip, or the 4 s cap on a slow device) puts the player at the place before the room or panel opens (the street's `walking` effect), so the label and the room agree. The Walking card ignores a click in its first 400 ms: a finger's tap on the town map lands on the card once the map closes, and skipped the walk it had just started (`Walking.tsx`).
- `streetWalk`/`walkTo` (the normal-pace, unskippable list walk) are gone; the street registers its seed and drawable rooms with `setStreetWalks(true, rooms)`.

**Entry points.**
- Today: the agenda's form, away from where it is done, says "Done at X: go there and do it there." and offers **"Go to X"** (`action-go-to`); rest, advertise and dip into funds keep "Go". "Places for council business" and the vote row go through `visit` (into the chamber's room; voting is at the benches). A scene's "Go" is `goToScene`. An ask's casework away from the desk is **"Go to X"** (the odds still read); "Talk" is `goToPerson`.
- People: someone elsewhere has **"Go to them"** (walk, then their talk) and no Talk from the list; quick mode keeps both. `TalkButton` is `goToPerson` everywhere (the arc's cast and talk beats, asks).
- The verb talks (press, fundraising, the bribe, the leak; agenda, panel, hotspot): `goToPerson` with the verb's place: walked to, then the talk.
- The whip's "Talk": `goToPerson` with the bill's focus kept: a member here is talked to at once; one elsewhere is walked to and the talk opens on the bill there. The whip count reads as before.
- The talk sheet for someone not here, in the default mode: where they are and "Go to X" (walks there) and Goodbye; no greyed topics, no lobbying from afar.
- The place panel away from the place, in the default mode: "You are not here. Go here to do what is done here." and "Go here" (walks); its forms (drafting, filing, casework, doors, verbs, actions) are hidden. Decisions waiting there still open.
- The chamber's panel lists the player's drafts (introduce is done on the floor; from the desk "Introduce" now walks there).
- The proposal sheet away from the clerk's desk: **"Go to X"** for Draft and Amend; the sheet stays open over the room and drafting is done there.
- The street: **"List"** (`town-street-list`) at the bottom while the player stands on a neighbourhood's streets: their panel (faults, overheard, doors, canvass) in place, as a room's List.
- The town map's person card "Go": `goToPerson`.

**Screen readers (DEC-051).** The default mode stays fully usable from lists: "Go" (walked, or at once with reduced motion), then the room's or the street's List. The a11y-reader spec plays the default mode (see Tests).

## Tests

- Unit: `web/src/state/walkFirst.test.ts` (perform, goToPerson, goToTalk in both modes), `web/src/interior/arrival.test.ts` rewritten (the brisk walk and its card, skip, a newer walk, `then`, quick mode and no street, inside already, `walkIn` in quick mode), `web/src/state/walkFirst.guard.test.ts` (only the store, the street and a scene's Turn up move the player; only forms at a place or gated on being there call `perform`), Asks and Notebook tests updated for the new buttons.
- e2e: `web/e2e/walk-first.spec.ts` (new, phone and desktop): People "Go to them" → the walk → the talk open there, no Talk from the list; the agenda shows "Go to …" and no remote act, Rest keeps "Go"; council business → the walk → the chamber's room → its List; a street from Places → its panel there → its own List reopens it; quick mode: the agenda acts, People talk from the list, a place's panel at once with no walk.
- `walk-then-result.spec.ts` rewritten: the default mode's agenda "Go to …" walks and acts nothing; quick mode keeps "the result only after the walk".
- Quick mode turned on (they drive the lists' own actions): arcs, asks, verb-talk, report, talk-menu, sheets, faults, exchange, pocket-shots, pocket-budget, a11y-keyboard, notebook (whole files); markers (the People test) and doors (the "by the list" test). No assertion was weakened.
- `a11y-audit.spec.ts`'s conversation step: Talk when they are here, else "Go to them", as a11y-reader's.
- The career card fixtures (`web/src/components/fixtures/card/*.json`) re-recorded (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test career_card`): the build tag and world codes hash the content, which the new `ui-` strings change. Only `code` and `build` moved.
- a11y-reader stays in the default mode, as the DEC-051 promise: its conversation step uses "Go to them" for someone elsewhere (the talk opens at them), the rest is unchanged (Places → streets → panel; Places → town hall → the room → its List).

## Screenshots (390 px, scale 2)

`web/e2e/walk-first-shots.spec.ts` (`SHOTS=<dir>`, phone project): `img/walk-first-today-go-walking-390.png` (Today's council business "Go": the Walking card), `img/walk-first-today-go-room-390.png` (arrived: the chamber's room), `img/walk-first-person-row-390.png` and `img/walk-first-person-talk-390.png` (People's "Go to them", then the talk where they are), `img/walk-first-street-list-390.png` and `img/walk-first-street-list-open-390.png` (the street's List, then its panel).

## Overlaps

- Playtest fixes 1 (action sheets' results): only entry points were touched in shared sheets (ActionForm's button, ProposalSheet's Draft/Amend button, Asks' casework button); results and sheet closing are theirs.
- Hidden places (place views and knowledge): PlacePanel's away gate and the chamber's drafts list sit next to their work; no view or knowledge logic changed.

## Follow-up

- Introduce, withdraw and filing buttons on a panel opened elsewhere still say "Introduce" etc. and now walk there first (they act nothing); a "Go to …" label would read better.
- The agenda's quick-mode "Go" still acts (the audit's label finding, `ui-do`); left as is to keep quick mode's specs and words unchanged.
- A "Quick mode" link beside "Skip to Places" for screen-reader users (the audit's optional row 50).
- A fault's "See it" is covered by `visit`'s unit tests, not in the walk-first spec (finding a fault takes months of play).
