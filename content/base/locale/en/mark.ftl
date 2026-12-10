## The player's mark (M6 checklist, "The player's impact", item 3): what
## changed in the town because of the player, on the career card and the
## turn's passage. The engine names every key here (crates/mandate-protocol/
## src/mark.rs) and counts everything; the line shows the change first, then
## the player's act. $policy is a law's name, $town its town, $district a
## neighborhood; counts arrive as whole numbers.

ui-mark-card = What you changed
ui-mark-card-none = Nothing in the town changed because of you.
ui-mark-passage = Your mark

## What changed.

mark-homes-district = { $count ->
    [one] One home started in { $district }.
   *[other] { $count } homes started in { $district }.
}
mark-homes-districts = { $count } homes started in { $district } and { $others ->
    [one] one more district.
   *[other] { $others } more districts.
}
mark-homes-town = { $count ->
    [one] One home started in { $town }.
   *[other] { $count } homes started across { $town }.
}
mark-works-open = { $district } has its new { $kind }.
mark-works-building = Work has begun on { $district }'s { $kind }.
mark-works-approved = Approved: { $district }'s { $kind }. Building starts when the money comes.
mark-rent = Rent increases are capped at { $cap }% a year for { $count } households in { $town }.
mark-grants = { $count ->
    [one] One local business in { $place } gets wage grants.
   *[other] { $count } local businesses in { $place } get wage grants.
}
mark-story = { $headline }.
mark-law = Now law in { $town }: { $policy }. { $desc }

## The works a law builds, as a noun after "its new" or "'s".

mark-works-kind-community-centre = community center
mark-works-kind-flood-wall = flood wall
mark-works-kind-incubator = incubator
mark-works-kind-market-stalls = market stalls
mark-works-kind-park = park
mark-works-kind-port-berths = port berths
mark-works-kind-reservoir = reservoir
mark-works-kind-other = public works

## The player's act behind it.

mark-by-sponsored = You brought it in: { $policy }.
mark-by-voted = You voted for it: { $policy }.
mark-by-counted = Your vote was counted for it when you let the decision pass: { $policy }.
mark-by-sponsored-it = You brought it in.
mark-by-voted-it = You voted for it.
mark-by-counted-it = Your vote was counted for it when you let the decision pass.
mark-by-story = You had a hand in how it ended.
mark-by-story-law = Your law settled it: { $policy }.
