//! The one condition evaluator (DEC-098 §5, task U1): every
//! [`Condition`] of `mandate_content::condition`, wherever content writes
//! it, is decided here. Read-only, pure and deterministic: it writes nothing
//! and draws from no stream (a `sponsored_law` chance is a keyed draw per
//! law and condition, as before).
//!
//! The context ([`Ctx`]) carries what a use binds: the jurisdiction (`at`),
//! the cast (dilemmas, goals, storylines), a conversation's slots, where it
//! is said or done (`here`), and the whole state where the evaluation runs
//! outside the simulation's systems. A local-only variant (DEC-098) holds
//! only for a town: for a region, the nation or no jurisdiction it never
//! does. What a use cannot provide never holds; the validator's table
//! (`mandate_content::condition::ConditionUse`) refuses it there first.
//!
//! The callers keep their entry points as thin wrappers: `narrative::cast::holds`
//! (a cast, inside the simulation), `policy::situation_holds` (a town's
//! situation), `talk::context::Ctx::holds` (a conversation), the overheard
//! draw and the visit verbs.

use crate::characters::{self, CharacterId};
use crate::narrative::cast::View;
use crate::narrative::{Actor, CastEntry};
use crate::places::Location;
use crate::player::knowledge::{self, Subject};
use crate::policy::PolicyStatus;
use crate::state::State;
use crate::talk::AboutRef;
use crate::talk::context::Ctx as TalkCtx;
use crate::world::{Jurisdiction, MunicipalityId, NeighborhoodId, NeighborhoodKind};
use mandate_content::condition::{CondTier, OpponentRace, Phase, Worry};
use mandate_content::conversation::{ConcernOf, HoodOf};
use mandate_content::routines::DayPart;
use mandate_content::{Condition, HeardSubject, LawStatus, WaterFeature};
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use std::cell::Cell;
use std::collections::BTreeMap;

/// Fluent arguments a condition provides when it holds.
pub type Args = BTreeMap<String, String>;

/// How far back a story counts as news (days).
pub const NEWS_DAYS: u32 = 56;
/// Share of residents who must know the player before they have an opinion.
pub const KNOWN: f64 = 0.2;
/// The fallback for an argument naming a Fluent key the facts lack.
pub(crate) const SUBJECT_FALLBACK: &str = "talk-subject-that";

/// Everything conditions read where they are evaluated.
pub struct Ctx<'a> {
    /// Every readable domain (politics through `v.pol`, which the politics
    /// domain passes while it writes itself) and the player's answers.
    pub v: &'a View<'a>,
    /// The whole state, where the evaluation runs outside the simulation's
    /// systems (views, commands, the lab): what only it holds (the event
    /// log, people's routines, the clock) is read from it, and never holds
    /// without it.
    pub st: Option<&'a State>,
    /// The jurisdiction the conditions are about (`None`: none, e.g. the
    /// narrative without a player).
    pub at: Option<Jurisdiction>,
    /// The cast (dilemmas, goals, storylines): their roles are the slots.
    pub cast: &'a [CastEntry],
    /// A conversation: `speaker`, `about`, `player` are the slots, and its
    /// place is `here`.
    pub talk: Option<&'a TalkCtx<'a>>,
    /// Where it is said or done (a line heard, a place visited).
    pub here: Option<Location>,
    /// The day part, when the caller fixes it (a visit in the late slot);
    /// else the clock's.
    pub part: Option<DayPart>,
    /// The story a `headline` found (an overheard line retells it).
    pub story: Cell<Option<u32>>,
    /// A policy family's bound slots (its trigger and expiry, DEC-092).
    pub family: Option<&'a [crate::policy::families::SlotBinding]>,
    /// The event log, where the whole state is not at hand (the policy
    /// families system reads it for `plant_closure`).
    pub events: Option<&'a crate::events::EventLog>,
    /// An arc run (DEC-109): its marks, heat and days, and what its roles
    /// are cast to (`arc_mark`, `arc_heat`, `arc_days`, `displaced`,
    /// `recovered`).
    pub arc: Option<&'a crate::arcs::ArcRun>,
}

impl<'a> Ctx<'a> {
    /// A bare context: `at`, nothing bound.
    pub fn new(v: &'a View<'a>, st: Option<&'a State>, at: Option<Jurisdiction>) -> Self {
        Ctx {
            v,
            st,
            at,
            cast: &[],
            talk: None,
            here: None,
            part: None,
            story: Cell::new(None),
            family: None,
            events: None,
            arc: None,
        }
    }

    /// What a family slot is bound to.
    fn bound(&self, slot: &str) -> Option<&'a crate::policy::families::Bound> {
        self.family?
            .iter()
            .find(|b| b.slot == slot)
            .map(|b| &b.bound)
    }

    /// The narrative's context: the player's home town, a cast, inside the
    /// simulation (no whole state).
    pub fn narrative(v: &'a View<'a>, cast: &'a [CastEntry]) -> Self {
        let mut cx = Ctx::new(
            v,
            None,
            v.town().map(|m| Jurisdiction::town(MunicipalityId(m))),
        );
        cx.cast = cast;
        cx
    }

    /// A town's situation on the whole state (a policy's unlock).
    pub fn town(v: &'a View<'a>, st: &'a State, m: MunicipalityId) -> Self {
        Ctx::new(v, Some(st), Some(Jurisdiction::town(m)))
    }

    /// At a location on the whole state (a line heard): the town of its
    /// neighbourhood.
    pub fn at_location(v: &'a View<'a>, st: &'a State, loc: Location) -> Self {
        let m = crate::places::hood_of(st, loc)
            .and_then(|h| st.world.neighborhoods.get(h.index()))
            .map(|n| n.municipality);
        let mut cx = Ctx::new(v, Some(st), m.map(Jurisdiction::town));
        cx.here = Some(loc);
        cx
    }

    /// A conversation: the player's town, its slots and place.
    pub fn talk(v: &'a View<'a>, t: &'a TalkCtx<'a>) -> Self {
        let mut cx = Ctx::new(v, Some(t.st), Some(Jurisdiction::town(t.town)));
        cx.talk = Some(t);
        cx.here = Some(t.here);
        cx
    }

    /// The town the conditions are about.
    pub fn town_id(&self) -> Option<MunicipalityId> {
        self.at.and_then(|a| a.municipality())
    }

    pub fn town_character(&self) -> Option<&'a characters::TownCharacter> {
        self.v.pol.characters.towns.get(self.town_id()?.index())
    }

    /// The player's character.
    pub fn me(&self) -> Option<CharacterId> {
        match self.talk {
            Some(t) => Some(t.me),
            None => self.v.me(),
        }
    }

    /// The person in a slot: a conversation's, or a cast role's.
    pub fn person(&self, slot: &str) -> Option<CharacterId> {
        match self.talk {
            Some(t) => t.person(slot),
            None => crate::narrative::person_of(self.cast, slot),
        }
    }

    /// The neighbourhood where it is said or done.
    pub fn here_hood(&self) -> Option<NeighborhoodId> {
        if let Some(t) = self.talk {
            return t.hood(HoodOf::Here);
        }
        crate::places::hood_of(self.st?, self.here?)
    }

    /// The neighbourhood a worry condition reads (`None` for the town, and
    /// for any neighbourhood: `worry_held` reads each).
    fn worry_hood(&self, of: ConcernOf) -> Option<NeighborhoodId> {
        match of {
            ConcernOf::Town | ConcernOf::AnyArea => None,
            ConcernOf::Speaker => self.talk?.hood(HoodOf::SpeakerHome),
            ConcernOf::Here => self.here_hood(),
        }
    }

    /// The player's next election day: their running race's, else the
    /// calendar's (the scheduled day, else the constitution's next cycle).
    pub fn election_day(&self) -> Option<mandate_core::SimDate> {
        let v = self.v;
        if v.player().is_some() {
            return v.next_election();
        }
        if let Some(d) = v.pol.elections.next_day.filter(|d| *d >= v.date()) {
            return Some(d);
        }
        let c = v.content().constitutions.get(&v.r.meta.constitution)?;
        crate::politics::elections::next_cycle(c, v.date()).map(|(d, _)| d)
    }

    /// The day part now.
    fn day_part(&self) -> Option<DayPart> {
        self.part
            .or_else(|| self.st.map(crate::characters::routines::day_part))
    }
}

fn in_range(v: f64, min: Option<f64>, max: Option<f64>) -> bool {
    min.is_none_or(|a| v >= a) && max.is_none_or(|z| v <= z)
}

/// `housing`: the jurisdiction's towns' homes standing empty (by their
/// stock), the adults who moved in over the last year (by their adults),
/// and the households those make over the empty homes, each within its
/// bounds.
fn housing_holds(
    cx: &Ctx<'_>,
    slot: Option<&str>,
    tightest: bool,
    vacancy: [Option<f64>; 2],
    arrivals: [Option<f64>; 2],
    outrun: Option<f64>,
    args: &mut Args,
) -> bool {
    let Some(at) = cx.at else { return false };
    let v = cx.v;
    let world = v.r.world;
    let econ = v.r.economy();
    let pop = v.r.population_opt();
    let (mut stock, mut empty, mut adults, mut arrived) = (0.0, 0.0, 0.0, 0.0f64);
    // Households the arrivals make, at each town's own adults to a home.
    let mut moved_in = 0.0f64;
    for mu in &world.municipalities {
        let inside = match at {
            Jurisdiction::Municipality { id } => id == mu.id,
            Jurisdiction::Region { id } => mu.region == id,
            Jurisdiction::Nation => true,
        };
        let Some(h) = econ.munis.get(mu.id.index()).map(|x| &x.housing) else {
            continue;
        };
        if !inside {
            continue;
        }
        stock += h.stock.pmax(0.0);
        empty += (h.stock * h.vacancy).pmax(0.0);
        if let Some(p) = pop {
            let town: f64 = p.municipality_groups(world, mu.id).iter().sum();
            let came = p
                .flows
                .get(mu.id.index())
                .map_or(0.0, |f| f64::from(f.arrived));
            adults += town;
            arrived += came;
            if town > 0.0 {
                moved_in += came * h.households.pmax(0.0) / town;
            }
        }
    }
    if stock <= 0.0 {
        return false;
    }
    // With a slot, the area cast in it (DEC-116): its neighbourhoods' homes.
    let (town_stock, town_empty) = (stock, empty);
    if let Some(role) = slot {
        let Some(crate::arcs::ArcActor::Area { area }) = cx.arc.and_then(|r| r.actor(role)) else {
            return false;
        };
        let Some((s, e)) = homes_in(world, econ, &area.hoods(world)) else {
            return false;
        };
        stock = s;
        empty = e;
    }
    // The tightest neighbourhood: its share is read, the towns' is told.
    let mut area_vac = None;
    if tightest && slot.is_none() {
        let Some(x) = at
            .hoods(world)
            .into_iter()
            .filter_map(|h| homes_in(world, econ, &[h]).map(|(s, e)| e / s))
            .reduce(|a, b| if b < a { b } else { a })
        else {
            return false;
        };
        area_vac = Some(x);
    }
    let vac = area_vac.unwrap_or(empty / stock);
    let arr = if adults > 0.0 { arrived / adults } else { 0.0 };
    if !in_range(vac, vacancy[0], vacancy[1])
        || !in_range(arr, arrivals[0], arrivals[1])
        || outrun.is_some_and(|o| moved_in < o * town_empty.pmax(1.0))
    {
        return false;
    }
    let tenths = |x: f64| {
        let t = (x * 1000.0).round().pmax(0.0) as u64;
        format!("{}.{}", t / 10, t % 10)
    };
    if let Some(x) = area_vac {
        args.insert("area_vacancy".into(), tenths(x));
        (stock, empty) = (town_stock, town_empty);
    }
    args.insert("vacancy".into(), tenths(empty / stock));
    args.insert("empty".into(), (empty.round().pmax(0.0) as u64).to_string());
    args.insert(
        "arrivals".into(),
        (arrived.round().pmax(0.0) as u64).to_string(),
    );
    true
}

/// The homes of some neighbourhoods (world indices) and those standing
/// empty (DEC-116); `None` where they have none. A town not split yet
/// stands for each of its neighbourhoods with its own figures.
pub(crate) fn homes_in(
    world: &crate::world::World,
    econ: &crate::economy::EconomyState,
    hoods: &[usize],
) -> Option<(f64, f64)> {
    let (mut s, mut e) = (0.0, 0.0);
    for &i in hoods {
        let Some(hood) = world.neighborhoods.get(i) else {
            continue;
        };
        let Some(h) = econ
            .munis
            .get(hood.municipality.index())
            .map(|x| &x.housing)
        else {
            continue;
        };
        let (hs, hv) = h.hood(hood.id).map_or_else(
            || (h.stock / h.hoods.len().max(1) as f64, h.vacancy),
            |x| (x.stock, x.vacancy),
        );
        s += hs.pmax(0.0);
        e += (hs * hv).pmax(0.0);
    }
    (s > 0.0).then_some((s, e))
}

/// `bill_costs`: the person in the slot has a bill before the body the
/// player can still vote on, and a yes would cost the player (see
/// [`costly_bill`]).
fn bill_costs(cx: &Ctx<'_>, slot: &str, taken_up: bool, args: &mut Args) -> bool {
    let Some(p) = cx.person(slot) else {
        return false;
    };
    let Some((bill, bind)) = costly_bill(cx.v, p, taken_up) else {
        return false;
    };
    if let Some(law) = crate::policy::law_args(cx.v.content(), cx.v.r.policy(), bill) {
        args.extend(law);
    }
    args.insert("bind".into(), bind.into());
    true
}

/// The bill a creditor calls a favour in on (the favour, DEC-109): one
/// before the body that the player can still vote on and a yes would cost
/// them (their ward leans against it, their party's line is against it,
/// or a promise they hold forbids it; the first bind that holds). First
/// the bills the person sponsors, in id order; then, with `taken_up`, the
/// bills they take up: anyone else's that their values lean for (a
/// positive alignment of the bill's signature with them), the one they
/// want most first, then by id. Returns the bill and its bind (`seat`,
/// `party` or `promise`).
pub fn costly_bill(v: &View<'_>, p: CharacterId, taken_up: bool) -> Option<(u32, &'static str)> {
    let mut theirs: Vec<(u32, i64)> = Vec::new();
    let values = characters::values_of(v.pol, p);
    for b in &v.r.policy().instances {
        if b.status != PolicyStatus::UnderConsideration || !v.can_vote(b.id.0) {
            continue;
        }
        let sponsor = b
            .sponsor
            .and_then(|s| v.pol.get(s))
            .is_some_and(|s| s.character == p);
        if sponsor {
            theirs.push((b.id.0, i64::MIN));
            continue;
        }
        if !taken_up {
            continue;
        }
        let Some(t) = crate::policy::resolve(v.content(), v.r.policy(), b) else {
            continue;
        };
        let want = values.map_or(0.0, |x| crate::politics::alignment(&t.signature_weights, x));
        if want > 0.0 {
            // Most wanted first: sorted ascending by the negated want.
            theirs.push((b.id.0, -((want * 1e6).round() as i64)));
        }
    }
    theirs.stable_sort_by_key(|&(id, want)| (want, id));
    theirs
        .into_iter()
        .find_map(|(bill, _)| bind_of(v, bill).map(|bind| (bill, bind)))
}

/// What a yes on the bill would cost the player, if anything: their ward
/// leans against it (`seat`), their party's line is against it (`party`),
/// or a promise they hold forbids it (`promise`); the first that holds.
pub fn bind_of(v: &View<'_>, bill: u32) -> Option<&'static str> {
    if v.ward_lean(bill) < -0.02 {
        return Some("seat");
    }
    if v.party_line(bill) < 0 {
        return Some("party");
    }
    v.r.asks()
        .asks
        .iter()
        .filter(|a| matches!(a.status, crate::asks::AskStatus::Accepted { .. }))
        .flat_map(|a| a.needs.iter())
        .filter_map(|n| match n {
            crate::asks::Need::VoteAgainstAll { tag } => Some(tag.as_str()),
            _ => None,
        })
        .any(|t| crate::asks::resolve::tagged(v.r, bill, t))
        .then_some("promise")
}

/// A named plant's state as content names it.
pub fn plant_state(
    s: &crate::economy::plants::PlantStatus,
) -> mandate_content::condition::PlantState {
    use crate::economy::plants::PlantStatus as P;
    use mandate_content::condition::PlantState as S;
    match s {
        P::Running => S::Running,
        P::ShortTime { .. } => S::ShortTime,
        P::Threatened { .. } => S::Threatened,
        P::Closed { .. } => S::Closed,
    }
}

/// `plant` (DEC-110): the plant at a run's place role, or any plant in the
/// jurisdiction (the first that fits, in id order), in one of the states
/// asked for; under notice, its date close enough.
fn plant_holds(
    cx: &Ctx<'_>,
    slot: Option<&str>,
    status: &[mandate_content::condition::PlantState],
    closes_within_days: Option<u32>,
    strained: Option<bool>,
    args: &mut Args,
) -> bool {
    use crate::economy::plants::{self, PlantStatus};
    let v = cx.v;
    let econ = v.r.economy();
    let world = v.r.world;
    let today = v.date();
    let fits = |p: &plants::Plant| {
        strained.is_none_or(|s| plant_strained(p) == s)
            && (status.is_empty() || status.contains(&plant_state(&p.status)))
            && closes_within_days.is_none_or(|d| match p.status {
                PlantStatus::Threatened { closes_on, .. } => {
                    closes_on <= today || today.days_until(closes_on) <= d
                }
                _ => false,
            })
    };
    let found = match slot {
        Some(role) => match cx.arc.and_then(|r| r.actor(role)) {
            // The plant at the place; asked for a closed one, the last
            // there that closed, so old workings stay the shut works' even
            // once a new firm has taken the site.
            Some(crate::arcs::ArcActor::Place { id }) => {
                let closed_only = !status.is_empty()
                    && status
                        .iter()
                        .all(|s| *s == mandate_content::condition::PlantState::Closed);
                plants::at_place(econ, id).filter(|p| fits(p)).or_else(|| {
                    closed_only
                        .then(|| econ.plants.iter().rev().find(|p| p.place == id && fits(p)))
                        .flatten()
                })
            }
            _ => None,
        },
        None => {
            let Some(at) = cx.at else { return false };
            econ.plants.iter().find(|p| {
                world
                    .places
                    .get(p.place.index())
                    .is_some_and(|pl| at.contains_hood(world, pl.neighborhood))
                    && fits(p)
            })
        }
    };
    let Some(p) = found else { return false };
    for (k, x) in plants::text_args(econ, v.content(), p.id) {
        args.insert(k.into(), x);
    }
    // A closed plant keeps its last size: the jobs that went with it.
    let jobs = match p.status {
        PlantStatus::Closed { .. } => p.capacity.round().pmax(0.0) as u32,
        _ => plants::facts(econ, world, v.content(), p.id).map_or(0, |f| f.jobs),
    };
    args.insert("jobs".into(), jobs.to_string());
    args.insert("founded".into(), p.founded.to_string());
    if let PlantStatus::Closed { since, .. } = p.status {
        args.insert("closed_year".into(), since.calendar().year.to_string());
    }
    if let PlantStatus::Threatened { closes_on, .. } = p.status {
        let c = closes_on.calendar();
        args.insert("closes_day".into(), c.day.to_string());
        args.insert("closes_month_key".into(), format!("month-{}", c.month));
        args.insert("closes_year".into(), c.year.to_string());
    }
    true
}

/// Whether a firm is under strain (`plant` with `strained`): its demand
/// this month under the line that puts a works on short time, or under
/// the notice line (the economy's own counters), or on short time or
/// under notice already.
pub fn plant_strained(p: &crate::economy::plants::Plant) -> bool {
    use crate::economy::plants::PlantStatus as P;
    match p.status {
        P::Running => p.turn > 0 || p.strain > 0,
        P::ShortTime { .. } | P::Threatened { .. } => true,
        P::Closed { .. } => false,
    }
}

/// A town's unions' strength (`economy.union`): the share of its jobs in
/// organised sectors, × `no_hall` where no union hall is open in it.
pub fn union_strength(r: &crate::scheduler::Reads<'_>, m: MunicipalityId) -> f64 {
    let p = &r.content.economy.union;
    let Some(mu) = r.economy().munis.get(m.index()) else {
        return 0.0;
    };
    let total = mu.total_jobs();
    if total <= 0.0 || p.organised.is_empty() {
        return 0.0;
    }
    let organised: f64 = p
        .organised
        .iter()
        .map(|d| mu.jobs_with(r.content, *d))
        .sum();
    let hall = r.world.places.iter().any(|pl| {
        pl.municipality == m && pl.is_open() && pl.kind == crate::world::PlaceKind::UnionHall
    });
    let share = (organised / total).clamp(0.0, 1.0);
    if hall {
        share
    } else {
        share * p.no_hall.clamp(0.0, 1.0)
    }
}

/// `union`: the strongest unions of the towns the slot or the
/// jurisdiction names, within their bounds.
fn union_holds(
    cx: &Ctx<'_>,
    slot: Option<&str>,
    min: Option<f64>,
    max: Option<f64>,
    args: &mut Args,
) -> bool {
    let r = cx.v.r;
    let best = towns_of(cx, slot)
        .into_iter()
        .map(|m| union_strength(r, m))
        .filter(|x| in_range(*x, min, max))
        .fold(None, |b: Option<f64>, x| match b {
            Some(b) if b >= x => Some(b),
            _ => Some(x),
        });
    let Some(x) = best else { return false };
    args.insert(
        "union_share".into(),
        ((x * 100.0).round().pmax(0.0) as u64).to_string(),
    );
    true
}

/// `heatwave`: the latest spell of heat of the towns the slot or the
/// jurisdiction names, at a phase asked for, its care within bounds.
fn heat_holds(
    cx: &Ctx<'_>,
    slot: Option<&str>,
    phase: &[mandate_content::HeatPhase],
    care: [Option<f64>; 2],
    args: &mut Args,
) -> bool {
    use crate::environment::HeatPhase as P;
    use mandate_content::HeatPhase as C;
    let r = cx.v.r;
    let today = cx.v.date();
    let env = r.environment();
    let best = towns_of(cx, slot)
        .into_iter()
        .filter_map(|m| crate::environment::heat_in(env, m.0))
        .filter(|h| {
            let now = match h.phase(today) {
                P::Forecast => C::Forecast,
                P::On => C::On,
                // Over once its toll is counted (the day it ends).
                P::Over if h.deaths.is_some() => C::Over,
                P::Over => C::On,
            };
            (phase.is_empty() || phase.contains(&now)) && in_range(h.care, care[0], care[1])
        })
        .max_by_key(|h| (h.forecast, std::cmp::Reverse(h.municipality)));
    let Some(h) = best else { return false };
    let c = h.begins.calendar();
    args.insert("heat_day".into(), c.day.to_string());
    args.insert("heat_month_key".into(), format!("month-{}", c.month));
    args.insert("heat_days".into(), h.days().to_string());
    let old = r.population_opt().map_or(0, |pop| {
        crate::environment::old_residents(
            r.world,
            pop,
            crate::world::MunicipalityId(h.municipality),
        )
    });
    args.insert("heat_old".into(), old.to_string());
    args.insert("heat_deaths".into(), h.deaths.unwrap_or(0).to_string());
    true
}

/// The towns an arc's role names (a place: its town; a town cast as a
/// jurisdiction), or, without a role, the jurisdiction's towns.
fn towns_of(cx: &Ctx<'_>, slot: Option<&str>) -> Vec<MunicipalityId> {
    use crate::arcs::ArcActor;
    let world = cx.v.r.world;
    match slot {
        Some(role) => match cx.arc.and_then(|r| r.actor(role)) {
            Some(ArcActor::Place { id }) => world
                .places
                .get(id.index())
                .and_then(|p| world.neighborhoods.get(p.neighborhood.index()))
                .map(|n| n.municipality)
                .into_iter()
                .collect(),
            Some(ArcActor::Jurisdiction {
                at: Jurisdiction::Municipality { id },
            }) => vec![id],
            _ => Vec::new(),
        },
        None => match cx.at {
            Some(at) => world
                .municipalities
                .iter()
                .filter(|m| match at {
                    Jurisdiction::Municipality { id } => m.id == id,
                    Jurisdiction::Region { id } => m.region == id,
                    Jurisdiction::Nation => true,
                })
                .map(|m| m.id)
                .collect(),
            None => Vec::new(),
        },
    }
}

/// `investment`: the pool gathered toward a works waiting for a firm, as
/// a share of the smallest plant the town's class opens (the town gathered
/// furthest, of those the slot or the jurisdiction names).
fn investment_holds(
    cx: &Ctx<'_>,
    slot: Option<&str>,
    min: Option<f64>,
    max: Option<f64>,
    args: &mut Args,
) -> bool {
    use crate::economy::plants;
    let r = cx.v.r;
    let econ = r.economy();
    let best = towns_of(cx, slot)
        .into_iter()
        .filter_map(|m| plants::pool_share(econ, r.content, r.world, m).map(|x| (m, x)))
        .fold(None, |b: Option<(MunicipalityId, f64)>, x| match b {
            Some(b) if b.1 >= x.1 => Some(b),
            _ => Some(x),
        });
    let Some((m, share)) = best else {
        return false;
    };
    if !in_range(share, min, max) {
        return false;
    }
    let jobs = econ.munis.get(m.index()).map_or(0.0, |x| x.prospect);
    args.insert(
        "invest_jobs".into(),
        (jobs.round().pmax(0.0) as u64).to_string(),
    );
    args.insert(
        "invest_share".into(),
        ((share * 100.0).round().pmax(0.0) as u64).to_string(),
    );
    true
}

/// `works_opened`: a plant opened in the town cast in the slot since the
/// run was raised (a plant's id at or above the run's reading of it).
fn works_opened_holds(cx: &Ctx<'_>, slot: &str, args: &mut Args) -> bool {
    let Some(run) = cx.arc else { return false };
    let Some(from) = run.base(&format!("{slot}.plants")) else {
        return false;
    };
    let towns = towns_of(cx, Some(slot));
    let econ = cx.v.r.economy();
    let Some(p) = econ
        .plants
        .iter()
        .skip(from as usize)
        .find(|p| towns.contains(&p.municipality))
    else {
        return false;
    };
    args.insert(
        "opened_jobs".into(),
        (p.capacity.round().pmax(0.0) as u64).to_string(),
    );
    true
}

/// `club`: a town's crowd (the adults who would come to a match), within
/// its bounds, as a number and as a share of its adults, with or without
/// a ground of its own; the jurisdiction's largest crowd that holds.
fn club_holds(
    cx: &Ctx<'_>,
    crowd: [Option<f64>; 2],
    share: [Option<f64>; 2],
    ground: Option<bool>,
    args: &mut Args,
) -> bool {
    let Some(at) = cx.at else { return false };
    let r = cx.v.r;
    let Some(pop) = r.population_opt() else {
        return false;
    };
    let best = r
        .world
        .municipalities
        .iter()
        .filter(|m| match at {
            Jurisdiction::Municipality { id } => id == m.id,
            Jurisdiction::Region { id } => m.region == id,
            Jurisdiction::Nation => true,
        })
        .filter(|m| ground.is_none_or(|g| crate::places::has_ground(r.world, m.id) == g))
        .filter_map(|m| crate::places::crowd(r.world, pop, r.content, m.id))
        .filter(|c| in_range(c.crowd, crowd[0], crowd[1]) && in_range(c.share, share[0], share[1]))
        .fold(None, |b: Option<crate::places::Crowd>, x| match b {
            Some(b) if b.crowd >= x.crowd => Some(b),
            _ => Some(x),
        });
    let Some(c) = best else { return false };
    let tens = (c.crowd / 10.0).round().pmax(0.0) as u64 * 10;
    args.insert("crowd".into(), tens.to_string());
    args.insert(
        "crowd_share".into(),
        ((c.share * 100.0).round().pmax(0.0) as u64).to_string(),
    );
    true
}

/// Do all conditions hold? Collects their arguments.
pub fn all_hold(cx: &Ctx<'_>, cs: &[Condition], args: &mut Args) -> bool {
    cs.iter().all(|c| holds(cx, c, args))
}

/// Does a condition hold? Adds the arguments it provides when it does.
pub fn holds(cx: &Ctx<'_>, c: &Condition, args: &mut Args) -> bool {
    use Condition as C;
    // DEC-098: a local-only variant reads a town; for a region, the nation
    // or no jurisdiction it never holds.
    if !matches!(c, C::Any { .. }) && c.tier() == CondTier::Local && cx.town_id().is_none() {
        return false;
    }
    let v = cx.v;
    let pol = v.pol;
    let content = v.content();
    let today = v.date();
    let m = cx.town_id().map(|t| t.0).unwrap_or(0);
    match c {
        // --- The town's situation ----------------------------------------------------
        C::Crisis { kind, min_severity } => {
            let Some(x) = cx.town_character().and_then(|t| {
                t.crises
                    .iter()
                    .filter(|x| {
                        kind.as_ref().is_none_or(|k| &x.kind == k)
                            && x.severity as f64 >= *min_severity
                    })
                    .max_by(|a, b| a.severity.pcmp(&b.severity))
            }) else {
                return false;
            };
            if let Some(d) = content.crises.iter().find(|d| d.id == x.kind) {
                args.insert("crisis_key".into(), d.name_key.clone());
            }
            true
        }
        C::Indicator {
            indicator,
            min,
            max,
        } => in_range(
            crate::concerns::indicator(v.r, m as usize, *indicator),
            *min,
            *max,
        ),
        C::Concern { .. } => concern(cx, c, args),
        C::Industry { drivers } => {
            let Some(s) = cx
                .town_character()
                .and_then(|t| t.industry.as_deref())
                .and_then(|s| content.sector(s))
            else {
                return false;
            };
            if drivers.as_ref().is_some_and(|d| !d.contains(&s.driver)) {
                return false;
            }
            args.insert("industry_key".into(), crate::overheard::talk_key(s));
            true
        }
        C::PlantClosure { within_months } => {
            let Some(events) = cx.st.map(|st| &st.events).or(cx.events) else {
                return false;
            };
            let days = *within_months as u32 * 30;
            let found = events
                .iter()
                .rev()
                .take_while(|e| e.date.days_until(today) <= days)
                .find_map(|e| match &e.kind {
                    crate::events::EventKind::PlantClosure {
                        municipality,
                        sector,
                        jobs,
                        ..
                    } if *municipality == m => Some((sector.clone(), *jobs)),
                    _ => None,
                });
            let Some((sector, jobs)) = found else {
                return false;
            };
            if let Some(s) = content.sector(&sector) {
                args.insert("industry_key".into(), crate::overheard::talk_key(s));
            }
            args.insert("jobs".into(), jobs.to_string());
            true
        }
        C::Disaster {
            within_months,
            hazard: None,
            except,
        } => {
            let recent =
                v.r.economy()
                    .munis
                    .get(m as usize)
                    .is_some_and(|e| e.months_since_disaster < *within_months);
            if !recent || except.is_empty() {
                return recent;
            }
            // The latest strike that damaged homes, unless another arc
            // tells its kind.
            let Some(kind) = latest_strike(v, m, today, u32::from(*within_months) * 30) else {
                return false;
            };
            if except
                .iter()
                .any(|k| crate::arcs::cast::hazard_kind(*k) == kind)
            {
                return false;
            }
            args.insert("hazard".into(), hazard_arg(kind).into());
            true
        }
        // Of one hazard: the environment's footprint (homes it damaged
        // that are not yet repaired).
        C::Disaster {
            within_months,
            hazard: Some(k),
            ..
        } => {
            let kind = crate::arcs::cast::hazard_kind(*k);
            let days = u32::from(*within_months) * 30;
            let env = v.r.environment();
            v.r.world.hoods_of(MunicipalityId(m)).any(|h| {
                env.damage(NeighborhoodId(h as u32)).is_some_and(|d| {
                    d.hazard == kind && d.struck <= today && d.struck.days_until(today) < days
                })
            })
        }
        C::Drought { within_months } => v.r.environment().drought(m).is_some_and(|d| {
            d.struck <= today && d.struck.days_until(today) < u32::from(*within_months) * 30
        }),
        C::LawInForce { templates, absent } => {
            let any = v.r.policy().in_municipality(m).any(|p| {
                matches!(p.status, PolicyStatus::Enacted | PolicyStatus::InEffect)
                    && templates.contains(&p.template)
            });
            any != *absent
        }
        C::Water { feature } => {
            let mu = v.r.world.municipalities.get(m as usize);
            let river = mu.is_some_and(|x| x.on_river);
            let coast = mu.is_some_and(|x| x.coastal);
            match feature {
                WaterFeature::River => river,
                WaterFeature::Coast => coast,
                WaterFeature::Any => river || coast || waterfront(cx),
            }
        }
        C::Dry => {
            let mu = v.r.world.municipalities.get(m as usize);
            !(mu.is_some_and(|x| x.on_river) || mu.is_some_and(|x| x.coastal) || waterfront(cx))
        }
        C::Broker => {
            let Some(n) = cx
                .town_character()
                .and_then(|t| t.broker)
                .and_then(|b| name(cx, b))
            else {
                return false;
            };
            args.insert("broker".into(), n);
            true
        }
        C::PowerShape { shapes, is } => {
            let Some(id) = cx
                .town_character()
                .and_then(|t| t.shape.as_ref())
                .map(|s| s.id.clone())
            else {
                return false;
            };
            let yes = shapes.contains(&id);
            if yes
                && *is
                && let Some(d) = content.power_shape(&id)
            {
                args.insert("shape_key".into(), d.name_key.clone());
            }
            yes == *is
        }
        C::SeatShare { party, min, max } => {
            let (Some(at), Some(c)) = (cx.at, content.constitutions.get(&v.r.meta.constitution))
            else {
                return false;
            };
            let exec = *party == mandate_content::condition::SeatParty::Executive;
            crate::characters::town::seat_share(pol, c, at, exec)
                .is_some_and(|x| in_range(x, *min, *max))
        }
        C::Organisations { min, stake } => {
            let t = cx.town_character();
            let driver = t
                .and_then(|t| t.industry.as_deref())
                .and_then(|s| content.sector(s))
                .map(|s| s.driver);
            let crisis = t.and_then(|t| t.crisis()).map(|c| c.kind.clone());
            let n = crate::characters::town::leaders_in(pol, v.r.world, content, MunicipalityId(m))
                .into_iter()
                .filter_map(|id| {
                    pol.characters
                        .get(id)
                        .and_then(|c| c.named.as_deref())
                        .and_then(|n| content.occupation(&n.occupation))
                })
                .filter(|o| match stake {
                    mandate_content::condition::OrgStake::Any => {
                        !o.stake.drivers.is_empty() || !o.stake.crises.is_empty()
                    }
                    mandate_content::condition::OrgStake::Town => {
                        driver.is_some_and(|d| o.stake.drivers.contains(&d))
                            || crisis.as_ref().is_some_and(|k| o.stake.crises.contains(k))
                    }
                })
                .count();
            n >= *min as usize
        }
        C::KinInPosts { min } => {
            crate::characters::town::kin_in_posts(pol, v.r.world, content, MunicipalityId(m))
                >= *min as usize
        }
        C::Outlet { reach_min } => {
            let at = Jurisdiction::town(MunicipalityId(m));
            v.r.media()
                .outlets
                .iter()
                .any(|o| !o.social && o.scope.at() == at && o.reach as f64 >= *reach_min)
        }
        C::BelievesNobody { is } => {
            let Some(t) = cx.talk else { return false };
            let s = Subject::Broker { town: t.town };
            if t.told(&s) < knowledge::Level::Heard {
                return false;
            }
            let nobody = matches!(
                crate::characters::knows::belief(t.st, t.content, t.speaker, &s),
                Some(knowledge::ClaimValue::Nobody)
            );
            nobody == *is
        }
        C::Rival => {
            let Some(n) = cx
                .town_character()
                .and_then(|t| t.rival)
                .and_then(|r| name(cx, r))
            else {
                return false;
            };
            args.insert("rival".into(), n);
            true
        }
        C::RivalRecord { min, max } => {
            let Some((n, record)) = cx.town_character().and_then(|t| t.rival).and_then(|r| {
                let p = pol.politicians.iter().find(|p| p.character == r)?;
                Some((p.full_name(), p.record as f64))
            }) else {
                return false;
            };
            if !in_range(record, *min, *max) {
                return false;
            }
            args.insert("rival".into(), n);
            true
        }
        C::Scandal { about } => {
            let me = v.player().map(|p| p.politician);
            let rival = cx
                .town_character()
                .and_then(|t| t.rival)
                .and_then(|r| pol.politicians.iter().find(|p| p.character == r))
                .map(|p| p.id);
            let Some(x) =
                v.r.media()
                    .scandals
                    .iter()
                    .rev()
                    .filter(|x| x.running() && x.town == m)
                    .find(|x| match about {
                        HeardSubject::Anyone => true,
                        HeardSubject::Player => Some(x.subject) == me,
                        HeardSubject::Rival => Some(x.subject) == rival,
                    })
            else {
                return false;
            };
            let Some(n) = pol.get(x.subject).map(|p| p.full_name()) else {
                return false;
            };
            args.insert("subject".into(), n);
            args.insert(
                "fact_key".into(),
                format!("fact-{}", x.kind.replace('_', "-")),
            );
            true
        }
        C::Headline => {
            let media = v.r.media();
            let Some(s) = media.stories.iter().rev().find(|s| {
                s.town == m
                    && s.date.days_until(today) <= NEWS_DAYS
                    && media
                        .outlet(s.outlet)
                        .is_some_and(|o| o.covers(v.r.world, m))
            }) else {
                return false;
            };
            cx.story.set(Some(s.id));
            true
        }
        C::PlayerAwareness { min, max } => {
            let (Some((aw, _)), Some(n)) = (standing(cx), player_name(cx)) else {
                return false;
            };
            if !in_range(aw, *min, *max) {
                return false;
            }
            args.insert("player".into(), n);
            true
        }
        C::PlayerApproval { min, max } => {
            let (Some((aw, ap)), Some(n)) = (standing(cx), player_name(cx)) else {
                return false;
            };
            if aw < KNOWN || !in_range(ap, *min, *max) {
                return false;
            }
            args.insert("player".into(), n);
            true
        }
        C::Shedding { min } => {
            let (Some(st), Some(Location::Place { place })) = (cx.st, cx.here) else {
                return false;
            };
            let Some(p) = st.world.places.get(place.index()) else {
                return false;
            };
            let Some(s) = content
                .place_kind(p.kind.key())
                .and_then(|k| k.sector.as_deref())
                .and_then(|s| content.sector(s))
            else {
                return false;
            };
            let x = crate::visits::shedding(st, content, p.municipality, &s.id);
            if x <= 0.0 || x < *min {
                return false;
            }
            args.insert("industry_key".into(), crate::overheard::talk_key(s));
            true
        }
        C::Present { occupations } => {
            let (Some(st), Some(loc)) = (cx.st, cx.here) else {
                return false;
            };
            crate::visits::present(st, content, loc)
                .into_iter()
                .any(|c| {
                    crate::visits::occupation_of(st, c)
                        .is_some_and(|o| occupations.iter().any(|w| w == o))
                })
        }
        // --- Time and the calendar ---------------------------------------------------
        C::DayPart { parts } => cx.day_part().is_some_and(|p| parts.contains(&p)),
        C::Phase { phase } => {
            let Some(at) = cx.at else {
                return false;
            };
            let running = pol
                .elections
                .races
                .iter()
                .any(|r| r.seat.at() == at && r.election_day >= today);
            running == (*phase == Phase::Campaign)
        }
        C::ElectionWithin { days } => cx
            .election_day()
            .is_some_and(|d| d >= today && today.days_until(d) <= *days),
        C::MonthsInPlay { min } => {
            v.play_began().days_until(today) >= min * 30 && today >= v.play_began()
        }
        // --- The player --------------------------------------------------------------
        C::Campaigning { is } => v.campaigning() == *is,
        C::Office { posts, role } => {
            // Role words through the constitution (DEC-098), or `any` / `none`.
            let Some(p) = v.player().and_then(|pl| pol.get(pl.politician)) else {
                return false;
            };
            let word = content
                .constitutions
                .get(&v.r.meta.constitution)
                .and_then(|c| crate::politics::role_word(c, p));
            posts.iter().chain(role.iter()).any(|w| match w.as_str() {
                mandate_content::OFFICE_ANY => p.in_office(),
                mandate_content::OFFICE_NONE => !p.in_office(),
                w => word == Some(w),
            })
        }
        C::HoldsPower { power } => {
            let (Some(pl), Some(at)) = (v.player(), cx.at) else {
                return false;
            };
            let Some(c) = content.constitutions.get(&v.r.meta.constitution) else {
                return false;
            };
            crate::politics::holds_power_at(pol, c, pl.politician, *power, at)
        }
        C::Track { track, min, max } => v.track(*track).is_some_and(|x| in_range(x, *min, *max)),
        C::Money { min, max } => v
            .player()
            .is_some_and(|pl| in_range(pl.money.units() as f64, *min, *max)),
        C::Answered { .. } => !crate::narrative::cast::answered_matches(v, c, cx.cast).is_empty(),
        C::SponsoredLaw {
            status,
            min_age_days,
            max_age_days,
            chance,
            slot,
        } => {
            let Some(pl) = v.player() else { return false };
            let only = match slot {
                Some(r) => match crate::narrative::actor_of(cx.cast, r) {
                    Some(Actor::Policy { id }) => Some(id),
                    _ => return false,
                },
                None => None,
            };
            let salt = crate::narrative::cast::sponsored_law_salt(c);
            // The player's laws in any jurisdiction (DEC-098).
            v.r.policy().instances.iter().any(|p| {
                if p.sponsor != Some(pl.politician) || only.is_some_and(|id| id != p.id.0) {
                    return false;
                }
                let (ok, from) = match status {
                    LawStatus::InForce => (p.active(), p.enacted_on),
                    LawStatus::Pending => (
                        p.status == PolicyStatus::UnderConsideration,
                        p.introduced_on,
                    ),
                    LawStatus::Ended => (
                        p.status == PolicyStatus::Ended,
                        p.enacted_on.or(p.introduced_on),
                    ),
                };
                let Some(from) = from.filter(|f| *f <= today) else {
                    return false;
                };
                let age = from.days_until(today);
                ok && age >= *min_age_days
                    && max_age_days.is_none_or(|m| age <= m)
                    && (*chance >= 1.0
                        || mandate_core::rng::keyed(
                            v.r.meta.seed,
                            mandate_core::Stream::Director,
                            &[crate::narrative::KEY_SPONSORED_LAW, p.id.0 as u64, salt],
                        )
                        .next_f64()
                            < *chance)
            })
        }
        C::Knows { subject, min } => {
            crate::narrative::learn::knows(v, subject, *min, cx.cast, cx.here_hood())
        }
        C::PlayerKnows { subject, min, max } => {
            let Some(t) = cx.talk else {
                return false;
            };
            // Something that does not exist here (a town without a broker)
            // is unknown to the player, and gives no arguments.
            let s = t.subject(subject);
            let l = s
                .as_ref()
                .map(|s| knowledge::knows(t.st, s))
                .unwrap_or_default();
            if min.is_some_and(|a| l < a) || max.is_some_and(|z| l > z) {
                return false;
            }
            if let Some(s) = &s {
                t.subject_args(s, args);
            }
            true
        }
        // --- A person in a slot ------------------------------------------------------
        // `is: false`: none of these roles (someone with no role at all, a
        // politician out of office, has none of them).
        C::Occupation {
            slot,
            occupations,
            is,
        } => cx
            .person(slot)
            .is_some_and(|p| role_key(cx, p).is_some_and(|r| occupations.contains(&r)) == *is),
        C::Trait { slot, traits } => cx
            .person(slot)
            .and_then(|p| pol.characters.get(p))
            .is_some_and(|ch| ch.traits.iter().any(|t| traits.contains(t))),
        C::Personality {
            slot,
            axis,
            min,
            max,
        } => cx
            .person(slot)
            .and_then(|p| characters::profile(pol, v.r.world, p))
            .is_some_and(|p| {
                let x = &p.personality;
                let val = match axis.as_str() {
                    "ambition" => x.ambition,
                    "integrity" => x.integrity,
                    "warmth" => x.warmth,
                    "boldness" => x.boldness,
                    "loyalty" => x.loyalty,
                    _ => return false,
                };
                in_range(val as f64, *min, *max)
            }),
        C::Goal { slot, goal } => cx.person(slot).is_some_and(|p| {
            pol.characters
                .goals
                .iter()
                .any(|g| g.holder == p && &g.goal == goal)
        }),
        C::Opinion { slot, min, max } => match (cx.person(slot), cx.me()) {
            (Some(p), Some(me)) => {
                p != me && in_range(characters::opinion(pol, p, me) as f64, *min, *max)
            }
            _ => false,
        },
        C::Trust { slot, min, max } => match (cx.person(slot), cx.me()) {
            (Some(p), Some(me)) => {
                p != me && in_range(characters::trust(pol, content, p, me) as f64, *min, *max)
            }
            _ => false,
        },
        C::Remembers { slot, kinds } => remembers(cx, slot, kinds, args),
        C::PlayerDid {
            deed,
            within_days,
            scope,
        } => player_did(cx, *deed, *within_days, *scope, args),
        C::AskOutcome {
            slot,
            status,
            within_days,
        } => ask_outcome(cx, slot, *status, *within_days, args),
        // Only a sifting pattern has an event in focus (`spine::sift`
        // evaluates these there); the validator refuses them elsewhere.
        C::Event { .. } | C::EventBy { .. } => false,
        C::Sifted {
            slot,
            patterns,
            within_days,
        } => sifted(cx, slot, patterns, *within_days, args),
        C::Favour {
            slot,
            owed_to_player,
            is,
        } => {
            let (Some(p), Some(me)) = (cx.person(slot), cx.me()) else {
                return false;
            };
            if p == me {
                return false;
            }
            let n = if *owed_to_player {
                characters::favours_owed(pol, p, me)
            } else {
                characters::favours_owed(pol, me, p)
            };
            if (n > 0) != *is {
                return false;
            }
            args.insert("n".into(), n.to_string());
            true
        }
        C::BillCosts { slot, taken_up } => bill_costs(cx, slot, *taken_up, args),
        C::Met { slot, is } => {
            let (Some(p), Some(me)) = (cx.person(slot), cx.me()) else {
                return false;
            };
            let talked = v.player().is_some_and(|pl| pl.talk.used.contains_key(&p));
            let met = pol.characters.get(p).is_some_and(|ch| {
                ch.memories.iter().any(|x| {
                    x.actor == me && x.kind == characters::MemoryKind::Met && x.date < today
                })
            });
            (p != me && (talked || met)) == *is
        }
        C::Familiar { slot, at_least, is } => {
            let (Some(p), Some(me)) = (cx.person(slot), cx.me()) else {
                return false;
            };
            p != me && (characters::familiar::band(pol, content, p, me) >= *at_least) == *is
        }
        C::IsBroker { slot, is } => {
            let Some(p) = cx.person(slot) else {
                return false;
            };
            // Any holder of the town's pull (DEC-117): a camp's leader, a
            // family's member in a post.
            let yes = cx
                .town_character()
                .is_some_and(|t| crate::characters::town::is_holder(t, p));
            if yes
                && *is
                && let Some(t) = cx.talk
            {
                t.broker_args(p, args);
            }
            yes == *is
        }
        C::IsRival { slot, is } => {
            let Some(p) = cx.person(slot) else {
                return false;
            };
            let yes = cx.town_character().and_then(|t| t.rival) == Some(p);
            if yes
                && *is
                && let Some(n) = name(cx, p)
            {
                args.insert("rival".into(), n);
            }
            yes == *is
        }
        C::FormerOfficeholder { slot, is } => {
            let Some(p) = cx.person(slot) else {
                return false;
            };
            let former = characters::knows::former_post(pol, p);
            if let Some((last, years)) = former
                && *is
            {
                let Some(c) = content.constitutions.get(&v.r.meta.constitution) else {
                    return false;
                };
                let (Some(d), Some(word)) = (last.post.def(c), last.post.word(c)) else {
                    return false;
                };
                args.insert(
                    "former_post_key".into(),
                    mandate_content::conversation::post_talk_key(d),
                );
                args.insert("former_role_key".into(), format!("role-{word}"));
                args.insert("former_years".into(), years.to_string());
            }
            former.is_some() == *is
        }
        C::PartyLineAgainstWard { slot } => match crate::narrative::actor_of(cx.cast, slot) {
            Some(Actor::Policy { id }) => {
                let line = v.party_line(id);
                let lean = v.ward_lean(id);
                line != 0 && lean.abs() > 0.02 && (line as f64) * lean < 0.0
            }
            _ => false,
        },
        C::CanVote { slot } => match crate::narrative::actor_of(cx.cast, slot) {
            Some(Actor::Policy { id }) => v.can_vote(id),
            _ => false,
        },
        // --- A conversation ----------------------------------------------------------
        C::Tells { subject, min } => {
            let Some(t) = cx.talk else {
                return false;
            };
            let Some(s) = t.subject(subject) else {
                return false;
            };
            if t.told(&s) < *min {
                return false;
            }
            let mut a = Args::new();
            t.subject_args(&s, &mut a);
            // Worries that worry nobody are no answer.
            if matches!(
                s,
                Subject::TownConcerns { .. } | Subject::HoodConcerns { .. }
            ) && !a.contains_key("concern_key")
            {
                return false;
            }
            // Someone who believes nobody runs things names no one: the
            // `believes_nobody` lines speak for them (FALLIBLE_ANSWERS §3).
            if matches!(s, Subject::Broker { .. }) && !a.contains_key("broker") {
                return false;
            }
            args.extend(a);
            true
        }
        C::Voice { voices } => cx
            .talk
            .and_then(crate::talk::reply::voice)
            .is_some_and(|x| voices.contains(&x.id)),
        C::About {
            kinds,
            places,
            workplace,
            home,
            office,
            works,
            here,
            tied,
            is,
        } => {
            let Some(t) = cx.talk else {
                return false;
            };
            // How the speaker is tied to the neighbourhood asked about.
            let ties = |a: &AboutRef| -> Option<crate::talk::context::HoodTies> {
                match a {
                    AboutRef::Hood { hood } => Some(t.ties(*hood)),
                    _ => None,
                }
            };
            let holds = t.about.is_some_and(|a| {
                if !kinds.is_empty() && !kinds.contains(&a.kind()) {
                    return false;
                }
                let place = match a {
                    AboutRef::Place { place } => t.st.world.places.get(place.index()),
                    _ => None,
                };
                if !places.is_empty()
                    && !place.is_some_and(|p| places.iter().any(|k| k == p.kind.key()))
                {
                    return false;
                }
                if let Some(h) = home {
                    let mine = matches!(a, AboutRef::Hood { .. })
                        && t.hood(HoodOf::About) == t.hood(HoodOf::SpeakerHome);
                    if mine != *h {
                        return false;
                    }
                }
                let tie = ties(a);
                for (want, got) in [
                    (office, tie.map(|x| x.office)),
                    (works, tie.map(|x| x.works)),
                    (here, tie.map(|x| x.here)),
                    (tied, tie.map(|x| x.any())),
                ] {
                    if let Some(w) = want
                        && got.unwrap_or(false) != *w
                    {
                        return false;
                    }
                }
                match workplace {
                    None => true,
                    Some(w) => {
                        let mine = place
                            .is_some_and(|p| t.workplace(t.speaker).is_some_and(|q| q.id == p.id));
                        mine == *w
                    }
                }
            });
            holds == *is
        }
        // --- A policy family's bound slots (DEC-092) ------------------------------------
        C::HoodConcern {
            slot, concern, top, ..
        } => {
            use crate::policy::families::Bound;
            let Some(Bound::Neighborhood { hood }) = cx.bound(slot) else {
                return false;
            };
            let Some(i) = content.concern_index(concern) else {
                return false;
            };
            let ranking = crate::concerns::ranked(
                v.r.population(),
                content,
                v.r.world,
                crate::concerns::Scope::Neighbourhood(*hood),
                Worry::Measured,
            );
            crate::concerns::place(&ranking, i).is_some_and(|(p, _)| p < *top as usize)
        }
        C::HoodHazard { slot, hazard, min } => {
            use crate::policy::families::Bound;
            let Some(Bound::Neighborhood { hood }) = cx.bound(slot) else {
                return false;
            };
            let Some(e) = v.r.environment().exposure(*hood) else {
                return false;
            };
            let x = match hazard {
                mandate_content::HazardKey::Flood => e.flood,
                mandate_content::HazardKey::Storm => e.storm,
                mandate_content::HazardKey::Wildfire => e.wildfire,
                mandate_content::HazardKey::Subsidence => 0,
            } as f64
                / 1000.0;
            x >= *min
        }
        C::SectorDecline { slot, min } => {
            use crate::policy::families::Bound;
            let Some(Bound::Sector { sector }) = cx.bound(slot) else {
                return false;
            };
            let Some(s) = content
                .sector_index(sector)
                .and_then(|k| v.r.economy().munis.get(m as usize)?.sectors.get(k))
            else {
                return false;
            };
            let base = s.baseline_jobs as f64;
            base > 0.0 && ((base - s.jobs) / base).pmax(0.0) >= *min
        }
        C::PlaceOpen { slot } | C::PlaceClosed { slot } => {
            use crate::policy::families::Bound;
            let Some(Bound::Place { place }) = cx.bound(slot) else {
                return false;
            };
            let open =
                v.r.world
                    .places
                    .get(place.index())
                    .is_some_and(|p| p.is_open());
            open == matches!(c, C::PlaceOpen { .. })
        }
        // --- Staged arcs (DEC-109) ---------------------------------------------------
        C::Arc {
            arc,
            stages,
            here,
            marks,
        } => {
            let (Some(at), Some(arcs)) = (cx.at, v.r.arcs()) else {
                return false;
            };
            arcs.runs.iter().any(|run| {
                run.at == at
                    && &run.template == arc
                    && (stages.is_empty() || stages.contains(&run.stage))
                    && here.as_ref().is_none_or(|role| arc_here(cx, run, role))
                    && (marks.is_empty() || marks.iter().any(|m| run.has_mark(m)))
            })
        }
        C::ArcMark { mark, is } => cx.arc.is_some_and(|r| r.has_mark(mark) == *is),
        C::ArcScene {
            beat,
            outcomes,
            min_pm,
            max_pm,
        } => cx.arc.is_some_and(|r| {
            r.played
                .iter()
                .rev()
                .find(|p| beat.as_ref().is_none_or(|b| p.beat.key() == *b))
                .is_some_and(|p| {
                    let pm = (p.result * 1000.0).round() as i32;
                    (outcomes.is_empty() || outcomes.contains(&p.outcome))
                        && min_pm.is_none_or(|m| pm >= m)
                        && max_pm.is_none_or(|m| pm <= m)
                })
        }),
        C::ArcHeat { min, max } => cx
            .arc
            .is_some_and(|r| in_range(f64::from(r.heat), *min, *max)),
        C::ArcDays { min, max } => cx
            .arc
            .is_some_and(|r| in_range(f64::from(r.days_in_stage(today)), *min, *max)),
        C::Displaced { slot, min, max } => {
            let Some(area) = cx.arc.and_then(|r| r.area(slot)) else {
                return false;
            };
            let (away, all) = crate::arcs::cast::away(v.r, area);
            let share = if all > 0 {
                away as f64 / all as f64
            } else {
                0.0
            };
            if !in_range(share, *min, *max) {
                return false;
            }
            args.insert("away".into(), away.to_string());
            true
        }
        C::Recovered { slot, min, max } => {
            let Some((run, area)) = cx.arc.and_then(|r| Some((r, r.area(slot)?))) else {
                return false;
            };
            // Against the damage as the run was raised.
            let base = run.base(&format!("{slot}.damage")).unwrap_or(0);
            let now = crate::arcs::cast::damage(v.r, area, None);
            let share = if base == 0 {
                1.0
            } else {
                (1.0 - now as f64 / base as f64).clamp(0.0, 1.0)
            };
            if !in_range(share, *min, *max) {
                return false;
            }
            let homes = run.base(&format!("{slot}.homes")).unwrap_or(0);
            args.insert("homes".into(), homes.to_string());
            args.insert(
                "repaired".into(),
                ((homes as f64 * share).round() as u64).to_string(),
            );
            true
        }
        C::ArcLastTurn { stage, is } => cx
            .arc
            .is_some_and(|r| (r.before.as_deref() == Some(stage.as_str())) == *is),
        // --- The budget and the body that votes it (tier-generic) --------------------
        C::BudgetYear { min, max } => {
            let Some(at) = cx.at else { return false };
            let left = today.days_until(crate::finance::budget_year_turns(at, today));
            in_range(f64::from(left), *min, *max)
        }
        C::BudgetBalance { min, max } => {
            let Some(t) = cx
                .at
                .and_then(|at| crate::finance::treasury(v.r.finance(), at))
            else {
                return false;
            };
            let revenue = t.last_year.revenue.units() as f64;
            let share = if t.last_year.year == 0 || revenue <= 0.0 {
                0.0
            } else {
                t.last_year.balance.units() as f64 / revenue
            };
            if !in_range(share, *min, *max) {
                return false;
            }
            let books = if share < -0.01 {
                "short"
            } else if share > 0.01 {
                "over"
            } else {
                "level"
            };
            args.insert("books".into(), books.into());
            args.insert(
                "gap".into(),
                ((share.abs() * 100.0).round() as u64).to_string(),
            );
            true
        }
        C::Housing {
            slot,
            tightest,
            min_vacancy,
            max_vacancy,
            min_arrivals,
            max_arrivals,
            min_outrun,
        } => housing_holds(
            cx,
            slot.as_deref(),
            *tightest,
            [*min_vacancy, *max_vacancy],
            [*min_arrivals, *max_arrivals],
            *min_outrun,
            args,
        ),
        C::Fiscal { from, to, min, max } => {
            let Some(at) = cx.at else { return false };
            let fin = v.r.finance();
            let Some(t) = crate::finance::treasury(fin, at) else {
                return false;
            };
            let step = t.strain.step;
            let stress = t.stress();
            if from.is_some_and(|x| step < x)
                || to.is_some_and(|x| step > x)
                || !in_range(stress, *min, *max)
            {
                return false;
            }
            let pct = |x: f64| ((x * 100.0).pmax(0.0).round() as u64).to_string();
            let spread = crate::finance::extra_spread(&content.economy.borrowing, t);
            args.insert("step".into(), step.key().into());
            args.insert("debt".into(), pct(stress));
            args.insert("spread".into(), pct(spread * 100.0));
            args.insert("rate".into(), pct(t.strain.rate_rise));
            args.insert("cut".into(), pct(t.strain.cut));
            args.insert("laws".into(), t.strain.culprits.len().to_string());
            true
        }
        C::Case {
            found,
            inquiry,
            finding,
            min,
            max,
        } => {
            let Some(at) = cx.at else { return false };
            let Some(c) = crate::finance::audit::case_at(v.r.finance(), content, at, today) else {
                return false;
            };
            let got = c.finding.unwrap_or(mandate_content::CaseFinding::Pending);
            if found.is_some_and(|x| x != c.found.is_some())
                || inquiry.is_some_and(|x| x != c.inquiry.is_some())
                || finding.is_some_and(|x| x != got)
                || !in_range(c.share, *min, *max)
            {
                return false;
            }
            let yes = |b: bool| if b { "yes" } else { "no" }.to_string();
            args.insert(
                "missing".into(),
                ((c.amount.units() as f64 / 1000.0).round().pmax(1.0) as u64).to_string(),
            );
            args.insert(
                "missing_share".into(),
                ((c.share * 100.0).round().pmax(1.0) as u64).to_string(),
            );
            args.insert("found".into(), yes(c.found.is_some()));
            args.insert("inquiry".into(), yes(c.inquiry.is_some()));
            args.insert("finding".into(), got.key().into());
            true
        }
        C::HiddenFact {
            slot,
            kind,
            is,
            out,
        } => {
            let subject = cx
                .person(slot)
                .and_then(|c| pol.characters.get(c))
                .and_then(|c| c.politician);
            let media = v.r.media();
            let found = subject.is_some_and(|p| {
                v.r.narrative()
                    .hidden
                    .iter()
                    .filter(|h| h.subject == Some(p) && &h.kind == kind)
                    .any(|h| out.is_none_or(|o| o == media.is_out(h.id)))
            });
            if found != *is {
                return false;
            }
            if *is {
                args.insert(
                    "fact_key".into(),
                    format!("fact-{}", kind.replace('_', "-")),
                );
            }
            true
        }
        C::BodyMajority { power, share, is } => {
            let Some(at) = cx.at else { return false };
            let holders = crate::arcs::cast::power_holders(v, at, *power);
            let mut parties: Vec<(crate::politics::PartyId, usize)> = Vec::new();
            for p in holders.iter().filter_map(|id| pol.get(*id)) {
                let Some(party) = p.party else { continue };
                match parties.iter_mut().find(|x| x.0 == party) {
                    Some(x) => x.1 += 1,
                    None => parties.push((party, 1)),
                }
            }
            let n = holders.len();
            let held = parties.iter().any(|x| match share {
                Some(s) => n > 0 && x.1 as f64 >= *s * n as f64,
                None => x.1 * 2 > n,
            });
            held == *is
        }
        C::BodySupport {
            power,
            opinion,
            min,
            max,
        } => {
            let (Some(at), Some(pl)) = (cx.at, v.player()) else {
                return false;
            };
            let Some(me) = cx.me() else { return false };
            let mine = pol.get(pl.politician).and_then(|p| p.party);
            let line = opinion.unwrap_or(10.0);
            let others: Vec<&crate::politics::Politician> =
                crate::arcs::cast::power_holders(v, at, *power)
                    .into_iter()
                    .filter(|id| *id != pl.politician)
                    .filter_map(|id| pol.get(id))
                    .collect();
            let backers = others
                .iter()
                .filter(|p| {
                    (mine.is_some() && p.party == mine)
                        || f64::from(characters::opinion(pol, p.character, me)) >= line
                        || characters::favours_owed(pol, p.character, me) > 0
                })
                .count();
            let share = if others.is_empty() {
                0.0
            } else {
                backers as f64 / others.len() as f64
            };
            if !in_range(share, *min, *max) {
                return false;
            }
            args.insert("backers".into(), backers.to_string());
            args.insert("members".into(), others.len().to_string());
            true
        }
        C::LastRace { won } => {
            let Some(pl) = v.player() else { return false };
            let me = pl.politician;
            // Still standing in a race: the last one is not decided.
            if characters::is_candidate(pol, me) {
                return false;
            }
            pol.elections
                .results
                .iter()
                .filter(|r| r.candidates.iter().any(|c| c.politician == me))
                .max_by_key(|r| r.date)
                .is_some_and(|r| (r.winner == me) == *won)
        }
        C::Opponent {
            slot,
            race,
            won,
            within_days,
            holds,
            is,
        } => {
            let (Some(p), Some(pl)) = (cx.person(slot), v.player()) else {
                return false;
            };
            let me = pl.politician;
            let Some(them) = pol.characters.get(p).and_then(|c| c.politician) else {
                return !*is;
            };
            // The post fought for, when they fight (or fought) the player
            // for it.
            let seat = match race {
                OpponentRace::Now => characters::stands_against(pol, me, them),
                OpponentRace::Last => pol
                    .elections
                    .results
                    .iter()
                    .filter(|r| r.candidates.iter().any(|c| c.politician == me))
                    .max_by_key(|r| r.date)
                    .filter(|r| {
                        !characters::is_candidate(pol, me)
                            && r.candidates.iter().any(|c| c.politician == them)
                            && won.is_none_or(|w| r.winner == if w { me } else { them })
                            && within_days.is_none_or(|d| r.date.days_until(today.max(r.date)) <= d)
                    })
                    .map(|r| r.seat),
            };
            let yes = them != me
                && seat.is_some_and(|s| {
                    holds.is_none_or(|h| {
                        pol.get(them).is_some_and(|x| x.role.post() == Some(s)) == h
                    })
                });
            yes == *is
        }
        C::Plant {
            slot,
            status,
            closes_within_days,
            strained,
        } => plant_holds(
            cx,
            slot.as_deref(),
            status,
            *closes_within_days,
            *strained,
            args,
        ),
        C::Union { slot, min, max } => union_holds(cx, slot.as_deref(), *min, *max, args),
        C::Heatwave {
            slot,
            phase,
            min_care,
            max_care,
        } => heat_holds(cx, slot.as_deref(), phase, [*min_care, *max_care], args),
        C::Investment { slot, min, max } => investment_holds(cx, slot.as_deref(), *min, *max, args),
        C::WorksOpened { slot } => works_opened_holds(cx, slot, args),
        C::Club {
            min_crowd,
            max_crowd,
            min_share,
            max_share,
            ground,
        } => club_holds(
            cx,
            [*min_crowd, *max_crowd],
            [*min_share, *max_share],
            *ground,
            args,
        ),
        C::SponsorsBill { slot } => {
            let Some(p) = cx.person(slot) else {
                return false;
            };
            v.r.policy().instances.iter().any(|b| {
                b.status == crate::policy::PolicyStatus::UnderConsideration
                    && b.sponsor
                        .and_then(|s| pol.get(s))
                        .is_some_and(|s| s.character == p)
                    && v.can_vote(b.id.0)
            })
        }
        C::NpcDid {
            slot,
            deed,
            target,
            with,
            within_days,
            at,
        } => {
            let Some(d) = npc_deed(
                cx,
                slot.as_deref(),
                *deed,
                *target,
                with.as_deref(),
                *within_days,
                *at,
            ) else {
                return false;
            };
            if let Some(n) = d.person.and_then(|p| name(cx, p)) {
                args.insert("deed_person".into(), n);
            }
            true
        }
        C::Proposal { family } => {
            let (Some(at), Some(f)) = (cx.at, v.r.content.family(family)) else {
                return false;
            };
            let families = match cx.st {
                Some(st) => &st.policy.families,
                None => &v.r.policy().families,
            };
            let Some(inst) = families.open_at(at).find(|i| &i.family == family) else {
                return false;
            };
            // Places, neighbourhoods, sectors, crises and hazards; never a
            // person (what residents say names no one the player has not met).
            // A place with no name of its own is named by a key, as the
            // proposal's view names it: a named plant's, else its kind's.
            for s in &f.slots {
                let kind = s.bind.kind();
                if kind == mandate_content::policy_family::SlotKind::Person {
                    continue;
                }
                let k = if kind.keyed_arg() {
                    format!("{}_key", s.id)
                } else {
                    s.id.clone()
                };
                match (inst.args.get(&k), inst.place(&s.id)) {
                    (Some(x), _) if !x.is_empty() => {
                        args.insert(format!("proposal_{k}"), x.clone());
                    }
                    (_, Some(place)) => {
                        let key = format!("proposal_{}_key", s.id);
                        let econ = v.r.economy();
                        match crate::economy::plants::at_place(econ, place) {
                            Some(plant) => {
                                for (x, val) in
                                    crate::economy::plants::text_args(econ, v.r.content, plant.id)
                                {
                                    let x = if x == "plant_key" {
                                        key.clone()
                                    } else {
                                        x.into()
                                    };
                                    args.entry(x).or_insert(val);
                                }
                            }
                            None => {
                                if let Some(p) = v.r.world.places.get(place.index()) {
                                    args.insert(key, crate::talk::context::place_talk_key(p.kind));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            true
        }
        C::Recount {
            stage,
            overturned,
            disputed,
        } => recount_holds(cx, stage, *overturned, *disputed, args),
        C::PartySecret {
            slot,
            within_days,
            out,
        } => {
            let Some(at) = cx.at else { return false };
            let subject = match slot {
                Some(s) => match cx
                    .person(s)
                    .and_then(|c| pol.characters.get(c))
                    .and_then(|c| c.politician)
                {
                    Some(p) => Some(p),
                    None => return false,
                },
                None => None,
            };
            let Some((_, h)) = party_secrets(v, at, subject, *within_days, *out)
                .into_iter()
                .next()
            else {
                return false;
            };
            args.insert(
                "fact_key".into(),
                format!("fact-{}", h.kind.replace('_', "-")),
            );
            true
        }
        C::GroupOpinion {
            slot,
            max,
            min_share,
            max_share,
            mark,
        } => {
            let Some(at) = cx.at else { return false };
            let Some(p) = cx
                .person(slot)
                .and_then(|c| pol.characters.get(c))
                .and_then(|c| c.politician)
                .and_then(|p| pol.get(p))
            else {
                return false;
            };
            let Some(party) = p.party else { return false };
            let player = v.player().map(|pl| pl.politician);
            let line = max.unwrap_or(-10.0);
            let mut group: Vec<crate::politics::PoliticianId> = Vec::new();
            for id in crate::politics::officials_at(pol, at) {
                if id != p.id
                    && !group.contains(&id)
                    && pol.get(id).is_some_and(|x| x.party == Some(party))
                {
                    group.push(id);
                }
            }
            let n = group.len();
            if n == 0 {
                return false;
            }
            let voted = mark
                .as_deref()
                .is_some_and(|m| cx.arc.is_some_and(|r| r.has_mark(m)));
            let against = group
                .iter()
                .filter(|id| {
                    if Some(**id) == player {
                        return voted;
                    }
                    pol.get(**id).is_some_and(|x| {
                        f64::from(characters::opinion(pol, x.character, p.character)) <= line
                    })
                })
                .count();
            let share = against as f64 / n as f64;
            if !in_range(share, *min_share, *max_share) {
                return false;
            }
            args.insert("against".into(), against.to_string());
            args.insert("group_n".into(), n.to_string());
            args.insert("needed".into(), (n / 2 + 1).to_string());
            true
        }
        C::HoldsPost { slot, is } => {
            let Some(p) = cx
                .person(slot)
                .and_then(|c| pol.characters.get(c))
                .and_then(|c| c.politician)
                .and_then(|p| pol.get(p))
            else {
                return false;
            };
            p.in_office() == *is
        }
        C::Charges { slot, is } => {
            use crate::justice::Stage;
            let Some(p) = cx
                .person(slot)
                .and_then(|c| pol.characters.get(c))
                .and_then(|c| c.politician)
            else {
                return false;
            };
            let charged = v.r.justice().cases.iter().any(|c| {
                c.subject == p
                    && matches!(
                        c.stage,
                        Stage::Charged | Stage::Adjourned | Stage::Convicted
                    )
            });
            charged == *is
        }
        // --- Composition -------------------------------------------------------------
        C::Any { of } => {
            for x in of {
                let mut a = Args::new();
                if holds(cx, x, &mut a) {
                    args.extend(a);
                    return true;
                }
            }
            false
        }
    }
}

/// The hidden facts about holders of posts at a jurisdiction of the
/// player's party, never the player (with `subject`, about them alone,
/// wherever they sit now): `out: false`, still hidden and fated to be found
/// by the end of a window closing within `within` days; `out: true`, out;
/// either when omitted. Those soonest to come out first, then the latest
/// out.
pub fn party_secrets<'a>(
    v: &View<'a>,
    at: Jurisdiction,
    subject: Option<crate::politics::PoliticianId>,
    within: Option<u32>,
    out: Option<bool>,
) -> Vec<(
    crate::politics::PoliticianId,
    &'a crate::narrative::HiddenFact,
)> {
    type Found<'a> = (
        bool,
        i64,
        u32,
        crate::politics::PoliticianId,
        &'a crate::narrative::HiddenFact,
    );
    let pol = v.pol;
    let today = v.date();
    let media = v.r.media();
    let player = v.player().map(|p| p.politician);
    let mine = player.and_then(|p| pol.get(p)).and_then(|p| p.party);
    let mut found: Vec<Found<'a>> = Vec::new();
    for h in &v.r.narrative().hidden {
        let Some(p) = h.subject else { continue };
        if Some(p) == player {
            continue;
        }
        match subject {
            Some(s) if s != p => continue,
            Some(_) => {}
            None => {
                let ok = mine.is_some()
                    && pol.get(p).is_some_and(|x| {
                        x.party == mine
                            && crate::politics::posts_of(pol, p)
                                .iter()
                                .any(|post| post.at() == at)
                    });
                if !ok {
                    continue;
                }
            }
        }
        let is_out = media.is_out(h.id);
        let fated = !is_out
            && h.fate.as_ref().is_some_and(|f| f.discovered)
            && h.window[1] >= today
            && within.is_none_or(|d| h.window[1] <= today.add_days(d));
        let fits = match out {
            Some(true) => is_out,
            Some(false) => fated,
            None => is_out || fated,
        };
        if !fits {
            continue;
        }
        let when = if is_out {
            -i64::from(h.date.0)
        } else {
            i64::from(h.window[1].0)
        };
        found.push((is_out, when, h.id, p, h));
    }
    found.stable_sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    found.into_iter().map(|x| (x.3, x.4)).collect()
}

/// `recount`: the race a recount at the jurisdiction reads, and where it
/// stands.
fn recount_holds(
    cx: &Ctx<'_>,
    stage: &[mandate_content::RecountStage],
    overturned: Option<bool>,
    disputed: Option<bool>,
    args: &mut Args,
) -> bool {
    use crate::politics::recount::{self, Stage};
    use mandate_content::RecountStage as S;
    let v = cx.v;
    let pol = v.pol;
    let world = v.r.world;
    let Some(at) = cx.at else { return false };
    let Some(c) = v.content().constitutions.get(&v.r.meta.constitution) else {
        return false;
    };
    let today = v.date();
    let player = v.player().map(|p| p.politician);
    let wants = |s: S| stage.is_empty() || stage.contains(&s);
    // A race still open to a recount, else the latest asked for.
    let (res, x, now) = match recount::declared(pol, c, at, today, player) {
        Some(res) if wants(S::Declared) => (res, None, S::Declared),
        _ => {
            let Some((x, res)) = recount::latest(pol, at) else {
                return false;
            };
            let now = match x.stage() {
                Stage::Asked => S::Asked,
                Stage::Counted => S::Counted,
                Stage::Dismissed => S::Dismissed,
                Stage::Ordered => S::Ordered,
                Stage::Rerun => S::Rerun,
            };
            (res, Some(x), now)
        }
    };
    if !wants(now) {
        return false;
    }
    let declared = x.map_or(res.winner, |x| x.declared);
    let turned = res.winner != declared;
    let disputes = x.is_some_and(|x| x.disputed(res));
    if overturned.is_some_and(|o| o != turned) || disputed.is_some_and(|d| d != disputes) {
        return false;
    }
    let Some((_, w, ru)) = recount::margin(res) else {
        return false;
    };
    // As the count declared them (a recount restates the result).
    let (dv, rv) = match x {
        Some(x) => x.as_declared,
        None => (res.candidates[w].votes, res.candidates[ru].votes),
    };
    let area = match res
        .seat
        .constituency()
        .and_then(|k| world.constituencies.get(k.index()))
    {
        Some(k) => k
            .neighborhoods
            .first()
            .and_then(|h| world.neighborhoods.get(h.index()))
            .map(|n| n.name.clone())
            .unwrap_or_default(),
        None => crate::arcs::cast::jurisdiction_name(world, at),
    };
    args.insert("seat_area".into(), area);
    if let Some(d) = res.seat.def(c) {
        args.insert(
            "post_key".into(),
            mandate_content::conversation::post_talk_key(d),
        );
    }
    if dv + rv > 0 {
        args.insert("declared_votes".into(), dv.to_string());
        args.insert("runner_votes".into(), rv.to_string());
        args.insert("margin".into(), dv.abs_diff(rv).to_string());
    }
    let day = |args: &mut Args, prefix: &str, d: mandate_core::SimDate| {
        let k = d.calendar();
        args.insert(format!("{prefix}_day"), k.day.to_string());
        args.insert(format!("{prefix}_month_key"), format!("month-{}", k.month));
    };
    if let Some(x) = x {
        day(args, "count", x.count_on);
        if let Some(m) = x.recounted_margin(res).filter(|_| !x.counted.is_empty()) {
            args.insert("recount_margin".into(), m.to_string());
            args.insert("doubtful".into(), x.doubtful.to_string());
        }
        if let Some(d) = x.rerun_on {
            day(args, "rerun", d);
        }
    }
    args.insert(
        "overturned".into(),
        if turned { "yes" } else { "no" }.into(),
    );
    true
}

/// Whether what is said or done here is where a role of an arc run is: its
/// place, or anywhere in its area.
fn arc_here(cx: &Ctx<'_>, run: &crate::arcs::ArcRun, role: &str) -> bool {
    use crate::arcs::ArcActor;
    match (run.actor(role), cx.here) {
        (Some(ArcActor::Place { id }), Some(Location::Place { place })) => id == place,
        (Some(ArcActor::Area { area }), Some(_)) => cx
            .here_hood()
            .is_some_and(|h| area.hoods(cx.v.r.world).contains(&h.index())),
        _ => false,
    }
}

/// A person's name.
/// The latest deed of the NPC deeds log (E4; `politics::deeds`) that an
/// `npc_did` condition names, within `within` days: done by the person in
/// `slot` (any NPC when none), never by the player; with the person in
/// `with`; aimed at `target`; at the jurisdiction the conditions are about
/// (`same`) or anywhere the log keeps. A slot nobody is cast to matches
/// nothing. Reads the log as it is, never what the player knows.
pub fn npc_deed<'a>(
    cx: &Ctx<'a>,
    slot: Option<&str>,
    deed: mandate_content::condition::NpcDeedKind,
    target: mandate_content::condition::DeedTarget,
    with: Option<&str>,
    within: u32,
    at: mandate_content::condition::DeedAt,
) -> Option<&'a crate::politics::deeds::NpcDeed> {
    use mandate_content::condition::{ALLY_OPINION, DeedAt, DeedTarget};
    let v = cx.v;
    let pol = v.pol;
    let today = v.date();
    let by = match slot {
        Some(s) => Some(cx.person(s)?),
        None => None,
    };
    let with = match with {
        Some(s) => Some(cx.person(s)?),
        None => None,
    };
    let me = cx.me();
    let here = cx.at;
    let mine = |policy: u32| {
        let sponsor =
            v.r.policy()
                .instances
                .get(policy as usize)
                .and_then(|b| b.sponsor);
        v.player().is_some_and(|pl| sponsor == Some(pl.politician))
    };
    pol.npc_deeds
        .iter()
        .rev()
        .skip_while(|d| d.on > today)
        .take_while(|d| d.on.days_until(today) <= within)
        .find(|d| {
            d.deed == deed
                && Some(d.by) != me
                && by.is_none_or(|b| d.by == b)
                && with.is_none_or(|w| d.person == Some(w))
                && match at {
                    DeedAt::Same => here == Some(d.at),
                    DeedAt::Any => true,
                }
                && match target {
                    DeedTarget::Any => true,
                    DeedTarget::Player => me.is_some() && (d.person == me || d.against == me),
                    DeedTarget::PlayerBill => d.policy.is_some_and(mine),
                    DeedTarget::PlayerAlly => d.person.is_some_and(|p| {
                        Some(p) != me
                            && p != d.by
                            && me.is_some_and(|m| {
                                f64::from(characters::opinion(pol, p, m)) >= ALLY_OPINION
                            })
                    }),
                }
        })
}

fn name(cx: &Ctx<'_>, c: CharacterId) -> Option<String> {
    characters::profile(cx.v.pol, cx.v.r.world, c).map(|p| p.full_name())
}

fn player_name(cx: &Ctx<'_>) -> Option<String> {
    let pl = cx.v.player()?;
    cx.v.pol.get(pl.politician).map(|p| p.full_name())
}

/// A waterfront neighbourhood here.
fn waterfront(cx: &Ctx<'_>) -> bool {
    cx.here_hood()
        .and_then(|h| cx.v.r.world.neighborhoods.get(h.index()))
        .is_some_and(|n| n.kind == NeighborhoodKind::Waterfront)
}

/// The player's mean awareness and approval among the residents here.
pub fn standing(cx: &Ctx<'_>) -> Option<(f64, f64)> {
    cx.v.player()?;
    let h = cx.here_hood()?;
    let cs = &cx.v.r.population().hoods.get(h.index())?.cohorts;
    let n: f64 = cs.iter().map(|c| c.count as f64).sum();
    if n <= 0.0 {
        return None;
    }
    let aw = cs
        .iter()
        .map(|c| c.player_awareness as f64 * c.count as f64)
        .sum::<f64>()
        / n;
    let ap = cs
        .iter()
        .map(|c| c.player_approval as f64 * c.count as f64)
        .sum::<f64>()
        / n;
    Some((aw, ap))
}

/// A person's role word: their post's (DEC-098), else their occupation.
pub fn role_key(cx: &Ctx<'_>, id: CharacterId) -> Option<String> {
    let pol = cx.v.pol;
    let c = pol.characters.get(id)?;
    if let Some(p) = c.politician.and_then(|p| pol.get(p)) {
        let constitution =
            cx.v.content()
                .constitutions
                .get(&cx.v.r.meta.constitution)?;
        return crate::politics::role_word(constitution, p).map(str::to_string);
    }
    c.named.as_deref().map(|n| n.occupation.clone())
}

/// The worries a `concern` condition ranks, strongest first, as registry
/// indices (those that worry at all): the town's or a neighbourhood's, felt
/// or measured, as `concerns::ranked` gives them.
pub fn ranked_worries(cx: &Ctx<'_>, of: ConcernOf, by: Worry) -> Vec<usize> {
    use crate::concerns::Scope;
    let v = cx.v;
    let scope = match cx.worry_hood(of) {
        Some(h) => Scope::Neighbourhood(h),
        None if of == ConcernOf::Town => match cx.town_id() {
            Some(m) => Scope::town(m),
            None => return Vec::new(),
        },
        None => return Vec::new(),
    };
    let ranking = crate::concerns::ranked(v.r.population(), v.content(), v.r.world, scope, by);
    crate::concerns::top(&ranking, usize::MAX)
        .map(|(i, _)| i)
        .collect()
}

/// `$concern_key` and `$concern_talk_key` (the noun phrase of talk, or the
/// name without one) for the concern at registry index `i`.
pub fn concern_args(content: &mandate_content::ContentBundle, i: usize, args: &mut Args) {
    if let Some(c) = content.concerns.get(i) {
        args.insert("concern_key".into(), c.name_key.clone());
        let talk = c.talk_key.as_ref().unwrap_or(&c.name_key);
        args.insert("concern_talk_key".into(), talk.clone());
    }
}

fn concern(cx: &Ctx<'_>, c: &Condition, args: &mut Args) -> bool {
    let Some(i) = worry_held(cx, c) else {
        return false;
    };
    concern_args(cx.v.content(), i, args);
    true
}

/// The concern (its index in `content.concerns`) that makes a `concern`
/// condition hold now, if it does: what a matter raised by a standing
/// worry names as its root on the spine.
pub(crate) fn worry_held(cx: &Ctx<'_>, c: &Condition) -> Option<usize> {
    let w = c.worry()?;
    let content = cx.v.content();
    let find = |ranked: Vec<usize>| {
        ranked.into_iter().take(w.top as usize).find(|i| {
            content
                .concerns
                .get(*i)
                .is_some_and(|x| w.concerns.contains(&&x.id))
        })
    };
    if w.of != ConcernOf::AnyArea {
        return find(ranked_worries(cx, w.of, w.by));
    }
    // Any neighbourhood of the jurisdiction: the first (world order) where
    // it holds.
    let v = cx.v;
    cx.at?.hoods(v.r.world).into_iter().find_map(|h| {
        let scope = crate::concerns::Scope::Neighbourhood(NeighborhoodId(h as u32));
        let ranking = crate::concerns::ranked(v.r.population(), content, v.r.world, scope, w.by);
        find(
            crate::concerns::top(&ranking, usize::MAX)
                .map(|(i, _)| i)
                .collect(),
        )
    })
}

fn remembers(cx: &Ctx<'_>, slot: &str, kinds: &[String], args: &mut Args) -> bool {
    let (Some(p), Some(me)) = (cx.person(slot), cx.me()) else {
        return false;
    };
    let v = cx.v;
    let Some(m) = characters::salient_memories(v.pol, p, Some(me), v.date(), usize::MAX)
        .into_iter()
        .find(|m| kinds.iter().any(|k| k == m.kind.key()))
    else {
        return false;
    };
    // What it was about, and what kind of thing that is (`$subject_kind`:
    // `bill`, a policy's name; `decision`, a decision's title, a noun
    // phrase; `none`), so a line can say it naturally or leave it out. A
    // decision is read from the whole state only (the narrative is not
    // readable while it is written).
    let content = v.content();
    let subject = match m.subject {
        Some(characters::Subject::Policy { id }) => cx
            .st
            .and_then(|st| {
                st.policy
                    .instances
                    .get(id as usize)
                    .and_then(|i| crate::policy::resolve(content, &st.policy, i))
            })
            .map(|t| (t.name_key.clone(), "bill")),
        Some(characters::Subject::Decision { id }) => cx
            .st
            .and_then(|st| st.narrative.decision(crate::narrative::DecisionId(id)))
            .and_then(|d| content.dilemma(&d.template))
            .map(|t| (t.title_key.clone(), "decision")),
        _ => None,
    };
    let (subject, kind) = subject.unwrap_or_else(|| (SUBJECT_FALLBACK.into(), "none"));
    // How many such memories they hold of the player (`$count`: "the third
    // time you've come asking").
    let count = v.pol.characters.get(p).map_or(0, |c| {
        c.memories
            .iter()
            .filter(|x| x.actor == me && kinds.iter().any(|k| k == x.kind.key()))
            .count()
    });
    args.insert("count".into(), count.to_string());
    args.insert("memory_key".into(), m.kind.fluent_key());
    args.insert("subject_key".into(), subject);
    args.insert("subject_kind".into(), kind.into());
    args.insert("year".into(), m.date.calendar().year.to_string());
    true
}

/// The player's deeds, oldest first: the deed log, then today's deeds the
/// asks system has not copied into it yet (still only in the event log).
pub fn player_deeds(st: &State) -> Vec<(mandate_core::SimDate, &crate::asks::Deed)> {
    let a = &st.asks;
    let mut fresh: Vec<(mandate_core::SimDate, &crate::asks::Deed)> = st
        .events
        .iter()
        .rev()
        .take_while(|e| e.id.0 > a.last_event)
        .filter_map(|e| match &e.kind {
            crate::events::EventKind::PlayerDeed { deed } => Some((e.date, deed)),
            _ => None,
        })
        .collect();
    fresh.reverse();
    a.deeds
        .iter()
        .map(|d| (d.on, &d.deed))
        .chain(fresh)
        .collect()
}

/// Whether a bill reaches a neighbourhood: its area holds it, or it has no
/// area and the neighbourhood is in its town.
fn bill_reaches(st: &State, policy: u32, hood: NeighborhoodId) -> bool {
    let Some(b) = st.policy.instances.get(policy as usize) else {
        return false;
    };
    match b.area() {
        Some(area) => area.contains(&hood),
        None => st
            .world
            .neighborhoods
            .get(hood.index())
            .is_some_and(|h| b.at().municipality() == Some(h.municipality)),
    }
}

/// The deed's policy, if it is about a bill.
fn deed_bill(d: &crate::asks::Deed) -> Option<u32> {
    use crate::asks::{Deed, StatementAbout};
    match d {
        Deed::Vote { policy, .. }
        | Deed::Introduce { policy }
        | Deed::Statement {
            about: StatementAbout::Bill { policy },
        } => Some(*policy),
        _ => None,
    }
}

/// The kind a deed is, as content names it (`None`: one talk never names).
fn deed_kind(d: &crate::asks::Deed) -> Option<mandate_content::condition::DeedKind> {
    use crate::asks::Deed;
    use mandate_content::condition::DeedKind as K;
    Some(match d {
        Deed::Vote { .. } => K::Vote,
        Deed::Statement { .. } => K::Statement,
        Deed::TownHall { .. } => K::TownHall,
        Deed::Canvass { .. } => K::Canvass,
        Deed::Arrive { .. } => K::Arrive,
        Deed::Talk { .. } => K::Talk,
        Deed::Introduce { .. } => K::Introduce,
        Deed::Casework { .. } => K::Casework,
        // A file slipped to a reporter, a dig, a tip: nobody's to remark on.
        Deed::Leak { .. } | Deed::Investigate { .. } | Deed::TipPress { .. } => return None,
    })
}

/// `player_did` (ENGAGEMENT §4.8): the player did this within the window,
/// in the scope; `$deed_key`, `$days`, `$count` (and a vote's `$law_key`
/// and `$vote`, a bill's `$law_key`) from the latest.
fn player_did(
    cx: &Ctx<'_>,
    kind: mandate_content::condition::DeedKind,
    within: u32,
    scope: mandate_content::condition::DeedScope,
    args: &mut Args,
) -> bool {
    use crate::asks::Deed;
    use mandate_content::condition::DeedScope as S;
    let Some(st) = cx.st else {
        return false;
    };
    if st.player.is_none() {
        return false;
    }
    let today = st.calendar.date;
    let from = mandate_core::SimDate(today.0.saturating_sub(within));
    let place_hood =
        |p: crate::world::PlaceId| st.world.places.get(p.index()).map(|x| x.neighborhood);
    let home_of = |c: CharacterId| {
        characters::profile(&st.politics, &st.world, c).map(|p| NeighborhoodId(p.home))
    };
    let asker_of = |id: crate::asks::AskId| {
        st.asks
            .get(id)
            .or_else(|| st.asks.past(id))
            .and_then(|a| match a.asker {
                crate::asks::Asker::Person { id } => Some(id),
                _ => a.asker_person(),
            })
    };
    // What the scope is: a person, or a neighbourhood (and a place).
    let (speaker, hood, place) = match scope {
        S::Speaker => {
            let Some(t) = cx.talk else {
                return false;
            };
            (Some(t.speaker), None, None)
        }
        S::SpeakerHome => {
            let Some(h) = cx.talk.and_then(|t| t.hood(HoodOf::SpeakerHome)) else {
                return false;
            };
            (None, Some(h), None)
        }
        S::Here => {
            let place = match cx.here {
                Some(Location::Place { place }) => Some(place),
                _ => None,
            };
            let Some(h) = cx.here_hood() else {
                return false;
            };
            (None, Some(h), place)
        }
    };
    let in_scope = |d: &Deed| -> bool {
        if let Some(sp) = speaker {
            let theirs = st.politics.characters.get(sp).and_then(|c| c.politician);
            return match d {
                Deed::Talk { person, .. } => *person == sp,
                Deed::Casework { ask } => asker_of(*ask) == Some(sp),
                Deed::Arrive { place } => cx
                    .talk
                    .and_then(|t| t.workplace(sp))
                    .is_some_and(|w| w.id == *place),
                _ => deed_bill(d).is_some_and(|b| {
                    theirs.is_some()
                        && st
                            .policy
                            .instances
                            .get(b as usize)
                            .is_some_and(|i| i.sponsor == theirs)
                }),
            };
        }
        let Some(h) = hood else {
            return false;
        };
        match d {
            Deed::TownHall { hood } | Deed::Canvass { hood } => *hood == h,
            Deed::Arrive { place: p } => match place {
                Some(here) => *p == here,
                None => place_hood(*p) == Some(h),
            },
            Deed::Casework { ask } => {
                place.is_none() && asker_of(*ask).and_then(home_of) == Some(h)
            }
            Deed::Talk { .. } | Deed::Leak { .. } => false,
            _ => deed_bill(d).is_some_and(|b| bill_reaches(st, b, h)),
        }
    };
    let mut count = 0u32;
    let mut latest: Option<(mandate_core::SimDate, &Deed)> = None;
    for (on, d) in player_deeds(st) {
        if on < from || on > today || deed_kind(d) != Some(kind) || !in_scope(d) {
            continue;
        }
        count += 1;
        latest = Some((on, d));
    }
    let Some((on, d)) = latest else {
        return false;
    };
    args.insert("deed_key".into(), kind.talk_key());
    args.insert("days".into(), on.days_until(today).to_string());
    args.insert("count".into(), count.to_string());
    if let Some(b) = deed_bill(d)
        && matches!(d, Deed::Vote { .. } | Deed::Introduce { .. })
    {
        let law = crate::policy::law_args(cx.v.content(), &st.policy, b);
        args.extend(law.unwrap_or_else(|| vec![("law_key".into(), SUBJECT_FALLBACK.into())]));
    }
    if let Deed::Vote { vote, .. } = d {
        let v = match vote {
            crate::politics::Vote::Yes => "yes",
            crate::politics::Vote::No => "no",
            crate::politics::Vote::Abstain => "abstain",
        };
        args.insert("vote".into(), v.into());
    }
    true
}

/// `ask_outcome` (ENGAGEMENT §4.8): the latest ask from the person in the
/// slot that reached this status within the window; `$ask_key` (with
/// `$ask_template`, its selector), `$days`.
fn ask_outcome(
    cx: &Ctx<'_>,
    slot: &str,
    status: mandate_content::condition::AskOutcomeKind,
    within: u32,
    args: &mut Args,
) -> bool {
    use crate::asks::{AskStatus, Asker};
    use mandate_content::condition::AskOutcomeKind as K;
    let (Some(st), Some(p)) = (cx.st, cx.person(slot)) else {
        return false;
    };
    if Some(p) == cx.me() {
        return false;
    }
    let today = st.calendar.date;
    let from = mandate_core::SimDate(today.0.saturating_sub(within));
    let content = cx.v.content();
    for a in st.asks.asks.iter().rev() {
        if a.asker != (Asker::Person { id: p }) || content.ask(&a.template).is_none() {
            continue;
        }
        let on = match (status, &a.status) {
            (K::Accepted, AskStatus::Accepted { on })
            | (K::Kept, AskStatus::Kept { on })
            | (K::Broken, AskStatus::Broken { on }) => *on,
            _ => continue,
        };
        if on < from || on > today {
            continue;
        }
        args.insert(
            "ask_key".into(),
            mandate_content::conversation::ASK_TALK_KEY.into(),
        );
        args.insert(
            "ask_template".into(),
            mandate_content::conversation::ask_talk_template(&a.template),
        );
        args.insert("days".into(), on.days_until(today).to_string());
        return true;
    }
    false
}

/// `sifted` (W3.4): the latest match of a told pattern (one of
/// `patterns`, any if empty) with the person in the slot among its tellers,
/// whose last event is within the window. `$sift_key`, `$sift_pattern`,
/// `$days` and the match's facts (people the player has not heard of are
/// not named).
fn sifted(
    cx: &Ctx<'_>,
    slot: &str,
    patterns: &[mandate_content::ContentKey],
    within: u32,
    args: &mut Args,
) -> bool {
    use crate::spine::sift::{self, Lens, Sifter};
    let (Some(st), Some(p)) = (cx.st, cx.person(slot)) else {
        return false;
    };
    if Some(p) == cx.me() {
        return false;
    }
    let content = cx.v.content();
    let told: Vec<usize> = content
        .sift_patterns
        .iter()
        .enumerate()
        .filter(|(_, x)| x.talk.is_some() && (patterns.is_empty() || patterns.contains(&x.id)))
        .map(|(i, _)| i)
        .collect();
    if told.is_empty() {
        return false;
    }
    let today = st.calendar.date;
    let from = mandate_core::SimDate(today.0.saturating_sub(within));
    // Matches complete within the window: their last event is after the
    // last event before it.
    let Some(first) = st.events.iter().find(|e| e.date >= from) else {
        return false;
    };
    let since = crate::events::EventId(first.id.0.saturating_sub(1));
    let sifter = Sifter::new(&st.events, content, Lens::of_state(st, content));
    let mut best: Option<sift::SiftMatch> = None;
    for i in told {
        let Some(tellers) = content.sift_patterns[i].talk.as_ref().map(|t| &t.tellers) else {
            continue;
        };
        for m in sifter.pattern(i, Some(since), sift::MAX_MATCHES) {
            let tells = m.roles_of(p).any(|r| tellers.iter().any(|t| t == r));
            if tells && best.as_ref().is_none_or(|b| m.last() > b.last()) {
                best = Some(m);
            }
        }
    }
    let Some(m) = best else { return false };
    let Some(def) = content.sift_patterns.get(m.pattern) else {
        return false;
    };
    let on = st.events.get(m.last()).map_or(today, |e| e.date);
    let heard = |c: CharacterId| {
        c == p
            || knowledge::level_of(st.player.as_ref(), &Subject::Person { person: c })
                >= knowledge::Level::Heard
    };
    args.extend(sift::facts(&m.bound, st, content, heard));
    args.insert("sift_key".into(), def.talk_key());
    args.insert("sift_pattern".into(), def.id.to_string());
    args.insert("days".into(), on.days_until(today).to_string());
    true
}

/// Evaluate with a context on the whole state, built here.
pub fn on_state<R>(
    st: &State,
    content: &mandate_content::ContentBundle,
    f: impl FnOnce(&View<'_>) -> R,
) -> R {
    let r = crate::scheduler::Reads::of_state(st, content);
    let v = View::new(&r, &st.politics);
    f(&v)
}

/// The kind of the latest strike that damaged homes in a town within
/// `days` (the environment's footprint: damage not yet repaired; a
/// heatwave or a drought damages none). Ties go to the lowest
/// neighbourhood id.
pub(crate) fn latest_strike(
    v: &View<'_>,
    m: u32,
    today: mandate_core::SimDate,
    days: u32,
) -> Option<crate::environment::HazardKind> {
    let env = v.r.environment();
    let mut best: Option<&crate::environment::HoodDamage> = None;
    for h in v.r.world.hoods_of(MunicipalityId(m)) {
        if let Some(d) = env.damage(NeighborhoodId(h as u32))
            && d.struck <= today
            && d.struck.days_until(today) < days
            && best.is_none_or(|b| d.struck > b.struck)
        {
            best = Some(d);
        }
    }
    best.map(|d| d.hazard)
}

/// A strike's kind as the text's `$hazard` reads it.
pub(crate) fn hazard_arg(k: crate::environment::HazardKind) -> &'static str {
    use crate::environment::HazardKind as H;
    match k {
        H::Flood => "flood",
        H::Drought => "drought",
        H::Wildfire => "wildfire",
        H::Storm => "storm",
        H::Earthquake => "earthquake",
        H::Subsidence => "subsidence",
        H::Heatwave => "heatwave",
    }
}
