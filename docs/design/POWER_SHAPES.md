# Power shapes: who runs a town, and how

**Status:** accepted (DEC-117, owner, 2026-12-09). Not built. Built together with fallible answers (`FALLIBLE_ANSWERS.md`, DEC-091 amended 2026-12-09): the task plan below merges with FA1–FA5.

Every town has one hidden power broker today, so every run asks "who really runs things?" and gets the same kind of answer. This note makes how power is held a property of the town, drawn from its character, so that finding out which kind of town it is becomes part of the run.

## 1. Today's seam

- **Who the broker is.** `characters::town::broker` (`mandate-sim/src/characters/town.rs`) scores organisation leaders with a stake in the defining industry or the live crisis (`influence + broker_stake × stake + standing`) and officeholders by seniority (an office counts double a seat), adds `standing_hold` for the broker in place, and keeps the best. It is recomputed monthly into `TownCharacter.broker`. `broker_of` gives a jurisdiction its leading town's broker (DEC-098).
- **What the broker does.** They lean on votes (`vote_pull` × influence × each member's `compliance`), back a candidate with money and contacts, oppose people they regard poorly, and spread rumours (`content/base/characters.jsonc`, `broker`). Standing moves with wins, losses, exposés and stands (DEC-096 §4).
- **What knowing them opens.** Lobby them, do them a favour, oppose them openly, expose them (`mandate-sim/src/actions/broker.rs`; NPC politicians take the same openings, DEC-030).
- **What the player learns.** `Subject::Broker { town }` on the ledger; the visible-power lines (`line.runs.visible.*`) name the executive's holder as the safe answer.

Everything below keeps these pieces and puts a shape in front of them.

## 2. The shapes

| Shape | Who holds the pull | What the player is looking for | What people get wrong | What changes in play |
|---|---|---|---|---|
| **Patron** (today) | one person, behind the scenes | a person | they name the visible power, their boss, or someone they resent (FALLIBLE_ANSWERS §3) | as today |
| **In the open** | the executive's holder or the governing group's leader | nothing hidden | little: the dull answer is true; the far-off still suspect a hidden hand | the openings reach the visible power; no exposé (nothing hidden to expose) |
| **Two camps** | two organisations' leaders (a business bloc against a union, a church or another body) | which camp, and its leader | each camp's people name their rival camp's leader as the one who runs things | each member leans to a camp (`compliance` per camp); favours with one camp cost with the other; the player picks a side or plays between them |
| **A family** | one surname across posts and organisations | the family, then its head | people name the relative they deal with, not the head | gossip carries more (FALLIBLE_ANSWERS' gossip subject reads kinship); favours to one relative reach the family |
| **The paper's owner** | the outlet's owner (a business leader tied to the main outlet) | who owns the paper | people name the editor | pull works through coverage (the outlet's lean and stories), not votes; the press openings matter more |
| **Nobody** | no one | — | people name someone anyway (the far-off most) | no broker openings; each vote is lobbied member by member; lobbying matters more and the whip counts are wider |

## 3. The registry (sketch)

A content block, `content/base/power_shapes.jsonc`, validated against a schema generated from the Rust type (DEC-053):

```jsonc
{
  "kind": "power_shapes",
  "items": [
    { "id": "shape.patron", "name_key": "shape-patron",
      "weight": 3.0,                                   // a draw weight among the shapes whose `when` holds
      "when": [],                                      // always possible
      "holders": { "type": "broker" } },               // today's scoring (§1)
    { "id": "shape.open", "name_key": "shape-open", "weight": 1.5,
      "when": [ { "type": "seat_share", "party": "executive", "min": 0.5 } ],
      "holders": { "type": "office", "power": "executive" } },
    { "id": "shape.camps", "name_key": "shape-camps", "weight": 1.5,
      "when": [ { "type": "organisations", "min": 2, "stake": "any" } ],
      "holders": { "type": "camps", "count": 2, "pick": "largest_stakes" } },
    { "id": "shape.family", "name_key": "shape-family", "weight": 1.0,
      "when": [ { "type": "kin_in_posts", "min": 2 } ],
      "holders": { "type": "family", "pick": "most_posts" } },
    { "id": "shape.paper", "name_key": "shape-paper", "weight": 0.75,
      "when": [ { "type": "outlet", "reach_min": 0.5 } ],
      "holders": { "type": "outlet_owner" } },
    { "id": "shape.nobody", "name_key": "shape-nobody", "weight": 1.0,
      "when": [ { "type": "seat_share", "party": "largest", "max": 0.4 } ],
      "holders": { "type": "none" } }
  ]
}
```

- The draw is keyed by the jurisdiction and its generation (DEC-041), made once when the town's character is first computed and redrawn only when its `when` stops holding (a patron exposed and fallen may leave nobody).
- Condition kinds are the one condition language's (DEC-098); `kin_in_posts` and the shape's own holder kinds are the new pieces.
- The shape is stored on the town's character beside `broker` (a save bump by default: the existing broker becomes `shape.patron`).
- Weights, thresholds and how often each shape appears are for the tuning pass, against DEC-100's repetition gate.

## 4. What reads the shape

- **The vote term:** `vote_pull` reads the shape's holders (one, two camps with a member's compliance to each, a family's posts, none).
- **The openings** (`actions/broker.rs`): offered against the shape's holders; none under *Nobody*; no exposé *In the open*.
- **Fallible answers:** the subject stays `Subject::Broker { town }`, but a claim may name a person, a camp, a family or "nobody"; the error order of FALLIBLE_ANSWERS §3 reads the shape (§2's "What people get wrong").
- **Conversations:** lines by shape (`line.runs.<shape>.*`), so the dull truth, a camp's partisan view and a family's whispers read differently.
- **Arcs and dilemmas:** a condition on the shape (`power_shape`), so a family feud or a camp's split fits where it is true.
- **The notebook and the town card:** the believed shape and holders, with the confidence word (FALLIBLE_ANSWERS §4).
- **NPCs** take the openings the shape allows (DEC-030).

## 5. Not pushed every run

No standing prompt, quest or badge asks who runs the town. The question comes up when it matters: a vote the player cannot explain, an arc whose cast leans on the holder, a talk line, the paper. A player who never asks still plays a whole run (DEC-091's principles 1 and 6).

## 6. Task plan (merged with FALLIBLE_ANSWERS §9)

1. **FA1 + PS1, engine ledger and shapes** (`player/knowledge.rs`, `characters/town.rs`, `mandate-content`, `content/base/power_shapes.jsonc`, `mandate-save`): claims and the derived belief (FA1); the shape registry, its draw and holders, stored on the town's character with today's broker as `shape.patron` (PS1); one save bump with the migrations of both. K4 and determinism tests; same seed, same shapes; every shape drawn somewhere in 48 worlds.
2. **FA2 + PS2, speakers' beliefs by shape** (`characters/knows.rs`, `talk/`): closeness and the keyed accuracy draw, the error order read from the shape; lines by shape.
3. **FA3 + PS3, acting on beliefs and shapes** (`actions/broker.rs`, the vote term, the NPC AI): openings against the shape's holders, refutation on failure, the vote term per shape.
4. **FA4, views and notebook** (`mandate-protocol`, `web/`): the believed shape and holders with confidence and sources.
5. **FA5, lab** (`mandate-cli`): FALLIBLE_ANSWERS §8's reports, plus the share of each shape across worlds and a check that each changes play (a bot's lobbying cost and favours differ by shape).

FA1–FA3 with PS1–PS3 are one engine task in sequence; FA4 follows; FA5 runs beside FA4.
