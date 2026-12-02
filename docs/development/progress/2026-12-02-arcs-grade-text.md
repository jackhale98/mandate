# Arcs graded again, and optional people named in arc text

**Date:** 2026-12-02
**Status:** done. The arcs graded at f30ce2f and `arcs_grade::UNVISITED` brought up to date (the command exits 0 on 16 seeds); the grade of every arc kept in STAGED_ARCS §16. Arc lines that avoided an optional cast member now name them when cast, with fallback words when not. Text and the grader's list only: no outcome, state or save change. The content hash moved, so the card fixtures were re-recorded.

Design: DEC-109 (arcs), DEC-054 (keys, not prose), DEC-053 (content), DEC-098; STAGED_ARCS §14, §16, correction 35.

## 1. The grade

`arcs grade --seeds 16` at f30ce2f (release build): 2 min 55 s. It ended in a coverage error: the fiscal hole's *hole*, *recovered*, *administered* and *endured*, the institution's *rota* and *volunteers*, and the team's *lodgers* and *folded* were unvisited and not listed. Three listed entries were visited (the budget round's *turn_hole*, the favour's *repaid*, the institution's *spared*). The streets were complete and needed no entry.

`UNVISITED` now (each with its reason in `arcs_grade.rs`): the budget round's *late*; the rival's *cooled*; the favour's *deferred*; the fiscal hole's *hole* and its three exits; the institution's *rota* and *volunteers*; the developer's *public_homes*; the newcomers' *eased*; the team's *lodgers* and *folded*; the buyer's *elsewhere*. The command exits 0, and its outcomes match the release run (only the state hashes moved, with the content hash).

The grader now reports `coverage.listed_but_visited` (and a line in `--text`): a listed stage or exit some stand-in visited, so the list can be kept true. It is reported, not enforced. A test checks every entry names a real stage of its template (`every_listed_unvisited_stage_is_a_stage_of_its_template`).

Findings (none of them fixed here: arc mechanics, housing and elections are out of scope):

- **Fewer worlds raise some matters at home.** The team in 2 of 16 (5 on 2026-12-01), the institution 2, the fiscal hole 2, the developer 2, and the zoning fight and the buyer in none. The zoning fight's stages were visited at term pacing and the buyer was raised in seed 10 on 2026-12-01. Every `raise` is unchanged: the worlds moved under housing by neighbourhood and audit fixes 4 and 7. The zoning fight's raise is housing as the home's top worry within 14 months, and in no world of 16 does that happen now. The cause was not traced. The new unvisited stages and exits all follow from this: each is reachable, just not in the two worlds that raise its arc.
- **The favour's *deferred*: a stand-in limit, not a content one.** The engaged stand-in now reaches *burned* (seed 13). It never reaches *deferred*, and nor does the contrarian. To reach *deferred*, a player asks the creditor to wait and then pays in no other coin before the clock runs out. Both stand-ins take every lever. Where the creditor would wait because they think well of the player (opinion 20), the stand-in has also accepted the creditor's ask for a word in public (offered from opinion 0). Keeping that ask repays the debt, and *repaid* is read before *deferred*. The creditor's other reasons to wait (trust 0.6, a kept promise remembered) with an opinion under 0 gave *deferred* in no world. A player can reach it; no stand-in style asks for time and declines the rest.
- **Still unreachable by any stand-in:** the rival's *cooled* (a race the world calls off; none does) and the budget round's *late* (the deal turn came in 2 worlds; the heat peaked at 0.53 of the 0.6 it needs).

## 2. Optional people in arc text

The problem: an optional role may be unbound, so the lines left the person out ("Ask them…", "the paper", "the clinic", or no mention where the stage turns on them). Each now names the person inside a select on `$<role>_cast`, with its own words for nobody. A talk's label names the person when the talk is with them, because the beat is offered only when they are cast. Fallbacks are written to stay true when the player holds the post the role would have taken (an optional post role is unbound then). Before and after are in the builder's report.

Lines changed (all in `content/base/locale/en/arcs.ftl`): `arc-flood-counting`, `arc-rival-showdown`, `talk-arc-rival-who`, `arc-favour-reminder`, `talk-arc-favour-after`, `talk-arc-favour-cover`, `arc-zoning-chamber`, `arc-institution-list`, `talk-arc-institution-line`, `arc-developer-application`, `arc-developer-committee`, `arc-developer-vote`, `arc-newcomers-waits`, `arc-newcomers-squeeze`, `arc-newcomers-soured`, `talk-arc-newcomers-line`, `arc-water-report`, `talk-arc-water-floor`, `skip-item-arc-missing-dig`, `arc-sinkhole-street`, `talk-arc-team-line`, `arc-streets-handed`, `talk-arc-streets-line`, `talk-arc-streets-answer`. Also `heard-streets-petition`, which named `$organiser`, a role its overheard conditions never supply (the doctor's one `fluent-args` error in arcs). It now says "the petition". Section headers name each arc's optional roles.

Not changed (outside this task's files): `talk-arc-rival-backer` ("Ask them to speak for you at the debate") and the rival's other preparation lines are in `exchange.ftl`; the fiscal hole's text is in `fiscal.ftl` and names its optional proposer only in a talk with them.

## Checks

| Check | Result |
|---|---|
| `arcs grade --seeds 16` | exit 0; no coverage failure; `listed_but_visited` empty for every arc |
| `content validate` | ok, 5 warnings (the same 5 as before) |
| `content doctor --seeds 0` | no `arc-role-uncast`, no `arc-names-office`; the same report as before but one error fewer (`heard-streets-petition`) |
| Every changed line rendered with the English bundle, cast and not cast | no gap, no bare argument, the name only when cast (a scratch vitest, not kept) |
| `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm` | card fixtures re-recorded (the content hash) |
| `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo test -p mandate-cli -p mandate-content --all-features -p mandate-wasm` | ok (mandate-cli 62 unit tests, one new) |
| `cd web && npm test` | 611 passed, 7 skipped |
