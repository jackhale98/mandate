# Front pages: the draft as papers, and a one-button title

**Date:** 2026-11-30
**Status:** done. The owner's queue of 2026-11-26 (M6_CHECKLIST), with two items added on 2026-11-30 (three templates a draft; no "Hill Hill"). Outcomes moved on purpose (generated names, the draft's rule); pins, seeds and fixtures re-recorded. No save-format change.

Design: `docs/design/STAGED_ARCS.md` §6, §15 (rows 8 and 9 added); DEC-101 §3, §5; DEC-054; DEC-098.

## What was built

- **The draft as front pages** (`web/src/screens/Draft.tsx`, `front.css`). Each opening is its town's paper: the masthead is the town's own outlet (`OpeningView.paper`, an `OutletView`: its newspaper office, else its regional paper), the date (`DraftView.opens`) and the town; the arc's title as the kicker; the line as the headline (`pitch-*`) and a standfirst (`frame.standfirst_key`); a still of the town's centre drawn by the street renderer from the town's real layout v2 plan, dressed for the month (`gameTown.dressedAnyTown`, `draft/townPrintDraw.ts`: noon, centred on the town hall, one frame, a chunk of its own); the people in the story with their portraits (`OpeningView.cast`: the run's people by role, named as the line names them, their own role word); the tags; "Your seat: …" and "Begin in …" at the foot. Phone: a carousel (`scroll-snap`, each paper 85% wide, the next one's edge showing, dots as 44 px buttons, no auto-rotate; swipe, arrow keys, and a list a screen reader reads). Desktop (≥ 900 px): side by side. Two papers are laid out too.
- **The presses are rolling**: the draft screen opens at "Begin a career", while the world is made (its stages) and auditioned; three blank sheets land as the forks are played (a quarter of the forks each).
- **Sharper lines**: the six `pitch-*` are headlines, each with a `pitch-*-standfirst`, from the same arguments.
- **The title page**: the landing page's masthead (strip, nameplate, double rule, Georgia), a headline, and one button, **Begin a career** (the draft). Size, mode, storyteller, local knowledge, scenario, seed, the quick start **Begin** and "Start from a code" fold under **Set up your country** (closed for a person; open under browser automation, `navigator.webdriver`, so the specs' quick start with a seed is unchanged). "Your runs" and Continue stay in view.
- **The draft's rule** (`arcs/audition.rs`): three templates, never one twice. The scan advances until K holds three templates with a beat on turn 1 (K keeps the best of each template first; up to 36 months; else the month that held the most); the second pass plays the best of each template first; the budget round's frame is `last_resort` (drafted only when the others cannot fill the draft); still short, a kept template whose passive fork did not build. Tests: `a_last_resort_is_drafted_only_when_nothing_better_qualifies`, `a_draft_never_repeats_a_template`, and the 19-world test in `mandate-wasm/tests/draft.rs`.
- **The start's race rating off the start path** (`mandate-wasm/src/session.rs`): `begin`, `choose_opening` and `import_save` queue the races open (rated on that world); `QueryDto::IdleWork` plays one play a message (`career::RaceRater`, `standin::Race`: `rate` split into a plan, a play and a summary, outputs unchanged); a command, or the card, finishes them first on the same world. The web sends it once the town shows. Test: `the_start_s_race_is_rated_off_the_start_path_and_the_card_is_unchanged` (the idle path, the command path and the old path give one rating and one card).
- **Tax rises raise money**: `CostView.raised` (the engine's yearly money a bill brings: fees, levies and the property tax a rate change brings, `Cost.levy`); the proposal sheet says "Raises X a year · costs Y a year to run" when it is above zero.
- **Names**: `worldgen::names::generate` redraws a pair that repeats a word ("Hill Hill", "Cross Cross", "Green Green"), from the same stream.
- **A room draws whoever came to see the player there** for a verb (`people_at`): the new worlds had a talkable editor's colleague the news office did not list (`routines.rs` caught it).

## Measured

Native release `lab audition --cost`, 16 small and 3 medium worlds, before (56e2295) and after:

MEASURED_TABLE

The worlds open further on, since a third template is waited for: before, 18 of 19 drafts repeated a template.

## Not done, and open

- The scan (and its frames) is one worker message; with the longer look it takes up to SCAN_MAX. It could step a month a message.
- One small world in 19 has only two templates within 36 months (zoning and the budget round): it drafts two papers. The owner asked for three always; nothing else is raised there in three years.
- No race is open as play begins in any of 16 small, 8 medium and 8 large worlds probed, nor in 36 drafted openings: the start-up cost the brief names was not found in today's worlds; the work is off the path for the worlds where it is.
- The career card does not yet share the papers' style (the queue's last clause).
- No phone was measured; the town stills plan in the town worker while the audition runs in the engine's.
