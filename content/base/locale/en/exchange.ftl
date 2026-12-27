## Exchange scenes (DEC-112; docs/design/EXCHANGE_SCENES.md §9.3).
##
## The engine names every key here and gives its arguments; it writes no
## sentence. A scene's own keys start with its `text` prefix
## (`exchange-debate`):
##   <text>-prompt-<source>-<1..3>   what the other side puts to the player
##   <text>-say-<kind>-<1..2>        the player's line, first person
##   <text>-reply-<kind>             the other side's answer to that kind
##   <text>-result-<outcome>         how it ended, in the event log
##   <text>-headline-<outcome>       the paper's headline
##   <text>-open, -left, -offer      turning up, walking out, the day it is on
## The shared set (`exchange-*` with no scene) is the screen's own: labels,
## costs and risks, locked lines, how the room took it.
##
## Register: a prompt is one or two spoken sentences with a fact in them, at
## most 140 characters. A line of the player's is first person and short, at
## most 120. A label is at most 60.
##
## Arguments: the cast by role (`$rival`, `$hall`, `$chair`, `$backer`,
## `$ally`); `$law`, `$promise`, `$fact`, `$worry` (the text of the key the
## engine names: a worry reads mid-sentence, "the rent"); `$group` (an area's
## name); `$other` and `$second` (who is across, who speaks for you); `$n`,
## `$of`, `$round`; `$clock_day` and `$clock_month` (the scene's day).

## The shared set: labels (one a kind of line).
exchange-label-record = { $record ->
        [works] Answer with the public works you opened: { $law }
        [vote_for] Answer with your vote for { $law }
        [vote_against] Answer with your vote against { $law }
        [kept] Answer with a promise kept: { $promise }
        [crisis] Answer with how you met { $crisis }
        [new] Answer with your new law: { $law }
        [bill] Answer with your bill: { $law }
       *[law] Answer with your record: { $law }
    }
## What kind of line it is, in a word or two, under the words said.
exchange-kind-record = Your record
exchange-kind-heard = What you heard
exchange-kind-turn = Turn it on them
exchange-kind-promise = A promise
exchange-kind-act = A new bill
exchange-kind-own = Own it
exchange-kind-deny = Deny it
exchange-kind-offer = An offer
exchange-kind-second = Someone speaks for you
exchange-kind-proof = Your evidence
exchange-kind-pass = Move on
exchange-kind-stance = Where you stand
exchange-kind-figures = The figures
exchange-kind-pivot = Change the subject
exchange-label-heard = { $part ->
        [class] What you heard from { $class } in { $group }
       *[place] What you heard in { $group }
    }
exchange-label-stance = Say where you stand on { $worry }
exchange-label-figures = { $where ->
        [hood] The figures on { $worry }: { $group } has it worst
       *[room] Give them the figures on { $worry }
    }
exchange-label-turn = { $fault ->
        [vote] Turn it on their vote on { $law }
        [story] Turn it on the story about { $other }
        [secret] Turn it on what you know about { $other }
       *[record] Turn it on their thin record
    }
exchange-label-promise = { $answered ->
        [yes] Promise it now: { $promise }, by { $answer }
       *[no] Promise it now: { $promise }
    }
exchange-label-pivot = Bring it back to { $worry }
exchange-label-act = Say you will introduce it: { $law }
exchange-label-own = Own it
exchange-label-deny = Deny it
exchange-label-offer = { $on_table ->
        [yes] Put it on the table: { $offer }
       *[other] Stay for every question
    }
exchange-label-second = Let { $second } speak for you
exchange-label-proof = Show them
exchange-label-pass = Move on

## The locked line: one a round, and always a route to it.
exchange-locked-record = Answer with your record: a law of yours in force would speak for you here.
exchange-locked-record-worry = Answer with your record: a law of yours on { $worry }, a vote cast on it, or a promise kept would speak for you here.
exchange-locked-heard = What you heard on the doorstep: someone who knows { $group } could tell you what it worries about.
exchange-locked-turn-unknown = Turn it on their record: the paper's clippings would tell you where { $other } stands.
exchange-locked-turn-nothing = Turn it on their record: there is nothing on { $other } that would stand up.
exchange-locked-promise = Promise it now: you have no promise left to give this campaign.
exchange-locked-act = Say you will introduce it: a post that drafts bills would let you.
exchange-locked-second = Let someone speak for you: someone with a name in town might, if you asked first.
exchange-locked-proof = Show them: you would need something in your hand.

## Costs, risks and notes. Always shown, always exact.
exchange-cost-promise = A promise, { $n } of { $of } this campaign. Breaking it costs more than keeping it gains.
exchange-cost-remembers = It sours { $other } on you, past tonight.
exchange-cost-aired = Once said, it is out. The paper will make a story of it.
exchange-cost-draft = A draft goes in under your name.
exchange-cost-retires = They cannot use it against you again tonight.
exchange-cost-standing = Costs { $n } Standing.
exchange-cost-denial = A denial on the record. If it comes apart, it comes apart in public.
exchange-cost-slot = Costs a second slot tonight.
exchange-cost-second = { $second } spends their name on you, and will mind if you lose.
exchange-cost-public = What you show is public from now on.
exchange-cost-table = Only if you shake on it. Nothing happens unless a deal is struck.
exchange-cost-vote = { $bind ->
        [seat] Your seat leans against this bill. Declaring for it costs approval there.
        [party] Your party's line is against this bill. Voting for it costs Standing.
       *[promise] A promise you made forbids this vote. Casting it breaks the promise.
    }
exchange-risk-secondhand = You have this second-hand. It may not stand up.
exchange-risk-slip = On the record: a { $pct }% chance it comes out wrong.
exchange-risk-record = Your record on this is thin. It may not stand up.
exchange-risk-stance = Your record says otherwise (votes or broken promises: { $n }). It may not stand up.
exchange-risk-word = It rests on your word: as good as your name for keeping it.
exchange-risk-figures = People here feel it less than the figures say. It may not land.
exchange-risk-dodge = { $other } may call it a dodge.
exchange-note-votes = You have the votes for it.
## What a law of the player's has done, in its own measure (`$effect`: the
## ledger reading; `$amount`: its amount, rounded; `$money`: a sum paid, at
## today's prices, in the game's money format).
exchange-note-record-early = { $record ->
        [bill] It is not law yet, so it counts for less than a law that is working.
       *[new] It has nothing to show yet, so it counts for less than a law that is working.
    }
exchange-note-record-early-short = { $record ->
        [bill] Not law yet
       *[new] Nothing to show yet
    }
exchange-note-record-effect = { $effect ->
        [homes_added] It has added { $amount } homes so far.
        [homes_building] It has { $amount } homes being built.
        [rent_held_pct] It holds rents { $amount }% below where they would be.
        [jobs_added] It has added { $amount } jobs.
        [service_gain_pct] It has improved the service by { $amount }%.
        [repairs_added_pct] It pays for another { $amount }% of the repairs the streets need.
        [damage_reduction_pct] It cuts flood damage by { $amount }%.
        [paid_per_person] It has paid about { $money } to each person it covers so far.
        [low_income_added_pct] It has raised low incomes by { $amount }%.
       *[other] It is doing its work.
    }
exchange-note-record-effect-short = { $effect ->
        [homes_added] { $amount } homes added
        [homes_building] { $amount } homes being built
        [rent_held_pct] Rents held { $amount }% lower
        [jobs_added] { $amount } jobs added
        [service_gain_pct] Service { $amount }% better
        [repairs_added_pct] { $amount }% more street repairs
        [damage_reduction_pct] Damage cut { $amount }%
        [paid_per_person] { $money } paid per person
        [low_income_added_pct] Low incomes up { $amount }%
       *[other] In force
    }
exchange-note-cools = It cools the room.

## How the room took it.
exchange-room-well = The room is with you on that.
exchange-room-some = Some of the room nods.
exchange-room-flat = The room gives you nothing back.
exchange-room-badly = You can hear the room turn.
exchange-room-failed = It does not stand up, and the room knows it.

## The audience strip and the result card.
exchange-group-elsewhere = elsewhere
exchange-class-0 = lower incomes
exchange-class-1 = middle incomes
exchange-class-2 = higher incomes
exchange-answer-yes = They have an answer to this.
exchange-answer-no = They have no answer to this.
exchange-answer-maybe = They may have an answer to this.
exchange-outcome-won = Won
exchange-outcome-split = Split
exchange-outcome-lost = Lost
exchange-outcome-absent = Empty chair

## A time skip stops when a scene opens.
exchange-interrupt = You are expected somewhere. If you skip past the day, your chair is empty.

## A round in the event log and in "Why?".
## `$room`: how the room took it (`well`, `some`, `flat`, `badly`;
## empty in a round recorded before it was kept); `$strength`: `weak`,
## `fair`, `strong`; `$answered`: the other side had an answer to it.
event-arc-exchange-round = { $stood ->
        [no] Round { $round }: your line did not stand up, and the room knew it.
       *[yes] Round { $round }: { $strength ->
            [weak] a weak answer
            [strong] a strong answer
            [fair] a fair answer
           *[other] you said your piece
        }; { $room ->
            [well] the room was with you
            [some] some of the room nodded
            [badly] the room turned against you
            [flat] the room gave you nothing back
           *[other] it stood
        }{ $answered ->
            [yes] , and the other side had an answer ready.
           *[no] .
        }
    }
## What decided a scene ("Why?" on its result), most telling first.
exchange-decided-unprepared = You came unprepared: no rehearsal, no backing, nothing read up on the other side.
exchange-decided-prepared = Your preparation paid off.
exchange-decided-weak_lines = { $n ->
        [one] You had one weak answer, and it showed.
       *[other] { $n } of your answers were weak, and it showed.
    }
exchange-decided-strong_lines = Your answers were strong.
exchange-decided-answered = { $n ->
        [one] The other side had an answer ready for one of your lines.
       *[other] The other side had answers ready for { $n } of your lines.
    }
exchange-decided-fell = { $n ->
        [one] One of your lines did not stand up.
       *[other] { $n } of your lines did not stand up.
    }
exchange-decided-unanswered = { $n ->
        [one] One round went unanswered.
       *[other] { $n } rounds went unanswered.
    }
exchange-decided-room_with = The room ended up with you.
exchange-decided-room_against = The other side won the room.
exchange-decided-room_still = The room did not move.
exchange-decided-approval = { $pts ->
        [0] Their approval of you did not move.
       *[other] Their approval of you moved { $pts } points (net approval, as the Notebook shows it).
    }
ui-why-decided = What decided it
event-arc-exchange-unanswered = Round { $round } went unanswered.

## The debate (arc.rival, the showdown).
exchange-debate-offer = { $rival } has called a debate at { $hall }, to be held before { $clock_month } { $clock_day }. If you have not come by then, your chair stays empty.
exchange-debate-open = You take your place at { $hall }. { $rival } is across from you, and the room is full.
exchange-debate-left = You walked out of { $hall } before it was over.

## The rival's prompts. Three wordings each; the engine draws one.
exchange-debate-prompt-broken_promise-1 = "'{ $promise }.' Your words, on your flyer. Tell this hall what became of them."
exchange-debate-prompt-broken_promise-2 = "You stood up and promised: '{ $promise }'. It did not happen. Why believe the next one?"
exchange-debate-prompt-broken_promise-3 = "'{ $promise }.' People here kept the flyer. When did you stop meaning it?"
exchange-debate-prompt-vote_against_lean-1 = "You voted on { $law }. Ask { $group } what that vote did for them."
exchange-debate-prompt-vote_against_lean-2 = "{ $group } wanted one thing from you on { $law }, and you gave them the other."
exchange-debate-prompt-vote_against_lean-3 = "When { $law } came up, { $group } watched how you voted. They remember."
exchange-debate-prompt-failed_law-1 = { $law_state ->
        [in_force] "{ $law } was yours. It is on the books, so tell us: what did anyone get from it?"
       *[ended] "{ $law } was yours. Where is it now, and what did anyone get from it?"
    }
exchange-debate-prompt-failed_law-2 = "You put your name to { $law }. Name one street that is better for it."
exchange-debate-prompt-failed_law-3 = { $law_state ->
        [in_force] "{ $law } was meant to be your answer. It is in force, and it has done less than you said."
       *[ended] "{ $law } was meant to be your answer. It never got going, and people are still waiting."
    }
exchange-debate-prompt-thin_record-1 = "What have you done? I have looked. There is a name on a door and very little behind it."
exchange-debate-prompt-thin_record-2 = "You ask for votes on your record. So read it out. It will not take us long."
exchange-debate-prompt-thin_record-3 = "People in this hall work for a living. What have you done with your time?"
exchange-debate-prompt-scandal-1 = "The paper has been full of it: { $fact }. This hall is owed an answer tonight."
exchange-debate-prompt-scandal-2 = "Before anything else, there is the story about { $fact }. Is it true?"
exchange-debate-prompt-scandal-3 = "You would like us to forget { $fact }. Nobody here has."
exchange-debate-prompt-hidden_fact-1 = "There is something this hall has not been told. It concerns you, and { $fact }."
exchange-debate-prompt-hidden_fact-2 = "I would rather have left this alone. People should hear about { $fact } before they vote."
exchange-debate-prompt-hidden_fact-3 = "Ask why your candidate has never mentioned { $fact }. I can tell you why."
exchange-debate-prompt-absent-1 = "This campaign has put questions to you, and you let them pass. Why should tonight be different?"
exchange-debate-prompt-absent-2 = "People came to you these last weeks and went away with nothing. They are in this hall."
exchange-debate-prompt-absent-3 = "You have had your chances to speak up this campaign. You were busy, I hear."
exchange-debate-prompt-governing_record-1 = "Your party runs this town. Go to { $group } and ask how that is working out."
exchange-debate-prompt-governing_record-2 = "You cannot stand apart from your own side. { $group } knows who has been in charge."
exchange-debate-prompt-governing_record-3 = "What is wrong in { $group } went wrong with your people in the chairs."
exchange-debate-prompt-crisis_record-1 = "Remember { $crisis }? This town does. Name the law you passed for it. You cannot, because there is none."
exchange-debate-prompt-crisis_record-2 = "When { $crisis } came, you were in that chair. What did you put on the books? Nothing."
exchange-debate-prompt-crisis_record-3 = "{ $crisis } is over, and nothing of yours came out of it. People here paid for that."
exchange-debate-prompt-their_record-1 = { $whose ->
        [voted] "On { $worry }, I can point at { $law }. I voted for it, and it is in force. What can you point at?"
       *[passed] "On { $worry }, I can point at { $law }. It is mine, and it is in force. What can you point at?"
    }
exchange-debate-prompt-their_record-2 = { $whose ->
        [voted] "Somebody had to do something about { $worry }, so I voted for { $law }. What have you done?"
       *[passed] "Somebody had to do something about { $worry }, so I brought in { $law }. What did you bring in?"
    }
exchange-debate-prompt-their_record-3 = { $whose ->
        [voted] "You will hear a lot about { $worry } tonight. When { $law } came up, I said yes. Ask my opponent what they did."
       *[passed] "You will hear a lot about { $worry } tonight. I passed { $law }. Ask my opponent what they passed."
    }
exchange-debate-prompt-their_stand-1 = "If you elect me, { $worry } is where I start. Let us hear where my opponent starts."
exchange-debate-prompt-their_stand-2 = "People here know where I stand on { $worry }. Where do you stand? Take your time."
exchange-debate-prompt-their_stand-3 = "{ $worry } is why I am standing up here at all. What is it to you, a line on a flyer?"
exchange-debate-prompt-top_worry-1 = "Let me ask what this room came to ask. On { $worry }: what have you done, and what will you do?"
exchange-debate-prompt-top_worry-2 = "Every hand I can see is up about { $worry }. What is your answer?"
exchange-debate-prompt-top_worry-3 = "One question keeps coming from the floor, and it is { $worry }. What do you say?"

## The player's lines. Two wordings each.
exchange-debate-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }, and I would again. Ask the people it was for."
        [vote_against] "I voted against { $law }, and I would again. Ask the people it would have hurt."
        [kept] "I said I would: { $promise }. I did it. You can check."
        [crisis] "When { $crisis } came, I put a law on the books, and it is doing its work."
        [new] "{ $law } is law now, and I wrote it. It is too new to show you much. Watch what it does."
        [bill] "The bill is already written: { $law }. It has my name on it, and I mean to see it through."
       [works] "{ $law } is open. I opened it. Go and see it working."
       *[law] "Look at { $law }. It is in force, it is mine, and it is doing its work."
    }
exchange-debate-say-record-2 = { $record ->
        [vote_for] "Look at how I voted on { $law }. I was for it, on the record, when it counted."
        [vote_against] "Look at how I voted on { $law }. I was against it, on the record, when it counted."
        [kept] "I made a promise, { $promise }, and I kept it. That is what my word is worth."
        [crisis] "Remember { $crisis }. I did not wait for it to pass. There is a law for it now, with my name on it."
        [new] "I did not only talk. { $law } passed, and it has my name on it. The work is just beginning."
        [bill] "Others talk. I wrote { $law }, and I put it forward. Hold me to it."
       [works] "Walk past { $law } on your way home. That is my record."
       *[law] "I will answer with what is on the books. { $law } is law because I carried it."
    }
exchange-debate-say-heard-1 = "I have stood on doorsteps in { $group }. What I heard there was { $worry }, every time."
exchange-debate-say-heard-2 = "{ $group } told me what keeps it awake: { $worry }. I listened, and I am here."
exchange-debate-say-turn-1 = "Since records are the subject: { $other }, shall we read yours?"
exchange-debate-say-turn-2 = "{ $other } has a record too. It is shorter than the speeches."
exchange-debate-say-stance-1 = "Let me say where I stand on { $worry }: beside the people who live with it."
exchange-debate-say-stance-2 = "I care about { $worry }. Nobody had to write that on a card for me."
exchange-debate-say-promise-1 = "Then hold me to this, in front of everyone: { $promise }."
exchange-debate-say-promise-2 = "Write it down. { $promise }. You can count the days."
exchange-debate-say-act-1 = "I will table { $law } myself. The draft goes in this week."
exchange-debate-say-act-2 = "Talk costs nothing. { $law } will be on the clerk's desk with my name on it."
exchange-debate-say-own-1 = "That is true, and it is on me. I got it wrong."
exchange-debate-say-own-2 = "I will not dress it up. It happened, and I answer for it."
exchange-debate-say-second-1 = "You have heard enough from me. { $second } asked to say a word."
exchange-debate-say-second-2 = "Do not take my word for it. { $second } knows this town better than either of us."
exchange-debate-say-pass-1 = "I have said what I have to say on that. Next question."
exchange-debate-say-pass-2 = "We could go around on that all night. Let us move on."

## The rival's answers, where they hold one.
exchange-debate-reply-record = { $record ->
        [vote_for] "A vote is easy. Ask the people { $law } left worse off."
        [vote_against] "Voting no is easy. What did you put in its place?"
        [kept] "One promise kept. Shall we count the others?"
        [crisis] "A law after the fact. People paid before it came."
        [new] "It passed. And what has it done for anyone in this hall so far?"
        [bill] "A bill is a piece of paper. What has it done for anyone?"
       [works] "Opened, and paid for by whom?"
       *[law] "And who paid for it? Ask the people { $law } left worse off."
    }
exchange-debate-reply-promise = "Another promise. This hall has heard your promises before."
exchange-debate-reply-turn = "You would know. Your own record has the same hole in it."
exchange-debate-reply-act = "You have had years in that chair. Now there is a draft?"
exchange-debate-reply-second = "A kind word from a friend. { $second } does not live where these people live."

## How it ended: the event log's line and the paper's headline.
exchange-debate-result-won = You took the debate at { $hall }. { $rival } left before the chairs were stacked.
exchange-debate-result-split = The debate at { $hall } ended even. You won some of the room and lost the rest.
exchange-debate-result-lost = The debate at { $hall } went to { $rival }.
exchange-debate-result-absent = { $rival } debated an empty chair at { $hall }. You were not there.
exchange-debate-headline-won = Debate at { $hall }: a clear win over { $rival }
exchange-debate-headline-split = Debate at { $hall } splits the room
exchange-debate-headline-lost = { $rival } takes the debate at { $hall }
exchange-debate-headline-absent = { $rival } debates an empty chair at { $hall }
# The other side's last word, to the player's face (DEC-121).
exchange-debate-closing-won = "Enjoy it. It's one hall. There are a lot of doors between here and the vote."
exchange-debate-closing-split = "Call it even. My people will say I won, and yours will say you did."
exchange-debate-closing-lost = "You turned up. I'll give you that. Plenty wouldn't have."

## Preparing for it (the showdown's other beats).
talk-arc-rival-rehearse = Ask for a rehearsal before the debate
talk-arc-rival-rehearse-say = "Play { $rival } for an hour. Hit me with whatever they will."
talk-arc-rival-rehearse-yes = "Sit down, then. First question: what have you done? No, slower. Again."
talk-arc-rival-rehearse-no = "I have not the time this week. Ask me when we know each other better."
talk-arc-rival-backer = Ask them to speak for you at the debate
talk-arc-rival-backer-say = "Would you say a word for me at { $hall }? They listen to you there."
talk-arc-rival-backer-yes = "I will stand up and say it. Do not make me regret it."
talk-arc-rival-backer-no = "My name is all I have around here. I am not lending it yet."
visit-arc-rival-cuttings = Read the clippings on your rival
outcome-arc-rival-cuttings = You went through the clippings on { $rival } at { $paper }: every vote and every quote, back to the start.

## The screen (task X2): how a group leans, how it moved, its name.
exchange-lean-against-2 = Firmly against you
exchange-lean-against-1 = Leaning against you
exchange-lean-even = Undecided
exchange-lean-with-1 = Leaning your way
exchange-lean-with-2 = Firmly with you
exchange-lean-unknown = Not known how they lean
exchange-moved-with-much = Moved well your way
exchange-moved-with = Moved a little your way
exchange-moved-none = Barely moved
exchange-moved-against = Moved a little against you
exchange-moved-against-much = Moved well against you
exchange-group-named = { $name }
exchange-group-class = { $name }, { $class }
exchange-group-community = { $name }, { $community }

## The debate's name on Today and on the arc's sheet.
exchange-debate-title = The debate with { $rival } at { $hall }

## Short forms of the costs and notes, for a line's tags on the screen.
exchange-cost-promise-short = Promise, { $n } of { $of }
exchange-cost-remembers-short = Makes an enemy
exchange-cost-aired-short = Goes public
exchange-cost-draft-short = Drafts a bill
exchange-cost-standing-short = −{ $n } Standing
exchange-cost-denial-short = On the record
exchange-cost-slot-short = Second slot
exchange-cost-second-short = Spends their name
exchange-cost-public-short = Goes public
exchange-cost-table-short = Only with a deal
exchange-cost-vote-short = { $bind ->
        [seat] Costs your seat
        [party] Against your party
       *[promise] Breaks a promise
    }
exchange-risk-secondhand-short = Second-hand
exchange-risk-slip-short = { $pct }% slip
exchange-risk-record-short = Thin record
exchange-risk-stance-short = Record says otherwise
exchange-risk-figures-short = Figures disputed
exchange-risk-word-short = On your word
exchange-risk-dodge-short = May read as a dodge

## The meeting after the water (arc.flood, the meeting): the floor, in the
## organizer's voice. Arguments beside the shared set: `$organiser`, `$hall`,
## `$hood`.
exchange-flood-title = The meeting about the flood at { $hall }
exchange-flood-offer = { $organiser } has called a meeting at { $hall }, to be held before { $clock_month } { $clock_day }. People from { $hood } will be there, with or without you.
exchange-flood-open = You come into { $hall }. Every chair is taken, people are standing at the back, and { $organiser } has the floor.
exchange-flood-left = You left { $hall } with hands still up.
exchange-flood-prompt-absent-1 = "We asked for help these last weeks, and some of it never came. Where were you?"
exchange-flood-prompt-absent-2 = "People in this room waited on an answer from you, and did not get one."
exchange-flood-prompt-absent-3 = "You have been hard to find since the water came. Why should tonight be different?"
exchange-flood-prompt-broken_promise-1 = "'{ $promise }.' You said it. What happened to it?"
exchange-flood-prompt-broken_promise-2 = "You promised us '{ $promise }'. We are still waiting."
exchange-flood-prompt-broken_promise-3 = "'{ $promise }.' People here remember you saying it. Do you?"
exchange-flood-prompt-governing_record-1 = "Your side runs things around here. Ask { $group } how that has gone since the water came."
exchange-flood-prompt-governing_record-2 = "{ $group } has watched your people in charge, and has not liked what it saw."
exchange-flood-prompt-governing_record-3 = "What is wrong in { $group } went wrong with your side in the chairs."
exchange-flood-prompt-failed_law-1 = "{ $law } was yours. What has it done for anyone in this room?"
exchange-flood-prompt-failed_law-2 = "You put your name to { $law }. Name one house in { $hood } it helped."
exchange-flood-prompt-failed_law-3 = { $law_state ->
        [in_force] "{ $law } was meant to be the answer. It is law, and this room has barely felt it."
       *[ended] "{ $law } was meant to be the answer. It never came."
    }
exchange-flood-prompt-top_worry-1 = "Since the water, people here have one thing on their minds, and it is { $worry }. What will you do?"
exchange-flood-prompt-top_worry-2 = "There are hands up all over on { $worry }. What is your answer?"
exchange-flood-prompt-top_worry-3 = "The question from the floor is { $worry }. What do you say to { $hood }?"
exchange-flood-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }, and I would again. Ask the people it was for."
        [vote_against] "I voted against { $law }, and I would again. Ask the people it would have hurt."
        [kept] "I said I would: { $promise }. I did it. You can check."
        [crisis] "When { $crisis } came, I put a law on the books, and it is doing its work."
        [new] "{ $law } is law now, and I wrote it. You will not have seen much of it yet. You will."
        [bill] "I have put a bill forward: { $law }. It has my name on it, and I mean to see it through."
       [works] "{ $law } is open, and it is mine. It was built for nights like that one."
       *[law] "{ $law } is in force, and I carried it. It is doing its work here."
    }
exchange-flood-say-record-2 = { $record ->
        [vote_for] "Look at how I voted on { $law }. I was for it, on the record, when it counted."
        [vote_against] "Look at how I voted on { $law }. I was against it, on the record, when it counted."
        [kept] "I made a promise, { $promise }, and I kept it. That is what my word is worth."
        [crisis] "Remember { $crisis }. I did not wait for it to pass. There is a law for it now, with my name on it."
        [new] "I got { $law } passed. It is new, and I will be here while it takes hold."
        [bill] "I have written { $law } and put it forward. I did not wait to be asked."
       [works] "Go and look at { $law }. I opened it, and it is working."
       *[law] "I will answer with what is on the books: { $law }."
    }
exchange-flood-say-heard-1 = "I have stood on doorsteps in { $group }. What I heard was { $worry }, every time."
exchange-flood-say-heard-2 = "{ $group } told me what keeps it up at night: { $worry }. I listened."
exchange-flood-say-act-1 = "I will table { $law } myself. The draft goes in this week."
exchange-flood-say-act-2 = "{ $law } will be on the desk with my name on it before the month is out."
exchange-flood-say-own-1 = "That is true, and it is on me. I should have done better by you."
exchange-flood-say-own-2 = "I will not dress it up. It happened, and I answer for it."
exchange-flood-say-offer-1 = "I am not going anywhere tonight. I will stay until the last hand goes down."
exchange-flood-say-offer-2 = "Ask me anything. I will be here until everyone has had their say."
exchange-flood-say-pass-1 = "I have said what I can say on that. Next question."
exchange-flood-say-pass-2 = "We could go around on that all night. Let us take the next one."
exchange-flood-reply-record = { $record ->
        [new] "It passed. We have not seen a thing from it down here."
        [bill] "A bill. We have had bills. We want a date."
       *[law] "And who got the money from it? Not the streets that flooded."
    }
exchange-flood-reply-act = "A draft. We have had drafts. We want a date."
exchange-flood-result-won = The meeting at { $hall } went your way. People from { $hood } left talking about what you said.
exchange-flood-result-split = The meeting at { $hall } ended with half the room behind you and half still angry.
exchange-flood-result-lost = The meeting at { $hall } went against you. { $organiser } closed it with the questions still coming.
exchange-flood-result-absent = The meeting at { $hall } went ahead without you. { $organiser } told the room you had been asked.
exchange-flood-headline-won = Meeting at { $hall }: { $hood } gets its answers
exchange-flood-headline-split = Mixed night at { $hall } as { $hood } presses for repairs
exchange-flood-headline-lost = Angry meeting at { $hall }: { $hood } not satisfied
exchange-flood-headline-absent = Empty chair at { $hall } as { $hood } asks for answers
# The other side's last word, to the player's face (DEC-121).
exchange-flood-closing-won = "That's the first straight answer this hall has had since the water went down. Now I'll hold you to it."
exchange-flood-closing-split = "Some of them want to believe you. Come back when there's something to show them."
exchange-flood-closing-lost = "They've been angry since the water came in. Tonight there was somebody to be angry at."

## The members' meeting (arc.plant_closure, the hall): the floor, in the
## steward's voice. Arguments beside the shared set: `$steward`, `$owner`,
## `$hall`, `$hood`.
exchange-plant-title = The members' meeting at { $hall }
exchange-plant-offer = { $steward } has called the members to { $hall }, to meet before { $clock_month } { $clock_day }. If you have not come by then, they will notice.
exchange-plant-open = You come into { $hall }. The members fill the chairs in their work clothes, and { $steward } has the floor.
exchange-plant-left = You left { $hall } before the members had finished with you.
exchange-plant-prompt-absent-1 = "We asked you to stand with us these last weeks. We looked for you, and you were not there."
exchange-plant-prompt-absent-2 = "People in this hall waited on a word from you, and got nothing."
exchange-plant-prompt-absent-3 = "You kept away while the notice was up. Why come now?"
exchange-plant-prompt-broken_promise-1 = "'{ $promise }.' Your words. Tell the members what became of them."
exchange-plant-prompt-broken_promise-2 = "You promised '{ $promise }'. People in this hall kept the flyer."
exchange-plant-prompt-broken_promise-3 = "'{ $promise }.' Why should anyone here believe the next one?"
exchange-plant-prompt-governing_record-1 = "Your side has run things around here while the orders dried up. Ask { $group } how that went."
exchange-plant-prompt-governing_record-2 = "{ $group } has watched your people in charge. A notice on the gate is what it got."
exchange-plant-prompt-governing_record-3 = "What has gone wrong in { $group } went wrong with your side in the chairs."
exchange-plant-prompt-failed_law-1 = "{ $law } was yours. What did it do for anyone with a job to lose?"
exchange-plant-prompt-failed_law-2 = "You put your name to { $law }. Name one job it kept."
exchange-plant-prompt-failed_law-3 = "{ $law } was meant to be the answer. The notice went up anyway."
exchange-plant-prompt-top_worry-1 = "The members want to know one thing, and it is { $worry }. What will you do about it?"
exchange-plant-prompt-top_worry-2 = "Every hand here is up about { $worry }. What is your answer?"
exchange-plant-prompt-top_worry-3 = "The question from the floor is { $worry }. What do you say to people who may be out of work soon?"
exchange-plant-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }, and I would again. Ask the people it was for."
        [vote_against] "I voted against { $law }, and I would again. Ask the people it would have hurt."
        [kept] "I said I would: { $promise }. I did it. You can check."
        [crisis] "When { $crisis } came, I put a law on the books, and it is doing its work."
        [new] "{ $law } is law now, and I wrote it. It is new. Give it a chance to reach this gate."
        [bill] "I have put a bill forward: { $law }. It has my name on it, and I mean to see it through."
       [works] "{ $law } is open, and I opened it. That is work this town can see."
       *[law] "{ $law } is in force, and I carried it. It is there for people in this hall."
    }
exchange-plant-say-record-2 = { $record ->
        [vote_for] "Look at how I voted on { $law }. I was for it, on the record, when it counted."
        [vote_against] "Look at how I voted on { $law }. I was against it, on the record, when it counted."
        [kept] "I made a promise, { $promise }, and I kept it. That is what my word is worth."
        [crisis] "Remember { $crisis }. I did not wait for it to pass. There is a law for it now, with my name on it."
        [new] "I got { $law } passed. It has not done its work yet, and I will not pretend it has."
        [bill] "I have written { $law } and put it forward. I did not wait to be asked."
       [works] "I did not just talk about jobs. { $law } is open."
       *[law] "I will answer with what is on the books: { $law }."
    }
exchange-plant-say-heard-1 = "I have stood on doorsteps in { $group }. What I heard was { $worry }, every time."
exchange-plant-say-heard-2 = "{ $group } told me what keeps it up at night: { $worry }. I listened."
exchange-plant-say-act-1 = "I will table { $law } myself. The draft goes in this week."
exchange-plant-say-act-2 = "{ $law } will be on the desk with my name on it before the notice runs out."
exchange-plant-say-own-1 = "That is true, and it is on me. I should have done better by you."
exchange-plant-say-own-2 = "I will not dress it up. It happened, and I answer for it."
exchange-plant-say-offer-1 = "I am not going anywhere tonight. I will stay until the last hand goes down."
exchange-plant-say-offer-2 = "Ask me anything. I will be here until every member has had their say."
exchange-plant-say-pass-1 = "I have said what I can say on that. Next question."
exchange-plant-say-pass-2 = "We could go around on that all night. Let us take the next one."
exchange-plant-reply-record = "That is on paper. The notice is on the gate."
exchange-plant-reply-act = "A draft will not keep the line running past the date."
exchange-plant-result-won = The members at { $hall } heard you out, and some of them clapped. { $steward } shook your hand at the door.
exchange-plant-result-split = The meeting at { $hall } ended with some of the members behind you and the rest still angry.
exchange-plant-result-lost = The meeting at { $hall } went against you. { $steward } closed it while people were still shouting.
exchange-plant-result-absent = The members met at { $hall } without you. { $steward } told them you had been asked.
exchange-plant-headline-won = Meeting at { $hall }: the members hear a plan
exchange-plant-headline-split = Divided meeting at { $hall } over the closure notice
exchange-plant-headline-lost = Angry meeting at { $hall } over the closure notice
exchange-plant-headline-absent = Empty chair at { $hall } as the members meet over the closure
# The other side's last word, to the player's face (DEC-121).
exchange-plant-closing-won = "Some of them clapped. I've been doing this a long time, and they don't clap."
exchange-plant-closing-split = "They'll sleep on it. That's more than head office got."
exchange-plant-closing-lost = "Don't take it home with you. They've got a date on the gate and nobody else to shout at."

## The meeting at the hall (arc.zoning's turn): the neighbor who called it
## has the floor; the organizer may speak for the player.
exchange-zoning-title = The meeting about { $hood } at { $hall }
exchange-zoning-offer = { $neighbour } has called a meeting at { $hall } about the plans for { $hood }, to be held before { $clock_month } { $clock_day }. The street will be there.
exchange-zoning-open = You come into { $hall }. The drawings are pinned to a board at the front, the chairs are four deep, and { $neighbour } has the floor.
exchange-zoning-left = You left { $hall } with the drawings still on the board and hands still up.
exchange-zoning-prompt-absent-1 = "We wrote to you about these plans. We are still waiting for a reply."
exchange-zoning-prompt-absent-2 = "The builder has had your ear for weeks. The street has had nothing."
exchange-zoning-prompt-absent-3 = "You have not been down our road once since the drawings went up. Why tonight?"
exchange-zoning-prompt-broken_promise-1 = "'{ $promise }.' You said that. Does it hold when a builder comes knocking?"
exchange-zoning-prompt-broken_promise-2 = "You promised '{ $promise }'. We are still waiting on it, and now this."
exchange-zoning-prompt-broken_promise-3 = "'{ $promise }.' People in this hall remember. Why believe you about the plans?"
exchange-zoning-prompt-governing_record-1 = "Your side has made the rules here for years. Ask { $group } what that did for the rents."
exchange-zoning-prompt-governing_record-2 = "{ $group } has watched your people in charge, and now this lands on its doorstep."
exchange-zoning-prompt-governing_record-3 = "What is wrong in { $group } went wrong with your side making the rules."
exchange-zoning-prompt-failed_law-1 = "{ $law } was yours. Did it build one home anyone here can afford?"
exchange-zoning-prompt-failed_law-2 = "You put your name to { $law }. Show me the street it helped."
exchange-zoning-prompt-failed_law-3 = "{ $law } was going to fix it. Now a builder says only four floors will."
exchange-zoning-prompt-top_worry-1 = "Before we talk about floors, the room wants an answer on { $worry }. What is yours?"
exchange-zoning-prompt-top_worry-2 = "Every other hand in here is up about { $worry }. What do you say to them?"
exchange-zoning-prompt-top_worry-3 = "The last question from the floor is { $worry }. What do you say to { $hood }?"
exchange-zoning-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }, and I would again. Ask the people it was for."
        [vote_against] "I voted against { $law }, and I would again. Ask the people it would have hurt."
        [kept] "I said I would: { $promise }. I did it. You can check."
        [crisis] "When { $crisis } came, I put a law on the books, and it is doing its work."
        [new] "{ $law } is law now, and I wrote it. It is too new to have changed your street. It will."
        [bill] "I have put a bill forward: { $law }. It has my name on it, and I mean to see it through."
       [works] "{ $law } is open, and I opened it. I build things here."
       *[law] "{ $law } is in force, and I carried it. It is already doing its work here."
    }
exchange-zoning-say-record-2 = { $record ->
        [vote_for] "Look at how I voted on { $law }. I was for it, on the record, when it counted."
        [vote_against] "Look at how I voted on { $law }. I was against it, on the record, when it counted."
        [kept] "I made a promise, { $promise }, and I kept it. That is what my word is worth."
        [crisis] "Remember { $crisis }. I did not wait for it to pass. There is a law for it now, with my name on it."
        [new] "I got { $law } passed. It has not done its work yet, and I will not pretend it has."
        [bill] "I have written { $law } and put it forward. I did not wait to be asked."
       [works] "Look at { $law }. It is open, it is mine, and it works."
       *[law] "I will answer with what is on the books: { $law }."
    }
exchange-zoning-say-heard-1 = "I walked { $group } with some of you. What I heard was { $worry }, from both sides of the road."
exchange-zoning-say-heard-2 = "{ $group } told me what keeps it up at night: { $worry }. I have not forgotten it."
exchange-zoning-say-act-1 = "I will table { $law } myself, and every word of it will be argued in public."
exchange-zoning-say-act-2 = "{ $law } goes in with my name on it. Read it before you vote against it."
exchange-zoning-say-own-1 = "You are right. Nobody asked this street first, and I should have."
exchange-zoning-say-own-2 = "I will not dress it up. You were left out of this, and that is on me."
exchange-zoning-say-offer-1 = "I will stay until every hand has gone down. Nobody goes home unheard tonight."
exchange-zoning-say-offer-2 = "Ask me anything about the plans. I am here until the last question."
exchange-zoning-say-second-1 = "{ $second } knows the waiting list better than I do. Let them tell you."
exchange-zoning-say-second-2 = "Do not take it from me. { $second } has the names of the families. Hear them."
exchange-zoning-say-proof-1 = "These are the drawings. Four floors, set back from the road, not ten. Look for yourselves."
exchange-zoning-say-proof-2 = "Here is what is actually planned. Pass it around: the floors, the yards, the share for local people."
exchange-zoning-say-pass-1 = "I have said what I can on that. Let us take the next question."
exchange-zoning-say-pass-2 = "We could argue that all night. Next hand."
exchange-zoning-reply-record = "That was on paper. The drawings on that board are not."
exchange-zoning-reply-act = "A bill. And who wrote it, the builder?"
exchange-zoning-reply-second = "Of course they want it. They are not the ones losing their light."
exchange-zoning-result-won = The meeting at { $hall } went your way. People from both sides of the road left talking about what you said.
exchange-zoning-result-split = The meeting at { $hall } ended with half the room behind you and the other half signing { $neighbour }'s petition.
exchange-zoning-result-lost = The meeting at { $hall } went against you. { $neighbour } closed it to applause.
exchange-zoning-result-absent = The meeting at { $hall } went ahead without you. { $neighbour } read out the letter you never answered.
exchange-zoning-headline-won = Packed meeting at { $hall } hears a way through on the { $hood } plans
exchange-zoning-headline-split = { $hood } divided as meeting at { $hall } argues over new homes
exchange-zoning-headline-lost = Angry meeting at { $hall }: { $hood } says no to the plans
exchange-zoning-headline-absent = Empty chair at { $hall } as { $hood } argues over the plans
# The other side's last word, to the player's face (DEC-121).
exchange-zoning-closing-won = "I still don't want it outside my window. But you said it to my face, and I'll tell people that."
exchange-zoning-closing-split = "I've got half the room on paper. I'll get the rest on their doorsteps."
exchange-zoning-closing-lost = "You heard them. Take that back to the members with you."

## The press interview (arc.verb_interview; EXCHANGE_SCENES §17): two people
## across a desk, the paper's readers as the room. Arguments beside the
## shared set: `$reporter`, `$paper`; `$matter` is `bill` when the player came
## about a bill (`$law`), else the worry the paper cares about (`$worry`).
exchange-interview-title = An interview with { $reporter } of { $paper }
exchange-interview-offer = { $reporter } has time for you at { $paper }.
exchange-interview-open = You sit down across the desk from { $reporter }. A recorder is on the desk between you, and it is running.
exchange-interview-left = You got up and left { $reporter } with the recorder still running.

exchange-interview-prompt-the_matter-1 = { $matter ->
        [bill] "You came to talk about { $law }. Tell our readers what it does, and who pays for it."
       *[worry] "Our readers write to us about { $worry } more than anything else. What are you doing about it?"
    }
exchange-interview-prompt-the_matter-2 = { $matter ->
        [bill] "{ $law }. Why this, and why now?"
       *[worry] "Let us start with { $worry }. People say nobody in charge is listening. Are you?"
    }
exchange-interview-prompt-the_matter-3 = { $matter ->
        [bill] "Sell me { $law } in a sentence. Our readers are busy people."
       *[worry] "The letters page is full of { $worry }. What do I tell those readers?"
    }
exchange-interview-prompt-scandal-1 = "Before we go on: { $fact }. Our readers want to know if it is true."
exchange-interview-prompt-scandal-2 = "I have to ask about { $fact }. Everyone else is."
exchange-interview-prompt-scandal-3 = "There is a story going around about { $fact }. Do you want to answer it here?"
exchange-interview-prompt-broken_promise-1 = "You said, and I quote: '{ $promise }.' What happened?"
exchange-interview-prompt-broken_promise-2 = "We ran your promise, '{ $promise }', on page one. Should we run a correction?"
exchange-interview-prompt-broken_promise-3 = "'{ $promise }.' Our readers remember it. Do you?"
exchange-interview-prompt-vote_against_lean-1 = "You voted on { $law }, and { $group } did not like how. Why should they trust you now?"
exchange-interview-prompt-vote_against_lean-2 = "{ $group } wanted the other vote on { $law }. Did you forget them?"
exchange-interview-prompt-vote_against_lean-3 = "Your vote on { $law }: was it for { $group }, or against them?"
exchange-interview-prompt-failed_law-1 = "{ $law } had your name on it. What became of it?"
exchange-interview-prompt-failed_law-2 = { $law_state ->
        [in_force] "Our readers would like to know why { $law } has done so little."
       *[ended] "Our readers would like to know why { $law } went nowhere."
    }
exchange-interview-prompt-failed_law-3 = "{ $law } was supposed to be your big idea. What went wrong?"
exchange-interview-prompt-crisis_record-1 = "When { $crisis } hit, what did you actually pass? I looked, and I found nothing."
exchange-interview-prompt-crisis_record-2 = "{ $crisis } is over. Is there one law of yours to show for it?"
exchange-interview-prompt-crisis_record-3 = "Our readers lived through { $crisis }. Where were you?"
exchange-interview-prompt-thin_record-1 = "Name one thing you have done in office. Take your time."
exchange-interview-prompt-thin_record-2 = "I went through our files on you. They are thin. Why is that?"
exchange-interview-prompt-thin_record-3 = "What would you put on your record so far, if we printed it in full?"
exchange-interview-prompt-top_worry-1 = "Our readers' biggest worry is { $worry }. What do you say to them?"
exchange-interview-prompt-top_worry-2 = "Let me ask about { $worry }. It is what people stop us in the street about."
exchange-interview-prompt-top_worry-3 = "On { $worry }: what is your plan, in plain words?"

exchange-interview-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }. It is in the minutes, and I would do it again."
        [vote_against] "I voted against { $law }. It is in the minutes, and I would do it again."
        [kept] "I said I would: { $promise }. It is done. Your readers can check."
        [crisis] "When { $crisis } hit, I put a law on the books. It is still doing its work."
        [new] "{ $law } has passed, and it is my law. Come back in a year and print what it did."
        [bill] "There is a bill, { $law }, and I wrote it. Print that, and print how it ends."
       [works] "{ $law } is open. I opened it. Send a photographer."
       *[law] "Print this: { $law } is in force, it is mine, and it is working."
    }
exchange-interview-say-record-2 = { $record ->
        [vote_for] "Look up my vote on { $law }. I was for it when it counted."
        [vote_against] "Look up my vote on { $law }. I was against it when it counted."
        [kept] "{ $promise }: I promised it and I delivered. Write that down."
        [crisis] "{ $crisis } is behind us, and the law I passed for it is not going anywhere."
        [new] "Write this down: { $law } is on the books. It is early, but it is real."
        [bill] "I have put { $law } forward. My name is on it, so your readers know whom to ask."
       [works] "Your readers can go and see { $law }. It is open, and it is mine."
       *[law] "You want results? { $law }. Go and see it for yourself."
    }
exchange-interview-say-heard-1 = "I have been to { $group }. They told me about { $worry }, and I wrote it down."
exchange-interview-say-heard-2 = "{ $group } talks to me about { $worry }. I am here because of them."
exchange-interview-say-stance-1 = "Where do I stand on { $worry }? With the people it hurts. That has not changed, and it will not."
exchange-interview-say-stance-2 = "I will be plain about { $worry }: I care about it, and I always have. Print that."
exchange-interview-say-figures-1 = { $where ->
        [hood] "The figures say it: { $group } has it worst on { $worry }. That is where I start."
       *[room] "The figures on { $worry } are not good. I have read them, and that is where I start."
    }
exchange-interview-say-figures-2 = { $where ->
        [hood] "Check your own paper's numbers. On { $worry }, { $group } is worst off."
       *[room] "Check your own paper's numbers on { $worry }. They are not good, and I know it."
    }
exchange-interview-say-pivot-1 = "That matters, but what I hear most about is { $worry }. Let me talk about that."
exchange-interview-say-pivot-2 = "Let me bring it back to { $worry }, because that is what your readers ask me about."
exchange-interview-say-act-1 = "I will put { $law } forward myself. You can print that."
exchange-interview-say-act-2 = "Here is my answer: { $law }. The draft goes in this week."
exchange-interview-say-own-1 = "You are right, and I got that wrong. I will not make excuses."
exchange-interview-say-own-2 = "That one is on me. I am sorry, and I mean it."
exchange-interview-say-deny-1 = "That is not true, and I will say so on the record."
exchange-interview-say-deny-2 = "Whoever told you that is wrong. Print my denial."
exchange-interview-say-pass-1 = "I will not comment on that. Next question."
exchange-interview-say-pass-2 = "No comment. Let us move on."

exchange-interview-reply-record = { $record ->
        [vote_for] "A vote is not the same as a result. What changed?"
        [vote_against] "Voting no is easy. What did you offer instead?"
        [kept] "One kept promise. Our readers will remember the others too."
        [crisis] "A law that came late. People paid in the meantime."
        [new] "It passed. Our readers will ask what it has done, and the answer is nothing yet."
        [bill] "A bill is not a law. What do our readers have today?"
       [works] "Opened, yes. Our readers will want to know what it cost."
       *[law] "On paper, maybe. Our readers have not felt it yet."
    }
exchange-interview-reply-act = "A draft is not a law. We will follow it, and we will see."

exchange-interview-result-won = The interview with { $reporter } went well. { $paper } will run it the way you said it.
exchange-interview-result-split = The interview with { $reporter } was mixed. { $paper } will print the good parts and the rest.
exchange-interview-result-lost = The interview with { $reporter } went badly. { $paper } has the quote it wanted.
exchange-interview-result-absent = The interview with { $reporter } never happened. { $paper } will say you were asked.
exchange-interview-headline-won = { $paper } interview: a confident answer on the record
exchange-interview-headline-split = { $paper } interview: some answers, some questions left
exchange-interview-headline-lost = { $paper } interview: no good answer on the record
exchange-interview-headline-absent = No answers: interview with { $paper } did not take place
# The other side's last word, to the player's face (DEC-121).
exchange-interview-closing-won = "That'll run the way you said it. I'll even spell your name right."
exchange-interview-closing-split = "I've got what I need. Some of it you'll like."
exchange-interview-closing-lost = "That last one was on the record. You did know we were on the record?"

## The town hall meeting (arc.verb_town_hall): the neighborhood's residents in
## the room, and one true question from the floor. Arguments beside the shared
## set: `$hood`, `$room`; `$floor` (optional: `$floor_cast`).
exchange-townhall-title = The public meeting at { $room }
exchange-townhall-offer = People from { $hood } are coming to { $room } to hear you.
exchange-townhall-open = { $floor_cast ->
        [yes] You stand up at the front of { $room }. The chairs are full of people from { $hood }, and { $floor } already has a hand up.
       *[no] You stand up at the front of { $room }. The chairs are full of people from { $hood }, and the first hand is already up.
    }
exchange-townhall-left = You left { $room } with the question still hanging.

exchange-townhall-prompt-broken_promise-1 = "You promised us '{ $promise }'. We are still waiting. Why?"
exchange-townhall-prompt-broken_promise-2 = "I have your flyer here. It says '{ $promise }'. What happened?"
exchange-townhall-prompt-broken_promise-3 = "'{ $promise }.' Those were your words. Did you mean them?"
exchange-townhall-prompt-vote_against_lean-1 = "You voted on { $law }. People like me in { $group } wanted the other way. Why?"
exchange-townhall-prompt-vote_against_lean-2 = "{ $group } is in this room. Tell us why you voted the way you did on { $law }."
exchange-townhall-prompt-vote_against_lean-3 = "On { $law }, whose side were you on? Not ours."
exchange-townhall-prompt-failed_law-1 = "{ $law } was yours. It did nothing for this neighborhood. Why?"
exchange-townhall-prompt-failed_law-2 = { $law_state ->
        [in_force] "You came here last time talking about { $law }. It passed. What has it done for us?"
       *[ended] "You came here last time talking about { $law }. Where is it?"
    }
exchange-townhall-prompt-failed_law-3 = "What did { $law } ever do for us?"
exchange-townhall-prompt-crisis_record-1 = "When { $crisis } hit us, where were you? What did you pass?"
exchange-townhall-prompt-crisis_record-2 = "We got through { $crisis } on our own. What did you do?"
exchange-townhall-prompt-crisis_record-3 = "{ $crisis } is over for you. It is not over for us. What will you do?"
exchange-townhall-prompt-the_matter-1 = { $matter ->
        [bill] "This meeting is about { $law }. What will it do for us, honestly?"
       *[worry] "Here in { $hood } we are worried about { $worry }. What are you going to do?"
    }
exchange-townhall-prompt-the_matter-2 = { $matter ->
        [bill] "We read about { $law }. Who pays for it, and who gains?"
       *[worry] "It is { $worry }, every single day. When does it get better?"
    }
exchange-townhall-prompt-the_matter-3 = { $matter ->
        [bill] "{ $law }: should we be for it or against it? Tell us straight."
       *[worry] "Everyone in this room could tell you about { $worry }. What is your answer?"
    }

exchange-townhall-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }, for people like you. I would vote that way again."
        [vote_against] "I voted against { $law }, because it would have hurt this neighborhood."
        [kept] "I promised you { $promise }, and I kept that promise. You can see it."
        [crisis] "When { $crisis } hit, I passed a law for it. It is still in force."
        [new] "{ $law } has passed. I wrote it. You will not feel it yet, but you will."
        [bill] "I have written a bill, { $law }, and put it forward. I am not waiting for someone else to do it."
       [works] "{ $law } is open, a few streets from here. I opened it."
       *[law] "{ $law } is mine, and it is working. Ask your neighbors."
    }
exchange-townhall-say-record-2 = { $record ->
        [vote_for] "Check the minutes. I was for { $law } when it counted."
        [vote_against] "Check the minutes. I was against { $law } when it counted."
        [kept] "{ $promise }: I said it, and I did it."
        [crisis] "{ $crisis } got an answer from me, and it is on the books."
        [new] "I got { $law } passed for people like you. It is new. Hold me to what it does."
        [bill] "There is a bill with my name on it: { $law }. I came here to tell you I mean it."
       [works] "You can see { $law } from your windows. I opened it."
       *[law] "Look at { $law }. That is my answer, and it is already working."
    }
exchange-townhall-say-heard-1 = "I have knocked on doors in { $group }. What I heard was { $worry }, and I came back."
exchange-townhall-say-heard-2 = "You are not the first to tell me about { $worry }. { $group } told me too, and I listened."
exchange-townhall-say-stance-1 = "I will tell you where I stand on { $worry }: with this room. I always have."
exchange-townhall-say-stance-2 = "You want to know where I stand on { $worry }? Right here, with you."
exchange-townhall-say-figures-1 = { $where ->
        [hood] "The numbers back you up: on { $worry }, { $group } has it worst."
       *[room] "The numbers back you up on { $worry }. I have read them, and it is bad here."
    }
exchange-townhall-say-figures-2 = { $where ->
        [hood] "I have the figures here. On { $worry }, { $group } is worst off."
       *[room] "I have the figures here. On { $worry }, this neighborhood is worse off than most."
    }
exchange-townhall-say-pivot-1 = "I hear you. But what I hear most in this room is { $worry }, so let me start there."
exchange-townhall-say-pivot-2 = "Let me talk about { $worry } first, because that is what people stop me about."
exchange-townhall-say-act-1 = "I will put { $law } forward this week. You will see my name on it."
exchange-townhall-say-act-2 = "Here is what I will do: { $law }. Hold me to it."
exchange-townhall-say-own-1 = "You are right. I got that wrong, and I am sorry."
exchange-townhall-say-own-2 = "I will not pretend. That one is on me."
exchange-townhall-say-pass-1 = "I hear you. Let me come back to that another time."
exchange-townhall-say-pass-2 = "That is a fair question. I do not have an answer tonight."

exchange-townhall-reply-record = { $record ->
        [vote_for] "A vote in a meeting room. Nothing changed on my street."
        [vote_against] "So you voted no. What did you vote yes to?"
        [kept] "That one, maybe. What about the rest?"
        [crisis] "It came after we had already paid for it."
        [new] "Passed, maybe. I have not seen anything from it."
        [bill] "A bill? Come back when it is a law."
       [works] "We walk past it. It has not changed our street."
       *[law] "Maybe on paper. Not on my street."
    }
exchange-townhall-reply-act = "We have heard 'this week' before."

exchange-townhall-result-won = The meeting at { $room } went your way. People from { $hood } left talking about your answer.
exchange-townhall-result-split = The meeting at { $room } was mixed. Some people nodded, and some did not.
exchange-townhall-result-lost = The meeting at { $room } went badly. People left { $room } angrier than they came.
exchange-townhall-result-absent = The meeting at { $room } went ahead without you.
exchange-townhall-headline-won = Public meeting at { $room }: { $hood } hears a straight answer
exchange-townhall-headline-split = Public meeting at { $room }: { $hood } still divided
exchange-townhall-headline-lost = Public meeting at { $room }: { $hood } is not convinced
exchange-townhall-headline-absent = Public meeting at { $room } goes on without its speaker
# The other side's last word, to the player's face (DEC-121).
exchange-townhall-closing-won = "That's an answer. I came here expecting to shout."
exchange-townhall-closing-split = "I'll think about it. That isn't a yes."
exchange-townhall-closing-lost = "I gave up my evening for this. I could have stayed home and shouted at the paper."

## A campaign speech on a neighborhood's streets (arc.verb_speech). Arguments
## beside the shared set: `$hood`; `$rival` (optional: `$rival_cast`), whose
## people heckle from the back.
exchange-speech-title = A speech on the streets of { $hood }
exchange-speech-offer = A crowd is gathering in { $hood } to hear you speak.
exchange-speech-open = { $rival_cast ->
        [yes] You climb up on a crate in { $hood }. A crowd gathers, and a few of { $rival }'s people are waiting at the back.
       *[no] You climb up on a crate in { $hood }. A crowd gathers, and someone at the back already has a question.
    }
exchange-speech-left = You stepped down and walked off before the crowd was done with you.

exchange-speech-prompt-broken_promise-1 = A voice from the back: "'{ $promise }!' You said that last time! What happened?"
exchange-speech-prompt-broken_promise-2 = Someone holds up an old flyer: "'{ $promise }.' Remember this?"
exchange-speech-prompt-broken_promise-3 = A heckler: "Promises! Like '{ $promise }'? We are still waiting!"
exchange-speech-prompt-vote_against_lean-1 = A voice from the back: "You voted the wrong way on { $law }! Ask { $group }!"
exchange-speech-prompt-vote_against_lean-2 = Someone shouts: "{ $group } remembers your vote on { $law }!"
exchange-speech-prompt-vote_against_lean-3 = A heckler: "What about { $law }? You let { $group } down!"
exchange-speech-prompt-failed_law-1 = { $law_state ->
        [in_force] A voice from the back: "{ $law }? What has it done? Not much!"
       *[ended] A voice from the back: "What happened to { $law }? Nothing!"
    }
exchange-speech-prompt-failed_law-2 = Someone shouts: "{ $law } was a flop, and you know it!"
exchange-speech-prompt-failed_law-3 = A heckler: "Tell them about { $law }! Go on!"
exchange-speech-prompt-crisis_record-1 = A voice from the back: "Where were you when { $crisis } hit?"
exchange-speech-prompt-crisis_record-2 = Someone shouts: "{ $crisis }! What did you pass? Nothing!"
exchange-speech-prompt-crisis_record-3 = A heckler: "We remember { $crisis }. Do you?"
exchange-speech-prompt-thin_record-1 = A voice from the back: "What have you ever done?"
exchange-speech-prompt-thin_record-2 = Someone shouts: "Name one thing! Just one!"
exchange-speech-prompt-thin_record-3 = A heckler: "All talk! Where is your record?"
exchange-speech-prompt-top_worry-1 = A woman near the front: "What about { $worry }? That is what we care about here."
exchange-speech-prompt-top_worry-2 = A man by the curb: "Never mind all that. What will you do about { $worry }?"
exchange-speech-prompt-top_worry-3 = Someone in the crowd: "What about { $worry }? Talk about { $worry }!"

exchange-speech-say-record-1 = { $record ->
        [vote_for] "I voted for { $law }, and I would do it again for every one of you."
        [vote_against] "I voted against { $law }, because it was wrong for { $hood }."
        [kept] "I promised { $promise }, and I delivered. Go and look!"
        [crisis] "When { $crisis } hit, I passed a law, and it is still working for you."
        [new] "We passed { $law }! I wrote it, and it is only getting started!"
        [bill] "I have a bill for you: { $law }! My name is on it, and I will see it through!"
       [works] "{ $law } is open, right here! I opened it!"
       *[law] "{ $law } is my law, and it is working right here in { $hood }."
    }
exchange-speech-say-record-2 = { $record ->
        [vote_for] "Check my vote on { $law }. I stood with you."
        [vote_against] "Check my vote on { $law }. I stood up against it, for you."
        [kept] "{ $promise }: promised, and done!"
        [crisis] "{ $crisis } got an answer, and the answer was mine."
        [new] "I do not only talk! { $law } is law now, and it is mine!"
        [bill] "I did not wait! { $law } is written, and I put it forward!"
       [works] "Go and see { $law }! It is open, and it is mine!"
       *[law] "You want a record? { $law }. That is my record."
    }
exchange-speech-say-heard-1 = "I have been to { $group }. I know about { $worry }, because you told me."
exchange-speech-say-heard-2 = "On every doorstep in { $group }, I heard about { $worry }, and I have not forgotten it."
exchange-speech-say-stance-1 = "Where do I stand on { $worry }? Right here, with you!"
exchange-speech-say-stance-2 = "I cared about { $worry } long before anyone asked me to run!"
exchange-speech-say-figures-1 = { $where ->
        [hood] "Look at the numbers! On { $worry }, { $group } has it worst!"
       *[room] "Look at the numbers on { $worry }! This street is worse off than most!"
    }
exchange-speech-say-figures-2 = { $where ->
        [hood] "Do not take my word for it. The figures say { $group } has it worst on { $worry }."
       *[room] "Do not take my word for it. The figures on { $worry } say it all."
    }
exchange-speech-say-pivot-1 = "Let me tell you what really matters here: { $worry }!"
exchange-speech-say-pivot-2 = "Never mind them. Let us talk about { $worry }!"
exchange-speech-say-turn-1 ="You want to talk about records? Let us talk about { $other }'s."
exchange-speech-say-turn-2 = "Ask { $other } the same question. See what they say."
exchange-speech-say-promise-1 = "Here is my promise, in front of all of you: { $promise }."
exchange-speech-say-promise-2 = "Hold me to this: { $promise }. Every one of you is a witness."
exchange-speech-say-own-1 = "You are right, and I got that one wrong. I will do better."
exchange-speech-say-own-2 = "I will not hide from it. That was my mistake."
exchange-speech-say-pass-1 = "I hear you! Now let me tell you what I came to say."
exchange-speech-say-pass-2 = "There is plenty of time for that. Let me go on."

exchange-speech-reply-record = { $record ->
        [vote_for] "One vote! What about the rest?"
        [vote_against] "Voting no is easy!"
        [kept] "One! You kept one!"
        [crisis] "Too late, and too little!"
        [new] "Where is it, then? We have not seen it!"
        [bill] "A bill! Bring us a law!"
       [works] "We have seen it! What else?"
       *[law] "We have not seen it!"
    }
exchange-speech-reply-turn = "Do not change the subject!"
exchange-speech-reply-promise = "We have heard promises before!"

exchange-speech-result-won = The speech in { $hood } went well. The crowd cheered at the end.
exchange-speech-result-split = The speech in { $hood } was mixed. Some people clapped, and some walked away.
exchange-speech-result-lost = The speech in { $hood } went badly. The hecklers had the last word.
exchange-speech-result-absent = The crowd in { $hood } waited for a speech that never came.
exchange-speech-headline-won = Crowd in { $hood } cheers the candidate
exchange-speech-headline-split = Mixed reception for the candidate in { $hood }
exchange-speech-headline-lost = Hecklers drown out the candidate in { $hood }
exchange-speech-headline-absent = Candidate does not show for the crowd in { $hood }
# The other side's last word, to the player's face (DEC-121).
exchange-speech-closing-won = "Nice crowd. Did you bring them with you?"
exchange-speech-closing-split = "You lost the back row. I was standing in it."
exchange-speech-closing-lost = "That's the trouble with a street corner. Anybody can answer back."

## The favor's table (arc.favour_debt, the call; EXCHANGE_SCENES §6.2).
## Private: nobody else is in the room. `$creditor`, `$table` (the place),
## `$law` (the bill they want), `$bind` (seat, party or promise).
exchange-table-title = Across the table from { $creditor }
exchange-table-offer = { $creditor } will sit down with you at { $table } before { $clock_month } { $clock_day }. Nothing you offer counts unless you shake on it.
exchange-table-open = { $creditor } is already at a table in { $table }, with two coffees and no small talk.
exchange-table-left = You got up from the table at { $table } before anything was agreed.
exchange-table-want-vote = Your vote for { $law }
exchange-table-offer-vote = your vote for { $law }
exchange-table-offer-statement = a word for the bill in public
exchange-table-offer-next = your vote on their next bill
exchange-table-prompt-demand-1 = "{ $law } comes to a vote soon. I need you on it, and you know why I can ask."
exchange-table-prompt-demand-2 = "You owe me one. I am calling it in on { $law }."
exchange-table-prompt-demand-3 = "I backed you when it counted. Now it is { $law }, and I need your vote."
exchange-table-prompt-terms-1 = "So what are you putting on the table? Say it plainly."
exchange-table-prompt-terms-2 = "Words are cheap. What do I get, and when?"
exchange-table-prompt-terms-3 = "What do I tell the others when they ask what you gave?"
exchange-table-prompt-debt_record-1 = "Last time you gave me your word, I waited for nothing. Why is this time different?"
exchange-table-prompt-debt_record-2 = "I have asked you before and been left standing. I remember that."
exchange-table-prompt-debt_record-3 = "Your word has not been worth much to me so far."
exchange-table-prompt-bind-1 = { $bind ->
        [seat] "Your seat does not like { $law }. I know. That is what a favor is for."
        [party] "Your party is against { $law }. I am not asking your party."
       *[promise] "You promised people you would vote against bills like { $law }. I was there first."
    }
exchange-table-prompt-bind-2 = { $bind ->
        [seat] "So your voters will grumble about { $law }. They will forget by spring."
        [party] "Your whips can count without you this once."
       *[promise] "A promise to a crowd, and a debt to me. Which one keeps you in office?"
    }
exchange-table-prompt-bind-3 = "I know what a yes on { $law } costs you. I know what I paid for you, too."
# Each term is said in its own words: several are on offer at once.
exchange-table-say-offer-vote-1 = "You want my vote for { $law }. If we shake on it, you have it."
exchange-table-say-offer-vote-2 = "All right. My vote for { $law }, and I will put it in writing if you want."
exchange-table-say-offer-statement-1 = "I will speak up for the bill in public. My name goes with it."
exchange-table-say-offer-statement-2 = "If it helps, I will say a word for the bill where people can hear me."
exchange-table-say-offer-next-1 = "Your next bill has my vote, if we shake on it today."
exchange-table-say-offer-next-2 = "When your next bill comes up, count me in. Put that down as mine."
exchange-table-say-own-1 = "I owe you. I am not disputing that."
exchange-table-say-own-2 = "You are right. I let you down, and I know it."
exchange-table-say-turn-1 = "You are not asking for nothing either. Your own record is not clean."
exchange-table-say-turn-2 = "Let us both be honest about what the other has done."
exchange-table-say-pass-1 = "I hear you. Let us leave that where it is for now."
exchange-table-say-pass-2 = "That is your side of it. I have nothing to add."
exchange-table-reply-turn = "We are not here about me. We are here about what you owe."
exchange-table-result-won = You shook on it with { $creditor } at { $table }. What you put on the table now takes effect.
exchange-table-result-split = You and { $creditor } got up from { $table } with nothing agreed. The debt still stands.
exchange-table-result-lost = { $creditor } walked away from the table at { $table }. There is no deal, and the debt still stands.
exchange-table-result-absent = { $creditor } waited at { $table }, and you did not come.
exchange-table-headline-won = A deal is struck over { $law }
exchange-table-headline-split = No agreement yet over { $law }
exchange-table-headline-lost = Talks over { $law } break down
exchange-table-headline-absent = An empty chair at talks over { $law }
# The other side's last word, to the player's face (DEC-121).
exchange-table-closing-won = "Good. I don't like carrying a debt around either. It makes lunch awkward."
exchange-table-closing-split = "Then we both go home with what we came with. I'm patient. You know that about me."
exchange-table-closing-lost = "I asked you for one thing. One."

## The works' table (arc.plant_closure, the second turn; §10.3). Private:
## the manager across it for the parent firm. `$owner`, `$plant`, `$site`.
exchange-works-title = Across the table from { $owner } at { $plant }
exchange-works-offer = { $owner } will sit down with you at { $plant } before { $clock_month } { $clock_day }. Head office wants the gap closed.
exchange-works-open = { $owner } has the figures spread over the desk in the works office. The line is quiet behind the glass.
exchange-works-left = You left the works office before anything was agreed.
exchange-works-want-relief = The gap between what { $plant } earns and what head office will accept
exchange-works-offer-short_time = short time the members will carry
exchange-works-offer-law = the law in force for the plant
exchange-works-offer-word = your word for the works in public
exchange-works-prompt-demand-1 = "Head office has the numbers. We are short, and nobody in the town has closed the gap."
exchange-works-prompt-demand-2 = "I can keep this line open if the figures move. Right now they do not."
exchange-works-prompt-demand-3 = "The parent firm wants a reason to stay. Give me one I can send upstairs."
exchange-works-prompt-terms-1 = "So what can you put on this desk that head office will believe?"
exchange-works-prompt-terms-2 = "I need something I can write down. What is it?"
exchange-works-prompt-terms-3 = "What do I tell head office on Monday?"
exchange-works-prompt-debt_record-1 = "Last time you said you would help, I heard nothing back."
exchange-works-prompt-debt_record-2 = "You have let me down before. Head office remembers it as well as I do."
exchange-works-prompt-debt_record-3 = "I asked for your help once already. Why should I believe you now?"
exchange-works-say-offer-short_time-1 = "The members will carry short time. Put that in front of head office."
exchange-works-say-offer-short_time-2 = "I can bring you short time: fewer hours, and the members will carry it."
exchange-works-say-offer-law-1 = "There is a law in force that can help this plant. Put it in the case."
exchange-works-say-offer-law-2 = "The law is already there to help you. Head office should count it."
exchange-works-say-offer-word-1 = "I will stand up for this works in public, with my own name on it."
exchange-works-say-offer-word-2 = "I will say it in public: this works is worth keeping. Head office can quote me."
exchange-works-say-own-1 = "I should have been here sooner. That is fair."
exchange-works-say-own-2 = "You are right, and I am not going to argue it."
exchange-works-say-turn-1 = "The firm took the town's help for years. That counts for something."
exchange-works-say-turn-2 = "Your side has not kept every promise either."
exchange-works-say-pass-1 = "Let us look at the rest before we argue that."
exchange-works-say-pass-2 = "I take the point. Go on."
exchange-works-reply-turn = "The firm's past is not what head office is reading this week."
exchange-works-result-won = You and { $owner } agreed terms at { $plant }. The case goes to head office with your terms in it.
exchange-works-result-split = You and { $owner } left the desk at { $plant } with nothing agreed.
exchange-works-result-lost = { $owner } closed the folder. There is no deal at { $plant }.
exchange-works-result-absent = { $owner } waited at { $plant }, and you did not come.
exchange-works-headline-won = Terms agreed to keep { $plant } open
exchange-works-headline-split = No agreement yet at { $plant }
exchange-works-headline-lost = Talks to save { $plant } break down
exchange-works-headline-absent = An empty chair at talks over { $plant }
# The other side's last word, to the player's face (DEC-121).
exchange-works-closing-won = "It goes up tonight, with my name beside yours. What they do with it is their business."
exchange-works-closing-split = "I can't take that upstairs. You know I can't. Find me a number."
exchange-works-closing-lost = "Thank you for coming in. I mean that. There's nothing here I can send."

## The hearing (arc.hearing; §6.3). The members question the player over a
## story. `$questioner`, `$ally`, `$chamber`, `$fact`.
exchange-hearing-title = The members' questions at { $chamber }
exchange-hearing-offer = { $questioner } has moved a motion over { $fact }. The members will hear you at { $chamber } before { $clock_month } { $clock_day }.
exchange-hearing-open = You take the chair at { $chamber }. The members sit in a row, and { $questioner } has a folder open.
exchange-hearing-left = You left { $chamber } before the members had finished their questions.
exchange-hearing-prompt-the_fact-1 = "The paper says { $fact }. Is it true?"
exchange-hearing-prompt-the_fact-2 = "We have all read about { $fact }. I would like your answer on the record."
exchange-hearing-prompt-the_fact-3 = "Tell the members, in your own words, what happened with { $fact }."
exchange-hearing-prompt-contradiction-1 = "You told the paper it never happened. The story says otherwise. Which is it?"
exchange-hearing-prompt-contradiction-2 = "Last week you denied it. Do you still deny it today?"
exchange-hearing-prompt-contradiction-3 = "Your denial is on the record. So is the story. They cannot both be right."
exchange-hearing-prompt-evidence_held-1 = "I have seen more than the paper printed about { $fact }. Would you like to start again?"
exchange-hearing-prompt-evidence_held-2 = "I have a note here about { $fact }. It does not match what you have said."
exchange-hearing-prompt-evidence_held-3 = "There is more to { $fact } than the paper knows. I know some of it."
exchange-hearing-prompt-top_worry-1 = "People in this town are worried about { $worry }. What have you been doing about it?"
exchange-hearing-prompt-top_worry-2 = "While this story runs, { $worry } goes unanswered. Why?"
exchange-hearing-prompt-top_worry-3 = "Tell the members what you have done on { $worry }."
exchange-hearing-prompt-fitness-1 = "Why should the members keep their confidence in you?"
exchange-hearing-prompt-fitness-2 = "Give us one reason to trust you with this seat."
exchange-hearing-prompt-fitness-3 = "What have you done here that outweighs this?"
exchange-hearing-say-record-1 = { $record ->
        [vote_for] "Look at how I voted on { $law }. That is the work I do here."
        [vote_against] "I stood against { $law } when it was hard. Judge me on that."
        [kept] "I promised { $promise }, and I kept it. Judge me on that."
        [crisis] "When { $crisis } came, I answered it. Judge me on that."
        [new] "I got { $law } passed. It is new, and it is mine. Judge me on what it does."
        [bill] "I have { $law } in front of you now. That is what I do here: I bring work."
       *[other] "{ $law } is mine, and it works. That is my record."
    }
exchange-hearing-say-record-2 = { $record ->
        [vote_for] "My vote for { $law } is on the record. So is the rest of my work."
        [vote_against] "My vote against { $law } is on the record. I would cast it again."
        [kept] "I said { $promise }, and it was done."
        [crisis] "Ask anyone what I did when { $crisis } hit."
        [new] "{ $law } is on the books because I wrote it. Give it time, then judge me."
        [bill] "I wrote { $law } and I put it forward. That is my record."
       *[other] "I wrote { $law }. Ask the people it helped."
    }
exchange-hearing-say-own-1 = "It is true. I should not have done it, and I am sorry."
exchange-hearing-say-own-2 = "I will not hide behind anything. I was wrong."
exchange-hearing-say-deny-1 = "It did not happen. I have said so, and I say so again."
exchange-hearing-say-deny-2 = "That is not true, and I will not accept it on the record."
exchange-hearing-say-turn-1 = "{ $other } is in no position to lecture anyone on this."
exchange-hearing-say-turn-2 = "Before the members judge me, they might look at { $other }'s own record."
exchange-hearing-say-second-1 = "I asked { $second } to speak. They know my work better than the paper does."
exchange-hearing-say-second-2 = "{ $second } would like a word, if the members will hear it."
exchange-hearing-say-pass-1 = "I will not answer that here."
exchange-hearing-say-pass-2 = "I have nothing more to say on that."
exchange-hearing-reply-record = "Your record is not what this motion is about."
exchange-hearing-reply-turn = "We are not here to talk about me."
exchange-hearing-reply-second = "{ $second } is a friend of yours. We expected nothing else."
exchange-hearing-result-won = The members at { $chamber } kept their confidence in you. { $questioner } let the motion fall.
exchange-hearing-result-split = The members at { $chamber } split. The motion did not carry, and nobody is satisfied.
exchange-hearing-result-lost = The members at { $chamber } carried the motion against you.
exchange-hearing-result-absent = The members at { $chamber } heard the motion with your chair empty, and carried it.
exchange-hearing-headline-won = Members reject the motion over { $fact }
exchange-hearing-headline-split = A split vote over { $fact }
exchange-hearing-headline-lost = Members censure their colleague over { $fact }
exchange-hearing-headline-absent = Empty chair as members censure a colleague over { $fact }
# The other side's last word, to the player's face (DEC-121).
exchange-hearing-closing-won = "The motion falls. I asked what I had to ask. In my chair, you'd have asked it too."
exchange-hearing-closing-split = "It didn't carry. I counted, and you'll want to count as well."
exchange-hearing-closing-lost = "It's nothing personal. It goes in the minutes, and the minutes last."
