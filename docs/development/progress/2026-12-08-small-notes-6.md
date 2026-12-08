# Small notes 6: a crowded room, namesakes, "{$plant}", untold crises

**Date:** 2026-12-08
**Status:** items 1, 2 and 4 done; item 3 was already done (E5); item 5 (works flood reach by cell) not done.

## 1. A crowd boxes the player in (seed 4242's party office)

21 people present in a 12×9 room. The cause is the cast, not the engine: routines put a plausible share of a town's politicians at the party office, and a room's size is presentation. The loose people (those without a spot) stood on free floor in breadth-first order from the door, as many as there were, so they ringed the door and sealed it.

Now (`web/src/interior/cast.ts`) as many stand as fit comfortably, and the rest are in the room's list (DEC-051), the "!" first (`Interior.tsx`):
- the door and every tile round it stay clear, as do the spots, the hotspots' stands and the player's route to the seat;
- nobody loose stands beside another loose person (Chebyshev 1);
- a person never cuts off a floor tile the door could reach, and keeps a free tile beside them (so the player can step up and talk).

`cast.test.ts`: six recipes × seeds 1, 23 and 4242 with 40 present hold the spacing, the reach and a free tile by the door (they fail on the old code). The e2e's by-hand fallback stays (`interiors-round9.spec.ts`), and the "beside" test now notes which path it took (an annotation, `<seed>: crowd | by hand`).

## 2. Namesakes ("ask Toma Novak about Toma Novak", seed 11)

The talk view names a person subject whose full name is shared, by the speaker, the player or anyone the player has heard of, by role: `talk-about-namesake` (`$name`, `$role` from a `role_key`: "Toma Novak (Shop steward)"). Where the role is also the same, it uses the home: `talk-about-namesake-hood` ("Toma Novak (of Oldfield)"). An exchange's "about" does the same (`mandate-protocol/src/talk.rs`, `Namesakes`). The engine sends keys and args; the web renders keyed args (`talkText.ts`, `Translator.event`).

`talk_note26.rs` is tighter:
- a namesake of the speaker carries the namesake key;
- no two person subjects in one list read alike;
- `namesakes_are_told_apart` renames a speaker by hand (seed 31) and checks the labels.

The notebook's People rows already carry each person's role line under the name, so they are unchanged.

## 3. "{$plant}" in an arc's "A matter has opened" line

This was already done with the press covering the player's work (E5, 4c43584). `ArcRaised` carries its first stage's facts, and the translator resolves keys to depth 5. Covered by `press_work.rs::an_arc_raised_names_what_its_first_stage_names`, the web test "renders keys nested three deep", and `why-left.spec.ts`, which holds chains to no raw `{$…}`. No change: only the checklist line was updated.

## 4. Crises left untold

- **A drought.** It damages no homes, so it left no footprint any teller could read. The environment now keeps each town's last drought (`EnvironmentState::droughts`, kept 730 days; a regional drought marks every town it hit at ≥ 0.25). A new condition, `drought { within_months }`, reads it, and an arc it raises takes the drought's event as its root.
  - New arc: the dry year (`arc.drought`). Its stages are the fields, the meeting (`dilemma.drought_answer`: a line in the budget, the tier above, wait for rain) and the harvest. Its exits are carried, relieved, weathered (a hardship fund already law, no credit to the player) and hard_year. It tells `disaster_recovery`.
- **A squeeze under a housing law.** The zoning fight has no scheme to fight over when upzoning or homes of the town's own are already law.
  - New arc: the rents (`arc.rents`), raised by `housing_squeeze` plus `law_in_force` of either. Its stages are the notices, the tenants' meeting (`dilemma.rents_answer`) and the winter. Its exits are tided, eased (rent burden fell), relieved (relief already law, no credit) and priced_out.
- **A squeeze while the zoning fight cools.** A teller now tells a live crisis that no run has told, whatever its own cooldown (`arcs/step.rs`, `crisis_untold`). The cooldown spaces the matters that worries raise; a crisis begun since the last run ended is a new story. The gate is loosened for that reason; no number was tuned.

Tests (`crises_as_arcs.rs`, three new):
- a drought is told by the dry year, not the clear-up;
- a squeeze under a housing law is told by the rents (engaged ends tided; passive ends eased, relieved or priced out);
- the zoning fight tells a squeeze a term after its last run.

The lab plants a drought (`arcs grade`, `lab`); seeds gain `drought_hard_or_carried`.

`arcs grade --arc arc.drought` (8 seeds):
- engaged: carried 1.0;
- passive: weathered 0.875, hard_year 0.125;
- contrarian: relieved 1.0;
- differ 8/8, A 0.804, coverage 1.0.

Report-only bar for the tuning pass (TUNING_QUEUE): "no exit over 0.7 of engaged" (carried is 1.0). The grade never raises `arc.rents`: the lab cannot plant a squeeze with a law in force; the worldgen tests cover it.

## 5. Works flood reach by cell, not by neighbourhood

Not done. The engine has no cells below the neighbourhood (a flood reaches a works by its hood's damage), so this is a medium item on its own; out of time.

## Save

v52 (v51 is another branch's, v53 reserved): `EnvironmentState::droughts` (serde default, skipped when empty), a no-op step keyed 51 (`drought_marks`). Without a step keyed 50 every older save (and the v18 golden the tests continue) was refused, so a no-op stands in for the other branch's v51 step (`v51_elsewhere`; on this branch v51 has v50's shape) until that branch merges and its step replaces the line. The shape fingerprint keeps its hash (`droughts` is skipped while empty) at v52.

## Docs

EXTENDING lists the `drought` condition in its table. M6_CHECKLIST: the crowded room, namesakes, "{$plant}" and the untold crises.

## Evidence

- The e2e (`interiors-round9.spec.ts`, desktop and phone): all 8 pass; for seed 4242 the "beside" test took the **crowd** path on both (no by-hand fallback).
- The engine (`scripts/build-wasm.sh`): 9,616,231 bytes raw, 2,692,466 gzipped, against 9,592,901 and 2,683,914 built the same way from the base (8f8a65a): **+23,330 raw, +8,552 gzipped**; 345,241 under the 9.5 MiB budget.
- `scripts/repin.sh --allow-dirty --wasm`: no pin moved (seeds refreshed with item 4: `draft_paper_with_five_people`, `drought_hard_or_carried`, `favour_called_on_a_bill_taken_up`). `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`: the career cards (content hash) and draft 3 (other openings) re-recorded; every mandate-wasm test passes.
- The content doctor (`--seeds 0`): the dry year and the rents named "the town" in four lines (`arc-names-office`) and the rents meeting said "rents" with no trigger behind the worry (`worry-unconditioned`); the text was changed. Left: `arc-no-lever` on each first stage (a drift on time alone, as the flood's and the lost jobs'), report only.
- Worldgen: `conditions.rs` evaluates `drought`; `narrative.rs` sets a drought mark's event id aside where the spotlight is compared (the spotlight changes the log, as with the recession and a treasury's strain), keeping the town and the day.
- `cargo test` crate by crate (core, content with `fs`, protocol, sim, save, seeds, testkit, cli, worldgen, wasm), clippy `--all-targets -D warnings`, fmt; web typecheck, lint, Vitest (650; the layout budget test timed out once under load and passes alone).
- A phone screenshot of a namesake in the talk panel was not taken: at the start of seed 11 the player knows one Toma Novak, and the other is nobody the notebook lists, so no subject list in the app shows both. `talk_note26.rs` and `talkText.test.ts` cover the labels.
