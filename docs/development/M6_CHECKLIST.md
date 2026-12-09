# M6 checklist: the vertical slice

The working list for M6 (ROADMAP §2). M6 ends at the tester checkpoint: the owner plus 3–5 testers (REQ-004). Its design sources are:
- the ROADMAP M6 row;
- `docs/design/research/M6_ENGINE_CONTRACTS.md` (task ids B, K, G, C, R, U, X, F, V, A, P, L, D);
- `docs/design/research/ENGAGEMENT.md` (E1–E13);
- DEC-088 to DEC-100.

Status as of 2026-12-03 (checked against the code, the tests, the progress entries and the git log: `progress/2026-12-03-m6-status.md`). Each item reads **done (date, evidence)**, **partly done** (with what is left) or **open** (with what is needed). The list first written on 2026-11-20 is kept below the open list; owner quotes and decisions are kept as written.

**Order and method:** `IMPLEMENTATION_PLAN.md` (2026-11-23) sets the order of work, the shared mechanisms and the agent rules. Where it and the lists below differ on order, the plan wins once the owner confirms it.

## Open for M6 (2026-12-03)

What truly remains, for assigning builders. Sizes: **small** (one area, a day or less), **medium** (one builder batch), **large** (several batches, or cross-cutting). The sections further down hold each item's detail and evidence.

### (a) Needs an owner decision
1. **The DEC-109 amendments** (proposed 2026-12-02; built behind them): the favour's creditor brings the call; opportunity stories wait for a quiet place (the director's power 3); a stage `aside` holds no place. The decision is small (DEC-109's text, `docs/design/decisions/DEC-109.md`). It unblocks the opportunity arcs in (b). Built in `arcs/favour_debt.jsonc`, `arcs/streets.jsonc`, `mandate-sim/src/narrative/director`; evidence `progress/2026-12-02-story-gaps.md`, `progress/2026-12-02-arc-reach.md`. **Decided 2026-12-09 (owner):** accepted, all three (`decisions/DEC-109.md`). The opportunity arcs in (b) are unblocked.
2. **DEC-116, housing by neighbourhood** (proposed; built, save v42, `progress/2026-12-02-hood-housing.md`). The decision is small. Its follow-ups are medium together: a neighbourhood's rent (a premium on local vacancy); moves between a town's neighbourhoods; the street's boarding and building sites reading each neighbourhood's housing (`web/src/hub/layoutV2/dress.ts`; the view already sends it); a "where" axis for the standard homes and zoning bills (`content/base/policies`); the estimate and the ledger counted against the area's stock (`mandate-sim/src/policy/impact.rs`). **Decided 2026-12-09 (owner):** accepted (`decisions/DEC-116.md`); its follow-ups stay in (b).
3. **The challenger start:** one of the three front pages, or how every run begins (DEC-077's varied situations). Today every drafted start seats the player in a post, and the `politics` kind is never drafted because the rival needs a campaign (`progress/2026-12-01-draft-variety.md`). After the decision, medium: `mandate-sim/src/arcs/audition.rs`, the frames in `content/base/arcs`, the one start rule (`mandate-sim/src/player/start.rs`, `choose_seat`, `take_seat`) and arriving (`mandate-sim/src/arcs/opening.rs`), the draft view, `web/src/screens/Draft.tsx`. **Decided 2026-12-09 (owner):** an option, not how every run begins: offered sometimes among the three front pages, or chosen; it need not be in every draft (DEC-101, amended). Build in (b).
4. **The Places tab shows 6 or 12 places** before "Show the other N" (built at six: merge 60ec2dd). Small: `HOOD_SHOWN` in `web/src/components/PlaceList.tsx`, `web/e2e/pocket-budget.spec.ts`. **Decided 2026-12-09 (owner):** six, as built.
5. **The in-game menus in the landing page's style** (owner, 2026-12-01): a look agreed with mock-ups first, at the end of M6; then a plan; then a builder. Medium, one batch: `web/src/styles.css` (shared variables), about 60 hard-coded colours, the front pages' parts in `web/src/screens/front.css`. With it, the career card in the papers' style (the owner's queue of 2026-11-26; `web/src/components/card/card.css`).
6. **The size, speed and reach of a law's effect** (owner, 2026-12-02: "Wait for tuning"): settled in the tuning pass, (c) 1. The figures are in `TUNING_QUEUE.md` (row "The player's laws move the town", from `lab impact-report`).
7. **Whether a new top worry counts as news.** The "!" marks only what the player could not be told before; a new top worry at a level the player already knows is not news today (`progress/2026-12-01-news-marker.md`, "Not done"). Small after the decision: `TalkState::told` in `mandate-sim/src/talk`, `has_news` in `mandate-protocol`. **Decided 2026-12-09 (owner):** yes, it carries the "!" (`docs/design/UI.md`). Build in (b).
8. **Fallible answers** (note 27, part 2): approval of `docs/design/FALLIBLE_ANSWERS.md` and its questions (§10); it changes DEC-091's ledger. Then large: FA1–FA3 as one engine task (claims in the knowledge ledger, speakers' beliefs, acting on beliefs; a save bump), FA4 (views and the notebook, web), FA5 (the lab). **Decided 2026-12-09 (owner):** accepted for M6 with §10's five recommendations (DEC-091, amended), built with power shapes (DEC-117, new). Build in (b).
9. **The bridge arc** (STAGED_ARCS §8 item 1): whether to build it in M6. Medium to large: a crossing as an asset with its own condition and repair (`mandate-sim/src/upkeep`, places), a shut state that a day's travel reads, a `sector_shock` on the far side's shops while it lasts, a condition over it, and the arc file.

Also waiting on the owner in the docs (not on the lead's list of 2026-12-03):

10. **Legal groundwork's open choices** (`docs/design/LEGAL_GROUNDWORK.md`, "Decided by the owner"): the name (accept the confusion risk, add a subtitle, or a clearance search), a contact address, an in-game "delete all my data" button, and when the CI audit job blocks. The landing page rewrite in (b) needs the name, the contact address and any custom domain (IMPLEMENTATION_PLAN W6).
11. **DEC-115: a fall back into the fiscal hole after a long recovery.** The ladder says a step once until the town is Sound again (`strain.peak`, `mandate-sim/src/finance/ladder.rs`), so a second fall is not news. Small (the lead may settle it under DEC-115). **Decided 2026-12-09 (owner):** a second fall is news: the warnings re-arm after about a year at a better step (DEC-115, amended). Build in (b).
12. **What slips to M7.** The owner allowed E3–E5, E9–E13, V1 and the difficulty modes to slip (2026-11-20 and 2026-11-21, "M6 or M7 split" below). The items in (b) that may slip are marked *(may slip)*.

### (b) Can be built now without a decision
**Follow-ups of built work**
- **"Why?" left (note 24): done 2026-12-07** (`progress/2026-12-07-why-left.md`): the chamber's "Decided lately" (the home body's votes of the past year, each with "Why?"); skip summaries keep the events of their elections, disasters and closures (saved, v46); "Why?" on the story sheet's recent lines and storyline stages (a fact-to-event lookup); an ask dropped from the 60 kept keeps its text while the log keeps its events (at most 240). Left: an arc's "A matter has opened" line in a chain still shows "{$plant}" (a key nested one level deeper than the translator resolves): **done** with the press covering the player's work (E5: the line carries its first stage's facts, the translator resolves keys to any depth; `press_work.rs`, `why-left.spec.ts`), confirmed 2026-12-08 (`progress/2026-12-08-small-notes-6.md`); the engine is 158 bytes under its 9.5 MiB budget.
- **The door check (note 25): done 2026-12-08** (`progress/2026-12-08-small-notes-5.md`): "walk up to a door, Enter, the place panel opens" is a plain test again. Two causes in the app: Enter while the engine answered another command was dropped (now it goes in once the engine is free, if the player still stands there), and someone walking in out of that door took Enter as a talk (someone still walking in is not someone to talk to). 80 of 80 desktop runs; the phone project skips keyboard walking by design.
- **Former officeholders (note 16): done 2026-12-03** (`progress/2026-12-03-small-notes-4.md`): the sheet's "Former <post>, N years" from `known`, talk lines that say it, the topic "Your time in office", the trade at a workplace of their town (I9, derived; "laid off" once it shuts).
- **Namesakes told apart: done 2026-12-08** (`progress/2026-12-08-small-notes-6.md`): a person subject whose name the speaker, the player or anyone else the player has heard of shares is named by role ("Toma Novak (Shop steward)", `talk-about-namesake`), or by home where the role is the same; an exchange's "about" too. The notebook's People rows already carry the role.
- **Residents ask for what they feel (note 22's second follow-up): done 2026-12-03** (`progress/2026-12-03-small-notes-4.md`): the promise menu, the services ask and the traders' goal read the felt ranking; dilemmas stay measured.
- **The broker, rest of note 27 and P1: done 2026-12-07** (`progress/2026-12-07-broker-rest.md`; save v48): NPC politicians take the broker's openings by the player's previews (the AI's `broker` action); brokers' standing and turnover (`BrokerChanged`); open opposition: rival funding (`BrokerFundedRival`) and rumours through the leak's rule. Left: endorsements with follower weight (with V2) and the lab gates.
- **Lobbying (note 29): done 2026-12-08** (`progress/2026-12-08-small-notes-5.md`): a test of the broker argument (`mandate-save/tests/lobbying.rs`); the whip's party, ward and broker reasons say how many points each moves the yes odds (`policy::vote_parts`).
- **Industries (note 17), `docs/design/INDUSTRIES.md` (I2, I7, I8 and the headlines done 2026-12-03; I3 done 2026-12-09):** I2's name affixes and district words (small, worldgen naming), I3's works on a new plot and people at a place opened in play (**done 2026-12-09**, `progress/2026-12-09-industries-openings.md`), I4 industry targets and `plant_support` (medium), I5 views, layers and conditions (medium), I6 the plant sheet and legends (medium, web); `audit industries`' report-only bands in (c).
- **Works you can see, rest, medium** (**done 2026-12-08**, `progress/2026-12-08-works-you-can-see-rest.md`; open there: an opening seen in a browser game, the save version for the new event, flood reach by cell)**:** Today items and "See it" for works, as faults have (`mandate-protocol/src/pocket.rs`); kit sites for a park, a reservoir and berths; the kit's lit cabins, idle loops and shadows; a flood wall where the flood reached (`web/src/hub/layoutV2/worksSites.ts`, `tools/pixelkit/art/mandate/worksCompose.ts`).
- **Disasters and laws in the street, rest: done 2026-12-08** (`progress/2026-12-08-small-notes-5.md`): storm and fire marks of their own (pixelkit); the town map draws a badge per disaster and its text alternative names them; an open sinkhole's cordon blocks its cell where a way round stays close; a rent cap's notices only where it binds (`housing::rent_cap_binds`).
- **The missing money: done 2026-12-08** (`progress/2026-12-08-small-notes-5.md`): the case in the town's panel and the budget papers with "Why?"; a fiscal step or budget news within a year of a find names the case among its causes; outside the focus an inquiry is called 30 to 90 days after the find (`fiscal.audit.outside_inquiry`).
- **Interiors, small to medium:** a talk beat at a hotspot (a place on the talk need: the steward's corner, the manager's desk): **done 2026-12-09** (`progress/2026-12-09-small-notes-8.md`; a hotspot names the spot it talks to, the place view lists the arcs' talk beats with whoever is there); the club ground's art and icon (`web/src/places/labels.ts`, pixelkit).
- **Casting variety ("Why is a vicar so common?"): done 2026-12-08** (`progress/2026-12-08-small-notes-7.md`): residents and retirees are made Named in each neighbourhood of the player's town as the role lists need them; a role cast from a list of occupations is drawn among the people who fit (keyed on the story and the role, leaning to the list's order) and away from anyone cast in a live or lately ended arc or ask (`characters.casting`); distinct people cast in five years up from 18–29 to 42–50 a career (means by driver). The grader plants a squeeze under a housing law, so `arc.rents` is graded. Left: `post` roles (a member by power) are not drawn; the numbers are the tuning pass's.
- **Docs: done 2026-12-08** (`progress/2026-12-08-small-notes-5.md`): `AGENT_CONTEXT.md`, OVERVIEW, EXTENDING and TEST_STRATEGY no longer state a save version; each points at `SAVE_FORMAT_VERSION` in `crates/mandate-save/src/lib.rs`, so they do not go stale.

**Decided 2026-12-09 (from (a) and the owner's notes that day)**
- **Fallible answers and power shapes**, large (`docs/design/FALLIBLE_ANSWERS.md`, `docs/design/POWER_SHAPES.md`; DEC-091 amended, DEC-117): FA1+PS1 to FA3+PS3 as one engine task in sequence (claims, speakers' beliefs, acting on beliefs; the shape registry `content/base/power_shapes.jsonc`, the town's shape and holders, the vote term and openings by shape; one save bump), then FA4 (views and notebook, web), FA5 (the lab) beside it.
- **Walk-first default mode**, medium plus a small test task (DEC-088, amended): the store's `visit` walks and enters in default mode, `goToPerson`, the action walk for a list's "Go", a street's "List" button, lobbying face to face, quick mode fully quick (`walkIn`), specs that drive lists turn quick mode on, a walk-first spec. First of the two below. **Done 2026-12-09** (`progress/2026-12-09-walk-first.md`; `web/e2e/walk-first.spec.ts`).
- **Interviews and speeches as exchange scenes**, medium (`docs/design/EXCHANGE_SCENES.md` §17): scenes started from verbs, the `interview` layout with the outlet's readers as the audience, the town hall meeting and campaign speeches on the crowd layout. After walk-first.
- **The challenger start**, medium (DEC-101, amended): as (a) 3's old pointers (`arcs/audition.rs`, the frames, `player/start.rs`, `arcs/opening.rs`, `web/src/screens/Draft.tsx`).
- **A new top worry is news**, small: the ledger keeps the worry named for the town's and neighbourhoods' worry subjects; `has_news` reads a change (`progress/2026-12-01-news-marker.md`, "Not done").
- **A second fiscal fall is news**, small (DEC-115, amended): `strain.peak` re-arms after `recover_days` (content) at a better step (`mandate-sim/src/finance/ladder.rs`).

**Stories**
- **Opportunity arcs, medium (unblocked 2026-12-09: (a) 1 accepted):** the developer, the buyer, the team and the institution as `opportunity` arcs that wait for a quiet place.
- **The dozen's rest (STAGED_ARCS §8), medium each with its engine piece:** **done.** The strike and the heatwave (arcs batch 4, `progress/2026-12-03-arcs-batch-4.md`); the recount (a count-error model, a recount rule in each election calendar) and the party row (§7.3) with four exits and no split until DEC-107 (arcs batch 5, 2026-12-07, `progress/2026-12-07-arcs-batch-5.md`; STAGED_ARCS corrections 42 and 43).
- **Today's crises as arcs (A6), medium:** **done 2026-12-08** (`progress/2026-12-08-crises-as-arcs.md`; STAGED_ARCS correction 44). The registry keeps each crisis's matter and its severity; each names the arcs that tell it (`CrisisDef::arcs`), once a crisis: the jobs crisis the plant's review or a new arc, the lost jobs; the recovery crisis the flood, the sinkhole or a new arc, the clear-up; the housing squeeze the zoning fight; the fiscal hole the debts. The career card names the crisis beside the arc's ending. Left: a squeeze while a housing law is in force, or while the zoning fight is on its cooldown, is not told; a drought is not told (it sends nobody from home); the numbers are the tuning pass's. The untold crises **done 2026-12-08** (`progress/2026-12-08-small-notes-6.md`): the dry year (`arc.drought`, from the environment's drought mark, save v52), the rents (`arc.rents`, a squeeze under a housing law), and a teller tells a live untold crisis whatever its cooldown (the zoning fight a term on). The numbers stay the tuning pass's.
- **Exchange scenes left, large:** the negotiation table (the favour's table, the plant's second scene) and the hearing (`docs/design/EXCHANGE_SCENES.md`).
- **A frame's `secret`, medium (with or after E9):** a hidden fact to uncover, so a plant on short time can be drafted.
- **Story sifting, first patterns, medium** (IMPLEMENTATION_PLAN W3.4; not on this list before): patterns over the spine's graph (`mandate-sim/src/spine/graph.rs`) for the director, the press and callbacks. **Done 2026-12-09** (`progress/2026-12-09-story-sifting.md`, save v55): seven content patterns (`content/base/sift.jsonc`), the press's sifted stories, talk callbacks keyed by pattern, and "Why?" on the chain. Left: the director's consumer; four patterns never fired in 12 seeds × 3 years (reported, not tuned).

**Policy and politics depth**
- **Vote on impact, rest (note 10), medium each** (`docs/design/IMPACT_ESTIMATE.md` §10): task 4 knowledge, claims and the ward view: **done 2026-12-09** (`progress/2026-12-09-impact-4-8.md`; not built: the per-area gate of the map layer, claimants' memories); task 5 the full sheet and the bill-impact map layer: **done 2026-12-09** (`progress/2026-12-09-impact-sheet.md`); task 7 members read the estimate (outcomes move): **done 2026-12-08** (`progress/2026-12-08-vote-on-impact.md`); task 8 families, arcs, works and "Why?": **done 2026-12-09** (same entry; works have no decision to estimate yet, so a works is covered by its law's account in "Why?").
- **Town map layers, rest (note 11), medium:** **done 2026-12-09**. A bill's impact (`progress/2026-12-09-impact-sheet.md`), gated per neighbourhood, and asks and upkeep (`progress/2026-12-09-map-layers.md`; `content/base/town_map_layers.jsonc`, `web/src/components/townmap`).
- **F7 need-aware reactions** with the policy responsiveness gate, large (`mandate-sim/src/policy`, population, economy).
- **V1 credit and blame**, large, after F7 *(may slip)*.
- **V2 endorsements**, large; **A1 no decorative attributes** with its lab gate, medium to large; **L1 the odds calibration gate**, medium (a new `mandate-cli` command).

**Engagement** *(may slip)*
- **E3** the dilemma pool: 25 dilemmas of DEC-100's 90–110 (large, through the content pipeline).
- **E4** NPC schemes in parallel and the next-move view (medium).
- **E5** the press covers the player's work (a `StorySource` in `mandate-sim/src/media.rs`; small to medium). **Done 2026-12-08** (`progress/2026-12-08-press-covers-work.md`).
- **E9** secrets and the fact-kinds registry (large; after G2).
- **E10–E11** walking rewards: curiosities, encounters, plaques, the lore page (large; after G2).
- **E12** the engagement gate (medium; a new lab command).
- **E13** conversation memory: priorities, once-only lines, callbacks (medium).
- **Content toward DEC-100's targets** (large, content pipeline): asks 17 (and 6 promises) of 40+; conversation lines 418 of about 800.

**Town, structure and quality**
- **G2 hidden places**, medium (`place_is_hidden` is a stub in `mandate-protocol/src/knowledge.rs`).
- **Layout polish**, small to medium: two pavement cells on busy 45° streets; the town map's bake moved into the town worker (`web/src/hub/town.worker.ts`, `web/src/hub/render/townMapRenderer.ts`); per-district street fields.
- **Character appearance as a registry**, with pronouns, medium (pixel-art P1; `web/src/components/portrait/look.ts` stands in).
- **Detours** (one or two organisation posts, DEC-020 note), medium; not in IMPLEMENTATION_PLAN's waves, so possibly M7.
- **Modes and difficulty** *(may slip)*: DEC-102 clause 4's Standard mode and Story's forgiveness (how fast voters forget), medium; difficulty presets as data, medium (numbers in (c)).
- **The tutorial**, large (web): the first chapter as a guided chapter from a web step list.
- **Text pass 2** with BEING_THERE's B6 lines, large, through the content pipeline (the owner's blind sample at the end).
- **PWA polish**, small. **Performance**, medium: the budget re-baseline, the React Compiler evaluation, the large world's first message (2.5 s) and world generation in one worker message.
- **Old saves**, small: recent versions in the corpus (the fixtures in `crates/mandate-save/tests/fixtures` stop at v27).
- **The landing page rewrite**, medium (IMPLEMENTATION_PLAN W6: the pitch, screenshots of the street as it is now; needs (a) 10).
- **Tooling extras** (on hold since 2026-11-20), small to medium each: the constitution sandbox, performance tracking in CI beside the size budget, the town atlas, an offline playtest summary for testers (the last before the checkpoint).
- **A quality-diversity strategy map**, medium, a lab report (IMPLEMENTATION_PLAN W2; not on this list before).

### (c) The end-of-M6 tuning pass and the tester checkpoint
1. **The tuning pass**, large, over `TUNING_QUEUE.md` (about 70 rows) in its order: re-run the audit and the bots at 16 and 32 seeds; tune one system at a time from the vote model outward, each change with a balance entry; re-fit what is fitted (the impact estimate's coefficients, the start ratings, the arc scorer and the audition); re-enforce every gate made report-only (`ladder_learned`, `knowledge_matters`, `skill_gap`, `audit gate`, `fiscal_spendthrift_breaks`, DEC-102's skip bars, the impact report's thresholds) and re-pin. It settles (a) 6, the arcs' raise rates and the third year's gap, the draft's draw among kinds, lobbying's party argument, the short-time review, the streets' cooldown.
2. **The menus restyle**, (a) 5, at the end of M6.
3. **Before the checkpoint:** the engine under its 9.5 MiB budget (the CI guard); the landing page shipped; the offline playtest summary. The engine back under 9.5 MiB **done 2026-12-07** (`progress/2026-12-07-size-pass-2.md`: 9,884,632 to 9,284,699 bytes raw, 2.71 to 2.58 MB gzipped, sorts and ordered-map building compiled once; budget and guard 9.5 MiB); staying under it stays open to the checkpoint.
4. **The tester checkpoint:** the owner plus 3–5 testers with the §29.3 questions and the engagement questions ("did you care about anyone?"); the real VoiceOver/TalkBack playtest (`docs/development/A11Y_PLAYTEST.md`). M7 starts only on approval.

## The player's impact (owner, 2026-12-01; a standing goal)
"One key aspect of the game is that the player feels they are impacting the world, so their decisions make an impact to the town and each run can feel very different as they make different decisions." Every system and story is judged by it. Where it stands (SIMULATION_AUDIT, 2026-11-23, before fixes 1–3, 5, 6 and 8): the player's own fate moves a great deal (first-election wins 6% idle, about 80% engaged); their effect on the town is real but small (unemployment −0.5 to −0.7 points over six years; the services worry unmoved); 38% of towns never change the executive's party (fix 4; since 2026-12-02 22.6% at 16 seeds, 33.1% on the same tree before); dead mechanisms (fix 7, wired 2026-12-02); and a term's calendar stories landed on the same turns in every world (term probe, 2026-12-01; since term pacing, 2026-12-02, they vary: below). Next:
1. **Measure it:** twin worlds played a term under different decisions, compared on jobs, rents, homes, services, who holds power, and which stories ran and how they ended; a standing lab report (and a gate once tuned). **Built (2026-12-01):** `lab impact-report` (`docs/design/research/IMPACT_REPORT.md`; report-only). 12 worlds, eight styles, a term each: decisions change a run 0.68 as much as the world does (divergence 0.38 against 0.55), mostly through laws and story exits; the engaged player's town ends with the same unemployment as the passive one's in the median world (−0.55 points on average over 40 worlds); a housing law adds 0.46% to the stock and takes 0.15% off the rent; no style changes which party runs the town (supports fix 4); the calendar stories land on turns 9, 19 and 21 in about 90% of worlds, and year 3 is quiet from turn 57; the only place a player saves is the community centre. Ranked fixes in the report.
2. **Audit fixes 4 and 7.** **Done (2026-12-02**, `progress/2026-12-02-audit-fixes-4-7.md`; `SIMULATION_AUDIT.md`, "After fixes 4 and 7"). Mechanisms, no tuning (save v41): time for a change (an office counts its party's consecutive terms; the party pays a cost a term beyond its first, its own factor on election night), a credible challenger when the governing party is weak (a known member of another party stands more readily, recruits are abler), an outgoing holder's scandal follows the party's nominee, party ID's credit judged against the nation's approval, and the player's coattails and campaigning for the ticket; β's thresholds set to the polarisation races see, the partisan filter kept (alive since fix 1), cohort trust moving with the record and scandals and read as turnout's duty. New topic `audit turnover`. Executive party never changed in 30 years 33.1% → 22.6% (`stuck --seeds 16`); the governing party keeps 49.9% of races where its approval trails the nation's (58.4%). Not moved: the executive's party at a term's end differs between styles in 1–4 of 40 worlds (0–2 before); at their first-guess weights the coattails do not add to it; an idle councillor keeps the seat in 5% of terms (30%). In `TUNING_QUEUE.md`.
   - **The size, speed and reach of a law's effect** wait for the tuning pass (owner, 2026-12-02: "Wait for tuning"); `TUNING_QUEUE.md` holds the figures from `lab impact-report`. **Waiting on the owner at the tuning pass** (Open (a) 6, (c) 1).
3. **Make it visible:** story exits that leave marks in the street; the career card and the turn's passage name what changed because of the player. **Done 2026-12-02** (its five parts below); what each left is in Open for M6 (b), and DEC-116 waits on the owner (Open (a) 2).
   - **Disasters you can see in the street** (**done 2026-12-02**, `progress/2026-12-02-visible-disasters.md`; owner, 2026-12-01: "For a sink hole arc will users actually see it in the town?" No: the street draws faults, building sites and closed works, but no disaster. The engine sends each neighbourhood's damaged homes and people away (`TownHoodDamageView`, `displaced_away`); the web draws neither). Draw the sinkhole through the faults' cue system (a hole behind a cordon while open; filled, or the road rebuilt, by its exit; boarded homes where people left for good), the flood's damage (sandbags, a tide mark, boarded windows until repaired), and picture the hole itself on its front page. One batch: cues in the art kit (`tools/pixelkit/art/mandate/faultCues.ts`), the sinkhole's spot sent like a fault's, the damage view drawn.
   - **Laws you can see in the street** (**done 2026-12-02**, `progress/2026-12-02-laws-in-street.md`). Audit: no law left anything in the street (works projects were kept by neighbourhood but no view sent them; housing, rents, jobs and services are kept town-wide, a 300-home law 0.4% of the stock). Now the town view carries each neighbourhood's marks from the state a law changed (`TownHoodStateView.marks`): works by their stage (a site behind hoarding, a plaque once open, stalled, abandoned), a homes programme's building sites while it delivers, tenants' notices while a rent cap is in force, shop fronts trading while grants are paid, planters while parks money flows; only laws enacted since play began, each gone when its state reverts. Laws with nothing physical (transfers, taxes, wage floors, the safety, health, transport and social lines, zoning, plant and farm subsidies) leave none. Large counts in the text now take the locale's thousands separator ("16,857 jobs"). Open: per-neighbourhood housing so the sites follow the homes; marks for transport and clinic hours; the works art kit's full sites.
   - **Housing by neighbourhood** (**done 2026-12-02**, `progress/2026-12-02-hood-housing.md`; DEC-116 proposed). A town's homes, building pipeline and vacancy are kept per neighbourhood (the town's are their sums; rent and price stay the town's, DEC-019). Builders answer their neighbourhood's vacancy and lean to land; zoning and a homes programme with an `area` act there only; a programme with no area builds where builders would; movers settle where homes stand empty; a door stands empty by its neighbourhood's vacancy; the homes mark stands where the programme's homes start; the newcomers' story eases on its neighbourhood's vacancy. A 600-home programme for a town's smallest district adds 28% to its homes in two years (+1.3% with no area), the town +1.6% either way. Save v42. Open: a rent of the neighbourhood (a premium on local vacancy), moves between a town's neighbourhoods other than arrivals, the street's boarding and building sites by neighbourhood (the view sends `housing` per neighbourhood; the web still reads the town's).
   - **Works, transit and clinic hours you can see; laws on the town map** (**done 2026-12-02**, `progress/2026-12-02-works-visible.md`). The works art kit's full sites (DEC-099, round 8) are drawn in the street for the works it knows, each on its own ground and by its stage (approved: the site board; building by percent; open with its plaque; stalled and abandoned decaying with the months idle): a flood wall along a run of the water's edge, a community centre on the neighbourhood's first plot of land kept for building (an incubator round its campus's own building), a road scheme on the carriageway; the stage's cue on the green is the fallback where the plan has no such ground, and works the kit has no kind for (a park, market stalls) keep their cues, now with a planning notice while approved. A transit service (a law of the infrastructure line paying for its service) posts a new timetable at a stop of the districts it serves; clinic hours are posted on the door of the clinic the bill is bound to; both go when the money stops. The town map shows a row of law badges under each neighbourhood's name, and each neighbourhood's button names them ("laws you can see here: works approved, not yet begun"). Open: berths, a reservoir and a park have no kit site; lit cabins, idle loops and the works' shadows are not drawn; the wall's run is the neighbourhood's longest bank, not where the flood reached.
   - **The career card and the turn's passage name what changed because of the player** (**done 2026-12-02**, `progress/2026-12-02-your-mark.md`). From what the engine keeps, never a counterfactual: the laws the player sponsored or voted for since they arrived (`policy::backing`), with each law's measured mark (a homes programme's own starts from its ledger, in the district its area names; its works open, being built or approved; a rent cap's households; the businesses a street-trade grant pays), else what the law does; and the stories the player had a hand in (a beat they did, or an exit that read their law) whose exit the content credits, by its headline. `ImpactLineView` on `CareerCardView.impact` (at most 4: story exits and opened works, then counts by size, works under way, laws) and `OverviewView.impact` (at most 3: what the turn made news: a law enacted, a works opened, a story ended, a programme's first home or another hundred); the change first, then the act ("5 homes started in Old Hill. You brought it in: Affordable housing programme."); `mark.ftl`. A passive player's card names nothing. A story's credit lasts the run (`progress/2026-12-02-mark-followups.md`): the Legacy record notes each run the player did a beat of as it reads the turn (`ActState::hands`, save v44), so the card still credits a story whose beats the log has forgotten (four years). Open: jobs kept and rents held (the ledger's estimates) are not shown.
4. **Variety between runs:** the remaining planned stories. **Partly done** (term pacing and story gaps, below; the DEC-109 amendment waits on the owner, Open (a) 1). Term pacing done (2026-12-02, `progress/2026-12-02-term-pacing.md`; STAGED_ARCS corrections 30–33): no story ends before it has been live two turns (23 of 72 drafted openings did before turn 2; none now); the budget round, the rival and the favour begin on a keyed day of each world (first turns over 12 worlds: one value each before, 6, 4 and 6 after); a quiet place gets a story waiting on its stagger; the developer's paper pictures a plot. Story gaps done (2026-12-02, `progress/2026-12-02-story-gaps.md`; STAGED_ARCS corrections 36–37; DEC-109 amendment proposed): the creditor brings the call (a measure of theirs tabled, the favour called in on a bill they sponsor or take up): favours that reached their turn over 12 terms 0 → 4, exits all `settled` → 6 `repaid`, 7 `settled`; the director's power 3 (an opportunity waits for a quiet place) and the first opportunity, the streets, a story a calm town raises: turns with no story at home 15.7% → 13.9%, longest gap mean 7.8 → 5.9. Left: the third year's stretch where the year's petition came earlier (4 of 12 worlds keep a gap of 9 to 14 turns there: the streets' 365-day cooldown, a tuning question), and more opportunities (the developer, the buyer, the team, the institution are still matters). Also left: the bridge (owner, Open (a) 9), the strike, the heatwave and the recount (Open (b)).

## Done record

### Done by 2026-11-20 (the first list)
- **Town:**
  - Layout v2 with the street rework, diagonals and street ends (DEC-090).
  - The walkable town as the main screen, with the tabbed pocket, keyboard walking, battery fixes, the Town | Country toggle and the night passage (W1–W3, DEC-088).
  - The town map overview (DEC-086).
- **Baselines, town views and hazards:** B1, B2, B3 and G1.
- **Knowledge:** the ledger and notebook (K1–K6, DEC-091), including the local-knowledge option.
- **Conversations:**
  - the engine, lines and protocol (C1–C3);
  - the talk panel, now the **dialogue mode** with speech bubbles and portraits (C4, DEC-093).
- **Per-neighbourhood concerns:** N1.
- **Offices from the constitution:** R1 (DEC-098).
- **Ground-game rebalance, informed bot styles and the gate ladder:** E1 (DEC-097).
- **Daily routines and last-seen:** S1 (DEC-031).
- **Enterable places:** the council chamber, town hall and diner (DEC-088).
- **Country map open layers:** DEC-089.
- **Art:** interiors (round 7) and the works kit with stall and decay (round 8, DEC-099).
- **Tooling:** bug report and replay; the content workbench (doctor, designer page, corpus).
- **Designs:**
  - ENGAGEMENT plus its research;
  - the extensibility audit;
  - DEC-097 to DEC-100.

- **Done 2026-11-20 (live):**
  - N2: voters weigh their own district's worries.
  - PL1: places with purpose.
  - Talk markers, and People merged into the Notebook.
  - Text read-through pass 1, with the relevance fixes.
  - E2: the director's variety and pacing.
  - U1: one condition language.
  - Time skips with directives, interrupts and the summary.
  - Act 1 endings and the Legacy record.
  - E6–E8: asks and promises (engine, content, bots).
  - F1, F2a and F2b: policy families in the simulation, with works projects.
- **Done on the branch:** E7, the asks screens (the Today block, casework, the promise picker, the badge), with the skip-summary fixes.

### Priority while tokens are tight (owner, 2026-11-20): done but V1

Run 2–3 agents at a time, in this order:
1. **U1:** one condition language. It unblocks E3, E6, F1 and E13. **Done 2026-11-20** (`progress/2026-11-20-m6-u1-one-condition-language.md`).
2. **E6–E8:** asks and promises, the goals layer. **Done 2026-11-20** (`progress/2026-11-20-m6-e6-e8-asks-and-promises.md`, `progress/2026-11-20-m6-e7-asks-protocol-and-the.md`).
3. **Time skips, then Act 1 endings and Legacy:** Act 1 can be finished, and its length target met. **Done 2026-11-20** (`progress/2026-11-20-m6-time-skips-act-1-endings.md`).
4. **F1–F3:** policy families, engine and views. **Done** (F1, F2a, F2b 2026-11-20, `progress/2026-11-20-m6-f1-f2a-f2b-policy-families.md`; F3 2026-11-26, `progress/2026-11-26-m6-f3-policy-families-in-the.md`).
5. **R2,** then **V1**. R2 **done 2026-11-20** (`progress/2026-11-20-m6-r2-offices-from-the-constitution.md`); V1 **open** (Politics depth).

On hold until then:
- the content-pipeline pilot (E3, which needs U1 anyway): **done** as the pilot arc (`progress/2026-11-25-pilot-arc-the-zoning-fight-and.md`);
- the four-room art round: **done** (`progress/2026-11-30-four-interiors-entering-on-arrival-walking.md`);
- tooling extras: **open** (Quality and tooling);
- the draft of three openings: **done** (A7, A8 and the front pages; Game structure);
- the tutorial: **open**.

### Running (2026-11-26): all done
- **X3:** stand-ins play exchange scenes, so the grader measures the arcs' turns. **Done 2026-11-25** (`progress/2026-11-25-exchange-scenes-x3-stand-ins-play.md`).
- **The pilot arc:** the zoning fight, with a ledger of what an arc costs. **Done 2026-11-25** (`progress/2026-11-25-pilot-arc-the-zoning-fight-and.md`).
- **Merging:** B1 (the town calendar, one date per turn, regulars; save v32), then the WASM size pass. **Done:** B1 (`progress/2026-11-25-the-town-calendar-and-regulars.md`, merge dd42736); the size pass merged 2026-11-30 (`progress/2026-11-25-the-engine-s-download-size.md`, merge 72c44d9).

Done since 2026-11-24 (live): the power broker (note 27), conversations narrowed and tied to role (note 26), exchange scenes X1, X2 and X4, staged arcs A1–A4, industries and named plants, the impact estimate, the pocket rework (DEC-113), lobbying as a conversation (note 29).

### Next (queued, in order; three builders): done but the items in the open list
0. **Queued by the owner on 2026-11-26, to start as builders free (in this order):**
   - **The draft as front pages, and a one-button title page** (on A8): each opening is its town's local paper (masthead, the arc's pitch as the headline, the town rendered from its layout, the cast's portraits, the seat); a carousel on phones that shows a sliver of the next paper and dots, no auto-rotate, side by side on desktop; the audition's wait as "the presses are rolling". The title opens with the landing page's masthead and "Begin a career"; size, mode, storyteller, scenario and seed fold under "Set up your country". Draft the budget round only when nothing better qualifies; sharper pitch lines. The career card shares the style. **Done 2026-11-30** (`progress/2026-11-30-front-pages-the-draft-as-papers-and-a-one-button-title.md`; `web/e2e/draft.spec.ts`), with the follow-ups of 2026-12-01 and 2026-12-02 below. Left: the career card in the papers' style (**open**, with the menus restyle, Open (a) 5).
   - **Four interiors** (DEC-088): the news office, the party office, the community centre and the union hall, with hotspots for their verbs; entering a building on arrival (note 6 below); people walking off after a conversation (note 7). **Done 2026-11-30** (`progress/2026-11-30-four-interiors-entering-on-arrival-walking.md`; `web/e2e/interiors-round9.spec.ts`).
   - **Consequences (DEC-115):** the budget's room on the proposal sheet; "Why?" naming the programmes behind a cut or a rate rise; the fiscal hole reachable and played as an arc; insolvency and the tier above's administration; a spendthrift lab check. **Done 2026-11-30** (`progress/2026-11-30-the-town-can-break.md`; `crates/mandate-worldgen/tests/fiscal.rs`, `web/e2e/fiscal.spec.ts`; the arc `arcs/fiscal_hole.jsonc`; the spendthrift check `lab fiscal`, report-only until the tuning pass).
   - Built and waiting to merge (2026-11-26): F4/F5 and F6, A7 with A8, the short-time review (DEC-110 amended), the career card, the first new worries, the WASM size pass. **All merged** on 2026-11-26 and 2026-11-30 (48e62db, 5452c1e, 1f1c82e, cf1666f, 0ac1816, 72c44d9).
1. **Being there (DEC-114), on B1:** B2 faults and casework; B3 doors; B4 street dressing; B5 fundraising, press, the bribe and the leak as conversations. Two at a time at most (street and talk panel). B1–B5 **done** (B1 above; `progress/2026-11-26-upkeep-with-faults-and-casework-on.md`, `progress/2026-11-26-doors-households-the-doorstep-and-a.md`, `progress/2026-11-26-street-dressing-with-faults.md`, `progress/2026-11-26-fundraising-the-press-the-bribe-and.md`). B6, the lines, **open** (with text pass 2).
2. **The cold open, after X3:** A7 the audition; A8 frames, the draft screen, the first-beat guarantee; crises rewritten as arcs and about a dozen new ones (sized by the pilot's ledger); the career card and stepping away (note 23). A7, A8 and the career card **done 2026-11-26** (`progress/2026-11-26-staged-arcs-a7-the-audition.md`, `progress/2026-11-26-staged-arcs-a8-frames-the-draft.md`, `progress/2026-11-26-the-career-card-and-stepping-away.md`). New arcs **partly done:** eleven built, with 16 templates in `content/base/arcs` (the zoning fight, the fiscal hole, the institution, the developer, the newcomers, the buyer, the water, the sinkhole, the team, the missing money, the streets: `progress/2026-11-25-pilot-arc-the-zoning-fight-and.md`, `progress/2026-12-01-arcs-batch-1.md`, `progress/2026-12-01-arcs-batch-2.md`, `progress/2026-12-01-arcs-batch-3.md`, `progress/2026-12-01-missing-money.md`, `progress/2026-12-02-story-gaps.md`); the bridge (owner, Open (a) 9), the strike, the heatwave, the recount and the party row are not built, and today's crises are not yet rewritten as arcs with endings (Open (b)).
3. **Policy families:** F3 with the impact estimate on proposals, then F4 and F5, then F6 and works you can see. F3–F6 **done 2026-11-26** (`progress/2026-11-26-m6-f3-policy-families-in-the.md`, `progress/2026-11-26-m6-f4-f5-the-first-pack-of-policy-families.md`, `progress/2026-11-26-m6-f6-the-proposal-sheet-in.md`); works you can see **mostly done 2026-12-02** (`progress/2026-12-02-works-visible.md`; what is left is under Policy families).
4. **The first new worries,** with upkeep you can see. **Done 2026-11-26** (`progress/2026-11-26-the-first-new-worries.md`; upkeep as B2 and B4).
5. **Structure and quality:** the structure-only refactor; fallible answers FA1–FA5 (five owner questions first); text pass 2. The refactor **done 2026-11-23** (commit e8ab425: `crates/mandate-content/src/types`, `crates/mandate-content/src/validate`, `crates/mandate-sim/src/actions`, `crates/mandate-cli/src/bots`, `crates/mandate-cli/src/doctor`, `crates/mandate-sim/src/narrative/director` as folders); fallible answers **open, waiting on the owner** (Open (a) 8); text pass 2 **open**.
6. **May slip to M7:** E3–E5 and E9–E13; V1; difficulty presets and the DEC-102 gates enforced. All **open** (Open (b), marked *(may slip)*).
7. **End of M6:** the tuning pass over `TUNING_QUEUE.md`; settings, accessibility with a screen-reader test (the layer and its automated checks done 2026-12-02; the real playtest at the checkpoint, `A11Y_PLAYTEST.md`), PWA, docs, the tutorial; the tester checkpoint. Status: the tuning pass **open** (Open (c)); settings **done 2026-12-01** (`progress/2026-12-01-settings.md`); the accessibility layer **done 2026-12-02** (`progress/2026-12-02-a11y.md`); PWA **open**; docs (D1) **done 2026-12-02**; the tutorial **open**; the tester checkpoint **open**.
   - **The in-game menus in the landing page's style** (owner, 2026-12-01): discuss with the owner at the end of M6, and plan before building. First a look agreed with the owner (palette and type from the landing page and the front pages, what each kind of surface gets: masthead, kicker, rules, or plain; contrast in light and dark) with mock-ups of a few screens; then an implementation plan; only then a builder. Estimate: one batch (the theme is already shared variables in `web/src/styles.css`, about 60 hard-coded colours elsewhere; the front pages' parts exist in `front.css`). **Open, waiting on the owner** (Open (a) 5).

Merged without an item of their own here: the debate's screen, X2 (7c94f0d; `web/src/components/exchange`, `web/e2e/exchange.spec.ts`); the e2e seeds re-picked (53e1c0a); the Places tab's budget of six (60ec2dd, Open (a) 4); the skip link's race (be3894c); election night never covered by the next click (edcd0d5, `web/e2e/ballot.spec.ts`); DEC-098 compliance (`progress/2026-12-02-tier-generic.md`); native = WASM parity and portable floats (`progress/2026-12-02-wasm-parity.md`, `progress/2026-12-02-portable-minmax.md`); flaky specs fixed (`progress/2026-12-02-deflake.md`).

### Found in play and fixed (2026-12-01 to 2026-12-02)
- **Interiors: name tags crowd out hotspots** (found in CI, 2026-12-01; **fixed 2026-12-01**, `progress/2026-12-01-small-fixes-1.md`). A person's name tag over a hotspot's tile takes the tap, and the room hides the hotspot's marker where it would overlap a tag, so on some fonts (CI's) the party office's accounts cannot be tapped at all. A hotspot must always stay reachable by a tap: its marker wins over a tag, or tags do not take taps on hotspot tiles. Now both: a hotspot's tiles win over a figure reaching over them, a tag over a hotspot its person is not at gives the tap to the hotspot (`interior/tap.ts`), and markers are never hidden (drawn over tags). The spec's fallback and its `crowded-hotspot` note are gone.
- **Interiors: a crowd boxes the player in** (seed 4242's party office at the start, 21 present in a 12×9 room; **fixed 2026-12-08**, `progress/2026-12-08-small-notes-6.md`). Loose people (no spot) stood in breadth-first order from the door and ringed it. Now as many stand as fit comfortably: the door and the tiles round it clear, nobody loose beside another, every floor tile still reachable from the door, a free tile beside each; the rest are in the room's list, the "!" first (`interior/cast.ts`). The e2e's by-hand fallback stays and notes which path ran.
- **Interiors: crowded rooms on a phone** (seen in the fix's screenshot, 2026-12-01). With a dozen people in the party office, tags stack and a marker drawn over a tag splits a name ("P•rk keeper"); an unnamed marker sits by the noticeboard. Thin out the tags (the nearest few, or names on tap) so names and markers both read at 390 px. **Fixed 2026-12-01** (`progress/2026-12-01-small-fixes-2.md`): each person shows an icon (talk bubble or "!", a 44 px target); names show within about two tiles of the player, for whoever they stand by or walk up to, and on hover; hotspots are always named and nothing is placed over a name (`interior/labels.ts`).
- **Interiors: two kinds of icon** (owner, 2026-12-01; **done 2026-12-01**, `progress/2026-12-01-small-fixes-3.md`). The talk bubble at 14 × 12 read almost as the "!", so the whole room looked as if it wanted attention. Anyone now shows a small, quiet plain round dot (no glyph; the same 44 px target, the same accessible name); the "!" bubble (accent) stays for someone with something for the player, the engine's `has_news` (`interior/labels.ts` `iconKind`). Shape and size differ, not only colour. Note: at the start of a game `has_news` is true for nearly everyone the player knows (any topic not asked this week), so a room can still be all "!" until the engine's signal is narrowed (follow-up, engine). **Done 2026-12-01** (the next item).
- **The "!" is rare** (owner, 2026-12-01; **done 2026-12-01**, `progress/2026-12-01-news-marker.md`). The "!" over a person (street and rooms, the engine's `has_news`) is only for someone with something for the player: an open ask of theirs, a part in a live arc the player knows of, a lead in the notebook to them, or something they could tell now that they could not when last asked (`TalkState::told`, save v38). Across 8 worlds the share of known people with it went from 100% at turns 0, 5 and 20 to 0%, 2–4% and 2–14%; the party office at turn 0 from 29 of 29 to none.
- **Interiors: the room fills the phone** (owner, 2026-12-01; **done 2026-12-01**, `progress/2026-12-01-small-fixes-3.md`). On a 390 × 844 phone the room was drawn at about three-quarters of the width. It is now drawn edge to edge (`interior/scale.ts`): a whole number of device px per art px where that fills at least 95% (the frame beside the walls may be cropped, never the floor or walls), else on a screen of two or more device px per CSS px the exact fit, nearest-neighbour; never over 4 CSS px per art px on a desktop. People, icons and tap targets grow with it. The rooms are about square and the phone's view tall, so some space stays above and below.
- **The history list shows an event twice** (seen 2026-12-01, the screenshot why-spotlit-desktop.png): "Vellenbridge voted down the Transit frequency bill (3–4)" appears as two rows on the same date. Check whether the storyteller's spotlight on an event is listed as its own row beside the event (the Why chain now says it once; the list may need the same). **Fixed 2026-12-01** (`progress/2026-12-01-small-fixes-2.md`): it was the spotlight (a `StoryDevelopment` of a `TownEvent`, which reads as the event); the overview no longer lists it beside the event.
- **A front page's picture should show its story** (seen live 2026-12-01, the buyer's paper; **done 2026-12-01**, `progress/2026-12-01-front-followups.md`): "A buyer looks at the old works in Church Quarter" is pictured with the town centre. Picture the arc's place (the works, the brook, the hall) when the opening has one, and caption it with that place. Also seen and fixed in text the same day: the buyer and water standfirsts opened a sentence on a works name, which reads lowercase ("the Vellhaven engine works shut…"). Each arc frame names the role its picture shows and a caption; the picture is centred on the building itself (its footprint and roof), not the pavement before its door, a neighbourhood on a plot being built on or its street, else the town hall. A water paper once seen falling back to the town hall was not reproduced: in 228 drafted openings (59 water; small, medium and large, numbered and random seeds) every picture was found in its town's layout (`pictureProbe.test.ts`). A paper still drawing read the same as a fallback, so `data-pictured` is now set only once drawn, and both the engine (`mandate-wasm/tests/draft.rs`) and the browser (`draft.spec.ts`) check that the picture is in its town and found. A short phone (an iPhone SE) fits each paper in 560 px.
- **Engine size pass** (2026-12-01; **done 2026-12-01**, `progress/2026-12-01-size-pass.md`: the content pack stored deflated, 10,636,583 to 9,606,008 bytes raw, gzipped unchanged at 2.61 MB; budget and guard 9.5 MiB). The budget was raised to 10.25 MiB to merge the startup-speed work (engine 10,459,768 bytes raw, 2.58 MB gzipped after consequences; about 288 KB left). Before the tester checkpoint, find what grew (TEST_STRATEGY, "Engine download size") and bring the engine back under 9.75 MiB, then lower the budget in `ci.yml` and `web/vite.config.ts` to match. **Done 2026-12-01:** the size pass came after the startup-speed merge, so the engine is 9,606,008 bytes, under 9.75 MiB, with the budget and guard at 9.5 MiB in `.github/workflows/ci.yml` and `web/vite.config.ts`; staying under it is Open (c) 3.
- **More indoor places** (owner, 2026-12-01: "We should also add more indoor places"). Seven places can be entered today (the council chamber, the town hall, the diner, the news office, the party office, the community centre, the union hall). Next, the places the stories send the player to: **the works** (one interior for the factory, mill, mine and port: the manager's office over the floor, with the gate; the plant closure, the buyer and the water are set there), **the clinic** (the water's and the newcomers' doctor; the waiting list), **the school** (the zoning fight's and others' meetings; four arcs cast it as the hall) and **the business association** (the developer, the buyer's firm, the budget). Each with hotspots for its verbs and its regulars (DEC-088, as the four interiors of 2026-11-30), entered on arrival. Later, by need: the hotel, the university, the regional assembly and parliament (with the higher tiers). **Done 2026-12-02** (`progress/2026-12-02-interiors-round10.md`): the four rooms, a recipe for several kinds (`also`), visit verbs at their hotspots (`verbs`, an arc's visit beats by their button), the head teacher, the doctor and the harbourmaster preside (`presides`). Follow-up: a talk beat at a hotspot (the steward's corner) needs a place on the talk need: **done 2026-12-09** (`progress/2026-12-09-small-notes-8.md`).
- **Fiscal follow-ups** (from the consequences merge, 2026-12-01):
  - The ladder says a step once until the town is Sound again (`strain.peak`), so a town that falls back into the hole without recovering fully is not news. Decide under DEC-115 whether a fall back in after a long recovery should be. **Open** (Open (a) 11).
  - `fiscal.spec.ts` borrows the `proposal_at_the_desk_and_the_mine` seed; nothing guarantees that world has a desk proposal with a budget-room line. Add a seed requirement for one and point the spec at it. **Fixed 2026-12-01:** `proposal_with_budget_room_at_the_desk`.
  - Text pass: a proposal with no room says both "Paid from the budget as it stands" and "This year's budget has no room left for it… the rest is borrowed". The first line should give way to the second. **Fixed 2026-12-01:** with no room the engine sends no `paid_key`.
- **The missing money** (STAGED_ARCS §8 item 7; **built 2026-12-01**, `progress/2026-12-01-missing-money.md`). Money can go missing from any treasury's accounts (a rare keyed draw; a real loss the books and the fiscal ladder carry), the audit finds it as the budget year turns, and whether the official who signed for it took it is decided as it goes missing (a hidden fact about them, or none: an error). The arc (`arcs/missing_money.jsonc`, kind politics): signs → the find → the turn (an inquiry, the suspect named to the paper, the file closed) → the inquiry's report → named, owned, leaked, blamed or buried. Follow-ups: the case in the town's finance view and in "Why?", and an inquiry outside the focus: **done 2026-12-08** (`progress/2026-12-08-small-notes-5.md`).
- **The draft: three different openings** (owner, 2026-12-01; **done 2026-12-01**, `progress/2026-12-01-draft-variety.md`). Three templates were not three stories: a live check drew the hall on the cuts list, flats for a plot and "X plans to build higher" three times (two papers on building homes), and 6 of 19 probe drafts held two of a kind. Each arc names a `kind` (housing, works, budget, hazard, politics); a draft holds one of a kind, the scan looks further before it repeats one (never, in the 19 probe worlds), and when more kinds qualify than fit, a keyed draw by quality picks which, so the kinds spread across worlds (drafts carrying housing 18, budget 15, works 12, hazard 6 before; 14, 14, 15, 14 after).
- **Draft polish: the papers on a phone, the sinkhole, optional people** (owner's queue, 2026-12-02; **done 2026-12-02**, `progress/2026-12-02-draft-polish.md`). A five-person paper (the developer's) was 684 px tall on an iPhone 13, against 664 px under Safari's bars, and a long zoning paper 669: on a phone a cast of five goes in one row, and a page that would still be taller than the screen crops its picture lower (never a person or a line of the story). Every paper of seeds 1–100, small and medium, now fits both phones (at most 664 and 511 px); `draft.spec.ts` checks the five-person paper on both and a longer one still. The sinkhole is drafted, rarely (9 of 200 small worlds, 1 of 100 medium, none of the 19 probe worlds): the ground gives way in play only and the draft reads the world after one monthly draw, so it is left as it is (STAGED_ARCS correction 34). Arc text can name an optional person: `$<role>_cast` is `yes` or `no` for each optional role (correction 35); the favour's called-in line names the colleague who could stand in, the sinkhole's first line the old hand.

## Engagement (DEC-097, DEC-100)
- **E3:** the dilemma pool. Written to recombine with the town's details; content targets below. **Partly done 2026-12-09** (`progress/2026-12-09-dilemmas-e3.md`): 25 new templates, 49 in `content/base/dilemmas.jsonc` (DEC-100 asks 90–110); they read live details (a named plant, the unions, the club, an open proposal's places, a recent disaster, the player's law, the treasury) and the region's and nation's institutions through the constitution. The cold open put the crises into staged arcs instead (DEC-101).
- **E4:** storylines, with NPC schemes running in parallel. **Partly done:** storylines are staged arcs since A2 (`progress/2026-11-24-staged-arcs-a2-the-director-on.md`), 16 templates in `content/base/arcs`. **NPC schemes done 2026-12-08** (`progress/2026-12-08-npc-schemes.md`; save v53, renumbered at merge):
  - An NPC deeds log and `npc_did`. Schemes are arcs that move on real deeds and run beside the director's places: `arc.rival_scheme` and `arc.broker_scheme`.
  - The next-move view shows from `known` of the schemer's plans, and a lead below that.
  - Measured over 12 careers × 5 years: a scheme stage outside a campaign in 12/12, all of them the broker's. The rival's scheme was raised in 1/12 and advanced in none, because the rival takes no NPC turns out of office.
  - Left for the tuning pass: the rival acting between campaigns.
- **E5:** the press covers the player's work. **Done 2026-12-08** (`progress/2026-12-08-press-covers-work.md`; save v49, renumbered at merge). The paper reports an exchange scene (`StorySource::Exchange`, DEC-112) and the player's statements, and now their work (`StorySource::Work`): a law they brought in or voted for, a public ask or promise kept or broken, a repair they pressed for, each traced to its log event (REQ-003) and slanted by the outlet's lean (a law by its signature against the outlet's lean). Engaged stand-in, 12 worlds × 78 turns: a story in every run, 81 in all (laws brought in 44, voted for 12, asks kept 16, promises kept 8, an ask broken 1; repairs 0); 9 hostile, 32 straight, 40 sympathetic. Left: a works opening has no log event, so it is not covered; the knobs (`media.work`) wait for the end-of-M6 tuning pass.
- **E6–E8:** asks and promises (engine, Today tab, content and bots). **Done 2026-11-20** (`progress/2026-11-20-m6-e6-e8-asks-and-promises.md`, `progress/2026-11-20-m6-e7-asks-protocol-and-the.md`).
- **E9:** secrets, plus the fact-kinds registry. **Open** *(may slip)*; hidden facts exist for scandals and the missing money only.
- **E10–E11:** walking rewards: curiosities, Easter eggs, encounters and plaques. **Open** *(may slip)*; only works carry plaques (DEC-099).
- **E12:** the engagement gate, including the cross-career repetition gate (DEC-100). **Open** *(may slip)*: no `engagement` lab command; the bots' ladder and `arcs grade` (repetition across careers, `progress/2026-11-25-staged-arcs-a4-stand-ins-the.md`) cover part.
- **E13:** conversation memory: priority, once-only lines and callbacks. **Done 2026-12-08** (`progress/2026-12-08-conversation-memory.md`; save v51). Lines carry a `priority` (0–3), `once` (speaker or run) and `after`; each part draws from the highest priority with a candidate, after the repetition guard. New conditions `player_did` (a deed, scope speaker, their street or here) and `ask_outcome` (accepted, kept, broken), and `$count` on `remembers`; 37 reactive and story lines. `talk --coverage` (16 seeds × 5 years): no once-line repeated; the bots make no small talk, so a read-only probe of greetings and small talk with people met before gives a reactive share of 78% (target 25%, led by the `remembers` lines). Left for the end-of-M6 tuning pass.
- **Act 1 content targets (DEC-100):**
  - about 90–110 dilemma templates; **25 today**;
  - 12–15 storylines; **16 staged arcs today** (met in number);
  - 40+ asks; **17 asks and 6 promises today** (`content/base/asks`);
  - about 800 conversation lines; **418 today** (`content/base/conversations/lines.jsonc`).
- **A per-run twist:** an opening-condition registry (DEC-100). **Replaced** by the cold open (owner, 2026-11-21, below): **done** as A8's frames (`progress/2026-11-26-staged-arcs-a8-frames-the-draft.md`).

## Policy families (DEC-092)
- **F1:** types and validation. **Done 2026-11-20** (`progress/2026-11-20-m6-f1-f2a-f2b-policy-families.md`).
- **F2a:** the lookup seam. **Done 2026-11-20** (same entry).
- **F2b:** families in the simulation, including **works projects** (DEC-099). **Done 2026-11-20** (same entry).
- **F3:** protocol. **Done 2026-11-26** (`progress/2026-11-26-m6-f3-policy-families-in-the.md`; `crates/mandate-protocol/src/proposals.rs`), with the impact estimate on proposals.
- **F4:** the first pack of 15–20 families. **Done 2026-11-26** (`progress/2026-11-26-m6-f4-f5-the-first-pack-of-policy-families.md`; 18 families in `content/base/policy_families`).
- **F5:** lab and coverage. **Done 2026-11-26** (same entry; `crates/mandate-cli/src/policies.rs`, the coverage gate in CI).
- **F6:** the proposal sheet (web). **Done 2026-11-26** (`progress/2026-11-26-m6-f6-the-proposal-sheet-in.md`; `web/src/components/proposal`, `web/e2e/proposals.spec.ts`).
- **F7:** need-aware reactions. **Open:** no `addresses` on templates or options, no responsiveness gate (large).
- **Works you can see (after F3):** the dress pass, the street, Today items and "See it". **Partly done:** the dress pass (B4, `progress/2026-11-26-street-dressing-with-faults.md`), works and laws in the street (`progress/2026-12-02-laws-in-street.md`, `progress/2026-12-02-works-visible.md`; `web/e2e/law-marks.spec.ts`), law badges on the town map. Today items and "See it" for works, kit sites for a park, a reservoir and berths, lit and moving sites and a flood wall where the flood reaches: **done 2026-12-08** (`progress/2026-12-08-works-you-can-see-rest.md`).

## Politics depth
- **V1:** credit and blame for laws. **Open** *(may slip)*: no track record per politician. `policy/backing.rs` (who backed which law) feeds the career card's mark, not votes.
- **V2:** endorsements. **Open:** a public endorsement in talk moves approval only (`mandate-sim/src/talk/mod.rs`); no endorser roles or follower weights.
- **A1:** no decorative attributes (DEC-095). **Open:** no attribute-effect lab gate.
- **P1:** the power broker acts (DEC-096). **Partly done 2026-11-25** (note 27, `progress/2026-11-25-the-power-broker-matters.md`; `mandate-sim/src/actions/broker.rs`): the broker leans on votes, backs a candidate with money and contacts, and can be lobbied, done a favour, opposed or exposed. Turnover, opposition by rumour and rival funding, and NPCs using the openings **done 2026-12-07** (`progress/2026-12-07-broker-rest.md`). Left: endorsements with large follower weight (with V2), the lab gates.
- **L1:** the odds calibration gate. **Open:** no `calibration` command in `mandate-cli`.

## Town and places
- **G2:** hidden places on the knowledge ledger. **Open:** `place_is_hidden` returns false for every place (`mandate-protocol/src/knowledge.rs`); `Subject::Place` exists.
- **Layout polish:** two-cell diagonal pavements, per-district street fields, and the map bake moved into the worker. **Open:** one pavement a side on 45° streets (`docs/design/research/TOWN_GENERATION.md`, "Not yet"); the town worker plans and packs art only (`web/src/hub/townJobs.ts`), the map bakes on the main thread.
- **Rooms for PL1 places**, such as the factory, school and clinic, in later art rounds. **Done 2026-12-02** (`progress/2026-12-02-interiors-round10.md`; `web/e2e/interiors-round10.spec.ts`): the works, the clinic, the school, the business association. The hotel, the university and the higher tiers' chambers come by need.
- **Character appearance as a registry** (pixel-art P1, DEC-098 §4). **Open:** the look is a stable pick from the person's key (`web/src/components/portrait/look.ts`); pronouns come with it (M6_ENGINE_CONTRACTS §5, question 16).

## Game structure
- **The draft of three openings.** Varied situations; each start names a constitution post (DEC-036, DEC-077). **Done 2026-11-26 to 2026-12-02** (A7, A8, `progress/2026-11-30-front-pages-the-draft-as-papers-and-a-one-button-title.md`, `progress/2026-12-01-draft-variety.md`, `progress/2026-12-02-draft-polish.md`): three papers of different kinds, each seating the player in a post. Left: the challenger start (Open (a) 3).
- **Representative-day UX.** **Done 2026-11-25** as DEC-114's one date per turn, the day you play (`progress/2026-11-25-the-town-calendar-and-regulars.md`; `web/e2e/calendar.spec.ts`).
- **Daily life:** household, health and finances. **Moved to M7** by IMPLEMENTATION_PLAN §4 (accepted 2026-11-23: "NPC stress and the player's wellbeing with daily life").
- **Detours (1–2):** organisation posts (DEC-020 note). **Open:** no organisation posts; not in IMPLEMENTATION_PLAN's waves.
- **Time skips** with directives and interrupts, to meet the Act 1 length target of 1.5–2.5 h (REQ-008). **Done 2026-11-20** (`progress/2026-11-20-m6-time-skips-act-1-endings.md`); skip stops narrowed (DEC-102 clause 7, 2026-11-25).
- **Act 1 endings and the Legacy record,** as a content registry. Legacy unlocks are deferred (DEC-100). **Done 2026-11-20** (same entry; `content/base/endings.jsonc`).
- **Ironman and Story modes.** **Partly done:** Ironman (one timeline) and Story (chapter checkpoints, DEC-008) are save modes on the title. Left *(may slip)*: DEC-102 clause 4's Standard mode and Story's forgiveness (how fast voters forget).
- **Tutorial:** the first chapter as a guided chapter, from a web step list. **Open.**
- **Settings:** quick mode, battery saver, local knowledge, reduced motion. **Done 2026-12-01:** a Settings dialog off the title (footer) and the game's ⋯ menu; quick mode offered once on the first career started on a device (DEC-088); motion follows the device unless overridden; the battery saver caps the street's and rooms' frames, rests the street sooner and sends fewer people out; local knowledge's default for the setup (`progress/2026-12-01-settings.md`; `web/e2e/settings.spec.ts`).
- **Difficulty presets as data;** the DEC-076 difficulty and story targets become gates. **Open** *(may slip)*: DEC-102's bars are measured and reported (`TUNING_QUEUE.md`, "Skip-only play"); difficulty is chosen by the start and rated by the stand-ins (DEC-102 clause 6, built with A4 and the career card).

## Quality and tooling
- **Text read-through, pass 2,** after the story content lands. **Open** (with BEING_THERE's B6 lines). Pass 1 done 2026-11-20 (`progress/2026-11-20-text-audit-1.md`); approved rewrites and the AI statement 2026-11-23 (`progress/2026-11-23-english-text-pass-approved-rewrites-prose.md`).
- **The accessibility layer, plus a real screen-reader playtest** (VoiceOver/TalkBack) at the tester checkpoint. **Layer done 2026-12-02** (`progress/2026-12-02-a11y.md`): axe-core over the key screens on phone and desktop in both themes with no serious or critical violation, a keyboard-only turn, a screen-reader smoke test, contrast, 44 px targets, focus into and back from sheets and dialogs, one live region for results and the turn's passage. The playtest itself waits for the checkpoint: its checklist is `A11Y_PLAYTEST.md`.
- **PWA polish.** **Open.** The update prompt and its browser test are done (note 18, `web/e2e/update-prompt.spec.ts`).
- **Performance:** a budget re-baseline and the React Compiler evaluation. **Open.** Startup is faster (`progress/2026-12-01-startup-speed-the-audition-a-slice.md`: the longest message while papers are made from 0.6–1.5 s to about 0.2 s).
- **Saves:** migrations for every format change (DEC-074), and a corpus of old saves loaded in CI. **Partly done:** the chain runs from v9 to v44 in `crates/mandate-save/src/lib.rs`, a migration written only where cheap (owner, 2026-11-24; AGENT_CONTEXT rule 9); recorded saves v17–v27 in `crates/mandate-save/tests/fixtures`. Left: recent versions in the corpus.
- **Tooling:** **open, on hold since 2026-11-20** (none built):
  - the constitution sandbox;
  - performance and size tracking in CI (the engine's size budget is a CI guard: `.github/workflows/ci.yml`, "Engine size budget");
  - the town atlas;
  - an offline playtest summary for testers.

## Release
- **D1 docs:** done (2026-12-02, `progress/2026-12-02-docs-d1.md`; the docs' paths and commands are checked by `scripts/check-docs.mjs` in `scripts/check.sh fast`):
  - OVERVIEW and DATA_MODEL;
  - EXTENDING (adding an office, a routine, a condition; writing for Mandate);
  - TEST_STRATEGY.
- **Refresh the landing page** with the walkable town (DEC-083). **Done 2026-11-20** (`progress/2026-11-20-m6-landing-page-refresh.md`). The rewrite before the checkpoint (IMPLEMENTATION_PLAN W6, owner 2026-11-24) is **open** (Open (b), needs Open (a) 10).
- **The tester checkpoint:** the owner plus 3–5 testers, with the §29.3 questions. M7 starts only on approval. **Open** (Open (c)).

## The order of 2026-11-21 ("Next when tokens refresh", owner): done but V1
0. **Order** (owner, 2026-11-21):
   1. the owner's play notes (items 1–11 below): **done** but notes 10 and 11 in part (below);
   2. **the simulation audit**: **done 2026-11-23**, fixes 1–8 done by 2026-12-02 (below);
   3. the cold open: **done** (A1–A8, the front pages, 16 arcs; the rest in Open (b));
   4. the refactor (alongside or before the cold open): **done 2026-11-23** (commit e8ab425; the queue of 2026-11-26, item 5);
   5. then F4/F5, F3/F6 and V1: F3–F6 **done 2026-11-26**; V1 **open**.

   **The simulation audit** is one agent task: lab experiments and a written report with charts (`docs/design/research/SIMULATION_AUDIT.md`), then fixes tuned against it and logged in BALANCE_LOG. It measures:
   1. **Policy responsiveness:** each policy's effect, sign and size across town types; that is, F7's gate.
   2. **Believable behaviour:** unemployment hurts incumbents; rents follow supply; migration follows jobs and rent; incumbency advantage; turnout patterns.
   3. **Sensitivity:** which parameters dominate outcomes.
   4. **Towns diverging:** whether towns stay distinct over 20–30 years.
   5. **Player leverage:** how much one councillor can move.
   6. **Stuck states:** debt spirals, towns that never recover, parties that never lose.
   7. **Readability:** whether "Why?" explains each change.

   The harness becomes a CI or nightly gate: **done** as `audit gate` in the nightly run, report-only until the tuning pass (`TUNING_QUEUE.md`, "`audit gate`, policy part").

   **Done (2026-11-23): measured, nothing changed.** The report is `docs/design/research/SIMULATION_AUDIT.md`; the runner is `crates/mandate-cli/src/lab/` (`mandate-cli lab run|twin`, `mandate-cli audit <topic>`). `audit gate` runs nightly and does not block yet. Verdict: stable, not yet effective. Fixes, in order (each tuned against the gate and logged in the balance log):
   1. **Record decides votes** (small): today re-election is 82% where unemployment fell and 80% where it rose. **Done 2026-11-23** (`progress/2026-11-23-audit-fix-1-the-record-decides.md`).
   2. **Rents bounded, private building restarts** (medium): today 7.8% of towns run away and building is stalled in 43% of town-months. **Done 2026-11-23** (`progress/2026-11-23-audit-fix-2-rents-bounded-private.md`).
   3. **Delivered results count in approval; the services worry reads service levels** (medium): today 12 of 15 laws cost approval. **Done 2026-11-24** (`progress/2026-11-24-audit-fixes-3-5-and-8.md`).
   4. **One-party lock broken** (medium): today 38% of towns never change the executive's party in 30 years. **Done 2026-12-02** (mechanisms; 22.6% at 16 seeds; `progress/2026-12-02-audit-fixes-4-7.md`).
   5. **Honest ledgers** (small): the homes ledger overstates fourfold. **Done 2026-11-24** (`progress/2026-11-24-audit-fixes-3-5-and-8.md`).
   6. Neighbourhood approval follows neighbourhood conditions (small). **Done 2026-11-23** with fix 1: each neighbourhood feels unemployment through its own factor (`SIMULATION_AUDIT.md`, "After fix 1").
   7. Dead mechanisms wired or removed: directional voting, the partisan filter, cohort trust (small). **Done 2026-12-02** (all three wired or found alive; same entry as fix 4).
   8. Texts corrected where the engine does not back them (small). **Done 2026-11-24** (`progress/2026-11-24-audit-fixes-3-5-and-8.md`); families' secondary lines are not yet under the backing rule.

   Fixes 9–12 (migration, commuting, turnout, crime) are M7. After the engine play notes and the asks fix merge, re-run topics 1, 2, 5 and 7: **done** (`SIMULATION_AUDIT.md`, "After fix 1", "After fix 3", "After fixes 4 and 7").

   **After the audit (DEC-106):**
   - the first batch of new worries: **done 2026-11-26** (`progress/2026-11-26-the-first-new-worries.md`);
   - the asset-condition model, with street cues (potholes, broken lights, overgrown parks as funding falls): **done 2026-11-26** as upkeep with faults and street dressing (B2, B4);
   - faith communities (fictional faiths, tendencies with spread within each faith, devotion levels; writing rules first): **M7**.
   It also checks **every system against what its docs and UI claim**, so nothing is described that the engine does not do (**done** as the audit's claims check, `SIMULATION_AUDIT.md` §8, and fix 8). Known gaps (owner question, 2026-11-21):
   - one labour market per town, with no commuting or job access between neighbourhoods or towns;
   - rent per town only (neighbourhood rent is a worry multiplier, not a market);
   - no moves between neighbourhoods except disaster displacement.
   (Since 2026-12-02 homes, building and vacancy are kept per neighbourhood and movers settle where homes stand empty, DEC-116 proposed; rent and moves within a town are still as listed.)
   **Later:**
   - a commuting layer (travel times between neighbourhoods and nearby towns, employment by neighbourhood from reachable jobs, rents by neighbourhood);
   - then transport (bus routes, rail, ferries as networks with service levels changed by families and works; vehicles drawn from the service level; DEC-095).
   This needs its own decision. (M7.)
1. **Cold open (the hook), with the openings drawn from the simulation:** **done** (DEC-101; A1–A8, `docs/design/STAGED_ARCS.md` §12–§16):
   - Run the 20-year history as now.
   - Scan every town in the country for situations that match **opening frames**: authored templates in U1 conditions, such as a plant shedding jobs, a recent disaster, a predecessor's scandal, a tight by-election or a budget hole.
   - Offer a draft of three real towns with real situations. If nothing matches, simulate forward month by month, up to a cap.
   - Each frame supplies:
     - the player's post (from the constitution);
     - a clock;
     - an ally and an opponent cast from the real people;
     - a seeded hidden fact (a small E9): **not built** (a frame's `secret`, Open (b));
     - a guaranteed first beat on turn 1 (the director).
   - The first chapter is about 15–20 minutes and ends in a payoff.
   - It replaces "the draft of three openings" and the "per-run twist".
   - **Crisis arcs, not votes:** warning signs → the break → escalation (people act each turn) → levers across systems → a branching resolution that leaves a visible mark. Rewrite today's crises to that template and add about a dozen new ones (the bridge, the water, the institution, the developer, the strike, the heatwave, the missing money, the newcomers, the sinkhole, the team, the recount, the buyer). **Partly done:** eight of the twelve built, with the zoning fight, the fiscal hole and the streets; the bridge (owner), the strike, the heatwave and the recount are not; today's crises are not yet rewritten (Open (b)).
   - **The audition:** for each candidate situation, copy the game and run it 6–12 months with passive, engaged and contrarian stand-in players. Score escalation, agency (passive against engaged), visibility and pacing, then offer the best three. Throw the copies away; the same seed gives the same draft. The same tool runs in CI as the grader for crisis content (folds into E12). **Done** (`progress/2026-11-26-staged-arcs-a7-the-audition.md`; `arcs grade`, `progress/2026-12-02-arcs-grade-text.md`).
2. **A structure-only refactor:** **done 2026-11-23** (commit e8ab425):
   - Split types.rs and validate.rs by area, actions.rs into action modules, and bots.rs, doctor.rs and director.rs into folders (now `crates/mandate-content/src/types`, `crates/mandate-content/src/validate`, `crates/mandate-sim/src/actions`, `crates/mandate-cli/src/bots`, `crates/mandate-cli/src/doctor`, `crates/mandate-sim/src/narrative/director`).
   - Make PROGRESS and BALANCE_LOG one entry per file, or lead-only: **done** (`docs/development/progress`, `docs/development/balance`, `scripts/new-entry.sh`).
   - Drop the content hash from the v18 golden comparison: **done** (`crates/mandate-save/tests/constitution_posts.rs` masks `meta.content_hash` only).
   - Proof: identical hashes, bot output and corpus.
3. Then F4/F5, F3/F6 and V1 as before: F3–F6 **done**; V1 **open**.

## Owner notes (2026-11-21 to 2026-11-25), with their status
1. **"Out of office" still shows over people's heads.** 0130b5d fixed only `person_ref` in `mandate-protocol/src/characters.rs`. Check the other paths:
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-labels-party-line.md`): one label rule, `characters::knows::role_label` (post, candidate, else trade); "Out of office" for the player only.
   - `characters::knows::role_key` (mandate-sim), used by the gated person views;
   - `office.rs` (around lines 497 and 955);
   - the street name tags and ambient townsfolk in `web/src/hub`;
   - whether the PWA service worker served a stale build.

   Add a test that no non-player name tag reads `role-private`.
2. **Talk order.** A conversation's opener ("What's this about?") must come before the player's question, not after it, in the dialogue box.
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-web.md`); the greeting before any question followed with note 19.
3. **Map:** the "Country" toggle button's label is not centred.
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-web.md`).
4. **Town summary:**
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-web.md`: each neighbourhood shows its ward); the overlap fixed with note 21 (`progress/2026-11-24-play-note-21-chamber-seat-and.md`).
   - the crisis text overlaps "Defining industry";
   - each neighbourhood should say which ward it is in.
5. **Canvassing in the street.** Canvassing (and other ward activities) should start by walking up to actual houses, rather than opening the ward menu: tap a door, canvass it. The pocket keeps the quick path (DEC-051).
   - Status: **Done 2026-11-26** as B3 (`progress/2026-11-26-doors-households-the-doorstep-and-a.md`; `web/e2e/doors.spec.ts`): door slots, households, the doorstep exchange, a canvass as a street; the pocket keeps the quick path.
6. **Arriving at a building.** Going to a place from the map (for example the town hall) opens its menu on arrival instead of entering the building. Places with an interior should be entered on arrival.
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-web.md`), and for the four rooms of 2026-11-30 (`progress/2026-11-30-four-interiors-entering-on-arrival-walking.md`).
7. **Leaving a conversation.** Talking moves the time of day, so on leaving, the person has vanished because of their routine. Instead, they should walk off towards their next routine location so the change is visible. The same applies to anyone whose slot changes while on screen.
   - Status: **Done 2026-11-23** in the street (`progress/2026-11-23-w1-play-notes-web.md`); walking in and out of rooms 2026-11-24 (`progress/2026-11-24-notes-18-notebook-wording-phone-bar.md`).

8. **The party line ignores the party's views.** `actions::party_line` returns yes if the bill's sponsor is in the player's party, otherwise no, so a socially liberal reformer party whips against affordable housing proposed by another party. Fix in the engine:
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-labels-party-line.md`; `crates/mandate-sim/src/politics/party_line.rs`): the line from the platform against the bill's axes, a free band, the reason on the bill; NPC votes use the same rule.
   - the line comes from the party's platform against the bill's attitude axes;
   - it is adjusted by deals, coalition and how strongly the party whips;
   - conscience issues get free votes;
   - the bill view says why ("Your party backs it: it fits their housing pledge").

   Check the NPCs' own votes use the same rule, then re-run the bots.
9. **The ward view is unreadable.** "Your ward's view: +20" is net support on −100..+100, rounded by what the player knows (to 25 below known, to 10 at known). Show words and shares instead, for example "Leans for: about 60% for, 40% against (rough estimate)", with how sure the estimate is.
   - Status: **Done 2026-11-23** (`progress/2026-11-23-w1-play-notes-labels-party-line.md`): the ward's lean as shares for and against with how sure the estimate is.
10. **Vote on impact, not just approval** (owner). Before voting, the bill view should show:
    - Status: **Partly done.** Built: the impact estimate on bills and previews (`progress/2026-11-25-the-impact-estimate-first-build.md`; `crates/mandate-sim/src/policy/impact.rs`), on proposals and their options (F3, F6), laws that pay off in approval (audit fix 3), the full sheet with quick mode's tables and the bill-impact map layer (task 5, `progress/2026-12-09-impact-sheet.md`). Left (Open (b)): `docs/design/IMPACT_ESTIMATE.md` §10 tasks 4 (knowledge and the ward view), 7 (members read it), 8 (families, arcs, works, "Why?"); the record and credit (V1).
    - what the bill does: cost, who pays, and who gains or loses by neighbourhood and group;
    - side effects and trade-offs (DEC-073);
    - what it does to the player's record and credit (V1);
    - with knowledge gating, as for everything else.

    This is F3's extended policy preview (contracts §2.12) brought forward to ordinary bills, plus "Why?" afterwards.

11. **Show dense information on the map** (owner). People, councillors and other dense lists should have a map view on the town map overview (DEC-086), so players link people to places and remember them:
    - Status: **Partly done 2026-11-25** (`progress/2026-11-25-town-map-layers-wards-people-and.md`; `content/base/town_map_layers.jsonc`, `web/e2e/map-layers.spec.ts`): the layer registry, wards, people (councillors in their wards, key figures, filters, "Go to them"), worries by neighbourhood, the legend and the list; works and laws as badges under each neighbourhood since 2026-12-02 (`progress/2026-12-02-works-visible.md`); a bill's impact by neighbourhood since 2026-12-09 (`progress/2026-12-09-impact-sheet.md`, `web/e2e/impact-sheet.spec.ts`), shown as far as the player knows each neighbourhood, and asks and upkeep layers the same day (`progress/2026-12-09-map-layers.md`). **Done 2026-12-09.**
    - councillors' portraits in their wards;
    - key figures at their workplaces or where last seen (S1);
    - tap a portrait for their card, plus "Go to them";
    - filters: council, party, people met.

    Use the same pattern for:
    - worries by neighbourhood (a shaded layer);
    - a bill's impact by neighbourhood (item 10);
    - asks pinned where they happen;
    - works.

    The list views stay for accessibility and quick mode (DEC-051). Only what the player knows is placed (DEC-091).

12. **Asks that need a conversation have no conversation for it** (owner report, "An introduction"). `ask.introduce_me` needs "talk to the official, then the asker". There is no "Put in a word for <asker>" choice and no lines for it, so the official says nothing when asked about the asker. Also, `Deed::Talk` is only recorded if `talk::apply` succeeds, and ask progress only advances when `asks.daily` runs, so "Next:" doesn't move until the day ticks over. Fix:
    - Status: **Done 2026-11-23** (`progress/2026-11-23-asks-in-conversation-and-talk-hooks.md`; `crates/mandate-wasm/tests/asks_talk.rs`): talk hooks (S4), the ask's own choice and lines, steps met at once, no silent exchange, the need-path audit, and the later-day break fixed.
    - an ask-aware talk option (the ask's need gives the dialogue a choice with its own lines and reply, for example the official agreeing to meet);
    - resolve the step at once when the command lands (or show "done, confirmed tomorrow");
    - make a failed or empty exchange visible, never silent;
    - audit every ask need for a player-visible way to meet it (a test: each need kind has a command path and a UI path).
    - **Second bug (owner repro):** talked to the mayor; the next day talked to Cosmo; the ask said *broken*. Reproduce it: a step kept on a later day, or steps met out of the expected order, must never break the ask.
13. **The prose style bible** (owner), extending EXTENDING's "Writing for Mandate":
    - Status: **Done 2026-11-23** (`progress/2026-11-23-style-bible-and-prose-lint.md`): `docs/design/STYLE_BIBLE.md` approved (owner: "Style looks good"), samples in `docs/design/STYLE_SAMPLES.md`, the doctor's lint (`crates/mandate-cli/src/doctor/text.rs`).
    - two or three tonal anchors, for example dry civic realism (Yes Minister), terse event text (Crusader Kings), character-driven political choice (Suzerain), spare and humane (Citizen Sleeper). Tone and craft only, never copied text;
    - owner-approved sample passages as the standard;
    - voice sheets for each speaker type;
    - a doctor lint for AI habits: stock phrases, "not X but Y", reflexive lists of three, too many em dashes, moralising closers, uniform sentence lengths, piled-up adjectives;
    - agents draft, the doctor lints, the owner blind-reviews samples.

    This comes before the cold-open and families content.
14. **A legal and compliance pass,** before the tester checkpoint. Groundwork only; a lawyer reviews before any commercial release.
    - Status: **Done 2026-11-23, groundwork** (`progress/2026-11-23-security-pass-and-legal-groundwork.md`; `docs/design/LEGAL_GROUNDWORK.md`): privacy page, notices, fiction line, the licences the owner chose. Left with the owner: the name, a contact address, a "delete all my data" button (Open (a) 10).
    - A privacy notice: no data sent today; saves stay local; GitHub Pages logs; bug reports. Update it with DEC-104.
    - An AI-assistance disclosure: storefront rules (Steam), and the EU AI Act's transparency duties. A decision on the wording.
    - Open-source, font and art licence notices.
    - A fiction disclaimer.
    - A check on the name "Mandate".
15. **A security pass:**
    - Status: **Done 2026-11-23** (`progress/2026-11-23-security-pass-and-legal-groundwork.md`; `docs/development/SECURITY_REVIEW.md`).
    - a secret scan of the repo and its history;
    - `npm audit` and `cargo audit` in CI;
    - CI actions pinned, and token permissions narrowed;
    - a CSP in a meta tag (Pages has no headers);
    - save import hardened against hostile or huge files;
    - the service worker's scope checked;
    - no keys in the client bundle.
    - **Done (2026-11-23, again 2026-12-03;** `SECURITY_REVIEW.md`, `progress/2026-12-03-security-pass.md`**):** history clean under gitleaks (all branches and merges; a `secrets` CI job now); `npm audit` and `cargo audit` blocking in CI and nightly (a critical `cross-spawn` and a moderate `terser` fixed in the lockfile; 4 moderate build-only advisories without a fix left); actions' shas checked against their tags, tokens `{}` by default and per job, `deploy` only `pages`/`id-token`; the CSP checked over the full e2e suite; save import capped at 64 MiB inflated, 32:1 and 64 KiB of metadata, with hostile and fuzz-ish tests; the worker's scope `/mandate/play/`, same-origin precache only; no keys in `dist`. Left: action majors (Node 24), Dependabot, `spike-hub`, headers with the custom domain.
16. **Former officeholders are invisible** (owner question, 2026-11-23). A politician out of office now shows a trade, and nothing says they once held a post. The engine keeps their years in office, and it matters (parties re-run them 60% of the time over a recruit; seniority feeds who the power broker is; they keep their opinions, favours and memories), but the player cannot learn it. Not every out-of-office politician is a former officeholder: some ran and lost. Proposed:
    - Status: **Done 2026-12-03** (`progress/2026-11-24-the-causal-spine-and-the-last.md`; `progress/2026-12-03-small-notes-4.md`; `crates/mandate-wasm/tests/last_post.rs`): `Politician::last_post` saved, `CharacterView::last_post` from known; the sheet says "Former <post word>, N years"; talk says it (`former_officeholder` condition); the topic "Your time in office" (who owes whom among those in office, told in detail to a trusted player); the trade at a workplace of their town (`knows::trade_place`, `CharacterView::trade_at`, "laid off" once it shuts).
    - the engine records the last post held and when it ended (a saved field; with the causal spine);
    - the person's sheet says "Former <post word>, N years" once the player knows them that well, and a talk line about them says it;
    - former officeholders can be asked about their time in office (how a past vote went, who owes whom), as a source of knowledge;
    - the trade shown is tied to a real workplace (the open caveat from note 1).
17. **Specific industries, not "manufacturing"** (owner, 2026-11-24). A plant is today a town's share of one generic sector, with no product, so a closure reads as "manufacturing demand fell". People care about the cannery or the steelworks. Build the cheap version, in the cold open wave beside the crisis rewrite:
    - Status: **Partly done 2026-11-24** (`progress/2026-11-24-industries-and-named-plants.md`; `docs/design/INDUSTRIES.md`; `content/base/industries.jsonc`): I0 and I1, sixteen industries under the sectors, demand per industry, named plants, closures by short time, notice and date; the short-time review 2026-11-26 (`progress/2026-11-26-the-short-time-review.md`); a works reopened by a buyer 2026-12-01; industries 2, 2026-12-03 (`progress/2026-12-03-industries-2.md`): several works a town (I2), `audit industries` with its per-industry check (I7: closures explained, no industry dead or runaway, totals exact; enforced, and passing), stocks drawn by the industries that name them and a closed works felt most in its district (I8), the notice, reprieve and opening headlines; I9 came with small notes 4. industries I3, 2026-12-09 (`progress/2026-12-09-industries-openings.md`): a works on a new plot where no closed works waits, through a world request that returns the place, and its people seated by the characters domain. Left (Open (b)): I2's name affixes and district words, I4, I5, I6 (each's reason in `INDUSTRIES.md`, "What industries 2 built"), and the tuning rows in `TUNING_QUEUE.md`.
    - **Industries as data.** The sector registry (DEC-075) gains specific industries under the broad sectors: for example steel and machinery, food processing, textiles, electronics, vehicles, timber and paper, chemicals; mining, quarrying, oil and gas; arable, livestock, fishing. Each has its own wage, cyclicality, productivity growth, and exposure to commodity prices, competitiveness and labour costs. The eight broad sectors stay as groups for totals, map layers and worries.
    - **Demand per industry.** Each industry has its own world demand index (a keyed random stream: drift and shocks), so a slump in one does not hit them all. Cheap local links without simulating goods: food processing reads local and regional farm output, a sawmill reads forestry, a smelter reads mining.
    - **Worldgen places them by geography:** ports get fishing, canneries and shipyards; forests get sawmills; ore gets smelters; a town has one or two defining industries.
    - **Named plants.** A town's larger employers are named workplaces with a product ("the Garrowby cannery"), as places with their people (PL1). A closure names the plant and what it made; the causal spine records the industry's weakest demand factor.
    - **Text and checks.** Crises, headlines, overheard lines and talk name the industry and the plant through arguments (the engine emits keys, never prose; nothing names a product in code). The audit gains a check per industry (closures explained, no industry dead or runaway). Lines per industry are a content cost: budget it with the crisis rewrite.
    - **Not this (later, after transport):** products as goods, firms, supply chains and trade between towns.
    - **Designed (2026-11-24):** `docs/design/INDUSTRIES.md`. Sixteen industries under the broad sectors; closures by short time, a dated notice, then a reprieve or the closure; plants also open. The lead's answers to its six questions stand unless the owner objects (fishing under resources; closures by notice and date; seeds change; old saves get plants at the works they have; no tourism or knowledge industries yet; names and status lines first, flavour with the crisis rewrite). Save version 27, after the spine's 26.
18. **Notebook and phone notes** (owner, 2026-11-24, with screenshots), one small web and protocol task, with the update prompt work:
    - Status: **Done 2026-11-24** (`progress/2026-11-24-notes-18-notebook-wording-phone-bar.md`; `web/e2e/update-prompt.spec.ts`); the wards layer came with note 11.
    - "Last seen at , in the morning.": a place with no proper name (the union hall, the community centre) prints nothing. Use the place's in-sentence kind ("the union hall") as talk does; the same for "Usually at …" and the lead's `to_place`.
    - Remove the eye emoji from the seen line.
    - "(would tell you: Known)" reads badly, and "(would tell you: Heard of)" on the Leads tab worse (owner, twice). One key, `ui-notebook-lead-gives`, serves both. Say what following the lead does, in the card's own terms: "Would raise this to ●●○ Known"; where the result is only "Heard of", say "You would hear of this".
    - The date in the bottom bar is cut to "26 …" and "Turn …" on a narrow phone when three badges show.
    - **Which ward am I in?** (owner): the "where you are" chip names the neighbourhood only. Add the district in the constitution's words: "Eastfield · Ward 3". The wards layer on the town map (boundaries, numbers, yours marked, each member on their ward) goes with note 11's map work.
    - **The update prompt did not appear for the owner.** Add a browser test that serves one build, swaps in a second, and checks the bar appears and Reload switches builds; show the build identifier on the title screen and in "Report a problem"; keep the update bar above every panel.
19. **Talk: the greeting, and answers that make no sense** (owner, 2026-11-24):
    - Status: **Done 2026-11-24** (`progress/2026-11-24-play-note-19-the-greeting-and.md`; `crates/mandate-wasm/tests/talk_greeting.rs`); people walking into rooms with note 18; the talk view reads the player's focus since 2026-12-02 (`progress/2026-12-02-tier-generic.md`).
    - **The greeting still comes after the first question.** Note 2's fix only reordered the first reply (opener, then the player's question, then the rest). The person should speak as the conversation opens, before any topic is chosen. The engine gives the greeting with the conversation's view (the same line it would have opened the first reply with), the dialogue shows it at once, and the first reply does not repeat it.
    - **The mayor, asked about part of their own town: "I couldn't tell you. I'm never over that way; you'd want someone from there."** The three `talk-worries-about-hood-unknown` lines fire for anyone not living in that neighbourhood. They must never fire for someone whose post covers it, who works there, or who is standing there as they speak. Officeholders know every neighbourhood of their jurisdiction at least by report, and get lines of their own ("I get the letters from there…"). Add a test over generated worlds: no speaker says they never go somewhere they hold office over, work in, live in or are standing in.
    - **The centre neighbourhood shares the town's name** (owner confirmed), so asking about it reads as asking about the town. Wherever a neighbourhood is named and it has its town's name, show it as the town centre ("Larkowick town centre": a label from the engine with the town as an argument; the stored name stays). And offer **the whole town** as its own choice in the worries question, answered from the town's worries, which any officeholder there knows.
    - **People pop into a room after a conversation** (owner): a talk takes time, routines move people, and newcomers appear at their spots. They should walk in: through the door in a room, from the street's edge outside; and those whose routine takes them away walk out the same way (note 7 did the street's leaving only).
    - While there: the talk view's choices read `player.municipality` (`mandate-protocol/src/talk.rs`); move to the player's focus (DEC-098).
20. **Filing for a post and silently ending up on no ballot** (owner, 2026-11-24: "I had selected to run for Mayor, but I wasn't placed on the ballot, and at Election Day I didn't get any screen or notification"). The engine (`politics/elections.rs`, where a campaign opens) nominates a player who filed for an office only if (a) their Standing meets the post's gate (`career.nomination`, 40 for the base pack's executive) and (b) their own party's sitting holder is not standing again (85% do, and the party then nominates the holder). Gate (b) is never shown. A player who filed for the office is not defending their seat, so when the nomination fails they are in no race, get no election night, and leave office without a word. Fix:
    - Status: **Done 2026-11-24** (`progress/2026-11-24-play-note-20-filing-nomination-and.md`; `web/e2e/ballot.spec.ts`). Challenging one's own party's holder stays with DEC-107 (M7).
    - **Never off every ballot by accident:** when the nomination for the post filed for fails, the player defends the seat they hold (if their party would renominate them), and is told.
    - **Say so when the campaign opens:** an event and a notice in plain words ("Your party has nominated { $holder } again for { $post }. You are standing for your seat."), with the reason (the holder stands again; Standing below the gate).
    - **Show the rule before filing:** the filing screen names who holds the post, their party, whether they are expected to stand again, and the Standing gate with the player's Standing.
    - **Election day always has a screen:** the results where the player lives, whether or not they were on a ballot, and what became of their seat.
    - A test that walks: file for the office with the holder standing; with Standing below the gate; with the post open. Tier-generic: no office named in code.
    - Later (DEC-107): challenging your own party's holder for the nomination.
21. **The chamber: reaching your seat and voting** (owner, 2026-11-24): after the council changed, "our chair is the far end so with all the members there we need to go the long way around to vote, and with someone in the chair next to us it is difficult to pull up your vote instead of talk to them".
    - Status: **Done 2026-11-24** (`progress/2026-11-24-play-note-21-chamber-seat-and.md`).
    - The player's desk is the one nearest the door along a clear aisle, whatever the body's make-up; the route to it never needs a detour round seated members.
    - A tap on your own seat is yours: your seat's spot wins over a neighbour's figure where they overlap.
    - The room offers "Take your seat" (and the vote, when one is open) as a button, so nothing depends on a precise tap; Places and quick mode keep their own route to the vote (DEC-051).
    - With it: the phone bar's dangling "·" when the turn line wraps, and the town summary's crisis line overlapping the defining-industry line (a browser test for it fails now and then in CI, so the overlap the owner reported is real and depends on timing).
22. **One ranking of worries** (found by the re-record command's trial run, 2026-11-24; fixed the same day). Two readings of "a town's top worry" disagreed in close cases: by level alone (the map's town card, a town's priorities) and as felt (talk, the notebook, canvassing). `concerns::ranked(scope, by)` is now the only ranking, with `Felt` and `Measured` as named variants. Two follow-ups:
    - Status: **Done 2026-11-24** (`progress/2026-11-24-one-ranking-of-worries.md`). The first follow-up done 2026-11-25 (the town card follows the ledger: `progress/2026-11-25-town-map-layers-wards-people-and.md`); the second done 2026-12-03 (`progress/2026-12-03-small-notes-4.md`: promises, the services ask and the traders' goal read the felt ranking; dilemmas stay measured).
    - The map's town card shows three worries of any town whatever the player knows, while the notebook shows one at "heard". The card should follow the knowledge ledger (DEC-091).
    - Promises and dilemmas ask for the measured ranking while the notebook shows the felt one, so a resident can ask for a promise on a worry outside the notebook's top three. What residents ask for should follow what they feel; decisions raised by an indicator may stay measured.

23. **The career card** (owner, 2026-11-24). When a run ends, the player gets a card to copy or share, so they can compare how they did with others against how hard their conditions were. Built with the opening draft, after the grader (STAGED_ARCS A4) supplies the ratings.
    - Status: **Done 2026-11-26** (`progress/2026-11-26-the-career-card-and-stepping-away.md`; `web/e2e/career-card.spec.ts`), with "What you changed" 2026-12-02 (`progress/2026-12-02-your-mark.md`). How each of today's crises ended: done 2026-12-08 with A6 (`progress/2026-12-08-crises-as-arcs.md`; `web/e2e/crisis-arcs.spec.ts`). Left: the card in the papers' style (Open (a) 5).
    - **On the card:** the character, party, town and kind of world; the opening with its measured rating and the facts behind it; every race entered with its rating at the time and the result; the highest post, years served, the notable decisions from the Legacy record and how each crisis ended; how the run ended; and one comparable figure, wins less the wins expected from the ratings.
    - **Sharing, with no server:** "Copy" gives a short text block; "Share" opens the device's share sheet with an image. The card carries a world code (seed, scenario, constitution, opening) so someone else can play the same opening; it also carries the build, and a code from another build says so.
    - **Stepping away:** the player may abandon a run at any time ("step away from politics"), after one confirmation. The run closes with a short epilogue, enters the Legacy record, and gives the same card marked as unfinished, with the year and post; a race under way is named as one walked away from.
    - Nothing personal is on the card: the character and the world only.
    - Built 2026-11-26 (`progress/2026-11-26-the-career-card-and-stepping-away.md`): ratings by the engaged stand-in (a race as it opens, the opening from the rebuilt start), the card in the epilogue, Copy and Share, the world code, Step away from politics.

24. **"Why?" panels** (built 2026-11-25, on the causal spine). Follow-ups, small, for the next web batch:
    - Status: **Done 2026-12-07.** The panels 2026-11-24; the first three follow-ups fixed 2026-12-01 (`progress/2026-12-01-small-fixes-1.md`, `progress/2026-12-01-small-fixes-2.md`); the fourth and fifth 2026-12-07 (`progress/2026-12-07-why-left.md`).
    - A chain that starts from the storyteller's spotlight on an event shows that event's sentence twice. **Fixed 2026-12-01:** the spotlight reads as the event it made known (its sentence once, its causes).
    - The person behind an ask reads "Someone's own choice" while the ask card names them: being asked by someone should count as having heard of them (knowledge ledger), which the panel then follows. **Fixed 2026-12-01:** an ask from a person teaches the player of them (heard).
    - On a wide screen the panel covers the left of the list it was opened from. **Fixed 2026-12-01:** it sits beside what it was opened from (the main list moves over; beside a left sheet; on the right of a dialog with room only there).
    - Decided bills are listed nowhere in the app, so the control on a bill's outcome never shows; skip summaries carry no event for elections, closures and disasters; the story sheet's recent lines and storyline stages have no "Why?". **Fixed 2026-12-07:** the chamber's "Decided lately"; the summary keeps those events; the story sheet's lines and stages name theirs.
    - An ask event older than the 60 ended asks kept has no arguments for its name. **Fixed 2026-12-07:** a dropped ask keeps its text while the log keeps its events.

25. **The label and the pocket named two places** (owner, 2026-11-25; fixed the same day). The label above the street reads the ground under the player while they walk; the pocket and the Places tab's "You are here" read the engine's location. Two causes. From the owner's bug report (a phone, seed 13263019044349966038): the people of a street stood anywhere within six cells of the player, across a neighbourhood's border too, so walking up to one put the player on the next neighbourhood's ground (Ward 6 underfoot, Ward 7 in the pocket). They now stand in the player's own neighbourhood while there is room (`townScene.ts`, with a unit test that fails without it). And walking by keys never told the engine: a player who comes to rest away from the engine's location, outside a conversation and not at a door, is now on that neighbourhood's streets, as after a tap on open ground (`TownStreet.tsx`). Since the pocket rework, two browser checks proved flaky on CI's machines and were set aside, to be made reliable: the pocket following a walk by keys across a border (keyboard-walk), and "walk up to a door, Enter, the place panel opens" on desktop (`test.fixme`; Enter at a door is still covered by interiors.spec.ts). The first is restored (2026-12-02, `progress/2026-12-02-mark-followups.md`): the engine's late answer to an earlier move stood the player back across the border (fixed by the deflake work, `progress/2026-12-02-deflake.md`), and the check now waits for the street's move rather than a fixed 1.2 s, on a border leading out of home's neighbourhood; 0 failures in 80 runs under load. The door check is restored too (2026-12-08, `progress/2026-12-08-small-notes-5.md`): Enter while the engine was busy was dropped, and a passer-by coming out of the door took Enter as a talk; 0 failures in 80 runs. The rest rule now moves the player only across a neighbourhood's border, so an action's walk that ends a step off a door changes nothing.
    - Status: **Done 2026-11-25**; the keyboard check across a border restored 2026-12-02 (`progress/2026-12-02-mark-followups.md`); the door check restored 2026-12-08 (`progress/2026-12-08-small-notes-5.md`).

26. **Conversations: fewer options, better answers** (owner, 2026-11-25). The owner asked whether to narrow what can be asked ("Right now I can ask any npc any question") and agreed to narrow what is shown, not what is possible. One task, engine first:
    - Status: **Done 2026-11-25** (`progress/2026-11-25-conversations-fewer-options-better-answers.md`). Care, trade and residents give role-written safe answers on "who runs things", by design.
    - **Ordered by what the person could be expected to know,** from public facts only (their job, where they live, their post, bills they sponsor): those subjects first, the rest behind "Something else…" with search. Never by what they secretly know: the menu must not give the answer away. The order is the engine's, in the talk view.
    - **A miss is cheap and useful:** "don't know" costs no time, and where the person knows who would know they say so, as a lead.
    - **Trust sets the depth, not the menu:** who runs things, a rival's plans and gossip are always askable; how much is told depends on trust.
    - **An open question, "What's on your mind?":** the person says what they most want to: their main worry, something they want, or gossip.
    - **No nonsense pairings** (the rival asked about "the rival").
    - **Answers come from the speaker's role where it bears on the question** (owner: "That way it can seem more intended instead of purely procedurally generated"). The informative lines, not only the don't-know ones, are written per role group (officeholders, organisers and union, business, press, clergy and care, trade, farming, residents) from that vantage point; the engine supplies the role's facts; the doctor reports a topic and role group with no informative line of its own; generic lines are the fallback only. Needs a line's condition to exclude a role (the occupation condition has no negation today).
    - **The owner's example:** asked who runs things, the mayor named the broker "without saying anything about how they are the Mayor, or even saying themselves or the council". An officeholder starts from their own office and names who really decides only if they trust the player; the broker stays coy; someone close to power names them; someone far from it names the visible power or deflects.
27. **The power broker must matter, and people may be wrong about them** (owner, 2026-11-25). Today the broker is chosen sensibly and then only offers bribes, fills a role in some decisions and is talked about: finding them changes nothing the player can do.
    - Status: **Part 1 done 2026-11-25** (`progress/2026-11-25-the-power-broker-matters.md`). Part 2, fallible answers, is a design waiting on the owner (`docs/design/FALLIBLE_ANSWERS.md`; Open (a) 8). NPCs using the openings, turnover and open opposition **done 2026-12-07** (`progress/2026-12-07-broker-rest.md`).
    - **Now, with note 26's task:** the broker leans on members' votes for bills that touch their interests, puts money and their organisation behind a candidate, and can be lobbied in place of several members, done a favour, opposed in the open or exposed through the press. Tier-generic: a broker per jurisdiction, from live state.
    - **Design before building:** fallible answers. People name the visible power, their own boss or whoever they resent; those close to power are more accurate; two independent sources raise confidence; acting on a wrong belief costs. Kept to a few subjects (who runs things, a rival's plans, gossip about a person); plain facts stay reliable. This makes the notebook hold beliefs with a source and a confidence, which is a change to DEC-091's ledger and needs its own short design.

28. **The engine's download size** (2026-11-25). The WASM engine went from 8.43 MB (2.02 MB gzipped) on 2026-11-24 to 9.9 to 10.5 MB (about 2.4 MB gzipped) after industries, the impact estimate, the grader and the exchange scenes, and broke the build's offline-cache limit; the limit is now 14 MiB as a guard. Due before the tester checkpoint: find what the size is made of (the lab and the grader's code should not ship in the game's build), strip it, and set the guard back close to the measured size.
    - Status: **Done 2026-11-25** (`progress/2026-11-25-the-engine-s-download-size.md`: 9.23 MB, guard 9.25 MiB), then the size pass 2026-12-01 (`progress/2026-12-01-size-pass.md`: 9.61 MB, budget 9.5 MiB in `.github/workflows/ci.yml` and `web/vite.config.ts`).

29. **Lobbying is a conversation** (owner, 2026-11-25: "Do we make it too easy to whip votes? … Should we have users actually need to talk to the npcs for it?"; decided: "Lobbying as a conversation"). Today the whip panel's one-tap "Lobby" (and the late-night meeting) is a slot spent for a roll that ignores who the member is, while conversations have "Pitch a bill", "Ask for support" and "Ask a favour" as a longer road to the same end.
    - Status: **Done 2026-11-25** (`progress/2026-11-25-lobbying-is-a-conversation.md`; `web/e2e/lobby.spec.ts`). Left: the party argument's weight (tuning pass). The test of the broker argument and the whip's reasons by how much: done 2026-12-08 (`progress/2026-12-08-small-notes-5.md`).
    - **The whip panel is the count:** for, against, undecided, and why as far as the player knows; each member's row offers "Talk to them" in place of "Lobby".
    - **The conversation opens on the bill,** and what the player can argue comes from what they know: the member's ward's worries, their party's line, a favour owed or offered, a promise made, the broker. Each option shows its chance and cost before it is chosen; a member the player knows nothing of still gets the plain pitch (DEC-091: knowledge opens other options, never the only way through).
    - **A late-night meeting is a choice inside it** ("meet after hours"): stronger offers, the legal risk shown.
    - **No forced walking:** from the list the conversation opens without a walk (DEC-051).
    - **Against tedium:** two exchanges a member; an ally, the party whip or the broker can bring several votes at once; a member already committed shows as settled.
    - **When:** after the broker task (note 27), which works in the same lobbying code; one mid task on the conversations work (note 26).

## M6 or M7 split (owner, 2026-11-21)
*Status, 2026-12-03:* of the M6 list, the play notes (but 10, 11, 16, 17, 24 and 27 in part), the simulation audit, the cold open, the refactor, families F3–F6 and the first worries with upkeep are done; V1, DEC-102's gates, E3–E5, E9–E13 and text pass 2 are open (Open for M6).
- **M6 (needed for the tester checkpoint):**
  - the play notes;
  - the simulation audit;
  - the cold open (crisis arcs, new crises, the audition, frames);
  - the refactor;
  - families F3–F6 and V1;
  - DEC-102 targets and gates;
  - the first batch of new worries, with upkeep you can see;
  - the planned E3–E5 and E9–E13 content;
  - text pass 2.
- **Protect first if tokens are tight:**
  1. the play notes;
  2. the audit;
  3. the cold open;
  4. the families pack and screens;
  5. the first worries.

  V1, the difficulty modes and E9–E13 may slip to M7.
- **M7:**
  - faith communities;
  - the crime model with the justice system and prisons;
  - the commuting layer, then transport;
  - energy;
  - immigration and emigration (with DEC-087 neighbours);
  - return to a world (DEC-103);
  - the Act 2 design (DEC-105).
- **When the custom domain exists:** account sync (DEC-104).

## Later (owner, 2026-11-20)
- **Account sync between devices:** passkey sign-in, saves synced through a Cloudflare Worker, D1 for metadata and R2 for save blobs (the free tier fits tester scale).
  - Waits for a custom domain: the passkey's domain must not change after launch.
  - Needs a new DEC first: it changes "offline-first, no backend" to "offline-first, with optional sync".
  - Plan:
    1. The Worker, the D1 schema, R2, passkeys and a recovery code.
    2. Client sync: per-slot revisions, a conflict prompt, and "delete my account".
