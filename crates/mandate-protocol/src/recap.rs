//! The night's recap (M6 checklist "While you were away", owner
//! 2026-12-09): one sheet after the night between two turns that says what
//! happened and why. It is the front of the morning's edition (the home
//! paper's masthead) and stays readable from the newspaper and the
//! Notebook for the last few nights (`mandate_sim::recap::KEPT`).
//!
//! Built on the skip's summary: the engine keeps each night as the skip's
//! observer reads it (`mandate_sim::recap::Recap`: its items and the figures
//! before and after); this view adds, from what the engine already keeps,
//!
//! - **votes**: every tally of the night on a bill in the player's focus or
//!   of theirs (`PolicyInstance::votes`), with its parties' counts, the
//!   members who crossed their party's line, the player's own vote, and
//!   how it was decided (`how`, from the tallies alone);
//! - **the player's mark**: the impact lines new in the turn
//!   (`crate::mark::turn_impact`);
//! - **lobbying by others**: who worked on members for or against the
//!   player's bills and the bills before a body the player sits in (the
//!   NPC deeds log, `PoliticsState::npc_deeds`), and on a vote, how many
//!   members others had lobbied each way;
//! - **the press**: stories about the player the night ran (sifted ones
//!   among them), then the top stories in the player's home town;
//! - **a new top worry** in the player's focus (the snapshots');
//! - **changes in standing** with their reasons: the night's events that
//!   move each figure, and the month's own rules when a month turned.
//!
//! Items are ranked, most important first; the client shows the first few
//! and folds the rest. Facts and Fluent keys only (DEC-054); offices and
//! bodies are named by the constitution's ids (DEC-098).

use crate::act::{ask_args, item_line, policy_args};
use crate::places::LocationDto;
use crate::{DateView, TextView};
use mandate_content::condition::NpcDeedKind;
use mandate_content::{DecisionRule, StageDef};
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;
use mandate_core::time::Cadence;
use mandate_sim::Engine;
use mandate_sim::events::{EventId, EventKind};
use mandate_sim::policy::VoteRecord;
use mandate_sim::recap::Recap;
use mandate_sim::skip::SummaryItem;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Stories about the player the recap names at most.
pub const PRESS_LINES: usize = 3;
/// The town's own top stories (about others) it names at most.
pub const TOWN_PRESS_LINES: usize = 2;
/// Lobbying lines (one per bill and side: who led it, how many others
/// joined, how many members they worked on) it names at most.
pub const LOBBY_LINES: usize = 2;
/// Crossed members named on a vote at most.
pub const CROSSED_NAMED: usize = 6;

/// The night's recap.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapView {
    /// The turn the night ended.
    pub turn: u32,
    /// The night: the last day played and the morning after.
    pub from: DateView,
    pub to: DateView,
    /// The paper whose morning edition this is the front of (the home
    /// town's own, else the first that reaches it).
    pub outlet: Option<crate::OutletView>,
    /// The night's few big things, each told by someone on the conversation
    /// screen before the sheet opens (DEC-121). Their items are below too.
    pub moments: Vec<crate::moments::MomentView>,
    /// What happened, most important first.
    pub items: Vec<RecapItemView>,
    /// The player's figures that moved, with their reasons.
    pub changes: Vec<RecapChangeView>,
    /// Something in it is worth the sheet (the client opens it after the
    /// night's passage); a quiet night is still readable from the paper.
    pub notable: bool,
    /// The turns of the nights kept, oldest first (to read an earlier one).
    pub nights: Vec<u32>,
}

/// One thing the night held.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapItemView {
    /// `you`, `vote`, `mark`, `ask`, `rival`, `town`, `story`, `worry`,
    /// `press`, `other` (the sheet's groups, in this order of weight).
    pub group: String,
    pub text: TextView,
    /// The facts behind it: how a vote was decided, the player's act
    /// behind a mark, who ran a story.
    pub why: Vec<TextView>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vote: Option<RecapVoteView>,
    /// What a tap opens.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<RecapTargetDto>,
    /// The event to ask "Why?" about, while the log keeps it.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

/// What tapping an item goes to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[ts(tag = "type")]
pub enum RecapTargetDto {
    /// A bill or law: where it is voted on (the client's route for `vote`).
    Bill { policy: u32 },
    /// Someone: their sheet.
    Person { character: u32 },
    /// A place or a street the player can go to (walk-first: walking there).
    Place { location: LocationDto },
    /// A storyline (`QueryDto::Arc`).
    Arc { run: u32 },
    /// A decision (`QueryDto::Decision`).
    Decision { id: u32 },
}
mandate_core::internally_tagged!(RecapTargetDto, "type");

/// A tally of the night, as the record has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapVoteView {
    pub policy: u32,
    /// The stage: `stage-vote-<body>` or `stage-sign-<office>` (the
    /// constitution's ids).
    pub stage_key: String,
    pub passed: bool,
    /// A signature stage that was refused (with an override's tally, if
    /// the body tried one).
    pub veto: bool,
    pub yes: u32,
    pub no: u32,
    /// The yes votes it needed; none for a signature.
    pub needed: Option<u32>,
    /// By party (independents last); empty for a signature.
    pub blocs: Vec<RecapBlocView>,
    /// Members who voted against their party's line.
    pub crossed: Vec<RecapMemberView>,
    /// The player's own vote (`yes`, `no`), when they sat in the body; or
    /// none cast: `absent` (they had declared no vote) or `abstain` (owner,
    /// 2026-12-15: an undeclared player is absent).
    pub my_vote: Option<String>,
    /// The player cast no ballot, and one either way would have turned it.
    #[ts(as = "Option<bool>", optional)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub absent_turns: bool,
    pub sponsor_is_player: bool,
    /// Members of the body the player lobbied on the bill.
    pub lobbied: u32,
    /// Members others had lobbied for and against it (the NPCs' deeds,
    /// while the log keeps them).
    pub others_for: u32,
    pub others_against: u32,
    /// How it was decided: `yours` (the player's vote turned it), `crossed`
    /// (members who crossed their line turned it), `whip` (the parties'
    /// lines held it), `free` (no party whipped it), `signed`, `vetoed`,
    /// `unsigned` (the player held the signing office and neither signed
    /// nor vetoed it: the constitution's rule for an unsigned bill decided
    /// it; owner, 2026-12-16).
    /// Whatever decided it, a player who cast no ballot where one would
    /// have turned it is told so (`recap-absent-would-turn`).
    pub how: String,
}

/// One party's votes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapBlocView {
    pub party: Option<u32>,
    /// The party's name and short name; empty for members of no party.
    pub name: String,
    pub short: String,
    /// Its colour slot, as `PartyView.colour`.
    pub colour: Option<u32>,
    /// Its line: `yes`, `no` or `free`.
    pub line: String,
    pub yes: u32,
    pub no: u32,
}

/// A member who crossed their party's line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapMemberView {
    pub character: u32,
    pub name: String,
    /// Their party's short name.
    pub party: String,
    pub voted_yes: bool,
}

/// One of the player's figures before and after the night.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapChangeView {
    /// `approval_home` (net points, −100..100, in the player's own
    /// district: the Notebook's "You, in your ward"), `approval` (the
    /// same, town-wide), `standing`, `record`, `mandate`,
    /// `viability`, `legal_jeopardy`, `health` (0..100).
    pub figure: String,
    pub label_key: String,
    /// The figure's scale, said once (`recap-scale-approval`: net points,
    /// −100 to 100, as the Notebook shows them; `-track`, `-record`: out
    /// of 100).
    pub scale_key: String,
    #[ts(type = "number")]
    pub before: i64,
    #[ts(type = "number")]
    pub after: i64,
    /// What moved it, as far as the night's record says.
    pub reasons: Vec<TextView>,
}

/// An item while it is ranked.
struct Ranked {
    rank: u8,
    item: RecapItemView,
}

/// An item's weight (lower first): news about the player, the votes they
/// had a part in, their mark, asks that ended, the rival, the town's bad
/// news, a new top worry, the other votes and others lobbying on the
/// player's own bills are worth the sheet; a storyline's step, lobbying on
/// the other bills the player votes on, a new ask (both in Today already),
/// the press and the rest are told when it opens.
fn rank_of(group: &str) -> u8 {
    match group {
        "you" => 0,
        "vote_mine" => 1,
        "mark" => 2,
        "ask" => 3,
        "rival" => 4,
        "town" => 5,
        "worry" => 6,
        "lobby_mine" => 7,
        "vote" => 7,
        "story" => 8,
        "lobby" => 9,
        "ask_new" => 9,
        "press" => 10,
        _ => 11,
    }
}

/// The last rank worth opening the sheet for.
const NOTABLE_RANK: u8 = 7;

fn item(group: &str, text: TextView) -> Ranked {
    Ranked {
        rank: rank_of(group),
        item: RecapItemView {
            group: match group {
                "vote_mine" => "vote",
                "ask_new" => "ask",
                "lobby_mine" => "lobby",
                g => g,
            }
            .into(),
            text,
            why: Vec::new(),
            vote: None,
            to: None,
            event: None,
        },
    }
}

/// The latest night's recap (`turn` none), or the night that ended `turn`
/// while it is kept.
pub fn recap_view(engine: &Engine, turn: Option<u32>) -> Option<RecapView> {
    let st = engine.state();
    let kept = &st.act.recaps;
    let r = match turn {
        None => kept.last()?,
        Some(t) => kept.iter().find(|r| r.turn == t)?,
    };
    let mut out: Vec<Ranked> = Vec::new();
    votes(engine, r, &mut out);
    marks(engine, r, &mut out);
    items(engine, r, &mut out);
    worry(engine, r, &mut out);
    lobbying(engine, r, &mut out);
    press(engine, r, &mut out);
    out.stable_sort_by_key(|x| x.rank);
    let notable = out.iter().any(|x| x.rank <= NOTABLE_RANK);
    let items: Vec<RecapItemView> = out.into_iter().map(|x| x.item).collect();
    Some(RecapView {
        turn: r.turn,
        from: DateView::of(r.start.shown()),
        to: DateView::of(r.end.shown()),
        outlet: masthead(engine),
        moments: crate::moments::moments(engine, &r.items),
        changes: changes(engine, r),
        notable,
        nights: kept.iter().map(|r| r.turn).collect(),
        items,
    })
}

/// The home paper (a town's own outlet first).
fn masthead(engine: &Engine) -> Option<crate::OutletView> {
    let st = engine.state();
    let home = st.player.as_ref()?.home().0;
    let reach: Vec<_> = st
        .media
        .outlets
        .iter()
        .filter(|o| !o.social && o.covers(&st.world, home))
        .collect();
    let town = reach
        .iter()
        .find(|o| matches!(o.scope, mandate_sim::media::Scope::Town { .. }));
    town.or(reach.first())
        .map(|o| crate::media::outlet_view(engine.content(), o))
}

/// The night's days: after `from`, up to `to`.
fn in_night(r: &Recap, d: mandate_core::SimDate) -> bool {
    d > r.start.date && d <= r.end.date
}

/// The night's events.
fn night_events<'a>(
    engine: &'a Engine,
    r: &'a Recap,
) -> impl Iterator<Item = &'a mandate_sim::events::DomainEvent> + 'a {
    engine
        .state()
        .events
        .iter()
        .filter(move |e| e.id.0 >= r.from && e.id.0 < r.to)
}

/// The yes votes `rule` needs of `total`.
fn needed(rule: DecisionRule, total: u32) -> u32 {
    (0..=total)
        .find(|y| mandate_sim::policy::passes(rule, *y, total))
        .unwrap_or(total + 1)
}

/// The night's tallies on bills in the player's focus or of theirs.
fn votes(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    let st = engine.state();
    let content = engine.content();
    let Some(pl) = st.player.as_ref() else {
        return;
    };
    let me = pl.politician;
    let focus = pl.focus();
    let Some(c) = content.constitutions.get(&st.meta.constitution) else {
        return;
    };
    let my_char = st.politics.get(me).map(|p| p.character);
    for p in &st.policy.instances {
        let mine = p.sponsor == Some(me);
        let at = p.at();
        if !mine && !focus.contains(&at) {
            continue;
        }
        let Some(stages) = c
            .tier(p.tier)
            .and_then(|t| t.procedure("ordinance"))
            .map(|x| &x.stages)
        else {
            continue;
        };
        for v in p.votes.iter().filter(|v| in_night(r, v.date)) {
            let Some(stage) = stages.get(v.stage as usize) else {
                continue;
            };
            // Theirs when they voted, or sat in the body and cast none.
            let voted = v.player.is_some() || v.absent;
            let group = if mine || voted { "vote_mine" } else { "vote" };
            let mut it = item(group, TextView::new(""));
            let view = vote_view(engine, p, v, stage, my_char, mine);
            let mut args = BTreeMap::new();
            policy_args(engine, p.id.0, &mut args);
            args.insert("stage_key".into(), view.stage_key.clone());
            args.insert("yes".into(), v.yes.to_string());
            args.insert("no".into(), v.no.to_string());
            let key = match stage {
                StageDef::Sign { office, .. } => {
                    let name = mandate_sim::politics::holder_of(&st.politics, office, at)
                        .and_then(|h| st.politics.get(h))
                        .map(|h| h.full_name())
                        .unwrap_or_default();
                    args.insert("name".into(), name);
                    match (v.passed, v.yes + v.no > 1) {
                        // The player held the office and neither signed nor
                        // vetoed it (owner, 2026-12-16): the constitution's
                        // rule for an unsigned bill decided it.
                        (true, false) if v.absent && v.yes + v.no == 0 => "recap-vote-unsigned",
                        (false, false) if v.absent && v.yes + v.no == 0 => "recap-vote-pocket-veto",
                        (true, false) => "recap-vote-signed",
                        (false, false) => "recap-vote-vetoed",
                        (true, true) => "recap-vote-overridden",
                        (false, true) => "recap-vote-veto-held",
                    }
                }
                StageDef::Vote { .. } => {
                    if v.passed {
                        "recap-vote-passed"
                    } else {
                        "recap-vote-defeated"
                    }
                }
            };
            it.item.text = TextView::of(key, args);
            it.item.why = vote_why(&view);
            it.item.to = Some(RecapTargetDto::Bill { policy: p.id.0 });
            it.item.event = night_events(engine, r)
                .filter(|e| match &e.kind {
                    EventKind::PolicyEnacted { policy, .. }
                    | EventKind::PolicyFailed { policy, .. } => *policy == p.id.0,
                    _ => false,
                })
                .last()
                .and_then(|e| crate::why::askable(engine, e.id));
            it.item.vote = Some(view);
            out.push(it);
        }
    }
}

fn vote_view(
    engine: &Engine,
    p: &mandate_sim::policy::PolicyInstance,
    v: &VoteRecord,
    stage: &StageDef,
    my_char: Option<mandate_sim::characters::CharacterId>,
    mine: bool,
) -> RecapVoteView {
    let st = engine.state();
    let at = p.at();
    // The ballots cast; the seats are those and the player's, when they
    // sat in the body and cast none (`VoteRecord::absent`).
    let total = v.yes + v.no;
    let seats = total + u32::from(v.absent);
    let (stage_key, rule, body) = match stage {
        StageDef::Vote { body, rule } => (format!("stage-vote-{body}"), Some(*rule), Some(body)),
        StageDef::Sign {
            office,
            override_body,
            override_rule,
            ..
        } => {
            // A tally on a signature stage is the override's.
            let first = engine
                .content()
                .constitutions
                .get(&st.meta.constitution)
                .and_then(|c| c.tier(p.tier))
                .and_then(|t| t.procedure("ordinance"))
                .and_then(|x| {
                    x.stages.iter().find_map(|s| match s {
                        StageDef::Vote { body, .. } => Some(body),
                        StageDef::Sign { .. } => None,
                    })
                });
            (
                format!("stage-sign-{office}"),
                override_rule.filter(|_| total > 1),
                override_body.as_ref().or(first).filter(|_| total > 1),
            )
        }
    };
    let blocs: Vec<RecapBlocView> = v
        .blocs
        .iter()
        .map(|b| {
            let party = b
                .party
                .and_then(|id| st.politics.party(mandate_sim::politics::PartyId(id)));
            RecapBlocView {
                party: b.party,
                name: party.map(|x| x.name.clone()).unwrap_or_default(),
                short: party.map(|x| x.short.clone()).unwrap_or_default(),
                colour: party.map(|x| x.colour as u32),
                line: match b.line {
                    1 => "yes",
                    -1 => "no",
                    _ => "free",
                }
                .into(),
                yes: b.yes,
                no: b.no,
            }
        })
        .collect();
    let crossed: Vec<RecapMemberView> = v
        .crossed
        .iter()
        .take(CROSSED_NAMED)
        .filter_map(|(id, yes)| {
            let m = st.politics.get(mandate_sim::politics::PoliticianId(*id))?;
            Some(RecapMemberView {
                character: m.character.0,
                name: m.full_name(),
                party: m
                    .party
                    .and_then(|x| st.politics.party(x))
                    .map(|x| x.short.clone())
                    .unwrap_or_default(),
                voted_yes: *yes,
            })
        })
        .collect();
    // Members of the body the player lobbied on the bill (pressed, won
    // over or promised a favour: their memories of it).
    let lobbied = match (body, my_char) {
        (Some(b), Some(me)) => mandate_sim::politics::members_of(&st.politics, b, at)
            .iter()
            .filter_map(|m| st.politics.get(*m))
            .filter(|m| {
                st.politics.characters.get(m.character).is_some_and(|c| {
                    c.memories.iter().any(|x| {
                        x.actor == me
                            && x.subject
                                == Some(mandate_sim::characters::Subject::Policy { id: p.id.0 })
                            && matches!(
                                x.kind,
                                mandate_sim::characters::MemoryKind::LobbiedMe
                                    | mandate_sim::characters::MemoryKind::PressedMe
                                    | mandate_sim::characters::MemoryKind::PromisedFavour
                            )
                    })
                })
            })
            .count() as u32,
        _ => 0,
    };
    // Members others worked on, each way (one count per member and side).
    let (mut others_for, mut others_against) = (Vec::new(), Vec::new());
    for d in st
        .politics
        .npc_deeds
        .iter()
        .filter(|d| d.policy == Some(p.id.0) && d.on <= v.date && Some(d.by) != my_char)
    {
        let side = match d.deed {
            NpcDeedKind::LobbyFor => &mut others_for,
            NpcDeedKind::LobbyAgainst => &mut others_against,
            _ => continue,
        };
        if let Some(m) = d.person
            && !side.contains(&m)
        {
            side.push(m);
        }
    }
    // What the body's rule is taken of (`BodyDef.counts`): its seats, or
    // the ballots cast.
    let base = body
        .and_then(|b| {
            engine
                .content()
                .constitutions
                .get(&st.meta.constitution)
                .map(|c| mandate_sim::policy::rule_base(c, p.tier, b))
        })
        .unwrap_or_default();
    let of = base.total(seats, total);
    let need = rule.map(|r| needed(r, of));
    // A ballot the player did not cast would have turned it: one more yes,
    // or one more no, taken of the seats or of the ballots with theirs.
    let absent_turns = v.absent
        && rule.is_some_and(|rule| {
            let with = base.total(seats, total + 1);
            mandate_sim::policy::passes(rule, v.yes + 1, with) != v.passed
                || mandate_sim::policy::passes(rule, v.yes, with) != v.passed
        });
    let how = match rule {
        // No signature: the signer was absent (owner, 2026-12-16).
        None if v.absent && total == 0 => "unsigned".to_string(),
        None => if v.passed { "signed" } else { "vetoed" }.to_string(),
        Some(rule) => {
            let flips = |yes: u32| mandate_sim::policy::passes(rule, yes, of) != v.passed;
            let yours = v.player.is_some_and(|y| {
                let without = if y { v.yes - 1 } else { v.yes + 1 };
                flips(without.min(total))
            });
            // Had the members who crossed voted their party's line.
            let cy = v.crossed.iter().filter(|x| x.1).count() as u32;
            let cn = v.crossed.len() as u32 - cy;
            let crossed_turned = !v.crossed.is_empty() && flips(v.yes - cy + cn);
            if yours {
                "yours"
            } else if crossed_turned {
                "crossed"
            } else if v.blocs.iter().all(|b| b.line == 0) {
                "free"
            } else {
                "whip"
            }
            .to_string()
        }
    };
    RecapVoteView {
        policy: p.id.0,
        stage_key,
        passed: v.passed,
        veto: v.veto,
        yes: v.yes,
        no: v.no,
        needed: need,
        blocs,
        crossed,
        my_vote: match (v.player, v.absent) {
            (Some(y), _) => Some(if y { "yes" } else { "no" }.to_string()),
            (None, true) => Some(
                // An abstention was declared; else they were absent.
                match st
                    .player
                    .as_ref()
                    .and_then(|pl| st.politics.declared_votes.get(&(pl.politician.0, p.id.0)))
                {
                    Some(0) => "abstain",
                    _ => "absent",
                }
                .to_string(),
            ),
            (None, false) => None,
        },
        absent_turns,
        sponsor_is_player: mine,
        lobbied,
        others_for: others_for.len() as u32,
        others_against: others_against.len() as u32,
        how,
    }
}

/// How a vote was decided, and the player's part in it, as facts.
fn vote_why(v: &RecapVoteView) -> Vec<TextView> {
    let mut out = Vec::new();
    let crossed = v.crossed.len().to_string();
    if !matches!(v.how.as_str(), "signed" | "vetoed" | "unsigned") {
        out.push(TextView::new(format!("recap-how-{}", v.how)).with("n", crossed.clone()));
    }
    if v.how == "yours" && !v.crossed.is_empty() {
        out.push(TextView::new("recap-how-crossed-also").with("n", crossed));
    }
    match v.needed {
        Some(n) if v.passed => out.push(
            TextView::new("recap-margin-spare").with("n", v.yes.saturating_sub(n).to_string()),
        ),
        Some(n) => out.push(
            TextView::new("recap-margin-short").with("n", n.saturating_sub(v.yes).to_string()),
        ),
        None => {}
    }
    if v.sponsor_is_player {
        out.push(TextView::new("recap-you-sponsored"));
    }
    match v.my_vote.as_deref() {
        // The signer who neither signed nor vetoed (owner, 2026-12-16).
        Some("absent") if v.how == "unsigned" => out.push(TextView::new("recap-you-absent-signer")),
        Some("absent") => out.push(TextView::new("recap-you-absent")),
        Some("abstain") => out.push(TextView::new("recap-you-abstained")),
        Some(m) => out.push(TextView::new("recap-you-voted").with("vote", m.to_string())),
        None => {}
    }
    if v.absent_turns {
        out.push(TextView::new("recap-absent-would-turn"));
    }
    if v.lobbied > 0 {
        out.push(TextView::new("recap-you-lobbied").with("n", v.lobbied.to_string()));
    }
    if v.others_for + v.others_against > 0 {
        out.push(
            TextView::new("recap-others-lobbied")
                .with("for", v.others_for.to_string())
                .with("against", v.others_against.to_string()),
        );
    }
    out
}

/// What the turn changed because of the player.
fn marks(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    for l in crate::mark::turn_impact(engine, r.turn) {
        let mut it = item("mark", l.change.clone());
        it.item.why = std::iter::once(l.cause.clone())
            .chain(l.promise.clone())
            .collect();
        it.item.to = match (l.arc, l.hood, l.law) {
            (Some(run), _, _) => Some(RecapTargetDto::Arc { run }),
            (_, Some(h), _) => place_target(
                engine,
                mandate_sim::places::Location::Street {
                    neighborhood: mandate_sim::world::NeighborhoodId(h),
                },
            ),
            (_, _, Some(policy)) => Some(RecapTargetDto::Bill { policy }),
            _ => None,
        };
        out.push(it);
    }
}

/// A place the player can go to, as a target.
fn place_target(engine: &Engine, loc: mandate_sim::places::Location) -> Option<RecapTargetDto> {
    mandate_sim::places::validate_move(engine.state(), loc)
        .ok()
        .map(|_| RecapTargetDto::Place {
            location: LocationDto::of(loc),
        })
}

/// The observer's items: who the player is, asks (one line each, an ask
/// that came and went overnight joined), the rival, the town, storylines.
fn items(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    let st = engine.state();
    // The kept events belong to the last items that keep one.
    let mut unkept = r.items.iter().filter(|i| i.keeps_event()).count();
    unkept = unkept.saturating_sub(r.events.len());
    let mut kept_ev = r.events.iter();
    let mut kept = Vec::with_capacity(r.items.len());
    for i in &r.items {
        let mut ev = None;
        if i.keeps_event() {
            if unkept > 0 {
                unkept -= 1;
            } else {
                ev = kept_ev.next().map(|e| EventId(*e));
            }
        }
        kept.push(ev);
    }
    // Asks offered in the night, by id.
    let offered: Vec<u32> = r
        .items
        .iter()
        .filter_map(|i| match i {
            SummaryItem::AskOffered { ask, .. } => Some(*ask),
            _ => None,
        })
        .collect();
    let resolved: Vec<u32> = r
        .items
        .iter()
        .filter_map(|i| match i {
            SummaryItem::AskResolved { ask, .. } => Some(*ask),
            _ => None,
        })
        .collect();
    // A storyline once, at its latest step.
    let mut arcs_seen: Vec<u32> = Vec::new();
    for (i, ev) in r.items.iter().zip(kept).rev() {
        let line = || {
            let l = item_line(engine, i, ev);
            (TextView::of(l.text_key, l.args), l.event, l.decision)
        };
        let group = match i {
            SummaryItem::Election { .. }
            | SummaryItem::Scandal { .. }
            | SummaryItem::Deselected
            | SummaryItem::NotNominated { .. }
            | SummaryItem::Case { .. }
            | SummaryItem::Imprisoned { .. }
            | SummaryItem::Released
            | SummaryItem::Defaulted { .. } => "you",
            SummaryItem::Rumour { .. } => "press",
            SummaryItem::RivalChanged { .. } => "rival",
            SummaryItem::Disaster { .. }
            | SummaryItem::PlantClosure { .. }
            | SummaryItem::PlantNotice { .. } => "town",
            SummaryItem::Crisis { began, .. } => {
                if *began {
                    "town"
                } else {
                    "other"
                }
            }
            SummaryItem::Arc { run, .. } => {
                if arcs_seen.contains(run) {
                    continue;
                }
                arcs_seen.push(*run);
                "story"
            }
            SummaryItem::AskOffered { ask, .. } => {
                // Told with its end when it ended overnight too.
                if resolved.contains(ask) {
                    continue;
                }
                "ask_new"
            }
            SummaryItem::AskResolved { .. } => "ask",
            // The night's tallies tell these, with their counts.
            SummaryItem::LawEnacted { .. }
            | SummaryItem::BillFailed { .. }
            | SummaryItem::Voted { .. }
            | SummaryItem::Answered { .. } => continue,
            SummaryItem::BillWithdrawn { .. }
            | SummaryItem::LawEnded { .. }
            | SummaryItem::Recession { .. }
            | SummaryItem::Proposal { .. }
            | SummaryItem::Chapter { .. } => "other",
        };
        let (mut text, event, decision) = line();
        let mut it = item(group, TextView::new(""));
        match i {
            SummaryItem::AskResolved {
                ask,
                template,
                outcome,
            } => {
                let mut args = BTreeMap::new();
                let lapsed = ask_args(engine, *ask, template, &mut args);
                let came = offered.contains(ask);
                let key = match (outcome.as_str(), came) {
                    ("kept", _) => "recap-ask-kept",
                    ("broken", _) => "recap-ask-broken",
                    ("void", true) => "recap-ask-came-void",
                    ("void", false) => "recap-ask-void",
                    (_, true) => "recap-ask-came-lapsed",
                    _ if lapsed => "recap-ask-lapsed",
                    _ => "recap-ask-declined",
                };
                text = TextView::of(key, args);
                it.item.to = asker(engine, *ask);
            }
            SummaryItem::AskOffered { ask, .. } => it.item.to = asker(engine, *ask),
            SummaryItem::RivalChanged { rival, .. } => {
                it.item.to = Some(RecapTargetDto::Person { character: *rival });
            }
            SummaryItem::Arc { run, .. } => it.item.to = Some(RecapTargetDto::Arc { run: *run }),
            SummaryItem::PlantNotice { plant, .. } => {
                it.item.to = st
                    .economy
                    .plants
                    .iter()
                    .find(|p| p.id.0 == *plant)
                    .and_then(|p| {
                        place_target(
                            engine,
                            mandate_sim::places::Location::Place { place: p.place },
                        )
                    });
            }
            _ => {}
        }
        if let Some(d) = decision {
            it.item.to = Some(RecapTargetDto::Decision { id: d });
        }
        it.item.text = text;
        it.item.event = event;
        out.push(it);
    }
}

/// The person who asked, when a person did.
fn asker(engine: &Engine, ask: u32) -> Option<RecapTargetDto> {
    let asks = &engine.state().asks;
    let id = mandate_sim::asks::AskId(ask);
    let a = asks.get(id).or_else(|| asks.past(id))?;
    match a.asker {
        mandate_sim::asks::Asker::Person { id } => Some(RecapTargetDto::Person { character: id.0 }),
        _ => None,
    }
}

/// A new strongest worry in the player's focus.
fn worry(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    let content = engine.content();
    let st = engine.state();
    let (Some(now), was) = (&r.end.worry, &r.start.worry) else {
        return;
    };
    if Some(now) == was.as_ref() {
        return;
    }
    let name = |id: &str| {
        content
            .concerns
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name_key.clone())
    };
    let Some(now_key) = name(now) else {
        return;
    };
    let place = st
        .player
        .as_ref()
        .and_then(|p| p.focus().first().copied())
        .map(|j| mandate_sim::arcs::cast::jurisdiction_name(&st.world, j))
        .unwrap_or_default();
    let mut t = TextView::new("recap-worry-new")
        .with("now_key", now_key)
        .with("place", place);
    if let Some(w) = was.as_deref().and_then(name) {
        t = t.with("was_key", w);
    } else {
        t.key = "recap-worry-first".into();
    }
    out.push(item("worry", t));
}

/// Whether the player sits in the body that votes a bill first (the
/// constitution's procedure for its tier).
fn votes_on(engine: &Engine, p: &mandate_sim::policy::PolicyInstance) -> bool {
    let st = engine.state();
    let Some(me) = st.player.as_ref().map(|x| x.politician) else {
        return false;
    };
    engine
        .content()
        .constitutions
        .get(&st.meta.constitution)
        .and_then(|c| c.tier(p.tier))
        .and_then(|t| t.procedure("ordinance"))
        .and_then(|x| {
            x.stages.iter().find_map(|s| match s {
                StageDef::Vote { body, .. } => Some(body),
                StageDef::Sign { .. } => None,
            })
        })
        .is_some_and(|b| mandate_sim::politics::members_of(&st.politics, b, p.at()).contains(&me))
}

/// One lobbying line while it is gathered: whose bill, who lobbied, the
/// bill, the side, and the members they worked on.
struct Lobbying {
    mine: bool,
    policy: u32,
    pro: bool,
    /// The lobbyists, each with the members they worked on, in the order
    /// they first lobbied.
    by: Vec<(u32, Vec<u32>)>,
    /// The members worked on, by anyone (each once).
    members: Vec<u32>,
}

/// Others' lobbying in the turn that ended (the NPCs' deeds): on the
/// player's own bills, then on the bills before a body the player sits in.
/// One line per bill and side, naming who led it (the one who worked on the
/// most members, the first on a tie), how many others joined and how many
/// members were worked on; the player's bills first, at most
/// [`LOBBY_LINES`].
fn lobbying(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    let st = engine.state();
    let Some(pl) = st.player.as_ref() else {
        return;
    };
    let me = pl.politician;
    let my_char = st.politics.get(me).map(|p| p.character);
    let mut lines: Vec<Lobbying> = Vec::new();
    for d in st
        .politics
        .npc_deeds
        .iter()
        .filter(|d| d.on >= r.start.date && d.on < r.end.date && Some(d.by) != my_char)
    {
        let pro = match d.deed {
            NpcDeedKind::LobbyFor => true,
            NpcDeedKind::LobbyAgainst => false,
            _ => continue,
        };
        let (Some(policy), Some(member)) = (d.policy, d.person) else {
            continue;
        };
        let Some(p) = st.policy.instances.get(policy as usize) else {
            continue;
        };
        let mine = p.sponsor == Some(me);
        if !mine && !votes_on(engine, p) {
            continue;
        }
        let l = match lines
            .iter_mut()
            .position(|l| l.policy == policy && l.pro == pro)
        {
            Some(i) => &mut lines[i],
            None => {
                lines.push(Lobbying {
                    mine,
                    policy,
                    pro,
                    by: Vec::new(),
                    members: Vec::new(),
                });
                let i = lines.len() - 1;
                &mut lines[i]
            }
        };
        if !l.members.contains(&member.0) {
            l.members.push(member.0);
        }
        match l.by.iter_mut().find(|(b, _)| *b == d.by.0) {
            Some((_, worked)) => {
                if !worked.contains(&member.0) {
                    worked.push(member.0);
                }
            }
            None => l.by.push((d.by.0, vec![member.0])),
        }
    }
    lines.stable_sort_by_key(|l| !l.mine);
    for l in lines.into_iter().take(LOBBY_LINES) {
        // The lead: the most members worked on, the first to lobby on a tie.
        let Some(lead) =
            l.by.iter()
                .enumerate()
                .max_by_key(|(i, (_, worked))| (worked.len(), std::cmp::Reverse(*i)))
                .map(|(_, (b, _))| *b)
        else {
            continue;
        };
        let mut args = BTreeMap::new();
        policy_args(engine, l.policy, &mut args);
        args.insert(
            "name".into(),
            crate::person_ref(engine, mandate_sim::characters::CharacterId(lead))
                .map(|p| p.name)
                .unwrap_or_default(),
        );
        args.insert("more".into(), (l.by.len() - 1).to_string());
        args.insert("n".into(), l.members.len().to_string());
        let key = match (l.mine, l.pro) {
            (true, true) => "recap-lobby-mine-for",
            (true, false) => "recap-lobby-mine-against",
            (false, true) => "recap-lobby-for",
            (false, false) => "recap-lobby-against",
        };
        let group = if l.mine { "lobby_mine" } else { "lobby" };
        let mut it = item(group, TextView::of(key, args));
        it.item.to = Some(RecapTargetDto::Person { character: lead });
        out.push(it);
    }
}

/// Stories the night ran: about the player, then the home town's top
/// stories about others (by the paper's own weight).
fn press(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    about_player(engine, r, out);
    town_press(engine, r, out);
}

/// A story as a press line, with who ran it and how it framed it.
fn press_line(engine: &Engine, s: &mandate_sim::media::Story) -> Option<Ranked> {
    let a = crate::media::article(engine, s)?;
    let mut it = item("press", TextView::of(a.headline_key, a.args));
    it.item.why = vec![
        TextView::new("recap-press-by")
            .with("outlet_key", a.outlet.name_key)
            .with("outlet_place", a.outlet.place)
            .with("framing_key", format!("framing-{}", a.framing)),
    ];
    it.item.event = a.event;
    Some(it)
}

/// The home town's top stories of the night that are not about the player
/// (the heaviest by the papers' own score, the newest on a tie), at most
/// [`TOWN_PRESS_LINES`].
fn town_press(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    let st = engine.state();
    let Some(pl) = st.player.as_ref() else {
        return;
    };
    let (me, home) = (pl.politician, pl.home().0);
    let mut top: Vec<&mandate_sim::media::Story> = st
        .media
        .stories
        .iter()
        .rev()
        .filter(|s| s.town == home && s.subject != Some(me) && in_night(r, s.date))
        .collect();
    top.stable_sort_by(|a, b| b.score.pcmp(&a.score));
    out.extend(
        top.into_iter()
            .filter_map(|s| press_line(engine, s))
            .take(TOWN_PRESS_LINES),
    );
}

/// Stories about the player the night ran.
fn about_player(engine: &Engine, r: &Recap, out: &mut Vec<Ranked>) {
    let st = engine.state();
    let Some(me) = st.player.as_ref().map(|p| p.politician) else {
        return;
    };
    out.extend(
        st.media
            .stories
            .iter()
            .rev()
            .filter(|s| s.subject == Some(me) && in_night(r, s.date))
            .filter_map(|s| press_line(engine, s))
            .take(PRESS_LINES),
    );
}

/// The figures that moved, with the night's reasons.
fn changes(engine: &Engine, r: &Recap) -> Vec<RecapChangeView> {
    let st = engine.state();
    let content = engine.content();
    let Some(pl) = st.player.as_ref() else {
        return Vec::new();
    };
    let me = pl.politician;
    let month = Cadence::Monthly
        .boundaries(r.start.date, r.end.date)
        .next()
        .is_some();
    let rd = |x: f32| x.round() as i64;
    let (a, b) = (&r.start, &r.end);
    let figures = [
        (
            "approval_home",
            rd(a.approval_home * 100.0),
            rd(b.approval_home * 100.0),
        ),
        ("approval", rd(a.approval * 100.0), rd(b.approval * 100.0)),
        ("standing", rd(a.standing), rd(b.standing)),
        ("record", rd(a.record * 100.0), rd(b.record * 100.0)),
        ("mandate", rd(a.mandate), rd(b.mandate)),
        ("viability", rd(a.viability), rd(b.viability)),
        ("legal_jeopardy", rd(a.legal_jeopardy), rd(b.legal_jeopardy)),
        ("health", rd(a.health), rd(b.health)),
    ];
    // What the night's events say moved each figure, with the way each
    // pushes it (+1 up, −1 down, 0 either): a reason is given only for a
    // move its way (playtest 2026-12-15: "Record of work 84 → 77: Your
    // bill became law").
    let mut why: BTreeMap<&str, Vec<(i8, TextView)>> = BTreeMap::new();
    let mut add = |f: &'static [(&'static str, i8)], t: TextView| {
        for (x, sign) in f {
            let v = why.entry(x).or_default();
            if !v.iter().any(|(_, u)| *u == t) {
                v.push((*sign, t.clone()));
            }
        }
    };
    let my_bill = |policy: u32| {
        st.policy
            .instances
            .get(policy as usize)
            .is_some_and(|p| p.sponsor == Some(me))
    };
    let policy_text = |key: &str, policy: u32| {
        let mut args = BTreeMap::new();
        policy_args(engine, policy, &mut args);
        TextView::of(key, args)
    };
    let mut hostile = 0u32;
    let mut kind = 0u32;
    for s in st
        .media
        .stories
        .iter()
        .filter(|s| s.subject == Some(me) && in_night(r, s.date))
    {
        if s.framing < -0.25 {
            hostile += 1;
        } else if s.framing > 0.25 {
            kind += 1;
        }
    }
    if hostile > 0 {
        add(
            &[("approval", -1), ("approval_home", -1)],
            TextView::new("recap-why-press-hostile").with("n", hostile.to_string()),
        );
    }
    if kind > 0 {
        add(
            &[("approval", 1), ("approval_home", 1)],
            TextView::new("recap-why-press-kind").with("n", kind.to_string()),
        );
    }
    for e in night_events(engine, r) {
        match &e.kind {
            EventKind::ScandalBroke { politician, .. } if *politician == me.0 => add(
                &[("standing", -1), ("approval", -1), ("approval_home", -1)],
                TextView::new("recap-why-scandal"),
            ),
            EventKind::PolicyEnacted { policy, .. } if my_bill(*policy) => add(
                &[
                    ("record", 1),
                    ("standing", 1),
                    ("approval", 1),
                    ("approval_home", 1),
                ],
                policy_text("recap-why-law-mine", *policy),
            ),
            EventKind::PolicyFailed { policy, .. } if my_bill(*policy) => add(
                &[("standing", -1)],
                policy_text("recap-why-bill-failed", *policy),
            ),
            EventKind::AskResolved {
                ask,
                template,
                outcome,
                ..
            } if outcome == "kept" || outcome == "broken" => {
                let mut args = BTreeMap::new();
                ask_args(engine, *ask, template, &mut args);
                add(
                    if outcome == "kept" {
                        &[("standing", 1), ("record", 1)]
                    } else {
                        &[("standing", -1)]
                    },
                    TextView::of(format!("recap-why-ask-{outcome}"), args),
                );
            }
            EventKind::CaseOpened { politician, .. }
            | EventKind::CaseDeveloped { politician, .. }
                if *politician == me.0 =>
            {
                add(
                    &[("standing", -1), ("legal_jeopardy", 1)],
                    TextView::new("recap-why-case"),
                )
            }
            EventKind::RaceDecided {
                player_ran: true,
                player_won,
                ..
            } => add(
                if *player_won {
                    &[("mandate", 1), ("standing", 1), ("viability", 1)]
                } else {
                    &[("mandate", -1), ("standing", -1), ("viability", -1)]
                },
                TextView::new(if *player_won {
                    "recap-why-election-won"
                } else {
                    "recap-why-election-lost"
                }),
            ),
            _ => {}
        }
    }
    // The month's own rules (`player::monthly`).
    if month {
        add(&[("mandate", 0)], TextView::new("recap-why-month-mandate"));
        add(
            &[("viability", 0)],
            TextView::new("recap-why-month-viability"),
        );
        // Records fade each month (`career.record_fade`) unless renewed.
        add(&[("record", -1)], TextView::new("recap-why-record-fade"));
        // The player's laws in force add what they deliver (owner,
        // 2026-12-16; `policy::delivery`).
        if !crate::places::record_laws(engine).is_empty() {
            add(
                &[("record", 1)],
                TextView::new("recap-why-record-delivered"),
            );
        }
        let k = &content.career;
        let rec = a.record as f64;
        if rec < k.thin_record {
            add(&[("standing", -1)], TextView::new("recap-why-record-thin"));
        } else if rec > k.strong_record {
            add(&[("standing", 1)], TextView::new("recap-why-record-strong"));
        }
    }
    figures
        .into_iter()
        .filter(|(_, x, y)| x != y)
        .map(|(f, x, y)| {
            let way = (y - x).signum() as i8;
            RecapChangeView {
                figure: f.into(),
                label_key: format!("recap-figure-{f}"),
                scale_key: match f {
                    "approval" | "approval_home" => "recap-scale-approval",
                    "record" => "recap-scale-record",
                    _ => "recap-scale-track",
                }
                .into(),
                before: x,
                after: y,
                reasons: why
                    .remove(f)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|(sign, _)| *sign == 0 || *sign == way)
                    .map(|(_, t)| t)
                    .collect(),
            }
        })
        .collect()
}
