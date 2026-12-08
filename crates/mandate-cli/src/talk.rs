//! `mandate-cli talk --coverage`: conversations over whole careers, the
//! memory columns of ENGAGEMENT §4.8 (E13). The bot strategies play careers
//! as the `bots --careers` loop does, and every exchange the player has is
//! read as it is logged:
//!
//! - `once_violations`: a line said only once (`once`) said again in its
//!   scope (by the same speaker, or in the run) while the memory of heard
//!   lines was under its cap. A gate: it must be 0.
//! - `reactive_share`: of the talks with a recurring speaker (someone the
//!   player had talked to before in the run), the share whose reply carries
//!   a line of priority 2 or more. Reported (E12 checks it over 5-year
//!   careers; target 25%).
//! - `line_repeat_rate`: of the substance lines said, the share this
//!   speaker had already said to the player in the run (the guard remembers
//!   only `memory_lines` per person, so this is the long-run repetition).
//!   Reported.
//! - `probe_reactive_share`: the bots talk on their verbs' topics (support,
//!   fundraising, lobbying) and never make small talk, and a greeting is
//!   not logged, so `reactive_share` cannot see the lines a person playing
//!   meets most. After each turn, for everyone here the player has talked
//!   to before, the probe reads (without changing anything) what they would
//!   say: the greeting if it opens now, and a small-talk reply. The share of
//!   those with a line of priority 2 or more. Reported.
//!
//! C5's single-world `talk` report (§3.12) adds its columns beside these.

use crate::bots;
use crate::lab::runner;
use mandate_content::ContentBundle;
use mandate_content::conversation::{REACTIVE_PRIORITY, TalkOnce, TalkPart};
use mandate_sim::characters::CharacterId;
use mandate_sim::characters::knows::{self, Openness};
use mandate_sim::talk::{self, context::Ctx, reply};
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub struct TalkArgs {
    pub seeds: u64,
    pub years: u32,
    pub strategies: Vec<String>,
}

/// What one career's conversations showed.
#[derive(Default)]
struct Tally {
    talks: u32,
    recurring: u32,
    reactive: u32,
    substance: u32,
    repeats: u32,
    once_violations: u32,
    /// Lines said, by priority.
    by_priority: [u32; 4],
    /// Talks by topic: (talks, of them with a reactive or story line).
    topics: BTreeMap<String, (u32, u32)>,
    /// The probe: (greeting and small talk read, of them reactive).
    probe: (u32, u32),
    /// The probe's reactive and story lines, by line.
    probe_lines: BTreeMap<String, u32>,
}

/// The probe (module doc): what everyone here the player has met would say
/// now, read without changing anything. For each, the lines of
/// `REACTIVE_PRIORITY` or more in the greeting and the small-talk reply.
fn probe(
    e: &Engine,
    met: &BTreeSet<CharacterId>,
    lines: &BTreeMap<&str, (u8, TalkOnce)>,
) -> Vec<Vec<String>> {
    let st = e.state();
    let c = e.content();
    let (Some(pl), Some(me)) = (
        st.player.as_ref(),
        mandate_sim::characters::player_character(st),
    ) else {
        return Vec::new();
    };
    let Some(topic) = c.talk_topic("topic.small_talk") else {
        return Vec::new();
    };
    let high = |id: &str| lines.get(id).is_some_and(|x| x.0 >= REACTIVE_PRIORITY);
    let week = talk::week_of(st.calendar.date);
    let mut out = Vec::new();
    for s in talk::present(st, c) {
        if !met.contains(&s) {
            continue;
        }
        let ctx = Ctx {
            st,
            content: c,
            town: pl.home(),
            me,
            speaker: s,
            about: None,
            here: pl.location,
            cap: knows::discretion_cap(st, c, s, me, Openness::default()),
        };
        let n = pl.talk.this_week(s, week).count() as u32;
        let greeting = talk::greeting(st, c, s);
        let opening = if greeting.is_some() {
            reply::Opening::Greeted
        } else {
            reply::Opening::Opener { n }
        };
        let r = reply::compose_reply(&ctx, topic, pl.talk.used_by(s), week, n, opening);
        let mut said: Vec<String> = r.parts.iter().map(|p| p.line.id.clone()).collect();
        said.extend(greeting.map(|g| g.line));
        said.retain(|l| high(l));
        out.push(said);
    }
    out
}

fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn share(n: u32, d: u32) -> Option<f64> {
    (d > 0).then(|| r3(f64::from(n) / f64::from(d)))
}

/// Play one career with a strategy and read its conversations.
fn career(content: &Arc<ContentBundle>, seed: u64, strategy: &str, years: u32) -> Option<Value> {
    let mut e: Engine = generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        content.clone(),
    )
    .ok()?;
    let start = e.state().calendar.date;
    let end = start.add_days(years * 365);
    let start_turn = e.state().calendar.turn;
    let lines: BTreeMap<&str, (u8, TalkOnce)> = content
        .talk_lines
        .iter()
        .map(|l| (l.id.as_str(), (l.priority, l.once)))
        .collect();
    let cap = usize::from(content.talk.heard_once_cap);
    let mut t = Tally::default();
    let mut met: BTreeSet<CharacterId> = BTreeSet::new();
    let mut said: BTreeSet<(CharacterId, String)> = BTreeSet::new();
    let mut once_said: BTreeSet<(String, Option<CharacterId>)> = BTreeSet::new();
    let mut next = e
        .state()
        .player
        .as_ref()
        .map_or(0, |p| p.talk.ids.peek_next());
    loop {
        if let Some(pl) = e.state().player.as_ref() {
            let under_cap = pl.talk.heard_once.len() < cap;
            for x in pl.talk.log.iter().filter(|x| x.id.0 >= next) {
                t.talks += 1;
                let recurring = !met.insert(x.speaker);
                let mut reactive = false;
                for p in &x.parts {
                    let (priority, once) = lines
                        .get(p.line.as_str())
                        .copied()
                        .unwrap_or((0, TalkOnce::None));
                    t.by_priority[usize::from(priority.min(3))] += 1;
                    reactive |= priority >= REACTIVE_PRIORITY;
                    if p.part == TalkPart::Substance {
                        t.substance += 1;
                        if !said.insert((x.speaker, p.line.clone())) {
                            t.repeats += 1;
                        }
                    }
                    let scope = match once {
                        TalkOnce::None => continue,
                        TalkOnce::Speaker => Some(x.speaker),
                        TalkOnce::Run => None,
                    };
                    if !once_said.insert((p.line.clone(), scope)) && under_cap {
                        t.once_violations += 1;
                    }
                }
                let row = t.topics.entry(x.topic.clone()).or_default();
                row.0 += 1;
                row.1 += u32::from(reactive);
                if recurring {
                    t.recurring += 1;
                    if reactive {
                        t.reactive += 1;
                    }
                }
            }
            next = pl.talk.ids.peek_next();
            for r in probe(&e, &met, &lines) {
                t.probe.0 += 1;
                t.probe.1 += u32::from(!r.is_empty());
                for l in r {
                    *t.probe_lines.entry(l).or_default() += 1;
                }
            }
        }
        if e.state().calendar.date >= end {
            break;
        }
        bots::play_turn_from(&mut e, content, strategy, start_turn);
        if e.apply(Command::EndTurn).is_err() {
            break;
        }
    }
    Some(json!({
        "seed": seed,
        "strategy": strategy,
        "talks": t.talks,
        "recurring_talks": t.recurring,
        "reactive_talks": t.reactive,
        "reactive_share": share(t.reactive, t.recurring),
        "substance_lines": t.substance,
        "repeated_lines": t.repeats,
        "line_repeat_rate": share(t.repeats, t.substance),
        "once_violations": t.once_violations,
        "lines_by_priority": t.by_priority,
        "probe_talks": t.probe.0,
        "probe_reactive": t.probe.1,
        "probe_reactive_share": share(t.probe.1, t.probe.0),
        "probe_lines": t.probe_lines,
        "topics": t.topics,
        "heard_once": e.state().player.as_ref().map_or(0, |p| p.talk.heard_once.len()),
        "state_hash": e.state_hash(),
    }))
}

/// Careers per strategy and seed, with each strategy's totals.
pub fn coverage(content: &Arc<ContentBundle>, a: &TalkArgs) -> Value {
    let jobs: Vec<(String, u64)> = a
        .strategies
        .iter()
        .flat_map(|s| (1..=a.seeds).map(move |seed| (s.clone(), seed)))
        .collect();
    let rows: Vec<Value> = runner::par_map(&jobs, runner::threads(), |(s, seed)| {
        career(content, *seed, s, a.years)
    })
    .into_iter()
    .flatten()
    .collect();
    let sum = |rs: &[&Value], k: &str| -> u32 {
        rs.iter().map(|r| r[k].as_u64().unwrap_or(0) as u32).sum()
    };
    let mut by_strategy = serde_json::Map::new();
    for s in &a.strategies {
        let rs: Vec<&Value> = rows.iter().filter(|r| r["strategy"] == *s).collect();
        by_strategy.insert(
            s.clone(),
            json!({
                "careers": rs.len(),
                "talks": sum(&rs, "talks"),
                "recurring_talks": sum(&rs, "recurring_talks"),
                "reactive_share": share(sum(&rs, "reactive_talks"), sum(&rs, "recurring_talks")),
                "line_repeat_rate": share(sum(&rs, "repeated_lines"), sum(&rs, "substance_lines")),
                "once_violations": sum(&rs, "once_violations"),
                "probe_reactive_share": share(sum(&rs, "probe_reactive"), sum(&rs, "probe_talks")),
            }),
        );
    }
    let all: Vec<&Value> = rows.iter().collect();
    let violations = sum(&all, "once_violations");
    json!({
        "seeds": a.seeds,
        "years": a.years,
        "strategies": by_strategy,
        "once_violations": violations,
        "reactive_share": share(sum(&all, "reactive_talks"), sum(&all, "recurring_talks")),
        "line_repeat_rate": share(sum(&all, "repeated_lines"), sum(&all, "substance_lines")),
        "probe_reactive_share": share(sum(&all, "probe_reactive"), sum(&all, "probe_talks")),
        "gates": {
            "once_violations": { "bar": 0, "pass": violations == 0, "enforced": true },
            "reactive_share": { "target": 0.25, "source": "ENGAGEMENT §4.8 (E12 checks it)", "enforced": false },
        },
        "rows": rows,
    })
}
