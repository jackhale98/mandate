# Mandate — Technical Architecture

**Status:** Accepted by the owner (2026-11-18) as the technical baseline (DEC-040 to DEC-046). Updated 2026-12-02 (the D1 docs pass) to describe the code on `claude/bold-brown-shyeug` (the save format's version is `SAVE_FORMAT_VERSION`, below), including later accepted revisions (DEC-044 rev. 2, DEC-069, DEC-074, DEC-080, DEC-083 to DEC-085, DEC-098, DEC-108 to DEC-115) and DEC-116 and the 2026-12-02 amendments to DEC-109 (built as proposals, accepted 2026-12-09). Where this document and a DEC entry disagree, the DEC entry wins.
**Section numbers are stable:** other documents cite §2 (crates), §3 (determinism), §4 (engine), §4.3 (cross-domain effects), §8 (budgets), and §10 (revisions).
**Planned** marks anything decided but not built yet.

---

## 1. Runtime layers

```text
┌──────────────────────────── Main thread ────────────────────────────┐
│ React + TypeScript UI: screens, sheets, the pocket, place panels    │
│ Canvas 2D: the country map (web/src/map); the walkable town and the │
│   town map (web/src/hub); interiors (web/src/interior)              │
│ UI state (Zustand): screen, view, open sheets, player's walk        │
└───────────────▲──────────────────────────────────┬──────────────────┘
                │ view models / results            │ commands / queries
                │ (versioned JSON protocol)        ▼
┌──────────────────────────── Web Worker ─────────────────────────────┐
│ mandate-wasm: decode → engine → encode; save export and import      │
│ Owns the single authoritative simulation instance                   │
│ A second worker (web/src/hub/town.worker.ts) plans towns and builds │
│ the art pack: presentation only; it never touches the simulation    │
└───────────────▲──────────────────────────────────┬──────────────────┘
                │                                  │ save bytes
┌───────────────┴────────── Rust engine ──────────────────────────────┐
│ mandate-sim (state, systems, scheduler), mandate-worldgen,          │
│ mandate-content, the base pack (deflated in mandate-wasm),          │
│ mandate-save, mandate-protocol, mandate-core                        │
└─────────────────────────────────────────────────────────────────────┘
                │
        IndexedDB (Dexie): run saves, settings; `.mandate` file export/import
```

Rules (brief §13.3; SIM-004, TECH-003):
- The engine crates have no browser dependencies. Only `mandate-wasm` uses `wasm-bindgen`.
- The UI never computes authoritative outcomes. It sends commands and renders view models.
- The engine never produces prose. Views carry facts and Fluent keys (DEC-054).
- The player's **location** (which place they are at) is simulation state, because actions are located (DEC-079). The **walk** between places, and everything on the walkable town screen, is UI state (DEC-009).

## 2. Crate structure (DEC-040)

Eight crates, plus two dev-only crates the tests and the lab share. Each one is justified by a build target, a trust boundary, or an independence boundary.

| Crate | Responsibility | Depends on |
|---|---|---|
| `mandate-core` | Typed `u32` IDs and allocators, `SimDate` and cadences, `Money` (i64 minor units), deterministic math over `libm`, ChaCha RNG streams and keyed access, BLAKE3 stable hashing, serde helpers (`map_as_pairs`) | — |
| `mandate-content` | Content types, JSONC loading with line-accurate errors, schema generation (`schemars`), validation (`validate/`), the one condition language (`condition.rs`), the bundle and its content hash, `load_trusted` (the shipped engine's load, without validation), the base pack as plain text (`embedded` feature, for tests), lab overrides (`--set`, DEC-078) | core |
| `mandate-sim` | State and all domain systems as modules (below), the scheduler, commands, the event log and the causal spine, NPC AI, player actions; `explain` (the content workbench's explanations) behind the `explain` feature | core, content |
| `mandate-worldgen` | Terrain → climate → hydrology → biomes → resources and hazards → settlements → territories → regions → transport → neighbourhoods → districts → places; seeding of every domain; the 20-year **history burn-in** (drives `mandate-sim`); terrain rebuild from the seed on load | core, content, sim |
| `mandate-save` | The save file (header, metadata, compressed JSON snapshot, integrity hash), the JSON migration chain, and the run log beside the state (`runlog`, for bug reports) | core, sim |
| `mandate-protocol` | Commands, queries, and view-model DTOs, `PROTOCOL_VERSION`; generates TypeScript types with `ts-rs` into `web/src/engine/protocol/` (and the dev queries' into `web/src/dev/protocol/` with the `dev-tools` feature) | core, content, sim |
| `mandate-wasm` | Browser adapter: `WasmSession` (request handling, progress callback, save export and import, state hash), panic hook; the base pack stored deflated (`build.rs`, inflated once in `src/embedded.rs`) | core, content, sim, worldgen, save, protocol |
| `mandate-cli` | Simulation lab: `content validate|schema|doctor`, `gen` (with `--png`), `inspect`, `run`, `determinism`, `skip-determinism`, `save-info`, `replay`, `sweep`, `bots`, `act-length`, `seeds`, `story`, `routines`, `trace-econ`, `diff`, `audit`, `lab`, `arcs grade`, `policies` | core, content, sim, worldgen, save, protocol, seeds |
| `mandate-seeds` (dev-only) | Test seeds cached in `tests/seeds.json`: named requirements, their predicates, and the search that finds a seed again when the world moves (TEST_STRATEGY, "Pins, re-recording, and cached seeds") | content, sim, worldgen, protocol |
| `mandate-testkit` (dev-only) | The arc-test harness: a world holding one arc alone, raised, played under a stand-in policy, and met by a scene policy (EXTENDING, "Adding an arc") | core, content, sim, worldgen |

**Domain modules in `mandate-sim`** (each owns one part of `State`, see DATA_MODEL):

| Module | Domain |
|---|---|
| `world` | The generated geography and places (written by worldgen; in play, only `Effect::PlaceStatus` and `Effect::PlaceOpen` change it, §4.3) |
| `population` | Cohorts per neighbourhood (age × class × community, DEC-075), demography, migration (movers settle by the room each neighbourhood's empty homes offer, DEC-116), opinion, party attachment, cohort trust |
| `concerns` | Each town's and neighbourhood's concern levels and salience (DEC-078), and the one ranking of worries (`concerns::ranked`) |
| `economy` | The global cycle, the national macro loop, per-town sectors (a registry with coded drivers, DEC-075), jobs and wages; housing (`economy::housing`: one market a town, its stock, households, vacancy and pipeline kept per neighbourhood, DEC-116, proposed); under three of the sectors, industries with their own demand (`economy::industries`: a product of named factors with exponents in content, external demand summed over the markets registry, prices read through the goods registry, local supply links) and named plants with their review (`economy::plants`: short time, a dated notice, a reprieve or the closure, openings; DEC-110) |
| `finance` | Local, regional, and national treasuries, taxes, grants, appropriations, debt; the fiscal ladder and a takeover by the tier above (`finance::ladder`, DEC-115); money missing from the accounts and its inquiry (`finance::audit`) |
| `environment` | The seeded trajectory, regional resource stocks and pollution, hazards (and hazards the director deferred), per-neighbourhood exposure (`environment::exposure`), repairs |
| `upkeep` | The focus's neighbourhoods' condition and their faults (DEC-114 §3) |
| `policy` | Policy instances (5-state lifecycle), staged procedures, funding, implementation, mechanisms and side effects (DEC-024, DEC-070, DEC-073); policy families (`policy::families`, `resolve`, `drafting`, DEC-092) and works (`policy::works`, DEC-099); the impact estimate (`policy::impact`, DEC-111); a bill brought for a creditor (`policy::tabled`); what the player did for a law (`policy::backing`, read-only) |
| `politics` | Politicians, bodies and offices held by constitution id (DEC-098), parties and factions, elections and polls (`politics::elections`, `politics::parties`), the party line, declared votes, lobbying sway; it also stores `characters` |
| `characters` | Character records for every politician (Principal) and Named people, relationships, favours, memory (DEC-031); Ambient passers-by (`characters::ambient`); NPC goals (`characters::goals`, DEC-032); town character (`characters::town`, DEC-077 §1); daily routines (`characters::routines`), the town calendar (`characters::calendar`), households at their doors (`characters::households`) and familiarity (`characters::familiar`, DEC-114) |
| `narrative` | The director (DEC-033 B; `narrative::director`), chapters, decisions (dilemmas, requests and the arcs' decision beats, DEC-077 §4, DEC-109), the timing of arcs (the lead, the clocks that are its own, when a decision beat is presented, a waiting story brought to a quiet place), the facts log, hidden facts, fairness warnings, exogenous chance requests; `narrative::audit` checks grounding |
| `arcs` | Staged arcs (DEC-109): runs, their casts, stages, beats and exits (`arcs::step`, `beats`, `cast`, `effects`); exchange scenes (`arcs::exchange`, DEC-112); the audition and the opening the draft chose (`arcs::audition`, `arcs::opening`, DEC-101); the scorer (`arcs::score`) |
| `asks` | Asks and promises, and the player's deed log (DEC-097 §2) |
| `media`, `justice` | Outlets, knowledge, coverage, scandals and rumours (DEC-034); investigations, charges, trials and sentences (DEC-006) |
| `act`, `skip`, `proxy`, `legacy`, `endings`, `career` | The act flow (DEC-012, DEC-006): directives and time skips, the player-proxy that plays a skip, the Legacy record, act endings, and the career card (M6 note 23) |
| `standin` | Stand-in players: directive sets that play a career so it can be measured (the arc grader, the audition) |
| `player` | The player's slots, Mandate, pressure tracks, money, filing, location, the knowledge ledger (`player::knowledge`, DEC-091), the ground game's memory (`player::ground`), and where they start (`player::start`); `player::home(state)` and `player::posts(state)` are how other code asks where and what the player is |
| `places`, `visits`, `overheard`, `talk` | Places as the interface (DEC-079): `Location`, what each place offers, routing; the data-driven `visit` verbs; overheard lines; conversations (DEC-093) |
| `condition` | The one condition evaluator (`condition::holds`, DEC-098 §5) |
| `npc`, `actions` | NPC utility AI (DEC-030, DEC-071) and player actions; both run before the calendar advances |
| `spine` | The causal spine (DEC-108): causes on every event and request, threads, the pruning rule, graph queries (§4.4) |
| `engine`, `scheduler`, `systems`, `commands`, `events`, `state` | The engine API, phases and cadences, system registration, commands, the event log, `State` |
| `explain` (feature `explain`) | The content workbench's explanations: the real evaluator's verdict on each condition of an item (dev builds and the lab only) |

Not built yet (**planned**): `organizations` (unions, outlets, firms as actors), regional and national government in play (M7–M8; only the local tier's posts are instantiated, `politics::INSTANTIATED_TIERS`). The constitution is content (`constitution` kind, DEC-017) read by `policy` and `politics`; it has no module of its own.

- **Why `mandate-sim` is one crate:** the domains share one state graph and one scheduler. Splitting them would add interface overhead without real independence.
- **How boundaries are enforced** (DEC-069): each system receives `&mut` access only to its own domain plus a read-only `Reads` view of the rest, so the borrow checker enforces "write only your own domain". Cross-domain changes are typed `Effect`s (§4.3).
- **When to split:** measured compile-time pain, or a module gaining a second consumer.

## 3. Determinism rules (DEC-041)

Enforced by `clippy.toml` (`disallowed-types`, `disallowed-methods`) and by CI tests.

1. **Single-threaded simulation.** No threads in engine crates. The lab runs independent seeds one after another.
2. **No wall clock and no OS entropy** in engine crates (`Instant`, `SystemTime` disallowed). Save timestamps come from the client as metadata only.
3. **Ordered iteration only.** `Vec` with typed indices, or `BTreeMap`/`BTreeSet`. `HashMap`/`HashSet` are disallowed. Maps with non-string keys serialise as lists of pairs.
4. **Numerics:**
   - `Money` is `i64` minor units, with explicit rounding.
   - Population counts are integers, and people are conserved exactly (tested).
   - Continuous quantities are `f32` (most per-cohort and per-person values, to keep saves small) or `f64`, clamped where documented.
   - Transcendentals (`exp`, `ln`, `powf`, trigonometry, `tanh`) go through `mandate_core::math` (`libm`); `mul_add` is disallowed. Integer powers go through `mandate_core::math::powi` (fixed square-and-multiply order): `f64::powi` leaves its rounding to the platform and the optimiser. The lint covers the `f32` forms too (2026-12-02).
   - `max`, `min` and float ordering go through `mandate_core::math::PortableFloat` (2026-12-02): `pmax`/`pmin` take `-0.0 < +0.0` (std `max`/`min` may return either zero, and targets and constant folding choose differently), and `pcmp` is `total_cmp` with every NaN made the one canonical NaN (hardware sets a NaN's sign differently: x86 negative, ARM positive, and `total_cmp` sorts on it). The lint disallows `f32`/`f64` `max`, `min` and `total_cmp` in every crate but the lab (`crates/mandate-cli/clippy.toml`). `clamp` stays std: it is two comparisons, defined on every target. A NaN never reaches a hash or a save as a sign: JSON writes it as `null`.
   - JSON float round-trips are exact (`serde_json/float_roundtrip`), so save → load → continue matches.
5. **RNG:** ChaCha (`rand_chacha`), keyed by the world seed.
   - **Named sequential streams:** worldgen, population, economy, environment, npc, elections, polling, director, dialogue, player, misc. Their states are saved. Three more names, media, asks and policy, are used for keyed draws only (`mandate_core::rng::Stream`).
   - **Keyed access** (`rng::keyed(seed, stream, parts)`) for order-independent draws: lazily updated Named characters, Ambient passers-by, the director, the global cycle, internal polls, scenario offsets. A view never advances a stream.
   - Hashing is a fixed portable function (BLAKE3), never `std::hash`.
   - Nothing that keys a draw or reaches the state depends on the word size: the browser is 32-bit, native 64-bit (`usize::MAX as u64` differs; use `u64::MAX`).
6. **IDs:** typed `u32` newtypes (`RegionId`, `MunicipalityId`, `NeighborhoodId`, `ConstituencyId`, `LinkId`, `PlaceId`, `PoliticianId`, `CharacterId`, `PartyId`, `PolicyInstanceId`, `FamilyInstanceId`, `WorksId`, `PlantId`, `EventId`, `DecisionId`, `AskId`, `ArcId`, `ExchangeId`, `FaultId`) from monotonic allocators, never reused; `MarketId` and `GoodId` are positions in registries that are only appended to. Content IDs are stable string keys (`policy.transit_frequency`).
7. **CI checks:** the same seed and commands give the same state hash twice; native = WASM hash, over new games at both sizes for eight seeds and two played runs, on the web package the app ships and on the Node build; save → load → continue equals an uninterrupted run (`mandate-cli determinism`, `scripts/wasm-parity.sh`).
8. **Scope:** determinism is guaranteed within one (engine, content) version (DEC-074). A save loaded under updated rules continues under the new rules.
9. **On the client:** the town layout (DEC-085) follows the same ideas in TypeScript: keyed seeded streams (`web/src/hub/rng.ts`), no `Math.random`, no clock, no functions that differ between JavaScript engines, and a layout version.

## 4. Simulation engine (DEC-042)

### 4.1 Time
- The base unit is the **day** (`SimDate`). A turn spans a number of days set by the phase (`tuning.turn_days`: campaign 1 week, 3 days in the final stretch; governing 2 weeks locally and regionally, 3 nationally; DEC-012). A turn is played on one day of its span (the day played: the date of the fortnight's main calendar event, else a working day; DEC-114, `characters::calendar`). Time skips run many turns under the player's directives (`skip`, `proxy`).
- Systems declare a cadence (daily, weekly, monthly, yearly). When a turn advances, each system runs once for every boundary crossed.
- Before play, worldgen runs a 20-year NPC-only burn-in (`GamePhase::BurnIn`, DEC-022).

### 4.2 Turn resolution order (WEGO, DEC-012)

Player commands and NPC turns run before the calendar advances. Then the scheduler runs the registered systems in phase order:

| # | Phase | Systems now (`systems.rs`) |
|---|---|---|
| 1 | Commands | Player commands (validated against slots, location, and preconditions), decision answers and deadline defaults (`narrative::resolve`) |
| 2 | NpcActions | NPC turns (`npc`): the player's town every turn, other towns every fourth turn. Then, as each day begins: `arcs.daily`, `arcs.weekly` (staged arcs, DEC-109) |
| 3 | Institutions | `policy.procedures`, `justice.cases` (weekly) |
| 4 | PolicyImplementation | `policy.implementation`, `policy.works` (monthly) |
| 5 | Environment | `environment.effects` (daily: repairs asked for); `environment.drift`, `environment.hazards` (monthly) |
| 6 | Economy | `finance.effects` (daily: treasury changes asked for); `finance.audit` (weekly); `economy.global`, `economy.markets`, `economy.national`, `finance.accrue` (monthly); `finance.budget_year` (yearly) |
| 7 | Population | `upkeep.daily` (daily), `upkeep.monthly`, `population.migration` (monthly), `population.demography` (yearly) |
| 8 | Information | `media.weekly` (coverage, scandals, rumours; DEC-034) |
| 9 | Opinion | `population.coverage`, `population.effects` (daily); `population.concerns`, `population.opinion` (monthly) |
| 10 | Elections | `politics.elections` (daily) |
| 11 | Characters | `characters.effects`, `politics.media_effects`, `player.effects` (daily); `player.monthly`, `politics.monthly`, `characters.monthly`, `policy.families` (monthly); `politics.yearly` (yearly) |
| 12 | Director | `narrative.hidden`, `narrative.requests`, `asks.requests` (daily: a decision or an ask another domain asked for), `narrative.fairness`, `asks.daily` (daily); `narrative.director`, `asks.weekly` (weekly) |
| 13 | Commit | `calendar.year` (yearly) |

**Settle step (recorded 2026-11-19).** After an advance's last day (end of turn, `AdvanceDays`), if effects are still queued, the day's effect appliers run once more on the same date, in schedule order (`SETTLE_APPLIERS` in `engine.rs`): `population.coverage`, `population.effects`, `characters.effects`, `politics.media_effects`, `player.effects`. Effects applied only by monthly systems (`HousingDamage`, `SectorShock`, `PlantRelief`, `Displacement`, `HoodDisaster`) carry to the next advance. Player effects with no player are dropped. It draws no RNG and does nothing on an empty queue, so a turn ends with nothing pending and a save between turns misses nothing. Before this, effects posted late on a turn's last day (e.g. the director's Learn effects for a decision opened that day) were lost. It lives in `engine.rs` (`Engine::settle`). Burn-in does not settle, to keep generated worlds unchanged. Tests: `a_decision_opened_on_a_turns_last_day_teaches_its_cast`, plus determinism and save/load/continue.

Changing this order is a recorded architecture change and needs a determinism test update.

### 4.3 Cross-system effects
- During its phase, a system reads any state but writes only its own domain.
- **The world is no system's domain.** A place closes or reopens through `Effect::PlaceStatus` (DEC-090 D3), and a place of a registry kind a run opens (a club's ground) through `Effect::PlaceOpen`; the scheduler applies both as the day ends (`scheduler::apply_world`): the two effects no domain owns. A plant's closure asks for the first; so does a reopening.
- Anything outside the economy pushes on a plant's review only through `Effect::PlantRelief` (relief on one plant's margin for some months), which the economy applies monthly; arcs read the review through `economy::plants::facts`.
- A cross-domain change is a typed `Effect` (`scheduler::Effect`: housing damage, sector shocks, plant relief and investment, displacement and a neighbourhood's disaster, memories, opinions, favours and their calls, approval and awareness, the player's tracks, knowledge and leads, removal and sentences, perception and valence, repairs, budget lines and treasury levers, inquiries and hidden facts, a measure tabled, an ask offered, an arc opened), applied by the owning domain in its own phase.
- **Every effect is requested with its cause** (S1, the causal spine): the queue holds `Request { effect, cause }`, and `EffectQueue::push(effect, cause)` is the only way in. The applier takes the request with its cause (`Outs::take`) and passes it on to whatever the effect leads to (a sentence's cause is the cause of the prison term). An effect a command applies to its own domain at once (the player's own ledger while talking) is the command's own and needs no request.
- Policy never writes another domain: domains read the active laws' combined `PolicyMods`.
- The director's exogenous requests (`Chance`: hazard holds, a thinner hazard rate, a held recession onset) are posted in the narrative domain and applied, clamped, and logged by environment and economy (DEC-033 B).
- **Staged arcs (DEC-109) are a domain of their own** (`mandate_sim::arcs`, `State.arcs`; design: `docs/design/STAGED_ARCS.md`). An arc is one matter in one jurisdiction: a cast bound to real people and places, a stage, a clock, a heat and marks. Its step reads every other domain through `Reads` and writes only `ArcsState`. Whatever a beat, a stage or an exit changes elsewhere is a request its owner applies: `Opinion`, `Favour`, `Repay`, `CallIn`, `Record` (characters and politics), `Approval`, `Awareness`, `Displacement` (population), `PlayerTrack`, `Learn` (the player), `Recovery` (the environment: repairs run faster for a while), `Budget` and `Treasury` (finance: a change voted into the jurisdiction's next budget, applied as its budget year turns; an asset sold, a bailout, money recovered), `Inquiry` (finance: an inquiry into money missing from the accounts), `Surface` (the media: a hidden fact aired in public runs as a story), `PlantRelief` and `Investment` (the economy), `Table` (policy: a measure brought before the body for a creditor), `PlaceStatus` and `PlaceOpen` (the world, above) and `OfferAsk` (the asks offer a template from the run's cast person). A decision beat is not a request: the run lists it in `open`, and the director, which reads `ArcsState`, presents it. The step runs first in the day, so each request is applied by its owner's system the same day; one for a monthly applier is kept in `ArcsState::deferred` until the month turns, so a save between loses nothing. A beat the player takes with a command (a visit, a reply in a conversation, a round of an exchange scene) is the arcs' own command: it writes `ArcsState` and applies its requests at once through the owners' functions, as the asks' commands do. Transitions read; beats write: nothing a player picks names a stage or an exit.
- **Exchange scenes (DEC-112)** are an arc's turn played as a scene of a few rounds (a debate, a negotiation, a hearing, a public meeting; `arcs::exchange`, content `content/base/exchange.jsonc`, design `docs/design/EXCHANGE_SCENES.md`). A scene under way lives on its run (`ArcRun::exchange`) and never spans a turn; finished scenes are kept on the run (`ArcRun::played`) for the edges that read their outcome (`arc_scene`).
- **The director times arcs and nothing else** (DEC-109, DEC-033 B; `narrative/director/arcs.rs`, `narrative/offered.rs`, `arcs/step.rs`). It writes only the narrative domain; the two powers that touch a run (a placed clock, an arrival at a quiet place) are carried out by the arcs' own step (`arcs/step.rs`) by rules of the director's content (`director.jsonc`), with keyed draws. Its five powers (STAGED_ARCS §3), each logged as a `DirectorIntervention`:
  1. which running arc leads the chapter (`Chapter::lead`; its turn, the first stage marked `climax` the run enters, is the chapter's climax; the director never picks the previous chapter's turn again);
  2. a clock the template marks `placed`, drawn by the run's own keyed draw inside the chapter's climax window where the content's range allows;
  3. the arrival of a waiting story at a quiet place: a focus jurisdiction with no live run for `director.quiet_arc_turns` turns has the best story waiting out its stagger raised at once (`arc_quiet`), and an `opportunity` template, which the weekly step never raises on its own, waits in `ArcsState::waiting` (with no day of its own, `ArcWait::ROOM`) for as long as its `raise` holds and arrives only there (`arc_opportunity`; the opportunity half is a DEC-109 amendment proposed on 2026-12-02);
  4. hazard holds and discovery dates (`Chance`, above);
  5. which of the decision beats the runs ask for are open, and when.

  Every other rule still holds when it acts (the cap, cooldowns, the cast, `given`): it never raises a run whose `raise` does not hold, takes an edge or picks an exit. The window and the profile are the same with the spotlight on or off, so the spotlight moves no clock; with the spotlight off every run ends as it does when the player lets everything pass. Storylines were a second staged machine in the narrative; they are arcs now, and that machinery is gone. Standing arcs (the yearly budget round, the rival in a campaign) are raised by the calendar, so a calm town's chapter still has a turn; the climax fallback is deleted.
- **Places for arcs.** `director.arcs_active` caps the runs a jurisdiction holds at once, not counting standing arcs; a run holds a place against a template only if it ranks as high, so a template of `rank: "crisis"` may be raised beside full places and a crisis holds a place against a matter (DEC-109, amended 2026-11-26). A run resting in a stage marked `aside` (a matter waiting on the world, such as the favour's reminder) holds no place until it moves on (STAGED_ARCS correction 39; recorded there as a proposed DEC-109 amendment, built).

### 4.4 Event log and causality
- The log is the causal spine (S1; `docs/design/CAUSAL_SPINE.md`, `mandate_sim::spine`). A `DomainEvent` carries a kind, a date, and `causes`, never empty: typed links to earlier events (`caused`, `continues`, `prompted`, `revealed`, `ended`) and roots (the player's act, someone's own choice, a scheduled process, a named pressure, worldgen, an explicit exogenous mark, or `unknown` for an event from before the spine). This is bookkeeping, never inference: continuous effects are attributed offline by the lab's twins.
- **Threads.** Events about one matter (a bill, an ask, a case, a recession, an arc run) share a thread; the log links each to the one before it, so a site names only the root and links across threads. An arc run's thread (`Thread::Arc`) opens with `ArcRaised`, whose cause is the event that made its `raise` true (a flood's strike); each stage entry continues it, each beat notes it, and the exit closes it.
- **Queries** (`spine::graph`, depth-limited, deterministic): the chain from an event back to its roots, the consequences of an event within N links, the nearest player act behind an event, and patterns of kinds along a chain (the base for story sifting). Nothing in the simulation reads a cause: the spine changes no outcome (pinned by `lab/proof.rs`).
- **The bound.** About monthly, as a turn ends, events leave by age and salience (bookkeeping a year, routine four, notable twelve, landmarks never), except what live state holds (a law in force, an open ask, decision or case, a running crisis, the Legacy record), what a system that reads the log forward has yet to read (the director waits while the player is in prison, then reads the whole term), and everything a kept event descends from: a link in the log always points into the log. A hard cap (6,000) is the backstop; past it the unread go last, oldest first. Pinned events are landmarks (`RulesUpdated`, the game's start, the player's own scandals and cases).
- The log feeds news lines, memories, "Why?" (`QueryDto::Why`), credit and blame, summaries and Legacy. The narrative domain keeps its own bounded facts log for the director.

### 4.5 Commands and queries
- **Commands** mutate state and are deterministic (`CommandDto` in `mandate-protocol`, `Command` and `PlayerCommand` in `mandate-sim`): `EndTurn`, `AdvanceDays`, `DraftPolicy`, `AmendPolicy`, `DraftFamily`, `IntroducePolicy`, `WithdrawPolicy`, `Act` (lobby, trade a favour, town hall, press, canvass, a doorstep, fundraise, rest, advertise, casework, a `visit` verb, and the shady actions; optionally late at night), `File`, `CastVote`, `MoveTo`, `Go` (move, then act: auto-routing), `Meet`, `AnswerDecision`, `Talk`, `RespondAsk`, `Promise`, `ArcExchange` (a round of an exchange scene), `NotebookSeen`, `SetDirectives`, `Skip` and `CancelSkip` (time skips), `StepAway` (ending a run by choice). `LabSectorShock` is lab-only. Starting play is a request of its own (`NewGame`, `ChooseOpening` for an opening of the draft, `StartFromCode` for a world code).
- **Queries** are read-only and return per-screen view models (`QueryDto`): among them `Overview`, `Office`, `Campaign`, `Map`, `Municipality`, `Pocket`, `Town`, `TownState`, `TownGeography`, `Place`, `Character`, `Decision`, `Story`, `Newspaper`, `Notebook`, `Talk`, `Door`, `Asks`, `People`, `Arc`, `ArcExchange`, `Draft`, `TermReview`, `SkipSummary`, `Legacy`, `CareerCard`, `Why`, `Locale`, `Scenarios`, `Diagnostics`; `DevCatalog` and `DevExplain` with the `dev-tools` feature only. The engine decides information depth by place (DEC-079) and by what the player knows (the knowledge ledger, DEC-091): exact figures at the right place, coarse ones in the pocket.
- The protocol never ships the whole state to the UI.

## 5. Worker protocol (DEC-043)

- **Request:** `{ protocol_version, request_id, body }`, where `body` is `new_game`, `choose_opening`, `start_from_code`, `command`, or `query`. **Response:** `{ request_id, result: ok { body } | err { code, message } }`. A version mismatch is refused.
- **Types:** the Rust DTOs in `mandate-protocol` (one module a screen or subject: `views`, `office`, `campaign`, `map`, `places`, `characters`, `narrative`, `town`, `pocket`, `notebook`, `talk`, `arcs`, `exchange`, `draft`, `card`, `mark`, `law_marks`, `why` and others in `crates/mandate-protocol/src/`) are the source of truth; `cargo test -p mandate-protocol` regenerates the TypeScript types, and CI fails if they are stale.
- **Encoding:** JSON. A binary encoding is only worth it if profiling shows a need.
- **Progress:** world generation and the burn-in report `(stage key, fraction)` through `setProgress`. Cancellation at safe points is **planned**.
- **Serial:** the worker (`web/src/engine/engine.worker.ts`) handles requests strictly in arrival order. `web/src/engine/client.ts` is the typed client; save bytes travel through `exportSave`, `importSave`, and `readSaveMeta`.

## 6. Persistence (DEC-044 rev. 2, DEC-052, DEC-074, DEC-082)

- **Save file** (`mandate-save`): `MNDT` magic, format version, metadata length, metadata JSON, then the DEFLATE-compressed JSON snapshot of `State`. The metadata (run id, revision, parent revision, device id, saved-at, engine version, content hash, protocol version, run mode, seed, date, turn, payload BLAKE3 hash) is readable without inflating the payload.
- **Format version:** `SAVE_FORMAT_VERSION` in `crates/mandate-save/src/lib.rs` (the one place it is stated; its doc comment lists what each version from v18 added). A shape-fingerprint test (`crates/mandate-save/tests/saves.rs`) fails if the serialised state changes without a bump. Migrations are JSON-level steps, one per version from v9 to the current one (`mandate_save::migrate`); a save older than v9 is refused with a clear message. DEC-074 says format changes ship with migrations from M6; before release (owner, 2026-11-24) a step is written when it is cheap (defaults, a rename, state regenerated from the seed), and otherwise the save is refused (AGENT_CONTEXT rule 9). Every bump so far has a step.
- **The run log** (`mandate_save::runlog`, v19) sits in the save beside the state, never in it: every command since the new game and the state hash after the new game and every turn, for bug reports (TEST_STRATEGY, "Reproducing a tester's bug"). The game never replays it.
- **When:** a full save after every player command (about 90 ms) and at every turn end. There is no command log and no replay (DEC-074).
- **Loading under updated rules** (`Engine::from_state`): if the content hash or engine version differs, `missing_references` lists rules the save needs that no longer exist (its constitution, policy templates and families in use and the options a family bill chose, scenario, sectors, industries and the products plants make, markets, attitudes, communities, posts the constitution lacks, characters' traits and occupations); any missing reference refuses the save with their names. Otherwise a pinned `RulesUpdated` event records the change, and the state is brought in line with the registries:
  - sectors, attitudes, and communities are re-keyed by id (the save records `sector_keys`, `attitude_keys`, `community_keys`); new entries start without randomness (empty, or at their seed mean);
  - industries are re-keyed the same way (`economy::industries::remap`); markets and goods the content adds are appended; a state with no industries (a save from before them) gets each split sector shared among its industries by the siting function a new world uses, and named plants at the works its towns already have, with every sector total unchanged;
  - concerns and town characters are derived and recomputed when their registries differ;
  - characters gain records missing from older saves; pending decisions whose templates were removed lapse, and an arc run whose template was removed ends at its next step; open proposals of a removed or disabled policy family lapse (`policy::families::on_load`); the player's ledger and outlets are brought up to date (`player::knowledge::on_load`, `media::on_load`); the turn's day played is chosen again if it no longer falls in the turn.
- Terrain is not saved; it is rebuilt from the seed and scenario on load (DEC-068).
- **Web storage:** `SaveStore` (`web/src/persistence/saveStore.ts`) over Dexie (`indexedDbStore.ts`): runs and settings. The store has a table for Story-mode chapter checkpoints; the app does not write them yet (**planned**). A meta save (DEC-039) is **planned**.
- **Export and import** (DEC-082): one `.mandate` text file per run (magic line, JSON header with checksum, base64 save). Import validates before storing; an older revision of an Ironman run is refused, an older Story run is added beside the current one. On the title screen's run list.

## 7. Frontend (DEC-045)

| Concern | Choice |
|---|---|
| Language and build | TypeScript 6 (strict), Vite 8 |
| UI | React 19 |
| UI state | Zustand (`web/src/state/gameStore.ts`); no mirrored simulation state |
| Map and town | Canvas 2D (map since M1; town per DEC-080). PixiJS is only a dev dependency of the renderer comparison spike (`web/spikes/hub`) |
| Persistence | Dexie (IndexedDB) |
| PWA | vite-plugin-pwa (Workbox), scoped to `play/` |
| Text | Fluent (`@fluent/bundle`), messages from the content pack's `locale/en/` |
| Tests | Vitest, Testing Library, Playwright (desktop and phone projects, `--trace off`) |

**App structure (`web/src/`):**
- `screens/`: `Title` (a one-button new game, saved runs, export and import, settings), `Draft` (the draft of openings as front pages, DEC-101 §3), `Game` (the bar with date, slots, money and mode; the main view; the sheets), `Town` (the main screen: the walkable street full screen, with the town map and the country map as a full-screen overlay), `PlacePanel` (what a place offers: actions, verbs, its data service, "People here", decisions waiting there).
- **The main view is the street** (DEC-088): `components/TownStreet.tsx` draws the town with the hub renderer (`hub/`, §12) in the pixel-art pack; tapping a building walks the player there, and a place with an interior is entered from its door (`interior/`: the room, its people and hotspots, from the engine's place view). The town map (`components/TownMap.tsx`, with its layers in `components/townmap/`) and the country map (`components/CountryMap.tsx`, `map/`) open over it. Both pictures come from one layout v2 plan made in the town worker (`components/useTownLayout.ts`). Every place is also reachable from the pocket's Places tab (DEC-051: nothing only by walking).
- `components/`: the **pocket** (`Pocket.tsx`, `PocketTabs.tsx`; Today and the Notebook, DEC-113: `notebook/`, `asks/`, the town card `TownCard.tsx`); **sheets** over the town: `DecisionSheet`, `CharacterSheet`, `StorySheet`, `ArcSheet` (a story and where it stands), `talk/TalkSheet.tsx` (conversations), `doors/DoorSheet.tsx`, `exchange/SceneSheet.tsx` (exchange scenes), `proposal/ProposalSheet.tsx` (policy families), `why/WhyPanel.tsx` ("Why?", the causal spine); the act flow (`act/`: `TermReview`, `SkipSummary`, `Epilogue`); the career card and stepping away (`card/`); `TurnPassage` (the turn's passage and "Your mark"); `Desk` and `Chamber` inside place panels; `CampaignCards` and `ElectionCharts`; `Newspaper`; `settings/`; `report/` (Report a problem); `Brand` (logo and loader, DEC-081); `RunTransfer` (DEC-082).
- `places/labels.ts`: place names and icons; `state/routing.ts`: the client side of auto-routing; `i18n/`: Fluent, and the formatting of numbers in arguments (`fluent.ts` `fluentArgs`).
- `engine/`: worker, client, generated protocol types (`engine/protocol/`), and the WASM build (`engine/pkg/`, generated by `scripts/build-wasm.sh`).
- `dev/`: the designer page (`?dev=1` under `npm run dev`, with a `dev-tools` engine; EXTENDING, "Checking your content").

## 8. Performance budgets (DEC-046) and measurements

| Metric | Target | Measured (latest) |
|---|---|---|
| WASM download | < 3 MB gzipped | 9,765,277 bytes raw, 2,672,426 gzipped (2026-12-02, after housing by neighbourhood); CI's wasm job holds the raw file to 9.5 MiB (TEST_STRATEGY, "Engine download size") |
| New game (worldgen + burn-in) | < 10 s on a mid-range phone, with progress | Medium world with 20 years of history: about 0.83 s native, 1.2–3 s in the browser (DEC-072, BALANCE_LOG) |
| End turn (typical) | < 300 ms | 60 medium turns about 1.0 s native |
| Save | — | About 90 ms per full save (DEC-074) |
| One-year time skip | < 3 s | Built (time skips, M6); not yet measured against the budget |
| Run save size | < 5 MB compressed | — |
| Hub scene | 60 fps desktop; ≥ 30 fps mid-range phone | Canvas 2D: 40–60 fps on an emulated phone with the CPU slowed 4× (DEC-080); 58–60 fps with 30 townsfolk and the pixel-art pack (P0); worked well on the owner's phone |
| Town layout | — | 15–25 ms per town on a desktop, under 80 ms on a slowed phone (DEC-085) |

A formal re-baseline is part of the M6 performance pass.

## 9. Dependency policy

- Permissive licenses only (MIT, Apache-2.0, BSD, Zlib). CI's `audit` job runs `cargo audit` and `npm audit` (non-blocking: `continue-on-error`); `cargo-deny` (licences) is **planned**, and new dependencies are reviewed by hand meanwhile.
- Every new dependency needs a justification in the PR (brief §25.4); significant ones get a DEC entry.
- The engine crates must build for `wasm32-unknown-unknown`. The toolchain is pinned in `rust-toolchain.toml`.
- `tools/pixelkit` has no runtime dependencies (§13).

## 10. Brief proposals revised by this baseline, and later revisions

| Brief proposal | Revision | Reason |
|---|---|---|
| ~15 domain crates (§21) | 8 crates, with domains as modules inside `mandate-sim` | Avoids trivial crates; boundaries are enforced in-crate |
| `uuid` or `ulid` for IDs (§20.1) | Typed `u32` monotonic IDs | Deterministic, compact, single world |
| Independent RNG streams only (§14.2) | Streams plus keyed access | Order-independent lazy evaluation (DEC-018) |
| Manual saves and multiple slots (§16.1) | Ironman autosave; slots are concurrent runs; Story-mode checkpoints | DEC-008 |
| Save DTOs separate from internal structs (§16.2) | A versioned JSON snapshot with JSON migrations and a shape-fingerprint test | DEC-044 rev. 2 |
| A command log beside the snapshot | A full save after every action; no replay | DEC-074 |
| A grep-based architecture test | Compile-time domain write isolation | DEC-069 |
| PixiJS "if justified" (§15.3); provisional default in this baseline | Canvas 2D for the map and the town | DEC-080 |

## 11. Site and hosting (DEC-064, DEC-083)

- GitHub Pages, deployed from `main` by the CI workflow. One build variable, `MANDATE_BASE` (default `/mandate/`), sets every path; `/` serves from a root domain.
- **Layout:** the landing page at the base (`https://jackhale98.github.io/mandate/`), the game at `<base>play/`, the town prototype unlinked at `<base>spike-hub/`.
- **Landing page** (`web/landing/`): plain HTML, CSS, and about 1 KB of TypeScript, its own Vite build into `dist/`; the app builds into `dist/play/`. Images are captured from the running game (`web/landing/scripts/`). It reads the game's IndexedDB read-only to offer "Continue your run". CI checks a 60 KB gzipped budget. A refresh with the walkable town is **planned** for M6.
- **Service workers:** the game's worker is at `play/sw.js`, scoped to `play/`. A retiring worker at the old `<base>sw.js` moves installs from before DEC-083 to the new layout; it must stay in the build while old installs may exist.
- Moving to a custom domain needs players to export their runs first (IndexedDB belongs to the origin), which DEC-082's files make possible.

## 12. The walkable town (DEC-080, DEC-085, DEC-088, DEC-090)

Built in `web/src/hub/` and used by the app's main screen (`components/TownStreet.tsx`, §7); the prototype at `spike-hub/` still builds from it.
- **Layout v2** (`hub/layoutV2/`, DEC-090): `planTown(geo, seed, recipe)` lays out a town's static plan from the engine's town geography (`TownGeography` query) and the layout registries (EXTENDING, "Adding a district type"), and `dressTown(plan, state)` dresses it for the current state (`TownState`: faults, disasters, law marks and works sites, closed places); `layoutTownV2` does both. Pure and versioned (`LAYOUT_VERSION` 2 in `townLayout.ts`, which keeps the shared map model); tests pin plan and dress hashes of committed engine fixtures (`hub/layoutV2/__snapshots__`). The town worker (`hub/town.worker.ts`) plans towns off the main thread, cached by the town, the layout content hash, the version and the run seed (`hub/townPlanCache.ts`). **Planned:** the run records the layout version and the registry entries a plan used, and reserves plots for places added during a run (DEC-085; `registry.ts` already returns those entries).
- **What the street shows** is decided by the engine and drawn by the client (DEC-054): faults and disasters at their spots, the law marks a law leaves (`TownLawMarkView`: works by stage, building sites, notices, shop fronts, planters, a stop's timetable, clinic hours; `mandate-protocol/src/law_marks.rs`) and works sites laid on the plan (`hub/layoutV2/worksSites.ts`).
- `pathfinding.ts` (8-direction A*, pedestrian costs, string-pulling, tap targets), `camera.ts` (pinch, pan, wheel, eased limits), `townScene.ts` (the player and townsfolk as UI state), `townInput.ts` (adapters from protocol views), `townMapScene.ts` and `townMapView.ts` (the town map overview).
- `render/`: the Canvas 2D renderer (`townRenderer.ts`: chunks baked lazily into an LRU, sun-following shadows, per-frame walkers, lit windows and lamps; `townMapRenderer.ts` for the map). Art sits behind `ArtProvider` (`render/art.ts`), with two implementations: `PlaceholderArt` (drawn in code; the default of `hubView.ts` and the tests) and `pixelkitArt.ts` (the pixel-art tool's pack, which the app uses; works sites through `worksArt.ts`).
- `dayCycle.ts` and `turnClock.ts`: the light, graded through keyframes and following the turn's slots; `hubView.ts`: the DOM controller (canvas at CSS resolution, HTML labels over it, sleeps when idle).

## 13. Pixel-art tool boundary (DEC-084)

- `tools/pixelkit/` (working name; MIT OR Apache-2.0; TypeScript; no dependencies): `src/core` (palette, compositor, autotiling, hashing, lints, serialisation), `src/runtime` (what the game imports), `src/cli` and `src/node` (sheets, PNG output), and Mandate's art pack in `art/mandate/` (all rights reserved).
- **Hard boundary,** enforced by `test/boundary.test.ts`: the core and runtime import nothing from the game or from `art/`, and use no DOM, clock, or randomness. The game imports the runtime and the pack (`web/src/hub/render/pixelkitArt.ts`); the prototype's Vite config builds the pack at build time.
- Checked in CI (`cd tools/pixelkit && npm run check`: typecheck and tests, including golden pixel hashes).
- The app draws the street, the interiors and the town map with Mandate's pack (`art/mandate/`). **Planned:** character appearance as a content registry (P1's remainder, DEC-098 §4; M6_CHECKLIST) and the spin-out to its own repository (P3).
