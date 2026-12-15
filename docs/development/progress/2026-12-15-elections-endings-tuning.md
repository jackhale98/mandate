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

RESULTS_TABLE

## Not passed by tuning: `knowledge_matters`

KNOWLEDGE_TEXT

## Gates

GATES_TEXT

## Pins

PINS_TEXT
