//! The audition (DEC-101 §5; STAGED_ARCS §6): which openings are worth
//! offering. A pure function of the world as play begins, the content and
//! the parameters.
//!
//! 1. **Candidates** ([`scan`]). For every town where the constitution's
//!    first career act offers an entry post (a seat in the local
//!    legislature), every arc template whose `raise` holds there and whose
//!    cast can be bound ([`score::probe`]), or whose run is already live
//!    there. Each is a [`Candidate`]: the place, the template, the
//!    situation's facts (the `raise` conditions' arguments, read from the
//!    unforked state) and the opening it would be ([`score::Opening`]).
//!    The first [`Params::candidates`] (K) by the prior are kept: no two in
//!    one town, at most two of one template, the best of each kind
//!    (`ArcDef::kind`) first, then of each template. If fewer than
//!    [`Params::draft`] kinds are kept, the world is advanced
//!    [`SCAN_STEP_DAYS`] with nobody playing and scanned again, up to
//!    [`Params::scan_months`] times ([`Draft::months_ahead`] says how far:
//!    the game the player then starts is that world).
//!    A candidate is kept only if its frame, applied to the world as it
//!    stands, gives a beat on offer on turn 1 (the first-beat guarantee,
//!    `opening::first_beat`): its [`Auditioned::arrival`] is what the
//!    player would find, read before any fork is played.
//! 2. **Forks** ([`play`]). Each candidate is played on a copy of the
//!    state with its [`Frame`] applied first (the arc's frame,
//!    [`Framed`]: the player arrives in the town's seat and the run is
//!    raised on the first day, exactly as the real game will start), then
//!    under its own luck ([`luck`]: keyed on the world seed, the town and
//!    the template, through `standin::reluck`, so the fork draws from
//!    streams the real game never uses), for [`Params::horizon_weeks`].
//! 3. **Stand-ins** (`crate::standin`): passive, engaged, contrarian.
//! 4. **Two passes.** Passive for all K; engaged and contrarian for the
//!    best [`Params::second_pass`] by the first-pass product E × V × P
//!    times N, the best of each kind first; when more kinds qualify than
//!    the pass plays, which it plays is a keyed draw by that product
//!    ([`draw_kinds`]).
//! 5. **The score**: the four terms and variety of `score`, each 0 to 1,
//!    and their weighted sum by §6.5's weights ([`WEIGHTS`]). The floors
//!    (A ≥ 0.3, V ≥ 0.4, a beat on turn 1) are measured on every
//!    candidate; whether one under them is dropped is a parameter
//!    ([`Params::enforce_floors`], off: report-only until the tuning pass,
//!    `TUNING_QUEUE.md`).
//! 6. **The draft** ([`Draft::openings`]): the best three by score among
//!    the candidates that give a beat on turn 1 and escalate in their
//!    passive fork ([`escalates`]),
//!    no two of one kind while enough kinds qualify and never two of one
//!    template, one non-material (a standing arc) if any qualifies and
//!    none is among the three ([`choose`]).
//!
//! **Nothing leaks.** The forks are copies, dropped when scored; the real
//! state is only read (its hash is unchanged). What the player may see of
//! an opening ([`Candidate`]) is read from the unforked state before any
//! fork is played; the forks give only the order. The scores stay in the
//! [`Draft`] for the lab and the run log (§6.6).
//!
//! **Incremental.** [`Scan`] scans a slice at a time (a look at the world,
//! one frame tried, or the world advanced a month: one worker message
//! each under the presses, §6.8), [`Audition::begin`] all at once; each
//! [`Audition::step`] plays a slice of a fork ([`FORK_SLICE_DAYS`]);
//! [`Audition::finish`] ranks. [`audition`] does all of it. However it is
//! cut, the work is the same steps in the same order: the draft is the
//! same to the last score.
//!
//! Tier-generic (DEC-098): the entry post is the constitution's (the
//! legislature of the first career act's tier), and a seat is a `Post`.

use super::opening::{self, Arrival};
use super::score::{
    self, Agency, Escalation, Opening, Pacing, Trace, Vector, Visibility, Watch, evp,
};
use crate::condition::{Args, Ctx};
use crate::player::start::{Start, choose_seat};
use crate::politics::{PoliticianId, Post, members_of};
use crate::standin::{self, Career, Kind, Seat, Stepped};
use crate::state::State;
use crate::world::{Jurisdiction, MunicipalityId};
use crate::{Command, Engine};
use mandate_content::arcs::ArcDef;
use mandate_content::{ContentBundle, TierKey};
use mandate_core::StableSort;
use mandate_core::Stream;
use mandate_core::math::PortableFloat;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Keyed-draw tag of a candidate's fork luck (`Stream::Misc`).
pub const KEY_AUDITION: u64 = 0xA0D1_7104;

/// The forward scan's step: the world is advanced this many days with
/// nobody playing before it is scanned again.
pub const SCAN_STEP_DAYS: u32 = 30;

/// Units of the forward scan in one [`Scan::step`] (one worker message):
/// frames tried or months advanced, each a copy of the world and a day,
/// or a month (about 2 to 12 ms native, 2026-11-30), so a step stays near
/// 50 ms native on a medium world.
pub const SCAN_SLICE: u32 = 4;

/// §6.5's weights: agency, escalation, visibility, pacing, variety.
pub const WEIGHTS: Weights = Weights {
    agency: 0.30,
    escalation: 0.25,
    visibility: 0.20,
    pacing: 0.15,
    variety: 0.10,
};

/// The weights of the score's terms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weights {
    pub agency: f64,
    pub escalation: f64,
    pub visibility: f64,
    pub pacing: f64,
    pub variety: f64,
}

/// What the audition is asked to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    /// K: candidates kept for the forks.
    pub candidates: usize,
    /// Candidates played by the engaged and contrarian stand-ins.
    pub second_pass: usize,
    /// Openings offered.
    pub draft: usize,
    /// Weeks each fork is played.
    pub horizon_weeks: u32,
    /// Times the world may be advanced [`SCAN_STEP_DAYS`] when fewer than
    /// [`Params::draft`] candidates are kept.
    pub scan_months: u32,
    /// The device's last openings (§6.7), oldest first: variety is
    /// measured against the last three.
    pub recent: Vec<Opening>,
    /// Drop a candidate under a floor (A, V, the turn-1 beat). Off: the
    /// floors are reported, not applied (rule 11, `TUNING_QUEUE.md`).
    pub enforce_floors: bool,
}

/// A world's size class, as K is chosen by (§6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeClass {
    Small,
    Medium,
    Large,
}

impl SizeClass {
    pub fn of(state: &State) -> Self {
        match state.meta.params.size {
            crate::state::WorldSize::Small => SizeClass::Small,
            crate::state::WorldSize::Medium => SizeClass::Medium,
            crate::state::WorldSize::Large => SizeClass::Large,
        }
    }
}

impl Params {
    /// The design's K of 8, 5 or 3 by size; 39 weeks; up to 36 months of
    /// forward scan; floors reported. The second pass is the draft's size,
    /// three, where the design says five: measured on 2026-11-26 (16 small
    /// worlds, 4 medium, 2 large), the fourth and fifth never changed a
    /// draft and cost a sixth of the audition (`lab audition
    /// --second-pass 5` plays the design's).
    pub fn for_size(size: SizeClass) -> Self {
        Params {
            candidates: match size {
                SizeClass::Small => 8,
                SizeClass::Medium => 5,
                SizeClass::Large => 3,
            },
            second_pass: 3,
            draft: 3,
            horizon_weeks: score::HORIZON_WEEKS,
            scan_months: 36,
            recent: Vec::new(),
            enforce_floors: false,
        }
    }

    pub fn for_state(state: &State) -> Self {
        Params::for_size(SizeClass::of(state))
    }
}

/// The situation a candidate opens on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Situation {
    /// The template's run is live in the town already.
    Live { run: u32, stage: String },
    /// Its `raise` holds there and a cast can be bound: it opens as soon
    /// as the town is followed (in the fork, the first day).
    Holds,
}

/// One opening that could be offered, as far as the unforked world shows
/// it: day-0 facts only.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub at: Jurisdiction,
    pub town: MunicipalityId,
    pub template: String,
    /// What the story is about (`ArcDef::kind`): a draft holds one opening
    /// of a kind while enough kinds qualify.
    pub kind: String,
    /// The template's index in the content (its order, and its key in
    /// [`luck`]).
    pub index: usize,
    pub title_key: String,
    pub situation: Situation,
    /// The `raise` conditions' arguments in the town (facts for a pitch).
    pub args: Args,
    /// The seat the player would hold there: the entry post's (none if no
    /// seat could be found).
    pub post: Option<Post>,
    pub opening: Opening,
    /// A matter of the world's, not a standing arc of the calendar's.
    pub material: bool,
    /// Its frame says it is drafted only when nothing else qualifies
    /// (`frame.last_resort`).
    pub last_resort: bool,
    /// §6.5's N against [`Params::recent`], read with the scan (two
    /// templates of one kind count as one template).
    pub variety: f64,
    /// The heat it opens at: a live run's, else the template's start or
    /// its floor's reading in the town, whichever is higher.
    pub heat: f32,
    /// The fork's luck ([`luck`]).
    pub luck: u64,
}

/// The luck a candidate's forks are played under: keyed on the world
/// seed, the town and the template (never 0, which is the game's own).
pub fn luck(state: &State, town: MunicipalityId, index: usize) -> u64 {
    mandate_core::rng::keyed(
        state.meta.seed,
        Stream::Misc,
        &[KEY_AUDITION, u64::from(town.0), index as u64],
    )
    .next_u64()
    .max(1)
}

/// The legislature of the constitution's first career act (the entry post
/// is a seat in it): its body id and tier.
fn entry_body(state: &State, content: &ContentBundle) -> Option<(String, TierKey)> {
    let c = content.constitutions.get(&state.meta.constitution)?;
    let tier = c
        .career
        .acts
        .first()
        .and_then(|a| a.tier)
        .unwrap_or(TierKey::Local);
    let body = crate::politics::legislature(c, tier)?;
    Some((body.id.clone(), tier))
}

/// The seat a new player would take in a town by the start rule
/// (`player::start`): the entry post's most marginal seat of a major
/// party, else the middle one. A frame may name the district instead
/// (`frame.post.seat_for`); the arrival says which it took.
pub fn entry_seat(
    state: &State,
    content: &ContentBundle,
    town: MunicipalityId,
) -> Option<PoliticianId> {
    let start = Start::entry(state, content)?;
    choose_seat(&state.world, &state.politics, &start, town, None)
}

/// The towns an opening may be in: those whose entry body has members,
/// the capital aside (today's start never seats the player there).
fn towns(state: &State, content: &ContentBundle) -> Vec<MunicipalityId> {
    let Some((body, _)) = entry_body(state, content) else {
        return Vec::new();
    };
    state
        .world
        .municipalities
        .iter()
        .map(|m| m.id)
        .filter(|m| Some(*m) != state.world.capital)
        .filter(|m| !members_of(&state.politics, &body, Jurisdiction::town(*m)).is_empty())
        .collect()
}

/// Every candidate in the world as it stands, in town order then template
/// order. Reads only.
pub fn scan(state: &State, content: &ContentBundle, recent: &[Opening]) -> Vec<Candidate> {
    let mut out = Vec::new();
    let kind_of = |t: &str| content.arc(t).map_or(t, |d| d.kind()).to_string();
    for town in towns(state, content) {
        let at = Jurisdiction::town(town);
        let post = entry_seat(state, content, town)
            .and_then(|id| state.politics.get(id))
            .and_then(|p| p.role.post());
        for (index, def) in content.arcs.iter().enumerate() {
            // An arc is an opening only with a frame (how the player
            // arrives into it).
            // A challenger's frame is found by its own path
            // ([`race_candidate`]).
            if def.frame.as_ref().is_none_or(|f| f.challenger)
                || !def.tiers.contains(&at.tier())
                || !super::not_yet(def).is_empty()
            {
                continue;
            }
            let live = state
                .arcs
                .at(at)
                .find(|r| r.template == def.id)
                .map(|r| Situation::Live {
                    run: r.id.0,
                    stage: r.stage.clone(),
                });
            let heat = match state.arcs.at(at).find(|r| r.template == def.id) {
                Some(r) => r.heat,
                None => opening_heat(state, content, def, town),
            };
            let situation = match live {
                Some(s) => s,
                None => {
                    let p = score::probe(state, content, def, at);
                    if !(p.raise && p.cast) {
                        continue;
                    }
                    Situation::Holds
                }
            };
            let opening = score::opening(state, content, def, at, post);
            out.push(Candidate {
                at,
                town,
                template: def.id.clone(),
                kind: def.kind().to_string(),
                index,
                title_key: def.title_key.clone(),
                situation,
                args: facts(state, content, def, at),
                post,
                variety: score::variety_by(&opening, recent, |a, b| kind_of(a) == kind_of(b)),
                heat,
                opening,
                material: def.standing.is_none(),
                last_resort: def.frame.as_ref().is_some_and(|f| f.last_resort),
                luck: luck(state, town, index),
            });
        }
    }
    out
}

/// The challenger's opening (DEC-101, amended 2026-12-09): the race most
/// worth running in the world as it stands, for the first template whose
/// frame is a challenger's. The race is the entry seat (the start rule's,
/// `player::start`) won by the narrowest margin last time, among the towns
/// an opening may be in (ties: the lower town); the player would stand
/// against its holder. Day-0 facts only: the race's own are read once the
/// world is at its eve (the arrival).
pub fn race_candidate(
    state: &State,
    content: &ContentBundle,
    recent: &[Opening],
) -> Option<Candidate> {
    let (index, def) = content.arcs.iter().enumerate().find(|(_, d)| {
        d.frame.as_ref().is_some_and(|f| f.challenger) && super::not_yet(d).is_empty()
    })?;
    let (_, town, holder) = towns(state, content)
        .into_iter()
        .filter(|t| def.tiers.contains(&Jurisdiction::town(*t).tier()))
        .filter_map(|t| {
            let id = entry_seat(state, content, t)?;
            Some((crate::player::start::margin(&state.politics, id), t, id))
        })
        .min_by(|a, b| a.0.pcmp(&b.0).then(a.1.cmp(&b.1)))?;
    let at = Jurisdiction::town(town);
    let post = state.politics.get(holder).and_then(|p| p.role.post());
    let kind_of = |t: &str| content.arc(t).map_or(t, |d| d.kind()).to_string();
    let opening = score::opening(state, content, def, at, post);
    Some(Candidate {
        at,
        town,
        template: def.id.clone(),
        kind: def.kind().to_string(),
        index,
        title_key: def.title_key.clone(),
        situation: Situation::Holds,
        args: Args::new(),
        post,
        variety: score::variety_by(&opening, recent, |a, b| kind_of(a) == kind_of(b)),
        heat: def.heat.start.clamp(0.0, 1.0),
        opening,
        material: def.standing.is_none(),
        last_resort: def.frame.as_ref().is_some_and(|f| f.last_resort),
        luck: luck(state, town, index),
    })
}

/// The heat a run of `def` would open at in a town: its start, or its
/// floor's reading there (as the step reads it), whichever is higher.
fn opening_heat(state: &State, content: &ContentBundle, def: &ArcDef, town: MunicipalityId) -> f32 {
    let floor = def.heat.floor.as_ref().map_or(0.0, |f| {
        let r = crate::scheduler::Reads::of_state(state, content);
        (crate::concerns::indicator(&r, town.index(), f.indicator) * f.scale).clamp(0.0, 1.0)
    });
    def.heat.start.clamp(0.0, 1.0).pmax(floor as f32)
}

/// The arguments a template's `raise` conditions give at a jurisdiction
/// (the facts a pitch is built from).
fn facts(state: &State, content: &ContentBundle, def: &ArcDef, at: Jurisdiction) -> Args {
    crate::condition::on_state(state, content, |v| {
        let cx = Ctx::new(v, None, Some(at));
        let mut args = Args::new();
        crate::condition::all_hold(&cx, &def.raise, &mut args);
        args
    })
}

/// The prior candidates are kept by (§6.1): the heat it opens at × its
/// variety (the design's "heat floor × cast quality × novelty"; no cast is
/// rated yet, so its quality is left out), then a matter of the world's
/// before a standing arc, one already live before one that would open,
/// then town and template order. No fitted number.
pub fn prior(c: &Candidate) -> f64 {
    f64::from(c.heat) * c.variety
}

fn by_prior(a: &Candidate, b: &Candidate) -> std::cmp::Ordering {
    prior(b)
        .pcmp(&prior(a))
        .then_with(|| b.material.cmp(&a.material))
        .then_with(|| {
            matches!(b.situation, Situation::Live { .. })
                .cmp(&matches!(a.situation, Situation::Live { .. }))
        })
        .then_with(|| a.town.cmp(&b.town))
        .then_with(|| a.index.cmp(&b.index))
}

/// What a set of candidates could make of a draft: (kinds, templates),
/// each counted up to the draft's size, compared kinds first. A month
/// whose candidates hold three kinds fills a draft without a kind twice;
/// one with fewer kinds and three templates fills it only by repeating a
/// kind (the last resort).
pub type Mix = (usize, usize);

/// The kinds and the templates among candidates ([`Mix`]), each capped at
/// `draft`.
fn mix<C: std::borrow::Borrow<Candidate>>(cs: impl Iterator<Item = C>, draft: usize) -> Mix {
    let mut kinds: Vec<String> = Vec::new();
    let mut templates: Vec<String> = Vec::new();
    for c in cs {
        let c = c.borrow();
        if !kinds.contains(&c.kind) {
            kinds.push(c.kind.clone());
        }
        if !templates.contains(&c.template) {
            templates.push(c.template.clone());
        }
    }
    (kinds.len().min(draft), templates.len().min(draft))
}

/// The first `k` by the prior: no two in one town, at most two of one
/// template; the best of each kind first, then of each template.
pub fn keep(all: Vec<Candidate>, k: usize) -> Vec<Candidate> {
    keep_with(all, k, |_| Some(()))
        .into_iter()
        .map(|(c, _)| c)
        .collect()
}

/// [`keep`], taking only the candidates `accept` gives something for (the
/// arrival, when the frame gives a beat on turn 1), in the prior's order:
/// it is asked of a candidate only when that one would be kept (and once).
/// The best of each kind is kept first, then the best of each template, so
/// that K holds as many kinds and templates as the world offers (a draft
/// is three openings of three kinds, owner 2026-11-30 and 2026-12-01);
/// then the rest by the prior. Kept in the prior's order.
pub fn keep_with<T>(
    all: Vec<Candidate>,
    k: usize,
    mut accept: impl FnMut(&Candidate) -> Option<T>,
) -> Vec<(Candidate, T)> {
    let mut keeper = Keeper::new(all, k);
    while let Some(i) = keeper.next() {
        if let Some(t) = accept(keeper.candidate(i)) {
            keeper.keep(i, t);
        }
    }
    keeper.into_kept()
}

/// The kinds and templates [`keep`] would keep, counted (it reads; nothing
/// is cloned).
fn mix_kept(all: &[Candidate], k: usize, draft: usize) -> Mix {
    let mut keeper: Keeper<&Candidate, ()> = Keeper::new(all.iter().collect(), k);
    while let Some(i) = keeper.next() {
        keeper.keep(i, ());
    }
    mix(keeper.into_kept().into_iter().map(|(c, _)| c), draft)
}

/// [`keep_with`] a candidate at a time: [`Keeper::next`] names the next
/// candidate that would be kept if accepted (none: the keeping is done),
/// and [`Keeper::keep`] keeps it. Three passes over the candidates in the
/// prior's order: one of a kind, one of a template, then up to two of a
/// template.
struct Keeper<C, T> {
    /// In the prior's order.
    all: Vec<C>,
    tried: Vec<bool>,
    k: usize,
    pass: u8,
    at: usize,
    /// (index in `all`, what was accepted).
    kept: Vec<(usize, T)>,
}

impl<C: std::borrow::Borrow<Candidate>, T> Keeper<C, T> {
    fn new(mut all: Vec<C>, k: usize) -> Self {
        all.stable_sort_by(|a, b| by_prior(a.borrow(), b.borrow()));
        Keeper {
            tried: vec![false; all.len()],
            all,
            k,
            pass: 0,
            at: 0,
            kept: Vec::new(),
        }
    }

    fn candidate(&self, i: usize) -> &Candidate {
        self.all[i].borrow()
    }

    fn next(&mut self) -> Option<usize> {
        while self.pass < 3 {
            if self.kept.len() >= self.k {
                return None;
            }
            if self.at >= self.all.len() {
                self.pass += 1;
                self.at = 0;
                continue;
            }
            let i = self.at;
            self.at += 1;
            if self.tried[i] {
                continue;
            }
            let c = self.candidate(i);
            let same_town = self.kept.iter().any(|x| self.candidate(x.0).town == c.town);
            let same = |f: fn(&Candidate) -> &str| {
                self.kept
                    .iter()
                    .filter(|x| f(self.candidate(x.0)) == f(c))
                    .count()
            };
            let full = match self.pass {
                0 => same(|x| x.kind.as_str()) >= 1,
                1 => same(|x| x.template.as_str()) >= 1,
                _ => same(|x| x.template.as_str()) >= 2,
            };
            if same_town || full {
                continue;
            }
            self.tried[i] = true;
            return Some(i);
        }
        None
    }

    fn keep(&mut self, i: usize, t: T) {
        self.kept.push((i, t));
    }

    /// The most the keeping can end with ([`Mix`]): the kinds and
    /// templates of those kept and of candidates not yet tried.
    fn ceiling(&self, draft: usize) -> Mix {
        let kept = self.kept.iter().map(|x| self.candidate(x.0));
        let untried = (0..self.all.len())
            .filter(|i| !self.tried[*i])
            .map(|i| self.candidate(i));
        mix(kept.chain(untried), draft)
    }

    /// Those kept, in the prior's order.
    fn into_kept(self) -> Vec<(C, T)> {
        let mut kept = self.kept;
        kept.stable_sort_by_key(|x| x.0);
        let mut kept = kept.into_iter().peekable();
        let mut out = Vec::new();
        for (i, c) in self.all.into_iter().enumerate() {
            if kept.peek().is_some_and(|x| x.0 == i)
                && let Some((_, t)) = kept.next()
            {
                out.push((c, t));
            }
        }
        out
    }
}

/// How the player arrives into a candidate's opening (DEC-101 §2): applied
/// to a copy of the world before a fork is played, and by the real game
/// to itself when the opening is chosen (`opening::open`), so a fork plays
/// the game the player would start.
pub trait Frame {
    fn apply(&self, engine: &mut Engine, c: &Candidate) -> Result<Arrival, String>;
}

/// The arc's own frame (`ArcDef::frame`): the player seated afresh in the
/// town (for the district its `seat_for` role is in), the run raised the
/// next day ([`opening::arrive`]).
pub struct Framed;

impl Frame for Framed {
    fn apply(&self, engine: &mut Engine, c: &Candidate) -> Result<Arrival, String> {
        opening::arrive(engine, c.town, &c.template)
    }
}

/// What the player would find on turn 1 of a candidate's opening, from
/// `base` (a copy; `base` is only read). `None` when the frame fails or
/// gives no beat on turn 1.
pub fn arrival(
    base: &State,
    content: &Arc<ContentBundle>,
    c: &Candidate,
    frame: &dyn Frame,
) -> Option<Arrival> {
    let mut e = Engine::from_state(base.clone(), content.clone()).ok()?;
    frame
        .apply(&mut e, c)
        .ok()
        .filter(|a| a.run.is_some() && a.first_beat)
}

/// One stand-in's play of a candidate's fork.
#[derive(Clone, Debug, PartialEq)]
pub struct Fork {
    pub kind: Kind,
    pub trace: Trace,
    /// The world at the horizon.
    pub vector: Vector,
    pub horizon_turns: u32,
    /// Days simulated in the fork.
    pub days: u32,
    pub state_hash: String,
}

/// Play one fork of `base` for a candidate: a copy with the frame applied,
/// then under the candidate's luck, the stand-in playing for the seat to
/// the horizon. The copy is dropped; `base` is only read.
pub fn play(
    base: &State,
    content: &Arc<ContentBundle>,
    c: &Candidate,
    kind: Kind,
    frame: &dyn Frame,
    horizon_weeks: u32,
) -> Result<Fork, String> {
    let mut p = Playing::begin(base, content, c, kind, frame, horizon_weeks)?;
    while !p.play(u32::MAX) {}
    Ok(p.finish())
}

/// Days of a fork played in one slice ([`Audition::step`]; one worker
/// message): a third of the horizon, so no message holds the worker
/// for a whole fork.
pub const FORK_SLICE_DAYS: u32 = 91;

/// A fork under way: [`play`] a slice at a time. The turns are the same
/// whichever way it is cut: a slice only stops the loop between steps.
pub struct Playing {
    e: Engine,
    career: Career,
    watch: Watch,
    kind: Kind,
    at: Jurisdiction,
    post: Option<Post>,
    start: mandate_core::SimDate,
    turn0: u32,
    horizon: u32,
    over: bool,
}

impl Playing {
    /// The copy, the frame applied and the luck set: no turn played yet.
    pub fn begin(
        base: &State,
        content: &Arc<ContentBundle>,
        c: &Candidate,
        kind: Kind,
        frame: &dyn Frame,
        horizon_weeks: u32,
    ) -> Result<Self, String> {
        let mut e = Engine::from_state(base.clone(), content.clone()).map_err(|x| x.to_string())?;
        frame.apply(&mut e, c)?;
        e.setup(|s| standin::reluck(s, c.luck));
        let seat = Seat::of_player(e.state(), e.content()).ok_or("no seat")?;
        let mut career = Career::new(kind);
        career.seat = Some(Seat { at: c.at, ..seat });
        let start = e.state().calendar.date;
        let turn0 = e.state().calendar.turn;
        let mut watch = Watch::new(e.state(), &c.template, c.at);
        watch.observe(e.state(), content);
        Ok(Playing {
            e,
            career,
            watch,
            kind,
            at: c.at,
            post: seat.post,
            start,
            turn0,
            horizon: horizon_weeks * 7,
            over: false,
        })
    }

    /// Play on until the horizon, the career's end, or `days` more days
    /// (stopping only between the stand-in's steps). Returns whether the
    /// fork is over.
    pub fn play(&mut self, days: u32) -> bool {
        let from = self.e.state().calendar.date;
        while !self.over {
            let date = self.e.state().calendar.date;
            if self.start.days_until(date) >= self.horizon {
                self.over = true;
            } else if from.days_until(date) >= days {
                break;
            } else if standin::step(&mut self.e, &mut self.career) == Stepped::Over {
                self.over = true;
            } else {
                self.watch.observe(self.e.state(), self.e.content());
            }
        }
        self.over
    }

    /// The fork as played: what it measured at the horizon.
    pub fn finish(self) -> Fork {
        let st = self.e.state();
        let content = self.e.content();
        let run = self.watch.trace.run;
        let cast = st
            .arcs
            .runs
            .iter()
            .find(|r| Some(r.id.0) == run)
            .map(|r| r.cast.clone())
            .or_else(|| {
                st.arcs
                    .past
                    .iter()
                    .rev()
                    .find(|p| Some(p.id.0) == run)
                    .map(|p| p.cast.clone())
            })
            .unwrap_or_default();
        Fork {
            kind: self.kind,
            vector: score::vector(st, content, self.at, &cast, self.post),
            horizon_turns: st.calendar.turn - self.turn0,
            days: self.start.days_until(st.calendar.date),
            state_hash: self.e.state_hash(),
            trace: self.watch.trace,
        }
    }
}

/// Whether a candidate's matter built in its passive fork: its run was
/// raised and moved past the stage it opened in, or its heat rose above
/// where the template starts it.
pub fn escalates(def: Option<&ArcDef>, passive: &Trace) -> bool {
    let start = def.map_or(0.0, |d| d.heat.start);
    passive.run.is_some() && (passive.stages_entered() >= 2 || passive.peak_heat > start)
}

/// The floors a candidate is measured against (§6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floors {
    pub agency: bool,
    pub visibility: bool,
    pub first_beat: bool,
}

impl Floors {
    pub fn met(&self) -> bool {
        self.agency && self.visibility && self.first_beat
    }
}

/// A candidate's score: the terms and their weighted sum.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    pub escalation: Escalation,
    pub visibility: Visibility,
    /// From the engaged run (the passive one's in the first pass).
    pub pacing: Pacing,
    /// Only for the second pass.
    pub agency: Option<Agency>,
    pub variety: f64,
    /// E × V × P on the passive run (the first pass's order).
    pub first_pass: f64,
    /// The weighted sum ([`WEIGHTS`]); agency counts 0 without a second
    /// pass.
    pub total: f64,
    pub floors: Floors,
    pub escalates: bool,
}

impl Score {
    fn of(c: &Candidate, def: Option<&ArcDef>, forks: &[Fork]) -> Option<Score> {
        let by = |k: Kind| forks.iter().find(|f| f.kind == k);
        let pa = by(Kind::Passive)?;
        let escalation = Escalation::of(&pa.trace);
        let visibility = Visibility::of(&pa.trace);
        let first = Pacing::of(&pa.trace, pa.horizon_turns);
        let first_pass = evp(&escalation, &visibility, &first);
        let (pacing, agency) = match (by(Kind::Engaged), by(Kind::Contrarian)) {
            (Some(en), Some(co)) => (
                Pacing::of(&en.trace, en.horizon_turns),
                Some(Agency::of(
                    &pa.trace,
                    &en.trace,
                    &co.trace,
                    score::distance(&pa.vector, &en.vector),
                )),
            ),
            _ => (first, None),
        };
        let a = agency.as_ref().map_or(0.0, Agency::value);
        let w = WEIGHTS;
        let total = w.agency * a
            + w.escalation * escalation.value()
            + w.visibility * visibility.value()
            + w.pacing * pacing.value()
            + w.variety * c.variety;
        let floors = Floors {
            agency: a >= AGENCY_FLOOR,
            visibility: visibility.value() >= VISIBILITY_FLOOR,
            first_beat: pacing.beat_on_turn_1,
        };
        Some(Score {
            escalates: escalates(def, &pa.trace),
            escalation,
            visibility,
            pacing,
            agency,
            variety: c.variety,
            first_pass,
            total,
            floors,
        })
    }
}

/// The floors of §6.5.
pub const AGENCY_FLOOR: f64 = 0.3;
pub const VISIBILITY_FLOOR: f64 = 0.4;

/// A candidate auditioned.
#[derive(Clone, Debug, PartialEq)]
pub struct Auditioned {
    pub candidate: Candidate,
    /// What the player would find on turn 1 (the frame on the unforked
    /// world): the seat, the run, the pitch's facts.
    pub arrival: Arrival,
    /// Passive, then engaged and contrarian if it reached the second pass.
    pub forks: Vec<Fork>,
    pub score: Option<Score>,
    /// Why it was not played, or a fork failed.
    pub error: Option<String>,
}

impl Auditioned {
    pub fn second_pass(&self) -> bool {
        self.forks.iter().any(|f| f.kind == Kind::Engaged)
    }
}

/// What the audition decided, and what it measured (for the lab and the
/// run log; never a view).
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    /// Times the world was advanced [`SCAN_STEP_DAYS`] before the scan
    /// found enough candidates (0: as play begins).
    pub months_ahead: u32,
    /// The day play would begin (the world the forks were taken from).
    pub opens: mandate_core::SimDate,
    /// Candidates the scan found (before K).
    pub found: usize,
    /// The K auditioned, in the prior's order.
    pub auditioned: Vec<Auditioned>,
    /// The openings offered: indices into `auditioned`, best first.
    pub openings: Vec<usize>,
    /// The challenger's opening (`frame.challenger`): its index into
    /// `auditioned`, whether or not it is offered among the openings (the
    /// player may choose it outright). None: no race to stand in.
    pub challenger: Option<usize>,
    pub forks: u32,
    /// Days simulated across every fork.
    pub fork_days: u64,
}

impl Draft {
    pub fn offered(&self) -> impl Iterator<Item = &Auditioned> {
        self.openings.iter().filter_map(|i| self.auditioned.get(*i))
    }

    /// The challenger's opening, offered or not.
    pub fn challenger(&self) -> Option<&Auditioned> {
        self.challenger.and_then(|i| self.auditioned.get(i))
    }

    /// Whether the challenger's opening is among those offered.
    pub fn challenger_offered(&self) -> bool {
        self.challenger.is_some_and(|i| self.openings.contains(&i))
    }
}

/// An audition under way: the scan done, the forks played one a step.
pub struct Audition {
    content: Arc<ContentBundle>,
    /// The world the forks are taken from (the real state, or its future
    /// after a forward scan).
    base: State,
    params: Params,
    months_ahead: u32,
    found: usize,
    auditioned: Vec<Auditioned>,
    /// The challenger's opening: its place in `auditioned`, and the world
    /// its forks are taken from (the race's eve).
    race: Option<(usize, State)>,
    /// Forks still to play: (candidate, stand-in).
    queue: std::collections::VecDeque<(usize, Kind)>,
    /// The fork under way: its candidate, and its play.
    playing: Option<(usize, Box<Playing>)>,
    second_planned: bool,
    /// Forks planned so far (played and to play).
    planned: usize,
}

/// The month with the most kept so far ([`Mix`]: kinds, then templates),
/// should no month reach the draft's kinds: (mix, months, found, kept,
/// its world; `None`: the world as given).
type Best = (Mix, u32, usize, Vec<(Candidate, Arrival)>, Option<State>);

/// The forward scan of [`Audition::begin`], a slice at a time (one worker
/// message each, §6.8): a look at the world as it stands, one frame
/// tried, or the world advanced [`SCAN_STEP_DAYS`]. The slices are the
/// one-shot scan's own steps in its order, so the audition is the same
/// whichever way it is driven (`begin` drives it to the end at once).
pub struct Scan {
    content: Arc<ContentBundle>,
    params: Params,
    /// The world advanced (none: still the state as play begins, which
    /// each [`Scan::step`] is given).
    ahead: Option<Engine>,
    months_ahead: u32,
    best: Option<Best>,
    phase: Phase,
    frames: u32,
}

enum Phase {
    /// Scan the world as it stands.
    Look,
    /// Enough kinds found (or more than any month before): the frames
    /// tried in the keeping's order, one a slice.
    Frames {
        found: usize,
        keeper: Keeper<Candidate, Arrival>,
    },
    /// Too few kept: advance the world a step.
    Advance,
    /// The draft's world found.
    Scanned {
        found: usize,
        kept: Vec<(Candidate, Arrival)>,
        /// The world of an earlier month (the best), when no month had
        /// enough: `Some(None)` is the world as given.
        chosen: Option<Option<Box<State>>>,
    },
    /// The challenger's race ([`race_candidate`]): a copy of the draft's
    /// world advanced to the eve of its campaign a step a unit
    /// (`opening::advance_step`), then its frame tried.
    Race {
        found: usize,
        kept: Vec<(Candidate, Arrival)>,
        chosen: Option<Option<Box<State>>>,
        work: Box<RaceWork>,
    },
    Done {
        found: usize,
        kept: Vec<(Candidate, Arrival)>,
        chosen: Option<Option<Box<State>>>,
        challenger: Option<Box<Challenger>>,
    },
}

/// The challenger's world on its way to the race's eve.
struct RaceWork {
    engine: Engine,
    /// Days still to advance.
    left: u32,
    candidate: Candidate,
}

/// The challenger's opening as the scan found it: the candidate, what the
/// player would find on turn 1, and the world its forks are taken from
/// (the draft's world at the eve of the race's campaign).
pub struct Challenger {
    pub candidate: Candidate,
    pub arrival: Arrival,
    pub world: State,
}

/// The draft's world in the scan: an earlier month's (`chosen`), the world
/// advanced, or the world as given.
fn draft_world<'a>(
    ahead: &'a Option<Engine>,
    chosen: &'a Option<Option<Box<State>>>,
    state: &'a State,
) -> &'a State {
    match chosen {
        Some(Some(w)) => w,
        Some(None) => state,
        None => ahead.as_ref().map_or(state, |e| e.state()),
    }
}

impl Scan {
    pub fn new(content: &Arc<ContentBundle>, params: Params) -> Self {
        Scan {
            content: content.clone(),
            params,
            ahead: None,
            months_ahead: 0,
            best: None,
            phase: Phase::Look,
            frames: 0,
        }
    }

    /// Times the world has been advanced so far (once done: how far ahead
    /// the draft's world is).
    pub fn months_ahead(&self) -> u32 {
        self.months_ahead
    }

    pub fn done(&self) -> bool {
        matches!(self.phase, Phase::Done { .. })
    }

    /// Frames tried so far (the lab's cost table: each a copy of the
    /// world and a day).
    pub fn frames_tried(&self) -> u32 {
        self.frames
    }

    /// One slice of the scan: [`SCAN_SLICE`] frames tried or months
    /// advanced (a look at the world costs nothing). `state` is the world
    /// as play begins, only read, and the same at every step. Returns
    /// whether the scan is done.
    pub fn step(&mut self, state: &State) -> Result<bool, String> {
        let mut spent = 0;
        while !self.done() && spent < SCAN_SLICE {
            spent += self.unit(state)?;
        }
        Ok(self.done())
    }

    /// One unit of the scan; its cost (a frame tried or a month advanced:
    /// 1).
    fn unit(&mut self, state: &State) -> Result<u32, String> {
        let mut cost = 0;
        self.phase = match std::mem::replace(&mut self.phase, Phase::Look) {
            Phase::Look => {
                let st = self.ahead.as_ref().map_or(state, |e| e.state());
                let found = scan(st, &self.content, &self.params.recent);
                let n = found.len();
                // The frames are tried only once enough kinds are found
                // to fill a draft, or more than any month before (kinds,
                // then templates; a frame costs a copy of the world and a
                // day): a draft is three kinds, never one template twice
                // and a kind twice only as the last resort (owner,
                // 2026-11-30 and 2026-12-01).
                let draft = self.params.draft;
                let could = mix_kept(&found, self.params.candidates, draft);
                let have = self.best.as_ref().map_or((0, 0), |b| b.0);
                if could.0 >= draft || could > have {
                    Phase::Frames {
                        found: n,
                        keeper: Keeper::new(found, self.params.candidates),
                    }
                } else {
                    self.decide(n, Vec::new())
                }
            }
            Phase::Frames { found, mut keeper } => {
                let have = self.best.as_ref().map_or((0, 0), |b| b.0);
                let ceiling = keeper.ceiling(self.params.draft);
                if self.months_ahead < self.params.scan_months
                    && ceiling.0 < self.params.draft
                    && ceiling <= have
                {
                    // No frame left could make this month the draft's, or
                    // better than the best: whatever they gave, the world
                    // would be advanced and the month forgotten (`decide`),
                    // so they are not tried.
                    Phase::Advance
                } else {
                    match keeper.next() {
                        Some(i) => {
                            let st = self.ahead.as_ref().map_or(state, |e| e.state());
                            if let Some(a) =
                                arrival(st, &self.content, keeper.candidate(i), &Framed)
                            {
                                keeper.keep(i, a);
                            }
                            cost = 1;
                            self.frames += 1;
                            Phase::Frames { found, keeper }
                        }
                        None => self.decide(found, keeper.into_kept()),
                    }
                }
            }
            Phase::Advance => {
                let e = match self.ahead.as_mut() {
                    Some(e) => e,
                    None => self.ahead.insert(
                        Engine::from_state(state.clone(), self.content.clone())
                            .map_err(|x| x.to_string())?,
                    ),
                };
                e.apply(Command::AdvanceDays {
                    days: SCAN_STEP_DAYS,
                })
                .map_err(|x| x.to_string())?;
                self.months_ahead += 1;
                cost = 1;
                Phase::Look
            }
            Phase::Scanned {
                found,
                kept,
                chosen,
            } => {
                let world = draft_world(&self.ahead, &chosen, state);
                let work =
                    race_candidate(world, &self.content, &self.params.recent).and_then(|c| {
                        let left = opening::race_eve(world, &self.content, c.town)?;
                        let engine =
                            Engine::from_state(world.clone(), self.content.clone()).ok()?;
                        Some(Box::new(RaceWork {
                            engine,
                            left,
                            candidate: c,
                        }))
                    });
                cost = 1;
                match work {
                    Some(work) => Phase::Race {
                        found,
                        kept,
                        chosen,
                        work,
                    },
                    None => Phase::Done {
                        found,
                        kept,
                        chosen,
                        challenger: None,
                    },
                }
            }
            Phase::Race {
                found,
                kept,
                chosen,
                mut work,
            } => {
                cost = 1;
                if work.left > 0 {
                    work.left -= opening::advance_step(&mut work.engine, work.left)?;
                    Phase::Race {
                        found,
                        kept,
                        chosen,
                        work,
                    }
                } else {
                    self.frames += 1;
                    let RaceWork {
                        engine, candidate, ..
                    } = *work;
                    let challenger = arrival(engine.state(), &self.content, &candidate, &Framed)
                        .map(|arrival| {
                            Box::new(Challenger {
                                candidate,
                                arrival,
                                world: engine.into_state(),
                            })
                        });
                    Phase::Done {
                        found,
                        kept,
                        chosen,
                        challenger,
                    }
                }
            }
            done @ Phase::Done { .. } => done,
        };
        Ok(cost)
    }

    /// A month looked at: done if it holds a draft's kinds, or if it was
    /// the last (then the best month: the most kinds, then templates, the
    /// earliest); else on to the next. The scan looks further before a
    /// draft repeats a kind.
    fn decide(&mut self, n: usize, kept: Vec<(Candidate, Arrival)>) -> Phase {
        let got = mix(kept.iter().map(|k| &k.0), self.params.draft);
        if got.0 >= self.params.draft {
            return Phase::Scanned {
                found: n,
                kept,
                chosen: None,
            };
        }
        let have = self.best.as_ref().map_or((0, 0), |b| b.0);
        if got > have {
            let world = self.ahead.as_ref().map(|e| e.state().clone());
            self.best = Some((got, self.months_ahead, n, kept, world));
        }
        if self.months_ahead >= self.params.scan_months {
            // No month had enough: the one with the most, the earliest.
            return match self.best.take() {
                Some((_, m, n, kept, world)) => {
                    self.months_ahead = m;
                    Phase::Scanned {
                        found: n,
                        kept,
                        chosen: Some(world.map(Box::new)),
                    }
                }
                None => Phase::Scanned {
                    found: n,
                    kept: Vec::new(),
                    chosen: None,
                },
            };
        }
        Phase::Advance
    }

    /// The audition of what the scan kept, its first pass planned. `state`
    /// is the one the steps were given. Refused before the scan is done.
    pub fn audition(self, state: &State) -> Result<Audition, String> {
        let Phase::Done {
            found,
            kept,
            chosen,
            challenger,
        } = self.phase
        else {
            return Err("the scan is not done".into());
        };
        let mut auditioned: Vec<Auditioned> = kept
            .into_iter()
            .map(|(candidate, arrival)| Auditioned {
                candidate,
                arrival,
                forks: Vec::new(),
                score: None,
                error: None,
            })
            .collect();
        // The challenger's opening is auditioned with the rest, from its
        // own world: offered among the three if it earns a place, and
        // always to be chosen outright (`Draft::challenger`).
        let race = challenger.map(|c| {
            let Challenger {
                candidate,
                arrival,
                world,
            } = *c;
            auditioned.push(Auditioned {
                candidate,
                arrival,
                forks: Vec::new(),
                score: None,
                error: None,
            });
            (auditioned.len() - 1, world)
        });
        let queue = (0..auditioned.len()).map(|i| (i, Kind::Passive)).collect();
        let kept_n = auditioned.len();
        Ok(Audition {
            content: self.content,
            base: match chosen {
                Some(Some(world)) => *world,
                Some(None) => state.clone(),
                None => self.ahead.map_or_else(|| state.clone(), Engine::into_state),
            },
            params: self.params,
            months_ahead: self.months_ahead,
            found,
            auditioned,
            race,
            queue,
            playing: None,
            second_planned: false,
            planned: kept_n,
        })
    }
}

impl Audition {
    /// Scan the world (advancing a copy of it when too few templates are
    /// found) and plan the first pass, all at once ([`Scan`] a slice at a
    /// time). `state` is only read.
    pub fn begin(
        state: &State,
        content: &Arc<ContentBundle>,
        params: Params,
    ) -> Result<Self, String> {
        let mut scan = Scan::new(content, params);
        while !scan.step(state)? {}
        scan.audition(state)
    }

    /// The candidates kept, before any fork is played.
    pub fn candidates(&self) -> impl Iterator<Item = &Candidate> {
        self.auditioned.iter().map(|a| &a.candidate)
    }

    /// The candidates kept and what the player would find in each.
    pub fn kept(&self) -> impl Iterator<Item = (&Candidate, &Arrival)> {
        self.auditioned.iter().map(|a| (&a.candidate, &a.arrival))
    }

    /// Candidates the scan found (before K).
    pub fn found(&self) -> usize {
        self.found
    }

    /// The world the forks are taken from.
    pub fn world(&self) -> &State {
        &self.base
    }

    /// Forks left to play, the one under way among them (the second
    /// pass's are counted once planned).
    pub fn remaining(&self) -> usize {
        self.queue.len() + usize::from(self.playing.is_some())
    }

    pub fn months_ahead(&self) -> u32 {
        self.months_ahead
    }

    /// Forks played, and forks played plus those still to play (the
    /// second pass counted as planned before it is: two for each of the
    /// best `second_pass` candidates).
    pub fn progress(&self) -> (usize, usize) {
        let done = self.planned - self.remaining();
        let later = if self.second_planned {
            0
        } else {
            2 * self.params.second_pass.min(self.auditioned.len())
        };
        (done, self.planned + later)
    }

    /// Play a slice of the forks: the next fork begun and played
    /// [`FORK_SLICE_DAYS`], or the one under way played on as far again
    /// (one worker message). Returns whether any play remains. The forks
    /// are played in the same order and each to the same end as when
    /// played whole ([`play`]).
    pub fn step(&mut self) -> bool {
        if self.playing.is_none() {
            if self.queue.is_empty() && !self.second_planned {
                self.plan_second();
            }
            let Some((i, kind)) = self.queue.pop_front() else {
                return false;
            };
            let a = &mut self.auditioned[i];
            let base = match &self.race {
                Some((r, world)) if *r == i => world,
                _ => &self.base,
            };
            if a.error.is_none() {
                match Playing::begin(
                    base,
                    &self.content,
                    &a.candidate,
                    kind,
                    &Framed,
                    self.params.horizon_weeks,
                ) {
                    Ok(p) => self.playing = Some((i, Box::new(p))),
                    Err(e) => a.error = Some(e),
                }
            }
        }
        if let Some((i, mut p)) = self.playing.take() {
            if p.play(FORK_SLICE_DAYS) {
                self.auditioned[i].forks.push(p.finish());
            } else {
                self.playing = Some((i, p));
            }
        }
        if self.playing.is_none() && self.queue.is_empty() && !self.second_planned {
            self.plan_second();
        }
        self.playing.is_some() || !self.queue.is_empty()
    }

    /// The second pass: engaged and contrarian for the best by E × V × P
    /// on the passive run, times the variety N (ties to the prior's
    /// order): the best of each kind first, then of each template, so the
    /// draft can be three kinds. When more kinds qualify than the pass
    /// plays, which kinds it plays is drawn ([`draw_kinds`]): weighted by
    /// that product, keyed on the world, so a kind that leads by a little
    /// in most worlds (the hall on the cuts list) does not take a place in
    /// every draft when a fresher one is near its quality.
    fn plan_second(&mut self) {
        self.second_planned = true;
        let mut order: Vec<(usize, f64)> = self
            .auditioned
            .iter()
            .enumerate()
            .filter(|(_, a)| a.error.is_none())
            .filter_map(|(i, a)| {
                let def = self.content.arc(&a.candidate.template);
                Score::of(&a.candidate, def, &a.forks).map(|s| (i, s.first_pass * s.variety))
            })
            .collect();
        order.stable_sort_by(|x, y| y.1.pcmp(&x.1).then(x.0.cmp(&y.0)));
        let of = |i: usize| &self.auditioned[i].candidate;
        // The best of each kind, best first.
        let mut best: Vec<(usize, f64)> = Vec::new();
        for (i, w) in &order {
            if !best.iter().any(|(j, _)| of(*j).kind == of(*i).kind) {
                best.push((*i, *w));
            }
        }
        let mut rng = mandate_core::rng::keyed(
            self.base.meta.seed,
            Stream::Misc,
            &[KEY_DRAFT, u64::from(self.base.calendar.date.0)],
        );
        let mut picked = draw_kinds(&best, self.params.second_pass, &mut rng);
        // Then the best of each template, then the rest.
        for (i, _) in &order {
            if !picked.iter().any(|j| of(*j).template == of(*i).template) {
                picked.push(*i);
            }
        }
        for (i, _) in &order {
            if !picked.contains(i) {
                picked.push(*i);
            }
        }
        for i in picked.into_iter().take(self.params.second_pass) {
            self.queue.push_back((i, Kind::Engaged));
            self.queue.push_back((i, Kind::Contrarian));
            self.planned += 2;
        }
    }

    /// Score every candidate and choose the draft.
    pub fn finish(self) -> Draft {
        self.finish_with_world().0
    }

    /// [`Audition::finish`], and the world the forks were taken from: the
    /// game's own future when the scan looked ahead, which the game may
    /// begin on instead of advancing itself again (`opening::open`'s first
    /// step, the same days and draws).
    pub fn finish_with_world(mut self) -> (Draft, State) {
        while self.step() {}
        for a in &mut self.auditioned {
            let def = self.content.arc(&a.candidate.template);
            a.score = Score::of(&a.candidate, def, &a.forks);
        }
        let openings = choose(&self.auditioned, &self.params);
        let forks = self.auditioned.iter().map(|a| a.forks.len() as u32).sum();
        let fork_days = self
            .auditioned
            .iter()
            .flat_map(|a| &a.forks)
            .map(|f| u64::from(f.days))
            .sum();
        (
            Draft {
                months_ahead: self.months_ahead,
                opens: self.base.calendar.date,
                found: self.found,
                auditioned: self.auditioned,
                openings,
                challenger: self.race.map(|r| r.0),
                forks,
                fork_days,
            },
            self.base,
        )
    }
}

/// Candidates by their place in the audition, with their scores, best first.
type Ranked<'a> = Vec<(usize, &'a Score)>;

/// The draft (§6.6): three openings of three kinds, never two of one
/// template (owner, 2026-11-30), and two of one kind only as the last
/// resort (owner, 2026-12-01: "always three different openings"). First
/// the best by score among the candidates played by all three stand-ins
/// that escalate (and meet the floors, if they are enforced), one of a
/// kind; then, if none of them is non-material and one of another kind
/// qualifies, the best such takes the last place. A candidate whose frame
/// is a last resort (`frame.last_resort`: the budget round) is drafted
/// only when the others cannot fill the draft (owner, 2026-11-26: "only
/// when nothing better qualifies"), and never takes the standing arc's
/// place. The scan has already looked further for kinds (more months, K
/// kept a kind at a time); if the draft is still short, the rule is
/// relaxed: the best of the other kinds kept, those with a second pass
/// first, whether or not their passive fork built, the last resorts after
/// the rest; and only then a kind twice (another template of a kind
/// already drafted, in the same order: the qualified first).
pub fn choose(all: &[Auditioned], params: &Params) -> Vec<usize> {
    let kind = |i: usize| all[i].candidate.kind.as_str();
    let template = |i: usize| all[i].candidate.template.as_str();
    let mut eligible: Vec<(usize, &Score)> = all
        .iter()
        .enumerate()
        .filter(|(_, a)| a.second_pass())
        .filter_map(|(i, a)| a.score.as_ref().map(|s| (i, s)))
        .filter(|(_, s)| s.escalates && (!params.enforce_floors || s.floors.met()))
        .collect();
    eligible.stable_sort_by(|x, y| y.1.total.pcmp(&x.1.total).then(x.0.cmp(&y.0)));
    let (first, rest): (Ranked, Ranked) = eligible
        .into_iter()
        .partition(|(i, _)| !all[*i].candidate.last_resort);
    let mut out: Vec<usize> = Vec::new();
    fill(&mut out, first.iter().map(|x| x.0), params.draft, kind);
    let has_standing = out.iter().any(|i| !all[*i].candidate.material);
    if !has_standing
        && out.len() == params.draft
        && let Some((i, _)) = first.iter().find(|(i, _)| {
            !all[*i].candidate.material
                && !out[..out.len() - 1].iter().any(|j| kind(*j) == kind(*i))
        })
    {
        let last = out.len() - 1;
        out[last] = *i;
    }
    // Nothing better fills the draft: the last resorts, by the same rule.
    fill(&mut out, rest.iter().map(|x| x.0), params.draft, kind);
    // Still short: the other kinds kept, relaxed.
    let total = |i: usize| all[i].score.as_ref().map_or(0.0, |s| s.total);
    let mut relaxed: Vec<usize> = (0..all.len()).filter(|i| all[*i].error.is_none()).collect();
    relaxed.stable_sort_by(|x, y| {
        let (a, b) = (&all[*x], &all[*y]);
        a.candidate
            .last_resort
            .cmp(&b.candidate.last_resort)
            .then(b.second_pass().cmp(&a.second_pass()))
            .then(total(*y).pcmp(&total(*x)))
            .then(x.cmp(y))
    });
    fill(&mut out, relaxed.iter().copied(), params.draft, kind);
    // The last resort: a kind twice, never a template twice. The qualified
    // first (the last resorts after the rest), then the relaxed order.
    let qualified = first.iter().chain(&rest).map(|x| x.0);
    fill(&mut out, qualified.chain(relaxed), params.draft, template);
    out
}

/// Add to `out` from `ranked` (best first) until it holds `n`, one of each
/// `key` (a kind, or a template): none whose key is already drafted.
fn fill<'a>(
    out: &mut Vec<usize>,
    ranked: impl Iterator<Item = usize>,
    n: usize,
    key: impl Fn(usize) -> &'a str,
) {
    for i in ranked {
        if out.len() >= n {
            break;
        }
        if !out.contains(&i) && !out.iter().any(|j| key(*j) == key(i)) {
            out.push(i);
        }
    }
}

/// Openings of `d` that repeat a kind: those whose kind an earlier one
/// already has (0 while the world offers three kinds).
pub fn kinds_repeated(d: &Draft) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    let mut n = 0;
    for a in d.offered() {
        if seen.contains(&a.candidate.kind.as_str()) {
            n += 1;
        } else {
            seen.push(&a.candidate.kind);
        }
    }
    n
}

/// Keyed-draw tag of the draft's choice of kinds ([`draw_kinds`];
/// `Stream::Misc`, keyed on the world seed and the day of the world the
/// forks are taken from).
pub const KEY_DRAFT: u64 = 0xD4AF_7C1D;

/// Which of the kinds' best candidates (`best`: index and weight, best
/// first, one of a kind) take the `n` places: all of them when they fit;
/// else drawn without replacement, each by its weight (E × V × P × N on
/// the passive run), so a kind's chance of a place follows its quality
/// rather than whether it leads by a hair. Those of no weight only when
/// nothing weighs. Returned in `best`'s order.
pub fn draw_kinds(best: &[(usize, f64)], n: usize, rng: &mut mandate_core::SimRng) -> Vec<usize> {
    if best.len() <= n {
        return best.iter().map(|x| x.0).collect();
    }
    let mut left: Vec<(usize, f64)> = best.to_vec();
    let mut chosen: Vec<usize> = Vec::new();
    while chosen.len() < n && !left.is_empty() {
        let weights: Vec<f64> = left.iter().map(|x| x.1.pmax(0.0)).collect();
        let k = rng.weighted_index(&weights).unwrap_or(0);
        chosen.push(left.remove(k).0);
    }
    best.iter()
        .map(|x| x.0)
        .filter(|i| chosen.contains(i))
        .collect()
}

/// The whole audition at once.
pub fn audition(
    state: &State,
    content: &Arc<ContentBundle>,
    params: Params,
) -> Result<Draft, String> {
    Ok(Audition::begin(state, content, params)?.finish())
}

/// The draft as a digest of what it measured (the lab's and the parity
/// tests' check that two runs agree to the last score).
pub fn digest(d: &Draft) -> String {
    let mut parts: BTreeMap<String, String> = BTreeMap::new();
    parts.insert("months_ahead".into(), d.months_ahead.to_string());
    parts.insert("openings".into(), format!("{:?}", d.openings));
    for (i, a) in d.auditioned.iter().enumerate() {
        let forks: Vec<&str> = a.forks.iter().map(|f| f.state_hash.as_str()).collect();
        parts.insert(
            format!("{i:02}"),
            format!(
                "{}@{}:{:?}:{:?}:{}",
                a.candidate.template,
                a.candidate.town.0,
                a.arrival.post,
                forks,
                a.score.as_ref().map_or(0.0, |s| s.total)
            ),
        );
    }
    let s = format!("{parts:?}");
    mandate_core::hash::StableHash::of_bytes(s.as_bytes()).hex()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(town: u32, template: &str, index: usize, material: bool, variety: f64) -> Candidate {
        Candidate {
            at: Jurisdiction::town(MunicipalityId(town)),
            town: MunicipalityId(town),
            template: template.into(),
            // Each its own kind unless a test says otherwise (`of_kind`).
            kind: template.into(),
            index,
            title_key: format!("{template}-title"),
            situation: Situation::Holds,
            args: Args::new(),
            post: None,
            opening: Opening {
                template: template.into(),
                matter: "none".into(),
                post: "none".into(),
                town_class: "town".into(),
            },
            material,
            last_resort: false,
            variety,
            heat: if material { 0.3 } else { 0.2 },
            luck: 1,
        }
    }

    fn of_kind(mut c: Candidate, kind: &str) -> Candidate {
        c.kind = kind.into();
        c
    }

    /// The owner's rule (2026-12-01): the best of each kind is kept first,
    /// so K holds every kind the world offers before a second of any.
    #[test]
    fn keep_takes_the_best_of_each_kind_first() {
        let all = vec![
            of_kind(cand(1, "arc.zoning", 0, true, 1.0), "housing"),
            of_kind(cand(2, "arc.developer", 1, true, 1.0), "housing"),
            of_kind(cand(3, "arc.newcomers", 2, true, 1.0), "housing"),
            of_kind(cand(4, "arc.institution", 3, true, 0.5), "budget"),
            of_kind(cand(5, "arc.water", 4, true, 0.4), "hazard"),
        ];
        let got = |k: usize| -> Vec<String> {
            keep(all.clone(), k)
                .into_iter()
                .map(|c| c.template)
                .collect()
        };
        // By the prior alone K = 3 would be the three housing stories.
        assert_eq!(got(3), ["arc.zoning", "arc.institution", "arc.water"]);
        assert_eq!(
            got(4),
            [
                "arc.zoning",
                "arc.developer",
                "arc.institution",
                "arc.water"
            ]
        );
        assert_eq!(mix(keep(all.clone(), 2).iter(), 3), (2, 2));
        assert_eq!(mix(all.iter(), 3), (3, 3));
    }

    #[test]
    fn keep_takes_one_a_town_and_two_a_template_by_the_prior() {
        let all = vec![
            cand(1, "arc.budget", 0, false, 1.0),
            cand(1, "arc.flood", 1, true, 1.0),
            cand(2, "arc.flood", 1, true, 1.0),
            cand(3, "arc.flood", 1, true, 1.0),
            cand(4, "arc.budget", 0, false, 1.0),
        ];
        let k = keep(all, 8);
        let got: Vec<(u32, &str)> = k.iter().map(|c| (c.town.0, c.template.as_str())).collect();
        // Hotter first; no third flood; town 1 once.
        assert_eq!(
            got,
            vec![(1, "arc.flood"), (2, "arc.flood"), (4, "arc.budget")]
        );
        assert_eq!(keep(k, 1).len(), 1);
    }

    fn scored(c: Candidate, total: f64, escalates: bool, second: bool) -> Auditioned {
        let t = Trace::default();
        let fork = |kind| Fork {
            kind,
            trace: t.clone(),
            vector: Vector {
                jobs: 0.0,
                homes: 0.0,
                away: 0.0,
                gov_approval: 0.0,
                player_approval: 0.0,
                opinions: Vec::new(),
                treasury: 0.0,
            },
            horizon_turns: 0,
            days: 0,
            state_hash: String::new(),
        };
        let mut forks = vec![fork(Kind::Passive)];
        if second {
            forks.push(fork(Kind::Engaged));
            forks.push(fork(Kind::Contrarian));
        }
        let mut s = Score::of(&c, None, &forks).unwrap();
        s.total = total;
        s.escalates = escalates;
        Auditioned {
            candidate: c,
            arrival: Arrival {
                run: Some(super::super::ArcId(1)),
                post: None,
                stands: false,
                opens: mandate_core::SimDate(0),
                day: mandate_core::SimDate(0),
                first_beat: true,
                args: Args::new(),
                cast: Vec::new(),
                picture: None,
                secret: None,
                hidden: false,
            },
            forks,
            score: Some(s),
            error: None,
        }
    }

    #[test]
    fn the_draft_is_the_best_that_escalate_one_a_template_with_a_standing_arc() {
        let p = Params::for_size(SizeClass::Small);
        let all = vec![
            scored(cand(1, "arc.flood", 1, true, 1.0), 0.9, true, true),
            scored(cand(2, "arc.flood", 1, true, 1.0), 0.8, true, true),
            scored(cand(3, "arc.plant", 2, true, 1.0), 0.7, true, true),
            scored(cand(4, "arc.rival", 3, true, 1.0), 0.95, false, true),
            scored(cand(5, "arc.favour", 4, true, 1.0), 0.6, true, true),
            scored(cand(6, "arc.budget", 0, false, 1.0), 0.5, true, true),
            scored(cand(7, "arc.other", 5, true, 1.0), 0.99, true, false),
        ];
        // The rival never escalated; the other had no second pass; one
        // flood; the budget round takes the last place from the favour.
        assert_eq!(choose(&all, &p), vec![0, 2, 5]);
        // Without a standing arc that qualifies, the best three.
        assert_eq!(choose(&all[..5], &p), vec![0, 2, 4]);
    }

    /// The owner's rule (2026-11-26): the budget round only when nothing
    /// better qualifies. A last resort never outranks another opening, nor
    /// takes the standing arc's place; it fills the draft when the others
    /// cannot, and then by its own score.
    #[test]
    fn a_last_resort_is_drafted_only_when_nothing_better_qualifies() {
        let p = Params::for_size(SizeClass::Small);
        let last = |town, total| {
            let mut c = cand(town, "arc.budget", 0, false, 1.0);
            c.last_resort = true;
            scored(c, total, true, true)
        };
        let all = vec![
            last(1, 0.99),
            scored(cand(2, "arc.zoning", 1, true, 1.0), 0.6, true, true),
            scored(cand(3, "arc.zoning", 1, true, 1.0), 0.5, true, true),
            scored(cand(4, "arc.plant", 2, true, 1.0), 0.4, true, true),
            last(5, 0.95),
        ];
        // Best by score is the budget round, but two other templates
        // qualify: they come first, and the budget round fills the third
        // place (a second zoning fight never does).
        assert_eq!(choose(&all, &p), vec![1, 3, 0]);
        // One other template: it and the best budget round, no repeat.
        assert_eq!(choose(&all[..3], &p), vec![1, 0]);
        // A third template that never built is taken only once the rest
        // are: relaxed last.
        let mut idle = all[..3].to_vec();
        idle.push(scored(cand(9, "arc.flood", 4, true, 1.0), 0.9, false, true));
        assert_eq!(choose(&idle, &p), vec![1, 0, 3]);
        // Without the flag it would lead the draft by its score.
        let mut plain = all.clone();
        plain[0].candidate.last_resort = false;
        assert_eq!(choose(&plain, &p), vec![0, 1, 3]);
        // A standing arc that is no last resort still takes the last place.
        let mut with_rival = all.clone();
        with_rival.push(scored(cand(6, "arc.flood", 4, true, 1.0), 0.3, true, true));
        with_rival.push(scored(cand(7, "arc.rival", 3, false, 1.0), 0.1, true, true));
        assert_eq!(choose(&with_rival, &p), vec![1, 3, 6]);
        // Only last resorts of one template: one of them, never a repeat.
        assert_eq!(choose(&[last(1, 0.5), last(2, 0.7)], &p), vec![1]);
    }

    /// The owner's rule (2026-11-30): never two of one template; a draft of
    /// two rather than a repeat.
    #[test]
    fn a_draft_never_repeats_a_template() {
        let p = Params::for_size(SizeClass::Small);
        let all = vec![
            scored(cand(1, "arc.zoning", 1, true, 1.0), 0.9, true, true),
            scored(cand(2, "arc.zoning", 1, true, 1.0), 0.8, true, true),
            scored(cand(3, "arc.zoning", 1, true, 1.0), 0.7, true, true),
            scored(cand(4, "arc.plant", 2, true, 1.0), 0.1, true, true),
        ];
        assert_eq!(choose(&all, &p), vec![0, 3]);
        assert_eq!(choose(&all[..3], &p), vec![0]);
        // Without a second pass and unbuilt, a third template still fills
        // the draft, after the others.
        let mut more = all.clone();
        more.push(scored(
            cand(5, "arc.flood", 4, true, 1.0),
            0.95,
            false,
            false,
        ));
        assert_eq!(choose(&more, &p), vec![0, 3, 4]);
    }

    /// The owner's rule (2026-12-01): always three different openings. Two
    /// papers about building homes are one story told twice: a draft
    /// holds one of a kind while three kinds qualify, reaching past a
    /// better-scored second of a kind (and past an opening that never
    /// built) first; a kind twice only when no third kind is kept, and
    /// then the qualified first.
    #[test]
    fn a_draft_holds_one_opening_of_a_kind() {
        let p = Params::for_size(SizeClass::Small);
        let housing = |town, t, total, built| {
            scored(
                of_kind(cand(town, t, 1, true, 1.0), "housing"),
                total,
                built,
                true,
            )
        };
        let all = vec![
            housing(1, "arc.zoning", 0.9, true),
            housing(2, "arc.developer", 0.85, true),
            scored(
                of_kind(cand(3, "arc.institution", 2, true, 1.0), "budget"),
                0.5,
                true,
                true,
            ),
            scored(
                of_kind(cand(4, "arc.water", 3, true, 1.0), "hazard"),
                0.3,
                false,
                false,
            ),
        ];
        // By template alone: zoning, the developer, the institution.
        assert_eq!(choose(&all, &p), vec![0, 2, 3]);
        let draft = |openings: Vec<usize>| Draft {
            months_ahead: 0,
            opens: mandate_core::SimDate(0),
            found: all.len(),
            auditioned: all.clone(),
            openings,
            challenger: None,
            forks: 0,
            fork_days: 0,
        };
        assert_eq!(kinds_repeated(&draft(choose(&all, &p))), 0);
        // Two kinds only: the second of a kind is the last resort, the
        // better of the two housing stories leading.
        let two = &all[..3];
        assert_eq!(choose(two, &p), vec![0, 2, 1]);
        assert_eq!(kinds_repeated(&draft(choose(two, &p))), 1);
        // A kind twice, a template never.
        let mut same = all[..3].to_vec();
        same[1] = housing(2, "arc.zoning", 0.85, true);
        assert_eq!(choose(&same, &p), vec![0, 2]);
    }

    /// More kinds qualify than the second pass plays: which it plays is a
    /// keyed draw by quality, so the one that leads by a hair is not in
    /// every draft (the institution, in 15 of 19 before, 2026-12-01).
    #[test]
    fn the_kinds_are_drawn_by_their_quality_when_more_qualify_than_fit() {
        let best = [(0, 0.4), (1, 0.3), (2, 0.3), (3, 0.0)];
        let key = |k: u64| mandate_core::rng::keyed(7, Stream::Misc, &[KEY_DRAFT, k]);
        let draw = |k: u64| draw_kinds(&best, 2, &mut key(k));
        // All when they fit, as they were.
        assert_eq!(draw_kinds(&best[..2], 2, &mut key(0)), vec![0, 1]);
        let mut counts = [0; 4];
        for k in 0..400 {
            let d = draw(k);
            // The same key, the same draw; in `best`'s order.
            assert_eq!(d, draw(k));
            assert_eq!(d.len(), 2);
            assert!(d.windows(2).all(|w| w[0] < w[1]), "{d:?}");
            for i in d {
                counts[i] += 1;
            }
        }
        // Never the weightless while anything weighs; the leader in the
        // most draws and not in all.
        assert_eq!(counts[3], 0, "{counts:?}");
        assert!(
            counts[0] < 400 && counts[0] > counts[1].max(counts[2]),
            "{counts:?}"
        );
        assert!(counts[1] > 150 && counts[2] > 150, "{counts:?}");
        // Nothing weighs: the first.
        let none = [(5, 0.0), (6, 0.0), (7, 0.0)];
        assert_eq!(draw_kinds(&none, 1, &mut key(1)), vec![5]);
    }

    #[test]
    fn escalation_needs_a_run_that_moved_or_heated() {
        let mut t = Trace::default();
        assert!(!escalates(None, &t));
        t.run = Some(1);
        t.peak_heat = 0.0;
        assert!(!escalates(None, &t));
        t.peak_heat = 0.2;
        assert!(escalates(None, &t));
    }
}
