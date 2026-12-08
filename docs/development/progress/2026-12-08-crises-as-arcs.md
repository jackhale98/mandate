# Crises as arcs: each crisis told once, with an ending

**Date:** 2026-12-08
**Status:** STAGED_ARCS A6, the crisis part, built. Each of today's four crises (`content/base/crises.jsonc`) is told by arcs that end in a named exit, and the career card names the crisis beside that ending. The registry is kept as the matter (the indicator's line, its hysteresis, the severity the director's tension reads). It no longer tells the crisis by a lone decision. Two new arcs: the lost jobs (`arc.layoffs`) and the clear-up (`arc.recovery`). The zoning fight now also tells the housing squeeze. The debts tell the fiscal hole. No save change: v47 kept. The chapters' pacing is as it was (numbers below).

Design: `docs/design/STAGED_ARCS.md` A6, §3 (correction 6 of A2), §12 (correction 44), §16; DEC-109, DEC-033, DEC-041, DEC-053, DEC-054, DEC-098.

## What was built

- **The choice: attach, do not retire.** The registry keeps each crisis as a level, and the arcs that tell it are named on the crisis: `CrisisDef::arcs`, at most one crisis per arc, which the validator checks; an unknown arc is a warning, so a pack can drop one.
  - The jobs crisis (`crisis.plant_closure`) is told by the plant's review or the lost jobs.
  - The recovery crisis is told by the flood, the sinkhole or the clear-up.
  - The housing squeeze is told by the zoning fight.
  - The fiscal hole is told by the debts.
  - Director tension stays `max(heat, severity)` (A2 correction 6, updated). A crisis whose tellers are held or not cast still counts, so a chapter in a crisis is weighted as before.
- **Told once.**
  - The crises' own dilemmas become beats of their arcs, `arc_only` and never spotlit alone: `dilemma.plant_layoffs` in the lost jobs, `dilemma.housing_squeeze` in the zoning fight's *split*, `dilemma.disaster_relief` in the clear-up. Its option "draft flood defences" became "draft a rebuild fund", because the clear-up is never a flood.
  - `dilemma.fiscal_hole` and `scene.fiscal_hole` are retired, with their text, because the debts arc has its own turn.
  - The engine already held a template whose `raise` reads a crisis while a run of any of its tellers is live there, or has ended since the crisis began (`Held::Told`, `step.rs`).
  - New: a teller's run is marked with the crisis id while the crisis is live at its town, once at a time in a jurisdiction (`crises_told`, weekly and when raised). Its exit stage writes the fact `crisis_told` (`arcs::CRISIS_TOLD`) on the `ArcEnded` event.
- **The lost jobs** (`arcs/layoffs.jsonc`, kind `works`, rank `crisis`, local). It is raised by the jobs crisis where no works' review tells it: a slump, or a trade shedding staff.
  - Cast: the district where jobs worry most, a steward, an owner or manager, the job club, and a member of another party who votes the town's measures (found by a power).
  - *cards*: the paper, a queue overheard, a morning at the club, where the player stands on the layoffs (`dilemma.plant_layoffs`), what those laid off need, and the steward's march.
  - *meeting*: the turn, `dilemma.layoffs_answer`. The choices are a retraining line in next year's budget, a day with the employers still hiring, or waiting.
  - *slack*: some months more with nothing done, for the economy's answer.
  - Exits:
    - *answered*: a hardship fund or closure response in force.
    - *retrained*: the line voted.
    - *recovered*: the jobs indicator under the crisis's end line.
    - *lean*: nothing done.
- **The clear-up** (`arcs/recovery.jsonc`, kind `hazard`, rank `crisis`, local). It is raised by the recovery crisis after a strike that damaged homes and that is neither a flood nor a sinkhole: a storm, a fire or an earthquake. A heatwave or a drought damages no homes.
  - Cast: the district with most damage, a helper, the hall, the official who proposes the budget, and the tier above.
  - *clear_up*: relief (`dilemma.disaster_relief`), a talk, and the street's letters.
  - *meeting*: the turn, `dilemma.recovery_money`. The choices are the town's own line, asking the tier above, or waiting.
  - *rebuilding*: half a year, the works visited.
  - Exits:
    - *rebuilt*: repairs reach the bar, with the line or help.
    - *patched*: part done.
    - *hollowed*: the street wrote and repairs fell short.
- **The zoning fight tells the squeeze.** Its `raise` is the housing worry *or* `crisis.housing_squeeze`, with no housing law in force. In a squeeze the organiser brings the squeeze's own choice into *split*: upzone or build sets `drafted`, and waiting raises heat. *upzoned* and *public_homes* give a drafting player +0.02 record.
- **Engine, only where the machinery lacked it:**
  - `disaster` takes `except: [hazard]`. It reads the latest strike that damaged homes, from the environment's hood damage (`condition::latest_strike`), and gives `$hazard`. A raise has no event log to read.
  - Area pick `most_exposed` without a hazard reads the damage of any strike.
  - The lab plants, for a template with `except`, one of the strikes left, by seed (`arcs_grade::PLANT_HAZARDS`).
  - `testkit::plant_hazard` and `testkit::shed_jobs`.
- **The card.** `CardArcView.crisis` (TS `crisis: TextView | null`) gives the crisis's name for an ended arc, read from the `crisis_told` fact of its `ArcEnded` event, which the Legacy record keeps. For a live run it is read from the run's marks.
  - The card shows the row as "Fiscal hole: the town's debts ended …" (`ui-card-arc-crisis`, `li[data-crisis]`).
  - The copied text block shows the same.
- **Text** (`locale/en/arcs.ftl`): both arcs' stages, beats, exits, headlines, legacy lines, scenes and the two turns' dilemmas. No office or body is named (`content doctor`: no `arc-names-office` finding).
- **Tests** (`mandate-worldgen/tests/crises_as_arcs.rs`, seven):
  - every crisis names its tellers and its choice is theirs;
  - the lost jobs: *lean* passive and *retrained* engaged on one seed; *recovered* and *answered* on their own seeds;
  - the clear-up: *hollowed* passive and *rebuilt* engaged on one seed (the storm's `$hazard` and the `crisis_told` fact checked); *patched* on its own seed;
  - a flood is left to the flood;
  - the lost jobs held while the plant's review tells the jobs crisis;
  - one hash each, twice, and through a JSON save and load.
  - Seeds are named in `tests/seeds.json` through seven new requirements (`mandate-seeds`).
  - Three existing tests changed, each for a reason this work gives:
    - `mandate-worldgen/tests/arcs.rs`: the flood's passive marks now carry the crisis it told (`crisis.disaster_recovery`) beside `stayed_away`.
    - `mandate-worldgen/tests/story_gaps.rs`: the favour test played seeds 1 to 8 and passed on one world, seed 3, whose draft opening the new arcs changed. It now adds the world `favour_called_on_a_bill_taken_up` names (seed 19; an eighth new requirement). The quiet-home test keeps seeds 1 to 8.
    - `mandate-content/tests/constitution.rs`: the unknown-office-word check edited the retired fiscal hole's trigger; it now adds the office condition to a dilemma's triggers.
  - `mandate-wasm/tests/career_card.rs` gains the card with a crisis ending, its fixture `crisis_ending.json`, and the same card through a save.
  - `CareerCard.test.tsx` gains the named row and the text block.
  - New e2e spec: `web/e2e/crisis-arcs.spec.ts`.

## Measured

`arcs grade --arc … --seeds 16`. A is the median agency; E and V are the passive run's; P is the engaged run's.

| Arc | Worlds | A | E | V | P | Passive / engaged / contrarian exits | Differ | Unvisited |
|---|---|---|---|---|---|---|---|---|
| layoffs (new) | 9 of 16 (planted; 3 held back, 4 never raised) | 0.80 | 0.63 | 0.75 | 0.75 | *answered* 5, *lean* 3, *recovered* 1 / *retrained* 5, *answered* 4 / the passive's | 5 of 9 | none |
| recovery (new) | 16 of 16 (planted) | 0.61 | 0.79 | 0.75 | 0.50 | *rebuilt* 7, *patched* 6, *hollowed* 3 / *rebuilt* 16 / *rebuilt* 16 | 9 of 16 | none |
| zoning | as at the base | | | | | | | |
| fiscal_hole | as at the base | | | | | | | |

Notes on the grades:
- Zoning and the debts were graded at the base and on this tree, with the same rows. The debts' coverage error (*borrowing*, *lenders* and *eased* unvisited, no reason listed) is pre-existing.
- Report-only bars missed (for `TUNING_QUEUE.md`, which is outside this task's list):
  - the lost jobs: passive ≠ engaged in 5 of 9, under 0.6;
  - the clear-up: the engaged's top exit at 1.0, against a bar of 0.7.
- How the numbers got there:
  - **The lost jobs:** the first grade ended *answered* within three turns wherever a hardship fund was already law. The edge now waits for the meeting's clock. *recovered* was never reached until the *slack* stage gave the economy time.
  - **The clear-up:** the first version was never raised (the raise read the event log, which a raise does not have), then ended *hollowed* everywhere. The *rebuilding* stage and its bars fixed both.

Pacing, before and after (the tension and climax pick are unchanged in code; the new arcs and the zoning fight's wider raise move a few chapters):

| | chapters | climax decisions | arc runs | mean significant / minor per chapter |
|---|---|---|---|---|
| base | 72 | 27 | 174 | 2.13 / 3.65 |
| this tree | 72 | 28 | 175 | 2.18 / 3.67 |

- The first three columns come from `story --seed 1 --seeds 12 --years 4 --metrics`. Seeds 4, 5 and 11 differ slightly.
- The last column comes from `narrative::pacing_stays_within_budgets_and_cooldowns_hold` (84 chapters, a turn in each, in both runs). The report-only line, "in office at the turn in 12 sessions, asked in 7", is the same in both.

Other checks, on the final tree:
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean.
- `content validate` is ok, with 5 warnings, all pre-existing.
- `content doctor --seeds 2 --years 1`: no `arc-names-office`, `arc-exit-flavour` or `worry-unconditioned` finding on the new arcs. What remains on them is what the other arcs carry: never fired in two careers, `arc-no-lever` on a first stage that waits for its clock, the lost jobs never raised in the doctor's two seeds, and the clear-up's *hollowed* unvisited in two worlds.
- `seeds check`: 45 requirements, all fresh.
- `cargo test`: every crate, one target at a time (`mandate-content` with the workspace's features), all pass. `narrative` (11), `crises_as_arcs` (7) and every `arcs_*` file are included.
- Web: `tsc -b`, lint, vitest (628 passed, 7 skipped as at the base; a layout time budget in `hub/layoutV2/plan.test.ts` missed once under load and passed alone), and build all pass. The e2e specs `crisis-arcs`, `career-card`, `draft`, `fiscal`, `arcs`, `decisions` and `player-mark` pass on both projects: 22 passed, 2 skipped. On the phone project the crisis spec runs in an iPhone 13 context.
- The engine (`scripts/build-wasm.sh`): 10,106,563 bytes raw and 2,785,503 gzipped. The base (1f9f62e), built the same way, is 10,094,922 and 2,776,792. That is **+11,641 raw (+11.4 KiB) and +8,711 gzipped**, mostly the embedded pack (two arcs and their text); the code adds no `sort_by` and no BTree collect.

## Saves, pins, fixtures

- **Save v47, unchanged.** Marks, facts and the `ArcEnded` event are already saved. `CrisisDef::arcs` is content.
- **Pins** (`scripts/repin.sh --allow-dirty --wasm`): seven of the eight played proof games moved, both with arcs (`PINS`) and without (`BEFORE_ARCS`). `7 corrupt` held in both tables. Nothing else moved: the seeds, the shape fingerprint, town geography, the v18, asks and layout fixtures, and the web's engine-views pin all held.
  - **`BEFORE_ARCS`** (no arc content), from −14 to +6 events a game. The crises' dilemmas no longer decide anything alone: three became `arc_only`, and the fiscal hole's was retired. A game with no arcs therefore no longer opens them. Checked by playing all eight no-arc games (`SPINE_PROOF_NO_ARCS=all`) with the base's `dilemmas.jsonc`, `scenes.jsonc` and `narrative.ftl` put back and the two new arcs removed: every `BEFORE_ARCS` pin held as recorded. So in a game without arcs nothing else this work added changes an outcome.
  - **`PINS`** (with the pack's arcs), from −7 to +15 events a game. Arcs tell those crises now: the lost jobs and the clear-up are raised where their crisis is live and untold, the zoning fight is raised by a squeeze too, a teller's run is marked with its crisis, and the dilemmas come only as an arc's beats.
- **Seeds:** `seeds refresh` added eight requirements and changed none of the existing ones.
- **Fixtures:**
  - The career card's fixtures were written again (`MANDATE_WRITE_FIXTURES=1`): `crisis: null` on each arc row, the content hash in the card's code and in its build, and the new `crisis_ending.json`.
  - The seed-3 draft (`fixtures/draft/draft_3.json`) moved: its three openings are now the strike at Caladale, the team at Brinmoor and the zoning fight at Quarroport; before, they were the zoning fight, the institution at Correnport and the team. The two new arcs are candidates in the audition wherever a crisis is live, and they change which kinds the second pass plays. With the two arcs taken out of the pack, the draft is byte for byte the base's.

## Not done, and open

- A housing squeeze is untold while a housing law is in force or while the zoning fight is on its cooldown. The matter still counts in tension.
- A drought (and a heatwave) is untold as a recovery crisis: it damages no homes, and the heatwave has its own arc.
- The debts' coverage error is pre-existing.
- The two report-only bars above.
- Numbers for the end-of-M6 tuning pass, marked provisional where they are set. `TUNING_QUEUE.md` is outside this task's list, so they are not added there yet:
  - the lost jobs' clocks, budget factor and the 0.01 jobs line;
  - the clear-up's clocks and its repair bars (0.45, 0.6, 0.65, 0.85, 0.9);
  - the zoning fight's +0.02 record and +0.05 heat.
- Edits outside the brief's list, each needed by the arc machinery or its tests, as in batches 1–5:
  - `mandate-content` (`types/characters.rs` `CrisisDef::arcs`, `validate/characters.rs`, `condition.rs` `except`, `arcs.rs` `most_exposed` without a hazard);
  - `mandate-sim/src/condition.rs` (`latest_strike`);
  - `mandate-cli/src/arcs_grade.rs` (the strikes the lab plants), `lab/proof.rs` (the pins, re-recorded by the script) and `lab/standin_games.rs` (the flood's passive marks may include the crisis it told);
  - `mandate-testkit`;
  - `mandate-seeds` (requirements, and a dev path to the testkit);
  - `mandate-save/tests/knowledge_world.rs` (the new field);
  - `content/schemas/content.schema.json` (regenerated);
  - `dilemmas.jsonc`, `scenes.jsonc`, `locale/en/narrative.ftl` and `card.ftl`;
  - the draft fixture.
