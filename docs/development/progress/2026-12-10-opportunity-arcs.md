# Opportunity arcs, a new top worry, a second fiscal fall

**Date:** 2026-12-10
**Status:** done. Three M6_CHECKLIST (b) items. Content (four arcs, one fiscal parameter), engine (the ladder, the talk record), save v63, tests. Outcomes moved on purpose (pins and fixtures re-recorded). Nothing tuned (rule 11).

Design: DEC-109 (amended 2026-12-09: the director's power 3), DEC-115 (amended 2026-12-09: a second fall is news), DEC-033, DEC-041, DEC-053, DEC-054, DEC-098; `docs/design/UI.md` (the street's markers: "A new top worry is news").

## What was built

- **Opportunity arcs.** The developer, the buyer, the team and the institution are `"opportunity": true` (`content/base/arcs/{developer,buyer,team,institution}.jsonc`). Their `raise` is unchanged. While it holds at a focus jurisdiction the weekly step never raises them: each waits in `ArcsState::waiting` (`ArcWait::ROOM`), and the quiet rule (`director.quiet_arc_turns`, 3) brings the best waiting story to a place that has had no story that long, logged `arc_opportunity` (`arcs::step::quiet`, built with the streets on 2026-12-02). An opening the player chooses is still raised on its first day (`Effect::OpenArc`), so the draft and the audition are unchanged. No engine code was needed: the mechanism was built with the streets.
- **A new top worry is news.** The talk record (`TalkState::told`, the "ledger" of the news marker) keeps the worry named for each worry subject a topic told (`Told::worries`: the town's or a neighborhood's felt top worry when asked, `talk::worry_named`, the one the conversation names). `talk::news_on`, which `has_news` reads, now also marks someone who could tell a town's or neighborhood's worries when the worry on top there is not the one the player last heard named for it, from anyone (the latest record that named one), at whatever level the player holds. Asking anyone who names it clears it for everyone. Never before the player has heard a worry named there, and never for someone not yet asked the topic (unchanged).
- **A second fiscal fall is news.** `Strain::better` (finance): while a treasury stands at a better step than its worst since it was last Sound (`strain.peak`), the day it first did and the worst step it has stood on since. Held `economy.fiscal.recover_days` (365, a placeholder; 0: never), `peak` is set back to that step, so a fresh slide is announced step by step again (`finance::ladder::settle_peak`). Moving within one step announces nothing new; Sound clears it at once, as before.
- **Save v63** (`worries_named`, nothing to carry; v61 and v62 are parallel branches' and carry nothing here either): `Told::worries` and `Strain::better`, both absent while none. A record from before loading names no worry, so the first new top worry after loading is not news until a worry is heard named again.
- **The grader's unvisited list** (`mandate-cli` `arcs_grade::UNVISITED`): the developer's `committee`, `vote`, `approved`, `turned_down`, `withdrawn` and the team's `folded`, dated, with the reach figures below (the stand-ins visited them all while the stories were matters).

## Reach: how often each reaches play (16 worlds)

Before = 3d1100f; after = this branch. A control on this branch's build with the four flags removed gives the "before" figures exactly, so the ladder and talk changes move none of them.

`arcs grade --seeds 16 --arc <arc>` (idle play, raised at the player's home within 14 months):

| Arc | Before | After | Worlds where it waited and never arrived |
|---|---|---|---|
| developer | 5 (seeds 2, 4, 8, 9, 14) | 1 (seed 4) | 2, 8, 9, 14 (`held_back`) |
| buyer | 1 (seed 14) | 1 | – |
| team | 3 (seeds 3, 10, 11) | 2 (seeds 3, 11) | 10 |
| institution | 2 (seeds 6, 16) | 0 | 6, 16 |

The reach probe (`mandate-worldgen/tests/arc_reach.rs`, idle, a term of 104 turns, 16 worlds): worlds where it reached play within 14 months / in the term, and runs in the term.

| Arc | `raise` held (14 m / term) | Before: worlds (14 m / term), runs | After: worlds, runs | After: turns waiting (`Held::Waiting`) |
|---|---|---|---|---|
| developer | 5 / 9 | 5 / 9, 9 | 1 / 2, 2 | 110 |
| buyer | 1 / 1 | 1 / 1, 2 | 1 / 1, 1 | 37 |
| team | 3 / 7 | 3 / 7, 7 | 2 / 4, 4 | 78 |
| institution | 2 / 2 | 2 / 2, 2 | 0 / 1, 1 | 29 |

Before, seven of the twenty runs were raised on the first turn of play (the `raise` held at the start); now none arrives before turn 3, and an idle player's home is seldom quiet for three turns: the budget round and the rival are stories, the favour's reminder lasts up to 400 days, and a passive player's matters run to their slow exits. With `director.quiet_arc_turns` at 2 or 1 (measured with a content copy, not shipped), the grader finds the team in 3 and the institution in 2 again, the developer still in 1.

The term probe (`term_pacing`, 12 worlds, the engaged stand-in, each on its draft's best opening; the drafts did not move), the same build with the four as matters, then as opportunities:

| | matters | opportunities |
|---|---|---|
| stories a term (mean) | 20.2 | 19.8 |
| turns with no story at home | 6.6% | 7.6% |
| longest gap, mean (max) | 3.0 (8) | 3.6 (8) |
| turns 48–66 with no story, a world | 2.4 | 2.1 |
| worlds with any there | 8 of 12 | 9 of 12 |
| `arc_opportunity` (an opportunity brought to a quiet home) | 14 | 26 |
| `arc_quiet` | 17 | 17 |

As opportunities they now fill quiet stretches (26 arrivals, 14 with the streets alone), and busy towns no longer take them on top of what they run; but fewer reach play at all, and the home is a little emptier over a term. How often an opportunity should arrive (the quiet turns, whether a standing arc or a story resting `aside` keeps a home from being quiet, each `raise`) is the tuning pass's, as DEC-109's amendment says. Nothing tuned.

## The news marker

`crates/mandate-wasm/tests/markers.rs` `a_new_top_worry_is_news` (seed 41, the party office): someone who names a worry, once asked, has nothing new; with another worry on top since the player last heard it named they carry `News::Topic` (and `has_news`), though the player knows the subject at the level they would tell it; heard named since from someone else, none; asked again, none. `news_is_rare` (`MARKERS_PRINT=1`, 8 worlds) still holds every share at or under 25%: passive 0% / 14.5% / 7.3% at turns 0 / 5 / 20, a player who talks 0% / 25.0% / 12.5%, the party office at turn 0 0 of 36; topic news 0 in these runs (the talking player asks the same people each turn, so each hears the worry named as it changes); the rest are arcs, asks and leads.

## Tests

- `mandate-sim` `finance::ladder` tests: `a_second_fall_after_a_year_at_a_better_step_is_news` (the hole, a year and more at borrowing, the hole again: announced again; with `recover_days` 0: not, as before), `a_short_recovery_or_moving_within_a_step_is_not_news`, `the_worst_step_of_the_recovery_is_kept_and_sound_clears_all`.
- `mandate-sim` `talk::state`: `Told` round-trips with `worries`; absent while empty.
- `mandate-wasm` `markers.rs`: `a_new_top_worry_is_news`.
- The arc tests that wait for one of the four to be raised by itself (`arcs_batch1`–`3`, `pitch.rs`, with the story alone in the pack) pass unchanged: alone, a home is quiet from the third turn.
- `arc_pacing.rs`: the developer's front page re-picked 20 → 21 (the first seed whose draft offers it now; the audition's forks moved).

## Checks

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo test`, crate by crate: content (`--features fs`), sim, save, protocol, worldgen, wasm, cli | pass |
| `content validate`, `seeds check` | ok (5 warnings, as before); 50 requirements fresh |
| `determinism --seed 2026 --turns 80` | one hash `c4e82997…`, twice and through save and load |
| `scripts/repin.sh --allow-dirty` | the spine proof's 16 pins (`PINS`, `BEFORE_ARCS`) moved, ±0 to 79 events a game; the v18 fixture, the asks fixture, the shape fingerprint (v60 → v63); `tests/seeds.json` (`favour_called_on_a_bill_taken_up` 38 → 39) |
| `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm` | the career card, exchange and pocket fixtures (the content hash) |
| web: typecheck, lint, vitest (723 passed, 3 skipped), build | pass |
| Playwright `markers.spec`, desktop and phone | 4 passed |
| WASM (web, `scripts/build-wasm.sh`) | 8,418,720 → 8,426,219 bytes (+7,499; budget 9,961,472) |
| `arcs grade --seeds 16` on the four | developer and team: the coverage failure the reach drop caused is listed (`UNVISITED`); the institution's `spared` was unvisited and unlisted at 3d1100f already (it raises in 0 worlds now, so nothing is enforced) |

## Not done

- STAGED_ARCS §8 items 3, 4, 10 and 12 and correction 37 still say "not an opportunity arc yet" (outside this brief): the lead's docs pass.
- Screenshots: nothing shows differently (the "!" is the same marker; only when it shows changed), so none were taken.
