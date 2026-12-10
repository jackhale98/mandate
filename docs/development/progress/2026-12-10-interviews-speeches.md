# Interviews and speeches as exchange scenes; your record speaks

**Date:** 2026-12-10
**Status:** done. Design: `docs/design/EXCHANGE_SCENES.md` §17 (built: §17.1, departures §17.2), BEING_THERE §2, DEC-112. Checklist: M6_CHECKLIST (b), "Interviews and speeches as exchange scenes" and "Your record speaks". Save **v59**.

## What changed

**Scenes from verbs (engine).** A verb's scene is an arc with `verb` (`content/base/arcs/verb_scenes.jsonc`: `arc.verb_interview`, `arc.verb_town_hall`, `arc.verb_speech`): one stage, one exchange beat, never raised (`step::ready` holds it). `PlayerCommand::Scene { verb }` (`CommandDto::Scene { verb: SceneVerbDto }`) checks the verb's place (`places::check_at` reads it by its action key: `press`, `town_hall`, the new `speech` on a neighborhood's streets), spends its slot and health, does what the verb always did (record gain, a bill heard of, the campaign reached, the neighborhood heard out, the ask's deed), casts the run where the player stands (`arcs/exchange/verbs.rs`) and begins the scene: the result's `created` is the run and its args name `run` and `beat`. The rounds are `CommandDto::ArcExchange`. Runs live in `ArcsState::scenes`; one still under way at the day's end is forfeited (walked out of: lost), and the six most recent are kept (`SCENES_KEPT`). Bots, stand-ins and the proxy keep `Act { Press }` and `Act { TownHall }`.

**The interview.** `layout: interview`; the other side is the reporter the player sat with (the press's talk offers "Sit down for an interview", `choice.press.interview[.<bill>]`; the statement choice is the routed one action's and is no longer listed, `verbs::listed`). Round 1: `the_matter` (the bill, else the readers' worry the paper cares most for among the three strongest; `$matter` says which). Round 2: the record, running stories and worries, weighted by the outlet's interests and its hostility (`deck.interest`, `deck.hostile_personal`). Audience: `readers` (the outlet's reach by class and its readers' weights; start: approval less `readers_lean` × hostility). `slip: true`: each line but `pass` has its chance times (1 − the press's gaffe risk), with the note `exchange-risk-slip` (pct): the gaffe chance is the odds on each line, rolled by the line's own keyed draw.

**The town hall and the speech.** Crowd layout, the neighborhood's residents by income. The meeting: one round, the floor's question (a named resident of the neighborhood) from the record or the matter; the agenda's town hall form sends the scene (no hostile roll). The speech (campaigning, a neighborhood the player's race covers): two rounds, the hecklers' (the rival's people where a rival is cast) then the crowd's worry. `ArcSceneView.room`: the faces in a crowd's room (routines at the place, then the neighborhood's people; at most 8).

**The record speaks.** `record` lines: a law in force (`law`; `works` when in the Legacy's works categories), a vote cast the way the room leans (`vote_for`, `vote_against`; `declared_votes`, strength × `public_share`), a promise kept (`kept`, `size.kept` × recency), a crisis in the focus answered by a law of the player's (`crisis`, `size.crisis` × recency). The other side gains `crisis_record` (a crisis that ended with no law of the player's answering it). Every scene's `record` sentences select on `$record`.

**On topic (the playtest's rent round).** A line on another worry than the prompt's is not offered (`Opt.off_topic`); `heard` takes the prompt's worry where the group feels it; in a verb's scene `act` also offers the policies whose worry is the round's topic (so a player who has heard nothing yet still has a line on it); the locked hint for a missing record names the worry (`exchange-locked-record-worry`).

**Screen.** `SceneSheet`: `data-layout`; the interview shows the reporter and the player across a desk (portrait), a crowd its room's faces; at ≤ 480 px the faces shrink, at ≤ 640 px tall they go. `gameStore.command`: a result that opened a scene (`*-open` with `run` and `beat`) opens it (no toast) and closes the talk it came from. The agenda and place panels offer "Make a campaign speech" while campaigning. Routing knows `scene`.

## Numbers

- WASM (`scripts/build-wasm.sh`): 8,260,288 → 8,326,134 bytes raw (+65,846), 2,565,266 → 2,588,573 gzipped (budget 9,961,472).
- Pins re-recorded (`scripts/repin.sh --allow-dirty`): the spine proof's `PINS` and `BEFORE_ARCS`, all 16 games moved (the idle games without arc content too, so part of the move may be the three merges after the last re-record, 4576c25, among them G2's worldgen places). Seeds, the save shape, the town geography and the recorded fixtures held. The shape fingerprint is unchanged; its version is now 59.
- Effect sizes are placeholders (`content/base/exchange.jsonc`: `size.kept`, `size.crisis` 0.5; `deck.interest` 0.5; `deck.hostile_personal` 0.2; `readers_lean` 0.2; the interview's backfires), for the end-of-M6 tuning pass.

## Tests

- `crates/mandate-save/tests/verb_scenes.rs` (new): the interview keeps the verb's slot and place, is two rounds across a desk, and the same commands give the same world (and after two turns); every interview line but `pass` shows the slip it rolls, and its chance is within 1 − risk; a `heard` line is on the prompt's worry; a declared vote the room leans with is a `record` line; the press's talk offers the interview and it opens the scene with the reporter across the desk; a scene left unplayed is forfeited and at most `SCENES_KEPT` are kept.
- Fixtures re-recorded (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`): the scenes gain `room`, the press's topic is the interview, the card's build tag and codes hash the content.
- Save: v58 is skipped (left to a parallel branch); `verb_scenes` steps v57 → v58 → v59 carry nothing, so the old-save migration tests still pass. The doctor's `arc-no-passive-exit` skips a verb's arc (it ends with its one exchange); the meeting's title and headlines say "public meeting", as "town" is an office word to `arc-names-office`. `short-speech` added for the agenda's short labels.
- Web: `SceneSheet.test.tsx` (the crowd's faces; the interview's desk and two faces). e2e: `web/e2e/interview.spec.ts` (new: the interview from the agenda in quick mode, two rounds, the slip on each line, the result and the paper, fit at 390 × 844; the town hall as a scene; the default mode walks to the meeting first), `verb-talk.spec.ts` (the interview choice opens the scene), `interiors-round9.spec.ts` (the editor's desk opens the interview).

## Screenshots (390 px, scale 2)

- `img/interviews-interview-round-390.png`: the interview's first round across the desk, the slip on each line.
- `img/interviews-interview-result-390.png`: the interview's result and the paper's account.
- `img/interviews-townhall-question-390.png`: the town hall's one question from the floor.
- `img/interviews-debate-result-390.png`: the rival's debate (turn 22, seed 2026). In this e2e world the player cast one vote on the way there and had no law, kept promise or crisis on the debate's topics, so no record line was offered; `verb_scenes.rs` tests a vote cast the room's way as a record line.

## Not done

- A plant the world opened is not the player's deed: works speak through the laws that opened them.
- The speech has no entry from the street's own canvass flow beyond the place panel's form.
