//! Vote on impact, tasks 4 and 8 (`IMPACT_ESTIMATE.md` §4, §8, §10;
//! DEC-111 decisions 6 and 7):
//!
//! - sizes are earned: no figure reaches a view below its level, and the
//!   true range lies inside every range shown (`known` widens it by half and
//!   rounds outwards to one significant figure, `detailed` to two);
//! - where the level comes from: the members' papers, the statistician's
//!   note at the town hall (dated, kept), the claims heard as a bill is
//!   tabled;
//! - claims: made as a bill is tabled, scored against the law's account at
//!   their horizon, the score an event on the bill's thread whose "Why?"
//!   carries the account;
//! - a family option's preview and an arc's decision option carry an
//!   estimate;
//! - the K6 guard: an omniscient and a default player with the same
//!   commands live in one world.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::*;
use mandate_sim::actions::PlayerCommand;
use mandate_sim::events::EventKind;
use mandate_sim::narrative::{Actor, CastEntry, Decision, DecisionId, DecisionStatus, Weight};
use mandate_sim::places::Location;
use mandate_sim::player::knowledge::{self as k, Level};
use mandate_sim::policy::impact::{self, HORIZONS};
use mandate_sim::policy::{PolicyInstanceId, PolicyStatus, claims};
use mandate_sim::scheduler::Reads;
use mandate_sim::world::PlaceKind;
use mandate_sim::{Command, Engine};
use mandate_testkit::{self as kit, no_arcs, world};

const SEED: u64 = 31;

/// A shown line's range, signed (`None` in words).
fn signed(l: &ImpactLine) -> Option<(f64, f64)> {
    let lo = l.lo?;
    let hi = l.hi.unwrap_or(lo);
    Some(if l.direction == "down" {
        (-hi, -lo)
    } else {
        (lo, hi)
    })
}

fn knows(level: Level) -> Knows {
    Knows {
        level,
        source: "papers",
        on: None,
        claims: Vec::new(),
    }
}

/// Every standard template's estimate at home, at its defaults and at its
/// sliders' highest.
fn estimates(e: &Engine) -> Vec<(String, impact::Estimate)> {
    let st = e.state();
    let c = e.content();
    let r = Reads::of_state(st, c);
    let home = kit::home(e);
    let mut out = Vec::new();
    for t in c
        .policies
        .values()
        .filter(|t| !t.retired && t.tier == mandate_content::TierKey::Local)
    {
        for top in [false, true] {
            let params = t
                .params
                .iter()
                .map(|p| (p.id.clone(), if top { p.max } else { p.default }))
                .collect();
            let p = mandate_sim::policy::probe(t, home.0, &params);
            if let Some(est) = impact::estimate_for(&r, &st.policy, &p) {
                out.push((t.id.clone(), est));
            }
        }
    }
    out
}

#[test]
fn no_figure_below_its_level_and_the_truth_inside_every_range() {
    let c = no_arcs();
    let e = world(&c, SEED);
    let st = e.state();
    let all = estimates(&e);
    assert!(all.len() >= 10, "{} estimates", all.len());
    let mut sized = 0;
    for (id, est) in &all {
        let views: Vec<ImpactView> = [Level::Unknown, Level::Heard, Level::Known, Level::Detailed]
            .into_iter()
            .map(|l| impact_view(st, &c, est, knows(l)))
            .collect();
        for (n, v) in views.iter().enumerate() {
            // The cost, when and who are never gated.
            assert_eq!(v.cost, views[3].cost, "{id}");
            assert_eq!(v.when, views[3].when, "{id}");
            assert_eq!(v.groups, views[3].groups, "{id}");
            assert_eq!(v.lines.len(), views[3].lines.len(), "{id}");
            for (l, full) in v.lines.iter().zip(&views[3].lines) {
                // The direction of every effect is never gated.
                assert_eq!((&l.key, &l.direction), (&full.key, &full.direction), "{id}");
                if n < 2 {
                    assert!(
                        l.lo.is_none() && l.hi.is_none(),
                        "{id}: a size at level {n}: {l:?}"
                    );
                    assert_eq!(l.form, "words", "{id}");
                }
            }
            assert_eq!(v.sureness, ["none", "none", "rough", "fair"][n], "{id}");
        }
        // The truth inside every range shown: the estimate's own range in
        // the note's, and the note's in the papers'.
        for (h, months) in HORIZONS.iter().enumerate() {
            for o in &est.outcomes {
                let sector_key = o
                    .sector
                    .as_ref()
                    .map(|s| c.sector(s).map(|s| s.name_key.clone()).unwrap_or_default());
                let find = |v: &ImpactView| {
                    let same: Vec<&ImpactLine> = v
                        .lines
                        .iter()
                        .filter(|l| {
                            l.outcome == o.outcome.key()
                                && l.horizon_months == *months
                                && l.args.get("sector_key") == sector_key.as_ref()
                        })
                        .collect();
                    assert_eq!(same.len(), 1, "{id}: {} at {months}", o.outcome.key());
                    same[0].clone()
                };
                let r = o.at[h];
                let (known, detailed) = (find(&views[2]), find(&views[3]));
                if let Some((a, b)) = signed(&detailed) {
                    sized += 1;
                    assert!(
                        a <= r.lo + 1e-9 && b >= r.hi - 1e-9,
                        "{id}: {r:?} outside {detailed:?}"
                    );
                }
                if let Some((a, b)) = signed(&known) {
                    assert!(
                        a <= r.lo + 1e-9 && b >= r.hi - 1e-9,
                        "{id}: {r:?} outside {known:?}"
                    );
                    let (x, y) = signed(&detailed).expect("the note sizes what the papers do");
                    assert!(
                        a <= x && b >= y,
                        "{id}: the papers' {known:?} inside the note's {detailed:?}"
                    );
                    // One significant figure.
                    for v in [known.lo, known.hi].into_iter().flatten() {
                        let digits = format!("{v:e}");
                        let mantissa = digits.split('e').next().unwrap();
                        assert!(
                            !mantissa.contains('.'),
                            "{id}: {v} has more than one figure"
                        );
                    }
                }
            }
        }
    }
    // Most outcome ranges are too wide to size (said in words); some are not.
    assert!(sized > 0, "no range sized at the note");
}

fn town_hall(e: &Engine) -> mandate_sim::world::PlaceId {
    let st = e.state();
    let town = kit::home(e);
    st.world
        .places
        .iter()
        .find(|p| p.municipality == town && p.kind == PlaceKind::TownHall)
        .map(|p| p.id)
        .unwrap()
}

fn bill_view_of(e: &Engine, id: u32) -> BillView {
    office_view(e)
        .unwrap()
        .bills
        .into_iter()
        .find(|b| b.id == id)
        .unwrap()
}

fn draft(e: &mut Engine, template: &str) -> u32 {
    e.apply(e.route(PlayerCommand::DraftPolicy {
        template: template.into(),
        params: Default::default(),
    }))
    .unwrap()
    .result
    .unwrap()
    .created
    .unwrap()
}

#[test]
fn the_level_comes_from_the_note_the_papers_and_the_claims() {
    let c = no_arcs();
    let mut e = world(&c, SEED);
    let id = draft(&mut e, "policy.affordable_housing");
    // At the town hall, drafting: the statistician's note, today.
    let v = bill_view_of(&e, id).impact.unwrap();
    assert_eq!(v.level, KnowledgeLevelDto::Detailed);
    assert_eq!(v.source.key, "impact-source-note");
    assert!(v.lines.iter().any(|l| l.lo.is_some()));
    // Away from it, the note read on arrival is kept, dated.
    e.apply(Command::Player(PlayerCommand::MoveTo {
        location: Location::Home,
    }))
    .unwrap();
    let p = e.state().policy.get(PolicyInstanceId(id)).unwrap().clone();
    let subject = k::bill_impact(&p);
    assert_eq!(k::knows(e.state(), &subject), Level::Detailed);
    let v = bill_view_of(&e, id).impact.unwrap();
    assert_eq!(
        (v.level, v.sureness.as_str()),
        (KnowledgeLevelDto::Detailed, "fair")
    );
    assert_eq!(v.source.key, "impact-source-note");
    // Without the note, a member has the papers: rough.
    let forget = |e: &mut Engine, s: &k::Subject| {
        let s = s.clone();
        e.setup(move |st| {
            st.player.as_mut().unwrap().knowledge.entries.remove(&s);
        });
    };
    forget(&mut e, &subject);
    let v = bill_view_of(&e, id).impact.unwrap();
    assert_eq!(
        (v.level, v.sureness.as_str()),
        (KnowledgeLevelDto::Known, "rough")
    );
    assert_eq!(v.source.key, "impact-source-papers");
    // Tabled: the claims are made, and the player hears them.
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: id }))
        .unwrap();
    e.apply(Command::Player(PlayerCommand::MoveTo {
        location: Location::Home,
    }))
    .unwrap();
    kit::end_turn(&mut e);
    let made = e
        .state()
        .policy
        .get(PolicyInstanceId(id))
        .unwrap()
        .claims
        .clone()
        .expect("claims made as it was tabled");
    assert!(!made.is_empty());
    assert!(made.iter().all(|c| c.outcome == "homes"), "{made:?}");
    assert!(k::knows(e.state(), &subject) >= Level::Heard);
    // A player out of office, who has only heard the claims: words, and
    // the claims in their makers' names.
    forget(&mut e, &subject);
    e.setup(|st| {
        let me = st.player.as_ref().unwrap().politician;
        let home = st.player.as_ref().unwrap().home();
        let at = st
            .politics
            .politicians
            .iter()
            .position(|p| p.id == me)
            .unwrap();
        st.politics.politicians[at].role = mandate_sim::politics::Role::Private { home };
        let on = st.calendar.date;
        st.player.as_mut().unwrap().knowledge.learn(
            subject.clone(),
            Level::Heard,
            on,
            k::Source::Lab,
        );
    });
    let v = bill_view_of(&e, id).impact.unwrap();
    assert_eq!(
        (v.level, v.sureness.as_str()),
        (KnowledgeLevelDto::Heard, "none")
    );
    assert!(v.lines.iter().all(|l| l.lo.is_none() && l.hi.is_none()));
    assert_eq!(v.claims.len(), made.len());
    for cv in &v.claims {
        assert!(cv.who.key.starts_with("impact-who-"), "{cv:?}");
        assert_eq!(cv.line.outcome, "homes");
        assert!(cv.score.is_none());
    }
    // Nothing at all: no claims either.
    forget(&mut e, &subject);
    let v = bill_view_of(&e, id).impact.unwrap();
    assert_eq!(v.level, KnowledgeLevelDto::Unknown);
    assert!(v.claims.is_empty());
}

#[test]
fn claims_are_scored_against_the_account_and_why_shows_it() {
    let c = no_arcs();
    let mut e = world(&c, SEED);
    let id = draft(&mut e, "policy.affordable_housing");
    e.apply(e.route(PlayerCommand::IntroducePolicy { policy: id }))
        .unwrap();
    kit::end_turn(&mut e);
    // Pass it, as if a claim's horizon ago, with what it said then.
    let st = e.state();
    let p = st.policy.get(PolicyInstanceId(id)).unwrap().clone();
    let r = Reads::of_state(st, &c);
    let est = impact::estimate_for(&r, &st.policy, &p).unwrap();
    let frozen = est.freeze();
    let made = p.claims.clone().unwrap();
    let h = made[0].horizon as usize;
    let mid = frozen.outcomes["homes"][h][1] as f64 / 1000.0;
    let today = st.calendar.date;
    e.setup(move |st| {
        // The town's own law of the kind would be the newer one, and replace
        // this one (2026-12-23): it is over.
        let at = st.policy.instances[id as usize].jurisdiction;
        for q in st.policy.instances.iter_mut() {
            if q.active() && q.jurisdiction == at && q.template == "policy.affordable_housing" {
                q.status = PolicyStatus::Ended;
                q.end_reason = Some(mandate_sim::policy::EndReason::Expired);
            }
        }
        let p = &mut st.policy.instances[id as usize];
        p.status = PolicyStatus::InEffect;
        p.enacted_on = Some(mandate_core::SimDate(today.0 - HORIZONS[h] * 31));
        p.estimate = Some(frozen);
        p.ledger.insert("homes_added".into(), mid);
    });
    // To the next first of the month, when the laws book their month.
    while e.state().calendar.date.calendar().day != 2 {
        e.apply(Command::AdvanceDays { days: 1 }).unwrap();
    }
    let st = e.state();
    let p = st.policy.get(PolicyInstanceId(id)).unwrap();
    let claims_now = p.claims.clone().unwrap();
    let account = p.ledger["homes_added"];
    let frozen = p.estimate.clone().unwrap();
    for c in &claims_now {
        let s = c.score.expect("scored at its horizon");
        let want = claims::score_of(
            c,
            frozen.outcomes["homes"][h],
            (account * 1000.0).round() as i64,
        );
        assert_eq!(s, want, "{c:?}");
    }
    // A sponsor of perfect candour would claim the middle, and held up:
    // the figure is a pure function of the range and the side.
    let scored: Vec<_> = st
        .events
        .iter()
        .filter(|ev| matches!(ev.kind, EventKind::ClaimScored { policy, .. } if policy == id))
        .collect();
    assert_eq!(scored.len(), claims_now.len());
    let ev = scored[0];
    assert_eq!(
        mandate_sim::spine::thread(&ev.kind, ev.date).map(|t| t.0),
        Some(mandate_sim::spine::Thread::Bill(id))
    );
    // "Why?" on the score lays the account beside the chain.
    let why = why_view(&e, ev.id.0, None).unwrap();
    let account = why.account.expect("the law's account");
    assert_eq!(account.policy, id);
    assert!(account.rows.iter().any(|r| r.kind == "started"));
    assert!(account.rows.iter().any(|r| r.kind == "added"));
    assert_eq!(account.claims.len(), claims_now.len());
    assert!(account.claims.iter().all(|c| c.score.is_some()));
    assert!(
        account
            .claims
            .iter()
            .all(|c| c.key.starts_with("impact-claim-"))
    );
}

/// A pending decision injected for the test (an arc's beat whose option
/// drafts a bill: the budget hole's tax rise).
fn inject(e: &mut Engine, template: &str, cast: Vec<CastEntry>) -> DecisionId {
    let mut id = DecisionId(0);
    let template = template.to_string();
    e.setup(|st| {
        id = st.narrative.decision_ids.alloc();
        let date = st.calendar.date;
        st.narrative.decisions.push(Decision {
            arc: None,
            id,
            template,
            weight: Weight::Significant,
            cast,
            reasons: Vec::new(),
            facts: Vec::new(),
            opened: date,
            deadline: date.add_days(30),
            chapter: 0,
            relevance: 1.0,
            goal: None,
            place: None,
            status: DecisionStatus::Pending,
            resolution: None,
            about: None,
        });
    });
    id
}

#[test]
fn an_arc_option_and_a_family_option_carry_an_estimate() {
    let c = kit::only(&["arc.budget_round"]);
    let mut e = world(&c, SEED);
    let people: Vec<CastEntry> = {
        let st = e.state();
        let me = kit::me(&e);
        st.politics
            .politicians
            .iter()
            .filter(|p| p.character != me)
            .take(2)
            .zip(["proposer", "member"])
            .map(|(p, role)| CastEntry {
                role: role.into(),
                actor: Actor::Person { id: p.character },
            })
            .collect()
    };
    let id = inject(&mut e, "dilemma.budget_hole", people);
    let d = e
        .state()
        .narrative
        .decisions
        .iter()
        .find(|d| d.id == id)
        .unwrap()
        .clone();
    let v = decision_view(&e, &d).unwrap();
    let tax = v.options.iter().find(|o| o.id == "tax").unwrap();
    let impact = tax.impact.as_ref().expect("the tax rise's estimate");
    assert!(
        impact
            .lines
            .iter()
            .any(|l| l.key == "impact-target-tax-points")
    );
    // Options that only move opinions keep their chips alone.
    for o in v.options.iter().filter(|o| o.id != "tax") {
        assert!(o.impact.is_none(), "{}", o.id);
    }

    // A family proposal's options: every available option's package.
    let mut found = false;
    for seed in 1..40u64 {
        let mut e = world(&no_arcs(), seed);
        e.apply(Command::AdvanceDays { days: 62 }).unwrap();
        let open: Vec<u32> = {
            let st = e.state();
            let focus = st.focus();
            st.policy
                .families
                .instances
                .iter()
                .filter(|i| i.is_open() && focus.contains(&i.at))
                .map(|i| i.id.0)
                .collect()
        };
        let Some(pid) = open.first().copied() else {
            continue;
        };
        e.setup(|st| {
            let on = st.calendar.date;
            st.player.as_mut().unwrap().knowledge.learn(
                k::Subject::Proposal {
                    proposal: mandate_sim::policy::families::FamilyInstanceId(pid),
                },
                Level::Known,
                on,
                k::Source::Lab,
            );
        });
        let v = policy_preview_of(&e, "", &[], Some(pid), &[]).unwrap();
        let fam = v.family.unwrap();
        let options: Vec<_> = fam
            .axes
            .iter()
            .flat_map(|a| &a.options)
            .filter(|o| o.available)
            .collect();
        assert!(!options.is_empty());
        for o in options {
            let i = o
                .impact
                .as_ref()
                .unwrap_or_else(|| panic!("seed {seed}: {} has no estimate", o.id));
            // A member reads the papers: sized, roughly.
            assert_eq!(i.level, KnowledgeLevelDto::Known);
        }
        found = true;
        break;
    }
    assert!(
        found,
        "some world opens a proposal at home within two months"
    );
}

/// A played world, not an injected beat: seed 28 (small, the whole pack,
/// local knowledge) raises the plant layoffs arc, whose decision on turn 2
/// offers to back the workers with a bill (`web/e2e/impact-choices.spec.ts`
/// plays the same). Seed 31 until need-aware reactions (F7, 2026-12-11)
/// moved the worlds; 11 until the tuning pass of 2026-12-17 (party loyalty
/// capped) moved them again, to 16; 17 is the first after it since the
/// housing fix and the street repairs law (2026-12-22); 28 is the next since
/// a law's labour-supply effect counts once (2026-12-23).
#[test]
fn a_played_arc_decision_carries_its_bill_estimate() {
    let c = std::sync::Arc::new(kit::pack());
    let mut e = world(&c, 28);
    e.set_knowledge_start(None, true).unwrap();
    kit::end_turn(&mut e);
    let d = e
        .state()
        .narrative
        .decisions
        .iter()
        .find(|d| d.status == DecisionStatus::Pending && d.template == "dilemma.plant_layoffs")
        .expect("the layoffs decision waits on turn 2")
        .clone();
    assert!(d.arc.is_some());
    let v = decision_view(&e, &d).unwrap();
    let with: Vec<&str> = v
        .options
        .iter()
        .filter(|o| o.impact.is_some())
        .map(|o| o.id.as_str())
        .collect();
    assert_eq!(with, ["back_workers"]);
}

/// The state without the player's ledger.
fn world_of(e: &Engine) -> serde_json::Value {
    let mut v = serde_json::to_value(e.state()).unwrap();
    v.pointer_mut("/player")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("knowledge");
    v
}

/// The K6 guard (DEC-091) for the estimate's knowledge: with the same
/// commands (a bill drafted, tabled, the town hall visited, turns ended),
/// an omniscient player and a default one live in one world. Claims and
/// their scores are made whatever the player knows.
#[test]
fn an_omniscient_and_a_default_player_live_in_one_world() {
    let c = no_arcs();
    let mut a = world(&c, SEED);
    let mut lab = world(&c, SEED);
    lab.set_lab_omniscient(true);
    let hall = town_hall(&a);
    for e in [&mut a, &mut lab] {
        let id = draft(e, "policy.affordable_housing");
        e.apply(e.route(PlayerCommand::IntroducePolicy { policy: id }))
            .unwrap();
    }
    for turn in 0..30 {
        for e in [&mut a, &mut lab] {
            if turn % 3 == 0 {
                e.apply(Command::Player(PlayerCommand::MoveTo {
                    location: Location::Place { place: hall },
                }))
                .unwrap();
            }
            kit::end_turn(e);
        }
    }
    assert_eq!(world_of(&a), world_of(&lab));
    assert!(
        a.state()
            .policy
            .instances
            .iter()
            .any(|p| p.claims.is_some())
    );
    assert_ne!(
        a.state().player.as_ref().unwrap().knowledge,
        lab.state().player.as_ref().unwrap().knowledge
    );
}

/// Playtest 2026-12-15: an upzoning card said "Private builders may start
/// 50% more homes" over "No clear change in the number of homes". The card
/// reads from one estimate: a count whose result there reads "no clear
/// change" does not lead (it stays on the full sheet). Amended 2026-12-17
/// (a bill's numbers tell one story): a result that says why it shows
/// nothing yet (`none`: homes take time to finish) or leans the count's way
/// (`lean-up` for a count of more) agrees with it, and may sit beside it;
/// count and result are compared at the same horizon. Seed 33 from
/// 2026-12-17: the tuning pass (party loyalty capped) moved the worlds, and
/// no card in `SEED`'s leads with a count; 33 is the first after it where
/// one does.
#[test]
fn the_card_never_leads_with_a_count_its_result_says_is_flat() {
    let c = no_arcs();
    let e = world(&c, 33);
    let result_of = |key: &str| match key {
        "impact-target-homes-started" | "impact-target-extra-building" => Some("homes"),
        "impact-target-jobs-supported" | "impact-target-jobs-created" => Some("sector_jobs"),
        _ => None,
    };
    let mut checked = 0;
    for level in [Level::Heard, Level::Known, Level::Detailed] {
        for (id, est) in estimates(&e) {
            let v = impact_view(e.state(), e.content(), &est, knows(level));
            let lead: Vec<&ImpactLine> = v.lines.iter().filter(|l| l.lead).collect();
            for l in lead.iter().filter(|l| l.outcome == "target") {
                let Some(result) = result_of(&l.key) else {
                    continue;
                };
                checked += 1;
                let agrees =
                    |o: &&ImpactLine| o.form == "none" || o.form == format!("lean-{}", l.direction);
                assert!(
                    !lead.iter().any(|o| o.outcome == result
                        && o.horizon_months == l.horizon_months
                        && o.direction == "flat"
                        && !agrees(o)),
                    "{id}: the card leads with {} over a flat {result}",
                    l.key
                );
            }
        }
    }
    assert!(checked > 0, "some card leads with a count");
}
