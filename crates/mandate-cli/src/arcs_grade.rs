//! `mandate-cli arcs grade` (STAGED_ARCS §6.9): the arc scorer over
//! generated worlds.
//!
//! For each arc template and seed: find a world that raises it at the
//! player's home (the lab plants its cause where an `Intervention` can: a
//! disaster, a plant's closure; otherwise the world is given
//! `--wait-months` to raise it by its own calendar), fork the game the
//! turn it is raised, and let each stand-in (`mandate_sim::standin`:
//! passive, engaged, contrarian) play the fork on. A `Watch`
//! (`mandate_sim::arcs::score`) follows the run; the five terms and
//! coverage are computed from the traces.
//!
//! **The turn** (DEC-112). Where the template has an exchange scene, the
//! stand-ins play it through its commands (passive: absent; engaged:
//! cautious; contrarian: bold), and four more play each fork
//! ([`turn_players`]): the engaged one with an empty chair and playing
//! bold, the passive one that only turns up, the one that attends the
//! stops. The report's `turn` section gives each one's scenes (outcomes,
//! the result, the kinds of line), exits and paths, and how far apart the
//! styles' exits are.
//!
//! **Measuring, not judging.** Every figure is printed with the bar the
//! design intends for it (§6.9) as data beside it, and none fails the
//! command. The one enforced check is structural: coverage. From
//! [`COVERAGE_SEEDS`] seeds up, a stage or exit no stand-in visited fails
//! the command unless [`UNVISITED`] lists it with its reason.
//!
//! The same seeds give the same output: games are independent and
//! deterministic, and rows come back in seed order whatever the threads.

use crate::lab::runner::{self, Driver, Game, Intervention, Setup};
use mandate_content::arcs::ArcDef;
use mandate_content::{Condition, ContentBundle};
use mandate_sim::arcs::ArcCastEntry;
use mandate_sim::arcs::score::{
    self, Agency, Coverage, Escalation, Opening, Pacing, Trace, Vector, Visibility, Watch,
};
use mandate_sim::politics::Post;
use mandate_sim::standin::{Kind, Play, Seat, styled_key};
use mandate_sim::world::Jurisdiction;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(clap::Args, Clone, Debug)]
pub struct GradeArgs {
    /// Worlds per template (seeds 1..=N).
    #[arg(long, default_value_t = 16)]
    pub seeds: u64,
    /// One template (`arc.flood`); omitted: every template.
    #[arg(long)]
    pub arc: Option<String>,
    /// Months a world is given to raise the arc by itself.
    #[arg(long, default_value_t = 14)]
    pub wait_months: u32,
    /// Weeks a fork is played at most (the terms are measured at week 39;
    /// play goes on so that a run reaches its exit and coverage counts it:
    /// a stage may last two years).
    #[arg(long, default_value_t = 130)]
    pub max_weeks: u32,
    /// Also play the bots `idle`, `mixed` and `explorer` on every fork (a
    /// check on the stand-ins, §6.3; their rows are reported apart).
    #[arg(long)]
    pub bots: bool,
    /// Print a table instead of JSON.
    #[arg(long)]
    pub text: bool,
}

impl Default for GradeArgs {
    fn default() -> Self {
        GradeArgs {
            seeds: 16,
            arc: None,
            wait_months: 14,
            max_weeks: 130,
            bots: false,
            text: false,
        }
    }
}

/// The bars the design intends (§6.9), as data: reported beside the
/// figures, enforced by nothing. The tuning pass at the end of M6 decides
/// which become gates (`docs/development/TUNING_QUEUE.md`).
pub const EXITS_DIFFER_MIN: f64 = 0.6;
pub const MEDIAN_AGENCY_MIN: f64 = 0.4;
pub const ENGAGED_EXIT_SHARE_MAX: f64 = 0.7;
/// The floors a candidate opening is dropped under (§6.5).
pub const AGENCY_FLOOR: f64 = 0.3;
pub const VISIBILITY_FLOOR: f64 = 0.4;

/// Coverage is a claim about many worlds: it is enforced from this many
/// seeds up, and only printed under it.
pub const COVERAGE_SEEDS: u64 = 16;

/// Stages and exits no stand-in visits yet, each with its reason (what the
/// engine, the content or the worlds need before one can), as measured on
/// 16 seeds (`arcs grade --seeds 16`, last on 2026-12-02 after arc reach):
/// listed, so that coverage can be enforced for everything else. `(arc,
/// stage, reason)`; a stage of `*` is every stage of the template. An entry
/// a stand-in has since visited is reported by the grader
/// (`coverage.listed_but_visited`), so that the list can be kept true.
pub const UNVISITED: &[(&str, &str, &str)] = &[
    (
        "arc.budget_round",
        "late",
        "needs the deal turn and heat of 0.6 on the day of the vote; on 2026-12-02 the deal turn came in 2 of 16 worlds (seeds 9 and 10) and the heat peaked at 0.53 (the contrarian's `whip` adds 0.15 and still falls short). The content's numbers: the tuning pass, or A6",
    ),
    (
        "arc.rival",
        "cooled",
        "needs a campaign that ends with the player's race undecided (a race called off, a rival who withdrew): no generated world had one, and no command of a player's makes one",
    ),
    (
        "arc.favour_debt",
        "deferred",
        "a stand-in limit more than a content one: deferred needs a player who asks the creditor to wait and then pays in no other coin before the call's clock runs out. The engaged and contrarian stand-ins take every lever: where the creditor would wait because they think well of the player (opinion 20), the stand-in has also accepted the creditor's own ask for a word in public (offered from opinion 0), and keeping it repays the debt, which wins over deferred. The creditor's other reasons to wait (trust 0.6, a kept promise remembered) with an opinion under 0, gave it in no world of 16. On 2026-12-02 the call came in 8 worlds of 16: the passive player's 8 (burned 7, repaid 1), the engaged stand-in's 2 (seed 13 burned, seed 16 repaid); elsewhere it repaid in the reminder or the debt settled",
    ),
    (
        "arc.fiscal_hole",
        "hole",
        "reached by the world: the town's books must fall from borrowing to the fiscal hole while the run lasts. On 2026-12-02 two worlds of 16 borrow at home (seeds 2 and 3), and in both the town stopped borrowing (eased) whatever the player did; the lab plants no fall in a town's finances",
    ),
    (
        "arc.fiscal_hole",
        "recovered",
        "comes only after the hole (see `hole`): no world of 16 fell that far on 2026-12-02",
    ),
    (
        "arc.fiscal_hole",
        "administered",
        "comes only after the hole, or a fall straight to administration: no world of 16 fell that far on 2026-12-02",
    ),
    (
        "arc.fiscal_hole",
        "endured",
        "comes only after two years in the hole: no world of 16 fell that far on 2026-12-02",
    ),
    (
        "arc.institution",
        "rota",
        "reached where the cut stands at the vote and the regulars offered to run the hall (or it was handed to them). On 2026-12-02 two worlds of 16 raise it at home (they were 2 on 2026-12-01 too): in seed 2 the books recovered to `rates_up` before the vote (spared) and in seed 3 the room went along with the line (restored); the passive player lets it close",
    ),
    (
        "arc.institution",
        "volunteers",
        "comes only after the rota (see `rota`)",
    ),
    (
        "arc.zoning",
        "upzoned",
        "reached where the body passes the upzoning bill while the fight lasts (tests/arcs_zoning.rs reaches it, seed 22). Raised at home in 4 worlds of 16 since arc reach (2026-12-02: housing the strongest worry of a neighbourhood, not of the whole town; seeds 2, 9, 11, 16), and in none did an upzoning bill pass before the fight ended: the engaged stand-in's exits were kept 3, voted_down 1",
    ),
    (
        "arc.zoning",
        "public_homes",
        "reached by the world or a bill: an affordable-housing law comes into force while the fight lasts; in none of the 4 worlds of 16 that raise it at home on 2026-12-02 (arc reach)",
    ),
    (
        "arc.developer",
        "public_homes",
        "reached by the world, not a player: an affordable-housing law comes into force while the application is open (2026-12-01, arcs batch 1; still so on 2026-12-02, in the 2 worlds of 16 that raise it)",
    ),
    (
        "arc.developer",
        "committee",
        "the developer is an opportunity since 2026-12-10 (DEC-109 power 3): it waits for a home with no story for `director.quiet_arc_turns` turns. Its `raise` held at home within 14 months in 5 worlds of 16 (seeds 2, 4, 8, 9, 14), as before, and it arrived in one (seed 4, where an affordable-housing law came into force while the application was open: public_homes); the other four homes had no quiet stretch while homes stayed short. As a matter (to 2026-12-09) the stand-ins visited every stage and exit; tests/arcs_batch1.rs plays them in a world with the developer alone. How often an opportunity arrives is the tuning pass's (progress/2026-12-10-opportunity-arcs.md)",
    ),
    (
        "arc.developer",
        "vote",
        "comes only after the application (see `committee`): the developer arrived in one world of 16 on 2026-12-10, an opportunity",
    ),
    (
        "arc.developer",
        "approved",
        "comes only after the application (see `committee`): the developer arrived in one world of 16 on 2026-12-10, an opportunity",
    ),
    (
        "arc.developer",
        "turned_down",
        "comes only after the application (see `committee`): the developer arrived in one world of 16 on 2026-12-10, an opportunity",
    ),
    (
        "arc.developer",
        "withdrawn",
        "comes only after the application (see `committee`): the developer arrived in one world of 16 on 2026-12-10, an opportunity",
    ),
    (
        "arc.team",
        "folded",
        "the team is an opportunity since 2026-12-10 (DEC-109 power 3): it waits for a home with no story for `director.quiet_arc_turns` turns, and arrived within 14 months in 2 worlds of 16 (seeds 3 and 11; its `raise` held in seed 10 too, whose home was never quiet while it did). Both clubs drew enough to be courted: the passive player's moved. Folded came in seed 10 as a matter (to 2026-12-09)",
    ),
    (
        "arc.newcomers",
        "eased",
        "reached by the world, not a player: vacancy recovers to 4.5% while the wait lasts (2026-12-01, arcs batch 1; still so on 2026-12-02, in the 6 worlds of 16 that raise it)",
    ),
    (
        "arc.team",
        "lodgers",
        "reached where a player backs a ground the room will not vote for, or offers the school's field. On 2026-12-02 two worlds of 16 raise it at home (seeds 3 and 11; 5 on 2026-12-01, before housing by neighbourhood and the election fixes moved the worlds), and in both the room went along with the ground (home)",
    ),
    (
        "arc.buyer",
        "elsewhere",
        "reached by the world: another town of the region must have a works waiting for a firm. On 2026-12-01 the grader's one world that raised the buyer at home (seed 10) had none in its region; on 2026-12-02 no world of 16 raises it at home. In openings framed where one does (seed 3, town 16) the passive player reaches it (tests/arcs_batch2.rs)",
    ),
    (
        "arc.party_row",
        "charged",
        "reached by the world: a case must charge the accused while the row lasts (tests/arcs_batch5.rs reaches it with a charged case). On 2026-12-07 the lab's planted secret (a donor deal) came out in the 12 worlds of 16 that raise the row at home, and in none did a case charge its subject before the branch met",
    ),
    (
        "arc.party_row",
        "quiet",
        "needs a cautious accused (boldness 0.4 or under) the player has warned, which needs the reporter asked first, in a stage the player hears of only by listening. On 2026-12-07 the engaged stand-in warned the accused in every world that raised the row, and none went quietly: the lab plants the secret on an ambitious colleague, seldom a cautious one (tests/arcs_batch5.rs reaches it with a cautious accused)",
    ),
    (
        "arc.rents",
        "eased",
        "reached by the world: the rent burden must fall to 0.19 before the clock runs out. On 2026-12-08 (small notes 7, the first grading) the lab's planted squeeze set the burden to 0.28 in all 16 worlds and it never fell that far in the run",
    ),
];

/// The listed reason a stage or exit of a template goes unvisited.
pub fn unvisited_reason(arc: &str, stage: &str) -> Option<&'static str> {
    UNVISITED
        .iter()
        .find(|x| x.0 == arc && (x.1 == stage || x.1 == "*"))
        .map(|x| x.2)
}

/// How hard the lab's planted causes are (the lab's numbers, not the
/// game's): a disaster's severity, and the share of the town's largest
/// industrial sector a planted closure takes, by seed, so that the worlds
/// graded hold a small closure, a middling one and a grave one.
pub const PLANT_SEVERITY: f64 = 0.9;
pub const PLANT_SHARES: [f64; 3] = [0.15, 0.3, 0.5];
/// A planted fall in demand for a plant's industry (DEC-110), by seed: a
/// mild one (short time, and hours back when it passes), a middling one (a
/// notice a rescue can lift) and a grave one (a notice nothing short of the
/// market lifts); and how long it lasts, so a notice falls inside it.
pub const PLANT_FACTORS: [f64; 3] = [0.85, 0.72, 0.6];
pub const PLANT_SHOCK_MONTHS: u16 = 30;
/// A planted close race (the recount's), by seed: the winner's lead as a
/// share of the votes cast. Inside the count's error, where a recount can
/// turn it over; at its edge; and past the count's largest error, where it
/// cannot (base pack: `politics.count.error_max` 0.004).
pub const PLANT_GAPS: [f64; 3] = [0.0005, 0.0015, 0.005];
/// The strikes the lab plants, by seed, for a template whose `disaster`
/// leaves some kinds to other arcs (`except`): those that damage homes.
pub const PLANT_HAZARDS: [&str; 4] = ["storm", "wildfire", "earthquake", "flood"];
/// A planted housing squeeze (small notes 7): the rent burden the town's
/// rents are lifted to, between the squeeze's line (base pack: begins at
/// 0.22) and its severe mark (0.35).
pub const PLANT_BURDEN: f64 = 0.28;

/// The lab's intervention that plants a template's cause in a town, if
/// its `raise` reads one the lab can plant, or its cast needs a debt of
/// the player's (a favour owed: the act of a player's that leaves one).
pub fn plant(def: &ArcDef, town: u32, seed: u64) -> Option<Intervention> {
    if def
        .roles
        .iter()
        .any(|r| !r.optional && matches!(r.cast, mandate_content::arcs::ArcCast::Creditor))
    {
        return Some(Intervention::Favour { town });
    }
    // A housing squeeze under a housing law (the rents): the lab enacts
    // the raise's first law and lifts the rents past the squeeze's line.
    let squeeze = def.raise.iter().any(
        |c| matches!(c, Condition::Crisis { kind: Some(k), .. } if k == "crisis.housing_squeeze"),
    );
    let law = def.raise.iter().find_map(|c| match c {
        Condition::LawInForce {
            templates,
            absent: false,
        } => templates.first().cloned(),
        _ => None,
    });
    if squeeze && let Some(law) = law {
        return Some(Intervention::HousingSqueeze {
            town,
            law: Some(law),
            burden: PLANT_BURDEN,
        });
    }
    def.raise.iter().find_map(|c| match c {
        // A plant's review (short time, a notice); never for a works at
        // work (the strike's), which a fall in demand would not raise.
        Condition::Plant {
            slot: None, status, ..
        } if status.is_empty()
            || status.iter().any(|s| {
                matches!(
                    s,
                    mandate_content::condition::PlantState::ShortTime
                        | mandate_content::condition::PlantState::Threatened
                )
            }) =>
        {
            Some(Intervention::PlantShock {
                town,
                factor: PLANT_FACTORS[(seed % PLANT_FACTORS.len() as u64) as usize],
                months: PLANT_SHOCK_MONTHS,
            })
        }
        // Money missing from the accounts: the lab plants a case (the
        // draw decides whether it was taken).
        Condition::Case { .. } => Some(Intervention::Shortfall { town, theft: None }),
        // A race inside the recount margin: the lab decides the town's
        // latest one again, by a lead of the seed's gap.
        Condition::Recount { .. } => Some(Intervention::CloseRace {
            town,
            gap: PLANT_GAPS[(seed % PLANT_GAPS.len() as u64) as usize],
        }),
        // A colleague's secret fated to come out: the lab plants one.
        Condition::PartySecret { .. } => Some(Intervention::PartySecret { town }),
        Condition::Disaster { hazard, except, .. } => Some(Intervention::Disaster {
            town,
            hazard: hazard
                .map(|h| format!("{h:?}").to_lowercase())
                .or_else(|| {
                    // A strike another arc does not tell, by seed.
                    let left: Vec<&str> = PLANT_HAZARDS
                        .iter()
                        .copied()
                        .filter(|k| !except.iter().any(|x| format!("{x:?}").to_lowercase() == *k))
                        .collect();
                    (!except.is_empty() && !left.is_empty())
                        .then(|| left[(seed % left.len() as u64) as usize].to_string())
                })
                .unwrap_or_else(|| "flood".into()),
            severity: PLANT_SEVERITY,
        }),
        // A drought: the lab plants one on the town.
        Condition::Drought { .. } => Some(Intervention::Disaster {
            town,
            hazard: "drought".into(),
            severity: PLANT_SEVERITY,
        }),
        // A spell of heat: the lab plants one, forecast at once.
        Condition::Heatwave { .. } => Some(Intervention::Disaster {
            town,
            hazard: "heatwave".into(),
            severity: PLANT_SEVERITY,
        }),
        Condition::Crisis { kind: Some(k), .. } if k == "crisis.plant_closure" => {
            Some(Intervention::PlantClosure {
                town,
                sector: None,
                share: PLANT_SHARES[(seed % PLANT_SHARES.len() as u64) as usize],
            })
        }
        _ => None,
    })
}

/// A world with the template's run just raised: the game to fork.
pub struct Raised {
    /// `raised` (the world's own doing) or `planted` (the lab's).
    pub cause: &'static str,
    pub game: Game,
    pub at: Jurisdiction,
    pub post: Option<Post>,
    pub cast: Vec<ArcCastEntry>,
    pub opening: Opening,
    /// Turns from the start of play to the raise.
    pub waited: u32,
}

/// A world that did not raise the template in time.
#[derive(Clone, Debug)]
pub struct Missed {
    pub seed: u64,
    pub planted: bool,
    /// `never_raised` (its `raise` never held), `cast_fails` (it held and
    /// no cast could be bound), `held_back` (it held with a cast: the cap
    /// on runs, a cooldown, `given`, or an engine feature it waits for),
    /// or an error.
    pub reason: String,
}

/// Find a world's raise of a template at the player's home, under idle
/// play.
pub fn find(
    content: &Arc<ContentBundle>,
    def: &ArcDef,
    seed: u64,
    wait_months: u32,
) -> Result<Raised, Missed> {
    let miss = |planted: bool, reason: String| Missed {
        seed,
        planted,
        reason,
    };
    let mut g =
        Game::new(content, &Setup::small(seed, None), Driver::Idle).map_err(|e| miss(false, e))?;
    let at = Jurisdiction::town(mandate_sim::world::MunicipalityId(g.home()));
    let planted = match plant(def, g.home(), seed) {
        Some(iv) => {
            g.intervene(&iv).map_err(|e| miss(true, e))?;
            true
        }
        None => false,
    };
    let until = runner::month_start(g.start, wait_months);
    let (mut held, mut castable) = (false, false);
    let mut waited = 0;
    loop {
        let st = g.e.state();
        let cast = st
            .arcs
            .at(at)
            .find(|r| r.template == def.id)
            .map(|r| r.cast.clone());
        if let Some(cast) = cast {
            let post = Seat::of_player(st, content).and_then(|s| s.post);
            let opening = score::opening(st, content, def, at, post);
            return Ok(Raised {
                cause: if planted { "planted" } else { "raised" },
                at,
                post,
                cast,
                opening,
                waited,
                game: g,
            });
        }
        let p = score::probe(st, content, def, at);
        held |= p.raise;
        castable |= p.cast;
        if st.calendar.date >= until || !g.step_turn() {
            break;
        }
        waited += 1;
    }
    Err(miss(
        planted,
        match (held, castable) {
            (false, _) => "never_raised",
            (true, false) => "cast_fails",
            (true, true) => "held_back",
        }
        .into(),
    ))
}

/// One player's play of a fork.
#[derive(Clone, Debug)]
pub struct Played {
    pub who: String,
    pub trace: Trace,
    /// The world at the horizon (week 39), and the turns played to it.
    pub vector: Vector,
    pub horizon_turns: u32,
    pub state_hash: String,
}

/// Play a fork of a raised world with a driver, watching the run.
pub fn play(
    w: &Raised,
    content: &Arc<ContentBundle>,
    template: &str,
    driver: Driver,
    max_weeks: u32,
) -> Result<Played, String> {
    let mut g = w.game.fork()?;
    let who = match &driver {
        Driver::StandIn { kind } => kind.clone(),
        d => format!("bot:{}", d.name()),
    };
    g.set_driver(driver)?;
    if let Some(c) = g.career.as_mut() {
        // The stand-in plays for the seat as the run was raised.
        c.seat = Some(Seat {
            at: w.at,
            post: w.post,
        });
    }
    let start = g.e.state().calendar.date;
    let turn0 = g.e.state().calendar.turn;
    let horizon = score::HORIZON_WEEKS * 7;
    let limit = max_weeks.max(score::HORIZON_WEEKS) * 7;
    let mut watch = Watch::new(g.e.state(), template, w.at);
    watch.observe(g.e.state(), content);
    let mut at_horizon: Option<(Vector, u32)> = None;
    loop {
        let st = g.e.state();
        let days = start.days_until(st.calendar.date);
        if at_horizon.is_none() && days >= horizon {
            at_horizon = Some((
                score::vector(st, content, w.at, &w.cast, w.post),
                st.calendar.turn - turn0,
            ));
        }
        if (watch.ended() && at_horizon.is_some()) || days >= limit || !g.step_turn() {
            break;
        }
        watch.observe(g.e.state(), content);
    }
    let st = g.e.state();
    let (vector, horizon_turns) = at_horizon.unwrap_or_else(|| {
        (
            score::vector(st, content, w.at, &w.cast, w.post),
            st.calendar.turn - turn0,
        )
    });
    Ok(Played {
        who,
        trace: watch.trace,
        vector,
        horizon_turns,
        state_hash: g.e.state_hash(),
    })
}

/// One player's runs of a template: E, V and P of each, the traces, and
/// what it alone covered.
type PerPlayer = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<Trace>, Coverage);

/// One world graded.
pub struct WorldGrade {
    pub seed: u64,
    pub cause: &'static str,
    pub waited: u32,
    pub opening: Opening,
    /// Passive, engaged, contrarian, in that order; for an arc with a
    /// scene, [`turn_players`]; then the bots, if asked for.
    pub plays: Vec<Played>,
}

impl WorldGrade {
    pub fn of(&self, kind: Kind) -> Option<&Played> {
        self.by(kind.key())
    }

    /// A play by the player's name (`engaged`, `engaged/bold`).
    pub fn by(&self, who: &str) -> Option<&Played> {
        self.plays.iter().find(|p| p.who == who)
    }
}

/// The bots that check the stand-ins (§6.3).
pub const CHECK_BOTS: [&str; 3] = ["idle", "mixed", "explorer"];

/// The other ways an arc with a scene (DEC-112) is played, each beside the
/// three of [`Kind::ARC`] (whose own styles are: passive absent, engaged
/// cautious, contrarian bold): the engaged stand-in that leaves the chair
/// empty (what the turn alone is worth), the engaged one playing bold, the
/// passive one that only turns up for the turn (cautious, unprepared), and
/// the one that attends the stops (what preparation is worth, §8.2).
pub fn turn_players() -> Vec<(Kind, Play)> {
    vec![
        (Kind::Engaged, Play::Absent),
        (Kind::Engaged, Play::Bold),
        (Kind::Passive, Play::Cautious),
        (Kind::Attends, Play::Cautious),
    ]
}

/// The design's bars for a scene, reported beside their figures
/// (EXCHANGE_SCENES §9.1, §9.4, §12): no outcome in over this share of
/// the engaged runs' scenes; no kind of line the engaged pick in over this
/// share of rounds.
pub const SCENE_OUTCOME_SHARE_MAX: f64 = 0.7;
pub const SCENE_KIND_SHARE_MAX: f64 = 0.6;

/// What the scenes of a set of runs came to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScenesSeen {
    pub runs: u32,
    /// Runs in which a scene ended (played, or the chair stayed empty).
    pub held: u32,
    /// Scenes ended, by outcome.
    pub outcomes: BTreeMap<String, u32>,
    /// Lines said, by kind (rounds nobody answered left out).
    pub kinds: BTreeMap<String, u32>,
    pub mean_result_pm: Option<f64>,
}

impl ScenesSeen {
    pub fn of(traces: &[&Trace]) -> Self {
        let mut s = ScenesSeen {
            runs: traces.len() as u32,
            ..Default::default()
        };
        let mut results = Vec::new();
        for t in traces {
            let mut held = false;
            for sc in &t.scenes {
                for k in sc.kinds() {
                    *s.kinds.entry(k.to_string()).or_default() += 1;
                }
                if let Some(o) = &sc.outcome {
                    held = true;
                    *s.outcomes.entry(o.clone()).or_default() += 1;
                    results.push(f64::from(sc.result_pm));
                }
            }
            s.held += u32::from(held);
        }
        s.mean_result_pm =
            (!results.is_empty()).then(|| results.iter().sum::<f64>() / results.len() as f64);
        s
    }

    fn share(m: &BTreeMap<String, u32>) -> BTreeMap<String, f64> {
        let n: u32 = m.values().sum();
        m.iter()
            .map(|(k, v)| (k.clone(), f64::from(*v) / f64::from(n.max(1))))
            .collect()
    }

    pub fn outcome_shares(&self) -> BTreeMap<String, f64> {
        Self::share(&self.outcomes)
    }

    pub fn kind_shares(&self) -> BTreeMap<String, f64> {
        Self::share(&self.kinds)
    }

    /// The largest share and whose it is.
    pub fn top(m: &BTreeMap<String, f64>) -> Option<(String, f64)> {
        m.iter()
            .fold(None::<(&String, f64)>, |b, (k, v)| match b {
                Some(b) if b.1 >= *v => Some(b),
                _ => Some((k, *v)),
            })
            .map(|(k, v)| (k.clone(), v))
    }

    fn json(&self) -> Value {
        json!({
            "runs": self.runs,
            "held": self.held,
            "outcome_shares": Self::share(&self.outcomes).into_iter().map(|(k, v)| (k, json!(r3(v)))).collect::<serde_json::Map<_, _>>(),
            "won_share": r3(self.outcome_shares().get("won").copied().unwrap_or(0.0)),
            "kind_shares": Self::share(&self.kinds).into_iter().map(|(k, v)| (k, json!(r3(v)))).collect::<serde_json::Map<_, _>>(),
            "lines_said": self.kinds.values().sum::<u32>(),
            "mean_result_pm": self.mean_result_pm.map(r3),
        })
    }
}

/// What the grader measured of an arc's turn, for the doctor's lints
/// (EXCHANGE_SCENES §9.4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TurnGrade {
    /// The scene beats of the template (`<stage>.<beat>`).
    pub beats: Vec<String>,
    /// Each stand-in's scenes, by its name (`engaged`, `engaged/bold`).
    pub by_player: BTreeMap<String, ScenesSeen>,
}

impl TurnGrade {
    /// Outcomes no stand-in reached, of the four a scene can end in.
    pub fn unvisited(&self) -> Vec<&'static str> {
        mandate_content::exchange::Outcome::ALL
            .iter()
            .map(|o| o.key())
            .filter(|o| {
                !self
                    .by_player
                    .values()
                    .any(|s| s.outcomes.get(*o).is_some_and(|n| *n > 0))
            })
            .collect()
    }

    pub fn engaged(&self) -> Option<&ScenesSeen> {
        self.by_player.get(Kind::Engaged.key())
    }

    pub fn attends(&self) -> Option<&ScenesSeen> {
        self.by_player.get(Kind::Attends.key())
    }

    /// The engaged runs' most common outcome and its share.
    pub fn lopsided(&self) -> Option<(String, f64)> {
        ScenesSeen::top(&self.engaged()?.outcome_shares())
    }

    /// The engaged runs' most picked kind of line and its share.
    pub fn dominant(&self) -> Option<(String, f64)> {
        ScenesSeen::top(&self.engaged()?.kind_shares())
    }

    /// Scenes the engaged stand-in left to an empty chair, of those it
    /// met. It begins every scene offered to it, so each was never on
    /// offer at the start of one of its turns (a stage's clock that ran
    /// out between two turns, or another arc's scene held that chapter).
    pub fn engaged_absent(&self) -> Option<(u32, u32)> {
        let e = self.engaged()?;
        let n: u32 = e.outcomes.values().sum();
        Some((e.outcomes.get("absent").copied().unwrap_or(0), n))
    }

    /// The engaged mean result less the attending one's: what preparation
    /// was worth in the room.
    pub fn prep_worth(&self) -> Option<f64> {
        Some(self.engaged()?.mean_result_pm? - self.attends()?.mean_result_pm?)
    }
}

/// Grade one template in one world.
pub fn grade_world(
    content: &Arc<ContentBundle>,
    def: &ArcDef,
    seed: u64,
    args: &GradeArgs,
) -> Result<WorldGrade, Missed> {
    let w = find(content, def, seed, args.wait_months)?;
    let mut drivers: Vec<Driver> = Kind::ARC.iter().map(|k| Driver::standin(*k)).collect();
    if mandate_sim::arcs::exchange::has_scene(def) {
        drivers.extend(
            turn_players()
                .into_iter()
                .map(|(k, p)| Driver::styled(k, p)),
        );
    }
    if args.bots {
        drivers.extend(CHECK_BOTS.iter().map(|b| Driver::parse(b)));
    }
    let mut plays = Vec::new();
    for d in drivers {
        plays.push(
            play(&w, content, &def.id, d, args.max_weeks).map_err(|e| Missed {
                seed,
                planted: w.cause == "planted",
                reason: e,
            })?,
        );
    }
    Ok(WorldGrade {
        seed,
        cause: w.cause,
        waited: w.waited,
        opening: w.opening,
        plays,
    })
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    Some(if n.is_multiple_of(2) {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    } else {
        v[n / 2]
    })
}

fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn spread(v: Vec<f64>) -> Value {
    let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    match median(v) {
        Some(m) => json!({ "median": r3(m), "min": r3(lo), "max": r3(hi) }),
        None => Value::Null,
    }
}

/// A report-only bar beside its figure.
fn bar(name: &str, target: &str, measured: Option<f64>, pass: Option<bool>) -> Value {
    json!({ "gate": name, "target": target, "measured": measured.map(r3), "pass": pass, "enforced": false })
}

/// A template's grade: what the worlds measured, as JSON.
pub struct ArcGrade {
    pub arc: String,
    /// The turn's scenes, for a template that has one.
    pub turn: Option<TurnGrade>,
    pub report: Value,
    pub coverage: Coverage,
    /// Unvisited stages and exits with no listed reason.
    pub unexplained: Vec<String>,
    pub missed: Vec<Missed>,
    pub found: usize,
    /// The engaged run's median turns to the turn, and the turns in a
    /// chapter (the doctor's `arc-too-long`).
    pub engaged_turns_to_turn: Option<f64>,
    pub chapter_turns: f64,
}

/// Grade one template over seeds 1..=N.
pub fn grade(content: &Arc<ContentBundle>, def: &ArcDef, args: &GradeArgs) -> ArcGrade {
    let seeds: Vec<u64> = (1..=args.seeds).collect();
    let results = runner::par_map(&seeds, runner::threads(), |s| {
        grade_world(content, def, *s, args)
    });
    let mut worlds: Vec<WorldGrade> = Vec::new();
    let mut missed: Vec<Missed> = Vec::new();
    for r in results {
        match r {
            Ok(w) => worlds.push(w),
            Err(m) => missed.push(m),
        }
    }
    let mut coverage = Coverage::new(def);
    let mut bot_coverage = Coverage::new(def);
    let mut rows = Vec::new();
    let mut recent: Vec<Opening> = Vec::new();
    let (mut agency, mut variety, mut evp) = (Vec::new(), Vec::new(), Vec::new());
    let (mut differ, mut differ_contra, mut compared) = (0u32, 0u32, 0u32);
    let (mut under_agency, mut under_visibility, mut no_first_beat) = (0u32, 0u32, 0u32);
    // Per player: E, V, P on its own trace, its exits, its own coverage.
    let mut per: BTreeMap<String, PerPlayer> = BTreeMap::new();
    for w in &worlds {
        for p in &w.plays {
            let is_bot = p.who.starts_with("bot:");
            if is_bot {
                bot_coverage.add(&p.who, &p.trace);
            } else {
                coverage.add(&p.who, &p.trace);
            }
            let e = per.entry(p.who.clone()).or_insert_with(|| {
                (
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    Coverage::new(def),
                )
            });
            e.0.push(Escalation::of(&p.trace).value());
            e.1.push(Visibility::of(&p.trace).value());
            e.2.push(Pacing::of(&p.trace, p.horizon_turns).value());
            e.3.push(p.trace.clone());
            e.4.add(&p.who, &p.trace);
        }
        let n = score::variety(&w.opening, &recent);
        recent.push(w.opening.clone());
        variety.push(n);
        let (Some(pa), Some(en), Some(co)) = (
            w.of(Kind::Passive),
            w.of(Kind::Engaged),
            w.of(Kind::Contrarian),
        ) else {
            continue;
        };
        let a = Agency::of(
            &pa.trace,
            &en.trace,
            &co.trace,
            score::distance(&pa.vector, &en.vector),
        );
        let e = Escalation::of(&pa.trace);
        let v = Visibility::of(&pa.trace);
        let p = Pacing::of(&en.trace, en.horizon_turns);
        // The first pass has only the passive run to order by (§6.4).
        let first_pass = score::evp(&e, &v, &Pacing::of(&pa.trace, pa.horizon_turns));
        compared += 1;
        differ += u32::from(a.passive_engaged_differ);
        differ_contra += u32::from(a.contrarian_engaged_differ);
        under_agency += u32::from(a.value() < AGENCY_FLOOR);
        under_visibility += u32::from(v.value() < VISIBILITY_FLOOR);
        no_first_beat += u32::from(!p.beat_on_turn_1);
        agency.push(a.value());
        evp.push(first_pass);
        let path =
            |t: &Trace| -> Vec<String> { t.entries.iter().map(|e| e.stage.clone()).collect() };
        rows.push(json!({
            "seed": w.seed, "cause": w.cause, "turns_to_raise": w.waited,
            "opening": { "matter": w.opening.matter, "post": w.opening.post, "town_class": w.opening.town_class },
            "agency": { "value": r3(a.value()), "passive_engaged_exits_differ": a.passive_engaged_differ,
                "contrarian_engaged_exits_differ": a.contrarian_engaged_differ, "distance": r3(a.distance) },
            "escalation": { "value": r3(e.value()), "stages": e.stages, "peak_heat": r3(f64::from(e.peak_heat)), "turned": e.turned },
            "visibility": { "value": r3(v.value()), "entries": v.entries, "seen": v.seen },
            "pacing": { "value": r3(p.value()), "beat_on_turn_1": p.beat_on_turn_1, "turns_to_turn": p.turned,
                "longest_gap": p.longest_gap, "turns_to_exit": p.exit, "horizon_turns": p.horizon },
            "variety": r3(n),
            "evp_first_pass": r3(first_pass),
            "paths": w.plays.iter().map(|p| (p.who.clone(), json!(path(&p.trace)))).collect::<serde_json::Map<_, _>>(),
            "beats_taken": w.plays.iter().map(|p| (p.who.clone(), json!(p.trace.taken.len()))).collect::<serde_json::Map<_, _>>(),
            "scenes": w.plays.iter().filter(|p| !p.trace.scenes.is_empty()).map(|p| (p.who.clone(), json!(p.trace.scenes.iter().map(|s| json!({
                "beat": s.beat, "turn": s.turn, "outcome": s.outcome, "result_pm": s.result_pm,
                "lines": s.lines.iter().map(|(l, stood)| json!([l, stood])).collect::<Vec<_>>(),
            })).collect::<Vec<_>>()))).collect::<serde_json::Map<_, _>>(),
            "state_hashes": w.plays.iter().map(|p| (p.who.clone(), json!(p.state_hash))).collect::<serde_json::Map<_, _>>(),
        }));
    }
    let by_player: serde_json::Map<String, Value> = per
        .iter()
        .map(|(who, (e, v, p, traces, cov))| {
            let refs: Vec<&Trace> = traces.iter().collect();
            let reached = refs.iter().filter(|t| t.exit.is_some()).count();
            (
                who.clone(),
                json!({
                    "runs": traces.len(),
                    "escalation": spread(e.clone()),
                    "visibility": spread(v.clone()),
                    "pacing": spread(p.clone()),
                    "coverage_share": r3(cov.share()),
                    "reached_an_exit": reached,
                    "exit_shares": score::exit_shares(&refs).into_iter().map(|(k, x)| (k, json!(r3(x)))).collect::<serde_json::Map<_, _>>(),
                    "median_beats_taken": median(traces.iter().map(|t| t.taken.len() as f64).collect()),
                }),
            )
        })
        .collect();
    let engaged: Vec<&Trace> = per
        .get(Kind::Engaged.key())
        .map(|x| x.3.iter().collect())
        .unwrap_or_default();
    let engaged_exit_max = score::exit_shares(&engaged)
        .values()
        .copied()
        .fold(None::<f64>, |m, x| Some(m.map_or(x, |m| m.max(x))));
    let engaged_turns_to_turn = median(
        engaged
            .iter()
            .filter_map(|t| t.turned.map(f64::from))
            .collect(),
    );
    // A chapter is a budget year of governing turns.
    let chapter_turns = 365.0 / f64::from(content.tuning.turn_days.governing_local.max(1));
    let differ_share = (compared > 0).then(|| f64::from(differ) / f64::from(compared));
    let median_agency = median(agency.clone());
    let who_map =
        |list: &[(String, std::collections::BTreeSet<String>)]| -> serde_json::Map<String, Value> {
            list.iter().map(|(k, v)| (k.clone(), json!(v))).collect()
        };
    let reason = |stage: &str| unvisited_reason(&def.id, stage);
    let unvisited: Vec<Value> = coverage
        .unvisited_stages()
        .into_iter()
        .map(|s| (s, "stage"))
        .chain(coverage.unvisited_exits().into_iter().map(|s| (s, "exit")))
        .map(|(s, kind)| json!({ "id": s, "kind": kind, "reason": reason(s), "by_a_check_bot": !bot_coverage.stages.iter().chain(&bot_coverage.exits).find(|x| x.0 == s).is_none_or(|x| x.1.is_empty()) }))
        .collect();
    let unexplained: Vec<String> = coverage
        .unvisited_stages()
        .into_iter()
        .chain(coverage.unvisited_exits())
        .filter(|s| reason(s).is_none())
        .map(str::to_string)
        .collect();
    // Listed as unvisited, and a stand-in visited it: the list is out of
    // date (reported, not enforced).
    let listed_but_visited: Vec<&str> = UNVISITED
        .iter()
        .filter(|x| x.0 == def.id && x.1 != "*")
        .filter(|x| {
            coverage
                .stages
                .iter()
                .chain(&coverage.exits)
                .any(|(id, who)| id == x.1 && !who.is_empty())
        })
        .map(|x| x.1)
        .collect();
    let mut causes: BTreeMap<&str, u32> = BTreeMap::new();
    for w in &worlds {
        *causes.entry(w.cause).or_default() += 1;
    }
    let mut misses: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for m in &missed {
        misses.entry(m.reason.clone()).or_default().push(m.seed);
    }
    let enforced = args.seeds >= COVERAGE_SEEDS && !worlds.is_empty();
    let (turn, turn_report) = if mandate_sim::arcs::exchange::has_scene(def) {
        let (t, v) = turn_section(def, &worlds, &per);
        (Some(t), v)
    } else {
        (None, Value::Null)
    };
    let report = json!({
        "arc": def.id,
        "seeds": args.seeds,
        "worlds_found": worlds.len(),
        "causes": causes,
        "not_raised": misses,
        "terms": {
            "agency": spread(agency),
            "escalation": per.get(Kind::Passive.key()).map(|x| spread(x.0.clone())),
            "visibility": per.get(Kind::Passive.key()).map(|x| spread(x.1.clone())),
            "pacing": per.get(Kind::Engaged.key()).map(|x| spread(x.2.clone())),
            "variety": spread(variety),
            "evp_first_pass": spread(evp),
        },
        "exits_differ": {
            "worlds": compared,
            "passive_engaged": differ,
            "contrarian_engaged": differ_contra,
            "passive_engaged_share": differ_share.map(r3),
        },
        "floors": {
            "agency_under": { "floor": AGENCY_FLOOR, "worlds": under_agency },
            "visibility_under": { "floor": VISIBILITY_FLOOR, "worlds": under_visibility },
            "no_beat_on_turn_1": no_first_beat,
        },
        "by_player": by_player,
        "coverage": {
            "share": r3(coverage.share()),
            "complete": coverage.complete(),
            "stages": who_map(&coverage.stages),
            "exits": who_map(&coverage.exits),
            "unvisited": unvisited,
            "listed_but_visited": listed_but_visited,
            "enforced": enforced,
            "enforced_from_seeds": COVERAGE_SEEDS,
        },
        "bars": [
            bar("exits_differ", &format!("passive and engaged exits differ in >= {EXITS_DIFFER_MIN} of worlds"), differ_share, differ_share.map(|x| x >= EXITS_DIFFER_MIN)),
            bar("median_agency", &format!("median A >= {MEDIAN_AGENCY_MIN}"), median_agency, median_agency.map(|x| x >= MEDIAN_AGENCY_MIN)),
            bar("engaged_exit_share", &format!("no exit takes over {ENGAGED_EXIT_SHARE_MAX} of engaged runs"), engaged_exit_max, engaged_exit_max.map(|x| x <= ENGAGED_EXIT_SHARE_MAX)),
            bar("turn_within_a_chapter", &format!("the engaged median reaches the turn within one chapter ({} turns)", r3(chapter_turns)), engaged_turns_to_turn, engaged_turns_to_turn.map(|x| x <= chapter_turns)),
        ],
        "turn": turn_report,
        "rows": rows,
    });
    ArcGrade {
        arc: def.id.clone(),
        turn,
        report,
        coverage,
        unexplained,
        found: worlds.len(),
        missed,
        engaged_turns_to_turn,
        chapter_turns,
    }
}

/// The stand-ins whose scenes the turn section reports, in order.
fn turn_who() -> Vec<String> {
    Kind::ARC
        .iter()
        .map(|k| k.key().to_string())
        .chain(turn_players().into_iter().map(|(k, p)| styled_key(k, p)))
        .collect()
}

/// In how many worlds two players' runs reached different exits (one
/// reaching none counts as different), of the worlds both played, and
/// optionally only those `keep` admits.
fn differ(
    worlds: &[WorldGrade],
    a: &str,
    b: &str,
    keep: &dyn Fn(&WorldGrade) -> bool,
) -> (u32, u32) {
    let (mut n, mut d) = (0, 0);
    for w in worlds.iter().filter(|w| keep(w)) {
        if let (Some(x), Some(y)) = (w.by(a), w.by(b)) {
            n += 1;
            d += u32::from(x.trace.exit_id() != y.trace.exit_id());
        }
    }
    (d, n)
}

fn differ_json((d, n): (u32, u32)) -> Value {
    json!({ "worlds": n, "differ": d, "share": (n > 0).then(|| r3(f64::from(d) / f64::from(n))) })
}

/// The arc's turn as the stand-ins played it (DEC-112; EXCHANGE_SCENES
/// §8.2, §8.3): each one's scenes (outcomes, the result, the kinds of line
/// said), how its arc ended and by which path, and how far apart the
/// styles' exits are. The bars are the design's, reported beside the
/// figures and enforced by nothing.
fn turn_section(
    def: &ArcDef,
    worlds: &[WorldGrade],
    per: &BTreeMap<String, PerPlayer>,
) -> (TurnGrade, Value) {
    let beats: Vec<String> = def
        .beats()
        .filter(|(_, b)| matches!(b.kind, mandate_content::arcs::BeatKind::Exchange(_)))
        .map(|(s, b)| format!("{}.{}", s.id, b.id))
        .collect();
    let mut t = TurnGrade {
        beats: beats.clone(),
        by_player: BTreeMap::new(),
    };
    let mut players = serde_json::Map::new();
    for who in turn_who() {
        let Some((_, _, _, traces, _)) = per.get(&who) else {
            continue;
        };
        let refs: Vec<&Trace> = traces.iter().collect();
        let seen = ScenesSeen::of(&refs);
        let mut paths: BTreeMap<String, u32> = BTreeMap::new();
        for tr in &refs {
            let p: Vec<&str> = tr.entries.iter().map(|e| e.stage.as_str()).collect();
            *paths.entry(p.join(">")).or_default() += 1;
        }
        let mut v = seen.json();
        v["exit_shares"] = json!(
            score::exit_shares(&refs)
                .into_iter()
                .map(|(k, x)| (k, json!(r3(x))))
                .collect::<serde_json::Map<_, _>>()
        );
        v["paths"] = json!(paths);
        players.insert(who.clone(), v);
        t.by_player.insert(who, seen);
    }
    let engaged = Kind::Engaged.key();
    let played = |w: &WorldGrade| {
        w.by(engaged).is_some_and(|p| {
            p.trace
                .scenes
                .iter()
                .any(|s| s.outcome.as_deref().is_some_and(|o| o != "absent"))
        })
    };
    let all = |_: &WorldGrade| true;
    let worth = differ(
        worlds,
        engaged,
        &styled_key(Kind::Engaged, Play::Absent),
        &all,
    );
    let worth_share = (worth.1 > 0).then(|| f64::from(worth.0) / f64::from(worth.1));
    let lop = t.lopsided();
    let dom = t.dominant();
    let prep = t.prep_worth();
    let v = json!({
        "beats": beats,
        "by_player": players,
        "exits_differ": {
            "passive_engaged_where_the_turn_was_played": differ_json(differ(worlds, Kind::Passive.key(), engaged, &played)),
            "engaged_played_or_absent": differ_json(worth),
            "engaged_cautious_or_bold": differ_json(differ(worlds, engaged, &styled_key(Kind::Engaged, Play::Bold), &all)),
            "passive_absent_or_turned_up": differ_json(differ(worlds, Kind::Passive.key(), &styled_key(Kind::Passive, Play::Cautious), &all)),
            "engaged_or_attends": differ_json(differ(worlds, engaged, Kind::Attends.key(), &all)),
        },
        "unvisited_outcomes": t.unvisited(),
        "engaged_never_offered": t.engaged_absent().map(|(a, n)| json!({ "scenes": n, "absent": a })),
        "bars": [
            bar("scene_outcome_lopsided", &format!("no outcome in over {SCENE_OUTCOME_SHARE_MAX} of the engaged runs' scenes ({})", lop.as_ref().map_or("-", |x| x.0.as_str())), lop.as_ref().map(|x| x.1), lop.as_ref().map(|x| x.1 <= SCENE_OUTCOME_SHARE_MAX)),
            bar("scene_kind_dominant", &format!("no kind of line is the engaged pick in over {SCENE_KIND_SHARE_MAX} of rounds ({})", dom.as_ref().map_or("-", |x| x.0.as_str())), dom.as_ref().map(|x| x.1), dom.as_ref().map(|x| x.1 <= SCENE_KIND_SHARE_MAX)),
            bar("scene_prep_pays", "the engaged mean result (thousandths) above the attending one's", prep, prep.map(|x| x > 0.0)),
            bar("turn_changes_the_exit", &format!("engaged exits differ, played and absent, in >= {EXITS_DIFFER_MIN} of worlds"), worth_share, worth_share.map(|x| x >= EXITS_DIFFER_MIN)),
        ],
    });
    (t, v)
}

/// The templates a run of the grader covers.
pub fn templates<'c>(
    content: &'c ContentBundle,
    arc: Option<&str>,
) -> Result<Vec<&'c ArcDef>, String> {
    match arc {
        Some(id) => content
            .arc(id)
            .map(|d| vec![d])
            .ok_or_else(|| format!("no arc `{id}`")),
        // A verb's scene is never raised (EXCHANGE_SCENES §17): nothing to grade.
        None => Ok(content.arcs.iter().filter(|a| a.verb.is_none()).collect()),
    }
}

/// Grade the templates asked for.
pub fn grade_all(content: &Arc<ContentBundle>, args: &GradeArgs) -> Result<Vec<ArcGrade>, String> {
    Ok(templates(content, args.arc.as_deref())?
        .into_iter()
        .map(|d| grade(content, d, args))
        .collect())
}

fn cell(v: &Value) -> String {
    match v {
        Value::Null => "-".into(),
        Value::Number(n) => n.as_f64().map(|x| format!("{x:.3}")).unwrap_or_default(),
        Value::Bool(b) => b.to_string(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}

/// The report as a table (the JSON holds everything; this is the part a
/// person reads).
pub fn text(grades: &[ArcGrade]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for g in grades {
        let r = &g.report;
        let _ = writeln!(
            s,
            "{}: {} of {} worlds (causes {}; not raised {})",
            g.arc, r["worlds_found"], r["seeds"], r["causes"], r["not_raised"]
        );
        let _ = writeln!(s, "  term        median   min     max");
        for t in [
            "agency",
            "escalation",
            "visibility",
            "pacing",
            "variety",
            "evp_first_pass",
        ] {
            let x = &r["terms"][t];
            let _ = writeln!(
                s,
                "  {t:<11} {:<8} {:<7} {}",
                cell(&x["median"]),
                cell(&x["min"]),
                cell(&x["max"])
            );
        }
        let _ = writeln!(
            s,
            "  player            E      V      P      coverage  exits"
        );
        if let Some(m) = r["by_player"].as_object() {
            for (who, x) in m {
                let _ = writeln!(
                    s,
                    "  {who:<17} {:<6} {:<6} {:<6} {:<9} {}",
                    cell(&x["escalation"]["median"]),
                    cell(&x["visibility"]["median"]),
                    cell(&x["pacing"]["median"]),
                    cell(&x["coverage_share"]),
                    x["exit_shares"]
                );
            }
        }
        let _ = writeln!(
            s,
            "  exits differ: passive/engaged {} of {}, contrarian/engaged {}",
            r["exits_differ"]["passive_engaged"],
            r["exits_differ"]["worlds"],
            r["exits_differ"]["contrarian_engaged"]
        );
        let _ = writeln!(
            s,
            "  coverage {} (enforced: {})",
            cell(&r["coverage"]["share"]),
            r["coverage"]["enforced"]
        );
        for u in r["coverage"]["unvisited"].as_array().into_iter().flatten() {
            let _ = writeln!(
                s,
                "    unvisited {} {}: {}",
                cell(&u["kind"]),
                cell(&u["id"]),
                u["reason"].as_str().unwrap_or("NO REASON LISTED")
            );
        }
        for u in r["coverage"]["listed_but_visited"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let _ = writeln!(s, "    visited, and still listed in UNVISITED: {}", cell(u));
        }
        let turn = &r["turn"];
        let bars = r["bars"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(turn["bars"].as_array().into_iter().flatten());
        for b in bars {
            let _ = writeln!(
                s,
                "  bar (report-only) {}: measured {}, pass {}",
                cell(&b["target"]),
                cell(&b["measured"]),
                cell(&b["pass"])
            );
        }
        if let Some(m) = turn["by_player"].as_object() {
            let _ = writeln!(s, "  the turn ({}):", turn["beats"]);
            let _ = writeln!(
                s,
                "  player            held  won    result  scenes                exits"
            );
            for (who, x) in m {
                let _ = writeln!(
                    s,
                    "  {who:<17} {:<5} {:<6} {:<7} {} {}",
                    x["held"],
                    cell(&x["won_share"]),
                    cell(&x["mean_result_pm"]),
                    x["outcome_shares"],
                    x["exit_shares"]
                );
            }
            if let Some(d) = turn["exits_differ"].as_object() {
                for (k, x) in d {
                    let _ = writeln!(s, "  exits differ, {k}: {} of {}", x["differ"], x["worlds"]);
                }
            }
        }
    }
    s
}

/// `mandate-cli arcs grade`: the report, and the coverage failures (empty
/// under [`COVERAGE_SEEDS`] seeds, where coverage is only printed).
pub fn run(
    content: &Arc<ContentBundle>,
    args: &GradeArgs,
) -> Result<(Value, Vec<String>, String), String> {
    let grades = grade_all(content, args)?;
    let failures: Vec<String> = if args.seeds >= COVERAGE_SEEDS {
        grades
            .iter()
            .filter(|g| g.found > 0)
            .flat_map(|g| g.unexplained.iter().map(move |s| format!("{}:{s}", g.arc)))
            .collect()
    } else {
        Vec::new()
    };
    let table = text(&grades);
    let report = json!({
        "seeds": args.seeds,
        "horizon_weeks": score::HORIZON_WEEKS,
        "max_weeks": args.max_weeks,
        "wait_months": args.wait_months,
        "stand_ins": Kind::ARC.iter().map(|k| k.key()).collect::<Vec<_>>(),
        "stand_ins_for_a_turn": turn_players().into_iter().map(|(k, p)| styled_key(k, p)).collect::<Vec<_>>(),
        "coverage_failures": failures,
        "arcs": grades.into_iter().map(|g| g.report).collect::<Vec<_>>(),
    });
    Ok((report, failures, table))
}
