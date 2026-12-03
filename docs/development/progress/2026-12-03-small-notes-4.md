# Small notes 4: former officeholders, felt asks, docs v44

**Date:** 2026-12-03
**Status:** done (M6 notes 16 and 22's second follow-up; the docs say v44).

## Former officeholders (note 16)

The owner asked: "A politician out of office now shows a trade, and nothing says they once held a post." The engine kept the last post (2026-11-24). Now the player can learn it.

- **The sheet.** From `known` on, `CharacterView::last_post` gives the post, and the sheet says "Former Councillor, 24 years." (`sheet-former-post`, the post word from the constitution's `role-<word>` label). Below `known` the engine leaves it out (DEC-091).
- **The trade at a workplace (INDUSTRIES I9).** A politician out of office plies their trade at a place of their town that hosts it (`knows::trade_place`): a working occupation (no leader, nobody who heads their place, nobody without work) with a workplace in town, their pet issue's first. Derived, not saved: one stable pick per character from the places that stood as play began. The sheet says "Works at the school." from `heard` (`CharacterView::trade_at`, `sheet-trade-at`), and "Laid off when the Garrowby cannery closed." once it shuts (`sheet-trade-laid-off`; a plant by its name). Trades changed for most out-of-office politicians (the pool now needs a workplace in town); nothing in the simulation reads them.
- **Talk says it.** A new condition, `former_officeholder` (slot; gives `$former_post` "a councillor", `$former_role`, `$former_years`), gates two lines: asked about them ("… was a councillor for 24 years. People still stop them in the street to complain.") and as gossip on "What's on your mind?". A town now knows who used to hold a post: the `council` knowledge rule covers former officeholders as well as those in office (before, nobody but a workmate could tell the player anything about them).
- **Their time in office.** A topic, "Your time in office" (`topic.past_office`), offered only to someone out of office who held a post (`offered.when`; the talk panel leaves it out for anyone else, here or away). Of themselves they say the post and the years (teaches them at `known`). Asked about someone in office, a former officeholder knows them in detail (`speaker_knows`: `former_officeholder`, `council`, `detailed`): to a player they trust they tell who owes whom (teaches `detailed`, which shows the favours on the sheet); cool, the safe answer.
- The doctor's role coverage skips that topic: those it is offered to have no talk role.

## Residents ask for what they feel (note 22's second follow-up)

The promise menu offers the worries its constituency feels most (`concerns::ranked`, felt, as the notebook ranks them), not the measured ones. The services ask (`ask.fund_the_school`) and the traders' goal behind "come to our meeting" read the felt ranking too. Dilemmas stay measured: those raised by a worry are left as the note allows for decisions.

## Docs

AGENT_CONTEXT, OVERVIEW, EXTENDING and TEST_STRATEGY say save v44 (`ActState::hands`). EXTENDING lists `former_officeholder`. `node scripts/check-docs.mjs`: 0 findings.

## Save

No change of shape: v44 stays. Outcomes move where talk picks lines (a new line and a wider `council` rule change which line is drawn and the gossip pool), and where promises, the services ask and the traders' goal now read the felt ranking.

## Evidence

- `crates/mandate-wasm/tests/last_post.rs`: the post and years from `known`, nothing of them at `unknown` or `heard`; every out-of-office politician's workplace is a place of their town hosting their trade, stable, "laid off" once it shuts; the talk lines name the post (`$former_post`, `$former_role`, `$former_years`); the topic is offered to a former officeholder and not to someone in office, tells who owes whom to a trusted player, and only the safe answer when cool; the web fixture `fixtures/pocket/character-former.json`.
- `web/src/components/CharacterSheet.test.tsx` (the sheet's lines from that fixture) and `web/e2e/former-officeholder.spec.ts` (seed 4040 with local knowledge, played to the first election: an incumbent who lost reads "Former Councillor, 12 years." and "Works at the community centre.", phone and desktop).
- `scripts/repin.sh`: only the spine proof's pins moved (talk and the felt ranking; event counts within ±4 of 2,280 to 3,881); seeds, the state's shape, the town geography and the recorded fixtures held. View fixtures re-recorded (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`).
- Full e2e on a build of this branch: 299 passed, 101 skipped. fmt, clippy (workspace, all targets; sim and cli with all features), content validate, check-docs: clean.
