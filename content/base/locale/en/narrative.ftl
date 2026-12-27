# Narrative: the director, dilemmas, requests, goals, storylines, scenes
# (DEC-033, DEC-077 §4, DEC-032, DEC-035). Arguments: each cast role's name
# as $<role> (a bill or law: its policy name), a person's role as
# $<role>_role, plus $town, $crisis, and $player.

## Storyteller profiles (DEC-033 addendum)
storyteller-classic = Classic
storyteller-classic-desc = Tension rises through each chapter to one climax. Hazards wait while your town already has its hands full.
storyteller-unfiltered = Unfiltered
storyteller-unfiltered-desc = Pure chance. Storms and shocks arrive as they fall; nothing waits its turn.
storyteller-steady = Steady
storyteller-steady-desc = Fewer crises and fewer decisions: one emergency at a time.

## Memories recorded by decisions (on the sheet; see base.ftl for $subject_kind)
memory-stood-with-me = { $subject_kind ->
    [decision] You stood with them over { $subject } ({ $year }).
   *[other] You stood with them ({ $year }).
}
memory-stood-against-me = { $subject_kind ->
    [decision] You took the other side over { $subject } ({ $year }).
   *[other] You took the other side from them ({ $year }).
}
memory-ignored-me = { $subject_kind ->
    [decision] You left them waiting over { $subject } ({ $year }).
   *[other] You left them waiting ({ $year }).
}
subject-decision = { $title }

## A memory quoted to the player's face, opening a scene's line ($memory):
## first person, the year said, not bracketed. Each is a whole sentence.
## $subject and $subject_kind as on the sheet (base.ftl).
scene-quote-backed-my-bill = { $subject_kind ->
    [bill] You backed my bill, { $subject }, in { $year }.
   *[other] You backed my bill in { $year }.
}
scene-quote-opposed-my-bill = { $subject_kind ->
    [bill] You voted against my bill, { $subject }, in { $year }.
   *[other] You voted against my bill in { $year }.
}
scene-quote-promised-favour = { $subject_kind ->
    [bill] You promised me a favor over the { $subject } bill.
    [decision] You promised me a favor over { $subject }.
   *[other] You promised me a favor, back in { $year }.
}
scene-quote-kept-promise = { $subject_kind ->
    [bill] You kept your word on the { $subject } bill.
    [decision] You kept your word over { $subject }.
   *[other] You kept your word to me once.
}
scene-quote-broke-promise = { $subject_kind ->
    [bill] You broke your word on the { $subject } bill.
    [decision] You broke your word over { $subject }.
   *[other] You broke your word to me once.
}
scene-quote-broke-ranks = { $subject_kind ->
    [bill] You broke with the party over the { $subject } bill.
   *[other] You broke with the party in { $year }.
}
scene-quote-lobbied-me = { $subject_kind ->
    [bill] You talked me around on the { $subject } bill.
    [decision] You talked me around over { $subject }.
   *[other] You talked me around once.
}
scene-quote-pressed-me = { $subject_kind ->
    [bill] You leaned on me over the { $subject } bill, and it didn't work.
    [decision] You leaned on me over { $subject }, and it didn't work.
   *[other] You leaned on me once, and it didn't work.
}
scene-quote-defeated-me = You beat me in { $year }.
scene-quote-lost-to-me = I beat you in { $year }, if you remember.
scene-quote-vetoed-my-bill = { $subject_kind ->
    [bill] You vetoed my bill, { $subject }.
   *[other] You vetoed my bill.
}
scene-quote-signed-my-bill = { $subject_kind ->
    [bill] You signed my bill, { $subject }, into law.
   *[other] You signed my bill into law.
}
scene-quote-met = We met in { $year }.
scene-quote-scandal = I read about you in the paper in { $year }.
scene-quote-stood-with-me = { $subject_kind ->
    [decision] You stood with me over { $subject }.
   *[other] You stood with me once.
}
scene-quote-stood-against-me = { $subject_kind ->
    [decision] You took the other side over { $subject }.
   *[other] You took the other side from me once.
}
scene-quote-ignored-me = { $subject_kind ->
    [decision] You left me waiting over { $subject }.
   *[other] You left me waiting once.
}

## NPC goals
goal-organise-workers = Organizing the workers
goal-oppose-player = Out to stop you
goal-seek-backing = Looking for your support
goal-champion-fix = Pushing for a fix
goal-traders-help = Rallying the traders

## Dilemmas: titles are noun phrases (they are also what memories are about,
## so the people in them quote them: "You stood with me over { $title }").
## Name the business, not the player's view of it: "the truce offer", not
## "the rival's offer", which reads oddly from the rival's own mouth.
dilemma-plant-layoffs = the layoffs at the plant
dilemma-plant-layoffs-situation = Jobs are going in { $town }, and the town is choosing sides. { $owner } ({ $owner_role }) wants { $chamber } to hold off on anything that raises an employer's costs. { $steward } ({ $steward_role }) wants you on the picket line. In { $hood }, people are asking where you stand.
dilemma-plant-layoffs-back-owner = Back { $owner }: no new costs on employers while jobs are at risk
dilemma-plant-layoffs-back-owner-after = You sided with { $owner }. The party's business wing noticed, and so did { $steward }, who has not forgotten. Low-income voters in your ward cooled on you.
dilemma-plant-layoffs-back-workers = Stand with the workers and draft a hardship fund for laid-off families
dilemma-plant-layoffs-back-workers-after = You drafted a hardship fund and stood with { $steward }. Laid-off families took heart; { $owner } and the party's donors did not.
dilemma-plant-layoffs-broker-talks = Spend a day getting { $owner } and { $steward } into one room
dilemma-plant-layoffs-broker-talks-after = You kept { $owner } and { $steward } at one table for most of a day. Nothing was signed, and neither of them blamed you for that.
dilemma-plant-layoffs-stay-out = Stay out of it
dilemma-plant-layoffs-stay-out-after = You said nothing. { $steward } took it personally, and { $hood } noticed the silence. { $owner } was relieved.

dilemma-workers-campaign = the union's campaign
dilemma-workers-campaign-situation = { $steward } is organizing the laid-off workers of { $town } and plans a march past the council chamber. They want you at the front.
dilemma-workers-campaign-march = March with them
dilemma-workers-campaign-march-after = You marched at the front. Working families saw you there, and so did the party, which did not like it.
dilemma-workers-campaign-statement = Send a statement of support
dilemma-workers-campaign-statement-after = Your statement was read out at the rally. It was warm, and it was not you.
dilemma-workers-campaign-decline = Stay away
dilemma-workers-campaign-decline-after = You stayed away. { $steward } marched without you and told the crowd why; better-off voters were quietly glad.

dilemma-housing-squeeze = the housing squeeze
dilemma-housing-squeeze-situation = Rents in { $town } have outrun wages. { $organiser } ({ $organiser_role }) brings families from { $hood } who are one rent increase away from leaving.
dilemma-housing-squeeze-upzone = Draft an upzoning bill so builders can add homes
dilemma-housing-squeeze-upzone-after = You drafted upzoning. Renters liked the idea; homeowners worried about towers next door.
dilemma-housing-squeeze-build = Draft an affordable housing program
dilemma-housing-squeeze-build-after = You drafted a housing program. { $organiser } is grateful; better-off voters wonder who pays, and the party worries about the bill.
dilemma-housing-squeeze-wait = Wait for the market to settle
dilemma-housing-squeeze-wait-after = You waited. Families in { $hood } did not feel heard, and { $organiser } said so. Homeowners liked the calm.

dilemma-disaster-relief = the rebuilding
dilemma-disaster-relief-situation = After the disaster, { $hood } is still clearing up. { $helper } ({ $helper_role }) is running a relief effort out of a borrowed hall and asks what you will do.
dilemma-disaster-relief-drive = Put your own campaign money and a day's work into the relief drive
dilemma-disaster-relief-drive-after = You spent campaign money and a long day hauling boxes. { $hood } saw who turned up.
dilemma-disaster-relief-fund = Draft a rebuild fund, so the town pays for the repairs
dilemma-disaster-relief-fund-after = You drafted a rebuild fund. It will take a vote and months, and people clearing up today wanted help now.
dilemma-disaster-relief-leave = Leave it to the town's emergency services
dilemma-disaster-relief-leave-after = You left it to the services and kept your strength. { $helper } noticed you were not there, and so did { $hood }.

dilemma-tax-revolt = the tax bills
dilemma-tax-revolt-situation = Property tax is the talk of { $town }. { $trader } ({ $trader_role }) is collecting signatures for a cut. { $mayor_role } { $mayor } says the services it pays for are already thin.
dilemma-tax-revolt-cut = Draft a property tax cut
dilemma-tax-revolt-cut-after = You drafted a tax cut. { $trader } signed you up as a friend; { $office } did not, and families who rely on services worry.
dilemma-tax-revolt-defend = Defend the services the tax pays for
dilemma-tax-revolt-defend-after = You defended the services. { $trader } took it badly; { $office } and low-income families took note.
dilemma-tax-revolt-nothing = Say nothing
dilemma-tax-revolt-nothing-after = You kept your head down. { $trader } read it as a no, and so did the homeowners signing the petition.

dilemma-pollution = the pollution row
dilemma-pollution-situation = Pollution has become one of { $town }'s worries. { $voice } ({ $voice_role }) wants an inspection of { $owner }'s operation. { $owner } ({ $owner_role }) says an inspection will cost jobs.
dilemma-pollution-inspection = Demand an inspection
dilemma-pollution-inspection-after = You demanded an inspection. { $voice } thanked you; { $owner } will not, and workers fear for their jobs.
dilemma-pollution-jobs = Put jobs first
dilemma-pollution-jobs-after = You put jobs first. { $owner } is relieved; { $voice } and voters worried about the air are not.
dilemma-pollution-wait = Wait for better data
dilemma-pollution-wait-after = You asked for more data. { $voice } heard a delay; { $owner } heard a reprieve.

dilemma-building-protest = the building work
dilemma-building-protest-situation = The { $law } works have torn up streets in { $hood }. { $organiser } ({ $organiser_role }) has organized a protest and wants the work slowed down.
dilemma-building-protest-residents = Side with the residents and press { $chamber } to slow the work
dilemma-building-protest-residents-after = You sided with { $hood }. The residents cheered; { $chamber } and your party did not.
dilemma-building-protest-defend = Defend the project
dilemma-building-protest-defend-after = You defended the project. The party liked it; { $organiser } and { $hood } did not.
dilemma-building-protest-meet = Spend time with them on the street
dilemma-building-protest-meet-after = You spent an afternoon on the street with the protesters. It did not stop the diggers, but it softened the mood.
dilemma-building-protest-ignore = Ignore it
dilemma-building-protest-ignore-after = You stayed away and kept your evening. { $organiser } told the local paper you never came.

dilemma-favour-called-in = the favor called in
dilemma-favour-called-in-situation = { $creditor } has not forgotten the favor you owe. Their bill, { $bill }, is before { $chamber }, and they expect your vote.
dilemma-favour-called-in-pay = Vote for the bill and repay the favor
dilemma-favour-called-in-pay-after = You voted for the { $bill } bill and paid your debt. { $creditor } got the vote and counts you good for your word.
dilemma-favour-called-in-refuse = Vote against the bill
dilemma-favour-called-in-refuse-after = You voted against the { $bill } bill while you still owed { $creditor }. They called it a betrayal.
dilemma-favour-called-in-dodge = Abstain and hope it blows over
dilemma-favour-called-in-dodge-after = You abstained. Nobody was fooled: { $creditor } counts it as a promise broken.

dilemma-party-line = the party line
dilemma-party-line-situation = Your party has told you how to vote on the { $bill } bill, sponsored by { $sponsor }. Your ward leans the other way.
dilemma-party-line-party = Vote with the party
dilemma-party-line-party-after = You voted with the party. The whips were pleased; your ward was not.
dilemma-party-line-ward = Vote with your ward
dilemma-party-line-ward-after = You voted with your ward against the party line. The ward noticed; so did the whips.
dilemma-party-line-abstain = Abstain
dilemma-party-line-abstain-after = You abstained. It pleased no one.

dilemma-donor-offer = the donation
dilemma-donor-offer-situation = { $donor } ({ $donor_role }) offers a generous donation to your campaign. In return, they would like to be able to call you.
dilemma-donor-offer-accept = Take the money
dilemma-donor-offer-accept-after = You took { $donor }'s money. Your campaign is richer; you owe them, and a file somewhere notes the gift.
dilemma-donor-offer-decline = Decline, politely but firmly
dilemma-donor-offer-decline-after = You turned { $donor } down. They were offended; working voters liked hearing that you cannot be bought.
dilemma-donor-offer-lapse = Don't answer, and let the offer lapse
dilemma-donor-offer-lapse-after = You let the offer lapse. { $donor } felt snubbed, and the party wondered why you left money on the table.

dilemma-rival-offer = the truce offer
dilemma-rival-offer-situation = { $rival } ({ $rival_role }) suggests a quiet pact: no attacks from either side until the votes are counted.
dilemma-rival-offer-truce = Accept the pact
dilemma-rival-offer-truce-after = You shook on it. { $rival } warmed to you, you owe them for their restraint, and your party thinks you have gone soft.
dilemma-rival-offer-refuse = Refuse, in public
dilemma-rival-offer-refuse-after = You refused, loudly. The party liked the fight; { $rival } heard it in front of everyone.
dilemma-rival-offer-ignore = Ignore it
dilemma-rival-offer-ignore-after = You never answered and slept on it. { $rival } took the silence as an answer.

## Requests (an NPC's goal needs the player): the three became asks (asks.ftl).

## Scenes: what people say when you meet them about it
scene-plant-steward = "{ $memory } And now you want to talk about the plant?"
scene-plant-steward-fresh = "We've never really spoken, you and I. Today would be a good day to start."
scene-plant-owner = "Every cost { $chamber } adds is another shift I can't keep."
scene-workers-steward = "{ $memory } Are you marching with us or not?"
scene-workers-steward-fresh = "We're marching on Saturday. The front row has room."
scene-housing-organiser = "{ $memory } These families can't wait another year."
scene-housing-organiser-fresh = "Come and meet the people on this street. Then tell me about the market."
scene-disaster-helper = "{ $memory } The hall's full of donations, and there are four of us to sort them. Pick up a box."
scene-disaster-helper-fresh = "We're short of everything. Whatever you can bring, bring it."
scene-tax-trader = "{ $memory } Will you sign the petition?"
scene-tax-trader-fresh = "Everyone on this street has signed. Will you?"
scene-pollution-voice = "{ $memory } The children here can taste the air."
scene-pollution-voice-fresh = "Smell that? We'd like someone to measure it."
scene-pollution-owner = "Inspect us into the ground and see where your voters work then."
scene-protest-organiser = "{ $memory } Have you seen what they've done to our street?"
scene-protest-organiser-fresh = "Nobody asked us. Six months of diggers and nobody asked."
scene-favour-creditor = "{ $memory } I'm calling it in."
scene-favour-creditor-fresh = "You said you'd owe me one. This is the one."
scene-party-sponsor = "{ $memory } The party needs you on this one."
scene-party-sponsor-fresh = "The whips are counting. Don't make them count you twice."
scene-donor-donor = "{ $memory } I'd like to help your campaign."
scene-donor-donor-fresh = "I've been watching your work. I'd like to help."
scene-rival-rival = "{ $memory } Let's keep this civil until the count."
scene-rival-rival-fresh = "We don't need to tear each other apart. Not yet."

## Storylines are arcs now (DEC-109): their lines are in arcs.ftl (`arc-rival-*`,
## `arc-favour-*`, `arc-plant-*`).

## Director events and developments (the story so far)
event-decision-opened = A decision awaits you: { $title }.
event-decision-answered = You decided on { $title }.
event-decision-defaulted = Time ran out on { $title }.
event-decision-lapsed = The moment passed on { $title }.
event-storyline-advanced = A storyline moved on.
event-development-crisis = { $town } faces a crisis: { $crisis }.
event-development-crisis-worse = The crisis in { $town } is getting worse: { $crisis }.
event-development-goal = { $name } ({ $role }): { $goal }.
event-development-rival = { $name } is your rival now.
event-chapter-began = A new chapter begins: { $kind }.
event-track-warning = Warning: { $track } is in danger.
event-director-hazard-held = The director held back a hazard in { $town }.
event-fact-discoverable = Something you did may come to light.
chapter-kind-session = a year in office
chapter-kind-campaign = the campaign

## Aftermath: what each effect did
effect-opinion = { $name }: opinion of you { $delta }
effect-approval = Approval of you ({ $who }): { $delta }
effect-approval-hood = Approval of you in { $hood }: { $delta }
effect-awareness = Name recognition ({ $who }): { $delta }
effect-money = Campaign funds: { $delta }
effect-health = Health: { $delta }
effect-slots = Takes { $n } of your slots this turn
effect-standing = Standing with your party: { $delta }
effect-legal = Legal jeopardy: { $delta }
effect-record = Record of work: { $delta }
effect-favour-owed = You owe { $name } a favor
effect-favour-owed-to-you = { $name } owes you a favor
effect-repaid = You repaid { $name }
effect-vote = Your vote on the { $bill } bill: { $vote }
effect-draft = A draft bill: { $bill }
effect-skipped = Not possible any more: { $what }
effect-learn = You learn about { $what }
effect-learned = You learned about { $what }
knows-town-concerns = what the town worries about
knows-hood-concerns = what the neighborhood worries about
knows-broker = who really runs things
knows-person = someone in town
knows-rival-plans = the rival's plans
knows-policy-support = who backs a policy
knows-situational = a proposal on the table
knows-place = a place few people know
effect-who-ward = your ward
effect-who-town = the town
effect-who-hood = { $hood }
effect-who-class-0 = low-income voters
effect-who-class-1 = middle-income voters
effect-who-class-2 = better-off voters
effect-who-classes = { $who } ({ $classes })
vote-yes = yes
vote-no = no
vote-abstain = abstain

## Interface
ui-decisions = Decisions
ui-decisions-none = Nothing needs your answer right now.
ui-decision-count = { $n ->
    [one] 1 decision
   *[other] { $n } decisions
}
ui-decide-by = Decide by { $date }
# A decision settled as this turn ends (0 days left): no date, which would be
# the bar's own.
ui-decide-this-turn = Decide this turn
ui-decide-days = { $n ->
    [0] decide this turn
    [1] 1 day left
   *[other] { $n } days left
}
ui-if-you-dont = If you don't answer: { $option }
ui-who-involved = Who is involved
ui-choose = Choose
ui-chosen = Decided
ui-aftermath = What happened
ui-aftermath-default = You did not answer in time.
ui-why-these = Why this came up
ui-scene-at = At { $place }
ui-scene-go = Meet them there
ui-scene-go-hear = Hear { $name } out at { $place }
ui-decision-about = Who is involved, and why it came up
ui-scene-hint = Going there adds the conversation; you can decide from here.
ui-story-so-far = Story so far
ui-chapter = Chapter { $n }: { $kind }
ui-tension = Tension
ui-storylines = Storylines
ui-decision-kind-climax = Climax
ui-decision-kind-significant = Decision
ui-decision-kind-request = Request
ui-waiting-here = Waiting for you here
ui-costs = Costs
ui-gains = Gains
# A dilemma option's line that both gains and costs (a vote, an
# inspection): listed once, under this heading.
ui-cuts-both-ways = Cuts both ways
ui-not-enough-time = Needs more time than you have left this turn
ui-not-enough-money = Needs more money than you have
alert-decisions = Decisions waiting for you: { $n }.
alert-track-warning = { $track } is in danger. Act before it ends your career.
why-crisis = { $crisis } in { $town }
why-concern = Among the town's worries: { $concern }
why-election = Your seat is up soon
why-storyline = Part of a storyline: { $title }
why-memory = You and { $name } have history
why-goal = What { $name } is after: { $goal }
why-ward = It is happening in your ward
why-pressure = At stake: { $track }
vote-with-party = with your party
vote-with-ward = with your ward
event-director-intervention = The storyteller held chance back ({ $lever }) in { $town }.
favour-decision = A promise over { $subject }

## More dilemmas
dilemma-jobs-plea = the jobless figures
dilemma-jobs-plea-situation = Jobs come up in every conversation in { $town }. { $voice } ({ $voice_role }) asks what you will do for people out of work in { $hood }. { $employer } ({ $employer_role }) says a wage subsidy would let them hire.
dilemma-jobs-plea-subsidy = Draft a wage subsidy for small employers
dilemma-jobs-plea-subsidy-after = You drafted a wage subsidy. { $employer } is pleased; the party worries about the cost, and the jobless wonder when it will reach them.
dilemma-jobs-plea-fair = Organize a jobs fair yourself
dilemma-jobs-plea-fair-after = You spent a day and some campaign money on a jobs fair in { $hood }. A few people found work; many more saw you try.
dilemma-jobs-plea-wait = Say the market will recover
dilemma-jobs-plea-wait-after = You said the market would recover. { $voice } heard a shrug, and so did working families.
dilemma-attack-ad = the attack ad
dilemma-attack-ad-situation = Your party has an attack ad ready on { $rival }. It is sharp, it is mostly fair, and it is your call.
dilemma-attack-ad-run = Pay for it and run it
dilemma-attack-ad-run-after = The ad ran. Everyone knows your name now. { $rival } has stopped being polite about you, and better-off voters winced.
dilemma-attack-ad-clean = Keep the campaign clean
dilemma-attack-ad-clean-after = You pulled the ad. The party thinks you are going soft; { $rival } noticed the courtesy.
dilemma-attack-ad-none = Leave it unanswered
dilemma-attack-ad-none-after = You never answered. The ad sat in a drawer and the party decided you could not make up your mind.
dilemma-debate = the debate
dilemma-debate-situation = { $rival } challenges you to a public debate at the community center, a week before the vote.
dilemma-debate-accept = Accept the challenge
dilemma-debate-accept-after = You debated { $rival } in front of a packed hall. The whole town heard you.
dilemma-debate-decline = Decline
dilemma-debate-decline-after = You declined. { $rival } debated an empty chair, and your ward noticed.
scene-jobs-voice = "{ $memory } People here need work, not speeches."
scene-jobs-voice-fresh = "Half this street is out of work. What are you going to do?"
scene-jobs-employer = "Help with the wage bill and I'll take on three more."
scene-attack-ad = The ad is on the desk at the party office, waiting for your signature.
scene-debate-rival = "{ $memory } Let the voters see us side by side."
scene-debate-rival-fresh = "One stage, two candidates. Unless you're afraid of the questions."

## E3: the dilemma pool (DEC-100 §3). Besides the cast, these read what their
## triggers gave when they opened: `$plant` and `$jobs` (a named plant),
## `$union_share`, `$crowd`, `$proposal_<slot>` (an open proposal's places),
## `$hazard`, `$step`, `$rate`, `$cut`, `$concern_talk`, `$industry`,
## `$vacancy`; and the tiers above the town
## in the constitution's words: `$region`, `$region_office`, `$region_chamber`,
## `$nation_office`, `$nation_chamber`.

dilemma-works-lorries = the trucks at night
dilemma-works-lorries-situation = { $plant } has orders to fill and wants to run its trucks through { $hood } after dark. { $manager } ({ $manager_role }) says the night run keeps { $jobs } jobs safe. { $neighbour } ({ $neighbour_role }) says nobody on their street has slept through since it started.
dilemma-works-lorries-asks = "The orders won't wait for daylight. If the trucks can't run at night, the work goes somewhere else, and the jobs go with it."
dilemma-works-lorries-night = Back the night run: the orders keep the jobs
dilemma-works-lorries-night-after = You backed the night run. { $manager } thanked you; { $neighbour } did not, and { $hood } heard the trucks that night.
dilemma-works-lorries-days = Ask for daytime runs only: the firm will grumble
dilemma-works-lorries-days-after = You asked { $plant } to keep its trucks to the daytime. { $neighbour } said so to everyone on the street. { $manager } said it to head office.
dilemma-works-lorries-walk = Walk the route with both of them and find another way
dilemma-works-lorries-walk-after = You walked the route with { $manager } and { $neighbour } and found a longer road around { $hood }. Neither got all they wanted.
dilemma-works-lorries-out = Stay out of it
dilemma-works-lorries-out-after = You stayed out of it. The trucks kept running, and { $neighbour } stopped asking you.

dilemma-pay-claim = the pay claim
dilemma-pay-claim-situation = In { $town }, { $union_share } jobs in every hundred carry a union card, and the members want a raise. { $steward } ({ $steward_role }) wants you to call the claim fair in public. { $employer } ({ $employer_role }) says the firms can't pay it with { $concern_talk } the way it is.
dilemma-pay-claim-asks = "Our members aren't asking for the moon. Say it's a fair claim. Say it out loud, where the firms can hear you."
dilemma-pay-claim-fair = Call the claim fair
dilemma-pay-claim-fair-after = You called the claim fair. { $steward } read your words out at the gate; { $employer } read them in the paper.
dilemma-pay-claim-restraint = Urge restraint: the jobs come first
dilemma-pay-claim-restraint-after = You urged restraint. { $employer } and the party were glad of it. { $steward } told the members whose side you were on.
dilemma-pay-claim-room = Offer a room and an evening to talk it through
dilemma-pay-claim-room-after = You sat between { $steward } and { $employer } until ten at night. No deal yet, but both of them came back the next week.
dilemma-pay-claim-nothing = Say nothing
dilemma-pay-claim-nothing-after = You said nothing. { $steward } noticed, and so did the members.

dilemma-club-floodlights = the floodlights
dilemma-club-floodlights-situation = The club draws { $crowd } on a Saturday and wants floodlights for evening games. { $chair } ({ $chair_role }) wants your name on the application. { $neighbour } ({ $neighbour_role }) lives behind the pitch in { $hood } and wants their evenings dark.
dilemma-club-floodlights-asks = "We've got the crowd and we've got the field. What we haven't got is light. Will you put your name to it?"
dilemma-club-floodlights-back = Back the lights
dilemma-club-floodlights-back-after = You backed the floodlights. { $chair } put your name in the program; { $neighbour } drew the curtains.
dilemma-club-floodlights-curfew = Propose a ten o'clock curfew on the lights
dilemma-club-floodlights-curfew-after = You proposed the lights go off at ten. { $chair } and { $neighbour } both said it was a start.
dilemma-club-floodlights-neighbours = Side with the neighbors
dilemma-club-floodlights-neighbours-after = You sided with the neighbors. { $hood } was grateful; the bleachers were not.
dilemma-club-floodlights-none = Keep out of it
dilemma-club-floodlights-none-after = You kept out of it. { $chair } found someone else to sign.

dilemma-market-stalls = the market stalls
dilemma-market-stalls-situation = The traders want more stalls at { $proposal_market }, and a proposal is on the table. { $trader } ({ $trader_role }) wants you to draft it. { $neighbour } ({ $neighbour_role }) says the vans start unloading at five.
dilemma-market-stalls-asks = "There are people ready to trade and nowhere to put them. Draft it, and I'll show you a full market."
dilemma-market-stalls-draft = Draft the proposal for more stalls
dilemma-market-stalls-draft-after = You drafted the stalls. { $trader } was pleased; { $neighbour } counted the vans the next morning.
dilemma-market-stalls-vans = Ask the traders to unload after seven first
dilemma-market-stalls-vans-after = You asked the traders to wait until seven. { $neighbour } slept in; { $trader } lost an hour.
dilemma-market-stalls-leave = Leave it for now
dilemma-market-stalls-leave-after = You left the proposal on the table. { $trader } took it as a no.

dilemma-last-bus = the last bus
dilemma-last-bus-situation = The late shift at { $plant } ends after the last bus has left for { $hood }. { $worker } ({ $worker_role }) wants the buses to run later. { $treasurer } ({ $treasurer_role }) says the town can't pay for empty buses.
dilemma-last-bus-asks = "The late shift comes out and the last bus has gone. So people walk. Run one later, that's all we want."
dilemma-last-bus-draft = Draft more buses, later into the night
dilemma-last-bus-draft-after = You drafted later buses. { $worker } told the late shift; { $treasurer } told the party what it would cost.
dilemma-last-bus-taxis = Pay for a shared taxi from your own funds: a stopgap
dilemma-last-bus-taxis-after = You paid for a shared taxi after the late shift for a month. It helped, and it ran out.
dilemma-last-bus-not-now = Not this year
dilemma-last-bus-not-now-after = You said not this year. { $worker } walked home again.

dilemma-port-berths = the new berths
dilemma-port-berths-situation = A proposal for more berths at { $proposal_port } is on the table. { $harbour } ({ $harbour_role }) says it means ships, and work. { $neighbour } ({ $neighbour_role }) says it means trucks through { $proposal_hood } all day.
dilemma-port-berths-asks = "Ships go where there's room to tie up. Make room for them here, and the work comes in with them."
dilemma-port-berths-draft = Draft the berths
dilemma-port-berths-draft-after = You drafted the berths. { $harbour } was delighted. { $neighbour } started counting trucks.
dilemma-port-berths-route = Ask for a truck route away from the houses first
dilemma-port-berths-route-after = You spent a day on the truck route before anything else. { $neighbour } was glad of it; { $harbour } called it a delay.
dilemma-port-berths-wait = Wait
dilemma-port-berths-wait-after = You waited. { $harbour } went to someone else, and the party noticed.

dilemma-clinic-evenings = the clinic hours
dilemma-clinic-evenings-situation = { $proposal_clinic } shuts at five, and a proposal to open it in the evenings is on the table. { $voice } ({ $voice_role }) says people on shifts can't see a doctor without losing a day's pay. { $doctor } ({ $doctor_role }) says the staff are stretched already.
dilemma-clinic-evenings-asks = "Ask anyone on shifts when they last saw a doctor. The clinic shuts at five, and so does their chance."
dilemma-clinic-evenings-draft = Draft the evening hours
dilemma-clinic-evenings-draft-after = You drafted the evening hours. { $voice } was pleased; { $doctor } asked who would work the extra shifts.
dilemma-clinic-evenings-one = Ask the clinic for one late evening a week first
dilemma-clinic-evenings-one-after = You sat down with { $doctor } and got one late evening a week, for a start. { $voice } said it was something.
dilemma-clinic-evenings-leave = Leave it to the clinic
dilemma-clinic-evenings-leave-after = You left it to the clinic. It still shuts at five.

dilemma-mine-inspectors = the safety inspectors
dilemma-mine-inspectors-situation = There is a proposal to send inspectors to { $proposal_mine }. { $steward } ({ $steward_role }) wants it drafted before somebody is hurt. { $manager } ({ $manager_role }) says the firm's own checks are enough, and every inspection stops the work.
dilemma-mine-inspectors-asks = "I don't want to be reading out names at a service. Send somebody in there before it comes to that."
dilemma-mine-inspectors-draft = Draft the inspections
dilemma-mine-inspectors-draft-after = You drafted the inspections. { $steward } told the shift; { $manager } told head office.
dilemma-mine-inspectors-visit = Go and see for yourself
dilemma-mine-inspectors-visit-after = You went in with the morning shift. You came out filthy and better informed, and people talked about it.
dilemma-mine-inspectors-trust = Trust the firm's checks
dilemma-mine-inspectors-trust-after = You left it to the firm. { $manager } was relieved. { $steward } was not.

dilemma-empty-plot = the empty plot
dilemma-empty-plot-situation = { $proposal_hood } has no park, and a proposal to make one on the empty plot is on the table. { $organiser } ({ $organiser_role }) wants it drafted for the children on the street. { $landowner } ({ $landowner_role }) says the plot should hold homes, not swings.
dilemma-empty-plot-asks = "The kids there play in the street, because the street is all there is. And that plot just sits empty."
dilemma-empty-plot-draft = Draft the park
dilemma-empty-plot-draft-after = You drafted the park. { $organiser } told the street; { $landowner } took the plans for homes elsewhere.
dilemma-empty-plot-half = Ask for half a park and half homes
dilemma-empty-plot-half-after = You spent an evening over the plans and asked for half a park and half homes. Neither of them was happy, and both of them said yes.
dilemma-empty-plot-leave = Leave the plot as it is
dilemma-empty-plot-leave-after = You left the plot as it was. The weeds grew, and { $organiser } stopped asking.

dilemma-chimney = the chimney
dilemma-chimney-situation = The smoke from { $proposal_plant } settles on { $proposal_hood } most mornings, and a proposal to clean it up is on the table. { $voice } ({ $voice_role }) wants it drafted. { $owner } ({ $owner_role }) says filters cost money the firm doesn't have.
dilemma-chimney-asks = "Hang a white sheet out over there and it comes in gray. A promise won't clean that. A rule might."
dilemma-chimney-draft = Draft the clean-air rules
dilemma-chimney-draft-after = You drafted the clean-air rules. { $voice } was delighted; { $owner } sent you the quote for the filters.
dilemma-chimney-date = Ask the firm to fit filters by spring, without rules
dilemma-chimney-date-after = You got { $owner } to promise filters by the spring. Promises are cheaper than rules, and { $voice } said so.
dilemma-chimney-wait = Wait for a better year
dilemma-chimney-wait-after = You waited. The smoke did not.

dilemma-disaster-inquiry = the inquiry
dilemma-disaster-inquiry-situation = The { $hazard ->
        [flood] flood
        [storm] storm
        [wildfire] fire
       *[other] disaster
    } is months behind { $town } now, and { $editor } ({ $editor_role }) wants to know why the town was not ready. The paper wants an independent inquiry. { $exec_role } { $exec } says one would only find someone to blame.
dilemma-disaster-inquiry-asks = "My readers want to know why nobody was ready. So do I. Will you call for an inquiry, or do I print that you wouldn't?"
dilemma-disaster-inquiry-call = Call for the inquiry
dilemma-disaster-inquiry-call-after = You called for an inquiry. { $editor } ran it on the front; { $exec } and the party took it personally.
dilemma-disaster-inquiry-back = Back { $exec }: the town needs repairs, not blame
dilemma-disaster-inquiry-back-after = You backed { $exec }. The paper said so, and some readers remembered the water line.
dilemma-disaster-inquiry-later = Say it can wait
dilemma-disaster-inquiry-later-after = You said it could wait. { $editor } wrote that down.

dilemma-law-a-year-on = the law, a year on
dilemma-law-a-year-on-situation = Your { $law } law has been in force a year, and { $critic } ({ $critic_role }) says it has cost more than it gave. They want you to answer in public.
dilemma-law-a-year-on-asks = "A year of that law of yours, and I can show you what it cost. What I can't find is what it gave us."
dilemma-law-a-year-on-defend = Defend it in public
dilemma-law-a-year-on-defend-after = You defended the law at the town meeting. { $critic } was not convinced; the room heard you out.
dilemma-law-a-year-on-hear = Hear them out first, in person
dilemma-law-a-year-on-hear-after = You spent an evening with { $critic } and their figures. You know who backs the law now, and who does not.
dilemma-law-a-year-on-silent = Let the law speak for itself
dilemma-law-a-year-on-silent-after = You said nothing. { $critic } kept talking, and the party wondered why you didn't.

dilemma-rival-credit = the credit
dilemma-rival-credit-situation = { $rival } has been telling { $town } that the { $law } law was their idea. It was yours. The election is less than a year off.
dilemma-rival-credit-asks = "I tell people that law was my idea, and they nod. You could always tell them different. Will you?"
dilemma-rival-credit-correct = Set the record straight
dilemma-rival-credit-correct-after = You set the record straight, with dates. { $rival } took it badly; more people now know your name.
dilemma-rival-credit-share = Share the credit: it cost you nothing to pass
dilemma-rival-credit-share-after = You said the law had many parents. { $rival } was surprised; your party was not pleased.
dilemma-rival-credit-let-go = Let it go
dilemma-rival-credit-let-go-after = You let it go. Some people now think the { $law } law was { $rival }'s.

dilemma-region-letter = the region's letter
dilemma-region-letter-situation = { $step ->
        [rates_up] { $town } raised taxes by { $rate }% to balance last year's books.
       *[other] { $town } cut services by { $cut }% to balance last year's books.
    } A letter has come from { $region_office }, asking to see the next budget before it is voted. { $exec_role } { $exec } wants it handled quietly. { $voice } ({ $voice_role }) wants the services protected whatever the region says.
dilemma-region-letter-asks = "It's one letter. Let me deal with it quietly, before anybody has it on a front page."
dilemma-region-letter-back = Back { $exec }: handle it quietly
dilemma-region-letter-back-after = You backed { $exec } and kept the letter quiet. The party approved; { $voice } heard about it anyway.
dilemma-region-letter-open = Publish the letter and the books
dilemma-region-letter-open-after = You published the letter from { $region_office }. { $town } read it; { $exec } will not forgive the surprise.
dilemma-region-letter-services = Say the services are not for cutting
dilemma-region-letter-services-after = You said the services were not for cutting. { $voice } cheered; the taxpayers' association did not.
dilemma-region-letter-quiet = Keep your head down
dilemma-region-letter-quiet-after = You kept your head down. { $voice } noticed.

dilemma-region-health-money = the health money
dilemma-region-health-money-situation = The health money is set by { $region_chamber }, and { $town }'s share has fallen behind. { $carer } ({ $carer_role }) says the waits in { $hood } are the longest they have seen. They want someone to go to { $region } and say so.
dilemma-region-health-money-asks = "I've run out of ways to tell people to wait. Somebody should go to { $region } and tell them what waiting looks like."
dilemma-region-health-money-delegation = Lead a delegation to { $region_chamber }
dilemma-region-health-money-delegation-after = You took { $carer } and a folder of waiting times to { $region_chamber }. Nobody promised anything, and the papers covered it.
dilemma-region-health-money-town = Promise the town will make up the gap
dilemma-region-health-money-town-after = You promised the town would make up the gap. { $hood } was grateful. The party asked where the money would come from.
dilemma-region-health-money-leave = Say it is the region's job
dilemma-region-health-money-leave-after = You said it was the region's job. It is, and { $carer } is still waiting.

dilemma-region-air-limits = the air limits
dilemma-region-air-limits-situation = New limits on dirty air are coming from { $region_office }, and { $town } lives on { $industry }. { $owner } ({ $owner_role }) has a letter against them and wants your name on it. { $voice } ({ $voice_role }) has a letter for them.
dilemma-region-air-limits-asks = "Those limits were written a long way from here. I've put our side of it in a letter. I'd like your name under mine."
dilemma-region-air-limits-against = Sign { $owner }'s letter against the limits
dilemma-region-air-limits-against-after = You signed against the limits. { $owner } was grateful; { $voice } read your name out at a meeting.
dilemma-region-air-limits-for = Sign { $voice }'s letter for the limits
dilemma-region-air-limits-for-after = You signed for the limits. { $voice } was grateful; { $owner } asked whose jobs you thought paid for clean air.
dilemma-region-air-limits-nothing = Sign neither
dilemma-region-air-limits-nothing-after = You signed neither letter. Both of them noticed.

dilemma-prices-queue = the prices
dilemma-prices-queue-situation = Prices are set a long way from { $town }, by { $nation_chamber } and the markets, but the line at the register is in { $hood }. { $voice } ({ $voice_role }) says people are putting things back. They want to know what you will do here.
dilemma-prices-queue-asks = "I watched somebody put the milk back to afford the bread. What are we going to do about it here?"
dilemma-prices-queue-fund = Draft a hardship fund
dilemma-prices-queue-fund-after = You drafted a hardship fund. { $voice } told the people in line; the better-off asked who would pay.
dilemma-prices-queue-write = Write to { $nation_chamber } and publish the letter
dilemma-prices-queue-write-after = You wrote to { $nation_chamber } and gave the letter to the paper. It was read in { $town }, at least.
dilemma-prices-queue-not-ours = Say prices are not the town's to set
dilemma-prices-queue-not-ours-after = You said prices were not the town's to set. That is true, and { $hood } did not like hearing it.

dilemma-party-conference = the conference speech
dilemma-party-conference-situation = The party's national conference wants a speaker from { $town } on { $concern_talk }. { $chair } ({ $chair_role }) has the speech written, in the party's words.
dilemma-party-conference-asks = "It's a good speech, and it's all there, word for word. You only have to stand up and read it."
dilemma-party-conference-party = Give the party's speech
dilemma-party-conference-party-after = You gave the party's speech, word for word. The hall applauded; at home, some people thought it didn't sound like you.
dilemma-party-conference-own = Give your own speech
dilemma-party-conference-own-after = You threw away the script and talked about { $town }. { $chair } was furious. The local paper printed every word.
dilemma-party-conference-home = Stay home
dilemma-party-conference-home-after = You stayed home. { $chair } found another speaker and remembered.

dilemma-young-leaving = the leavers
dilemma-young-leaving-situation = Most of each year's school leavers in { $town } go to the cities and do not come back. { $teacher } ({ $teacher_role }) wants a reason for them to stay. { $employer } ({ $employer_role }) says the firms would train them if the town shared the cost.
dilemma-young-leaving-asks = "I can tell you the names of the ones who left. I can't tell you many who came back. Give them a reason to stay."
dilemma-young-leaving-apprentices = Draft grants for firms that train school leavers
dilemma-young-leaving-apprentices-after = You drafted grants for firms that train. { $employer } was pleased; the party counted the cost.
dilemma-young-leaving-homes = Draft homes the young can afford
dilemma-young-leaving-homes-after = You drafted homes the young could afford. { $teacher } liked it; { $employer } wanted apprentices.
dilemma-young-leaving-go = Let them go: they come back with children
dilemma-young-leaving-go-after = You said the young would come back in time. { $teacher } has heard that before.

dilemma-trade-fair = the trade fair
dilemma-trade-fair-situation = { $plant } is short of orders, and the national trade fair opens next month, with { $nation_office } walking the stands. { $leader } ({ $leader_role }) wants someone from { $town } there to speak for { $industry }, and says the firm could cover the fare.
dilemma-trade-fair-asks = "Orders get signed by people standing next to each other. Come and stand next to us. The firm can cover the fare."
dilemma-trade-fair-go = Go, at your own expense
dilemma-trade-fair-go-after = You went to the trade fair on your own money and spoke for { $industry }. { $leader } was impressed, and so was the party.
dilemma-trade-fair-firm = Go, and let the firm pay: who would ask?
dilemma-trade-fair-firm-after = You went, and { $leader }'s firm paid. Nobody asked. Yet.
dilemma-trade-fair-letter = Send a letter instead
dilemma-trade-fair-letter-after = You sent a letter. { $leader } read it out to an empty stand.

dilemma-broker-breakfast = the breakfast
dilemma-broker-breakfast-situation = { $broker } has asked you to breakfast, to talk about your { $bill } bill. Nobody in { $town } refuses { $broker } twice, and nobody leaves the table owing nothing.
dilemma-broker-breakfast-asks = "Breakfast, that's all. We'll talk about your bill. The coffee is good, and nobody takes notes."
dilemma-broker-breakfast-go = Go, and listen: you will owe them one
dilemma-broker-breakfast-go-after = You went and listened. You know how { $town } really runs now, and { $broker } knows you owe them.
dilemma-broker-breakfast-refuse = Go, and turn down what they offer
dilemma-broker-breakfast-refuse-after = You ate the breakfast and turned down the offer. { $broker } smiled and paid the check.
dilemma-broker-breakfast-regrets = Send your regrets
dilemma-broker-breakfast-regrets-after = You sent your regrets. { $broker } does not ask three times.

dilemma-paper-endorsement = the endorsement
dilemma-paper-endorsement-situation = { $editor } ({ $editor_role }) will put the paper behind you, if the paper gets your first interview of the campaign and the others wait a week.
dilemma-paper-endorsement-asks = "You give us the first interview, and the others wait a week. Then we tell our readers who we're backing."
dilemma-paper-endorsement-give = Give the paper the first interview
dilemma-paper-endorsement-give-after = You gave the paper the first interview, and the paper gave you its front page. The other outlets remembered.
dilemma-paper-endorsement-all = Talk to every outlet on the same day
dilemma-paper-endorsement-all-after = You talked to every outlet on the same day. { $editor } endorsed nobody, and said why.
dilemma-paper-endorsement-none = No reply
dilemma-paper-endorsement-none-after = You did not reply. { $editor } took that as an answer.

dilemma-worn-pavements = the sidewalks
dilemma-worn-pavements-situation = The sidewalks in { $hood } are cracked and the drains block every time it rains. { $neighbour } ({ $neighbour_role }) has a list of the worst, with photographs. They want to know who to send it to, and they think it is you.
dilemma-worn-pavements-asks = "I've got photographs of the worst of them. I just want to know who to give them to. It's you, isn't it?"
dilemma-worn-pavements-press = Take the list to the officers and press for a date
dilemma-worn-pavements-press-after = You took the list to the officers and would not leave without a date. { $neighbour } told the street.
dilemma-worn-pavements-walk = Walk the street with them and pay for a dumpster
dilemma-worn-pavements-walk-after = You walked { $hood } with { $neighbour } and paid for a dumpster. You know what the street worries about now.
dilemma-worn-pavements-no = Say the budget won't stretch
dilemma-worn-pavements-no-after = You said the budget would not stretch. { $neighbour } kept the photographs.

dilemma-cross-party = the joint letter
dilemma-cross-party-situation = { $colleague } ({ $colleague_role }) sits on the other side of the chamber, but wants what you want on { $concern_talk }. They have drafted a letter for both your names. { $chair } ({ $chair_role }) has heard about it.
dilemma-cross-party-asks = "We agree on this one. It won't happen often. I've left a space under my name for yours."
dilemma-cross-party-sign = Sign it with them
dilemma-cross-party-sign-after = You signed the letter together. { $town } noticed two names from two parties; { $chair } noticed that one of them was yours.
dilemma-cross-party-own = Write your own letter instead
dilemma-cross-party-own-after = You wrote your own letter. It said much the same thing, and { $colleague } knew why.
dilemma-cross-party-decline = Decline
dilemma-cross-party-decline-after = You declined. { $colleague } sent the letter alone.

dilemma-shared-flats = the shared apartments
dilemma-shared-flats-situation = Only { $vacancy }% of homes stand empty in { $town }, and the young are four to an apartment. { $young } ({ $young_role }) wants the town to let builders go higher. { $landlord } ({ $landlord_role }) lets four houses and says the rents are what the market pays.
dilemma-shared-flats-asks = "Four to an apartment, and one bathroom. Let people build a few floors up, and maybe somebody gets a door they can close."
dilemma-shared-flats-build = Draft rules to let the town build up
dilemma-shared-flats-build-after = You drafted the rules to build up. { $young } was pleased; the homeowners on the hill were not.
dilemma-shared-flats-list = Publish a list of fair landlords
dilemma-shared-flats-list-after = You published a list of fair landlords. { $landlord } was not on it, and asked why.
dilemma-shared-flats-market = Let the market sort it out
dilemma-shared-flats-market-after = You left it to the market. { $young } moved in with three others.


## Bills in progress and the favor ledger (M5d part 2)
effect-rider-ward-project = A project for your ward goes into the { $bill } bill
effect-rider-ward-project-for = A project for { $name }'s ward goes into the { $bill } bill
effect-rider-sunset = The { $bill } bill gets a four-year sunset
effect-call-in = { $name } repays the favor they owe you, on the { $bill } bill

dilemma-amendment-for-vote = a vote for a project
dilemma-amendment-for-vote-situation = Your bill, { $bill }, is one vote short, and { $swing } could be that vote. The price: a project in their ward, written into the bill.
dilemma-amendment-for-vote-project = Write in their ward project
dilemma-amendment-for-vote-project-after = The { $bill } bill now pays for a project in { $swing }'s ward. They are on board; other wards grumble at the cost, and so does your party.
dilemma-amendment-for-vote-sunset = Offer a four-year sunset clause instead
dilemma-amendment-for-vote-sunset-after = You put a four-year sunset on the { $bill } bill. { $swing } is warmer, and the law, if it passes, will need renewing.
dilemma-amendment-for-vote-merits = Let it pass on its merits
dilemma-amendment-for-vote-merits-after = You kept the { $bill } bill clean and spent the evening at home. { $swing } took it as a no.

dilemma-sponsor-rider = a project for your ward
dilemma-sponsor-rider-situation = { $sponsor } wants your yes on the { $bill } bill, and offers to write in a project for your ward.
dilemma-sponsor-rider-take = Take the project and vote yes
dilemma-sponsor-rider-take-after = Your ward gets its project in the { $bill } bill, and you voted yes. Other wards' councilors noticed what it cost.
dilemma-sponsor-rider-ward = Vote as your ward wants, no project
dilemma-sponsor-rider-ward-after = You voted on the { $bill } bill as your ward leans, and turned down the project. { $sponsor } expected better.
dilemma-sponsor-rider-decline = Decline and abstain
dilemma-sponsor-rider-decline-after = You abstained on the { $bill } bill. { $sponsor } read it as a snub.

dilemma-whip-deal = the party's deal
dilemma-whip-deal-situation = { $whip } has a deal: vote with the party on the { $bill } bill, against your ward's mood, and the party pays toward your campaign.
dilemma-whip-deal-take = Take the deal
dilemma-whip-deal-take-after = You voted with the party on the { $bill } bill. The money arrived; your ward noticed which way you went.
dilemma-whip-deal-haggle = Haggle: less money, but the whip owes you one
dilemma-whip-deal-haggle-after = A long evening at the party office: less money, but { $whip } now owes you one. You voted with the party on the { $bill } bill.
dilemma-whip-deal-refuse = Refuse and vote with your ward
dilemma-whip-deal-refuse-after = You voted with your ward on the { $bill } bill. { $whip } marked you down as against the party.
dilemma-whip-deal-counted = Say nothing; the whip counts you in
dilemma-whip-deal-counted-after = You never answered, so { $whip } counted you with the party on the { $bill } bill: no money, and your ward saw how you voted.

dilemma-call-in-favour = the favor owed
dilemma-call-in-favour-situation = { $debtor } owes you a favor, and the { $bill } bill is short of votes.
dilemma-call-in-favour-call = Call it in quietly
dilemma-call-in-favour-call-after = { $debtor } paid what they owed: their vote leans toward the { $bill } bill now. The debt is clear, and so is the slight chill.
dilemma-call-in-favour-public = Call it in where others can see
dilemma-call-in-favour-public-after = Everyone saw { $debtor } come around on the { $bill } bill. It looks like work; { $debtor } feels used.
dilemma-call-in-favour-save = Save it for something bigger
dilemma-call-in-favour-save-after = You kept the favor in your pocket. { $debtor } was relieved; the party wonders why the { $bill } bill is stuck.

dilemma-favour-for-vote = a favor for a vote
dilemma-favour-for-vote-situation = { $sponsor } needs votes for the { $bill } bill and offers you a favor in return.
dilemma-favour-for-vote-deal = Vote yes; they owe you one
dilemma-favour-for-vote-deal-after = You voted for the { $bill } bill, and { $sponsor } owes you a favor. Your ward will judge the vote on its own.
dilemma-favour-for-vote-ward = Vote as your ward wants
dilemma-favour-for-vote-ward-after = You voted on the { $bill } bill as your ward leans and took nothing for it. { $sponsor } wanted more.
dilemma-favour-for-vote-not-yet = Say you need to think
dilemma-favour-for-vote-not-yet-after = You put { $sponsor } off. They took the hint.

dilemma-creditor-against-rival = the debt and the bill
dilemma-creditor-against-rival-situation = { $creditor } is calling in the favor you owe: vote down { $rival }'s bill, { $bill }.
dilemma-creditor-against-rival-sink = Vote it down and clear the debt
dilemma-creditor-against-rival-sink-after = You voted against the { $bill } bill. The debt to { $creditor } is paid; { $rival } knows who sank it.
dilemma-creditor-against-rival-merits = Vote on the merits
dilemma-creditor-against-rival-merits-after = You voted on the { $bill } bill as your ward leans, debt or no debt. { $creditor } calls it a promise broken.
dilemma-creditor-against-rival-dodge = Abstain
dilemma-creditor-against-rival-dodge-after = You abstained on the { $bill } bill. Neither side thanks you.

scene-amendment-swing = "{ $memory } Put my ward in your bill and you have my vote."
scene-amendment-swing-fresh = "I could vote for your bill. My ward would need a reason to let me."
scene-rider-sponsor = "{ $memory } There's room in this bill for something in your ward."
scene-rider-sponsor-fresh = "Help me get this through, and your ward gets something out of it."
scene-whip-whip = "{ $memory } The party looks after those who look after it."
scene-whip-whip-fresh = "One vote, with the party. The campaign fund is generous to friends."
scene-call-in-debtor = "{ $memory } I know what I owe you. Is this when you want it?"
scene-call-in-debtor-fresh = "I haven't forgotten I owe you. Just tell me when."
scene-favour-vote-sponsor = "{ $memory } Vote with me on this, and I'll be there when you need me."
scene-favour-vote-sponsor-fresh = "I need one more yes. I don't forget people who help."
scene-creditor-rival-creditor = "{ $memory } You owe me. Sink that bill and we're square."
scene-creditor-rival-creditor-fresh = "You remember our arrangement. Here's how you settle it."
