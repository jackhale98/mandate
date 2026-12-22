//! What a bill does (DEC-111, `docs/design/IMPACT_ESTIMATE.md` §6, §9): the
//! engine's impact estimate as facts, Fluent keys and typed arguments. The
//! engine decides what is shown and how it is rounded; the UI formats
//! numbers and renders the keys, and computes nothing.
//!
//! **Sizes are earned (DEC-111 §4, decision 6).** The cost, who pays, when
//! it starts and the kind and direction of every effect are never gated.
//! A size reaches the view only at the level the player holds of the bill
//! (`Gate::bill_impact`): the statistician's note (`detailed`) gives the
//! lab range to two significant figures; the members' papers (`known`) the
//! range widened by half and rounded outwards to one; below that, words
//! only, and the claims made on the bill in their makers' names. A shown
//! range is the true one rounded outwards, so the truth stays inside it
//! and its midpoint says nothing finer than its grid.

use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use mandate_sim::player::knowledge::Level;
use mandate_sim::policy::PolicyInstance;
use mandate_sim::policy::claims::{Claim, Claimant};
use mandate_sim::policy::impact::{DirectLine, Estimate, HORIZONS, OutcomeLine, Range, Unit};
use mandate_sim::{Engine, State};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// One line of an estimate: an outcome or a direct count at one horizon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImpactLine {
    /// `homes` | `jobs` | `sector_jobs` | `rent` | `low_income` | `debt` |
    /// `services` | `approval` | `approval_low` | `approval_middle` |
    /// `approval_high`, or `target` for a direct count.
    pub outcome: String,
    /// `up` | `down` | `flat` (no clear change); `up` for a direct count.
    pub direction: String,
    pub horizon_months: u32,
    /// The horizon falls before the next election of the body voting on it.
    pub in_time: bool,
    /// `exact` (a direct count: `lo` alone), `about` (`lo` alone), `range`
    /// (`lo` to `hi`), or `words` (no number: no clear change, or a range
    /// whose far end is over three times its near one).
    pub form: String,
    /// Sizes, never signed: the near and the far end of the range in the
    /// direction stated. Rounded by the engine; the UI only formats them.
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    /// `count` | `percent` | `points` | `money`
    pub unit: String,
    /// Fluent key of the whole sentence, with `form`, `lo` and `hi` (the
    /// formatted sizes) and `args`. An argument named `<x>_key` is itself
    /// a Fluent key, rendered first and passed as `<x>` (DEC-054).
    pub key: String,
    pub args: BTreeMap<String, String>,
    /// One of the few lines the bill's card shows (at the horizon in time
    /// for the election); the rest are for the full sheet.
    pub lead: bool,
    /// A cost of the bill beside its purpose.
    pub tradeoff: bool,
}

/// A bill's money: exact, never gated (DEC-091).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CostView {
    /// Yearly cost in full (nominal currency).
    pub yearly: f64,
    /// That cost as a percentage of the jurisdiction's yearly budget.
    pub budget_pct: f64,
    /// `rates` | `borrowing` | `levy` | `squeeze`
    pub paid_from: String,
    /// Funded until the next budget year, and from it on (per cent).
    pub funded_first_pct: u32,
    pub funded_later_pct: u32,
    /// Share of the cost borrowed (per cent).
    pub borrowed_pct: u32,
    /// `impact-cost` (with `amount`, `share`) or `impact-cost-none`.
    pub key: String,
    /// `impact-paid-<paid_from>` (with `funded`, `borrowed`); none for a
    /// bill that costs nothing, and none where this year's budget has no
    /// room for it (`room.key` is `impact-room-none`): the room's line then
    /// says how it is paid.
    pub paid_key: Option<String>,
    /// The money it brings in a year, in full (nominal): its fees and
    /// levies, and the property tax a change of the rate brings (below
    /// zero for a cut). Above zero, the bill raises money.
    pub raised: f64,
    /// How much of it this year's budget can fund, and how the rest is
    /// paid (DEC-115); none for a bill that costs the budget nothing or
    /// whose own levy pays for it.
    pub room: Option<BudgetRoomView>,
}

/// A bill against this year's budget (DEC-115): the engine's figures and
/// sentences; the client formats the money and renders the keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BudgetRoomView {
    /// Room left this year after the programmes already paid from the
    /// budget, and the bill's yearly cost from the budget (nominal).
    pub room: f64,
    pub needs: f64,
    /// The share of it this year's budget funds (per cent), and that
    /// amount a year (`finance::first_share`).
    pub funded_pct: u32,
    pub funded: f64,
    /// What is left unfunded this year (a year).
    pub unfunded: f64,
    /// How the rest is paid: `squeeze` (every programme pro rata at the
    /// next budget), `rates` (the next budget cuts services or raises the
    /// rates), `borrowing` (it adds to the debt); none when nothing is
    /// left.
    pub paid_by: Option<String>,
    /// What every programme is funded at from the next budget (per cent).
    pub later_pct: u32,
    /// `impact-room` (with `funded`, `part`: the amount funded, `amount`) or
    /// `impact-room-none`.
    pub key: String,
    /// `impact-room-gap` (with `paid_by`, `later`, `gap`) when some of it
    /// is left unfunded.
    pub gap_key: Option<String>,
}

/// A group that gains or loses by the bill.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupImpact {
    /// `low` | `middle` | `high` | `older` | `area`
    pub group: String,
    pub gains: bool,
    /// `impact-gains-<group>` or `impact-loses-<group>`.
    pub key: String,
}

/// A sentence the engine states: a Fluent key and its arguments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImpactText {
    pub key: String,
    pub args: BTreeMap<String, String>,
}

/// What a bill will probably do (the label on screen: "What it does").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImpactView {
    pub at: crate::post::JurisdictionDto,
    pub cost: CostView,
    /// Every outcome and direct count at 12, 36 and 60 months; the card's
    /// lines (`lead`) first.
    pub lines: Vec<ImpactLine>,
    /// Who gains and who loses: at most two each way.
    pub groups: Vec<GroupImpact>,
    /// When it starts and when it is in full effect.
    pub when: Vec<ImpactText>,
    /// The horizon the card's lines are read at: `impact-horizon-<y1|y3|y5>`.
    pub horizon_key: String,
    pub horizon_months: u32,
    /// That horizon falls before the next election (`impact-in-time`).
    pub in_time: bool,
    /// How sure the sizes are: `rough` (the papers) | `fair` (the
    /// statistician's note) | `none` (no sizes: words and claims only)
    /// (`impact-sure-<sureness>`).
    pub sureness: String,
    /// Where the sizes come from (`impact-source-<source>`, the note with
    /// its `date`).
    pub source: ImpactText,
    /// What the player knows of the sizes (DEC-111 §4).
    pub level: crate::knowledge::KnowledgeLevelDto,
    /// What its sponsor, the parties and the paper claimed it would do, in
    /// their names, scored once the law reaches each claim's horizon. Only
    /// once heard (from `heard`).
    pub claims: Vec<ClaimView>,
}

/// A claim made on a bill (DEC-111 §4): who said it and the figure they
/// gave, as a line of the estimate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClaimView {
    /// `sponsor` | `party` | `rival` | `press`
    pub role: String,
    /// Who says it: `impact-who-<role>` (with `party`, `outlet`), or
    /// `impact-who-<role>-named` with `name` for a person the player knows.
    pub who: ImpactText,
    /// The figure claimed, said as the estimate's own line would say it
    /// (`form` `about`, at the claim's horizon).
    pub line: ImpactLine,
    /// `held` | `overstated` | `understated`, once scored.
    pub score: Option<String>,
    /// `impact-claim` (with `who` and `line`, the two rendered) or
    /// `impact-claim-<score>`.
    pub key: String,
    /// The claimant's record over every scored claim, from two:
    /// `impact-record-<oversells|undersells|reliable>`.
    pub record_key: Option<String>,
}

/// Round away from zero to `figures` significant figures (`up`), or
/// towards it: a shown range never excludes what the exact one holds.
fn round_sig(v: f64, figures: i32, up: bool) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return 0.0;
    }
    let mag = mandate_core::math::floor(mandate_core::math::log10(v.abs())) as i32;
    let step = mandate_core::math::pow(10.0, (mag - figures + 1) as f64);
    let q = v.abs() / step;
    let nearest = mandate_core::math::round_half_away(q);
    // A hair of tolerance, so 150.00000001 does not round out to 160.
    let n = if (q - nearest).abs() < 1e-9 {
        nearest
    } else if up {
        mandate_core::math::floor(q) + 1.0
    } else {
        mandate_core::math::floor(q)
    };
    n * step
}

/// A range as the view shows it at a level: (direction, form, near end,
/// far end). The direction is never gated; the size is given only at
/// `known` (the range widened by half, to one significant figure) and
/// `detailed` (to two).
fn shown(
    r: Range,
    unit: Unit,
    level: Level,
) -> (&'static str, &'static str, Option<f64>, Option<f64>) {
    let dir = r.direction();
    // Why a range shows no clear change reads the estimate's ends and
    // middle: from the members' papers up, as its sizes are.
    if dir == "flat" && level >= Level::Known {
        return (dir, flat_form(r, unit), None, None);
    }
    if level < Level::Known {
        return (dir, "words", None, None);
    }
    let (near, far) = if dir == "up" {
        (r.lo, r.hi)
    } else {
        (-r.hi, -r.lo)
    };
    // The members' papers: half as wide again about the middle, the near
    // end kept clear of zero (the direction is not gated, so it is never
    // widened away), then one significant figure.
    let (near, far, figures) = if level >= Level::Detailed {
        (near, far, 2)
    } else {
        let mid = (near + far) / 2.0;
        (mid - 1.5 * (mid - near), mid + 1.5 * (far - mid), 1)
    };
    // Not vacuous: a range whose far end is over three times its near
    // one is said in words (the design's rule for counts, kept for every
    // unit: "0.0025% to 1.6%" says no more than "higher").
    if near <= 0.0 || far > 3.0 * near {
        return (dir, "words", None, None);
    }
    let (lo, hi) = (
        round_sig(near, figures, false),
        round_sig(far, figures, true),
    );
    // A count below one is nobody: say it in words.
    if lo <= 0.0 || (unit == Unit::Count && hi < 1.0) {
        return (dir, "words", None, None);
    }
    if lo == hi {
        (dir, "about", Some(lo), None)
    } else {
        (dir, "range", Some(lo), Some(hi))
    }
}

/// How a range that does not exclude zero is said (the direction stays
/// `flat`: the simulation reads that). `none`: both ends round to nothing,
/// as homes not yet finished; `lean-up` / `lean-down`: the middle stands
/// clear of zero by a quarter of the range's width or more, so the likely
/// game moves that way though some do not (playtest 2026-12-15: "300 homes
/// started" over "No clear change in the number of homes"); else `words`.
fn flat_form(r: Range, unit: Unit) -> &'static str {
    let nothing = if unit == Unit::Count { 0.5 } else { 0.05 };
    if r.lo.abs() < nothing && r.hi.abs() < nothing {
        return "none";
    }
    let quarter = (r.hi - r.lo) / 4.0;
    if quarter > 0.0 && r.mid >= quarter {
        "lean-up"
    } else if quarter > 0.0 && -r.mid >= quarter {
        "lean-down"
    } else {
        "words"
    }
}

fn class_word(c: mandate_content::ClassKey) -> &'static str {
    match c {
        mandate_content::ClassKey::Low => "low",
        mandate_content::ClassKey::Middle => "middle",
        mandate_content::ClassKey::High => "high",
    }
}

fn sector_name_key(content: &mandate_content::ContentBundle, sector: &str) -> String {
    content
        .sector(sector)
        .map(|s| s.name_key.clone())
        .unwrap_or_default()
}

fn direct_line(
    content: &mandate_content::ContentBundle,
    d: &DirectLine,
    h: usize,
    in_time: bool,
    lead: bool,
    level: Level,
) -> ImpactLine {
    let mut args = BTreeMap::new();
    if let Some(s) = &d.sector {
        args.insert("sector_key".to_string(), sector_name_key(content, s));
    }
    if let Some(c) = d.class {
        args.insert("class".to_string(), class_word(c).to_string());
    }
    if let Some(hz) = d.hazard {
        args.insert(
            "hazard_key".to_string(),
            format!("impact-hazard-{}", crate::office::snake(&hz)),
        );
    }
    if let Some(c) = d.category {
        args.insert(
            "category_key".to_string(),
            format!("impact-category-{}", crate::office::snake(&c)),
        );
    }
    let unit = match d.kind {
        "homes_started" | "jobs_supported" | "jobs_created" => Unit::Count,
        "paid" => Unit::Money,
        "tax_points" => Unit::Points,
        _ => Unit::Percent,
    };
    let v = d.at[h];
    // A sign in words (a tax cut, fewer people working), never in the number.
    let direction = if v < 0.0 { "down" } else { "up" };
    args.insert("direction".to_string(), direction.to_string());
    let n = match unit {
        Unit::Count | Unit::Money => {
            mandate_core::math::round_half_away(round_sig(v.abs(), 2, false))
        }
        _ => round_sig(v.abs(), 2, false),
    };
    // The bill's own arithmetic is firm, but still a size: from `known`.
    let sized = level >= Level::Known;
    // What a rate comes to a year, as a count (homes a looser zoning adds).
    if let Some(n) = d.per_year {
        let y = n[h].abs();
        let y = if y >= 1.0 {
            mandate_core::math::round_half_away(round_sig(y, 2, false))
        } else {
            0.0
        };
        args.insert("per_year".to_string(), (y as i64).to_string());
    }
    // Nothing yet at this horizon (a first year the budget does not fund):
    // said so, never "pays 0".
    let none = sized && n == 0.0;
    // Below the rule's own figure (a budget that funds part of it): that
    // figure beside it, so the card, the slider and the promise agree
    // (playtest 2026-12-15: "400 per year" on the slider, "Pays 620").
    if let Some(full) = d.full {
        let full = mandate_core::math::round_half_away(round_sig(full.abs(), 2, false));
        if sized && !none && n < 0.95 * full {
            args.insert("full_money".to_string(), (full as i64).to_string());
            args.insert("funded".to_string(), "part".to_string());
        }
    }
    ImpactLine {
        outcome: "target".into(),
        direction: direction.into(),
        horizon_months: HORIZONS[h],
        in_time,
        form: if none {
            "none"
        } else if sized {
            "exact"
        } else {
            "words"
        }
        .into(),
        lo: sized.then_some(n),
        hi: None,
        unit: unit.key().into(),
        key: format!("impact-target-{}", d.kind.replace('_', "-")),
        args,
        lead,
        tradeoff: d.kind == "labour_supply",
    }
}

fn outcome_line(
    content: &mandate_content::ContentBundle,
    o: &OutcomeLine,
    h: usize,
    in_time: bool,
    lead: bool,
    level: Level,
) -> ImpactLine {
    let (direction, form, lo, hi) = shown(o.at[h], o.unit, level);
    let mut args = BTreeMap::new();
    if let Some(s) = &o.sector {
        args.insert("sector_key".to_string(), sector_name_key(content, s));
    }
    // The three class approvals share the approval sentences, with the class.
    let word = o.outcome.key();
    let (stem, class) = match word.strip_prefix("approval_") {
        Some(c) => ("approval", Some(c)),
        None => (word, None),
    };
    args.insert("group".to_string(), class.unwrap_or("all").to_string());
    ImpactLine {
        outcome: word.into(),
        direction: direction.into(),
        horizon_months: HORIZONS[h],
        in_time,
        form: form.into(),
        lo,
        hi,
        unit: o.unit.key().into(),
        key: format!("impact-{}-{direction}", stem.replace('_', "-")),
        args,
        lead,
        tradeoff: !o.lead && o.adverse(direction),
    }
}

/// What the player knows of a bill's sizes and where it comes from
/// (`Gate::bill_impact`), and the claims they have heard.
pub struct Knows {
    pub level: Level,
    /// `statistician` | `papers` | `claims` | `none`
    pub source: &'static str,
    /// The day the statistician's note was read.
    pub on: Option<mandate_core::SimDate>,
    pub claims: Vec<ClaimView>,
}

impl Knows {
    /// Full knowledge (the lab, tests).
    pub fn all() -> Self {
        Knows {
            level: Level::Detailed,
            source: "statistician",
            on: None,
            claims: Vec::new(),
        }
    }
}

/// The view of an estimate, at what the player knows of it.
pub fn impact_view(
    st: &State,
    content: &mandate_content::ContentBundle,
    e: &Estimate,
    k: Knows,
) -> ImpactView {
    let level = k.level;
    let f = e.focus;
    // The card: the bill's own count, its purpose, and up to two other
    // clear effects (costs first). Approval is the ward's and the party's
    // line on the card; here it feeds who gains and who loses.
    let approval = |o: &OutcomeLine| o.outcome.key().starts_with("approval");
    let lead_outcome = e.outcomes.iter().position(|o| o.lead);
    let mut others: Vec<usize> = e
        .outcomes
        .iter()
        .enumerate()
        .filter(|(i, o)| Some(*i) != lead_outcome && !approval(o))
        .filter(|(_, o)| o.at[f].direction() != "flat")
        .map(|(i, _)| i)
        .collect();
    others.stable_sort_by_key(|i| !e.outcomes[*i].adverse(e.outcomes[*i].at[f].direction()));
    others.truncate(2);
    // The direct count the card leads with: the first, and a programme's
    // protection (which has no outcome of its own without its hazard).
    //
    // A count whose result on the card reads "no clear change" does not
    // lead: the card reads from one estimate (playtest 2026-12-15:
    // "Private builders may start 50% more homes" over "No clear change
    // in the number of homes"). It stays on the full sheet. A result that
    // says why it shows little (none yet: homes take time to finish) or
    // which way it likely goes does not contradict its count, which leads.
    let result_of = |kind: &str| match kind {
        "homes_started" | "extra_building" => Some("homes"),
        "jobs_supported" | "jobs_created" => Some("sector_jobs"),
        _ => None,
    };
    // Where the card's horizon shows nothing yet (homes not finished, a
    // first year unfunded), the purpose also leads at the first later
    // horizon where it shows something, under its own heading.
    // Which horizon leads does not depend on what the player knows (the
    // lines are the same at every level; only their sizes are gated).
    let purpose_nothing = |h: usize| {
        lead_outcome.map(|i| &e.outcomes[i]).is_some_and(|o| {
            o.at[h].direction() == "flat"
                && matches!(shown(o.at[h], o.unit, Level::Detailed).1, "none" | "words")
        })
    };
    let count = |h: usize| {
        e.direct
            .first()
            .map(|d| round_sig(d.at[h].abs(), 2, false) >= 0.5)
    };
    let later = if purpose_nothing(f) || count(f) == Some(false) {
        (f + 1..HORIZONS.len()).find(|h| !purpose_nothing(*h) || count(*h) == Some(true))
    } else {
        None
    };
    let flat_on_card = |kind: &str, h: usize, level: Level| {
        result_of(kind).is_some_and(|r| {
            e.outcomes
                .iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) == lead_outcome || others.contains(i))
                .any(|(_, o)| {
                    o.outcome.key() == r
                        && shown(o.at[h], o.unit, level).1 == "words"
                        && o.at[h].direction() == "flat"
                })
        })
    };
    let lead_direct = |i: usize, d: &DirectLine, h: usize, level: Level| {
        (h == f || Some(h) == later)
            && (i == 0 || (d.kind == "protection" && lead_outcome.is_none() && i < 2))
            && !flat_on_card(d.kind, h, level)
    };
    // Each line with whether it leads at full knowledge: the order, which
    // does not depend on what the player knows.
    let mut lines: Vec<(bool, ImpactLine)> = Vec::new();
    for h in 0..HORIZONS.len() {
        let in_time = e.in_time && h <= f;
        for (i, d) in e.direct.iter().enumerate() {
            let lead = lead_direct(i, d, h, level);
            let line = direct_line(content, d, h, in_time, lead, level);
            lines.push((lead_direct(i, d, h, Level::Detailed), line));
        }
        for (i, o) in e.outcomes.iter().enumerate() {
            let lead = (h == f && (Some(i) == lead_outcome || others.contains(&i)))
                || (Some(h) == later && Some(i) == lead_outcome);
            lines.push((lead, outcome_line(content, o, h, in_time, lead, level)));
        }
    }
    // Lead lines first: counts, then the purpose, then the rest.
    lines.stable_sort_by_key(|(lead, _)| !*lead);
    let lines: Vec<ImpactLine> = lines.into_iter().map(|(_, l)| l).collect();

    let c = &e.cost;
    let pct = |v: f64| mandate_core::math::round_half_away(v * 100.0).pmax(0.0) as u32;
    // A bill whose own levy pays for it asks nothing of the budget.
    let room: Option<BudgetRoomView> =
        (c.needs > 0.0 && c.paid_from != mandate_sim::policy::impact::PaidFrom::Levy).then(|| {
            let funded = c.needs * c.funded_first;
            BudgetRoomView {
                room: c.room_left,
                needs: c.needs,
                funded_pct: pct(c.funded_first),
                funded,
                unfunded: (c.needs - funded).pmax(0.0),
                paid_by: c.rest_paid_by.map(|r| r.key().to_string()),
                later_pct: pct(c.funded_later),
                key: if c.funded_first > 0.005 {
                    "impact-room"
                } else {
                    "impact-room-none"
                }
                .into(),
                gap_key: c.rest_paid_by.map(|_| "impact-room-gap".to_string()),
            }
        });
    let no_room = room
        .as_ref()
        .is_some_and(|r| r.key == "impact-room-none" && r.gap_key.is_some());
    let cost = CostView {
        yearly: c.yearly,
        budget_pct: round_sig(c.budget_share * 100.0, 2, false),
        paid_from: c.paid_from.key().into(),
        funded_first_pct: pct(c.funded_first),
        funded_later_pct: pct(c.funded_later),
        borrowed_pct: pct(c.borrow_share),
        key: if c.yearly > 0.0 {
            "impact-cost"
        } else {
            "impact-cost-none"
        }
        .into(),
        // With no room this year, the room's line says how the bill is paid
        // ("the rest is borrowed"): the standing line gives way to it.
        paid_key: (c.yearly > 0.0 && !no_room)
            .then(|| format!("impact-paid-{}", c.paid_from.key())),
        raised: c.revenue + c.levy,
        room,
    };

    let mut groups: Vec<GroupImpact> = Vec::new();
    for gains in [true, false] {
        groups.extend(
            e.groups
                .iter()
                .filter(|g| g.gains == gains)
                .take(2)
                .map(|g| GroupImpact {
                    group: g.group.into(),
                    gains,
                    key: format!(
                        "impact-{}-{}",
                        if gains { "gains" } else { "loses" },
                        g.group
                    ),
                }),
        );
    }

    let months = |m: u32| BTreeMap::from([("n".to_string(), m.to_string())]);
    let mut when: Vec<ImpactText> = Vec::new();
    if e.timing.at_once {
        when.push(ImpactText {
            key: "impact-when-at-once".into(),
            args: BTreeMap::new(),
        });
    } else {
        // The first year's room is small: say so when it holds the bill back.
        if c.yearly > 0.0 && c.funded_first < 0.995 && c.funded_first < c.funded_later {
            when.push(ImpactText {
                key: "impact-when-first-year".into(),
                args: BTreeMap::from([("funded".to_string(), pct(c.funded_first).to_string())]),
            });
        }
        if let Some(m) = e.timing.start {
            when.push(ImpactText {
                key: "impact-when-building".into(),
                args: months(m),
            });
        }
        if let Some(m) = e.timing.full {
            when.push(ImpactText {
                key: "impact-when-full".into(),
                args: months(m),
            });
        }
    }

    ImpactView {
        at: crate::post::jurisdiction_dto(&st.world, e.at),
        cost,
        lines,
        groups,
        when,
        horizon_key: format!("impact-horizon-{}", ["y1", "y3", "y5"][f.min(2)]),
        horizon_months: HORIZONS[f.min(2)],
        in_time: e.in_time,
        // The note's ranges are fair, the papers' rough; below them there
        // is no size to be sure of.
        sureness: match level {
            Level::Detailed => "fair",
            Level::Known => "rough",
            _ => "none",
        }
        .into(),
        source: ImpactText {
            key: if k.on.is_some() {
                "impact-source-note".to_string()
            } else {
                format!("impact-source-{}", k.source)
            },
            args: k
                .on
                .map(|d| {
                    let c = d.calendar();
                    BTreeMap::from([
                        ("day".to_string(), c.day.to_string()),
                        ("month_key".to_string(), format!("month-{}", c.month)),
                    ])
                })
                .unwrap_or_default(),
        },
        level: level.into(),
        claims: if level >= Level::Heard {
            k.claims
        } else {
            Vec::new()
        },
    }
}

/// A claim as the view gives it: the figure said as the estimate's line
/// for its outcome would say it (`about`, two significant figures: it is
/// the claimant's number, not the player's knowledge), in their name.
fn claim_view(engine: &Engine, c: &Claim) -> Option<ClaimView> {
    let st = engine.state();
    let content = engine.content();
    let gate = crate::knowledge::Gate::of(engine);
    let v = c.figure as f64 / 1000.0;
    let stem = c.outcome.split('.').next().unwrap_or("");
    let sector = c.outcome.split_once('.').map(|(_, s)| s.to_string());
    let unit = match stem {
        "homes" | "jobs" | "sector_jobs" => Unit::Count,
        "approval" => Unit::Points,
        _ => Unit::Percent,
    };
    let direction = if v > 0.0 {
        "up"
    } else if v < 0.0 {
        "down"
    } else {
        "flat"
    };
    let n = round_sig(v.abs(), 2, false);
    let n = if unit == Unit::Count {
        mandate_core::math::round_half_away(n)
    } else {
        n
    };
    let mut args = BTreeMap::from([("group".to_string(), "all".to_string())]);
    if let Some(s) = sector {
        // The ledger's key names the sector by its suffix.
        if let Some(def) = content
            .sectors
            .iter()
            .find(|d| mandate_sim::policy::sector_key(&d.id) == s)
        {
            args.insert("sector_key".into(), def.name_key.clone());
        }
    }
    let form = if direction == "flat" || n <= 0.0 {
        "words"
    } else {
        "about"
    };
    let line = ImpactLine {
        outcome: stem.into(),
        direction: direction.into(),
        horizon_months: HORIZONS[(c.horizon as usize).min(2)],
        in_time: false,
        form: form.into(),
        lo: (form == "about").then_some(n),
        hi: None,
        unit: unit.key().into(),
        key: format!("impact-{}-{direction}", stem.replace('_', "-")),
        args,
        lead: true,
        tradeoff: false,
    };
    let role = c.role.key();
    let mut who = BTreeMap::new();
    let mut named = false;
    if let Some(party) = c.party.and_then(|x| st.politics.party(x)) {
        who.insert("party".to_string(), party.short.clone());
    }
    match c.claimant {
        Claimant::Person { person } => {
            if let Some(pr) = mandate_sim::characters::profile(&st.politics, &st.world, person) {
                let name = gate.name(person, pr.full_name());
                if !name.trim().is_empty() {
                    who.insert("name".to_string(), name);
                    named = true;
                }
            }
        }
        Claimant::Outlet { outlet } => {
            if let Some(o) = st.media.outlets.iter().find(|o| o.id == outlet) {
                who.insert("outlet".to_string(), o.name.clone());
            }
        }
    }
    let score = c.score.map(|s| s.key().to_string());
    Some(ClaimView {
        role: role.into(),
        who: ImpactText {
            key: format!("impact-who-{role}{}", if named { "-named" } else { "" }),
            args: who,
        },
        line,
        key: match &score {
            Some(s) => format!("impact-claim-{s}"),
            None => "impact-claim".into(),
        },
        score,
        record_key: record_of(st, c.claimant).map(|r| format!("impact-record-{r}")),
    })
}

/// A claimant's record over every scored claim they made, once there are
/// two: `oversells` or `undersells` when most went that way, else
/// `reliable`.
fn record_of(st: &State, who: Claimant) -> Option<&'static str> {
    use mandate_sim::policy::claims::Score;
    let (mut held, mut over, mut under) = (0u32, 0u32, 0u32);
    for c in st
        .policy
        .instances
        .iter()
        .filter_map(|p| p.claims.as_ref())
        .flatten()
        .filter(|c| c.claimant == who)
    {
        match c.score {
            Some(Score::Held) => held += 1,
            Some(Score::Overstated) => over += 1,
            Some(Score::Understated) => under += 1,
            None => {}
        }
    }
    let n = held + over + under;
    if n < 2 {
        None
    } else if over * 2 > n {
        Some("oversells")
    } else if under * 2 > n {
        Some("undersells")
    } else {
        Some("reliable")
    }
}

/// What the player knows of a bill's sizes, and the claims made on it.
pub fn knows_of(engine: &Engine, p: &PolicyInstance) -> Knows {
    let gate = crate::knowledge::Gate::of(engine);
    let (level, source, on) = gate.bill_impact(p);
    Knows {
        level,
        source,
        on,
        claims: p
            .claims
            .iter()
            .flatten()
            .filter_map(|c| claim_view(engine, c))
            .collect(),
    }
}

/// What a bill or law would do if it passed now, in its own jurisdiction
/// (`inst.at()`, DEC-098). `None` where the impact table covers no such
/// tier: no estimate, not a guess.
pub fn impact_of(engine: &Engine, p: &PolicyInstance) -> Option<ImpactView> {
    let st = engine.state();
    let content = engine.content();
    let r = mandate_sim::scheduler::Reads::of_state(st, content);
    let e = mandate_sim::policy::impact::estimate_for(&r, &st.policy, p)?;
    Some(impact_view(st, content, &e, knows_of(engine, p)))
}

// --- The account: what a law said, against what it did -----------------------------

/// One quantity of a law's account (DEC-111 §3, "the ledger afterwards"):
/// what the bill said at enactment, at the horizon nearest the law's age,
/// beside what its ledger holds now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccountRowView {
    /// The row's name: `ui-impact-row-<…>` with `label_args`.
    pub label_key: String,
    pub label_args: BTreeMap<String, String>,
    /// What the bill said then, sized as the player knows it now.
    pub then: ImpactLine,
    /// The ledger now: a count it booked (`started`, `exact`), or the net
    /// effect estimated with the same coefficients (`added`, `about`).
    pub now: ImpactLine,
    /// `started` | `added`
    pub kind: String,
}

/// "Estimated then, started, added since" (DEC-111 §3 and §6, task 8): the
/// account "Why?" lays beside a law's chain, in the estimate's own units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccountView {
    pub policy: u32,
    /// The law's name and its keys' arguments (a family's slots).
    pub name_key: String,
    pub args: BTreeMap<String, String>,
    pub enacted: crate::views::DateView,
    /// Whole months in force, and the horizon `then` is read at.
    pub months: u32,
    pub horizon_months: u32,
    pub rows: Vec<AccountRowView>,
    /// Why what it did differs from what it said:
    /// `account-gap-<funding|progress|ended|stalled>`.
    pub gaps: Vec<ImpactText>,
    /// How sure the figures said then are, and where they come from.
    pub sureness: String,
    pub source: ImpactText,
    pub level: crate::knowledge::KnowledgeLevelDto,
    /// The claims made on it, with their scores.
    pub claims: Vec<ClaimView>,
}

/// A row's name and unit from a ledger key of the frozen estimate's direct
/// counts: (row stem, unit, sector suffix).
fn direct_row(key: &str) -> Option<(&'static str, Unit, Option<&str>)> {
    Some(match key {
        "homes_started" => ("target-homes-started", Unit::Count, None),
        "extra_building_pct" => ("target-extra-building", Unit::Percent, None),
        "wage_uplift_pct" => ("target-wage-uplift", Unit::Percent, None),
        "service_gain_pct" => ("target-service-level", Unit::Percent, None),
        "tax_change_pts" => ("target-tax-points", Unit::Points, None),
        "rent_cap_pct" => ("target-rent-cap", Unit::Percent, None),
        "repairs_added_pct" => ("target-repairs", Unit::Percent, None),
        k => match k.strip_prefix("jobs_supported_") {
            Some(s) => ("target-jobs-supported", Unit::Count, Some(s)),
            None => (
                "target-jobs-created",
                Unit::Count,
                Some(k.strip_prefix("jobs_created_")?),
            ),
        },
    })
}

/// A plain figure as a line (`exact` or `about`), for the account's cells.
fn figure_line(v: f64, unit: Unit, form: &str, h: usize, sized: bool) -> ImpactLine {
    let direction = if v < 0.0 { "down" } else { "up" };
    let n = round_sig(v.abs(), 2, false);
    let n = if unit == Unit::Count {
        mandate_core::math::round_half_away(n)
    } else {
        n
    };
    let sized = sized && n > 0.0;
    ImpactLine {
        outcome: "target".into(),
        direction: if sized || v != 0.0 { direction } else { "flat" }.into(),
        horizon_months: HORIZONS[h],
        in_time: false,
        form: if sized { form } else { "words" }.into(),
        lo: sized.then_some(n),
        hi: None,
        unit: unit.key().into(),
        key: String::new(),
        args: BTreeMap::new(),
        lead: false,
        tradeoff: false,
    }
}

/// The account of a law with a frozen estimate (DEC-111 §3): `None` for a
/// bill that never passed, or one passed where the table has no rows.
pub fn account_of(engine: &Engine, id: u32) -> Option<AccountView> {
    let st = engine.state();
    let content = engine.content();
    let p = st.policy.instances.get(id as usize)?;
    let frozen = p.estimate.as_ref()?;
    let on = p.enacted_on?;
    let k = knows_of(engine, p);
    let level = k.level;
    let (a, b) = (on.calendar(), st.calendar.date.calendar());
    let months = (b.year * 12 + b.month).saturating_sub(a.year * 12 + a.month);
    let h = HORIZONS.iter().position(|m| *m >= months).unwrap_or(2);
    let sector_name = |suffix: &str| {
        content
            .sectors
            .iter()
            .find(|d| mandate_sim::policy::sector_key(&d.id) == suffix)
            .map(|d| d.name_key.clone())
    };
    let category = mandate_sim::policy::resolve(content, &st.policy, p).and_then(|t| {
        t.mechanisms.iter().find_map(|m| match m {
            mandate_content::MechanismDef::Service { category, .. } => Some(*category),
            _ => None,
        })
    });
    let mut rows: Vec<AccountRowView> = Vec::new();
    for (key, at) in &frozen.direct {
        let (Some((stem, unit, sector)), Some(now)) = (direct_row(key), p.ledger.get(key)) else {
            continue;
        };
        let mut label_args = BTreeMap::new();
        if let Some(s) = sector.and_then(sector_name) {
            label_args.insert("sector_key".to_string(), s);
        }
        if stem == "target-service-level"
            && let Some(c) = category
        {
            label_args.insert(
                "category_key".to_string(),
                format!("impact-category-{}", crate::office::snake(&c)),
            );
        }
        rows.push(AccountRowView {
            label_key: format!("ui-impact-row-{stem}"),
            label_args,
            then: figure_line(
                at[h] as f64 / 1000.0,
                unit,
                "exact",
                h,
                level >= Level::Known,
            ),
            now: figure_line(*now, unit, "exact", h, true),
            kind: "started".into(),
        });
    }
    for (key, at) in &frozen.outcomes {
        let (Some(ledger), stem) = (
            mandate_sim::policy::impact::ledger_key(key),
            key.split('.').next().unwrap_or(""),
        ) else {
            continue;
        };
        let Some(now) = p.ledger.get(&ledger) else {
            continue;
        };
        let unit = if stem == "low_income" {
            Unit::Percent
        } else {
            Unit::Count
        };
        let [lo, mid, hi] = at[h].map(|v| v as f64 / 1000.0);
        let (direction, form, slo, shi) = shown(Range { lo, mid, hi }, unit, level);
        let mut label_args = BTreeMap::new();
        if let Some(s) = key.split_once('.').and_then(|(_, s)| sector_name(s)) {
            label_args.insert("sector_key".to_string(), s);
        }
        rows.push(AccountRowView {
            label_key: format!("ui-impact-row-{}", stem.replace('_', "-")),
            label_args,
            then: ImpactLine {
                direction: direction.into(),
                form: form.into(),
                lo: slo,
                hi: shi,
                ..figure_line(0.0, unit, "about", h, false)
            },
            now: figure_line(*now, unit, "about", h, true),
            kind: "added".into(),
        });
    }

    let pct = |v: f64| mandate_core::math::round_half_away(v).pmax(0.0) as u32;
    let text = |key: &str, args: Vec<(&str, String)>| ImpactText {
        key: key.into(),
        args: args.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
    };
    let mut gaps: Vec<ImpactText> = Vec::new();
    if let Some(f) = p.ledger.get("funded_pct").filter(|f| **f < 99.5) {
        gaps.push(text(
            "account-gap-funding",
            vec![("funded", pct(*f).to_string())],
        ));
    }
    if p.active() && p.progress < 0.995 {
        gaps.push(text(
            "account-gap-progress",
            vec![("progress", pct(f64::from(p.progress) * 100.0).to_string())],
        ));
    }
    if p.status == mandate_sim::policy::PolicyStatus::Ended {
        gaps.push(text("account-gap-ended", vec![]));
    }
    // A works it built that stands half-built: started, not delivered.
    if st.policy.works.projects.iter().any(|w| {
        w.policy == p.id
            && matches!(
                w.stage,
                mandate_sim::policy::works::WorksStage::Stalled { .. }
                    | mandate_sim::policy::works::WorksStage::Abandoned { .. }
            )
    }) {
        gaps.push(text("account-gap-stalled", vec![]));
    }

    let name_key = mandate_sim::policy::resolve(content, &st.policy, p)
        .map(|t| t.name_key.clone())
        .unwrap_or_default();
    Some(AccountView {
        policy: id,
        name_key,
        args: crate::proposals::family_record_args(engine, p),
        enacted: crate::views::DateView::of(on),
        months,
        horizon_months: HORIZONS[h],
        rows,
        gaps,
        sureness: match level {
            Level::Detailed => "fair",
            Level::Known => "rough",
            _ => "none",
        }
        .into(),
        source: ImpactText {
            key: format!("impact-source-{}", k.source),
            args: BTreeMap::new(),
        },
        level: level.into(),
        claims: k.claims,
    })
}

/// A figure as an argument: whole where it is whole ("120", "2.5").
fn figure_arg(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// What a law's bill promised beside what it has done (playtest 2026-12-15:
/// "show the real outcome beside the promise"), as one line from its
/// account: `promise-<row>`. A sum it pays: the rate a year beside what it
/// has paid each, both at today's prices (`then_money`, `now_money`). A
/// count it books (homes started, jobs supported): the bill's figure at the
/// horizon nearest the law's age beside the ledger's. Else its net result
/// (homes, jobs): the range the bill gave, said as the card said it, beside
/// the ledger's estimate. `by_key` names the horizon. `None` for a law with
/// none of these, or one never enacted.
pub fn promise_of(engine: &Engine, p: &PolicyInstance) -> Option<crate::pocket::TextView> {
    let st = engine.state();
    let content = engine.content();
    let on = p.enacted_on?;
    let t = mandate_sim::policy::resolve(content, &st.policy, p)?;
    let (a, b) = (on.calendar(), st.calendar.date.calendar());
    let months = (b.year * 12 + b.month).saturating_sub(a.year * 12 + a.month);
    let h = HORIZONS.iter().position(|m| *m >= months).unwrap_or(2);
    let mut args = BTreeMap::from([
        (
            "by_key".to_string(),
            format!("promise-by-{}", ["y1", "y3", "y5"][h]),
        ),
        ("months".to_string(), months.to_string()),
    ]);
    let round = |v: f64| mandate_core::math::round_half_away(round_sig(v.abs(), 2, false));
    // A sum paid: the rule's rate, as the card says it, beside the ledger's.
    let price = st.economy.national.price_level;
    for m in &t.mechanisms {
        if let mandate_content::MechanismDef::Transfer { class, param } = m {
            let paid = round(p.ledger.get("paid_per_person").copied().unwrap_or(0.0) * price);
            args.insert("class".into(), class_word(*class).into());
            args.insert(
                "then_money".into(),
                figure_arg(round(p.param(param) * price)),
            );
            args.insert("now_money".into(), figure_arg(paid));
            args.insert(
                "paid".into(),
                if paid > 0.0 { "some" } else { "none" }.into(),
            );
            return Some(crate::pocket::TextView::of("promise-paid", args));
        }
    }
    let frozen = p.estimate.as_ref()?;
    let level = knows_of(engine, p).level;
    let sector_name = |suffix: &str| {
        content
            .sectors
            .iter()
            .find(|d| mandate_sim::policy::sector_key(&d.id) == suffix)
            .map(|d| d.name_key.clone())
    };
    // A count it books.
    for (key, at) in &frozen.direct {
        let Some((stem, Unit::Count, sector)) = direct_row(key) else {
            continue;
        };
        let Some(now) = p.ledger.get(key) else {
            continue;
        };
        if let Some(s) = sector.and_then(sector_name) {
            args.insert("sector_key".into(), s);
        }
        let sized = level >= Level::Known;
        let then = round(at[h] as f64 / 1000.0);
        let form = match (sized, then > 0.0) {
            (false, _) => "words",
            (true, false) => "none",
            (true, true) => "exact",
        };
        args.insert("form".into(), form.into());
        if sized {
            args.insert("then".into(), figure_arg(then));
        }
        args.insert("now".into(), figure_arg(round(*now)));
        return Some(crate::pocket::TextView::of(format!("promise-{stem}"), args));
    }
    // Its net result.
    for (key, at) in &frozen.outcomes {
        let (Some(ledger), stem) = (
            mandate_sim::policy::impact::ledger_key(key),
            key.split('.').next().unwrap_or(""),
        ) else {
            continue;
        };
        let Some(now) = p.ledger.get(&ledger) else {
            continue;
        };
        let unit = if stem == "low_income" {
            Unit::Percent
        } else {
            Unit::Count
        };
        let [lo, mid, hi] = at[h].map(|v| v as f64 / 1000.0);
        let (direction, form, slo, shi) = shown(Range { lo, mid, hi }, unit, level);
        if let Some(s) = key.split_once('.').and_then(|(_, s)| sector_name(s)) {
            args.insert("sector_key".into(), s);
        }
        args.insert("direction".into(), direction.into());
        args.insert("form".into(), form.into());
        if let Some(v) = slo {
            args.insert("lo".into(), figure_arg(v));
        }
        if let Some(v) = shi {
            args.insert("hi".into(), figure_arg(v));
        }
        let n = if unit == Unit::Count {
            round(*now)
        } else {
            round_sig(now.abs(), 2, false)
        };
        args.insert("now".into(), figure_arg(n));
        args.insert(
            "now_direction".into(),
            if *now < 0.0 { "down" } else { "up" }.into(),
        );
        return Some(crate::pocket::TextView::of(
            format!("promise-{}", stem.replace('_', "-")),
            args,
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shown_range_never_excludes_the_exact_one() {
        for (lo, hi) in [
            (113.4, 187.9),
            (0.0223, 0.0456),
            (1502.0, 1549.0),
            (9.96, 10.04),
        ] {
            let r = Range {
                lo,
                mid: (lo + hi) / 2.0,
                hi,
            };
            let (dir, form, a, b) = shown(r, Unit::Percent, Level::Detailed);
            assert_eq!(dir, "up");
            let a = a.unwrap_or(0.0);
            let b = b.unwrap_or(a);
            assert!(a <= lo + 1e-9, "{form}: {a} > {lo}");
            assert!(b >= hi - 1e-9 || form == "about", "{form}: {b} < {hi}");
        }
        // The same, mirrored, for a fall; sizes are never signed.
        let (dir, form, a, b) = shown(
            Range {
                lo: -187.9,
                mid: -150.0,
                hi: -113.4,
            },
            Unit::Count,
            Level::Detailed,
        );
        assert_eq!((dir, form), ("down", "range"));
        assert_eq!((a, b), (Some(110.0), Some(190.0)));
    }

    #[test]
    fn no_clear_change_and_vague_counts_are_said_in_words() {
        let flat = Range {
            lo: -3.0,
            mid: 1.0,
            hi: 5.0,
        };
        assert_eq!(
            shown(flat, Unit::Percent, Level::Detailed),
            ("flat", "words", None, None)
        );
        // The far end more than three times the near one: no number.
        let wide = Range {
            lo: 20.0,
            mid: 60.0,
            hi: 100.0,
        };
        assert_eq!(
            shown(wide, Unit::Count, Level::Detailed),
            ("up", "words", None, None)
        );
        assert_eq!(
            shown(wide, Unit::Percent, Level::Detailed),
            ("up", "words", None, None)
        );
        // A range barely clear of zero is a direction, not a figure.
        let hair = Range {
            lo: 0.0025,
            mid: 0.8,
            hi: 1.6,
        };
        assert_eq!(
            shown(hair, Unit::Percent, Level::Detailed),
            ("up", "words", None, None)
        );
        // 2026-12-17: why a range shows no clear change. Both ends nothing:
        // nothing yet. The middle a quarter of the width clear of zero:
        // likely that way. The direction the simulation reads stays flat.
        let none = Range {
            lo: 0.0,
            mid: 0.0,
            hi: 0.37,
        };
        assert_eq!(
            shown(none, Unit::Count, Level::Detailed),
            ("flat", "none", None, None)
        );
        assert_eq!(shown(none, Unit::Percent, Level::Detailed).1, "words");
        let lean = Range {
            lo: -23.0,
            mid: 126.0,
            hi: 199.0,
        };
        assert_eq!(
            shown(lean, Unit::Count, Level::Known),
            ("flat", "lean-up", None, None)
        );
        // Below the papers, no clear change in words, as every size.
        assert_eq!(shown(lean, Unit::Count, Level::Heard).1, "words");
        let fall = Range {
            lo: -199.0,
            mid: -126.0,
            hi: 23.0,
        };
        assert_eq!(shown(fall, Unit::Count, Level::Detailed).1, "lean-down");
        assert_eq!(round_sig(150.0, 2, true), 150.0);
        assert_eq!(round_sig(151.0, 2, true), 160.0);
        assert_eq!(round_sig(159.0, 2, false), 150.0);
    }
}
