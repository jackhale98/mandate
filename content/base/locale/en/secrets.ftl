# Secrets (E9; ENGAGEMENT §5): what the player hears, digs into and tips
# off. The engine emits keys and facts; every sentence is here (DEC-054).

## What a private fact is (noun phrases, as fact-* in media.ftl).
fact-debts = debts that cannot be paid
fact-planned-closure = a plan to close a works

## A secret in the notebook: the line, then what is known at `known` and
## at `detailed`. Arguments: the cast's names (`subject`, `creditor`,
## `steward`) and the place a works secret is about (`site`).
secret-envelope = { $subject } took money for a favor
secret-envelope-known = Someone paid { $subject } to see things their way. It was cash, and it was recent.
secret-envelope-detailed = You know who paid { $subject } and when. It would stand up in print.
secret-debts = { $subject } owes money
secret-debts-known = { $subject } owes { $creditor }, and cannot pay.
secret-debts-detailed = { $creditor } has been carrying { $subject }'s debts for a year and wants something for the wait.
secret-planned-closure = { $subject } knows something about { $site }
secret-planned-closure-known = Head office has { $site } on a list. { $subject } has seen it.
secret-planned-closure-detailed = { $subject } has the date head office means to close { $site }, unless the numbers change.

## Leads: whom to ask, where to dig.
lead-secret-person = { $to_person } knows more than they say.
lead-secret-person-unnamed = Someone knows more than they say ({ $to_role_key }).
lead-secret-place = The files at the { $to_kind_key } might show more.

## How a secret was learned.
learned-frame = What brought you here

## Asking around (a talk choice with anyone).
talk-secret-ask = Ask what they've heard
talk-secret-ask-say = Heard anything going around I should know about?
talk-secret-ask-reply = Maybe. Depends who's asking.
talk-secret-told-heard = It's only talk, and you didn't hear it from me.
talk-secret-told-known = Between us? I know it for a fact.
talk-secret-told-detailed = I'll tell you all of it, because it's you.
talk-secret-told-nothing = Nothing worth repeating.
# No secret to tell, but gossip about someone they know (DEC-091, amended
# 2026-12-16). It may be wrong: it is one person's word ($fact from $fact_key:
# `gossip-fact-close-to|owes|hides`, with $other).
talk-secret-told-gossip = Only what's going round: { $about } { $fact }.
outcome-secret-told-heard = A rumor from { $name }: { $line }.
outcome-secret-told-known = { $name } told you: { $line }. { $detail }
outcome-secret-told-detailed = { $name } told you all of it. { $detail }
outcome-secret-nothing = { $name } had nothing to tell you.
outcome-secret-gossip = { $name } passed on some gossip: { $about } { $fact }. It's one person's word.

## Digging into it (one slot, at the town hall's records, the newspaper's
## files, the union hall's archive).
action-investigate = Dig into it
ui-secret-dig = Dig into it ({ $odds }%)
ui-secret-dig-title = Dig into it: a slot at the records, files or archive. { $odds }% chance to learn more.
ui-secret-tip = Tip off the press
ui-secret-tip-title = Tell a reporter at the paper (a slot). { $exposed }% chance { $subject } learns it was you.
ui-secret-out = It's out
ui-secret-dig-here = Dig into what you've heard
ui-secret-dig-help = A slot here can turn up more about something you've heard. The chance shown is the chance it works.
ui-secret-dig-none = You haven't heard anything worth digging into.
outcome-investigate-found = You dug into it and found more. { $detail }
outcome-investigate-nothing = You dug for hours and found nothing new. ({ $odds }% chance each try.)

## Tipping off the press (a talk choice with a reporter at the paper).
tip-choice = Tip them off: { $line }
tip-say = I have something for you, if you can stand it up.
tip-reply = Give me what you've got. If it checks out, it runs.
tip-cost-exposed = { $exposed }% chance { $subject } learns it was you
action-tip-press = Tip off the press
outcome-tip-press = You gave { $name } the story: { $line }. It runs this week.
outcome-tip-press-exposed = You gave { $name } the story: { $line }. { $subject } knows it came from you.

## The subject remembers who exposed them.
memory-exposed-me = You gave the papers their secret ({ $year }).
scene-quote-exposed-me = You went to the papers about me, back in { $year }.

## The front page of a run that opens before anything is public: the
## frame's secret (DEC-101 §2).
pitch-plant-secret = Short weeks at { $plant }, and nobody says why
pitch-plant-secret-standfirst = { $plant } has cut its { $jobs } people to short weeks. { $owner } runs it and isn't saying what head office plans; { $steward } wants to know before the floor does.
