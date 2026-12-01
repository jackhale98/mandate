# The missing money

**Date:** 2026-12-01
**Status:** STAGED_ARCS §8 item 7 built: money can go missing from a treasury's accounts, the audit finds it, and whether it was taken is a hidden fact decided as it goes; the `case` and `hidden_fact` conditions; the arc `arc.missing_money`. Save v39 (no migration: the new state is optional). Outcomes moved on purpose (money now goes missing in play, in every world): pins and fixtures re-recorded (below).

Design: `docs/design/STAGED_ARCS.md` §4, §8 item 7 (built), §12 corrections 23–25; DEC-101 §4, DEC-109, DEC-115, DEC-030, DEC-034, DEC-098, DEC-054, DEC-041.

## What was built

- **Money missing from the accounts** (`mandate-sim/src/finance/audit.rs`; `economy.fiscal.audit`). Each month, in play, each treasury with no case open may lose money from its accounts: a keyed draw on the treasury and the day (`Stream::Economy`), 5% a year a treasury, 1–4% of its yearly budget (a town's sum for a town, a nation's for the nation; tier-generic, keyed by `Jurisdiction`). It is a real loss: booked as the administration's spending, so the cash, the debt (at the month's settle), the year's balance, the next budget's cover and the fiscal ladder all carry it. Someone signed for it: a holder of a post there whose powers list the first of `audit.signers` (`propose_budget`, then `approve_budget`) someone other than the player holds (a keyed pick among them; no office named). Whether they took it is decided as it goes missing: `theft` × (1 − their integrity)^`integrity_power` (0.9, 1). A theft is a hidden fact about them of the NPC act `media.npc_acts.embezzle` (kind `theft`, a crime, evidence 0.55), which finance asks of the narrative (`Effect::Hide`; the narrative records it with its fate settled by the exposure model, as an NPC's own temptation is: `narrative::hidden_acts`, a new daily system); an error leaves no fact. Nothing goes missing in the history before play (a fact is recorded only in play, so a history case would read as an error).
- **Found, inquired into, reported** (all `fiscal` news, `FiscalNews::Missing`, `Inquiry`, `Taken`, `Error`, `Recovered`, each continuing the case's own last event). The audit finds every case not found sooner as the budget year turns (`new_budget_year`). An inquiry (`Effect::Inquiry`, finance's daily applier; `audit::inquire` outside the scheduler) finds an unfound case at once and reports 21–42 days later (`finance.audit`, weekly, with the media's week): `taken` where the signer's theft fact exists (it comes out as a story, `Effect::Surface`, and the prosecutors consider it by their own rules), else `error`. `TreasuryAct::Recover` (an arc's `treasury: recover`) returns half of what a named thief took, once. A case is open 540 days after the money went; one case at a time in a jurisdiction. The lab plants one (`audit::plant`, `Intervention::Shortfall { town, theft }`; the grader plants it for an arc that reads `case`).
- **Conditions** (tier-generic): `case { found, inquiry, finding, min, max }` (the jurisdiction's latest open case; `$missing` in thousands, `$missing_share` per cent of a year's budget, `$found`, `$inquiry`, `$finding`) and `hidden_fact { slot, kind, is, out }` (a fact of a kind about a cast person, `out`: a story broke from it; the truth, never the ledger; `$fact_key`). Explain arms (`explain::observe`), probes in `worldgen/tests/conditions.rs`. **Cast:** `suspect` (the open case's signer, never the player). **Arc effects:** `inquiry`, `expose { role, kind, by }` (the fact comes out, aired by a role or the player). A raise on `case` names the find (`missing` news) as its root on the spine.
- **The arc** (`content/base/arcs/missing_money.jsonc`, kind `politics`: the matter is who answers for it, the suspect, the press and an inquiry; the budget kind already held the budget round, the fiscal hole and the hall on the cuts list, politics two). Raised by a case nobody has inquired into, found or with the year's close within four months. The cast: the suspect, a holder of the power to approve the budget (another party first) to ask, the town hall (the frame's picture: "Outside the town hall, { $place }"), the least pleased neighbourhood, a journalist (optional). *signs* (hidden: payments nobody can match; look over them at the hall, then have them checked now (an inquiry before the audit) or leave it to the audit) → *find* (the audit's report in the paper; read it, ask the auditor what it shows, hear the suspect's side, move to make it good from next year's office costs if the room goes along) → *answer* (the turn: call an inquiry, name the suspect to the paper (which forces one), close the file (a hidden fact about the player, `covered_up`), or wait; take questions at the hall; the auditor calls an inquiry, the paper digs where there is something to find, the suspect tells the paper the accounts were in order) → *inquiry* (reports in weeks) or *quiet* (the file in a drawer, 120–180 days) → exits *named* (the thief named, half the money back, Standing and record up), *owned* (an honest error, the player asked; the suspect remembers), *leaked* (kept quiet, and it came out), *blamed* (nobody answered, someone else asked, or the player named someone the books cleared), *buried* (never found out).

## Measured

`arcs grade --seeds 16 --arc arc.missing_money` (16 small worlds, the case planted at home with the draw deciding theft; terms at week 39; exit 0; coverage complete: every stage and exit visited):

| | A | E | V | P | N | Exits |
|---|---|---|---|---|---|---|
| median | 0.803 | 0.535 | 0.75 | 0.5 | 0.0 | passive *blamed* 16/16; engaged *named* 6, *owned* 10; contrarian *buried* 9, *blamed* 5, *leaked* 2 |

Passive and engaged exits differ in 16 of 16 worlds; no exit takes over 0.7 of engaged runs (0.625). Raised 18 turns after the plant in every world (the year's close within four months). The engaged stand-in checks the payments in the signs, so it never reaches the turn (`turns_to_turn` is none; the turn is the passive's and the contrarian's).

Tests (`mandate-worldgen/tests/arcs_missing_money.rs`, seven): raised with its own people; seed 3 played from the signs (theft: passive *blamed*, engaged *named* with half the money recovered and the theft out as a story about the signer; error: passive *blamed*, engaged *owned*, the suspect thinking better of the engaged player) and from the find (the turn decides: engaged *named* / *owned*, contrarian *leaked* (theft) / *buried* (error), passive *blamed*); one hash twice and through a JSON save and load; a shortfall is a real loss the books carry (in a twin, the year closes poorer; the audit's news on 1 January); left to run, money goes missing somewhere (8 cases in a small world's first three years), one case open at a time in a jurisdiction, every case of a past year found.

DOCTOR_PLACEHOLDER

## Moved with the content

REPIN_PLACEHOLDER

## Open

- The case is in the `fiscal` news and the arc's text; the town's finance view does not list it, and the Why panel names it only through the news.
- Outside a focus jurisdiction nobody calls an inquiry: a case there stays open, unanswered, until it closes (540 days). A theft's fact still has its own fate there (it may come out as a story about the signer by the media's rules).
- `turn_within_a_chapter` is not measured for this arc: the engaged stand-in acts in the signs and skips the turn.
- Tuning (the numbers are placeholders): `economy.fiscal.audit` (chance, size, theft, recovered), the stages' clocks.
