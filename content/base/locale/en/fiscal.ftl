## The town can break (DEC-115): a treasury's news, the fiscal ladder,
## the tier above taking over, and a bill's budget room.

# A budget year's news: what closing the gap took.
event-fiscal-budget = { $place } closed its budget gap.{ $rate_any ->
    [yes] {" "}Property tax up { $rate }%.
   *[no] {""}
}{ $cut_any ->
    [yes] {" "}Services cut { $cut }%.
   *[no] {""}
}{ $gap_any ->
    [yes] {" "}{ $gap }% of the budget left to be borrowed.
   *[no] {""}
}

# The ladder's steps.
event-fiscal-step-sound = { $place }'s books are sound again.
event-fiscal-step-underfunded = { $place } passed a law its budget cannot fully fund.
event-fiscal-step-rates_up = { $place } raised its property tax to pay for its programs.
event-fiscal-step-services_cut = { $place } cut its services to pay for its programs.
event-fiscal-step-borrowing = { $place } is borrowing to pay its bills. It owes { $debt }% of a year's budget, and the interest is rising.
event-fiscal-step-lenders = Lenders now charge { $place } more. It owes { $debt }% of a year's budget.
event-fiscal-step-hole = { $tipped ->
    [yes] A shock finished what the spending began: { $place } is in a fiscal hole, owing { $debt }% of a year's budget, with no reserve left.
   *[no] { $place } is in a fiscal hole: it owes { $debt }% of a year's budget.
}
event-fiscal-administered = { $place } could not pay its debts. The { $by } sent an administrator to run its books{ $removed_any ->
    [yes] , and whoever proposed its budget lost the post.
   *[no] .
}
event-fiscal-shock = { $tipped ->
    [yes] The repairs cost { $place } { $size }% of its budget, and it had no reserve left: all of it is borrowed.
   *[no] The repairs cost { $place } { $size }% of its budget: a hard year.
}
event-fiscal-sale = { $place } sold an asset for { $size }% of its budget and paid down its debt.
event-fiscal-bailout = The tier above took on debts of { $place } worth { $size }% of its budget. Its next budget will be held down.

# Money missing from the accounts (STAGED_ARCS §8 item 7).
event-fiscal-missing = The accounts of { $place } are short: { $size }% of a year's budget cannot be found.
event-fiscal-inquiry = An inquiry is looking into the money missing from the accounts of { $place }.
event-fiscal-taken = The inquiry into the accounts of { $place } found the missing money was taken.
event-fiscal-error = The inquiry into the accounts of { $place } found the missing money was lost to an error, not taken.
event-fiscal-recovered = { $place } has recovered { $size }% of a year's budget from the money that was taken.

# The open case in a town's budget (`FinanceCaseView`; the town's panel, the budget papers).
ui-finance-case = Money missing from the accounts
finance-case-found = { $size }% of a year's budget cannot be found. The audit found it on { $date }; nobody has called an inquiry yet.
finance-case-inquiry = { $size }% of a year's budget cannot be found. An inquiry is looking into it and reports on { $date }.
finance-case-taken = The inquiry found that the { $size }% of a year's budget missing was taken.
finance-case-error = The inquiry found that the { $size }% of a year's budget missing was lost to an error, not taken.
finance-case-recovered = Part of what was taken has been recovered.

# The career card.
ending-administered = Taken over
ending-administered-text = The town could not pay its debts, and the tier above sent an administrator to run its books. You lost the post that ran them.
legacy-administered-removed = { $place } could not pay: the { $by } took over and removed you.
legacy-administered = { $place } could not pay while you served it, and the { $by } took over.

# A bill's budget room (the proposal sheet, the bill card).
impact-room = This year's budget can fund { $funded }% of it: { $part } of { $amount } a year.
impact-room-none = This year's budget has no room left for it ({ $amount } a year).
impact-room-gap = { $paid_by ->
    [squeeze] The rest waits for the next budget, which would fund every program at { $later }%.
    [rates] The rest comes from the next budget: services are cut or the property tax goes up.
    [borrowing] From the next budget the rest is borrowed: the town's debt grows by { $gap } a year.
   *[other] The rest comes from the next budget.
}

## The fiscal hole (arc.fiscal_hole): borrowing, lenders, the hole, and how it ends.
arc-fiscal = the debts
arc-fiscal-borrowing = { $place } is borrowing to pay its bills. It owes { $debt }% of a year's budget, and { $laws } programs take the most.
arc-fiscal-lenders = Lenders charge { $place } more for every loan. It owes { $debt }% of a year's budget.
arc-fiscal-hole = { $place } is in a fiscal hole, owing { $debt }% of a year's budget. If it cannot pay, { $above } steps in.
arc-fiscal-recovered = { $place } is out of the hole: its debt is back to { $debt }% of a year's budget.
arc-fiscal-administered = { $place } could not pay its debts. { $above } sent an administrator to run its books.
arc-fiscal-eased = { $place } stopped borrowing before the hole. It owes { $debt }% of a year's budget.
arc-fiscal-endured = Two years in the hole, and { $place } is still paying: it owes { $debt }% of a year's budget.

headline-arc-fiscal-borrowing = { $place } borrows to pay its bills
headline-arc-fiscal-lenders = Lenders raise the price of { $place }'s debt
headline-arc-fiscal-hole = { $place } in a fiscal hole
headline-arc-fiscal-recovered = { $place } climbs out of the hole
headline-arc-fiscal-administered = { $above } takes over { $place }'s books
headline-arc-fiscal-eased = { $place } stops borrowing

visit-arc-fiscal-books = Read the books
outcome-arc-fiscal-books = You read the books at { $hall }: what the programs cost, what the property tax brings in, and what was borrowed for the rest.

talk-arc-fiscal-where = Ask where the money went
talk-arc-fiscal-where-say = "We are borrowing to pay our bills. Where did the money go?"
talk-arc-fiscal-where-yes = "The programs took it: the new laws first, then the services we kept. Cut one, or find the money for it. There is no third way."
talk-arc-fiscal-where-no = "Read the books at { $hall } before you ask me that."

skip-item-arc-fiscal-names = { $member } went around the others with a vote, asking who would put their name to a way out of the hole.

legacy-arc-fiscal-recovered = Brought { $place } out of a fiscal hole.
legacy-arc-fiscal-administered = Sat for { $place } when it could not pay its debts.

scene-fiscal-books-member = "The books don't care which of us voted for what. Something has to give: services, the property tax, or the next loan. Which?"

dilemma-fiscal-borrowing = the borrowing
dilemma-fiscal-borrowing-situation = { $town } is borrowing to pay its bills, and the interest grows each month. { $member } ({ $member_role }) asks what you will move.
dilemma-fiscal-borrowing-cut = Move a cut: five percent off next year's services
dilemma-fiscal-borrowing-cut-after = You moved the cut. If the room goes along, next year's services shrink and the borrowing slows.
dilemma-fiscal-borrowing-sell = Move to sell a town asset and pay down the debt
dilemma-fiscal-borrowing-sell-after = You moved the sale. If the room goes along, the money goes straight to the debt, and the town has one thing fewer.
dilemma-fiscal-borrowing-wait = Wait for the next budget
dilemma-fiscal-borrowing-wait-after = You waited. The interest did not.

dilemma-fiscal-lenders = the price of the debt
dilemma-fiscal-lenders-situation = Lenders now charge { $town } more for every loan. { $member } ({ $member_role }) says the next budget has to show them something.
dilemma-fiscal-lenders-cut = Move a deeper cut: seven percent off next year's services
dilemma-fiscal-lenders-cut-after = You moved the deeper cut. { $member } did not thank you for it.
dilemma-fiscal-lenders-rates = Draft a property tax increase
dilemma-fiscal-lenders-rates-after = You drafted a property tax increase. Householders will pay for the programs now, if the vote carries.
dilemma-fiscal-lenders-wait = Leave it to the budget
dilemma-fiscal-lenders-wait-after = You left it to the budget. The lenders wrote their own number down.

dilemma-fiscal-rescue = the hole
dilemma-fiscal-rescue-situation = { $town } is in a fiscal hole. The tier above offers to take on half its debt, on terms: next year's budget held down. { $member } ({ $member_role }) wants an answer before the lenders do.
dilemma-fiscal-rescue-bailout = Take the bailout, and its strings
dilemma-fiscal-rescue-bailout-after = You moved to take the bailout. If the room goes along, half the debt goes, and the town's next budget is not its own.
dilemma-fiscal-rescue-cuts = Move deep cuts: ten percent off next year's services
dilemma-fiscal-rescue-cuts-after = You moved the deep cuts. Everyone who uses a service will feel them.
dilemma-fiscal-rescue-sell = Move to sell a town asset
dilemma-fiscal-rescue-sell-after = You moved the sale. It pays down part of the debt, and the town has one thing fewer to sell next time.
dilemma-fiscal-rescue-wait = Hope the next year is better
dilemma-fiscal-rescue-wait-after = You hoped. The debt grew.
visit-arc-fiscal-session = Face the hall about the debt
outcome-arc-fiscal-session = You stood up at { $hall }, read the lenders' letter out and took every question. Nobody liked the answers; they heard them from you.
