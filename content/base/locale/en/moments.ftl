## The big moments (DEC-121): what someone says to the player's face on the
## conversation screen. How a crisis ended is told by the arc's own cast
## (`moment-arc-*`, arcs.ftl); here are the career's first law and election
## night. Speech is in quotes; the rest is the record's.

## The first law of the player's in this career. `$policy` is its name. A
## politician with a past may have laws from before it, so no line says that
## this is the first they ever wrote.
moment-law-title = { $policy }
moment-law-first = { $policy } is law in { $place }, by { $yes } votes to { $no }. Your name is on it.
moment-law-first-signed = { $policy } is law in { $place }. Your name is on it.
moment-law-own = "That's law now, with your name at the bottom. Read it again in ten years. See if you still like it."
moment-law-other = "I'd shake your hand, but people are watching. Take it as shaken."

## Election night. `$votes` is how many votes are in it.
night-count-ahead = { $votes ->
        [one] You are ahead by one vote.
       *[other] You are ahead by { $votes } votes.
    }
night-count-behind = { $votes ->
        [one] You are behind by one vote.
       *[other] You are behind by { $votes } votes.
    }
night-count-level = You are level.

## The opponent, once the result is in: the player won, or lost.
night-concede-close = { $votes ->
        [0] "A dead heat, and it went to you. Congratulations, I think."
        [one] "One vote. I know who didn't get out of bed, too. Congratulations."
       *[other] "{ $votes } votes. I'll be counting them in my sleep. Congratulations."
    }
night-concede-clear = "They've made up their minds, and it wasn't for me. Congratulations. Look after them."
night-concede-bitter = "You'll want me to say something gracious. You won. That's the gracious part."
night-win-close = { $votes ->
        [0] "A dead heat, and it went to me. I won't sleep either. Go home."
        [one] "One vote in it. You had me pacing all night. Go home. Get some sleep."
       *[other] "{ $votes } votes in it. You had me pacing all night. Go home. Get some sleep."
    }
night-win-clear = "It's a hard room to walk into when you've lost. You walked in anyway. I'll remember that."
night-win-bitter = "I won't pretend I'm sorry. You'd have given the same speech."

## Someone of the player's own party, after that.
night-party-held = "That's another term. The committee will say it never doubted you. I was there. It doubted you."
night-party-won = "You're in. Enjoy tonight. The letters start on Monday."
night-party-unseated = "Clear your desk tomorrow, not tonight. Tonight you let people buy you a drink."
night-party-lost = "We'll go through the returns in the morning. Tonight nobody opens a spreadsheet."

## The screen's own words.
ui-moment-kind-ending = How it ended
ui-moment-kind-law = Your bill is law
ui-moment-paper = In the paper:
ui-moment-of = { $n } of { $all }
ui-night-counted = { $pct }% of the vote is in
ui-night-more = Keep watching
ui-night-last = Hear the result
ui-night-skip = Skip to the result
ui-night-won = You won: { $post }
ui-night-lost = You lost: { $post }
ui-night-details = See all the results
ui-night-figure = { $votes } votes · { $share }%
ui-night-you = { $name } (you)
ui-scene-room = How the room moved
