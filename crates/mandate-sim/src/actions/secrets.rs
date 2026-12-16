//! The player's ways into a secret (E9; ENGAGEMENT §5.4): asking around,
//! digging, and a tip to the press. What a secret is, where it comes from
//! and who knows it are `narrative::secrets`'.
//!
//! - **Asking around** (talk hook `secrets`, `choice.secrets.ask`, as a
//!   conversation): whoever knows something of a live secret in the
//!   player's focus tells as much as they are warm enough to
//!   (`secrets::tells`), preferring one the player has heard of, then the
//!   oldest. What they say is in the outcome line, never in the menu.
//!   Someone with no secret to tell may pass on gossip instead (DEC-091,
//!   amended 2026-12-16: "gossip pays sometimes"; [`gossip_to_tell`]): what
//!   they believe of a person they know, at `secrets.tell.gossip` by a keyed
//!   draw on them and the week. It may be wrong (FALLIBLE_ANSWERS): the
//!   player holds it as a claim with them as its source, which is all it
//!   does (K4: beliefs never gate what happens).
//! - **Digging** (`Action::Investigate`, a slot where `investigate` is
//!   offered: the town hall's records, the paper's files, the union hall):
//!   a keyed draw at the odds shown (`secrets::dig_odds`, DEC-073); a find
//!   raises it a level and leaves the next leads.
//! - **The tip** (talk hook `tip`, `choice.tip.<hidden>`, with a reporter
//!   at the paper; `Action::TipPress` is routed to that conversation): a
//!   secret held at `known` or more about someone who holds a post breaks
//!   as the reporter's story (`media::tip`): coverage, perception and the
//!   legal path follow the media's own rules. The subject learns who it
//!   was at `source_exposed` (a keyed draw), and remembers (`exposed_me`).
//!
//! Facts and Fluent keys only (DEC-054); every draw keyed (DEC-041).

use super::*;
use crate::characters::knows;
use crate::characters::{CharacterId, MemoryKind};
use crate::narrative::HiddenFact;
use crate::narrative::secrets::{self, KEY_DIG, KEY_EXPOSED};
use crate::player::knowledge::{self, ClaimValue, GossipFact, Level, Source, Subject};
use crate::scheduler::{Effect, Request};
use crate::spine::{Cause, PlayerAct};
use crate::talk::hooks::{self, Choice, ChoiceCost, Done, Hook, Reply};
use mandate_core::Stream;

/// Asking around (registered in `talk::hooks::HOOKS`).
pub const ASK: Hook = Hook {
    owner: "secrets",
    offer: offer_ask,
    chosen: chosen_ask,
};

/// A tip to the press.
pub const TIP: Hook = Hook {
    owner: "tip",
    offer: offer_tip,
    chosen: chosen_tip,
};

/// The action key of a tip (`tuning.action_costs`, places).
pub const TIP_KEY: &str = "tip_press";

/// Keyed-RNG tag of whether someone asked around passes on gossip, and
/// about whom (DEC-041): never reused.
pub const KEY_ASK_GOSSIP: u64 = 0x5EC2_E705;

/// `choice.secrets.ask`.
pub fn ask_id() -> String {
    hooks::choice_id(ASK.owner, "ask")
}

/// `choice.tip.<hidden>`.
pub fn tip_id(hidden: u32) -> String {
    hooks::choice_id(TIP.owner, &hidden.to_string())
}

/// The secret a tip's choice names.
pub fn tip_of(id: &str) -> Option<u32> {
    id.strip_prefix(hooks::PREFIX)?
        .strip_prefix(TIP.owner)?
        .strip_prefix('.')?
        .parse()
        .ok()
}

fn name(state: &State, c: CharacterId) -> String {
    characters::profile(&state.politics, &state.world, c)
        .map(|p| p.full_name())
        .unwrap_or_default()
}

fn pct(x: f64) -> String {
    format!("{}", (x * 100.0).round() as i64)
}

fn hidden(state: &State, id: u32) -> Option<&HiddenFact> {
    state.narrative.hidden.iter().find(|h| h.id == id)
}

/// The words of a secret as far as `level` goes: its line (`line_key`),
/// what is known (`detail_key`, at `known` and up), whose it is, the rest
/// of its cast at `known` and up, and the works it is about (`site`).
pub fn words(
    state: &State,
    content: &ContentBundle,
    h: &HiddenFact,
    level: Level,
) -> Vec<(String, String)> {
    let Some(k) = secrets::kind(content, h) else {
        return Vec::new();
    };
    let mut out = vec![("line_key".to_string(), k.name_key.clone())];
    if level >= Level::Known {
        out.push((
            "detail_key".into(),
            format!("{}-{}", k.name_key, level.key()),
        ));
    }
    for c in &h.cast {
        if let crate::narrative::Actor::Person { id } = c.actor
            && (c.role == secrets::SUBJECT || level >= Level::Known)
        {
            out.push((c.role.clone(), name(state, id)));
        }
    }
    if let Some(p) = secrets::person(h, secrets::SUBJECT)
        .and_then(|c| state.politics.characters.get(c))
        .and_then(|c| c.named.as_deref()?.place)
        && let Some(pl) = state.world.places.get(p.index())
    {
        out.push(("site".into(), pl.name.clone()));
    }
    out
}

fn offer_ask(state: &State, content: &ContentBundle, speaker: CharacterId) -> Vec<Choice> {
    if content.secrets.kinds.is_empty()
        || state.player.is_none()
        || Some(speaker) == characters::player_character(state)
    {
        return Vec::new();
    }
    vec![Choice {
        id: ask_id(),
        label_key: "talk-secret-ask".into(),
        say_key: "talk-secret-ask-say".into(),
        args: Vec::new(),
        replies: vec![Reply {
            key: "talk-secret-ask-reply".into(),
            when: Vec::new(),
            agrees: true,
        }],
        cost: ChoiceCost::Conversation,
        odds: None,
        costs: Vec::new(),
        remote: false,
        bill: None,
    }]
}

/// What `speaker` would tell the player now: the secret and how far
/// (more than the player holds), one the player has heard of first, then
/// the oldest. Read-only.
pub fn would_tell(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
) -> Option<(u32, Level)> {
    let mut best: Option<(bool, u32, Level)> = None;
    for h in secrets::live_in_focus(state) {
        let knows = secrets::known_by(state, content, h, speaker);
        if knows == Level::Unknown {
            continue;
        }
        let told = secrets::tells(state, content, speaker, knows);
        let held = knowledge::knows(state, &Subject::Secret { hidden: h.id });
        if told <= held {
            continue;
        }
        let heard = held >= Level::Heard;
        // Heard of first, then the oldest (lowest id).
        if best.is_none_or(|(bh, _, _)| heard && !bh) {
            best = Some((heard, h.id, told));
        }
    }
    best.map(|(_, id, l)| (id, l))
}

/// The gossip `speaker` would pass on when asked around and they have no
/// secret to tell (DEC-091, amended 2026-12-16): with the chance
/// `secrets.tell.gossip`, what they believe of someone in their town they
/// know plainly who has something gossip could tell (never themselves or
/// the player), one of them; both a keyed draw on the speaker and the week
/// (DEC-041: no stream moves), so asking again that week hears the same.
/// `None` when the draw fails, there is no one, or the player already has
/// it from them. What they say may be wrong (`knows::belief`). Read-only.
pub fn gossip_to_tell(
    state: &State,
    content: &ContentBundle,
    speaker: CharacterId,
) -> Option<(CharacterId, GossipFact)> {
    let chance = content.secrets.tell.gossip;
    let me = characters::player_character(state)?;
    if chance <= 0.0 || speaker == me {
        return None;
    }
    let week = crate::talk::week_of(state.calendar.date);
    let mut rng = mandate_core::rng::keyed(
        state.meta.seed,
        Stream::Dialogue,
        &[KEY_ASK_GOSSIP, u64::from(speaker.0), u64::from(week)],
    );
    if !rng.chance(chance) {
        return None;
    }
    let pol = &state.politics;
    let town = characters::municipality_of(pol, &state.world, speaker)?;
    let pool: Vec<CharacterId> = (0..pol.characters.people.len())
        .map(|i| CharacterId(i as u32))
        .filter(|c| *c != speaker && *c != me)
        .filter(|c| characters::municipality_of(pol, &state.world, *c) == Some(town))
        .filter(|c| knows::gossip_truth(state, *c).is_some())
        .filter(|c| {
            knows::speaker_knows(state, content, speaker, &Subject::Person { person: *c })
                >= Level::Known
        })
        .collect();
    if pool.is_empty() {
        return None;
    }
    let i = ((rng.next_f64() * pool.len() as f64) as usize).min(pool.len() - 1);
    let about = pool[i];
    let s = Subject::Person { person: about };
    let Some(ClaimValue::Gossip { fact }) = knows::belief(state, content, speaker, &s) else {
        return None;
    };
    // Nothing new: they told the player this before.
    let told = state
        .player
        .as_ref()
        .and_then(|pl| pl.knowledge.entry(&s))
        .is_some_and(|e| {
            e.claims.iter().any(|c| {
                c.value == (ClaimValue::Gossip { fact })
                    && c.sources.iter().any(
                        |x| matches!(x.source, Source::Talk { person, .. } if person == speaker),
                    )
            })
        });
    (!told).then_some((about, fact))
}

fn chosen_ask(
    state: &mut State,
    content: &ContentBundle,
    choice: &Choice,
    speaker: CharacterId,
    _reply: &Reply,
) -> Done {
    let mut args = vec![("name".to_string(), name(state, speaker))];
    let Some((id, level)) = would_tell(state, content, speaker) else {
        // No secret to tell: gossip, sometimes (DEC-091, amended 2026-12-16).
        if let Some((about, fact)) = gossip_to_tell(state, content, speaker) {
            let s = Subject::Person { person: about };
            let value = ClaimValue::Gossip { fact };
            // Gossip the player passed on to them, heard back, keeps the
            // circle of whoever first told the player (FALLIBLE_ANSWERS §4).
            let circle = knows::echo_circle(state, speaker, &s, &value)
                .unwrap_or_else(|| knowledge::circle_of(&state.politics, speaker));
            let on = state.calendar.date;
            let source = Source::Talk {
                person: speaker,
                topic: choice.id.clone(),
            };
            if let Some(pl) = state.player.as_mut() {
                pl.knowledge.claim(
                    s,
                    value,
                    knowledge::ClaimSource {
                        on,
                        source: source.clone(),
                        circle,
                        first_hand: false,
                    },
                );
                // Whoever it names, the player has now heard of (as a talk
                // line's names are: nothing in an exchange is a stranger).
                let other = match fact {
                    GossipFact::CloseTo { other } | GossipFact::Owes { other } => Some(other),
                    GossipFact::Hides => None,
                };
                for person in std::iter::once(about).chain(other) {
                    let e = Effect::Learn {
                        subject: Subject::Person { person },
                        level: Level::Heard,
                        source: source.clone(),
                    };
                    knowledge::apply_effect(&mut pl.knowledge, e, on, content);
                }
            }
            args.push(("about".into(), name(state, about)));
            args.push((
                "fact_key".into(),
                format!("gossip-fact-{}", fact.key().replace('_', "-")),
            ));
            if let GossipFact::CloseTo { other } | GossipFact::Owes { other } = fact {
                args.push(("other".into(), name(state, other)));
            }
            return Done {
                outcome_key: "outcome-secret-gossip".into(),
                args,
                reply_key: Some("talk-secret-told-gossip".into()),
            };
        }
        return Done {
            outcome_key: "outcome-secret-nothing".into(),
            args,
            reply_key: Some("talk-secret-told-nothing".into()),
        };
    };
    secrets::teach(
        state,
        content,
        id,
        level,
        Source::Talk {
            person: speaker,
            topic: choice.id.clone(),
        },
    );
    if let Some(h) = hidden(state, id) {
        args.extend(words(state, content, h, level));
    }
    Done {
        outcome_key: format!("outcome-secret-told-{}", level.key()),
        args,
        reply_key: Some(format!("talk-secret-told-{}", level.key())),
    }
}

/// The chance shown for a tip: the subject learns who it was.
pub fn exposed_chance(content: &ContentBundle) -> f64 {
    content.secrets.source_exposed.clamp(0.0, 1.0)
}

fn offer_tip(state: &State, content: &ContentBundle, speaker: CharacterId) -> Vec<Choice> {
    if !verbs::partners(state, content, verbs::Verb::Press).contains(&speaker) {
        return Vec::new();
    }
    let cost = content.tuning.action_cost(TIP_KEY);
    secrets::tippable(state)
        .into_iter()
        .filter_map(|id| {
            let h = hidden(state, id)?;
            let level = knowledge::knows(state, &Subject::Secret { hidden: id });
            let args = words(state, content, h, level);
            let subject = args
                .iter()
                .find(|(k, _)| k == secrets::SUBJECT)
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let mut costs: Vec<(String, Vec<(String, String)>)> = Vec::new();
            match cost.slots {
                0 => {}
                1 => costs.push(("verb-cost-slot".into(), Vec::new())),
                n => costs.push((
                    "verb-cost-slots".into(),
                    vec![("slots".into(), n.to_string())],
                )),
            }
            costs.push((
                "tip-cost-exposed".into(),
                vec![
                    ("exposed".into(), pct(exposed_chance(content))),
                    ("subject".into(), subject),
                ],
            ));
            Some(Choice {
                id: tip_id(id),
                label_key: "tip-choice".into(),
                say_key: "tip-say".into(),
                args,
                replies: vec![Reply {
                    key: "tip-reply".into(),
                    when: Vec::new(),
                    agrees: true,
                }],
                cost: ChoiceCost::Verb {
                    key: TIP_KEY,
                    late: false,
                },
                odds: None,
                costs,
                // They see the player at the paper (no walk to them).
                remote: true,
                bill: None,
            })
        })
        .collect()
}

/// Whether the subject learns who tipped the press: a keyed draw on the
/// secret (DEC-041; no stream moves), at the chance shown.
pub fn exposed(state: &State, content: &ContentBundle, id: u32) -> bool {
    mandate_core::rng::keyed(
        state.meta.seed,
        Stream::Media,
        &[KEY_EXPOSED, u64::from(id)],
    )
    .chance(exposed_chance(content))
}

fn chosen_tip(
    state: &mut State,
    content: &ContentBundle,
    choice: &Choice,
    speaker: CharacterId,
    _reply: &Reply,
) -> Done {
    let fail = || Done {
        outcome_key: "outcome-talk".into(),
        args: Vec::new(),
        reply_key: None,
    };
    let Some(id) = tip_of(&choice.id) else {
        return fail();
    };
    if !secrets::tippable(state).contains(&id) || spend(state, content, TIP_KEY, false).is_err() {
        return fail();
    }
    let level = knowledge::knows(state, &Subject::Secret { hidden: id });
    let Some(h) = hidden(state, id).cloned() else {
        return fail();
    };
    let mut args = vec![("name".to_string(), name(state, speaker))];
    args.extend(words(state, content, &h, level));
    let caught = exposed(state, content, id);
    let cause = Cause::Player(PlayerAct::TipPress);
    crate::media::tip(state, id, speaker, cause);
    crate::asks::record_deed(state, crate::asks::Deed::TipPress { hidden: id });
    let subject = secrets::person(&h, secrets::SUBJECT);
    if caught && let (Some(subject), Some(me)) = (subject, characters::player_character(state)) {
        let delta = content
            .characters
            .memory(MemoryKind::ExposedMe.key())
            .map_or(0.0, |m| m.opinion);
        crate::asks::effects::apply_now(
            state,
            content,
            vec![Request {
                effect: Effect::Opinion {
                    holder: subject,
                    toward: me,
                    delta,
                    memory: Some(MemoryKind::ExposedMe),
                },
                cause,
            }],
        );
    }
    Done {
        outcome_key: if caught {
            "outcome-tip-press-exposed"
        } else {
            "outcome-tip-press"
        }
        .into(),
        args,
        reply_key: None,
    }
}

/// Dig into a secret (`Action::Investigate`; the caller checked it can be
/// dug into and spent the slot): a keyed draw per secret and day at the
/// odds shown; a find raises it a level, with the next leads.
pub fn investigate(state: &mut State, content: &ContentBundle, id: u32) -> ActionResult {
    let odds = secrets::dig_odds(state, content, id);
    let roll = mandate_core::rng::keyed(
        state.meta.seed,
        Stream::Media,
        &[KEY_DIG, u64::from(id), u64::from(state.calendar.date.0)],
    )
    .chance(odds);
    crate::asks::record_deed(state, crate::asks::Deed::Investigate { hidden: id });
    let mut res = ActionResult::default();
    res.args.insert("odds".into(), pct(odds));
    if !roll {
        res.outcome_key = "outcome-investigate-nothing".into();
        return res;
    }
    let held = knowledge::knows(state, &Subject::Secret { hidden: id });
    let next = match held {
        Level::Unknown | Level::Heard => Level::Known,
        Level::Known | Level::Detailed => Level::Detailed,
    };
    let src = knowledge::action_source(state, "investigate");
    secrets::teach(state, content, id, next, src);
    if let Some(h) = hidden(state, id) {
        res.args.extend(words(state, content, h, next));
    }
    res.outcome_key = "outcome-investigate-found".into();
    res
}

/// Auto-routing (DEC-079) of a tip: an `Act` is had as the conversation
/// with a reporter where tips are given, walked to first. `None`: not a
/// tip, or nowhere or nobody to give it to.
pub fn as_talk(
    state: &State,
    content: &ContentBundle,
    cmd: &PlayerCommand,
) -> Option<PlayerCommand> {
    let PlayerCommand::Act {
        action: Action::TipPress { hidden },
        ..
    } = cmd
    else {
        return None;
    };
    let here = state.player.as_ref()?.location;
    let at = *verbs::places_for(state, content, TIP_KEY, false).first()?;
    let person = verbs::partner_at(state, content, verbs::Verb::Press, at)?;
    let talk = PlayerCommand::Talk {
        to: crate::talk::TalkTarget::Person { person },
        topic: tip_id(*hidden),
        about: None,
        late_night: false,
    };
    Some(if at == here {
        talk
    } else {
        PlayerCommand::Go {
            location: at,
            then: Some(Box::new(talk)),
        }
    })
}
