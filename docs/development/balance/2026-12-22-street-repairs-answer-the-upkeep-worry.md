# Street repairs answer the upkeep worry

**Date:** 2026-12-22
**Area:** a law for the roads-and-upkeep worry (`policy.street_repairs`, the `repairs` mechanism). Owner, 2026-12-22 (`M6_CHECKLIST.md`): a law can answer the upkeep worry.

## Parameter and change

A ninth standard law (DEC-092, amended). No family fits: a family binds to one thing in the town, and worn streets are every town's. Transit is unchanged and mends no road.

| Key | Value | Why |
|---|---|---|
| `repairs.per_unit` | 0.05 a level | A level pays for 5% of what the town's streets need a year. |
| `level` | 1 to 5, default 2 | 5 to 25% of need. |
| `cost.per_capita_per_unit` | 20 | Its price is what it buys: the streets need 400 to 440 a resident a year, and 5% of that is 20 to 22. `a_repairs_law_costs_what_it_buys` holds the two within 0.8 to 1.25. |
| `implementation_months` | 4 | Crews and contracts. |
| `disruption` | 0.02 a level | Lanes close while the crews work. |
| `need_support` | 0.75 | As police staffing has it: see "Approval" below. |

What it goes through:

- **Upkeep.** `upkeep::line` reads the Infrastructure line and what laws add for repairs together. Street condition and the repair queue follow from that, as they do from the line. There is no new state and no new random draw.
- **The worry.** `upkeep_shortfall` reads the same sum, up to `maintain_cap`.
- **Approval.** `budget_index` counts the repairs money as money on its line (its share of the budget at need). Before that, approval saw what the law took from the other lines and not what it paid for.
- **The ledger.** `repairs_added_pct`, the share of need paid for. The card, the ledger line and the record line in a debate, a hall or an interview all read it. `concern.upkeep` has a record reading (`exchange.jsonc`, full measure 15%).

## Evidence

### Twins: 48 home towns, the law at its default (10% of need)

`audit twins --only street_repairs --seeds 8`, the law against the same town without it:

| Months | Line, points of need | Street condition, points | Faults waiting (without) | Upkeep worry, of 100 (without) | Where upkeep was a top-three worry |
|---|---|---|---|---|---|
| 12 | +3.5 | +0.5 | 0.0 (1.9) | −1.6 (19.9) | +4.4 |
| 24 | +8.3 | +1.4 | −0.4 (1.7) | −16.9 (24.2) | −24.8 |
| 36 | +6.2 | +1.8 | −0.6 (1.8) | −12.7 (21.4) | −9.1 |
| 60 | +5.1 | +1.4 | −0.4 (2.1) | −12.0 (20.7) | −13.9 |

- The first year does little: the law takes four months to start, and many towns have no room in the first budget.
- The line gains less than 10 points because some town halls cannot fund all of it, and because the towns without the player's law pass their own.
- Fewer faults are repaired, not more (11 fewer in five years, of 66): streets in better condition break less often.

### Approval

`mandate-cli responsiveness --seeds 16`, approval in towns of high and low need, over 24 months:

| `need_support` | High need | Low need | t | |
|---|---|---|---|---|
| 0 | −0.84 | −0.43 | −2.2 | fails |
| 0.35 | −0.27 | −0.22 | −0.2 | fails |
| 0.5 | +0.01 | −0.29 | 1.8 | passes |
| **0.75** | **+0.75** | **−0.31** | 4.1 | passes |

That table is from the build the value was chosen on. With the refits in, 0.75 gives +0.41 / −0.36 at 16 seeds (t 3.6) and +0.40 / −0.48 at 32 (t 5.8). Grants and transit pass at both. Parks pass at 16, the count CI runs, but at 32 they fail one margin: their worry falls only 0.09 points more where need is high (margin 0.25; +1.03 before this pass). At 48 seeds it is +0.41 (t 1.2), which passes. That measure is weaker than it was and too noisy to place at these counts; the approval margins hold at all three.

With no `need_support` the law was disliked most where the streets were worst. It is in the enforced responsiveness list in CI beside parks, grants and transit.

Across all towns, not only those in need, the law costs the government some approval: −0.8 points at one year, −1.8 at three, −0.6 at five (24 twins). It takes money from other services, as every spending law does. The card says "no clear change", and its middle is −1.5 at three years.

## Effect

`lab impact-report --seeds 32 --medium 8` (40 worlds), towns whose top worry at the end of the term is upkeep:

| Player's style | Before | After |
|---|---|---|
| Passive | 18 | **6** |
| Engaged | 21 | **10** |
| Legislator | 28 | **13** |

"Before" is the content of 00457e3; the 2026-12-02 figure was 20 (passive). Upkeep falls under the passive player too, since town halls now pass the law themselves. Players in office at the end, of 40: passive 4 → 3, engaged 28 → 23, legislator 33 → 32.

Tests: `a_repairs_law_mends_faults_and_eases_the_upkeep_worry` (`mandate-wasm`), `a_repairs_law_answers_a_question_about_upkeep` (`mandate-save`, a town hall asks and the player's law answers), `a_repairs_law_pays_for_upkeep_and_transit_does_not` and `a_repairs_law_costs_what_it_buys` (`mandate-worldgen`). `policy/need.rs` now uses trust as the worry no law answers.
