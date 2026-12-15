# Playtest logic: what read as broken, at its cause

**Date:** 2026-12-10
**Status:** done. Eight oddities from the full iPhone playtest of 2026-12-09, each traced to its cause in code. Three were real bugs (a law's tally, a pre-play bill on the career card, a stale rival after an opening); the rest were rules working as designed behind a view that said something false or nothing at all, and the views now give the reason as facts and Fluent keys. No effect size or tuning number changed (that waits for the end of M6). No save change: the state's shape is the same (the new log event is a variant of an existing enum and the shape fingerprint did not move), so the format stays at v57.

Built on c676629 (merged in; no conflicts). WASM: 8,260,288 bytes raw before, 8,272,018 after (+11,730) (budget 9,961,472).

## 1. A bill never drafted, the only law on the career card, "passed 1–0" on a fifteen-seat council

**Cause, two bugs.** (a) In the generated history the politician the player later takes over tables a bill (`npc::AiAction::ProposeBill`); the player inherits the seat and the sponsorship. `policy::backing` already left such a bill out ("introduced before the player arrived"), but `legacy::observe` counted any enacted bill the player sponsored, so the career card showed a law the player never drafted. (b) `policy::procedures` recorded `PolicyEnacted` with the *last* stage's vote record, and for a bill signed into force that is the signature, recorded 1–0.

**Fix.** `legacy::observe` skips a bill introduced before `backing::arrived`. `PolicyEnacted` carries `policy::passed_by`: the latest vote of a body (a `vote` stage, or a veto override), never a signature. The bill card marks the player's inherited bill: `BillView.tabled_before_play`, "You tabled this before play began: it is on your record, but you did not draft it."

**Tests.** `mandate-wasm/tests/playtest_logic.rs`: `a_law_signed_into_force_carries_its_body_vote` (the event's tally is the body's, and `passed_by`'s rule on records with a signature and an override); `a_bill_tabled_before_play_is_marked_and_not_on_the_career_card` (the same bill drafted in play is a `LawPassed` entry; back-dated before arrival it is marked on the card and not an entry). Both fail with the fix reverted.

## 2. Voting looks wrong (tax-averse members pass a tax bill; the majority party votes down what its line backs)

**Cause: the rules, unexplained.** A member's lean is their own values on the bill (× (1 − pragmatism)), their ward, the executive's lean, lobbying sway, their opinion of the sponsor, party discipline, riders, earmarks, the broker, the district's gain and a keyed idiosyncrasy (`policy::vote_parts`). The whip named only party, ward, broker, district, favours and opinion. A member whose own view or the lobbying on the bill outweighed the party's line looked like a broken vote. The "tax bill" in the report (small-business grants) has a negative `tax_tolerance` signature, so tax-averse members align with it; members weigh no budget-cost term (a design question, not changed here: see follow-up).

**Fix (view).** `LeanParts` exposes `own` (values + idiosyncrasy), `own_issue` (the attitude the bill and their values meet on most, when values carry the term's way) and `sway`. The whip adds `whip-why-own` ("their own views on <issue>: against it (−N points)", for a member the player knows; `whip-why-own-plain`, "their own views: for it (+7 points)" in the shot below, when no single issue carries it) and `whip-why-swayed` ("lobbied against it (−N points)"), by the points each moves the chance, as the other reasons are.

**Tests.** `the_whip_names_a_members_own_view_and_the_lobbying`: each reason appears exactly when its term moves the chance by a point, with that figure and direction, and only for members the player knows.

![The chamber's count before](img/plt-whip-before.png) ![after](img/plt-whip-after.png)

## 3. The forecast misleads (6.6 expected became 4; 9.4 became 4.7, with no reason)

**Cause: the rules, unexplained.** "Expected yes" is the mean of independent draws: 6.6 of 15 is a vote that fails more often than not, and 4 is a normal draw. Between turns, NPCs lobby the same members (`npc` `Lobby` deeds move `sway`; a probe saw one member fall from 4.6 to 3.7 expected in a turn), and nothing said so.

**Fix (view).** The bill card and the chamber give the chance it passes its next vote, from the same chances the vote rolls (`office::pass_chance`, the distribution of the tally under the stage's rule): `BillView.pass_pct`, exact in the chamber, to the nearest ten elsewhere (DEC-079 rule 4), and none once decided or when the next stage is a signature. The lobbying a member has had shows as a reason (§2).

**Tests.** `the_chance_a_bill_passes_is_its_tallys` (the distribution against worked cases; the card's figure equals the chamber's members' chances tallied; rounded elsewhere; gone once decided).

## 4. Lobbying feedback is wrong ("came round" yet still leaning no; one reply for success and failure; a failure raised the forecast)

**Cause.** The outcome said "came round" for a won roll, which adds a gain to `sway` but need not carry the member past undecided. The reply line was chosen before the roll (`talk::choose` picks the reply, then calls the hook), so won and lost read the same. A failed argument still nudges sway by design (`fail_gain`), and other lobbyists move members between turns.

**Fix.** The outcome states the member's chance of a yes before and after, in the whip's own figure (`lobbying::yes_chance`), and the band it leaves them in: "Pavel Rowe moved your way on Parks and green space: 81% to 95% likely to vote yes, a yes now." (Before: "Pavel Rowe came round on Parks and green space.") A hook's `Done` may now replace the reply once the choice is settled (`Done::reply_key`); a rolled argument answers with `lobby-reply-<argument>-<won|lost>`.

**Tests.** `mandate-wasm/tests/talk.rs`, `lobbying_says_how_far_they_moved_and_answers_as_it_went`: `from` and `to` equal the whip's chance before and after, the band follows `to`, and the reply follows the roll (both outcomes reached).

![A lobbying outcome before](img/plt-lobby-outcome-before.png) ![after](img/plt-lobby-outcome-after.png)

## 5. The election card's "Record in office −11" beside a record meter at 100

**Cause: the rules, mislabelled.** The election model's `record` factor is the retrospective term: the record of those in charge, carried by the incumbent's side (the incumbent, or their party's nominee). The player's own Record of work only enters it where the player holds the seat. The card labelled it "Record in office" whatever it weighed.

**Fix (view).** `FactorView.key` names whose record it was in the player's race (`campaign::record_whose`): "Your record in office", "Your party's record in charge", or "The record of those in charge". Other races and factors keep `factor-<factor>`.

**Tests.** `the_record_factor_says_whose_record`.

## 6. The rival changed silently, twice

**Cause, one bug and one silence.** (a) An opening seats the player in a new town (`player::start::seat_in`), but town rivals were recomputed only monthly (`characters::monthly`), so the new town kept the rival it had for its old player's seat until the month turned, then changed. (b) Later changes (a race opening makes its strongest opponent the rival) were never logged.

**Fix.** `seat_in` recomputes every town's rival (`characters::reset_rivals`, no event: it is where play starts). A change afterwards is a log fact, `EventKind::RivalChanged { municipality, rival, was, why }`, recorded by the monthly pass and by `refresh_rival` (after a filing), with the rule that named them (`town::RivalWhy`: race, holder, runner-up, ambition). The town card gives the rule beside the rival.

**Tests.** `the_rival_is_the_towns_from_the_start_and_a_change_is_told` (fails with the reset reverted).

![The town card before](img/plt-town-rival-before.png) ![after](img/plt-town-rival-after.png)

## 7. "You voted for it" when the player had not voted

**Cause: the rules, misreported.** The whip's deal (`dilemma.whip_deal`) defaults to "counted in": when the player lets the decision lapse, its default option casts their vote with the party (`declare_vote`), which then reads as their backing.

**Fix (view).** `backing::vote_let_pass` finds a vote cast by a decision resolved by default; `backing::backing_word` names it `counted`, so the law marks and works news say "Your vote was counted for it when you let the decision pass".

**Tests.** `a_vote_a_decision_let_pass_is_counted_not_voted`.

## 8. Someone talks in person while the panel says "They're at Thea's"

**Cause: the rules, unexplained.** Whereabouts follow the day part (DEC-031 routines), and a conversation spends time: after a half-slot talk the day moves on and the person goes elsewhere. The panel then said only where they are now, beside the conversation just had.

**Fix (view).** `TalkView.moved_on`: they talked with the player here this turn and are no longer here. The panel says "You've talked. The day moved on, and they've gone to Thea's."

**Tests.** `talk.rs`, `someone_who_went_on_after_a_talk_has_moved_on`; `TalkSheet.test.tsx`. The lobbying screenshots above show it: talked with in the chamber, then "They're at Milo's." before, "You've talked. The day moved on, and they've gone to Milo's." after.

## Pins

Outcomes moved on purpose (a new log event shifts later event ids; the rival is right from the first day of an opening), so `scripts/repin.sh` re-recorded the spine proof (`PINS` and `BEFORE_ARCS` in `mandate-cli/src/lab/proof.rs`, all eight worlds of each) and the v18 save fixture (`v18_campaign_continued.mndt`). `tests/seeds.json`, the state-shape fingerprint, the town geography and the asks and layout fixtures did not move. The web fixtures the engine writes (`MANDATE_WRITE_FIXTURES=1`) were re-recorded: the career cards (an opening's rating plays forks of the world, so `first_turn` now rates 1 win in 4, was 2), the debate exchange, the two sift pockets, and the proposal bill (the new `tabled_before_play`).

## Follow-up

- ~~The player's own seat, until they declare a vote, is voted by the model as if they were any member; the whip shows it as "You". A design question for the owner.~~ Decided (owner, 2026-12-15: "If you don't vote you should just be absent") and done: an undeclared player is absent from the vote (`docs/development/progress/2026-12-15-absent-vote.md`, `docs/design/UI.md` §5).
- Members weigh no budget-cost term: a costly bill reads as free to a fiscally careful member unless its signature says otherwise. End-of-M6 tuning.
