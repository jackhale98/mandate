//! Moments (DEC-121): the few things of a career that someone says to the
//! player's face, on the conversation screen, instead of a line in a list.
//!
//! - **How a crisis ended** ([`MomentView`], `ending`): the exit's own text,
//!   and what someone of the arc's cast makes of it (`ExitDef::moment`).
//! - **The career's first law** (`law`): the tally, and a word from a member
//!   who voted for it.
//! - **Election night**: the player's race counted in steps
//!   ([`CountView`]), then what the opponent and someone of the player's own
//!   party say ([`NightLineView`]).
//!
//! Everything is read from what the engine already keeps: who speaks, what
//! is said and the figures are chosen here, and the client only shows them
//! in order. Facts and Fluent keys only (DEC-054).

use crate::act::policy_args;
use crate::characters::{PersonRefView, person_ref};
use crate::pocket::TextView;
use mandate_content::StageDef;
use mandate_core::SimDate;
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use mandate_core::rng::Stream;
use mandate_sim::Engine;
use mandate_sim::arcs::ArcId;
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::events::EventKind;
use mandate_sim::policy::PolicyInstance;
use mandate_sim::politics::elections::RaceResult;
use mandate_sim::politics::{self, PoliticianId};
use mandate_sim::skip::SummaryItem;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// A big thing that happened in the night, told by someone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MomentView {
    /// `ending` (a crisis is over) | `law` (the career's first law).
    pub kind: String,
    /// What it is about: the storyline's title, or the law's name.
    pub title: TextView,
    /// What happened, as the record has it.
    pub text: TextView,
    /// Who tells the player, and what they say. Neither where nobody fits
    /// (the speaker would be the player, or every vote was against).
    pub person: Option<PersonRefView>,
    pub line: Option<TextView>,
    /// What the paper made of it.
    pub headline: Option<TextView>,
    /// The event to ask "Why?" about, while the log keeps it.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

/// The night's moments, in the order things happened: how the crises the
/// player knew of ended, then their first law.
pub(crate) fn moments(engine: &Engine, items: &[SummaryItem]) -> Vec<MomentView> {
    let mut out: Vec<MomentView> = Vec::new();
    for i in items {
        let m = match i {
            SummaryItem::Arc {
                run, stage, step, ..
            } if step == "ended" => ending(engine, ArcId(*run), stage),
            _ => None,
        };
        out.extend(m);
    }
    for i in items {
        if let SummaryItem::LawEnacted { policy, mine: true } = i {
            out.extend(first_law(engine, *policy));
        }
    }
    out
}

/// Someone who speaks to the player's face, by name: what is aimed at the
/// player is never gated (DEC-091). None for the player themself.
fn teller(engine: &Engine, id: CharacterId) -> Option<PersonRefView> {
    if characters::player_character(engine.state()) == Some(id) {
        return None;
    }
    person_ref(engine, id)
}

fn ending(engine: &Engine, run: ArcId, exit: &str) -> Option<MomentView> {
    let st = engine.state();
    let content = engine.content();
    let past = st.arcs.past.iter().find(|p| p.id == run)?;
    let def = content.arc(&past.template)?;
    let x = def.stage(exit)?.exit.as_ref()?;
    let told = x.moment.as_ref()?;
    // The log's own line, with the facts as they were.
    let event = st
        .events
        .iter()
        .rev()
        .find(|e| matches!(&e.kind, EventKind::ArcEnded { arc, .. } if *arc == run.0))?;
    let v = crate::views::event_view(event, engine);
    let person = past
        .cast
        .iter()
        .find(|c| c.role == told.speaker)
        .and_then(|c| match c.actor {
            mandate_sim::arcs::ArcActor::Person { id } => teller(engine, id),
            _ => None,
        });
    Some(MomentView {
        kind: "ending".into(),
        title: TextView::of(def.title_key.clone(), v.args.clone()),
        text: TextView::of(v.text_key, v.args.clone()),
        line: person
            .is_some()
            .then(|| TextView::of(told.line_key.clone(), v.args.clone())),
        person,
        headline: x
            .headline_key
            .as_ref()
            .map(|k| TextView::of(k.clone(), v.args.clone())),
        event: crate::why::askable(engine, event.id),
    })
}

/// The law passed in the night, if it is the first of the player's in this
/// career. (Someone who takes over a politician with a past may have laws
/// from before play began: they do not count, and the words never say this
/// one is the first they ever wrote.)
fn first_law(engine: &Engine, policy: u32) -> Option<MomentView> {
    let st = engine.state();
    let me = st.player.as_ref()?.politician;
    let p = st.policy.instances.get(policy as usize)?;
    let on = p.enacted_on?;
    let play_began = st
        .meta
        .start_date
        .add_days(engine.content().tuning.burn_in_years as u32 * mandate_core::time::DAYS_PER_YEAR);
    let earlier = st.policy.instances.iter().any(|o| {
        o.id != p.id
            && o.sponsor == Some(me)
            && o.enacted_on
                .is_some_and(|d| d >= play_began && (d, o.id) < (on, p.id))
    });
    if earlier {
        return None;
    }
    let mut args = BTreeMap::new();
    policy_args(engine, p.id.0, &mut args);
    args.insert(
        "place".into(),
        mandate_sim::arcs::cast::jurisdiction_name(&st.world, p.at()),
    );
    // The last count of ballots on it (a signature is not one).
    let tally = p.votes.iter().rev().find(|v| v.passed && v.yes + v.no > 1);
    let key = match tally {
        Some(v) => {
            args.insert("yes".into(), v.yes.to_string());
            args.insert("no".into(), v.no.to_string());
            "moment-law-first"
        }
        None => "moment-law-first-signed",
    };
    let supporter = supporter(engine, p, me);
    let person = supporter.and_then(|(id, _)| teller(engine, id));
    let line = person.as_ref().and(supporter).map(|(_, own)| {
        TextView::of(
            if own {
                "moment-law-own"
            } else {
                "moment-law-other"
            },
            args.clone(),
        )
    });
    Some(MomentView {
        kind: "law".into(),
        title: TextView::of("moment-law-title", args.clone()),
        text: TextView::of(key, args),
        person,
        line,
        headline: None,
        event: crate::why::thread_event(
            &st.events,
            mandate_sim::spine::Thread::Bill(p.id.0),
            |k| matches!(k, EventKind::PolicyEnacted { .. }),
        ),
    })
}

/// A member who voted for the bill, and whether they are of the player's
/// party: of those the record shows voting yes (their party cast no vote
/// against it), the one who thinks best of the player.
fn supporter(engine: &Engine, p: &PolicyInstance, me: PoliticianId) -> Option<(CharacterId, bool)> {
    let st = engine.state();
    let v = p
        .votes
        .iter()
        .rev()
        .find(|v| v.passed && !v.blocs.is_empty())?;
    let c = engine.content().constitutions.get(&st.meta.constitution)?;
    let body = match c
        .tier(p.tier)?
        .procedure("ordinance")?
        .stages
        .get(v.stage as usize)?
    {
        StageDef::Vote { body, .. } => body,
        StageDef::Sign { .. } => return None,
    };
    let my_party = st.politics.get(me)?.party;
    let mut them: Vec<(f32, PoliticianId, CharacterId, bool)> =
        politics::members_of(&st.politics, body, p.at())
            .iter()
            .filter(|m| **m != me && !v.crossed.iter().any(|x| x.0 == m.0))
            .filter_map(|m| st.politics.get(*m))
            .filter(|m| {
                v.blocs
                    .iter()
                    .any(|b| b.party == m.party.map(|x| x.0) && b.yes > 0 && b.no == 0)
            })
            .map(|m| {
                (
                    characters::opinion_between(&st.politics, m.id, me),
                    m.id,
                    m.character,
                    m.party.is_some() && m.party == my_party,
                )
            })
            .collect();
    them.stable_sort_by(|a, b| b.0.pcmp(&a.0).then(a.1.cmp(&b.1)));
    them.first().map(|x| (x.2, x.3))
}

// --- Election night ---------------------------------------------------------------------

/// The player's race as it was counted: the real totals, in parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountView {
    /// The candidates in the order the count names them (the player first,
    /// then as the last polls had them), so the order gives nothing away.
    pub rows: Vec<CountRowView>,
    /// Before the last ballot, soonest first; the result itself is the
    /// race's.
    pub steps: Vec<CountStepView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountRowView {
    pub name: String,
    pub party: Option<u32>,
    pub is_player: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountStepView {
    /// How much of the vote is in, in percent.
    pub counted: u32,
    /// Votes so far, by row.
    pub votes: Vec<u32>,
    /// Shares of the votes so far (0..1), by row.
    pub shares: Vec<f64>,
    /// How it stands for the player (`night-count-ahead`, `-behind`,
    /// `-level`), with the votes in it.
    pub status: TextView,
}

/// What someone says on election night.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NightLineView {
    /// `opponent` | `party`.
    pub who: String,
    pub person: PersonRefView,
    pub line: TextView,
}

/// The parts of the count shown before the result, in percent of the vote,
/// and how far a candidate's part may run ahead of or behind their total.
const COUNTED: [(u32, f64); 2] = [(30, 0.14), (70, 0.05)];
const KEY_COUNT: u64 = 0xC0C7_0001;

/// The count of a race the player ran in: each candidate's own total,
/// taken in parts by a keyed draw (nothing advances, and the same night
/// reads the same way twice).
pub(crate) fn count_view(engine: &Engine, r: &RaceResult, me: PoliticianId) -> Option<CountView> {
    if r.candidates.len() < 2 || !r.candidates.iter().any(|c| c.politician == me) {
        return None;
    }
    let st = engine.state();
    let mut order: Vec<usize> = (0..r.candidates.len()).collect();
    order.stable_sort_by(|a, b| {
        let (a, b) = (&r.candidates[*a], &r.candidates[*b]);
        (b.politician == me)
            .cmp(&(a.politician == me))
            .then(
                b.final_poll
                    .unwrap_or(0.0)
                    .pcmp(&a.final_poll.unwrap_or(0.0)),
            )
            .then(a.politician.cmp(&b.politician))
    });
    let steps = COUNTED
        .iter()
        .enumerate()
        .map(|(k, (pct, spread))| {
            let votes: Vec<u32> = order
                .iter()
                .map(|i| {
                    let c = &r.candidates[*i];
                    let mut rng = st.rng.keyed(
                        Stream::Polling,
                        &[
                            KEY_COUNT,
                            u64::from(r.date.0),
                            u64::from(c.politician.0),
                            k as u64,
                        ],
                    );
                    let part = f64::from(*pct) / 100.0 * (1.0 + rng.range_f64(-spread, *spread));
                    (c.votes as f64 * part).round().pmin(f64::from(u32::MAX)) as u32
                })
                .collect();
            let all: u64 = votes.iter().map(|v| u64::from(*v)).sum();
            let mine = votes[0];
            let best = votes[1..].iter().copied().max().unwrap_or(0);
            let status = match mine.cmp(&best) {
                std::cmp::Ordering::Greater => "night-count-ahead",
                std::cmp::Ordering::Less => "night-count-behind",
                std::cmp::Ordering::Equal => "night-count-level",
            };
            CountStepView {
                counted: *pct,
                shares: votes
                    .iter()
                    .map(|v| f64::from(*v) / all.max(1) as f64)
                    .collect(),
                status: TextView::new(status).with("votes", mine.abs_diff(best).to_string()),
                votes,
            }
        })
        .collect();
    Some(CountView {
        rows: order
            .iter()
            .map(|i| {
                let c = &r.candidates[*i];
                CountRowView {
                    name: crate::campaign::name_of(engine, c.politician),
                    party: c.party.map(|p| p.0),
                    is_player: c.politician == me,
                }
            })
            .collect(),
        steps,
    })
}

/// A margin under this share of the vote is a close one.
const CLOSE: f32 = 0.06;
/// An opponent who thinks this little of the player is not gracious.
const BITTER: f32 = -30.0;

/// What is said to the player once the result is in: the strongest of the
/// others concedes or takes the race, then someone of the player's party.
pub(crate) fn night_lines(
    engine: &Engine,
    last: Option<SimDate>,
    held: bool,
) -> Vec<NightLineView> {
    let st = engine.state();
    let mut out = Vec::new();
    let Some(me) = st.player.as_ref().map(|p| p.politician) else {
        return out;
    };
    let Some(r) = st
        .politics
        .elections
        .results
        .iter()
        .find(|r| Some(r.date) == last && r.candidates.iter().any(|c| c.politician == me))
    else {
        return out;
    };
    let won = r.winner == me;
    let mine = r.candidates.iter().find(|c| c.politician == me);
    let other = r
        .candidates
        .iter()
        .filter(|c| c.politician != me)
        .max_by(|a, b| a.votes.cmp(&b.votes).then(b.politician.cmp(&a.politician)));
    if let (Some(mine), Some(other)) = (mine, other)
        && let Some(p) = st.politics.get(other.politician)
        && let Some(person) = teller(engine, p.character)
    {
        let tone = if characters::opinion_between(&st.politics, other.politician, me) <= BITTER {
            "bitter"
        } else if (mine.share - other.share).abs() < CLOSE {
            "close"
        } else {
            "clear"
        };
        let side = if won { "concede" } else { "win" };
        out.push(NightLineView {
            who: "opponent".into(),
            person,
            line: TextView::new(format!("night-{side}-{tone}"))
                .with("votes", mine.votes.abs_diff(other.votes).to_string()),
        });
    }
    if let Some(party) = st.politics.get(me).and_then(|p| p.party) {
        let home = st.player.as_ref().map(|p| p.home());
        let mut own: Vec<(f32, PoliticianId, CharacterId)> = st
            .politics
            .politicians
            .iter()
            .filter(|p| {
                p.id != me
                    && p.party == Some(party)
                    && home.is_some_and(|h| p.municipality() == h.0)
                    && !r.candidates.iter().any(|c| c.politician == p.id)
            })
            .map(|p| {
                (
                    characters::opinion_between(&st.politics, p.id, me),
                    p.id,
                    p.character,
                )
            })
            .collect();
        own.stable_sort_by(|a, b| b.0.pcmp(&a.0).then(a.1.cmp(&b.1)));
        if let Some(person) = own.first().and_then(|x| teller(engine, x.2)) {
            let key = match (won, held) {
                (true, true) => "night-party-held",
                (true, false) => "night-party-won",
                (false, true) => "night-party-unseated",
                (false, false) => "night-party-lost",
            };
            out.push(NightLineView {
                who: "party".into(),
                person,
                line: TextView::new(key),
            });
        }
    }
    out
}
