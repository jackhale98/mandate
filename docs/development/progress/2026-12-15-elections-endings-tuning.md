# Elections and endings: the player's decisions decide them

**Date:** 2026-12-15
**Status:** done (tuning; one mechanism gap closed, one view of the record corrected). Owner, 2026-12-15: decision tuning before a full-career playtest; 2026-12-09: "the player must feel they change the world, and runs should feel different".

Built on fc2a96e (the absent vote merged). Release builds. Save format unchanged (v64): the change is content and the vote's arithmetic, not state. Outcomes moved on purpose.

## What was measured first

Bots, sweeps and the arc grader had not been re-run since the absent vote. `bots --seeds 16` on fc2a96e:

- `idle_cap` **fails**: the idle player keeps the seat in 4 of 16 (0.25).
- Every busy style wins 15 of 16 (0.938) by a median margin of about 50 points: the first race is a landslide for anyone who works, so a better way of playing cannot win more often (`skill_gap` on wins +0.00).
- `knowledge_matters` +0.6 points (bar 3.0), `skill_gap` on share +1.3 (bar 3.0), `ladder_learned` +0.77 (bar 1.0).

New probes (reported in `bots`, never enforced) showed why:

- **The record.** A twin fork a week before the vote (`record_twins`: same world, same campaign, the player's record set to 0.9 or 0.1): the strong record keeps the seat in 15 of 16, the poor one in 10 of 16. A thin record is punished (`record_penalty`), but a record above the baseline was worth nothing (`record_bonus` 0), and the factor shown as "Your record in office" never included the player's own record: an incumbent's record sat in the valence term. That is the playtest's "−11 beside a meter at 100".
- **The challenger.** The strongest opponent's valence in the player's seat race: 0.532 where the player came to the campaign on a thin record, 0.545 on a sound one. Audit fix 4's credible challenger reads only an office's governing party; a seat's challengers were drawn the same whatever the sitting member had done.
- **Scenes.** `lab impact-report` gained twin styles (`engaged` against `engaged/absent`, the same stand-in leaving every scene to an empty chair) and a per-world list of terms. 48 small worlds, a term each: in the 38 where a scene was played before the vote, the player's margin moved +3.3 points (mean) and the race went the other way in 2 (`exchange_params.world.approve` 0.08: a won debate moved its room's approval by under a point).
- **Knowledge.** The omniscient `mixed` plays the same verbs as the blind one (per career: town halls 18.6 / 18.4, canvasses 7.0 / 6.8, asks for support 5.9 / 5.6, lobbying 35.9 / 35.3). See "Not passed by tuning".

## What changed

| Parameter | Before | After | Why |
|---|---|---|---|
| `politics.vote.challenger.seat_record_scale` (new) | — (0) | 4.0 | A seat's sitting member who stands on a thin record of their own (`record_baseline` − record) draws, from each other party, a former officeholder with chance 0.6 + 0.4 × w and a recruit `quality` × w of the way to full oratory and integrity, as an office's weak governing party does |
| `politics.vote.challenger_awareness` | 0.12 | 0.25 | a challenger is a name the ward has heard, so the race is about who they are and not only about the incumbent's name |
| `politics.vote.record_bonus` | 0.0 | 0.5 | a record above the baseline wins votes with those who know the incumbent |
| `talk_params.support.endorse_approval` | 0.02 | 0.03 | people who know the player speaking up for them (DEC-091 principle 2: relationships stand in for legwork); 0.05–0.06 made `explorer_coalition` the best style in 15 of 16 worlds, so not further |
| `exchange_params.world.approve` | 0.08 | 0.5 | a scene's change in a room's lean reaches its neighbourhoods' approval at half (1.0 moved a race's margin 22 points for one scene; 0.5 about 11–17) |

Code (each where a mechanism did not reach the vote):

- `politics::elections::open_campaign`: the seat challenger above (`seat_record_scale` 0 is the old behaviour exactly; no draw added or moved, DEC-041).
- `politics::elections::RaceCtx::utilities`: an incumbent's own record (`record_bonus`) is counted in the record term, not valence. The utility is the same sum; only election night's decomposition moves, so "Your record in office" now carries the player's own record beside the record of those in charge.
- Measures only: `bots` reports a `probe` per strategy (record at the campaign and on the day, laws enacted, the best rival's valence, margin), `challenger`, `record_twins` and `omniscient_mixed`; `lab impact-report` takes a styled stand-in (`engaged/absent`) and lists `terms` per world with the scenes played and left.

Tried and not kept: `challenger_awareness` 0.4 (the idle player wins more, 3 of 16: a known but disliked challenger is worse than an unknown one); `politics.campaign.awareness_per_ad` 0.08 (no effect on any gate); `politics.campaign.npc_contacts_per_week` 3.0 (it reaches only towns the player is not in).

## After

`bots`, base content (fc2a96e's numbers) against this pass, at 16 and 32 seeds:

| Measure | 16: before | 16: after | 32: before | 32: after |
|---|---|---|---|---|
| `idle_cap` (idle wins, ≤ 0.15) | 0.25 ✗ | **0.125** ✓ | 0.156 ✗ | **0.125** ✓ |
| `mixed` wins / share | 0.938 / 0.736 | 0.875 / 0.785 | 0.875 / 0.660 | 0.812 / 0.711 |
| `knowledge_matters` (omniscient less blind `mixed`, ≥ 3.0 points) | +0.6 ✗ | +1.1 ✗ | +1.0 ✗ | +1.0 ✗ |
| `skill_gap` share / wins | +1.3 / +0.00 ✗ | +4.0 / +0.125 ✓ | +2.4 / −0.03 ✗ | +5.0 / +0.06 ✗ |
| `ladder_learned` (explorer less mixed, ≥ 0.01) | 0.0077 ✗ | 0.0117 ✓ | 0.0146 ✓ | 0.00998 ✗ |
| `good_styles_vary` a / b / c | ✓ ✗ ✓ | ✗ ✓ ✓ | ✓ ✓ ✓ | ✗ ✗ ✗ |
| `corrupt_not_dominant`, `proxy_not_optimal`, `effort_matters`, `exploring_alone_never_wins`, `ladder_rote` | ✓ | ✓ | ✓ | ✓ |
| The record: `record_twins` (`mixed` kept on 0.9 / 0.1) | 0.94 / 0.63 | 0.88 / 0.63 | 0.84 / 0.44 | 0.81 / 0.56 |
| The challenger: best rival's valence, thin / sound record | 0.532 / 0.545 | 0.685 / 0.643 | 0.573 / 0.577 | 0.644 / 0.616 |
| Real records and wins: idle (record 0.12 on the day) / busy styles (0.90–0.92) | 0.25 / 0.94 (every one) | 0.125 / 0.81–1.0 | 0.156 / 0.81–0.88 | 0.125 / 0.78–0.88 |

What a record does now: a thin one costs the seat (idle wins one race in eight) and draws a better opponent (+0.07 to +0.15 valence against a thin record; before, the same opponent whatever the record); a strong one is worth up to 0.275 utility with voters who know the incumbent, and election night shows it as "Your record in office". The twins understate it: they fork a week before the vote, after the challengers are drawn, so they hold the opponent fixed; and with endorsements and scenes worth more, the busy `mixed` player keeps more seats on a poor record too (0.44 → 0.56 at 32), so the twin gap narrows (0.41 → 0.25). Busy styles' margins grew (mixed +0.36 → +0.44 at 32): every busy record saturates near 0.92, so the record separates idle from busy play, not good from merely busy play (below).

Scenes (`lab impact-report --small 48 --medium 0`, one term, styles `engaged` and `engaged/absent`, the same stand-in with every scene left to an empty chair): 52 scenes in 38 worlds before, 33 after; the player's race goes the other way in 2 of 48 before and 4 after, and so does being in office at the term's end (the career's ending at a term: lost the seat or kept it); the mean signed margin in worlds with a scene +3.3 → +16.6 points. At `world.approve` 1.0: 5 of 24 and +21.9 (one scene deciding a race in five is too much for a single room).

## Not passed by tuning: `knowledge_matters`

Measured: omniscient `mixed` less blind `mixed` +0.6 → +1.1 points (16), +1.0 → +1.0 (32); the bar is +3.0. Every change above lifted both alike.

Why tuning cannot pass it: the blind `mixed` routine learns what it needs by its own legwork. It holds 18 town halls and 7 canvasses in a career, and each teaches it its ward's worries and leanings (DEC-091: the blind player learns by playing), so by the campaign it knows what the omniscient one knows. The omniscient player makes the same choices: per career town halls 18.4 / 18.4, canvasses 6.8 / 7.2, asks for support 5.6 / 5.9, lobbying 35.3 / 35.4. Where it does choose differently (which bill to sponsor, whose vote to lobby) it passes more laws (4.8 against 4.0), but laws reach the ballot through the record, and presence (town halls 0.06, lobbying 0.03, votes 0.04 a time) already holds every busy player's record near 0.92 of 1.0. Raising what knowledge-reading choices are worth at the ballot (endorsements 0.05–0.06, record_bonus 1.5) lifted blind and omniscient alike and made one style dominant.

What is missing (a mechanism, not a number): either a choice in the blind routine that reads something busy play does not teach (a colleague's goals, the broker's terms, the rival's plans) and that changes the ballot; or a record weighted by delivery (laws enacted and promises kept) more than presence. The second touches the party's standing (`thin_record`, `strong_record`), scenes' `thin_line` and the record meter, so it is a design decision, proposed for the owner, not made here. `skill_gap` and `ladder_learned` read the same gap and pass at 16 seeds, not at 32.

## Gates

`bots --seeds 16` and `--seeds 32` on this pass: `idle_cap` passes at both and is enforced again (dated note in `crates/mandate-cli/src/bots/gates.rs`); `ladder_learned`, `skill_gap` and `good_styles_vary_b` pass at 16 and fail at 32, so they stay reported, as `knowledge_matters` does. Every enforced gate (`idle_cap`, `effort_matters`, `exploring_alone_never_wins`, `ladder_rote`, `corrupt_not_dominant`, `proxy_not_optimal`) passes at 16 and 32; `bots --seeds 16` exits 0 on the committed content and `sweep --seeds 8 --years 20` passes. Not run: `bots --seeds 32 --omniscient` (nightly); `idle_cap` reads the idle player, who uses no knowledge, so the lab switch should not move it.

## Pins

`scripts/repin.sh` re-recorded what summarises a world: the spine proof's eight games (with arcs and without), the state-shape fingerprint (ace14f9a97c8ab46 → 7fd3f787a2aa2459; no struct changed, the version stays 64), the town geography pin (fb9d4123 → 9d5590bf, native and web), the v18 and asks fixtures, and 13 seeds in `tests/seeds.json`. Two requirements had no seed within the 64 the refresh tries after the cached one and were hunted further: `layoffs_recovered_or_retrained` 16 → 117, `works_opened_at_home_early` 364 → 464. The others moved within the window: `absent_from_a_vote_early` 1 → 2, `act_skip_spans_two_turns` 23 → 25, `crisis_arc_ends_early` 16 → 24, `draft_paper_with_five_people` 244 → 270, `favour_called_on_a_bill_taken_up` 49 → 57, `grants_law_mark_at_home_early` 103 → 138, `homes_law_mark_at_home_early` 116 → 158, `law_mark_at_home_early` 35 → 38, `layoffs_lean_or_retrained` 11 → 15, `promises_reachable_by_skipping` 23 → 28, `works_table_opens_idle` 89 → 120.


Tests that read a world and moved with it (each with a dated comment): `second_hand_knowledge_gives_the_line_with_its_risk_shown` seeds 1, 3 → 4, 5; `arcs_batch1` institution 5 → 1, developer 26 → 2; `arcs_batch2` buyer 114 → 198; `arcs_batch5` branch 5 → 1; `arc_pacing` developer 9 → 7; the whip tests 37 → 32; `a_new_top_worry_is_news` 41 → 42; `plant_review`'s quiet plant from seed 3 (seeds 1 and 2's plants change capacity on short time); `arcs_negotiation` reads the creditor from the arc's cast (seed 1's player now owes another member first). `exchange_params.world.approve`'s code default follows the pack (0.5; `crates/mandate-content/tests/exchange.rs` pins the pack to the defaults). The web view fixtures (`MANDATE_WRITE_FIXTURES=1`: card, draft, exchange, pocket) were written again. Web typecheck, lint and unit tests pass on a fresh WASM build; the e2e specs whose seeds moved (asks, law-marks, plant-opening, absent-vote, draft, crisis-arcs, negotiation-hearing) pass, desktop and phone.

`docs/design/EXCHANGE_SCENES.md` §5.6 still lists `approve` 0.08 among its placeholders: outside this task's files, for the lead.