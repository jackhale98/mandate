# The power broker, the rest (M6 note 27 and P1)

**Date:** 2026-12-07
**Status:** done on this branch (M6_CHECKLIST Open (b) "The broker, rest of note 27 and P1"). NPC politicians take the broker's openings by the player's rules; the broker's standing rises and falls and the role changes hands; the broker works against those they oppose in the open, with money for their rivals and rumours. Save v48 (brokers' standing; a no-op migration, step key 47; arcs batch 5 has v47 on the integration branch, and a stand-in identity step at 46 keeps this branch's chain whole until the merge). Outcomes moved on purpose: pins, seeds and fixtures re-recorded. Not done is listed at the end.

Decisions: DEC-030 (rule symmetry), DEC-096 §3–4 (the broker helps or hinders; the role changes hands), DEC-041 (keyed draws), DEC-054 (facts and keys), DEC-098, OVERVIEW §4.3.

## What was built

- **NPCs take the openings (DEC-030).** `actions::broker::preview_by` is the one rule for any actor: the player's `preview` calls it with the player's character, and `apply` reads the actor from the preview. The NPC AI has one new action, `broker` (`politics.jsonc` `ai`, cost: the `lobby` slot), scored by one new input, `broker_opening`: the worth of the NPC's best opening (`broker::npc_best`):
  - **lobby the broker** on the bill they most want passed, worth its expected votes over `npc_votes_full`, not when the broker would refuse them (the player's `lobby_min_opinion` reply rule);
  - **a favour** while they campaign without the broker's backing, worth more in a close race (the player's cap on favours owed holds);
  - **a stand** (opposing; exposing when a paper covers the town and the risk is under one half) when they loathe the broker beyond `npc_stand_loathing`, worth their loathing, and only when nobody has stood against that broker within `cooldown_days` (a town has one fight with its broker at a time: without this, one exposé turned every member against the broker and the next ones followed, 450 to 950 exposés a world in four years).
  `broker::npc_take` re-previews and applies; an exposé's risk is the press's gaffe risk at the NPC's oratory (`actions::gaffe_risk`, the player's formula), rolled by a keyed draw. An NPC's approval is abstracted as scandal valence (`npc_valence_per_approval` × the change × the share of classes it reaches). Every opening an NPC takes is a `BrokerDealt` event caused by them.
- **Standing and turnover (DEC-096 §4).** `CharactersState::standing` (by character): won (`standing_win`) when a bill the broker leaned on goes their way or a candidate they backed wins, lost (`standing_loss`) when not; lost when exposed (`standing_exposed`, only when the story stands up) or opposed (`standing_opposed`); × `standing_keep` each month. It adds to the score that names a town's broker and to their influence (so a falling broker pulls fewer votes). The broker in place keeps the role unless beaten by `standing_hold`. The bill's outcome asks for it with `Effect::BrokerStanding` (policy → politics); the election, a stand and an exposé write or request it. A change of hands is a `BrokerChanged` event (monthly, with the town character).
- **Open opposition (DEC-096 §3).** Against a politician the broker regards (opinion + `back_values` × shared views, as for backing) at or below `oppose_regard`:
  - **Rival funding** (`politics::elections::opposed`, in the weekly backing): `rival_money` a week to that politician's strongest opponent in the race (by the polls, else whom the broker regards most), through the player's money by an effect request when it is the player. Told once a campaign as `BrokerFundedRival`; the one worked against remembers it (`stood_against_me`, `oppose_opinion`), so they may take a stand.
  - **Rumours** (`broker::rumour_turn`, on the town's NPC turns): with chance `rumour_chance` a turn (× 4 where NPC turns come every fourth turn, as temptation), the broker's press contacts go after the politician of the town they regard least, unless a rumour about them is still spreading. It is `media::leak`, the player's leak's one rule, with the broker's act as its cause: a secret of the target's still unknown comes out as a scandal, else a rumour spreads on social media. The act is a hidden fact of the broker's (`rumour_act`, `media.npc_acts.leak_file`, new): a politician broker's has the usual discovery rules; an organisation's leader is no politician, so theirs never comes out.
- **What the player sees.** The director's developments carry `BrokerChanged`, `BrokerDealt` and `BrokerFundedRival` in the player's town into the event log; the town paper runs `BrokerFundedRival` and NPC stands (`headline-broker-*`). A change of hands names the broker only to a player who knows who runs the town (`event-broker-changed-unknown` otherwise, DEC-091). Text: `media.ftl`, 13 lines.

## Interfaces

- Content: `characters.broker` gains `standing_win`, `standing_loss`, `standing_exposed`, `standing_opposed`, `standing_keep`, `standing_hold`, `oppose_regard`, `rival_money`, `rumour_chance`, `rumour_act` (validated against `media.npc_acts`), `npc_votes_full`, `npc_stand_loathing`, `npc_valence_per_approval` (ranges in `validate/tuning.rs`). `AiAction::Broker`, `AiInput::BrokerOpening`. `media.npc_acts.leak_file`. Schema regenerated.
- Engine: `CharactersState::standing`; `Effect::BrokerStanding`; `EventKind::{BrokerChanged, BrokerDealt, BrokerFundedRival}`; `broker::{Preview::actor, Preview::standing, preview_by, npc_best, npc_take, rumour_turn}`; `npc::Inputs::{broker_opening, broker}`; `town::{standing, add_standing, fade_standing}`; `elections::{opposed, regard, broker_views}`; `media::leak` takes the leaker's cause; `actions::gaffe_risk`.
- Save v48: `CharactersState::standing` (absent while none); migration `broker_standing` at key 47 (nothing to carry); the `recount_stand_in` placeholder at 46 was dropped at the merge for arcs batch 5's `recounts` step.

## Figures (report only; tuning waits for the end-of-M6 pass)

The probe `cargo test -p mandate-worldgen --test broker_rest -- --ignored --nocapture probe`: 16 small worlds (the bots' size), the player idle for 100 turns (about four years).

| Measure | Result |
|---|---|
| Worlds where NPCs took openings | 16 of 16: lobbying the broker 59–110 a world, favours 16–46, stands in 5 worlds (opposing 2 in two, exposing 6–11 in three) |
| Worlds where a broker changed hands | 16 of 16: 7–19 changes a world (7–22 with the mechanisms off and no hold) |
| Rival funding told | 13 of 16 worlds, 1–4 a world |
| Rumours a broker spread | 13 of 16 worlds, 1–17 a world |
| Who holds what, the same starting world played idle with these off | 20 of 3,562 posts held by someone else after four years (0–4 a world) |
| Who holds what, generated and played with these off | 2,114 of 3,562 at the end, 1,866 at the start: NPC openings in the 20-year history move most of it |

`bots --seeds 16`, against the base (bec9a87): every enforced gate passes. Every engaged style's mean share falls 0.03–0.06 (mixed 0.727 → 0.686, explorer 0.725 → 0.686, legislator 0.700 → 0.652, corrupt 0.704 → 0.649): NPCs now lobby and favour the broker too. Win rates hold except proxy (0.69 → 0.38), directed (0.63 → 0.50) and canvass (0.50 → 0.38); idle wins 1 of 16 → 0. Report-only gates: `good_styles_vary` passes → fails (its clause a), `ladder_learned`, `knowledge_matters` and `skill_gap` fail as before. No gate newly made report-only. Both rows are in the tuning queue.

WASM (`scripts/build-wasm.sh`): 10,015,718 bytes raw, 2,751,822 gzipped; +46,561 raw and +12,372 gzipped against the base. `scripts/wasm-parity.sh`: 19 cases equal.

## Tests

`crates/mandate-worldgen/tests/broker_rest.rs`: an NPC's favour does what its preview says (favour, opinion, valence, a `BrokerDealt` fact caused by them); a stand costs the broker standing, cools them, and is not taken again within the cooldown; `npc_best` names nothing for an indifferent NPC without wants and a stand worth their loathing for one who loathes the broker, which the AI scores; a broker who loses standing loses the role and the log says so, and standing fades; the broker funds the rival of someone they oppose (against the same world without rival money), told once, and the one worked against thinks less of them; the broker spreads a rumour (or brings a secret out) about the one they regard least, caused by them, with their hidden act naming the target, and not again while it spreads; twelve turns of all of it replay to one hash and through save → load. `tests/broker.rs`: the pull's exact figure includes standing.

## Not done

- Endorsements with large follower weight (with V2) and the lab gates for broker alignment (P1's rest).
- A later-career player as broker (DEC-096 §4): the player is never a candidate.
- After a change of hands, a player who knew the old broker knows the new one (the knowledge subject is the town's broker, not the person).
- The web shows these only through the event log and the paper (no new screens, by the brief).
