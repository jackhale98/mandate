# Small notes 8

**Date:** 2026-12-09
**Status:** done. No save change (v54 stands). Design: DEC-041, DEC-054, DEC-088, DEC-091, DEC-098; M6_CHECKLIST "Interiors, small to medium".

## 1. A family law's vote names the family whole

`headline-work-law-voted` (and the Town page's article, and the log line) for a vote on a policy-family law lacked the family's arguments: `family-clean-air` printed no `$plant`. The event's args are built by `put_policy` (`crates/mandate-protocol/src/views.rs`), which now adds the family's arguments before the law's `policy_key`: those the bill view gives (a plant's name as text), but as the record has them (`proposals::family_record_args`, new): a bill put to a vote is public, and the log is never gated (`knowledge.rs` `never_gated_with_an_empty_ledger` holds). A statement about a family bill gets the same (`media.rs`, `StorySource::Statement`).

Test: `crates/mandate-wasm/tests/press_work.rs` `a_vote_on_a_family_law_names_the_family_whole` binds every family (seeds 1–16, each town, region and the nation), enacts it, and checks the Work story's headline, its line and the log line have every placeholder filled. Before the fix: "family.plant_rescue: `family-plant-rescue` has no `$plant`". It writes `web/src/components/fixtures/pocket/newspaper-family-law.json` (the clean-air law's vote) for the screenshot.

## 2. No "+0 points" whip reasons

`whip_reasons` (`crates/mandate-protocol/src/office.rs`) gives the party, ward, broker and district reasons only when the term moves the member's chance by at least one point when rounded; a member at 0% or 100% gets none of them. A free vote still says so (`line: free`), with no points.

Tests: `crates/mandate-wasm/tests/whip_by.rs`: no reason carries `"points": "0"`, and a ward reason is given exactly when the ward moves the chance a point (`a_term_that_moves_the_chance_by_no_point_gives_no_reason`, with a sharp vote, where many members sit at 0% or 100%). Both failed before. `vote_on_impact.rs`: no district reason now means the district moves the chance by no point; its world's one member the district moves sits near 100% (lean 0.70, district 0.024: 0.06 points), so that test weighs the district 20 times the base content's to see the reason named.

## 3. A sifted story the paper had no room for runs the next week

The press runs one sifted story per outlet a week; a second match the same week was lost, since the sift cursor had passed it. `media::sifted` (`crates/mandate-sim/src/media.rs`) now looks back over the press window: a match whose last event the cursor has passed is still offered while that event is within its pattern's `press.within_days` (new content field, default 28, 1–365) and no story has run that match. No save change: the look-back reads the log and the stories already kept.

Test: `crates/mandate-worldgen/tests/sift.rs` `a_sifted_match_the_paper_had_no_room_for_runs_the_next_week`: two falls from grace in the home town the same week give two stories in the town's paper, a week apart, and neither runs again. Before: one.

## 4. The turn passage's date in dark mode

Measured (WCAG contrast, the card's opaque `--sheet` #20263a in dark mode): `.turn-passage-date` inherits `--text` #e9eaf0, **12.50:1**, the same in every phase (dawn, day, dusk, night; answered or not: the phase changes the art, not the card or the date's colour). The other text on the card: `--muted` #9aa0b4 5.76:1, `--accent` #e8b44c 7.90:1. All pass 4.5:1, so no token changes. The failure the audit reported was axe sampling the date mid fade-in (the card's 300 ms `fade-in`, 120 ms in quick mode), while it is the only text in the unanswered state; `web/e2e/a11y-audit.spec.ts` now waits for the fade-in to end before the passage's audit.

## 5. A talk beat at a hotspot (interiors)

- **Content.** A hotspot may name `talk`: a spot of its recipe whose occupant it offers a word with (`HotspotDef.talk`, `crates/mandate-content/src/interiors.rs`; the pixelkit mirror checks the same). The spot must exist and be beside the hotspot (within one tile of its rect); a talk hotspot needs no verbs. The works gains the manager's desk (`talk: manager`) and the steward's corner (`talk: steward`). Locale: `interior-hotspot-managers_desk`, `interior-hotspot-stewards_corner`.
- **Engine.** `PlacePanelView.talks_here: Vec<TalkHereView>` (`crates/mandate-protocol/src/places.rs`): the arcs' talk beats (`arcs::beats::offers`, `BeatAction::Talk`) with someone at this place, for arcs the player knows (`arc_level ≥ Known`), with the beat's label. The engine decides who is there and what they would talk about.
- **Web.** The room seats people by role (`castRoom`), those with a talk beat here first (`rankCast`); a talk hotspot offers a word with whoever sits on its spot, and their beats here (`hotspotOffers(...).talk`, `web/src/interior/offers.ts`). A talk hotspot with nobody seated is not shown. The sheet (`HotspotSheet.tsx`, `hotspot-talk`) has "Talk to <name>" and a row per beat; both open the talk panel with them.
- **Tests.** `crates/mandate-wasm/tests/talk_hotspot.rs` (the plant closure: the owner's beat is listed where they are only once the arc is known; at the notice stage the steward's beat is listed at the works; writes `web/src/interior/fixtures/talk-beat.json`); `crates/mandate-content/tests/interiors.rs` `a_talk_hotspot_names_a_spot_beside_it`; `web/src/interior/round10.test.ts` "a talk beat at a hotspot"; `web/e2e/interiors-round10.spec.ts` (the manager's desk opens a conversation; the phone test taps the two new hotspots).

## Pins, fixtures, size

- `scripts/repin.sh`: the spine proof's state hashes moved (every `PINS` and `BEFORE_ARCS` game; the event streams and their counts did not), from the content hash and the press's kept stories. Seeds, the shape fingerprint, geography and the recorded fixtures did not move.
- Re-recorded (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`): the career-card fixtures (the world code carries the content hash), `places.json` and `places-round10.json` (the works' new hotspots, `talks_here`), `street.json`, `newspaper-sift.json` and `talk-sift.json` (the sifted story still runs). New: `newspaper-family-law.json`, `talk-beat.json`.
- WASM (`scripts/build-wasm.sh`): 9,862,213 bytes raw (budget 9,961,472), 2,765,693 gzipped.

## Screenshots (390 px, scale 2)

`web/e2e/small-notes-8-shots.spec.ts` (`SHOTS=<dir>`, phone project): `img/small-notes-8-family-law-390.png` (the clean-air law's vote in the town's paper) and `img/small-notes-8-talk-beat-390.png` (the steward's corner at the works: the steward, their beat "Ask them to put short weeks to the members", and "Talk to"). Both use the engine's fixtures in place of the worker's answers, as the sifting shots do.

## Follow-up

- The story-sifting note's follow-up ("a match the paper had no room for is lost") is done here.
- Talk hotspots at other rooms (the union hall's steward, the diner's regulars) are content only now.
- A story pruned from `MediaState.stories` (400 kept) could in principle run again within its 28 days; not seen in play.
