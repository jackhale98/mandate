## Knowledge is earned (DEC-091): what views show where the player does not
## know something yet, the knowledge levels, the notebook's titles and how
## things were learned. Arguments named `…_key` are Fluent keys.

# Levels.
knowledge-level-unknown = Not known yet
knowledge-level-heard = Heard of
knowledge-level-known = Known
knowledge-level-detailed = Known in detail
knowledge-as-of = as of { $month }/{ $year }
knowledge-stale = old figures
knowledge-rumoured = rumored
knowledge-lead = Lead

# Placeholders (unknown → the placeholder, and the lead where there is one).
knowledge-broker-unknown = Someone runs things here — ask around.
knowledge-priorities-unknown = Not known yet — ask around.
knowledge-concerns-unknown = What worries people here isn't known yet — ask around.
knowledge-person-unnamed = Someone you haven't met
knowledge-stances-unknown = Stances not known yet — talk to them.
knowledge-character-unknown = You know little about them yet. Talk to them to learn more.
knowledge-support-unknown = Who supports it isn't known yet — ask around.
knowledge-proposal-stub = You've only heard of this. Find out more before drafting it.
knowledge-goals = Wants: { $list }
knowledge-favours-with = Owes or is owed by: { $list }

# Support in a word (from the overall figure; always shown).
support-band-popular = Popular
support-band-divisive = Divisive
support-band-unpopular = Unpopular

# The need part of a policy's support (M6_ENGINE_CONTRACTS §2.22): how much
# the place needs what it answers. $concern is the worry's talk phrase.
need-low = Few here worry about { $concern }; few see the point.
need-low-waste = Few here worry about { $concern }; those who mind the tax call it a waste.
need-some = Some here worry about { $concern }.
need-pressing = Many here worry about { $concern }; they see the point.
need-hazard-low = There is little risk here of what it guards against; few see the point.
need-hazard-low-waste = There is little risk here of what it guards against; those who mind the tax call it a waste.
need-hazard-some = There is some risk here of what it guards against.
need-hazard-pressing = The risk here is real; people see the point.
ui-need-figure = Need { $level } of 100: values count ×{ $factor }.

# What the rival is planning ($rival: their name).
rival-plan-something = { $rival } is planning something.
rival-plan-seat = { $rival } means to run for { $seat }.
rival-plan-focus = { $rival } means to run for { $seat }, campaigning on { $focus }.
rival-seat-office = { $post }
rival-seat-ward = your seat in ward { $ward }

# The notebook: sections and titles.
notebook-section-people = People
notebook-section-neighbourhoods = Neighborhoods
notebook-section-power = Who runs things
notebook-section-proposals = Proposals
notebook-section-places = Places
notebook-section-rival = The rival
notebook-section-support = Support for policies
notebook-section-secrets = Secrets
notebook-town-concerns = What { $town } worries about
notebook-hood-concerns = What { $hood } worries about
notebook-broker = Who really runs { $town }
notebook-person = { $name }
notebook-rival-plans = What the rival is planning
notebook-policy-support = Who supports { $policy }
notebook-bill-impact = What { $policy } would do
notebook-proposal = { $policy }
# Under a proposal's name: where it stands.
ui-notebook-proposal-state = { $state ->
        [open] A proposal on the table
        [drafted] A proposal, now a bill
       *[lapsed] A proposal that left the table
    }
notebook-situational = { $policy }
notebook-place = { $place }, { $hood }
notebook-layer = A map of { $town }
notebook-secret = { $secret }
notebook-secret-gossip = Gossip about someone

# How something was learned.
learned-start = What you knew from the start
learned-local-option = Local knowledge
learned-primer = A party contact's briefing
learned-visit = A visit: { $kind }
learned-overheard = Overheard: { $kind }
learned-action = { $action }
learned-met = Meeting { $person }
learned-service = { $service }
learned-story = The paper
learned-decision = A decision you faced
learned-council = Council business
learned-sponsor = A sponsor's briefing
learned-proposal = A proposal on the table
learned-talk = Talking with { $person }
learned-lab = The lab

# Places with purpose (PL1): what a visit teaches.
notebook-sector = { $sector } in { $town }: { $outlook ->
        [growing] taking people on
        [shedding] letting people go
        [steady] steady
       *[other] how it is doing
    }
notebook-site = Conditions at { $place }{ $pollution ->
        [high] : heavy pollution
        [some] : some pollution
        [low] : clean air
       *[other] {""}
    }{ $hazard ->
        [high] , badly exposed to floods or fire
        [some] , some risk of floods or fire
       *[other] {""}
    }
notebook-service = What { $place } needs{ $need ->
        [high] : badly stretched
        [some] : stretched in places
        [low] : coping
       *[other] {""}
    }

## Power shapes (DEC-117) and how sure the player can be (FALLIBLE_ANSWERS §4).
shape-patron = One patron
shape-open = Power in the open
shape-camps = Two camps
shape-family = A family
shape-paper = The paper
shape-nobody = Nobody in charge
confidence-one_says = One person says
confidence-people_agree = People agree
confidence-seen = You have seen it

## What the player believes (FALLIBLE_ANSWERS §4, §6.5): each claim heard,
## who said it and how close they stand to power, and what showed a claim wrong.
claim-person = { $name }
claim-nobody = Nobody runs things
claim-stands = Will run for { $seat }
claim-not-standing = Won't run again
claim-gossip-close-to = Close to { $other }
claim-gossip-owes = Owes { $other }
claim-gossip-hides = Has something to hide
closeness-near = well placed to know
closeness-middling = might have heard
closeness-far = far from it
refuted-broker-lobby = Shown wrong: lobbying them moved nobody
refuted-broker-favour = Shown wrong: the favor delivered nothing
refuted-broker-oppose = Shown wrong: standing up to them changed nothing
refuted-broker-expose = Shown wrong: the story fell apart
refuted-filed = Shown wrong: they filed for another race
refuted-gossip = Shown wrong: they denied it when word got back
refuted-lobby-broker = Shown wrong: naming them moved nobody
refuted-other = Shown wrong
rival-plan-not-standing = { $rival } doesn't mean to run again.
rival-seat-ward-other = the seat in ward { $ward }
