# Screen-reader playtest: VoiceOver and TalkBack

For the owner and the testers at the M6 tester checkpoint (DEC-051; M6 checklist, "a real screen-reader playtest"). The automated checks (`web/e2e/a11y-*.spec.ts`) hold the structure; this is what only a person with a real screen reader can judge: whether it makes sense when heard. Allow about 30 minutes per device. Note anything that is silent, read twice, read out of order, or read as symbols.

## Setup

- **iPhone (VoiceOver):** Settings → Accessibility → VoiceOver on (or triple-click the side button once the shortcut is set). Swipe right/left moves between items; double-tap activates; the rotor (two-finger twist) picks Headings or Form controls, then swipe up/down jumps between them; two-finger scrub (a Z) goes back.
- **Android (TalkBack):** Settings → Accessibility → TalkBack on. Swipe right/left moves; double-tap activates; swipe down-then-right opens the reading controls (Headings, Controls); swipe down-then-left goes back.
- Both: Safari or Chrome, the game installed or in the browser. Try one run with the device's **Reduce motion** on and one with it off. Try the light theme and the dark one (the device's appearance).

## What to try, and what should be heard

| # | Try | You should hear |
|---|-----|-----------------|
| 1 | Open the game. Swipe through the title. | The paper's name, heading level 1; the front page's headline; "Begin a career", button. "Set up your country" is a collapsed control; its "+" is not read. |
| 2 | Open "Set up your country"; pick Small; type a seed. | Each choice is a radio button with its group's name ("World size, Small, radio button, 1 of 3"). |
| 3 | Begin a career. Wait for the papers. | "The presses are rolling" and the progress as it changes (once, not on every tick). Then "Front pages", list, 3 items. |
| 4 | Swipe through a front page; pick one. | Its town as a heading, the headline, the seat, the cast; "Begin in Town name", button. |
| 5 | In the town, swipe from the top. | "Skip to Places", button; the town's name, heading level 1; the street as one item whose name says it is drawn and that the pocket's Places tab has every place as text; where you are ("Churchfield, Ward 1, Home"); then the bar: "Town map", the full date (on a phone too), "Turn 0", "3 slots left this turn", "Pocket", "End turn". |
| 6 | Double-tap "Skip to Places". | The pocket opens on the Notebook's Places tab and the reader is inside it. Every place is a button; the one you are at says so. |
| 7 | Open the pocket on Today; use the rotor's Headings. | "Today", heading level 2; then each section ("Needs you", "This fortnight", "Take an action") at level 3. A row reads as one sentence: its title, then its lines ("Market day. in the morning, Market · Under way now"), never a triangle or an arrow; note whether the middle dots are read aloud. A folded section says it is collapsed and how many it holds. |
| 8 | Take an action: "Take an action", Canvass a neighbourhood, Go. | The result is read once, a moment after it happens ("You knocked on doors in …"), even though its card on screen goes after five seconds. |
| 9 | Notebook → People → In office → a person → Talk. | "Talking with Name", dialog; the reader is inside it. "What to say", list; each choice by its words alone (no "▶"). A choice that cannot be taken now says "dimmed" (VoiceOver) or "disabled" (TalkBack). |
| 10 | Ask something. | The reply is read once, with who says it ("Gwen Whitwell: …"). Escape or "Goodbye" closes it and the reader is back where you started. |
| 11 | Open a decision (Today → Needs you → Choose) and choose. | The sheet's title is read when it opens. After choosing, "What happened", heading, is read and the reader is on it (not lost at the top of the page). |
| 12 | End the turn. | One announcement once the night has passed: how long ("A week later", "2 weeks later"), what the fortnight held, what you changed ("Your mark"), and the new date. Nothing is read twice; the card on screen is not read again. |
| 13 | Walk into a building (Places tab → the town hall). | "You go into Town hall." The room is one item named "Inside Town hall…" with how to use it; then a button for each person ("Name, can talk" or "…, has something new"), each counter or desk by its name, and "Out" for the door. "List" opens the place's panel with the same people and what can be done there. |
| 14 | Open the town map. | A dialog named for the town ("…, tap a place"); the reader starts on "Close the map". Each place is a button with its name, its neighbourhood and whether something waits there. The list under the layer picker has the same places as larger buttons. |
| 15 | ⋯ → Settings; then ⋯ → Step away from politics → Keep going. | "Settings", dialog; the reader stays inside until it is closed, then returns to the ⋯ button. Step away is an alert with its question and its warning read; "Keep going" returns you to the ⋯ button. |
| 16 | Step away for real; read the epilogue. | The ending, then the career card: your name as a heading, what you changed, the world code; "Copy" and "Share" say what they did ("Copied."). |

## Also check

- **Zoom:** text at 200% (iOS Larger Text, Android font size) does not cut off the bar or a sheet's buttons.
- **Targets:** every button can be hit first time with a finger, including the conversation's ✕ and the map's zoom buttons (44 px).
- **Reduce motion:** sheets appear without sliding; the turn's night is a quick fade; the conversation's text is not typed out.
- **Light theme:** the gold buttons ("Begin a career", "End turn") and gold text are as readable as in the dark one.

## Reporting

For each problem: the step number, the device and reader, what was heard (or not), and what you expected. "Report a problem" in the game's ⋯ menu attaches the run.
