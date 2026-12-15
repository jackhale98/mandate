# Mandate — Core Data Model

**Status:** Describes the state on `claude/bold-brown-shyeug` as of 2026-12-15 (save format v65), derived from `crates/mandate-sim/src`. Field lists name the main fields, not every one; the Rust types are the source of truth. **Planned** marks entities that are decided but not built.
**Conventions (DEC-041):**
- Typed `u32` IDs, monotonic and never reused.
- Content references use stable string keys (`ContentKey`, for example `sector.retail`).
- Money is `i64` minor units; counts are integers; continuous values are `f32` or `f64`, clamped.
- Collections are `Vec` indexed by ID, or `BTreeMap` (serialised as lists of pairs when keys are not strings). No hash maps in state.
- Vectors "in registry order" follow the content registry's load order; the state records the keys it was built with, so content can add or reorder entries (DEC-075).

## 0. `State`

`State` (`state.rs`) is everything a save holds and everything the state hash covers. Each domain is written only by its own systems (OVERVIEW §2, §4.3).

| Field | Type | Owner |
|---|---|---|
| `meta` | `WorldMeta`: seed, `WorldParams` (size; scenario id, DEC-078), constitution key, content hash, engine version, start date | engine |
| `calendar` | `Calendar`: date, turn, phase (`BurnIn`, `Campaign`, `Governing`), act, chapter | engine |
| `rng` | `RngStreams`: the world seed and one ChaCha state per named stream | engine |
| `world` | `World` (§1) | worldgen (read-only in play) |
| `events` | `EventLog` (§7) | engine |
| `population` | `PopulationState` (§2) | population |
| `economy` | `EconomyState` (§2) | economy |
| `finance` | `FinanceState` (§3) | finance |
| `environment` | `EnvironmentState` (§2) | environment |
| `politics` | `PoliticsState` (§4), which also stores `CharactersState` (§5) | politics, characters |
| `policy` | `PolicyState` (§3) | policy |
| `player` | `Option<PlayerState>` (§5); `None` during the burn-in | player |
| `narrative` | `NarrativeState` (§6) | narrative |
| `media` | `MediaState` (§6.2): outlets, knowledge, stories, scandals, rumours (DEC-034) | media |
| `justice` | `JusticeState` (§6.2): cases and bars from office (DEC-006) | justice |
| `asks` | `AskState` (§6.3): asks, promises and the player's deed log (DEC-097 §2) | asks |
| `act` | `ActState` (§6.4): directives, time skips, the Legacy record, the act's ending (DEC-012, DEC-006) | act |
| `arcs` | `ArcsState` (§6.1): staged arcs (DEC-109). Not written while empty, so a game no arc has touched hashes as it did before arcs existed | arcs |
| `upkeep` | `UpkeepState` (§2): the focus's neighbourhoods' condition and their faults (DEC-114 §3). Not written while empty | upkeep |

The terrain raster is not in `State`: it is rebuilt from the seed and scenario on load (`rebuild_terrain`), checked by a terrain hash (DEC-068). The run log (every command and checkpoint hash, for bug reports) sits beside the state in the save, never in it (§8).

**The player's place in the world.** `PlayerState` still stores `municipality` and `ward`, but new code asks `mandate_sim::player::home(state)` (the home town), `player::posts(state)` (the posts held) or `State::focus()` (the jurisdictions simulated in detail, DEC-098), never the fields.

## 1. World and space — `world.rs`

| Entity | ID | Main fields |
|---|---|---|
| `World` | — | `geo` (raster size, km per cell, prevailing wind, terrain hash), capital, regions, municipalities, neighbourhoods, constituencies, transport links, places |
| `Region` | `RegionId` | name, capital, municipalities |
| `Municipality` | `MunicipalityId` | name, region, `SettlementClass` (metro, city, town, rural), centre cell, coastal / river / port flags, neighbouring towns, neighbourhoods, places, `GeoProfile` (climate, resources, hazard exposure, dominant biome) |
| `Neighborhood` | `NeighborhoodId` | municipality, name, `NeighborhoodKind` (core, inner, waterfront, industrial, suburb, rural), adjacency. Residents live in `population`, not here |
| `Constituency` | `ConstituencyId` | tier (local, regional, national), jurisdiction, number, neighbourhoods (contiguous, population-balanced) |
| `Jurisdiction` | — | a government's territory at any tier: `municipality { id }`, `region { id }` or `nation` (DEC-098). The key for state that belongs to a town, a region or the nation (posts, bodies, offices); `Area` (`hood`, `constituency`, `in { at }`) says where an effect applies. Physical things in a town keep `MunicipalityId` |
| `TransportLink` | `LinkId` | two towns, mode (road, highway, rail), length, travel cost, cell path |
| `Place` | `PlaceId` | `PlaceKind` (24 kinds: town hall, council chamber, diner, market, school, clinic, community centre, park, news office, party office, union hall, business association, factory, port, farm, mine, mill, hotel, university, tech campus, regional assembly, parliament, executive residence, and the club, which worldgen never places and a run opens), municipality, neighbourhood, name, `status` (open or closed: `Effect::PlaceStatus`), `opened` (the day a run opened it: `Effect::PlaceOpen`). What a kind offers comes from the `places` registry (DEC-079) |

The street plan of a town is not engine state: the client derives it from the `Town` view, the world seed, and a layout version (DEC-085).

## 2. Society — `population`, `economy`, `environment`

| Entity | Where | Main fields |
|---|---|---|
| `PopulationState` | `population` | `attitude_keys`, `community_keys` (registry keys the state was built with), `hoods` (one `HoodPop` per neighbourhood), demography history, `concern_keys`, `town_concerns` (one `TownConcerns` per municipality) and `hood_concerns` (per neighbourhood, derived), `hood_impact` (a disaster's relative hit), `displaced` (residents staying away from a damaged neighbourhood), `flows` (each town's moves over the last year, DEC-106), `heat_deaths_ytd` (deaths from heat this year, added to the year's record; absent while none, save v45) |
| `HoodPop` | per neighbourhood | children (and `children_by_community`, empty while there is one community), `cohorts` indexed by `cohort_index(age, class, community)` |
| `Cohort` | per neighbourhood × age band (4) × income class (3) × community | count; `attitudes` (registry order); trust in the town hall (moves with the town hall's record against the nation's and its scandals; turnout reads it as duty, audit fix 7); turnout; approval of the local government; awareness and approval of the player; party attachment per party; last turnout (habit) |
| `TownConcerns` | per municipality | a level per concern and a salience per attitude (mean 1), recomputed monthly (DEC-078 decision 3) |
| `EconomyState` | `economy` | `sector_keys`; `industry_keys`; `market_keys`, `markets` (`MarketState`: access, an index per industry) and `good_keys` (appended to, never reordered: `MarketId` and `GoodId` are positions); `plants` (`Plant`, by `PlantId`) and `plant_ids`; `Global` (demand, recession, commodity prices, a recession the director holds); `National` (price level, inflation, policy rate, output gap, unemployment, GDP, productivity, history); `munis` |
| `IndustryState` | per municipality and industry it has (DEC-110) | `k` (registry index), `small` (unnamed firms' capacity), `capacity` (`small` plus open plants), jobs, wage, productivity, `trend_jobs` (ten-year average), `factors` (smoothed log of each demand factor: who to blame), `boom`, baseline jobs |
| `Plant` | `economy.plants` | id, municipality, place, industry, product, good, name in parts (`PlantName`: form and stem), capacity, margin, founded, `PlantStatus` (running, short time since, under notice with `closes_on`, closed since with the weakest factor), the review's counters, relief. Closed plants keep their record; a works that reopens is a new plant at the same place |
| `MuniEcon` | per municipality | one `SectorState` per sector (capacity, jobs, wage, productivity, `trend_jobs`; a split sector's is the sum of the town's industries in it, written only by `industries::write_totals`), `industries`, `prospect` (the investment pool), `last_notice`, labour force, unemployment, employment and income by class, consumption, output, `Housing` (stock, prices, rents, pipeline; `hoods`), attractiveness, active sector shocks, months since a disaster, monthly history |
| `HoodHousing` | per neighbourhood, in `Housing::hoods` (DEC-116; the town's stock, households, pipeline and starts are their sums) | neighbourhood id, stock, households (the town's, by its adults), vacancy, pipeline, last starts, public starts, `public_share` (its share of the homes of the town's programmes with no `area`). Rent and price stay the town's |
| `EnvironmentState` | `environment` | `Trajectory` (warming, drying, storminess), one `RegionEnv` per region (temperature anomaly, water, mineral, timber and fish stocks, pollution, storm multiplier), disaster count, hazards deferred by the director (`DeferredHazard`: town, `HazardKind`, severity, date drawn), per-neighbourhood hazard `exposure` and unrepaired `hood_damage`, `repairs` (repair boosts asked for: an arc's `recovery`), `heat` (spells of heat, at most one a town: forecast, on, or over within 60 days, with the care given and, once over, the toll; absent while none, save v45) |
| `UpkeepState` | `upkeep` (DEC-114 §3) | `hoods` (one `HoodUpkeep` per focus neighbourhood: its condition), `faults` (`Fault`: id, kind, neighbourhood, spot, opened, `FaultStatus`, expedited by casework), id allocator. Not written while empty |

## 3. Government — `policy`, `finance`, constitution content

| Entity | ID | Main fields |
|---|---|---|
| Constitution | content key in `meta.constitution` | Not state: a content definition built from primitives (DEC-017): bodies (with a member word, seats, workplace, optional own calendar, and what its decision rules are taken of, `counts`: its seats or the ballots cast; owner, 2026-12-15: a player who has not declared a vote is absent), offices (with term limits, workplace and optional own calendar), powers, decision rules, constituencies, staged procedures (`ordinance` and `budget` are a contract with the engine: law-making's legislature and executive are read from them), election calendars, a tier's `balanced_budget` and `insolvency` (who takes over a town that cannot pay, DEC-115), and the `career` ladder (summit and acts). Politicians hold its posts by id (DEC-098). The Federal Presidential archetype ships; regional and national tiers are defined but not simulated yet (only the local tier's posts are instantiated, `politics::INSTANTIATED_TIERS`) |
| `PolicyState` | — | id allocator, `instances`, one `Agency` (competence) per municipality, `families` (`FamilyState`, DEC-092: each focus jurisdiction's deck, the proposals open (`FamilyInstance`: family, jurisdiction, slot bindings, sponsors, status, drafts), lapsed ones, `family_keys`), `works` (`WorksState`, DEC-099: `WorksProject`s with kind, the law and family, jurisdiction, site and neighbourhood, sponsor, progress, condition, `stage`) |
| `PolicyInstance` | `PolicyInstanceId` | template key, tier, jurisdiction, sponsor, parameters, clauses (`Earmark` for a ward, `Sunset`, `Pilot` in a neighbourhood), `PolicyStatus` (draft, under consideration, enacted, in effect, ended), procedure stage and next date, vote records (including vetoes), dates, implementation progress, public awareness, end reason, cause, attribution ledger (what the law delivered: homes started exactly, jobs and rents by estimate), `family` (the family and the options chosen, for a family bill), `estimate` (the impact estimate it passed with, kept with it; DEC-111) |
| `FinanceState` | — | tax rates (`TaxRates`: property per town, sales per region, national income tax by class, business), `appropriations` keyed by policy id (funded share), local treasuries (per town), regional treasuries, the national treasury, grant rates, structural deficit, indexation bases, `cases` (`audit::Shortfall`: money missing from a treasury's accounts, who signed for it, whether found, an inquiry and its finding, what was recovered; not written while none has gone missing) |
| `Treasury` | per jurisdiction | tier, cash, debt, budget by category (9 fixed categories), revenue by source (6 fixed sources), year-to-date figures, last year's summary, `voted` (changes voted into the next budget, §6.1), `strain` (`Strain`, DEC-115: its step on the fiscal ladder and the peak since it was sound, what its last budget year did to close its gap, the programmes that took the money, a takeover by the tier above) |

Budget categories, revenue types, and hazards become registries before national play (DEC-078 decision 5, **planned** for M7).

## 4. Politics — `politics`

| Entity | ID | Main fields |
|---|---|---|
| `PoliticsState` | — | id allocator, politicians, `bodies` (`BodySeats`: a constitution body id, its `Jurisdiction`, members by constituency, where it sits) and `offices` (`OfficeHolder`: an office id, its `Jurisdiction`, the holder, where they work, and `party_terms`, the consecutive terms the holder's party has won it: time for a change, audit fix 4), parties, `ElectionState`, `sway` (politician, policy) → lobbying persuasion, `declared_votes` (politician, policy) → yes / no / abstain, `characters` (§5) |
| `Politician` | `PoliticianId` | name, `Role` (a `Post`, a seat in a constitution body or a constitution office for a `Jurisdiction`, or private with a home town; DEC-098), `is_player`, birth year, attitudes (registry order), pragmatism, integrity, oratory, negotiation, ambition, `character` (their `CharacterId`), party, home neighbourhood, scandal damage, funds, years and terms in office, `record` of visible work (DEC-076), `last_post` (the last post held and when it ended) |
| `Party` | `PartyId` | name, short name, platform (blended from factions), `factions` (wing key, position, strength), colour slot |
| `ElectionState` | — | the current campaign's `Race`s, polls, hidden national swing, pollster house effects, results, last turnout per neighbourhood, dates of the last election, the campaign opening, and the next election, `recounts` (recounts asked for: the race, who asked, the margin and the outcome; absent while none, save v47) |
| `Race` | by `Post` (a seat in a body, by constituency, or an office; each post on its own term, limit and calendar, DEC-098) | dates, neighbourhoods, incumbent, `Candidate`s (awareness, persuasion, mobilisation, contacts per neighbourhood; spending), partisan ballot, hidden shocks and poll bias |
| `RaceResult` | — | seat, date, per-candidate votes, shares, and final poll, winner, incumbent, turnout, the winner's share by neighbourhood, and the factor decomposition (issues, party, candidate, record, campaign, luck, and for an office held by a party beyond its first term, time for a change) for player-era races |
| `Poll` | — | race, date, pollster, shares among decided voters, undecided, sample size |

Campaign promises are asks (§6.3). Not built (**planned**): primaries, regional and national races.

## 5. People and the player — `characters`, `player`, `places`

| Entity | ID | Main fields |
|---|---|---|
| `CharactersState` | — | id allocator; `people`; `edges` (holder, other) → `Relationship`; `favours`; `towns` (one `TownCharacter` per municipality); `named_seeded`; `crisis_keys`; `goals` and recently `ended_goals` (DEC-032); `households` (DEC-114 §2: the doorstep records of households the player met at their doors, and a canvass under way; a household itself is derived from its neighbourhood's cohorts and a door number, never stored) |
| `Character` | `CharacterId` | `politician` (if they are one) or `named` (`NamedCore`: name, birth year, home, occupation key, workplace, ambition, integrity, oratory, negotiation, values, last lazy update, Ambient origin); warmth, boldness, loyalty; administration, organising, intrigue, expertise (an attitude key); 0–3 trait keys; first impression; `memories` |
| Tier | derived | Principal (every politician), Named (stored non-politicians); Ambient passers-by are not stored: generated per place and week from keyed RNG, and promoted to Named by `Meet` (DEC-018) |
| `Relationship` | (holder, other) | opinion (−100..100), trust (0..1), bonds (family, friend, ally, rival, mentor, employer, patron), `familiar` (how well they know the player's face, DEC-114 §5). Pairs without history are absent |
| `Favour` | — | debtor, creditor, count, Fluent context key, subject, since, `called` (the bill the creditor called it in on: a yes repays it, a no breaks it; absent while none is, save v42) |
| `Memory` | owned by a character (at most 20 for Principal, 5 for Named) | `MemoryKind` (18 kinds: backed or opposed my bill, promised, kept, or broke a favour, broke ranks, lobbied or pressed me, defeated me, lost to me, vetoed or signed my bill, met, scandal, stood with or against me, ignored me, blamed me), actor, subject (a policy, a seat, or a decision), sentiment, magnitude, date, decay, opinion change |
| `Goal` | (holder, goal key) | since, lean, champion strength |
| `TownCharacter` | per municipality | defining industry (sector key) and its share, `crises` (`ActiveCrisis`: kind, severity, since, monthly history), power broker, the player's rival, priorities (top concern keys) (DEC-077 §1) |
| `PlayerState` | — | politician, municipality and ward (read through `player::home` and `player::posts`, §0), standard slots and slots used, late night used, Mandate, money, staff, `Tracks` (viability, legal jeopardy, threat, standing, health), recent actions, election filing, ads this turn, the calendar events attended this turn (`at_events`), last election seen, `location`, `status` (active, imprisoned until a date, ended), `knowledge` (the `KnowledgeLedger`, DEC-091: what the player knows of each subject and at what level, leads, places visited, people seen where), `talk` (`TalkState`, DEC-093: topics used, the half-slot bank, what each topic could tell when last asked), `ground` (`GroundState`: when and how often each neighbourhood was canvassed, DEC-097 §1) |
| `Location` | — | `Home`, `Street { neighborhood }`, or `Place { place }` (DEC-079) |

Derived, never stored: where stored characters are through the day (`characters::routines`, from content and the day played) and Ambient passers-by. Not built (**planned**): appearance parameters (with the pixel-art tool, DEC-084 P1), organisations as actors (DEC-020, DEC-034), household and personal finances (DEC-037, M6).

## 6. Narrative — `narrative`

| Entity | ID | Main fields |
|---|---|---|
| `NarrativeState` | — | storyteller profile key; when play began; the current `Chapter` and closed ones; tension; `decisions`; cooldowns by dilemma; requests raised by goals; the facts log (`Fact`, bounded); `hidden` facts; `Chance` requests; fairness `warnings`; what the director saw last week (`Seen`); the stories and cases a decision was raised for (`raised`); how often each template was spotlighted or led (`uses`), recent climaxes, the player's answers; the pacing cycle's `phase`, a `setback` not yet eased and the `phase_log` (DEC-097 §3); lab switches (`spotlight`, `resolve_defaults`, `shape_discovery`) |
| `Chapter` | index | `ChapterKind` (session: a budget year; campaign: ends on election day), start, planned and actual end, counts of climaxes, significant, and minor beats, the climax decision, peak tension, templates and people spotlighted; `lead` (the arc run that leads it, the director's choice) and `turn` (the turn that was its climax: `<arc template>/<stage>`) |
| `Decision` | `DecisionId` | dilemma template, weight, cast (role → actor), reasons, opened, deadline, chapter, relevance, `arc` (the run and beat it presents), the goal that raised it, the place of its scene, `DecisionStatus` (pending, answered, defaulted, lapsed), `Resolution` (option, date, by default, what was applied) |
| `Fact` | — | id, date, chapter, `FactKind`, actors, spotlit, newsworthiness |
| `HiddenFact` | — | id, kind (a content fact kind: Fluent `fact-<kind>`), date, actors, subject, severity, evidence, town, `fate` (whether it comes out and to whom, settled as it is made), evidence window, discovery date chosen by the director, surfaced, `cause` |
| `Chance` | — | hazard hold on a town until a date, the share of hazard strikes kept (Steady), recession hold |

Media, coverage and scandals are their own domain (§6.2).

### 6.1 Staged arcs — `arcs` (DEC-109, saves v27, v28, v31, v40 and v42)

Keyed by `Jurisdiction`, never a town id (DEC-098). Templates are content (`mandate_content::arcs::ArcDef`, `content/base/arcs/*.jsonc`); design: `docs/design/STAGED_ARCS.md`.

| Entity | ID | Main fields |
|---|---|---|
| `ArcsState` | — | `runs` (live, in id order: one a template in a focus jurisdiction, at most `director.arcs_active` there that are not standing arcs: a run holds a place against a template only if it ranks as high, so a crisis may be raised beside full places and holds a place against a matter; a run resting in a stage marked `aside` holds none); the id allocator; `cooldowns` (template, jurisdiction, until; gone once they pass); `past` (the last 40 `ArcSummary`); `deferred` (requests for a monthly applier, held until the month turns); `waiting` (`ArcWait`: template, jurisdiction, the day it may be raised: a template waiting out its stagger, v40, or an `opportunity` waiting for a quiet place with `until` = `ArcWait::ROOM`, v42; not written while none waits) |
| `ArcRun` | `ArcId` | template; `at` (a `Jurisdiction`); `cast` (role → `ArcActor`: a person, an `Area`, a place, a jurisdiction); `stage` (its id); `since`, `started`, `began` (the root event's day); `clock`; `heat` (0..1); `marks` (sorted); `done` (beats done, one entry each); `open` (decision and ask beats asked of their owners and not yet settled); `base` (readings taken as it was raised: an area's damage and homes damaged); `root` (the event that made its `raise` true); `turn` (the first `climax` stage it entered, and the day); `before` (the turn the last run of its template here reached: climax memory by variant); `exchange` (an exchange scene under way, `ArcExchangeState`, DEC-112; never spans a turn; not written when none); `played` (the scenes it finished: the beat, the outcome, the groups before and after, the rounds; not written when empty) |
| `ArcSummary` | `ArcId` | template, jurisdiction, the exit's id, started, began, ended, the cast, the marks, the root event, the turn it reached: what the spine's events of an ended run are read with |

Bounds: a run's `done`, `open` and `marks` are bounded by its template; a run is about 1 KB of JSON, an ended one about 0.6 KB. Derived, never stored: which beats are on offer (`arcs::beats::offers`), the facts of the text (`arcs::cast::facts`), whether each optional role is cast (`$<role>_cast`). `Decision::arc` and `Ask::arc` name the run and beat they belong to (a run lists a decision beat it wants put in `open`; the director presents it); `EnvironmentState::repairs` holds the repair boosts a run (or anyone) asked for; `Treasury::voted` holds the changes voted into a jurisdiction's next budget (`Effect::Budget`: one line or every line × a factor, applied and cleared as the budget year turns; not written while empty); `Favour::called` the bill a creditor called a favour in on. Storylines were folded into arcs in v28: a running storyline loads as a run at the stage of the same id.

### 6.2 Media and justice — `media`, `justice` (DEC-034, DEC-006; save v13)

Both run only while play is on (outlets exist), never in the history burn-in.

| Entity | ID | Main fields |
|---|---|---|
| `MediaState` | — | `outlets` (generated when play begins, with their template id), `knowledge` (who uncovered which hidden fact, with what evidence), `stories` (coverage, each with a `StorySource` that traces it to a fact), `scandals`, `rumours`, the player's `statements`, `discovered` |
| `Outlet` | index | template, scope (town, region, nation), home place, name, reach, audience weights by class and age, lean, credibility, interests, budget, stories a week, journalists, grudges |
| `Scandal` | id | the hidden fact, subject, kind, severity, evidence, town, when it broke and by whom, heat, stories, the subject's response, ended |
| `JusticeState` | — | `cases` (`Case`: the scandal and hidden fact, subject, severity, evidence, stage and next date, the response, history, sentence), the scandals prosecutors considered, `barred` (who may not hold office) |

### 6.3 Asks and promises — `asks` (DEC-097 §2; save v24)

| Entity | ID | Main fields |
|---|---|---|
| `AskState` | — | `asks`, the id allocator, cooldowns by template and by asker, the campaign's promises and its race, the last offer, `deeds` (the player's deed log: what they did that a need reads), the tally |
| `Ask` | `AskId` | template, whether it is a promise, asker, cast, needs and the step reached, public, big, opened, respond-by and due dates, `AskStatus`, history, the race and the answer (a promise), `arc` (the run and beat it belongs to) |

### 6.4 The act flow — `act` (DEC-012, DEC-006, DEC-100; save v23)

| Entity | ID | Main fields |
|---|---|---|
| `ActState` | — | `directives` (the player's standing choices per lever, `Command::SetDirectives`), `records` (one `LegacyRecord` per act, the current one last: its `LegacyEntry`s with date, kind and source event; closed records never change, DEC-100), `ending` (the act's ending, once reached), the read cursor over the event log, `skip` (a time skip under way) and `last_skip` (its summary), `stepped_away` (the day the player ended the run by choice), `hands` (the arc runs the player did a beat of, sorted, noted as the record reads each turn so a story's credit on the career card outlasts the log's four years of beats; absent while none, save v44) |

## 7. Engine

| Item | Main fields |
|---|---|
| `EventLog` | id allocator; `DomainEvent`s in id order (id, date, `EventKind`, `causes`: one or more `spine::Cause`, retention `Recent` or `Pinned`); `heads`: each thread's latest kept event and whether it closed the thread, sorted by `spine::Thread`; `pruned_on`. Bounded by `spine::prune` (age and salience, live holds, whole chains, a cap of 6,000). The causal spine: `docs/design/CAUSAL_SPINE.md` |
| `spine::Cause` | `Event(id, Link)`, `Player(PlayerAct)`, `Actor(CharacterId)`, `Process(Process)`, `Pressure(Pressure)`, `History`, `Exogenous(Shock)`, `Lab`, `Forgotten`, `Unknown`. `Link`: `caused`, `continues`, `prompted`, `revealed`, `ended` |
| `scheduler::Request` | a transient cross-domain request within a turn: an `Effect` and its `Cause` (never saved, except those the arcs hold for a monthly applier in `ArcsState::deferred`) |
| `HiddenFact.cause`, `LegacyEntry.source_event`, `DeferredHazard.hold_event`, `Politician.last_post` | what made a hidden fact; the event a Legacy entry records; the event that logged a hazard's hold; the last post someone held and when it ended (M6 note 16). All optional, absent in saves before v26 unless the migration could fill them |
| Commands | not in the state: each player command is applied, then the whole game is saved (DEC-074). The save also carries the run log beside the state (`mandate_save::RunLog`, v19: every command since the new game and the state hash at each checkpoint), which the state hash does not cover and the game never replays |

## 8. Save mapping (DEC-044 rev. 2, DEC-052, DEC-074)

- The save payload is the JSON of `State` and the run log, DEFLATE-compressed, with a BLAKE3 hash in the metadata. Format version **45** (`SAVE_FORMAT_VERSION`; its doc comment says what each version added); a shape-fingerprint test (`crates/mandate-save/tests/saves.rs`) forces a bump on any change. A field added with `#[serde(default)]` and not written while empty (`arcs`, `upkeep`, `Treasury::voted`, `FinanceState::cases`) keeps an older game's hash unchanged until it is used.
- Run metadata (`SaveMeta`): format version, `run_id`, `revision`, `parent_revision`, `device_id`, `saved_at`, engine version, content hash, protocol version, run mode (Ironman or Story), seed, simulation day, turn, payload hash.
- Registry keys saved for remapping on load: `economy.sector_keys`, `economy.industry_keys`, `economy.market_keys` and `economy.good_keys` (the last two only grow), `population.attitude_keys`, `population.community_keys`, `population.concern_keys`, `politics.characters.crisis_keys`, `policy.families.family_keys`, and `meta.params.scenario`. How `Engine::from_state` uses them: OVERVIEW §6.
- Migrations: one JSON step per version from v9 to v65 (`mandate_save::migrate`): from `v9 → v10` (scenario ids) to `v44 → v45` (spells of heat, arcs batch 4: nothing carried), `v45 → v46` ("Why?" left: a summary line's event and an old ask's text, optional) , `v46 → v47` (recounts, arcs batch 5: nothing carried) `v47 → v48` (brokers' standing: nothing carried) `v48 → v49` (stories about the player's work: nothing carried) `v49 → v50` (works events: nothing carried), `v50 → v51` (lines heard once, conversation memory: nothing carried) `v51 → v52` (the towns' last droughts: nothing carried) `v52 → v53` (the NPC deeds log, schemes: nothing carried) `v53 → v54` (sifted stories: nothing carried) `v54 → v55` (a works on a new plot, industries I3: nothing carried) `v55 → v56` (bill claims and the subject `bill_impact`, impact tasks 4 and 8: nothing carried) `v56 → v57` (a proposal's industry slot, industries I4: nothing carried), `v57 → v59` (the scenes a verb opened, interviews and speeches; v58 skipped: nothing carried) `v59 → v60` (the night's recap: nothing carried), `v60 → v61` (fallible answers and power shapes: the shape drawn at the next monthly pass, claims recorded on load) `v61 → v62` (opportunity arcs and news: nothing carried), `v62 → v63` (a snapshot's day played, small notes 9: nothing carried) and `v63 → v64` (gossip passed on: nothing carried), `v64 → v65` (secrets, E9: nothing carried). Most later steps add a domain or a field with its default. A save older than v9 is refused with a clear message.
- The web app's own run metadata (`RunRecord` in `web/src/persistence/`) sits beside the save bytes; the town layout version per run will be recorded there (DEC-085, **planned**).
