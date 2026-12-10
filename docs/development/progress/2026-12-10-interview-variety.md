# Interview answers that differ

**Date:** 2026-12-10
**Status:** done. Design: `docs/design/EXCHANGE_SCENES.md` §17.3. Owner playtest (phone screenshots): the interview's answers were nearly all "What you heard in <neighborhood>", at one chance. No save bump (no new state).

## What was wrong

Every `heard` line is one per audience group. The interview's readers are a group per neighborhood, so a player who had walked the town got a doorstep line per neighborhood; the meeting's and the speech's rooms are one neighborhood's income classes, so its three `heard` lines read word for word alike ("What you heard in Mireenwick" × 3). An interview's lines all carry the press's slip and nothing else, so they showed one chance.

## What changed

**Answers from different sources** (`crates/mandate-sim/src/arcs/exchange/moves.rs`). Three new kinds of line (`MoveKind::Stance`, `Figures`, `Pivot`), listed only by the verb scenes (`content/base/arcs/verb_scenes.jsonc`):
- `stance`, "Say where you stand on the rent": the player's own attitudes against the worry's (only a worry they lean toward). Chance: the player's word (`1 − stance_doubt × (1 − integrity)`), less for each vote they declared against a bill on the worry and each public promise on it broken.
- `figures`, "The figures on the rent: Harbourgate has it worst" (or "Give them the figures on the rent" in a room of one neighborhood): the town's measured worry by neighborhood. Strength the measured level; chance `felt ÷ measured` there (figures people do not feel may not land).
- `pivot`, "Bring it back to the tax bills": a deflection to another of the room's three strongest worries, the one the player's values lean toward most. Covers a little of any prompt; a sharper questioner calls it a dodge (`1 − pivot_caught × skill`). Once per worry a scene.

**The old kinds read state harder, in the verb scenes:** a `record` line's chance falls as its record is thin (`1 − record_doubt × (1 − delivery)`, a vote by how far the room leans with it); a `heard` line's strength is by how well the player knows the group's worries (`heard_depth`: 0.5 heard, 0.8 known, 1 detailed).

**The pick (§3.3), in the verb scenes:** at most one doorstep a set (`lines.heard_max` 1); a kind not shown yet before a second of one that is (`lines.vary`). **In every scene:** a doorstep on one income class names the class ("What you heard from lower incomes in Mireenwick"), no place or class of a place is named by two lines, at most one `figures`, and the `turn` and promise labels say which fault or which answer they are, so two lines never read alike (the debate in a one-neighborhood seat showed "What you heard in …" per class). The shared block leaves `heard_max`, `vary`, `heard_depth` and `record_doubt` off, so the debate and the arc scenes pick as before.

**Words** (`content/base/locale/en/exchange.ftl`, US English): labels `exchange-label-stance|figures|pivot`, `heard` by `$part` (a class), `turn` by `$fault`, `promise` by `$answered`; notes `exchange-risk-record|stance|word|figures|dodge` (and `-short`); each verb scene's `say-stance|figures|pivot-1|2`. `EXCHANGE_ARGS` gains `where`, `fault`, `answered`.

## Numbers (placeholders for the end-of-M6 pass)

`content/base/exchange.jsonc`, `lines`: `stance_base` 0.4, `stance_full` 0.5, `stance_doubt` 0.3, `figures_base` 1.0, `figures_floor` 0.3, `pivot_base` 0.2, `pivot_caught` 0.3; `cover` stance 0.5, figures 0.5, pivot 0.35; `backfire` stance 0.10, figures 0.08, pivot 0.10. The verb scenes' `params`: `lines.heard_max` 1, `lines.vary` 1, `lines.heard_depth.heard` 0.5, `.known` 0.8, `lines.record_doubt` 0.5.

Example (seed 2, start of game, interview on the rent): "Say where you stand on the rent" 83%, "The figures on the rent: Vellenbridge has it worst" 83%, "Say you will introduce it: affordable housing" 83%, "Bring it back to the tax bills" 62%, "Move on". Before: "Say you will introduce it" and "Move on".

## Tests

- `crates/mandate-save/tests/verb_scenes.rs`: `an_interview_offers_different_answers_that_read_differently` (seeds 1–8, with and without the town heard out at mixed depths; both interview rounds and the meeting: at least three kinds, no two labels that read alike by the English message's own variables, at most one doorstep, no neighborhood named twice; all three new kinds appear); `an_answers_odds_come_from_state` (a stance stands more often with integrity; a pivot is caught more by a sharper reporter; a set's odds are not one number).
- `web/e2e/interview.spec.ts`: every round of the interview and the meeting has distinct label text, at most one "What you heard in", three kinds or more; an iPhone 13 screenshot test (SHOTS only).
- Wire fixtures re-recorded (`MANDATE_WRITE_FIXTURES=1`, mandate-wasm 310 passed): the card fixtures move by content hash; the debate exchange fixtures gain the class args on doorstep lines. `scripts/repin.sh --check`: no pin moved.
- Run: fmt, clippy `-D warnings`, `cargo test` for mandate-content (fs), -sim, -worldgen, -protocol, -save, -wasm; content validate; seeds check; web typecheck, lint, test (719 passed), build; e2e `interview.spec.ts` and `exchange.spec.ts` (9 passed, desktop and phone).
- WASM: 8,554,406 bytes raw, 2,662,299 gzipped (budget 9,961,472).

## Screenshots (iPhone 13, 390 px)

- `img/interview-variety-round1-390.png`, `img/interview-variety-round2-390.png`: seed 4242 with local knowledge, the interview's two rounds.

## Not done

- The speech is checked by the shared rules only: no test world is campaigning at the start.
- A `stance` line against the player's own lean (an honest unpopular view) is not offered.
