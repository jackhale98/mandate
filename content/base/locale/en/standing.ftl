## Where the player stands, and what a skip hands back (the playtest of
## 2026-12-15). Keys the engine names: `race-standing-*` (the race in Today
## and the Notebook), `skip-hand-back-*` (why a skip stopped before a turn).

## The race, from the published polls (never the model's own figures).
race-standing-title = Your race
race-standing-ahead = You lead by { $lead } points in the polls.
race-standing-behind = You trail by { $behind } points in the polls.
race-standing-close = Too close to call: { $lead ->
        [0] level in the polls.
       *[other] { $lead } points between you in the polls, inside their margin.
    }
race-standing-unpolled = No poll yet. The first comes out within the week.
race-standing-polled = { $polls ->
        [one] One poll, { $date }.
       *[other] Average of the latest polls, { $date } ({ $polls } so far).
    }
race-standing-change = { $change ->
        [0] no change
       *[other] { $change } since the last poll
    }
race-standing-you = you
race-standing-help = Published polls, with their error: the count on election night can differ. The party office has the full charts.

## A skip stops before a turn would settle one of the player's own choices.
## `$more`: how many others are due as well.
skip-hand-back-election-night = Election night is at the end of this turn. End the turn yourself to see the count.
skip-hand-back-decision = A decision of yours runs out this turn{ $more ->
        [0] .
       *[other] , with { $more } other things that need you.
    } Skip again and it takes its default.
skip-hand-back-promise = Something you promised falls due this turn{ $more ->
        [0] .
       *[other] , with { $more } other things that need you.
    } Skip again and the promise may be broken.
skip-hand-back-offer = Someone is waiting on your answer, and the offer lapses this turn{ $more ->
        [0] .
       *[other] , with { $more } other things that need you.
    } Skip again and it lapses.
skip-hand-back-own-vote = Your bill comes to a vote this turn{ $more ->
        [0] .
       *[other] , with { $more } other things that need you.
    } Declare your vote, or skip again and the rule for absent votes applies.

## The player's figures on one scale each (the recap and a scene's result).
recap-scale-approval = net points, −100 to 100
recap-scale-track = out of 100
recap-scale-record = out of 100
ui-scene-approval = { $pts ->
        [0] Their approval of you did not move.
       *[other] Their approval of you: { $pts } net points (−100 to 100, as the Notebook shows it).
    }
ui-scene-lean-col = Change in lean
