# Decision Register

Statuses: Proposed · Accepted · Rejected · Deferred · Superseded.
Accepted decisions are not changed silently. Revisions get a new entry that supersedes the old one.

## Index

| ID | Topic | Status |
|---|---|---|
| [DEC-001](decisions/DEC-001.md) | Project name | Accepted |
| [DEC-002](decisions/DEC-002.md) | Baseline non-negotiable constraints (brief §31) | Accepted |
| [DEC-003](decisions/DEC-003.md) | Discovery-before-implementation process | Accepted |
| [DEC-004](decisions/DEC-004.md) | Run shape & career structure: career in acts | Accepted |
| [DEC-005](decisions/DEC-005.md) | Nested time structure & target lengths | Accepted |
| [DEC-006](decisions/DEC-006.md) | Endings, victory & run termination (rev. 2) | Accepted |
| [DEC-007](decisions/DEC-007.md) | Constitution variability per run | Accepted |
| [DEC-008](decisions/DEC-008.md) | Save model: ironman vs. reloadable | Accepted |
| [DEC-009](decisions/DEC-009.md) | Presence model: embodied scenes + strategic layer | Accepted (renderer revised by DEC-080; located actions brought forward by DEC-079) |
| [DEC-010](decisions/DEC-010.md) | Player role: politician first, administration mediated | Accepted |
| [DEC-011](decisions/DEC-011.md) | Player power & resource model | Accepted |
| [DEC-012](decisions/DEC-012.md) | Time model: discrete turns, phase-based cadence, time skips | Accepted |
| [DEC-013](decisions/DEC-013.md) | Action economy: representative day, slots, delegation, commitments | Accepted |
| [DEC-014](decisions/DEC-014.md) | Government tiers & office ladder | Accepted |
| [DEC-015](decisions/DEC-015.md) | Constitution parameter space & archetypes | Accepted |
| [DEC-016](decisions/DEC-016.md) | Default / MVP constitutional archetype | Accepted |
| [DEC-017](decisions/DEC-017.md) | Constitution primitives (engine model) | Accepted (confirmed with DEC-040–046; built in M3, DEC-070) |
| [DEC-018](decisions/DEC-018.md) | Population model & level of detail | Accepted |
| [DEC-019](decisions/DEC-019.md) | Economy fidelity | Accepted |
| [DEC-020](decisions/DEC-020.md) | Career detours: non-office power roles | Accepted |
| [DEC-021](decisions/DEC-021.md) | World scale & spatial representation | Accepted |
| [DEC-022](decisions/DEC-022.md) | World history via burn-in simulation | Accepted |
| [DEC-023](decisions/DEC-023.md) | Environment dynamics over a career | Accepted |
| [DEC-024](decisions/DEC-024.md) | Policy model: pipeline, mechanisms, implementation (rev. 2: 5 lifecycle states) | Accepted |
| [DEC-025](decisions/DEC-025.md) | Public response: anticipated vs. experienced | Accepted |
| [DEC-026](decisions/DEC-026.md) | Bill composition & customization | Accepted |
| [DEC-027](decisions/DEC-027.md) | Parties & factions: dynamism | Accepted |
| [DEC-028](decisions/DEC-028.md) | Election model | Accepted |
| [DEC-029](decisions/DEC-029.md) | Polling & imperfect information | Accepted |
| [DEC-030](decisions/DEC-030.md) | NPC political AI: rule symmetry | Accepted |
| [DEC-031](decisions/DEC-031.md) | Character model, relationships & memory | Accepted |
| [DEC-032](decisions/DEC-032.md) | NPC goals & storylines | Accepted |
| [DEC-033](decisions/DEC-033.md) | Narrative director: authority & pacing | Accepted |
| [DEC-034](decisions/DEC-034.md) | Media & information model | Accepted |
| [DEC-035](decisions/DEC-035.md) | Conversations & dialogue | Accepted |
| [DEC-036](decisions/DEC-036.md) | Character creation: draft of 3 | Accepted |
| [DEC-037](decisions/DEC-037.md) | Personal life scope | Accepted |
| [DEC-038](decisions/DEC-038.md) | Difficulty & complexity layers | Accepted |
| [DEC-039](decisions/DEC-039.md) | Meta-progression | Accepted |
| [DEC-040](decisions/DEC-040-to-046.md) | Crate structure (8 crates) | Accepted |
| [DEC-041](decisions/DEC-040-to-046.md) | Determinism rules | Accepted |
| [DEC-042](decisions/DEC-040-to-046.md) | Engine: calendar, turn order, effect requests, event log | Accepted |
| [DEC-043](decisions/DEC-040-to-046.md) | Worker protocol | Accepted |
| [DEC-044](decisions/DEC-040-to-046.md) | Persistence (rev. 2: versioned JSON snapshot) | Accepted (save timing revised by DEC-074; no upgrade steps until launch, DEC-118) |
| [DEC-045](decisions/DEC-040-to-046.md) | Frontend stack: React + TypeScript | Accepted |
| [DEC-046](decisions/DEC-040-to-046.md) | Initial performance budgets | Accepted (assumptions to validate) |
| [DEC-047](decisions/DEC-047.md) | Screen architecture: hub-centred | Accepted |
| [DEC-048](decisions/DEC-048.md) | Responsive & mobile strategy | Accepted |
| [DEC-049](decisions/DEC-049.md) | Visual style & camera: top-down pixel art | Accepted (art source: DEC-065, then DEC-084) |
| [DEC-050](decisions/DEC-050.md) | Rendering prototype spikes | Accepted (each spike needs go-ahead) |
| [DEC-051](decisions/DEC-051.md) | Accessibility & explainability UI | Accepted |
| [DEC-052](decisions/DEC-052.md) | Save sync readiness (future cloud sync) | Accepted |
| [DEC-053](decisions/DEC-053.md) | Content authoring format & pipeline (rev. 2: JSONC) | Accepted |
| [DEC-054](decisions/DEC-054.md) | Text & localization pipeline | Accepted |
| [DEC-055](decisions/DEC-055.md) | Modding scope | Accepted |
| [DEC-056](decisions/DEC-056-to-060.md) | Engineering test layers | Accepted |
| [DEC-057](decisions/DEC-056-to-060.md) | CI tiers | Accepted |
| [DEC-058](decisions/DEC-056-to-060.md) | Simulation lab & canonical worlds | Accepted |
| [DEC-059](decisions/DEC-056-to-060.md) | Monte Carlo health metrics (rev. 2: baseline-only bands plus drama floors) | Accepted |
| [DEC-060](decisions/DEC-056-to-060.md) | Game-quality validation & playtesting | Accepted |
| [DEC-061](decisions/DEC-061.md) | Tone: heightened realism | Accepted |
| [DEC-062](decisions/DEC-062.md) | MVP scope (vertical slice) | Accepted |
| [DEC-063](decisions/DEC-063.md) | Milestone order: real systems first, with early playable checkpoints | Accepted |
| [DEC-064](decisions/DEC-064.md) | Hosting: GitHub Pages first, portable to a Cloudflare domain | Accepted |
| [DEC-065](decisions/DEC-065.md) | Initial art: Kenney CC0 asset packs | Accepted (game art from M6 follows DEC-084) |
| [DEC-066](decisions/DEC-066.md) | CI: build once, cache WASM by source hash | Accepted |
| [DEC-067](decisions/DEC-067.md) | System plan approved; implementation begins | Accepted |
| [DEC-068](decisions/DEC-068.md) | World generation implementation choices (M1) | Accepted |
| [DEC-069](decisions/DEC-069.md) | Society and economy implementation choices (M2) | Accepted |
| [DEC-070](decisions/DEC-070.md) | Local government and policy implementation choices (M3) | Accepted (command journal revised by DEC-074) |
| [DEC-071](decisions/DEC-071.md) | Research-informed model refinements | Accepted |
| [DEC-072](decisions/DEC-072.md) | Elections, parties, NPC AI implementation (M4) | Accepted |
| [DEC-073](decisions/DEC-073.md) | Every decision is a trade-off | Accepted |
| [DEC-074](decisions/DEC-074.md) | Saves across app updates | Accepted (its last bullet, format changes, revised by DEC-118) |
| [DEC-075](decisions/DEC-075.md) | Extensibility: registries over hard-coded dimensions | Accepted |
| [DEC-076](decisions/DEC-076.md) | Difficulty target: rare wins, rich stories | Accepted |
| [DEC-077](decisions/DEC-077.md) | Run-to-run variety: town character, varied openings, situational policies, variety check | Accepted |
| [DEC-078](decisions/DEC-078.md) | Data-driven tuning and further registries | Accepted |
| [DEC-079](decisions/DEC-079.md) | Places as the interface: go somewhere to do something, with convenience | Accepted |
| [DEC-080](decisions/DEC-080.md) | Hub renderer: Canvas 2D (revises the provisional PixiJS choice) | Accepted |
| [DEC-081](decisions/DEC-081.md) | Logo (poll-line M) and loading animation (career ladder) | Accepted |
| [DEC-082](decisions/DEC-082.md) | Save export and import (`.mandate` files; light Ironman rule) | Accepted |
| [DEC-083](decisions/DEC-083.md) | Landing page at the site root; the game moves to `play/` | Accepted |
| [DEC-084](decisions/DEC-084.md) | Pixel-art tool: hand-drawn parts composed by code; spike before M6 art | Accepted |
| [DEC-085](decisions/DEC-085.md) | Town layout on the client, versioned so a town never rearranges | Accepted |
| [DEC-086](decisions/DEC-086.md) | Town map overview replaces the place list as the main town view | Accepted |
| [DEC-087](decisions/DEC-087.md) | Foreign nations as low-detail simulated neighbours; foreign policy in M7–M8 | Accepted |
| [DEC-088](decisions/DEC-088.md) | Enterable key places with data-driven interiors; walking by default, quick mode as an option | Accepted |
| [DEC-089](decisions/DEC-089.md) | Map layers from a registry; some gated by where you have been | Accepted |
| [DEC-090](decisions/DEC-090.md) | Town layout v2: terrain-first, data-driven districts, size from population, hidden places | Accepted |
| [DEC-091](decisions/DEC-091.md) | Knowledge is earned: who and what you know comes from places and people | Accepted |
| [DEC-092](decisions/DEC-092.md) | Policy families grounded in the town, with design choices and sponsors, all in content | Accepted |
| [DEC-093](decisions/DEC-093.md) | Conversations: talk to people by topic; replies composed from grounded content lines | Accepted |
| [DEC-094](decisions/DEC-094.md) | Credit and blame for laws; endorsements that move their followers' votes | Accepted |
| [DEC-095](decisions/DEC-095.md) | Every character attribute changes behaviour; a lab check forbids decorative attributes | Accepted |
| [DEC-096](decisions/DEC-096.md) | The power broker acts: lobbies, backs people, and helps or hinders the player | Accepted |
| [DEC-097](decisions/DEC-097.md) | Engagement and variety: ground-game rebalance, asks and promises, storyteller variety, secrets and walking rewards, an engagement gate | Accepted |
| [DEC-098](decisions/DEC-098.md) | Built for every tier: offices from the constitution, jurisdiction keys, what becomes data, one condition language | Accepted |
| [DEC-099](decisions/DEC-099.md) | Works you can see: funded projects change the town physically, stall and decay if abandoned, and carry your name | Accepted |
| [DEC-100](decisions/DEC-100.md) | Variety across careers: a cross-career repetition gate, Act 1 content targets, recombinable templates, a per-run twist (Legacy unlocks deferred) | Accepted |
| [DEC-101](decisions/DEC-101.md) | The cold open: openings drawn from the simulated world, crises as arcs, and an audition that tests each opening before the player sees it | Accepted |
| [DEC-102](decisions/DEC-102.md) | Difficulty and run structure: a run is a career, target win rates, modes, difficulty levers as data | Accepted |
| [DEC-103](decisions/DEC-103.md) | Return to a world: legacy as a persistent world the player can re-enter as a new character | Accepted (direction) |
| [DEC-104](decisions/DEC-104.md) | Account sync between devices: optional, passkey sign-in, Cloudflare; deferred until a custom domain | Deferred |
| [DEC-105](decisions/DEC-105.md) | Act 2 and beyond: capitals that play differently, levels of detail, home towns that remember | Proposed |
| [DEC-106](decisions/DEC-106.md) | More worries, faith communities with spread within each faith, and upkeep you can see | Accepted (direction) |
| [DEC-107](decisions/DEC-107.md) | Parties that live: moving wings, membership choices (leave, switch, independent, expelled), real independents, coalitions and pacts | Proposed |
| [DEC-108](decisions/DEC-108.md) | The causal spine: causes as bookkeeping on every event and effect, the log's retention rule, the outcome-unchanged proof | Accepted |
| [DEC-109](decisions/DEC-109.md) | Staged arcs: one structure for crises, storylines and openings; simulated fuses; the standing budget round; the audition | Accepted (amended 2026-12-09: the favour's call brought; opportunity arcs at quiet places; an `aside` stage holds no place) |
| [DEC-110](decisions/DEC-110.md) | Specific industries and named plants: industries under sectors, demand per industry, closures by notice and date | Accepted |
| [DEC-111](decisions/DEC-111.md) | The impact estimate: what a bill will probably do, from its mechanisms and lab-fitted pass-through; the honesty gate; members weigh their district's gain | Accepted |
| [DEC-112](decisions/DEC-112.md) | Exchange scenes: an arc's turn is played (a debate, a negotiation, a hearing, a public meeting as one data-driven scene; never a single pop-up) | Accepted |
| [DEC-113](decisions/DEC-113.md) | The pocket: Today and the Notebook (doing split from reference, compact rows ordered by what matters now, a length budget) | Accepted |
| [DEC-114](decisions/DEC-114.md) | Being there: the town is lived in (verbs happen to someone somewhere; doors, faults and casework, a town calendar, regulars) | Accepted |
| [DEC-115](decisions/DEC-115.md) | The town can break: caused, warned, recoverable until the end; luck tips a fragile town, never a healthy one | Accepted |
| [DEC-116](decisions/DEC-116.md) | Housing by neighbourhood: stock, pipeline and vacancy kept per neighbourhood (the town's their sums), rent the town's; a law's `area` builds there; movers settle where homes stand empty | Accepted |
| [DEC-117](decisions/DEC-117.md) | Power shapes: how power is held in a town varies by run (a patron, in the open, two camps, a family, the paper's owner, nobody), as data from the town's character; built with fallible answers | Accepted |
| [DEC-118](decisions/DEC-118.md) | One save format until launch: no upgrade steps; an older save is refused by its number, and the title screen says so | Accepted |
| [DEC-119](decisions/DEC-119.md) | Rarer mines: a town on rich ground begins with a mine, a quarry or an oil field, as its industries are | Accepted |
| [DEC-120](decisions/DEC-120.md) | An announced scene is always held: no limit of one scene a chapter (revises DEC-112, answer 4) | Accepted |
| [DEC-121](decisions/DEC-121.md) | The big moments are told on the conversation screen: a crisis's end, the first law, election night, a debate's last word, and decisions put by whoever asks | Accepted |
| [DEC-122](decisions/DEC-122.md) | What the simulated playthrough found: a rival with a case of their own, the words on the choice, council votes in play, quiet turns that offer to skip ahead | Accepted |

---

Each decision lives in its own file, `decisions/DEC-NNN.md` (ranges: `DEC-040-to-046.md`, `DEC-056-to-060.md`; revision: `DEC-044-rev2.md`); read only the ones your brief cites.
