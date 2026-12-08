//! Reply composition (§3.5), pure: an opener by the relationship, sometimes
//! a memory quote, the substance by the facts (or the topic's fallback for
//! the speaker's role), sometimes a closer in the speaker's voice.
//!
//! **Repetition guard.** Lines in the speaker's used-lines memory are left
//! out while any other candidate remains (if all were used, the one used
//! longest ago is said). **The draw** is keyed: `rng::keyed(seed,
//! Stream::Dialogue, [TAG_TALK, speaker, hash(topic), week, part, n])`,
//! where `n` counts this (speaker, topic) pair's earlier conversations this
//! week, so asking again gives another line. No sequential stream advances
//! and views can call this freely.
//!
//! **The opener is the greeting** (M6 note 19): the person speaks as the
//! conversation opens, before any topic is chosen. Its draw is keyed on
//! [`GREETING`] in place of the topic, with `n` counting every earlier
//! conversation with this person this week, so the talk view's greeting
//! ([`opener`] with no topic) and a reply's opener follow one rule. The
//! first reply of the day says none: the greeting took its place.
//!
//! **Lines that remember** (ENGAGEMENT §4.8, E13). Per part: the lines
//! whose conditions hold, less those said only once and already said in
//! their scope and those that follow lines the player has not heard
//! (`TalkState::allows`); then the repetition guard across every priority;
//! then only the highest priority left, drawn by weight ([`pick`]). So a
//! line that reacts to what the player did comes before small talk, and
//! filler fills only when nothing else applies.
//!
//! **Trust sets the depth** (M6 note 26; [`deepest`]): of the substance
//! lines gated on what the speaker tells of one subject (a `tells`
//! condition), only the deepest that hold are candidates. The steps are the
//! content's (`talk_params.discretion`: the level told by opinion and
//! trust), so a speaker who would name someone does not fall back to the
//! rumour, and one who would only pass on a rumour never names them.

use super::context::{Args, Ctx};
use super::state::UsedLine;
use mandate_content::conversation::{SubjectRef, TalkLineDef, TalkPart, TopicDef, VoiceDef};
use mandate_content::knowledge::Level;
use mandate_core::Stream;

/// Keyed-RNG tag of conversation draws (DEC-041): never reused.
pub const TAG_TALK: u64 = 0x7A1C;

/// What the opener's draw is keyed on in place of a topic: the greeting
/// comes before any topic is chosen.
pub const GREETING: &str = "greeting";

/// How a reply opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    /// The conversation opened with the greeting (the talk view's): the reply
    /// says no opener of its own.
    Greeted,
    /// An opener, drawn as the greeting is, `n` being the earlier
    /// conversations with this person this week (any topic).
    Opener { n: u32 },
}

/// One chosen part of a reply, with the arguments its conditions gave.
#[derive(Clone, Debug)]
pub struct Chosen<'c> {
    pub part: TalkPart,
    pub line: &'c TalkLineDef,
    pub args: Args,
}

/// A composed reply, parts in order.
#[derive(Clone, Debug)]
pub struct Composed<'c> {
    pub voice: Option<&'c VoiceDef>,
    pub parts: Vec<Chosen<'c>>,
    /// The substance came from the topic's fallback lines.
    pub fell_back: bool,
}

/// The speaker's voice: the highest-priority voice whose conditions all
/// hold (ties: load order). A voice whose conditions name a voice (refused
/// by validation) is skipped, so the `voice` condition cannot recurse.
pub fn voice<'c>(ctx: &Ctx<'c>) -> Option<&'c VoiceDef> {
    let mut best: Option<&VoiceDef> = None;
    for v in &ctx.content.talk_voices {
        if best.is_some_and(|b| b.priority >= v.priority) || v.when.iter().any(names_voice) {
            continue;
        }
        if ctx.all_hold(&v.when, &mut Args::new()) {
            best = Some(v);
        }
    }
    best
}

fn names_voice(c: &mandate_content::Condition) -> bool {
    use mandate_content::Condition as U;
    match c {
        U::Voice { .. } => true,
        U::Any { of } => of.iter().any(names_voice),
        _ => false,
    }
}

/// Whether the player's memory of lines lets this one be said by this
/// speaker: not a once-only line already said in its scope, and every line
/// it follows heard.
pub fn remembered_ok(ctx: &Ctx<'_>, l: &TalkLineDef) -> bool {
    ctx.st
        .player
        .as_ref()
        .is_none_or(|p| p.talk.allows(l, ctx.speaker))
}

fn holding<'c>(
    ctx: &Ctx<'c>,
    lines: impl Iterator<Item = &'c TalkLineDef>,
) -> Vec<(&'c TalkLineDef, Args)> {
    lines
        .filter(|l| remembered_ok(ctx, l))
        .filter_map(|l| {
            let mut a = Args::new();
            ctx.all_hold(&l.when, &mut a).then_some((l, a))
        })
        .collect()
}

/// The depth of a line on each subject it is gated on: its `tells`
/// conditions (the deepest per subject; not inside `any`).
fn depths(l: &TalkLineDef) -> Vec<(&SubjectRef, Level)> {
    let mut out: Vec<(&SubjectRef, Level)> = Vec::new();
    for c in &l.when {
        if let mandate_content::Condition::Tells { subject, min } = c {
            match out.iter_mut().find(|(s, _)| *s == subject) {
                Some((_, l)) => *l = (*l).max(*min),
                None => out.push((subject, *min)),
            }
        }
    }
    out
}

/// Trust sets the depth: drop every line gated on telling less of a subject
/// than another holding line tells of it. Lines gated on no subject stay.
pub fn deepest(cands: Vec<(&TalkLineDef, Args)>) -> Vec<(&TalkLineDef, Args)> {
    let mut best: Vec<(&SubjectRef, Level)> = Vec::new();
    for (l, _) in &cands {
        for (s, lvl) in depths(l) {
            match best.iter_mut().find(|(b, _)| *b == s) {
                Some((_, b)) => *b = (*b).max(lvl),
                None => best.push((s, lvl)),
            }
        }
    }
    cands
        .into_iter()
        .filter(|(l, _)| {
            depths(l)
                .iter()
                .all(|(s, lvl)| best.iter().any(|(b, top)| b == s && lvl >= top))
        })
        .collect()
}

/// The candidates for each part (§3.5 step 2).
pub fn candidates<'c>(
    ctx: &Ctx<'c>,
    topic: &TopicDef,
    part: TalkPart,
    voice: Option<&VoiceDef>,
) -> (Vec<(&'c TalkLineDef, Args)>, bool) {
    let lines = &ctx.content.talk_lines;
    let of = |p: TalkPart| lines.iter().filter(move |l| l.part == p);
    match part {
        TalkPart::Opener => (opener_candidates(ctx, Some(topic)), false),
        TalkPart::Quote => (holding(ctx, of(part)), false),
        TalkPart::Substance => {
            let mine = of(part).filter(|l| l.topic.as_deref() == Some(topic.id.as_str()));
            let real = deepest(holding(ctx, mine.clone().filter(|l| !l.fallback)));
            // Asked about something (an `inform` topic with a subject), the
            // reply answers it: lines that read the subject first; if none
            // holds, the topic's safe answers, never a line about the topic
            // in general ("what worries people?" asked of one neighbourhood
            // is not answered with the town's worries). Only which line is
            // shown changes: the odds are fixed before the reply.
            if ctx.about.is_some() && topic.mechanic.informs() {
                let on: Vec<_> = real
                    .iter()
                    .filter(|(l, _)| mandate_content::conversation::reads_about(&l.when))
                    .cloned()
                    .collect();
                if !on.is_empty() {
                    return (on, false);
                }
                let safe = holding(ctx, mine.clone().filter(|l| l.fallback));
                if !safe.is_empty() {
                    return (safe, true);
                }
            }
            if !real.is_empty() {
                return (real, false);
            }
            (holding(ctx, mine.filter(|l| l.fallback)), true)
        }
        TalkPart::Closer => {
            let Some(v) = voice else {
                return (Vec::new(), false);
            };
            (
                holding(
                    ctx,
                    of(part).filter(|l| l.voice.as_deref() == Some(v.id.as_str())),
                ),
                false,
            )
        }
    }
}

/// The openers that hold: a topic's own first (none before a topic is
/// chosen), else those for any topic.
fn opener_candidates<'c>(ctx: &Ctx<'c>, topic: Option<&TopicDef>) -> Vec<(&'c TalkLineDef, Args)> {
    let of = || {
        ctx.content
            .talk_lines
            .iter()
            .filter(|l| l.part == TalkPart::Opener)
    };
    if let Some(t) = topic {
        let own = holding(
            ctx,
            of().filter(|l| l.topic.as_deref() == Some(t.id.as_str())),
        );
        if !own.is_empty() {
            return own;
        }
    }
    holding(ctx, of().filter(|l| l.topic.is_none()))
}

/// The opener (the greeting, with no topic): the candidates that hold, the
/// repetition guard, then the keyed draw on [`GREETING`]. `n`: the earlier
/// conversations with this person this week.
pub fn opener<'c>(
    ctx: &Ctx<'c>,
    topic: Option<&TopicDef>,
    used: &[UsedLine],
    week: u32,
    n: u32,
) -> Option<Chosen<'c>> {
    let cands = opener_candidates(ctx, topic);
    let mut rng = draw_rng(ctx, GREETING, week, TalkPart::Opener, n);
    // The same draws as every part: the chance, then the line.
    let _ = rng.next_f64();
    let (line, args) = pick(cands, used, &mut rng)?;
    Some(Chosen {
        part: TalkPart::Opener,
        line,
        args,
    })
}

/// Of the candidates, those of the highest priority (ENGAGEMENT §4.8).
pub fn top_priority(cands: Vec<(&TalkLineDef, Args)>) -> Vec<(&TalkLineDef, Args)> {
    let Some(top) = cands.iter().map(|(l, _)| l.priority).max() else {
        return cands;
    };
    cands
        .into_iter()
        .filter(|(l, _)| l.priority == top)
        .collect()
}

/// Choose one of the candidates (§4.8 steps 3–4): the repetition guard
/// across every priority, then the highest priority left, drawn by weight.
pub fn pick<'c>(
    cands: Vec<(&'c TalkLineDef, Args)>,
    used: &[UsedLine],
    rng: &mut mandate_core::SimRng,
) -> Option<(&'c TalkLineDef, Args)> {
    if cands.is_empty() {
        return None;
    }
    let cands = top_priority(guard(cands, used));
    let weights: Vec<f64> = cands.iter().map(|(l, _)| l.weight).collect();
    let i = rng.weighted_index(&weights)?;
    cands.into_iter().nth(i)
}

/// Drop lines the speaker has used while others remain; if every one was
/// used, keep the one used longest ago.
pub fn guard<'c>(
    cands: Vec<(&'c TalkLineDef, Args)>,
    used: &[UsedLine],
) -> Vec<(&'c TalkLineDef, Args)> {
    let pos = |id: &str| used.iter().position(|u| u.line == id);
    if cands.iter().any(|(l, _)| pos(&l.id).is_none()) {
        return cands
            .into_iter()
            .filter(|(l, _)| pos(&l.id).is_none())
            .collect();
    }
    let oldest = cands.iter().filter_map(|(l, _)| pos(&l.id)).min();
    cands
        .into_iter()
        .filter(|(l, _)| pos(&l.id) == oldest)
        .take(1)
        .collect()
}

/// The keyed draw for one part.
pub fn draw_rng(
    ctx: &Ctx<'_>,
    topic: &str,
    week: u32,
    part: TalkPart,
    n: u32,
) -> mandate_core::SimRng {
    mandate_core::rng::keyed(
        ctx.st.meta.seed,
        Stream::Dialogue,
        &[
            TAG_TALK,
            ctx.speaker.0 as u64,
            mandate_core::hash::derive_u64(topic, &[]),
            week as u64,
            part.tag(),
            n as u64,
        ],
    )
}

/// Compose a reply (§3.5 steps 1–5) with an opener (keyed on `n` too).
/// `used` is the speaker's used-lines memory, `n` this pair's earlier
/// conversations this week.
pub fn compose<'c>(
    ctx: &Ctx<'c>,
    topic: &TopicDef,
    used: &[UsedLine],
    week: u32,
    n: u32,
) -> Composed<'c> {
    compose_reply(ctx, topic, used, week, n, Opening::Opener { n })
}

/// Compose a reply, opening as `opening` says.
pub fn compose_reply<'c>(
    ctx: &Ctx<'c>,
    topic: &TopicDef,
    used: &[UsedLine],
    week: u32,
    n: u32,
    opening: Opening,
) -> Composed<'c> {
    compose_with(ctx, topic, used, week, n, opening, false)
}

/// The topic's safe answers that hold (its fallback lines).
fn safe<'c>(ctx: &Ctx<'c>, topic: &TopicDef) -> Vec<(&'c TalkLineDef, Args)> {
    holding(
        ctx,
        ctx.content.talk_lines.iter().filter(|l| {
            l.part == TalkPart::Substance
                && l.fallback
                && l.topic.as_deref() == Some(topic.id.as_str())
        }),
    )
}

/// Compose a reply; with `safe_only`, the substance is the topic's safe
/// answer whatever else holds (the open question asked of someone with
/// nothing on their mind).
pub fn compose_with<'c>(
    ctx: &Ctx<'c>,
    topic: &TopicDef,
    used: &[UsedLine],
    week: u32,
    n: u32,
    opening: Opening,
    safe_only: bool,
) -> Composed<'c> {
    let v = voice(ctx);
    let mut parts = Vec::new();
    let mut fell_back = false;
    for part in TalkPart::ALL {
        if part == TalkPart::Opener {
            if let Opening::Opener { n } = opening
                && let Some(c) = opener(ctx, Some(topic), used, week, n)
            {
                parts.push(c);
            }
            continue;
        }
        let (cands, fb) = if safe_only && part == TalkPart::Substance {
            (safe(ctx, topic), true)
        } else {
            candidates(ctx, topic, part, v)
        };
        let mut rng = draw_rng(ctx, &topic.id, week, part, n);
        // A constant number of draws per part, whatever holds.
        let chance = rng.next_f64();
        let share = match part {
            TalkPart::Quote => ctx.content.talk.quote_share,
            TalkPart::Closer => v.map(|v| v.closer_share).unwrap_or(0.0),
            TalkPart::Opener | TalkPart::Substance => 1.0,
        };
        if cands.is_empty() || chance >= share {
            continue;
        }
        let Some((line, args)) = pick(cands, used, &mut rng) else {
            continue;
        };
        if part == TalkPart::Substance {
            fell_back = fb;
        }
        parts.push(Chosen { part, line, args });
    }
    Composed {
        voice: v,
        parts,
        fell_back,
    }
}
