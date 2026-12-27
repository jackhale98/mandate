## Staged arcs (DEC-109; STAGED_ARCS §4.1). Keys by kind: `arc-*` (the story
## so far: one or two sentences, present tense, a fact and a date), `visit-arc-*`
## (a button: no arguments), `outcome-arc-*`, `talk-arc-*`, `headline-arc-*`,
## `skip-item-arc-*` (a cast person's move), `legacy-arc-*`, and the arc's own
## `dilemma-*`, `scene-*`, `ask-*` and `heard-*`.
## Arguments: the cast by role (`$hood`, `$organiser`, `$hall`, `$official`,
## `$above`; a person's role word as `$organiser_role` in what the view renders),
## `$place` (the jurisdiction), `$day` and `$month` (the day it began), `$weeks`
## since, and the arc's facts (`$away`, `$homes`, `$repaired`).
## An optional role may be missing: `$<role>_cast` is `yes` when it is cast and
## `no` when not. Name an optional person only inside a select on it, with a
## line for when there is nobody:
##   { $hand_cast ->
##       [yes] { $hand } knows.
##      *[no] Nobody knows.
##   }

## Every arc
event-arc-raised = A matter has opened in { $place }: { $title }.
event-arc-press = The paper ran the story: “{ $headline }”.
event-arc-talk = { $ok ->
        [yes] You spoke to { $with } about it, and they agreed.
       *[no] You spoke to { $with } about it, and they said no.
    }
event-arc-decision = { $ok ->
        [yes] You gave your answer.
       *[no] You let the decision pass.
    }
event-arc-ask = { $ok ->
        [yes] You kept your word on it.
       *[no] What you were asked for did not happen.
    }
outcome-arc-choice-agreed = They agreed.
outcome-arc-choice-refused = They said no. You can ask again.
action-arc-visit = Lent a hand

## After the water (arc.flood), from the day it strikes. `$official` (whoever
## draws up the budget) is optional: `$official_cast`.
arc-flood = after the water
arc-flood-struck = The water came through { $hood } on { $month } { $day }. { $homes } homes are damaged, and { $away } people are sleeping somewhere else.
arc-flood-counting = The water has gone from { $hood }. { $repaired } of { $homes } damaged homes are fit to live in, and { $away } people are still not home. { $official_cast ->
        [yes] { $official }, who draws up the budget, decides where the repair crews go.
       *[no] Nobody has said where the repair crews will go.
    }
arc-flood-meeting = { $weeks } weeks on, { $repaired } of { $homes } damaged homes in { $hood } are repaired. { $held ->
        [won] The meeting at { $hall } came around to you.
        [split] The meeting at { $hall } could not agree about you.
        [lost] The meeting at { $hall } went against you.
        [absent] The meeting at { $hall } was held without you, and people noticed.
        [passed] The day of the meeting at { $hall } went by.
       *[no] { $organiser } has called a meeting at { $hall }.
    }
arc-flood-rebuilding = Work has started in { $hood }. { $repaired } of { $homes } damaged homes are fit to live in.
arc-flood-defended = { $repaired } of the { $homes } homes damaged in { $hood } are fit to live in again, and a flood wall has been voted through.
arc-flood-rebuilt = { $repaired } of the { $homes } homes damaged in { $hood } are fit to live in again. They stand at the same height above the water as before.
arc-flood-hollowed = { $weeks } weeks after the flood, { $repaired } of { $homes } damaged homes in { $hood } are fit to live in. Nobody is saying when the rest will be.

headline-arc-flood-struck = Flood in { $hood }: { $homes } homes damaged in { $place }
headline-arc-flood-weeks = { $weeks } weeks on, { $away } still out of their homes in { $hood }
headline-arc-flood-wall = Flood wall for { $hood } voted through
headline-arc-flood-hollowed = { $hood }, { $weeks } weeks on: { $repaired } of { $homes } homes mended

heard-flood-skips = "There's a dumpster outside every door in { $hood }. Carpets, mostly. You forget how much of a house is carpet."

visit-arc-flood-box = Carry boxes for the relief
outcome-arc-flood-box = You sorted donations at { $hall } for an afternoon. { $organiser } gave you the canned food and no speech.
visit-arc-flood-works = Walk the repairs
outcome-arc-flood-works = You walked the streets of { $hood } where the work is going on. The people on the ladders saw who had come to look.

talk-arc-flood-crew = Ask for a repair crew in { $hood }
talk-arc-flood-crew-say = "{ $hood } needs a crew this week. Next quarter is no use to them."
talk-arc-flood-crew-yes = "Fine. I'll move a crew over on Monday. If anyone rings about their potholes, I'm giving them your number."
talk-arc-flood-crew-owe = "I can find you a crew. I'll want something back one day, and I won't have to remind you what for."
talk-arc-flood-crew-no = "Every crew I have is spoken for. Bring me a reason I can show the others, and ask me again."

skip-item-arc-flood-petition = { $organiser } took a petition around { $hood } asking when the repairs start.

legacy-arc-flood-defended = Saw { $hood } rebuilt after the flood, with a wall voted through.
legacy-arc-flood-rebuilt = Saw { $hood } rebuilt after the flood.

## Who pays first (the flood's first decision)
dilemma-flood-money = who pays first
dilemma-flood-money-situation = No repair starts in { $hood } until someone says who pays. The town could put up the money now and argue with the region afterward, or wait for the region to offer. { $organiser } ({ $organiser_role }) has a hall full of people who cannot wait.
dilemma-flood-money-now = Press for the town's money now, and send the region the bill
dilemma-flood-money-now-after = You pressed for the town's money, and the first crews went into { $hood }. { $organiser } told the hall who had asked.
dilemma-flood-money-worst = Pay for the worst streets now, and hold the rest back
dilemma-flood-money-worst-after = You got money for the worst streets of { $hood } and held the rest back. { $organiser } asked which streets counted as the rest.
dilemma-flood-money-wait = Wait for the region: nothing starts until it answers
dilemma-flood-money-wait-after = You waited for the region. Nothing started in { $hood }, and { $organiser } stopped calling you.
scene-flood-hall-organiser = "People came through that door all night, and I've beds for half of them. Tell me who pays for the houses, and when."

## The meeting at the hall (the flood's turn): the scene is `exchange-flood-*`
## in exchange.ftl; the date is given to the organizer in person.
talk-arc-flood-date = Give a date for the repairs, and put your name to it
talk-arc-flood-date-say = "Tell them every home in { $hood } will have its repairs started by the date I give you. Hold me to it."
talk-arc-flood-date-known = "You carried boxes at this hall in the first weeks, so they'll hear it from you. Miss it, and they'll hear that too."
talk-arc-flood-date-yes = "I'll read it out, and I'll read out your name with it. They've had 'soon' from everyone else."

## A second roof (the flood's ask)
ask-flood-shelter = A second roof
ask-flood-shelter-detail = { $asker } ({ $asker_role }) is running the relief, and the hall is full. The town has buildings standing empty tonight, and { $official } ({ $official_role }) holds the keys.
ask-flood-shelter-need = Get { $official } to open a second building
ask-flood-shelter-kept = A second building opened the same night, and { $asker } stopped turning people away.
ask-flood-shelter-broken = No second building opened. { $asker } put the overflow in the corridor, and told them why.
ask-choice-flood-shelter = Ask { $official } to open a second building
ask-say-flood-shelter = "{ $asker } has people sleeping in the corridor. Open something with a roof tonight."
talk-ask-flood-shelter-yes = "Tonight? Fine. I'll have a caretaker there by six. Tell { $asker } to send them in order."
talk-ask-flood-shelter-no = "I'm not opening a building on your say-so. Have { $asker } put it in writing."

## The rival (arc.rival): the standing arc of a campaign. Arguments: `$rival`;
## `$chair` (who chairs the debate), `$backer`, `$ally`, `$paper` and `$ward`
## are optional (`$chair_cast`, ...).
arc-rival = the rival
arc-rival-shadow = The campaign is open, and { $rival } turns up wherever you go.
arc-rival-offer = { $rival } has made you an offer.
arc-rival-pact = The pact with { $rival } is holding.
arc-rival-lead-up = { $rival } has called you out to a public debate at { $hall } before the vote.
arc-rival-showdown = { $held ->
        [won] You had the better of the debate with { $rival } at { $hall }. The vote is next.
        [split] The debate with { $rival } at { $hall } went both ways. The vote is next.
        [lost] { $rival } had the better of the debate at { $hall }. The vote is next.
        [absent] The debate at { $hall } was held without you, and { $rival } had the hall to themselves. The vote is next.
        [passed] The day of the debate with { $rival } went by, and it was not held. The vote is next.
       *[no] The debate with { $rival } at { $hall } must be held before { $clock_month } { $clock_day }: go any day until then. { $chair_cast ->
            [yes] { $chair }, from the paper, is in the chair and puts the last question.
           *[no] Nobody is in the chair, so { $rival } puts every question.
        }
    }
headline-arc-rival-statement = { $rival } opens a campaign in { $place }
headline-arc-rival-challenge = { $rival } calls for a public debate at { $hall }
skip-item-arc-rival-dare = { $rival } told the paper you would not dare face the hall.
talk-arc-rival-who = Ask { $ally } who is behind { $rival }
talk-arc-rival-who-say = "Who is backing { $rival }? I would rather know now."
talk-arc-rival-who-yes = "The usual names, and one or two who'd rather you didn't know. Sit down and I'll go through them."
talk-arc-rival-who-no = "I keep out of that. Ask someone who owes you less."
talk-arc-rival-meet = Introduce yourself to { $rival }
talk-arc-rival-meet-say = "I thought we should meet before our flyers do it for us."
talk-arc-rival-meet-yes = "Decent of you. Most people send a letter from a lawyer. Sit down, and I'll tell you why I'm doing this."
talk-arc-rival-meet-cool = "Very proper. Fine: I'm in this to win, and now you can say you heard it from me."
talk-arc-rival-meet-no = "I know who you are. That's why I'm standing."
talk-arc-rival-clean = Ask { $rival } to keep it clean
talk-arc-rival-clean-say = "We can argue about the job all night. Nothing about anybody's private life. Agreed?"
talk-arc-rival-clean-yes = "Agreed. I'd rather beat you on the work, anyway. It'll last longer."
talk-arc-rival-clean-no = "If there's something you'd rather I didn't bring up, thank you. I'll go and look for it."
visit-arc-rival-walk = Walk the streets with someone who lives there
outcome-arc-rival-walk = You walked { $ward } with someone who has lived there for years. You heard what people there are worried about, in their own words.
talk-arc-rival-backer-owe = "I'll say it. One day I'll ask you for something, and you'll remember tonight."
arc-rival-won = You won the race you fought against { $rival }.
arc-rival-lost = You lost the race you fought against { $rival }.
arc-rival-cooled = The rivalry with { $rival } has cooled.

## The favor (arc.favour_debt). Arguments: `$creditor`, `$colleague`, `$other`
## (both optional: `$colleague_cast`, `$other_cast`); while their bill is up,
## `$law` (it) and `$bind` (`seat`, `party` or `promise`: what a yes would
## cost); `$clock_day` and `$clock_month` (their day).
arc-favour = the favor
arc-favour-debt = You owe { $creditor } a favor.
arc-favour-reminder = { $creditor } has reminded you, pleasantly, of what you owe. { $colleague_cast ->
        [yes] { $colleague }, of your own party, may know what they are after.
       *[no] Nobody has said what they are after.
    }
arc-favour-called-in = { $creditor } wants your vote for { $law } by { $clock_month } { $clock_day }, and it would cost you. { $bind ->
        [seat] Your own streets are against it.
        [party] Your party is against it.
       *[promise] It breaks a promise you made.
    } { $colleague_cast ->
        [yes] { $colleague }, of your own party, could give them a vote in your place.
       *[no] Nobody else in your party has a vote to give them.
    }
arc-favour-repaid = You paid { $creditor } back.
arc-favour-deferred = { $creditor } has agreed to wait for another vote. The debt stands.
arc-favour-burned = { $creditor } called the favor in and did not get paid.
arc-favour-settled = { $creditor } has stopped mentioning the favor.
skip-item-arc-favour-bring = { $creditor } is asking members to bring a measure of theirs to the vote, and reminding people what you owe them.

talk-arc-favour-want = Ask what they will want for the favor
talk-arc-favour-want-say = "I know I owe you. What will you want for it?"
talk-arc-favour-want-yes = "A vote, when it matters to me. I'll tell you which. You'll know it when it comes up."
talk-arc-favour-want-no = "You'll find out when I ask. That's how it works."
talk-arc-favour-after = Ask { $colleague } what { $creditor } is after
talk-arc-favour-after-say = "I owe { $creditor } one. What are they after, do you think?"
talk-arc-favour-after-yes = "A bill of their own, and the votes for it. When it comes up, they'll be counting yours."
talk-arc-favour-after-no = "Ask them. I don't speak for other people's debts."
talk-arc-favour-cover = Ask { $colleague } to give { $creditor } their vote in your place
talk-arc-favour-cover-say = "{ $creditor } needs one more vote, and mine would cost me. Would you give them yours?"
talk-arc-favour-cover-yes = "I'll vote with { $creditor }. Then it's me you owe, and I'll want it back."
talk-arc-favour-cover-no = "Your debt, your vote. I'm not getting into it."
talk-arc-favour-time = Ask them to wait for another vote
talk-arc-favour-time-say = "Not this one. Give me the next bill of yours, and I'll be there for it."
talk-arc-favour-time-yes = "The next one, then. I won't ask twice."
talk-arc-favour-time-no = "I need this one. The next one isn't the one I asked for."
talk-arc-favour-cost = Tell them what the vote would cost you
talk-arc-favour-cost-say = "I owe you, and I'm not disputing it. But a yes on this would cost me, and you know why."
talk-arc-favour-cost-cold = "Everything costs something. You took the favor when it suited you."
talk-arc-favour-cost-yes = "I know what it costs you. That's what makes it a favor."

## Their price, in another coin (the favor's ask).
ask-favour-statement = A word in public
ask-favour-statement-detail = { $asker } ({ $asker_role }) would take a word from you in public for { $bill } in place of your vote, and call the debt square.
ask-favour-statement-need = Say in public that you support { $bill }
ask-favour-statement-kept = You spoke up for { $bill }, and { $asker } called the debt square.
ask-favour-statement-broken = You said you would speak up for { $bill }, and you did not. { $asker } noticed.

## The plant (arc.plant_closure). Arguments: `$plant` (its name, as a noun
## with its article, never opening a sentence), `$jobs` (its jobs now; once
## closed, those that went), `$steward`, `$owner`, `$hood` (its district),
## `$hall`, `$site` (its district's name); under notice `$closes_day`,
## `$closes_month`, `$closes_year` (the date).
arc-plant = the plant
arc-plant-short-time = Short weeks at { $plant } since { $month } { $year }, and nobody has said for how long.
arc-plant-notice = A closure notice is up at { $plant }: it shuts on { $closes_month } { $closes_day }, { $closes_year } unless orders come back.
arc-plant-hall = { $held ->
        [won] The members of { $plant } came around to you at { $hall }.
        [split] The members of { $plant } could not agree about you at { $hall }.
        [lost] The members of { $plant } turned against you at { $hall }.
        [absent] The members of { $plant } met at { $hall } without you, and { $steward } told them you were asked.
        [passed] The day of the members' meeting at { $hall } went by.
       *[no] { $steward } has called the members of { $plant } to { $hall }.
    } The notice runs out on { $closes_month } { $closes_day }.
arc-plant-works = { $held ->
        [won] You and { $owner } struck a deal, and it has gone to head office. The notice at { $plant } runs out on { $closes_month } { $closes_day }.
        [split] You and { $owner } sat down and settled nothing. The notice at { $plant } runs out on { $closes_month } { $closes_day }.
        [lost] You and { $owner } sat down and left without a deal. The notice at { $plant } runs out on { $closes_month } { $closes_day }.
        [absent] { $owner } waited at { $plant } and you did not come. The notice runs out on { $closes_month } { $closes_day }.
        [passed] The day of the talks with { $owner } went by. The notice at { $plant } runs out on { $closes_month } { $closes_day }.
       *[no] { $owner } will sit down at { $plant } before the notice runs out on { $closes_month } { $closes_day }. Head office wants the gap closed.
    }
arc-plant-eve = The last weeks of the notice at { $plant }. It shuts on { $closes_month } { $closes_day } unless orders come back.
arc-plant-reprieved = The notice at { $plant } has been lifted. { $jobs } jobs stay, on short weeks for now.
arc-plant-scare = Full weeks are back at { $plant }. The short time ended before any notice went up.
arc-plant-answered = The gates of { $plant } have shut, and { $jobs } jobs went with them. Help for those laid off was in place first.
arc-plant-closed = The gates of { $plant } have shut, and { $jobs } jobs went with them.

headline-arc-plant-notice = Closure notice at { $plant }: { $jobs } jobs at risk
headline-arc-plant-reprieved = Closure notice lifted at { $plant }
headline-arc-plant-closed = Gates shut at { $plant }: { $jobs } jobs go in { $place }

heard-plant-hours = "Short weeks at the plant again, and nobody upstairs will say for how long."

visit-arc-plant-tour = Ask to be shown around the plant
outcome-arc-plant-tour = { $owner } showed you around { $plant }. Part of the floor stood idle, and the order board had gaps in it.
visit-arc-plant-gate = Stand at the gate when the shifts change
outcome-arc-plant-gate = You stood at the gate of { $plant } as the shifts changed. { $steward } saw you there, and so did the people going in.

talk-arc-plant-need = Ask what would keep the plant open
talk-arc-plant-need-say = "What would it take to keep { $plant } open?"
talk-arc-plant-need-yes = "Off the record? Orders. Failing that, costs. Short weeks from the floor and something from around here would buy months."
talk-arc-plant-need-no = "I can't go through the numbers with you. Not yet."
talk-arc-plant-short = Ask them to put short weeks to the members
talk-arc-plant-short-say = "Would the members take short weeks, if it kept the gates open?"
talk-arc-plant-short-yes = "Four days, I can put to them. A pay cut, I can't. I think they'll take it."
talk-arc-plant-short-no = "We've not seen you at the gate. I don't carry that to the members for someone I don't know."
talk-arc-plant-case = Ask them to make the case for keeping the plant
talk-arc-plant-case-say = "If the floor takes short weeks, and there's help from around here, will you make the case for keeping { $plant }?"
talk-arc-plant-case-yes = "With that in writing, I can buy you months. I can't promise more than months."
talk-arc-plant-case-no = "Make the case with what? Bring me something I can put on paper."

skip-item-arc-plant-ballot = { $steward } balloted the members at { $plant }. They stopped the line for a week.

legacy-arc-plant-reprieved = Kept { $plant } open when it was under notice.
legacy-arc-plant-answered = Saw { $plant } close, with help in place for those laid off.

## The budget round (arc.budget_round): the standing arc of a session.
## Arguments: `$proposer` (whoever proposes the budget), `$member` (a colleague
## with a vote on it), `$hall`, `$hood`; `$books` (`short`, `over` or `level`) and
## `$gap` (last year's balance, in percent of revenue); `$backers` of `$members`
## (the others with a vote who would back the player); `$clock_day` and
## `$clock_month` (the day of the vote).
arc-budget = the budget round
arc-budget-estimates = { $books ->
        [short] { $place } spent { $gap } percent more than it took last year. The vote on next year's budget is on { $clock_month } { $clock_day }.
        [over] { $place } took { $gap } percent more than it spent last year. The vote on next year's budget is on { $clock_month } { $clock_day }.
       *[level] { $place } closed last year level. The vote on next year's budget is on { $clock_month } { $clock_day }.
    }
arc-budget-line = The budget vote is on { $clock_month } { $clock_day }. { $backers } of the { $members } others with a vote would back a change you moved.
arc-budget-turn-hole = { $books ->
        [short] { $place } closed last year { $gap } percent short. The vote on { $clock_month } { $clock_day } closes the gap with cuts or with the property tax.
       *[level] { $place } closed last year a little short. The vote on { $clock_month } { $clock_day } closes the gap with cuts or with the property tax.
    }
arc-budget-turn-surplus = { $books ->
        [over] { $place } closed last year { $gap } percent over. The vote on { $clock_month } { $clock_day } decides where the money goes.
       *[level] { $place } closed last year with a little to spare. The vote on { $clock_month } { $clock_day } decides where it goes.
    }
arc-budget-turn-deal = No party in { $place } has a vote to spare on the budget. The vote is on { $clock_month } { $clock_day }.
arc-budget-turn-line = { $member } has filed an amendment: more for { $hood }, out of the reserve. The vote is on { $clock_month } { $clock_day }.
arc-budget-carried = The budget for { $place } passed with your change in it. { $backers } of the { $members } others with a vote backed it.
arc-budget-defeated = Your change to the budget fell: { $backers } of the { $members } others with a vote backed it. The budget passed without it.
arc-budget-passed = The budget for { $place } passed as { $proposer } wrote it.
arc-budget-late = No budget passed in { $place }. The new year's spending is held a fiftieth under the estimates.

headline-arc-budget-estimates = { $place } sets budget vote for { $clock_month } { $clock_day }
headline-arc-budget-carried = { $place } budget passes with a late change
headline-arc-budget-passed = { $place } passes its budget unchanged
headline-arc-budget-late = No budget for { $place }: vote finds no majority

visit-arc-budget-papers = Read the estimates
outcome-arc-budget-papers = You read the estimates at { $hall }, line by line. Now you can say which page a number is on.

talk-arc-budget-room = Ask where the estimates leave room
talk-arc-budget-room-say = "If someone moved a change, where is there room for it?"
talk-arc-budget-room-yes = "One place, and it isn't large. Ask for one thing and I can live with it. Ask for three and I'll fight all of them."
talk-arc-budget-room-no = "The estimates are on the table at { $hall }. Read them first, then ask me again."

skip-item-arc-budget-names = { $member } went around the others with a vote, counting heads on the budget.

legacy-arc-budget-carried = Carried a change to the budget of { $place }.

dilemma-budget-line = where you stand on the estimates
dilemma-budget-line-situation = { $proposer } ({ $proposer_role }) wants the estimates through as they stand. { $member } ({ $member_role }) is asking who will speak for a change before the vote. { $hood } is where you have fewest friends.
dilemma-budget-line-press = Press for more in { $hood }, on the record
dilemma-budget-line-press-after = You asked for more in { $hood } with the minutes running. { $proposer } wrote it down and said nothing.
dilemma-budget-line-fall-in = Tell { $proposer } the estimates have your vote
dilemma-budget-line-fall-in-after = You told { $proposer } the estimates had your vote. { $hood } was not mentioned.
dilemma-budget-line-wait = Say nothing until the vote
dilemma-budget-line-wait-after = You kept your counsel. { $member } put you down as undecided.
scene-budget-line-member = "Everyone in that room wants one more thing in the estimates. I'm asking which of them will say so out loud. Will you?"

dilemma-budget-hole = the hole in the books
dilemma-budget-hole-situation = { $town } spent more than it took last year, and the budget has to close the gap. { $proposer } ({ $proposer_role }) wants it done with cuts. { $member } ({ $member_role }) would sooner raise the money from householders.
dilemma-budget-hole-tax = Draft a property tax increase to close it
dilemma-budget-hole-tax-after = You drafted a property tax increase. { $member } was glad of it, and { $proposer } asked who would explain it on the doorstep.
dilemma-budget-hole-cuts = Move the cuts yourself: three percent off every line
dilemma-budget-hole-cuts-after = You moved three percent off every line. { $proposer } thanked you for saying it first. { $member } did not.
dilemma-budget-hole-leave = Leave it to { $proposer }
dilemma-budget-hole-leave-after = You left the gap to { $proposer }. The budget went to the vote as written.
scene-budget-hole-proposer = "We spent more than came in. I can take it off every line or I can raise the property tax, and I know which one passes. I need your vote for it."

dilemma-budget-surplus = the money left over
dilemma-budget-surplus-situation = { $town } took more than it spent last year. { $proposer } ({ $proposer_role }) wants it kept in reserve. { $member } ({ $member_role }) has a list of what it could pay for, and { $hood } is on it.
dilemma-budget-surplus-spend = Move that it is spent: three percent more on every line
dilemma-budget-surplus-spend-after = You moved that the money be spent. { $member } read out the list, and { $proposer } asked what happens in a bad year.
dilemma-budget-surplus-relief = Draft a property tax cut instead
dilemma-budget-surplus-relief-after = You drafted a property tax cut. Homeowners will see it on a bill. { $member } crossed { $hood } off the list.
dilemma-budget-surplus-bank = Leave it in reserve
dilemma-budget-surplus-bank-after = You left the money where it was. { $proposer } was content, and { $member } kept the list.
scene-budget-surplus-member = "There's money left over, and { $proposer } wants to sit on it. I've got a list. Help me move it before the vote."

dilemma-budget-deal = the votes for the budget
dilemma-budget-deal-situation = No party has a vote to spare on the budget. { $member } ({ $member_role }) can bring votes across, and wants someone to sit down first. { $proposer } ({ $proposer_role }) wants it passed before the year turns.
dilemma-budget-deal-broker = Sit down with { $member } and find the votes
dilemma-budget-deal-broker-after = You spent an afternoon with { $member } going through the budget a page at a time. Your own party asked what you had given away.
dilemma-budget-deal-whip = Hold your party's line: let them come to you
dilemma-budget-deal-whip-after = You held the line. Your party counted you in, and { $member } stopped returning your calls.
dilemma-budget-deal-wait = Keep out of the count
dilemma-budget-deal-wait-after = You kept out of it. { $proposer } noticed who was missing from the count.
scene-budget-deal-member = "You can't lose a single vote, and nor can we. I can bring mine across, but not for nothing. Sit down with me before the vote."

dilemma-budget-row = the amendment
dilemma-budget-row-situation = { $member } ({ $member_role }) has filed an amendment: more for { $hood }, taken from the reserve. { $proposer } ({ $proposer_role }) says the reserve is for a bad year. Both have asked how you will vote.
dilemma-budget-row-member = Vote for the amendment, and say why
dilemma-budget-row-member-after = You voted for the amendment and said why. { $member } shook your hand. { $proposer } did not look up.
dilemma-budget-row-proposer = Vote it down: the reserve stays where it is
dilemma-budget-row-proposer-after = You voted the amendment down. { $proposer } thanked you, and { $member } told { $hood } how you voted.
dilemma-budget-row-abstain = Abstain
dilemma-budget-row-abstain-after = You abstained. { $member } and { $proposer } each counted you as lost.
scene-budget-row-member = "It's one line: more for { $hood }, out of the reserve. I need to know tonight whether you're with it."

ask-budget-second = A word before the vote
ask-budget-second-detail = { $asker } ({ $asker_role }) wants a change to the estimates and cannot get a hearing. They want you to put it to { $proposer } ({ $proposer_role }) before the vote.
ask-budget-second-need = Put { $asker }'s change to { $proposer }
ask-budget-second-kept = You put the change to { $proposer }, and { $asker } got a hearing.
ask-budget-second-broken = The vote came and you had not raised it. { $asker } found out from the agenda.
ask-choice-budget-second = Put { $asker }'s change to the estimates
ask-say-budget-second = "{ $asker } has a change to the estimates. Hear it before the vote, not after."
talk-ask-budget-second-yes = "Send { $asker } in on Thursday. I'll listen. I'm not promising to like it."
talk-ask-budget-second-no = "I've heard from { $asker } already, at length. Not again before the vote."

## The zoning fight (arc.zoning): a builder's plans in a neighborhood whose
## rules will not let them build that high. The meeting is `exchange-zoning-*`.
## Cast: `$hood`, `$developer`, `$organiser`, `$neighbour`, `$hall`, `$member`
## (optional: a member of the body that makes the rules, by `$member_role`).
arc-zoning = the plans for { $hood }
arc-zoning-plans = Since { $month } { $day }, { $developer } has had plans for new homes in { $hood }. The rules there say two stories, and the drawings say more.
arc-zoning-split = { $hood } has split over the plans. { $organiser } wants the homes built; { $neighbour } wants the street left as it is.
arc-zoning-meeting = { $held ->
        [won] The meeting at { $hall } about the plans for { $hood } came around to you. It goes to the members next.
        [split] The meeting at { $hall } about the plans for { $hood } could not agree. It goes to the members next.
        [lost] The meeting at { $hall } about the plans for { $hood } went against you. It goes to the members next.
        [absent] The meeting at { $hall } about the plans for { $hood } was held without you, and { $neighbour } said so from the front. It goes to the members next.
        [passed] The day of the meeting about the plans for { $hood } went by. It goes to the members next.
       *[no] { $neighbour } has called a meeting at { $hall } about the plans for { $hood }, and the hall will be full.
    }
arc-zoning-chamber = { $weeks } weeks on, the plans for { $hood } wait on the rules. Only a bill changes them. { $member_cast ->
        [yes] { $member }, of another party, knows how their side would vote on one.
       *[no] Nobody has counted the votes for one.
    }
arc-zoning-upzoned = The rules in { $hood } were loosened, and { $developer } can build. Some of the street is glad.
arc-zoning-public-homes = Homes are going up in { $place } on public money. { $developer } has not said what happens to the plans for { $hood }.
arc-zoning-voted-down = The bill to loosen the rules was voted down. { $developer } has the land in { $hood } and nothing to build on it.
arc-zoning-kept = Nothing was put forward, and { $hood } stays as it is. { $neighbour } says the street was listened to; { $organiser } says the rents will answer for it.
arc-zoning-shelved = Nobody put the rules forward. { $developer } has sold the land in { $hood }, and nothing has been built.

headline-arc-zoning-plans = Plans for new homes in { $hood } go beyond the rules
headline-arc-zoning-upzoned = Rules loosened: new homes can go up in { $hood }
headline-arc-zoning-public-homes = Public homes to go up as the { $hood } plans stall
headline-arc-zoning-voted-down = Members turn down the bill behind the { $hood } homes
headline-arc-zoning-kept = { $hood } plans go no further
headline-arc-zoning-shelved = Land in { $hood } sold on, and the plans with it

heard-zoning-plans = "Seen the drawings for { $hood }? Four floors where the yard is. Half of us have waited years for an apartment we can afford; the rest count parking spaces."

visit-arc-zoning-site = Walk the site with the neighbors
outcome-arc-zoning-site = You walked the site in { $hood } with whoever came out. Half of them showed you where the light would go, and the other half asked when they could put their names down.

talk-arc-zoning-drawings = Ask to see the drawings for { $hood }
talk-arc-zoning-drawings-say = "People in { $hood } are talking about ten floors. Show me what you actually want to build."
talk-arc-zoning-drawings-yes = "Four floors, set back from the road, with a share for local people. Take a copy. I'd rather they argued with the drawings than the rumor."
talk-arc-zoning-drawings-no = "I'll show them to whoever is voting on the rules. Until then they stay in my office."

talk-arc-zoning-objections = Hear what the street fears
talk-arc-zoning-objections-say = "Tell me what worries you about the plans. All of it."
talk-arc-zoning-objections-known = "You walked it, so you saw. Four floors, and the backyards go dark by three. Forty years I've lived here. Nobody asked us before they drew it."
talk-arc-zoning-objections-yes = "The light, the parking, and a builder who'll be gone when the cracks show. I've lived here forty years, and nobody asked us before they drew it."

talk-arc-zoning-speak = Ask { $organiser } to speak at the meeting
talk-arc-zoning-speak-say = "There'll be a meeting about the plans. Would you stand up and say why the homes matter?"
talk-arc-zoning-speak-yes = "I'll speak. I've got a list of families in { $hood } paying half of what they earn in rent. They can hear it from me."
talk-arc-zoning-speak-no = "I'll be there, but I won't stand up for you. I don't know yet whose side you're on."

talk-arc-zoning-count = Ask { $member } how they will vote on the rules
talk-arc-zoning-count-say = "If a bill to loosen the rules in { $hood } comes to a vote, where will you be?"
talk-arc-zoning-count-yes = "Bring me the bill and the numbers on rents, and I'll read both. I'm not against homes. I'm against being rushed."
talk-arc-zoning-count-no = "My side will vote it down, and I'll be with them. Count me out before you count anyone else."

skip-item-arc-zoning-petition = { $neighbour } took a petition around { $hood } against the plans. Most doors signed.

legacy-arc-zoning-upzoned = Changed the rules so new homes could go up in { $hood }.
legacy-arc-zoning-public-homes = Saw public homes built when the { $hood } plans stalled.
legacy-arc-zoning-kept = Spoke for { $hood } as it was when a builder wanted more.

## The homes (the zoning fight's ask, from the organizer)
ask-zoning-homes = A bill for the homes
ask-zoning-homes-detail = { $asker } ({ $asker_role }) says talk will not build a single apartment. The rules have to change, and they want the bill that changes them put forward by you.
ask-zoning-homes-need = Put forward a bill that loosens the rules or builds homes
ask-zoning-homes-kept = Your bill is down for a vote, and { $asker } has told everyone on the waiting list.
ask-zoning-homes-broken = No bill came. { $asker } told the waiting list who had been asked.

## The street (the zoning fight's ask, from the neighbor)
ask-zoning-street = A word for the street
ask-zoning-street-detail = { $asker } ({ $asker_role }) wants you to say in public that the street will be heard before anything is built.
ask-zoning-street-need = Say in public where you stand on homes
ask-zoning-street-kept = You said it in public. { $asker } cut it out of the paper and pinned it up in the store window.
ask-zoning-street-broken = You said nothing in public. { $asker } took that as an answer.

## The draft's front pages (`pitch-*`, DEC-101 §3; tasks A8 and the front
## pages): each opening is its town's paper on the day play would begin. The
## line is the headline (short, present tense, no full stop) and
## `-standfirst` the paragraph under it, both built from facts on that day.
## The seat the player would hold is shown at the foot, not in them.
pitch-flood = Water through { $hood }: { $homes } homes damaged
pitch-flood-standfirst = The water came up on { $month } { $day }, and { $away } people are sleeping away from home. No repairs start until someone says who pays; { $organiser } wants them started now.
pitch-flood-picture = A street in { $hood }
pitch-plant = Closure notice at { $plant }: { $jobs } jobs at stake
pitch-plant-standfirst = The plant shuts on { $closes_month } { $closes_day } unless orders come back. { $steward } wants the jobs saved; { $owner }, who runs it, says it needs orders or help with its costs.
pitch-plant-picture = The gates of { $plant }
pitch-budget = Next year's budget goes to the vote in { $place }
pitch-budget-standfirst = { $books ->
        [short] { $place } spent { $gap }% more than it took last year.
        [over] { $place } took { $gap }% more than it spent last year.
       *[level] { $place } spent about what it took last year.
    } { $proposer } wants next year's budget passed as written; { $member } is counting votes to change it.
pitch-budget-picture = Outside the town hall, { $place }
pitch-favour = { $creditor } has not forgotten the favor
pitch-favour-standfirst = You owe { $creditor } one, and sooner or later it will be asked for as a vote.
## The challenger's page (arc.rival's frame, DEC-101 amended): the player
## holds no seat and stands for one. Beside the run's arguments, the race's:
## `$race_month` `$race_day` (Election Day), `$holder_stands` (`yes`, `no`:
## the seat's member runs again) and `$margin` (the points they won it by,
## rounded: 0 is under half a point; the draft picks a close seat), and
## `$poll` (`ahead`, `behind`, `close`, `none`) with `$lead`, in points: how
## the race stands now, which last time's margin does not tell.
pitch-rival = { $holder_stands ->
        [yes] Election in { $place }: you take on { $rival }
       *[no] Election in { $place }: an open seat, and { $rival } wants it
    }
pitch-rival-standfirst = You hold no seat yet. { $holder_stands ->
        [yes] { $rival } won the district { $margin ->
            [0] by a handful of votes
            [one] by one point
           *[other] by { $margin } points
        } last time and is running again.
       *[no] Its member is standing down, and { $rival } is running for it.
    }{ $poll ->
        [ahead] {" "}The first poll has you { $lead } points ahead.
        [behind] {" "}The first poll has you { $lead } points behind.
        [close] {" "}The first poll calls it too close to call.
       *[none] {""}
    } { $rival } will turn up wherever you go, and on { $race_month } { $race_day } the voters decide.
pitch-rival-picture = Outside the town hall, { $place }
pitch-zoning = { $developer } plans to build higher in { $hood }
pitch-zoning-standfirst = Housing costs are { $place }'s biggest worry, but the rules in { $hood } allow two stories. { $organiser } wants the new homes built; { $neighbour } wants the street left as it is.
pitch-zoning-picture = A street in { $hood }

## The beloved institution (arc.institution): a hall or a park the town pays
## for goes on the cuts list when its budget is under stress. `$member` and
## `$proposer` are optional (`$member_cast`, `$proposer_cast`).
arc-institution = the cuts at the hall in { $site }
arc-institution-list = The cuts list for next year has the hall in { $site } on it. The sum is small; the regulars have noticed. { $proposer_cast ->
        [yes] { $proposer }, who draws up the budget, put it there.
       *[no] It is there to make the budget add up.
    }
arc-institution-vote = The cuts go to the vote, the hall in { $site } with them. { $regular } wants to know where you stand.
arc-institution-rota = The money for the hall in { $site } has stopped; the regulars keep it open on a roster, and it needs names.
arc-institution-restored = The line for the hall in { $site } is back in next year's budget. The doors stay open.
arc-institution-spared = The books recovered, and the hall in { $site } came off the cuts list.
arc-institution-volunteers = The regulars run the hall in { $site } now, on a roster with your name on it.
arc-institution-closed = The doors of the hall in { $site } are shut. The regulars meet somewhere else, when they meet.

headline-arc-institution-list = Cuts list puts the hall in { $site } at risk
headline-arc-institution-restored = Reprieve for the hall in { $site }: the money is back in the budget
headline-arc-institution-volunteers = Volunteers take over the hall in { $site }
headline-arc-institution-closed = Doors shut at the hall in { $site } after the cuts

heard-institution-list = "They want to shut the hall in { $hood } to save less than they spend on one traffic circle. Where are we meant to go on a Tuesday?"

visit-arc-institution-afternoon = Spend an afternoon there
outcome-arc-institution-afternoon = You spent an afternoon at the hall in { $site }. { $regular } showed you who comes, and when, and where they will go instead.
visit-arc-institution-shift = Do a shift on the roster
outcome-arc-institution-shift = You did a shift at the hall in { $site }: the doors at nine, the coffee urn, the chairs stacked at five. { $regular } crossed a gap off the roster.

talk-arc-institution-run = Ask who would keep it going
talk-arc-institution-run-say = "If the money stops, could the people who use it keep it open?"
talk-arc-institution-run-yes = "We would. A roster, a key, the bills paid from a cash box. We'd need names on it, and one of them yours."
talk-arc-institution-run-no = "Come and see what it is first. Then ask me who'll run it."

talk-arc-institution-line = Ask { $member } to put the line back in the budget
talk-arc-institution-line-say = "Put the money for the hall in { $site } back in next year's budget. I'll find the votes with you."
talk-arc-institution-line-yes = "The numbers are there if we move the line. I'll put it, if you second it."
talk-arc-institution-line-no = "I've counted. It won't carry, and I'm not putting a line to be voted down in public."

skip-item-arc-institution-petition = { $regular } got up a petition to keep the hall in { $site } open. It filled in a week.
skip-item-arc-institution-thin = The roster at the hall in { $site } has gaps. { $regular } covered two of them and said so.

legacy-arc-institution-restored = Put the money for the hall in { $site } back in the budget.
legacy-arc-institution-volunteers = Kept the hall in { $site } open on a volunteer roster, with shifts of your own.

scene-institution-vote-regular = "It costs less than a traffic circle and half the street uses it. Vote against the cut, and say so to their faces."

dilemma-institution-vote = the vote on the cuts
dilemma-institution-vote-situation = The cuts go to the vote, and a place people use is on them. { $regular } ({ $regular_role }) wants your vote against, or a word that it won't simply be shut.
dilemma-institution-vote-keep = Vote against the cut, and say why
dilemma-institution-vote-keep-after = You voted against the cut and said why. If enough of the others did, the money is back next year.
dilemma-institution-vote-hand-over = Back the cut, and offer it to the regulars to run
dilemma-institution-vote-hand-over-after = You backed the cut and offered the place to the people who use it. They will want help with the roster.
dilemma-institution-vote-let-go = Let the cut go through without a word
dilemma-institution-vote-let-go-after = You said nothing, and the cut went through. { $regular } noticed.

## The developer (arc.developer): an application for flats on a plot when
## few homes stand empty. The fee is the media domain's `consultancy_fee`.
## `$broker` and `$member` (of another party) are optional (`$broker_cast`,
## `$member_cast`).
arc-developer = the plot in { $hood }
arc-developer-application = { $developer } has applied to build apartments on a plot in { $hood }. Only { $vacancy }% of homes stand empty. { $broker_cast ->
        [yes] { $broker }, who has a hand in most deals in { $place }, has a stake in what goes up there.
       *[no] Nobody else in { $place } has a stake in it.
    }
arc-developer-committee = The application for { $hood } is before the members, and { $tenant } and { $neighbour } both want you there. { $member_cast ->
        [yes] { $member }, of another party, has not said how they will vote.
       *[no] Nobody has counted the votes yet.
    }
arc-developer-vote = { $weeks } weeks on, the apartments in { $hood } wait on the rules. Only a bill changes them. { $member_cast ->
        [yes] { $member }, of another party, knows how their side would vote on one.
       *[no] Nobody has counted the votes for one.
    }
arc-developer-approved = The rules were loosened, and { $developer } can build the apartments in { $hood }.
arc-developer-public-homes = Homes are going up in { $place } on public money. The plot in { $hood } waits.
arc-developer-turned-down = The bill that would have let { $developer } build in { $hood } was voted down.
arc-developer-withdrawn = Nothing was put forward. { $developer } withdrew the application and sold the plot in { $hood }.

headline-arc-developer-application = Apartments planned for a plot in { $hood }
headline-arc-developer-approved = Go-ahead for the apartments in { $hood }
headline-arc-developer-public-homes = Public homes to go up as the { $hood } plot waits
headline-arc-developer-turned-down = Members turn down the bill behind the { $hood } apartments
headline-arc-developer-withdrawn = Builder pulls out of { $hood } and sells the plot

heard-developer-application = "Apartments on the old yard in { $hood }, they say. My daughter's been on the list for two years. My neighbor's counting parking spaces."

visit-arc-developer-plot = Walk the plot
outcome-arc-developer-plot = You walked the plot in { $hood }. Someone had already chalked where the doors would go; someone else had rubbed half of it out.

talk-arc-developer-terms = Ask the builder what it would take
talk-arc-developer-terms-say = "What would it take to build on the plot in { $hood }?"
talk-arc-developer-terms-yes = "Four floors where the rules say two. Give me that and a share of the apartments go at rents a nurse can pay. Without it the numbers don't work."
talk-arc-developer-terms-no = "I'll set out my terms to whoever votes on the rules. Not over a coffee."

talk-arc-developer-fears = Hear what the neighbors fear
talk-arc-developer-fears-say = "Tell me what worries you about the apartments. All of it."
talk-arc-developer-fears-yes = "The light, the parking, and a builder who'll be gone when the cracks show. Nobody asked us before they drew it."

talk-arc-developer-stake = Ask { $broker } where they stand
talk-arc-developer-stake-say = "The plot in { $hood }. Will you stand in the way of it?"
talk-arc-developer-stake-yes = "Not this time. Homes are good for trade, and I'll remember you asked me first."
talk-arc-developer-stake-no = "I have plans of my own for that end of { $place }. We'll see who the members listen to."

talk-arc-developer-count = Ask { $member } how they will vote on the rules
talk-arc-developer-count-say = "If a bill to let the apartments in { $hood } be built comes to a vote, where will you be?"
talk-arc-developer-count-yes = "Bring me the bill and the waiting list, and I'll read both. I'm not against homes."
talk-arc-developer-count-no = "My side will vote it down, and I'll be with them."

skip-item-arc-developer-word = { $broker } let it be known that the plot in { $hood } suits other plans.

legacy-arc-developer-approved = Saw the rules changed so apartments could go up in { $hood }.
legacy-arc-developer-public-homes = Saw public homes built while the plot in { $hood } waited.

scene-developer-fee-developer = "Zoning is a maze, and you know the way through it. Advice is worth paying for."
scene-developer-stand-tenant = "I've been on the list for two years. Tell them which side you're on."

dilemma-developer-fee = the builder's fee
dilemma-developer-fee-situation = { $developer } ({ $developer_role }) wants your support for the apartments and offers a "consultancy fee" for your advice. Cash, no paperwork.
dilemma-developer-fee-decline = Decline it
dilemma-developer-fee-decline-after = You turned the fee down. { $developer } took it badly; your party liked that you kept clean.
dilemma-developer-fee-take = Take the fee
dilemma-developer-fee-take-after = You took { $developer }'s money. You owe them, and a bank somewhere has a record of the transfer.
dilemma-developer-fee-report = Report the offer to the auditors
dilemma-developer-fee-report-after = You reported the offer. Word got around that you cannot be bought; { $developer } took it as an insult.
dilemma-developer-fee-lapse = Say nothing and let it pass
dilemma-developer-fee-lapse-after = You never answered. { $developer } took the silence as a no.

dilemma-developer-stand = the application
dilemma-developer-stand-situation = The application for apartments is before the members. { $tenant } ({ $tenant_role }) has waited two years for a home; { $neighbour } ({ $neighbour_role }) wants the street left as it is.
dilemma-developer-stand-back = Back the apartments, and say who they are for
dilemma-developer-stand-back-after = You backed the apartments. { $tenant } thanked you; { $neighbour } did not.
dilemma-developer-stand-oppose = Oppose the apartments: the street comes first
dilemma-developer-stand-oppose-after = You spoke for the street as it is. { $neighbour } thanked you; { $tenant } went back to the list.
dilemma-developer-stand-abstain = Keep out of it
dilemma-developer-stand-abstain-after = You kept out of it. Both sides noticed.

## The newcomers (arc.newcomers): people move to a town for its work faster
## than it builds homes or finds clinic places. The worry is the wait and
## the rent, never the people (style bible §6). `$clinic`, `$member` and
## `$rival` are optional (`$clinic_cast`, `$member_cast`, `$rival_cast`).
arc-newcomers = the waits in { $place }
arc-newcomers-waits = { $arrivals } people moved to { $place } this year, most for work. { $clinic_cast ->
        [yes] The list at { $clinic } is long
       *[no] The doctors' lists are long
    } and the rents are rising.
arc-newcomers-hall = There is a meeting at the hall about the waits, and { $doctor } wants you to say what will be done.
arc-newcomers-squeeze = { $weeks } weeks on, { $clinic_cast ->
        [yes] the list at { $clinic } is no shorter
       *[no] the doctors' lists are no shorter
    }, and only { $vacancy }% of homes stand empty.
arc-newcomers-housed = A law for homes and care is in force in { $place }. The lists are moving.
arc-newcomers-eased = Homes stand empty in { $place } again, and the rents have stopped climbing.
arc-newcomers-stretched = The waits in { $place } go on: a long list at the clinic, and rents that take half a wage.
arc-newcomers-soured = { $rival_cast ->
        [yes] { $rival }, your rival, made the waits in { $place } a quarrel about who belongs here.
       *[no] The waits in { $place } became a quarrel about who belongs here.
    } The lists are no shorter.

headline-arc-newcomers-waits = Six-week waits at the clinic as { $place } grows
headline-arc-newcomers-housed = New homes and clinic hours for { $place }
headline-arc-newcomers-stretched = No end to the waits in { $place }
headline-arc-newcomers-soured = Row over the waits divides { $place }

heard-newcomers-waits = "Six weeks to be seen at the clinic. Six weeks. And the apartment above us went in a day, at forty more a month."

visit-arc-newcomers-wait = Sit an hour in the waiting room
outcome-arc-newcomers-wait = You sat an hour in the waiting room at { $clinic }. Nobody was seen in that hour who had not been waiting since the morning.
visit-arc-newcomers-streets = Walk the streets and ask about rents
outcome-arc-newcomers-streets = You walked { $hood } and asked about rents. Two households were sharing an apartment meant for one, and the For Rent sign was gone by noon.

talk-arc-newcomers-need = Ask what the clinic needs
talk-arc-newcomers-need-say = "The waiting list. What would it take to bring it down?"
talk-arc-newcomers-need-yes = "Evening hours and a second nurse, and homes nurses can afford to live in. { $place } grew; we didn't."
talk-arc-newcomers-need-no = "Sit in the waiting room for an hour, then ask me."

talk-arc-newcomers-line = Ask { $member } for more for homes in the budget
talk-arc-newcomers-line-say = "{ $place } has grown faster than its homes. Will you back a bigger line for housing next year?"
talk-arc-newcomers-line-yes = "If you can count the votes, I'll put my name to it. People can't work here if they can't live here."
talk-arc-newcomers-line-no = "I've counted. It won't carry this year."

visit-arc-newcomers-surgery = Hold office hours for people on the lists
outcome-arc-newcomers-surgery = You held office hours for people waiting for a home or to be seen. You wrote down every name and every date, and said which you could chase.

skip-item-arc-newcomers-speech = { $rival } made the waiting lists a speech about who belongs in { $place }.

legacy-arc-newcomers-housed = Answered the waits in { $place } with homes and clinic hours.

scene-newcomers-hall-doctor = "I see the list every morning. Don't tell them who to blame. Tell them when it gets shorter."

dilemma-newcomers-hall = the meeting about the waits
dilemma-newcomers-hall-situation = The hall is full of people waiting for a home or to be seen. { $doctor } ({ $doctor_role }) wants you to say what will be done about the lists.
dilemma-newcomers-hall-build = Promise to push for homes and clinic hours, for everyone on the lists
dilemma-newcomers-hall-build-after = You made the case for homes and evening hours. { $doctor } nodded; some of the owners at the back did not.
dilemma-newcomers-hall-patience = Say homes cannot be built fast enough, and ask for patience
dilemma-newcomers-hall-patience-after = You asked for patience. The room gave you some, and kept the rest for later.
dilemma-newcomers-hall-absent = Send apologies
dilemma-newcomers-hall-absent-after = You sent apologies. { $doctor } read them out to the room.

## The homes (the newcomers' ask, from the doctor)
ask-newcomers-homes = A bill for homes
ask-newcomers-homes-detail = { $asker } ({ $asker_role }) says the clinic cannot keep staff who cannot find an apartment. They want a bill for homes put forward by you.
ask-newcomers-homes-need = Put forward a bill that builds homes or loosens the rules
ask-newcomers-homes-kept = Your bill is down for a vote. { $asker } told the waiting room.
ask-newcomers-homes-broken = No bill came. { $asker } stopped asking.

## The draft's front pages for the three (see `pitch-*` above).
pitch-institution = The hall in { $site } on the cuts list
pitch-institution-standfirst = { $place } is short of money and cutting its services, and the hall in { $site } is on the list. { $regular }, one of the people who use it, wants it kept open.
pitch-institution-picture = The hall in { $site }
pitch-developer = Apartments planned for a plot in { $hood }
pitch-developer-standfirst = { $place } is short of homes ({ $vacancy }% stand empty), and { $tenant } is among those waiting for one. { $developer } wants to build apartments in { $hood }; { $neighbour } wants the street left as it is.
pitch-developer-picture = The plot in { $hood }
pitch-newcomers = { $place } grows faster than its homes
pitch-newcomers-standfirst = In the past year { $arrivals } people moved to { $place }, most for work. Only { $vacancy }% of homes stand empty, the doctors cannot keep up, and { $doctor } wants to know what will be done.
pitch-newcomers-picture = A street in { $hood }

## The buyer (arc.buyer): a firm looks at a works that closed, and another
## town of the region has an empty works to offer it. Arguments: `$plant` (the
## works' name, as a noun with its article, never opening a sentence; once a
## works opens there, the new one's), `$jobs` (the jobs that went with it; once
## open, the new works'), `$invest_jobs` (the jobs the investment gathered
## toward it would make), `$steward`, `$manager`, `$ratepayer`, `$hood` (its
## district), `$site` (the district's name), `$rival` (the other town),
## `$opened_jobs` (the jobs a works opened there brought).
arc-buyer = the buyer for { $plant }
arc-buyer-looking = A firm has toured { $plant }, shut with { $jobs } jobs. { $manager } showed them the floor; nobody has said who they are.
arc-buyer-bidding = { $rival } has an empty plant too, and has made the firm an offer. The firm decides by { $clock_month } { $clock_day }.
arc-buyer-signing = The firm has made its choice, and the papers are being drawn up. Nobody in { $hood } has seen them.
arc-buyer-bought = The gates in { $hood } are open again: { $plant } has taken the old plant, with { $jobs } jobs to start.
arc-buyer-elsewhere = The firm chose { $rival }, and { $opened_jobs } jobs went with it. The old plant in { $hood } stays boarded.
arc-buyer-gone = The firm that looked around the old plant in { $hood } has gone, and nobody else has come.

headline-arc-buyer-looking = A buyer looks around the old plant in { $hood }
headline-arc-buyer-bought = Works in { $hood } reopens: { $jobs } jobs
headline-arc-buyer-elsewhere = Firm picks { $rival } over { $place }
headline-arc-buyer-gone = Buyer walks away from the old plant in { $hood }

heard-buyer-looking = "Cars at the old plant again, and men in good coats. If it's a buyer, I hope someone's offered them a reason to stay."

visit-arc-buyer-walk = Walk past the old plant with its manager
outcome-arc-buyer-walk = { $manager } walked you along the fence of { $plant } and pointed out what still works and what the damp has had.

talk-arc-buyer-terms = Ask what the firm wants
talk-arc-buyer-terms-say = "The people who toured { $plant }. What would they need to stay?"
talk-arc-buyer-terms-yes = "Help with the start, in writing. { $rival } is offering the same and more. A grant for local firms would put us in the running."
talk-arc-buyer-terms-no = "They asked me not to talk about it. Come and see the place first."

talk-arc-buyer-cost = Hear the case against paying a firm to come
talk-arc-buyer-cost-say = "If public money goes on the table for this firm, what does that cost you?"
talk-arc-buyer-cost-yes = "My property taxes pay for it, and the next firm will want the same. If they need paying to come, they'll want paying to stay."

talk-arc-buyer-case = Ask the manager to put an offer to the firm
talk-arc-buyer-case-say = "There's a grant for local firms now. Will you put it to them as our offer?"
talk-arc-buyer-case-yes = "With that in writing, I'll call them today. It's their money and their call, but they'll read it."
talk-arc-buyer-case-no = "Put what to them? Until the members vote something through, I have nothing to send."

talk-arc-buyer-papers = Ask how the firm's papers stand
talk-arc-buyer-papers-say = "Has the firm signed? Where?"
talk-arc-buyer-papers-yes = "Their lawyers have the papers. They'll say where when the money moves, and not a day before."

skip-item-arc-buyer-courted = { $manager } says the firm has gone back to { $rival } to talk terms.

legacy-arc-buyer-bought = Saw the old plant in { $hood } open again under a new owner.

scene-buyer-offer-steward = "Everyone on that floor lost their job when it shut. If a grant gets the gates open again, vote for the grant."

dilemma-buyer-offer = what the town offers
dilemma-buyer-offer-situation = A firm wants help to take the old plant, and another town is offering it. { $steward } ({ $steward_role }) wants a grant on the table; { $ratepayer } ({ $ratepayer_role }) says the town cannot pay firms to come.
dilemma-buyer-offer-grant = Back a grant for local firms, tied to the jobs
dilemma-buyer-offer-grant-after = You backed a grant to bring the plant back. { $steward } thanked you; { $ratepayer } asked who pays.
dilemma-buyer-offer-nothing = Say the town will not pay a firm to come
dilemma-buyer-offer-nothing-after = You said the town would not pay. { $ratepayer } agreed in public; { $steward } did not.
dilemma-buyer-offer-lapse = Keep out of it
dilemma-buyer-offer-lapse-after = You said nothing about the plant. Both sides noticed.

## The grant (the buyer's ask, from the steward)
ask-buyer-grant = A grant for the plant
ask-buyer-grant-detail = { $asker } ({ $asker_role }) says the firm will go where it is wanted. They want a grant for local firms put forward by you, before the other town wins it.
ask-buyer-grant-need = Put forward a bill for grants to local firms
ask-buyer-grant-kept = Your bill is down for a vote. { $asker } has told the old floor.
ask-buyer-grant-broken = No bill came. { $asker } told the old floor who had been asked.

pitch-buyer = A buyer looks at the old plant in { $hood }
pitch-buyer-standfirst = The plant shut with the loss of { $jobs } jobs, and { $manager } is showing a firm around. { $steward } wants { $place } to bid for it against { $rival }; { $ratepayer } would rather not pay.
pitch-buyer-picture = The gates of { $plant }

## The water (arc.water): the brook below a works runs a color it should not,
## and the inspection that would prove it stops part of the line. Arguments:
## `$plant` (the works' name, as a noun with its article, never opening a
## sentence), `$jobs` (its jobs), `$doctor`, `$manager`, `$steward` (optional),
## `$hood` (the district below it), `$site` (the district's name).
arc-water = the brook below { $plant }
arc-water-colour = The brook below { $plant } has run a color since { $month }, and { $hood } has noticed. Nobody at the plant has said a word.
arc-water-report = { $doctor } has the clinic's figures for { $hood }. An inspection would prove it, and stop part of the line at { $plant } while it does. { $steward_cast ->
        [yes] { $steward }, the steward on the floor, knows what that would cost the people on the line.
       *[no] Nobody has asked the people on the line what that would cost them.
    }
arc-water-cleaner = The inspectors went into { $plant }. Part of the line stopped while the outfall was fixed, and the brook in { $hood } is clearing.
arc-water-exposed = The clinic's figures for { $hood } are in the paper, and so is what was done about them.
arc-water-muddied = Nothing was proved about the brook in { $hood }, and nothing was done. It still runs a color after rain.

headline-arc-water-colour = The brook below { $plant } changes color
headline-arc-water-cleaner = Inspectors at { $plant }: outfall to be fixed
headline-arc-water-exposed = Clinic figures link coughs in { $hood } to the plant

heard-water-colour = "Brown after rain, and a smell off it in the mornings. The kids aren't let near it now. The plant says it's all within the license."

visit-arc-water-brook = Walk the brook below the plant
outcome-arc-water-brook = You walked the brook below { $plant } with the outfall in sight. The stones are stained a hand's height up the bank.

talk-arc-water-clinic = Ask what the clinic is seeing
talk-arc-water-clinic-say = "Is the clinic seeing anything from { $hood } it didn't see last year?"
talk-arc-water-clinic-yes = "Coughs, and rashes on children who paddle in the brook. Twice what we had. I've written it down, and I'd like someone to act on it."
talk-arc-water-clinic-no = "I'd rather not talk about patients with a politician. Go and look at the brook first."

talk-arc-water-outfall = Ask the manager what the outfall carries
talk-arc-water-outfall-say = "What comes out of the outfall below the plant?"
talk-arc-water-outfall-yes = "Between us? More than it should after rain. Fixing it means stopping part of the line, and that's wages."
talk-arc-water-outfall-no = "Everything we put out is within the license. You're welcome to read it."

talk-arc-water-floor = Ask { $steward } what an inspection would cost the floor
talk-arc-water-floor-say = "If inspectors go in, what does it cost the people on the line?"
talk-arc-water-floor-yes = "Short weeks while they fix it, maybe. Most of us live downstream. We'd rather the weeks than the water."

skip-item-arc-water-paper = { $doctor } took the clinic's figures for { $hood } to the paper.

legacy-arc-water-cleaner = Sent the inspectors into { $plant } when the brook ran a color.

scene-water-inspection-doctor = "These are this year's figures from below the plant, and these are last year's. Read them, then tell me what you'll do."

dilemma-water-inspection = the clinic's figures
dilemma-water-inspection-situation = { $doctor } ({ $doctor_role }) has the clinic's figures from the district below the plant and wants an inspection. { $manager } ({ $manager_role }) says the outfall is within its license, and an inspection would stop the line.
dilemma-water-inspection-inspect = Call in the inspectors
dilemma-water-inspection-inspect-after = You called in the inspectors. { $doctor } thanked you; { $manager } is counting the weeks the line will stand.
dilemma-water-inspection-word = Have a quiet word with the manager first
dilemma-water-inspection-word-after = You asked { $manager } to see to it quietly. { $manager } said they would; { $doctor } has heard that before.
dilemma-water-inspection-bury = Put the figures in a drawer
dilemma-water-inspection-bury-after = The figures went in a drawer. { $manager } is grateful; somewhere there is a copy.
dilemma-water-inspection-lapse = Wait for more data
dilemma-water-inspection-lapse-after = You said you would wait for more data. { $doctor } stopped waiting for you.

pitch-water = The brook in { $hood } runs a color it should not
pitch-water-standfirst = Pollution is one of { $place }'s biggest worries. { $doctor } wants { $plant } inspected; { $manager }, who runs it, says that would stop the line and cost wages.
pitch-water-picture = Outside { $plant }

## The missing money (arc.missing_money): the audit finds the accounts
## short, someone signed for the payments, and nobody knows whether it was
## taken or lost to an error until an inquiry reports. `$journalist` is
## optional (`$journalist_cast`).
arc-missing = the money missing from the accounts
arc-missing-signs = Payments have gone out of the accounts at { $hall } that nobody can match to a bill. { $suspect } signed for them.
arc-missing-find = The audit of the accounts of { $place } has found { $missing_share }% of a year's budget missing, about { $missing } thousand. { $suspect } signed for the payments.
arc-missing-answer = Everyone in { $place } wants to know where { $missing } thousand went. { $suspect } says they signed in good faith. Nobody can say yet whether it was taken.
arc-missing-inquiry = An inquiry is going through every payment { $suspect } signed for. It reports in weeks.
arc-missing-quiet = Nobody is asking about the money missing from the accounts of { $place } any more. The papers are in a drawer at { $hall }.
arc-missing-named = The inquiry named { $suspect }: the money missing from the accounts of { $place } was taken. The file goes to the prosecutors, and part of the money is coming back.
arc-missing-owned = The inquiry found an error, not a thief: payments booked twice and never checked. { $suspect } is cleared, and the checks are being changed.
arc-missing-leaked = The money missing from the accounts of { $place } was taken, and the paper has printed it, with the questions nobody asked when it was found.
arc-missing-blamed = The money missing from the accounts of { $place } is still the talk of { $hood }, and people want to know why you said what you did, or why you said nothing.
arc-missing-buried = Nobody asks now where the money missing from the accounts of { $place } went. The papers stay in a drawer at { $hall }.

headline-arc-missing-find = Audit finds { $place }'s accounts short
headline-arc-missing-inquiry = Inquiry into the money missing in { $place }
headline-arc-missing-named = Inquiry names { $suspect } over the missing money
headline-arc-missing-owned = Missing money was an error, inquiry finds
headline-arc-missing-leaked = The money missing in { $place } was taken, and it was kept quiet
headline-arc-missing-blamed = Who answers for the money missing in { $place }?

heard-missing-signs = "Somebody at the hall has been asking about a payment nobody can find the bill for. Probably nothing. Probably."
heard-missing-find = "All that money gone, and the one who signed for it is still in the job. Either somebody took it or nobody was checking. I don't know which is worse."

visit-arc-missing-payments = Look over the year's payments
outcome-arc-missing-payments = You went through the year's payments at { $hall }. Several in { $suspect }'s name match no bill you can find.

visit-arc-missing-audit = Read the audit
outcome-arc-missing-audit = You read the audit at { $hall }: { $missing_share }% of a year's budget gone, every payment signed by { $suspect }, and no bill behind any of them.

visit-arc-missing-questions = Take questions about the money in public
outcome-arc-missing-questions = You stood up at { $hall } and took every question about the missing money. You could not say where it went; you said what would be done to find out.

talk-arc-missing-shows = Ask what the audit shows
talk-arc-missing-shows-say = "What does the audit actually show?"
talk-arc-missing-shows-yes = "Payments with no bill behind them, all signed by { $suspect }. Taken or lost, I can't tell from the books. An inquiry could."
talk-arc-missing-shows-no = "Read it at { $hall } first, then ask me."

talk-arc-missing-side = Ask { $suspect } where the money went
talk-arc-missing-side-say = "Your name is on those payments. Where did the money go?"
talk-arc-missing-side-yes = "I signed what was put in front of me, as I always have. Ask an inquiry, not the paper."

talk-arc-missing-repay = Propose making the money good from next year's office costs
talk-arc-missing-repay-say = "Whatever happened, the money has to come back. Will the members vote to take it from next year's office costs?"
talk-arc-missing-repay-yes = "They'll vote for it. The hole closes. Nobody will ask how it opened, which some of them will like."
talk-arc-missing-repay-no = "Most of them won't vote to pay for a hole nobody has explained."

talk-arc-missing-stands = Ask how the inquiry stands
talk-arc-missing-stands-say = "How far has the inquiry got?"
talk-arc-missing-stands-yes = "It's going payment by payment. Weeks, not months. Nobody will like what it finds, either way."

talk-arc-missing-thanks = Ask { $suspect } whether it is settled
talk-arc-missing-thanks-say = "Nobody's asking about the payments any more. Is it settled?"
talk-arc-missing-thanks-yes = "It's settled. I won't forget who kept their head."

skip-item-arc-missing-call = { $auditor } called an inquiry into the money missing from the accounts.
skip-item-arc-missing-dig = { $journalist }, who writes for the paper, has been asking where the money missing from the accounts went.
skip-item-arc-missing-denies = { $suspect } told the paper the accounts were in order when they signed them.

legacy-arc-missing-named = Called the inquiry that found who took money from the accounts of { $place }.
legacy-arc-missing-owned = Called the inquiry that found the money missing in { $place } was an error, not a theft.
legacy-arc-missing-leaked = Kept quiet about money taken from the accounts of { $place }, until the paper printed it.

scene-missing-money-auditor = "The accounts are short, and the signature on every payment is the same. What do you want done?"

dilemma-missing-money-early = the payments nobody can match
dilemma-missing-money-early-situation = Payments have gone out of the accounts with no bill behind them, and { $suspect } ({ $suspect_role }) signed for them. { $auditor } ({ $auditor_role }) could have them checked before the year's audit.
dilemma-missing-money-early-asks = "I can have those payments checked now, before the audit. It's quieter that way. Shall I?"
dilemma-missing-money-early-check = Ask for the payments to be checked now
dilemma-missing-money-early-check-after = You asked for the payments to be checked. { $auditor } called an inquiry the next morning; { $suspect } heard about it by lunch.
dilemma-missing-money-early-leave = Leave it to the year's audit
dilemma-missing-money-early-leave-after = You left it to the audit. { $suspect } was glad of it; { $auditor } wrote down that you had been told.
dilemma-missing-money-early-lapse = Think about it
dilemma-missing-money-early-lapse-after = You thought about it. The payments stayed where they were.

dilemma-missing-money = the missing money
dilemma-missing-money-situation = The audit has found money missing from the accounts, and { $suspect } ({ $suspect_role }) signed for every payment. { $auditor } ({ $auditor_role }) wants to know what you will do.
dilemma-missing-money-inquiry = Call an inquiry into the payments
dilemma-missing-money-inquiry-after = You called an inquiry. { $auditor } backed it; { $suspect } said they had nothing to hide.
dilemma-missing-money-accuse = Name { $suspect } to the paper
dilemma-missing-money-accuse-after = You named { $suspect } to the paper. An inquiry follows whether anyone wants one or not.
dilemma-missing-money-cover = Keep it quiet and close the file
dilemma-missing-money-cover-after = The file went in a drawer. { $suspect } is grateful; { $auditor } is not, and there is a copy somewhere.
dilemma-missing-money-lapse = Wait for the auditors to finish
dilemma-missing-money-lapse-after = You said you would wait. { $auditor } did not.

pitch-missing-money = { $found ->
    [yes] Money missing from the accounts of { $place }
   *[no] Payments nobody can match in { $place }
}
pitch-missing-money-standfirst = { $found ->
    [yes] The audit has found { $missing_share }% of a year's budget gone, about { $missing } thousand. { $suspect } signed for every payment; { $auditor } wants to know whether it was taken.
   *[no] Payments have gone out of the accounts that match no bill. { $suspect } signed for them; { $auditor } could have them checked before the year's audit.
}
pitch-missing-money-picture = Outside the town hall, { $place }
## The sinkhole (arc.sinkhole): a street over the old workings of a closed
## mine or quarry drops in the night. `$plant` is the works whose galleries
## ran under it (never opening a sentence); `$above` keeps the old plans;
## `$hand` (optional: `$hand_cast`) worked the seam; `$official` (whoever
## draws up the budget) is optional too (`$official_cast`).
arc-sinkhole = the sinkhole in { $hood }
arc-sinkhole-dropped = A street in { $hood } dropped into the old workings of { $plant } on { $month } { $day }. { $away } people are sleeping somewhere else. { $hand_cast ->
        [yes] { $hand } worked the seam, and knows where the galleries ran.
       *[no] Nobody on the street remembers where the galleries ran.
    }
arc-sinkhole-street = The hole in { $hood } is shored up for now. The street wants to know whether it is coming back, and who pays for it. { $official_cast ->
        [yes] { $official }, who draws up the budget, has not said.
       *[no] Nobody in charge has said.
    }
arc-sinkhole-settled = The street in { $hood } is being rebuilt on firm ground. The old plans put the galleries under the lease of { $plant }, and its owners are paying.
arc-sinkhole-moved = The street in { $hood } is being rebuilt on firm ground, paid for out of property taxes.
arc-sinkhole-filled = The hole in { $hood } is filled and the street is open again, over the same galleries.
arc-sinkhole-condemned = The street in { $hood } is still fenced off. Most of those who were moved out have found homes somewhere else.

headline-arc-sinkhole-dropped = Street drops into old workings in { $hood }
headline-arc-sinkhole-settled = Owners of { $plant } to pay for a new street in { $hood }
headline-arc-sinkhole-moved = Street in { $hood } to be rebuilt on firm ground
headline-arc-sinkhole-condemned = Street in { $hood } stays fenced as families move away

heard-sinkhole-dropped = "My grandad worked those galleries. Nobody ever said they ran under the houses. Now there's a hole where a front room was."

visit-arc-sinkhole-cordon = Spend an afternoon at the cordon
outcome-arc-sinkhole-cordon = You spent an afternoon at the cordon in { $hood }. { $resident } showed you where the road was, and the crack running up the next house.

talk-arc-sinkhole-street = Ask what the street needs
talk-arc-sinkhole-street-say = "What does the street need?"
talk-arc-sinkhole-street-yes = "Somewhere to sleep that isn't a sofa, and an answer: are we going back or not? Nobody will say."

talk-arc-sinkhole-galleries = Ask where the old galleries ran
talk-arc-sinkhole-galleries-say = "Did the old workings run under { $hood }?"
talk-arc-sinkhole-galleries-yes = "Right under it. I worked that seam. The plans are with { $above }, and they'll show whose lease it was."
talk-arc-sinkhole-galleries-no = "Plenty of people want to know that now. Come down to the cordon first."

skip-item-arc-sinkhole-letters = The street in { $hood } wrote to the paper: nobody in charge has been to the cordon.

legacy-arc-sinkhole-settled = Traced the old workings under { $hood } to the owners of { $plant }, who paid for a new street.
legacy-arc-sinkhole-moved = Rebuilt the street in { $hood } on firm ground after it dropped into the old workings.

scene-sinkhole-street-resident = "We've been on my sister's floor five weeks. Is the street coming back, or are we? Just tell us which."

dilemma-sinkhole-street = the street over the workings
dilemma-sinkhole-street-situation = The street that dropped into the old workings is shored up for now. { $resident } ({ $resident_role }) wants it rebuilt on firm ground; filling the hole would open it again by spring, over the same galleries.
dilemma-sinkhole-street-move = Rebuild the street on firm ground
dilemma-sinkhole-street-move-after = You backed rebuilding the street on firm ground. { $resident } will tell the others tonight; the money has to be found.
dilemma-sinkhole-street-fill = Fill the hole and open the street again
dilemma-sinkhole-street-fill-after = You backed filling the hole. It is cheaper and quicker, and { $resident } asked what happens next time.
dilemma-sinkhole-street-lapse = Wait for the survey
dilemma-sinkhole-street-lapse-after = You said you would wait for the survey. { $resident } is still on a sofa.

pitch-sinkhole = A street drops into the old workings in { $hood }
pitch-sinkhole-standfirst = Nobody has worked { $plant } since { $closed_year }. Its galleries ran under { $hood }, and { $away } people are out of their homes tonight.
pitch-sinkhole-picture = Fenced off in { $hood }

## The team (arc.team): the town's club plays on a rented pitch at the park,
## and its gate falls as the young leave. The club takes its town's name ($place).
## `$member` is optional (`$member_cast`).
arc-team = the club at the park in { $hood }
arc-team-gate = Fewer come to watch { $place } Athletic at the park in { $hood } each season, and ticket sales no longer cover the rent on the field. { $chair } has had an offer from { $other }.
arc-team-season = The last home game of the season is close. { $place } Athletic needs a field of its own, or { $chair } takes the offer from { $other }.
arc-team-home = { $place } Athletic will have a field of its own in { $hood }, in next year's budget.
arc-team-lodgers = { $place } Athletic plays on the school's field for now. Nobody has promised it anything longer.
arc-team-moved = { $place } Athletic has moved to { $other }, which gave it a field. The field at the park in { $hood } is just a field again.
arc-team-folded = { $place } Athletic has folded. The last game at the park in { $hood } drew { $crowd }, and they sang to the end.

headline-arc-team-gate = { $place } Athletic may not see another season at the park
headline-arc-team-home = A field of its own for { $place } Athletic
headline-arc-team-moved = { $place } Athletic leaves for { $other }
headline-arc-team-folded = { $place } Athletic folds after its last game at the park

heard-team-gate = "Forty years I've stood on that sideline. My boy's in the city now, and so is half the team. If the club goes up the road, I'm not following it."

visit-arc-team-match = Watch a game from the sideline
outcome-arc-team-match = You watched { $place } Athletic from the sideline in { $hood }. { $fan } introduced you at halftime, and people looked.

talk-arc-team-books = Ask what the club needs
talk-arc-team-books-say = "What would keep the club here?"
talk-arc-team-books-yes = "A field of its own. No rent, a lease we can stand on, a gate we can lock. Without it we're one bad winter from folding."
talk-arc-team-books-no = "Come and watch us first. Then ask me."

talk-arc-team-line = Ask { $member } for a field in the budget
talk-arc-team-line-say = "Put a field for { $place } Athletic in next year's budget. Land on the edge of { $place } and a lease, not a stadium."
talk-arc-team-line-yes = "There are votes for it, just. I'll put it if you'll speak for it."
talk-arc-team-line-no = "I've counted. It won't carry, and I won't put up a line to be laughed down."

skip-item-arc-team-courted = { $chair } went to see { $other } about a field for the club. People saw the car.

legacy-arc-team-home = Found { $place } Athletic a field of its own when its crowds fell.

scene-team-ground-fan = "Last home game. Look at them. You tell this lot whether there's a next season."

dilemma-team-ground = the club's field
dilemma-team-ground-situation = The club needs a field of its own or it goes. { $fan } ({ $fan_role }) wants you to back one. { $chair } ({ $chair_role }) has an offer from another town and says the club cannot wait.
dilemma-team-ground-ground = Back a field of its own for the club
dilemma-team-ground-ground-after = You backed a field for the club. { $fan } shook your hand in front of the crowd; the money still has to get through the budget.
dilemma-team-ground-share = Ask the school to lend its field
dilemma-team-ground-share-after = You asked the school to lend its field. { $fan } said it would do for now; { $chair } said nothing.
dilemma-team-ground-let-go = Say the town's money is not for soccer
dilemma-team-ground-let-go-after = You said the town's money is not for soccer. { $chair } will make the call, and { $fan } heard who said it.
dilemma-team-ground-lapse = Say nothing yet
dilemma-team-ground-lapse-after = You said nothing yet. { $fan } took that as an answer.

pitch-team = { $place } Athletic may not see another season
pitch-team-standfirst = { $crowd } come to watch on a Saturday, fewer every year as the young leave for work. { $chair } has an offer from { $other }, where there is a field.
pitch-team-picture = Saturday at the park in { $hood }

## Their streets (arc.streets): the district whose streets are in the worst
## repair gets up a petition. A story a calm town raises; the director
## brings it to a quiet place. `$hood` (the district), `$organiser` (who got
## it up), `$member` and `$proposer` (optional).
arc-streets = the petition about the streets of { $hood }
arc-streets-petition = The street lights in { $hood } stay out and the drains flood the corner. { $organiser } is collecting names on a petition.
arc-streets-handed = The petition about the streets of { $hood } has been handed in. It wants money in next year's budget. { $proposer_cast ->
        [yes] { $proposer }, who draws up the budget, has to answer it.
       *[no] Whoever draws up the budget has to answer it.
    }
arc-streets-funded = There is money for the streets of { $hood } in next year's budget.
arc-streets-heard = The petition about { $hood } was read out and filed. There is no money for it, but you were seen to listen.
arc-streets-filed = The petition about { $hood } was read out and filed. Nobody came to see the streets for themselves.

headline-arc-streets-handed = { $hood } residents hand in petition on broken streets
headline-arc-streets-funded = Money for { $hood }'s streets in next year's budget

heard-streets-petition = "Third winter that light's been out. They patch the hole and it's back by March. Have you signed the petition?"

visit-arc-streets-walk = Walk the streets with the people who signed
outcome-arc-streets-walk = You walked { $hood } with { $organiser }: the dead lights, the blocked drains, the patch on the patch. People came out to show you their bit.

talk-arc-streets-sign = Offer to sign the petition
talk-arc-streets-sign-say = "Put my name on it. I've seen the streets."
talk-arc-streets-sign-yes = "Then it's yours as much as ours. I'll make sure they know who signed."
talk-arc-streets-sign-no = "Come and walk around first. Names are easy."

talk-arc-streets-line = Ask { $member } for money for the streets
talk-arc-streets-line-say = "Put a line for the streets of { $hood } in next year's budget. I'll find the votes with you."
talk-arc-streets-line-yes = "There are votes for it. I'll put it if you second it."
talk-arc-streets-line-no = "I've counted. It won't carry, and I'm not putting a line to be voted down."

talk-arc-streets-answer = Ask { $proposer } to answer the petition
talk-arc-streets-answer-say = "The people of { $hood } have asked for their streets. Will you find the money?"
talk-arc-streets-answer-yes = "If the members back it, it goes in. Lights first, then the drains."
talk-arc-streets-answer-no = "Every district wants its streets done. It waits its turn."

skip-item-arc-streets-paper = { $organiser } took the petition about { $hood } to the paper. Nobody in charge had come to look.

legacy-arc-streets-funded = Found money for the streets of { $hood } when its people asked.

## The strike (arc.strike): pay at a town's works has fallen behind prices,
## and the members put in a claim. `$plant` is the works (never opening a
## sentence), `$jobs` its jobs, `$steward` the members' steward, `$manager`
## its manager, `$hall` where the members meet; `$official` (whoever draws
## up the budget) is optional (`$official_cast`).
arc-strike = the pay claim at { $plant }
arc-strike-claim = Pay at { $plant } has not kept up with prices this year. { $steward } has put in a claim for the members; { $manager } says the firm cannot meet it.
arc-strike-walkout = The members at { $plant } have walked out, and the plant stands idle. { $steward } is on the gate. { $manager } says nothing moves until they are back.
arc-strike-table = { $steward } and { $manager } have agreed to sit down. { $official_cast ->
        [yes] { $official }, who draws up the budget, wants to know whether there is public money for a deal.
       *[no] Both want to know whether there is public money for a deal.
    }
arc-strike-settled = The members at { $plant } are back on half their claim. Public money helps the firm pay it.
arc-strike-won = The members at { $plant } are back with their claim paid in full. { $manager } says the firm will find the money somewhere.
arc-strike-broken = The members at { $plant } are back at work with nothing. The claim is where it started.

headline-arc-strike-claim = Pay claim at { $plant } as prices outrun wages
headline-arc-strike-walkout = Walkout at { $plant }: the plant stands idle
headline-arc-strike-settled = Deal at { $plant }: half the claim, with public money to help
headline-arc-strike-won = Members at { $plant } win their claim in full
headline-arc-strike-broken = Pay claim at { $plant } ends with nothing gained

heard-strike-claim = "Everything's gone up but the wage. The groceries cost more every week, and the payslip says what it said last year."

visit-arc-strike-meeting = Go to the members' meeting
outcome-arc-strike-meeting = You sat at the back of the members' meeting at { $hall }. { $steward } read out the claim, and the room went quiet when someone pointed you out.

talk-arc-strike-claim = Ask what the members want
talk-arc-strike-claim-say = "What are the members asking for?"
talk-arc-strike-claim-yes = "Pay that keeps up with what things cost. Prices went up and the wage didn't. That's the whole claim."

talk-arc-strike-books = Ask what the firm can pay
talk-arc-strike-books-say = "What can { $plant } actually pay?"
talk-arc-strike-books-tight = "Orders are down. If I pay the whole claim, I cut hours by the summer. Half, with some help, I could do."
talk-arc-strike-books-yes = "Something. Not the whole claim, not this year, and not with a picket on the gate."
talk-arc-strike-books-no = "That's between me and the union. Go and hear them out first."

visit-arc-strike-picket = Stand on the picket line
outcome-arc-strike-picket = You stood with the pickets at the gate of { $plant }. { $steward } shook your hand where the office windows could see it.

skip-item-arc-strike-ballot = { $steward } called a ballot at { $plant }. Nobody had sat the two sides down together.

legacy-arc-strike-settled = Brought both sides at { $plant } to a deal, with public money on the table.
legacy-arc-strike-won = Backed the members at { $plant } until their claim was paid in full.

scene-strike-offer-steward = "Prices went up and the wage stood still. We're not asking for the moon. We're asking whose side you're on."

dilemma-strike-offer = the pay claim at the plant
dilemma-strike-offer-situation = Pay at the plant has fallen behind prices. { $steward } ({ $steward_role }) wants the claim met in full. { $manager } ({ $manager_role }) says the firm can pay half, and only with help.
dilemma-strike-offer-meet = Put public money in for a deal at half the claim
dilemma-strike-offer-meet-after = You offered public money for a deal at half the claim. { $steward } will put it to the members. { $manager } called it a start.
dilemma-strike-offer-claim = Back the claim in full
dilemma-strike-offer-claim-after = You backed the claim in full. { $steward } was pleased. { $manager } asked where the money comes from.
dilemma-strike-offer-firm = Back the firm: it cannot pay
dilemma-strike-offer-firm-after = You said the firm cannot pay. { $manager } thanked you, and { $steward } told the members who had said it.
dilemma-strike-offer-lapse = Leave it to the two of them
dilemma-strike-offer-lapse-after = You left it to the two of them. { $steward } noticed who stayed away.

pitch-strike = Pay at { $plant } falls behind prices
pitch-strike-standfirst = { $jobs } people work at { $plant }, and their pay has not kept up this year. { $steward } has put in a claim; { $manager } says the firm cannot meet it.
pitch-strike-picture = At the gate of { $plant }

## The heatwave (arc.heatwave): a spell of heat is forecast. Its cost falls
## on the oldest residents. `$hood` is where most of them live, `$hall` a
## hall near it, `$nurse` a nurse or doctor there; `$volunteer` and
## `$official` (whoever draws up the budget) are optional (`$volunteer_cast`,
## `$official_cast`). The spell: `$heat_day` and `$heat_month` (when it
## begins), `$heat_days`, `$heat_old` (the town's 65s and over) and, once it
## has broken, `$heat_deaths`.
arc-heatwave = the heat in { $hood }
arc-heatwave-forecast = { $heat_days } days of heat are forecast from { $heat_month } { $heat_day }. { $heat_old } people in { $place } are 65 or over, and { $hood } has more of them than anywhere. { $nurse } wants the ones who live alone found before it comes.
arc-heatwave-heat = The heat runs from { $heat_month } { $heat_day } for { $heat_days } days. { $nurse } wants { $hall } open through the nights. { $official_cast ->
        [yes] { $official }, who draws up the budget, has not said who pays.
       *[no] Nobody has said who pays.
    }
arc-heatwave-spared = The heat has broken. { $hall } stayed open through the nights, and the doors in { $hood } were knocked. { $heat_deaths ->
        [0] Nobody died of it.
        [one] One person died of it, fewer than it could have taken.
       *[other] { $heat_deaths } people died of it, fewer than it could have taken.
    }
arc-heatwave-eased = The heat has broken. Some doors in { $hood } were knocked, and the clinic carried the rest. { $heat_deaths ->
        [0] Nobody died of it.
        [one] One person died of it.
       *[other] { $heat_deaths } people died of it.
    }
arc-heatwave-toll = The heat has broken. No hall was opened and nobody knocked on the doors in { $hood }. { $heat_deaths ->
        [0] Nobody died of it, this time.
        [one] One old person died of it, alone.
       *[other] { $heat_deaths } old people died of it, most of them alone.
    }

headline-arc-heatwave-forecast = { $heat_days } days of heat on the way
headline-arc-heatwave-spared = Cool room and door-knocking see { $hood } through the heat
headline-arc-heatwave-eased = Clinic stretched as the heat breaks in { $hood }
headline-arc-heatwave-toll = { $heat_deaths ->
        [0] Heat breaks in { $hood }, and nobody went to check
       *[other] Heat leaves { $heat_deaths } dead in { $place }
    }

heard-heatwave-forecast = "My mother won't open a window at night, she thinks someone'll come in. She's ninety-one. Who's going to sit with her when it's thirty-five degrees?"

visit-arc-heatwave-hall = Open the hall as a cool room
outcome-arc-heatwave-hall = You opened { $hall } as a cool room: chairs, water, the blinds down. { $nurse } put a notice in the clinic window.

talk-arc-heatwave-list = Ask who lives alone
talk-arc-heatwave-list-say = "Who in { $hood } lives on their own and won't cope with the heat?"
talk-arc-heatwave-list-yes = "I've got a list. Forty names in { $hood } alone, and half of them won't call anyone. Someone has to knock."

talk-arc-heatwave-rounds = Ask for people to knock on the doors
talk-arc-heatwave-rounds-say = "The clinic has a list of people living alone. Can you find people to knock on their doors?"
talk-arc-heatwave-rounds-yes = "Give me the list and I'll have the street covered by tonight. Twice a day while it lasts."
talk-arc-heatwave-rounds-no = "Knock on whose doors? Get the list from the clinic first."

visit-arc-heatwave-walk = Go around the doors with the volunteers
outcome-arc-heatwave-walk = You went around { $hood } in the heat, knocking. Two people needed water; one needed the clinic, and got there.

skip-item-arc-heatwave-warned = { $nurse } went to the paper: the heat is days away and no hall is open.

legacy-arc-heatwave-spared = Opened the halls and had the doors knocked when the heat came to { $hood }.

scene-heatwave-nights-nurse = "The days we can manage. It's the nights. They won't open a window, and the house holds the heat. Keep the hall open and I'll bring them."

dilemma-heatwave-nights = the hall through the nights
dilemma-heatwave-nights-situation = The heat is close. { $nurse } ({ $nurse_role }) wants a hall open through the nights for the old people who cannot cool their homes. It needs staff, paid from public money.
dilemma-heatwave-nights-nights = Keep the hall open through the nights, at public cost
dilemma-heatwave-nights-nights-after = You kept the hall open through the nights. { $nurse } is bringing the first of them over tonight.
dilemma-heatwave-nights-clinic = Leave the nights to the clinic
dilemma-heatwave-nights-clinic-after = You left the nights to the clinic. { $nurse } said the clinic shuts at six.
dilemma-heatwave-nights-lapse = Wait to see how hot it gets
dilemma-heatwave-nights-lapse-after = You said you would wait and see. { $nurse } did not wait.

pitch-heatwave = Heat on the way, and { $hood } is where the old live
pitch-heatwave-standfirst = { $heat_days } days of heat from { $heat_month } { $heat_day }. { $heat_old } people in { $place } are 65 or over. { $nurse } has a list of those who live alone, and nobody to knock on their doors.
pitch-heatwave-picture = { $hall }, the blinds down

## The recount (arc.recount): a race for a post of the town ended inside
## the recount margin of the election law. `$declared` is the winner the
## count declared, `$runner_up` the candidate second; `$district` is where
## the count was closest, `$hall` where the ballots are counted again,
## `$reporter` optional (`$reporter_cast`). The race: `$seat_area` (the
## district the seat is for, else the town), `$declared_votes`,
## `$runner_votes` and `$margin` (as declared); once asked `$count_day` and
## `$count_month` (the recount's day); once counted `$recount_margin` and
## `$doubtful` (ballots in dispute); once ordered `$rerun_day` and
## `$rerun_month`; `$overturned` (`yes` or `no`). Offices are never named.
arc-recount = the count in { $seat_area }
arc-recount-count = { $declared } won the race in { $seat_area } by { $margin ->
        [one] a single vote
       *[other] { $margin } votes
    }, { $declared_votes } to { $runner_votes }. { $runner_up } has days to ask for the ballots to be counted again, and wants to know who will say they should be.
arc-recount-recount = The ballots in { $seat_area } are counted again at { $hall } on { $count_month } { $count_day }. Each side may have people there to challenge the doubtful ones.
arc-recount-court = The recount kept { $declared } ahead by { $recount_margin }, with { $doubtful } ballots set aside in dispute. { $runner_up } can ask the court to have the race run again.
arc-recount-again = The court has ordered the race in { $seat_area } run again on { $rerun_month } { $rerun_day }. { $declared } and { $runner_up } are back on the doorsteps of { $district }.
arc-recount-confirmed = The count in { $seat_area } stands. { $declared } keeps the seat { $runner_up } wanted counted again.
arc-recount-overturned = The recount turned the race in { $seat_area } over. { $runner_up } takes the seat, and { $declared } loses it to the same ballots.
arc-recount-rerun = The race in { $seat_area } has been run again, and { $overturned ->
        [yes] { $runner_up } won it this time.
       *[no] { $declared } won it a second time.
    }

headline-arc-recount-count = Too close to call in { $seat_area }: { $margin } votes in it
headline-arc-recount-recount = Ballots in { $seat_area } to be counted again
headline-arc-recount-court = { $runner_up } takes the count in { $seat_area } to court
headline-arc-recount-again = Court orders { $seat_area } to vote again
headline-arc-recount-confirmed = Recount confirms { $declared } in { $seat_area }
headline-arc-recount-overturned = Recount hands { $seat_area } to { $runner_up }
headline-arc-recount-rerun = { $seat_area } votes again, and { $overturned ->
        [yes] { $runner_up } wins
       *[no] { $declared } holds on
    }

heard-recount-close = "My sister didn't vote because it was raining. She's not speaking to me now, because I told her it was her fault."

talk-arc-recount-plan = Ask { $runner_up } what they will do
talk-arc-recount-plan-say = "{ $margin } votes. Are you going to ask for a recount?"
talk-arc-recount-plan-yes = "If anyone with a name will say it should be counted again, I'll ask. On my own it looks like sour grapes."
talk-arc-recount-plan-no = "That's between me and my agent. You'll read it in the paper with everyone else."

visit-arc-recount-watch = Watch the count
outcome-arc-recount-watch = You stood behind the tables at { $hall } while the ballots were counted again. { $runner_up }'s people challenged every one that was not plain.

visit-arc-recount-canvass = Knock doors for the re-run
outcome-arc-recount-canvass = You went around { $district } with { $runner_up }'s flyers. Most doors knew there was a second vote; some had not heard there was a first.

skip-item-arc-recount-asked = { $runner_up } asked for the ballots in { $seat_area } to be counted again.
skip-item-arc-recount-petition = { $runner_up } asked the court to have the race in { $seat_area } run again.

legacy-arc-recount-overturned = Saw the count in { $seat_area } turned over on a recount.
legacy-arc-recount-rerun = Saw { $seat_area } vote a second time when the court ordered it.

dilemma-recount-call = a recount
dilemma-recount-call-situation = { $declared } won by a handful of votes. { $runner_up } can ask for them to be counted again, and wants someone to say they should be. { $declared } says the count was fair and should stand.
dilemma-recount-call-asks = "It's a handful of votes. I can ask for them to be counted again. I'd like to hear somebody else say they should be."
dilemma-recount-call-back = Say the ballots should be counted again
dilemma-recount-call-back-after = You said the count was too close to let stand. { $runner_up } asked for the recount within the hour.
dilemma-recount-call-accept = Say the count should stand
dilemma-recount-call-accept-after = You said the count was fair and should stand. { $declared } thanked you; { $runner_up } did not.
dilemma-recount-call-lapse = Say nothing
dilemma-recount-call-lapse-after = You said nothing. Both of them noticed.

dilemma-recount-court = the court
dilemma-recount-court-situation = The recount kept { $declared } ahead, but by fewer votes than the ballots set aside in dispute. { $runner_up } can ask the court to have the race run again, and wants your name on the petition.
dilemma-recount-court-asks = "There are more ballots set aside than votes between us. I can take that to the court. Will you sign it with me?"
dilemma-recount-court-back = Put your name to the petition
dilemma-recount-court-back-after = You put your name to { $runner_up }'s petition. The court will rule on it this week.
dilemma-recount-court-settle = Say the recount settles it
dilemma-recount-court-settle-after = You said the recount settled it. { $declared } said so too, in more words.
dilemma-recount-court-lapse = Stay out of the court
dilemma-recount-court-lapse-after = You stayed out of it. The lawyers did not.

## The party row (arc.party_row): a colleague in the player's party group
## has done something out of sight, and it is coming out. `$accused` is
## them, `$challenger` a colleague of the other wing, `$colleague` one of
## their own wing, `$chair` the party's chair and `$reporter` (all three
## optional: `$colleague_cast`, `$chair_cast`, `$reporter_cast`),
## `$district` the district least pleased with the player. `$fact` is what
## they did; `$against`, `$group_n` and `$needed` count the party group
## against them, its size, and more than half of it. Offices are never
## named: `$accused_role` is their role word.
arc-row = the questions about { $accused }
arc-row-whispers = { $reporter_cast ->
        [yes] { $reporter } is asking people about { $accused }.
       *[no] Someone is asking people about { $accused }.
    } Nothing has been printed.
arc-row-story = The paper has run a story on { $accused } over { $fact }. The local party will meet on it.
arc-row-sides = { $challenger } has a letter asking { $accused } to go. { $against } of { $group_n } in the group are against them; it carries with { $needed }.
arc-row-meeting = The local party votes on whether { $accused } keeps the party's backing. { $against } of { $group_n } are against them; it carries with { $needed }.
arc-row-went = { $accused } has gone, and the party has named someone in their place.
arc-row-stayed = The local party kept { $accused }. { $challenger } let the letter drop.
arc-row-charged = Prosecutors charged { $accused } over { $fact }. The local party never voted.
arc-row-quiet = { $accused } stepped down before anything was printed.

headline-arc-row-story = { $accused } faces questions over { $fact }
headline-arc-row-letter = { $against } party colleagues want { $accused } to go
headline-arc-row-went = { $accused } goes after the local party turns
headline-arc-row-stayed = Local party backs { $accused }
headline-arc-row-charged = { $accused } charged over { $fact }

heard-row-asking = "That reporter was in again, asking who { $accused } has lunch with. I said I only see who pays."

talk-arc-row-working = Ask { $reporter } what they are working on
talk-arc-row-working-say = "You've been asking about { $accused }."
talk-arc-row-working-yes = "I have it from one person who'll put their name to it. I need two. On the record or off?"
talk-arc-row-working-no = "I ask about everybody. This week it's { $accused }. Next week it might be you."

talk-arc-row-warn = Warn { $accused }
talk-arc-row-warn-say = "Someone from the paper is asking about you. I thought you should hear it from me."
talk-arc-row-warn-reply = "Then they've called the wrong people. Who told you? No. Don't tell me. Thank you."

talk-arc-row-sign = Sign { $challenger }'s letter
talk-arc-row-sign-say = "Give me the letter. I'll sign it."
talk-arc-row-sign-reply = "I'd hoped you would. Your name goes near the top, where people will see it."

talk-arc-row-lobby = Ask { $colleague } to sign the letter
talk-arc-row-lobby-say = "{ $challenger } has a letter. It would carry more with your name on it."
talk-arc-row-lobby-yes = "I'd have signed on Monday if anyone had asked. Give it here."
talk-arc-row-lobby-no = "Not on a newspaper's say-so. Bring me something that isn't a clipping."

talk-arc-row-wait = Ask { $colleague } to wait for the meeting
talk-arc-row-wait-say = "Don't sign anything yet. Let the local party hear { $accused } out first."
talk-arc-row-wait-yes = "Till the meeting, then. Not a day after it."
talk-arc-row-wait-no = "I've waited. So have the people who voted for me, and they read the paper."

skip-item-arc-row-quiet = { $accused } stepped down, before anything was printed.
skip-item-arc-row-letter = { $challenger } began collecting names on a letter asking { $accused } to go.
skip-item-arc-row-resign = { $accused } resigned after losing the local party.

legacy-arc-row-went = Was in the local party the week { $accused } went.

ask-row-hold = Nothing before the meeting
ask-row-hold-detail = { $asker } ({ $asker_role }) is trying to keep the local party in one piece until it meets. They want your word that you will brief nobody about { $accused } before then.
ask-row-hold-need = Say nothing to the press about { $accused } until the local party meets
ask-row-hold-kept = You said nothing before the meeting. { $asker } told the local party so from the chair.
ask-row-hold-broken = You gave { $asker } your word and then went to the press about { $accused }. { $asker } read your name out.

dilemma-row-line = a line for the paper
dilemma-row-line-situation = The paper has run a story on { $accused } ({ $accused_role }). The reporter wants a line from you by six. Anyone in the party who speaks now will be quoted ahead of the local party's meeting.
dilemma-row-line-asks = "They've got their story. What they haven't got is anybody standing next to me in it. You have until six."
dilemma-row-line-stand-by = Stand by { $accused } in print
dilemma-row-line-stand-by-after = You stood by { $accused } in print. { $accused } thanked you. { $challenger } did not.
dilemma-row-line-go = Say { $accused } should step down
dilemma-row-line-go-after = You said { $accused } should step down. { $challenger } called to say well done.
dilemma-row-line-lapse = Say nothing: the paper will print that you were asked
dilemma-row-line-lapse-after = The paper printed that you were asked and said nothing.

dilemma-row-vote = the local party's vote
dilemma-row-vote-situation = The local party votes tonight on whether { $accused } keeps the party's backing. { $challenger } has a letter asking them to go. Your vote is counted with the rest, and read out.
dilemma-row-vote-asks = "I've put my name on a letter asking them to go. Tonight it takes votes. I'd like one of them to be yours."
dilemma-row-vote-against = Vote to withdraw the party's backing
dilemma-row-vote-against-after = You voted to withdraw the party's backing. { $accused } watched you put your hand up.
dilemma-row-vote-for = Vote to keep { $accused }
dilemma-row-vote-for-after = You voted to keep { $accused }. { $challenger } wrote your name down.
dilemma-row-vote-lapse = Abstain
dilemma-row-vote-lapse-after = You abstained. Nobody on either side thanked you for it.

## The clear-up (arc.recovery, STAGED_ARCS A6): the town's recovery crisis
## after a storm, a fire or an earthquake. `$hazard` is the strike's kind
## (`storm`, `wildfire`, `earthquake`, `drought`; any other reads as "the
## damage"); `$away` how many are sleeping elsewhere; `$repaired` the share
## of damaged homes mended, in percent. `$official` (whoever draws up the
## budget) is optional (`$official_cast`).
arc-recovery = the clear-up in { $hood }
arc-recovery-clear-up = { $hood } is clearing up after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }. { $away } people are sleeping somewhere else, and { $helper } is running what help there is out of { $hall }.
arc-recovery-meeting = The street in { $hood } is meeting at { $hall } to hear who pays for the repairs, and when. { $official_cast ->
        [yes] { $official }, who draws up the budget, has not said.
       *[no] Nobody in charge has said.
    }
arc-recovery-rebuilt = { $hood } is rebuilt after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }, and those who were moved out are home.
arc-recovery-patched = { $hood } is half mended after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }, by the insurers and the street's own hands.
arc-recovery-hollowed = The work in { $hood } stopped short after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }. Most of those who were moved out have found homes somewhere else.

headline-arc-recovery-clear-up = { $hood } counts the cost after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }
headline-arc-recovery-rebuilt = { $hood } rebuilt after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }
headline-arc-recovery-hollowed = Families leave { $hood } as repairs stall

arc-recovery-rebuilding = The crews are working through { $hood }, street by street. Some families are home; others are still waiting for a date.

heard-recovery-skips = "Three dumpsters on our street and the sheeting's still on next door's roof. Somebody said a crew would be sent. Which week?"

visit-arc-recovery-hall = Help at the hall for an afternoon
outcome-arc-recovery-hall = You spent an afternoon at { $hall } sorting donations with { $helper }. People from { $hood } saw who turned up.
visit-arc-recovery-session = Face the street's meeting at the hall
outcome-arc-recovery-session = You stood in front of { $hood } at { $hall } and took their questions about the repairs. Nobody left early.

visit-arc-recovery-works = Walk the repairs in the district
outcome-arc-recovery-works = You walked the repairs in { $hood } with the crews. People on the doorsteps told you which houses were still empty.

talk-arc-recovery-need = Ask what the street needs
talk-arc-recovery-need-say = "What does the street need most?"
talk-arc-recovery-need-yes = "A crew before the winter, and someone to tell the insurers we're not going away. And a date. People can wait if they've got a date."
talk-arc-recovery-need-no = "Come and carry a box first. Then ask me."

skip-item-arc-recovery-letters = The street in { $hood } wrote to the paper: nobody with a say over the money has been to the hall.

legacy-arc-recovery-rebuilt = Saw { $hood } rebuilt after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }.
legacy-arc-recovery-patched = Was there when { $hood } was half mended after { $hazard ->
        [storm] the storm
        [wildfire] the fire
        [earthquake] the earthquake
        [drought] the drought
       *[other] the damage
    }.

scene-recovery-hall-helper = "Half the street's still under tarpaulin. They want to know who's paying, and they want to hear it from you."

dilemma-recovery-money = the repairs in { $hood }
dilemma-recovery-money-situation = The street in { $hood } wants to know who pays for the repairs. { $helper } ({ $helper_role }) says people will wait if they have a date.
dilemma-recovery-money-line = Put a repairs line in next year's budget
dilemma-recovery-money-line-after = You put a line for the repairs to the room. { $helper } will tell the street tonight; the money has to be found.
dilemma-recovery-money-above = Spend a day pressing the insurers and the tier above
dilemma-recovery-money-above-after = You spent a day on the telephone to the insurers and the offices above. Some crews came sooner.
dilemma-recovery-money-wait = Wait for the insurers to settle
dilemma-recovery-money-wait-after = You said the insurers would settle in time. { $helper } did not say anything.

## The lost jobs (arc.layoffs, STAGED_ARCS A6): the town's jobs crisis
## when no works' review tells it. `$club` is the hall those laid off meet
## in; `$owner` speaks for those laying off.
arc-layoffs = the lost jobs in { $place }
arc-layoffs-cards = Jobs are going in { $place }, a few here and a few there, and the job club at { $club } is fuller every week. { $steward } is keeping a list of the names from { $hood }.
arc-layoffs-meeting = { $steward } has those laid off at { $club }, and they want to hear what will be done for them.
arc-layoffs-slack = The months go by in { $place }. The job club at { $club } still meets, and { $steward } still keeps the list.
arc-layoffs-answered = Help for those laid off in { $place } is law, and the job club at { $club } has somewhere to send people.
arc-layoffs-retrained = Retraining for those laid off in { $place } is in the budget. The first courses start at { $club }.
arc-layoffs-recovered = The jobs are coming back to { $place }, slowly. The job club at { $club } is quieter.
arc-layoffs-lean = The jobs did not come back to { $place }. The job club at { $club } meets on fewer days, because fewer people come.

headline-arc-layoffs-cards = Job club full as { $place } sheds jobs
headline-arc-layoffs-answered = Help for laid-off workers voted through in { $place }
headline-arc-layoffs-retrained = Retraining for laid-off workers in { $place } budget
headline-arc-layoffs-lean = Lean years in { $hood } as lost jobs stay lost

heard-layoffs-queue = "Twelve years on the line and a letter on a Friday. The job club says there's warehouse work two towns over, nights. My boy's got school."

visit-arc-layoffs-club = Spend a morning at the job club
outcome-arc-layoffs-club = You spent a morning at { $club } with those laid off from { $hood }. { $steward } read you the list of names, and people saw you listen.
visit-arc-layoffs-session = Face the meeting at the job club
outcome-arc-layoffs-session = You stood in front of those laid off at { $club } and took their questions. Some of them were angry, and they stayed to the end.

talk-arc-layoffs-need = Ask what those laid off need
talk-arc-layoffs-need-say = "What do the people on your list need most?"
talk-arc-layoffs-need-yes = "Courses that lead somewhere, and something to live on while they do them. Half of them have never written a CV."
talk-arc-layoffs-need-no = "Come down to the club first. Then ask me."

skip-item-arc-layoffs-march = { $steward } marched those laid off out of { $hood }. Nobody in power came out to meet them.

legacy-arc-layoffs-answered = Saw help for those laid off made law when jobs went in { $place }.
legacy-arc-layoffs-retrained = Put retraining for those laid off in the budget when jobs went in { $place }.

scene-layoffs-club-steward = "Forty names on my list this month. They want to know what the town is going to do, and they want to hear it from you."

dilemma-layoffs-answer = the lost jobs in { $hood }
dilemma-layoffs-answer-situation = Jobs are still going in { $town }. { $steward } ({ $steward_role }) has the people from { $hood } who lost their places at the job club, and they want to know what will be done for them.
dilemma-layoffs-answer-retrain = Put retraining in next year's budget
dilemma-layoffs-answer-retrain-after = You put a retraining line to the room. { $steward } will read it out at the club; the money has to be found.
dilemma-layoffs-answer-employers = Spend a day with the employers who are still hiring
dilemma-layoffs-answer-employers-after = You spent a day with the employers who are still hiring. A few names came off { $steward }'s list.
dilemma-layoffs-answer-wait = Wait for the orders to come back
dilemma-layoffs-answer-wait-after = You said the orders would come back in time. { $steward } did not argue, and did not thank you.

## The dry year (arc.drought, small notes 6): the town's recovery crisis
## after a drought, which damages no homes. `$grower` lives off the land in
## `$hood`; `$official` (whoever draws up the budget) is optional
## (`$official_cast`); `$above` is the tier above.
arc-drought = the dry year in { $place }
arc-drought-dry = The fields around { $place } are bare and the wells are low. { $grower } says the harvest will be short, and the trades in { $hood } that live on it are already counting.
arc-drought-meeting = { $hood } is meeting at { $hall } to hear what will be done before the year's money runs out. { $official_cast ->
        [yes] { $official }, who draws up the budget, has not said.
       *[no] Nobody in charge has said.
    }
arc-drought-harvest = The months go by to the next harvest in { $place }. { $grower } is still waiting to hear whether anything is coming from { $above }.
arc-drought-carried = { $place } carried its farms through the dry year. { $grower } says there will be seed in the ground next spring.
arc-drought-relieved = Something came from { $above } for the dry year in { $place }: late, and less than was asked for.
arc-drought-weathered = The hardship fund already in law saw the farms around { $place } through the dry year. Nobody was seen to do anything more.
arc-drought-hard-year = The dry year in { $place } ended with nothing done. Some of the farms around { $hood } will not be sown next spring.

headline-arc-drought-dry = Bare fields and low wells as drought hits { $place }
headline-arc-drought-carried = { $place } helps its farms through the dry year
headline-arc-drought-hard-year = A hard year in { $hood } after the drought

heard-drought-wells = "Third week the tanker's come around instead of the faucet. The beet's not worth lifting. Who buys seed on what this year paid?"

visit-arc-drought-fields = Walk the dry fields
outcome-arc-drought-fields = You walked the fields around { $hood } with { $grower }. The ground cracked under your shoes, and people saw who came out.
visit-arc-drought-session = Face the meeting at the hall
outcome-arc-drought-session = You stood in front of { $hood } at { $hall } and took their questions about the dry year. Nobody left early.

talk-arc-drought-need = Ask what carries a farm through
talk-arc-drought-need-say = "What would carry the farms through to next year?"
talk-arc-drought-need-yes = "Something to live on until the next harvest, and seed money in the spring. Most of us can hold on if we know the spring is covered."
talk-arc-drought-need-no = "Come out to the fields first. Then ask me."

skip-item-arc-drought-letters = { $grower } wrote to the paper from { $hood }: nobody with a say has been out to the fields.

legacy-arc-drought-carried = Carried the farms of { $place } through a dry year.
legacy-arc-drought-relieved = Pressed { $above } for help when the drought hit { $place }.

scene-drought-hall-grower = "Half the district lives off what the fields give, and this year they gave nothing. They want to know what the town will do, and they want to hear it from you."

dilemma-drought-answer = the dry year in { $hood }
dilemma-drought-answer-situation = The drought has left the fields around { $town } bare. { $grower } ({ $grower_role }) has { $hood } at the hall, and they want to know what will carry them to the next harvest.
dilemma-drought-answer-line = Put a hardship line for the farms in next year's budget
dilemma-drought-answer-line-after = You put a line for the farms to the room. { $grower } will tell the district tonight; the money has to be found.
dilemma-drought-answer-above = Spend a day pressing the tier above for drought help
dilemma-drought-answer-above-after = You spent a day on the telephone to the offices above. They took the figures down and promised to look at them.
dilemma-drought-answer-wait = Wait for the rain
dilemma-drought-answer-wait-after = You said the rain would come. { $grower } looked at the sky, and then at you.

## The rents (arc.rents, small notes 6): the town's housing squeeze where a
## law that loosens the rules or builds homes is already in force (the
## zoning fight's scheme has nothing to fight over). `$tenant` lives in
## `$hood`; `$landlord` is optional (`$landlord_cast`).
arc-rents = the rents in { $hood }
arc-rents-notices = The rents in { $hood } are going up again. The law in force has not built anything yet, and { $tenant } is counting the notices on the stairs.
arc-rents-meeting = The tenants of { $hood } are meeting at { $hall } to ask what will be done until the new homes are built. { $landlord_cast ->
        [yes] { $landlord } says the rents are what the market pays.
       *[no] The landlords have not come.
    }
arc-rents-winter = The months go by in { $hood }. { $tenant } still keeps count of who has moved out, and why.
arc-rents-relieved = The relief already in law carried the tenants of { $hood } through the winter. { $tenant } says it is the first notice on the stairs that brought good news.
arc-rents-tided = A line in the budget tides the tenants of { $hood } over until the new homes are built.
arc-rents-eased = The rents in { $hood } have eased, slowly. Fewer notices go up on the stairs.
arc-rents-priced-out = Nothing was done about the rents in { $hood }. Families who grew up there are moving out of the district.

headline-arc-rents-notices = Rents up again in { $hood } as the new homes wait
headline-arc-rents-relieved = Relief carries { $hood } tenants through the winter
headline-arc-rents-tided = Budget line tides { $hood } tenants over
headline-arc-rents-priced-out = Families priced out of { $hood }

heard-rents-stairs = "Another notice on the stairs. Forty more a month from March. They say the new apartments are coming. Coming when?"

visit-arc-rents-walk = Knock on doors in the district
outcome-arc-rents-walk = You went up and down the stairs in { $hood } with { $tenant } and read the notices. People saw who came.
visit-arc-rents-session = Face the tenants' meeting at the hall
outcome-arc-rents-session = You stood in front of the tenants of { $hood } at { $hall } and took their questions about the rents. Nobody left early.

talk-arc-rents-need = Ask what would help the tenants
talk-arc-rents-need-say = "What would help the people on your stairs most?"
talk-arc-rents-need-yes = "Something toward the rent until the new homes are built, and a word to the landlords that someone is watching. Most of them can stay if it is only for a year."
talk-arc-rents-need-no = "Come and read the notices first. Then ask me."

skip-item-arc-rents-letters = The tenants of { $hood } wrote to the paper: nobody with a say over the rents has been up their stairs.

legacy-arc-rents-tided = Put a line in the budget to tide the tenants of { $hood } over in a housing squeeze.

scene-rents-hall-tenant = "Every apartment in my building has had a notice. The law says homes are coming, and the rent is due on Friday. They want to hear from you what happens between."

dilemma-rents-answer = the rents in { $hood }
dilemma-rents-answer-situation = { $tenant } ({ $tenant_role }) has the tenants of { $hood } at the hall. What they pay goes up every quarter while the homes the law promised are built, and they want to know what will be done until then.
dilemma-rents-answer-line = Put a rent hardship line in next year's budget
dilemma-rents-answer-line-after = You put a rent hardship line to the room. { $tenant } will read it out on the stairs; the money has to be found.
dilemma-rents-answer-landlords = Spend a day with the district's landlords
dilemma-rents-answer-landlords-after = You spent a day with the landlords of { $hood }. A few notices were held back a month.
dilemma-rents-answer-wait = Wait for the new homes
dilemma-rents-answer-wait-after = You said the new homes would bring the rents down. { $tenant } did not argue, and did not thank you.

## The rival's scheme (arc.rival_scheme, E4): between campaigns, the rival
## works against the player in the body. `$rival`; `$ally` (optional,
## `$ally_cast`), a member of the player's party. The `-move-` lines are the
## rival's next move as the arc sheet shows it once the player knows their
## plans.
arc-rival-scheme = what { $rival } is planning
arc-rival-scheme-watching = { $rival } is watching for an opening.
arc-rival-scheme-against = { $rival } is working on members against your bill.
arc-rival-scheme-courting = { $rival } is working on people who usually side with you.
arc-rival-scheme-bid = { $rival } has made a move of their own: a bill, or a deal behind closed doors.
arc-rival-scheme-move-against = { $rival } will work on members against your bill.
arc-rival-scheme-move-courting = { $rival } will go after people who usually side with you.
arc-rival-scheme-move-bid = { $rival } will make a move of their own: a bill, or a deal behind closed doors.
arc-rival-scheme-overtaken = The campaign has begun, and { $rival } is fighting in the open now.
arc-rival-scheme-dropped = Whatever { $rival } was planning came to nothing.
arc-rival-scheme-called-out = You told { $rival } you knew what they were doing, and they backed off.
arc-rival-scheme-held = { $ally_cast ->
        [yes] { $ally } stayed with you, and { $rival } got nowhere with them.
       *[no] Your side held, and { $rival } got nowhere.
    }
arc-rival-scheme-outflanked = { $rival }'s move stood, and you did nothing about it.
talk-arc-rival-scheme-ask = Ask { $ally } what { $rival } is up to
talk-arc-rival-scheme-ask-say = "Is { $rival } working on something? You sit near them."
talk-arc-rival-scheme-ask-yes = "They are. They're going around the members, one at a time. I'll tell you who."
talk-arc-rival-scheme-ask-no = "Something, maybe. I don't know what."
talk-arc-rival-scheme-confront = Tell { $rival } you know what they are doing
talk-arc-rival-scheme-confront-say = "I know who you've been talking to, and what about. So does everyone else, soon."
talk-arc-rival-scheme-confront-reply = "I don't know what you've heard. But fine. Message received."
talk-arc-rival-scheme-hold = Ask { $ally } to stay with you
talk-arc-rival-scheme-hold-say = "{ $rival } will come to you next. I need you with me on this."
talk-arc-rival-scheme-hold-yes = "You have me. They can ask all they like."
talk-arc-rival-scheme-hold-no = "I'll vote how I see it. Not how you or they want."

## The broker's scheme (arc.broker_scheme, E4): the power broker gathers
## favors and leans on the town. `$broker`; `$ally` (optional,
## `$ally_cast`), a member of the player's party; `$reporter` (optional,
## `$reporter_cast`).
arc-broker-scheme = what { $broker } is up to
arc-broker-scheme-dealing = { $broker } is dealing quietly, as always.
arc-broker-scheme-favours = Members have been going to { $broker } to make deals, and now they owe favors.
arc-broker-scheme-pressure = { $broker } is leaning on people: money behind a candidate, or a story put about.
arc-broker-scheme-move-favours = Members will go to { $broker } to make deals, and come away owing favors.
arc-broker-scheme-move-pressure = { $broker } will lean on people: money behind a candidate, or a story put about.
arc-broker-scheme-dropped = Whatever { $broker } was arranging came to nothing.
arc-broker-scheme-kept = { $ally_cast ->
        [yes] { $ally } kept away from { $broker }.
       *[no] Your side kept away from { $broker }.
    }
arc-broker-scheme-tipped = { $reporter_cast ->
        [yes] { $reporter } has what you know about { $broker }.
       *[no] The paper has what you know about { $broker }.
    }
arc-broker-scheme-settled = { $broker } got their way, as they usually do.
talk-arc-broker-scheme-ask = Ask { $ally } who has been to see { $broker }
talk-arc-broker-scheme-ask-say = "Who has been to see { $broker } lately, and what did they get?"
talk-arc-broker-scheme-ask-yes = "More of them than you'd think. I'll give you the names."
talk-arc-broker-scheme-ask-no = "People go to see them. People always have."
talk-arc-broker-scheme-keep = Ask { $ally } to keep away from { $broker }
talk-arc-broker-scheme-keep-say = "Whatever { $broker } offers you, it costs more later. Stay out of it."
talk-arc-broker-scheme-keep-yes = "I wasn't going to go. Now I certainly won't."
talk-arc-broker-scheme-keep-no = "I'll talk to who I like."
talk-arc-broker-scheme-tip = Tell { $reporter } what { $broker } has been doing
talk-arc-broker-scheme-tip-say = "You'll want to look at who { $broker } has been paying, and who owes them."
talk-arc-broker-scheme-tip-yes = "Give me the names. I'll see what holds up."
talk-arc-broker-scheme-tip-no = "I'd need more than that before I'd go near { $broker }."

## The hearing (arc.hearing; EXCHANGE_SCENES §6.3): the members question the
## player over a story about them. `$questioner`, `$ally`, `$chamber`,
## `$fact`, `$subject`.
arc-hearing = the motion over { $fact }
arc-hearing-motion = { $held ->
        [won] The members questioned you over { $fact }, and you answered them. The vote on the motion is next.
        [split] The members questioned you over { $fact }, and could not agree. The vote on the motion is next.
        [lost] The members questioned you over { $fact }, and it went badly. The vote on the motion is next.
        [absent] The members met to question you over { $fact }, and your chair was empty. The vote on the motion is next.
        [passed] The day the members meant to question you over { $fact } went by. The vote on the motion is next.
       *[no] { $questioner } has moved a motion over { $fact }. The members will question you at { $chamber } by { $clock_month } { $clock_day }.
    }
arc-hearing-cleared = The members kept their confidence in you over { $fact }.
arc-hearing-warned = The members split over { $fact }. You keep your seat, with a warning.
arc-hearing-censured = The members censured you over { $fact }.
talk-arc-hearing-ally = Ask { $ally } to speak for you at the hearing
talk-arc-hearing-ally-say = "The members will question me over { $fact }. Would you say a word for me?"
talk-arc-hearing-ally-yes = "I will. Keep your answers short, and let me finish mine."
talk-arc-hearing-ally-no = "Not on this one. Ask me about something else."
talk-arc-hearing-brief = Ask { $questioner } what they mean to ask
talk-arc-hearing-brief-say = "If you are going to question me, tell me what about."
talk-arc-hearing-brief-cold = "You will hear it with everyone else."
talk-arc-hearing-brief-yes = "The story first. Then what you told the paper. Then whether we should trust you."

## Moments (DEC-121): as the turn a crisis ended in begins, someone of its
## cast says what it came to, on the conversation screen, under the exit's
## own text. Speech, with the arguments of that text. `$heat_deaths` and
## `$overturned` as in `arc-heatwave-toll` and `arc-recount-rerun`.
moment-arc-drought-carried = "We'll sow in the spring. Say it quietly. The ground's listening."
moment-arc-drought-relieved = "It came late and it came short. It came, though. I've known years it didn't."
moment-arc-drought-weathered = "The hardship money held us up. I kept waiting for somebody to come out and look. Nobody did."
moment-arc-drought-hard-year = "I'm not sowing the top field next year. I'm telling you now, so nobody acts surprised."
moment-arc-fiscal-recovered = "We're out of it. Don't cheer. Somebody will hear, and they'll want a swimming pool."
moment-arc-fiscal-administered = "There's a stranger in the budget office with a key. We get to keep the meetings. They get to keep the decisions."
moment-arc-fiscal-eased = "We stopped in time. Nobody will ever thank you for a hole they didn't fall in."
moment-arc-fiscal-endured = "Two years, and the first line on every page is still what we owe. I've stopped reading the rest of the page."
moment-arc-flood-defended = "The wall's voted through. People have stopped sleeping with the radio on."
moment-arc-flood-rebuilt = "They're home, and the paint's dry. Same street, same height above the water. We all know it."
moment-arc-flood-hollowed = "There are doors I've stopped knocking on. They never said goodbye. They just stopped saying when."
moment-arc-heatwave-spared = { $heat_deaths ->
        [0] "I had a list of everyone I was afraid for. I went down it this morning, and every one of them picked up the phone."
       *[other] "I had a list of everyone I was afraid for. I went down it this morning, and most of them picked up the phone. I don't get many mornings like that."
    }
moment-arc-heatwave-eased = "We got to some of them. I keep thinking about the doors we didn't get to."
moment-arc-heatwave-toll = { $heat_deaths ->
        [0] "Nobody died. That was luck. I don't like planning on luck."
       *[other] "Names, streets, who lived alone. I had the list on my desk the whole time, and nobody came to knock."
    }
moment-arc-layoffs-answered = "It isn't the job back, and nobody's pretending it is. But there's help, and it's the law now. They can't be told to come back Tuesday."
moment-arc-layoffs-retrained = "I put my own name down for the first course, to show them it doesn't bite. I haven't sat at a desk since school."
moment-arc-layoffs-recovered = "The club was quiet this week. I've never been so happy to sit in an empty room."
moment-arc-layoffs-lean = "Fewer people come now. It isn't that they found work. They got tired of being asked."
moment-arc-plant-reprieved = "Short weeks, but there are weeks. I told them at the gate and nobody cheered. They just went back in."
moment-arc-plant-scare = "Full weeks from here on. I've had members cry on me in that parking lot, and this time it was the good kind."
moment-arc-plant-answered = "They locked the gate and I stayed to see it. There's money to tide people over. That's more than my father's plant got."
moment-arc-plant-closed = "They locked the gate, and somebody asked me what time to come in tomorrow. Habit. I didn't have an answer."
moment-arc-recount-confirmed = "I asked them to count it again, and they did, and here we are. I'll say it once. I lost."
moment-arc-recount-overturned = "The same ballots, out of the same boxes. I'd like to know what they were looking at the first time."
moment-arc-recount-rerun = { $overturned ->
        [yes] "They made people vote twice, and the second time people got it right. I would say that."
       *[no] "I've now lost the same race twice. I don't recommend it."
    }
moment-arc-recovery-rebuilt = "The last of them are home. I stood in the road last night and counted the lights."
moment-arc-recovery-patched = "It's patched. Tarps and favors, mostly. You can tell from the road who had insurance."
moment-arc-recovery-hollowed = "They found somewhere else. I don't blame them. I've still got their keys in a jar."
moment-arc-rents-relieved = "I unpacked the boxes last night. That's all. I wanted somebody to know."
moment-arc-rents-tided = "It's a line in a budget. I've read it four times. I've never been in a budget before."
moment-arc-rents-eased = "The people upstairs signed for another year. You'd be amazed how loud good news is through a ceiling."
moment-arc-rents-priced-out = "The moving van couldn't get down our street for the other moving van."
moment-arc-sinkhole-settled = "The company's paying. They sent somebody to say sorry, and he wouldn't stand on the road."
moment-arc-sinkhole-moved = "Firm ground, and the bill's on everybody's property tax. I've had looks in the store."
moment-arc-sinkhole-filled = "They filled it. I still drive around it. Everyone on the street does."
moment-arc-sinkhole-condemned = "I still get mail at a house I can't walk up to. The carrier leaves it on the fence."
moment-arc-strike-settled = "Half. I've got members who say I sold them out, and members who can pay the rent. Some of them are both."
moment-arc-strike-won = "In full. I had them read it to me twice. Come by the gate. They'll want to shake somebody's hand."
moment-arc-strike-broken = "They went back in this morning and nobody looked at me. We'll ask again. We always ask again."
moment-arc-institution-restored = "I've got the key back on my ring. It's heavier than I remember."
moment-arc-institution-spared = "It's off the list. Nobody saved it, they tell me. The books got better. I'll take it."
moment-arc-institution-volunteers = "You're on the roster for Thursday. Bring your own cup. We're down to three."
moment-arc-institution-closed = "They let me take the clock off the wall. It's in my kitchen now, and it still runs four minutes fast."
moment-arc-water-cleaner = "I took a sample on my way in. It's the clearest one since I started."
moment-arc-water-exposed = "I've been saying it for years in letters nobody answered. It took a headline."
moment-arc-water-muddied = "I'll keep taking samples. One day somebody will want to know when it started."
