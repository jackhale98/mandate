# The player's impact: a standing lab report

**Date:** 2026-12-01. **Asked by:** the owner (M6_CHECKLIST, "The player's impact", item 1). **Status:** measured; nothing in the game was changed. Report-only: no figure here is a gate (owner, 2026-11-25: mechanisms first, numbers at the end of M6).

The owner's standing goal: "the player feels they are impacting the world, so their decisions make an impact to the town and each run can feel very different as they make different decisions." The simulation audit (2026-11-23, `SIMULATION_AUDIT.md` topic 5) found the player's own fate moves a lot but the town very little. Fixes 1, 2, 3, 5, 6 and 8, the staged arcs, the policy families, the fiscal consequences (DEC-115) and the missing money have landed since. This report measures again, and is a command anyone can run again.

## The command

```text
cargo run --release -p mandate-cli -- lab impact-report [--text]
    [--seeds 8] [--medium 4] [--first-seed 101] [--styles a,b,…] [--turns N]
```

(`crates/mandate-cli/src/lab/impact_report.rs`.) For each world (default 8 small and 4 medium, seeds 101–108 and 101–104), the game starts as a player's does: the audition drafts three openings (`arcs::audition::audition`) and play begins on the first one offered (`arcs::opening::open`). That state is forked once per decision style; each fork plays one term of the player's post, turn by turn (its `term_years` from the constitution, found from the post the frame seated the player in; every world here: 4 years, 104–109 fortnightly turns). Same world, same luck streams: only the player's commands differ. JSON by default, `--text` for tables; deterministic (the same command twice, and with 1 or 3 threads, gives byte-identical JSON); `MANDATE_LAB_THREADS` as for the other lab commands. The default run takes 45 s on 3 threads; 40 worlds take 100 s.

**The styles.** `passive`, `engaged`, `contrarian` (the stand-ins, `mandate_sim::standin`; engaged and contrarian take the arcs' levers for the ally or the opponent and keep the seat with the proxy, which also drafts the best-supported law on the menu); `housing` and `business`, single-cause councillors: the passive stand-in that also keeps a bill of its cause before the body and does nothing else (`housing`: affordable homes at their defaults, then upzoning; `business`: small business grants, then a property-rate cut of 0.1 points), through the player's own `DraftPolicy` and `IntroducePolicy`, so that against `passive` the gap is the laws' alone; `spendthrift` and `careful`, the fiscal probes of `lab fiscal` (the costliest bill, for every bill that costs money / no bills, against every bill that costs money); and `legislator`, the informed legislator bot (`explorer_legislator`, the busiest law-maker).

**What is read at the end of the term** (all from the state; the street from the inputs the dress pass reads, `web/src/hub/layoutV2/dress.ts`): the home town's unemployment, rent and rent burden, homes and vacancy, the building pipeline, population, the services and care shortfalls (`concerns::service_shortfall`, `care_shortfall`), cash and debt against the yearly budget, the fiscal ladder's step, the region's pollution, the three top worries, government approval, the player's approval by neighbourhood; who holds the executive (and its party), the legislature's largest party and whether it has a majority, the player's post and races; the laws in force and those the player passed; every arc run in the home town with its raise turn and exit, and the turns with no story; on the street, the boarded share of built plots (2 × (vacancy − 5%), at most half), derelict neighbourhoods, building sites (pipeline per mille), places closed and opened (by kind), named plants by status, faults not yet fixed.

**The divergence score.** For two terms, four components each from 0 to 1, and their mean:
- *town*: for each of 17 town measures (each as its change over the term) plus the top worry, the gap against the least gap a player would notice (one point of unemployment, 5% on the rent, 2% on homes or people, 5 points of service shortfall, 10% of a year's budget in cash or debt, one fiscal step, 0.1 of the player's approval, 5 points of boarded plots, one place closed or opened, …; the `notice` column of the JSON), capped at 1, averaged; with the count of measures at or over a noticeable gap;
- *power*: in the same world, the share of {the executive's party, the largest party, the player's post} that differ; between worlds, of {the executive's party changed in the term, the largest party changed, the player holds a post};
- *laws*: the Jaccard distance of the laws the town enacted in the term (by anyone);
- *stories*: the Jaccard distance of the home town's stories, each with its exit.

0 is "the same run"; 1 is "nothing in common". The score of two styles in one world (*decisions*) is set against the score of one style in two worlds (*variety*): how much of what makes two runs different is the player.

## Findings

Figures are from the default run (12 worlds, below) unless marked *40 worlds* (32 small, 8 medium, seeds 101 on: `--seeds 32 --medium 8`), which agrees with it to within a few hundredths everywhere it was compared and is used where a law was passed in too few of the 12.

**1. Decisions change a run about two-thirds as much as the world does.** Two styles in the same world diverge 0.38 (median; 0.34 in 40 worlds); one style in two worlds diverges 0.55 (0.60). Ratio 0.68 (0.58). But most of that is *what happened* (laws 0.60, stories 0.50), not *how the town ended up* (town 0.34 against 0.58 between worlds: 3 measures of 18 differ noticeably between two styles, 7 between two worlds) and not *who holds power* (0.00 in the median pair).

**2. The engaged player's town ends almost where the passive one's does.** Against passive, the engaged player's town has the same unemployment in the median world (0.00 points; p25 −0.41; noticeable in 1 world of 12, 8 of 40), the same rent (+0.2%), 23 more homes (0.04%), 1 point less service shortfall (noticeable in 6 of 12), and the same treasury; the top worry differs in 4 worlds of 12. Across 40 worlds the engaged player's town has 0.55 points less unemployment on average (27 worlds of 40 differ at all; the median of those −0.35). What the engaged player does change, every time: their own approval (+0.12 by neighbourhood, noticeable in 6 of 12), their post (in office at the end in 83% of worlds against 33% passive; races won 10 of 11 against 4 of 11), their laws (passed one in 11 of 12 worlds), the stories and their exits (different in 12 of 12), and **one place on the street: the community centre**. Left alone, the town's community centre closes during the term in 25 of 40 worlds; the engaged and contrarian players keep it open in all 40 (the institution arc's *restored* exit); no law-making style does (it closes in 27–36 of 40 under housing, business, spendthrift and legislator). It is the only place any style opens or saves.

**3. A law alone barely moves the town in a term.** *40 worlds*, the single-cause councillor against passive, in the worlds where its law passed and the passive town did not have it:
- **affordable homes** (9 worlds): **+343 homes** (median; 121 to 2,145), **+0.46% of the stock**, and **rent −0.15%**; vacancy +0.4 points; unemployment unchanged. The rent rises 16–18% over the term in every style; the law takes a hundredth of that off.
- **upzoning** (14 worlds, after or instead of the homes): +169 homes (+0.36%), rent +0.35%, unemployment −0.56 points (building work).
- **small business grants** (22 worlds): unemployment **0.00 points** (median; the town's jobless fall by 8 people), homes and rent unchanged.
- **the property-rate cut** (10 worlds): unemployment +0.09 points, rent −0.5%.
None of these is noticeable by the report's thresholds (2% of homes, 5% of rent, a point of unemployment) in any world.

**4. Only broad law-making and spending move jobs and services.** The legislator (about eight laws a term, policy families included) ends with 0.41 points less unemployment than passive in the median world (noticeable in 3 of 12; *40 worlds*: −0.53, noticeable in 17), 258 more homes and 0.35 higher approval of the player by neighbourhood (noticeable in 11 of 12). The spendthrift's town has 8.4 points less service shortfall (noticeable in 12 of 12), 1.5% more people (3 of 12), more building sites (+12 per mille) and 0.10 higher government approval, and pays 2.7% of a year's budget for it, two fiscal steps lower (noticeable in 10 of 12; 5 towns took on debt). Fix 3 shows: the services worry and approval now answer to services.

**5. Who holds power does not depend on the player.** The executive's party at the end differs from passive's in 0 of 12 worlds for every style (*40 worlds*: 1 to 4 worlds of 40); the legislature's largest party in at most 1 of 12. Whether the executive's party changed during the term is the same for every style in 35 of 40 worlds. What the player changes is their own post (office at the end: passive 33%, engaged and legislator 83%; single-cause councillors 67–83%: drafting bills makes a councillor known). *After audit fixes 4 and 7 (2026-12-02; 40 worlds):* 1 to 4 worlds of 40 by style (engaged and contrarian 4, legislator 3); the executive's party changes during the term in 45–55% of worlds (40%); the player's coattails and ticket, switched off or at four times their weight, give 5, 5, 2 and 5, 5, 5 for engaged, contrarian and the legislator: the channel exists but is not yet what decides it (`TUNING_QUEUE.md`).

**6. Stories: the player decides the exits, the calendar decides the timing.** Stories per term: 10 (passive) to 12 (engaged, legislator), 9–10 for the single-cause councillors; turns with no story in the home town: 36% passive, 14% engaged (the term probe's 12%); longest quiet stretch 14 turns passive, 8 engaged, and for the engaged player it begins on **turn 57 in 27 of 40 worlds** (early in year 3). The same stories fall on the same turns in every world: the budget round's first raise on turn 9 in 11 of 12 worlds (then three more a term), the rival on turn 19 in 10 of the 11 worlds it ran in, the favour debt on turn 21 in 10 of 11 (engaged), the missing money on turn 100 (2 of 3). The exits do answer to the player: the rival is *lost* 7 times of 11 under passive and *won* 10 of 11 under engaged; the budget round is *passed* 48 of 48 times under passive and *carried* 27 of 49 under engaged; the institution is *closed* or *restored*; the water story ends *exposed* (passive), *cleaner* (engaged) or *muddied* (contrarian). The single-cause councillors' stories are nearly the passive player's (divergence 0.29 and 0.25 on stories): no story reacts to a law the player passes.

**7. The street does not show most of it.** Boarded plots do not move (a change of 0 for every style: vacancy starts between 2% and 9% and moves by under a point; the dress pass boards above 5%); building sites move by a few per mille (a 300-home law is 0.4% of the stock: the dress pass adds construction plots in thousandths); no place opens in any run. The visible marks are the community centre (finding 2), a reopened works where a buyer story ends *bought* (2 worlds), and the plants' short time and notices.

**8. Upkeep swamps the worries.** By the end of the term the top worry is *upkeep* in 20 of 40 towns under passive and 24–27 under engaged and legislator, whatever they did; at the start it is housing in 12 and upkeep in 10.

## The biggest gaps (decisions that change nothing a player would see)

1. **Laws within a term**: a housing law adds 0.5% to the stock and takes 0.15% off a 17% rise in rent; business grants move unemployment by nothing (finding 3).
2. **Power**: no style changes which party runs the town (finding 5).
3. **The street**: no boarded plots, no new places, building sites in thousandths (finding 7).
4. **Story timing**: the calendar stories are on the same turns in every world, and year 3 is quiet (finding 6).
5. **Single-cause play** reads as passive in the stories (finding 6) and the town (finding 3).

## Highest-leverage fixes, ranked with the evidence

| # | Fix | Evidence here | Owner area |
|---|---|---|---|
| 1 | **Stagger the calendar stories and fill year 3**: key the first raise of the budget round, the rival and the favour debt to the world (a keyed offset, or the town's own calendar and state), and give year 3 a story of its own | turn 9 / 19 / 21 in ~90% of worlds; engaged's longest quiet stretch begins on turn 57 in 27 of 40 | arc pacing (the builder already on it) |
| 2 | **Laws that show within a term**: affordable homes delivered faster and counted against vacancy and rent where they are built; grants that create jobs a player can count (the audit's topic 1, fix 2's rent bound) | +343 homes (0.46%), rent −0.15%; grants 0.00 points | economy, policy (tuning at the end of M6, mechanisms now) |
| 3 | **Marks in the street from laws and exits** (M6_CHECKLIST impact item 3): a law's homes as a named estate or a building site the dress shows; a place that opens (the clinic hours, the market); boarding that reads the vacancy of the neighbourhood, not the town | boarded plots unmoved; no place opens; the community centre is the only mark | dress pass, places, arcs' exits |
| 4 | **Break one-party lock (audit fix 4)**: supported. The executive's party is the same at the end for every style in 35 of 40 worlds and differs from passive's in at most 4 of 40 | finding 5 | politics |
| 5 | **Stories that react to the player's laws**: a raise condition on a law passed or in force (homes built, a rate cut) so single-cause play has its own stories | single-cause stories 0.25–0.29 from passive | arcs (after the pacing change) |
| 6 | **The upkeep worry**: it is the top worry in half the towns by year 4 whatever the player does; let casework and services laws move it, or check that the fault rate is not running away | finding 8 | upkeep, concerns |
| 7 | **Dead mechanisms (audit fix 7)**: not measured directly here (no switch is thrown). Consistent with it: the player's approval moves by 0.1 to 0.35 by neighbourhood, yet the executive and the largest party do not move with it (directional voting and the partisan filter would be where approval turns into seats) | finding 5 | politics, population |

## Limits

- One term, from the first drafted opening, in random countries (no scenario). Openings: institution 9, zoning 8, buyer 8, water 6, plant closure 5, developer 3, newcomers 1 (40 worlds).
- The styles are the lab's players, not people: the stand-ins answer the arcs and keep the seat by rule; a person might push one law harder or try other parameters.
- "Noticeable" thresholds are the lab's judgement, stated in the JSON; the divergence score is meant for comparison between runs of this report (a gate needs the owner's OK and the numbers set at the end of M6).
- `player_passed` counts laws the player's politician sponsored that were enacted in the term; in 2 of 40 passive worlds that is a bill the politician had introduced before the player arrived.
- The street is read from the dress pass's inputs, town-wide; the drawn plots depend on the town's plan, which only the client has.

## The default run (output)

`MANDATE_LAB_THREADS=3 cargo run --release -p mandate-cli -- lab impact-report --text` (12 worlds, 8 styles; 45 s):

```text
impact report: 12 worlds, styles passive, engaged, contrarian, housing, business, spendthrift, careful, legislator
divergence, median [p25..p75]:                            score                  town                 power                  laws               stories
between styles, same world                   0.38 [0.28..0.44]     0.34 [0.23..0.45]              0 [0..0]     0.60 [0.33..0.67]     0.50 [0.33..0.67]
between worlds, same style                   0.55 [0.48..0.66]     0.58 [0.52..0.64]        0.33 [0..0.33]     0.75 [0.60..0.85]     0.70 [0.58..0.80]
ratio of the scores (styles / worlds): 0.68

change over the term, median [p25..p75], by style
measure                                    passive                   engaged                contrarian                   housing                  business               spendthrift                   careful                legislator
unemployment_pts                   0 [-0.97..0.08]          -0.56 [-1.53..0]          -0.46 [-1.34..0]          -0.47 [-1.34..0]           0 [-0.99..0.21]      -1.37 [-1.82..-0.97]           0 [-0.97..0.40]      -0.97 [-1.56..-0.33]
rent_pct                      15.85 [12.71..18.10]      17.41 [12.98..18.03]      16.62 [12.57..18.15]      15.56 [12.65..17.68]      15.84 [12.89..17.17]      18.05 [14.54..18.76]      15.73 [12.14..16.62]      17.43 [14.74..17.97]
rent_burden_pts                    0 [-0.30..0.10]              0 [-0.50..0]           0 [-0.40..0.20]       -0.20 [-0.50..0.10]       -0.10 [-0.30..0.10]           0 [-0.40..0.10]       -0.10 [-0.40..0.10]        0.10 [-0.40..0.10]
homes_pct                        2.46 [1.80..2.62]         2.46 [1.78..2.73]         2.59 [1.76..3.30]         2.48 [2.10..3.46]         2.48 [1.84..2.67]         2.63 [2.45..4.16]         2.46 [1.75..2.62]         2.46 [2.10..3.55]
vacancy_pts                     0.50 [-0.50..0.70]        0.20 [-0.60..0.60]        0.40 [-0.80..0.70]        0.50 [-0.10..1.20]            0.30 [0..0.70]       -0.10 [-0.60..0.50]        0.30 [-0.50..0.70]        0.20 [-1.10..1.10]
population_pct                  1.59 [-0.07..2.51]        1.71 [-0.20..2.64]        1.74 [-0.24..3.17]        1.70 [-0.41..2.30]        1.70 [-0.41..2.07]         2.91 [1.19..3.63]        1.27 [-0.26..1.80]         2.15 [0.42..2.90]
service_shortfall_pts          2.70 [-10.90..7.20]      -4.30 [-5.30..-0.90]       -3.40 [-6.70..2.30]      2.80 [-10.50..11.10]       2.70 [-6.60..11.70]     -14.50 [-17.60..1.40]       2.70 [-10.60..9.70]        0.90 [-8.30..3.90]
care_shortfall_pts             -0.40 [-1.20..0.20]      -0.40 [-0.60..-0.30]       -0.40 [-1.10..0.20]       -0.60 [-1.30..0.10]       -0.40 [-1.10..0.20]        0.30 [-0.70..0.70]       -0.50 [-1.10..0.20]          -1.20 [-2.10..0]
cash_pct_budget                    1.60 [-2..1.90]       -0.70 [-4.10..0.90]        2.20 [-2.60..2.70]        2.30 [-3.10..3.70]           1 [-3.30..2.70]     -4.50 [-15.30..-0.10]          -0.10 [-2..2.30]           0 [-4.10..2.70]
debt_pct_budget                           0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]              0 [0..26.70]                  0 [0..0]                  0 [0..0]
fiscal_steps                            -1 [-2..0]                 0 [-1..1]                 0 [-2..0]                -1 [-3..0]                 0 [-2..0]                  1 [0..2]                 0 [-3..0]                 0 [-1..1]
pollution_pct                    4.09 [1.59..4.54]        1.16 [-1.28..2.68]        4.04 [-0.41..4.09]         4.09 [1.36..4.37]         4.09 [1.36..4.37]        2.68 [-0.60..3.60]        1.16 [-0.93..2.68]        1.16 [-0.66..2.68]
player_approval               -0.01 [-0.02..-0.01]         0.11 [0.05..0.17]         0.09 [0.05..0.13]      -0.03 [-0.05..-0.01]        0.00 [-0.05..0.02]       -0.06 [-0.18..0.07]      -0.01 [-0.02..-0.01]         0.34 [0.21..0.47]
gov_approval                    0.05 [-0.01..0.05]         0.05 [0.04..0.10]         0.05 [0.03..0.10]         0.05 [0.02..0.06]        0.01 [-0.04..0.05]         0.12 [0.07..0.14]        0.04 [-0.03..0.05]         0.13 [0.07..0.14]
boarded_pts                               0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]                  0 [0..0]
construction_pm                        -2 [-3..-2]                 0 [-2..1]                 0 [-3..6]                 2 [-2..4]               -2 [-4..-2]                15 [0..20]               -3 [-3..-2]                  4 [3..5]
places_changed                            1 [1..1]                  0 [0..0]                  0 [0..0]                  1 [1..1]                  1 [1..1]                  1 [1..1]                  1 [1..1]                  1 [1..1]

against passive: gap median [p25..p75] (worlds where it is noticeable)
measure                                        engaged                    contrarian                       housing                      business                   spendthrift                       careful                    legislator
unemployment_pts                      0 [-0.41..0] (1)              0 [-0.03..0] (1)              0 [-0.36..0] (0)        0.01 [-0.07..0.25] (2)              0 [-2.16..0] (5)               0 [0..0.03] (0)          -0.41 [-0.95..0] (3)
rent_pct                        0.18 [-0.07..0.69] (0)        0.05 [-0.27..0.65] (0)       -0.11 [-0.31..0.34] (0)       -0.01 [-0.67..0.01] (1)         0.90 [0.08..1.52] (1)              0 [-1.67..0] (0)         0.55 [0.30..2.03] (0)
rent_burden_pts                           0 [0..0] (0)               0 [0..0.10] (0)              0 [-0.10..0] (0)                  0 [0..0] (0)        0.10 [-0.10..0.20] (0)              0 [-0.10..0] (0)           0 [-0.10..0.10] (0)
homes_pct                           0.04 [0..0.11] (0)        0.03 [-0.00..0.28] (0)         0.37 [0.01..0.44] (0)        0.00 [-0.01..0.01] (0)         1.08 [0.07..1.30] (0)              0 [-0.07..0] (0)         0.28 [0.10..0.33] (0)
vacancy_pts                        0 [-0.20..0.10] (1)              0 [-0.10..0] (0)         0.20 [0.10..0.30] (0)            0.10 [0..0.20] (1)       -0.10 [-0.60..0.40] (2)                  0 [0..0] (0)       -0.10 [-0.50..0.20] (1)
population_pct                  0.05 [-0.03..0.54] (0)         0.15 [0.01..0.55] (0)      -0.07 [-0.21..-0.03] (0)      -0.02 [-0.33..-0.01] (0)         1.46 [0.93..1.71] (3)          -0.01 [-0.35..0] (0)         0.51 [0.16..0.91] (1)
service_shortfall_pts          -1.10 [-5.40..0.10] (6)          -0.40 [-6.10..0] (6)            1.30 [1.10..5] (3)         3.50 [1.60..5.20] (4)       -8.40 [-17.20..-5] (12)               0 [0..0.40] (1)           0.60 [-6.20..7] (8)
care_shortfall_pts                 0 [-0.10..0.20] (1)            0.10 [0..0.30] (1)           0 [-0.10..0.10] (0)               0 [0..0.20] (0)         0.50 [0.30..1.10] (1)               0 [0..0.10] (0)        0.10 [-0.90..0.30] (1)
cash_pct_budget                   -0.70 [-3.60..0] (0)        0.30 [-0.10..0.60] (0)        0.10 [-0.20..1.10] (0)           0 [-1.10..0.20] (0)     -2.70 [-15.30..-1.40] (4)              0 [-1.10..0] (0)          -0.60 [-2.10..0] (0)
debt_pct_budget                           0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)              0 [0..28.10] (5)                  0 [0..0] (0)                  0 [0..0] (1)
fiscal_steps                              0 [0..2] (4)                  0 [0..0] (4)                  0 [0..0] (2)                  0 [0..0] (3)                 2 [1..3] (10)                  0 [0..0] (2)                  0 [0..2] (6)
pollution_pct                         0 [-7.55..0] (2)              0 [-2.33..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)              0 [-2.18..0] (2)              0 [-7.55..0] (2)          -0.17 [-5.93..0] (2)
player_approval                  0.12 [0.06..0.21] (6)         0.10 [0.05..0.15] (5)          -0.00 [-0.04..0] (0)        0.00 [-0.02..0.06] (1)       -0.03 [-0.18..0.10] (8)         0.00 [0.00..0.00] (0)        0.35 [0.23..0.49] (11)
gov_approval                        0.04 [0..0.06] (5)            0.02 [0..0.05] (2)        0.01 [-0.00..0.02] (1)           0 [-0.03..0.00] (2)        0.10 [0.08..0.14] (11)              0 [-0.01..0] (0)         0.09 [0.07..0.13] (9)
boarded_pts                               0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)                  0 [0..0] (0)
construction_pm                           2 [0..3] (0)                  1 [0..3] (1)                  3 [0..4] (1)                  0 [0..0] (1)                12 [5..22] (6)                  0 [0..0] (0)                  6 [2..8] (2)
places_changed                         -1 [-1..-1] (9)               -1 [-1..-1] (9)                  0 [0..0] (1)                  0 [0..0] (2)                  0 [0..0] (4)                  0 [0..0] (0)                  0 [0..0] (1)
homes_added                                 23 [0..79]                  21 [-1..307]                  237 [2..490]                     5 [-8..5]                 439 [16..784]                    0 [-72..0]                 258 [46..557]
fewer_unemployed_people              2.62 [-9.85..755]            -0.23 [-9.35..160]             3.98 [-5.22..442]            0.28 [-91.92..136]            430 [-26.68..2079]                 0 [-50.98..0]              502 [4.55..1239]
hood_approval_gap                    0.12 [0.06..0.21]             0.10 [0.06..0.15]             0.03 [0.00..0.05]             0.04 [0.02..0.06]             0.17 [0.10..0.20]             0.00 [0.00..0.00]             0.35 [0.23..0.49]
top_worry_differs                                 0.33                          0.08                          0.17                          0.17                          0.58                          0.08                          0.42
executive_party_differs                              0                             0                             0                             0                             0                             0                             0
largest_party_differs                             0.08                          0.08                          0.08                             0                          0.08                             0                          0.08
player_post_differs                               0.50                          0.50                          0.50                          0.33                          0.50                             0                          0.50
laws_in_force_differ                              0.83                          0.67                          0.83                          0.75                          0.92                          0.17                             1
stories_differ                                       1                             1                          0.67                          0.58                             1                          0.58                             1
street_differs                                       1                             1                          0.75                          0.50                          0.92                          0.33                             1

by style: share of worlds with a law the player passed, races run and won, share in office at the end, share where the executive's or the largest party changed, then medians
style         w/ law   races     won   office exec_chg maj_chg          stories/term           quiet share           longest gap               variety
passive            0      11       4     0.33     0.17    0.17            10 [9..10]     0.36 [0.31..0.39]           14 [13..14]     0.60 [0.52..0.67]
engaged         0.92      11      10     0.83     0.17    0.08           12 [11..13]     0.14 [0.12..0.17]             8 [8..10]     0.50 [0.43..0.61]
            passed: policy.affordable_housing×5, policy.hardship_fund×6, policy.parks×6, policy.property_tax×1, policy.small_business_grants×5, policy.transit_frequency×7, policy.upzoning×4
contrarian      0.75      11      10     0.83     0.17    0.08           12 [11..12]     0.13 [0.09..0.19]             9 [7..12]     0.55 [0.48..0.63]
            passed: policy.affordable_housing×5, policy.hardship_fund×4, policy.parks×5, policy.property_tax×3, policy.small_business_grants×4, policy.transit_frequency×6, policy.upzoning×3
housing         0.67      11      10     0.83     0.17    0.08             9 [9..10]     0.35 [0.32..0.39]           14 [13..14]     0.55 [0.50..0.66]
            passed: policy.affordable_housing×6, policy.upzoning×5
business        0.83      11       8     0.67     0.17    0.17            10 [9..10]     0.33 [0.30..0.39]           14 [13..14]     0.61 [0.51..0.68]
            passed: policy.property_tax×4, policy.small_business_grants×8
spendthrift        1      11      10     0.83     0.17    0.08            10 [9..12]     0.31 [0.24..0.33]           14 [11..14]     0.52 [0.46..0.62]
            passed: policy.affordable_housing×5, policy.hardship_fund×4, policy.parks×7, policy.police_staffing×6, policy.small_business_grants×7, policy.transit_frequency×7, policy.upzoning×6
careful            0      11       4     0.33     0.17    0.17            10 [9..11]     0.35 [0.32..0.38]           14 [13..14]     0.60 [0.52..0.69]
legislator         1      11      10     0.83     0.17    0.08           12 [11..13]     0.15 [0.11..0.16]             9 [7..10]     0.47 [0.43..0.59]
            passed: family.campus_incubator×1, family.clean_air×8, family.clinic_hours×5, family.fiscal_bridge×4, family.living_wage_deal×3, family.mine_safety×1, family.park×5, family.plant_rescue×4, family.rent_relief×2, policy.affordable_housing×9, policy.hardship_fund×8, policy.parks×7, policy.police_staffing×4, policy.property_tax×4, policy.small_business_grants×13, policy.transit_frequency×7, policy.upzoning×8

divergence by pair: score, town (noticed measures), power, laws, stories (medians)
passive      engaged             0.45 [0.37..0.47]     0.34 (   3)     0.33     0.50     0.77
passive      contrarian          0.41 [0.30..0.47]     0.27 (   3)     0.33     0.50     0.71
passive      housing             0.29 [0.19..0.31]     0.16 (   0)     0.33     0.50     0.29
passive      business            0.21 [0.15..0.27]     0.18 (   1)        0     0.50     0.25
passive      spendthrift         0.49 [0.44..0.51]     0.56 (   8)     0.33     0.71     0.56
passive      careful             0.15 [0.00..0.15]     0.16 (   0)        0        0     0.17
passive      legislator          0.46 [0.43..0.48]     0.37 (   4)     0.33     0.70     0.57
engaged      contrarian          0.23 [0.12..0.26]     0.23 (   2)        0     0.20     0.38
engaged      housing             0.41 [0.35..0.44]     0.36 (   4)        0     0.60     0.75
engaged      business            0.43 [0.38..0.44]     0.35 (   3)        0     0.60     0.75
engaged      spendthrift         0.37 [0.32..0.41]     0.47 (   7)        0     0.57     0.57
engaged      careful             0.41 [0.40..0.44]     0.33 (   3)     0.33     0.57     0.62
engaged      legislator          0.35 [0.24..0.39]     0.36 (   3)        0     0.50     0.55
contrarian   housing             0.37 [0.27..0.42]     0.29 (   3)        0     0.57     0.62
contrarian   business            0.41 [0.35..0.42]     0.33 (   3)        0     0.50     0.62
contrarian   spendthrift         0.39 [0.34..0.45]     0.51 (   7)        0     0.50     0.64
contrarian   careful             0.43 [0.30..0.46]     0.33 (   3)     0.33     0.57     0.73
contrarian   legislator          0.38 [0.33..0.42]     0.39 (   4)        0     0.56     0.55
housing      business            0.23 [0.21..0.28]     0.18 (   2)        0     0.60        0
housing      spendthrift         0.43 [0.33..0.44]     0.52 (   7)        0     0.67     0.43
housing      careful             0.32 [0.29..0.36]     0.17 (   1)     0.33     0.50     0.43
housing      legislator          0.39 [0.35..0.42]     0.40 (   4)        0     0.70     0.55
business     spendthrift         0.48 [0.34..0.48]     0.52 (   7)        0     0.67     0.44
business     careful             0.34 [0.15..0.38]     0.24 (   1)        0     0.50     0.43
business     legislator          0.44 [0.36..0.47]     0.44 (   5)        0     0.67     0.55
spendthrift  careful             0.44 [0.37..0.46]     0.52 (   7)     0.33     0.75     0.40
spendthrift  legislator          0.35 [0.32..0.38]     0.40 (   5)        0     0.56     0.46
careful      legislator          0.43 [0.37..0.44]     0.38 (   4)     0.33     0.67     0.43

stories raised in two worlds or more: worlds, modal turn, share within a turn of it, exits
passive
  arc.budget_round                      12     9   0.92  passed×48
  arc.buyer                              2     1      1  elsewhere×3, gone×1
  arc.developer                          3     1   0.67  public_homes×1, withdrawn×2
  arc.fiscal_hole                        2     1      1  administered×2, eased×2
  arc.institution                        4    11   0.25  closed×3, running×1
  arc.missing_money                      3   100   0.67  blamed×1, running×2
  arc.newcomers                          7     1   0.14  eased×1, housed×4, running×2, soured×2
  arc.plant_closure                      7     1   0.71  answered×1, reprieved×2, scare×7
  arc.rival                             11    19   0.91  lost×7, won×4
  arc.water                              5    88   0.60  exposed×5, running×1
engaged
  arc.budget_round                      12     9   0.92  carried×27, defeated×1, passed×20, running×1
  arc.buyer                              2     1      1  bought×2
  arc.developer                          2     1      1  turned_down×2
  arc.favour_debt                       11    21   0.91  running×1, settled×22
  arc.fiscal_hole                        2     1      1  administered×2, eased×2
  arc.institution                       10    83   0.30  restored×7, running×4
  arc.missing_money                      3   100   0.67  named×2, owned×1
  arc.newcomers                          7     1   0.14  eased×1, housed×5, running×1, stretched×2
  arc.plant_closure                      9     1   0.56  reprieved×6, scare×6
  arc.rival                             11    19   0.91  lost×1, won×10
  arc.water                              5    87   0.60  cleaner×6
contrarian
  arc.budget_round                      12     9   0.92  carried×11, defeated×2, passed×35, running×1
  arc.buyer                              2     1      1  bought×2
  arc.developer                          2     1      1  withdrawn×2
  arc.favour_debt                        9    22   0.89  running×1, settled×18
  arc.fiscal_hole                        2     1      1  administered×2, eased×2
  arc.institution                        6    11   0.17  restored×3, running×2, volunteers×1
  arc.missing_money                      3   100   0.67  buried×1, running×2
  arc.newcomers                          7     1   0.14  housed×7, running×2, soured×1, stretched×1
  arc.plant_closure                      9     1   0.56  reprieved×6, scare×7
  arc.rival                             11    19   0.91  lost×1, won×10
  arc.water                              5    89   0.60  muddied×5
housing
  arc.budget_round                      12     9   0.92  passed×48
  arc.buyer                              2     1      1  elsewhere×3, gone×1
  arc.developer                          2     1      1  public_homes×1, withdrawn×1
  arc.fiscal_hole                        2     1      1  administered×2, eased×2
  arc.institution                        4    11   0.25  closed×3, running×1
  arc.missing_money                      3   100   0.67  blamed×1, running×2
  arc.newcomers                          6     1   0.17  housed×6, running×1, soured×2
  arc.plant_closure                      7     1   0.71  reprieved×3, scare×9
  arc.rival                             11    19   0.91  lost×1, won×10
  arc.water                              5    88   0.60  exposed×4, muddied×1, running×1
business
  arc.budget_round                      12     9   0.92  passed×48
  arc.buyer                              2     1      1  elsewhere×3, gone×1
  arc.developer                          2     1      1  withdrawn×2
  arc.fiscal_hole                        2     1      1  administered×2, eased×1
  arc.institution                        5    31   0.40  closed×4, running×1
  arc.missing_money                      3   100   0.67  blamed×1, running×2
  arc.newcomers                          6     1   0.17  eased×1, housed×4, running×1, soured×2
  arc.plant_closure                      7     1   0.71  reprieved×3, scare×8
  arc.rival                             11    19   0.91  lost×3, won×8
  arc.water                              5    88   0.60  exposed×4, muddied×1, running×1
spendthrift
  arc.budget_round                      12     9   0.92  carried×23, defeated×2, late×1, passed×22
  arc.buyer                              2     1      1  elsewhere×3, gone×1
  arc.developer                          2     1      1  public_homes×1, withdrawn×1
  arc.fiscal_hole                        5     1   0.40  administered×3, running×4
  arc.institution                        7    31   0.29  closed×6, running×1
  arc.missing_money                      3   100   0.67  owned×1, running×2
  arc.newcomers                          9    22   0.33  housed×11, running×1, soured×2
  arc.plant_closure                      7     1   0.71  reprieved×3, scare×9
  arc.rival                             11    19   0.91  lost×1, won×10
  arc.water                              4    87   0.75  cleaner×4
careful
  arc.budget_round                      12     9   0.92  carried×11, defeated×1, late×1, passed×35, running×1
  arc.buyer                              2     1      1  elsewhere×3, gone×1
  arc.developer                          3     1   0.67  public_homes×1, withdrawn×2
  arc.fiscal_hole                        2     1      1  administered×2, eased×2
  arc.institution                        4    11   0.25  closed×3, running×1
  arc.missing_money                      3   100   0.67  blamed×1, running×2
  arc.newcomers                          6     1   0.17  eased×1, housed×3, running×2, soured×2
  arc.plant_closure                      7     1   0.71  answered×1, reprieved×2, scare×7
  arc.rival                             11    19   0.91  lost×7, won×4
  arc.water                              5    87   0.60  cleaner×6
  arc.zoning                             2    54   0.50  running×1, shelved×1
legislator
  arc.budget_round                      12     9   0.92  carried×18, defeated×1, late×1, passed×28, running×1
  arc.buyer                              2     1      1  elsewhere×3, gone×1
  arc.developer                          2     1      1  approved×1, withdrawn×1
  arc.favour_debt                       11    19   0.73  running×1, settled×22
  arc.fiscal_hole                        2     1      1  administered×2, eased×1
  arc.institution                        6   109   0.33  closed×4, running×2
  arc.missing_money                      3    50   0.33  blamed×1, running×2
  arc.newcomers                          7    23   0.29  eased×1, housed×8, soured×2
  arc.plant_closure                      6     1   0.83  closed×1, reprieved×2, scare×7
  arc.rival                             11    19   0.91  lost×1, won×10
  arc.water                              5    22   0.20  cleaner×6
```
