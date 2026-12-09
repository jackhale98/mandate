# Mandate — Test & Validation Strategy (D14)

**Status:** Accepted (owner, 2026-11-18). Decisions DEC-056 to DEC-060. Brought up to date with the code on 2026-12-02 (the D1 docs pass). Tables mark what is not built yet.
**Principle (brief §18.1):** engineering validation checks *the software is correct*. Game validation checks *the game is good*. Both are mandatory and are tracked separately.

## 1. Engineering validation (DEC-056)

| Layer | Tooling | What it covers |
|---|---|---|
| Unit | Rust test harness; Vitest | Formulas and rules: tax, budgets, voting tabulators, opinion updates, relationship and memory changes, mechanism effects |
| Property | `proptest` | Invariants: no negative populations; budgets reconcile; IDs unique and never reused; probabilities in [0,1]; no NaN in state; calendar monotonic; vote shares sum to 1; seats allocated equal seats available; every constitution procedure terminates |
| Integration / scenario | Rust scenario tests over generated worlds (`crates/mandate-worldgen/tests/`, `crates/mandate-save/tests/`, `crates/mandate-wasm/tests/`; the crates' unit tests) | Cross-system chains: policy → economy → cohorts → opinion → election; factory closure chain (brief §7.2, `plant_review.rs`, `industries.rs`); authority gating; housing by neighbourhood (`hood_housing.rs`); the fiscal ladder (`fiscal.rs`); the views a screen is sent (`mandate-wasm/tests/`, for example `law_marks.rs`, `player_mark.rs`, `career_card.rs`) |
| Narrative (DEC-033, DEC-077 §4, DEC-032) | `crates/mandate-worldgen/tests/narrative.rs`, `director.rs`, `crates/mandate-content/tests/narrative.rs` | Grounding audit (`narrative::audit`): 24 seeds × 10 years, every decision, request, arc turn, and spotlit fact resolves to live actors and true conditions on the day it is emitted; budgets, spacing, and cooldowns per chapter; the crisis cap holds hazards (timing only: the same hazards as Unfiltered, each within the longest deferral); a warning precedes every terminal track end and deselection; spotlight on vs off gives identical endogenous state (elections, policies, every domain); answers apply real effects and memories; defaults at deadlines; an opposing goal turns a colleague's lean; determinism with answers through save/load; content: every option costs someone |
| Staged arcs and exchange scenes (DEC-109, DEC-112) | The arc-test harness (`crates/mandate-testkit`: EXTENDING, "Adding an arc"); one test file per arc or batch in `crates/mandate-worldgen/tests/` (`arcs_zoning.rs`, `arcs_x4.rs`, `arcs_batch1.rs` to `arcs_batch3.rs`, `arcs_missing_money.rs`, `budget_round.rs`, `story_gaps.rs`); what arcs do to each other in `director_arcs.rs`; validation in `crates/mandate-content/tests/arcs.rs` and `exchange.rs`; saves in `crates/mandate-save/tests/arcs.rs` and `exchange.rs`; `mandate-cli arcs grade` (the stand-ins over every template: the scorer's five terms and coverage, `arcs_grade::UNVISITED` listing what no stand-in reaches, with the reason) | Each arc raises where its `raise` holds and its cast binds, reaches each exit under some stand-in policy, and its passive and engaged ends differ; the director never raises, blocks or ends a run (spotlight on and off); a matter waits for a place, a crisis does not, a stage aside holds none; an opportunity arrives only at a quiet place, and the arrival is logged; ignored and report-only probes (`arc_reach.rs`, `term_pacing.rs`, `arc_pacing.rs`) measure how often stories are raised and how a term is paced |
| Media and the legal path (DEC-034, DEC-006, DEC-030, DEC-033) | `crates/mandate-worldgen/tests/media.rs`, `crates/mandate-save/tests/saves.rs` | Grounding audit (`media::audit_story`): 10 careers × 4 years with shady acts and answers, every story traces to a fact (a scandal's hidden fact with its fate and its window, a case's stage, a rumour's leak, a statement, a town event) on the day it runs; perception only through coverage (a planted hidden fact leaves every cohort's view of the player identical to its twin's until the first story runs); the director shifts when, never whether (shaping on and off: equal fates and windows for the same facts, dates inside windows, some dates shifted); NPC corruption through the same exposure, scandal, case stages, sentence, and seat-filling as the player's, and NPCs tempted on their own; each legal stage and outcome (investigation, charges, trial; dropped, acquitted, fined or removed, prison); a long sentence only after the Legal Jeopardy warning and its response window, and adjourned when no warning is possible; a short sentence is a time skip with no decisions, then release and a filing; shady actions pay now and leave a hidden fact; determinism through saves; a v12 save migrates and the press picks up |
| Determinism | CI suite (DEC-041) | Same seed and command log run twice give equal state hashes (`mandate-cli determinism`, and `skip-determinism` through time skips); native and WASM give equal hashes (`scripts/wasm-parity.sh`, "Native = WASM parity" below); save → load → continue equals an uninterrupted run; lazy-evaluation order independence (Named characters caught up in either order, or in steps, give the same state: `crates/mandate-worldgen/tests/characters.rs`); the causal spine changes no outcome (the spine proof, `crates/mandate-cli/src/lab/proof.rs`); portable float helpers agree with std except on zero signs and NaNs (`crates/mandate-core/src/math.rs`) |
| Replay regression | Testers' reports (`mandate-cli replay`, "Reproducing a tester's bug" below) and recorded saves (`crates/mandate-save/tests/fixtures/`) | Every significant bug gets a replay fixture. Re-recording a fixture requires a stated reason in the commit ("Pins, re-recording, and cached seeds" below) |
| Save compatibility | `crates/mandate-save/tests/saves.rs` and a file per domain beside it | Built: each migration step (v9 to the current `SAVE_FORMAT_VERSION`) has a test with a hand-made or recorded older payload (recorded saves from v17 to v27 in `crates/mandate-save/tests/fixtures/`, among them the golden `v18_campaign_continued.mndt`), and a shape fingerprint of the state fails the build when the state changes without a format bump. **Not built:** a corpus of real saves; it starts with the M6 testers' saves, after which every released version must load, migrate, and continue deterministically |
| Content | `mandate-cli content validate`, `crates/mandate-content/tests/`, `mandate-cli content doctor` (§5) | Schemas, references, duplicate IDs, ranges, constitution playability, REQ-006 fields, localization keys and their arguments; the condition table (`crates/mandate-content/tests/conditions.rs`); the base pack's bytes are the embedded pack's (`crates/mandate-wasm/tests/embedded.rs`) |
| Protocol contract | Generated TS types plus round-trip tests | Rust ⇄ TS DTO compatibility; protocol version gates |
| Fuzzing (not built yet) | `cargo-fuzz` (nightly) | JSONC content loader, save decoder, protocol decoder |
| Performance (measured by hand; no benchmarks with trends yet) | Playwright timing specs, skipped unless switched on (`web/e2e/startup-timing.spec.ts` with `MANDATE_STARTUP_TIMING=1`, `web/e2e/town-timings.spec.ts` with `TOWN_TIMINGS=<dir>`); the engine's size budget in CI ("Engine download size" below) | Budgets in architecture OVERVIEW §8 |
| Frontend | Vitest, Testing Library, Playwright (mobile emulation, offline, keyboard-only, `--trace off`) | Flows, accessibility, PWA offline, worker error states. Vitest covers the hub (`web/src/hub`: camera, day cycle, pathfinding, town layout, town scene, town map scene, the pixel-art provider and renderers), the engine client, routing, Fluent, persistence, run files, and sheet gestures. `tools/pixelkit` has its own tests (core, pack, boundary, and a golden file) run by `npm run check`. Playwright specs in `web/e2e` (about 60, one a feature: for example `smoke`, `draft`, `walkable-town`, `talk`, `exchange`, `arcs`, `law-marks`, `works-sites`, `player-mark`, `career-card`, `time-skip`, `report`, `run-transfer`, `landing`, `sw-migration`), on a desktop and a phone project; specs that need a world with a feature take its seed from `web/e2e/seeds.ts` |

**Exact-output "golden" tests are limited to determinism.** Balance-sensitive outputs are asserted with **metric bands**, not exact values, so that tuning does not break hundreds of tests.

## 2. CI tiers (DEC-057)

| Tier | When | Contents |
|---|---|---|
| Fast (blocking) | Every PR and push to `main` or `claude/**` that changes more than docs (`.github/workflows/ci.yml`) | `wasm`: the engine built once (cached by its inputs) and held to its size budget. `rust`: fmt, clippy (`-D warnings`), content validation, generated schemas and TS protocol types up to date. `test`: `cargo test` in three groups (worldgen; cli and wasm; the rest), and a check that every crate is in a group. `lab` (release build): `seeds check`, determinism (twice plus save/load/continue), a quick Monte Carlo sweep (8 seeds, 20 years), the bot gates (16 seeds), policy-family coverage and validation item 11 (`policies --coverage --seeds 16`, `policies --check`), the content doctor (report only), native = WASM parity ("Native = WASM parity" below). `web`: typecheck, lint, Vitest, the pixel-art tool's checks (`cd tools/pixelkit && npm run check`), production build, the hub spike build, a site layout and landing-page size check. `e2e`: the whole Playwright suite (Chromium, four shards). `audit`: `cargo audit` and `npm audit` (non-blocking). A push to `main` of a commit that already passed on a branch only builds and deploys |
| Nightly | Scheduled (`.github/workflows/nightly.yml`) | Monte Carlo sweep, 32 seeds by 30 years, for every canonical world and with no scenario; the bot tournament (32 seeds) and a 32-seed `--omniscient` baseline; `audit gate` (non-blocking); `cargo test --workspace --release` with `PROPTEST_CASES=256`. **Not built:** fuzzing, benchmarks with trend tracking, a browser matrix, a save corpus |
| Release (not built yet) | Tag | Nightly suite plus the cross-browser matrix and real-device performance check |

## 3. Simulation lab and canonical worlds (DEC-058)

**`mandate-cli` lab commands** (`cargo run -p mandate-cli -- --help` lists them; each takes `--help`). Built:
- `content validate`, `content schema` and `content doctor` (§5)
- `gen` (seed, size, scenario; `--png` writes a map, `--json` the full world)
- `run` (seed, size, `--turns`, `--days`, `--hash-only`, `--save`)
- `determinism` (twice, and through save/load/continue) and `skip-determinism` (the same through time skips)
- `inspect` (a municipality or region)
- `save-info` (a save file's metadata)
- `replay` (a tester's bug report, rebuilt and checked; see "Reproducing a tester's bug" below)
- `sweep` (seeds × years, parallel across runs, optional `--scenario`; bands and drama floors)
- `bots` (strategy tournament and the gate ladder, per-seed results, `--careers` outcome distributions, `--omniscient`)
- `act-length` (REQ-008: turns per chapter and per act, with and without time skips)
- `story` (a bot career's chapters, decisions, arcs, and facts log; `--metrics` for the director's pacing and variety)
- `routines` (where the town's key people are, part by part, day played by day played)
- `seeds check|refresh` (the cached test seeds, below)
- `trace-econ` (yearly economic diagnostics) and `diff` (two runs' health metrics side by side)
- `audit <topic>` (the simulation audit's experiments, `docs/design/research/SIMULATION_AUDIT.md`; `audit gate` is the nightly's) and `lab` (the experiment runner, by mode: `run`, `twin`, `impact calibrate`, `impact-report`, `fiscal`, `rate-start`, `repetition`, `audition`; `lab --help` says what each takes)
- `arcs grade` (every arc template played by the stand-ins: the scorer's five terms and coverage)
- `policies` (a world's policy-family proposals, `--coverage` over seeds, `--check` on the canonical worlds)
- `sweep` and `bots` take `--set <path>=<value>` and `--grid <path>=<v1>,<v2>,…` over one or two content parameters (DEC-078 decision 2; syntax in `EXTENDING.md`)

Not built yet: `burnin`, `apply-policy`, `trigger`, `report` (CSV and HTML), and `inspect` for entities, places, and cohorts. A causal chain is read in the game ("Why?", `QueryDto::Why`) and in the lab's spine queries, not by a command of its own.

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
| Arcs reaching their turn | Within director budgets (DEC-033, DEC-109) |
| Story density (DEC-033), reported per scenario | Decisions (climax + significant) and minor developments per chapter, the share of chapters with a climax, arcs; no chapter over budget (gate) |
| Turbulent worlds (top-decile volatility) | Present: some seeds must be wild |

**Volatility as a world parameter.** Each world draws an "era" volatility (calm, unsettled, turbulent) that scales exogenous shocks, polarization drift, and hazard trajectories. It is exposed in world setup and difficulty (DEC-038), and it combines with storyteller profiles (DEC-033).

## 5. Game-quality validation (DEC-060)

**Bot players.** Scripted proxy strategies play the first local election across seeds (`bots`) and, with `--careers`, longer careers. The strategies (`STRATEGIES` in `crates/mandate-cli/src/bots/mod.rs`), by class (ENGAGEMENT §2.4, §7.2):
- single verb: `canvass` (campaigns on the ground), `media` (through the press), `asks_only` (only keeps asks);
- blind mix: `mixed` (a blend), `legislator` (bills and policy), `proxy` (the NPC AI drives the player);
- informed (DEC-091): `explorer` (`mixed`, but its first ten turns go on learning the town: it walks every place, greets the passers-by on its ward's streets, reads each ward neighbourhood's worries on the doorsteps, and talks to the people it has only heard of), and its variants `explorer_coalition`, `explorer_legislator`, `explorer_campaigner`, which learn first and then lean on one way of playing;
- probes, outside the class comparisons: `idle` (never acts or answers; the baseline), `explore_only` (only finds out), `corrupt` (mixed play plus every shady option and action; `bots --careers 8` reports its career distribution: elections, scandals, investigations, convictions, prison, careers ended), `directed` (the time-skip proxy alone, by default directives).

**Bots know only what the player knows** (DEC-091; M6_ENGINE_CONTRACTS §1.10). Strategy code reads gated facts (worries, policy support, people, situational policies) only through `mandate_sim::player::knowledge::Knowing`, and lobbies by what the player can see (shown odds, parties, colleagues' memories of the player), never the whip's exact leans (they carry hidden goals). `bots::tests::bots_are_blind_to_what_they_have_not_learned` perturbs truths a bot has not learned and checks that the strategies send identical commands, turn by turn, from the start into the campaign. `--omniscient` (the lab switch) gives every bot's player every subject in detail, for baselines.

**The gate ladder** (`crates/mandate-cli/src/bots/gates.rs`; ENGAGEMENT §7.2). Every rung is computed and printed: `idle_cap` (idle wins at most 15%), `effort_matters`, `exploring_alone_never_wins`, `ladder_rote` (a blind mix beats a single verb), `ladder_learned` (an informed style beats a blind mix), `knowledge_matters`, `skill_gap`, `good_styles_vary`, `corrupt_not_dominant` (at most 10 points above the best honest strategy), `proxy_not_optimal`. `bots` exits non-zero when an **enforced** rung fails: `effort_matters`, `exploring_alone_never_wins`, `ladder_rote`, `corrupt_not_dominant`, `proxy_not_optimal` (`ENFORCED`). The others are report-only until the tuning pass at the end of M6, each with a dated comment giving the figures before and after (AGENT_CONTEXT rule 11; `docs/development/TUNING_QUEUE.md`). CI runs 16 seeds, the nightly 32 (and a 32-seed `--omniscient` baseline, uploaded beside it).

Measured:
- win rate and ending distribution per strategy; any strategy that dominates is flagged;
- estimated run length in turns and chapters, against DEC-005 targets (`act-length`);
- decision density: meaningful choices per chapter (`story --metrics`);
- the player's impact: twin terms of one opening under several decision styles (`lab impact-report`, report only; `docs/design/research/IMPACT_REPORT.md`);
- the rate at which "Why?" explanations can be generated for outcomes (`audit readability`).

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

**Re-recording is legitimate only when a commit changes outcomes, or the state's shape, on purpose** (a balance fix, a new system, a format change with its version bump), and the commit message says why. `scripts/repin.sh` does it in one go: seeds first, then the fingerprint (with the save version beside it), the geography, the fixtures and the spine proof; it runs the tests that read them and prints a table of pin, old value, new value. `scripts/repin.sh --check` changes nothing and exits non-zero listing what is stale; `--wasm` also runs the web pin test (after `scripts/build-wasm.sh`), and `--impact` first refits the impact table (slow). The views the web's components are tested against (the career card, the draft, the pocket, exchange scenes, proposals, interiors, the player's mark) are fixtures written by the views' tests in `crates/mandate-wasm/tests/` with `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`; they move with the content hash, and `web/src/engine/card.parity.test.ts` and `draft.parity.test.ts` check the web reads them as the engine sends them. It refuses a dirty tree unless `--allow-dirty`, never edits an assertion, and does not touch the pixel-art goldens (`UPDATE_GOLDENS=1`). A new pin gets a record switch in the same style (`MANDATE_RECORD_PINS=1` prints `REPIN <name> <value>` and leaves the assertion to the confirming run) and a line in the script.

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
The game downloads and precaches one WASM engine (`web/src/engine/pkg/mandate_wasm_bg.wasm`, names stripped). **Budget: 9.5 MiB (9,961,472 bytes) raw** (9.25 MiB until 2026-12-01, then 10.25 MiB the same day until the content pack was stored deflated: see below; 9.75 MiB for a day on 2026-12-07, when the strike, the heatwave, several works a town and "Why?" on old events took it to 9,964,289 bytes; the engine was 9,284,699 bytes on its own branch after the size pass of 2026-12-07, 9,959,204 by 2026-12-09, and is 8,205,394 since the size pass of that day), enforced twice with the same number: the CI wasm job's "Engine size budget" step fails above it and prints raw and gzipped sizes (also in the job summary), and `maximumFileSizeToCacheInBytes` in `web/vite.config.ts` stops precaching anything larger. `scripts/build-wasm.sh` prints both sizes on every build. Raise the budget and the guard together, in a commit that says what grew and why it must ship.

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

Size pass of 2026-12-07 (`progress/2026-12-07-size-pass-2.md`): a week of features had brought the engine to 9,884,632 bytes raw (2,711,137 gzipped; 9,964,289 in CI). twiggy found the stable sorts the largest item that is not serde (0.84 MB: 146 driftsorts, about 5 KB each, one per element type and comparator, plus the sort and bulk build inside every `collect` into a `BTreeMap` or `BTreeSet`). `mandate_core::StableSort` (`stable_sort`, `stable_sort_by`, `stable_sort_by_key`) sorts with one compiled sort behind `dyn` (insertion up to 20 elements, else a merge sort over indices and an in-place permutation), and `mandate_core::CollectBTree` (`collect_map`, `collect_set`) builds ordered maps and sets by insertion; `map_as_pairs` reads its pairs straight into the map. A stable sort by a total order has one result and a `BTreeMap` one order, so nothing moved: wasm parity, the pins and the state hashes are unchanged. The population apportionment (about 80,000 sorts of 55 in a new game) keeps the standard sort for speed; `mandate-sim/src/arcs` and `politics` were not touched (about 100 KB of their sorts remain). Turn and new game: seed 777 medium in Node, medians (minimums) of ten alternating runs on a loaded 4-core machine:

| Build | Raw | Gzipped | Turn | New game |
|---|---|---|---|---|
| Before | 9,884,632 | 2,711,137 | 170.7 ms (161.2) | 3,685 ms (3,470) |
| `StableSort` at about 110 call sites | 9,418,858 | 2,608,504 | | |
| The apportionment keeps the standard sort | 9,426,082 | 2,609,855 | | |
| **Shipped:** plus `CollectBTree` at about 25 collects and `map_as_pairs` | **9,284,699** | **2,584,331** | 171.2 ms (162.3) | 3,805 ms (3,342) |

New game in CPU time: 3,914 ms before, 3,986 ms after (medians); the difference is within the machine's noise. Budget and guard stay at 9.5 MiB, about 677 KB above the engine. Use `StableSort` and `CollectBTree` in new engine code: each `sort_by` or `collect::<BTreeMap<_, _>>()` costs about 5 KB.

Size pass of 2026-12-09 (`progress/2026-12-09-size-pass-3.md`): two days of features had brought the engine to 9,959,204 bytes raw (2,802,929 gzipped), 2 KB under the budget; every variant added to an internally tagged enum cost about twice its code, and serde's buffered path was 1.99 MB. `mandate_core::internally_tagged!` (`crates/mandate-core/src/tagged.rs`) reads and writes an internally tagged enum without it: the enum derives serde's externally tagged code under `#[serde(remote = "Self")]`; writing turns those calls into the internally tagged ones (the same calls, the same bytes); reading takes the variant from the tag when it is the object's first key (as the engine writes it) and reads the fields straight from the object, and otherwise writes the object again with the tag first and reads that. All 103 internally tagged enums of the engine crates outside `mandate-sim/src/policy` use it; serde's buffered path fell to 0.33 MB (untagged enums, `flatten`, the adjacently tagged `RequestBody`, and the enums in `policy`). One input is refused that serde read: the sequence form (`["end_turn"]`), which nothing writes. The 46 standard sorts left outside `policy` (in `arcs`, `politics` and elsewhere) use `StableSort`, and five more collects `CollectBTree`. Saves, the wire, the schemas, the TypeScript types, the pins and parity are unchanged, and the base engine plays the same 18 parity worlds to the same hashes. Seed 777 medium in Node on the web package, medians (minimums) of ten alternating runs on a loaded 4-core machine; the audition is the `draft` query, six alternating runs:

| Build | Raw | Gzipped | Turn | New game | Save load | Audition, seed 3 small / 11 medium |
|---|---|---|---|---|---|---|
| Before | 9,959,204 | 2,802,929 | 200.9 ms (196.5) | 4,819 ms (4,629) | 379 ms (373) | 4.71 s / 7.53 s |
| Every internally tagged enum in one pass | 8,426,521 | 2,599,117 | | | | |
| plus the 46 sorts through `StableSort` | 8,221,673 | 2,547,479 | | | | |
| **Shipped:** plus five collects through `CollectBTree` | **8,205,394** | **2,543,069** | 202.2 ms (199.6) | 4,828 ms (4,670) | 378 ms (363) | 4.72 s / 7.42 s |

New game in CPU time: 4,759 ms before, 4,804 ms after (medians); all within 1.5%, inside the machine's noise. Budget and guard stay at 9.5 MiB, about 1.76 MB above the engine. Write a new internally tagged enum with `internally_tagged!`, not `#[serde(tag = "…")]`: the serde attribute compiles every type under the enum twice.

To see what grew: `cargo install twiggy`, build with `scripts/build-wasm.sh`, run `wasm-bindgen` on the cargo output without `--remove-name-section`, then `twiggy top -n 40` and `twiggy dominators -d 6 -r 20` on it, and compare with the figures above. A new serde entry point (`from_value`, `from_slice`, a second reader for a type already read from text) or a new internally tagged enum written with `#[serde(tag = "…")]` instead of `mandate_core::internally_tagged!` is the usual cause; so are `flatten` and untagged enums, which read through serde's buffer too.
