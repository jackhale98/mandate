## Works you can see (DEC-099): a works project's news in the log ("Why?",
## the overview) and in Today ("In the streets"), with "See it". The engine
## names every key (mandate-protocol `views.rs`, `pocket.rs`); $kind is
## the works as a noun (`mark-works-kind-*`, mark.ftl), $hood its
## neighbourhood, $place its town, $policy the law that builds it (both
## arrive as keys: `kind_key`, `policy_key`).

## Events.
event-works-approved = A new { $kind } for { $hood } was approved: { $policy }.
event-works-began = Work began on the new { $kind } in { $hood }.
event-works-resumed = The money came back, and work started again on the { $kind } in { $hood }.
event-works-opened = The new { $kind } in { $hood } opened.
event-works-stalled = Work stopped on the { $kind } in { $hood }.
event-works-stalled-funding = Work stopped on the { $kind } in { $hood }: the money for it ran out.
event-works-stalled-law = Work stopped on the { $kind } in { $hood }: the law that paid for it ended.
event-works-stalled-contractor = Work stopped on the { $kind } in { $hood }: the contractor failed.
event-works-abandoned = The half-built { $kind } in { $hood } was given up.

## Today: works in the player's patch whose news is recent.
ui-works-news = In the streets
ui-works-stage-approved = Approved, waiting for the money
ui-works-stage-building = Being built: { $progress }%
ui-works-stage-open = Open
ui-works-stage-ageing = Open
ui-works-stage-stalled = Stopped, half-built
ui-works-stage-abandoned = Given up
ui-works-mine-sponsored = Your law
ui-works-mine-voted = You voted for it
ui-works-mine-counted = Your vote was counted for it
ui-works-see = See it
ui-works-see-label = See it: the { $kind } in { $hood }
