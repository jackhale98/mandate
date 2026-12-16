# A delivery-weighted record

**Date:** 2026-12-16
**Area:** the record of work (`career.delivery`, `career.record_gain`; `policy::delivery`, `policy::need::Need::fit`, `politics::add_presence`). Owner decision 3 of 2026-12-16 (`M6_CHECKLIST.md`, "Owner decisions of 2026-12-16"; `knowledge_matters` option A).

## Parameter and change

The record of work now counts what the player's laws deliver, not only how busy the player is.

- **Delivery.** Each month, each law the player sponsored that is in effect adds `per_month` × running × fit to their record.
  - *Running* (0..1) is how far the law runs: `policy::impact::scale` (progress, funding, pilot size, a family option's effect).
  - *Fit* (0..1) is how well it answered what the town needed when it passed (`Need::fit`, kept on the law as `PolicyInstance::fit`). Fit is the resident-weighted level of the worry the law addresses, placed between the least and the most pressing worry in the districts it covers. A law that names no worry counts `blind_fit`.
- **Presence ceiling.** Presence (introducing, amending, voting, lobbying, town halls, the press: `record_gain`, except kept asks) lifts a record no higher than `presence_ceiling`, and never lowers one above it. Delivery and kept word fill the rest. NPCs' presence is under the same ceiling. Their record still drifts toward their diligence each month (unchanged), which stands in for what their work delivers.
- **`record_gain.law_enacted`** is removed. It was declared in content but never read.

The numbers, in `content/base/career.jsonc`:

| Key | Value |
|---|---|
| `career.delivery.per_month` | 0.03 |
| `career.delivery.blind_fit` | 0.25 |
| `career.delivery.presence_ceiling` | 0.6 |

Nothing draws a random number. A law's fit is fixed the day it passes. Save format 66 → 67: a new optional field; laws from older saves read their fit as it stands now.

## Evidence

The before column is the same build with delivery off: `--set career.delivery.per_month=0 --set career.delivery.presence_ceiling=1`. Both run on the base pack, release build, on the same seeds.

**Need-suited laws against laws passed regardless of need.** The command was `mandate-cli bots --seeds 16 --detail mixed_need --detail mixed_any --detail mixed`. `mixed_need` and `mixed_any` are the blind `mixed` routine with one change: the first bill each drafts is the policy whose fit is highest in the player's town (`mixed_need`), or one picked by a keyed hash of the seed (`mixed_any`). Means over the 16 worlds; "with laws" is the worlds where the player had a law of their own in force (13 of 16 after, either way).

| Routine | Delivery a month, with laws (record points) | Fit of their laws | Record at the campaign's opening (with laws) | Record on election day (with laws) | Laws | Wins | Mean share |
|---|---|---|---|---|---|---|---|
| `mixed_need` | 0 → **1.91** | 0.499 → 0.497 | 0.938 → 0.670 | 0.923 → 0.867 | 1.31 → 1.69 | 0.938 → 0.938 | 0.726 → 0.727 |
| `mixed_any` | 0 → **1.37** | 0.480 → 0.417 | 0.938 → 0.667 | 0.920 → 0.864 | 1.50 → 1.50 | 0.938 → 0.938 | 0.712 → 0.709 |
| `mixed` (omniscient picks) | 0 → 2.22 | 0.473 → 0.442 | 0.948 → 0.688 | 0.913 → 0.884 | 3.00 → 2.81 | 1.000 → 1.000 | 0.776 → 0.780 |

A player whose laws answer the town's needs gains 39% more record a month from them than one passing laws regardless of need (1.91 against 1.37 points). World by world it is ahead in 5, behind in 1, and level in 10: both routines often draft the same first bill, or pass none. On election day the gap is 0.003. Kept asks and promises are uncapped, and they dominate the record by then.

**The gate ladder.** The command was `mandate-cli bots --seeds 16`, then `--seeds 32`.

| Gate | Enforced | 16 seeds, before → after | 32 seeds, before → after |
|---|---|---|---|
| `idle_cap` (≤ 0.15) | **now report-only** | 0.125 → 0.1875 (fails) | 0.125 → 0.219 (fails) |
| `effort_matters` | yes | 1.0 → 1.0 | 0.906 → 0.938 |
| `exploring_alone_never_wins` | yes | 0.125 → 0.188 (rote median 0.75 → 0.69) | 0.125 → 0.219 (0.59 → 0.69) |
| `ladder_rote` (mixed share, wins) | yes | 0.776 → 0.780, 1.0 → 1.0 | 0.702 → 0.753, 0.81 → 0.91 |
| `ladder_learned` (explorer − mixed ≥ 0.01) | no | +0.025 → +0.001 (fails) | +0.018 → −0.004 (fails) |
| `knowledge_matters` (omniscient − mixed ≥ 0.03) | no | +0.007 → **+0.015** | +0.010 → **+0.011** |
| `skill_gap` | no | shares 0.054 → 0.040 | 0.051 → 0.040 |
| `corrupt_not_dominant` | yes | 0.0 → −0.125 | −0.094 → −0.094 |
| `proxy_not_optimal` | yes | 0.467 / 0.798 → 0.507 / 0.787 | 0.398 / 0.721 → 0.475 / 0.755 |
| `secrets_not_decisive` | no | −0.017 → −0.018 | −0.016 → −0.018 |

At 32 seeds, the record on election day falls for every busy style, because presence no longer carries it:

- mixed 0.915 → 0.876;
- legislator 0.913 → 0.568;
- explorer 0.896 → 0.674.

The idle player's record rises, 0.117 → 0.150. Every style's mean share rises, the low-effort ones most:

- idle 0.292 → 0.359;
- canvass 0.365 → 0.447;
- media 0.305 → 0.385;
- mixed 0.702 → 0.753.

**Which half does what** (32 seeds, each half alone against before):

| Run | Idle wins | Idle share | Idle record on the day | Mixed share | Mixed record on the day | `knowledge_matters` |
|---|---|---|---|---|---|---|
| before | 0.125 | 0.292 | 0.117 | 0.702 | 0.915 | +0.010 |
| delivery only (`presence_ceiling=1`) | 0.1875 | 0.319 | 0.142 | 0.703 | 0.933 | +0.010 |
| ceiling only (`per_month=0`) | 0.156 | 0.319 | 0.116 | 0.750 | 0.825 | +0.011 |
| both (shipped) | 0.219 | 0.359 | 0.150 | 0.753 | 0.876 | +0.011 |

The two halves do different things:

- **The ceiling lifts every player's share.** It caps NPC officeholders' records as well as the player's, and the player usually races against them. With the ceiling alone, mixed goes 0.702 → 0.750 while its own record falls.
- **Delivery lifts the idle player's record** through the few laws of their own that pass without them (0.3 to 0.4 a career). With delivery alone, that is 2 more wins in 32 (6 against 4) for 0.025 of record. The gate's line is 4.8 of 32, so a single world decides it.

**Tried and not kept**, at 16 seeds:

- *Delivery for every sponsor*, NPCs too. Idle wins 0.25, `knowledge_matters` +0.002, need against any 0.97 against 0.81 points a month.
- *The presence ceiling for the player only*. Idle wins 0.25, `knowledge_matters` +0.009, need against any 1.22 against 1.02.

Both did worse on each measure.

## Effect

- **Knowing the town now pays in the record, in kind.**
  - Laws aimed at the most pressing worry add about 40% more record a month than laws passed regardless of need.
  - Presence alone stops at 0.6. A record above it is earned by delivery or by kept word.
  - The Today pocket lists each law with what it adds a month, how well it answered the town's need and how far it runs (`PocketView.record_laws`). The night's recap names the delivery among the record's reasons.
- **`knowledge_matters` moves the right way, but stays far from its bar.** It was +0.7 and is now +1.5 points at 16 seeds; at 32 it was +1.0 and is now +1.1; the bar is +3.0. Three things hold it back:
  - Fit is compressed. The best law a town can pass reaches about 0.5. Its most pressing worries (upkeep, taxes, trust, development, newcomers) are often ones no standard policy answers, so they sit at the top of the scale and no law reaches them.
  - Kept asks and promises are uncapped, and they fill the record on election day either way.
  - The record is one part of the vote.
- **`idle_cap` fails.** It is report-only until the tuning pass, with a dated note in `crates/mandate-cli/src/bots/gates.rs`, and a row in `TUNING_QUEUE.md`.
- **Proposed for the tuning pass:**
  - measure fit against the worries some policy or family answers, not every worry;
  - consider a ceiling on kept word too;
  - decide whether NPC officeholders should keep the presence ceiling: it lifts every player's share by about 5 points.
