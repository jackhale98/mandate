//! The act flow's views (DEC-005, DEC-012, DEC-006): Term in review (the
//! directives and the points to skip to), a skip's progress, the interrupt
//! or homecoming summary (REQ-010), and the act epilogue with its Legacy
//! record. Facts and Fluent keys only (DEC-054): the client words them and
//! computes nothing.

use crate::DateView;
use mandate_content::act::{DirectiveLever, SkipTargetKind};
use mandate_core::CollectBTree;
use mandate_sim::Engine;
use mandate_sim::events::EventId;
use mandate_sim::legacy::{LegacyKind, LegacyRecord};
use mandate_sim::politics::Post;
use mandate_sim::skip::{SkipProgress, SkipStop, SkipSummary, Snapshot, SummaryItem};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DirectiveOptionView {
    pub id: String,
    pub name_key: String,
}

/// A standing directive and its options (`act_flow.jsonc`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DirectiveView {
    pub id: String,
    pub name_key: String,
    pub help_key: String,
    /// The proxy lever it steers (`focus`, `vote`, `ground`, …).
    pub lever: String,
    pub options: Vec<DirectiveOptionView>,
    /// The option chosen now.
    pub chosen: String,
}

/// A point the engine offers to skip to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SkipTargetView {
    /// `next_session`, `campaign`, `election`, `end_of_term`.
    pub target: SkipTargetDto,
    pub name_key: String,
    pub date: DateView,
    /// The small asks still unanswered that run out on the way (a skip does
    /// not stop for one, DEC-102 clause 7), soonest first.
    pub lapses: Vec<LapsingAskView>,
}

/// An ask on offer that a skip would let run out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LapsingAskView {
    pub id: u32,
    pub title_key: String,
    pub args: BTreeMap<String, String>,
    /// The day it runs out.
    pub by: DateView,
}

/// The points a skip can run to (the engine's contract).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SkipTargetDto {
    NextSession,
    Campaign,
    Election,
    EndOfTerm,
}

impl SkipTargetDto {
    pub fn to_content(self) -> SkipTargetKind {
        match self {
            SkipTargetDto::NextSession => SkipTargetKind::NextSession,
            SkipTargetDto::Campaign => SkipTargetKind::Campaign,
            SkipTargetDto::Election => SkipTargetKind::Election,
            SkipTargetDto::EndOfTerm => SkipTargetKind::EndOfTerm,
        }
    }
    pub fn of(k: SkipTargetKind) -> Self {
        match k {
            SkipTargetKind::NextSession => SkipTargetDto::NextSession,
            SkipTargetKind::Campaign => SkipTargetDto::Campaign,
            SkipTargetKind::Election => SkipTargetDto::Election,
            SkipTargetKind::EndOfTerm => SkipTargetDto::EndOfTerm,
        }
    }
}

/// One directive choice the client sends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DirectiveChoiceDto {
    pub directive: String,
    pub option: String,
}

/// Where a skip has got to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SkipProgressView {
    pub target: SkipTargetDto,
    /// The days the bar shows (DEC-114, the day played): when the skip
    /// began, and the turn it has reached, so the dates never run back.
    pub from: DateView,
    pub date: DateView,
    pub until: DateView,
    pub turns: u32,
    /// The share of the way, per mille (the engine's figure).
    pub progress_pm: u32,
    /// The skip is over: fetch `QueryDto::SkipSummary`.
    pub done: bool,
}

impl SkipProgressView {
    pub fn of(p: &SkipProgress) -> Self {
        SkipProgressView {
            target: SkipTargetDto::of(p.target),
            from: DateView::of(p.from_day),
            date: DateView::of(p.day),
            until: DateView::of(p.until),
            turns: p.turns,
            progress_pm: (p.fraction() * 1000.0).round() as u32,
            done: p.done,
        }
    }
}

/// Term in review (DEC-012): the directives and the points to skip to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermReviewView {
    pub directives: Vec<DirectiveView>,
    pub targets: Vec<SkipTargetView>,
    /// A skip in progress (between chunks), if any.
    pub skipping: Option<SkipProgressView>,
    /// The act is over (no more skips).
    pub act_over: bool,
}

/// The points to skip to, soonest first (the sheet opens on the first).
fn skip_targets(engine: &Engine) -> impl Iterator<Item = SkipTargetView> + '_ {
    let mut targets = mandate_sim::skip::targets(engine.state(), engine.content());
    targets.sort_by_key(|t| t.until);
    targets.into_iter().map(move |t| SkipTargetView {
        target: SkipTargetDto::of(t.target),
        name_key: t.name_key,
        date: DateView::of(t.until),
        lapses: crate::asks::lapsing_before(engine, t.until),
    })
}

/// A quiet turn (DEC-122): where the nearest skip runs to, while the player
/// is not standing in a race. The client offers it only when nothing waits
/// on the player (`PocketView::skip`).
pub(crate) fn quiet_skip(engine: &Engine) -> Option<SkipTargetView> {
    let st = engine.state();
    let me = st.player.as_ref()?.politician;
    if mandate_sim::characters::is_candidate(&st.politics, me) {
        return None;
    }
    skip_targets(engine).next()
}

pub fn term_review_view(engine: &Engine) -> TermReviewView {
    let st = engine.state();
    let content = engine.content();
    let directives = content
        .act_flow
        .directives
        .iter()
        .map(|d| {
            let mut options: Vec<DirectiveOptionView> = d
                .options
                .iter()
                .map(|o| DirectiveOptionView {
                    id: o.id.clone(),
                    name_key: o.name_key.clone(),
                })
                .collect();
            if d.concern_options {
                options.extend(content.concerns.iter().map(|c| DirectiveOptionView {
                    id: c.id.clone(),
                    name_key: c.name_key.clone(),
                }));
            }
            DirectiveView {
                id: d.id.clone(),
                name_key: d.name_key.clone(),
                help_key: d.help_key.clone(),
                lever: lever_key(d.lever).into(),
                options,
                chosen: st.act.directives.chosen(d).to_string(),
            }
        })
        .collect();
    let targets = skip_targets(engine).collect();
    let skipping = st.act.skip.as_ref().map(|r| {
        SkipProgressView::of(&SkipProgress::of(
            r,
            st.calendar.date,
            mandate_sim::characters::calendar::play_day(st, content),
            false,
        ))
    });
    TermReviewView {
        directives,
        targets,
        skipping,
        act_over: st.act.over(),
    }
}

fn lever_key(l: DirectiveLever) -> &'static str {
    l.key()
}

/// A figure before and after a skip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChangeView {
    /// `mandate`, `standing`, `viability`, `legal_jeopardy`, `health`,
    /// `money`, `population`, `unemployment` (per mille), `laws`.
    pub figure: String,
    pub label_key: String,
    #[ts(type = "number")]
    pub before: i64,
    #[ts(type = "number")]
    pub after: i64,
}

/// A line of a summary or a record: a Fluent key and its arguments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActLineView {
    pub date: Option<DateView>,
    pub text_key: String,
    pub args: BTreeMap<String, String>,
    /// A decision this line is about (to open it).
    pub decision: Option<u32>,
    /// The event the line records, to ask "Why?" about (`QueryDto::Why`):
    /// a Legacy entry's source event; a summary item's, where the summary
    /// kept it (an election, a disaster, a closure) or the log's threads
    /// name it (a law, a decision, an ask, a story, a case).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

/// Why a skip stopped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SkipStopView {
    /// `reached`, `interrupted`, `cancelled`, `act_ended`, `limit`.
    pub kind: String,
    /// The interrupt's Fluent key, or `ui-skip-stop-<kind>`.
    pub text_key: String,
    pub args: BTreeMap<String, String>,
    /// The interrupt's content id.
    pub interrupt: Option<String>,
    /// A decision that needs the player (open it).
    pub decision: Option<u32>,
}

/// The interrupt or homecoming summary (REQ-010): what happened while the
/// player was away, as facts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SkipSummaryView {
    pub target: SkipTargetDto,
    pub target_key: String,
    pub from: DateView,
    pub to: DateView,
    pub turns: u32,
    pub stop: SkipStopView,
    pub changes: Vec<ChangeView>,
    pub items: Vec<ActLineView>,
}

pub(crate) fn post_key(engine: &Engine, post: Post) -> String {
    engine
        .content()
        .constitutions
        .get(&engine.state().meta.constitution)
        .and_then(|c| post.def(c))
        .map(|d| d.name_key().to_string())
        .unwrap_or_default()
}

/// A post's holder by its role word (`role-<member_key>`,
/// `role-<office id>`): "Councillor", "Mayor".
pub(crate) fn post_role_key(engine: &Engine, post: Post) -> String {
    engine
        .content()
        .constitutions
        .get(&engine.state().meta.constitution)
        .and_then(|c| post.def(c))
        .map(|d| format!("role-{}", d.word()))
        .unwrap_or_default()
}

/// A bill or law named in a line (`$policy`): its name's key and, for a
/// family bill, the slots its name takes ("Living wage deal with
/// { $union }"), as the record has them.
pub(crate) fn policy_args(engine: &Engine, policy: u32, args: &mut BTreeMap<String, String>) {
    args.insert("policy_key".into(), policy_key(engine, policy));
    if let Some(p) = engine.state().policy.instances.get(policy as usize) {
        for (k, v) in crate::proposals::family_record_args(engine, p) {
            args.entry(k).or_insert(v);
        }
    }
}

fn policy_key(engine: &Engine, policy: u32) -> String {
    let st = engine.state();
    st.policy
        .instances
        .get(policy as usize)
        .and_then(|p| mandate_sim::policy::resolve(engine.content(), &engine.state().policy, p))
        .map(|t| t.name_key.clone())
        .unwrap_or_default()
}

/// A decision's title and its option's label as arguments.
fn decision_args(
    engine: &Engine,
    decision: u32,
    option: Option<&str>,
    args: &mut BTreeMap<String, String>,
) {
    let st = engine.state();
    let Some(d) = st
        .narrative
        .decision(mandate_sim::narrative::DecisionId(decision))
    else {
        return;
    };
    args.extend(crate::cast_args(engine, &d.cast));
    if let Some(def) = engine.content().dilemma(&d.template) {
        args.insert("title_key".into(), def.title_key.clone());
        if let Some(o) = option.and_then(|o| def.options.iter().find(|x| x.id == o)) {
            args.insert("option_key".into(), o.label_key.clone());
        }
    }
}

fn changes(a: &Snapshot, b: &Snapshot) -> Vec<ChangeView> {
    let r = |x: f32| x.round() as i64;
    [
        ("mandate", r(a.mandate), r(b.mandate)),
        ("standing", r(a.standing), r(b.standing)),
        ("viability", r(a.viability), r(b.viability)),
        ("legal_jeopardy", r(a.legal_jeopardy), r(b.legal_jeopardy)),
        ("health", r(a.health), r(b.health)),
        ("money", a.money, b.money),
        ("population", a.population as i64, b.population as i64),
        (
            "unemployment",
            (a.unemployment * 1000.0).round() as i64,
            (b.unemployment * 1000.0).round() as i64,
        ),
        ("laws", a.laws as i64, b.laws as i64),
    ]
    .into_iter()
    .map(|(f, x, y)| ChangeView {
        figure: f.into(),
        label_key: format!("ui-skip-change-{f}"),
        before: x,
        after: y,
    })
    .collect()
}

/// An ask's title and its arguments (`ask_key`); whether it lapsed
/// unanswered.
pub(crate) fn ask_args(
    engine: &Engine,
    ask: u32,
    template: &str,
    args: &mut BTreeMap<String, String>,
) -> bool {
    let content = engine.content();
    let title = content
        .ask(template)
        .map(|t| t.name_key.clone())
        .or_else(|| content.promise(template).map(|t| t.name_key.clone()))
        .unwrap_or_default();
    let asks = &engine.state().asks;
    let id = mandate_sim::asks::AskId(ask);
    // An ask no longer among those kept reads from what is kept of its
    // text (M6 note 24).
    let found = asks
        .get(id)
        .or_else(|| asks.past(id))
        .filter(|a| a.template == template);
    if let Some(a) = found {
        let mut a_args = crate::narrative::ask_args(engine, a);
        // The days left mean nothing once it is over.
        a_args.remove("days");
        args.extend(a_args);
    }
    args.insert("ask_key".into(), title);
    found.is_some_and(|a| {
        matches!(
            a.status,
            mandate_sim::asks::AskStatus::Declined {
                unanswered: true,
                ..
            }
        )
    })
}

pub(crate) fn item_line(engine: &Engine, it: &SummaryItem, kept: Option<EventId>) -> ActLineView {
    // A storyline's step, the rival and a closure notice read as their
    // event does in the log, while it keeps it.
    if matches!(
        it,
        SummaryItem::RivalChanged { .. }
            | SummaryItem::Arc { .. }
            | SummaryItem::PlantNotice { .. }
    ) && let Some(e) = kept.and_then(|id| engine.state().events.get(id))
    {
        let v = crate::views::event_view(e, engine);
        return ActLineView {
            date: None,
            text_key: v.text_key,
            args: v.args,
            decision: None,
            event: crate::why::askable(engine, e.id),
        };
    }
    let mut args = BTreeMap::new();
    let mut decision = None;
    let key = match it {
        SummaryItem::Election { post, won } => {
            args.insert("post_key".into(), post_key(engine, *post));
            if *won {
                "skip-item-election-won"
            } else {
                "skip-item-election-lost"
            }
        }
        SummaryItem::LawEnacted { policy, mine } => {
            policy_args(engine, *policy, &mut args);
            if *mine {
                "skip-item-law-mine"
            } else {
                "skip-item-law"
            }
        }
        SummaryItem::BillFailed { policy } => {
            policy_args(engine, *policy, &mut args);
            "skip-item-bill-failed"
        }
        SummaryItem::Answered {
            decision: d,
            option,
            ..
        } => {
            decision_args(engine, *d, Some(option), &mut args);
            decision = Some(*d);
            "skip-item-answered"
        }
        SummaryItem::Defaulted { decision: d, .. } => {
            decision_args(engine, *d, None, &mut args);
            decision = Some(*d);
            "skip-item-defaulted"
        }
        SummaryItem::Scandal { kind, .. } => {
            args.insert("kind_key".into(), engine.content().fact_key(kind));
            "skip-item-scandal"
        }
        SummaryItem::Chapter { index, kind } => {
            args.insert("index".into(), index.to_string());
            args.insert("kind_key".into(), format!("chapter-kind-{kind}"));
            "skip-item-chapter"
        }
        SummaryItem::Disaster { hazard } => {
            args.insert("hazard".into(), hazard.clone());
            "skip-item-disaster"
        }
        SummaryItem::PlantClosure { sector, jobs } => {
            args.insert("jobs".into(), jobs.to_string());
            if let Some(s) = engine.content().sector(sector) {
                args.insert("sector_key".into(), s.name_key.clone());
            }
            "skip-item-plant-closure"
        }
        SummaryItem::Voted { policy, vote } => {
            policy_args(engine, *policy, &mut args);
            args.insert("vote".into(), vote.clone());
            "skip-item-voted"
        }
        SummaryItem::LawEnded { policy, reason } => {
            policy_args(engine, *policy, &mut args);
            if reason == "repealed" {
                "skip-item-law-repealed"
            } else {
                "skip-item-law-expired"
            }
        }
        SummaryItem::BillWithdrawn { policy } => {
            policy_args(engine, *policy, &mut args);
            "skip-item-bill-withdrawn"
        }
        SummaryItem::AskOffered { ask, template } => {
            ask_args(engine, *ask, template, &mut args);
            "skip-item-ask-offered"
        }
        SummaryItem::AskResolved {
            ask,
            template,
            outcome,
        } => {
            let lapsed = ask_args(engine, *ask, template, &mut args);
            match outcome.as_str() {
                "kept" => "skip-item-ask-kept",
                "broken" => "skip-item-ask-broken",
                "void" => "skip-item-ask-void",
                _ if lapsed => "skip-item-ask-lapsed",
                _ => "skip-item-ask-declined",
            }
        }
        SummaryItem::Crisis { kind, began } => {
            if let Some(c) = engine.content().crises.iter().find(|c| &c.id == kind) {
                args.insert("crisis_key".into(), c.name_key.clone());
            }
            if *began {
                "skip-item-crisis-began"
            } else {
                "skip-item-crisis-ended"
            }
        }
        SummaryItem::Deselected => "skip-item-deselected",
        SummaryItem::NotNominated {
            post,
            reason,
            nominee,
            standing,
            min_standing,
            instead,
        } => crate::campaign::refusal_args(
            engine,
            *post,
            reason,
            *nominee,
            *standing,
            *min_standing,
            *instead,
            &mut args,
        ),
        SummaryItem::Case { stage, .. } => {
            args.insert("stage_key".into(), format!("case-stage-{stage}"));
            "skip-item-case"
        }
        SummaryItem::Imprisoned { years } => {
            args.insert("n".into(), years.to_string());
            "skip-item-imprisoned"
        }
        SummaryItem::Released => "skip-item-released",
        SummaryItem::Rumour { .. } => "skip-item-rumour",
        SummaryItem::Recession { began } => {
            if *began {
                "skip-item-recession-began"
            } else {
                "skip-item-recession-ended"
            }
        }
        // A family's title takes its slots as arguments (F3 brings its view):
        // the line says only that it came or went.
        SummaryItem::Proposal { opened, .. } => {
            if *opened {
                "skip-item-proposal-opened"
            } else {
                "skip-item-proposal-lapsed"
            }
        }
        // Their events are gone from the log (above, while it keeps them).
        SummaryItem::RivalChanged { rival, .. } => {
            args.insert("rival".into(), person_name(engine, *rival));
            "skip-item-rival"
        }
        SummaryItem::Arc { .. } => "skip-item-arc",
        SummaryItem::PlantNotice { jobs, .. } => {
            args.insert("jobs".into(), jobs.to_string());
            "skip-item-plant-notice"
        }
    };
    ActLineView {
        date: None,
        text_key: key.into(),
        args,
        decision,
        event: item_event(engine, it, kept),
    }
}

/// The event a summary item is about: the one the summary kept for it
/// (an election, a disaster, a closure), or where a thread of the log
/// names it and its latest event is still the one the item reports. None
/// once the log no longer keeps it.
fn item_event(engine: &Engine, it: &SummaryItem, kept: Option<EventId>) -> Option<u32> {
    use mandate_sim::events::EventKind as K;
    use mandate_sim::spine::Thread;
    let log = &engine.state().events;
    if let Some(id) = kept {
        return crate::why::askable(engine, id);
    }
    let at = |thread: Thread, is: fn(&K) -> bool| crate::why::thread_event(log, thread, is);
    match it {
        SummaryItem::LawEnacted { policy, .. } => at(Thread::Bill(*policy), |k| {
            matches!(k, K::PolicyEnacted { .. })
        }),
        SummaryItem::BillFailed { policy } => at(Thread::Bill(*policy), |k| {
            matches!(k, K::PolicyFailed { .. })
        }),
        SummaryItem::LawEnded { policy, .. } => at(Thread::Bill(*policy), |k| {
            matches!(k, K::PolicyExpired { .. })
        }),
        SummaryItem::BillWithdrawn { policy } => at(Thread::Bill(*policy), |k| {
            matches!(k, K::PolicyWithdrawn { .. })
        }),
        SummaryItem::Answered { decision, .. } | SummaryItem::Defaulted { decision, .. } => {
            at(Thread::Decision(*decision), |k| {
                matches!(k, K::DecisionResolved { .. })
            })
        }
        SummaryItem::Scandal { scandal, .. } => at(Thread::Scandal(*scandal), |k| {
            matches!(k, K::ScandalBroke { .. })
        }),
        SummaryItem::AskResolved { ask, .. } => {
            at(Thread::Ask(*ask), |k| matches!(k, K::AskResolved { .. }))
        }
        SummaryItem::Case { case, stage } => {
            let stage = stage.as_str();
            crate::why::thread_event(log, Thread::Case(*case), |k| match k {
                K::CaseOpened { .. } => stage == "opened",
                K::CaseDeveloped { stage: at, .. } => at == stage,
                _ => false,
            })
        }
        _ => None,
    }
}

fn stop_view(stop: &SkipStop, target_key: &str) -> SkipStopView {
    let mut args = BTreeMap::new();
    let (kind, key, interrupt, decision) = match stop {
        SkipStop::Reached => {
            args.insert("target_key".into(), target_key.to_string());
            ("reached", "ui-skip-stop-reached".to_string(), None, None)
        }
        SkipStop::Interrupted {
            interrupt,
            key,
            args: a,
        } => {
            let mut decision = None;
            for (k, v) in a {
                if k == "decision" {
                    decision = v.parse().ok();
                }
                args.insert(k.clone(), v.clone());
            }
            (
                "interrupted",
                key.clone(),
                Some(interrupt.clone()),
                decision,
            )
        }
        SkipStop::Cancelled => ("cancelled", "ui-skip-stop-cancelled".into(), None, None),
        SkipStop::ActEnded { ending } => {
            args.insert("ending".into(), ending.clone());
            ("act_ended", "ui-skip-stop-act_ended".into(), None, None)
        }
        SkipStop::Limit => ("limit", "ui-skip-stop-limit".into(), None, None),
    };
    SkipStopView {
        kind: kind.into(),
        text_key: key,
        args,
        interrupt,
        decision,
    }
}

fn summary_view(engine: &Engine, s: &SkipSummary) -> SkipSummaryView {
    let target_key = engine
        .content()
        .act_flow
        .targets
        .iter()
        .find(|t| t.target == s.target)
        .map(|t| t.name_key.clone())
        .unwrap_or_default();
    // The kept events belong to the last items that keep one.
    let mut unkept = s.items.iter().filter(|i| i.keeps_event()).count();
    unkept = unkept.saturating_sub(s.events.len());
    let mut kept = s.events.iter();
    let mut items = Vec::new();
    for i in &s.items {
        let mut event = None;
        if i.keeps_event() {
            if unkept > 0 {
                unkept -= 1;
            } else {
                event = kept.next().map(|e| EventId(*e));
            }
        }
        items.push(item_line(engine, i, event));
    }
    if s.start.executive != s.end.executive
        && let Some(p) = s
            .end
            .executive
            .and_then(|id| engine.state().politics.get(id))
    {
        let mut args = BTreeMap::new();
        args.insert("name".into(), p.full_name());
        items.push(ActLineView {
            date: None,
            text_key: "ui-skip-change-executive".into(),
            args,
            decision: None,
            event: None,
        });
    }
    SkipSummaryView {
        target: SkipTargetDto::of(s.target),
        stop: stop_view(&s.stop, &target_key),
        target_key,
        // The days the bar showed before and shows after (DEC-114).
        from: DateView::of(s.start.shown()),
        to: DateView::of(s.end.shown()),
        turns: s.turns,
        changes: changes(&s.start, &s.end),
        items,
    }
}

/// The last finished skip's summary, if any.
pub fn skip_summary_view(engine: &Engine) -> Option<SkipSummaryView> {
    engine
        .state()
        .act
        .last_skip
        .as_ref()
        .map(|s| summary_view(engine, s))
}

/// One fact of an epilogue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EpilogueFactView {
    pub fact: String,
    pub label_key: String,
    #[ts(type = "number")]
    pub value: i64,
}

/// How the act ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EndingView {
    pub id: String,
    pub title_key: String,
    pub text_key: String,
    /// `triumph`, `neutral`, `defeat` (presentation).
    pub tone: String,
    pub date: DateView,
    pub facts: Vec<EpilogueFactView>,
    /// The facts as the text's arguments.
    pub args: BTreeMap<String, String>,
}

/// The tracks at the close.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FinalStandingView {
    #[ts(type = "number")]
    pub mandate: i64,
    #[ts(type = "number")]
    pub standing: i64,
    #[ts(type = "number")]
    pub viability: i64,
    #[ts(type = "number")]
    pub legal_jeopardy: i64,
    #[ts(type = "number")]
    pub health: i64,
    #[ts(type = "number")]
    pub money: i64,
    /// Fluent name keys of the posts held at the close.
    pub post_keys: Vec<String>,
}

/// The act's Legacy record (DEC-006, DEC-100) and, once it is over, its
/// epilogue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LegacyView {
    /// The act's constitution id.
    pub act: String,
    pub began: DateView,
    pub closed: Option<DateView>,
    pub ending: Option<EndingView>,
    pub final_standing: Option<FinalStandingView>,
    /// Newest first.
    pub entries: Vec<ActLineView>,
}

fn person_name(engine: &Engine, person: u32) -> String {
    crate::person_ref(engine, mandate_sim::characters::CharacterId(person))
        .map(|p| p.name)
        .unwrap_or_default()
}

pub(crate) fn entry_line(
    engine: &Engine,
    date: mandate_core::SimDate,
    k: &LegacyKind,
    source: Option<mandate_sim::events::EventId>,
) -> ActLineView {
    let mut args = BTreeMap::new();
    let mut decision = None;
    let key = match k {
        LegacyKind::PostTaken { post } => {
            args.insert("post_key".into(), post_key(engine, *post));
            args.insert("role_key".into(), post_role_key(engine, *post));
            "legacy-post_taken"
        }
        LegacyKind::PostLeft { post } => {
            args.insert("post_key".into(), post_key(engine, *post));
            args.insert("role_key".into(), post_role_key(engine, *post));
            "legacy-post_left"
        }
        LegacyKind::Election { post, won, share } => {
            args.insert("post_key".into(), post_key(engine, *post));
            args.insert("share".into(), format!("{:.0}%", share * 100.0));
            if *won {
                "legacy-election-won"
            } else {
                "legacy-election-lost"
            }
        }
        LegacyKind::LawPassed { policy, .. } => {
            policy_args(engine, *policy, &mut args);
            "legacy-law_passed"
        }
        LegacyKind::BillFailed { policy, .. } => {
            policy_args(engine, *policy, &mut args);
            "legacy-bill_failed"
        }
        LegacyKind::Decision {
            decision: d,
            option,
            template,
        } => {
            decision_args(engine, *d, Some(option), &mut args);
            if !args.contains_key("title_key")
                && let Some(def) = engine.content().dilemma(template)
            {
                args.insert("title_key".into(), def.title_key.clone());
            }
            decision = Some(*d);
            "legacy-decision"
        }
        LegacyKind::PromiseKept { person } => {
            args.insert("name".into(), person_name(engine, *person));
            "legacy-promise_kept"
        }
        LegacyKind::PromiseBroken { person } => {
            args.insert("name".into(), person_name(engine, *person));
            "legacy-promise_broken"
        }
        LegacyKind::CampaignPromise { template, kept } => {
            if let Some(t) = engine.content().promise(template) {
                args.insert("promise_key".into(), t.name_key.clone());
            }
            if *kept {
                "legacy-campaign_promise-kept"
            } else {
                "legacy-campaign_promise-broken"
            }
        }
        LegacyKind::Scandal { kind, .. } => {
            args.insert("kind_key".into(), engine.content().fact_key(kind));
            "legacy-scandal"
        }
        LegacyKind::Case { stage, .. } => {
            args.insert("stage".into(), stage.clone());
            "legacy-case"
        }
        LegacyKind::RemovedFromOffice { .. } => "legacy-removed",
        LegacyKind::Deselected => "legacy-deselected",
        // The tier above took over a jurisdiction the player served
        // (DEC-115): the place and the post that stepped in (its
        // constitution name key).
        LegacyKind::Administered { at, removed, by } => {
            let st = engine.state();
            args.insert(
                "place".into(),
                mandate_sim::arcs::cast::jurisdiction_name(&st.world, *at),
            );
            let by_key = engine
                .content()
                .constitutions
                .get(&st.meta.constitution)
                .and_then(|c| c.post(by))
                .map(|(_, p)| p.name_key().to_string())
                .unwrap_or_default();
            args.insert("by_key".into(), by_key);
            if *removed {
                "legacy-administered-removed"
            } else {
                "legacy-administered"
            }
        }
        LegacyKind::Imprisoned { years } => {
            args.insert("years".into(), years.to_string());
            "legacy-imprisoned"
        }
        LegacyKind::Released => "legacy-released",
        LegacyKind::ArcEnded {
            arc,
            template,
            exit,
        } => {
            let (title, text) = crate::card::arc_ended_text(engine, *arc, template, exit, source);
            args.extend(text.args);
            args.insert("title_key".into(), title.key);
            args.insert("ending_key".into(), text.key);
            "legacy-arc_ended"
        }
        LegacyKind::SteppedAway { race } => match race {
            Some(p) => {
                args.insert("post_key".into(), post_key(engine, *p));
                "legacy-stepped_away-race"
            }
            None => "legacy-stepped_away",
        },
    };
    ActLineView {
        date: Some(DateView::of(date)),
        text_key: key.into(),
        args,
        decision,
        event: source.and_then(|id| crate::why::askable(engine, id)),
    }
}

/// A closed record's ending, as the epilogue shows it.
pub(crate) fn ending_view(engine: &Engine, rec: &LegacyRecord) -> Option<EndingView> {
    rec.ending.as_ref().map(|e| EndingView {
        id: e.id.clone(),
        title_key: e.title_key.clone(),
        text_key: e.text_key.clone(),
        tone: e.tone.clone(),
        date: DateView::of(rec.closed.unwrap_or(engine.state().calendar.date)),
        facts: e
            .facts
            .iter()
            .map(|(k, v)| EpilogueFactView {
                fact: k.clone(),
                label_key: format!("epilogue-fact-{k}"),
                value: *v,
            })
            .collect(),
        args: {
            let mut a: BTreeMap<String, String> = e
                .facts
                .iter()
                .map(|(k, v)| (k.clone(), v.to_string()))
                .collect_map();
            // How long the act ran, in the words a reader counts in: the
            // nearest month under a year ("after 10 months", never "after a
            // year"; sixty days is two months, not one; playtest
            // 2026-12-15), else the years.
            let end = rec.closed.unwrap_or(engine.state().calendar.date);
            let days = rec.began.days_until(end);
            let year = mandate_core::time::DAYS_PER_YEAR;
            let months = if days < year {
                ((days * 12 + year / 2) / year).min(11)
            } else {
                days * 12 / year
            };
            a.insert("months".into(), months.to_string());
            a.insert(
                "span".into(),
                if months < 12 { "months" } else { "years" }.into(),
            );
            a
        },
    })
}

fn record_view(engine: &Engine, rec: &LegacyRecord) -> LegacyView {
    let ending = ending_view(engine, rec);
    let final_standing = rec.final_standing.as_ref().map(|f| FinalStandingView {
        mandate: f.mandate.round() as i64,
        standing: f.standing.round() as i64,
        viability: f.viability.round() as i64,
        legal_jeopardy: f.legal_jeopardy.round() as i64,
        health: f.health.round() as i64,
        money: f.money,
        post_keys: f.posts.iter().map(|p| post_key(engine, *p)).collect(),
    });
    LegacyView {
        act: rec.act.clone(),
        began: DateView::of(rec.began),
        closed: rec.closed.map(DateView::of),
        ending,
        final_standing,
        entries: rec
            .entries
            .iter()
            .rev()
            .map(|e| entry_line(engine, e.date, &e.kind, e.source_event))
            .collect(),
    }
}

/// The current act's Legacy record (and epilogue once it is over).
pub fn legacy_view(engine: &Engine) -> Option<LegacyView> {
    engine.state().act.current().map(|r| record_view(engine, r))
}

/// The act's state on the overview: over, how, and a skip in progress.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActStatusView {
    /// The ending's title key once the act is over.
    pub ended_key: Option<String>,
    pub skipping: bool,
}

pub fn act_status(engine: &Engine) -> ActStatusView {
    let st = engine.state();
    ActStatusView {
        ended_key: st
            .act
            .current()
            .and_then(|r| r.ending.as_ref())
            .map(|e| e.title_key.clone())
            .filter(|_| st.act.over()),
        skipping: st.act.skip.is_some(),
    }
}
