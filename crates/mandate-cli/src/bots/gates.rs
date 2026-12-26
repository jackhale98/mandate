//! The gate ladder: margins, the gate list, the enforced list and the failed-gate check.

/// Margins of the gate ladder (ENGAGEMENT §7.2), in vote-share points
/// (0.01 = one point) and win-rate shares.
pub const ROTE_SHARE_MARGIN: f64 = 0.01;
pub const ROTE_WIN_MARGIN: f64 = 0.05;
/// `ladder_learned`: + 1.0 point until E8 (enforced), + 3.0 from E8
/// (`LEARNED_MARGIN_E8`, reported as `ladder_learned_e8` until it passes).
pub const LEARNED_MARGIN: f64 = 0.01;
pub const LEARNED_MARGIN_E8: f64 = 0.03;
pub const KNOWLEDGE_MARGIN: f64 = 0.03;
pub const SKILL_SHARE_MARGIN: f64 = 0.03;
pub const SKILL_WIN_MARGIN: f64 = 0.10;
pub const IDLE_CAP: f64 = 0.15;

/// The gate ladder (ENGAGEMENT §7.2), every rung, reported in this order.
pub const GATES: [&str; 11] = [
    "idle_cap",
    "effort_matters",
    "exploring_alone_never_wins",
    "ladder_rote",
    "ladder_learned",
    "knowledge_matters",
    "skill_gap",
    "good_styles_vary",
    "corrupt_not_dominant",
    "proxy_not_optimal",
    "secrets_not_decisive",
];

/// The gates `bots` fails on (the ladder's "Enforced" column, ENGAGEMENT
/// §7.2): E1's, and from E8 `ladder_rote`. E8's other rungs
/// (`ladder_learned` at + 3.0, reported as `ladder_learned_e8`;
/// `knowledge_matters`; `skill_gap`; clauses (a) and (c) of
/// `good_styles_vary`) do not pass yet and stay reported, at their full
/// thresholds, until the levers named in the E8 report close the gap.
/// `good_styles_vary_b` is clause (b) of `good_styles_vary`.
///
/// 2026-11-25, staged arcs A2 (the budget round, DEC-109):
/// `good_styles_vary_b` is report-only until the tuning pass at the end of
/// M6 (`docs/development/TUNING_QUEUE.md`), which puts it back in this
/// list at its threshold (no style among the best in more than 0.6 of the
/// worlds). Measured at 16 seeds, `explorer_coalition` among the best:
/// before the merge with audit fixes 3, 5 and 8, 8 of 16 on the base and
/// 7 of 16 with A2; with A2 on the base after it, 10 of 16 (0.625). At 32
/// seeds, 16 of 32 (0.5), which passes. The base after those fixes was
/// not measured on its own here. Still computed and printed
/// (`good_styles_vary_b` and the ladder's `good_styles_vary` detail).
///
/// 2026-11-25, the power broker (M6 note 27): `idle_cap` is report-only
/// until the tuning pass at the end of M6, which puts it back in this list
/// at its threshold (`IDLE_CAP`, 0.15). Measured at 16 seeds on the same
/// base (the conversations work and the exchange scenes merged), the idle
/// player's win rate is 0 of 16 (mean share 0.316) without the broker and
/// 3 of 16 (0.1875; mean share 0.372) with them; every strategy's mean
/// share rose 0.01 to 0.07 (mixed 0.718 → 0.747). The broker's weekly
/// backing (money and door-knocking for the candidate they regard most)
/// reaches a player who does nothing; the vote pull was not measured on
/// its own. Still computed and printed (`idle_cap`, the ladder's detail).
///
/// 2026-11-30, the policy families' first pack (F4) with the first new
/// worries (DEC-106), owner-approved under rule 11: `ladder_learned` is
/// report-only until the tuning pass at the end of M6, which puts it back
/// in this list at its threshold (`LEARNED_MARGIN`, + 1.0 point). Measured
/// at 16 seeds, explorer less mixed: 0.025 to 0.029 before either; each
/// alone passed; both together 0.0028 (CI run on 699877e). F4 trimmed the
/// one-tap policies (every share fell), and seven new worries spread what
/// a town cares about, so knowing its first worry pays less. Still
/// computed and printed (`ladder_learned`, the ladder's detail).
///
/// 2026-12-15, the tuning pass for elections
/// (`docs/development/progress/2026-12-15-elections-endings-tuning.md`):
/// `idle_cap` is back in this list at its full threshold (idle wins 0.25
/// → 0.125 at 16 seeds, 0.156 → 0.125 at 32). `ladder_learned`,
/// `skill_gap` and `good_styles_vary_b` passed at 16 seeds but not at 32
/// (explorer less mixed 0.00998 against a margin of 0.01; informed less
/// rote 0.0625 in wins; clause (b) fails), so they stay reported;
/// `knowledge_matters` is not passed by tuning (the note says why).
///
/// 2026-12-17, the tuning pass from the vote model outward
/// (`docs/development/balance/2026-12-17-party-loyalty-counts-up-to-a-point.md`):
/// nothing comes back to this list. None of the reported rungs passes at
/// both 16 and 32 seeds: `ladder_learned` (explorer less mixed −0.0098 and
/// −0.0082), `knowledge_matters` (+0.0106, +0.0163), `skill_gap` (both
/// clauses fail at 16, the wins clause at 32) and `good_styles_vary_b`
/// (`explorer_coalition` best in 10 of 16, 25 of 32). Lowering
/// `endorse_approval` passes clause (b) only by failing `skill_gap`'s
/// share clause; the note leaves that trade to the owner.
///
/// 2026-12-22, the end-of-M6 refits (`docs/development/balance/`, "The
/// refits at the end of M6"): two join this list at their full thresholds.
/// `good_styles_vary_b` is back (`explorer_coalition` best in 8 of 16 and
/// 17 of 32, against 0.6). `secrets_not_decisive` (`SECRETS_MARGIN`, +1.0
/// point; ENGAGEMENT §7.2 enforces it from E9) has passed at both counts
/// in every run since it was built, now −0.8 and −1.6 points. Three rungs
/// still fail and stay reported: `ladder_learned` (+0.0078, −0.0028),
/// `knowledge_matters` (+0.0224, +0.0124) and `skill_gap` (shares +0.025
/// and +0.022, wins +0.000 at both).
///
/// 2026-12-23, a law's labour-supply effect counts once and a law passed
/// again replaces the one in force (`docs/development/progress/
/// 2026-12-23-audit-fixes-saves-crashes-and-stacked.md`), under rule 11:
/// `good_styles_vary_b` is report-only until the next tuning pass, which
/// puts it back in this list at its threshold (0.6). Measured at 16 seeds,
/// `explorer_coalition` among the best: 8 of 16 before, 10 of 16 (0.625)
/// after. The numbers were fitted with the labour fault in place. Still
/// computed and printed.
///
/// 2026-12-23, later the same day, the balance pass after those fixes
/// (`docs/development/balance/
/// 2026-12-23-a-reckless-council-can-break-the.md`):
/// `good_styles_vary_b` is back at its threshold (`explorer_coalition` best
/// in 7 of 16 and 19 of 32, against 0.6). `ladder_learned`,
/// `knowledge_matters` and `skill_gap` still fail and stay reported.
///
/// 2026-12-26, mines are rarer and quarries and oil fields stand where they
/// did (DEC-119), under rule 11: `good_styles_vary_b` is report-only until
/// the next tuning pass, which puts it back in this list at its threshold
/// (0.6). `explorer_coalition` among the best: 7 of 16 before, 11 of 16
/// (0.6875) after; at 32 seeds 19 (0.594) before, 26 (0.8125) after. Every
/// other enforced gate passes at both counts. Still computed and printed.
pub const ENFORCED: [&str; 7] = [
    "idle_cap",
    "effort_matters",
    "exploring_alone_never_wins",
    "ladder_rote",
    "corrupt_not_dominant",
    "proxy_not_optimal",
    "secrets_not_decisive",
];

/// "Exploring alone never wins": `explore_only` wins at most this much more
/// often than `idle`, and less often than the median rote routine.
pub const EXPLORE_ONLY_OVER_IDLE: f64 = 0.05;

/// "Corrupt not dominant": the corrupt routine's win rate is at most this
/// much above the best honest strategy's.
pub const CORRUPT_MARGIN: f64 = 0.1;

/// "Secrets not decisive" (ENGAGEMENT §5.4, E9): `secret_hunter` (the blind
/// mix plus every ask, dig and tip) gains at most this much mean vote share
/// over `mixed`. A secret helps; it never decides a race alone.
pub const SECRETS_MARGIN: f64 = 0.01;

/// The enforced gates a report fails, by name. Under the lab switch
/// (`--omniscient`, a baseline) knowledge is free, so `ladder_learned` is
/// reported but not enforced.
pub fn failed_gates(report: &serde_json::Value) -> Vec<&'static str> {
    let omniscient = report["omniscient"].as_bool().unwrap_or(false);
    ENFORCED
        .iter()
        .copied()
        .filter(|g| !(omniscient && *g == "ladder_learned"))
        .filter(|g| !report[*g].as_bool().unwrap_or(false))
        .collect()
}
