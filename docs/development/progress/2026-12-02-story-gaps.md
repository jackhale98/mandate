# Story gaps: the favour called in, and a story for a quiet place

**Date:** 2026-12-02
**Status:** two mechanisms built (no tuning): the creditor brings the call on the favour; the director's power 3 (an opportunity waits for a quiet place) with the first opportunity arc, the streets. Save v42. Outcomes moved on purpose (pins and fixtures re-recorded). DEC-109 amendment proposed.

Design: `docs/design/STAGED_ARCS.md` §3, §12 (corrections 36–37); DEC-033, DEC-041, DEC-053, DEC-054, DEC-098, DEC-109 (amendment proposed 2026-12-02).

## Why the favour was never called in

The term probe's 12 worlds, played a term by the engaged stand-in, read every week of each favour's reminder:

- **Creditors hold no post.** 2 of 14 favours were owed to a member of the body. The rest were owed to a party figure out of office (`Private`: a decision's favour) or a resident who asked one back (`favour-ask`). Neither sponsors anything, so `bill_costs` (the creditor's own bill) could never hold.
- **Costly bills are rare.** Over 508 weeks of reminders, a bill the player could still vote on was before the body in 2; NPCs table measures by public support, so the seat leans for most of them, and the player's own bills are most of what is pending.

So every favour waited out its 400-day reminder (`settled`).

## What was built

- **The creditor brings the call** (`favour_debt.jsonc`; `ArcEffect::Table` → `Effect::Table`, `policy::tabled`; `ArcEffect::CallIn` → `Effect::CallIn`; `Favour::called`; `bill_costs { taken_up }`; the bill cast `called_by`). In the reminder, after four weeks, the creditor may make a move (`bring`, weight 0.5): the policy domain puts before the body the local measure their values lean for most among those a yes would cost the player (their seat's support under −0.02, or their party's line against), tabled by them if their post can propose one, else by the member who can and whom they think most of; nothing if none would cost, nobody can table it, or that sponsor has a bill pending. The call reads their bill as one they sponsor or one they take up (a bill of anyone's that their values lean for, the most wanted first; `condition::costly_bill`). Entering the turn, the creditor names it (`call_in`), and the characters domain keeps the call on the favour: a yes on that bill repays it, a no breaks it (`actions::legislation`), as on their own bill. The statement ask casts that bill. No bill is scripted.
- **The director's power 3** (`ArcDef::opportunity`, `arcs::step::waited`, `ArcWait::ROOM`). An opportunity whose `raise` holds is never raised by the weekly step: it waits, for as long as its `raise` holds, until the quiet rule (`director.quiet_arc_turns`) finds the place with no story that long, and arrives there (`DirectorIntervention { lever: "arc_opportunity" }`). An opportunity takes no stagger and is not a standing arc (validation). `opportunity` is no longer inert.
- **The streets** (`arc.streets`, `arcs/streets.jsonc`, `locale/en/arcs.ftl`; the area pick `worst_kept`): the first opportunity, a story a calm town raises. The worst-kept district (the upkeep domain's lowest condition, then its open faults) gets up a petition while upkeep is among the town's five strongest worries. A walk with the people who signed, a name on it, a line for the streets in the next budget (`budget` Infrastructure, if the room goes along), and the turn when it is handed in; exits *funded*, *heard*, *filed*. Unframed (never an opening); cooldown 365 days.
- **Tests:** `mandate-worldgen/tests/story_gaps.rs`: over 8 of the probe's worlds, favours reach their turn on a bill the creditor took up, and with the mechanism off (no `bring`, no `taken_up`) none does; a quiet home is brought the streets, never beside another story or before the quiet rule's turns, and the arrival is logged. `term_pacing` now prints the third year's stretch (turns 48–66) and the opportunities.

## Measured

The term probe (`term_pacing`, `--ignored`): 12 small worlds (seeds 1–12), each begun on its draft's best opening, the engaged stand-in for 104 turns. Before = this branch's base (08f7e09, after audit fixes 4 and 7: their figures are not term pacing's, whose base was older). The streets move the audition's forks, so the drafts moved (the team leads 9 of 12 now, 5 before); the third column plays the base's openings where the draft still offers them (2 of the 10 that moved).

| | before | after, as drafted | after, base openings where offered |
|---|---|---|---|
| stories a term (mean) | 9.7 | 12.8 | 13.0 |
| turns with no story at home | 15.7% | 13.9% | 15.5% |
| longest gap, mean (max) | 7.8 (14) | 5.9 (14) | 6.1 (14) |
| turns 48–66 with no story, a world | 5.9 | 5.2 | 5.3 |
| worlds with any there | 9 of 12 | 7 of 12 | 7 of 12 |
| longest gap there, mean (max) | 5.5 (14) | 4.5 (14) | 4.6 (14) |
| a quiet home given a waiting story (`arc_quiet`), all worlds | 27 | 22 | 24 |
| an opportunity brought (`arc_opportunity`) | – | 18 (streets in 10 worlds) | 19 |
| worlds that owed a favour | 7 | 9 | 8 |
| the favour's exits | settled 8 | repaid 6, settled 7 | repaid 6, settled 6 |

The streets' exits: funded 15, heard 3 (the engaged stand-in walks the streets; the passive player's is *filed*). The third year's stretch keeps its gap in 4 worlds (seeds 1, 4, 6, 10: 9 to 14 turns): the year's petition came at the first quiet stretch after its cooldown, earlier in the year, and in seeds 6 and 10 the favour, now repaid in about 13 weeks, no longer fills year 2 and 3 with its 400-day reminder. With a 182-day cooldown (measured, not shipped): 12.3% turns with no story, longest gap mean 4.2 (max 9); turns 48–66: 4.5 a world, gap mean 3.2 (max 9). In `TUNING_QUEUE.md`.

The favour's control (`story_gaps`, 12 worlds, the same build with the `bring` move removed and `taken_up` off): favours that reached their turn 4 with the mechanism (seeds 2, 6, 7, 10; each called on a bill the creditor took up), 0 without; exits repaid 6 and settled 7 with it, settled 10 without.

Other checks: `determinism --seed 2026 --turns 80` one hash (`716ff26b…`), twice and through save and load. `bots --seeds 16`: every enforced gate passes (effort_matters 0.94, exploring_alone_never_wins, ladder_rote, corrupt_not_dominant, proxy_not_optimal); the report-only rungs (ladder_learned, knowledge_matters, skill_gap, good_styles_vary) fail as listed in the queue. `audit gate`: pass. `lab impact-report --text` runs (12 worlds, eight styles): turns with no story at home 25% passive (longest gap 10), 14% engaged (6), 6% legislator (2); the calendar-turn finding (IMPACT_REPORT finding 6: the same stories on the same turns in about 90% of worlds) is softer: the budget round's modal first turn 10 to 13 with 42–67% of worlds within a turn of it, the rival turn 19 (67–75%), the favour turn 22 (44%, engaged: repaid 7, settled 12, running 2; contrarian: settled 8). The streets run in 12 of 12 worlds under every style but the legislator's (5): the passive styles all reach it about turn 30 (half within a turn: their first quiet stretch after the rival), filed every time; the engaged player's comes anywhere (modal turn 6, 18%), funded 16 of 20.

## Saves, pins, fixtures

- **Save v42**: `Favour::called` (absent while none is), the requests `call_in` and `table`; an opportunity waits in `ArcsState::waiting` with `until` at the end of time (`ArcWait::ROOM`). Migration `favour_calls` carries nothing. The state-shape fingerprint moved (the sample game's contents: a wait and a tabled measure).
- **`scripts/repin.sh`** (twice: after the mechanisms, then after the spine and climax-memory fixes): all eight spine-proof games moved (events +4 to +50 a game), the v18 fixture, the shape fingerprint; `tests/seeds.json` (every requirement fresh), `BEFORE_ARCS`, town geography and the asks and layout fixtures did not.
- **`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`**: the career card (the content hash, the record), the rival's debate (`exchange/*.json`), and seed 3's draft: buyer, team, water (three kinds; the zoning fight gave way to the water).
- **Fixes the full test run found**: a tabled bill's event names its sponsor's act (the spine's `nothing_significant_is_uncaused`); the streets' text named a body's word ("town"); climax memory (`variety_rules_hold_over_careers`): a story with one turn, told a year apart, gave two chapters running the same climax, so the director no longer picks a lead, or settles a chapter's turn, on the previous chapter's turn again (`narrative/director/arcs.rs`: `last_climax`, `repeats`).

## Left

- The third year's stretch where the year's petition came earlier: 4 of 12 worlds keep a gap of 9 to 14 turns there (the streets' 365-day cooldown; with 182 days the longest gap there is 9). A tuning question (`TUNING_QUEUE.md`).
- More opportunities: the developer, the buyer, the team and the institution are still matters (as opportunities they would wait out busy towns).
- `burned` and `deferred` are still not reached by the engaged stand-in (it votes yes on the creditor's bill).
- A move whose `table` finds nothing still shows its line ("asking members to bring a measure …"), which stays true.
