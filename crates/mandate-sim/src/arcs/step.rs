//! The arcs' step (STAGED_ARCS §4.2): raise and cast new runs in the focus
//! jurisdictions; for each run in id order, apply the stage's rise and the
//! heat floor, settle what its decisions and asks came to, offer the
//! stage's beats (a decision, an ask, a story, a cast person's move), then
//! take the first edge that holds. It reads through `Reads`, writes
//! [`ArcsState`], and posts effect requests and events.
//!
//! A decision beat is asked of the director by listing it in the run's
//! `open`: the director presents it within its budgets
//! (`narrative::offered`), and the run reads the answer from the decision
//! that names it. An ask beat is a request to the asks (`OfferAsk`).
//!
//! It runs early in the day (the NPC actions phase), so everything a run
//! asks of another domain is applied by that domain's own system the same
//! day, and nothing waits outside the state between advances.

use super::effects::{self, post};
use super::{
    ArcCooldown, ArcId, ArcRef, ArcRun, ArcTurn, ArcsState, BeatRef, EXIT_REMOVED, beat_of, cast,
    exchange,
};
use crate::asks::AskStatus;
use crate::condition::{Args, Ctx};
use crate::events::{EventId, EventKind};
use crate::narrative::cast::View;
use crate::narrative::{CastEntry, DecisionStatus};
use crate::scheduler::{Effect, Outs, Reads, Request};
use crate::spine::{Cause, Causes, Link, PlayerAct, Pressure, Process, Thread};
use crate::state::GamePhase;
use crate::world::Jurisdiction;
use mandate_content::Condition;
use mandate_content::arcs::{ArcBeat, ArcDef, BeatKind, GatedEffect, StageDef};
use mandate_core::math::PortableFloat;
use mandate_core::{Cadence, SimDate, Stream};

/// The evaluator's context for a run: its jurisdiction, its people as
/// slots, its marks, heat and days. No whole state: the arcs' conditions
/// are decided inside the simulation.
pub(crate) fn context<'a>(v: &'a View<'a>, run: &'a ArcRun, people: &'a [CastEntry]) -> Ctx<'a> {
    let mut cx = Ctx::new(v, None, Some(run.at));
    cx.cast = people;
    cx.arc = Some(run);
    cx
}

/// Do all these conditions hold for the run now?
pub(crate) fn holds(v: &View<'_>, run: &ArcRun, people: &[CastEntry], cs: &[Condition]) -> bool {
    if cs.is_empty() {
        return true;
    }
    let cx = context(v, run, people);
    crate::condition::all_hold(&cx, cs, &mut Args::new())
}

/// The step runs while there is a player, play is on, and there is
/// something to do: arc content to raise, or a run in progress (one whose
/// template an update removed ends at its next step, even when the pack
/// has no arc left).
fn active(a: &ArcsState, r: &Reads<'_>) -> bool {
    (!r.content.arcs.is_empty() || !a.runs.is_empty())
        && r.player.is_some()
        && r.calendar.phase != GamePhase::BurnIn
}

/// Arcs domain, NPC actions phase, daily: requests held for a monthly
/// applier go out as the month turns, and a run whose clock runs out today
/// takes its edge today.
pub fn daily(a: &mut ArcsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    if !a.deferred.is_empty() {
        // Held for a monthly applier: as the month turns; held a day for
        // politics (a player's beat): today.
        let month = Cadence::Monthly.hits(r.date);
        let (now, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut a.deferred)
            .into_iter()
            .partition(|q| month || super::effects::next_day(&q.effect));
        a.deferred = keep;
        for q in now {
            out.effects.push_request(q);
        }
    }
    verb_scenes(a, r, out);
    // The opening the player chose (`arcs::opening`): raised today, so its
    // first stage's beats are on offer on turn 1.
    let opens = out.take(|e| matches!(e, Effect::OpenArc { .. }));
    if !opens.is_empty() && active(a, r) {
        let pol = r.politics();
        let mut v = View::new(r, pol);
        v.recent = recent(a, r);
        for q in opens {
            if let Effect::OpenArc { template, at } = q.effect
                && let Some(def) = r.content.arc(&template)
                && v.player().is_some_and(|p| p.focus().contains(&at))
            {
                raise_one(a, &v, out, at, def, How::Opening);
            }
        }
    }
    if !active(a, r) || Cadence::Weekly.hits(r.date) {
        return;
    }
    // The voters decided yesterday (elections are counted after the arcs'
    // step of the day): every run reads its edges now, so one the race
    // ends ("the rival": won or lost) ends the morning after, not at the
    // week's step, past the turn the player reads it in (playtest
    // 2026-12-15: the rival stayed "underway" after election night).
    let decided = r
        .politics()
        .elections
        .last_election
        .is_some_and(|d| d.add_days(1) == r.date);
    // A clock that runs out today; a scene left open as the turn ended.
    if decided
        || a.runs
            .iter()
            .any(|x| x.clock == Some(r.date) || x.exchange.is_some())
    {
        run_all(a, r, out, false, decided);
    }
}

/// Scenes a verb opened (EXCHANGE_SCENES §17): one left under way as the
/// turn ended forfeits its rounds left, as an arc's does (a scene never
/// spans a turn), and the finished beyond [`super::SCENES_KEPT`] are let
/// go, oldest first.
fn verb_scenes(a: &mut ArcsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    use exchange::play;
    if r.player.is_some() && a.scenes.iter().any(|x| x.exchange.is_some()) {
        let pol = r.politics();
        let v = View::new(r, pol);
        let today = r.date;
        for i in 0..a.scenes.len() {
            let Some(mut xs) = a.scenes[i].exchange.take() else {
                continue;
            };
            let mut run = a.scenes[i].clone();
            if let Some(sc) = exchange::scene(r.content, &run, &xs.beat) {
                let planned = play::plan(&v, out.events, &sc, &mut run, &mut xs, false);
                let (requests, ev) =
                    play::commit(planned, &sc, &mut run, xs, today, &mut |kind, causes| {
                        out.events.record(today, kind, causes)
                    });
                post(out, &mut a.deferred, requests, Cause::caused_by(ev));
            }
            a.scenes[i] = run;
        }
    }
    let mut done = a.scenes.iter().filter(|x| x.exchange.is_none()).count();
    while done > super::SCENES_KEPT {
        let Some(i) = a.scenes.iter().position(|x| x.exchange.is_none()) else {
            break;
        };
        a.scenes.remove(i);
        done -= 1;
    }
}

/// People cast lately, whom a run's draw leans away from (small notes 7).
fn recent(a: &ArcsState, r: &Reads<'_>) -> Vec<crate::characters::CharacterId> {
    let days = r.content.characters.casting.recent_days;
    crate::narrative::cast::recently_cast(Some(a), Some(r.asks()), None, r.date, days)
}

/// Arcs domain, NPC actions phase, weekly.
pub fn weekly(a: &mut ArcsState, r: &Reads<'_>, out: &mut Outs<'_>) {
    if !active(a, r) {
        return;
    }
    run_all(a, r, out, true, false);
    let pol = r.politics();
    let mut v = View::new(r, pol);
    v.recent = recent(a, r);
    raise(a, &v, out);
    a.cooldowns.retain(|c| c.until > r.date);
}

/// `every`: each run reads its edges, whatever its clock (the morning
/// after a vote).
fn run_all(a: &mut ArcsState, r: &Reads<'_>, out: &mut Outs<'_>, weekly: bool, every: bool) {
    let pol = r.politics();
    let v = View::new(r, pol);
    let mut ended: Vec<(usize, String)> = Vec::new();
    for i in 0..a.runs.len() {
        if !weekly && !every && a.runs[i].clock != Some(r.date) && a.runs[i].exchange.is_none() {
            continue;
        }
        // Whose scene this chapter's is (DEC-112): read as each run's turn
        // comes, so one held today is the chapter's.
        let staging = exchange::staging(&a.runs, r.content, v.r.narrative().chapter.as_ref());
        let mut run = a.runs[i].clone();
        if weekly {
            crises_told(&mut run, &a.runs, &v);
        }
        let may_hold = staging.allows(run.id);
        let exit = tick(&mut a.deferred, &mut run, &v, out, weekly, may_hold);
        a.runs[i] = run;
        if let Some(x) = exit {
            ended.push((i, x));
        }
    }
    for (i, exit) in ended.into_iter().rev() {
        let run = a.runs.remove(i);
        end(a, r, run, &exit);
    }
}

/// A run has ended: its cooldown, and its summary.
fn end(a: &mut ArcsState, r: &Reads<'_>, run: ArcRun, exit: &str) {
    let days = r.content.arc(&run.template).map_or(0, |d| d.cooldown_days);
    if days > 0 {
        let c = ArcCooldown {
            template: run.template.clone(),
            at: run.at,
            until: r.date.add_days(days),
        };
        match a
            .cooldowns
            .binary_search_by(|x| (&x.template, x.at).cmp(&(&c.template, c.at)))
        {
            Ok(i) => a.cooldowns[i] = c,
            Err(i) => a.cooldowns.insert(i, c),
        }
    }
    a.retire(run, exit, r.date);
}

/// One run's turn. Returns the exit it reached, if it ended.
fn tick(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    v: &View<'_>,
    out: &mut Outs<'_>,
    weekly: bool,
    may_hold: bool,
) -> Option<String> {
    let content = v.content();
    // An update removed the template or the stage: the run ends there.
    let Some(def) = content.arc(&run.template) else {
        return Some(EXIT_REMOVED.to_string());
    };
    let Some(stage) = def.stage(&run.stage) else {
        return Some(EXIT_REMOVED.to_string());
    };
    scenes(deferred, run, def, stage, v, out, may_hold);
    if weekly {
        run.add_heat(stage.rise);
        if let Some(f) = &def.heat.floor
            && let Some(m) = run.at.municipality()
        {
            let floor = crate::concerns::indicator(v.r, m.index(), f.indicator) * f.scale;
            run.heat = run.heat.pmax(floor.clamp(0.0, 1.0) as f32);
        }
        settle(deferred, run, def, v, out);
        offer(deferred, run, def, stage, v, out);
    } else {
        // The clock runs out today: what was answered since the week's
        // step counts before the edge is taken.
        settle(deferred, run, def, v, out);
    }
    edges(deferred, run, def, v, out)
}

/// A run's exchange scenes (DEC-112; EXCHANGE_SCENES §5.4), before its
/// edges are read:
///
/// - one begun and left open as the turn ended forfeits its rounds left
///   (a scene never spans a turn);
/// - one whose day has passed without the player is `absent`: every
///   prompt bites in full, the first one cold. An empty chair. A scene
///   that was not this run's to hold this chapter, or that could not be
///   held, passes with nothing.
///
/// Beats write: the result's requests go to their owners with the closing
/// event as their cause, and the outcome's marks are on the run when the
/// edges are read.
fn scenes(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    def: &ArcDef,
    stage: &StageDef,
    v: &View<'_>,
    out: &mut Outs<'_>,
    may_hold: bool,
) {
    use exchange::play;
    let today = v.date();
    let mut end = |run: &mut ArcRun,
                   sc: &exchange::Scene<'_>,
                   mut xs: exchange::ArcExchangeState,
                   absent: bool,
                   out: &mut Outs<'_>| {
        let planned = play::plan(v, out.events, sc, run, &mut xs, absent);
        let (requests, ev) = play::commit(planned, sc, run, xs, today, &mut |kind, causes| {
            out.events.record(today, kind, causes)
        });
        post(out, deferred, requests, Cause::caused_by(ev));
    };
    if let Some(xs) = run.exchange.take() {
        if let Some(sc) = exchange::scene(v.content(), run, &xs.beat) {
            end(run, &sc, xs, false, out);
        }
        return;
    }
    if !exchange::day_passed(run, today) {
        return;
    }
    for beat in &stage.beats {
        if !matches!(beat.kind, BeatKind::Exchange(_)) {
            continue;
        }
        let b = BeatRef::new(&stage.id, &beat.id);
        if run.is_done(&b) {
            continue;
        }
        let Some(sc) = exchange::scene(v.content(), run, &b) else {
            continue;
        };
        let expected =
            may_hold && player_active(v) && available(v, run, &run.narrative_cast(), stage, beat);
        let chair = expected
            .then(|| play::empty_chair(v, out.events, &sc, run))
            .flatten();
        match chair {
            Some(xs) => end(run, &sc, xs, true, out),
            // Nobody was expected: its day passes with nothing, and it is
            // not held later.
            None => run.mark_done(b, today),
        }
    }
    let _ = def;
}

/// Take edges until none holds (a stage's edges are checked on entry too).
fn edges(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    def: &ArcDef,
    v: &View<'_>,
    out: &mut Outs<'_>,
) -> Option<String> {
    let today = v.date();
    let mut moved = false;
    for _ in 0..=def.stages.len() {
        let Some(stage) = def.stage(&run.stage) else {
            break;
        };
        let people = run.narrative_cast();
        let days = run.days_in_stage(today);
        let young = too_young(v, run);
        let next = stage.next.iter().find(|e| {
            days >= e.after_days
                && !(young && !e.immediate && def.stage(&e.to).is_some_and(|t| t.exit.is_some()))
                && e.clock_within_days
                    .is_none_or(|d| run.clock.is_some_and(|c| today.add_days(d) >= c))
                && holds(v, run, &people, &e.when)
        });
        let Some((edge, to)) = next.and_then(|e| Some((e, def.stage(&e.to)?))) else {
            break;
        };
        let law = law_behind(v, out.events, run.at, &edge.when);
        if let Some(exit) = enter(deferred, run, def, to, v, out, law) {
            return Some(exit);
        }
        moved = true;
    }
    // The stage the run came to rest in offers its beats the same day (a
    // stage passed through on the way offers none).
    if moved && let Some(stage) = def.stage(&run.stage) {
        offer(deferred, run, def, stage, v, out);
    }
    None
}

/// A run too young to end (STAGED_ARCS correction 30): live no more than
/// `director.arc_least_turns` turns of today's length. Its edges to an
/// exit wait (one marked `immediate` aside), so a story is on offer for a
/// turn the player can act in, and still there on the next, before it
/// ends: the opening the player chose, and any run, however its first
/// stage's edges stand on the day it is raised or a first lever lands.
fn too_young(v: &View<'_>, run: &ArcRun) -> bool {
    let turns = u32::from(v.content().director.arc_least_turns);
    let today = v.date();
    turns > 0
        && today >= run.started
        && run.started.days_until(today)
            <= turns * crate::characters::routines::turn_days_in(v.r.calendar.phase, v.content())
}

/// The enactment of the law a `law_in_force` edge read, if the log still
/// holds it: the stage it moves the run to names it as a cause, so the Why
/// panel says which law moved the matter on (a top-level condition only).
fn law_behind(
    v: &View<'_>,
    log: &crate::events::EventLog,
    at: Jurisdiction,
    when: &[Condition],
) -> Option<EventId> {
    // A treasury's step (DEC-115): its latest news, which names the bills
    // that took the money.
    if when.iter().any(|c| matches!(c, Condition::Fiscal { .. })) {
        let found = fiscal_behind(log, at);
        if found.is_some() {
            return found;
        }
    }
    let m = at.municipality()?.0;
    let templates: Vec<&String> = when
        .iter()
        .filter_map(|c| match c {
            Condition::LawInForce {
                templates,
                absent: false,
            } => Some(templates),
            _ => None,
        })
        .flatten()
        .collect();
    if templates.is_empty() {
        return None;
    }
    let laws: Vec<u32> =
        v.r.policy()
            .in_municipality(m)
            .filter(|p| p.active() && templates.contains(&&p.template))
            .map(|p| p.id.0)
            .collect();
    log.iter().rev().find_map(|e| match &e.kind {
        EventKind::PolicyEnacted { policy, .. } if laws.contains(policy) => Some(e.id),
        _ => None,
    })
}

/// A treasury's latest news at a jurisdiction (DEC-115), within two years.
fn fiscal_behind(log: &crate::events::EventLog, at: Jurisdiction) -> Option<EventId> {
    let last = log.iter().last()?.date;
    log.iter()
        .rev()
        .take_while(|e| e.date.days_until(last) <= 730)
        .find(|e| matches!(&e.kind, EventKind::Fiscal { at: x, .. } if *x == at))
        .map(|e| e.id)
}

/// Enter a stage: its clock, its event with the facts as they are, its
/// entry effects. An exit ends the run: its event closes the thread and
/// its effects go to their owners. `law`: the enactment the edge read.
fn enter(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    def: &ArcDef,
    stage: &StageDef,
    v: &View<'_>,
    out: &mut Outs<'_>,
    law: Option<EventId>,
) -> Option<String> {
    let today = v.date();
    run.stage = stage.id.clone();
    run.since = today;
    if stage.climax && run.turn.is_none() {
        run.turn = Some(ArcTurn {
            stage: stage.id.clone(),
            on: today,
        });
    }
    if let Some(c) = &stage.clock {
        let mut draw = mandate_core::rng::keyed(
            v.r.meta.seed,
            Stream::Misc,
            &[
                super::KEY_CLOCK,
                run.id.0 as u64,
                mandate_core::hash::derive_u64(&stage.id, &[]),
            ],
        );
        // The dates the content allows: so many days from today, so many
        // before the jurisdiction's budget year turns, or where the two
        // overlap (else the first day `days` allows).
        let by_days = c
            .days
            .map(|[lo, hi]| (today.add_days(lo), today.add_days(hi)));
        let by_year = c.before_budget_year.map(|[least, most]| {
            let turns = crate::finance::budget_year_turns(run.at, today);
            let hi = SimDate(turns.0.saturating_sub(least)).max(today.add_days(1));
            let lo = SimDate(turns.0.saturating_sub(most)).max(today.add_days(1));
            (lo.min(hi), hi)
        });
        let range = match (by_days, by_year) {
            (Some((a, b)), Some((c, d))) => {
                let (lo, hi) = (a.max(c), b.min(d));
                Some(if lo <= hi { (lo, hi) } else { (a, a) })
            }
            (x, y) => x.or(y),
        };
        match range {
            // A director-owned clock (DEC-033 B): inside the content's
            // range, and where the chapter wants its turn if it can be.
            Some((lo, hi)) if c.placed => {
                let lead = def
                    .stages
                    .iter()
                    .flat_map(|s| s.next.iter())
                    .filter(|e| def.stage(&e.to).is_some_and(|t| t.climax))
                    .filter_map(|e| e.clock_within_days)
                    .max()
                    .unwrap_or(0);
                let (date, placed) =
                    crate::narrative::director::place_clock(v, lo, hi, lead, draw.next_f64());
                run.clock = Some(date);
                if placed {
                    out.events.record(
                        today,
                        EventKind::DirectorIntervention {
                            lever: "arc_clock".into(),
                            municipality: run
                                .at
                                .municipality()
                                .map(|m| m.0)
                                .or(v.town())
                                .unwrap_or(0),
                        },
                        Cause::Process(Process::Director),
                    );
                }
            }
            Some((lo, hi)) => {
                let d = draw.range_i64(
                    i64::from(today.days_until(lo)),
                    i64::from(today.days_until(hi)),
                );
                run.clock = Some(today.add_days(d as u32));
            }
            None => {}
        }
        // A scene is on offer for at least one turn the player can act in
        // (X3: a meeting of 7 to 14 days could open and close between two
        // fortnight turns, never offered): its clock, the night after its
        // last day, is never sooner than a turn's length from today,
        // whatever the content's range (`exchange-window-short` warns).
        let scene = stage
            .beats
            .iter()
            .any(|b| matches!(b.kind, BeatKind::Exchange(_)));
        if scene && let Some(c) = run.clock {
            let turn = crate::characters::routines::turn_days_in(v.r.calendar.phase, v.content());
            run.clock = Some(c.max(today.add_days(turn)));
        }
    }
    let mut facts = cast::facts(v, def, run);
    // The crisis the run told, on its ending (the career card's; the
    // Legacy record keeps the event).
    if stage.exit.is_some()
        && let Some(k) = run
            .marks
            .iter()
            .find(|m| v.content().crises.iter().any(|c| c.id == **m))
        && let Err(i) = facts.binary_search_by(|(f, _)| f.as_str().cmp(CRISIS_TOLD))
    {
        facts.insert(i, (CRISIS_TOLD.to_string(), k.clone()));
    }
    let (kind, list): (EventKind, &[GatedEffect]) = match &stage.exit {
        None => (
            EventKind::ArcStage {
                arc: run.id.0,
                template: def.id.clone(),
                stage: stage.id.clone(),
                at: run.at,
                facts,
            },
            &stage.enter,
        ),
        Some(x) => (
            EventKind::ArcEnded {
                arc: run.id.0,
                template: def.id.clone(),
                exit: stage.id.clone(),
                at: run.at,
                facts,
            },
            &x.effects,
        ),
    };
    // The edge's rule fired; the log links it to the run's last event, and
    // to the law it read.
    let mut causes = crate::spine::Causes::from(Cause::Process(Process::Arcs));
    if let Some(id) = law {
        causes = causes.and(Cause::caused_by(id));
    }
    let ev = out.events.record(today, kind, causes);
    let asked = effects::resolve(v, run, list);
    run.add_heat(asked.heat);
    post(out, deferred, asked.requests, Cause::caused_by(ev));
    stage.exit.as_ref().map(|_| stage.id.clone())
}

/// What doing a beat does to the run: an outcome of its own first (an
/// option's, a reply's: a mark, heat, effects), then, if the beat itself
/// was done (`full`), its mark, relief and effects. Returns the requests
/// for other domains.
pub(crate) fn complete(
    v: &View<'_>,
    run: &mut ArcRun,
    beat: &ArcBeat,
    own: Option<(Option<&str>, f32, &[GatedEffect])>,
    full: bool,
) -> Vec<Effect> {
    let mut requests = Vec::new();
    if let Some((sets, heat, list)) = own {
        if let Some(m) = sets {
            run.set_mark(m);
        }
        run.add_heat(heat);
        let asked = effects::resolve(v, run, list);
        run.add_heat(asked.heat);
        requests.extend(asked.requests);
    }
    if full {
        if let Some(m) = &beat.sets {
            run.set_mark(m);
        }
        run.add_heat(-beat.relief);
        let asked = effects::resolve(v, run, &beat.effects);
        run.add_heat(asked.heat);
        requests.extend(asked.requests);
    }
    requests
}

/// The event of a beat (it notes the run's thread), with the facts as
/// they are.
pub(crate) fn beat_event(
    v: &View<'_>,
    run: &ArcRun,
    def: &ArcDef,
    b: &BeatRef,
    kind: &str,
    ok: bool,
) -> EventKind {
    EventKind::ArcBeat {
        facts: cast::facts(v, def, run),
        arc: run.id.0,
        template: def.id.clone(),
        stage: b.stage.clone(),
        beat: b.beat.clone(),
        at: run.at,
        kind: kind.to_string(),
        ok,
    }
}

/// What the run's open decisions and asks came to.
fn settle(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    def: &ArcDef,
    v: &View<'_>,
    out: &mut Outs<'_>,
) {
    let today = v.date();
    for b in run.open.clone() {
        let Some((_, beat)) = beat_of(def, &b) else {
            run.open.retain(|x| x != &b);
            continue;
        };
        let aref = ArcRef {
            run: run.id,
            beat: b.clone(),
        };
        match &beat.kind {
            BeatKind::Decision { on, .. } => {
                let found =
                    v.r.narrative()
                        .decisions
                        .iter()
                        .find(|d| d.arc.as_ref() == Some(&aref));
                let Some(d) = found else {
                    // Not presented yet (the director's timing), or gone
                    // from the history: it stays asked while its stage
                    // lasts.
                    if run.stage != b.stage || !player_active(v) {
                        run.open.retain(|x| x != &b);
                    }
                    continue;
                };
                match d.status {
                    DecisionStatus::Pending => {}
                    DecisionStatus::Lapsed => run.mark_done(b, today),
                    DecisionStatus::Answered | DecisionStatus::Defaulted => {
                        let option = d
                            .resolution
                            .as_ref()
                            .map(|x| x.option.as_str())
                            .unwrap_or_default();
                        let answered = d.status == DecisionStatus::Answered;
                        let own = on
                            .get(option)
                            .map(|o| (o.sets.as_deref(), o.heat, o.effects.as_slice()));
                        // The answer (or the default: the player let it
                        // pass) led here.
                        let cause = Cause::event_or(
                            out.events.head(Thread::Decision(d.id.0)),
                            Link::Caused,
                            Cause::Player(if answered {
                                PlayerAct::Answer
                            } else {
                                PlayerAct::LetPass
                            }),
                        );
                        let ev = out.events.record(
                            today,
                            beat_event(v, run, def, &b, "decision", answered),
                            cause,
                        );
                        let reqs = complete(v, run, beat, own, answered);
                        run.mark_done(b, today);
                        post(out, deferred, reqs, Cause::caused_by(ev));
                    }
                }
            }
            BeatKind::Ask { .. } => {
                let found =
                    v.r.asks()
                        .asks
                        .iter()
                        .find(|x| x.arc.as_ref() == Some(&aref));
                let Some(ask) = found else {
                    reoffer(deferred, run, &b, beat, v, out);
                    continue;
                };
                let kept = match ask.status {
                    AskStatus::Offered | AskStatus::Accepted { .. } => continue,
                    AskStatus::Kept { .. } => true,
                    AskStatus::Broken { .. }
                    | AskStatus::Declined { .. }
                    | AskStatus::Void { .. } => false,
                };
                let cause = Cause::event_or(
                    out.events.head(Thread::Ask(ask.id.0)),
                    Link::Caused,
                    Cause::Process(Process::Asks),
                );
                let ev = out
                    .events
                    .record(today, beat_event(v, run, def, &b, "ask", kept), cause);
                let reqs = complete(v, run, beat, None, kept);
                run.mark_done(b, today);
                post(out, deferred, reqs, Cause::caused_by(ev));
            }
            _ => run.open.retain(|x| x != &b),
        }
    }
}

/// An open beat nobody took up: ask its owner again while its stage
/// lasts, else let it go.
fn reoffer(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    b: &BeatRef,
    beat: &ArcBeat,
    v: &View<'_>,
    out: &mut Outs<'_>,
) {
    if run.stage != b.stage || !player_active(v) {
        run.open.retain(|x| x != b);
        return;
    }
    if let Some(e) = request_of(run, b, beat) {
        let cause = prompted(out, run.id);
        post(out, deferred, vec![e], cause);
    }
}

fn player_active(v: &View<'_>) -> bool {
    v.player().is_some_and(|p| p.status.active())
}

/// The run's latest event prompted this (a decision, an ask).
fn prompted(out: &Outs<'_>, run: ArcId) -> Cause {
    Cause::event_or(
        out.events.head(Thread::Arc(run.0)),
        Link::Prompted,
        Cause::Process(Process::Arcs),
    )
}

/// The request that offers an ask beat with the run's cast.
fn request_of(run: &ArcRun, b: &BeatRef, beat: &ArcBeat) -> Option<Effect> {
    let arc = ArcRef {
        run: run.id,
        beat: b.clone(),
    };
    match &beat.kind {
        BeatKind::Ask { template, asker } => Some(Effect::OfferAsk {
            template: template.clone(),
            asker: run.person(asker)?,
            cast: run.narrative_cast(),
            arc,
        }),
        _ => None,
    }
}

/// The roles a beat needs are cast (an optional role may be empty).
pub(crate) fn roles_cast(run: &ArcRun, beat: &ArcBeat) -> bool {
    let role = match &beat.kind {
        BeatKind::Ask { asker, .. } => asker,
        BeatKind::Talk { with, .. } => with,
        BeatKind::Visit { at, .. } => at,
        BeatKind::Move { actor, .. } => actor,
        // A scene needs its place and whoever is across from the player.
        BeatKind::Exchange(x) => {
            return run.actor(&x.at).is_some() && run.person(&x.sides.other).is_some();
        }
        BeatKind::Decision { .. } | BeatKind::Press { .. } | BeatKind::Heard { .. } => return true,
    };
    run.actor(role).is_some()
}

/// A beat is on offer: of the current stage, not done (unless it repeats),
/// its roles cast and its conditions holding, and not readying the player
/// for a scene of the stage that is already over.
pub(crate) fn available(
    v: &View<'_>,
    run: &ArcRun,
    people: &[CastEntry],
    stage: &StageDef,
    beat: &ArcBeat,
) -> bool {
    let b = BeatRef::new(&stage.id, &beat.id);
    run.stage == stage.id
        && !(beat.once && run.is_done(&b))
        && !prepares_for_past_scene(run, stage, beat)
        && roles_cast(run, beat)
        && holds(v, run, people, &beat.when)
}

/// The beat sets only a `prep` mark of a scene in its stage, and that scene
/// is over (played, or its day passed with the player away): there is
/// nothing left to get ready for, so it leaves Needs you.
fn prepares_for_past_scene(run: &ArcRun, stage: &StageDef, beat: &ArcBeat) -> bool {
    let Some(mark) = beat.sets.as_deref() else {
        return false;
    };
    stage.beats.iter().any(|x| match &x.kind {
        BeatKind::Exchange(def) => {
            def.prep.iter().any(|p| p.mark == mark) && run.is_done(&BeatRef::new(&stage.id, &x.id))
        }
        _ => false,
    })
}

/// The chance a cast person makes their move this week: the beat's weight,
/// more for the bold, less for someone who thinks well of the player (a
/// cultivated ally moves later; an enemy moves first).
pub fn move_chance(v: &View<'_>, run: &ArcRun, actor: &str, weight: f32) -> f64 {
    let Some(id) = run.person(actor) else {
        return 0.0;
    };
    let bold = crate::characters::profile(v.pol, v.r.world, id)
        .map_or(0.5, |p| f64::from(p.personality.boldness));
    let opinion = v.me().map_or(0.0, |me| {
        f64::from(crate::characters::opinion(v.pol, id, me))
    });
    (f64::from(weight) * (0.5 + bold) * (1.0 - opinion / 200.0)).clamp(0.0, 1.0)
}

/// Offer the stage's beats: open its decisions and asks, run its stories,
/// draw its moves. A visit, a choice or an overheard line is there for the
/// player while the stage lasts; nothing is done about it here.
fn offer(
    deferred: &mut Vec<Request>,
    run: &mut ArcRun,
    def: &ArcDef,
    stage: &StageDef,
    v: &View<'_>,
    out: &mut Outs<'_>,
) {
    let today = v.date();
    let people = run.narrative_cast();
    for beat in &stage.beats {
        let b = BeatRef::new(&stage.id, &beat.id);
        if run.is_done(&b) || run.open.contains(&b) || !available(v, run, &people, stage, beat) {
            continue;
        }
        match &beat.kind {
            // Asked of the director, who presents it (`narrative::offered`).
            BeatKind::Decision { .. } => {
                if player_active(v) {
                    run.open.push(b);
                }
            }
            BeatKind::Ask { .. } => {
                // Nothing is put to a player who cannot act (prison).
                if !player_active(v) {
                    continue;
                }
                if let Some(e) = request_of(run, &b, beat) {
                    let cause = prompted(out, run.id);
                    post(out, deferred, vec![e], cause);
                    run.open.push(b);
                }
            }
            BeatKind::Press { .. } => {
                let ev = out.events.record(
                    today,
                    beat_event(v, run, def, &b, "press", true),
                    Cause::Process(Process::Arcs),
                );
                let reqs = complete(v, run, beat, None, true);
                run.mark_done(b, today);
                post(out, deferred, reqs, Cause::caused_by(ev));
            }
            BeatKind::Move { actor, weight, .. } => {
                let p = move_chance(v, run, actor, *weight);
                let fires = mandate_core::rng::keyed(
                    v.r.meta.seed,
                    Stream::Misc,
                    &[
                        super::KEY_MOVE,
                        run.id.0 as u64,
                        mandate_core::hash::derive_u64(&b.key(), &[]),
                        today.0 as u64,
                    ],
                )
                .chance(p);
                if !fires {
                    continue;
                }
                // Someone chose to (their own agency).
                let cause = run
                    .person(actor)
                    .map_or(Cause::Process(Process::Arcs), Cause::Actor);
                let ev = out
                    .events
                    .record(today, beat_event(v, run, def, &b, "move", true), cause);
                let reqs = complete(v, run, beat, None, true);
                run.mark_done(b, today);
                post(out, deferred, reqs, Cause::caused_by(ev));
            }
            // There for the player while the stage lasts (a scene: until
            // its day); nothing is done about it here.
            BeatKind::Talk { .. }
            | BeatKind::Visit { .. }
            | BeatKind::Heard { .. }
            | BeatKind::Exchange(_) => {}
        }
    }
}

/// The event that made a template's `raise` true at a jurisdiction: the
/// latest disaster (of the hazard) or plant closure there that one of its
/// conditions reads. `None` when its conditions read no event.
fn root_event(
    log: &crate::events::EventLog,
    at: Jurisdiction,
    raise: &[Condition],
    today: SimDate,
) -> Option<(EventId, SimDate)> {
    let mut all = Vec::new();
    mandate_content::condition::walk(raise, &mut all);
    // A treasury's step (DEC-115): its latest news, any tier.
    if all.iter().any(|c| matches!(c, Condition::Fiscal { .. }))
        && let Some(id) = fiscal_behind(log, at)
        && let Some(e) = log.get(id)
    {
        return Some((e.id, e.date));
    }
    // A case in the accounts (`finance::audit`): the day it was found, the
    // case's own latest news (none while nobody has found it).
    if all.iter().any(|c| matches!(c, Condition::Case { .. }))
        && let Some(e) = log
            .iter()
            .rev()
            .take_while(|e| e.date.days_until(today) <= 730)
            .find(|e| {
                matches!(&e.kind, EventKind::Fiscal { at: x, news, .. }
                if *x == at && matches!(news, crate::finance::FiscalNews::Missing))
            })
    {
        return Some((e.id, e.date));
    }
    // A race inside the recount margin (STAGED_ARCS §8 item 11): its
    // result, on election day.
    if all.iter().any(|c| matches!(c, Condition::Recount { .. }))
        && let Some(e) = log
            .iter()
            .rev()
            .take_while(|e| e.date.days_until(today) <= 120)
            .find(|e| {
                matches!(&e.kind, EventKind::RaceDecided { municipality, post: Some(p), .. }
                if *municipality == at.raw() && p.at() == at)
            })
    {
        return Some((e.id, e.date));
    }
    let town = at.municipality()?.0;
    // A spell of heat (STAGED_ARCS §8 item 6): its forecast.
    if all.iter().any(|c| matches!(c, Condition::Heatwave { .. }))
        && let Some(e) = log
            .iter()
            .rev()
            .take_while(|e| e.date.days_until(today) <= 120 || e.date > today)
            .find(|e| {
                matches!(&e.kind, EventKind::HeatForecast { municipality, .. }
                if *municipality == town)
            })
    {
        return Some((e.id, e.date));
    }
    let mut best: Option<(EventId, SimDate)> = None;
    for c in all {
        // A plant's review (DEC-110): the latest step of one in the town
        // (short time, or a notice), within two years.
        if let Condition::Plant { slot: None, .. } = c {
            let found = log
                .iter()
                .rev()
                .take_while(|e| e.date.days_until(today) <= 730 || e.date > today)
                .find(|e| match &e.kind {
                    EventKind::PlantShortTime { municipality, .. }
                    | EventKind::PlantThreatened { municipality, .. } => *municipality == town,
                    _ => false,
                })
                .map(|e| (e.id, e.date));
            if let Some(f) = found
                && best.is_none_or(|b| f.0 > b.0)
            {
                best = Some(f);
            }
            continue;
        }
        let (months, hazard, closure, except) = match c {
            Condition::Disaster {
                within_months,
                hazard,
                except,
            } => (
                *within_months,
                hazard.map(cast::hazard_kind),
                false,
                except.as_slice(),
            ),
            Condition::PlantClosure { within_months } => (*within_months, None, true, &[][..]),
            _ => continue,
        };
        // With `except`, the strike is the latest that damages homes (never
        // a spell of heat or a drought), of a kind no other arc tells.
        let left = |h: crate::environment::HazardKind| {
            except.is_empty()
                || (!matches!(
                    h,
                    crate::environment::HazardKind::Heatwave
                        | crate::environment::HazardKind::Drought
                ) && !except.iter().any(|k| cast::hazard_kind(*k) == h))
        };
        let days = u32::from(months) * 31;
        let found = log
            .iter()
            .rev()
            .take_while(|e| e.date.days_until(today) <= days || e.date > today)
            .find(|e| match &e.kind {
                EventKind::Disaster {
                    municipality,
                    hazard: h,
                    ..
                } => {
                    !closure && *municipality == town && hazard.is_none_or(|k| k == *h) && left(*h)
                }
                EventKind::PlantClosure { municipality, .. } => closure && *municipality == town,
                _ => false,
            })
            .map(|e| (e.id, e.date));
        if let Some(f) = found
            && best.is_none_or(|b| f.0 > b.0)
        {
            best = Some(f);
        }
    }
    best
}

/// The crisis a template's `raise` reads at a town and the day it began,
/// if one of that kind is live there (`crisis` with a `kind`, at any
/// depth; the first that is live).
fn crisis_since<'a>(
    v: &View<'_>,
    at: Jurisdiction,
    raise: &'a [Condition],
) -> Option<(&'a str, SimDate)> {
    let mut all = Vec::new();
    mandate_content::condition::walk(raise, &mut all);
    let town = v.pol.characters.towns.get(at.municipality()?.index())?;
    all.into_iter().find_map(|c| match c {
        Condition::Crisis { kind: Some(k), .. } => town
            .crises
            .iter()
            .find(|x| &x.kind == k)
            .map(|x| (k.as_str(), x.since)),
        _ => None,
    })
}

/// Whether a crisis that began on `since` at `at` is told already: a run
/// of `template`, or of an arc that tells the crisis (`CrisisDef::arcs`),
/// is live there, or ended there on or after that day.
fn crisis_told(
    a: &ArcsState,
    content: &mandate_content::ContentBundle,
    at: Jurisdiction,
    template: &str,
    kind: &str,
    since: SimDate,
) -> bool {
    let tellers = content
        .crises
        .iter()
        .find(|c| c.id == kind)
        .map_or(&[][..], |c| c.arcs.as_slice());
    let tells = |t: &str| t == template || tellers.iter().any(|x| x == t);
    a.at(at).any(|r| tells(&r.template))
        || a.past
            .iter()
            .any(|p| p.at == at && p.ended >= since && tells(&p.template))
}

/// Whether `def`'s raise reads a crisis it tells (`CrisisDef::arcs`) that
/// is live at `at` and told by no run there yet.
fn crisis_untold(a: &ArcsState, v: &View<'_>, at: Jurisdiction, def: &ArcDef) -> bool {
    let content = v.content();
    crisis_since(v, at, &def.raise).is_some_and(|(kind, since)| {
        content
            .crises
            .iter()
            .any(|c| c.id == kind && c.arcs.contains(&def.id))
            && !crisis_told(a, content, at, &def.id, kind, since)
    })
}

/// The drought a template's `raise` reads at a town (`drought`): the
/// environment's mark of the last one it felt, with its event (a regional
/// drought's is at the region's capital, so the log is not searched by
/// town). `None` when the raise reads no drought or none is kept.
fn drought_root(
    v: &View<'_>,
    at: Jurisdiction,
    raise: &[Condition],
    today: SimDate,
) -> Option<(EventId, SimDate)> {
    let mut all = Vec::new();
    mandate_content::condition::walk(raise, &mut all);
    let months = all.iter().find_map(|c| match c {
        Condition::Drought { within_months } => Some(*within_months),
        _ => None,
    })?;
    let d = v.r.environment().drought(at.municipality()?.0)?;
    (d.struck <= today && d.struck.days_until(today) < u32::from(months) * 30)
        .then_some((d.event, d.struck))
}

/// The fact an ending carries for the crisis its run told: the crisis id.
pub const CRISIS_TOLD: &str = "crisis_told";

/// Mark a run with each crisis live at its jurisdiction that its template
/// tells (`CrisisDef::arcs`; the mark is the crisis id), unless another
/// run there carries it already: the career card names the crisis a run
/// told only if it was live while the run ran, and once while it runs.
fn crises_told(run: &mut ArcRun, runs: &[ArcRun], v: &View<'_>) {
    let Some(town) = run
        .at
        .municipality()
        .and_then(|m| v.pol.characters.towns.get(m.index()))
    else {
        return;
    };
    for c in &town.crises {
        let tells = v
            .content()
            .crises
            .iter()
            .any(|d| d.id == c.kind && d.arcs.contains(&run.template));
        let told = runs
            .iter()
            .any(|r| r.id != run.id && r.at == run.at && r.has_mark(&c.kind));
        if tells && !told {
            run.set_mark(&c.kind);
        }
    }
}

/// The standing worry a template's `raise` read at a jurisdiction: the
/// concern of its first `concern` condition (at any depth) that holds now.
/// `None` when it reads none.
fn worry_root(v: &View<'_>, at: Jurisdiction, raise: &[Condition]) -> Option<Pressure> {
    let mut all = Vec::new();
    mandate_content::condition::walk(raise, &mut all);
    let cx = Ctx::new(v, None, Some(at));
    all.into_iter()
        .filter(|c| matches!(c, Condition::Concern { .. }))
        .find_map(|c| crate::condition::worry_held(&cx, c))
        .and_then(|i| u16::try_from(i).ok())
        .map(|concern| Pressure::Worry { concern })
}

/// Days a template whose `raise` reads no event waits before it may be
/// raised again, whatever its cooldown.
const MIN_COOLDOWN_DAYS: u32 = 28;

/// Raise and cast new runs in the focus jurisdictions, as soon as a
/// template's `raise` holds: one run a template in a jurisdiction, and at
/// most `director.arcs_active` there, standing arcs aside (the world does
/// not wait, but nobody follows a third matter at once: its owning system
/// resolves it by its own rule).
///
/// The places go by rank (`ArcDef::rank`): a run holds a place against a
/// template only if it ranks as high, so a crisis is never kept out by
/// matters raised before it (a flood behind a zoning fight). At most
/// `arcs_active` runs of a rank or above are live, so a jurisdiction
/// follows at most that many crises, and a crisis beside full places of
/// matters is one more. A run resting in a stage `aside` (the matter waits
/// on the world: a debt until its creditor calls) holds no place.
fn raise(a: &mut ArcsState, v: &View<'_>, out: &mut Outs<'_>) {
    let Some(pl) = v.player() else { return };
    let focus = pl.focus();
    // A wait where the player no longer looks is forgotten.
    a.waiting.retain(|w| focus.contains(&w.at));
    for at in focus {
        for def in &v.content().arcs {
            raise_one(a, v, out, at, def, How::Weekly);
        }
        quiet(a, v, out, at);
    }
}

/// How a run comes to be raised.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// The weekly step, as soon as its `raise` holds and its stagger is
    /// over.
    Weekly,
    /// The opening the player chose (`Effect::OpenArc`): now.
    Opening,
    /// A quiet place (`director.quiet_arc_turns`): the stagger cut short.
    Quiet,
}

/// Why a template is not raised at a jurisdiction now: the first rule
/// that keeps it out ([`held`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// Its tiers do not include the jurisdiction's.
    Tier,
    /// Too early in the career (`min_career_days`).
    Career,
    /// A run of it is live there.
    Live,
    /// The places for arcs there are taken (`director.arcs_active`).
    Full,
    /// Its cooldown there has not passed.
    Cooldown,
    /// Its `raise` does not hold there.
    Raise,
    /// It needs what the engine does not do yet.
    NotYet,
    /// The matter was told already (its root event raised a run, or a
    /// template that reads no event ended there lately).
    Told,
    /// Its cast cannot be bound.
    Cast,
    /// Its cast as bound is too small a matter (`given`).
    Given,
    /// Waiting out its stagger (`stagger_days`).
    Waiting,
}

/// A run that may be raised now: built, not yet allocated or entered.
struct Ready {
    run: ArcRun,
    root: Option<(EventId, SimDate)>,
}

/// Every rule a run of `def` at `at` must pass but its stagger, and the
/// run it would be.
fn ready(
    a: &ArcsState,
    v: &View<'_>,
    log: &crate::events::EventLog,
    at: Jurisdiction,
    def: &ArcDef,
) -> Result<Ready, Held> {
    let content = v.content();
    let today = v.date();
    let began = v.play_began();
    let career = if today >= began {
        began.days_until(today)
    } else {
        0
    };
    let cap = usize::from(content.director.arcs_active);
    // A verb's scene (EXCHANGE_SCENES §17) is opened by its verb, never
    // raised.
    if def.verb.is_some() {
        return Err(Held::NotYet);
    }
    if !def.tiers.contains(&at.tier()) {
        return Err(Held::Tier);
    }
    if career < def.min_career_days {
        return Err(Held::Career);
    }
    if a.at(at).any(|x| x.template == def.id) {
        return Err(Held::Live);
    }
    // A run resting in a stage aside (a debt until its creditor calls)
    // waits on the world and holds no place; nor does an NPC's scheme
    // (E4), which runs beside the places whatever else is told.
    let others = a
        .at(at)
        .filter(|x| {
            content.arc(&x.template).is_none_or(|d| {
                d.standing.is_none()
                    && d.scheme.is_none()
                    && d.rank >= def.rank
                    && !d.stages.iter().any(|s| s.id == x.stage && s.aside)
            })
        })
        .count();
    if def.standing.is_none() && def.scheme.is_none() && others >= cap {
        return Err(Held::Full);
    }
    // A crisis the template tells, live and untold there, is told whatever
    // the cooldown (small notes 6): the cooldown spaces the matters a
    // town's worries raise, and a crisis is one matter of its own, begun
    // after the last run ended (a squeeze a term after the zoning fight).
    if a.cooldowns
        .iter()
        .any(|c| c.template == def.id && c.at == at && c.until > today)
        && !crisis_untold(a, v, at, def)
    {
        return Err(Held::Cooldown);
    }
    let cx = Ctx::new(v, None, Some(at));
    if !crate::condition::all_hold(&cx, &def.raise, &mut Args::new()) {
        return Err(Held::Raise);
    }
    // Parsed and validated, never raised (STAGED_ARCS §9).
    if !super::not_yet(def).is_empty() {
        return Err(Held::NotYet);
    }
    let root =
        drought_root(v, at, &def.raise, today).or_else(|| root_event(log, at, &def.raise, today));
    let last = a
        .past
        .iter()
        .rev()
        .find(|p| p.template == def.id && p.at == at);
    // A crisis the raise reads (STAGED_ARCS A6) is one matter from the day
    // it began to the day it ends, told once: by this template or by
    // another that tells it (`CrisisDef::arcs`: the plant's review, the
    // flood), live there now or ended since it began.
    let crisis = crisis_since(v, at, &def.raise);
    if root.is_none()
        && let Some((kind, since)) = crisis
        && crisis_told(a, content, at, &def.id, kind, since)
    {
        return Err(Held::Told);
    }
    // One run a matter: the same event raises nothing twice, and a
    // template that reads no event waits a while.
    if last.is_some_and(|p| match root {
        Some((id, _)) => p.root == Some(id),
        None => p.ended.days_until(today) < MIN_COOLDOWN_DAYS,
    }) {
        return Err(Held::Told);
    }
    // Drawn as the run it would be (small notes 7).
    let cast = cast::cast_run(v, at, def, ArcId(a.ids.peek_next())).ok_or(Held::Cast)?;
    let first = def.stages.first().ok_or(Held::Cast)?;
    let run = ArcRun {
        id: ArcId(a.ids.peek_next()),
        template: def.id.clone(),
        at,
        base: cast::base_readings(v.r, &cast),
        cast,
        stage: first.id.clone(),
        since: today,
        started: today,
        began: root.map_or(crisis.map_or(today, |c| c.1), |r| r.1),
        clock: None,
        heat: def.heat.start.clamp(0.0, 1.0),
        marks: Vec::new(),
        done: Vec::new(),
        open: Vec::new(),
        root: root.map(|r| r.0),
        turn: None,
        before: a.last_turn(&def.id, at).map(String::from),
        exchange: None,
        played: Vec::new(),
    };
    // A matter too small to tell raises nothing (`given`).
    if !holds(v, &run, &run.narrative_cast(), &def.given) {
        return Err(Held::Given);
    }
    let mut run = run;
    crises_told(&mut run, &a.runs, v);
    Ok(Ready { run, root })
}

/// Why `template` would not be raised at `at` in this state, if it would
/// not (the term probe's reading of the weekly step's rules).
pub fn held(
    state: &crate::state::State,
    content: &mandate_content::ContentBundle,
    at: Jurisdiction,
    template: &str,
) -> Option<Held> {
    let def = content.arc(template)?;
    crate::condition::on_state(state, content, |v| {
        match ready(&state.arcs, v, &state.events, at, def) {
            Err(h) => Some(h),
            Ok(_) => state
                .arcs
                .waiting
                .iter()
                .any(|w| w.template == def.id && w.at == at && w.until > state.calendar.date)
                .then_some(Held::Waiting),
        }
    })
}

/// Whether a template's stagger is over at `at` (`stagger_days`): on the
/// first day its `raise` is found holding, the day it may be raised is
/// drawn, keyed on the world, the template, the jurisdiction and that day.
///
/// An opportunity (`ArcDef::opportunity`, STAGED_ARCS §3 power 3) is never
/// raised by the weekly step: it waits with no day of its own
/// ([`super::ArcWait::ROOM`]) until the director has room for it, a quiet
/// place ([`quiet`]), for as long as its `raise` holds.
fn waited(a: &mut ArcsState, v: &View<'_>, at: Jurisdiction, def: &ArcDef) -> bool {
    let found = a
        .waiting
        .binary_search_by(|w| (w.template.as_str(), w.at).cmp(&(def.id.as_str(), at)));
    if def.opportunity {
        if let Err(i) = found {
            a.waiting.insert(
                i,
                super::ArcWait {
                    template: def.id.clone(),
                    at,
                    until: super::ArcWait::ROOM,
                },
            );
        }
        return false;
    }
    let Some([lo, hi]) = def.stagger_days else {
        return true;
    };
    let today = v.date();
    match found {
        Ok(i) => a.waiting[i].until <= today,
        Err(i) => {
            let days = mandate_core::rng::keyed(
                v.r.meta.seed,
                Stream::Misc,
                &[
                    super::KEY_STAGGER,
                    mandate_core::hash::derive_u64(&def.id, &[]),
                    at.tier_index(),
                    u64::from(at.raw()),
                    u64::from(today.0),
                ],
            )
            .range_i64(i64::from(lo), i64::from(hi));
            if days <= 0 {
                return true;
            }
            a.waiting.insert(
                i,
                super::ArcWait {
                    template: def.id.clone(),
                    at,
                    until: today.add_days(days as u32),
                },
            );
            false
        }
    }
}

fn unwait(a: &mut ArcsState, at: Jurisdiction, template: &str) {
    a.waiting
        .retain(|w| !(w.at == at && w.template == template));
}

/// A quiet place (STAGED_ARCS correction 32): a focus jurisdiction with no
/// live arc for `director.quiet_arc_turns` turns (since its last run ended,
/// or play began) has the best story waiting out its stagger there raised
/// now, if one may be: the heat it would open at × its novelty there (a
/// kind none of the last three runs there was about first, as the draft's
/// variety). Nothing waits, nothing is raised: no story is made up, and
/// every rule but the stagger still holds. An opportunity waiting there
/// (STAGED_ARCS §3 power 3) arrives only this way: the director's room
/// for it is a quiet place (logged `arc_opportunity`).
fn quiet(a: &mut ArcsState, v: &View<'_>, out: &mut Outs<'_>, at: Jurisdiction) {
    let content = v.content();
    let turns = u32::from(content.director.quiet_arc_turns);
    // An NPC's scheme (E4) runs beside the rest: it neither fills a place
    // nor ends its quiet.
    let told = |t: &str| content.arc(t).is_none_or(|d| d.scheme.is_none());
    if turns == 0 || a.at(at).any(|r| told(&r.template)) || !a.waiting.iter().any(|w| w.at == at) {
        return;
    }
    let today = v.date();
    let began = v.play_began();
    let since = a
        .past
        .iter()
        .filter(|p| p.at == at && told(&p.template))
        .map(|p| p.ended)
        .max()
        .map_or(began, |e| e.max(began));
    let turn = crate::characters::routines::turn_days_in(v.r.calendar.phase, content);
    if today < since || since.days_until(today) < turns * turn {
        return;
    }
    let recent: Vec<&str> = a
        .past
        .iter()
        .rev()
        .filter(|p| p.at == at)
        .take(3)
        .map(|p| p.template.as_str())
        .collect();
    let kind_of = |t: &str| content.arc(t).map(|d| d.kind());
    let mut best: Option<(f64, &ArcDef)> = None;
    for w in a.waiting.iter().filter(|w| w.at == at) {
        let Some(def) = content.arc(&w.template) else {
            continue;
        };
        if ready(a, v, out.events, at, def).is_err() {
            continue;
        }
        let novelty = if recent.contains(&def.id.as_str()) {
            0.25
        } else if recent.iter().any(|t| kind_of(t) == Some(def.kind())) {
            0.5
        } else {
            1.0
        };
        let floor = match (&def.heat.floor, at.municipality()) {
            (Some(f), Some(m)) => {
                (crate::concerns::indicator(v.r, m.index(), f.indicator) * f.scale).clamp(0.0, 1.0)
            }
            _ => 0.0,
        };
        let heat = f64::from(def.heat.start.clamp(0.0, 1.0)).pmax(floor);
        let score = heat.pmax(0.05) * novelty;
        // Ties: the first waiting (by template id).
        if best.is_none_or(|(b, _)| score > b) {
            best = Some((score, def));
        }
    }
    let Some((_, def)) = best else { return };
    out.events.record(
        today,
        EventKind::DirectorIntervention {
            // An opportunity's arrival is the director's power 3; a
            // stagger cut short, the quiet rule.
            lever: if def.opportunity {
                "arc_opportunity"
            } else {
                "arc_quiet"
            }
            .into(),
            municipality: at.municipality().map(|m| m.0).or(v.town()).unwrap_or(0),
        },
        Cause::Process(Process::Director),
    );
    raise_one(a, v, out, at, def, How::Quiet);
}

/// Raise and cast a run of `def` at `at` if it may be raised there now
/// (the weekly step's rule for one template; the opening the player chose
/// is raised by it on the first day, `Effect::OpenArc`, and a quiet place
/// cuts a stagger short). Returns the run raised (it may have ended on
/// entry).
fn raise_one(
    a: &mut ArcsState,
    v: &View<'_>,
    out: &mut Outs<'_>,
    at: Jurisdiction,
    def: &ArcDef,
    how: How,
) -> Option<ArcId> {
    let Ready { mut run, root } = match ready(a, v, out.events, at, def) {
        Ok(r) => r,
        Err(h) => {
            // The wait ends with the matter.
            if h == Held::Raise {
                unwait(a, at, &def.id);
            }
            return None;
        }
    };
    if how == How::Weekly && !waited(a, v, at, def) {
        return None;
    }
    unwait(a, at, &def.id);
    let today = v.date();
    let id = run.id;
    let first = def.stages.first()?;
    a.ids.alloc_raw();
    // The event that made it true is the arc's root on the spine;
    // where none did, the standing worry its `raise` read (housing
    // as the town's strongest worry), so the Why panel says why.
    let causes = match root {
        Some((ev, _)) => Causes::from(Cause::caused_by(ev)),
        None => match worry_root(v, at, &def.raise) {
            Some(w) => Causes::from(Cause::Pressure(w)).and(Cause::Process(Process::Arcs)),
            None => Causes::from(Cause::Process(Process::Arcs)),
        },
    };
    out.events.record(
        today,
        EventKind::ArcRaised {
            arc: id.0,
            template: def.id.clone(),
            at,
        },
        causes,
    );
    // An arc raised mid-matter starts where the world is: the
    // first stage's edges are checked on entry, and the stage it
    // rests in offers its beats the same day.
    let mut exit = enter(&mut a.deferred, &mut run, def, first, v, out, None);
    if exit.is_none() {
        exit = edges(&mut a.deferred, &mut run, def, v, out);
        if exit.is_none() && run.stage == first.id {
            offer(&mut a.deferred, &mut run, def, first, v, out);
        }
    }
    match exit {
        Some(x) => end(a, v.r, run, &x),
        None => a.runs.push(run),
    }
    Some(id)
}
