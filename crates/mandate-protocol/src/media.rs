//! The press, scandals, and the legal path for the client (DEC-034,
//! DEC-006): the newspaper (current coverage with outlet names and
//! framing), coarse headlines for the pocket, the player's scandals and
//! cases with their stage, and where the career stands. Facts and Fluent
//! keys only (DEC-054).

use crate::views::{DateView, event_view};
use mandate_content::ContentBundle;
use mandate_core::StableSort;
use mandate_sim::Engine;
use mandate_sim::justice::{Case, Stage};
use mandate_sim::media::{Outlet, Scope, Story, StorySource};
use mandate_sim::player::RunStatus;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// An outlet as a reader sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OutletView {
    pub id: u32,
    /// Fluent key of its name, with `place` as `$place`.
    pub name_key: String,
    pub place: String,
    /// `town` | `region` | `nation` | `social`.
    pub kind: String,
    /// `low` | `medium` | `high` (coarse).
    pub credibility: String,
}

/// A story an outlet ran.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArticleView {
    pub id: u32,
    pub outlet: OutletView,
    pub date: DateView,
    /// Fluent key with `args` (argument names ending in `_key` are keys).
    pub headline_key: String,
    pub args: BTreeMap<String, String>,
    /// `hostile` | `straight` | `sympathetic` (the outlet's framing).
    pub framing: String,
    /// About the player.
    pub about_you: bool,
    /// A line under the headline in the outlet's own slant (the player's
    /// work, E5: `story-work-…`), with `args` (`framing` among them).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_key: Option<String>,
    /// The event the story reports (a town event, the scandal breaking,
    /// the case's step, the rumour), to ask "Why?" about
    /// (`QueryDto::Why`); none for a statement, or once the log no longer
    /// keeps it.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

/// The newspaper (DEC-079: the newspaper office): what the outlets that
/// reach the player's town are running, newest first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewspaperView {
    pub outlets: Vec<OutletView>,
    pub articles: Vec<ArticleView>,
}

/// A scandal about the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScandalView {
    pub id: u32,
    pub fact_key: String,
    /// `ethics` | `misconduct` | `crime`.
    pub severity: String,
    pub broke: DateView,
    pub outlet: Option<OutletView>,
    /// `fading` | `running` | `burning` (coarse heat).
    pub heat: String,
    pub response: Option<String>,
    pub running: bool,
    /// The event of the story breaking, to ask "Why?" about.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

/// A case against the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CaseView {
    pub id: u32,
    pub fact_key: String,
    pub severity: String,
    /// `investigation` | `charged` | `adjourned` | `dropped` | `acquitted` | `convicted`.
    pub stage: String,
    pub opened: DateView,
    /// When the current stage ends (open cases).
    pub next: Option<DateView>,
    pub response: Option<String>,
    /// Coarse odds of the next step: `low` | `real` | `high` (charges at an
    /// investigation, a conviction at trial).
    pub odds: Option<String>,
    /// The sentence, if convicted: `fine` | `removed` | `prison` | `disqualified`.
    pub sentence: Option<String>,
    pub years: u32,
    /// The case's latest step (opened, charged, its outcome), to ask
    /// "Why?" about.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

/// Where the career stands (DEC-006): `active`, `imprisoned`, or `ended`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RunView {
    pub status: String,
    /// Release date in prison.
    pub until: Option<DateView>,
    /// Why it ended (`prison`, `disqualified`), with the case's fact.
    pub reason: Option<String>,
    pub fact_key: Option<String>,
    pub years: u32,
    pub date: Option<DateView>,
}

/// Scandals and the legal path in the pocket (DEC-079: always available).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LegalView {
    pub run: RunView,
    pub scandals: Vec<ScandalView>,
    pub cases: Vec<CaseView>,
}

fn credibility(c: f32) -> &'static str {
    if c < 0.5 {
        "low"
    } else if c < 0.75 {
        "medium"
    } else {
        "high"
    }
}

pub fn outlet_view(content: &ContentBundle, o: &Outlet) -> OutletView {
    let (name_key, place) = mandate_sim::media::outlet_name(content, o);
    OutletView {
        id: o.id,
        name_key,
        place,
        kind: if o.social {
            "social"
        } else {
            match o.scope {
                Scope::Town { .. } => "town",
                Scope::Region { .. } => "region",
                Scope::Nation => "nation",
            }
        }
        .into(),
        credibility: credibility(o.credibility).into(),
    }
}

fn fact_key(kind: &str) -> String {
    format!("fact-{}", kind.replace('_', "-"))
}

fn name(engine: &Engine, p: mandate_sim::politics::PoliticianId) -> String {
    engine
        .state()
        .politics
        .get(p)
        .map(|x| x.full_name())
        .unwrap_or_default()
}

/// The event a story reports, for "Why?": the town event itself, the
/// scandal breaking, the case's step the story is about, the rumour or
/// its correction. A statement reports no event.
fn story_event(engine: &Engine, s: &Story) -> Option<u32> {
    use mandate_sim::events::EventKind as K;
    use mandate_sim::spine::Thread;
    let log = &engine.state().events;
    match &s.source {
        StorySource::Town { event }
        | StorySource::Exchange { event }
        | StorySource::Work { event, .. } => crate::why::askable(engine, *event),
        // A story that happened (W3.4): "Why?" opens its chain, walked back
        // from the chain's last event (the events beside it are not linked).
        StorySource::Sifted { events, chain, .. } => events
            .get(usize::from(*chain).saturating_sub(1))
            .and_then(|e| crate::why::askable(engine, *e)),
        StorySource::Scandal { id }
        | StorySource::Response { scandal: id, .. }
        | StorySource::Backfire { scandal: id } => {
            crate::why::thread_event(log, Thread::Scandal(*id), |k| {
                matches!(k, K::ScandalBroke { .. })
            })
        }
        StorySource::Case { id, stage } => {
            // The step the story is about: the press covers a week's news.
            let since = mandate_core::SimDate(s.date.0.saturating_sub(31));
            crate::why::event_since(log, since, |e| match &e.kind {
                K::CaseOpened { case, .. } => case == id && stage == "investigation",
                K::CaseDeveloped {
                    case, stage: at, ..
                } => case == id && at == stage,
                _ => false,
            })
            .or_else(|| {
                crate::why::thread_event(log, Thread::Case(*id), |k| {
                    matches!(k, K::CaseOpened { .. } | K::CaseDeveloped { .. })
                })
            })
        }
        StorySource::Rumour { id } => crate::why::thread_event(log, Thread::Rumour(*id), |k| {
            matches!(k, K::RumourSpread { .. })
        }),
        StorySource::Correction { rumour } => {
            crate::why::thread_event(log, Thread::Rumour(*rumour), |k| {
                matches!(k, K::RumourCorrected { .. })
            })
        }
        StorySource::Statement { .. } => None,
    }
}

/// A story as a reader sees it.
pub fn article(engine: &Engine, s: &Story) -> Option<ArticleView> {
    let st = engine.state();
    let content = engine.content();
    let o = st.media.outlet(s.outlet)?;
    let mut args = BTreeMap::new();
    let framing = if s.framing < -0.25 {
        "hostile"
    } else if s.framing > 0.25 {
        "sympathetic"
    } else {
        "straight"
    };
    let mut text_key = None;
    if let Some(p) = s.subject {
        args.insert("name".into(), name(engine, p));
    }
    if let Some(m) = st.world.municipalities.get(s.town as usize) {
        args.insert("town".into(), m.name.clone());
    }
    let headline_key = match &s.source {
        StorySource::Scandal { id } => {
            let x = st.media.scandal(*id)?;
            args.insert("fact_key".into(), fact_key(&x.kind));
            args.insert(
                "severity_key".into(),
                format!("severity-{}", x.severity.key()),
            );
            if x.broke == s.date {
                "headline-scandal-breaks".to_string()
            } else {
                "headline-scandal".to_string()
            }
        }
        StorySource::Response { scandal, response } => {
            let x = st.media.scandal(*scandal)?;
            args.insert("fact_key".into(), fact_key(&x.kind));
            format!("headline-response-{}", response.key().replace('_', "-"))
        }
        StorySource::Backfire { scandal } => {
            let x = st.media.scandal(*scandal)?;
            args.insert("fact_key".into(), fact_key(&x.kind));
            "headline-backfire".into()
        }
        StorySource::Case { id, stage } => {
            if let Some(c) = st.justice.case(*id) {
                args.insert("fact_key".into(), fact_key(&c.kind));
                if let Some(sen) = c.sentence.filter(|_| stage == "convicted") {
                    args.insert("sentence_key".into(), format!("sentence-{}", sen.key()));
                    args.insert("years".into(), sen.prison_years().to_string());
                }
            }
            format!("headline-case-{stage}")
        }
        StorySource::Rumour { .. } => "headline-rumour".into(),
        StorySource::Correction { .. } => "headline-correction".into(),
        StorySource::Statement { policy, .. } => {
            let bill = policy.and_then(|p| st.policy.instances.get(p as usize));
            if let Some(t) = bill.and_then(|p| mandate_sim::policy::resolve(content, &st.policy, p))
            {
                // A family bill's name takes its slots (the plant of "Clean
                // air at { $plant }"), as the record gives them (a bill
                // tabled is public).
                for (k, v) in bill
                    .map(|p| crate::proposals::family_record_args(engine, p))
                    .unwrap_or_default()
                {
                    args.entry(k).or_insert(v);
                }
                args.insert("bill_key".into(), t.name_key.clone());
                "headline-statement-bill".into()
            } else {
                "headline-statement".into()
            }
        }
        StorySource::Town { event } => {
            let e = st.events.get(*event)?;
            let v = event_view(e, engine);
            // An arc's press beat is told in the log as a sentence about
            // the story (`event-arc-press`, "The paper ran …"); the paper
            // runs the beat's own headline.
            let key = match v.args.get("headline_key") {
                Some(h) if v.text_key == "event-arc-press" => h.clone(),
                // A paper's headline, not the event log's line (`event-…`
                // is second person and ends in a full stop; a headline is
                // neither, so it reads in a column and retold in a quote).
                _ => v.text_key.replacen("event-", "headline-", 1),
            };
            args.extend(v.args);
            key
        }
        // A scene's result (DEC-112): the scene's own headline for how it
        // ended (`<text>-headline-<outcome>` beside `<text>-result-…`).
        StorySource::Exchange { event } => {
            let e = st.events.get(*event)?;
            let v = event_view(e, engine);
            args.extend(v.args);
            v.text_key.replacen("-result-", "-headline-", 1)
        }
        // The player's work (E5): the deed's own arguments (the law and
        // its vote, the ask, the fault and its neighbourhood) beside the
        // story's (the player's name, the town), and the outlet's slant.
        StorySource::Work { event, kind } => {
            let e = st.events.get(*event)?;
            for (k, v) in event_view(e, engine).args {
                args.entry(k).or_insert(v);
            }
            args.insert("framing".into(), framing.into());
            let k = kind.key().replace('_', "-");
            text_key = Some(format!("story-work-{k}"));
            format!("headline-work-{k}")
        }
        // A story that happened (W3.4): the pattern's keys, with the
        // match's facts. The paper names its subject; anyone else only
        // once the player has heard of them (DEC-091).
        StorySource::Sifted { pattern, bound, .. } => {
            let def = content.sift_pattern(pattern)?;
            let subject = s
                .subject
                .and_then(|p| st.politics.get(p))
                .map(|p| p.character);
            let named = |c: mandate_sim::characters::CharacterId| {
                Some(c) == subject
                    || mandate_sim::player::knowledge::level_of(
                        st.player.as_ref(),
                        &mandate_sim::player::knowledge::Subject::Person { person: c },
                    ) >= mandate_sim::player::knowledge::Level::Heard
            };
            for (k, v) in mandate_sim::spine::sift::facts(bound, st, content, named) {
                args.entry(k).or_insert(v);
            }
            args.insert("framing".into(), framing.into());
            text_key = Some(def.story_key());
            def.headline_key()
        }
    };
    Some(ArticleView {
        event: story_event(engine, s),
        id: s.id,
        outlet: outlet_view(content, o),
        date: DateView::of(s.date),
        headline_key,
        args,
        framing: framing.into(),
        text_key,
        about_you: s.subject.is_some() && s.subject == st.player.as_ref().map(|p| p.politician),
    })
}

/// The outlets that reach the player's town, and what they ran lately.
pub fn newspaper_view(engine: &Engine, limit: usize) -> Option<NewspaperView> {
    let st = engine.state();
    let pl = st.player.as_ref()?;
    let m = pl.home().0;
    let outlets: Vec<&Outlet> = st
        .media
        .outlets
        .iter()
        .filter(|o| o.covers(&st.world, m))
        .collect();
    // The latest stories in town, with the latest about the player always
    // among them; newest first.
    let reach = |s: &&Story| outlets.iter().any(|o| o.id == s.outlet);
    let mut picked: Vec<&Story> = st
        .media
        .stories
        .iter()
        .rev()
        .filter(reach)
        .filter(|s| s.subject == Some(pl.politician))
        .take(limit.min(6))
        .collect();
    for s in st
        .media
        .stories
        .iter()
        .rev()
        .filter(reach)
        .filter(|s| s.town == m && s.subject != Some(pl.politician))
    {
        if picked.len() >= limit {
            break;
        }
        picked.push(s);
    }
    picked.stable_sort_by_key(|s| std::cmp::Reverse(s.id));
    let articles = picked
        .into_iter()
        .filter_map(|s| article(engine, s))
        .collect();
    Some(NewspaperView {
        outlets: outlets
            .into_iter()
            .map(|o| outlet_view(engine.content(), o))
            .collect(),
        articles,
    })
}

fn heat(h: f32) -> &'static str {
    if h < 0.35 {
        "fading"
    } else if h < 0.75 {
        "running"
    } else {
        "burning"
    }
}

fn case_view(engine: &Engine, c: &Case) -> CaseView {
    let content = engine.content();
    let st = engine.state();
    let reads = mandate_sim::scheduler::Reads::of_state(st, content);
    let odds = match c.stage {
        Stage::Investigation => Some(mandate_sim::justice::charge_chance(content, c)),
        Stage::Charged | Stage::Adjourned => {
            Some(mandate_sim::justice::conviction_chance(&reads, c))
        }
        _ => None,
    }
    .map(|p| {
        if p < 0.3 {
            "low"
        } else if p < 0.6 {
            "real"
        } else {
            "high"
        }
        .to_string()
    });
    CaseView {
        id: c.id,
        fact_key: fact_key(&c.kind),
        severity: c.severity.key().into(),
        stage: c.stage.key().into(),
        opened: DateView::of(c.opened),
        next: c.stage.open().then(|| DateView::of(c.next_on)),
        response: c.response.map(|r| r.key().into()),
        odds,
        sentence: c.sentence.map(|s| s.key().into()),
        years: c.sentence.map(|s| s.prison_years() as u32).unwrap_or(0),
        event: crate::why::thread_event(&st.events, mandate_sim::spine::Thread::Case(c.id), |k| {
            use mandate_sim::events::EventKind as K;
            matches!(k, K::CaseOpened { .. } | K::CaseDeveloped { .. })
        }),
    }
}

/// The player's scandals (running, then the last few) and cases, and where
/// the career stands.
pub fn legal_view(engine: &Engine) -> Option<LegalView> {
    let st = engine.state();
    let content = engine.content();
    let pl = st.player.as_ref()?;
    let me = pl.politician;
    let mut scandals: Vec<ScandalView> = st
        .media
        .scandals
        .iter()
        .rev()
        .filter(|s| s.subject == me)
        .take(5)
        .map(|s| ScandalView {
            id: s.id,
            fact_key: fact_key(&s.kind),
            severity: s.severity.key().into(),
            broke: DateView::of(s.broke),
            outlet: s
                .outlet
                .and_then(|o| st.media.outlet(o))
                .map(|o| outlet_view(content, o)),
            heat: heat(s.heat).into(),
            response: s.response.map(|r| r.key().into()),
            running: s.running(),
            event: crate::why::thread_event(
                &st.events,
                mandate_sim::spine::Thread::Scandal(s.id),
                |k| matches!(k, mandate_sim::events::EventKind::ScandalBroke { .. }),
            ),
        })
        .collect();
    scandals.stable_sort_by_key(|s| !s.running);
    let cases = st
        .justice
        .cases
        .iter()
        .rev()
        .filter(|c| c.subject == me)
        .take(5)
        .map(|c| case_view(engine, c))
        .collect();
    let case_fact = |id: u32| st.justice.case(id).map(|c| fact_key(&c.kind));
    let run = match pl.status {
        RunStatus::Active => RunView {
            status: "active".into(),
            until: None,
            reason: None,
            fact_key: None,
            years: 0,
            date: None,
        },
        RunStatus::Imprisoned { until, case } => RunView {
            status: "imprisoned".into(),
            until: Some(DateView::of(until)),
            reason: Some("prison".into()),
            fact_key: case_fact(case),
            years: st
                .justice
                .case(case)
                .and_then(|c| c.sentence)
                .map(|s| s.prison_years() as u32)
                .unwrap_or(0),
            date: None,
        },
        RunStatus::Ended { date, case, reason } => RunView {
            status: "ended".into(),
            until: None,
            reason: Some(reason.key().into()),
            fact_key: case_fact(case),
            years: st
                .justice
                .case(case)
                .and_then(|c| c.sentence)
                .map(|s| s.prison_years() as u32)
                .unwrap_or(0),
            date: Some(DateView::of(date)),
        },
    };
    Some(LegalView {
        run,
        scandals,
        cases,
    })
}

/// A shady action's risk line (DEC-073): what it pays, and a coarse chance it
/// comes out within a year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShadyOfferView {
    pub action: String,
    pub money: f64,
    pub health: f64,
    /// `ethics` | `misconduct` | `crime`.
    pub severity: String,
    /// `low` | `real` | `high`.
    pub risk: String,
    /// Not possible now (no one offering, no rival), as a Fluent key.
    pub unavailable_key: Option<String>,
}

pub fn shady_offers(engine: &Engine) -> Vec<ShadyOfferView> {
    let st = engine.state();
    let content = engine.content();
    let Some(pl) = st.player.as_ref() else {
        return Vec::new();
    };
    content
        .media
        .shady_actions
        .iter()
        .map(|(k, d)| {
            let e = mandate_sim::media::exposure(st, content, &d.hidden, pl.politician);
            let p = mandate_sim::media::risk_within_horizon(content, &e);
            let unavailable_key = match k.as_str() {
                "take_bribe" if mandate_sim::actions::briber(st).is_none() => {
                    Some("ui-shady-no-offer".to_string())
                }
                "leak_file" if mandate_sim::actions::leak_target(st).is_none() => {
                    Some("ui-shady-no-rival".to_string())
                }
                "dip_funds" if (pl.money.units() as f64) < -d.money => {
                    Some("ui-not-enough-money".to_string())
                }
                _ => None,
            };
            ShadyOfferView {
                action: k.clone(),
                money: d.money,
                health: d.health,
                severity: d.hidden.severity.key().into(),
                risk: mandate_sim::media::band(content, p).into(),
                unavailable_key,
            }
        })
        .collect()
}
