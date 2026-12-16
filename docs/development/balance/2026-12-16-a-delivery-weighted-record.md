# A delivery-weighted record

**Date:** 2026-12-16
**Area:** the record of work (`career.delivery`, `career.record_gain`; `policy::delivery`, `policy::need::Need::fit`, `politics::add_presence`). Owner decision 3 of 2026-12-16 (`M6_CHECKLIST.md`, "Owner decisions of 2026-12-16"; `knowledge_matters` option A).

## Parameter and change

The record of work now counts what the player's laws deliver, not only how busy the player is.

- **Delivery.** Each month, each law the player sponsored that is in effect, and was enacted on or after the day play began (`policy::delivery::play_began`: the world's start plus its burn-in years), adds `per_month` × running × fit to their record. Laws from the history the player inherits add nothing, as before this change.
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

The before column is the same build with delivery off: `--set career.delivery.per_month=0 --set career.delivery.presence_ceiling=1`. Both run on the base pack, release build, on the same seeds, on `claude/bold-brown-shyeug` at dbeb356 (the rumour correction and owner decisions 1, 2 and 5) merged with this work.

**Need-suited laws against laws passed regardless of need.** The command was `mandate-cli bots --seeds 16 --detail mixed_need --detail mixed_any --detail mixed`. `mixed_need` and `mixed_any` are the blind `mixed` routine with one change: the first bill each drafts is the policy whose fit is highest in the player's town (`mixed_need`), or one picked by a keyed hash of the seed (`mixed_any`). "With laws" means the worlds where the player had a law of their own in force (15 of 16 after, either way).

| Routine | Delivery a month, with laws (record points) | Fit of their laws | Record on election day, with laws | Wins | Mean share |
|---|---|---|---|---|---|
| `mixed_need` | 0 → **1.66** | 0.391 → 0.359 | 0.916 → 0.848 | 0.875 → 0.812 | 0.718 → 0.705 |
| `mixed_any` | 0 → **1.46** | 0.376 → 0.364 | 0.916 → 0.834 | 0.875 → 0.750 | 0.708 → 0.681 |
| `mixed` (omniscient picks) | 0 → 2.45 | 0.414 → 0.387 | 0.910 → 0.850 | 0.875 → 0.875 | 0.751 → 0.735 |

Need-suited laws add 14% more record a month than laws passed regardless of need (1.66 against 1.46 points). Need-suited play now ends with a better record on election day (0.848 against 0.834), wins more (0.812 against 0.750), and takes a larger share (0.705 against 0.681); before, the two were level on record and wins. World by world, delivery is ahead in 4, behind in 3 and level in 9: both routines often draft the same first bill.

**The gate ladder.** The command was `mandate-cli bots --seeds 16`, then `--seeds 32`.

| Gate | Enforced | 16 seeds, before → after | 32 seeds, before → after |
|---|---|---|---|
| `idle_cap` (≤ 0.15) | yes | 0.0 → 0.0 | 0.0 → 0.0 |
| `effort_matters` (best wins) | yes | 0.938 → 0.938 | 0.906 → 0.750 |
| `exploring_alone_never_wins` | yes | 0.0 → 0.0 (rote median 0.75 → 0.69) | 0.0 → 0.0 (0.63 → 0.53) |
| `ladder_rote` (mixed share, wins) | yes | 0.751 → 0.735, 0.875 → 0.875 | 0.691 → 0.647, 0.844 → 0.750 |
| `ladder_learned` (explorer − mixed ≥ 0.01) | no | +0.011 → −0.001 (fails) | +0.011 → −0.010 (fails) |
| `knowledge_matters` (omniscient − mixed ≥ 0.03) | no | +0.016 → **+0.013** | +0.013 → **+0.009** |
| `skill_gap` | no | shares 0.048 → 0.059 | 0.063 → 0.050 |
| `corrupt_not_dominant` | yes | −0.125 → −0.188 | −0.094 → −0.063 |
| `proxy_not_optimal` | yes | 0.430 / 0.764 → 0.422 / 0.735 | 0.366 / 0.704 → 0.342 / 0.642 |
| `secrets_not_decisive` | no | −0.021 → −0.017 | −0.014 → −0.014 |

Every enforced gate passes.

The record on election day falls for every busy style, because presence no longer carries it (32 seeds):

- mixed 0.914 → 0.869;
- legislator 0.913 → 0.564;
- explorer 0.889 → 0.661.

Busy styles' shares fall about 4 to 6 points at 32 seeds (mixed 0.691 → 0.647, explorer 0.701 → 0.637). The idle player's record is unchanged (0.116 → 0.117); its share falls (0.262 → 0.237).

**An earlier version credited laws from before play.** On the base before the merge, it took idle wins 0.125 → 0.1875 (16 seeds) and 0.125 → 0.219 (32), failing `idle_cap`. An idle player inherits laws of their own from the burn-in history: with delivery alone, idle wins went to 0.1875 at 32 seeds for 0.025 of record. Counting only laws enacted in play removes that. Two other variants were tried there and did worse on each measure: delivery for every sponsor, NPCs too; and the ceiling for the player only.

## Effect

- **Knowing the town pays in the record, in kind.** Laws aimed at the most pressing worry add more record a month than laws passed regardless of need, and need-suited play wins more. Presence alone stops at 0.6: a record above it is earned by delivery or by kept word. The Today pocket lists each law of the player's from play with what it adds a month, how well it answered the town's need and how far it runs (`PocketView.record_laws`). The night's recap names the delivery among the record's reasons.
- **`knowledge_matters` does not move toward its bar** (+1.6 → +1.3 points at 16 seeds, +1.3 → +0.9 at 32; the bar is +3.0). Three things hold it back:
  - Fit is compressed. The best law a town can pass reaches about 0.4 to 0.5. Its most pressing worries (upkeep, taxes, trust, development, newcomers) are often ones no standard policy answers, so they sit at the top of the scale and no law reaches them.
  - Kept asks and promises are uncapped, and they fill the record on election day either way.
  - The record is one part of the vote.
- **Busy styles lose 4 to 6 points of share at 32 seeds**, and the best win rate falls 0.906 → 0.750. Every enforced gate still passes.
- **Proposed for the tuning pass:**
  - measure fit against the worries some policy or family answers, not every worry;
  - consider a ceiling on kept word;
  - decide whether NPC officeholders keep the presence ceiling (the owner is asked separately);
  - look at the busy styles' lost share against DEC-076's targets.
