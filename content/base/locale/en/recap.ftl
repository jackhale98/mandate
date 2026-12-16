# The night's recap (M6 checklist "While you were away", owner 2026-12-09):
# what the night between two turns held, and why. The engine sends facts and
# these keys (mandate-protocol `recap`); offices and bodies come from the
# constitution's own keys (`stage-vote-<body>`, `stage-sign-<office>`).

## The night's votes
recap-vote-passed = { $stage }: { $policy } passed, { $yes } to { $no }.
recap-vote-defeated = { $stage }: { $policy } was defeated, { $yes } to { $no }.
recap-vote-signed = { $stage }: { $name } signed { $policy }.
recap-vote-vetoed = { $stage }: { $name } vetoed { $policy }.
recap-vote-overridden = The veto of { $policy } was overridden, { $yes } to { $no }.
recap-vote-veto-held = The veto of { $policy } held: the override failed, { $yes } to { $no }.
# The player held the signing office and neither signed nor vetoed the bill
# by the day (owner, 2026-12-16): the constitution's rule for an unsigned
# bill decided it.
recap-vote-unsigned = { $stage }: { $policy } became law without a signature.
recap-vote-pocket-veto = { $stage }: { $policy } died unsigned (a pocket veto).

## How a vote was decided
recap-how-yours = Your vote decided it.
recap-how-crossed = { $n ->
    [one] One member crossed their party's line, and that decided it.
   *[other] { $n } members crossed their party's line, and that decided it.
}
recap-how-crossed-also = { $n ->
    [one] One member crossed their party's line too.
   *[other] { $n } members crossed their party's line too.
}
recap-how-whip = The parties held their lines, and the lines decided it.
recap-how-free = A free vote: no party told its members how to vote.
recap-margin-spare = { $n ->
    [0] It had exactly the votes it needed.
    [one] It had one vote to spare.
   *[other] It had { $n } votes to spare.
}
recap-margin-short = { $n ->
    [one] It was one vote short.
   *[other] It was { $n } votes short.
}
recap-you-sponsored = It was your bill.
recap-you-voted = You voted { $vote ->
    [yes] yes
   *[no] no
}.
# The player's seat casts no ballot until they declare a vote (owner, 2026-12-15).
recap-you-absent = You were absent: you had not declared a vote.
recap-you-absent-signer = You were absent: you had neither signed nor vetoed it.
recap-you-abstained = You abstained.
recap-absent-would-turn = One vote either way would have turned it.
recap-you-lobbied = { $n ->
    [one] You had lobbied one member on it.
   *[other] You had lobbied { $n } members on it.
}
recap-others-lobbied = Others had lobbied { $for ->
        [0] nobody
        [one] one member
       *[other] { $for } members
    } for it and { $against ->
        [0] nobody
        [one] one member
       *[other] { $against } members
    } against it.

## Others' lobbying (the turn that ended)
recap-lobby-mine-for = { $more ->
        [0] { $name }
        [one] { $name } and one other
       *[other] { $name } and { $more } others
    } lobbied { $n ->
        [one] a member
       *[other] { $n } members
    } for your bill, { $policy }.
recap-lobby-mine-against = { $more ->
        [0] { $name }
        [one] { $name } and one other
       *[other] { $name } and { $more } others
    } lobbied { $n ->
        [one] a member
       *[other] { $n } members
    } against your bill, { $policy }.
recap-lobby-for = { $more ->
        [0] { $name }
        [one] { $name } and one other
       *[other] { $name } and { $more } others
    } lobbied { $n ->
        [one] a member
       *[other] { $n } members
    } for { $policy }, which comes to your vote.
recap-lobby-against = { $more ->
        [0] { $name }
        [one] { $name } and one other
       *[other] { $name } and { $more } others
    } lobbied { $n ->
        [one] a member
       *[other] { $n } members
    } against { $policy }, which comes to your vote.

## Asks that ended in the night
recap-ask-kept = You kept your word: { $ask }.
recap-ask-broken = You broke your word: { $ask }.
recap-ask-void = Events overtook it, so it no longer stands: { $ask }.
recap-ask-came-void = Asked of you overnight, and overtaken by events before morning: { $ask }.
recap-ask-came-lapsed = Asked of you overnight, and lapsed before you could answer: { $ask }.
recap-ask-lapsed = You never answered, so it lapsed: { $ask }.
recap-ask-declined = You said no: { $ask }.

## Worries and the press
recap-worry-new = New top worry in { $place }: { $now } (it was { $was }).
recap-worry-first = Top worry in { $place }: { $now }.
recap-press-by = { $outlet }, { $framing }.

## The player's figures
recap-figure-approval_home = Net approval in your ward
recap-figure-approval = Net approval, town-wide
recap-figure-standing = Standing
recap-figure-record = Record of work
recap-figure-mandate = Mandate
recap-figure-viability = Viability
recap-figure-legal_jeopardy = Legal jeopardy
recap-figure-health = Health

## Why a figure moved
recap-why-press-hostile = { $n ->
    [one] A hostile story ran about you.
   *[other] { $n } hostile stories ran about you.
}
recap-why-press-kind = { $n ->
    [one] A sympathetic story ran about you.
   *[other] { $n } sympathetic stories ran about you.
}
recap-why-scandal = A story broke about you.
recap-why-law-mine = Your bill became law: { $policy }.
recap-why-bill-failed = Your bill failed: { $policy }.
recap-why-ask-kept = You kept your word: { $ask }.
recap-why-ask-broken = You broke your word: { $ask }.
recap-why-case = The case against you moved on.
recap-why-election-won = You won your election.
recap-why-election-lost = You lost your election.
recap-why-month-mandate = A new month: your Mandate follows your own voters' approval.
recap-why-month-viability = A new month: your Viability follows your Mandate and Standing.
recap-why-record-fade = A new month: a record of work fades unless you add to it.
recap-why-record-delivered = A new month: your laws in force add what they deliver to your record of work.
recap-why-record-thin = A new month: your party marks down a thin record of work.
recap-why-record-strong = A new month: your party rewards a strong record of work.

## The sheet
ui-recap-title = While you were away
ui-recap-edition = { $outlet }, morning edition
ui-recap-span = What the turn held, { $from } to { $to }
ui-recap-quiet = A quiet night: nothing happened that needs you.
ui-recap-more = { $n ->
    [one] One more
   *[other] { $n } more
}
ui-recap-less = Fewer
ui-recap-group-you = About you
ui-recap-group-vote = Votes
ui-recap-group-mark = Your mark
ui-recap-group-ask = Asks
ui-recap-group-rival = Your rival
ui-recap-group-town = In town
ui-recap-group-story = Storylines
ui-recap-group-worry = Worries
ui-recap-group-press = In the papers
ui-recap-group-lobby = Lobbying
ui-recap-group-other = Also
ui-recap-changes = Your standing
ui-recap-continue = On to the day
ui-recap-open = Read last night's recap
ui-recap-front = Last night
ui-recap-earlier = Earlier nights
ui-recap-night = Turn { $turn }
ui-recap-crossed = Crossed their party's line: { $names }
ui-recap-independents = No party
ui-recap-line-yes = whipped yes
ui-recap-line-no = whipped no
ui-recap-line-free = free vote
ui-recap-tally = { $yes } to { $no }
ui-recap-needed = { $n } needed
ui-recap-go = Go there
ui-recap-setting = Show the night's recap after each turn
ui-recap-setting-hint = After a turn in which something happened, a sheet says what happened overnight and why. It is always in the newspaper and the Notebook's Town tab.
