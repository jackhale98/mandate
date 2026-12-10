# Playtest fixes 1

**Date:** 2026-12-09
**Status:** done (the high-severity findings of the December iPhone playtest)

The seven findings, each with its cause, its fix and its test. No save-format
change; no simulation outcome moved (the fixes are in the views, the web and
the locale; the career card's opening rating is made earlier, on the same
world, and is the same rating).

## 1. One calendar

**Cause.** The bar shows the turn's day played (DEC-114: a day anywhere in the
turn's span), but every countdown counted from the turn's first day
(`calendar.date`), so a deadline could be shown on a date the bar had already
passed, and "11 days" could lapse at the next End turn (the engine settles
anything due before the next turn begins). The passage said "2 weeks later"
between days played 13 to 23 days apart.

**Fix.** `mandate_protocol::calendar::TurnClock`: today is the day played,
`next` the first day of the next turn. A deadline the engine settles once its
day has passed (an ask's answer and due date, a scene's last day) has 0 days
left when it falls before `next`; one it acts on when its day comes (a
decision, an arc's clock, a vote, an election) when it falls on or before
`next`. Shown with 0 days left, the date is the day played. Every countdown
(asks, decisions, Today's needs and reasons, the arc clocks and beats, the
campaign, a scene, the bill's next vote) uses it. The locale says "Answer this
turn", "Due this turn", "Decide this turn", "Moves on this turn", "Election
this turn"; the rows drop the date under "This turn". The draft says "Your
first turn begins on …" (the bar then shows the day played in it). The passage
counts the days between the two days the bar shows (a minimal edit in
`gameStore.ts`, the turn passage's owner's area).

The fictional calendar's weekdays (365-day years from a Monday) are as
designed; not changed.

**Tests.** `crates/mandate-wasm/tests/playtest_fixes.rs`
(`a_deadline_this_turn_reads_this_turn_on_the_day_the_bar_shows`);
`crates/mandate-protocol/src/arcs.rs` clock test; the existing pocket and asks
tests updated to the new rule; `web/src/components/playtestFixes.test.tsx`.

## 2. No raw `{ $plant }`

**Cause.** A family bill's name takes its slots ("Clean air at { $plant }"),
and views that named a bill by its key alone (Today's needs, the chamber, the
town hall form, programmes, lobbying, an ask's lines, legacy and summary
lines, works news, a scheme's target, a past arc's storyline) left the
argument out.

**Fix.** `BillView.name_args` (and on `PocketBillView`, `ProgrammeCostView`,
`ArcMoveTargetView`), the slots on every line that names a bill by key
(`policy_args` in `act.rs`, `with_bill` in `narrative.rs`, a talk choice's
`name_args`, a lobbying outcome's args), plant names for a past arc's cast;
the web's one `billName` renders a bill's name everywhere.

**Tests.** `crates/mandate-wasm/tests/unrendered_text.rs`: plays the seed
`family_bill_with_slots` (new requirement) for ten turns, drafting and
introducing every family bill with slots, and asks every view kind each turn
(people, places, talks, decisions, arcs, previews too); every Fluent key in
the JSON must render whole with the arguments the web gives it. The doctor's
`fluent-args` check now also holds a family's name to its always-bound slots.

## 3. Sheets after an action

**Fix.** `web/src/components/ActionResult.tsx`: the outcome (the engine's
line, as the toast has it) shows where the button was, and the button reads
"Done", spent until the choice changes. Used by the action form (town hall,
canvass, rest, ads), a place's verbs (a minimal edit in `PlacePanel.tsx`) and
the proposal sheet, whose command section becomes the result with "Introduce
to council".

**Tests.** e2e on the phone (`web/e2e/playtest-fixes.spec.ts`), the proposal
sheet's unit test.

## 4. The career card's opening

**Cause.** The opening was rated only when the card was asked for: the world
rebuilt from the run file, then the race played out four times, in the
worker, on a phone: longer than anyone waits.

**Fix.** A new game keeps a copy of the world as play began and rates the
opening in idle moments (`QueryDto::IdleWork`, one play a message, after the
start's races); the card finishes what is left with its progress moving, and
a loaded save still rebuilds (play by play, with progress). A play holds
the worker for about half a second (Node WASM, seeds 1, 3 and 31337: four
plays of 0.4 to 0.55 s), so idle work now waits for a quiet moment (nothing
but idle work asked of the engine for 0.8 s; `EngineClient.quietFor`, a
minimal edit in `gameStore.ts`'s `idleWork`): the player's requests never
queue behind one play after another.

**Tests.** `career_card.rs`: `the_opening_is_rated_while_the_player_plays`
(rated before the card, the same as rebuilt from the file);
`web/src/engine/client.test.ts` (quiet only when nothing else was asked).

## 5. Gains and costs

A line that cuts both ways (an inspection, a vote) was listed under both.
`DecisionOptionView.mixed`, under "Cuts both ways". Test:
`playtest_fixes.rs` (`a_line_that_cuts_both_ways_is_listed_once`).

## 6. Arrows

The arrow was whether the change was good. Now `Delta.up` is the direction and
the colour whether it is good (`signedDelta`). Test: `StatTile.test.tsx`.

## 7. Copy

"+1 points" (plural), "Service level 2 level" ("2 of 5"), "Left the post of
Town council." ("Left office as Councillor."), "Lapsed unanswered" twice (the
status once), "15.0 of 15" ("15 of 15"), a situation starting "the Kesbridge
smelter" (a capital). Tests: `playtestFixes.test.tsx`.

## Screenshots

At 390 x 844, scale 2, seed 1 (`family_bill_with_slots`), turn 4, in
`docs/development/progress/img/`: before (the base commit) and after.

- Bug 1: `bug1-today-before.png` (an ask "3 days, 1 Mar" and a vote "by 5 Mar"
  under a bar on 11 March), `bug1-today-after.png` ("This turn"),
  `bug1-decision-before.png`, `bug1-decision-after.png` ("Decide this turn").
- Bug 2: `bug2-town-hall-bill-before.png` ("Clean air at {$plant}" in the town
  hall's bill list and in Today), `bug2-town-hall-bill-after.png`.
- Bug 3: `bug3-proposal-drafted-before.png` (the sheet as it was, "Draft it"
  live), `bug3-proposal-drafted-after.png` and
  `bug3-proposal-introduced-after.png` (the result where the button was,
  then "Introduce to council"), `bug3-town-hall-done-before.png` (done: no
  outcome in the form, the toast behind the sheet, "Do it" again),
  `bug3-town-hall-done-after.png` (the outcome in the form, "Done" spent).

The after shots come from `web/e2e/playtest-fixes.spec.ts` with
`SHOTS=<dir>`; the before shots from the same steps on the base commit.

## Left

- Turns are a fortnight and the day played floats in it, so the bar's dates
  jump 1 to 27 days; a note for the calendar's owner.
- The fictional weekday (day 0 a Monday, no leap years) reads oddly against a
  real calendar; as designed.
