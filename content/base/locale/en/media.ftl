# Media, scandals, and the legal path (DEC-034, DEC-006). The engine emits
# keys and facts; every sentence a player reads is here (DEC-054).

## Outlets. A town paper is named after its office (DEC-079).
outlet-local_paper = { $outlet_place }
outlet-regional_paper = { $outlet_place } Regional News
outlet-national_broadcaster = National Broadcasting
outlet-social = Chatter

## What a hidden fact is (noun phrases: headlines and memories quote them).
fact-bribe = a cash bribe
fact-campaign-funds = campaign money spent on household bills
fact-leaked-file = a leaked confidential file
fact-donor-deal = a donor's quiet deal
fact-back-room-deal = a late-night back-room deal
fact-late-night-money = late-night fundraising
fact-buried-report = a buried inspection report
fact-donation = an undeclared donor's favor
fact-smear = a doctored quote in an attack ad
fact-consultancy-fee = a developer's "consultancy fee"
fact-theft = money taken from the public accounts
fact-covered-up = a theft from the accounts kept quiet
fact-steered-contract = a contract steered to a donor
fact-paid-crowd = a crowd paid to fill a town hall
fact-job-for-vote = a council vote traded for a relative's job
fact-paid-trip = a trip a firm paid for

## Borderline and illegal choices.
dilemma-pollution-bury = Have the inspection report quietly shelved
dilemma-pollution-bury-after = The report went into a drawer. { $owner } was grateful, the plant kept running, and the file is still somewhere.
dilemma-attack-ad-smear = Run it with a doctored quote that hits harder
dilemma-attack-ad-smear-after = The doctored ad ran. It landed hard on { $rival }, and the party loved it. The original quote is still on tape somewhere.

dilemma-consultancy-fee = the consultancy fee
dilemma-consultancy-fee-situation = { $developer } ({ $developer_role }) wants your support in { $chamber } and offers a "consultancy fee" for your advice. Cash, no paperwork.
dilemma-consultancy-fee-take = Take the fee
dilemma-consultancy-fee-take-after = You took { $developer }'s money. Your campaign chest is fuller; you owe them, and a bank somewhere has a record of the transfer.
dilemma-consultancy-fee-decline = Decline it
dilemma-consultancy-fee-decline-after = You turned the fee down. { $developer } took it badly; your party liked that you kept clean.
dilemma-consultancy-fee-report = Report the offer to the town's auditors
dilemma-consultancy-fee-report-after = You reported the offer. The town heard you cannot be bought; { $developer } took it as an insult, and the party winced at the publicity.
dilemma-consultancy-fee-lapse = Say nothing and let it pass
dilemma-consultancy-fee-lapse-after = You never answered. { $developer } took the silence as a no.
scene-consultancy-developer = { $developer }: "You know how it works. Advice is worth paying for."
scene-consultancy-developer-fresh = { $developer }: "We haven't worked together yet. We could start as we mean to go on."

dilemma-steer-contract = the contract
dilemma-steer-contract-situation = The { $law } contract is out to tender. { $donor } ({ $donor_role }) has a firm in the running, and a generous campaign donation ready if it wins.
dilemma-steer-contract-steer = Make sure their firm wins
dilemma-steer-contract-steer-after = You steered the { $law } contract to { $donor }'s firm. The donation arrived the next week. So did the losing bidders' questions.
dilemma-steer-contract-tender = Insist on an open tender, and sit on the panel
dilemma-steer-contract-tender-after = You sat through the tender panel. It took a day; the contract went to the best bid, and { $donor } was not pleased.
dilemma-steer-contract-leave = Leave the tender to the clerk
dilemma-steer-contract-leave-after = You left it to the clerk. { $donor } felt you could have done more.
scene-contract-donor = { $donor }: "Nobody needs to know who suggested it."
scene-contract-donor-fresh = { $donor }: "I support people who support this town."

dilemma-paid-crowd = the empty hall
dilemma-paid-crowd-situation = Tomorrow's town hall meeting looks thin. { $fixer } ({ $fixer_role }) can fill the seats with paid supporters who cheer on cue.
dilemma-paid-crowd-pay = Pay them to fill the hall
dilemma-paid-crowd-pay-after = The hall was packed and loud, and the photos looked great. Twenty people have a story about how they were paid.
dilemma-paid-crowd-honest = Spend the day drumming up real supporters
dilemma-paid-crowd-honest-after = You spent the day on the phone and on the doorsteps. The hall was half full, and every one of them meant it.
dilemma-paid-crowd-skip = Hold it as it is
dilemma-paid-crowd-skip-after = The hall was thin. The photos were worse.
scene-paid-crowd-fixer = { $fixer }: "Twenty people, fifty each, and they bring signs."

dilemma-personal-bills = the household bills
dilemma-personal-bills-situation = You are worn out and the bills at home are piling up. { $treasurer } ({ $treasurer_role }) keeps the campaign's card, and nobody checks it very closely.
dilemma-personal-bills-use = Put the household bills on the campaign card
dilemma-personal-bills-use-after = The bills are paid and you slept for the first time in weeks. The card statements are filed with the campaign's accounts.
dilemma-personal-bills-ask = Ask the party for an advance
dilemma-personal-bills-ask-after = The party advanced you a little, and made a note of who asked.
dilemma-personal-bills-carry-on = Grit your teeth and keep going
dilemma-personal-bills-carry-on-after = You carried on. It showed.
scene-bills-treasurer = { $treasurer }: "It's your campaign. Who's going to look?"

dilemma-job-for-relative = the nephew's job
dilemma-job-for-relative-situation = { $sponsor } needs one more vote for the { $bill } bill, and mentions a job opening at the town hall for your nephew.
dilemma-job-for-relative-deal = Vote yes; your nephew gets the job
dilemma-job-for-relative-deal-after = You voted for the { $bill } bill, and your nephew started on Monday. Your family is relieved. The hiring file has both your names in it.
dilemma-job-for-relative-refuse = Refuse the deal
dilemma-job-for-relative-refuse-after = You refused. { $sponsor } went away empty-handed, and your party liked the backbone.
dilemma-job-for-relative-noncommittal = Change the subject
dilemma-job-for-relative-noncommittal-after = You changed the subject. { $sponsor } took the hint, and not kindly.
scene-relative-sponsor = { $sponsor }: "Family is family. One vote."
scene-relative-sponsor-fresh = { $sponsor }: "We should help each other."

## Raised decisions: a story about you, an investigation of you.
dilemma-scandal-response = the newspaper story
dilemma-scandal-response-situation = { $outlet } has the story: { $fact }. How you answer decides how long it runs.
dilemma-scandal-response-deny = Deny it flatly
dilemma-scandal-response-deny-after = You denied it. If they had little, the story died; if they had a lot, the denial became the story.
dilemma-scandal-response-explain = Give a full explanation
dilemma-scandal-response-explain-after = You spent a day explaining. Some of it landed; the story cooled.
dilemma-scandal-response-apologise = Apologize in public
dilemma-scandal-response-apologise-after = You apologized. The story ended faster, the party was embarrassed, and prosecutors read the apology too.
dilemma-scandal-response-counter = Hit back at the paper
dilemma-scandal-response-counter-after = You went after { $outlet }. Your supporters rallied; the paper will dig harder now.
dilemma-scandal-response-nothing = Say nothing
dilemma-scandal-response-nothing-after = You said nothing. The story ran its course.

dilemma-legal-response = the investigation
dilemma-legal-response-situation = Prosecutors have opened an investigation into { $fact }. You can help them, fight them, or point them elsewhere.
dilemma-legal-response-cooperate = Cooperate fully
dilemma-legal-response-cooperate-after = You cooperated. They found more, but charges are less likely and any sentence lighter. The party hated the headlines.
dilemma-legal-response-lawyer = Hire a good lawyer
dilemma-legal-response-lawyer-after = You hired a lawyer. It was not cheap; your odds at every stage improved.
dilemma-legal-response-stonewall = Stonewall
dilemma-legal-response-stonewall-after = You gave them nothing. If they had little, it may fade; if they had a lot, obstruction makes it worse.
dilemma-legal-response-blame = Blame { $ally }
dilemma-legal-response-blame-after = You pointed investigators at { $ally }. It may save you; { $ally } will never forgive it.
dilemma-legal-response-wait = Wait and see
dilemma-legal-response-wait-after = You waited. The investigation went on without you.

## Memory.
memory-blamed-me = You blamed them for your own wrongdoing ({ $year }).
scene-quote-blamed-me = You put your own mess on my doorstep, back in { $year }.
memory-gossiped-about-me = Word got back that you talked about them behind their back ({ $year }).
scene-quote-gossiped-about-me = I heard what you've been saying about me, back in { $year }.

## Shady actions (DEC-034, DEC-073): the risk is shown before acting.
action-take-bribe = Take an envelope
action-dip-funds = Pay bills from campaign funds
action-leak-file = Leak a rival's file
tradeoff-take-bribe = Cash for your campaign tonight, from someone who will want something. It is a crime.
tradeoff-dip-funds = The campaign card pays your household bills: rest without losing a day. It is misconduct, and there is a paper trail.
tradeoff-leak-file = A reporter gets your rival's confidential file. If there is dirt in it, it comes out now; if not, a rumor starts. Leaking it is misconduct.
outcome-take-bribe = { $name } slipped you an envelope: { $amount } for the campaign.
outcome-dip-funds = The bills are paid from the campaign card. You feel better.
outcome-leak-file-exposed = The file had something in it. { $name }'s secret is out.
outcome-leak-file-rumour = There was nothing solid in { $name }'s file, but a rumor is spreading.
ui-risk-exposure = Risk: { $risk } chance this comes out within a year ({ $severity }).
ui-shady-no-offer = Nobody is offering tonight.
ui-shady-no-rival = You have no rival to leak about.
ui-shady-pays = Pays { $amount }.
ui-shady-heals = Health +{ $n }.
ui-shady-costs = Costs { $amount }.
service-newspaper = The newspaper

## Risk bands and severity.
risk-low = a low
risk-real = a real
risk-high = a high
severity-ethics = an ethics lapse
severity-misconduct = misconduct in office
severity-crime = a crime

## Decision trade-off lines.
effect-hidden = Risk: { $risk } chance this comes out within a year ({ $severity })
effect-hidden-done = Out of sight for now: { $risk } chance it comes out within a year
effect-responded = You answered: { $response }
response-none = said nothing
response-deny = denied it
response-explain = explained
response-apologise = apologized
response-counter-attack = hit back
response-cooperate = cooperated
response-lawyer = hired a lawyer
response-stonewall = stonewalled
response-blame-ally = blamed an ally
effect-respond-none = The story runs its course
effect-respond-deny = A flat denial
effect-respond-explain = A full explanation
effect-respond-apologise = A public apology
effect-respond-counter-attack = An attack on the paper
effect-legal-none = The investigation goes on
effect-legal-cooperate = Full cooperation
effect-legal-lawyer = A good lawyer
effect-legal-stonewall = Stonewalling
effect-legal-blame-ally = Blaming an ally
effect-respond-none-gain = Nothing you say can be quoted back at you
effect-respond-none-cost = The story runs its course
effect-respond-deny-gain = If they have little, the story dies
effect-respond-deny-cost = If they have a lot, the denial unravels, and so does your standing with the party
effect-respond-explain-gain = The story cools
effect-respond-explain-cost = Some of it will be quoted back at you
effect-respond-apologise-gain = The story ends sooner
effect-respond-apologise-cost = Prosecutors read it as an admission
effect-respond-counter-attack-gain = Your side rallies
effect-respond-counter-attack-cost = The paper digs harder from now on
effect-legal-none-gain = Nothing you say can be used against you
effect-legal-none-cost = The investigation goes on without you
effect-legal-cooperate-gain = Charges less likely, and any sentence lighter
effect-legal-cooperate-cost = They find more than they had
effect-legal-lawyer-gain = Better odds at every stage
effect-legal-lawyer-cost = Hiring one is noticed
effect-legal-stonewall-gain = Helps if they have little
effect-legal-stonewall-cost = If they have a lot, obstruction makes it worse
effect-legal-blame-ally-gain = Charges much less likely
effect-legal-blame-ally-cost = Your ally takes the heat and trusts you less

## Headlines (an outlet's story; `name` is its subject).
headline-scandal-breaks = { $name } accused: { $fact }
headline-scandal = More on { $name } and { $fact }
headline-response-none = { $name } silent on { $fact }
headline-response-deny = { $name } denies claims of { $fact }
headline-response-explain = { $name } answers claims of { $fact }
headline-response-apologise = { $name } apologizes for { $fact }
headline-response-counter-attack = { $name } hits back over claims of { $fact }
headline-backfire = { $name }'s denial unravels: { $fact }
headline-case-investigation = Prosecutors look into { $name } over { $fact }
headline-case-charged = { $name } charged over { $fact }
headline-case-dropped = Inquiry into { $name } dropped
headline-case-acquitted = { $name } acquitted
headline-case-convicted = { $name } convicted over { $fact }: { $sentence }
headline-rumour = Unverified claims about { $name } spread online
headline-correction = Claims about { $name } were false, paper says
headline-statement = { $name } speaks to the press
headline-statement-bill = { $name } makes the case for { $bill }
# Town news (a story about something that happened in town: the event's
# arguments; `name` is a race's winner). Third person, no full stop.
headline-plant-closure = { $sector } layoffs in { $town }: { $jobs } jobs lost
headline-disaster = { $hazard } strikes { $town }
headline-policy-enacted = { $policy } bill passes in { $town }
headline-policy-override = { $town } overrides the veto on the { $policy } bill, { $yes }–{ $no }
headline-policy-vetoed = { $policy } bill vetoed in { $town }
headline-policy-defeated = { $policy } bill voted down in { $town }, { $yes }–{ $no }
headline-broker-dealt-oppose = { $name } takes on { $broker }
headline-broker-dealt-expose = { $name } accuses { $broker } of running { $town }
headline-broker-dealt-expose-misfired = { $name }'s claims about { $broker } fall flat
headline-broker-funded-rival = { $broker } money flows to { $name } in race against { $against }
headline-player-elected = { $name } wins in { $town }
headline-player-elected-mayor = { $name } elected mayor of { $town }
headline-player-defeated = { $name } wins in { $town }
headline-mayor-ousted = { $town } throws out its mayor: { $name } wins
headline-mayor-elected = { $name } elected mayor of { $town }
headline-councillor-ousted = { $name } unseats a sitting councilor in { $town }
headline-councillor-elected = { $name } wins a council seat in { $town }
# The player's own work (E5): a law they brought in or voted for, enacted;
# a public ask or a campaign promise kept or broken; a repair they pressed
# for, done. Arguments: `name` (the player), `town`, the deed's own (`policy`,
# `yes`, `no`; `ask` and its cast; `fault`, `hood`), and `framing`
# (`sympathetic`, `straight`, `hostile`: the outlet's slant). The headline is
# the same in every paper; the line under it is the paper's own view.
headline-work-law-sponsored = { $policy } bill becomes law in { $town }, brought in by { $name }
headline-work-law-voted = { $policy } bill passes in { $town } with { $name }'s vote
headline-work-ask-kept = { $name } delivers on “{ $ask }”
headline-work-ask-broken = { $name } lets “{ $ask }” drop
headline-work-promise-kept = Promise kept: { $name } on “{ $ask }”
headline-work-promise-broken = Promise broken: { $name } on “{ $ask }”
headline-work-repair = { $name } gets { $fault } in { $hood } fixed
story-work-law-sponsored = { $framing ->
        [sympathetic] { $name } brought the bill and saw it through, { $yes } votes to { $no }. A good day for { $town }, the paper says.
        [hostile] { $name } got the bill through, { $yes } to { $no }. The paper doubts { $town } will see much for it.
       *[straight] { $name } brought the bill in; it passed { $yes } votes to { $no }.
    }
story-work-law-voted = { $framing ->
        [sympathetic] { $name } voted for it, and the paper calls it a law { $town } needed.
        [hostile] { $name } voted for it. The paper calls it a mistake { $town } will pay for.
       *[straight] It passed { $yes } votes to { $no }, { $name } among those for.
    }
story-work-ask-kept = { $framing ->
        [sympathetic] { $name } said it would be done, and it was. People noticed.
        [hostile] { $name } did what was asked, the paper concedes, and asks why it took so long.
       *[straight] { $name } said it would be done, and it was.
    }
story-work-ask-broken = { $framing ->
        [sympathetic] { $name } said it would be done, and it was not. The paper allows there may have been reasons.
        [hostile] { $name } said it would be done. It was not, and the paper wants to know why.
       *[straight] { $name } said it would be done. It was not.
    }
story-work-promise-kept = { $framing ->
        [sympathetic] A campaign promise, kept: the paper gives { $name } the credit.
        [hostile] { $name } kept a campaign promise. The paper says it was the easy one.
       *[straight] { $name } made the promise in the campaign and kept it.
    }
story-work-promise-broken = { $framing ->
        [sympathetic] { $name } made the promise in the campaign and has not kept it. The paper allows that times have changed.
        [hostile] { $name } made the promise in the campaign and broke it. The paper has the quote.
       *[straight] { $name } made the promise in the campaign and has not kept it.
    }
story-work-repair = { $framing ->
        [sympathetic] { $name } pressed for it, and the repair of { $fault } in { $hood } went ahead and is done.
        [hostile] The repair of { $fault } in { $hood } is done. The paper asks which job waited so that { $name }'s could go first.
       *[straight] { $name } had { $fault } in { $hood } moved up the repair list. It is mended now.
    }
# Stories that happened (story sifting, W3.4; `content/base/sift.jsonc`):
# the paper looks back over a chain of events once it is complete.
# Arguments: `name` (whom it is about), `town`, the pattern's roles (`bill`,
# `fallen`) and `framing` (the paper's slant, as for a statement).
headline-sift-favour-repaid = Asked for help after the closure, { $name } came through
story-sift-favour-repaid = { $framing ->
        [sympathetic] When the plant in { $town } shut, people went to { $name } for help. { $name } gave a word and kept it.
        [hostile] { $name } was asked for help when the plant in { $town } shut, and did what was asked. The paper says one favor does not bring the jobs back.
       *[straight] After the plant in { $town } shut, { $name } was asked for help, promised it, and delivered.
    }
headline-sift-bribe-ended-career = From a bribe to a sentence: how { $name }'s career ended
story-sift-bribe-ended-career = { $framing ->
        [sympathetic] It began with money that changed hands, then a story, then a case. The court convicted { $name }, and the sentence ended the career.
        [hostile] The money came out, prosecutors followed it, and the court convicted { $name }. The career is over, and the paper says it is no loss.
       *[straight] A bribe came to light, a case followed, and the court convicted { $name }. The sentence ended the career.
    }
headline-sift-promise-reelected = { $name } kept a promise, and { $town } returned the favor
story-sift-promise-reelected = { $framing ->
        [sympathetic] { $name } promised, delivered, and won the vote in { $town }. The paper says voters were paying attention.
        [hostile] { $name } kept one promise and won in { $town }. The paper asks whether one kept word is a record.
       *[straight] { $name } kept a promise made to a resident and then won the race in { $town }.
    }
headline-sift-closure-cost-seat = The closure that cost { $name } the seat in { $town }
story-sift-closure-cost-seat = { $framing ->
        [sympathetic] The plant in { $town } closed, and the voters made { $name } pay for what nobody could stop.
        [hostile] The plant in { $town } closed on { $name }'s watch, and at the next count the voters said so.
       *[straight] A plant in { $town } closed, and at the next race { $name } lost the seat.
    }
headline-sift-law-works-opened = { $name }'s law opens its doors: { $bill } built in { $town }
story-sift-law-works-opened = { $framing ->
        [sympathetic] { $name } brought in { $bill }. It became law, the money came, and the project in { $town } is open.
        [hostile] { $name }'s { $bill } is finally built in { $town }. The paper is still counting what it cost.
       *[straight] { $name } brought in { $bill }; it passed, and the project it paid for in { $town } has opened.
    }
headline-sift-fall-from-grace = The fall of { $name }: from the first story to a conviction
story-sift-fall-from-grace = { $framing ->
        [sympathetic] A story broke, prosecutors took it up, and the court convicted { $name }. The paper says the case was thinner than it looked.
        [hostile] A story broke, prosecutors took it up, and the court convicted { $name }. The paper says it saw it coming.
       *[straight] A story broke, prosecutors took it up, and the court convicted { $name }.
    }
sentence-fine = a fine
sentence-removed = removal from office
sentence-prison = prison
sentence-disqualified = disqualification from office
framing-hostile = hostile
framing-straight = straight
framing-sympathetic = sympathetic
credibility-low = low credibility
credibility-medium = fair credibility
credibility-high = high credibility

## Scandals and cases in the pocket.
alert-scandal = A story about you is running: { $fact }.
alert-case = You face a case: { $stage }.
case-stage-investigation = under investigation
case-stage-charged = charged, awaiting trial
case-stage-adjourned = trial adjourned
case-stage-dropped = dropped
case-stage-acquitted = acquitted
case-stage-convicted = convicted
heat-fading = fading
heat-running = running
heat-burning = burning
ending-prison = a long prison sentence
ending-disqualified = disqualification from office

## Events.
event-scandal-broke = Scandal: { $name } and { $fact } ({ $town }).
event-case-opened = Prosecutors opened an investigation into { $name }.
event-case-developed = The case against { $name }: { $stage }.
event-player-imprisoned = You were sentenced to { $years } years in prison, until { $year }.
event-player-released = You were released from prison.
event-career-ended = Your career is over: { $reason }.
event-rumour-spread = A rumor about { $name } began to spread.
event-rumour-corrected = The rumor about { $name } was corrected.
# The power broker (M6 note 27): who runs things changed hands, others'
# dealings with them, their money against someone.
event-broker-changed = Power in { $town } has shifted: people now go to { $broker }, not { $was }.
event-broker-changed-unknown = Word is that power in { $town } has changed hands.
event-rival-changed = { $rival } is now your rival in { $town }, not { $was }: { $why }.
event-rival-named = { $rival } is now your rival in { $town }: { $why }.
event-broker-dealt-lobby = { $name } got { $broker } to lean on members over the { $policy } bill.
event-broker-dealt-favour = { $name } did { $broker } a favor.
event-broker-dealt-oppose = { $name } came out against { $broker } in { $town }.
event-broker-dealt-expose = { $name } went to the press about { $broker }.
event-broker-dealt-expose-misfired = { $name } went to the press about { $broker }, and the story fell apart.
event-broker-funded-rival = { $broker } is putting money behind { $name } against { $against }.

## The newspaper, the pocket, and the end of a run (web).
ui-newspaper-empty = Nothing about your town this week.
ui-newspaper-note = Outlets choose what to run and how to frame it: coverage is not the truth.
ui-about-you = about you
ui-news = In the news
ui-legal = Scandals and the law
ui-scandals = Stories about you
ui-cases = Cases
ui-scandal-line = { $fact } ({ $severity }), since { $date }
ui-scandal-over = over
ui-case-line = { $fact }: { $stage }
ui-case-next = next step by { $date }
ui-case-odds-charge = { $risk } chance of charges
ui-case-odds-convict = { $risk } chance of conviction
ui-years = { $n ->
    [one] { $n } year
   *[other] { $n } years
}
ui-in-prison = You are in prison until { $date }.
ui-in-prison-why = Convicted over { $fact }. Out of politics for { $n ->
    [one] a year
   *[other] { $n } years
}; ending the turn lets the time pass. You can run again when you are out.
ui-serve-sentence = Serve your sentence
ui-career-over = Your career is over
ui-career-over-why = Convicted over { $fact }: { $reason }.
ui-career-over-note = The run has ended. The full Legacy screen comes later; your save keeps the story so far.
