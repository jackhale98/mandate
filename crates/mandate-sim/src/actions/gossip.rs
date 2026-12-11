//! Passing on gossip (FALLIBLE_ANSWERS §5, the last row): in a conversation
//! with someone, the player may repeat what they believe of a third person
//! (a gossip claim from their notebook, S4 talk hook, owner `gossip`; id
//! `choice.gossip.<person>`). Where it fits on a phone: one row, "Pass on
//! what you heard…", opens the pieces the player could pass on, at most
//! `talk_params.fallible.gossip_offers`, the newest heard first.
//!
//! **What is offered** reads only what the player believes (their ledger's
//! belief about the person, never the truth): a gossip claim not shown
//! wrong, about someone the listener would know of (public facts,
//! `knows::speaker_knows`), not about the listener nor naming them, not
//! heard from the listener, and not passed to them before. Each shows how
//! sure the player is and the chance the person it is about hears who said
//! it (`gossip_heard_base`, plus `gossip_heard_tie` when the listener has
//! dealings with them), the chance one keyed draw rolls (DEC-041, DEC-073).
//!
//! **What it does.** The listener holds it as a claim with the player as its
//! source (`CharactersState::passed`), by the rules a speaker's own belief
//! follows: one who already says the same, or who moves in the circle of
//! whoever told the player (§4: not independent), had heard it; one who
//! believes otherwise and stands at least `gossip_doubt` close to the person
//! (`knows::closeness`) doubts it; anyone else takes it up, thinks less of
//! the person (`gossip_listener_opinion`) and says it when asked about them
//! (`knows::belief`), and a player who hears it back from them hears no
//! second source (`knows::echo_circle`). True gossip taken up or known is
//! good information: the listener warms to the player
//! (`gossip_true_opinion`). When the person hears of it they resent the
//! player (`gossip_opinion`, `gossip_wrong_opinion` when it is wrong) and
//! whoever told the player (`gossip_source_opinion`), as a memory
//! (`gossiped_about_me`); when it is wrong they deny it, the outcome says so
//! and the claim is refuted (`refuted-gossip`), the truth not revealed.
//!
//! Opinions go through effect requests with the player's talk as their
//! cause; the record of what was passed on is the characters' own. Facts
//! and Fluent keys only.

use crate::characters::{self, CharacterId, MemoryKind, PASSED_CAP, PassedGossip, knows};
use crate::player::knowledge::{self, ClaimValue, Confidence, GossipFact, Level, Source, Subject};
use crate::scheduler::{Effect, Request};
use crate::spine::{Cause, PlayerAct};
use crate::state::State;
use crate::talk::hooks::{self, Choice, ChoiceCost, Done, Hook, Reply};
use mandate_content::ContentBundle;
use mandate_core::{SimDate, Stream};

/// The gossip hook (registered in `talk::hooks::HOOKS`).
pub const HOOK: Hook = Hook {
    owner: "gossip",
    offer,
    chosen,
};

/// Keyed-RNG tag of whether the person hears of it (DEC-041): never reused.
pub const KEY_HEARD: u64 = 0x6055_1901;

/// A piece of gossip the player could pass on to someone.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// Whom it is about.
    pub about: CharacterId,
    pub fact: GossipFact,
    /// How sure the player is.
    pub confidence: Confidence,
    /// Who told the player (the latest source in talk).
    pub source: CharacterId,
    /// When the player last heard it.
    pub heard: SimDate,
    /// The chance the person hears who said it (rolled as shown).
    pub chance: f64,
}

/// What passing it on did, read before anything changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// They believed it.
    Taken,
    /// They said the same already, or move in the circle it came from.
    Known,
    /// They believe otherwise and are close enough to the person to doubt it.
    Doubted,
}

/// `choice.gossip.<person>`: the `Talk` command's `topic`.
pub fn choice_id(about: CharacterId) -> String {
    hooks::choice_id(HOOK.owner, &about.0.to_string())
}

/// The person a choice id names.
pub fn parse_id(id: &str) -> Option<CharacterId> {
    id.strip_prefix(hooks::PREFIX)?
        .strip_prefix(HOOK.owner)?
        .strip_prefix('.')?
        .parse()
        .ok()
        .map(CharacterId)
}

/// Whether two people have dealings (a relationship either way).
fn tied(state: &State, a: CharacterId, b: CharacterId) -> bool {
    let c = &state.politics.characters;
    c.edge(a, b).is_some() || c.edge(b, a).is_some()
}

/// The chance the person gossiped about hears who passed it on to
/// `listener` (`gossip_heard_*`, at most 1).
pub fn heard_chance(
    state: &State,
    content: &ContentBundle,
    listener: CharacterId,
    about: CharacterId,
) -> f64 {
    let k = &content.talk.fallible;
    let tie = if tied(state, listener, about) {
        k.gossip_heard_tie
    } else {
        0.0
    };
    (k.gossip_heard_base + tie).clamp(0.0, 1.0)
}

/// Everything the player could pass on to `listener` now, the newest heard
/// first (at most `gossip_offers`): what the player believes, never the
/// truth.
pub fn pieces(state: &State, content: &ContentBundle, listener: CharacterId) -> Vec<Piece> {
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    if pl.knowledge.lab_omniscient {
        // The lab's all-seeing player holds no claims of gossip.
        return Vec::new();
    }
    let Some(me) = characters::player_character(state) else {
        return Vec::new();
    };
    if listener == me {
        return Vec::new();
    }
    let passed = &state.politics.characters.passed;
    let mut out = Vec::new();
    for (s, e) in &pl.knowledge.entries {
        let Subject::Person { person: about } = s else {
            continue;
        };
        let about = *about;
        let Some((claim, confidence)) = e.belief() else {
            continue;
        };
        let ClaimValue::Gossip { fact } = claim.value else {
            continue;
        };
        let other = match fact {
            GossipFact::CloseTo { other } | GossipFact::Owes { other } => Some(other),
            GossipFact::Hides => None,
        };
        if about == listener || about == me || other == Some(listener) {
            continue;
        }
        let talked: Vec<(SimDate, CharacterId)> = claim
            .sources
            .iter()
            .filter_map(|x| match x.source {
                Source::Talk { person, .. } => Some((x.on, person)),
                _ => None,
            })
            .collect();
        // Never back to whoever said it; only what was heard in talk.
        if talked.iter().any(|(_, p)| *p == listener) {
            continue;
        }
        let Some(&(heard, source)) = talked.iter().max_by_key(|(on, p)| (*on, p.0)) else {
            continue;
        };
        if passed
            .iter()
            .any(|g| g.listener == listener && g.about == about && g.fact == fact)
        {
            continue;
        }
        if knows::speaker_knows(state, content, listener, &Subject::Person { person: about })
            < Level::Heard
        {
            continue;
        }
        out.push(Piece {
            about,
            fact,
            confidence,
            source,
            heard,
            chance: heard_chance(state, content, listener, about),
        });
    }
    out.sort_by(|a, b| b.heard.cmp(&a.heard).then(a.about.0.cmp(&b.about.0)));
    out.truncate(content.talk.fallible.gossip_offers as usize);
    out
}

/// How the listener takes it, by the rules a speaker's own belief follows
/// (FALLIBLE_ANSWERS §3, §4): read before anything changes.
pub fn taken(state: &State, content: &ContentBundle, listener: CharacterId, p: &Piece) -> Taken {
    let s = Subject::Person { person: p.about };
    let belief = knows::belief(state, content, listener, &s);
    let pol = &state.politics;
    let same_circle =
        !knowledge::circle_of(pol, listener).independent(&knowledge::circle_of(pol, p.source));
    if belief == Some(ClaimValue::Gossip { fact: p.fact }) || same_circle {
        return Taken::Known;
    }
    if belief.is_some()
        && knows::closeness(state, content, listener, &s) >= content.talk.fallible.gossip_doubt
    {
        return Taken::Doubted;
    }
    Taken::Taken
}

fn name(state: &State, c: CharacterId) -> String {
    characters::profile(&state.politics, &state.world, c)
        .map(|p| p.full_name())
        .unwrap_or_default()
}

/// The words of a piece: whom it is about, the fact (`fact_key`:
/// `gossip-fact-close-to|owes|hides`, with `$other`), who told the player.
fn args(state: &State, p: &Piece, listener: CharacterId) -> Vec<(String, String)> {
    let mut a = vec![
        ("speaker".to_string(), name(state, listener)),
        ("about".to_string(), name(state, p.about)),
        (
            "fact_key".to_string(),
            format!("gossip-fact-{}", p.fact.key().replace('_', "-")),
        ),
    ];
    if let GossipFact::CloseTo { other } | GossipFact::Owes { other } = p.fact {
        a.push(("other".into(), name(state, other)));
    }
    a
}

fn choice(state: &State, p: &Piece, listener: CharacterId) -> Choice {
    let about = name(state, p.about);
    Choice {
        id: choice_id(p.about),
        label_key: "gossip-choice".into(),
        say_key: "gossip-say".into(),
        args: args(state, p, listener),
        replies: vec![Reply {
            key: "gossip-reply".into(),
            when: Vec::new(),
            agrees: true,
        }],
        cost: ChoiceCost::Conversation,
        odds: None,
        costs: vec![
            (
                "gossip-cost-belief".into(),
                vec![("confidence".into(), p.confidence.key().into())],
            ),
            (
                "gossip-cost-heard".into(),
                vec![
                    ("about".into(), about),
                    (
                        "pct".into(),
                        format!("{}", (p.chance * 100.0).round() as i64),
                    ),
                ],
            ),
        ],
        remote: false,
        bill: None,
    }
}

fn offer(state: &State, content: &ContentBundle, speaker: CharacterId) -> Vec<Choice> {
    pieces(state, content, speaker)
        .iter()
        .map(|p| choice(state, p, speaker))
        .collect()
}

/// Whether the person hears who passed it on: a keyed draw on the listener,
/// the person and the day (DEC-041; no stream moves), at the chance shown.
pub fn hears(state: &State, listener: CharacterId, p: &Piece) -> bool {
    mandate_core::rng::keyed(
        state.meta.seed,
        Stream::Dialogue,
        &[
            KEY_HEARD,
            u64::from(listener.0),
            u64::from(p.about.0),
            u64::from(state.calendar.date.0),
        ],
    )
    .chance(p.chance)
}

/// It was passed on: the listener's record, what it does to whom, and the
/// outcome.
fn chosen(
    state: &mut State,
    content: &ContentBundle,
    choice: &Choice,
    listener: CharacterId,
    _reply: &Reply,
) -> Done {
    let fail = || Done {
        outcome_key: "outcome-talk".into(),
        args: Vec::new(),
        reply_key: None,
    };
    let (Some(about), Some(me)) = (parse_id(&choice.id), characters::player_character(state))
    else {
        return fail();
    };
    let Some(p) = pieces(state, content, listener)
        .into_iter()
        .find(|p| p.about == about)
    else {
        return fail();
    };
    let k = &content.talk.fallible;
    let wrong = knows::gossip_truth(state, about) != Some(p.fact);
    let how = taken(state, content, listener, &p);
    let heard = hears(state, listener, &p);
    let date = state.calendar.date;
    // The listener holds it, with the player as its source.
    let passed = &mut state.politics.characters.passed;
    passed.push(PassedGossip {
        listener,
        about,
        fact: p.fact,
        source: Some(p.source),
        on: date,
        taken: how == Taken::Taken,
    });
    if passed.len() > PASSED_CAP {
        let extra = passed.len() - PASSED_CAP;
        passed.drain(..extra);
    }
    let cause = Cause::Player(PlayerAct::Talk);
    let mut reqs = Vec::new();
    let mut push =
        |holder: CharacterId, toward: CharacterId, delta: f64, memory: Option<MemoryKind>| {
            if holder != toward && (delta != 0.0 || memory.is_some()) {
                reqs.push(Request {
                    effect: Effect::Opinion {
                        holder,
                        toward,
                        delta,
                        memory,
                    },
                    cause,
                });
            }
        };
    if how == Taken::Taken {
        push(listener, about, k.gossip_listener_opinion, None);
    }
    if !wrong && how != Taken::Doubted {
        push(listener, me, k.gossip_true_opinion, None);
    }
    if heard {
        let to_me = if wrong {
            k.gossip_wrong_opinion
        } else {
            k.gossip_opinion
        };
        push(about, me, to_me, Some(MemoryKind::GossipedAboutMe));
        push(
            about,
            p.source,
            k.gossip_source_opinion,
            Some(MemoryKind::GossipedAboutMe),
        );
    }
    crate::asks::effects::apply_now(state, content, reqs);
    // The person denies it: the claim acted on is shown wrong (only that
    // one; the truth is not revealed).
    if heard && wrong {
        knowledge::refute(
            state,
            &Subject::Person { person: about },
            &ClaimValue::Gossip { fact: p.fact },
            Source::Action {
                action: "gossip".into(),
                place: None,
            },
        );
    }
    let args = vec![
        ("name".to_string(), name(state, listener)),
        ("about".to_string(), name(state, about)),
        ("source".to_string(), name(state, p.source)),
    ];
    let outcome = match (heard, wrong, how) {
        (true, true, _) => "outcome-gossip-wrong",
        (true, false, _) => "outcome-gossip-heard",
        (false, _, Taken::Taken) => "outcome-gossip-taken",
        (false, _, Taken::Known) => "outcome-gossip-known",
        (false, _, Taken::Doubted) => "outcome-gossip-doubted",
    };
    let reply = match how {
        Taken::Taken => "gossip-reply-taken",
        Taken::Known => "gossip-reply-known",
        Taken::Doubted => "gossip-reply-doubted",
    };
    Done {
        outcome_key: outcome.into(),
        args,
        reply_key: Some(reply.into()),
    }
}
