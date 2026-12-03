# Tier-generic: the player's town read through its accessors, no office named in casts, kinds or text

**Date:** 2026-12-02
**Status:** built (DEC-098 compliance; the divergences the docs pass found, EXTENSIBILITY_AUDIT §5.1). A refactor: no outcome, no state and no save format change; no world pin moved (spine proof, state shape, seeds, geography, the v18 save fixture). View fixtures gained the `office_key`/`chamber_key` arguments and the new content hash.

Design: DEC-098 (offices from the constitution; the player's home, posts or focus, never `player.municipality`), DEC-041, DEC-053, DEC-054.

## 1. The player's town and district: private, read by meaning

- `PlayerState.municipality` and `PlayerState.ward` are **private to the player module** (field names unchanged, so saves and the state hash are unchanged). The compiler refuses a read anywhere else; that is the enforcement. A clippy `disallowed-fields` lint does not exist (only types, methods and macros), and a grep test is weaker than privacy, so privacy is the strongest practical option.
- Two tests in `mandate-sim/src/player/mod.rs` (`tier_generic_reads`) keep it so: the fields stay private (no `pub` on their declarations), and the player module's own children (`knowledge.rs`, `ground.rs`, `start.rs`, which privacy lets through) read the accessors too.
- Accessors (doc comments say which meaning each is): `PlayerState::home()` / `player::home(state)` (the town the player lives in: where they sleep and where their district is), new `PlayerState::district()` / `player::district(state)` (their own district: the ward they sat for at the start, which stays theirs in an office or out of one; "their own voters"), `player::posts(state)` (the posts held now), `State::focus()` (where the simulation is detailed).
- Every read routed (about 40 `municipality` and 39 `ward` reads in crate sources: engine, protocol, lab and bots; and the integration tests):
  - **focus:** `Engine::npc_turns` (NPC turns in full for the focus towns, legislative turns every fourth for the rest).
  - **home:** actions (the player's town: policy checks, bribery, leaks, verbs), media (the paper the player reads), places (movement, spots, home neighbourhood fallback), narrative (`Scope::Town`, a policy in the player's town), knowledge (the zone town), protocol views (office, town, places, budget papers, newspaper, map precision, campaign), seeds requirements, bots and lab.
  - **district:** Mandate, the ground game, a stand's reward in the district, the `ward_neighborhood` cast, director candidates, riders, the seat filing (`legislature_seat(c, at, district)`), the proxy and stand-in, knowledge scopes and protocol district figures.
  - **posts:** already used where the seat held is meant (`asks/effects.rs` falls back to the district only out of a seat). No other read means the post: in M6 the player's posts are at their home town, and each read also runs out of office, where `posts` is empty, so `home()` is the read that keeps behaviour.

## 2. Casts name no office

- `{ "type": "mayor" }` (an alias of `Cast::Office`) is removed. `dilemma.fiscal_hole` and `dilemma.tax_revolt` cast `{ "type": "office" }`: the town's executive, read from the constitution (the office that signs the ordinance). This names no office at all, so it is right under any constitution (the renamed-constitution tests no longer have to rewrite it).
- A test refuses the old spelling (`mandate-content/tests/narrative.rs`).
- Saves: a save holds the state and the run log, never content, so no save could hold a `Cast`; no migration and no version bump.
- Kept: the dilemmas' role id `mayor` is a slot name local to the dilemma (`$mayor`, the scene's speaker); it is stored in decisions' casts, so renaming it would move state for no gain.

## 3. Content kinds and English text

- **Kind `council` → `legislature`** (`content/base/legislature.jsonc`; `LegislatureParams`, `ContentBundle.legislature`). Its keys `mayor`, `mayor_own`, `mayor_public` → `executive`, `executive_own`, `executive_public`: they apply to whichever office signs. Values unchanged. Lab paths follow (`--set legislature.sign_bias=…`, `audit sensitivity`); older balance logs and DEC-031 cite `council.*` paths as history.
- **Text that names the office the constitution supplies now uses the argument:**
  - `dilemma-fiscal-hole-situation`, `dilemma-tax-revolt-situation`: "Mayor { $mayor }" → "{ $mayor_role } { $mayor }" (`role-<id>` of the cast's post).
  - New arguments on every cast's text (`protocol::narrative::power_args`, the same as every conversation line's): `$office` (`talk-office-<id>` of the town's executive, "the mayor") and `$chamber` (`talk-body-<id>` of its legislature, "the council"). Used in `dilemma-fiscal-hole-cuts`, `-refuse-after`, `dilemma-tax-revolt-cut-after`, `-defend-after`, `dilemma-plant-layoffs-situation`, `dilemma-building-protest-residents`, `-residents-after`, `dilemma-favour-called-in-situation`, `dilemma-consultancy-fee-situation`, `scene-plant-owner`. The doctor's argument check knows them.
  - Events: `event-policy-vetoed` and `event-policy-override` get `$office` ("In Dunford, the mayor vetoed …").
  - Conversation lines (which already had `$chamber`): `talk-runs-nobody`, `talk-runs-named-2`, `talk-worries-trade-tax`, `talk-about-place-own-press-2`, `-own-business`, `talk-about-place-business`.
  - Under the base constitution the text reads as before, except four lines reworded (three so the name is not the first word of a sentence): `event-policy-vetoed` ("In Dunford, the mayor vetoed …"), `talk-runs-nobody` ("Supposedly the council. …"), `talk-runs-named-2` ("Officially, the council. …"), and `dilemma-fiscal-hole-refuse-after` ("a member of the council" for "a councillor"; the constitution gives no plain member noun).
- **Judged fine:** keys named by a constitution id carry that post's own text (`office-mayor`, `role-mayor`, `body-council`, `stage-vote-council`, `stage-sign-mayor`, `outcome-filed-*`, `event-mayor-*`, `event-councillor-*`, `headline-mayor-*`, `headline-councillor-*`, `talk-office-mayor`, `talk-body-council*`, `talk-small-mayor`, `talk-about-place-own-mayor`/`-councillor`); `place-council_chamber` and "the council chamber" name a place kind (a building, audit S36); the `council` grant subject and `learned-council` (a grant word documented as not a body id; `Source::Council` is saved in the ledger).
- **Left, for a later pass (outside this brief's files or needing the web):**
  - `ui-*` strings the web renders without arguments (`ui-gov-approval`, `ui-introduce`, `ui-no-pending`, `status-under_consideration`, `ui-whip-in-chamber`, `ui-catalog-help`, `ui-agenda-*`, `ui-odds-in-chamber`, the pending-votes count, `ui-proposal-draft-help`, `ui-proposal-done`, `ui-front-headline`): R2's web half.
  - `families.ftl` options ("the council's works team", "council inspectors"): the council as the town's government and employer; the proposal sheet passes no argument for them.
  - Overheard lines (`heard-services-office`, `heard-recovery-hall`, `talk-sector-public`), which get only `$town` and `$hood`.
  - The calendar event id `council_night` (`cal-council-night`), `fact-job-for-vote`, plural or adjectival uses with no constitution word ("other wards' councillors", "any council report", "Councillors on table four", "the odd councillor", "Same goes for councils").

## 4. Validation: a post's role label

- `validate_fluent_refs` now requires `role-<word>` in English for every post of every constitution (a body's `member_key`, an office's id), beside `office-<id>` and `talk-office-<id>`. The base pack lacked five, now added: `role-assembly_member`, `role-governor`, `role-representative`, `role-senator`, `role-president`.
- Test: `mandate-content/tests/constitution.rs` `every_post_has_its_role_label` (a removed `role-governor`; a new member word `elder` without `role-elder`).

## Measured

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -D warnings` | clean |
| `cargo test --workspace --all-features` | pass on the merged head (after the fixes below) |
| `determinism --seed 2026 --turns 80` | one hash, `9b38635a…82c79a` on the merged head (lead 801be16), twice and through save/load |
| `scripts/repin.sh --check` | spine proof (with and without arcs), state shape, seeds, geography, v18 save fixture, layout registry: unchanged. `asks.fixture.json` moved (the ask views' new arguments only) and was re-recorded; on the merged head every pin is current |
| `content validate` | ok |
| Browser suite (`npx playwright test`, a build of this branch before merging lead 801be16) | 277 passed, 98 skipped, 1 failed under machine load (`fault-cues` on the phone, a 10-minute timeout); passed on its own run (2 of 2) |

Tests that needed changing: the four renamed-constitution helpers (`act_flow`, `constitution_posts`, `policy_families`, wasm `visits`) now give `alderman` and `reeve` their `role-` labels, which the new check requires (the wasm `posts` helper already did); fixtures re-written with `MANDATE_WRITE_FIXTURES=1` (`card/*.json`, `exchange/*.json`) and `MANDATE_UPDATE_FIXTURES=1` (`asks.fixture.json`): each adds `office_key`/`chamber_key` to cast arguments, and the card's build string and run code follow the content hash.
