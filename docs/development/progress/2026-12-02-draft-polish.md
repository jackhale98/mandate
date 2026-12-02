# Draft polish: the papers on a phone, the sinkhole, optional people

**Date:** 2026-12-02
**Status:** done (M6 checklist, "Draft polish"). Three follow-ups on the opening draft's front pages. Layout and text arguments only: no state, no outcome, no save change. The content hash moved (two lines of `arcs.ftl`), so the card, draft, exchange and pocket fixtures were re-recorded; every change is a new `<role>_cast` argument or the build label.

Design: DEC-109 (arcs), DEC-054 (facts and keys), DEC-053 (content), DEC-041; STAGED_ARCS corrections 34 and 35.

## 1. A five-person paper on a phone

The problem: on an iPhone 13 (390 × 844; 664 px under Safari's bars) a paper must fit one screen. The developer's paper casts five people, two to a row, so three rows; at seed 15 (small) it was 684 px. A long zoning paper with four people was 669 px (seed 32). Every paper in a carousel takes the height of the tallest, so one long paper made all three too tall.

The fix (`web/src/screens/front.css`, `Draft.tsx`), on a phone (up to 899 px wide):
- a cast of five or more goes in one row, each face above the name and role (the short-phone layout, kept for every count on an SE);
- a paper is at most 664 px tall (560 px on a short phone), or the screen if shorter; when its text and people need more, the picture gives way: it is cropped lower (`object-fit: cover`, its middle kept). No person and no line of the story is dropped. The picture is drawn at the size it is shown (`townPrintDraw.ts` reads the canvas's box), so nothing is stretched.
- the tags' separating dot now ends a line instead of starting the next.

Measured over every draft of seeds 1–100, small and medium (600 papers; engine views dumped natively, rendered in Chromium):

| Phone | Tallest before | Over the limit before | Tallest after | Over after |
|---|---|---|---|---|
| iPhone 13, 390 × 844 (limit 664) | 684 (seed 15 small, the developer's five) | 6 papers (2 drafts) | 664 (seed 32, picture 131 px for 136) | 0 |
| iPhone SE, 375 × 667 (limit 560) | 511 | 0 | 511 | 0 |

Seed 15's developer paper is 627 px on the iPhone 13 and 486 px on the SE. Nothing in any paper reaches past its foot; no sideways scroll. Seed 10's draft at this commit holds no developer paper (team, institution, plant closure); `tests/seeds.json` now names a world that does: `draft_paper_with_five_people` (seed 15).

`draft.spec.ts`, new test (phone): the five-person paper of that seed fits both phones, its people in one row, each name inside its column; then a sixth person and the standfirst twice over, and it still fits both, the picture shown.

Screenshots went with the builder's report: the spec's `five-iphone-13.png`, `five-iphone-se.png` and `longer-iphone-13.png`, the seed-3 papers on both phones, and seeds 15 and 32 before and after.

## 2. The sinkhole in the draft

It is drafted, rarely; nothing was changed (STAGED_ARCS correction 34). Its `raise` is a subsidence strike within a month, and subsidence gives way in play only (correction 26). The draft reads the world as play begins, after a single monthly draw on that day: 0.01 × each town's old workings (at most 2). So a sinkhole is on the first paper only where that draw fell.

| Worlds | Candidate | Offered |
|---|---|---|
| Seeds 1–200, small | 15 | 9 (27, 39, 153, 156, 157, 162, 164, 197, 199) |
| Seeds 1–100, medium | 1 | 1 (41) |
| The 19 probe worlds (1–16 small, 11–13 medium) | 0 | 0 |

Before and after are the same: no selection code changed. "Never" was seen in the probe worlds. Where it qualified it always had a first beat; where it was not offered it scored 0.46–0.55 against 0.62 or more for each paper offered. The forward scan, which could reach a later strike, runs only when fewer than three kinds qualify, and no world in 1–200 needed it. Offering it more often would need a sinkhole in the history or one planted for the draft; both are refused.

## 3. Naming an optional person

The problem: an optional role may be unbound, and a line naming it would show a gap, so the text avoided naming them. Now each optional role gives `$<role>_cast` (`yes` or `no`; `mandate_content::arcs::PRESENCE_SUFFIX`, `mandate_sim::arcs::cast::presence`) wherever arc text gets arguments: the arc sheet and its events (`mandate-protocol` `arcs::text_args`, `views.rs`), a beat's and a scene's results (`arcs/beats.rs`, `arcs/exchange/play.rs`), and the draft's front page (`opening::pitch_args`). Validation lets an arc's text use it for its optional roles; the doctor's `arc-role-uncast` passes a line that selects on it.

Used in:
- `arc-favour-called-in`: "Tom Reyes, of your own party, could give them a vote in your place." / "Nobody else in your party has a vote to give them." (`favour_debt.jsonc` is untouched.)
- `arc-sinkhole-dropped`: "Kerstin Wexlerwell worked the seam, and knows where the galleries ran." / "Nobody on the street remembers where the galleries ran."

## Tests

- `mandate-sim` `arcs::cast::tests::presence_says_which_optional_roles_are_cast`.
- `mandate-wasm/tests/draft.rs`: every drafted opening carries `<role>_cast` for each optional role of its arc, `yes` exactly when the role is named.
- `mandate-cli` doctor: the planted arc's hidden stage names its optional official inside a select and is not flagged; stage `b` still is.
- `web/src/i18n/arcPresence.test.ts`: both lines rendered with the real English text, present and absent; no missing key, no bare argument.
- `web/e2e/draft.spec.ts`: the five-person test above.

## Measured

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm`, then `-p mandate-protocol -p mandate-save -p mandate-seeds`, `-p mandate-content --all-features`, `mandate-sim arcs::`, `mandate-cli doctor` | all pass; 12 fixtures gain `<role>_cast` and the build label |
| `mandate-cli content validate` | ok, 5 warnings (as before) |
| `mandate-cli content doctor` | no `arc-role-uncast` |
| `mandate-cli seeds refresh` | one new requirement (`draft_paper_with_five_people`: 15); the other 30 unchanged |
| `scripts/repin.sh --check` | every pin current |
| web typecheck, lint, `npm test` | clean; 600 passed, 3 skipped |
| `draft.spec.ts` (desktop and phone), `visible-disasters.spec.ts` | 6 passed, 2 skipped (phone only); 4 passed |

## Not done

- The draft probe's 19 worlds never show a sinkhole; a spec that needs one should use seed 27 (small) or a seed requirement.
- Other lines that avoid an optional person (the developer's broker and member, the water's steward) could now name them; left for a text pass.
