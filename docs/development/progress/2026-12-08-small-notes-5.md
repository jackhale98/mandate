# Small notes 5: the door check, lobbying by how much, the missing money's case, disasters and laws in the street, docs

**Date:** 2026-12-08
**Status:** done (M6 Open (b): the door check (note 25), lobbying (note 29), the missing money, disasters and laws in the street (rest), docs).

## The door check (note 25)

"Walk up to a door: a hint says Enter and the place; Enter goes in and the place panel opens" (`web/e2e/keyboard-walk.spec.ts`) is a plain test again, no longer `test.fixme`. Run 20 times it failed 15 (desktop, two workers); the causes were in the app, not the test:

- **Enter while the engine is busy was dropped.** A walk by the keys that comes to rest across a neighbourhood's border sends the engine a move (the rest rule); Enter at the door while that move was being answered went nowhere (`arrive` returned on `busy`). A door reached while the engine is busy now waits, and goes in once the engine is free if the player still stands at it (`TownStreet.tsx`, `pendingDoor`).
- **A passer-by took Enter.** When the street's people are listed again, newcomers walk in from the nearest doorway, often the door the player stands at; passing within reach, they took Enter as a talk (the talk hook comes before a door). Someone still walking in to their spot is no longer someone to talk to (`TownScene::personNear`; a unit test in `standing.test.ts`).

After the fix: 20 of 20 (two workers) and 60 of 60 (four workers) on desktop. The whole spec skips on the phone project by design (`test.skip(isMobile)`: keyboard walking is for desktop), so it has no phone runs.

## Lobbying (note 29)

- **The whip's reasons say by how much.** `policy::vote_parts` splits a member's lean into its terms (`LeanParts`: party, ward, broker; the lean is their sum, as `vote_lean` was). The whip's party, ward and broker reasons carry `$points` and `$dir`: how far that term moves the member's yes odds (`yes_probability(lean) − yes_probability(lean − term)`, in points, rounded half away from zero). "party for it (+12 points)". Facts and Fluent arguments only; the words are in `base.ftl`.
- **A test of the broker argument** (`crates/mandate-save/tests/lobbying.rs`): not offered before the player knows the broker; offered to every member but the broker; its odds are the conversation's odds with the broker's pull times the member's compliance; not offered against a bill the broker opposes; a member who admires the broker is easier to win with it, while a member's bad opinion of the player lowers only the plain pitch; the odds shown are the odds rolled.
- `crates/mandate-wasm/tests/whip_by.rs` checks each reason's points and direction against `legislature_parts` on seed 31.

## The missing money

- **In the town's finance view.** `MuniEconomyView::case` and `BudgetPapersView::case` (`FinanceCaseView`: the share of the budget, when it was found, the stage (found, under inquiry, taken, an error), the inquiry's report date, whether money came back, and its latest event). The town panel's economy and the town hall's budget papers show it (`FinanceCase.tsx`) with a "Why?" on its event. Only a case the audit has found shows: the missing money stays hidden until then (DEC-091).
- **In "Why?".** A fiscal step, a budget's news and the town's administration within a year of a find name the case's event among their causes (`audit::found_within_year`, `Link::Caused`), so the fiscal step's "Why?" chain reads the money that went missing.
- **An inquiry outside the focus.** A town nobody plays now calls an inquiry 30 to 90 days after the find (`fiscal.audit.outside_inquiry`, a keyed draw per case), with the process as its cause; before, its case stayed open until it closed unanswered. The focus's own cases still wait for the arc or the player.
- Tests: `crates/mandate-wasm/tests/missing_money_view.rs` (the view once found and its "Why?"; a fiscal step names the case; an inquiry outside the focus after the find), `web/src/components/FinanceCase.test.tsx`.

## Disasters and laws in the street, rest

- **Storm and fire marks of their own.** Pixelkit draws `storm_slates` (broken slates and a torn branch on the step), `storm_tarp` (a blue tarpaulin roped over the roof's edge), `fire_scorched` (the wall above the door blackened, the door charred) and `fire_fenced` (a mesh fence across the burnt doorway, a danger sign). A storm's or a wildfire's damage puts its own marks first on the same doorsteps a flood's would, then the shared skip and boarded home (`dressing.ts`, `STORM_MARKS`, `FIRE_MARKS`); other hazards keep the plain marks.
- **The town map names disasters.** The dressed map carries a note per disaster in a hood (`TownMap.disasters`: a sinkhole open or worked on, a hazard's damage, people away). The overview map draws a warning badge per disaster ahead of the hood's law badges, and its text alternative says how many neighbourhoods have one and lists them per hood ("Disasters: storm damage, people away").
- **The cordon blocks walking.** An open sinkhole's cell is solid where the open cells about it still reach each other within six tiles without it; elsewhere it stays walkable, so the town stays whole (`dress.ts`, `cordon`). Once worked on, it does not block.
- **A rent cap's notices only where it binds.** `housing::rent_cap_binds` (the same arithmetic as the rent step) says whether a town's rents would rise faster than its cap this month; the law's notices go up only there (`law_marks.rs`). A cap well above the market's growth posts nothing.

## Docs

AGENT_CONTEXT, OVERVIEW, EXTENDING and TEST_STRATEGY no longer state a save version: each points at `SAVE_FORMAT_VERSION` in `crates/mandate-save/src/lib.rs`.

## Save

No change of shape: SAVE_FORMAT_VERSION stays. `AuditParams::outside_inquiry` is content (defaults to none). Outcomes move: inquiries are called outside the focus, the fiscal ladder's news carries a new cause, and the content hash changed. `scripts/repin.sh`: the spine proof's pins moved (event counts in the pinned runs from −564 to +886; most runs gain the outside inquiries and their reports), the v18 fixture and the state-shape fingerprint (recorded for v49, where it stood at zeros) were re-recorded; `tests/seeds.json` and the town geography held. View fixtures re-recorded (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`).

## Evidence

- Rust: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; `content validate` ok (5 warnings, all on arcs this work does not touch). `cargo test --workspace --no-fail-fast`: everything passes except the known failures (mandate-worldgen arcs_batch1 to 5, arc_pacing, arcs_zoning, characters, fiscal, narrative; mandate-wasm draft) and two mandate-wasm talk tests, `talk::exchanges_leak_nothing_hidden` and `talk_note26::no_nonsense_pairing_is_offered`, which fail the same way at the base (7b503e4; they read a fresh world, which nothing here changes). `arcs_missing_money` passes. New: `mandate-wasm/tests/missing_money_view.rs` (3), `whip_by.rs` (1), the broker test in `mandate-save/tests/lobbying.rs`, the rent cap test in `mandate-wasm/tests/law_marks.rs`.
- Web: typecheck and lint clean; vitest 77 files pass (with `FinanceCase.test.tsx`, the storm, fire and cordon checks in `dressing.test.ts`, the map's disasters in `townMapScene.test.ts`, the passer-by in `standing.test.ts`); the engine views pin (`engineViews.test.ts`) passes on a fresh build. Pixelkit `npm run check`: 105 pass (goldens for the four new cues recorded).
- Browser, on a build of this branch, desktop and phone: keyboard-walk, town-map, lobby, fiscal, visible-disasters, law-marks, talk, verb-talk, interiors, walkable-town and street-regressions all pass.
- The engine (`scripts/build-wasm.sh`): 9,570,178 bytes raw, 2,672,424 gzipped, against 9,564,272 and 2,671,241 from the base built the same way: +5,906 raw, +1,183 gzipped; 391,294 bytes under the 9.5 MiB budget.
- Screenshots (iPhone 13): the town map's disaster badges (a sinkhole world), the whip's reasons with their points, the town's panel with a case (the case injected into the view for the picture: no small world finds one at home within 30 turns in 400 seeds), and the pixelkit sheet with the storm and fire marks.
