# US English in the player's text

**Date:** 2026-12-10
**Status:** done. Every line a player reads is in US English, spelling and words, as the owner asked on 2026-12-09 ("we should use more US centric words instead of British"). M6 checklist, "Decided 2026-12-09", the US English line, is marked done. Built on d4b6f74.

## What changed

- **Fluent text** (`content/base/locale/en/*.ftl`, 27 files, 6,430 messages). Text only: no key, variable, selector key, message reference or attribute moved. A structural comparison of every message before and after (its variables, references, selectors and variant keys) finds no difference; `content validate` passes.
  - **Spelling**, by a word list applied outside placeables and ids: neighbor, favor, color, organize, program, license, defense, center, gray, tire, curb, rumor, harbor, labor (the common noun), apologize, subsidize, fertilizer, annualized, stories (floors), cozy, toward, percent, councilor, harbormaster.
  - **Words**, by phrase rules read line by line: apartments (flats), the property tax (the rates), a raise or an increase (a rise), a line, or the repair list (a queue), sidewalks, a dumpster (a skip), trash, a store and a store owner, Main Street, the parking lot, takeout, the pharmacy, office hours (an elected member's surgery), soccer, a game, a field, the sideline, halftime (the football club arc), flyers (leaflets), the local party (the branch), running for a post (standing: "Run again", "runs again"), "step down" (stand down), "underway" (under way), around (round), call (ring), two weeks (a fortnight), a roster or a schedule (a rota), a traffic circle, canned food, cookies, a rummage sale, a clipping, layoff letters, a principal, a pastor, "should step down" (consider their position), "filed an amendment", "introduce" a bill (table it: in US use "table" means shelve), "I've got a" (I've a), "I won't" (I'll not). A factory is "the plant" where the text meant one (the old works, the works gala); public works keep "works".
  - **Dates read month first**: `{ $month } { $day }`, and `{ $weekday }, { $month } { $day }, { $year }` ("Saturday, March 12, 2031"); the engine's arguments are unchanged.
  - A few occupation names: Store owner, Pastor, Principal, Plant worker, Harbormaster; the "Old works yard" place reads "Old factory yard". Ids stay (`occupation-shopkeeper`, `place-works_yard`, `place-allotments`).
- **Content JSONC** holds no prose: every hit of the British words there is an id, a kind or a comment, so nothing changed. Fictional names (towns, people) are unchanged.
- **Web**: the client's words all come from Fluent; no component held British text. Vitest and Playwright specs that match visible text now match the new text (the dates, "program", "neighborhood", "Run again", "Tap to continue", "Tour the plant" and so on).
- **The doctor's worry phrases** (`mandate-cli/src/doctor/worry.rs`) follow the text: "property tax" (not "the rates"), "trash", "tires", "retirees now", "going to be apartments", "the construction has been", "one-bed*". The doctor's errors and warnings with `--seeds 0` are the same before and after; one new false worry ("raised its property tax" in a narration) was reworded to "raised taxes".
- **Style bible**: the "British English" rule is now "US English" (spelling, the word list, month-first dates, ids unchanged), and the voice sheets and examples use US words.

## Left as they are, and why

- Ids, keys, variables and comments' backticked ids: `neighbourhood` fields, `place-allotments`, `$neighbour`, `[favour_statement]`, `ui-favours`, and the like.
- Comments in Rust, TypeScript and JSONC: not shown to the player.
- The landing page (`web/landing/`) is outside this task: its headline says "councillor", its date reads "1 January 2020", and `favour`/`grey` appear in its copy. A follow-up.
- "Post" for an office, "councilor", "ward", "council", "canvass" and "whip": all are current in US politics.

## Checks

- `content validate`: ok, with the same 5 warnings as before. The Fluent structure comparison finds 0 differences across 6,430 messages.
- `content doctor --seeds 0`: the same errors and warnings as the baseline.
- Fixtures regenerated (`MANDATE_WRITE_FIXTURES=1`, the 15 fixture-writing tests, 75 passed): only the career-card codes and the build hash change, because the content hash covers the text. The spine proof leaves out the content hash, so no pin moved.
- Rust: `cargo fmt --check` and `clippy --workspace --all-targets` are clean. `mandate-content` (128) and `mandate-cli` (65) pass. `seeds check` reports all 49 requirements fresh.
- Web: typecheck, lint, vitest (722 passed, 3 skipped) and the build pass. The changed Playwright specs pass with one worker.

## Screenshots

`img/us-english-*.png`: an iPhone 13 (390 × 844) after six turns of seed 4242: the town, Today, the Places tab, a person.
