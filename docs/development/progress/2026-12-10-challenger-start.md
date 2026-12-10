# The challenger start

**Date:** 2026-12-10
**Status:** done (M6 checklist, "Decided 2026-12-09", the challenger start; Open (a) 3). A run may begin with the player holding no post and running for one at the next election. The engine finds that race in every world; the draft offers it as one of its three front pages in about half of them, and in every draft it can be chosen outright under the papers. Built on 09f2ad9. No state shape change: no save bump.

Design: DEC-101 (amended 2026-12-09: "good as an option but doesn't always need to be listed as one of the three"), DEC-077 (varied situations), DEC-036 (starts name constitution posts), DEC-098 (tier-generic), DEC-041, DEC-054, DEC-053. Before this the `politics` kind was never drafted, because the rival needs a campaign (`2026-12-01-draft-variety.md`).

## What the player sees

- **Chosen outright.** Under the papers, "Or begin with no seat": the race's headline as its paper would run it, the seat and town, the day play begins, and one button, "Run in <town>". It is hidden when one of the papers is the race.
- **Offered as a paper.** The rival's paper, dated the day the campaign opens: "Election in Vellford: an open seat, and Orla Janssenson wants it" (or "you take on <rival>" when the seat's member runs again), a standfirst that says the player holds no seat yet, how close the seat was last time, and the day the voters decide. Its foot says "Running for: Councilor for district 3" instead of "Your seat".
- **Turn 1** is in campaign season, about eight weeks before Election Day: no seat, campaign funds, the player on the ballot for the seat, the rival's story on Today with something to do, and the campaign's promises and actions.
- **Election night** reports the player's own race first ("You won." or the loss). A challenger who loses ends the act with a new ending, "Not elected" (`ending.not_elected`; the old "lost seat" text said "voted out").

## How it works

- **The race** (`arcs/audition.rs`, `race_candidate`): the first arc whose frame says `challenger: true` (today the rival's, `content/base/arcs/rival.jsonc`). Its town is the one whose entry seat (`Start::entry_challenger`, the constitution's entry post) was won by the smallest margin last time (`player::start::margin`); ties go to the lower town id. The forward scan leaves challenger frames out; the race is found on the draft's world after the scan.
- **The race's eve** (`arcs/opening.rs`, `race_eve`): the day before the next election's campaign opens for that post, from the constitution's calendar (`next_cycle`), at most five years ahead. The audition advances a copy of the world there a step a message (`advance_step`, 30 days, the same steps the real opening takes), then frames it like any other opening: the player is placed (`player::start::take_stand`), the campaign opens the next day, the arc opens on the day after. It is auditioned (forked) like the others; it takes one of the three places by the same rule as before (DEC-101 §5, a standing arc takes the last place when it qualifies).
- **The player** (`player::start::take_stand`): a new politician, private (`Role::Private`), living in the district of the seat they run for, in the first party that is not the holder's, with a filing for that post (`Filing::Stand`). Attitudes from the party's platform and the district, drawn on a keyed stream (`KEY_CHALLENGER`, the town and the holder). Their party nominates them when the campaign opens, as for any filing. Nothing names an office: the post comes from the constitution.
- **Protocol:** `DraftView.challenger` (always set when the race was found, offered or not), `OpeningView.stands` and `OpeningView.opens` (each paper's own day), `RequestBody::ChooseChallenger`. The run file's draft records `challenger` (its place among the auditioned), so a replay opens the same game.
- **Args:** `race_day`, `race_month_key`, `holder_stands` (yes/no) and `margin` (points, rounded), validated for a challenger frame's keys (`CHALLENGER_ARGS`).

## The rest of the game with no post

`crates/mandate-wasm/tests/challenger.rs` plays a challenger from turn 1 to election night asking every view each turn (overview, office, campaign, pocket, town, notebook, career card, recap, legacy and the rest); every one answers. After the night the player holds the seat they ran for, or the act has ended. A lost race ends the act as "Not elected" (`EndingWhen::NotElected`, before the old "lost seat"). Nothing else needed a change.

## Measured

The probe (`mandate-cli lab audition --probe`, 16 small and 3 medium worlds, release):

| | Before | After |
|---|---|---|
| Worlds where the race is found | — | 19 of 19 |
| Drafts offering it as a paper | 0 | 10 of 19 |
| Kinds per draft | 3 in all 19 | 3 in all 19 (politics 10 times) |
| Audition, median | — | 3.0 s (native) |
| Longest message (a fork slice) | 88–141 ms in earlier notes | 90–157 ms over 10 small worlds; 198 ms at most in the probe |
| WASM (web build) | 8,401,588 bytes | 8,418,720 bytes (+17,132; budget 9,961,472) |

The race costs about nine 30-day steps (eight weeks before a November 3 election, the campaign opens on September 8 and play begins on the 9th) and one frame; its forks cost what any other opening's do.

## Tests

- `mandate-wasm/tests/challenger.rs` (new): every draft carries the race and it opens on a campaign (no post, on the ballot, a beat on turn 1); the opening as the audition read it (seeds 1, 3, 7); a challenger played to election night with every view each turn; the same seed and challenge give the same game through a save and the run file.
- `mandate-wasm/tests/draft.rs`: the sliced scan and the future-world tests know the race is found by its own rule; the fixture `draft_3.json` re-recorded.
- `mandate-save/tests/act_flow.rs`: the "Not elected" ending.
- `mandate-seeds`: new requirement `draft_offers_the_challenger` (seed 4); `draft_paper_with_five_people` moved 191 → 202 (seed 191's race now takes a place).
- `web/src/screens/Draft.test.tsx`: the race under the papers, chosen outright, gone when it is a paper whose foot says "Running for".
- `web/e2e/challenger.spec.ts` (new, desktop and phone): seed 3 chooses the race outright, turn 1 shows the rival's story with something to do, election night has the player's result; the seed that offers it prints it as a paper and nothing under the papers.

## Pictures (iPhone 13 width, 390 × 844)

![The race chosen outright, under the papers](img/challenger-outright.png)
![The race as one of the papers](img/challenger-paper.png)
![Turn 1 as a challenger](img/challenger-turn1.png)
![Election night](img/challenger-night.png)

## Not done

- The race is always the local entry seat (only the local tier is instantiated); a challenger for a mayor's office or a higher tier needs those tiers.
- Only the rival's arc has a challenger frame; a second (a recall, a by-election) would be a content change.
- Which race is offered is not tuned: the closest seat by last margin, which makes most races close ("by a handful of votes").
