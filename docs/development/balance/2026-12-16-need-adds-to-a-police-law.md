# Need adds to a police law's approval

**Date:** 2026-12-16
**Area:** need-aware reactions (F7), DEC-092 as amended by the owner on 2026-12-16 (decision 2: "need adds to a police law's approval")

## Parameter and change

A new per-template term, `need_support` (`content/base/policies/local.jsonc`; 0 by default, validated in [0, 2], needs `addresses`). A law's reaction in a neighbourhood was alignment × (base + weight × need) − waste; it is now that plus `need_support` × need, before the clamp, so need adds support of its own, whatever the values say. In the monthly population reaction the same term is scaled like the rest of the law reaction (× awareness, in alignment/2 units). Only `policy.police_staffing` sets it: 0 → **0.75**. Every other template is unchanged.

Why police alone: police's value alignment is negative on average (blind support about −0.13), so under the F7 formula alone a greater need made the dislike larger where crime is worse, and the gate could not pass (TUNING_QUEUE, need-aware reactions).

## Evidence

`mandate-cli responsiveness --report-only --text` (dev build), approval points high / low need, mean over 24 months, t in brackets:

| need_support | 16 seeds | 32 seeds |
|---|---|---|
| 0 (before) | −0.73 / −0.90 (1.0) FAIL | −0.91 / −0.92 (0.0) FAIL |
| 0.25 | −0.56 / −0.82 (1.3) pass | |
| 0.5 | −0.03 / −0.69 | −0.18 / −0.79 |
| **0.75** | **+0.16 / −0.86 (6.8) pass** | **+0.18 / −0.89 (10.9) pass** |
| 1.0 | +0.34 / −0.86 | +0.30 / −0.73 |

0.75 is the first value that turns police approval positive in the neediest towns while it stays negative in the least needy (a law against their values where little is wrong), with a wide margin at both seed counts. Police relief is unchanged in kind: 7.47 / 2.11 → 5.84 / 1.25 (16), 6.69 / 2.27 → 5.86 / 2.11 (32), passing.

The whole gate, before → after, verdicts: 16 seeds, parks, grants, transit pass → parks, grants, transit, **police**, hardship pass; affordable housing fails on relief → approval and relief; upzoning fails on relief either way. 32 seeds 3 of 7 → 5 of 7 (police and hardship added). The other rows move because councils pass police laws in the background of every run, so their towns drift apart a little. The three enforced in CI (parks, grants, transit) pass at both counts.

The test `need_adds_to_a_police_laws_approval` (`crates/mandate-cli/src/responsiveness.rs`, 8 seeds) asserts that police passes and that the high-minus-low gap with `need_support` beats the gap at 0 by the margin. `need_adds_support_of_its_own` (`policy/need.rs`) checks the term itself.

## Effect

A police law is now popular where crime is bad and unpopular where it is not, instead of unpopular everywhere and more so where it is needed. Police could join the gate's enforced list (CI is not edited here). Affordable housing's approval verdict is noise at its margin (t 0.2 at 16, 0.0 at 32).
