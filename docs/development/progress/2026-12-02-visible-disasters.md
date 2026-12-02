# Disasters you can see in the street

**Date:** 2026-12-02
**Status:** built (M6 checklist, "The player's impact", item 3, "Disasters you can see in the street"). The street draws a sinkhole through its story, a flood's damage on the homes it reached, and boarded homes for the people away; the draft's picture of a sinkhole centres on the hole. View and drawing only: no state, no outcome, no save change; no pin moved.

Design: the owner's question (2026-12-01) "For a sink hole arc will users actually see it in the town?"; DEC-114 (faults and their cues), DEC-090 (layout v2's dress pass), DEC-054 (facts, not prose), DEC-098.

## What was built

- **The view** (`mandate-protocol/src/scars.rs`; `TownHoodStateView.scar`, optional, not written when absent). For each neighbourhood, the mark a sinkhole leaves: `kind` (`sinkhole`), a road `spot` sent as a fault's (`road`, slot *k* of *k*+1, where *k* is the largest road slot count of any fault kind: the hole never shares a pothole's cell), the `cue` to draw now, and `boarded`. It reads the environment's subsidence damage and the sinkhole's run (live, else the latest ended one about the district); it writes nothing. The cue follows the story (`SINKHOLE_STAGES`, a table a test keeps equal to `arc.sinkhole`'s stages): the hole behind its cordon (`sinkhole_open`) while the street waits (`dropped`, `street`); works over it (`sinkhole_works`) once the street's dilemma is answered `move` or `fill` and while the damage lasts after the exit; then a new road (`sinkhole_road`, after `settled`/`moved`, for 24 months) or a filled patch (`sinkhole_filled`, after `filled`, for good). Left alone (`condemned`) the hole stays and the homes about it stand boarded, for good. A strike after the story ended is a new hole. With no story (a sinkhole outside the player's focus, or no arcs) the hole shows while the damage lasts. Like faults, on the street for anyone to see: never rounded.
- **The street** (`web/src/hub/layoutV2/dressing.ts` `dressDisasters`, `placeDisasters`; `dress.ts`). The sinkhole's cue stands on its spot (the faults' spot rules: a road cell near the neighbourhood's streets cell, a function of the plan, so fixed for the run); none where a fault's cue stands. A neighbourhood with flood damage (`damage.damaged_pm` > 0) shows marks on its homes' doorsteps, the lowest-lying homes first (the plan's elevation): ⌈homes × damage × 4⌉, at least one, at most eight, in turn a skip, sandbags, a tide mark, a boarded door; fewer as repairs lower the damage, none once repaired (a storm's or a fire's: skips and boarded doors). Homes whose people are away (`displaced_away`) stand boarded (the plot state the art already draws: planks on windows and doors), in proportion to those away (at least one, at most a third of the homes), nearest the hole for a sinkhole, else the lowest-lying; a condemned street's three homes nearest the hole too. Only homes standing built are boarded or marked; nothing blocks walking; the ground, the walking and every other prop are as planned. Away from the town hall the dress reads the damage to 10 per mille and the people away to 100, as it does the rest (the street does not redress itself as the player walks in and out of the hall). `TownProp.scar` / `TownProp.damage` name the neighbourhood; `dressHash` reads them only when present, so a map with no disaster hashes as before.
- **The draft's picture** (`townPrintDraw.ts` `focusOf`): a neighbourhood's picture centres on its sinkhole when the street draws one, before a plot being built on or boarded up. The caption key is as it was.
- **Art** (`tools/pixelkit/art/mandate/faultCues.ts`, works legend, no new colour): `sinkhole_open` (the road fallen into a pit, its crust broken, a pipe in the far wall, barriers behind, tape in front, a sign), `sinkhole_works` (steel plates over the pit, a small digger, cones, a barrier), `sinkhole_filled` (an irregular slab of fresh concrete, the road cracked round it, a new cover), `sinkhole_road` (a square of new tarmac, sealed seams), and on a doorstep `flood_sandbags`, `flood_tidemark` (the wall stained to the water's height, a rolled carpet, a ruined chair), `flood_skip`, `flood_boarded` (a ply sheet over the door, a notice, a rubbish bag). A review sheet: `node --import ./bin/hooks.mjs art/mandate/disasterSheets.ts`. Goldens: eight new props, every existing golden unchanged.
- **Seeds** (`tests/seeds.json`, `mandate-seeds`): `sinkhole_at_home_early` (the ground gives way under a neighbourhood of the player's town within 24 idle turns; only towns with old workings are tried) and `flood_damage_at_home_early` (a flood damages at least 1% of a neighbourhood's homes within 24 turns). Floods at home are rare in idle small worlds: in seeds 1–40 one world had any flood damage at home within 40 turns.

## Tests

- `mandate-wasm/tests/scars.rs` (six): the table names every stage of the arc; the hole shows on its spot (the road slot after every pothole's, every fault on another slot) from the night the street drops, only in the district over the workings, with the district's subsidence damage and people away, and survives the worker's JSON; the cue follows the story to its exit and clears with the repairs (engaged: open → works → new road, gone after its months; passive: open → open with homes boarded); a filled street shows works, then the patch for good; a sinkhole with no story shows while its damage lasts and goes with it; flood damage is in the view and only falls as repairs proceed. The sinkhole is planted as the lab plants it (seed 4), with subsidence's own chance off so no second strike interrupts a story followed for years.
- `web/src/hub/layoutV2/dressing.test.ts`: the registry lists every disaster cue (the art kit's list, kept equal); the view is read for damage, people away and scar only; in the fixture towns of three seeds, every district's hole keeps one road cell through its four cues, never a fault's spot, never on a fault's cue with every fault open; a condemned street boards homes, an open one none; a sinkhole leaves no doorstep marks; a flood's marks are on doorsteps, never on a fault, more for more damage with the light flood's doorsteps first, none once repaired; people away board homes, more for more, none once back; every district's disaster at once is still a valid town; no disaster hashes as before.
- `townPrintDraw.test.ts`: a neighbourhood's picture centres on its hole; another's and a place's do not.
- `tools/pixelkit/test/faultCues.test.ts`: the disasters' cues are drawn, in the list, unlit, told apart by shape within the sinkhole's and the flood's (IoU < 0.85), the hole and its works larger than a pothole; with every other cue: palette, colours, outline, foot on the cell, size.
- `web/e2e/visible-disasters.spec.ts` (desktop and phone 390 × 844 at device scale 2): ends turns in each seed's world until the town state reports the disaster, waits for the street to draw it, walks the player there with a tap, photographs it; the hole keeps its cell the next turn.

## Measured

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-protocol -p mandate-wasm -p mandate-sim` | 669 passed, 0 failed; no fixture changed |
| `mandate-cli content validate` | ok |
| `mandate-cli seeds refresh` | two new requirements (32, 35); the other 24 unchanged |
| `scripts/repin.sh --check` | every pin current (no pin moved) |
| `tools/pixelkit` `npm run check` | 103 passed; goldens: eight new props, none changed |
| `web` typecheck, lint, `npm test` | clean; 551 passed, 7 skipped |
| `visible-disasters.spec.ts`, `walkable-town.spec.ts` (desktop and phone) | 4 passed; 12 passed |
| Engine (`scripts/build-wasm.sh`) | 9,698,642 bytes raw, 2,649,260 gzipped |

In the browser (seed 32) the ground gives way under a district of the player's town at turn 9; the street shows the hole behind its cordon on a road cell by the district's streets. Seed 35's flood (2% of a district's homes, from the first turn) shows as one skip on a doorstep.

## Not done, and open

- The hole does not block walking (no cue does); walkers cross the cordon.
- The new road and filled patch are drawn without the road's direction (a square of tarmac, an irregular slab); on a north–south road they read as a patch across the carriageway, which they are.
- A story's mark lasts while its summary is kept (`ArcsState::past`, the last 40 runs): a filled patch from a run that drops out of the list is no longer drawn.
- Storm and fire damage use the flood's skip and boarded door; they have no marks of their own.
- The town map (overview) draws no disaster; the text alternative names none.
- `SINKHOLE_STAGES` names the arc's stage ids in the protocol (no content field for a stage's street cue, which would have changed the content hash and so the pins); a test keeps it equal to the arc. A content-side cue per stage is the general form if more arcs leave marks (laws leaving marks is a later batch).
