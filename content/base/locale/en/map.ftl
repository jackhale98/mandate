## The town map's layers (DEC-086, M6 note 11): what the town map can show
## over the town. Names, legend lines and notes come from the registry
## (`town_map_layers.jsonc`); the engine names the legend's entries, the
## filters and the choices (`town-map-…`); the rest (`ui-town-map-…`) is the
## picker, the legend, the person card and the list, asked for by the UI. The
## country map's layers are in `ui.ftl` (`map-layer-…`).

# Registry: each layer's name, its legend line and its note. $tier is the
# town's tier in the constitution, so a district is named in its words.
town-map-layer-districts = { $tier ->
    [local] Wards
   *[other] Districts
}
town-map-layer-districts-unit = Who holds each seat
town-map-layer-districts-note = Tap a portrait for the person, and a way to reach them.
town-map-layer-people = People
town-map-layer-people-unit = People you have heard of, where you know to find them
town-map-layer-people-note = A number is several people at one place. Tap it for the list.
town-map-layer-worries = Worries
town-map-layer-worries-unit = What each neighborhood worries about, as far as you know
town-map-layer-worries-note = Striped: you have not heard what worries people there.
town-map-layer-bill-impact = A bill's impact
town-map-layer-bill-impact-unit = What people in each neighborhood would feel from the bill
# The horizon a bill's map is read at ($horizon: "After a year", …).
town-map-impact-at = { $horizon }, as on the bill's card.
town-map-impact-at-later = { $horizon }. Sooner than that, every neighborhood would feel little change.
town-map-layer-bill-impact-note = How much, where you have canvassed and have the members' papers or the statistician's note; elsewhere only which way. Striped: you have not heard what people there think. Striped across: they would lose by it.
town-map-layer-asks = Asks
town-map-layer-asks-unit = Where your open asks and promises come from
town-map-layer-upkeep = Upkeep
town-map-layer-upkeep-unit = The state of each neighborhood's streets
town-map-layer-upkeep-note = The more run down, the more faults open.

# Engine: legend entries, filters and the worries layer's choices.
town-map-legend-vacant = Vacant seat
town-map-legend-no-party = No party
town-map-filter-all = Everyone
town-map-filter-met = People you know
town-map-param-worry = Worry
town-map-worry-top = Top worry
town-map-worry-rank-top = Top worry
town-map-worry-rank-high = In the top three
town-map-worry-rank-low = A lesser worry
town-map-param-bill = Bill
town-map-impact-loses-much = Loses a lot
town-map-impact-loses = Loses
town-map-impact-even = Little change
town-map-impact-gains = Gains
town-map-impact-gains-much = Gains a lot
town-map-impact-loses-some = Loses (how much, not known)
town-map-impact-gains-some = Gains (how much, not known)
town-map-impact-by-jobs = Mostly through jobs.
town-map-impact-by-homes = Mostly through homes.
town-map-impact-by-rent = Mostly through rents held down.
town-map-impact-by-income = Mostly through incomes.
town-map-impact-by-services = Mostly through services.
town-map-impact-by-works = Mostly through streets dug up while it builds.
town-map-impact-by-burden = Mostly through what it costs them.
# Engine: the asks and upkeep layers: classes, and a line per ask or fault
# ($item its name; $stands how it stands; $days days to answer or keep it).
town-map-asks-none = No asks
town-map-asks-one = One ask
town-map-asks-several = Several asks
town-map-ask = { $stands ->
        [offered] To answer
        [promise] Your promise
       *[accepted] To keep
    }, { $days ->
        [0] due today
        [one] a day left
       *[other] { $days } days left
    }: { $item }
town-map-upkeep-good = In good repair
town-map-upkeep-worn = Wearing
town-map-upkeep-poor = Run down
town-map-fault = { $stands ->
        [repairing] Being repaired
        [fixed] Repaired lately
       *[open] Waiting for repair
    }: { $item }

# UI: the picker and the list.
ui-town-map-layer-none = Places
ui-town-map-filter = Who to show
ui-town-map-list-show = Show this layer as a list
ui-town-map-list-caption = { $layer } in { $town }, as a list
ui-town-map-layer-empty = Nothing to show here yet.

# UI: districts.
ui-town-map-area-yours = Your seat
ui-town-map-area-home = You live here
ui-town-map-area-hoods = Covers { $list }
ui-town-map-area-vacant = The seat is vacant.

# UI: people.
ui-town-map-person = { $name }, { $role }
ui-town-map-person-open = Open their card
ui-town-map-where-unknown = You do not know where to find them yet.
ui-town-map-unplaced = Whereabouts not known
ui-town-map-cluster = { $n } people at { $place }
ui-town-map-cluster-title = At { $place }

# UI: worries.
ui-town-map-unknown = Not known yet
ui-town-map-readout-hint = Tap a neighborhood to read it.
ui-town-map-readout-worries = Worries you know of: { $list }
ui-town-map-elsewhere = Not from one neighborhood
