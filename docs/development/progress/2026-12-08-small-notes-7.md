# Small notes 7: casting variety ("Why is a vicar so common?")

**Date:** 2026-12-08
**Status:** done. Outcomes change on purpose: the spine proof pins, the v18 and asks fixtures and the wasm-recorded web fixtures re-recorded; `tests/seeds.json` and the shape fingerprint did not move. No save bump: recency is read from records the state already keeps.

## The diagnosis

1. Several role lists start with occupations nobody in a town is: `occupation.retiree` and `occupation.resident` have `"chance": 0.0` (ambient passers-by). The zoning fight's and the developer's neighbour (`retiree, resident, clergy, shopkeeper`), the rents' tenant, the sinkhole's, streets', institution's and heatwave's lists, a few asks and dilemmas: the first person who could be cast was further down the list (often the vicar).
2. Casting was "best first by list order": the first listed occupation, then the lowest id, every time.
3. Nothing avoided reusing one person: one organiser held 16 to 23 roles in a five-year career.

## What changed

**(a) The lists work as written.** The characters domain (`characters/made.rs`, run with the day's effects) keeps, in each neighbourhood of the player's home, `made_per_hood` (1) Named people of each `made` occupation (resident, retiree) who have not been cast lately, and makes one when there are fewer, up to `made_max_per_hood` (3) living there. Each is made by the path a doorstep speaker takes (`named_character`), from a keyed draw (`KEY_MADE`: neighbourhood, occupation, new id), with the next never-used id. No list was changed.

**(b) A draw among the people who fit.** A role cast from a list of occupations keeps its hard preferences (the arcs: the place role, the district; the narrative: a crisis stake) and within them is drawn by an exponential race (`narrative::cast::draw_order`: one keyed draw `u` per candidate in id order, `−ln u / weight`, `libm`), weight `order_falloff` (0.5) per place down the list. Keyed on the story and the role (`story_key`, `role_key`): an arc run by the id it will take (`arcs::cast::cast_run`), an ask by its id-to-be and template, a decision likewise. The unkeyed `cast`/`candidates` keep the old best-first order for probes, views and the audit (the set is the same either way).

**(c) Someone new first.** People in a live arc run or ask, or in one that ended within `recent_days` (180), weigh `recent_weight` (0.25): never left out. Read from the arcs' runs and last ended ones and the asks kept (`narrative::cast::recently_cast`), so nothing new is saved. The arcs, the asks and the made people leave the spotlight's decisions out of their recency, so the spotlight never changes an endogenous outcome (DEC-033 B; `tests/narrative.rs` caught the first version, which read them). The director's own draw also leans away from its live and recent decisions and its "seen this chapter" (which was a hard preference).

The numbers are in `characters.jsonc` → `casting` (`CastingParams`, validated: weights in (0, 1], made occupations known and ambient); tuning is the end-of-M6 pass's.

Both casting paths apply it: the arcs (`arcs/cast.rs`) and the narrative (`narrative/cast.rs`: dilemmas, arc decision beats, asks). Wiring outside the two cast files: the keys at the call sites (`arcs/step.rs` `ready`, `asks/offers.rs` `cast_one`, `narrative/director/candidates.rs` `evaluate`) and the recency on their views (`arcs/step.rs`, `asks/offers.rs`, `narrative/director/mod.rs` `recent`).

## Before and after

`lab::runner::tests::casting_report` (ignored; `MANDATE_CAST_DRIVER`): 12 seeds (1 to 12), small worlds, 60 months; every person role of an arc run and of an ask the arcs did not offer.

| Driver | Roles | People per career (min–max) | Most roles one person held: mean (max) | Clergy | Resident | Retiree | Organiser | Politician |
|---|---|---|---|---|---|---|---|---|
| mixed bot, before | 1421 | 25.7 (20–32) | 16.2 (23) | 1.3% | 12.7% | 3.7% | 12.3% | 31.3% |
| mixed bot, after | 1592 | 46.2 (40–53) | 15.2 (20) | 1.8% | 22.8% | 12.9% | 8.9% | 29.7% |
| engaged stand-in, before | 1455 | 29.2 (22–42) | 17.0 (21) | 0.8% | 14.1% | 5.2% | 13.7% | 29.7% |
| engaged stand-in, after | 1594 | 49.9 (44–56) | 12.1 (18) | 1.3% | 25.5% | 13.1% | 8.4% | 25.8% |
| idle, before | 1303 | 18.5 (15–22) | 16.8 (18) | 0.6% | 0% | 0% | 15.1% | 26.5% |
| idle, after | 1434 | 41.8 (37–51) | 12.2 (15) | 1.4% | 25.1% | 13.8% | 9.4% | 24.9% |

Before, the residents and retirees cast were only the doorstep speakers a canvass promotes (none for the idle player); the organiser was the top holder in most careers. The vicar's share was small in these runs (0.6% to 1.3%) and stays small (1.3% to 1.8%): it rises slightly because a role that used to go to the organiser every time is now sometimes drawn further down a list that names clergy. Where the owner saw the vicar, a list began with retiree or resident; those now cast a retiree or resident (`tests/casting.rs`: the zoning neighbour over 200 runs is a retiree about 2 in 3 and otherwise a resident, never the vicar while both exist). The person who holds the most roles is now about as often a politician cast by power (`post` roles, not drawn: a follow-up) as the organiser, who holds fewer (seven to eighteen).

## The rents graded

The grader could not plant a squeeze while a housing law is in force, so `arc.rents` was never raised. `Intervention::HousingSqueeze` (lab runner) enacts the raise's first law (`policy.upzoning`, as `Policy` does) and lifts the town's rent to a burden of `PLANT_BURDEN` (0.28, between the squeeze's 0.22 and its severe 0.35); `arcs_grade::plant` uses it for a template that reads the squeeze and a law in force. Grade only; nothing tuned.

`arcs grade --arc arc.rents` (16 seeds): raised in 16 of 16 worlds, all planted. Medians: agency 0.804, escalation 0.799, visibility 0.750, pacing 0.750, variety 0.000; EVP first pass 0.449. Exits: passive and contrarian relieved 0.75 and priced out 0.25; engaged tided 1.0 (so the report-only bar "no exit takes over 0.7 of engaged runs" fails). Exits differ passive/engaged in 16 of 16. Coverage 0.857: `eased` (burden down to 0.19) is never visited while the plant holds the burden at 0.28; it is listed in `UNVISITED` with that reason, so the enforced coverage passes.

## Checks

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`: clean. Tests, crate by crate: core 27, content 122 (`--features fs`), sim 113, save 172, protocol 367, seeds 7, cli 64, worldgen 286 (with `tests/casting.rs` and `tests/narrative.rs`'s spotlight test), wasm 256: all pass. `content validate` ok; `arcs grade --arc arc.rents` exits 0. Web: typecheck, lint, 657 tests pass. Wasm: 9,697,747 bytes raw (budget 9,961,472), 2,716,401 gzipped.
