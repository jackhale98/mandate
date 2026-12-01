# The town can break (DEC-115 consequences)

**Date:** 2026-11-30
**Status:** built (save v37); numbers are placeholders for the M6 tuning pass (`TUNING_QUEUE.md`).

Design: DEC-115 (its first consequences task), with DEC-024 (authorisation and appropriation), DEC-092 (family bills' borrowing), DEC-098 (tier-generic: constitution ids only), DEC-109 (staged arcs), DEC-110, DEC-114. Rules: DEC-041, DEC-054, OVERVIEW §4.3.

## Why the hole never fired

Measured before the change (`lab fiscal`, the old rules, 8 small worlds, a term each): the home town's debt over its budget stayed **0.000** in every world, for a spendthrift and a careful player alike. Three things held it there:

1. **Cash hoards.** A debt-free treasury kept every surplus as cash (0.5 to 0.8 of a year's budget at play start): an overspend drained the hoard for years before a cent was borrowed.
2. **Programmes capped at a quarter of the budget**, pro rata beyond, so a pile of laws could never commit more than a quarter.
3. **Rates without end.** Each budget year closed half its gap with a rate rise of up to 8%, every year, so revenue outran any programme load (revenue 1.4 to 1.5 budgets after four years of a spendthrift).

## What changed

- **Finance** (`finance/mod.rs`, `finance/ladder.rs`; every number in `economy.fiscal`): a reserve (`reserve_cap`, spent down by `drawdown` before rates or services give way; handed back through the rate when there is no debt); programmes funded in full up to `programme_cap` (0.5); services cut at most `cut_step` a year and never below `service_floor`; the rate rises at most `rate_step` a year; past all of them the gap is borrowed.
- **The fiscal ladder** (`Strain` on each sub-national treasury; `FiscalStep` in content): sound, underfunded, rates up, services cut, borrowing, lenders, hole (the crisis registry's own line), administered. Each step reached is a `fiscal` event whose causes are the bills of the programmes that took the money (their bills' latest events, `Caused`), the step before (`Continues`) and a shock within the year. A budget year that raised rates, cut services or left a gap is a `fiscal` event of its own (routine salience).
- **Insolvency** (`fiscal.insolvent`): the tier the constitution names (`insolvency { by, administrator, removes }` on each tier) takes the treasury over: it takes on part of the debt, funds programmes only to `administered_programmes`, balances the books, and the holders of the power `removes` lose their posts (`Effect::Removal`, applied by politics). For the player that is `LegacyKind::Administered { removed: true }` and `ending.administered`; for a member, `removed: false` on the record and the arc's exit.
- **Luck** (`TreasuryChange::Shock`): a flood, storm, quake or fire sends the struck town a bill, `shock_per_damage` × homes damaged × the storyteller's `shock_scale` (Steady 0.5, Classic 1.0, Unfiltered 1.4), never past `shock_cap`, which validation keeps under the hole's line. A shock that finds a town past the watch line marks the next step `tipped`, and "Why?" reads "a shock finished what the spending began".
- **The arc** (`arcs/fiscal_hole.jsonc`, rank crisis): raised by the ladder at `borrowing`; stages borrowing, lenders, the hole (the turn), exits recovered, administered, eased, endured. Levers at a price: a cut voted into the next budget, an asset sold, a bailout with strings (`ArcEffect::Treasury`, finance applies), a rate rise (a bill), each gated on the room's support. Stage entries link the fiscal event that moved them.
- **The proposal sheet** (`CostView.room`, `BudgetRoomView`): how much of the bill this year's budget can fund (`finance::first_share`), the amount, and how the rest is paid (`squeeze`, `rates`, `borrowing`), in Fluent keys; shown on the bill card and the proposal sheet.
- **The lab** (`lab fiscal`, `bots::FISCAL`): a spendthrift and a careful probe, a term each; report-only gate `fiscal_spendthrift_breaks`.

## Figures

- `lab fiscal --seeds 16` (a term each, small worlds 101–116): the spendthrift's town reaches the fiscal hole in 4 of 16 (months 24, 29, 34, 42), none taken over within the term; the careful player's never (two more worlds start in or near the hole from their history: not counted). Across each world, 0–3 of 30 towns end the term in the hole, 0–1 taken over. Before: debt over budget 0.000 everywhere. The report-only gate (`fiscal_spendthrift_breaks`: more than half, and the careful none) fails: a single member rarely passes enough in a term (1–6 laws, some of them the council's own).
- `bots --seeds 16`: every enforced gate passes (`ladder_learned`, already report-only, 0.0030 against 0.0028).
- Tests: `mandate-worldgen/tests/fiscal.rs` (the ladder in order and its causes; insolvency, the executive removed and `ending.administered`; a member keeps the seat and the blame; a careful town never reaches the hole; a flood tips a fragile town and not a sound one; the storyteller's bills 10 / 20 / 28% of a budget; the arc raised by the ladder, a bailout moving the debt), the `fiscal` condition in `conditions.rs`, `the_sheet_shows_the_budget_room` (`mandate-wasm`), `BillCard.test.tsx`, `web/e2e/fiscal.spec.ts`.
- Pins re-recorded (`scripts/repin.sh`): outcomes moved on purpose (the budget rule, the ladder's events, disasters' bills). `tests/seeds.json` gains `fiscal_arc_early`.

## Left

- The numbers (M6 pass). A single member rarely passes enough to break a town in a term: the gate is reported, not enforced.
- Luck that rescues (a grant, a boom) is not a treasury change yet; the bailout is the only rescue from the tier above.
- Regions break by the same rule; nothing plays a region's arc yet (`tiers: ["local"]`).
- The other domains that can run down (streets, plants, hazards; DEC-115 §1) are later tasks.
