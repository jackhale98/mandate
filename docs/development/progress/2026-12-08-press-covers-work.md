# The press covers the player's work (E5)

**Date:** 2026-12-08
**Status:** done. The paper now reports what the player did: a law they brought in or voted for, a public ask or promise kept or broken, and a repair they pressed for. Each story traces to the log event that records the deed (REQ-003). Outlets slant it by their lean: a paper of the other side covers a delivered law sourly, and a broken word costs more in a hostile paper. Two fixes to text with several stages:
- the why-left arc's "A matter has opened…" line in a chain names its plant;
- each stage of a storyline renders with its own arguments.

Save v49 (renumbered at merge). The pins were re-recorded.

Design: M6_CHECKLIST E5; DEC-112 (the exchange story is the model), DEC-054, DEC-041, DEC-053, DEC-098; REQ-003.

## What was built

### The story source
`StorySource::Work { event, kind }` (`mandate-sim/src/media.rs`). `WorkKind` is one of `law_sponsored`, `law_voted`, `ask_kept`, `ask_broken`, `promise_kept`, `promise_broken` or `repair`. No new event: `work_of` reads three existing events.

| Event | Becomes a story when | Kind | Town |
|---|---|---|---|
| `PolicyEnacted` | the player backed it since play began, by sponsoring it or by a declared vote for it (`policy::backing_in`) | `law_sponsored`, `law_voted` | the law's own town, else the player's home |
| `AskResolved` | the ask is public and has an outcome | `ask_*`, or `promise_*` when it was a promise | the player's home |
| `Fault { stage: Fixed }` | the fault is still in upkeep and was expedited | `repair` | the fault's town |

A player's law is no longer reported a second time as town news.

### Coverage
Each non-social outlet that covers the deed's town adds a candidate next to the rest of its news. The candidate's score is the score knob for its kind × the outlet's access × the player's public interest:
- access is 1 for the town paper, `regional_access` for a regional outlet and `national_access` for the nation's;
- the candidate competes for the outlet's usual capacity and `min_score`, so the rate stays modest;
- an outlet runs a deed at most once.

### Slant
Every number here is a provisional knob for the end-of-M6 tuning pass.

The outlet's hostility h depends on the kind:
- **A law** is read against the outlet's lean: h = clamp((1 − `lean_gain` × alignment(law signature, outlet lean)) / 2 + grudge, 0, 1).
- **Any other kind** uses the outlet's usual `hostility` toward the player.

The framing follows from h:
- **A deed delivered:** f = clamp(0.6 − 1.2h, −1, 1). A friendly paper is warm, a neutral one straight and a hostile one sour. The impact is approval × weight × f × credibility, at half the awareness.
- **A broken word:** f = −h. The impact is −approval × weight × credibility × (1 + framing × h), at full awareness, so it is news everywhere and costs more in a hostile paper.

Perception goes through the media's existing rule (`Effect::Perceive`). Work stories are not scandals and add no valence.

### Knobs
The `work` block of `content/base/media.jsonc`, schema `WorkCoverageParams`, marked provisional:

| Knob | law_sponsored | law_voted | kept | broken | repair |
|---|---|---|---|---|---|
| `score` | 0.7 | 0.35 | 0.45 | 0.5 | 0.3 |
| `weight` | 0.5 | 0.25 | 0.3 | 0.4 | 0.2 |

`lean_gain` is 2.5.

### Tracing (REQ-003)
- `story_cause` traces a Work story to its event.
- `audit_story` checks that:
  - the subject is the player;
  - the event is a deed of the stated kind (the sponsor, the declared vote, the ask's public flag, outcome and promise, the fault fixed and expedited);
  - the deed's town is the story's town.
- Spine pruning keeps the events that Work stories cite.

### Protocol and text
- `ArticleView` gains an optional `text_key`.
- A Work article has these keys:
  - the headline `headline-work-<kind>`;
  - the text `story-work-<kind>`, which selects on `$framing`: sympathetic, hostile or straight.
- Its arguments are the event's arguments, with the story's own name and town, plus `framing`.
- The lines are in `content/base/locale/en/media.ftl`, with no office or body named. The front page (`Newspaper.tsx`) renders the text under the headline.

### Fix 1: "A matter has opened…"
`arc_event` for `ArcRaised` now adds the facts of the arc's first `ArcStage` in the log to its own arguments, so `{$plant}` and its kin resolve.
- This was chosen over a third resolve pass: the event carries its own facts, and every reader of the event gets them, not only the web.
- Separately, `fluent.ts` now resolves nested `_key` arguments to any depth (`KEY_DEPTH` 5, stopping once nothing changes). A title can name a plant whose name names its works, which needs three levels.
- The web unit test `renders keys nested three deep` fails on the old resolver ("the brook below the Mireenwick {$works}") and passes now.

### Fix 2: storyline arguments
- `StorylineView.args` is the merge of every stage's arguments, a later stage's over an earlier one's. The web already merged them on its side; that merge is removed, so the protocol is the one source.
- Each stage line renders with its own event's arguments.
- `StorySheet.test.tsx` checks two stages, each with its own month and hood, and a title that resolves.

## Measured

The engaged stand-in (`standin::Kind::Engaged`), 12 small worlds × 78 turns (`MANDATE_PRESS_SEEDS=12 MANDATE_PRESS_TURNS=78 cargo test -p mandate-worldgen --test press_work`):

- **Runs with at least one Work story:** 12 of 12.
- **Stories per run:** 9, 14, 6, 3, 4, 3, 7, 4, 13, 7, 4, 7 (81 in all, about one per 11 turns).
- **By kind:** `law_sponsored` 44, `law_voted` 12, `ask_kept` 16, `promise_kept` 8, `ask_broken` 1, `promise_broken` 0, `repair` 0.
- **By framing:** hostile 9, straight 32, sympathetic 40.
  - Before the law's own slant: 0 hostile, 3 straight, 78 sympathetic, because a player's papers share the player's lean.
  - With the signature and no gain: 0 hostile, 54 straight, 27 sympathetic.
- **Deeds:** 60, of which 59 were covered by at least one outlet.

No engaged bot pressed for a repair in these runs, and only one broke an ask. Unit tests cover both paths.

## Tests
- **`mandate-sim` media `work_tests`** (4 tests):
  - every kind has a key and its knobs;
  - a delivered deed is warm in a friendly paper and as sour in a hostile one;
  - a law is slanted by its lean against the outlet's;
  - a broken word costs more in a hostile paper.
- **`mandate-worldgen/tests/press_work.rs`:**
  - the run over seeds. Every story is audited, its event exists and is a deed, and a deed runs at most once per outlet. Most runs carry a story, with stories ≤ 3 × deeds and covered × 2 ≥ deeds.
  - determinism: seed 3, 30 turns, the same log twice;
  - every kind has a headline and a line.
- **`mandate-wasm/tests/press_work.rs`:**
  - an engaged game finds a `headline-work-` article, about the player, whose every placeholder resolves through its keys;
  - with only `arc.water` in the pack, the arc-raised event names its plant and every placeholder resolves, and the storyline holds every stage's keys.
- **Web:**
  - `fluent.test.ts`: three-deep keys, and keys that name each other;
  - `StorySheet.test.tsx`: each stage with its own arguments;
  - `Newspaper.test.tsx`: five Work articles across the framings, with no raw `{$…}`.
- **e2e:**
  - `press-work.spec.ts`: the player brings in a bill, the front page carries "brought in by", and the Why panel opens on a phone and on a desktop;
  - `why-left.spec.ts`: the chain is checked against the full raw-text rule, with the earlier exception for the raised line dropped.

## Checks

These ran on the final tree.

**Rust and content**
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean.
- `content validate` is ok, with 5 warnings, all on existing arcs.
- `determinism --seed 2026 --turns 80` gives one hash, `8bf9927c…`, twice and through save and load.
- `seeds check`: all 37 seeds are fresh.
- `cargo test --workspace` passes except `arcs_batch5::a_passive_player_sees_the_branch_keep_them_and_an_engaged_one_votes_them_out`. That test fails the same way at the base (2c95ea3: passive *went*, engaged *went*), so it is not this change's.

**Web**
- Typecheck (`tsc -b --force`), lint, build: clean.
- Unit tests: 632 passed.
- The engine-views pin passes against the node build.

**Playwright**
- `press-work`, `why-left`, `arcs`, `asks`, `decisions`, `impact`, `scandal` and `why`: all 34 tests pass on desktop and iPhone 13.

**Engine size** (`scripts/build-wasm.sh`, web package)
- 10,112,321 bytes raw and 2,781,704 gzipped.
- The base, built the same way, is 10,094,922 raw and 2,776,792 gzipped.
- The change is **+17,399 raw (+17.0 KiB) and +4,912 gzipped**.
- The change adds no `sort_by`.
- The shipped code adds one new map: the storyline's merged arguments, filled by `extend`. The only collect into a `BTreeSet` is in a unit test.

## Saves, pins, fixtures
- **Save v49.** `StorySource` gained `Work`, which an older build cannot read (as at v27).
  - `(48, press_work)` carries nothing.
  - `(47, reserved_v48)` was a no-op stand-in for the broker's v48; it was dropped at the merge.
  - The shape fingerprint was the `0000…` placeholder at the base; it was recorded as `f5c0c8a672524626` on the branch and re-recorded at the merge (the broker's `standing` changed the shape). The sample idle game runs no Work story.
- **`scripts/repin.sh`.** Pins move only through the new stories:
  - The idle games did not move.
  - In `mixed`, `corrupt` and `mixed+prison` (`BEFORE_ARCS` and `PINS`), the event stream and its count are unchanged. Only the state digest moved, because `media.stories` holds the Work stories and their perception moves cohort opinion.
  - In `explorer_legislator`, the legislator's laws are covered, and perception moves later outcomes, so both digests moved. `PINS` went from 5,183 to 5,209 events; `BEFORE_ARCS` stays at 4,918 events.
  - The seeds, geography, asks, layout and v18 fixtures did not move.
- **The career card's fixtures** were written again (`MANDATE_WRITE_FIXTURES=1`):
  - the build line carries the content hash;
  - in `first_turn` and `mid_race`, a race margin moves by 1 to 3 per mille, through the Work stories' perception.
- **Seed 3's draft fixture** was already stale at the base. The base writes the same file, so E5 does not move it.

## Not done, and open
- **A works opening is not covered:** it has no log event of its own. It needs an event first.
- **Repairs and broken promises** were reached by no engaged stand-in in these runs.
- **The knobs** (`media.work`) and the `lean_gain` of 2.5 wait for the end-of-M6 tuning pass.
- **Edits outside the brief's list:**
  - `crates/mandate-content/src/media.rs` (the knobs' types);
  - `crates/mandate-sim/src/policy/backing.rs` (`backing_in`);
  - `crates/mandate-cli/src/lab/proof.rs` (pins, through repin);
  - `web/src/styles.css` (one rule, `.article-text`).
- **Locale:** the lines are in `locale/en/media.ftl`, beside the other headlines, not in `base.ftl`.
