# The rest of the playtest findings

**Date:** 2026-12-27
**Status:** Done. DEC-122 has the rules; this note has what was wrong, what changed and how it was checked.

The simulated playthrough of 2026-12-26 left nine findings and a list of smaller faults. Findings 1, 2, 3 and 8 were done first (DEC-121 and `2026-12-27-debates-on-time-a-heatwave-forecast.md`). These are the others.

| Finding | What was wrong | Now |
|---|---|---|
| 4. The rival is nobody | The opponent greeted the player like any passer-by, and in a debate only read out the floor's questions | They open as an opponent wherever they are met, and may argue their own record or convictions in a debate |
| 5. "Clean politics" answers rents | A promise with no subject was the strongest line on any worry; the player's new law could not be mentioned | A promise is about something, or not offered, and seven worries that had none have one; a bill before the body, a new law, a law on the worry asked about and where the player stands are lines |
| 6. Choices are labels | The player chose "Answer with your record" and only then read what they said | The sentence is on the choice, and it is the one said |
| 7. Empty turns | 37% of turns had nothing waiting, and the skip was hidden in the ⋯ menu | A quiet turn offers Skip ahead, to the soonest stop, on Today and in the bar |
| 9. Votes already decided | The council agreed with itself before the player arrived | One ballot could turn 25% of home votes (15% before) |

**Smaller faults**

- The Notebook showed a blank "A proposal" and the raw text of an unfilled title.
- Members could be argued with, and asked for a vote, after their body had voted, and Today still said the bill was before the council.
- A line offered to introduce a law that was already in force.
- A skip let an ask lapse that the player had been given before it began. The skip sheet now names the small asks that run out on the way. The first fix stopped the skip for each of them; measured, it cut skips from 1.48 turns to 1.17 and undid DEC-102 clause 7, so it was taken out.
- The day played could fall after an election nobody had counted yet, and front pages carried a date that was not the first day of play.
- "Go" was offered to a market that had not opened.
- "Meet them there" ended at a list of doors, not at the decision.
- On a phone, long titles on Today and in the Notebook were cut ("Who supports Affordable housing…"). They take two lines now, and a "New" mark sits beside the title rather than in it.
- Support that rounds to nothing read "-0 points".
- The skip sheet had unstyled menus, and the loading bar the browser's own blue.
- On darker skin, glasses read as a pale band across the face.
- A challenger's front page said the last race was lost by a handful of votes, and nothing about a first poll that put them far ahead.
- Greetings repeated, and a town hall meeting asked the same question in the same words turn after turn.
- Titles in "Needs you" were cut short on a phone.

**Found on the way**

- Six members in turn had the power broker lean on the same colleagues over one bill (sway of 1.2, where one word is worth 0.2). The broker now leans over a bill once, whoever asks. A test for the limit on members' pitches found it.
- The nearest stop to skip to was the first in content order, not the soonest: January's session was offered with a campaign opening in September.
- With whole sentences on the choices, three things stopped fitting, and the browser tests found them. An offer across a table no longer said what was offered: its label is on the row, and each term has its own sentence. Five sentences ran off a phone in the plain list: an effect shared by the whole room is said once. On the stage the frame's spacing goes to the lines on a phone, so all five are in view at 360 x 740 in any plain font (CI's own font had cut the last one). Enlarged text on a small phone scrolls: a shade at the edge says there are more.
- Skip ahead squeezed the date out of the bar on the narrowest phones. The button gives way there, and Today still has it.

**Measuring**

Council votes: 128 idle careers in small worlds, 40 turns each. A first reading at 40 careers gave 34% of votes in play; at 128 it is 25%, against 15% on the same seeds with the old rules. Use the larger figure.

**Not done**

- Whether a quarter of votes in play is enough: a playtest's question (TUNING_QUEUE).
- Careers that reach the city's rooms: a question for the owner.

**Tests:** `crates/mandate-save/tests/playtest_findings.rs` (rules), `crates/mandate-wasm/tests/playtest_findings.rs` (views), the `opponent` and `arc.marks` probes in `crates/mandate-worldgen/tests/conditions.rs`, "playtest fixes 2" in `web/src/components/playtestFixes.test.tsx`.
