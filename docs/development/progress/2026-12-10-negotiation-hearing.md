# The negotiation table and the hearing

**Date:** 2026-12-10
**Status:** done. Design: `docs/design/EXCHANGE_SCENES.md` §2.4, §6.2, §6.3, §10.2, §10.3 (built: §18.1, departures §18.2), DEC-112. Checklist: M6_CHECKLIST, "Exchange scenes left". No save step (nothing new is stored: the table lives in the scene's existing `ExchangeState::table`).

## What changed

**The table (engine).** `ArcExchangeDef::table` is built (`mandate-content/src/exchange.rs`: `TableDef { wants, offers, watchers }`, `TableOfferDef`, `TableWant::{Vote, Relief}`; checked by `arcs::Checker`). `mandate-sim/src/arcs/exchange/table.rs` reads what the other side wants from live state (the bill a favour was called in on, else the costly bill the creditor took up; the plant's gap at the run's place), builds the prompts `demand`, `debt_record`, `bind` and `terms`, scores the deal and finds the watchers. An `offer` line puts a content offer on the table (`Deed::Table`; strength = its `worth`); only a deal (lean ≥ 0, something on the table, every round answered) applies the offers' marks and effects; a `vote` offer then declares the vote with `actions::declare_vote`. Watchers (members who owe or are owed) get `world.watch_paid` or `watch_burned` opinion.

**The favour's table.** `arc.favour_debt`, `called_in`: beat `table` (a back room, diner or the town hall), the creditor across, offers the vote, a statement, the next vote. Deal → `repaid`; split → `deferred`; lost or away → `burned`.

**The plant's second turn.** `arc.plant_closure`: the hall's clock now leads to `works`, a table at the plant with its owner; offers short time (with the steward's goodwill), the law in force (one of the plant's templates) and the player's word, each relief on the margin (`plant_relief`). A deal marks `works_dealt`; staying away marks `works_away`.

**The hearing.** `content/base/arcs/hearing.jsonc` (new, `arc.hearing`): raised by a story about the player while they hold the body's power. Talks first with an ally (`endorsed` → `second`) and the questioner (`briefed`). The exchange: `layout: members`, the holders of the power (at most five), `count: majority`; prompts `the_fact`, `contradiction` (after a denial on the record), `evidence_held` (what the questioner knows beyond the story), `fitness`, `top_worry`. Exits cleared, warned, censured.

**Prompts on the core.** `attacks.rs` builds the sources above (`fault`, `deniable`, `always` grew); `moves.rs` builds table offers and lets a table deed answer the demand; `view.rs` gives `SceneView::table` (wants, what is on the table) and `count` (with, against, unknown, needs, of). Staging: the run that held this chapter's scene may hold its next one (the plant's second turn); everything else keeps one scene a chapter.

**Screen.** `ArcSceneView.table` and `.count` (`mandate-protocol/src/exchange.rs`); `SceneSheet` shows "<name> wants: … / On the table from you: …" and the count line, in both modes. The table's bill (`TableView.args`, `law_key`) is a scene-wide argument, kept from the rounds once the deal has cast the vote, so the result and the paper still name it. In a counted room a member's lean step reads from `member_line`, so the faces and the count agree.

**Shared code touched** (the interview/town hall/speech option building is untouched): `condition::bind_of` is now `pub`; `attacks::attacks` takes the beat's def; `moves.rs`'s answers rule (a table deed, `record` vs `fitness`) and the `offer` arm; `play.rs`'s close/finish; `mod.rs`'s staging; `view.rs`'s two new fields and the `bind` prompt argument; `attacks::ask` (the room's worry) falls back to the towns the members sit for when the room has no areas (crowd scenes are unchanged); the protocol's lean margin in counted scenes.

## Numbers

- WASM (`scripts/build-wasm.sh`): 8,513,301 → 8,573,407 bytes raw (+60,106), 2,649,126 → 2,673,736 gzipped (budget 9,961,472). The before is the last recorded build (`2026-12-10-fallible-power-shapes.md`), not a rebuild of this branch's base.
- Pins re-recorded (`scripts/repin.sh --allow-dirty`): the spine proof's `PINS`, seven games moved (the 2026 idle games +4 events, the corrupt game −22, the rest their hashes only; `BEFORE_ARCS` held). Seeds: three new requirements in `mandate-seeds` (`favour_table_opens_idle` 9, `works_table_opens_idle` 25, `hearing_after_an_envelope` 9), and three moved (`draft_challenger_outright` 2 → 3, `draft_paper_with_five_people` 202 → 214, `favour_called_on_a_bill_taken_up` 39 → 53). The save shape, the town geography and the recorded fixtures held.
- Effect sizes are placeholders (`content/base/exchange.jsonc`: `size.demand` 0.8, `relief_scale` 5, `debt_record` 0.5, `bind` 0.5, `contradiction` 0.7; `world.watch_paid` 2, `watch_burned` −2; the table scenes' `gain` 1.6; the offers' worths), for the end-of-M6 tuning pass.

## Tests

- `crates/mandate-worldgen/tests/arcs_negotiation.rs` (new): a called favour opens the table on seeds 1–12; offering nothing strikes no deal, declares nothing and still owes; offering the vote, the statement and the next vote strikes a deal that declares the vote and repays the favour; the plant's works table follows the hall in the same chapter (seed 8, a shocked plant) and a deal defers relief; staying away is `absent`; a story about a member raises the hearing (none without one), with the members' count, `the_fact`, `contradiction` only after a denial, `evidence_held` when the questioner knows more, `fitness`; the same commands give the same hash.
- Fixtures re-recorded (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`): the scene views gain `table` and `count` (null for the debate); the career cards and the draft move with the worlds (a new arc, the favour's and the plant's new stages).
- Tests that moved with the build: `mandate-content/tests/exchange.rs` (the table is built now: an empty one is refused for its wants and offers, `exchange-table-empty`; the unbuilt source is `who_else`, as `the_fact` is built); `mandate-save/tests/act_flow.rs` (a skip to the campaign may stop for a scene that opens on the turn it gets there: the campaign's date counts as reached); `mandate-worldgen/tests/ballot.rs` (the standing check names the seed and the value).
- Web: `SceneSheet.test.tsx` (a table's two lists, a members' count, both modes). e2e: `web/e2e/negotiation-hearing.spec.ts` (new; iPhone 390 × 844, quick mode, plain list): the favour's table from Today's "Needs you" (what they want, an offer going on the table, a result naming the bill), the plant's works table after the hall, and the hearing after an envelope (the members' faces and the count); no raw key on screen, no sideways scroll. `exchange.spec.ts`, `interview.spec.ts` and `scandal.spec.ts` pass beside it (the interview spec's SHOTS-only debate screenshot timed out on a vote row re-rendering; it is skipped without SHOTS).

## Screenshots (390 px)

- `img/negotiation-favour-round-390.png`: the favour's table, round 1: what the creditor wants, nothing on the table yet, the offers.
- `img/negotiation-favour-offered-390.png`: the vote on the table.
- `img/negotiation-favour-result-390.png`: a deal: what was struck, the paper.
- `img/negotiation-works-round-390.png`, `img/negotiation-works-result-390.png`: the plant's works table with its owner.
- `img/hearing-round-390.png`, `img/hearing-result-390.png`: the hearing: five members, the count, the story's question; a split.

## Not done

- The sunset rider and "ask something back" (§6.2): no rider effect on a bill, no favour owed to the player from a scene.
- The favour's `bind` stage before the table (§10.2): the bind is a prompt at the table.
- `who_else`, `who_pays` (§4.1); the hearing's `proof` line (the invoice).
- Sizes: the tuning pass.
