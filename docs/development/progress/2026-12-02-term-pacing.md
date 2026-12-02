# Term pacing: how stories are timed

**Date:** 2026-12-02
**Status:** four mechanisms built (no tuning): a story is on offer for two turns before it can end; the calendar's stories begin on a keyed day of each world; a quiet place gets the story waiting on its stagger; the developer's paper pictures a plot. Save v40. Outcomes moved on purpose (pins and fixtures re-recorded).

Design: `docs/design/STAGED_ARCS.md` §3, §6, §12 (corrections 30–33); DEC-033, DEC-041, DEC-098, DEC-100, DEC-101, DEC-102 clause 7, DEC-109.

## What was built

- **The exit hold** (`arcs::step::too_young`, `director.arc_least_turns` 2, `EdgeDef::immediate`). A run reaches no exit before it has been live two turns of the phase's length: its edges into an exit stage are passed over until then (any stage, any run, not only an opening), unless the edge is marked `immediate` (the matter is over; no shipped edge is). Why openings ended at once: nothing flickered; the engaged stand-in's first lever was decisive. The hall on the cuts list: one talk with a budget member whose room agreed set `restored`, and the first stage's edge ended the story in the turn it was chosen. The team: a match and the line, then the season stage's `home` on turn 1. The water once (`cleaner`, turn 1).
- **The stagger** (`ArcDef::stagger_days`, `ArcsState::waiting`, `KEY_STAGGER`; save v40). The first weekly step a template's `raise` holds, and every other rule passes, draws the day it may be raised (keyed on the world seed, the template, the jurisdiction and that day) and keeps it as a wait; the wait ends if the `raise` stops holding, and the opening the player chose never waits. Content: the budget round [0, 84] days (its window is 140), the rival [0, 21] (an eight-week campaign), the favour [0, 56]. The constitution's election calendar is unchanged.
- **A quiet place** (`arcs::step::quiet`, `director.quiet_arc_turns` 3). A focus jurisdiction (home and posts: `Player::focus`, never `player.municipality`) with no live run for three turns, since its last run ended or play began, has the best story waiting out its stagger there raised at once: the heat it would open at × its novelty there (a template among the last three runs there 0.25, a kind among them 0.5, else 1). Every other rule is read (the cap, cooldowns, the matter told, the cast, `given`); nothing waits, nothing is raised. Logged as `DirectorIntervention { lever: "arc_quiet" }`. `arcs::step::held` (and `Held`) says why a template is not raised at a place now, for the lab and the probe.
- **The plot on the developer's paper** (`FramePicture::plot`, `Picture::Plot`, `OpeningPictureDto::Plot`). The engine models no plot, so the frame says "a plot in this neighbourhood" and the client picks one (`townPrintDraw.ts` `focusOf`): land set aside, a site, a derelict house, a boarded one, then any ordinary plot that is not the player's home; else the streets. Caption "The plot in { $hood }".
- **Tests:** `mandate-worldgen/tests/arc_pacing.rs` (the hall's opening is still live after two turns and ends later; with its edges `immediate` it ends at once; the budget round's raise day takes at least four values over eight worlds, the same twice, inside the window and the stagger; a quiet town has its waiting story the week the window opens, with one `arc_quiet`; the developer's arrival pictures `Plot` in its `hood`); `townPrintDraw.test.ts` (the plot's preference order, never the player's home). The probe: `mandate-worldgen/tests/term_pacing.rs` (`--ignored`, report only): one term of 12 small worlds, and every drafted opening of 24 worlds played two turns.

## Measured

The term probe: 12 small worlds (seeds 1–12), each begun on its draft's best opening, the engaged stand-in for 104 turns; runs at the player's home each turn. Before = this branch's base (3a0c33a). The mechanisms move the audition's forks, so 5 of 12 drafts now lead with another opening (four with the team); "after, same openings" plays the openings drafted before (`TERM_PROBE_OPENINGS`).

| | before | after, same openings | after, as drafted |
|---|---|---|---|
| stories a term (mean) | 11.7 | 12.0 | 11.8 |
| turns with no story at home | 8.1% | 5.4% | 8.4% |
| longest gap, mean (max) | 6.2 (10) | 3.8 (7) | 4.8 (15) |
| budget round's first turn | 8 in all 12 | 8–14, 7 values | 8–14, 6 values |
| rival's first turn | 18 in all 12 | 18–21, 4 values | 18–21, 4 values |
| favour's first turn | 20 in all 12 | 22–28, 6 values | 21–28, 6 values (11 worlds) |
| stories a quiet home was given (`arc_quiet`) | – | 0–3 a term | 0–3 a term |
| best openings ended before turn 2 | 0 of 12 | 0 of 12 | 0 of 12 |
| every drafted opening (24 worlds) ended before turn 2 | 23 of 72 | – | 0 of 72 |

The year-3 quiet stretch: before, a stretch within turns 56–65 was empty in 11 of 12 worlds (2 to 10 turns, 8 in most); after (as drafted), within turns 58–66 in 11 of 12 (1 to 7 turns, 4 or 5 in most; seed 4 aside), because the favour now starts later and so ends later. What is left of it is the stretch before the third budget window opens, where `held` finds every template's `raise` false: nothing to raise, and nothing is made up. Seed 4's 15 is a world where the engaged stand-in, now opening on the team rather than the hall, owes nobody: no favour, so its second year is quiet too. The calendar stories' exits over the 12 terms: the budget round carried 26, passed 16, defeated 3; the rival won 10, lost 2 (always won before); every favour ended `settled` (its 400-day reminder; the creditor's bill never cost the player).

`arcs grade --seeds 16` (every template; before = the same build on the content with `arc_least_turns` 0 and no stagger): coverage moved only for the favour (0.571 → 0.429: `repaid`, reached by the engaged and contrarian stand-ins in seed 7 before, now in none: the creditor's bill came and went while the debt waited to be told; listed in `arcs_grade::UNVISITED` with that reason). The command already ended in a coverage error before this task (the fiscal hole, the zoning fight's *upzoned* and *public_homes*, the favour's *called_in* and *burned*, none listed). Engaged exits moved for the newcomers (housed 0.25 → 0.57), the plant (its one *closed* gone), the rival's scene results; the developer's agency 0.275 → 0.204.

## Saves, pins, fixtures

- **Save v40**: `ArcsState::waiting` (absent while none waits); migration `arc_waits` carries nothing. The state-shape fingerprint did not move (the sample game holds no wait on its last day).
- **`scripts/repin.sh`**: all eight spine-proof games with arcs moved (exits held, the calendar stories staggered, quiet places given their story; events −143 to +11 a game); `BEFORE_ARCS`, the shape fingerprint, town geography, `tests/seeds.json` (24 requirements, all fresh) and the recorded fixtures did not.
- **`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`**: the rival's debate fixtures (`exchange/*.json`: in the fixture's world the rival turns up a week later, so the debate is on the 20th, two weeks out) and the career card's (`card/*.json`: the content hash in its code, the record's margin −440 → −444 per mille). The draft fixture (seed 3) did not move.
- `content doctor --seeds 8 --years 2`: 22 errors before and after (the same `no-town-has` lines); among warnings, one new (`exchange-outcome-lopsided` for the rival's debate: `split` in most engaged scenes) and the `never-fired` / `too-often` lists shifted by a few dilemmas and lines.

## Left

- The stretch before the third year's budget window (about four turns in most worlds). Content can close it (the window's 250 days, a story a calm town raises), not the director.
- The favour's reminder idles up to 400 days when the creditor's bill never costs the player (12 of 12 terms): `bill_costs` is rare in generated worlds.
- `opportunity` arcs (STAGED_ARCS §3 power 3) are still inert; a template could take a stagger and the quiet rule would time it.
- An opening whose run was already live when drafted (`Situation::Live`) is held from when it was raised, not from when the player arrived.
