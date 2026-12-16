# Asking around passes on gossip sometimes

**Date:** 2026-12-16
**Area:** talk, secrets; DEC-091 as amended by the owner on 2026-12-16 (decision 5: "gossip pays sometimes")

## Parameter and change

Why "Nothing worth repeating" came back: that line is `talk-secret-told-nothing`, the answer to "Ask what they've heard" (`choice.secrets.ask`), not to passing gossip on. It succeeded only when the person asked knew a live secret: cast in its roles or working in its occupations. Live secrets in the player's town are few, so almost every ask found nothing. The cause was the knowledge the ask needed, not the odds or a gate.

New `secrets.tell.gossip` (`content/base/secrets.jsonc`, [0, 1], 0 by default): someone with no secret to tell passes on gossip, with this chance, about a person in their town they know at least by name and who has some (`gossip_truth`). The draw and the pick are keyed (speaker, week) on the dialogue stream. The fact is the speaker's belief, which can be wrong. The player gets a second-hand claim with its source (`Source::Talk`), hears of whoever it names (as any talk line's names), the outcome `outcome-secret-gossip` and the reply `talk-secret-told-gossip`. **0 → 0.3.** The ask's cost (its slot) is unchanged. Asking the same person again the same week tells nothing new. Guard K4 holds: the claim is a belief, and nothing reads it to decide an outcome.

## Evidence

`crates/mandate-wasm/tests/ask_around.rs`: 24 seeds, turns 0, 3 and 6, the first six people the People list offers, each asked once in a fork (432 asks).

| `gossip` | something turned up | of which secrets / gossip |
|---|---|---|
| 0 (before) | 5 / 432 (1.2%) | 5 / 0 |
| **0.3** | **134 / 432 (31.0%)** | 5 / 129 |
| 0.35 | 37.0% | |

The test asserts a share in [0.25, 0.42], that every ask paid its cost, and that every gossip success left a claim in the ledger.

## Effect

About a third of asks now turn something up, mostly hearsay about someone the speaker knows, worth checking before it is used. Repeating it (the pass-on hook, `talk_params.fallible`) is unchanged.
