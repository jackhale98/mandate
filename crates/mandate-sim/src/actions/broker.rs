//! What knowing the power broker opens (M6 note 27; DEC-091's principle:
//! knowledge changes what the player can do, never the same option made
//! better). Once the player knows who the broker of a jurisdiction of
//! theirs is, a conversation with the broker offers three choices, and one
//! with the press a fourth (S4 talk hooks, owner `broker`):
//!
//! - **Lobby the broker** on a bill before the body that does not cut
//!   against their stake: one conversation in place of several, and a
//!   favour owed to the broker (or one they owe called in). Each member
//!   gains sway as far as they go along with the broker. The broker refuses
//!   below `lobby_min_opinion` of the player.
//! - **Do them a favour:** the broker owes the player one and thinks better
//!   of them; those who resent the broker think a little less of the player.
//! - **Oppose them openly:** popular with those who resent the broker,
//!   costly with those who depend on them; the broker and the members who
//!   like them cool on the player.
//! - **Expose them through the press:** the press's gaffe risk applies (the
//!   odds shown are the odds rolled). It works: members distance themselves
//!   from the broker (who then moves them less), those who resent the
//!   broker approve, and the press covers the player's statement. It
//!   misfires: approval falls. Either way the broker hears of it.
//!
//! [`preview`] is what the choice's label shows and exactly what [`chosen`]
//! applies (opinion changes before the holder's personality scales them).
//!
//! **NPC politicians take the same openings (DEC-030):** [`preview_by`] is
//! the one rule for any actor, and the NPC AI's `broker` action takes the
//! opening [`npc_best`] names, through [`apply`]. An NPC's approval is
//! abstracted as scandal valence (`npc_valence_per_approval`); each opening
//! an NPC takes is a `BrokerDealt` fact the log and the town paper carry.
//! A stand against the broker costs them standing (DEC-096 §4).
//! **The player acts on what they believe** (FALLIBLE_ANSWERS §5): the
//! openings are offered with whom the player believes runs the town
//! (`knowledge::believed`), and the label shows what it would do were that
//! right. When it is wrong (the person holds none of the town's power;
//! `town::is_holder`), the price is paid and nothing else follows: lobbying
//! moves no member, a favour delivers no town, opposing them offends them
//! and the members think the player foolish (`wrong_oppose_opinion`), and an
//! exposé misfires for certain. The outcome says so, and the claim acted on
//! is refuted (only that one). An exposé of a holder whose power is in the
//! open (the shape's `exposable: false`) misfires too, refuting nothing.
//! NPCs act on the truth.
//!
//! Tier-generic (DEC-098): a broker per jurisdiction of the player's focus,
//! from live state (`characters::town::broker_of`) for NPCs. The player's command
//! writes the sway and favours it settles, as lobbying does; approval and
//! opinions go through effect requests with the player's act as their
//! cause. Facts and Fluent keys only.

use crate::characters::town::{self, broker_of, compliance};
use crate::characters::{self, CharacterId, MemoryKind};
use crate::player::knowledge::{self, Level, Subject};
use crate::policy::{PolicyStatus, yes_probability};
use crate::politics::PoliticianId;
use crate::scheduler::{Effect, Request};
use crate::spine::{Cause, PlayerAct};
use crate::state::State;
use crate::talk::hooks::{self, Choice, ChoiceCost, Done, Hook, Reply};
use crate::world::{Area, Jurisdiction, MunicipalityId};
use mandate_content::{Condition, ContentBundle};
use mandate_core::Stream;
use mandate_core::math::PortableFloat;

/// The broker's hook (registered in `talk::hooks::HOOKS`).
pub const HOOK: Hook = Hook {
    owner: "broker",
    offer,
    chosen,
};

/// Keyed-RNG tag of an exposé's roll (DEC-041): never reused.
const KEY_EXPOSE: u64 = 0xB20C_E500;

/// What knowing the broker opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Lobby { policy: u32 },
    Favour,
    Oppose,
    Expose,
}

impl Opening {
    /// `choice.broker.<local>`: the `Talk` command's `topic`.
    pub fn id(self) -> String {
        let local = match self {
            Opening::Lobby { policy } => format!("lobby.{policy}"),
            Opening::Favour => "favour".into(),
            Opening::Oppose => "oppose".into(),
            Opening::Expose => "expose".into(),
        };
        hooks::choice_id(HOOK.owner, &local)
    }

    pub fn parse(id: &str) -> Option<Opening> {
        let local = id.strip_prefix(hooks::PREFIX)?.strip_prefix("broker.")?;
        match local {
            "favour" => Some(Opening::Favour),
            "oppose" => Some(Opening::Oppose),
            "expose" => Some(Opening::Expose),
            _ => local
                .strip_prefix("lobby.")?
                .parse()
                .ok()
                .map(|policy| Opening::Lobby { policy }),
        }
    }

    fn word(self) -> &'static str {
        match self {
            Opening::Lobby { .. } => "lobby",
            Opening::Favour => "favour",
            Opening::Oppose => "oppose",
            Opening::Expose => "expose",
        }
    }
}

/// Whom the player believes runs a jurisdiction's leading town, when they
/// know (`known` or better) and believe it is someone (FALLIBLE_ANSWERS §5).
pub fn believed_broker(state: &State, at: Jurisdiction) -> Option<(MunicipalityId, CharacterId)> {
    let m = town::leading_town(&state.world, &state.population, at)?;
    let s = Subject::Broker { town: m };
    if knowledge::knows(state, &s) < Level::Known {
        return None;
    }
    let b = knowledge::believed(state, &s)?.0.person()?;
    Some((m, b))
}

/// Whether someone holds any of the power in a jurisdiction's leading town
/// (`town::is_holder`): acting on anyone else as its broker is acting on a
/// wrong belief.
pub fn holds_power(state: &State, at: Jurisdiction, who: CharacterId) -> bool {
    town::leading_town(&state.world, &state.population, at)
        .and_then(|m| state.politics.characters.towns.get(m.index()))
        .is_some_and(|t| town::is_holder(t, who))
}

/// The brokers the player knows (`known` or better), one per jurisdiction
/// of their focus whose leading town's broker they believe they have found
/// (whom they believe, right or wrong).
pub fn known_brokers(state: &State) -> Vec<(Jurisdiction, CharacterId)> {
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    pl.focus()
        .into_iter()
        .filter_map(|at| believed_broker(state, at).map(|(_, b)| (at, b)))
        .collect()
}

/// What an opening will do: the label shows it, and the choice applies it.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    /// Who takes it (the player's character, or an NPC politician's).
    pub actor: CharacterId,
    pub broker: CharacterId,
    /// Lobbying: sway each member gains on the bill.
    pub sway: Vec<(PoliticianId, f64)>,
    /// Lobbying: yes votes the whip expects to gain.
    pub votes: f64,
    /// Lobbying: the player owes the broker a favour (else calls one in).
    pub owe: bool,
    /// A favour: the broker owes the player one.
    pub broker_owes: bool,
    /// Opinion changes (holder, toward, change before personality).
    pub opinions: Vec<(CharacterId, CharacterId, f64)>,
    /// Approval of the player in the jurisdiction: (change × room, classes).
    pub approval: Vec<(f64, Vec<u8>)>,
    /// An exposé: the gaffe risk (rolled as shown), and what a gaffe does.
    pub risk: Option<f64>,
    pub gaffe_approval: f64,
    /// The broker's standing (a stand against them; an exposé only when
    /// it stands up).
    pub standing: f64,
    /// Where it happens.
    pub at: Option<Jurisdiction>,
    /// The player acts on a wrong belief: the person holds none of the
    /// town's power (FALLIBLE_ANSWERS §5). Never shown; it decides what the
    /// choice does.
    pub wrong: bool,
    /// An exposé of power held in the open (the shape's `exposable: false`):
    /// there is no story, so it misfires.
    pub unexposable: bool,
}

fn me(state: &State) -> Option<CharacterId> {
    characters::player_character(state)
}

fn edge_opinion(state: &State, holder: CharacterId, toward: CharacterId) -> f64 {
    state
        .politics
        .characters
        .edge(holder, toward)
        .map(|e| e.opinion as f64)
        .unwrap_or(0.0)
}

/// The members of a jurisdiction's legislature, as the constitution names it.
fn members(state: &State, content: &ContentBundle, at: Jurisdiction) -> Vec<PoliticianId> {
    content
        .constitutions
        .get(&state.meta.constitution)
        .map(|c| crate::politics::legislature_of(&state.politics, c, at).to_vec())
        .unwrap_or_default()
}

/// Whether `me` stood against the broker (opposed or exposed them) within
/// `cooldown_days`.
fn stood_against_lately(
    state: &State,
    content: &ContentBundle,
    me: CharacterId,
    broker: CharacterId,
) -> bool {
    let today = state.calendar.date;
    let days = content.characters.broker.cooldown_days;
    state.politics.characters.get(broker).is_some_and(|c| {
        c.memories.iter().any(|m| {
            m.actor == me && m.kind == MemoryKind::StoodAgainstMe && m.date.days_until(today) < days
        })
    })
}

/// Whether they have leaned on the members over a bill before (they remember
/// who asked, and about what): asked again it would only be said twice
/// (playtest 2026-12-27: six members in turn had the broker lean on the same
/// colleague over one bill).
fn leaned_already(state: &State, broker: CharacterId, bill: u32) -> bool {
    state.politics.characters.get(broker).is_some_and(|c| {
        c.memories.iter().any(|m| {
            m.kind == MemoryKind::LobbiedMe
                && m.subject == Some(characters::Subject::Policy { id: bill })
        })
    })
}

/// What an opening would do now for the player, if it is open (`None`:
/// it is not).
pub fn preview(
    state: &State,
    content: &ContentBundle,
    opening: Opening,
    broker: CharacterId,
    at: Jurisdiction,
) -> Option<Preview> {
    preview_by(state, content, me(state)?, opening, broker, at)
}

/// What an opening would do now for `me` (any politician's character).
pub fn preview_by(
    state: &State,
    content: &ContentBundle,
    me: CharacterId,
    opening: Opening,
    broker: CharacterId,
    at: Jurisdiction,
) -> Option<Preview> {
    if broker == me {
        return None;
    }
    let k = &content.characters.broker;
    let (depend, resent) = town::depend_and_resent(content, &state.politics, broker);
    let mut p = Preview {
        actor: me,
        broker,
        sway: Vec::new(),
        votes: 0.0,
        owe: false,
        broker_owes: false,
        opinions: Vec::new(),
        approval: Vec::new(),
        risk: None,
        gaffe_approval: 0.0,
        standing: 0.0,
        at: Some(at),
        wrong: false,
        unexposable: false,
    };
    let player = characters::player_character(state) == Some(me);
    // Whom the actor takes for the broker of `at`: the player's belief, an
    // NPC's the truth.
    let seen = |at: Jurisdiction| {
        if player {
            believed_broker(state, at).map(|x| x.1)
        } else {
            broker_of(&state.politics, &state.world, &state.population, at)
        }
    };
    let mut where_ = at;
    let liking = |m: PoliticianId| {
        state
            .politics
            .get(m)
            .map(|x| edge_opinion(state, x.character, broker) / 100.0)
            .unwrap_or(0.0)
    };
    match opening {
        Opening::Lobby { policy } => {
            let inst = state.policy.instances.get(policy as usize)?;
            // The broker leans on members, so only while a vote is ahead, and
            // on a bill once: the members have had the word, whoever asked
            // for it.
            let c = content.constitutions.get(&state.meta.constitution)?;
            if !crate::policy::vote_ahead(c, inst)
                || seen(inst.at()) != Some(broker)
                || leaned_already(state, broker, policy)
            {
                return None;
            }
            where_ = inst.at();
            let t = crate::policy::resolve(content, &state.policy, inst)?;
            let t = t.template();
            // Not a bill that cuts against their stake.
            let m = town::leading_town(&state.world, &state.population, inst.at())?;
            let tc = state.politics.characters.towns.get(m.index())?;
            let stake = town::stake_of(content, &state.politics, tc, broker);
            if town::interest(content, t, inst, &stake) < 0.0 {
                return None;
            }
            let owed_by_broker = characters::favours_owed(&state.politics, broker, me) > 0;
            if !owed_by_broker
                && characters::favours_owed(&state.politics, me, broker) as i32
                    >= super::MAX_FAVOR_DEBT
            {
                return None;
            }
            p.owe = !owed_by_broker;
            let c = content.constitutions.get(&state.meta.constitution)?;
            let leans = crate::policy::legislature_leans(
                &content.legislature,
                &content.politics.party_line,
                c,
                &state.world,
                &crate::policy::need_in(state, content, t, Some(inst), inst.at()),
                &state.politics,
                state.meta.seed,
                t,
                inst,
                town::broker_pull(
                    content,
                    &state.politics,
                    &state.world,
                    &state.population,
                    t,
                    inst,
                ),
                crate::policy::district::gains_of(state, content, inst).as_ref(),
            );
            for (id, lean) in leans {
                let Some(x) = state.politics.get(id) else {
                    continue;
                };
                // The player and the actor vote for themselves; the
                // sponsor's mind and a declared vote are made up.
                if x.is_player
                    || x.character == me
                    || inst.sponsor == Some(id)
                    || state.politics.declared_votes.contains_key(&(id.0, policy))
                {
                    continue;
                }
                let amount = k.lobby_sway * compliance(&state.politics, x.character, broker);
                if amount <= 0.0 {
                    continue;
                }
                p.votes += yes_probability(&content.legislature, lean + amount)
                    - yes_probability(&content.legislature, lean);
                p.sway.push((id, amount));
            }
            if p.sway.is_empty() {
                return None;
            }
        }
        Opening::Favour => {
            if characters::favours_owed(&state.politics, broker, me) as i32 >= super::MAX_FAVOR_DEBT
            {
                return None;
            }
            p.broker_owes = true;
            p.opinions.push((broker, me, k.favour_opinion));
            if !resent.is_empty() {
                p.approval.push((k.favour_resent_approval, resent));
            }
        }
        Opening::Oppose => {
            if stood_against_lately(state, content, me, broker) {
                return None;
            }
            p.opinions.push((broker, me, k.oppose_opinion));
            p.standing = -k.standing_opposed;
            for m in members(state, content, at) {
                let Some(x) = state.politics.get(m) else {
                    continue;
                };
                let like = liking(m);
                if x.is_player || x.character == broker || x.character == me || like <= 0.0 {
                    continue;
                }
                p.opinions
                    .push((x.character, me, k.oppose_ally_opinion * like));
            }
            if !resent.is_empty() {
                p.approval.push((k.oppose_resent_approval, resent));
            }
            if !depend.is_empty() {
                p.approval.push((k.oppose_depend_approval, depend));
            }
        }
        Opening::Expose => {
            if stood_against_lately(state, content, me, broker) {
                return None;
            }
            let oratory = state
                .politics
                .politicians
                .iter()
                .find(|x| x.character == me)
                .map_or(0.5, |x| x.oratory as f64);
            p.risk = Some(super::gaffe_risk(content, oratory));
            p.gaffe_approval = k.expose_gaffe_approval;
            p.standing = -k.standing_exposed;
            // On success; the broker's own anger is applied either way.
            p.opinions.push((broker, me, k.expose_opinion));
            for m in members(state, content, at) {
                let Some(x) = state.politics.get(m) else {
                    continue;
                };
                if x.is_player || x.character == broker || x.character == me {
                    continue;
                }
                p.opinions
                    .push((x.character, broker, k.expose_member_opinion));
            }
            if !resent.is_empty() {
                p.approval.push((k.expose_resent_approval, resent));
            }
            p.unexposable = town::leading_town(&state.world, &state.population, at)
                .and_then(|m| state.politics.characters.towns.get(m.index()))
                .and_then(|t| town::shape_def(content, t))
                .is_some_and(|d| !d.exposable);
        }
    }
    p.wrong = player && !holds_power(state, where_, broker);
    Some(p)
}

fn name(state: &State, c: CharacterId) -> String {
    characters::profile(&state.politics, &state.world, c)
        .map(|p| p.full_name())
        .unwrap_or_default()
}

/// The label's arguments: who, what, and the price in numbers.
fn args(
    state: &State,
    content: &ContentBundle,
    o: Opening,
    p: &Preview,
    speaker: CharacterId,
) -> Vec<(String, String)> {
    let mut a = vec![
        ("speaker".into(), name(state, speaker)),
        ("broker".into(), name(state, p.broker)),
    ];
    if let Opening::Lobby { policy } = o
        && let Some(t) = state
            .policy
            .instances
            .get(policy as usize)
            .and_then(|i| crate::policy::resolve(content, &state.policy, i))
    {
        a.push(("bill_key".into(), t.template().name_key.clone()));
        a.push(("members".into(), p.sway.len().to_string()));
        a.push(("votes".into(), format!("{:.1}", p.votes)));
        a.push(("price".into(), if p.owe { "owe" } else { "call_in" }.into()));
    }
    if let Some(r) = p.risk {
        a.push(("risk".into(), format!("{}", (r * 100.0).round() as i64)));
    }
    a
}

/// The replies: lobbying is refused when the broker thinks too little of
/// the player; the rest are said as they are.
fn replies(content: &ContentBundle, o: Opening) -> Vec<Reply> {
    let w = o.word();
    let yes = Reply {
        key: format!("broker-reply-{w}"),
        when: Vec::new(),
        agrees: true,
    };
    match o {
        Opening::Lobby { .. } => vec![
            Reply {
                key: "broker-reply-lobby".into(),
                when: vec![Condition::Opinion {
                    slot: "speaker".into(),
                    min: Some(content.characters.broker.lobby_min_opinion),
                    max: None,
                }],
                agrees: true,
            },
            Reply {
                key: "broker-reply-lobby-no".into(),
                when: Vec::new(),
                agrees: false,
            },
        ],
        _ => vec![yes],
    }
}

fn choice(
    state: &State,
    content: &ContentBundle,
    o: Opening,
    p: &Preview,
    speaker: CharacterId,
) -> Choice {
    let w = o.word();
    Choice {
        id: o.id(),
        label_key: format!("broker-choice-{w}"),
        say_key: format!("broker-say-{w}"),
        args: args(state, content, o, p, speaker),
        replies: replies(content, o),
        cost: ChoiceCost::Conversation,
        odds: None,
        costs: Vec::new(),
        remote: false,
        bill: None,
    }
}

/// The openings for a conversation with `speaker`: with a broker the player
/// knows, lobbying (a bill at a time), a favour and open opposition; with
/// the press, an exposé of a broker the player knows.
fn offer(state: &State, content: &ContentBundle, speaker: CharacterId) -> Vec<Choice> {
    let mut out = Vec::new();
    let known = known_brokers(state);
    for (at, b) in &known {
        if *b != speaker {
            continue;
        }
        for (i, inst) in state.policy.instances.iter().enumerate() {
            if inst.status != PolicyStatus::UnderConsideration {
                continue;
            }
            let o = Opening::Lobby { policy: i as u32 };
            if let Some(p) = preview(state, content, o, *b, *at) {
                out.push(choice(state, content, o, &p, speaker));
            }
        }
        for o in [Opening::Favour, Opening::Oppose] {
            if let Some(p) = preview(state, content, o, *b, *at) {
                out.push(choice(state, content, o, &p, speaker));
            }
        }
    }
    let press = crate::visits::occupation_of(state, speaker).is_some_and(|o| {
        content
            .characters
            .broker
            .press_occupations
            .iter()
            .any(|x| x == o)
    });
    if press
        && let Some((at, b)) = known.iter().find(|(_, b)| *b != speaker)
        && let Some(p) = preview(state, content, Opening::Expose, *b, *at)
    {
        out.push(choice(state, content, Opening::Expose, &p, speaker));
    }
    out
}

/// The broker an opening offered to `speaker` is about.
fn broker_for(
    state: &State,
    o: Opening,
    speaker: CharacterId,
) -> Option<(Jurisdiction, CharacterId)> {
    let known = known_brokers(state);
    match o {
        Opening::Expose => known.into_iter().find(|(_, b)| *b != speaker),
        _ => known.into_iter().find(|(_, b)| *b == speaker),
    }
}

/// Whether an exposé misfires: a keyed draw per turn and broker (DEC-041),
/// so it advances no stream and the odds shown are the odds rolled.
pub fn expose_misfires(state: &State, broker: CharacterId, risk: f64) -> bool {
    state
        .rng
        .keyed(
            Stream::Player,
            &[KEY_EXPOSE, state.calendar.turn as u64, broker.0 as u64],
        )
        .chance(risk)
}

/// Apply a preview: sway and favours directly (the actor's command, as
/// lobbying does), opinions, approval and standing through effect
/// requests. An NPC's approval is scandal valence on their own record, and
/// what they did is a `BrokerDealt` fact (the player's is their command's
/// outcome, and an exposé of theirs a statement the outlets cover).
pub fn apply(state: &mut State, content: &ContentBundle, o: Opening, p: &Preview, misfired: bool) {
    let me = p.actor;
    let npc = state
        .politics
        .politicians
        .iter()
        .find(|x| x.character == me)
        .filter(|x| !x.is_player)
        .map(|x| x.id);
    let date = state.calendar.date;
    let cause = match npc {
        Some(_) => Cause::Actor(me),
        None => Cause::Player(PlayerAct::Talk),
    };
    let mut reqs: Vec<Request> = Vec::new();
    let push = |reqs: &mut Vec<Request>, effect: Effect| reqs.push(Request { effect, cause });
    // Acting on a wrong belief (FALLIBLE_ANSWERS §5): the price is paid,
    // the person is offended by a stand, and nothing else follows.
    let wrong = p.wrong;
    let misfired = misfired || (o == Opening::Expose && (wrong || p.unexposable));
    match o {
        Opening::Lobby { policy } => {
            if !wrong {
                for (id, amount) in &p.sway {
                    *state.politics.sway.entry((id.0, policy)).or_default() += *amount as f32;
                }
            }
            let subject = Some(characters::Subject::Policy { id: policy });
            if p.owe {
                characters::owe(
                    &mut state.politics,
                    me,
                    p.broker,
                    "favour-broker",
                    subject,
                    date,
                );
            } else {
                characters::repay(&mut state.politics, p.broker, me);
            }
            characters::remember(
                &mut state.politics,
                content,
                date,
                p.broker,
                me,
                MemoryKind::LobbiedMe,
                subject,
                Some(0.0),
            );
        }
        Opening::Favour => {
            characters::owe(
                &mut state.politics,
                p.broker,
                me,
                "favour-broker",
                None,
                date,
            );
        }
        Opening::Oppose | Opening::Expose => {}
    }
    for (holder, toward, delta) in &p.opinions {
        let to_broker = *holder == p.broker;
        if o == Opening::Expose && misfired && !to_broker {
            continue;
        }
        // The members' liking of the broker moves nothing when the person
        // is no broker: they think the player foolish instead (below).
        if wrong && !to_broker {
            continue;
        }
        let memory = match (o, to_broker) {
            (Opening::Favour, true) => Some(MemoryKind::StoodWithMe),
            (Opening::Oppose | Opening::Expose, true) => Some(MemoryKind::StoodAgainstMe),
            (Opening::Expose, false) => Some(MemoryKind::Scandal),
            _ => None,
        };
        push(
            &mut reqs,
            Effect::Opinion {
                holder: *holder,
                toward: *toward,
                delta: *delta,
                memory,
            },
        );
    }
    if wrong && o == Opening::Oppose {
        let k = content.talk.fallible.wrong_oppose_opinion;
        if k != 0.0
            && let Some(at) = p.at
        {
            for m in members(state, content, at) {
                let Some(x) = state.politics.get(m) else {
                    continue;
                };
                if x.is_player || x.character == p.broker || x.character == me {
                    continue;
                }
                push(
                    &mut reqs,
                    Effect::Opinion {
                        holder: x.character,
                        toward: me,
                        delta: k,
                        memory: None,
                    },
                );
            }
        }
    }
    if p.standing != 0.0 && !misfired && !wrong {
        push(
            &mut reqs,
            Effect::BrokerStanding {
                broker: p.broker,
                delta: p.standing,
            },
        );
    }
    // Approval: by class for the player; an NPC's, abstracted.
    let approval: Vec<(f64, Vec<u8>)> = if o == Opening::Expose && misfired {
        vec![(p.gaffe_approval, Vec::new())]
    } else if wrong {
        Vec::new()
    } else {
        p.approval.clone()
    };
    match (npc, p.at) {
        (Some(id), _) => {
            let k = content.characters.broker.npc_valence_per_approval;
            let reach = |c: &Vec<u8>| {
                if c.is_empty() {
                    1.0
                } else {
                    c.len() as f64 / 3.0
                }
            };
            let v: f64 = approval.iter().map(|(d, c)| -d * reach(c) * k).sum();
            if let Some(x) = state.politics.get_mut(id) {
                x.scandal = (x.scandal + v as f32).clamp(0.0, 1.0);
            }
        }
        (None, Some(at)) => {
            for (delta, classes) in approval {
                push(
                    &mut reqs,
                    Effect::Approval {
                        scope: Area::In { at },
                        delta,
                        classes,
                        communities: Vec::new(),
                    },
                );
            }
        }
        (None, None) => {}
    }
    crate::asks::effects::apply_now(state, content, reqs);
    // The outcome shows the player's claim was wrong: it is refuted (only
    // the one acted on), and the truth is not revealed.
    if wrong
        && npc.is_none()
        && let Some(m) =
            p.at.and_then(|at| town::leading_town(&state.world, &state.population, at))
    {
        knowledge::refute(
            state,
            &Subject::Broker { town: m },
            &knowledge::ClaimValue::Person { person: p.broker },
            knowledge::Source::Action {
                action: format!("broker.{}", o.word()),
                place: None,
            },
        );
    }
    if let Some(id) = npc {
        let municipality =
            p.at.and_then(|a| a.municipality())
                .map_or(u32::MAX, |m| m.0);
        state.events.record(
            date,
            crate::events::EventKind::BrokerDealt {
                politician: id.0,
                broker: p.broker.0,
                municipality,
                opening: o.word().into(),
                policy: match o {
                    Opening::Lobby { policy } => Some(policy),
                    _ => None,
                },
                misfired,
            },
            cause,
        );
    } else if o == Opening::Expose
        && !misfired
        && let Some(pl) = state.player.as_ref().map(|p| p.politician)
    {
        // A story: the outlets decide next week how to cover it.
        crate::media::statement(state, content, pl, None);
    }
}

/// The choice was picked: apply what its preview said (a refusal does
/// nothing; an exposé rolls its shown risk first).
fn chosen(
    state: &mut State,
    content: &ContentBundle,
    choice: &Choice,
    speaker: CharacterId,
    reply: &Reply,
) -> Done {
    let fail = |key: &str| Done {
        outcome_key: key.into(),
        args: Vec::new(),
        reply_key: None,
    };
    let Some(o) = Opening::parse(&choice.id) else {
        return fail("outcome-talk");
    };
    let Some((at, b)) = broker_for(state, o, speaker) else {
        return fail("outcome-talk");
    };
    let Some(p) = preview(state, content, o, b, at) else {
        return fail("outcome-talk");
    };
    let w = o.word();
    let args = vec![("broker".into(), name(state, b))];
    if !reply.agrees {
        return Done {
            outcome_key: format!("outcome-broker-{w}-refused"),
            args,
            reply_key: None,
        };
    }
    let rolled = o == Opening::Expose && p.risk.is_some_and(|r| expose_misfires(state, b, r));
    apply(state, content, o, &p, rolled);
    if p.wrong {
        return Done {
            outcome_key: format!("outcome-broker-{w}-wrong"),
            args,
            reply_key: matches!(o, Opening::Lobby { .. })
                .then(|| "broker-reply-lobby-wrong".into()),
        };
    }
    let misfired = rolled || (o == Opening::Expose && p.unexposable);
    Done {
        outcome_key: if misfired {
            "outcome-broker-expose-misfired".into()
        } else {
            format!("outcome-broker-{w}")
        },
        args,
        reply_key: None,
    }
}

// --- NPCs and the broker's own moves (DEC-030, DEC-096 §3) ----------------------------

/// Keyed-RNG tags (DEC-041): an NPC's exposé, the broker's rumour.
const KEY_NPC_EXPOSE: u64 = 0xB20C_E501;
const KEY_RUMOUR: u64 = 0xB20C_E502;

/// The opening an NPC politician would take with the broker of `at` now,
/// and its worth (0..1, the AI input `broker_opening`), by the player's
/// previews (DEC-030): lobbying the broker on the bill they most want
/// passed (its expected votes over `npc_votes_full`; not when the broker
/// would refuse them, as they refuse the player); a favour while they
/// campaign without the broker's backing (worth more in a close race); a
/// stand when they loathe the broker beyond `npc_stand_loathing` and
/// nobody has stood against them within `cooldown_days` (an exposé when a
/// paper covers the town and the odds favour it, else open opposition).
/// The best worth wins.
pub fn npc_best(
    state: &State,
    content: &ContentBundle,
    actor: PoliticianId,
    at: Jurisdiction,
    x: &crate::npc::Inputs,
) -> Option<(Opening, f64)> {
    let k = &content.characters.broker;
    let me = state.politics.get(actor)?.character;
    let b = broker_of(&state.politics, &state.world, &state.population, at)?;
    if b == me {
        return None;
    }
    let mut best: Option<(Opening, f64)> = None;
    let mut consider = |o: Opening, w: f64| {
        let w = w.clamp(0.0, 1.0);
        if w > 0.0 && best.is_none_or(|b| w > b.1) {
            best = Some((o, w));
        }
    };
    let open = |o: Opening| preview_by(state, content, me, o, b, at);
    if let Some((bill, dir)) = x.focus_bill
        && dir > 0.0
        && characters::opinion(&state.politics, b, me) as f64 >= k.lobby_min_opinion
        && let Some(p) = open(Opening::Lobby { policy: bill })
    {
        consider(Opening::Lobby { policy: bill }, p.votes / k.npc_votes_full);
    }
    if let Some((ri, ci)) = x.race {
        let backed = state.politics.elections.races.get(ri).and_then(|r| {
            crate::politics::elections::backed(
                &state.politics,
                &state.world,
                &state.population,
                content,
                r,
            )
        });
        if backed.is_none_or(|(_, i)| i != ci) && open(Opening::Favour).is_some() {
            consider(Opening::Favour, 0.3 + 0.5 * x.race_closeness);
        }
    }
    // A town has one fight with its broker at a time: no NPC stands while
    // anyone's stand is within `cooldown_days` (the AI's choice of when,
    // not a rule the player lacks).
    let loathing = -(characters::opinion(&state.politics, me, b) as f64) / 100.0;
    let fought = state.politics.characters.get(b).is_some_and(|c| {
        c.memories.iter().any(|m| {
            m.kind == MemoryKind::StoodAgainstMe
                && m.date.days_until(state.calendar.date) < k.cooldown_days
        })
    });
    if loathing > k.npc_stand_loathing && !fought {
        let paper = state
            .media
            .outlets
            .iter()
            .any(|o| !o.social && o.scope.at() == at);
        let expose = open(Opening::Expose).filter(|p| paper && p.risk.is_some_and(|r| r < 0.5));
        if expose.is_some() {
            consider(Opening::Expose, loathing);
        } else if open(Opening::Oppose).is_some() {
            consider(Opening::Oppose, loathing);
        }
    }
    best
}

/// An NPC politician takes an opening (their AI's `broker` action): the
/// preview as it stands now, an exposé's risk rolled by a keyed draw.
/// Whether it was taken (a broker who refuses them takes nothing).
pub fn npc_take(
    state: &mut State,
    content: &ContentBundle,
    actor: PoliticianId,
    at: Jurisdiction,
    o: Opening,
) -> bool {
    let Some(me) = state.politics.get(actor).map(|p| p.character) else {
        return false;
    };
    let Some(b) = broker_of(&state.politics, &state.world, &state.population, at) else {
        return false;
    };
    if matches!(o, Opening::Lobby { .. })
        && (characters::opinion(&state.politics, b, me) as f64)
            < content.characters.broker.lobby_min_opinion
    {
        return false;
    }
    let Some(p) = preview_by(state, content, me, o, b, at) else {
        return false;
    };
    let misfired = p.risk.is_some_and(|r| {
        mandate_core::rng::keyed(
            state.meta.seed,
            Stream::Npc,
            &[KEY_NPC_EXPOSE, state.calendar.date.0 as u64, actor.0 as u64],
        )
        .chance(r)
    });
    apply(state, content, o, &p, misfired);
    true
}

/// The broker's open opposition in a turn (DEC-096 §3): with chance
/// `rumour_chance` × `scale` (the turns a town's NPCs take, as for their
/// temptation), the broker of `at` has their press contacts spread a
/// rumour about the politician there they regard least, at or below
/// `oppose_regard`, unless one about them is still spreading. The act is a
/// hidden fact of the broker's (`rumour_act`; an organisation's leader is
/// no politician, so theirs never comes out), and it goes the way a leak
/// does (`media::leak`, one rule): a secret of the target's still unknown
/// comes out, else a rumour spreads on social media.
pub fn rumour_turn(state: &mut State, content: &ContentBundle, at: Jurisdiction, scale: f64) {
    let k = &content.characters.broker;
    if !state.media.active || k.rumour_chance <= 0.0 {
        return;
    }
    let Some(b) = broker_of(&state.politics, &state.world, &state.population, at) else {
        return;
    };
    let date = state.calendar.date;
    if !mandate_core::rng::keyed(
        state.meta.seed,
        Stream::Npc,
        &[KEY_RUMOUR, date.0 as u64, b.0 as u64],
    )
    .chance((k.rumour_chance * scale).pmin(1.0))
    {
        return;
    }
    let pol = &state.politics;
    let Some(views) = crate::politics::elections::broker_views(pol, &state.world, b) else {
        return;
    };
    let mut people = crate::politics::officials_at(pol, at);
    for r in pol.elections.races.iter().filter(|r| r.seat.at() == at) {
        for c in &r.candidates {
            if !people.contains(&c.politician) {
                people.push(c.politician);
            }
        }
    }
    let weeks = content.media.rumours.spread_weeks;
    let target = people
        .into_iter()
        .filter(|p| pol.get(*p).is_some_and(|x| x.character != b))
        .filter(|p| {
            !state
                .media
                .rumours
                .iter()
                .any(|u| u.about == *p && u.corrected.is_none() && u.weeks < weeks)
        })
        .filter_map(|p| {
            crate::politics::elections::regard(pol, content, &views, b, p).map(|r| (p, r))
        })
        .filter(|(_, r)| *r <= k.oppose_regard)
        .min_by(|a, b| a.1.pcmp(&b.1).then(a.0.cmp(&b.0)));
    let Some((target, _)) = target else {
        return;
    };
    let Some(def) = content.media.npc_acts.get(&k.rumour_act).cloned() else {
        return;
    };
    let cause = Cause::Actor(b);
    let actors = state
        .politics
        .get(target)
        .map(|p| crate::narrative::Actor::Person { id: p.character })
        .into_iter()
        .collect();
    let leaker = state
        .politics
        .politicians
        .iter()
        .find(|p| p.character == b)
        .map(|p| p.id);
    let hidden = match leaker {
        Some(id) => crate::media::hide(state, content, &def.hidden, id, actors, cause),
        None => state.narrative.hide(crate::narrative::HiddenFact {
            id: 0,
            kind: def.hidden.kind.clone(),
            date,
            actors,
            window: [date, date.add_days(36_500)],
            discoverable_on: None,
            surfaced: false,
            subject: None,
            severity: def.hidden.severity,
            evidence: def.hidden.evidence as f32,
            town: at.municipality().map(|m| m.0),
            fate: None,
            cause: Some(cause),
            secret: None,
            cast: Vec::new(),
        }),
    };
    crate::media::leak(state, target, hidden, cause);
    // The broker put a story about against them (the deeds log, E4).
    if let Some(t) = state.politics.get(target).map(|p| p.character) {
        let d = crate::politics::deeds::NpcDeed::new(
            date,
            b,
            mandate_content::condition::NpcDeedKind::Statement,
            at,
        )
        .against(t);
        let focus = state.focus();
        crate::politics::deeds::record(&mut state.politics, &focus, d);
    }
}
