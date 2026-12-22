## What a bill does (DEC-111): the estimate before a vote. The engine names
## every key here and gives the arguments; sizes ($lo, $hi) arrive already
## formatted and are never signed. Each branch is a whole sentence. The
## horizon is a heading above the lines, never part of one.

impact-heading = What it does
impact-horizon-y1 = After a year
impact-horizon-y3 = After three years
impact-horizon-y5 = After five years
impact-in-time = in time for the election

## Direct counts: the bill's own arithmetic. Sized from the members'
## papers up (`exact`); below that, in words (DEC-111 §4). `none`: nothing
## yet at that horizon (a first year the budget does not fund).

impact-target-homes-started = { $form ->
    [words] Homes are started.
    [none] No homes are started yet.
   *[exact] { $lo } homes started.
  }
impact-target-extra-building = { $form ->
    [words] Private builders may start more homes.
    [none] Private builders start no more homes yet.
   *[exact] { $per_year ->
        [0] Private builders may start { $lo }% more homes than they do now: fewer than one more a year.
        [1] Private builders may start { $lo }% more homes than they do now: about one more a year.
       *[other] Private builders may start { $lo }% more homes than they do now: about { $per_year } more a year.
      }
  }
impact-target-jobs-supported = { $form ->
    [words] Jobs are supported in { $sector }.
    [none] No jobs are supported in { $sector } yet.
   *[exact] { $lo } jobs supported in { $sector }.
  }
impact-target-jobs-created = { $form ->
    [words] Jobs are created in { $sector }.
    [none] No jobs are created in { $sector } yet.
   *[exact] { $lo } jobs created in { $sector }.
  }
impact-target-paid = { $form ->
    [none] Pays nothing yet: this year's budget does not fund it.
    [words] { $class ->
        [low] Pays money to each adult on a low income.
        [middle] Pays money to each adult on a middle income.
       *[high] Pays money to each adult on a high income.
      }
   *[exact] { $funded ->
        [part] { $class ->
            [low] Pays { $lo } a year to each adult on a low income, of the { $full_money } it pays when fully funded.
            [middle] Pays { $lo } a year to each adult on a middle income, of the { $full_money } it pays when fully funded.
           *[high] Pays { $lo } a year to each adult on a high income, of the { $full_money } it pays when fully funded.
          }
       *[full] { $class ->
            [low] Pays { $lo } a year to each adult on a low income.
            [middle] Pays { $lo } a year to each adult on a middle income.
           *[high] Pays { $lo } a year to each adult on a high income.
          }
      }
  }
impact-target-wage-uplift = { $form ->
    [words] Low pay rises.
    [none] Low pay does not rise yet.
   *[exact] Low pay rises { $lo }%.
  }
impact-target-service-level = { $form ->
    [words] Service in { $category } rises.
    [none] Service in { $category } does not rise yet.
   *[exact] Service in { $category } rises { $lo }%.
  }
impact-target-repairs = { $form ->
    [words] More street repairs are paid for.
    [none] No more street repairs are paid for yet.
   *[exact] Pays for another { $lo }% of the repairs the streets need.
  }
impact-target-tax-points = { $direction ->
    [down] { $form ->
        [words] The property tax falls.
       *[exact] The property tax falls by { $lo } points of a home's value.
      }
   *[up] { $form ->
        [words] The property tax rises.
       *[exact] The property tax rises by { $lo } points of a home's value.
      }
  }
impact-target-rent-cap = { $form ->
    [words] Rent increases are capped each year.
   *[exact] Rents may rise at most { $lo }% a year.
  }
impact-target-protection = { $form ->
    [words] Damage from a { $hazard } is cut.
    [none] Damage from a { $hazard } is not cut yet.
   *[exact] Damage from a { $hazard } is cut by { $lo }%.
  }
impact-target-labour-supply = { $direction ->
    [down] { $class ->
        [low] { $form ->
            [words] Fewer people on low incomes look for work.
           *[exact] { $lo }% fewer people on low incomes look for work.
          }
        [middle] { $form ->
            [words] Fewer people on middle incomes look for work.
           *[exact] { $lo }% fewer people on middle incomes look for work.
          }
       *[high] { $form ->
            [words] Fewer people on high incomes look for work.
           *[exact] { $lo }% fewer people on high incomes look for work.
          }
      }
   *[up] { $class ->
        [low] { $form ->
            [words] More people on low incomes look for work.
           *[exact] { $lo }% more people on low incomes look for work.
          }
        [middle] { $form ->
            [words] More people on middle incomes look for work.
           *[exact] { $lo }% more people on middle incomes look for work.
          }
       *[high] { $form ->
            [words] More people on high incomes look for work.
           *[exact] { $lo }% more people on high incomes look for work.
          }
      }
  }

impact-hazard-flood = flood
impact-hazard-storm = storm
impact-hazard-wildfire = wildfire

impact-category-administration = the town hall's own work
impact-category-education = schools
impact-category-health = health care
impact-category-safety = policing and safety
impact-category-infrastructure = roads and transit
impact-category-social = social support
impact-category-housing = housing
impact-category-environment = parks and the environment
impact-category-economic_development = business support

## Outcomes: what reaches the place, against the same place without the law.
## A `-flat` line's range does not rule out no change. `none`: nothing yet
## (homes take time to finish); `lean-up` / `lean-down`: the likely result
## moves that way, but not surely; `words`: no clear change.

impact-homes-up = { $form ->
    [about] About { $lo } more homes than there would otherwise be.
    [range] Between { $lo } and { $hi } more homes than there would otherwise be.
   *[words] More homes than there would otherwise be.
  }
impact-homes-down = { $form ->
    [about] About { $lo } fewer homes than there would otherwise be.
    [range] Between { $lo } and { $hi } fewer homes than there would otherwise be.
   *[words] Fewer homes than there would otherwise be.
  }
impact-homes-flat = { $form ->
    [none] No homes finished yet: new homes take time to build.
    [lean-up] Likely more homes than there would otherwise be, but not surely.
    [lean-down] Likely fewer homes than there would otherwise be, but not surely.
   *[words] No clear change in the number of homes.
  }

impact-jobs-up = { $form ->
    [about] About { $lo } more jobs overall.
    [range] Between { $lo } and { $hi } more jobs overall.
   *[words] More jobs overall.
  }
impact-jobs-down = { $form ->
    [about] About { $lo } fewer jobs overall.
    [range] Between { $lo } and { $hi } fewer jobs overall.
   *[words] Fewer jobs overall.
  }
impact-jobs-flat = { $form ->
    [none] No change in jobs overall yet.
    [lean-up] Likely more jobs overall, but not surely.
    [lean-down] Likely fewer jobs overall, but not surely.
   *[words] No clear change in jobs overall.
  }

impact-sector-jobs-up = { $form ->
    [about] About { $lo } more jobs in { $sector }.
    [range] Between { $lo } and { $hi } more jobs in { $sector }.
   *[words] More jobs in { $sector }.
  }
impact-sector-jobs-down = { $form ->
    [about] About { $lo } fewer jobs in { $sector }.
    [range] Between { $lo } and { $hi } fewer jobs in { $sector }.
   *[words] Fewer jobs in { $sector }.
  }
impact-sector-jobs-flat = { $form ->
    [none] No change in jobs in { $sector } yet.
    [lean-up] Likely more jobs in { $sector }, but not surely.
    [lean-down] Likely fewer jobs in { $sector }, but not surely.
   *[words] No clear change in jobs in { $sector }.
  }

impact-rent-up = { $form ->
    [about] Rents end about { $lo }% higher.
    [range] Rents end { $lo }% to { $hi }% higher.
   *[words] Rents end higher.
  }
impact-rent-down = { $form ->
    [about] Rents end about { $lo }% lower.
    [range] Rents end { $lo }% to { $hi }% lower.
   *[words] Rents end lower.
  }
impact-rent-flat = { $form ->
    [none] No change in rents yet.
    [lean-up] Rents likely end higher, but not surely.
    [lean-down] Rents likely end lower, but not surely.
   *[words] No clear change in rents.
  }

impact-low-income-up = { $form ->
    [about] Incomes on low pay end about { $lo }% higher.
    [range] Incomes on low pay end { $lo }% to { $hi }% higher.
   *[words] Incomes on low pay end higher.
  }
impact-low-income-down = { $form ->
    [about] Incomes on low pay end about { $lo }% lower.
    [range] Incomes on low pay end { $lo }% to { $hi }% lower.
   *[words] Incomes on low pay end lower.
  }
impact-low-income-flat = { $form ->
    [none] No change in incomes on low pay yet.
    [lean-up] Incomes on low pay likely end higher, but not surely.
    [lean-down] Incomes on low pay likely end lower, but not surely.
   *[words] No clear change in incomes on low pay.
  }

impact-debt-up = { $form ->
    [about] Adds about { $lo } to the debt.
    [range] Adds between { $lo } and { $hi } to the debt.
   *[words] Adds to the debt.
  }
impact-debt-down = { $form ->
    [about] Takes about { $lo } off the debt.
    [range] Takes between { $lo } and { $hi } off the debt.
   *[words] Takes some off the debt.
  }
impact-debt-flat = { $form ->
    [none] No change in the debt yet.
    [lean-up] Likely adds to the debt, but not surely.
    [lean-down] Likely takes some off the debt, but not surely.
   *[words] No clear change in the debt.
  }

impact-services-up = { $form ->
    [about] Services overall run about { $lo }% better.
    [range] Services overall run { $lo }% to { $hi }% better.
   *[words] Services overall run better.
  }
impact-services-down = { $form ->
    [about] Services overall run about { $lo }% worse.
    [range] Services overall run { $lo }% to { $hi }% worse.
   *[words] Services overall run worse.
  }
impact-services-flat = { $form ->
    [none] No change in services overall yet.
    [lean-up] Services overall likely run better, but not surely.
    [lean-down] Services overall likely run worse, but not surely.
   *[words] No clear change in services overall.
  }

impact-approval-up = { $group ->
    [low] { $form ->
        [about] Approval among people on low incomes ends about { $lo } points higher.
        [range] Approval among people on low incomes ends { $lo } to { $hi } points higher.
       *[words] Approval among people on low incomes ends higher.
      }
    [middle] { $form ->
        [about] Approval among people on middle incomes ends about { $lo } points higher.
        [range] Approval among people on middle incomes ends { $lo } to { $hi } points higher.
       *[words] Approval among people on middle incomes ends higher.
      }
    [high] { $form ->
        [about] Approval among people on high incomes ends about { $lo } points higher.
        [range] Approval among people on high incomes ends { $lo } to { $hi } points higher.
       *[words] Approval among people on high incomes ends higher.
      }
   *[all] { $form ->
        [about] Approval of the government ends about { $lo } points higher.
        [range] Approval of the government ends { $lo } to { $hi } points higher.
       *[words] Approval of the government ends higher.
      }
  }
impact-approval-down = { $group ->
    [low] { $form ->
        [about] Approval among people on low incomes ends about { $lo } points lower.
        [range] Approval among people on low incomes ends { $lo } to { $hi } points lower.
       *[words] Approval among people on low incomes ends lower.
      }
    [middle] { $form ->
        [about] Approval among people on middle incomes ends about { $lo } points lower.
        [range] Approval among people on middle incomes ends { $lo } to { $hi } points lower.
       *[words] Approval among people on middle incomes ends lower.
      }
    [high] { $form ->
        [about] Approval among people on high incomes ends about { $lo } points lower.
        [range] Approval among people on high incomes ends { $lo } to { $hi } points lower.
       *[words] Approval among people on high incomes ends lower.
      }
   *[all] { $form ->
        [about] Approval of the government ends about { $lo } points lower.
        [range] Approval of the government ends { $lo } to { $hi } points lower.
       *[words] Approval of the government ends lower.
      }
  }
impact-approval-flat = { $group ->
    [low] No clear change in approval among people on low incomes.
    [middle] No clear change in approval among people on middle incomes.
    [high] No clear change in approval among people on high incomes.
   *[all] No clear change in approval of the government.
  }

## The money: exact.

impact-cost = Costs { $amount } a year, { $share }% of the budget.
impact-cost-none = Costs nothing to run.
impact-paid-rates = Paid from the budget as it stands.
impact-paid-borrowing = { $borrowed }% of the cost is borrowed.
impact-paid-levy = The tax it brings pays for it.
impact-paid-squeeze = More than the budget can carry: it and every other program would be funded at { $funded }%.

## Who gains and who loses.

impact-gains-low = People on low incomes gain.
impact-gains-middle = People on middle incomes gain.
impact-gains-high = People on high incomes gain.
impact-gains-older = Older residents gain.
impact-gains-area = The streets it touches are spared disruption.
impact-loses-low = People on low incomes lose.
impact-loses-middle = People on middle incomes lose.
impact-loses-high = People on high incomes lose.
impact-loses-older = Older residents lose.
impact-loses-area = Streets are dug up while it builds.

## When, and how sure.

impact-when-at-once = In force from the day it passes.
impact-when-first-year = Funded at { $funded }% until the next budget.
impact-when-building = { $n ->
    [one] Work starts within a month.
   *[other] Work starts within { $n } months.
  }
impact-when-full = { $n ->
    [one] In full effect after a month.
   *[other] In full effect after { $n } months.
  }
impact-sure-rough = Rough estimate.
impact-sure-fair = Fair estimate.
impact-sure-firm = Firm figure.
impact-sure-none = No figures yet.
impact-source-statistician = The statistician's figures.
impact-source-note = The statistician's note, read { $month } { $day }.
impact-source-papers = The papers sent to members.
impact-source-claims = Only what its backers and critics claim. The statistician's note is at the town hall.
impact-source-none = The papers go to members; the statistician's note is at the town hall.

## Claims (DEC-111 §4): who said what. $who and $line arrive rendered.

impact-claims-heading = What they claim
impact-claim = { $who }: “{ $line }”
impact-claim-held = { $who }: “{ $line }” It held up.
impact-claim-overstated = { $who }: “{ $line }” It was overstated.
impact-claim-understated = { $who }: “{ $line }” It was understated.
impact-who-sponsor = The sponsor
impact-who-sponsor-named = { $name }, the sponsor
impact-who-party = { $party } research
impact-who-party-named = { $name } for { $party }
impact-who-rival = { $party }, against it
impact-who-rival-named = { $name } for { $party }, against it
impact-who-press = { $outlet }
impact-who-press-named = { $outlet }
impact-record-oversells = Tends to oversell.
impact-record-undersells = Tends to undersell.
impact-record-reliable = Usually about right.

## The account (DEC-111 §3, §6): what a law said, beside what it did.

account-heading = What it said, and what it did
account-then = Said then
account-now = So far
account-started = Started
account-added = Added (estimated)
account-in-force = { $months ->
    [one] In force for a month; the estimate for { $horizon } months beside it.
   *[other] In force for { $months } months; the estimate for { $horizon } months beside it.
  }
account-gap-funding = Funded at { $funded }%, so less was done.
account-gap-progress = Still being put in place: { $progress }% done.
account-gap-ended = It has ended.
account-gap-stalled = A project it built stands half-built: started, not delivered.

## A law's promise beside what it has done, in one line (playtest
## 2026-12-15): on the record in the pocket, the recap and the career card.
## $then and $now are counts, $then_money and $now_money sums at today's
## prices; $by is the horizon the promise is read at, with the $months the
## law has been in force.

promise-by-y1 = within a year of passing ({ promise-months })
promise-by-y3 = within three years of passing ({ promise-months })
promise-by-y5 = within five years of passing ({ promise-months })
promise-months = { $months ->
    [0] it passed this month
    [one] it has been a month
   *[other] it has been { $months } months
  }

promise-paid = { $paid ->
    [none] { $class ->
        [low] Pays { $then_money } a year to each adult on a low income when fully funded; nothing paid yet.
        [middle] Pays { $then_money } a year to each adult on a middle income when fully funded; nothing paid yet.
       *[high] Pays { $then_money } a year to each adult on a high income when fully funded; nothing paid yet.
      }
   *[some] { $class ->
        [low] Pays { $then_money } a year to each adult on a low income when fully funded; about { $now_money } paid to each so far.
        [middle] Pays { $then_money } a year to each adult on a middle income when fully funded; about { $now_money } paid to each so far.
       *[high] Pays { $then_money } a year to each adult on a high income when fully funded; about { $now_money } paid to each so far.
      }
  }
promise-target-homes-started = { $form ->
    [words] Promised homes started { $by }; { $now } started so far.
    [none] Promised no homes started { $by }, the first budget not funding it; { $now } started so far.
   *[exact] Promised { $then } homes started { $by }; { $now } started so far.
  }
promise-target-jobs-supported = { $form ->
    [words] Promised jobs supported in { $sector } { $by }; { $now } so far.
    [none] Promised no jobs supported in { $sector } { $by }; { $now } so far.
   *[exact] Promised { $then } jobs supported in { $sector } { $by }; { $now } so far.
  }
promise-target-jobs-created = { $form ->
    [words] Promised jobs created in { $sector } { $by }; { $now } so far.
    [none] Promised no jobs created in { $sector } { $by }; { $now } so far.
   *[exact] Promised { $then } jobs created in { $sector } { $by }; { $now } so far.
  }
promise-homes = { $form ->
    [about] { $direction ->
        [down] Promised about { $lo } fewer homes { $by }; { $now } more finished so far (estimate).
       *[up] Promised about { $lo } more homes finished { $by }; { $now } so far (estimate).
      }
    [range] { $direction ->
        [down] Promised { $lo } to { $hi } fewer homes { $by }; { $now } more finished so far (estimate).
       *[up] Promised { $lo } to { $hi } more homes finished { $by }; { $now } so far (estimate).
      }
    [none] Promised no homes finished { $by }; { $now } finished so far (estimate).
    [lean-up] Promised likely more homes finished { $by }, not surely; { $now } so far (estimate).
    [lean-down] Promised likely fewer homes { $by }, not surely; { $now } more finished so far (estimate).
   *[words] { $direction ->
        [up] Promised more homes finished { $by }; { $now } so far (estimate).
        [down] Promised fewer homes { $by }; { $now } more finished so far (estimate).
       *[flat] Promised no clear change in homes { $by }; { $now } more finished so far (estimate).
      }
  }
promise-sector-jobs = { $form ->
    [about] { $direction ->
        [down] Promised about { $lo } fewer jobs in { $sector } { $by }; { $now } added so far (estimate).
       *[up] Promised about { $lo } more jobs in { $sector } { $by }; { $now } added so far (estimate).
      }
    [range] { $direction ->
        [down] Promised { $lo } to { $hi } fewer jobs in { $sector } { $by }; { $now } added so far (estimate).
       *[up] Promised { $lo } to { $hi } more jobs in { $sector } { $by }; { $now } added so far (estimate).
      }
    [none] Promised no change in jobs in { $sector } { $by }; { $now } added so far (estimate).
    [lean-up] Promised likely more jobs in { $sector } { $by }, not surely; { $now } added so far (estimate).
    [lean-down] Promised likely fewer jobs in { $sector } { $by }, not surely; { $now } added so far (estimate).
   *[words] { $direction ->
        [up] Promised more jobs in { $sector } { $by }; { $now } added so far (estimate).
        [down] Promised fewer jobs in { $sector } { $by }; { $now } added so far (estimate).
       *[flat] Promised no clear change in jobs in { $sector } { $by }; { $now } added so far (estimate).
      }
  }
promise-low-income = { $form ->
    [about] { $direction ->
        [down] Promised incomes on low pay about { $lo }% lower { $by }; { $now_direction ->
            [down] { $now }% lower so far (estimate).
           *[up] { $now }% higher so far (estimate).
          }
       *[up] Promised incomes on low pay about { $lo }% higher { $by }; { $now_direction ->
            [down] { $now }% lower so far (estimate).
           *[up] { $now }% higher so far (estimate).
          }
      }
    [range] { $direction ->
        [down] Promised incomes on low pay { $lo }% to { $hi }% lower { $by }; { $now_direction ->
            [down] { $now }% lower so far (estimate).
           *[up] { $now }% higher so far (estimate).
          }
       *[up] Promised incomes on low pay { $lo }% to { $hi }% higher { $by }; { $now_direction ->
            [down] { $now }% lower so far (estimate).
           *[up] { $now }% higher so far (estimate).
          }
      }
   *[other] Promised { $direction ->
        [up] higher incomes on low pay
        [down] lower incomes on low pay
       *[flat] no clear change in incomes on low pay
      } { $by }; { $now_direction ->
        [down] { $now }% lower so far (estimate).
       *[up] { $now }% higher so far (estimate).
      }
  }

## The full sheet and its tables (DEC-111, task 5): asked for by the UI. A
## row is named by the line's key without its direction; a cell gives the
## engine's sizes ($lo, $hi, already formatted with their unit), never a sign.

ui-impact-open-sheet = See it in full
ui-impact-sheet = What it does, in full
ui-impact-as-tables = As tables
ui-impact-horizons = When
ui-impact-sec-own = The bill's own count
ui-impact-sec-reach = What follows from it
ui-impact-sec-tradeoff = Trade-offs
ui-impact-sec-approval = Approval
ui-impact-sec-money = Money
ui-impact-sec-who = Who gains, who loses
ui-impact-sec-where = Where
ui-impact-sec-when = When, and how sure
ui-impact-none-here = Nothing the estimate can say at this horizon.
ui-impact-table-caption = What it does at one, three and five years
ui-impact-table-what = What
ui-impact-in-time-mark = in time for the election
ui-impact-no-estimate = There is no estimate for this bill: the figures cover bills still before a vote.
ui-impact-where-loading = Reading the map…
ui-impact-where-none = The map has no figures for this bill.
ui-impact-where-caption = What people would feel from it, by neighborhood
ui-impact-where-class = Feeling
ui-impact-where-hoods = Neighborhoods
ui-impact-show-map = Show on the map
ui-impact-money-caption = The money, exact
ui-impact-money-yearly = Yearly cost
ui-impact-money-share = Share of the budget
ui-impact-money-raised = Raises a year
ui-impact-money-paid = How it is paid
ui-impact-money-first = Funded this year
ui-impact-money-later = Funded from the next budget
ui-impact-money-borrowed = Borrowed
ui-impact-pct = { $n }%
ui-impact-points = { $n } pts
ui-impact-cell = { $form ->
    [exact] { $direction ->
        [down] down { $lo }
       *[up] { $lo }
      }
    [about] { $direction ->
        [down] down about { $lo }
       *[up] up about { $lo }
      }
    [range] { $direction ->
        [down] down { $lo } to { $hi }
       *[up] up { $lo } to { $hi }
      }
    [none] none yet
    [lean-up] likely up, not surely
    [lean-down] likely down, not surely
   *[words] { $direction ->
        [down] down
        [flat] no clear change
       *[up] up
      }
  }
ui-impact-cell-none = —

ui-impact-row-target-homes-started = Homes started
ui-impact-row-target-extra-building = More homes private builders start, as a share of today's
ui-impact-row-target-jobs-supported = Jobs supported in { $sector }
ui-impact-row-target-jobs-created = Jobs created in { $sector }
ui-impact-row-target-paid = { $class ->
    [low] Paid a year to each adult on a low income
    [middle] Paid a year to each adult on a middle income
   *[high] Paid a year to each adult on a high income
  }
ui-impact-row-target-wage-uplift = Low pay
ui-impact-row-target-repairs = Street repairs paid for
ui-impact-row-target-service-level = Service in { $category }
ui-impact-row-target-tax-points = Property tax, in points of a home's value
ui-impact-row-target-rent-cap = Most a rent may rise a year
ui-impact-row-target-protection = Damage from a { $hazard } cut by
ui-impact-row-target-labour-supply = { $class ->
    [low] People on low incomes looking for work
    [middle] People on middle incomes looking for work
   *[high] People on high incomes looking for work
  }
ui-impact-row-homes = Homes finished, net of what would be built anyway
ui-impact-row-jobs = Jobs overall
ui-impact-row-sector-jobs = Jobs in { $sector }
ui-impact-row-rent = Rents
ui-impact-row-low-income = Incomes on low pay
ui-impact-row-debt = The debt
ui-impact-row-services = Services overall
ui-impact-row-approval = { $group ->
    [low] Approval, people on low incomes
    [middle] Approval, people on middle incomes
    [high] Approval, people on high incomes
   *[all] Approval of the government
  }
