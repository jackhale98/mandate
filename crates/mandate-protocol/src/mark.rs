//! The player's mark (M6 checklist, "The player's impact", item 3, "make
//! it visible"): what changed in a town because of the player, for the
//! career card and the turn's passage. Facts and Fluent keys only
//! (DEC-054): the change first, then the act behind it.
//!
//! **What counts as the player's act** (`mandate_sim::policy::backing`): a
//! law they sponsored or declared a vote for, enacted since they arrived;
//! a story whose run they did a beat of (or whose exit read a law they
//! backed) and whose exit the content credits (it has a Legacy line). A
//! beat is credited for the whole run: the Legacy record notes the run as
//! it reads the turn (`ActState::hands`), after which the log may forget
//! the beat (`backing::had_hand`).
//!
//! **What is measured** is only what the engine keeps for the law or the
//! story, never a counterfactual (the twin-world comparison of `lab
//! impact-report` is too costly at run time and is not computed):
//!
//! - `homes`: a homes programme's own starts (its ledger's exact
//!   `homes_started`), in the district its `area` names (DEC-116: an area
//!   builds there), else across the town;
//! - `works`: a works the law builds, by its stage (open, being built,
//!   approved), in its neighbourhood; a stalled or abandoned one is not
//!   credited;
//! - `rent`: a rent cap in force, and the households of the town it holds
//!   (the town's rent is one market, DEC-019);
//! - `grants`: a street-trade subsidy being paid, and the open businesses
//!   of that trade where it applies;
//! - `story`: a story's exit, by its headline (its cause the law of the
//!   player's that the exit read, else their part in it);
//! - `law`: a law with nothing of the above to count says what it does
//!   (its name and description), never what it caused.
//!
//! **Which lines**: the card takes the run's [`CARD_LINES`] first by
//! rank (a story's exit and an opened works, then counts by size, then
//! works under way, then laws that say what they do; ties to the most
//! recent). The passage takes the turn just played's [`PASSAGE_LINES`]
//! first: a law enacted in it, a works opened, a story ended, a homes
//! programme passing its first home or another hundred.

use crate::{DateView, TextView};
use mandate_content::{MechanismDef, SectorDriver};
use mandate_core::SimDate;
use mandate_core::StableSort;
use mandate_core::time::Cadence;
use mandate_sim::Engine;
use mandate_sim::arcs::cast::jurisdiction_name;
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::policy::backing::{self, Backing};
use mandate_sim::policy::works::WorksStage;
use mandate_sim::policy::{PolicyInstance, PolicyStatus, impact, rent_cap_of, resolve};
use mandate_sim::world::NeighborhoodId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Lines the career card shows at most.
pub const CARD_LINES: usize = 4;
/// Lines the turn's passage shows at most.
pub const PASSAGE_LINES: usize = 3;
/// A homes programme is news in the passage as its starts pass each
/// multiple of this (and its first home).
pub const HOMES_STEP: f64 = 100.0;

/// The kinds of line.
pub const MARK_LINE_HOMES: &str = "homes";
pub const MARK_LINE_WORKS: &str = "works";
pub const MARK_LINE_RENT: &str = "rent";
pub const MARK_LINE_GRANTS: &str = "grants";
pub const MARK_LINE_STORY: &str = "story";
pub const MARK_LINE_LAW: &str = "law";

/// The works kinds with a noun of their own (`mark-works-kind-<kind>`);
/// any other is `mark-works-kind-other`.
pub const WORKS_NOUNS: &[&str] = &[
    "community_centre",
    "flood_wall",
    "incubator",
    "market_stalls",
    "park",
    "port_berths",
    "reservoir",
];

/// One thing that changed because of the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImpactLineView {
    /// `homes`, `works`, `rent`, `grants`, `story` or `law`.
    pub kind: String,
    /// What changed (`mark-<kind>-…`), naming the place.
    pub change: TextView,
    /// The player's act behind it (`mark-by-…`).
    pub cause: TextView,
    /// The law it comes from (a policy instance id).
    pub law: Option<u32>,
    /// The story it comes from (an arc run id).
    pub arc: Option<u32>,
    /// The neighbourhood it names, if one.
    pub hood: Option<u32>,
    /// What was counted (homes, households, businesses); 0 for none.
    pub count: u32,
    /// When it happened: the law enacted, the works opened, the story ended.
    pub on: DateView,
    /// A law's promise beside what it has done (`impact::promise_of`), on
    /// the first of its lines.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promise: Option<TextView>,
}

/// A line with what it is ranked by.
struct Ranked {
    /// 0: a story's exit or an opened works; 1: a count; 2: works under
    /// way; 3: a law that says what it does.
    tier: u8,
    on: SimDate,
    /// Happened in the turn just played.
    new: bool,
    line: ImpactLineView,
}

/// The turn just played: between the last two turns' ends.
#[derive(Clone, Copy)]
struct Window {
    /// Events after this one (none: from the start of the log).
    after: Option<EventId>,
    /// Events before this one.
    before: EventId,
    /// Days after this one, up to `to` (the systems' days of the turn).
    from: SimDate,
    to: SimDate,
    /// The turn just played (a law's ledger reads as it stands now only
    /// for it: an earlier turn's homes count only when the law passed then).
    latest: bool,
}

impl Window {
    fn of(engine: &Engine) -> Option<Window> {
        Window::of_turn(engine, None)
    }

    /// The turn that ended with `TurnEnded { turn }` (none: the last).
    fn of_turn(engine: &Engine, turn: Option<u32>) -> Option<Window> {
        let st = engine.state();
        let mut ends = st
            .events
            .iter()
            .rev()
            .filter(|e| matches!(e.kind, EventKind::TurnEnded { .. }));
        let first = ends.next()?;
        let latest = first.id;
        let last = match turn {
            Some(t) if !matches!(first.kind, EventKind::TurnEnded { turn } if turn == t) => {
                ends.find(|e| matches!(e.kind, EventKind::TurnEnded { turn } if turn == t))?
            }
            _ => first,
        };
        let prev = ends.next();
        Some(Window {
            after: prev.map(|e| e.id),
            before: last.id,
            from: prev.map_or(backing::arrived(st, engine.content()), |e| e.date),
            to: last.date,
            latest: latest == last.id,
        })
    }

    fn holds_event(&self, id: EventId) -> bool {
        id < self.before && self.after.is_none_or(|a| id > a)
    }

    fn holds_day(&self, d: SimDate) -> bool {
        d > self.from && d <= self.to
    }

    /// A month began in the turn (the policies' monthly books ran).
    fn month_booked(&self) -> bool {
        Cadence::Monthly
            .boundaries(self.from, self.to)
            .next()
            .is_some()
    }
}

fn count(v: f64) -> u32 {
    if v.is_finite() && v > 0.0 {
        (v + 0.5).floor() as u32
    } else {
        0
    }
}

/// A percentage with at most one decimal ("3", "2.5").
fn pct(v: f64) -> String {
    let x = (v * 1000.0).round() / 10.0;
    if x.fract() == 0.0 {
        format!("{x:.0}")
    } else {
        format!("{x:.1}")
    }
}

fn hood_name(engine: &Engine, h: NeighborhoodId) -> String {
    engine
        .state()
        .world
        .neighborhoods
        .get(h.index())
        .map(|n| n.name.clone())
        .unwrap_or_default()
}

pub(crate) fn works_noun(kind: &str) -> String {
    if WORKS_NOUNS.contains(&kind) {
        format!("mark-works-kind-{}", kind.replace('_', "-"))
    } else {
        "mark-works-kind-other".into()
    }
}

/// Whether a sector's workplaces face the street (shops, cafés, hotels).
fn street_trade(d: SectorDriver) -> bool {
    matches!(d, SectorDriver::LocalServices | SectorDriver::Visitor)
}

/// The lines one law the player backed gives.
fn law_lines(
    engine: &Engine,
    p: &PolicyInstance,
    how: Backing,
    w: Option<&Window>,
    enacted_now: bool,
    out: &mut Vec<Ranked>,
) {
    let st = engine.state();
    let content = engine.content();
    let Some(t) = resolve(content, &st.policy, p) else {
        return;
    };
    let at = p.at();
    let town = at.municipality();
    // The law's name, as the player may see it (a family's slots).
    let mut args: BTreeMap<String, String> = crate::proposals::bill_family(engine, p)
        .map(|f| f.args)
        .unwrap_or_else(|| t.args.clone());
    args.insert("policy_key".into(), t.name_key.clone());
    args.insert("town".into(), jurisdiction_name(&st.world, at));
    let word = backing::backing_word(st, p, how);
    let cause = TextView::of(format!("mark-by-{word}"), args.clone());
    let enacted = p.enacted_on.unwrap_or(st.calendar.date);
    let in_force = p.status == PolicyStatus::InEffect;
    let line = |kind: &str, key: &str, extra: &[(&str, String)], hood, n: u32, on| {
        let mut a = args.clone();
        for (k, v) in extra {
            a.insert((*k).into(), v.clone());
        }
        ImpactLineView {
            kind: kind.into(),
            change: TextView::of(key, a),
            cause: cause.clone(),
            law: Some(p.id.0),
            arc: None,
            hood,
            count: n,
            on: DateView::of(on),
            promise: None,
        }
    };
    let before = out.len();
    let funded = st.finance.funded_share(p.id.0);
    let k = impact::scale(p, funded, t.effect_factor);
    let hoods: Vec<NeighborhoodId> = at
        .hoods(&st.world)
        .into_iter()
        .map(|i| NeighborhoodId(i as u32))
        .collect();
    let area: Vec<NeighborhoodId> = p
        .area()
        .unwrap_or_default()
        .iter()
        .copied()
        .filter(|h| hoods.contains(h))
        .collect();

    for mech in &t.mechanisms {
        match mech {
            // Homes: the programme's own starts, where it builds them.
            MechanismDef::HousingSupply { param } => {
                let started = p.ledger.get("homes_started").copied().unwrap_or(0.0);
                let n = count(started);
                if n == 0 {
                    continue;
                }
                // News when this month's starts took it past its first
                // home or another hundred.
                let month = if in_force {
                    impact::flat(p.param(param), k) / 12.0
                } else {
                    0.0
                };
                let before_month = started - month;
                let passed = month > 0.0
                    && (before_month < 0.5
                        || (before_month / HOMES_STEP).floor() < (started / HOMES_STEP).floor());
                let new =
                    enacted_now || (w.is_some_and(|w| w.latest && w.month_booked()) && passed);
                let (key, extra, hood) = match area.split_first() {
                    Some((first, [])) => (
                        "mark-homes-district",
                        vec![("district", hood_name(engine, *first))],
                        Some(first.0),
                    ),
                    Some((first, rest)) => (
                        "mark-homes-districts",
                        vec![
                            ("district", hood_name(engine, *first)),
                            ("others", rest.len().to_string()),
                        ],
                        Some(first.0),
                    ),
                    None => ("mark-homes-town", Vec::new(), None),
                };
                let mut extra = extra;
                extra.push(("count", n.to_string()));
                out.push(Ranked {
                    tier: 1,
                    on: enacted,
                    new,
                    line: line(MARK_LINE_HOMES, key, &extra, hood, n, enacted),
                });
            }
            // A rent cap in force: the town's households it holds.
            MechanismDef::RentCap {
                param,
                loosest,
                per_unit,
            } if in_force => {
                let Some(cap) = rent_cap_of(p.param(param), *loosest, *per_unit) else {
                    continue;
                };
                let households = town
                    .and_then(|m| st.economy.munis.get(m.index()))
                    .map_or(0.0, |e| e.housing.households);
                let n = count(households);
                if n == 0 {
                    continue;
                }
                out.push(Ranked {
                    tier: 1,
                    on: enacted,
                    new: enacted_now,
                    line: line(
                        MARK_LINE_RENT,
                        "mark-rent",
                        &[("cap", pct(cap)), ("count", n.to_string())],
                        None,
                        n,
                        enacted,
                    ),
                });
            }
            // Grants paid: the open businesses of the trade where they apply.
            MechanismDef::SectorSubsidy { sector, param, .. } if in_force => {
                let Some(d) = content.sector(sector).map(|s| s.driver) else {
                    continue;
                };
                if !street_trade(d) || impact::percent(p.param(param), k) <= 0.0 {
                    continue;
                }
                // One line per law: the trades it pays, counted once.
                if out[before..]
                    .iter()
                    .any(|r| r.line.kind == MARK_LINE_GRANTS)
                {
                    continue;
                }
                let drivers: Vec<SectorDriver> = t
                    .mechanisms
                    .iter()
                    .filter_map(|m| match m {
                        MechanismDef::SectorSubsidy { sector, .. } => {
                            content.sector(sector).map(|s| s.driver)
                        }
                        _ => None,
                    })
                    .filter(|d| street_trade(*d))
                    .collect();
                let reach: &[NeighborhoodId] = if area.is_empty() { &hoods } else { &area };
                let lc = &content.opinion.local_concerns;
                let n = st
                    .world
                    .places
                    .iter()
                    .filter(|pl| {
                        reach.contains(&pl.neighborhood)
                            && pl.is_open()
                            && lc
                                .workplaces
                                .get(pl.kind.key())
                                .is_some_and(|d| drivers.contains(d))
                    })
                    .count() as u32;
                if n == 0 {
                    continue;
                }
                let place = match area.as_slice() {
                    [one] => hood_name(engine, *one),
                    _ => jurisdiction_name(&st.world, at),
                };
                out.push(Ranked {
                    tier: 1,
                    on: enacted,
                    new: enacted_now,
                    line: line(
                        MARK_LINE_GRANTS,
                        "mark-grants",
                        &[("count", n.to_string()), ("place", place)],
                        area.first().map(|h| h.0),
                        n,
                        enacted,
                    ),
                });
            }
            _ => {}
        }
    }

    // Works the law builds, by their stage (id order).
    for wk in st.policy.works.projects.iter().filter(|x| x.policy == p.id) {
        let (key, tier, on) = match wk.stage {
            WorksStage::Open { since } | WorksStage::Ageing { since } => {
                ("mark-works-open", 0, since)
            }
            WorksStage::Building => ("mark-works-building", 2, wk.approved),
            WorksStage::Approved => ("mark-works-approved", 2, wk.approved),
            WorksStage::Stalled { .. } | WorksStage::Abandoned { .. } => continue,
        };
        let opened_now = tier == 0 && w.is_some_and(|w| w.holds_day(on));
        out.push(Ranked {
            tier,
            on,
            new: enacted_now || opened_now,
            line: line(
                MARK_LINE_WORKS,
                key,
                &[
                    ("district", hood_name(engine, wk.hood)),
                    ("kind_key", works_noun(&wk.kind)),
                ],
                Some(wk.hood.0),
                0,
                on,
            ),
        });
    }

    // Nothing counted: what the law does, while it is law.
    if out.len() == before && matches!(p.status, PolicyStatus::Enacted | PolicyStatus::InEffect) {
        let mut l = line(MARK_LINE_LAW, "mark-law", &[], None, 0, enacted);
        l.change.args.insert("desc_key".into(), t.desc_key.clone());
        l.cause.key = format!("mark-by-{word}-it");
        out.push(Ranked {
            tier: 3,
            on: enacted,
            new: enacted_now,
            line: l,
        });
    }
    // What it promised beside what it did, once per law.
    if let Some(first) = out.get_mut(before) {
        first.line.promise = crate::impact::promise_of(engine, p);
    }
}

/// The lines of the stories the player had a hand in, in the player's
/// focus, whose exit has a headline and a Legacy line. The log keeps the
/// exit for the run (the Legacy record's entry holds it); the player's part
/// is the record's note of the runs they did a beat of (`ActState::hands`,
/// kept for the run), else the beats the log still keeps (four years).
fn story_lines(engine: &Engine, w: Option<&Window>, out: &mut Vec<Ranked>) {
    let st = engine.state();
    let content = engine.content();
    let Some(pl) = st.player.as_ref() else {
        return;
    };
    let focus = pl.focus();
    let since = backing::arrived(st, content);
    for e in st.events.iter() {
        let EventKind::ArcEnded {
            arc,
            template,
            exit,
            at,
            ..
        } = &e.kind
        else {
            continue;
        };
        if !focus.contains(at) || e.date < since {
            continue;
        }
        let Some(x) = content
            .arc(template)
            .and_then(|d| d.stage(exit))
            .and_then(|s| s.exit.as_ref())
        else {
            continue;
        };
        let (Some(headline), Some(_)) = (&x.headline_key, &x.legacy_key) else {
            continue;
        };
        // The law that settled it, else the player's own part in it.
        let law = backing::backed_law_behind(st, content, &e.causes);
        if law.is_none() && !backing::had_hand(st, *arc) {
            continue;
        }
        let mut args = crate::views::event_view(e, engine).args;
        args.remove("title_key");
        let named = law.and_then(|(p, _)| resolve(content, &st.policy, p).map(|t| (p, t)));
        let cause = match named {
            Some((p, t)) => {
                let mut a: BTreeMap<String, String> = crate::proposals::bill_family(engine, p)
                    .map(|f| f.args)
                    .unwrap_or_else(|| t.args.clone());
                a.insert("policy_key".into(), t.name_key.clone());
                TextView::of("mark-by-story-law", a)
            }
            None => TextView::of("mark-by-story", BTreeMap::new()),
        };
        args.insert("headline_key".into(), headline.clone());
        out.push(Ranked {
            tier: 0,
            on: e.date,
            new: w.is_some_and(|w| w.holds_event(e.id)),
            line: ImpactLineView {
                kind: MARK_LINE_STORY.into(),
                change: TextView::of("mark-story", args),
                cause,
                law: law.map(|(p, _)| p.id.0),
                arc: Some(*arc),
                hood: None,
                count: 0,
                on: DateView::of(e.date),
                promise: None,
            },
        });
    }
}

/// Every line of the player's mark, ranked: the story exits and opened
/// works first, then counts by size, works under way, then laws that say
/// what they do; ties to the most recent, then the law or story id.
fn ranked(engine: &Engine) -> Vec<Ranked> {
    ranked_in(engine, Window::of(engine))
}

fn ranked_in(engine: &Engine, w: Option<Window>) -> Vec<Ranked> {
    let st = engine.state();
    let content = engine.content();
    let mut out = Vec::new();
    if st.player.is_none() {
        return out;
    }
    let enacted_now: Vec<u32> = w
        .map(|w| {
            st.events
                .iter()
                .filter(|e| w.holds_event(e.id))
                .filter_map(|e| match e.kind {
                    EventKind::PolicyEnacted { policy, .. } => Some(policy),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    for (p, how) in backing::backed_laws(st, content) {
        law_lines(
            engine,
            p,
            how,
            w.as_ref(),
            enacted_now.contains(&p.id.0),
            &mut out,
        );
    }
    story_lines(engine, w.as_ref(), &mut out);
    out.stable_sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then(b.line.count.cmp(&a.line.count))
            .then(b.on.cmp(&a.on))
            .then(a.line.law.cmp(&b.line.law))
            .then(a.line.arc.cmp(&b.line.arc))
            .then(a.line.kind.cmp(&b.line.kind))
    });
    out
}

/// The career card's lines: the run's largest and latest marks.
pub fn card_impact(engine: &Engine) -> Vec<ImpactLineView> {
    ranked(engine)
        .into_iter()
        .take(CARD_LINES)
        .map(|r| r.line)
        .collect()
}

/// The turn's passage's lines: what the turn just played changed.
pub fn passage_impact(engine: &Engine) -> Vec<ImpactLineView> {
    ranked(engine)
        .into_iter()
        .filter(|r| r.new)
        .take(PASSAGE_LINES)
        .map(|r| r.line)
        .collect()
}

/// Lines the night's recap shows at most (`crate::recap`).
pub const RECAP_LINES: usize = 5;

/// What the turn that ended with `turn` changed because of the player, for
/// the night's recap: the passage's rule, over that turn.
pub fn turn_impact(engine: &Engine, turn: u32) -> Vec<ImpactLineView> {
    let Some(w) = Window::of_turn(engine, Some(turn)) else {
        return Vec::new();
    };
    ranked_in(engine, Some(w))
        .into_iter()
        .filter(|r| r.new)
        .take(RECAP_LINES)
        .map(|r| r.line)
        .collect()
}

/// Every line, ranked (the lab and tests read all of them).
pub fn impact_lines(engine: &Engine) -> Vec<ImpactLineView> {
    ranked(engine).into_iter().map(|r| r.line).collect()
}
