# Mandate — Test & Validation Strategy (D14)

**Status:** Accepted (owner, 2026-11-18). Decisions DEC-056 to DEC-060. Tables mark what is not built yet.
**Principle (brief §18.1):** engineering validation checks *the software is correct*. Game validation checks *the game is good*. Both are mandatory and are tracked separately.

## 1. Engineering validation (DEC-056)

| Layer | Tooling | What it covers |
|---|---|---|
| Unit | Rust test harness; Vitest | Formulas and rules: tax, budgets, voting tabulators, opinion updates, relationship and memory changes, mechanism effects |
| Property | `proptest` | Invariants: no negative populations; budgets reconcile; IDs unique and never reused; probabilities in [0,1]; no NaN in state; calendar monotonic; vote shares sum to 1; seats allocated equal seats available; every constitution procedure terminates |
| Integration / scenario | Rust scenario tests over canonical worlds (§3) | Cross-system chains: policy → economy → cohorts → opinion → election; factory closure chain (brief §7.2); authority gating; storyline grounded in state; hub "homecoming" consistency after a long absence |
| Narrative (DEC-033, DEC-077 §4, DEC-032) | `worldgen/tests/narrative.rs`, `content/tests/narrative.rs` | Grounding audit (`narrative::audit`): 24 seeds × 10 years, every decision, request, storyline turn, and spotlit fact resolves to live actors and true conditions on the day it is emitted; budgets, spacing, and cooldowns per chapter; the crisis cap holds hazards (timing only: the same hazards as Unfiltered, each within the longest deferral); a warning precedes every terminal track end and deselection; spotlight on vs off gives identical endogenous state (elections, policies, every domain); answers apply real effects and memories; defaults at deadlines; storylines branch; an opposing goal turns a colleague's lean; determinism with answers through save/load; content: every option costs someone |
| Media and the legal path (DEC-034, DEC-006, DEC-030, DEC-033) | `worldgen/tests/media.rs`, `save/tests/saves.rs` | Grounding audit (`media::audit_story`): 10 careers × 4 years with shady acts and answers, every story traces to a fact (a scandal's hidden fact with its fate and its window, a case's stage, a rumour's leak, a statement, a town event) on the day it runs; perception only through coverage (a planted hidden fact leaves every cohort's view of the player identical to its twin's until the first story runs); the director shifts when, never whether (shaping on and off: equal fates and windows for the same facts, dates inside windows, some dates shifted); NPC corruption through the same exposure, scandal, case stages, sentence, and seat-filling as the player's, and NPCs tempted on their own; each legal stage and outcome (investigation, charges, trial; dropped, acquitted, fined or removed, prison); a long sentence only after the Legal Jeopardy warning and its response window, and adjourned when no warning is possible; a short sentence is a time skip with no decisions, then release and a filing; shady actions pay now and leave a hidden fact; determinism through saves; a v12 save migrates and the press picks up |
| Determinism | CI suite (DEC-041) | Same seed and command log run twice give equal state hashes; native and WASM give equal hashes; save → load → continue equals an uninterrupted run; lazy-evaluation order independence (Named characters caught up in either order, or in steps, give the same state: `worldgen/tests/characters.rs`) |
| Replay regression | Recorded `(seed, content hash, command log)` fixtures | Every significant bug gets a replay fixture. Re-recording a fixture requires a stated reason in the PR |
| Save compatibility | `crates/mandate-save/tests/saves.rs` | Built: each migration step (v9 onwards) has a test with a hand-made older payload, and a shape fingerprint of the state fails the build when the state changes without a format bump. **Not built:** a corpus of real saves; it starts with the M6 testers' saves, after which every released version must load, migrate, and continue deterministically |
| Content | `mandate-cli content validate` | Schemas, references, duplicate IDs, ranges, constitution playability, REQ-006 fields, localization keys |
| Protocol contract | Generated TS types plus round-trip tests | Rust ⇄ TS DTO compatibility; protocol version gates |
| Fuzzing (not built yet) | `cargo-fuzz` (nightly) | JSONC content loader, save decoder, protocol decoder |
| Performance (not built yet; measured by hand so far) | Criterion (native); Playwright timing (browser) | Budgets in architecture OVERVIEW §8 |
| Frontend | Vitest, Testing Library, Playwright (mobile emulation, offline, keyboard-only, `--trace off`) | Flows, accessibility, PWA offline, worker error states. Vitest covers the hub (`web/src/hub`: camera, day cycle, pathfinding, town layout, town scene, town map scene, the pixel-art provider and renderers), the engine client, routing, Fluent, persistence, run files, and sheet gestures. `tools/pixelkit` has its own tests (core, pack, boundary, and a golden file) run by `npm run check`. Playwright specs in `web/e2e`: `smoke`, `decisions`, `scandal`, `sheets`, `town-map`, `hub-town`, `hub-pixelkit`, `run-transfer`, `landing`, `sw-migration` |

**Exact-output "golden" tests are limited to determinism.** Balance-sensitive outputs are asserted with **metric bands**, not exact values, so that tuning does not break hundreds of tests.

## 2. CI tiers (DEC-057)

| Tier | When | Contents |
|---|---|---|
| Fast (blocking) | Every PR and push to `main` or `claude/**` (`.github/workflows/ci.yml`) | Rust job: fmt, clippy (`-D warnings`), `cargo test --workspace` (unit and property tests at the default case count), content validation, generated schemas and TS protocol types up to date, determinism (twice plus save/load/continue), a quick Monte Carlo sweep (8 seeds, 20 years), the bot gates (16 seeds), native = WASM hash parity (18 cases on the shipped package, "Native = WASM parity" below). Web job: typecheck, lint, Vitest, the pixel-art tool's `npm run check`, production build, the hub spike build, a site layout and landing-page size check, and the whole Playwright suite (Chromium). A push to `main` then deploys to GitHub Pages |
| Nightly | Scheduled (`.github/workflows/nightly.yml`) | Monte Carlo sweep, 32 seeds by 30 years, across every canonical world and with no scenario; the bot tournament (32 seeds); `cargo test --workspace --release` with `PROPTEST_CASES=256`. **Not built:** fuzzing, benchmarks with trend tracking, a browser matrix, a save corpus |
| Release (not built yet) | Tag | Nightly suite plus the cross-browser matrix and real-device performance check |

## 3. Simulation lab and canonical worlds (DEC-058)

**`mandate-cli` lab commands:**
Built:
- `content validate` and `content schema`
- `gen` (seed, size, scenario; `--png` writes a map, `--json` the full world)
- `run` (seed, size, `--turns`, `--days`, `--hash-only`, `--save`)
- `determinism` (twice, and through save/load/continue)
- `inspect` (a municipality or region)
- `save-info` (a save file's metadata)
- `sweep` (seeds × years, parallel across runs, optional `--scenario`; bands and drama floors)
- `bots` (strategy tournament and gates, per-seed results, `--careers` outcome distributions)
- `story` (a bot career's chapters, decisions, storylines, and facts log)
- `trace-econ` (yearly economic diagnostics)
- `diff` (two runs' health metrics side by side)
- `replay` (a tester's bug report, rebuilt and checked; see "Reproducing a tester's bug" below)
- `sweep` and `bots` take `--set <path>=<value>` and `--grid <path>=<v1>,<v2>,…` over one or two content parameters (DEC-078 decision 2; syntax in `EXTENDING.md`)

Not built yet: `burnin`, `apply-policy`, `trigger`, `trace` (a causal chain from the event log), `report` (CSV and HTML), and `inspect` for entities, places, and cohorts.

**Canonical test worlds.** These are the base pack's scenarios (`content/base/scenarios.jsonc`, DEC-078 decision 4): generator biases, so a new canonical world is content (`sweep --scenario <id>`):
1. Declining industrial region
2. Wealthy coastal region
3. Fast-growing tech region
4. Drought-prone agricultural region
5. Resource-rich, sparsely populated region

In addition, each constitutional archetype is a fixture configuration.

## 4. Monte Carlo health metrics (DEC-059, revision 2)

The owner asked whether real-world-aligned ranges would make the game boring. Revision 2 clarifies three things:

1. **Bands are guardrails against broken simulation, not targets for drama.** They apply to **baseline runs**: burn-in plus 30 years of NPC-only play, with no player. The player is the agent of drama. Player choices **may** push outcomes far outside the bands (reckless policy can produce hyperinflation); that is a consequence, not a bug.
2. **Bands constrain distributions, not individual runs.** Assertions are on medians and percentiles. Tails are required to exist.
3. **Drama floors.** Sweeps fail if worlds are *too calm*, just as they fail if worlds are broken. Bands use "heightened realism": wider than real-world norms.

**Stability bands** (detect broken simulation; initial assumptions):

| Metric | Band on median across seeds | Detects |
|---|---|---|
| Population change per decade | −10% to +20% | Demographic runaway |
| Unemployment | 2–20% | Collapse or locked equilibrium |
| Inflation (annual) | −2% to +12% | Macro instability |
| Debt-to-output | No unbounded growth without cause | Fiscal runaway |
| Competitive districts (margin < 10 pts) | 15–50% | Dead or chaotic elections |
| Incumbent re-election rate | 55–85% | Over- or under-rewarding office |
| Terminal-ending mix | No single cause > 50% | Degenerate failure modes |
| Determinism and invariant violations | 0 | Correctness |
| Towns with a defining industry (DEC-077 §1) | 100% (every seed) | Town character broken; broker and rival shares and crises begun/ended are reported alongside (`town_character`) |

**Drama floors** (detect boring worlds; minimum frequency per 30-year baseline run, as the median across seeds):

| Event class | Floor (assumption) |
|---|---|
| Recessions or regional economic shocks | ≥ 2 |
| Major environmental disasters | ≥ 1 |
| Electoral upsets (the poll underdog wins) | 10–25% of contested races |
| Major scandals exposed (misconduct or crime). Measured in play by `bots --careers` (NPC scandals per career; a sweep advances days without NPC turns, so it reports 0 and does not gate) | ≥ 3 |
| Party realignment events (splits, insurgents, leadership coups) | ≥ 1 in at least 40% of seeds |
| Storyline arcs reaching a climax | Within director budgets (DEC-033) |
| Story density (DEC-033), reported per scenario | Decisions (climax + significant) and minor developments per chapter, the share of chapters with a climax, storylines; no chapter over budget (gate) |
| Turbulent worlds (top-decile volatility) | Present: some seeds must be wild |

**Volatility as a world parameter.** Each world draws an "era" volatility (calm, unsettled, turbulent) that scales exogenous shocks, polarization drift, and hazard trajectories. It is exposed in world setup and difficulty (DEC-038), and it combines with storyteller profiles (DEC-033).

## 5. Game-quality validation (DEC-060)

**Bot players.** Scripted proxy strategies play the first local election across seeds (`bots`) and, with `--careers`, longer careers. The strategies built (`crates/mandate-cli/src/bots.rs`):
- `idle`: never acts or answers; the baseline
- `canvass`: campaigns on the ground
- `media`: campaigns through the press
- `legislator`: works through bills and policy
- `mixed`: a blend of the above
- `proxy`: the NPC AI drives the player (the time-skip proxy)
- `corrupt`: mixed play plus every shady option and action (M5d); `bots --careers 8` reports its career distribution: elections, scandals, investigations, convictions, prison, careers ended
- `explorer` (M6, DEC-091): `mixed`, but its first ten turns go on learning the town: it walks every place (first-visit introductions), says hello to the passers-by on its ward's streets, reads each ward neighbourhood's worries on the doorsteps, and talks to the people it has only heard of (asking who really runs things while that is a rumour); then it plays the mix
- `explore_only` (M6, a probe like `idle`): only finds out (walks, meets, asks); it never campaigns, never answers a decision, never rests

The earlier plan (passive, populist, policy wonk, coalition-builder, random) was replaced by these.

**Bots know only what the player knows** (DEC-091; M6_ENGINE_CONTRACTS §1.10). Strategy code reads gated facts (worries, policy support, people, situational policies) only through `mandate_sim::player::knowledge::Knowing`, and lobbies by what the player can see (shown odds, parties, colleagues' memories of the player), never the whip's exact leans (they carry hidden goals). The shared mix canvasses on the worry the player knows a neighbourhood feels most and, with a campaign turn's odd slot, asks ward residents it has met for their support (shown odds at least 0.3, each once). `bots::tests::bots_are_blind_to_what_they_have_not_learned` perturbs truths a bot has not learned (the goals of people it does not know in detail; two unheard neighbourhoods' views, so their worries) and checks that six strategies send identical commands, turn by turn, from the start into the campaign. `--omniscient` (the lab switch) gives every bot's player every subject in detail, for baselines.

**Gates** (`bots` exits non-zero if any fails; `idle` and `explore_only` are probes, outside the dominance and variety checks):
- no dominant strategy: the best win rate is within 0.3 of the median;
- effort matters: the best strategy beats `idle`;
- `idle` rarely wins (at most 15%);
- corruption does not dominate: `corrupt` wins at most 10 points more often than the best honest strategy;
- variety (DEC-077 §5): at least two strategies are the sole best somewhere, none among the best in more than 60% of worlds;
- exploring early pays (DEC-091): `explorer`'s mean first-election vote share is at least 1 point above `mixed`'s, and it wins at least as often (reported, not enforced, under `--omniscient`);
- exploring alone never wins: `explore_only` wins at most 5 points more often than `idle`, and less often than the median strategy.

CI runs 16 seeds, the nightly 32 (and a 32-seed `--omniscient` baseline, uploaded beside it).

Measured:
- win rate and ending distribution per strategy; any strategy that dominates is flagged;
- estimated run length in turns and chapters, against DEC-005 targets;
- decision density: meaningful choices per chapter;
- the rate at which "Why?" explanations can be generated for outcomes.

**Human playtesting:**
- At every milestone gate, the owner reviews the game against the questions in brief §29.3.
- At the M6 vertical-slice gate, a small group (3–5 people) also plays.
- Playtesters can make an opt-in **local run-report export**: a file with the run summary, key decisions, endings, and timings, containing no personal data. They share it manually. There is no telemetry backend.

**Balance log.** `docs/development/BALANCE_LOG.md` points to `docs/development/balance/`, one file per tuning change (`scripts/new-entry.sh balance "<title>"`), recording: the parameter, old and new values, the evidence (sweep or bot result), and the observed effect.

**Content health: the doctor and the designer page** (the content workbench, owner 2026-11-19). `mandate-cli content doctor` checks that content can fire, does not fire too often, has its English text and arguments, fits a phone, and has speakers who can say it (EXTENDING "Checking your content"). It plays `--seeds` careers of `--years` with the bots (`mixed` by default) on throwaway engines and combines what fired with static checks of the conditions. Severities: error (cannot fire, missing text, a role no speaker of that voice has), warn (never fired, too often, too long), info (unused keys, held but never picked). CI runs it as a non-blocking report (`--seeds 8 --years 2`); it becomes blocking (`--strict`) once the base pack has no errors.

Tests:
- `mandate-cli` `doctor::tests`: the doctor finds a planted dilemma whose triggers contradict, a missing Fluent key, and an over-long line in a test pack (the base pack plus planted files); a short career run reports coverage; rendering takes the longest selector variant.
- `mandate-cli/tests/explain.rs`: for every dilemma at three seeds and six dates, the explanation's verdict on casting and triggers equals the director's (a cast search over the same roles and triggers), each trigger node is `cast::holds` for the cast shown, and explaining leaves the state hash unchanged; situational policies, overheard lines and conversation lines agree with their evaluators.
- `web/src/dev/ExplainTree.test.tsx`: the tree view shows each verdict in words and glyphs, the values read, and opens failing branches.
- `web/src/dev/corpus/corpusRender.test.ts`: the corpus renders as the game does (capitalised titles, `_key` arguments, quoted memories), keeps different fills and drops identical renderings, and flags unfilled arguments; `corpus.test.ts` is the renderer the CLI runs (skipped without `MANDATE_CORPUS`).
- `web/e2e/designer.spec.ts`: the designer page opens in dev mode (a Vite dev server the test starts); with a `dev-tools` engine it explains a dilemma and previews its options.

The dev queries (`DevCatalog`, `DevExplain`) are compiled only with the `dev-tools` feature (`mandate-protocol`, `mandate-wasm`), and `mandate_sim::explain` only with `mandate-sim`'s `explain` feature (which `dev-tools` and the CLI turn on); the release WASM is built without them and is byte-identical. `cargo clippy` runs with and without the feature. Their TypeScript types are generated into `web/src/dev/protocol/` by `cargo test -p mandate-protocol --features dev-tools`.

## Pins, re-recording, and cached seeds
**A pin** is a recorded value that summarises a simulated world: the spine proof's digests (`PINS` and `BEFORE_ARCS` in `crates/mandate-cli/src/lab/proof.rs`), the state-shape fingerprint (`saves.rs`), the golden save `v18_campaign_continued.mndt`, the web fixtures generated from a game (`asks.fixture.json`, the layout `base.json`), and the town geography hash (`crates/mandate-wasm/tests/town.rs` and `web/src/hub/fixtures/engineViews.test.ts`, the same value). A test compares the build with the record; the record is never edited to make a test pass.

**Re-recording is legitimate only when a commit changes outcomes, or the state's shape, on purpose** (a balance fix, a new system, a format change with its version bump), and the commit message says why. `scripts/repin.sh` does it in one go: seeds first, then the fingerprint, the geography, the fixtures and the spine proof; it runs the tests that read them and prints a table of pin, old value, new value. `scripts/repin.sh --check` changes nothing and exits non-zero listing what is stale. It refuses a dirty tree unless `--allow-dirty`, never edits an assertion, and does not touch the pixel-art goldens (`UPDATE_GOLDENS=1`). A new pin gets a record switch in the same style (`MANDATE_RECORD_PINS=1` prints `REPIN <name> <value>` and leaves the assertion to the confirming run) and a line in the script.

**Read the spine proof's two digests differently.** The state digests moving says the world's numbers changed (expected for any balance change). The event streams moving is the stronger signal: something happened, or happened on another day, that did not before. After a re-record, look at which games' streams moved and whether that is what the commit meant; a stream that moves in a game the change should not reach is a bug, not a re-recording.

**Seeds that are picked for a feature** (a law that lapses in the first skip, a town with a factory) are cached in `tests/seeds.json`: a named requirement, its seed, and one line on what it needs. `mandate_seeds::seed("name")` (`crates/mandate-seeds`) uses the cached seed if its predicate still holds and otherwise searches forward (wrapping within 1..=9999, at most 64 candidates), printing one line that the cache is stale; if none qualifies it panics naming the requirement, which means the game no longer produces the situation. Predicates live in `crates/mandate-seeds/src/requirements.rs`, one per requirement, shared by the Rust tests, the browser specs (`web/e2e/seeds.ts` reads the file) and `mandate-cli seeds check|refresh`. `check` runs in `scripts/check.sh` and CI's rust job and fails with the requirement's name; `refresh` runs inside `repin.sh`. To add a seed-picked test, add a requirement (name, one line, predicate), add it to `tests/seeds.json` with `seeds refresh`, and use the helper; loops over a fixed band of seeds are not seed-picked.

## Difficulty and story targets (DEC-076)
Once careers span several acts, the lab adds three things:
- full-career bot players;
- a story-beat counter (elections won and lost, laws with visible effects, crises and scandals, rivals and allies, comebacks);
- the distribution of endings.

Nightly runs report the win rate (target 5–10% for a competent bot at default difficulty), the share of brutal early ends (under 15%), the share of story-rich runs (at least 80%), and the spread of endings (no single ending above 50%). They become gates from M6.


## Reproducing a tester's bug

Testers send a report file from **Report a problem** (the pocket, the error banner, or the title screen): `mandate-report-<seed>-<date>.json`. It holds the engine and content versions, the app build, the seed and new-game setup, the **run log** (every command since the new game, and the state hash after the new game and after every turn), the save as it was when the report was made (`live`), or the latest stored save if the engine had failed (`autosave`), the state hash, the last few errors the app caught (each with the command being run), the viewport, DPR and user agent, and the tester's note. A 50-turn report on a medium world is about 2 MB; the save inside is already compressed, so it is not zipped.

The run log lives in the save beside the state (save format v18; `mandate_save::runlog`), never in it, so state hashes do not cover it. The game never replays it (DEC-074); only the tools below do. A run from an older save, or one loaded under other rules, has a log that says it cannot be replayed from its start (`note`); its save still loads.

```bash
cargo build --release -p mandate-cli
# Rebuild the run natively and check every checkpoint, the end, and the bundled save.
target/release/mandate-cli replay mandate-report-7311-2026-11-19.json
# Also replay through the WASM build with node and compare (after ./scripts/build-wasm.sh).
target/release/mandate-cli replay report.json --wasm
# Stop at the start of turn 12, write a run file there (import it on the title screen), and print the views.
target/release/mandate-cli replay report.json --until 12 --dump --out turn12.mandate
```

Output is JSON; the exit status is non-zero when anything differs.

- `rules.match: false`: the report was made under another engine or content version. Check out that version first; a replay is exact only within one (engine, content) pair (DEC-041, DEC-074).
- `save.matches_report` and `save.loaded_hash_matches`: the bundled save decodes to the reported hash, and loads (as the browser loads it) to the same.
- `native.first_divergence`: the first checkpoint whose hash differs. `last_good_turn` is the last turn that matched and `suspects` lists the log entries between the two checkpoints: one of them, or the end of that turn, went another way. At turn 0 with no `last_good_turn`, world generation or the new-game setup differs.
- `native_vs_wasm.first_difference`: the first checkpoint where the native and WASM replays part: a platform difference (float transcendentals not through `libm`, iteration order, and so on).
- `refused_commands`: log entries the replay could not apply. Only a failed `Go` that still moved the player is expected here (the engine logs it, DEC-079).

When the bug is found, keep the report (or a smaller one that shows it) as a replay fixture (§1, "Replay regression"). `web/e2e/report.spec.ts` plays a few turns, saves a report, replays it through the WASM build (and natively with `MANDATE_CLI=<path to mandate-cli>`), and checks that a tampered command is found at its turn; `mandate-cli`'s `replay` tests and `mandate-save/tests/runlog.rs` do the same natively.

**The designer page's browser test is opt-in.** Run it with `MANDATE_DEV_E2E=1 npx playwright test e2e/designer.spec.ts`. CI skips it, because spawning Vite's dev server is unreliable on runners. The engine's explanations (`crates/mandate-cli/tests/explain.rs`) and the tree view (web unit tests) are covered in CI.

## Native = WASM parity
`scripts/wasm-parity.sh` (CI's lab job, `scripts/check.sh full`; after `scripts/build-wasm.sh`) takes each case's state hash from the release CLI (`run --hash-only`) and requires the same from the engine: new games at small and medium for seeds 1, 2, 3, 42, 333, 777, 2026 and 4040, seed 333 small played 20 turns, and seed 777 medium played 60 (the one case CI checked until 2026-12-02). Every case runs on the web package the app ships (`web/src/engine/pkg`, `--target web`, names stripped, the very file players download; `MANDATE_WASM_PKG` overrides it); the 60-turn case runs on the Node build (`target/wasm-node`) too. About 90 seconds on a 4-core machine, of which about 30 are native. `node scripts/wasm-parity.mjs <seed> <turns> <hash> [size]` checks one case, and `--cases <file>` a list (`seed size turns hash` a line); `--pkg <dir>` picks the web package. A wider scan is cheap to run by hand: seeds 1 to 400 at both sizes took under half an hour each way on a shared 4-core machine on 2026-12-02 (docs/development/progress/2026-12-02-wasm-parity.md).

The lint (`clippy.toml`) keeps the known platform-dependent float functions out of the engine: transcendentals and `powi` in `f32` and `f64` (`mandate_core::math` instead), `mul_add`, and since 2026-12-02 `max`, `min` and `total_cmp` (`mandate_core::math::PortableFloat`: `pmax`/`pmin` with `-0.0 < +0.0`, `pcmp` with one canonical NaN; unit tests in `math.rs` check zero signs and NaNs, and that they agree bit for bit with std everywhere else). It covers every crate's code and tests but the lab, which has its own `crates/mandate-cli/clippy.toml` without those three (a native tool; its figures are not the game's outcomes). Parity is still checked over many worlds, because a lint finds only the functions it is told of.

## Engine download size
The game downloads and precaches one WASM engine (`web/src/engine/pkg/mandate_wasm_bg.wasm`, names stripped). **Budget: 9.5 MiB (9,961,472 bytes) raw** (9.25 MiB until 2026-12-01, then 10.25 MiB the same day until the content pack was stored deflated: see below), enforced twice with the same number: the CI wasm job's "Engine size budget" step fails above it and prints raw and gzipped sizes (also in the job summary), and `maximumFileSizeToCacheInBytes` in `web/vite.config.ts` stops precaching anything larger. `scripts/build-wasm.sh` prints both sizes on every build. Raise the budget and the guard together, in a commit that says what grew and why it must ship.

Measured 2026-11-25 (M6_CHECKLIST note 28), gzip at level 9, turn time = one `end_turn` for seed 777, medium, 60 turns, in node:

| Build | Raw | Gzipped | Turn | Note |
|---|---|---|---|---|
| Before (all `s`) | 10,583,418 | 2,547,691 | 115 ms | engine start 170 ms |
| Validator out of the game, saves read from text | 10,049,533 | 2,392,087 | 115 ms | engine start 13 ms |
| `z` everywhere (rejected) | 8,932,204 | 2,070,612 | 225 ms | new game 4.2 s against 2.4 s |
| `3` everywhere (rejected) | 11,888,016 | 3,242,129 | 70 ms | |
| `wasm-opt -Os` after bindgen (rejected) | 9,226,659 | 2,581,956 | 113 ms | gzipped grows; a build tool more |
| **Shipped:** content, save, protocol, wasm at `z`; sim, core, worldgen at `s` | **9,229,854** | **2,242,303** | 117 ms | views +4%, save load 410 to 305 ms |

Re-measured 2026-12-01, when the size pass was merged onto five days of features built without it (the draft as front pages, interiors, the town calendar and more; the embedded pack's text alone grew from 875 KB to 1,168 KB). The budget was raised to 10.25 MiB with the precache guard, keeping about the headroom it had; nothing was cut. The audition is timed in Node (`draft_step` messages to the draft, seed 3 small and 11 medium, three runs each on a loaded machine):

| Build | Raw | Gzipped | Audition, seed 3 / 11 | Engine start |
|---|---|---|---|---|
| Before the merge and the sliced scan (all `s`, validator in) | 11,815,797 | 2,885,747 | 2.41 s / 4.07 s | 350–500 ms |
| All `s`, validator out | 11,239,950 | 2,719,908 | 2.43 s / 3.94 s | 80–90 ms |
| content, save, protocol at `z` | 10,415,572 | 2,569,509 | 2.41 s / 4.13 s | 80 ms |
| **Shipped:** content, save, protocol, wasm at `z` | **10,353,769** | **2,551,388** | 2.56 s / 4.12 s | 80 ms |

`z` costs the audition about 5% or less (within the machine's noise for the medium world), so all four crates stay at `z`.

Size pass of 2026-12-01 (`progress/2026-12-01-size-pass.md`): the engine had grown to 10,636,583 bytes raw (2,612,770 gzipped), 1.63 MB of it data, of which 1.30 MB the embedded pack's text (907 KB of JSONC, 393 KB of Fluent). `mandate-wasm` now stores the pack as one deflated blob (`build.rs`, miniz_oxide at level 10, 0.27 MB) and inflates it once in `Session::new` with the inflater the engine already carries for saves; the bytes are the files' bytes (`tests/embedded.rs`), so no outcome or hash moves. The code is unchanged to the byte (9.01 MB). Engine start in Node (compile, instantiate, `new WasmSession`; medians of twelve alternating runs on a loaded machine) did not get slower:

| Build | Raw | Gzipped | Data | Compile + instantiate | `new WasmSession` |
|---|---|---|---|---|---|
| Before (pack as text) | 10,636,583 | 2,612,770 | 1,627,874 | 57 ms | 156 ms |
| **Shipped:** pack deflated | **9,606,008** | **2,612,999** | 596,954 | 58 ms | 149 ms |

The gzipped download does not shrink (gzip already packed the text about as well); the raw file, the precache and the memory the module's data takes do. Budget and guard lowered to 9.5 MiB, about 355 KB above the engine. Content added later now costs about a fifth of its text.

What the size is made of (twiggy on a build that keeps names, 2026-12-01): serde deserialisation is over half of the code (5.0 MB of 9.0 MB: content read from the embedded JSONC, saves, commands), of which 1.84 MB is serde's buffered path (`private::de::content`: internally tagged and untagged enums and `flatten` read into a format-independent `Content` first, a second copy for every type under them; `Condition` and `EventKind` are the largest at about 0.24 MB each); stable sorts 0.77 MB (one driftsort per element type and comparator), serialisation 0.44 MB, `BTreeMap` code 0.40 MB, the simulation itself 0.91 MB, the views 0.23 MB, the embedded pack 0.27 MB deflated. No `schemars` or `ts-rs` code survives in the build (their derives are never called and are dropped at link). No lab, grader, audit, calibration, doctor or bot code reaches the game's build: those live in `mandate-cli`, `mandate_sim::explain` is behind `explain` and the dev queries behind `dev-tools`. The shipped engine loads the embedded pack with `mandate_content::load_trusted` (no `validate_bundle`; `content validate` and the tests check those bytes); a `dev-tools` build validates.

To see what grew: `cargo install twiggy`, build with `scripts/build-wasm.sh`, run `wasm-bindgen` on the cargo output without `--remove-name-section`, then `twiggy top -n 40` and `twiggy dominators -d 6 -r 20` on it, and compare with the figures above. A new serde entry point (`from_value`, `from_slice`, a second reader for a type already read from text) or a new tagged enum is the usual cause.
