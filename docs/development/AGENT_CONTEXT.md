# Agent context (read this before any task)

One page. It replaces opening large documents. `AGENTS.md` is binding; this summarises it. Decisions are one file each in `docs/design/decisions/DEC-NNN.md` (index: `docs/design/DECISIONS.md`): read only the ones your brief cites.

## Hard rules
1. Engine crates (`core`, `content`, `sim`, `worldgen`, `save`, `protocol`) use no browser APIs and no `wasm-bindgen`; only `mandate-wasm` does.
2. Deterministic and single-threaded (DEC-041): no `HashMap`/`HashSet` in state, no wall clock, no OS entropy, floats via `libm`, `Money` is `i64` minor units, `u32` typed IDs never reused, randomness only from named or keyed RNG streams.
3. Tier-generic (DEC-098): town, region and nation state is keyed by `Jurisdiction`, not `MunicipalityId`. Offices, seats, powers and calendars come from the constitution by id. Ask for the player's home, posts or focus; never read `player.municipality`.
4. The UI never computes outcomes: it sends commands and renders view models.
5. The engine never produces prose: facts and Fluent keys only (DEC-054).
6. Content is JSONC, validated against schemas generated from Rust types (DEC-053).
7. A system writes only its own domain; cross-domain changes go through effect requests (OVERVIEW §4.3).
8. Never silently change an accepted decision, add an unjustified dependency, weaken a test, or edit outside your brief's `OWNS` list.
9. Saves: a format change bumps the version; state hashes change only on purpose. Before release (owner, 2026-11-24) a migration is written only when it is cheap (defaults, a rename, state regenerated from the seed). When carrying an old save faithfully would cost real work or leave debt, drop the in-flight detail or add no step, so the save is refused with the clear message in `mandate-save::migrate`, and say so in the report.
10. Shown = rolled: any odds the UI shows are the odds the engine uses.
11. Mechanisms first; numbers are tuned once, at the end of M6 (owner, 2026-11-25). Build the mechanism and prove what it does. Do not tune numbers to make a balance gate pass. If your mechanism makes a balance gate fail (a bot gate, a sweep band, the pacing bar, `audit gate`), make that gate report-only with a dated comment giving the figures before and after, and list it in your report; the lead adds it to `docs/development/TUNING_QUEUE.md`. Correctness is never relaxed: determinism, parity, saves, the spine's proof, validation, clippy, and any test of what a mechanism does. The game must stay playable: a town emptying or a runaway is a fault to fix now. Anything fitted to the numbers (coefficients, ratings, scorers) is produced by a command that can be run again.
12. Run `scripts/check.sh affected` and the tests you wrote, not `full`: the lead runs the full check once at integration and CI runs it again. Build with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` (the disk is small).

## Code map
- `crates/mandate-core`: typed IDs, calendar, money, deterministic math, RNG streams, stable hashing.
- `crates/mandate-content`: JSONC loading, schemas, validation, the one condition language (`condition.rs`), the base pack as text for tests.
- `crates/mandate-sim`: the simulation (state, systems, scheduler, commands, player actions, the causal spine).
- `crates/mandate-worldgen`: generates a country (geography, towns, people) from a seed.
- `crates/mandate-protocol`: worker DTOs and views; the source of the TypeScript types (`web/src/engine/protocol`) and knowledge redaction.
- `crates/mandate-save`: versioned saves (the current version is `SAVE_FORMAT_VERSION` in `src/lib.rs`), migrations, run logs, golden fixtures.
- `crates/mandate-cli`: the lab (`mandate-cli`): validate, doctor, run, determinism, sweeps, bots, story, routines, seeds, audit, lab, arcs grade, policies, replay. Its folders: `bots/`, `doctor/`, `lab/` (runner, spine proof, impact report, audition), `audit/`.
- `crates/mandate-wasm`: the only browser adapter; wasm-bindgen, `dev-tools` feature; the base pack stored deflated (`build.rs`, `src/embedded.rs`).
- `crates/mandate-seeds` (dev-only): the cached test seeds (`tests/seeds.json`, `src/requirements.rs`).
- `crates/mandate-testkit` (dev-only): the arc-test harness.

`mandate-sim/src` folders: `actions` (player actions), `arcs` (staged arcs, exchange scenes in `arcs/exchange`, the audition and openings), `asks` (asks and promises), `career` (the career card), `characters` (people, relationships, memory, routines, the calendar, households), `economy` (cycle, macro, sectors, housing, industries, plants), `environment` (climate, resources, hazards, exposure), `finance` (budgets, debt, the fiscal ladder, the audit), `narrative` (director in `narrative/director`, decisions, the facts log), `player` (slots, resources, knowledge, the ground game, the start), `policy` (lifecycle, families, works, the impact estimate, backing), `politics` (bodies, offices, parties, elections), `population` (cohorts per neighbourhood), `spine` (the causal spine), `talk` (conversations), `upkeep` (condition and faults). Single files: `act`, `skip`, `proxy`, `legacy`, `endings` (the act flow), `media`, `justice`, `concerns`, `condition` (the one evaluator), `visits`, `overheard`, `places`, `npc`, `standin`, `world`, `state`, `engine`, `scheduler`, `systems`, `commands`, `events`, `explain` (feature `explain`).

`web/src` folders: `components` (UI pieces and sheets), `screens` (Title, Draft, Game, Town, PlacePanel), `engine` (worker client, messages, generated protocol types), `hub` (walkable street renderer, layout v2, camera, the town worker), `interior` (rooms), `map` (country map and layers), `i18n` (Fluent), `persistence` (IndexedDB, run files), `state` (stores, routing, device prefs), `places`, `dev` (designer page, `?dev=1`). Also `web/e2e` (Playwright; `seeds.ts` reads `tests/seeds.json`), `web/landing/`, `tools/pixelkit` (pixel art).

## Where content lives
- `content/base/**`: the base pack, JSONC (parameters, actions, dilemmas, conversations, policies, layout, constitutions, scenarios).
- `content/schemas/`: generated from Rust types; never edit by hand. `cargo run -p mandate-cli -- content schema` regenerates it (and the TS protocol types come from `cargo test -p mandate-protocol`).
- `content/base/locale/en/*.ftl`: Fluent text. Every key the engine names needs an English entry.
- Add content by data first (`docs/development/EXTENDING.md`); code only for a new mechanism.

## Commands
- `scripts/check.sh fast`: fmt, clippy, content validate, seeds fresh, generated files current, the docs' paths and commands (`node scripts/check-docs.mjs`) (quiet; logs in `target/check-logs/`).
- `scripts/check.sh affected`: fast, plus tests of changed crates and their dependants, plus web checks if `web/` changed.
- `scripts/check.sh full [--e2e]`: what CI runs.
- `cargo run -p mandate-cli -- determinism --seed 2026 --turns 80`: twice and through save/load, one hash.
- `scripts/build-wasm.sh`, then `scripts/wasm-parity.sh`: native = WASM over 18 worlds on the shipped web package (about 90 s); `node scripts/wasm-parity.mjs <seed> <turns> <hash> [size]` checks one.
- `... -- bots --seeds 16`: bot strategies play; the gate ladder must hold. `--grid key=a,b` and `--set` tune.
- `... -- sweep --seeds 8 --years 20`: Monte Carlo health of NPC-only worlds.
- `... -- story --seed N --metrics`: the director's pacing and variety metrics.
- `... -- arcs grade --seeds 16 [--arc arc.x] [--text]`: the stand-ins play every arc (or one): the scorer's terms, coverage, passive and engaged exits.
- `... -- routines --seed N --days D --text`: where the town's people are, part by part.
- `... -- lab impact-report --text`: what the player's styles change in the town (report only).
- `... -- content doctor --seeds 8 --years 2`: dead, over-firing, contradictory or too-long content; `--strict`, `--corpus`.
- `... -- act-length`: turns and minutes for Act 1, with and without time skips.
- `scripts/repin.sh [--check]`: after a commit that changes outcomes or the state's shape on purpose, re-records every pin (spine proof, state-shape fingerprint, fixtures, town geography) and `tests/seeds.json`, and prints old and new; `--check` lists what is stale and changes nothing. Say why in the commit message.
- Tests that need a world with a feature take their seed from `tests/seeds.json` (`mandate_seeds::seed("name")`; browser specs: `web/e2e/seeds.ts`): found again if the world moved. `... -- seeds check` fails naming a stale requirement; `... -- seeds refresh` rewrites the file (`repin.sh` runs it). A new requirement is a predicate in `crates/mandate-seeds/src/requirements.rs`, then `seeds refresh`.
- `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`: re-record the view fixtures the web tests read (career card, draft, pocket, scenes, proposals, interiors); they move with the content hash.
- `scripts/new-entry.sh progress|balance "<title>"`: a log entry (one file each); do not edit shared tables.

## Build hygiene
- Own `CARGO_TARGET_DIR` (for example `target-<task>`), `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=2`; delete it when done.
- Own ports: `PW_PORT=<port>` for Playwright, `--port` for vite.
- Commit WIP often; never bare `git stash`; stay inside your worktree and your `OWNS` list.
- Build and test only what your task touches; leave `full` to the end or to CI.

## Report format (at most 40 lines)
Use `docs/development/WORKFLOW.md` §3. Sections: what changed (files, one line each); interfaces (new or changed types, commands, queries, content keys, save version); results (a table: check, result, numbers); risks; not done. No code recaps, no prose padding.
