//! The seed requirements: each a name, one line on what the world must have,
//! and the predicate that says whether a seed's world has it. A test names a
//! requirement (`mandate_seeds::seed("name")`); a browser spec reads the same
//! name's seed from `tests/seeds.json`; `mandate-cli seeds check|refresh`
//! evaluates every predicate here, so the file can be refreshed and checked.
//!
//! A predicate plays the situation the way the test does, as far as the
//! test's setup needs it, and asserts nothing: it answers yes or no. The
//! test's own assertions stay in the test.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mandate_content::ContentBundle;
use mandate_content::act::SkipTargetKind;
use mandate_content::conversation::TalkPart;
use mandate_protocol::{PostKindDto, campaign, campaign_view, pocket_view, skip_summary_view};
use mandate_sim::actions::PlayerCommand;
use mandate_sim::asks::AskStatus;
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::places::Location;
use mandate_sim::politics::elections::Filing;
use mandate_sim::talk::{self, TalkTarget};
use mandate_sim::world::{Jurisdiction, PlaceKind};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// A requirement: see the module notes.
#[derive(Clone, Copy)]
pub struct Requirement {
    pub name: &'static str,
    pub needs: &'static str,
    pub holds: fn(u64) -> bool,
}

/// Every requirement, by name. `tests/seeds.json` holds exactly these.
pub const ALL: &[Requirement] = &[
    Requirement {
        name: "act_skip_spans_two_turns",
        needs: "the first NextSession skip, one turn in, spans at least two turns",
        holds: act_skip_spans_two_turns,
    },
    Requirement {
        name: "first_skip_plays_a_turn_medium",
        needs: "a medium world (the title screen's default) where the first NextSession skip, one turn in, plays at least one turn before it stops (nothing is handed back at once)",
        holds: first_skip_plays_a_turn_medium,
    },
    Requirement {
        name: "councillor_and_regular_at_a_place",
        needs: "a non-player councillor, and a regular whose own place is one in the town, there at the start",
        holds: councillor_and_regular_at_a_place,
    },
    Requirement {
        name: "executive_post_open_to_file_for",
        needs: "the town's executive post is open, not held by the player, and fileable",
        holds: executive_post_open_to_file_for,
    },
    Requirement {
        name: "fresh_colleague_and_bill_before_council",
        needs: "a council colleague with no edge to the player, and a bill before the council they have not settled their vote on",
        holds: fresh_colleague_and_bill_before_council,
    },
    Requirement {
        name: "introduction_ask_offered_early",
        needs: "an ask.introduce_me is offered within the first four turns (small world), and its official thinks well enough of the player to agree (the spec's \"Of course\" or \"Ten minutes\")",
        holds: introduction_ask_offered_early,
    },
    Requirement {
        name: "plant_in_trouble_listed_early",
        needs: "a small idle world where, within eight turns, the overview lists a plant on short time, under notice or shut, with what led to it",
        holds: plant_in_trouble_listed_early,
    },
    Requirement {
        name: "law_decided_early_with_its_chain",
        needs: "a small idle world where, within six turns, the overview lists a law passed or voted down and the town's paper a story, each with what led to it",
        holds: law_decided_early_with_its_chain,
    },
    Requirement {
        name: "law_lapses_in_first_skip",
        needs: "the first NextSession skip lists a lapsed law, with its policy named",
        holds: law_lapses_in_first_skip,
    },
    Requirement {
        name: "chamber_decides_a_law_early",
        needs: "a small idle world where, within four turns, the chamber lists a bill passed or voted down at home lately, with the vote's event (M6 note 24)",
        holds: chamber_decides_a_law_early,
    },
    Requirement {
        name: "skip_names_a_disaster_closure_or_election",
        needs: "a small world where, one turn in, at most six NextSession skips (skipping again at each stop) list a disaster, a plant closure or the player's election at home, with its event (M6 note 24)",
        holds: skip_names_a_disaster_closure_or_election,
    },
    Requirement {
        name: "notebook_talk_reply_has_an_outcome",
        needs: "the first key figure answers topic.who_runs with a spoken reply",
        holds: notebook_talk_reply_has_an_outcome,
    },
    Requirement {
        name: "gossip_to_pass_on",
        needs: GOSSIP_NEEDS,
        holds: gossip_to_pass_on,
    },
    Requirement {
        name: "secret_told_at_the_diner",
        needs: "a small idle world where, after five turns, the first person the first diner's panel lists to talk to would tell the player a secret when asked what they've heard (E9)",
        holds: secret_told_at_the_diner,
    },
    Requirement {
        name: "plant_closure_crisis_starts_clean",
        needs: "a town with an industry and no closure crisis at the start, one after a shock and none three years on",
        holds: plant_closure_crisis_starts_clean,
    },
    Requirement {
        name: "player_race_for_the_executive_within_30_turns",
        needs: "a medium world with a bill before the player's body at the start that the executive must sign, where the executive office is open to the player without a primary (its holder is not of their party; the form says Run for, not Challenge for) and filing for it puts the player in its race within 30 turns",
        holds: player_race_for_the_executive_within_30_turns,
    },
    Requirement {
        name: "primary_for_the_executive_within_30_turns",
        needs: "a small world where the player's own party holds the executive office, the filing form offers a challenge to its holder by the office's candidate selection, and filing for it holds that primary within 30 turns",
        holds: primary_for_the_executive_within_30_turns,
    },
    Requirement {
        name: "own_law_on_the_record_within_24_turns",
        needs: "a small world where the player drafts the affordable housing programme at its defaults on the first turn and introduces it (routed as the town hall's panel does), and, idle after that, within 24 turns it is in force and Today lists it on their record of work with what it adds a month (only laws enacted in play count)",
        holds: own_law_on_the_record_within_24_turns,
    },
    Requirement {
        name: "promises_reachable_by_skipping",
        needs: "a small world where the campaign promise picker opens within six rounds of skips",
        holds: promises_reachable_by_skipping,
    },
    Requirement {
        name: "regional_capital_medium",
        needs: "a medium world whose player's town has a regional assembly",
        holds: regional_capital_medium,
    },
    Requirement {
        name: "ask_town_hall_and_another_offered",
        needs: "a town-hall ask and one other are offered within the first four turns (small world)",
        holds: ask_town_hall_and_another_offered,
    },
    Requirement {
        name: "town_with_a_factory",
        needs: "the player's town has a factory (small world)",
        holds: town_with_a_factory,
    },
    Requirement {
        name: "town_with_the_round_ten_rooms",
        needs: "the player's town has a works (a factory, mill, mine or port), a clinic, a school and a business association (small world)",
        holds: town_with_the_round_ten_rooms,
    },
    Requirement {
        name: "fault_seen_open_repairing_and_fixed",
        needs: FAULT_CYCLE_NEEDS,
        holds: fault_seen_open_repairing_and_fixed,
    },
    Requirement {
        name: "voices_close_unequally",
        needs: "a chamber where the smooth and plain voices each close, and smooth closes more often",
        holds: voices_close_unequally,
    },
    Requirement {
        name: "proposal_at_the_desk_and_the_mine",
        needs: "a small world with local knowledge where, six turns in, the town hall's desk has a proposal known past hearsay with a sponsor, and the mine's panel lists a proposal there",
        holds: proposal_at_the_desk_and_the_mine,
    },
    Requirement {
        name: "proposal_with_budget_room_at_the_desk",
        needs: "a small world with local knowledge where, six turns in, the town hall's desk lists a proposal known past hearsay whose sheet says how much of it this year's budget can fund",
        holds: proposal_with_budget_room_at_the_desk,
    },
    Requirement {
        name: "family_bill_with_slots",
        needs: "a small world with local knowledge where, within four turns, the player at the town hall may draft a family proposal whose name takes arguments (\"Clean air at { $plant }\")",
        holds: family_bill_with_slots,
    },
    Requirement {
        name: "worries_noted_at_a_place",
        needs: "a medium world where the first person the place panel lists to talk to (the chamber's, else the first diner's) answers topic.worries with something learned",
        holds: worries_noted_at_a_place,
    },
    Requirement {
        name: "town_worry_readings_differ",
        needs: "a small world, three turns in, where the player's town's strongest worry by level is not the one most felt",
        holds: town_worry_readings_differ,
    },
    Requirement {
        name: "sinkhole_at_home_early",
        needs: SINKHOLE_NEEDS,
        holds: sinkhole_at_home_early,
    },
    Requirement {
        name: "home_over_old_workings",
        needs: OLD_WORKINGS_NEEDS,
        holds: home_over_old_workings,
    },
    Requirement {
        name: "flood_damage_at_home_early",
        needs: FLOOD_NEEDS,
        holds: flood_damage_at_home_early,
    },
    Requirement {
        name: "law_mark_at_home_early",
        needs: LAW_MARK_NEEDS,
        holds: law_mark_at_home_early,
    },
    Requirement {
        name: "homes_law_mark_at_home_early",
        needs: HOMES_MARK_NEEDS,
        holds: homes_law_mark_at_home_early,
    },
    Requirement {
        name: "grants_law_mark_at_home_early",
        needs: GRANTS_MARK_NEEDS,
        holds: grants_law_mark_at_home_early,
    },
    Requirement {
        name: "works_site_at_home_early",
        needs: WORKS_SITE_NEEDS,
        holds: works_site_at_home_early,
    },
    Requirement {
        name: "works_opened_at_home_early",
        needs: WORKS_OPENED_NEEDS,
        holds: works_opened_at_home_early,
    },
    Requirement {
        name: "budget_round_positions_on_turn_ten",
        needs: BUDGET_ROUND_NEEDS,
        holds: budget_round_positions_on_turn_ten,
    },
    Requirement {
        name: "budget_round_mid_run_on_turn_ten",
        needs: BUDGET_MID_RUN_NEEDS,
        holds: budget_round_mid_run_on_turn_ten,
    },
    Requirement {
        name: "decision_waits_early",
        needs: DECISION_NEEDS,
        holds: decision_waits_early,
    },
    Requirement {
        name: "layoffs_decision_on_turn_two",
        needs: LAYOFFS_NEEDS,
        holds: layoffs_decision_on_turn_two,
    },
    Requirement {
        name: "fiscal_arc_early",
        needs: "a small world with local knowledge where, within four turns, the town's debts (arc.fiscal_hole, DEC-115) are a live arc in the player's home town",
        holds: fiscal_arc_early,
    },
    Requirement {
        name: "absent_from_a_vote_early",
        needs: "a small idle world where, within six turns, End turn names a vote of the player's body held before the next turn that they have declared no vote on, and the night's recap after it says they were absent (owner, 2026-12-15)",
        holds: absent_from_a_vote_early,
    },
    Requirement {
        name: "player_homes_bill_builds_early",
        needs: PLAYER_BILL_NEEDS,
        holds: player_homes_bill_builds_early,
    },
    Requirement {
        name: "draft_paper_with_five_people",
        needs: "a small world whose opening draft (no recent openings) offers a front page with five people in its cast",
        holds: draft_paper_with_five_people,
    },
    Requirement {
        name: "draft_offers_the_challenger",
        needs: "a small world whose opening draft (no recent openings) offers the challenger's start (no seat, running for one) as one of its front pages",
        holds: draft_offers_the_challenger,
    },
    Requirement {
        name: "draft_challenger_outright",
        needs: "a small world whose opening draft (no recent openings) prints three front pages, none of them the challenger's start, and finds the race to choose outright under them",
        holds: draft_challenger_outright,
    },
    Requirement {
        name: "campaign_debate_on_turn_22",
        needs: DEBATE_NEEDS,
        holds: campaign_debate_on_turn_22,
    },
    Requirement {
        name: "challenger_outright_wins_after_the_debate",
        needs: CHALLENGER_WINS_NEEDS,
        holds: challenger_outright_wins_after_the_debate,
    },
    Requirement {
        name: "layoffs_recovered_or_retrained",
        needs: "a small world holding the lost jobs alone (arc.layoffs), whose own jobs crisis raises it: a passive player ends it `recovered`, an engaged one (every lever, the best line shown) `retrained`",
        holds: layoffs_recovered_or_retrained,
    },
    Requirement {
        name: "layoffs_lean_or_retrained",
        needs: "a small world holding the lost jobs alone (arc.layoffs), where the jobs shed by a fall in demand for the town's industry (a quarter left for ten months) raise it: a passive player ends it `lean`, an engaged one `retrained`",
        holds: layoffs_lean_or_retrained,
    },
    Requirement {
        name: "layoffs_answered",
        needs: "a small world holding the lost jobs alone (arc.layoffs), where the jobs shed by a fall in demand for the town's industry raise it and a passive player ends it `answered` (help for those laid off is law)",
        holds: layoffs_answered,
    },
    Requirement {
        name: "recovery_hollowed_or_rebuilt",
        needs: "a small world holding the clear-up alone (arc.recovery), where a planted storm (severity 0.9) raises it: a passive player ends it `hollowed`, an engaged one `rebuilt`",
        holds: recovery_hollowed_or_rebuilt,
    },
    Requirement {
        name: "recovery_patched",
        needs: "a small world holding the clear-up alone (arc.recovery), where a planted storm (severity 0.9) raises it and a passive player ends it `patched`",
        holds: recovery_patched,
    },
    Requirement {
        name: "drought_hard_or_carried",
        needs: "a small world holding the dry year alone (arc.drought), where a planted drought (severity 0.9) raises it: a passive player ends it `hard_year` or `weathered` (nothing done), an engaged one `carried` (small notes 6)",
        holds: drought_hard_or_carried,
    },
    Requirement {
        name: "plant_review_tells_the_jobs_crisis",
        needs: "a small world holding the plant's review and the lost jobs (arc.plant_closure, arc.layoffs), where a fall in demand for the town's industry and for its largest plant raises the review and the town's jobs crisis: on some turn of 60, the review runs while the crisis is live, and the lost jobs are held as told",
        holds: plant_review_tells_the_jobs_crisis,
    },
    Requirement {
        name: "crisis_arc_ends_early",
        needs: CRISIS_ARC_NEEDS,
        holds: crisis_arc_ends_early,
    },
    Requirement {
        name: "favour_called_on_a_bill_taken_up",
        needs: "a small world begun on its draft's best opening where, in a term of the engaged stand-in's play, a favour at home reaches its call on a bill its creditor took up and did not sponsor",
        holds: favour_called_on_a_bill_taken_up,
    },
    Requirement {
        name: "favour_table_opens_idle",
        needs: "a small idle world where, within 12 turns, the first scene on offer is a favour's table at home (EXCHANGE_SCENES §6.2: a called favour, the negotiation table)",
        holds: favour_table_opens_idle,
    },
    Requirement {
        name: "works_table_opens_idle",
        needs: "a small idle world where, within 12 turns, the plant's works table opens at home after its hall meeting (EXCHANGE_SCENES §10.3: the plant's second turn)",
        holds: works_table_opens_idle,
    },
    Requirement {
        name: "hearing_after_an_envelope",
        needs: "a small world where the player takes the envelope on the first turn and, ending turns, the first scene on offer within 16 turns is the hearing (EXCHANGE_SCENES §6.3)",
        holds: hearing_after_an_envelope,
    },
    Requirement {
        name: "union_hall_shows_the_works_yard",
        needs: "a small world whose home town has a union hall and a hidden works yard (G2: the hall's introduction shows the yard)",
        holds: union_hall_shows_the_works_yard,
    },
];

fn union_hall_shows_the_works_yard(seed: u64) -> bool {
    let e = small(seed);
    place_in(&e, PlaceKind::UnionHall) && place_in(&e, PlaceKind::WorksYard)
}

// --- The negotiation table and the hearing (EXCHANGE_SCENES §6.2, §6.3, §10.3) -------------

/// The arc template and the beat key of the first scene on offer, if any.
fn first_scene(e: &Engine) -> Option<(String, String)> {
    let (run, beat, _) = mandate_sim::arcs::exchange::view::open_scenes(e.state(), e.content())
        .into_iter()
        .next()?;
    let r = e.state().arcs.run(run)?;
    Some((r.template.clone(), beat.key()))
}

/// End turns (at most `turns`) until a scene is on offer: whether the first
/// is `template`'s `beat`. The browser spec does the same and opens it.
fn first_scene_is(e: &mut Engine, turns: u32, template: &str, beat: &str) -> bool {
    for _ in 0..turns {
        if !end_turn(e) {
            return false;
        }
        if let Some((t, b)) = first_scene(e) {
            return t == template && b == beat;
        }
    }
    false
}

fn favour_table_opens_idle(seed: u64) -> bool {
    let mut e = small(seed);
    first_scene_is(&mut e, 12, "arc.favour_debt", "called_in.table")
}

fn works_table_opens_idle(seed: u64) -> bool {
    let mut e = small(seed);
    for _ in 0..12 {
        if !end_turn(&mut e) {
            return false;
        }
        if first_scene(&e).is_some_and(|(t, b)| t == "arc.plant_closure" && b == "works.table") {
            return true;
        }
    }
    false
}

/// The envelope as the agenda's talk takes it (the routed `Act` is that
/// conversation, `actions::verbs`).
fn hearing_after_an_envelope(seed: u64) -> bool {
    use mandate_sim::actions::Action;
    let mut e = small(seed);
    let take = e.route(PlayerCommand::Act {
        action: Action::TakeBribe,
        late_night: true,
    });
    if e.apply(take).is_err() {
        return false;
    }
    first_scene_is(&mut e, 16, "arc.hearing", "motion.hearing")
}

// --- A favour called in (story gaps) ------------------------------------------------------

/// A term: 104 fortnightly turns (`mandate-worldgen/tests/story_gaps.rs`).
pub const FAVOUR_TURNS: u32 = 104;

/// The world of `seed` begun on its draft's best opening, as the term
/// probe begins it.
pub fn begun_on_best_opening(c: &Arc<ContentBundle>, seed: u64) -> Option<Engine> {
    use mandate_sim::arcs::audition::{self, Params};
    use mandate_sim::arcs::opening::{self, OpeningChoice};
    let base = mandate_testkit::world(c, seed);
    let d = audition::audition(base.state(), c, Params::for_state(base.state())).ok()?;
    let a = d.offered().next()?;
    let choice = OpeningChoice {
        months_ahead: d.months_ahead,
        town: a.candidate.town.0,
        template: a.candidate.template.clone(),
    };
    let mut e = base;
    opening::open(&mut e, &choice).ok()?;
    Some(e)
}

fn favour_called_on_a_bill_taken_up(seed: u64) -> bool {
    use mandate_sim::standin::{self, Career, Kind};
    let c = content();
    let Some(mut e) = begun_on_best_opening(&c, seed) else {
        return false;
    };
    let Some(home) = mandate_sim::player::home(e.state()).map(Jurisdiction::town) else {
        return false;
    };
    let mut career = Career::new(Kind::Engaged);
    for _ in 0..FAVOUR_TURNS {
        if standin::step(&mut e, &mut career) == standin::Stepped::Over {
            return false;
        }
        let st = e.state();
        let me = st
            .player
            .as_ref()
            .and_then(|p| st.politics.get(p.politician))
            .map(|p| p.character);
        for r in st
            .arcs
            .at(home)
            .filter(|r| r.template == "arc.favour_debt" && r.stage == "called_in")
        {
            let creditor = r.person("creditor");
            let bill = st
                .politics
                .characters
                .favours
                .iter()
                .find(|f| Some(f.debtor) == me && Some(f.creditor) == creditor)
                .and_then(|f| f.called);
            let sponsored = bill
                .and_then(|b| st.policy.instances.get(b as usize))
                .and_then(|b| b.sponsor)
                .and_then(|s| st.politics.get(s))
                .is_some_and(|s| Some(s.character) == creditor);
            if bill.is_some() && !sponsored {
                return true;
            }
        }
    }
    false
}

// --- Crises as arcs (STAGED_ARCS A6) ------------------------------------------------------

/// Turns a crisis arc's play is given (its longest path, the clear-up's,
/// lasts about 24).
pub const CRISIS_ARC_TURNS: u32 = 60;

/// The first exit of `template` alone in a world of `seed`, `prepare`d,
/// for a passive player and an engaged one (every lever, the best line
/// shown).
pub fn crisis_arc_exits(
    seed: u64,
    template: &str,
    prepare: &dyn Fn(&mut Engine),
) -> (Option<String>, Option<String>) {
    use mandate_testkit::{Policy, exits, only};
    let c = only(&[template]);
    let p = exits(
        &c,
        seed,
        template,
        prepare,
        &[Policy::PASSIVE, Policy::BEST],
        CRISIS_ARC_TURNS,
    );
    (p[0].exit.clone(), p[1].exit.clone())
}

/// The jobs a quarter of the town's industry's demand for ten months takes.
pub fn shed(e: &mut Engine) {
    mandate_testkit::shed_jobs(e, 0.25, 10);
}

/// A storm of severity 0.9 on the player's town.
pub fn storm(e: &mut Engine) {
    mandate_testkit::plant_hazard(e, mandate_sim::environment::HazardKind::Storm, 0.9);
}

/// A drought of severity 0.9 on the player's town.
pub fn drought(e: &mut Engine) {
    mandate_testkit::plant_hazard(e, mandate_sim::environment::HazardKind::Drought, 0.9);
}

fn is(x: &Option<String>, exit: &str) -> bool {
    x.as_deref() == Some(exit)
}

fn layoffs_recovered_or_retrained(seed: u64) -> bool {
    let (p, e) = crisis_arc_exits(seed, "arc.layoffs", &|_| {});
    is(&p, "recovered") && is(&e, "retrained")
}

fn layoffs_lean_or_retrained(seed: u64) -> bool {
    let (p, e) = crisis_arc_exits(seed, "arc.layoffs", &shed);
    is(&p, "lean") && is(&e, "retrained")
}

fn layoffs_answered(seed: u64) -> bool {
    use mandate_testkit::{Policy, exits, only};
    let p = exits(
        &only(&["arc.layoffs"]),
        seed,
        "arc.layoffs",
        &shed,
        &[Policy::PASSIVE],
        CRISIS_ARC_TURNS,
    );
    is(&p[0].exit, "answered")
}

fn recovery_hollowed_or_rebuilt(seed: u64) -> bool {
    let (p, e) = crisis_arc_exits(seed, "arc.recovery", &storm);
    is(&p, "hollowed") && is(&e, "rebuilt")
}

fn drought_hard_or_carried(seed: u64) -> bool {
    let (p, e) = crisis_arc_exits(seed, "arc.drought", &drought);
    (is(&p, "hard_year") || is(&p, "weathered")) && is(&e, "carried")
}

fn recovery_patched(seed: u64) -> bool {
    use mandate_testkit::{Policy, exits, only};
    let p = exits(
        &only(&["arc.recovery"]),
        seed,
        "arc.recovery",
        &storm,
        &[Policy::PASSIVE],
        CRISIS_ARC_TURNS,
    );
    is(&p[0].exit, "patched")
}

/// The plant's review and the lost jobs, the town's industry and its
/// largest plant shedding jobs: (the world, whether it has a plant that
/// can close).
pub fn plant_and_jobs(seed: u64) -> Option<Engine> {
    let c = mandate_testkit::only(&["arc.plant_closure", "arc.layoffs"]);
    let mut e = mandate_testkit::world(&c, seed);
    let town = town(&e);
    let content = e.content().clone();
    let closes = mandate_sim::economy::plants::of_town(&e.state().economy, town).any(|p| {
        p.is_open()
            && content
                .industry(&p.industry)
                .is_some_and(|d| d.plants.closes)
    });
    if !closes || !shed_and_shock(&mut e) {
        return None;
    }
    Some(e)
}

fn shed_and_shock(e: &mut Engine) -> bool {
    if !mandate_testkit::shed_jobs(e, 0.25, 10) {
        return false;
    }
    mandate_testkit::shock_plant(e, 0.6, 30);
    true
}

/// Whether the plant's review runs at home while the jobs crisis is live
/// and the lost jobs are held as told.
pub fn review_tells(e: &Engine) -> bool {
    let home = town(e);
    let at = Jurisdiction::town(home);
    let st = e.state();
    let live = st.politics.characters.towns[home.index()]
        .crises
        .iter()
        .any(|c| c.kind == "crisis.plant_closure");
    let review = st
        .arcs
        .runs
        .iter()
        .any(|r| r.template == "arc.plant_closure" && r.at == at);
    live && review
        && mandate_sim::arcs::step::held(st, e.content(), at, "arc.layoffs")
            == Some(mandate_sim::arcs::step::Held::Told)
}

fn plant_review_tells_the_jobs_crisis(seed: u64) -> bool {
    let Some(mut e) = plant_and_jobs(seed) else {
        return false;
    };
    for _ in 0..CRISIS_ARC_TURNS {
        if !end_turn(&mut e) {
            return false;
        }
        if review_tells(&e) {
            return true;
        }
    }
    false
}

/// Turns the crisis arcs spec (`web/e2e/crisis-arcs.spec.ts`) and the
/// card's fixture (`crates/mandate-wasm/tests/career_card.rs`) play at most.
pub const CRISIS_CARD_TURNS: u32 = 12;
const CRISIS_ARC_NEEDS: &str = "a small idle world (the whole base pack) where, within 12 turns, an arc that tells one of the town's crises (`CrisisDef::arcs`) ends at home while the crisis is live, so its ending names the crisis, and a run of it is live at the end of some earlier turn";

/// The turn (1-based) at whose end an arc that told a crisis has ended at
/// home, within `turns` turns of an idle game, and the earliest turn its
/// run was live at a turn's end.
pub fn crisis_arc_ended(seed: u64, turns: u32) -> Option<(u32, u32)> {
    let mut e = small(seed);
    let home = town(&e);
    let at = Jurisdiction::town(home);
    let mut first_live: Option<u32> = None;
    for t in 1..=turns {
        if !end_turn(&mut e) {
            return None;
        }
        let st = e.state();
        let crises = &st.politics.characters.towns[home.index()].crises;
        let telling = st
            .arcs
            .runs
            .iter()
            .any(|r| r.at == at && crises.iter().any(|c| r.has_mark(&c.kind)));
        if telling && first_live.is_none() {
            first_live = Some(t);
        }
        let ended = st.events.iter().any(|ev| {
            matches!(&ev.kind, mandate_sim::events::EventKind::ArcEnded { at: a, facts, .. }
                if *a == at && facts.iter().any(|(k, _)| k == mandate_sim::arcs::CRISIS_TOLD))
        });
        if ended {
            return first_live.map(|f| (t, f));
        }
    }
    None
}

fn crisis_arc_ends_early(seed: u64) -> bool {
    crisis_arc_ended(seed, CRISIS_CARD_TURNS).is_some()
}

/// Turns the player's-mark spec (`web/e2e/player-mark.spec.ts`) ends at
/// most for the player's own homes bill to pass, and then for its first
/// homes (paid for from the next budget year, then implemented over months).
pub const PLAYER_BILL_TURNS: usize = 16;
pub const PLAYER_HOMES_TURNS: usize = 40;
const PLAYER_BILL_NEEDS: &str = "a small world where the player drafts the affordable housing programme at its defaults on the first turn and introduces it (routed as the town hall's panel does), and, idle after that, it is enacted within 16 turns, the turn's passage naming it (`OverviewView.impact`), and its first homes are named in a passage within 40 turns more, before the player's act is over";

/// The player's homes bill: drafted at its defaults on the first turn and
/// introduced, each routed where the panel would send it; then idle turns
/// until the turn's passage names it (at most `turns`). The engine as that
/// turn ended, the bill, and the turn (1-based).
pub fn player_homes_bill(seed: u64, turns: usize) -> Option<(Engine, u32, usize)> {
    let mut e = small(seed);
    let units = content()
        .policies
        .get("policy.affordable_housing")?
        .params
        .iter()
        .map(|p| (p.id.clone(), p.default))
        .collect();
    let draft = e.route(PlayerCommand::DraftPolicy {
        template: "policy.affordable_housing".into(),
        params: units,
    });
    let id = e.apply(draft).ok()?.result?.created?;
    let introduce = e.route(PlayerCommand::IntroducePolicy { policy: id });
    e.apply(introduce).ok()?;
    for t in 1..=turns {
        if e.state().act.over() || !end_turn(&mut e) {
            return None;
        }
        let named = mandate_protocol::overview(&e)
            .impact
            .iter()
            .flatten()
            .any(|l| l.law == Some(id));
        if named {
            return Some((e, id, t));
        }
    }
    None
}

/// [`player_homes_bill`], then idle turns until a passage names its first
/// homes (at most `turns` more, while the player's act lasts): the engine
/// as that turn ended, the bill, and the turn (counted from its passing).
pub fn player_homes_bill_homes(seed: u64, turns: usize) -> Option<(Engine, u32, usize)> {
    let (mut e, id, _) = player_homes_bill(seed, PLAYER_BILL_TURNS)?;
    for t in 1..=turns {
        if e.state().act.over() || !end_turn(&mut e) || e.state().act.over() {
            return None;
        }
        let homes = mandate_protocol::overview(&e)
            .impact
            .iter()
            .flatten()
            .any(|l| l.law == Some(id) && l.kind == mandate_protocol::MARK_LINE_HOMES);
        if homes {
            return Some((e, id, t));
        }
    }
    None
}

/// The browser spec ends turns until End turn's note names a vote, then
/// ends that turn and reads the recap.
fn absent_from_a_vote_early(seed: u64) -> bool {
    let mut e = small(seed);
    for _ in 0..6 {
        let due: Vec<u32> = pocket_view(&e)
            .map(|p| p.absent_votes.iter().map(|v| v.policy).collect())
            .unwrap_or_default();
        if !end_turn(&mut e) {
            return false;
        }
        if due.is_empty() {
            continue;
        }
        return mandate_protocol::recap_view(&e, None).is_some_and(|r| {
            r.items.iter().any(|i| {
                i.vote.as_ref().is_some_and(|v| {
                    due.contains(&v.policy) && v.my_vote.as_deref() == Some("absent")
                })
            })
        });
    }
    false
}

fn player_homes_bill_builds_early(seed: u64) -> bool {
    player_homes_bill_homes(seed, PLAYER_HOMES_TURNS).is_some()
}

fn draft_paper_with_five_people(seed: u64) -> bool {
    use mandate_sim::arcs::audition::{self, Params};
    let e = small(seed);
    let Ok(d) = audition::audition(e.state(), &content(), Params::for_state(e.state())) else {
        return false;
    };
    d.offered().any(|a| a.arrival.cast.len() >= 5)
}

fn draft_offers_the_challenger(seed: u64) -> bool {
    use mandate_sim::arcs::audition::{self, Params};
    let e = small(seed);
    audition::audition(e.state(), &content(), Params::for_state(e.state()))
        .is_ok_and(|d| d.challenger_offered())
}

fn draft_challenger_outright(seed: u64) -> bool {
    use mandate_sim::arcs::audition::{self, Params};
    let e = small(seed);
    audition::audition(e.state(), &content(), Params::for_state(e.state())).is_ok_and(|d| {
        d.offered().count() == 3 && d.challenger().is_some() && !d.challenger_offered()
    })
}

/// The turn the exchange specs (`web/e2e/exchange.spec.ts`,
/// `a11y-audit.spec.ts`) play to.
pub const DEBATE_TURN: u32 = 22;
const DEBATE_NEEDS: &str = "a small idle world where the first scene Needs you lists is the campaign's debate (`showdown.debate`), on turn 22, with a law in force in the player's town; its three rounds, passed on, each offer four or five lines, and one is about a worry a law's results can answer (`exchange.worries`)";

/// The campaign's debate as the exchange tests and specs meet it: no other
/// scene before it, on the turn they play to, a full list of lines each
/// round, and a worry the player's record can speak to.
fn campaign_debate_on_turn_22(seed: u64) -> bool {
    use mandate_protocol::{NeedKind, NeedTargetDto, exchange::scene_view};
    use mandate_sim::arcs::exchange::ExchangeAct;
    let mut e = small(seed);
    let (arc, beat) = loop {
        let scene = mandate_protocol::needs_you(&e)
            .into_iter()
            .find(|n| n.kind == NeedKind::Scene);
        let turn = e.state().calendar.turn;
        if let Some(n) = scene {
            match n.target {
                NeedTargetDto::Scene { arc, beat, .. }
                    if turn == DEBATE_TURN && beat == "showdown.debate" =>
                {
                    break (arc, beat);
                }
                _ => return false,
            }
        }
        if turn >= DEBATE_TURN || !end_turn(&mut e) {
            return false;
        }
    };
    let home = town(&e).0;
    if e.state().policy.in_municipality(home).next().is_none() || !begin_scene(&mut e, arc, &beat) {
        return false;
    }
    let c = content();
    let answerable = |key: &str| {
        c.concerns
            .iter()
            .filter(|w| c.exchange.worries.iter().any(|x| x.concern == w.id))
            .any(|w| w.talk_key.as_deref() == Some(key) || w.name_key == key)
    };
    let mut answered = false;
    for _ in 0..3 {
        let Some(v) = scene_view(&e, arc, &beat) else {
            return false;
        };
        if v.phase != "under_way" || !(4..=5).contains(&v.options.len()) {
            return false;
        }
        let worry = v.prompt.and_then(|p| p.text.args.get("worry_key").cloned());
        answered |= worry.is_some_and(|k| answerable(&k));
        let pass = PlayerCommand::Exchange {
            run: arc,
            beat: beat.clone(),
            act: ExchangeAct::Say {
                option: "pass".into(),
            },
        };
        if e.apply(Command::Player(pass)).is_err() {
            return false;
        }
    }
    answered
}

/// Begin a scene as its sheet does: at its place, gone to in the same
/// request.
fn begin_scene(e: &mut Engine, arc: u32, beat: &str) -> bool {
    let Some(v) = mandate_protocol::exchange::scene_view(e, arc, beat) else {
        return false;
    };
    let to = v
        .route
        .as_ref()
        .and_then(|r| r.to.clone())
        .or(v.place.clone());
    let here = v.route.as_ref().is_some_and(|r| r.here);
    let begin = PlayerCommand::Exchange {
        run: arc,
        beat: beat.into(),
        act: mandate_sim::arcs::exchange::ExchangeAct::Begin,
    };
    let cmd = match to {
        Some(to) if !here => PlayerCommand::Go {
            location: to.location.to_sim(),
            then: Some(Box::new(begin)),
        },
        _ => begin,
    };
    e.apply(Command::Player(cmd)).is_ok()
}

const CHALLENGER_WINS_NEEDS: &str = "a small world whose opening draft (no recent openings) finds the challenger's race outright under three papers, where the challenger chosen meets a scene in Needs you within 10 turns, plays it through on the first line each round, and, ending turns, has the seat they ran for within 12 turns more (election night, and the act goes on)";

/// The clarity spec's campaign (`web/e2e/clarity.spec.ts`): the race chosen
/// outright, the first scene Needs you lists (the debate) begun as its sheet
/// begins it and played on the first line each round, then turns ended to
/// election night, which the player must win for the act to go on (a lost
/// race ends it: `ending.not_elected`). Since the delivery-weighted record
/// (2026-12-16) the world of `draft_challenger_outright` loses its race.
fn challenger_outright_wins_after_the_debate(seed: u64) -> bool {
    use mandate_protocol::{NeedKind, NeedTargetDto, exchange::scene_view};
    use mandate_sim::arcs::audition::{self, Params};
    use mandate_sim::arcs::exchange::ExchangeAct;
    use mandate_sim::arcs::opening::{self, OpeningChoice};
    let mut e = small(seed);
    let Ok(d) = audition::audition(e.state(), &content(), Params::for_state(e.state())) else {
        return false;
    };
    if d.offered().count() != 3 || d.challenger_offered() {
        return false;
    }
    let Some(a) = d.challenger() else {
        return false;
    };
    let choice = OpeningChoice {
        months_ahead: d.months_ahead,
        town: a.candidate.town.0,
        template: a.candidate.template.clone(),
    };
    if opening::open(&mut e, &choice).is_err() {
        return false;
    }
    let scene = |e: &Engine| {
        mandate_protocol::needs_you(e)
            .into_iter()
            .filter(|n| n.kind == NeedKind::Scene)
            .find_map(|n| match n.target {
                NeedTargetDto::Scene { arc, beat, .. } => Some((arc, beat)),
                _ => None,
            })
    };
    let mut found = None;
    for i in 0..10 {
        if i > 0 && !end_turn(&mut e) {
            return false;
        }
        found = scene(&e);
        if found.is_some() {
            break;
        }
    }
    let Some((arc, beat)) = found else {
        return false;
    };
    let exchange = |act| PlayerCommand::Exchange {
        run: arc,
        beat: beat.clone(),
        act,
    };
    if !begin_scene(&mut e, arc, &beat) {
        return false;
    }
    for _ in 0..3 {
        let Some(v) = scene_view(&e, arc, &beat) else {
            return false;
        };
        let Some(o) = v.options.first().filter(|_| v.phase == "under_way") else {
            return false;
        };
        let say = exchange(ExchangeAct::Say {
            option: o.id.clone(),
        });
        if e.apply(Command::Player(say)).is_err() {
            return false;
        }
    }
    if !scene_view(&e, arc, &beat).is_some_and(|v| v.result.is_some()) {
        return false;
    }
    for _ in 0..12 {
        if !mandate_sim::standin::campaigning(e.state()) {
            break;
        }
        if !end_turn(&mut e) {
            return false;
        }
    }
    !mandate_sim::standin::campaigning(e.state())
        && !e.state().act.over()
        && !mandate_sim::player::posts(e.state()).is_empty()
}

fn fiscal_arc_early(seed: u64) -> bool {
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() {
        return false;
    }
    let live = |e: &Engine| {
        let at = Jurisdiction::town(town(e));
        e.state()
            .arcs
            .runs
            .iter()
            .any(|r| r.template == "arc.fiscal_hole" && r.at == at)
    };
    for _ in 0..4 {
        if !end_turn(&mut e) {
            return false;
        }
        if live(&e) {
            return true;
        }
    }
    false
}

/// Turns the disasters spec (`web/e2e/visible-disasters.spec.ts`) ends at most
/// to see each disaster in the player's town.
pub const DISASTER_TURNS: usize = 24;
const SINKHOLE_NEEDS: &str = "a small idle world where, within 24 turns, the ground gives way under a neighbourhood of the player's town: its town state view shows a sinkhole there at the end of a turn";
const FLOOD_NEEDS: &str = "a small idle world where, within 24 turns, a flood damages at least 1% of the homes of a neighbourhood of the player's town (its town state view at the end of a turn)";

/// The first turn (1-based) at whose end the player's town's state view
/// holds a neighbourhood passing `hit`, within `turns` turns of an idle game.
pub fn first_turn_with(
    seed: u64,
    turns: usize,
    hit: impl Fn(&mandate_protocol::TownHoodStateView) -> bool,
) -> Option<usize> {
    let mut e = small(seed);
    let id = town(&e).0;
    for t in 1..=turns {
        if !end_turn(&mut e) {
            return None;
        }
        let v = mandate_protocol::town::town_state_view(&e, id)?;
        if v.neighborhoods.iter().any(&hit) {
            return Some(t);
        }
    }
    None
}

/// A sinkhole in a neighbourhood's view.
pub fn sunk(h: &mandate_protocol::TownHoodStateView) -> bool {
    h.scar.is_some()
}

/// Flood damage of at least 1% of a neighbourhood's homes.
pub fn flooded(h: &mandate_protocol::TownHoodStateView) -> bool {
    h.damage
        .as_ref()
        .is_some_and(|d| d.hazard == "flood" && d.damaged_pm >= 10)
}

const OLD_WORKINGS_NEEDS: &str = "a small world whose home town stands over old workings (a works dug into the ground there closed before play began), so a sinkhole planted there falls";

/// The sinkhole arc's own tests plant one: only a town with old workings
/// can sink.
fn home_over_old_workings(seed: u64) -> bool {
    let e = small(seed);
    let st = e.state();
    let began = mandate_sim::environment::play_began(&st.meta, e.content());
    mandate_sim::environment::workings(&st.world, &st.economy, e.content(), town(&e), began)
        .is_some_and(|w| w.weight > 0.0)
}

fn sinkhole_at_home_early(seed: u64) -> bool {
    // Only a town with old workings can sink: the rest are not played out.
    if !home_over_old_workings(seed) {
        return false;
    }
    first_turn_with(seed, DISASTER_TURNS, sunk).is_some()
}

fn flood_damage_at_home_early(seed: u64) -> bool {
    first_turn_with(seed, DISASTER_TURNS, flooded).is_some()
}

/// Turns the laws spec (`web/e2e/law-marks.spec.ts`) ends at most to see a
/// law's mark in the player's town.
pub const LAW_MARK_TURNS: usize = 16;
const LAW_MARK_NEEDS: &str = "a small idle world where, within 16 turns, a law passed since play began leaves a mark on a neighbourhood of the player's town (its town state view at the end of a turn)";
const HOMES_MARK_NEEDS: &str = "a small idle world where, within 16 turns, a homes programme passed since play began shows its building sites (a `homes` mark) in the player's town (its town state view at the end of a turn)";
const GRANTS_MARK_NEEDS: &str = "a small idle world where, within 16 turns, business grants passed since play began dress shop fronts (a `grants` mark) in the player's town (its town state view at the end of a turn)";

/// A law's mark in a neighbourhood's view.
pub fn marked(h: &mandate_protocol::TownHoodStateView) -> bool {
    h.marks.as_ref().is_some_and(|m| !m.is_empty())
}

/// The kinds of law mark in the player's town's view at the end of each of
/// `turns` turns of an idle game (fewer if a turn fails), by turn.
pub fn law_mark_kinds(seed: u64, turns: usize) -> Vec<Vec<String>> {
    let mut e = small(seed);
    let id = town(&e).0;
    let mut out = Vec::new();
    for _ in 0..turns {
        if !end_turn(&mut e) {
            break;
        }
        let Some(v) = mandate_protocol::town::town_state_view(&e, id) else {
            break;
        };
        let mut kinds: Vec<String> = v
            .neighborhoods
            .iter()
            .flat_map(|h| h.marks.iter().flatten().map(|m| m.kind.clone()))
            .collect();
        kinds.sort();
        kinds.dedup();
        out.push(kinds);
    }
    out
}

fn law_mark_at_home_early(seed: u64) -> bool {
    first_turn_with(seed, LAW_MARK_TURNS, marked).is_some()
}

/// A law's mark of a kind in a neighbourhood's view.
pub fn marked_with(kind: &str) -> impl Fn(&mandate_protocol::TownHoodStateView) -> bool + '_ {
    move |h| h.marks.iter().flatten().any(|m| m.kind == kind)
}

fn homes_law_mark_at_home_early(seed: u64) -> bool {
    first_turn_with(seed, LAW_MARK_TURNS, marked_with("homes")).is_some()
}

fn grants_law_mark_at_home_early(seed: u64) -> bool {
    first_turn_with(seed, LAW_MARK_TURNS, marked_with("grants")).is_some()
}

/// Turns the works spec (`web/e2e/works-sites.spec.ts`) ends at most to see
/// a flood wall approved in the player's town, and then its building begun.
pub const WORKS_SITE_TURNS: usize = 12;
pub const WORKS_BUILT_TURNS: usize = 40;
const WORKS_SITE_NEEDS: &str = "a small idle world where, within 12 turns, a flood wall approved since play began is reported with its site on the bank (a `works` mark the works kit draws) in a waterfront neighborhood of the player's town (elsewhere there may be no bank to draw it on), and its building has begun within 40 turns, before the player's act is over";

/// The stage of a flood wall's site in a neighbourhood's view, if any.
pub fn bank_works_stage(h: &mandate_protocol::TownHoodStateView) -> Option<String> {
    h.marks
        .iter()
        .flatten()
        .filter_map(|m| m.works.as_ref())
        .find(|w| w.ground == "bank")
        .map(|w| w.stage.clone())
}

/// The turn (1-based) a flood wall's site is first reported in a waterfront
/// neighborhood of the player's town, and the turn its building begins,
/// within `turns` of an idle game. Away from the water the street may have no
/// bank for the wall and marks it on the green (`worksSites.ts`).
pub fn bank_works_turns(seed: u64, turns: usize) -> (Option<usize>, Option<usize>) {
    let mut e = small(seed);
    let id = town(&e).0;
    let by_water: Vec<u32> = mandate_protocol::town::town_geography_view(&e, id)
        .map(|g| g.neighborhoods)
        .unwrap_or_default()
        .iter()
        .filter(|h| h.kind == "waterfront")
        .map(|h| h.id)
        .collect();
    if by_water.is_empty() {
        return (None, None);
    }
    let (mut seen, mut built) = (None, None);
    for t in 1..=turns {
        // The player's act over (an election lost, say), the game shows its
        // epilogue and plays no further turn.
        if e.state().act.over() || !end_turn(&mut e) {
            break;
        }
        let Some(v) = mandate_protocol::town::town_state_view(&e, id) else {
            break;
        };
        let stages: Vec<String> = v
            .neighborhoods
            .iter()
            .filter(|h| by_water.contains(&h.id))
            .filter_map(bank_works_stage)
            .collect();
        if seen.is_none() && !stages.is_empty() {
            seen = Some(t);
        }
        if seen.is_some() && stages.iter().any(|s| s == "building") {
            built = Some(t);
            break;
        }
        if seen.is_none() && t >= WORKS_SITE_TURNS {
            break;
        }
    }
    (seen, built)
}

/// The budget round's positions on the run the pocket budget and the arc
/// sheet specs play (`web/e2e/pocket-budget.spec.ts`, `arcs.spec.ts`).
const BUDGET_ROUND_NEEDS: &str = "a small world with local knowledge where, idle, on turn 9 the budget round (arc.budget_round) runs in the player's town with a visit the player can take and a talk, and on turn 10 its ask is offered to the player and its decision waits (the pocket lists an offer and a decision)";

fn budget_round_positions_on_turn_ten(seed: u64) -> bool {
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() {
        return false;
    }
    for _ in 0..9 {
        if !end_turn(&mut e) {
            return false;
        }
    }
    let at = Jurisdiction::town(town(&e));
    let Some(id) = e
        .state()
        .arcs
        .runs
        .iter()
        .filter(|r| r.template == "arc.budget_round" && r.at == at)
        .map(|r| r.id.0)
        .next_back()
    else {
        return false;
    };
    let Some(v) = mandate_protocol::arc_view(&e, id) else {
        return false;
    };
    let visit = v
        .beats
        .iter()
        .any(|b| b.kind == "visit" && b.available && b.verb.is_some());
    let talk = v
        .beats
        .iter()
        .any(|b| b.kind == "talk" && b.topic.is_some());
    if !(visit && talk) || !end_turn(&mut e) {
        return false;
    }
    let Some(v) = mandate_protocol::arc_view(&e, id) else {
        return false;
    };
    let offered = v.beats.iter().filter_map(|b| b.ask).any(|a| {
        e.state()
            .asks
            .get(mandate_sim::asks::AskId(a))
            .is_some_and(|x| x.offered())
    });
    let decision = v.beats.iter().any(|b| b.kind == "decision");
    let needs = mandate_protocol::needs_you(&e);
    offered
        && decision
        && needs
            .iter()
            .any(|n| n.kind == mandate_protocol::NeedKind::AskOffer)
        && needs
            .iter()
            .any(|n| n.kind == mandate_protocol::NeedKind::Decision)
}

const BUDGET_MID_RUN_NEEDS: &str = "the budget round's positions on turn 10 (budget_round_positions_on_turn_ten), where the pocket's mid-run counts hold on turn 10: at least 20 people known on the People tab, and at least 10 places and neighbourhoods on the Places tab (the places that matter now, every neighbourhood, and the places shown in the open one, the one the player is in)";

/// The pocket budget spec's run (`web/e2e/pocket-budget.spec.ts`): the
/// budget round's positions on turn 10, and the run's size that turn as the
/// spec counts it (`expectMidRun`). Since the delivery-weighted record
/// (2026-12-16) seed 102 has the positions but nine places.
fn budget_round_mid_run_on_turn_ten(seed: u64) -> bool {
    use mandate_protocol::people::{PersonGroup, people_view};
    use mandate_protocol::places::town_places_view;
    if !budget_round_positions_on_turn_ten(seed) {
        return false;
    }
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() {
        return false;
    }
    for _ in 0..10 {
        if !end_turn(&mut e) {
            return false;
        }
    }
    // People: those that matter now as shown, and every other section's count.
    let Some(people) = people_view(&e) else {
        return false;
    };
    let known: u32 = people
        .groups
        .iter()
        .map(|g| {
            if g.group == PersonGroup::Now {
                g.count.min(g.show)
            } else {
                g.count
            }
        })
        .sum();
    // Places (`PlaceList`): those that matter now, each neighbourhood, and
    // in the one the player is in, the first six others with something to do.
    let Some(town) = town_places_view(&e) else {
        return false;
    };
    let now = town
        .neighborhoods
        .iter()
        .flat_map(|h| &h.spots)
        .filter(|s| !s.now.is_empty())
        .count();
    let open: usize = town
        .neighborhoods
        .iter()
        .filter(|h| h.spots.iter().any(|s| s.here))
        .map(|h| {
            h.spots
                .iter()
                .filter(|s| s.now.is_empty())
                .filter(|s| s.actions.len() + s.services.len() + s.verbs.len() > 0)
                .count()
                .min(6)
        })
        .sum();
    known >= 20 && now + town.neighborhoods.len() + open >= 10
}

/// Turns the decisions spec (`web/e2e/decisions.spec.ts`) ends at most.
pub const DECISION_TURNS: usize = 10;
const DECISION_NEEDS: &str = "a small idle world where, within 10 turns, the pocket lists a decision waiting, the first of which has an option that names what it costs";

fn decision_waits_early(seed: u64) -> bool {
    let mut e = small(seed);
    for t in 0..=DECISION_TURNS {
        if t > 0 && !end_turn(&mut e) {
            return false;
        }
        let waits = mandate_protocol::needs_you(&e)
            .iter()
            .any(|n| n.kind == mandate_protocol::NeedKind::Decision);
        if waits {
            return mandate_protocol::pending_decisions(&e)
                .first()
                .is_some_and(|d| d.options.iter().any(|o| !o.costs.is_empty()));
        }
    }
    false
}

const LAYOFFS_NEEDS: &str = "a small world with local knowledge where, on turn 2, the first decision waiting on the player is the plant layoffs arc's, and backing the workers (and nothing else it offers) carries a bill's estimate";

fn layoffs_decision_on_turn_two(seed: u64) -> bool {
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() || !end_turn(&mut e) {
        return false;
    }
    mandate_protocol::pending_decisions(&e)
        .first()
        .filter(|d| d.template == "dilemma.plant_layoffs")
        .is_some_and(|d| {
            let mut with = d.options.iter().filter(|o| o.impact.is_some());
            with.next().is_some_and(|o| o.id == "back_workers") && with.next().is_none()
        })
}

/// Turns the plant opening spec (`web/e2e/plant-opening.spec.ts`) ends at
/// most to see a works open on a new plot in the player's town (DEC-110 I3).
pub const WORKS_OPENED_TURNS: usize = 40;
const WORKS_OPENED_NEEDS: &str = "a small idle world where, within 40 turns, a works opens on a new plot in the player's town (`PlantOpened`, not reopened), the town's places view lists its place, and the town's paper prints its opening within 3 turns more";

/// The turn (1-based) a works opens on a new plot in the player's town in
/// an idle game, and its place, within `turns`, if the town's places view
/// lists it and the town's paper prints the opening within 3 turns more.
pub fn works_opened_turn(seed: u64, turns: usize) -> Option<(usize, u32)> {
    use mandate_sim::events::EventKind;
    let mut e = small(seed);
    let id = town(&e);
    let from = e.state().events.iter().last().map_or(0, |x| x.id.0);
    for t in 1..=turns {
        if e.state().act.over() || !end_turn(&mut e) {
            return None;
        }
        let opened = e.state().events.iter().find_map(|ev| match ev.kind {
            EventKind::PlantOpened {
                municipality,
                plant,
                reopened: false,
                ..
            } if ev.id.0 > from && municipality == id.0 => Some((ev.id, plant)),
            _ => None,
        });
        let Some((ev, plant)) = opened else {
            continue;
        };
        let place = e.state().economy.plants.get(plant as usize)?.place;
        let listed = mandate_protocol::places::town_places_view(&e).is_some_and(|v| {
            v.neighborhoods.iter().any(|h| {
                h.spots.iter().any(|s| {
                    matches!(s.location.location, mandate_protocol::places::LocationDto::Place { place: p } if p == place.0)
                })
            })
        });
        if !listed {
            return None;
        }
        for _ in 0..=3 {
            let printed = e.state().media.stories.iter().any(|s| {
                s.town == id.0
                    && matches!(s.source, mandate_sim::media::StorySource::Town { event: x } if x == ev)
            });
            if printed {
                return Some((t, place.0));
            }
            if e.state().act.over() || !end_turn(&mut e) {
                return None;
            }
        }
        return None;
    }
    None
}

fn works_opened_at_home_early(seed: u64) -> bool {
    works_opened_turn(seed, WORKS_OPENED_TURNS).is_some()
}

fn works_site_at_home_early(seed: u64) -> bool {
    matches!(bank_works_turns(seed, WORKS_BUILT_TURNS), (Some(s), Some(_)) if s <= WORKS_SITE_TURNS)
}

// ---- shared setup -------------------------------------------------------

/// The base pack, from the content folder.
pub fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        let src = mandate_content::bundle::read_dir_sources(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),
        )
        .unwrap();
        Arc::new(mandate_content::load(&src).unwrap().0)
    })
    .clone()
}

fn world(seed: u64, size: WorldSize) -> Engine {
    generate(&WorldConfig::new(seed, size), content()).unwrap()
}

fn small(seed: u64) -> Engine {
    world(seed, WorldSize::Small)
}

fn town(e: &Engine) -> mandate_sim::world::MunicipalityId {
    e.state().player.as_ref().unwrap().home()
}

fn end_turn(e: &mut Engine) -> bool {
    e.apply(Command::EndTurn).is_ok()
}

fn skip_next_session(e: &mut Engine) -> bool {
    e.apply(Command::Skip {
        target: SkipTargetKind::NextSession,
        limit: None,
    })
    .is_ok()
}

fn offered(e: &Engine, template: &str) -> bool {
    e.state()
        .asks
        .asks
        .iter()
        .any(|a| a.template.as_str() == template && a.status == AskStatus::Offered)
}

// ---- the predicates -----------------------------------------------------

/// The overview's recent events list a line with one of these text keys
/// whose "Why?" has at least two steps (the event and what led to it).
fn listed_with_a_chain(e: &Engine, text_keys: &[&str]) -> bool {
    mandate_protocol::overview(e)
        .recent_events
        .iter()
        .any(|ev| {
            text_keys.contains(&ev.text_key.as_str())
                && mandate_protocol::why_view(e, ev.id, None).is_some_and(|v| v.chain.len() >= 2)
        })
}

/// The town's paper carries a story that names an event with what led to it.
fn paper_names_an_event(e: &Engine) -> bool {
    mandate_protocol::newspaper_view(e, 24).is_some_and(|n| {
        n.articles
            .iter()
            .filter_map(|a| a.event)
            .any(|ev| mandate_protocol::why_view(e, ev, None).is_some_and(|v| v.chain.len() >= 2))
    })
}

fn law_decided_early_with_its_chain(seed: u64) -> bool {
    let mut e = small(seed);
    (0..6).any(|_| {
        end_turn(&mut e)
            && listed_with_a_chain(&e, &["event-policy-enacted", "event-policy-defeated"])
            && paper_names_an_event(&e)
    })
}

/// Since industries (DEC-110) a works closes by stages (short time, a dated
/// notice, then the gates), so an early game lists the first stages.
fn plant_in_trouble_listed_early(seed: u64) -> bool {
    let mut e = small(seed);
    (0..8).any(|_| {
        end_turn(&mut e)
            && listed_with_a_chain(
                &e,
                &[
                    "event-plant-short-time",
                    "event-plant-threatened",
                    "event-plant-closed",
                ],
            )
    })
}

fn chamber_decides_a_law_early(seed: u64) -> bool {
    let mut e = small(seed);
    (0..4).any(|_| {
        end_turn(&mut e) && mandate_protocol::office_view(&e).is_some_and(|o| !o.decided.is_empty())
    })
}

/// The browser spec skips to the next session again at each stop (an
/// interrupt), ending a turn when no skip is offered.
fn skip_names_a_disaster_closure_or_election(seed: u64) -> bool {
    let mut e = small(seed);
    if !end_turn(&mut e) {
        return false;
    }
    (0..6).any(|_| {
        if !skip_next_session(&mut e) {
            end_turn(&mut e);
            return false;
        }
        skip_summary_view(&e).is_some_and(|s| {
            s.items.iter().any(|l| {
                l.event.is_some()
                    && (l.text_key.starts_with("skip-item-election-")
                        || l.text_key == "skip-item-disaster"
                        || l.text_key == "skip-item-plant-closure")
            })
        })
    })
}

fn law_lapses_in_first_skip(seed: u64) -> bool {
    let mut e = small(seed);
    if !(end_turn(&mut e) && skip_next_session(&mut e)) {
        return false;
    }
    skip_summary_view(&e).is_some_and(|s| {
        s.items.iter().any(|i| {
            i.text_key == "skip-item-law-expired"
                && i.args.get("policy_key").is_some_and(|k| !k.is_empty())
        })
    })
}

fn act_skip_spans_two_turns(seed: u64) -> bool {
    let mut e = small(seed);
    if !(end_turn(&mut e) && skip_next_session(&mut e)) {
        return false;
    }
    e.state()
        .act
        .last_skip
        .as_ref()
        .is_some_and(|s| s.turns >= 2)
}

/// The time-skip spec's world: Skip, one turn in, plays on (since the
/// skip hands back the player's choices, 2026-12-15, a world with one due
/// in the first turn stops before it plays any).
fn first_skip_plays_a_turn_medium(seed: u64) -> bool {
    let mut e = world(seed, WorldSize::Medium);
    if !(end_turn(&mut e) && skip_next_session(&mut e)) {
        return false;
    }
    e.state()
        .act
        .last_skip
        .as_ref()
        .is_some_and(|s| s.turns >= 1)
}

fn councillor_and_regular_at_a_place(seed: u64) -> bool {
    let e = small(seed);
    let st = e.state();
    let council =
        mandate_sim::politics::body_members_at(&st.politics, Jurisdiction::town(town(&e)));
    let member = council
        .iter()
        .filter_map(|id| st.politics.get(*id))
        .any(|p| !p.is_player);
    member
        && st
            .world
            .places
            .iter()
            .filter(|p| p.municipality == town(&e))
            .any(|p| {
                let loc = Location::Place { place: p.id };
                let here = characters::ambient::stored_at(st, e.content(), loc);
                characters::ambient::regulars_at(&st.politics, st, loc)
                    .into_iter()
                    .any(|c| {
                        characters::profile(&st.politics, &st.world, c)
                            .is_some_and(|x| x.place == Some(p.id))
                            && here.contains(&c)
                    })
            })
}

fn plant_closure_crisis_starts_clean(seed: u64) -> bool {
    let mut e = small(seed);
    let m = town(&e).index();
    let Some(industry) = e.state().politics.characters.towns[m].industry.clone() else {
        return false;
    };
    let crisis = |e: &Engine, k: &str| {
        e.state().politics.characters.towns[m]
            .crises
            .iter()
            .any(|x| x.kind == k)
    };
    if crisis(&e, "crisis.plant_closure") {
        return false;
    }
    let shock = e.apply(Command::LabSectorShock {
        municipality: m as u32,
        sector: industry,
        factor: 0.25,
        months: 10,
    });
    if shock.is_err() || e.apply(Command::AdvanceDays { days: 240 }).is_err() {
        return false;
    }
    if !crisis(&e, "crisis.plant_closure") {
        return false;
    }
    e.apply(Command::AdvanceDays { days: 3 * 365 }).is_ok()
        && !crisis(&e, "crisis.plant_closure")
        && !crisis(&e, "crisis.disaster_recovery")
}

fn fresh_colleague_and_bill_before_council(seed: u64) -> bool {
    let e = small(seed);
    let st = e.state();
    let Some(pl) = st.player.as_ref() else {
        return false;
    };
    let Some(me) = characters::player_character(st) else {
        return false;
    };
    let at = Jurisdiction::town(pl.home());
    let members = mandate_sim::politics::body_members_at(&st.politics, at);
    st.policy
        .instances
        .iter()
        .filter(|p| {
            p.jurisdiction == pl.home().0
                && p.status == mandate_sim::policy::PolicyStatus::UnderConsideration
        })
        .any(|p| {
            members.iter().any(|id| {
                *id != pl.politician
                    && st
                        .politics
                        .characters
                        .edge(st.politics.get(*id).unwrap().character, me)
                        .is_none()
                    && !mandate_sim::actions::lobbying::settled(st, *id, p.id.0)
            })
        })
}

fn executive_post_open_to_file_for(seed: u64) -> bool {
    let e = small(seed);
    let Some(cv) = campaign_view(&e) else {
        return false;
    };
    cv.nominations
        .iter()
        .find(|n| n.post.kind == PostKindDto::Office)
        .is_some_and(|n| n.open && !n.held && campaign::fileable(&e, &n.post).is_some())
}

fn town_with_a_factory(seed: u64) -> bool {
    place_in(&small(seed), PlaceKind::Factory)
}

fn town_with_the_round_ten_rooms(seed: u64) -> bool {
    let e = small(seed);
    [
        PlaceKind::Factory,
        PlaceKind::Mill,
        PlaceKind::Mine,
        PlaceKind::Quarry,
        PlaceKind::OilField,
        PlaceKind::Port,
    ]
    .into_iter()
    .any(|k| place_in(&e, k))
        && [
            PlaceKind::Clinic,
            PlaceKind::School,
            PlaceKind::BusinessAssociation,
        ]
        .into_iter()
        .all(|k| place_in(&e, k))
}

fn regional_capital_medium(seed: u64) -> bool {
    place_in(&world(seed, WorldSize::Medium), PlaceKind::RegionalAssembly)
}

fn place_in(e: &Engine, kind: PlaceKind) -> bool {
    let st = e.state();
    let Some(pl) = st.player.as_ref() else {
        return false;
    };
    st.world.municipalities[pl.home().index()]
        .places
        .iter()
        .any(|p| st.world.places[p.index()].kind == kind)
}

/// Turns taken (at most four) until something is offered, as the browser
/// spec does.
fn turns_until_an_offer(e: &mut Engine) {
    for _ in 0..4 {
        if e.state()
            .asks
            .asks
            .iter()
            .any(|a| a.status == AskStatus::Offered)
        {
            break;
        }
        end_turn(e);
    }
}

fn ask_town_hall_and_another_offered(seed: u64) -> bool {
    let mut e = small(seed);
    turns_until_an_offer(&mut e);
    offered(&e, "ask.town_hall_here")
        && e.state()
            .asks
            .asks
            .iter()
            .any(|a| a.status == AskStatus::Offered && a.template.as_str() != "ask.town_hall_here")
}

fn introduction_ask_offered_early(seed: u64) -> bool {
    let mut e = small(seed);
    for _ in 0..4 {
        if offered(&e, "ask.introduce_me") {
            break;
        }
        end_turn(&mut e);
    }
    // The official agrees above an opinion of -10 of the player (the ask's
    // replies, `content/base/asks/asks.jsonc`).
    let st = e.state();
    let me = characters::player_character(st);
    st.asks.asks.iter().any(|a| {
        a.template.as_str() == "ask.introduce_me"
            && a.status == AskStatus::Offered
            && a.cast.iter().any(|c| {
                c.role == "official"
                    && match (c.actor, me) {
                        (mandate_sim::narrative::Actor::Person { id }, Some(me)) => {
                            characters::opinion(&st.politics, id, me) >= -10.0
                        }
                        _ => false,
                    }
            })
    })
}

/// Turns the street-dressing spec (`web/e2e/fault-cues.spec.ts`) ends at most.
pub const FAULT_CYCLE_TURNS: usize = 10;
const FAULT_CYCLE_NEEDS: &str = "a small idle world where one fault on the player's town's streets is seen at the end of a turn open, being repaired and repaired, within 10 turns, and no turn shows two faults on one spot (the street draws one cue a spot)";

/// The statuses each fault of the player's town shows at the end of each
/// turn, as the town's state view (what the street dresses) has them.
/// Nothing when a turn shows two faults on one spot (a new one where a
/// repaired one still shows, 2026-12-22): the street draws one cue there,
/// and the spec waits for every fault's.
pub fn fault_statuses_by_turn(seed: u64, turns: usize) -> Vec<Vec<(u32, String)>> {
    let mut e = small(seed);
    let id = town(&e).0;
    let mut out = Vec::new();
    for _ in 0..turns {
        if !end_turn(&mut e) {
            break;
        }
        let faults = mandate_protocol::town::town_state_view(&e, id)
            .map(|v| v.faults)
            .unwrap_or_default();
        let mut spots = std::collections::BTreeSet::new();
        for f in &faults {
            if !spots.insert(format!("{} {:?}", f.neighborhood, f.spot)) {
                return Vec::new();
            }
        }
        out.push(faults.into_iter().map(|f| (f.id, f.status)).collect());
    }
    out
}

fn fault_seen_open_repairing_and_fixed(seed: u64) -> bool {
    let seen = fault_statuses_by_turn(seed, FAULT_CYCLE_TURNS);
    let mut by_fault: std::collections::BTreeMap<u32, Vec<String>> = Default::default();
    for turn in &seen {
        for (id, status) in turn {
            let s = by_fault.entry(*id).or_default();
            if !s.contains(status) {
                s.push(status.clone());
            }
        }
    }
    by_fault.values().any(|s| s.len() == 3)
}

fn promises_reachable_by_skipping(seed: u64) -> bool {
    let mut e = small(seed);
    let can_promise = |e: &Engine| pocket_view(e).is_some_and(|p| p.can_promise);
    for _ in 0..6 {
        if can_promise(&e) {
            return true;
        }
        let has_campaign = mandate_sim::skip::targets(e.state(), e.content())
            .iter()
            .any(|t| t.target == SkipTargetKind::Campaign);
        let moved = if has_campaign {
            e.apply(Command::Skip {
                target: SkipTargetKind::Campaign,
                limit: None,
            })
            .is_ok()
        } else {
            end_turn(&mut e)
        };
        if !moved {
            return false;
        }
    }
    can_promise(&e)
}

fn player_race_for_the_executive_within_30_turns(seed: u64) -> bool {
    let mut e = world(seed, WorldSize::Medium);
    // The chamber shows the signer's lean on a bill awaiting a vote.
    if !mandate_protocol::office_view(&e).is_some_and(|o| {
        o.bills
            .iter()
            .any(|b| b.signer.is_some() && b.next_vote.is_some())
    }) {
        return false;
    }
    let Some(cv) = campaign_view(&e) else {
        return false;
    };
    let Some(post) = cv
        .nominations
        .iter()
        // A plain run, not a challenge to a holder of the player's party
        // (2026-12-16: the spec files for it as "Run for").
        .find(|n| n.post.kind == PostKindDto::Office && n.primary.is_none())
        .and_then(|n| campaign::fileable(&e, &n.post))
    else {
        return false;
    };
    let cmd = e.route(PlayerCommand::File {
        filing: Filing::Stand { post },
    });
    if e.apply(cmd).is_err() {
        return false;
    }
    for _ in 0..30 {
        if campaign_view(&e).is_some_and(|c| {
            c.races
                .iter()
                .any(|r| r.is_player_race && r.post.kind == PostKindDto::Office)
        }) {
            return true;
        }
        if !end_turn(&mut e) {
            return false;
        }
    }
    false
}

fn own_law_on_the_record_within_24_turns(seed: u64) -> bool {
    let mut e = small(seed);
    let Some(params) = content()
        .policies
        .get("policy.affordable_housing")
        .map(|t| t.params.iter().map(|p| (p.id.clone(), p.default)).collect())
    else {
        return false;
    };
    let draft = e.route(PlayerCommand::DraftPolicy {
        template: "policy.affordable_housing".into(),
        params,
    });
    let Some(id) = e
        .apply(draft)
        .ok()
        .and_then(|r| r.result)
        .and_then(|r| r.created)
    else {
        return false;
    };
    let introduce = e.route(PlayerCommand::IntroducePolicy { policy: id });
    if e.apply(introduce).is_err() {
        return false;
    }
    for _ in 0..24 {
        if e.state().act.over() || !end_turn(&mut e) {
            return false;
        }
        if pocket_view(&e).is_some_and(|p| {
            p.record_laws
                .iter()
                .any(|l| l.id == id && l.per_month > 0.0)
        }) {
            return true;
        }
    }
    false
}

fn primary_for_the_executive_within_30_turns(seed: u64) -> bool {
    let mut e = small(seed);
    let Some(cv) = campaign_view(&e) else {
        return false;
    };
    let Some(post) = cv
        .nominations
        .iter()
        .find(|n| n.post.kind == PostKindDto::Office && n.open && n.primary.is_some())
        .and_then(|n| campaign::fileable(&e, &n.post))
    else {
        return false;
    };
    let cmd = e.route(PlayerCommand::File {
        filing: Filing::Stand { post },
    });
    if e.apply(cmd).is_err() {
        return false;
    }
    for _ in 0..30 {
        if e.state()
            .events
            .iter()
            .any(|ev| matches!(ev.kind, mandate_sim::events::EventKind::PrimaryHeld { .. }))
        {
            return true;
        }
        if !e.state().politics.elections.races.is_empty() || !end_turn(&mut e) {
            return false;
        }
    }
    false
}

/// Go where the engine says `person` is, unless they are here.
fn find(e: &mut Engine, person: CharacterId) {
    if !talk::can_talk(e.state(), e.content(), person)
        && let Some(l) = characters::routines::whereabouts(e.state(), e.content(), person)
    {
        let _ = e.apply(Command::Player(PlayerCommand::MoveTo { location: l }));
    }
}

fn say(e: &mut Engine, person: CharacterId, topic: &str) -> Option<talk::Exchange> {
    find(e, person);
    let r = e
        .apply(Command::Player(PlayerCommand::Talk {
            to: TalkTarget::Person { person },
            topic: topic.into(),
            about: None,
            late_night: false,
        }))
        .ok()?
        .result?;
    let id = talk::ExchangeId(r.created?);
    e.state().player.as_ref()?.talk.exchange(id).cloned()
}

fn notebook_talk_reply_has_an_outcome(seed: u64) -> bool {
    let mut e = small(seed);
    // The first key figure the Notebook lists: the town's executive, else
    // the first member of the council (the player left out).
    let st = e.state();
    let at = Jurisdiction::town(town(&e));
    let figure = mandate_sim::politics::office_holders_at(&st.politics, at)
        .into_iter()
        .chain(mandate_sim::politics::body_members_at(&st.politics, at))
        .filter_map(|p| st.politics.get(p))
        .find(|p| !p.is_player)
        .map(|p| p.character);
    let Some(figure) = figure else {
        return false;
    };
    say(&mut e, figure, "topic.who_runs").is_some_and(|x| !x.parts.is_empty())
}

const GOSSIP_NEEDS: &str = "the Notebook's key figures as listed at the start, each asked \"What's on your mind?\" twice in turn until the next one is offered a piece of gossip to pass on (within the first four), with time left to talk to them where they are";

/// [`GOSSIP_NEEDS`]: the key figures as the Notebook lists them at the
/// start (People, "In office", by character id), and the index of the one
/// first offered gossip.
pub fn gossip_to_pass_on_at(seed: u64) -> Option<(Engine, Vec<CharacterId>, usize)> {
    let mut e = small(seed);
    let figures: Vec<CharacterId> = mandate_protocol::people_view(&e)?
        .rows
        .iter()
        .filter(|r| r.group == mandate_protocol::PersonGroup::Office)
        .map(|r| CharacterId(r.id))
        .collect();
    for i in 0..figures.len().min(4).saturating_sub(1) {
        // Asked twice: a worry or an ask of theirs comes first.
        say(&mut e, figures[i], "topic.open")?;
        say(&mut e, figures[i], "topic.open")?;
        let next = figures[i + 1];
        if !mandate_sim::actions::gossip::pieces(e.state(), e.content(), next).is_empty() {
            // Gone to them, the player still has the time to talk (the
            // browser walks there; 2026-12-16, seed 36 ran out of time).
            find(&mut e, next);
            let open = talk::check(e.state(), e.content(), next, "topic.open", None, false);
            return open.is_ok().then_some((e, figures, i + 1));
        }
    }
    None
}

fn gossip_to_pass_on(seed: u64) -> bool {
    gossip_to_pass_on_at(seed).is_some()
}

fn set_traits(e: &mut Engine, who: CharacterId, traits: &[&str], boldness: f32, warmth: f32) {
    e.setup(|st| {
        let c = st.politics.characters.get_mut(who).unwrap();
        c.traits = traits.iter().map(|t| t.to_string()).collect();
        c.boldness = boldness;
        c.warmth = warmth;
    });
}

fn voices_close_unequally(seed: u64) -> bool {
    let mut e = small(seed);
    let rival = e.state().politics.characters.towns[town(&e).index()].rival;
    let at = Jurisdiction::town(town(&e));
    let people: Vec<CharacterId> = mandate_sim::politics::body_members_at(&e.state().politics, at)
        .into_iter()
        .filter_map(|p| e.state().politics.get(p))
        .filter(|p| !p.is_player)
        .map(|p| p.character)
        .filter(|c| Some(*c) != rival)
        .collect();
    if people.len() < 2 {
        return false;
    }
    let (smooth, flat) = (people[0], people[1]);
    find(&mut e, smooth);
    set_traits(&mut e, smooth, &["trait.charmer"], 0.3, 0.6);
    set_traits(&mut e, flat, &[], 0.3, 0.6);
    let mut closers: [Vec<String>; 2] = [Vec::new(), Vec::new()];
    for turn in 0..12 {
        for (i, s) in [smooth, flat].into_iter().enumerate() {
            let topic = ["topic.worries", "topic.who_runs", "topic.small_talk"][turn % 3];
            let Some(x) = say(&mut e, s, topic) else {
                return false;
            };
            closers[i].extend(
                x.parts
                    .iter()
                    .filter(|p| p.part == TalkPart::Closer)
                    .map(|p| p.line.clone()),
            );
        }
        if !end_turn(&mut e) {
            return false;
        }
    }
    !closers[0].is_empty()
        && !closers[1].is_empty()
        && closers[0]
            .iter()
            .all(|l| l.starts_with("line.close.smooth."))
        && closers[1]
            .iter()
            .all(|l| l.starts_with("line.close.plain."))
        && closers[0].len() > closers[1].len()
}

fn town_worry_readings_differ(seed: u64) -> bool {
    use mandate_content::condition::Worry;
    use mandate_sim::concerns::{self, Scope};
    let c = content();
    let mut e = small(seed);
    for _ in 0..3 {
        if !end_turn(&mut e) {
            return false;
        }
    }
    let st = e.state();
    let Some(home) = mandate_sim::player::home(st) else {
        return false;
    };
    let felt = mandate_protocol::concerns_for(st, &c, Scope::town(home));
    let measured = concerns::ranked(
        &st.population,
        &c,
        &st.world,
        Scope::town(home),
        Worry::Measured,
    );
    let Some((first, _)) = concerns::top(&measured, 1).next() else {
        return false;
    };
    felt.first()
        .is_some_and(|x| x.name_key != c.concerns[first].name_key)
}

/// The first place of `kind` the Notebook's Places tab shows as a button
/// with every neighbourhood open (`PlaceList`; the specs' `showPlaces`):
/// the places that matter now, by the engine's rank, then each
/// neighbourhood's places with something to do.
fn first_listed(e: &Engine, kind: &str) -> Option<mandate_protocol::LocationDto> {
    let v = mandate_protocol::town_places_view(e)?;
    let all: Vec<&mandate_protocol::SpotView> =
        v.neighborhoods.iter().flat_map(|h| &h.spots).collect();
    let mut now: Vec<&mandate_protocol::SpotView> =
        all.iter().copied().filter(|s| !s.now.is_empty()).collect();
    now.sort_by_key(|s| s.rank);
    let doing =
        |s: &mandate_protocol::SpotView| s.actions.len() + s.services.len() + s.verbs.len() > 0;
    let rest = all.iter().copied().filter(|s| s.now.is_empty() && doing(s));
    now.into_iter()
        .chain(rest)
        .find(|s| s.location.kind_key == kind)
        .map(|s| s.location.location)
}

/// Go to the first `kind` the Places tab lists and return whom its panel
/// offers to talk to first (`PlacePanel`'s people; none in the chamber while
/// its members are the whip list).
fn first_to_talk_at(e: &mut Engine, kind: &str) -> Option<TalkTarget> {
    let loc = first_listed(e, kind)?;
    e.apply(Command::Player(PlayerCommand::MoveTo {
        location: loc.to_sim(),
    }))
    .ok()?;
    let v = mandate_protocol::place_panel_view(e, loc)?;
    if v.here && v.services.iter().any(|s| s == "whip_exact") {
        return None;
    }
    v.people.iter().find_map(|p| match (p.id, p.ambient_slot) {
        (Some(id), _) => Some(TalkTarget::Person {
            person: CharacterId(id),
        }),
        (None, Some(slot)) if v.here => Some(TalkTarget::Ambient { slot }),
        _ => None,
    })
}

/// E9: five turns idle, then the first diner's first person to talk to,
/// asked what they've heard, tells a secret.
fn secret_told_at_the_diner(seed: u64) -> bool {
    let mut e = small(seed);
    for _ in 0..5 {
        if !end_turn(&mut e) {
            return false;
        }
    }
    let Some(TalkTarget::Person { person }) = first_to_talk_at(&mut e, "diner") else {
        return false;
    };
    if mandate_sim::actions::secrets::would_tell(e.state(), e.content(), person).is_none() {
        return false;
    }
    e.apply(Command::Player(PlayerCommand::Talk {
        to: TalkTarget::Person { person },
        topic: mandate_sim::actions::secrets::ask_id(),
        about: None,
        late_night: false,
    }))
    .is_ok()
}

fn worries_noted_at_a_place(seed: u64) -> bool {
    let mut e = world(seed, WorldSize::Medium);
    let to = match first_to_talk_at(&mut e, "council_chamber") {
        Some(t) => Some(t),
        None => first_to_talk_at(&mut e, "diner"),
    };
    let Some(to) = to else {
        return false;
    };
    let Ok(r) = e.apply(Command::Player(PlayerCommand::Talk {
        to,
        topic: "topic.worries".into(),
        about: None,
        late_night: false,
    })) else {
        return false;
    };
    let Some(id) = r.result.and_then(|r| r.created) else {
        return false;
    };
    e.state()
        .player
        .as_ref()
        .and_then(|p| p.talk.exchange(talk::ExchangeId(id)))
        .is_some_and(|x| !x.learned.is_empty())
}

fn proposal_at_the_desk_and_the_mine(seed: u64) -> bool {
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() {
        return false;
    }
    for _ in 0..6 {
        if !end_turn(&mut e) {
            return false;
        }
    }
    let Some(hall) = first_listed(&e, "town_hall") else {
        return false;
    };
    if e.apply(Command::Player(PlayerCommand::MoveTo {
        location: hall.to_sim(),
    }))
    .is_err()
    {
        return false;
    }
    let desk = mandate_protocol::office_view(&e).is_some_and(|o| {
        o.proposals.iter().any(|p| {
            p.level != mandate_protocol::KnowledgeLevelDto::Heard && !p.sponsors.is_empty()
        })
    });
    let Some(mine) = first_listed(&e, "mine") else {
        return false;
    };
    if !desk
        || e.apply(Command::Player(PlayerCommand::MoveTo {
            location: mine.to_sim(),
        }))
        .is_err()
    {
        return false;
    }
    mandate_protocol::place_panel_view(&e, mine).is_some_and(|v| !v.proposals_here.is_empty())
}

/// The unrendered-text guard's world (`mandate-wasm/tests/unrendered_text.rs`):
/// a family proposal the player may draft at the town hall within four
/// turns, whose name takes arguments.
fn family_bill_with_slots(seed: u64) -> bool {
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() {
        return false;
    }
    let ph = mandate_content::validate::fluent_placeholders(&e.content().locale_text("en"));
    for turn in 0..4 {
        if turn > 0 && !end_turn(&mut e) {
            return false;
        }
        let Some(hall) = first_listed(&e, "town_hall") else {
            return false;
        };
        if e.apply(Command::Player(PlayerCommand::MoveTo {
            location: hall.to_sim(),
        }))
        .is_err()
        {
            return false;
        }
        let found = mandate_protocol::office_view(&e).is_some_and(|o| {
            o.proposals
                .iter()
                .any(|p| p.can_draft && ph.get(&p.name_key).is_some_and(|v| !v.is_empty()))
        });
        if found {
            return true;
        }
    }
    false
}

/// As `fiscal.spec.ts` plays it: six turns in, at the town hall, a desk
/// proposal known past hearsay whose sheet (its preview at the defaults)
/// carries this year's budget room (DEC-115).
fn proposal_with_budget_room_at_the_desk(seed: u64) -> bool {
    let mut e = small(seed);
    if e.set_knowledge_start(None, true).is_err() {
        return false;
    }
    for _ in 0..6 {
        if !end_turn(&mut e) {
            return false;
        }
    }
    let Some(hall) = first_listed(&e, "town_hall") else {
        return false;
    };
    if e.apply(Command::Player(PlayerCommand::MoveTo {
        location: hall.to_sim(),
    }))
    .is_err()
    {
        return false;
    }
    mandate_protocol::office_view(&e).is_some_and(|o| {
        o.proposals
            .iter()
            .filter(|p| p.level != mandate_protocol::KnowledgeLevelDto::Heard)
            .any(|p| {
                mandate_protocol::policy_preview_of(&e, "", &[], Some(p.id), &[])
                    .and_then(|v| v.impact)
                    .is_some_and(|i| i.cost.room.is_some())
            })
    })
}
