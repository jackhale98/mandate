## The main screen (DEC-088): the walkable street, the town map overlay
## (DEC-086), the bar, the pocket's tabs and the night between turns.
## UI strings only; the engine never asks for these.

# The town map overlay.
ui-town-map = Town map
ui-town-map-open = Map
ui-town-map-close = Close the map
ui-town-map-pick = tap a place to walk there
ui-town-map-label = Map of { $town }: { $n } places to go. Tap one to walk there; the pocket's Places tab has the same places as text.
ui-town-map-help = Drag to pan, pinch or scroll to zoom. Arrow keys move between places, Enter goes there.
ui-town-map-fit = Show the whole town
ui-town-map-zoom-in = Zoom in
ui-town-map-zoom-out = Zoom out
ui-town-map-waiting = { $what } waiting
ui-town-map-vote = Vote to cast
ui-town-map-quiet = { $place }: nothing to do here yet.
# The laws' marks on a neighborhood (a row of badges under its name; read with its button).
ui-town-map-laws = laws you can see here: { $list }
ui-town-map-laws-count = { $n ->
    [one] One neighborhood shows a law's mark; its badge is read with its name.
   *[other] { $n } neighborhoods show laws' marks; their badges are read with their names.
}
ui-town-map-law-works-approved = works approved, not yet begun
ui-town-map-law-works-building = works being built
ui-town-map-law-works-open = new works open
ui-town-map-law-works-stalled = works stalled, half-built
ui-town-map-law-works-abandoned = works abandoned
ui-town-map-law-homes = new homes being built
ui-town-map-law-rent = rents capped, notices on doors
ui-town-map-law-grants = stores trading on business grants
ui-town-map-law-kept = greens kept, new planting
ui-town-map-law-transit = a new bus timetable at the stop
ui-town-map-law-clinic = the clinic's longer hours posted
ui-town-map-law-other = a law's mark
# A disaster's marks on a neighborhood (badges before the laws'; read with its button).
ui-town-map-disasters = a disaster here: { $list }
ui-town-map-disasters-count = { $n ->
    [one] One neighborhood shows a disaster's mark; its badge is read with its name.
   *[other] { $n } neighborhoods show disasters' marks; their badges are read with their names.
}
ui-town-map-disaster-sinkhole = a sinkhole, the road closed
ui-town-map-disaster-sinkhole_works = works over a sinkhole
ui-town-map-disaster-flood = homes damaged by a flood
ui-town-map-disaster-storm = homes damaged by a storm
ui-town-map-disaster-wildfire = homes damaged by a fire
ui-town-map-disaster-earthquake = homes damaged by an earthquake
ui-town-map-disaster-subsidence = homes damaged by the ground giving way
ui-town-map-disaster-away = people out of their homes
ui-town-planning = Laying out the town…
# The map overlay's two maps.
ui-map-scope = Which map
ui-map-scope-town = Town
ui-map-scope-country = Country
ui-map-country-title = The country
ui-map-country-pick = tap a town to see it

# The street.
ui-town-street = Street
ui-town-street-label = The streets of { $town }, drawn. Tap a building to walk to it, or walk with the arrow keys or W A S D (Shift to hurry) and press Enter at a door to go in. The pocket's Places tab has every place as text.
ui-town-street-help = Tap a building to walk there. Drag to look around, pinch or scroll to zoom. With a keyboard: arrows or W A S D walk, Enter goes in.
ui-town-street-loading = Drawing the streets…
# The hint at a door the player stands at (keyboard walking).
ui-town-street-enter = Enter: { $place }
ui-town-where-zone = You are in { $zone }
## Which build this is (title screen, "Report a problem").
ui-build-id = Build { $id }
ui-build-id-hint = Which build of the game this is: say it when you report a problem.
## The bottom bar's date on a narrow phone: the day and a short month.
ui-date-short = { $month } { $day }
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dec

# The night between turns.
ui-passage-day = A day later
ui-passage-week = A week later
ui-passage-weeks = { $n } weeks later
ui-passage-days = { $n } days later
ui-passage-working = The days pass…
ui-passage-skip = Tap to continue

# The bar and the pocket (DEC-113): two sides under one switch, Today and the
# Notebook; the ⋯ menu at the top; the bar's two counts.
ui-skip-places = Skip to Places
ui-game-bar = Game
ui-agenda-choose = Choose an action. It walks you there.
ui-pocket-tabs = Pocket sections
ui-pocket-tab-today = Today
ui-pocket-tab-notebook = Notebook
ui-pocket-more = More
ui-pocket-dock = Keep the pocket open beside the town
ui-pocket-dock-hint = Dock the pocket beside the town
ui-pocket-undock-hint = Let the pocket close when you go somewhere
ui-notebook-new-count = { $n } new in your notebook
ui-needs-count = { $n ->
    [one] One thing needs you
   *[other] { $n } things need you
}
ui-town-hood-worry = Worried most about { $concern }

## Today: what needs you, what is under way, and what comes next.
ui-needs-you = Needs you
ui-under-way = Underway
ui-nothing-waiting = Nothing is waiting on you.
ui-need-decision = Decision
ui-need-vote = Your vote
## What the player's ballot is worth (`BillView.vote_weight`): short on Today, in full where the vote is cast.
need-vote-close = it may decide it
need-vote-passes = set to pass without it
need-vote-fails = set to fail even with it
ui-vote-weight-close = It is close. As things stand, your vote may decide it.
ui-vote-weight-passes = As things stand it passes with or without you. Your vote is for the record.
ui-vote-weight-fails = As things stand it fails with or without you. Your vote is for the record.
ui-need-asks = { $who } asks
ui-by-date = by { $date }
ui-choose-label = Choose: { $what }
ui-arc-to-do = { $n ->
    [one] 1 to do
   *[other] { $n } to do
}
ui-and-more = And { $n } more
ui-settled-lately = Settled lately
ui-today-do = Things to do
ui-take-action = Take an action
ui-take-action-hint = Canvass, press, fundraise, lobby and { $n } more
ui-election-in = { $n ->
    [0] Election this turn
    [one] Election tomorrow
   *[other] Election in { $n } days
}
ui-bill-yours = your bill
ui-go = Go
ui-show-the-other = { $n ->
    [one] Show the other one
   *[other] Show the other { $n }
}

## The Notebook (DEC-091, DEC-113): one row of four tabs, search at its end.
## What is known is listed; nothing counts how much (knowledge is not a
## checklist). The lead-notebook-* keys are the engine's standing leads (where
## such things are usually learned); every other key here is asked for by the UI.
ui-notebook-tabs = Notebook
ui-notebook-tab-people = People
ui-notebook-tab-places = Places
ui-notebook-tab-town = Town
ui-notebook-tab-policies = Policies
ui-notebook-close = Hide the notebook
ui-notebook-filter = Search the notebook
ui-notebook-filter-placeholder = Names, places, worries…
ui-notebook-filter-none = Nothing you know matches “{ $q }”.
ui-notebook-search-close = Stop searching
ui-notebook-search-hint = Type a name, a place or a worry.
ui-search-worries = Worries
ui-search-known = What you know
ui-search-find-out = How to find out
ui-search-not-known = You don't know this yet: { $what }.
ui-notebook-new = New
ui-notebook-new-note = { $n ->
    [one] One new entry since you last looked.
   *[other] { $n } new entries since you last looked.
}
ui-notebook-lead = To find out
ui-notebook-go = Go there
ui-notebook-here = You are here
ui-notebook-cares = Cares about { $issue }
ui-notebook-owes = Owes favors to { $name }
ui-notebook-rumoured = (rumored)
ui-notebook-stake = Their stake: { $stake }
ui-notebook-top-worry = Top worry: { $a }
ui-notebook-worries-2 = Worries: { $a }, { $b }
ui-notebook-worries-3 = Worries: { $a }, { $b }, { $c }
ui-notebook-support = { $band }: net support { $pct } points
ui-notebook-support-band = { $band }
ui-notebook-rival = The rival: { $name }
ui-notebook-rival-something = Planning something
ui-notebook-rival-seat = Means to contest { $seat }
ui-notebook-rival-focus = Campaigning on { $issue }
ui-notebook-rival-not-standing = Doesn't mean to run again
ui-notebook-nobody = Nobody runs things
ui-belief-what-people-say = What people say
ui-belief-disagree = People disagree
ui-belief-you-believe = What you believe
ui-belief-said-by = { $who } ({ $role }), { $closeness }
ui-belief-said-on = { $what } · { $date }
ui-belief-no-sources = What you have always known
ui-belief-refuted = Shown wrong
ui-power-shape = How power is held
ui-power-holders = Who holds it
ui-power-family = The { $family } family
ui-rival-plan-sure = How sure you are
ui-notebook-place-kind = { $kind }
ui-notebook-proposal-reason = { $reason }
ui-notebook-empty-policies = You don't know who supports what yet. The party office's polls would tell you.
ui-notebook-today = { $n ->
    [one] You learned something new.
   *[other] You learned { $n } new things.
}
ui-notebook-today-open = Open the notebook
ui-places-now = Matter now
ui-places-known = What you have found out
ui-places-count = { $n ->
    [one] 1 place
   *[other] { $n } places
}
ui-town-talk = Talk in town
ui-loose-ends = Loose ends
ui-policies-known = Who supports what
ui-local-knowledge = Start with local knowledge
ui-local-knowledge-help = You grew up here: start knowing the town's people and worries, and who really runs things.
lead-notebook-canvass = Canvass { $to_hood } to hear what worries people there.
lead-notebook-hidden-place = { $place }: you have heard it is in { $hood }. Walk the streets of { $to_hood } to find it.
lead-notebook-worries = Ask around at the { $to_kind }: people there talk about what worries the town.
lead-notebook-rival = The party's internal polls would show what { $rival } is planning.
lead-notebook-polls = The party's internal polls would show who supports { $policy }.

# The country map's layers (DEC-089): names, units and notes from the
# registry (`map_layers.jsonc`), then the picker, legend, readout and table.
map-layer-population = Population
map-layer-population-unit = Residents
map-layer-density = Density
map-layer-density-unit = Residents per km²
map-layer-unemployment = Unemployment
map-layer-unemployment-unit = Share of workers without a job
map-layer-unemployment-note = Gray: close to the national rate of { $mid }. Blue is lower, red is higher.
map-layer-median-income = Median income
map-layer-median-income-unit = A year, per working-age adult
map-layer-rent = Rent
map-layer-rent-unit = A month, for a typical home
map-layer-industry = Main industry
map-layer-industry-unit = What each town's jobs are known for
map-layer-industry-note = The industry largest for its size compared with the country, public services aside.
map-layer-industry-detail = { $pct }% of local jobs
map-layer-resource = Resources
map-layer-resource-unit = Each town's strongest natural resource
map-layer-resource-note = The resource each town is richest in compared with the rest of the country: farmland, timber, minerals, fishing, energy or scenery.
map-layer-resource-detail = index { $pct } of 100
ui-map-legend = Legend
ui-map-legend-under = under { $hi }
ui-map-legend-range = { $lo }–{ $hi }
ui-map-legend-over = { $lo } and over
ui-map-legend-other = Other
ui-map-legend-unknown = Unknown
ui-map-legend-towns = { $n ->
    [one] 1 town
   *[other] { $n } towns
}
ui-map-per-km2 = { $n }/km²
ui-map-readout-hint = Tap a town to read its figure.
ui-map-as-of = As of { $date }
ui-map-list = List
ui-map-list-show = Show the towns as a list
ui-map-list-hide = Back to the map
ui-map-table-caption = Towns by { $layer }
ui-map-table-town = Town
ui-map-table-sort = Sort by { $col }
ui-map-table-open = Open { $town }
ui-map-class = Class { $n } of { $total }
ui-map-details = Details
## Talk panel (DEC-093): talking to someone by topic, and the worry raised
## on a canvass (DEC-091). `talk-why-*` are the engine's reasons a topic
## can't be asked now (`TopicView.unavailable_key`).

talk-why-time = You're out of time this turn.
talk-why-late-used = You've already used the late slot this turn.
talk-why-late-here = Late at night, people only talk where private meetings are held.
talk-why-needs-subject = Choose what to ask about first.
talk-why-role = They're not the person to ask about that.
talk-why-place = That isn't talked about here.
talk-why-not-now = That isn't something to ask them now.
talk-why-owe = You already owe them too much.
talk-why-away = They aren't here. Go to them first.
talk-why-about = You know of nothing like that in town.
talk-why-other = You can't ask that right now.
ui-talk = Talk
ui-talk-to = Talk to { $name }
ui-talk-with = Talking with { $name }
# Beside someone's role while they stand against you for the same post.
ui-person-against = { $role } · running against you
ui-talk-with-stranger = Talking with someone you haven't met
ui-talk-about-none = Nothing in particular
ui-talk-odds = { $pct }% chance
ui-talk-asked = asked this week
ui-talk-cost-half = A conversation takes half a slot. { $left ->
    [one] One slot left this turn.
   *[other] { $left } slots left this turn.
}
ui-talk-cost-slot = A conversation takes a slot. { $left ->
    [one] One slot left this turn.
   *[other] { $left } slots left this turn.
}
ui-talk-cost-half-left = This one uses the half slot you have left.
ui-talk-cost-late = Late at night it uses the late slot, and costs health.
ui-talk-out-of-time = You're out of time this turn. End the turn to talk again.
ui-talk-late = Late at night (the late slot)
ui-talk-away = They're at { $place }.
ui-talk-moved-on = You've talked. The day moved on, and they've gone to { $place }.
ui-talk-go = Go to { $place }
ui-talk-nowhere = You can't find them anywhere you can go right now.
ui-talk-opinion-hostile = Hostile toward you
ui-talk-opinion-cool = Cool toward you
ui-talk-opinion-neutral = Neutral toward you
ui-talk-opinion-warm = Warm toward you
ui-talk-opinion-friendly = Friendly toward you
ui-talk-kind-place = Places
ui-talk-kind-person = People
ui-talk-kind-hood = Neighborhoods
ui-talk-kind-bill = Bills
ui-talk-kind-template = Policies
ui-talk-kind-rival = Your rival
ui-talk-kind-proposal = Proposals
# A neighborhood with its town's name, named as the town center (M6 note 19).
ui-hood-centre = { $centre_town } town center
ui-talk-warmer = { $name } seems warmer toward you.
ui-talk-cooler = { $name } seems cooler toward you.
ui-talk-street-hint = Enter: talk to { $name }
ui-talk-street-someone = Someone
ui-talk-street-near = { $name } is here. Press Enter to talk.
ui-canvass-worry = Talk about
ui-canvass-worry-none = No particular issue
ui-canvass-worry-top = their top worry
ui-canvass-worry-town = a town worry
ui-canvass-fit-strong = a strong fit
ui-canvass-fit-fair = a fair fit
ui-canvass-fit-weak = a weak fit
ui-canvass-effect = { $issue } here: { $fit }, { $times } the effect.
ui-canvass-effect-band = { $issue } here: { $fit }.
ui-canvass-effect-unknown = How well { $issue } goes down here isn't known yet.
ui-canvass-general = A general canvass, on no worry in particular.
ui-canvass-no-worries = You don't know what worries people here yet.
ui-canvass-landed-strong = You raised { $issue }: it struck a chord.
ui-canvass-landed-fair = You raised { $issue }: it went down fairly well.
ui-canvass-landed-weak = You raised { $issue }: it fell flat here.

## Dialogue mode (DEC-093): a conversation as a dialogue box at the bottom
## of the screen with speech bubbles over the speakers (in the street) or
## beside a portrait (anywhere else). The topics and the replies are the
## engine's; these are the box's own words.

ui-dlg-stranger = Someone you haven't met
ui-dlg-cost-half = Talking ½ slot · { $left } left
ui-dlg-cost-slot = Talking 1 slot · { $left } left
ui-dlg-cost-late = The late slot
ui-dlg-out-of-time = Out of time
ui-dlg-odds = { $pct }%
ui-dlg-choices = What to say
ui-dlg-continue = Continue ({ $n } of { $total })
ui-dlg-goodbye = Goodbye
ui-dlg-back = Back
ui-dlg-search = Search
ui-dlg-search-none = Nothing matches “{ $q }”.
ui-dlg-asked-about = { $topic }: { $about }
ui-dlg-says = { $name }: { $line }
ui-dlg-noted = Noted: { $what }
ui-dlg-noted-more = Noted: { $what }, and { $more } more
ui-dlg-noted-open = Open your notebook
## Report a problem
ui-report = Report a problem
ui-report-intro = Something wrong? Save a report file and send it to the developers. With it they can replay your game exactly as it happened.
ui-report-contains = The file holds:
ui-report-item-run = this game's seed and settings, and every move you made in it
ui-report-item-save = the game as it is now (its save)
ui-report-item-errors = the last few error messages, if there were any
ui-report-item-device = your screen size and your browser's name
ui-report-item-note = what you write below
ui-report-privacy = Nothing personal beyond that. Nothing is sent anywhere: the file is saved on this device (or offered to your phone's share sheet), and you choose whom to send it to.
ui-report-describe = What happened? (optional)
ui-report-describe-hint = What you did, what you expected, and what you saw instead.
ui-report-save = Save report file
ui-report-working = Preparing the report…
ui-report-done = Saved { $file } ({ $size }).
ui-report-shared = Shared { $file } ({ $size }).
ui-report-failed = The report could not be made.
ui-report-no-game = No game is open: the report holds your latest saved game, if there is one.
ui-report-engine-failed = The game engine stopped. The report holds your latest saved game instead.

## Interiors
# Walking into a place from the street (DEC-088): the room, its hotspots, the door.
ui-interior-label = Inside { $place }. Arrow keys walk; Enter talks to the person beside you, uses the counter or desk you stand at, or goes out at the door; Escape goes out.
ui-interior-leave = Leave
ui-interior-seat = Take your seat
ui-interior-vote = Go to the vote
ui-interior-door = Out
ui-interior-entered = You go into { $place }.
ui-interior-left = You step back out into the street.
ui-interior-hint-person = Enter: talk to { $name }
ui-interior-hint-hotspot = Enter: { $what }
ui-interior-hint-door = Enter: out to the street
ui-interior-near-person = { $name } is beside you. Press Enter to talk.
ui-interior-near-hotspot = { $what }. Press Enter to use it.
ui-interior-near-door = The door. Press Enter to go out.
ui-interior-read = Read it
ui-interior-read-note = Open what this place has on file.
ui-interior-listen = Listen in
ui-interior-listen-note = Hear what people here are saying.
ui-interior-nothing = Nothing to do here just now.
ui-interior-staff = Staff
interior-hotspot-speak = The lectern
interior-hotspot-vote = Your seat
interior-hotspot-clerk = The clerk's table
interior-hotspot-window1 = Window 1: filings
interior-hotspot-window2 = Window 2: drafting
interior-hotspot-notices = Notice board
interior-hotspot-leaflets = Budget flyers
interior-hotspot-offices = The offices
interior-hotspot-forms = Forms counter
interior-hotspot-booth_mid = A quiet booth
interior-hotspot-booth_front = The front booth
interior-hotspot-booth_back = The back booth
interior-hotspot-counter = The counter
interior-hotspot-editor_desk = The editor's desk
interior-hotspot-front_desk = The front desk
interior-hotspot-chairs_desk = The chair's desk
interior-hotspot-canvass_map = The canvass map
interior-hotspot-accounts = The accounts
interior-hotspot-lectern = The meeting room
interior-hotspot-stewards_table = The steward's table
interior-hotspot-tea_urn = The coffee urn
interior-hotspot-clocking_board = The clocking-in board
interior-hotspot-shop_floor = The shop floor
interior-hotspot-works_gate = The gate
interior-hotspot-managers_desk = The manager's desk
interior-hotspot-stewards_corner = The steward's corner
interior-hotspot-waiting_list = The waiting list
interior-hotspot-consulting_room = The consulting room
interior-hotspot-reception = Reception
interior-hotspot-school_lectern = The hall
interior-hotspot-school_notices = The noticeboard
interior-hotspot-heads_office = The head's office
interior-hotspot-members_table = The members' table
interior-hotspot-market_table = A table for two
interior-hotspot-tea_stall = The tea stall
interior-hotspot-stalls = The stalls
interior-hotspot-function_room = The function room
interior-hotspot-hotel_desk = Reception
interior-hotspot-porters_desk = The porters' desk
interior-hotspot-deans_desk = The dean's desk
interior-hotspot-common_room = The common room
interior-hotspot-pitch_table = The pitch table
interior-hotspot-beanbags = The beanbags
interior-hotspot-table_tennis = The table tennis table
interior-hotspot-gallery = The gallery rail
interior-hotspot-visitors_book = The visitors' book
interior-hotspot-card_table = The card table
interior-hotspot-hatch = The hatch
ui-interior-list = List
ui-street-list = List
ui-street-list-label = List what you can do on { $place }
ui-walk-to = Go to { $place }
ui-walk-to-label = Go to { $place } and { $what } there
# What a bill's own button does where it is done (its "Go to …" label's `what`).
ui-introduce-there = introduce the bill
ui-withdraw-there = withdraw the bill
ui-route-go = Done at { $place }: go there and do it there.
ui-place-go-first = You are not here. Go here to do what is done here.
ui-ask-go-to-sort = Go to { $place } to sort it out: { $ask } ({ $pct }% chance)
ui-ask-sort-at = Sort it out at { $place }
ui-interior-events = On here today
ui-quick-mode-off = Quick mode: off
ui-quick-mode-on = Quick mode: on
ui-quick-mode-hint = In quick mode, going to a place opens its panel instead of walking into the building, and actions are taken from the lists.

## Settings (M6): how this device shows the game. Kept on this device; never part of a game.
ui-settings = Settings
ui-settings-intro = These choices are kept on this device. They change how the game looks and moves, never what happens in it.
ui-settings-getting-around = Getting around
ui-settings-walk = Walk the town
ui-settings-walk-help = Walk the streets, go into buildings and talk to people face to face.
ui-settings-quick = Quick mode (map and lists)
ui-settings-quick-help = Going to a place opens its panel. No walking. Every action is still there.
ui-settings-battery = Battery saver
ui-settings-battery-help = Fewer people out in the street and fewer frames drawn. The street rests sooner when you stop touching it.
ui-settings-motion = Motion
ui-settings-motion-system = Follow this device
ui-settings-motion-reduce = Reduce motion
ui-settings-motion-full = Full motion
ui-settings-motion-help = With reduced motion you arrive without the walk, sheets appear without sliding, and nothing bobs or fades slowly.
ui-settings-motion-device = { $reduced ->
    [yes] This device asks for reduced motion.
   *[no] This device asks for full motion.
}
ui-settings-local = Start new careers with local knowledge
ui-settings-local-help = Where "Start with local knowledge" begins under "Set up your country". You can still change it for each career.
ui-settings-done = Done

## The first-run offer (DEC-088): once, on the first career started on this device.
ui-offer-title = How do you want to get around?
ui-offer-body = Walk the town and go into buildings, or use the map and lists. Both reach everything. You can change this later in Settings.
ui-offer-walk = Walk the town
ui-offer-walk-help = Walk the streets and talk to people face to face.
ui-offer-quick = Quick mode (map and lists)
ui-offer-quick-help = Places open as panels. No walking.

## Daily routines (S1, DEC-031): parts of the day, and where people were seen
day-part-morning = in the morning
day-part-afternoon = in the afternoon
day-part-evening = in the evening
day-part-late-night = late at night
seen-last = Last seen at { $place }, { $part }.
seen-usually = Usually at { $place } { $part }.
seen-usually-on = Usually at { $place } on { $day1 }, { $part }.
seen-usually-on-2 = Usually at { $place } on { $day1 } and { $day2 }, { $part }.
lead-usually-at = Usually at { $to_place } ({ $to_kind }) { $part }.
lead-usually-at-kind = Usually at { $to_place } { $part }.
seen-place-home = home
# A character sheet: the last post held, for someone out of office (from
# "known"; M6 note 16; $role is the post's role word), and where they work
# (INDUSTRIES I9; $place, a name or "the clinic").
sheet-former-post = { $years ->
    [0] Former { $role }, under a year.
    [one] Former { $role }, one year.
   *[other] Former { $role }, { $years } years.
}
sheet-trade-at = Works at { $place }.
sheet-trade-laid-off = Laid off when { $place } closed.
seen-place-unknown = a place you have not named
lead-usually-on-streets = Usually on the streets of { $to_hood } { $part }.

## Notebook people and markers: the Notebook's People tab (DEC-113: who
## matters now, then folded sections with what they hold counted) and the
## name tags' markers in the street and in rooms.
ui-people-now = Matter now
ui-people-office = In office
ui-people-others = Everyone else you know
ui-people-gone = Moved on or retired
ui-people-count = { $n ->
    [one] 1 person
   *[other] { $n } people
}
ui-people-empty = You don't know anyone here yet. People you meet are kept here.
ui-people-go = Go to them
ui-people-go-to = Go to { $name }
# The opened row's "Go to them", named with who (it holds the words it shows, WCAG 2.5.3).
ui-people-go-them = Go to them: { $name }
ui-person-everything = Everything about { $name }
ui-open-decision = Open the decision
ui-open-ask = Open the ask
ui-open-arc = What you can do
## How someone stands with you, in a word beside its shape (▲ ◆ ▼); the long
## lines are opinion-*.
ui-stance-hostile = Hostile
ui-stance-cool = Cool
ui-stance-neutral = Neutral
ui-stance-warm = Warm
ui-stance-friendly = On your side

## The arc sheet (A3; DEC-113 §3.9): where a matter stands, its clock, what
## you can do in it, who is in it.
ui-arc-can-do = What you can do
ui-arc-nothing-now = Nothing is yours to do in it just now.
ui-arc-cost-free = no time
ui-arc-do-here = Do it
ui-arc-turn = The turn
ui-arc-turn-on = Comes to a head around { $date }
ui-arc-turn-ahead = Still ahead
ui-arc-cast = Who is in it
ui-arc-paper = In the paper: “{ $headline }”
ui-arc-history = How it came to this
ui-arc-ended = It is over.
ui-arc-ended-on = Ended { $date }.
ui-arc-unknown = Something going on
ui-arc-state-ended = Over
## A scheme's next move (E4), once you know the schemer's plans.
ui-arc-next = What they will likely do next
ui-arc-next-at-you = aimed at you
ui-arc-next-at = aimed at { $name }
ui-arc-next-window = likely { $from } – { $until }
ui-arc-next-from = likely from { $from }
ui-arc-days-on = { $n ->
    [0] New this turn
    [one] 1 day on
   *[other] { $n } days on
}
ui-tag-can-talk = { $name }, can talk
ui-tag-has-news = { $name }, has something new

## What matters now (DEC-113; POCKET_REWORK §3.3): the engine's reasons a
## person or a place matters (`NowReasonView.key`), an arc's clock and what
## comes next (`NextUpView.key`). Each is read on the row of the person or
## place it is about, so it names nobody. 34 characters at most in English.
# A person.
now-ask-offer = Has asked you for something
now-ask-promised = You gave them your word
now-ask-talk = An ask needs a word with them
now-ask-named = Named in something asked of you
now-arc-talk = A word with them could move it
now-decision = In a decision waiting on you
now-vote-undecided = Undecided on your bill
now-vote-member = Has a vote on your bill
now-signs = Has your bill to sign
now-here = Here with you now
now-rival = Your rival in this election
# A place.
now-place-scene = A decision can be faced here
now-place-ask = Something asked of you is here
now-place-beat = There is something to do here
now-place-here = You are here
# The clock of something under way, counted from the day played: "today"
# is this turn (it runs out before the next turn begins); $days 2 or more.
now-clock-today = Moves on this turn
now-clock-tomorrow = Moves on tomorrow
now-clock-days = Moves on in { $days } days
# The next dated thing, when nothing is waiting on the player.
now-next-vote = A bill comes to a vote
now-next-sign = A bill waits to be signed
now-next-ask = A promise of yours falls due
now-next-arc = Something underway moves on
now-next-election = Election day

## Knowledge in words (DEC-113; DEC-091: knowledge is not a checklist): the
## engine's notes (`note` on a person, a neighborhood, a place, a bill and
## a notebook entry) and the lead toward an arc only heard of. One whole
## sentence or two, said only where the gap or the fact changes something
## the player could do. $month is a month's name.
know-person-name-only = You only know the name.
know-person-lobby = You hardly know them, so lobbying them works less often.
know-hood-worries = You haven't heard what worries { $hood }.
know-bill-support = You don't know how your voters stand on this. The estimate is rough.
know-figures-stale = These figures are from { $month } { $year }. They may have moved.
know-place-shut = It has shut. Nothing can be done here.
know-arc-lead = Something is going on in { $where }. People there would know more.

## A scene of an arc (DEC-112, EXCHANGE_SCENES §7): the debate's screen.
## $group is a group's name; $pct a whole percentage; $n and $of a round.
ui-need-scene = Your turn to speak
ui-scene-audience = Who is listening
## A negotiation's table (EXCHANGE_SCENES §6.2) and a members' count (§6.3).
ui-scene-table-theirs = { $name } wants:
ui-scene-table-yours = On the table from you:
ui-scene-table-empty = nothing yet
ui-scene-count = { $with } with you, { $against } against{ $unknown ->
        [0] {""}
       *[other] , { $unknown } you cannot read
    }. You need { $needs } of { $of }.
ui-scene-choices = What you say
ui-scene-n-choices = { $n ->
    [one] One choice.
   *[other] { $n } choices.
}
ui-scene-round = Round { $n } of { $of }
ui-scene-on = Before { $date }
ui-scene-on-now = This turn is the last chance
ui-scene-begin = Take your place at { $place }
ui-scene-not-now = Not now
ui-scene-next-round = On to round { $n } of { $of }
ui-scene-to-result = See how it ended
ui-scene-leave = Walk out
ui-scene-leave-ask = Walk out now? The rounds left go unanswered, and the room will count it against you.
ui-scene-stay = Stay
ui-scene-walk-out = Walk out
ui-scene-plain = As a list
ui-scene-staged = As a scene
ui-scene-more = More about: { $line }
ui-scene-say-this = Say this
ui-scene-locked-open = What you could have said
ui-scene-lands = Whom it lands with
ui-scene-if-stands = If it stands up ({ $pct }% chance)
ui-scene-if-fails = If it does not stand up
ui-scene-not-known-how = not known exactly
ui-scene-points = Points are hundredths of the room's lean, from −100 to +100.
ui-scene-range = { $lo } to { $hi }
ui-scene-chance = { $pct }% chance it stands up
ui-scene-chance-short = { $pct }%
# A line's tag when it lands the same way with every group in the room: "−− everyone", "Costs you with everyone".
ui-scene-tag-all = everyone
ui-scene-no-cost = No cost
ui-scene-lands-up-1 = Lands a little with { $group }
ui-scene-lands-up-2 = Lands well with { $group }
ui-scene-lands-up-3 = Lands very well with { $group }
ui-scene-lands-down-1 = Costs you a little with { $group }
ui-scene-lands-down-2 = Costs you with { $group }
ui-scene-lands-down-3 = Costs you badly with { $group }
ui-scene-lands-none = Barely moves { $group }
ui-scene-lands-unknown = Not known how it lands with { $group }
ui-scene-chip = { $group }: { $lean }
ui-scene-chip-moved = { $group }: { $lean }; { $moved }
ui-scene-moved-up = moved toward you
ui-scene-moved-down = moved away from you
ui-scene-you-said = You: { $line }
ui-scene-not-known = Not known
ui-scene-lean-points = { $lean } ({ $n })
ui-scene-moved-caption = How each group moved
ui-scene-group = Group
ui-scene-before = Before
ui-scene-after = After
ui-scene-change = Change
ui-scene-paper = The paper:
ui-scene-promised = You promised
ui-scene-due = due { $date }
