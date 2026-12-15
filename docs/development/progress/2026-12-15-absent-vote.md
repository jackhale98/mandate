# Absent unless you vote

**Date:** 2026-12-15
**Status:** done. Owner's decision, 2026-12-15, verbatim: **"If you don't vote you should just be absent."** Until now the player's own seat, before they declared a vote, was voted by the model as if they were any member (the follow-up in `2026-12-10-playtest-logic.md`), and the recap could say "You voted for it" when the player never voted. Now an undeclared player casts no ballot: absent, counted neither yes nor no, everywhere the vote is read.

Built on 5dd8908. WASM: 8,669,382 bytes raw, 2,707,811 gzipped. Save format stays **v64**: `VoteRecord::absent` is a new field read as `false` when missing and never written while false, so every older save reads as it was (before this change the player never sat out a vote), and the shape fingerprint did not move. No migration step.

## The rule

- **Who votes** (`policy::ballot_of`, `policy::Ballot`): every NPC member, drawn from their lean as before; the player only as declared (`Declared(yes)`, now taken at its word rather than as a lean of ±3); undeclared, `Absent`; a declared abstention, `Abstains` (no ballot either; it used to be a lean of −3, a near-certain no). A sponsor votes for their own bill, as before. The tally still makes one draw per seat in seat order, so the stream stays in step and no NPC's ballot moves when the player sits out.
- **What the rule is taken of** is the constitution's, per body: `BodyDef.counts` (`RuleBase`), `seats` (the default: a majority of the whole body, so an absent seat counts against a bill as a no would) or `cast` (a majority of the ballots cast: absence is neutral). The base constitution's four bodies say `cast`. Since every NPC votes, nothing changes for a vote the player is not in. No office or body is named in code (DEC-098): `policy::rule_base(constitution, tier, body)`.
- **Absence is not a defection.** I found no party, ward or sponsor consequence of the model's vote for the player, so there is none for an absence; a declared abstention keeps its own costs (`actions.vote.standing_abstain`, `ward_abstain`). Recorded in `docs/design/UI.md` §5.
- **Not changed:** a signature. A player holding a signing office who declares nothing is still signed for by the model (a signature is not a vote of a body). A follow-up for the owner.

## Every reader agrees

| Reader | Now |
|---|---|
| The tally, `PolicyEnacted`/`PolicyFailed`, `passed_by` | count ballots cast; `yes + no` is seats − 1 when the player sat out |
| `VoteRecord` | `absent` (the player sat in the body and cast none); `player` only for a ballot cast; never in `crossed` or the blocs |
| Whip and forecast (`BillView`) | the player's row: `settled: absent`, lean `absent`, chance 0 ("You · Absent until you vote"); a declared vote at 1 or 0; `pass_pct` from the ballots cast (`office::pass_chance(chances, rule, base, seats)`); `needed` from the rule and its base (was `seats / 2 + 1`); `player_absent` and `counts` say why (`ui-forecast-absent-cast`/`-seats`) |
| The night's recap | `my_vote: absent` or `abstain`; "You were absent: you had not declared a vote." / "You abstained."; "One vote either way would have turned it." when it would have; never "Your vote decided it" for a ballot not cast; the needed count of the rule's base |
| Backing, career card, works news, debates' `vote_against_lean`, NPC memories | already read declared votes only (`declared_votes`, `BackedMyBill`); unchanged and now consistent with the tally |
| End turn | `PocketView.absent_votes`: votes held before the next turn (`policy::held_on`: the first weekly sitting on or after the stage's day) of a body the player sits in, undeclared; a slim note above the bar, "You'll be absent from the vote on X" with "Vote now" (to where they vote); never blocks |
| The bill card's past votes | "(you cast no vote)" beside a tally the player sat out (`VoteView.absent`) |

![End turn's note](img/absent-endturn.png) ![The player's row on the whip](img/absent-row.png) ![The recap](img/absent-recap.png)

## Tests

- `crates/mandate-wasm/tests/absent_vote.rs`: `an_undeclared_player_is_absent_and_a_declared_one_counts` (one world forked: undeclared, End turn named the vote, the record is `absent` with seats − 1 ballots, the event's tally is the record's, the recap says absent and never "you voted", no backing; declared, the record holds their yes, all seats, the recap says "You voted", backing `VotedFor` when it passed); `the_forecast_counts_an_undeclared_seat_absent` (the row, `needed`, `pass_pct` equal to the others' chances tallied of the votes cast, `expected_yes`; declared, the seat at 1); `an_abstention_counts_neither_way`.
- `playtest_logic.rs`: `the_chance_a_bill_passes_is_its_tallys` takes the base, with an absent fourth seat under each base.
- Web: `AbsentNote.test.tsx` (the row, the forecast note for both bases, the End-turn note and "Vote now", nothing when nothing is due).
- e2e (phone, 390 × 844, scale 2): `web/e2e/absent-vote.spec.ts` on `absent_from_a_vote_early` (new seed requirement).

## Pins

Outcomes moved on purpose: a player who never declares now sits out the votes the model used to cast for them, which changes the laws of every world where the player holds a seat. `scripts/repin.sh` re-recorded:

- the spine proof: 12 of 16 digests (`PINS` 7, `BEFORE_ARCS` 5, in `crates/mandate-cli/src/lab/proof.rs`); every event count is unchanged;
- `tests/seeds.json`: the new `absent_from_a_vote_early` (seed 1), and `layoffs_lean_or_retrained` moved from seed 8 to 11 (a passive player's absence changes which laws pass there);
- the v18 save fixture (`v18_campaign_continued.mndt`).

The shape fingerprint, the town geography and the asks and layout fixtures did not move. `MANDATE_WRITE_FIXTURES=1` re-recorded the five career-card fixtures (the content hash: the new locale keys and the constitution's `counts`) and the proposal bill (`BillView.counts`). One existing test changed its call: `the_chance_a_bill_passes_is_its_tallys` (`pass_chance` takes the rule's base and the seats); no assertion was weakened.

Bots, sweeps and the arc grader were not re-run: a bot or stand-in that never declares is now absent where it used to be voted for. Any gate that moves is for the tuning queue.

## Follow-up

- A signature is still the model's for a player in a signing office who declares nothing (a pocket veto, or signing by default after N days, is a design question for the owner).
- The whip shows the legislature's members even when the next stage is a second chamber's vote (unchanged; the forecast now reads the next stage's rule and base).
