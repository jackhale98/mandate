# The player's impact: a standing lab report

**Date:** 2026-12-01
**Status:** M6_CHECKLIST "The player's impact" item 1 built and run: `lab impact-report`, twin terms of one opening under eight decision styles, compared on what a player would notice. Report-only; nothing in the game changed (no simulation, content, save or protocol change; no pin moved).

## What was built

- `mandate-cli lab impact-report` (`crates/mandate-cli/src/lab/impact_report.rs`; `cli.rs` gains `--medium`, `--styles`, `--turns`). Per world (default 8 small and 4 medium from `--first-seed`, 101): world generation, the audition and the first drafted opening (`arcs::audition::audition`, `arcs::opening::open`), then one fork per style playing the player's term (the post's `term_years` from the constitution) turn by turn. Styles: `passive`, `engaged`, `contrarian` (stand-ins); `housing`, `business` (single-cause councillors: the passive stand-in plus a bill of its cause kept before the body by the player's own commands); `spendthrift`, `careful` (the fiscal bots); `legislator` (`explorer_legislator`).
- Read at the end: the town (jobs, rents, homes, services, treasury, pollution, people, worries, approval by neighbourhood), power (executive and party, largest party, the player's post and races), laws (passed by the player, enacted, in force), stories (every home-town arc run, its raise turn and exit; quiet turns), the street (the dress pass's inputs: boarded and derelict shares, building sites, places closed and opened by kind, plants, faults).
- Compared: against passive per measure (median, quartiles, range over worlds, and the worlds where the gap is noticeable), per style (change over the term, laws passed, races, stories per term, quiet share, longest gap, variety between worlds), a divergence score per pair of styles and world (town, power, laws, stories, 0–1 each), and the calendar (stories raised in two worlds or more: modal turn, share within a turn of it, exits).
- JSON by default, `--text` tables. Deterministic: two runs, and 1 or 3 threads, give byte-identical JSON. Default run 45 s on 3 threads; 40 worlds 100 s.
- Test: `lab::impact_report::tests::the_report_runs_on_a_tiny_world_and_is_deterministic` (one small world, four turns, a smaller audition; the same output twice; a term against itself diverges 0). No balance threshold asserted.

## Measured

`docs/design/research/IMPACT_REPORT.md` (the default run's output is in it). In short: decisions change a run 0.58–0.68 as much as the world does, mostly through laws and story exits; the engaged player's town ends with the same unemployment as the passive one's in the median world (−0.55 points on average over 40 worlds); a housing law adds 0.46% to the stock and takes 0.15% off the rent in a term; grants move unemployment by nothing; no style changes which party runs the town; the calendar stories land on turns 9, 19 and 21 in about 90% of worlds and year 3 is quiet from turn 57; the one place a player saves is the community centre (closed in 25 of 40 passive worlds, never under the engaged player).

## Open

- Not a gate: thresholds wait for the owner and the M6 tuning pass (`TUNING_QUEUE.md` may list it).
- The street is read from the dress pass's inputs town-wide, not the drawn plots.
- Fix 7 (dead mechanisms) is not measured directly; the report shows approval moving without power moving, which is consistent with it.
