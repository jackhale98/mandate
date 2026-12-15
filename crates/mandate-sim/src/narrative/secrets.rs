//! Secrets (E9; `docs/design/research/ENGAGEMENT.md` §5): hidden facts
//! about people in the player's focus that the player can find out.
//!
//! A secret is a [`HiddenFact`] whose `secret` names a kind of
//! `secrets.jsonc`, with its `cast` (who plays the kind's roles:
//! `subject`, a `creditor`, a `steward`). It stays a hidden fact: the
//! director times it within its evidence window and the media find it by
//! their own rules (DEC-033 B, DEC-034), whether or not the player does.
//!
//! **Where secrets come from.** A kind that `adopt`s fact kinds tags the
//! hidden facts others leave (an NPC's temptation; never one about the
//! player): `media::fact` does it as the fact is made. The monthly step
//! here (narrative domain, Director phase) seeds the rest in the player's
//! focus, at most `max_live_per_jurisdiction` not yet out per
//! jurisdiction: a holder of a post in debt (`holder`, a keyed draw per
//! person and month: `[month, kind, at.tier_index(), at.raw(), person]`),
//! the plan of whoever runs a works on short time (`plant`), and puts away
//! a works' plan once the works is no longer in that state (it is out: a
//! notice, or moot). A frame's secret is seeded on arrival ([`frame`]).
//! Seeding reads live state, never the ledger: worlds where the player
//! knows and does not know a secret are the same world (K6).
//!
//! **What the player knows** of a secret is the ledger's
//! (`Subject::Secret`); [`teach`] raises it and leaves the kind's leads to
//! the next level (every find leads somewhere). Who knows what, for
//! conversations, is [`known_by`]: derived from the cast and the town,
//! never stored.
//!
//! Facts and Fluent keys only (DEC-054); every draw keyed (DEC-041).

use super::{Actor, CastEntry, HiddenFact, NarrativeState};
use crate::characters::CharacterId;
use crate::player::knowledge::{self, Lead, LeadTarget, Level, Source, Subject};
use crate::scheduler::{Outs, Reads};
use crate::spine::{Cause, Process};
use crate::state::State;
use crate::world::{Jurisdiction, MunicipalityId, PlaceId};
use mandate_content::ContentBundle;
use mandate_content::secrets::{SecretKindDef, SecretKnows, SecretLead, SecretSeed};
use mandate_core::{SimDate, Stream};

/// The role every secret casts: whose secret it is.
pub const SUBJECT: &str = "subject";

/// Keyed-RNG tags (DEC-041): never reused.
pub const KEY_HOLDER: u64 = 0x5EC2_E701;
/// The creditor a holder's debt is owed to.
pub const KEY_CREDITOR: u64 = 0x5EC2_E702;
/// A dig's roll (`actions::secrets`).
pub const KEY_DIG: u64 = 0x5EC2_E703;
/// Whether the subject learns who tipped off the press.
pub const KEY_EXPOSED: u64 = 0x5EC2_E704;

/// A secret not yet out: its window has not passed and no story broke it.
pub fn live(h: &HiddenFact, media: &crate::media::MediaState) -> bool {
    h.secret.is_some() && !h.surfaced && !media.is_out(h.id)
}

/// The jurisdiction a secret is in (its subject's town when it was made).
pub fn at_of(h: &HiddenFact) -> Option<Jurisdiction> {
    h.town.map(|t| Jurisdiction::town(MunicipalityId(t)))
}

/// The person cast in a secret's role.
pub fn person(h: &HiddenFact, role: &str) -> Option<CharacterId> {
    super::person_of(&h.cast, role)
}

/// The secret's kind.
pub fn kind<'c>(content: &'c ContentBundle, h: &HiddenFact) -> Option<&'c SecretKindDef> {
    content.secrets.kind(h.secret.as_deref()?)
}

/// The secrets not yet out in the player's focus, oldest first.
pub fn live_in_focus(state: &State) -> Vec<&HiddenFact> {
    let Some(focus) = state.player.as_ref().map(|p| p.focus()) else {
        return Vec::new();
    };
    state
        .narrative
        .hidden
        .iter()
        .filter(|h| live(h, &state.media) && at_of(h).is_some_and(|a| focus.contains(&a)))
        .collect()
}

/// Narrative domain, Director phase, monthly: seed secrets in the
/// player's focus, and put away a works' plan once it is out. Only in
/// play, while outlets exist (as NPCs' temptations are).
pub fn monthly(n: &mut NarrativeState, r: &Reads<'_>, _out: &mut Outs<'_>) {
    let Some(pl) = r.player else { return };
    if r.content.secrets.kinds.is_empty() || !r.media().active {
        return;
    }
    retire(n, r);
    for at in pl.focus() {
        for k in &r.content.secrets.kinds {
            match &k.seed {
                SecretSeed::Adopt { .. } => {}
                SecretSeed::Holder { .. } => seed_holders(n, r, k, at),
                SecretSeed::Plant { .. } => seed_plants(n, r, k, at),
            }
        }
    }
}

/// Room for another secret at `at`.
fn room(n: &NarrativeState, r: &Reads<'_>, at: Jurisdiction) -> bool {
    let live_here = n
        .hidden
        .iter()
        .filter(|h| live(h, r.media()) && at_of(h) == Some(at))
        .count();
    live_here < r.content.secrets.max_live_per_jurisdiction as usize
}

/// A live secret of a kind about this person already.
fn has(n: &NarrativeState, r: &Reads<'_>, kind: &str, subject: CharacterId) -> bool {
    n.hidden.iter().any(|h| {
        live(h, r.media())
            && h.secret.as_deref() == Some(kind)
            && person(h, SUBJECT) == Some(subject)
    })
}

/// The Named people of `at` (their own place there) with one of these
/// occupations, by id.
fn named_with(
    pol: &crate::politics::PoliticsState,
    world: &crate::world::World,
    at: Jurisdiction,
    occupations: &[String],
    place: Option<PlaceId>,
) -> Vec<CharacterId> {
    pol.characters
        .people
        .iter()
        .filter(|c| c.politician.is_none())
        .filter(|c| {
            c.named.as_deref().is_some_and(|n| {
                occupations.contains(&n.occupation)
                    && n.place.is_some_and(|p| {
                        place.is_none_or(|x| x == p)
                            && world
                                .places
                                .get(p.index())
                                .is_some_and(|pl| at.contains_hood(world, pl.neighborhood))
                    })
            })
        })
        .map(|c| c.id)
        .collect()
}

/// Where a person works (a Named person's own place).
fn workplace(pol: &crate::politics::PoliticsState, who: CharacterId) -> Option<PlaceId> {
    pol.characters.get(who)?.named.as_deref()?.place
}

fn month_key(date: SimDate) -> u64 {
    let c = date.calendar();
    u64::from(c.year) * 12 + u64::from(c.month)
}

fn seed_holders(n: &mut NarrativeState, r: &Reads<'_>, k: &SecretKindDef, at: Jurisdiction) {
    let SecretSeed::Holder {
        max_integrity,
        min_ambition,
        chance,
        creditors,
    } = &k.seed
    else {
        return;
    };
    let pol = r.politics();
    let kind_key = crate::characters::key_of(&k.id);
    let month = month_key(r.date);
    for id in crate::politics::officials_at(pol, at) {
        let Some(p) = pol.get(id) else { continue };
        if p.is_player
            || f64::from(p.integrity) > *max_integrity
            || f64::from(p.ambition) < *min_ambition
            || has(n, r, &k.id, p.character)
            || !room(n, r, at)
        {
            continue;
        }
        let parts = [
            KEY_HOLDER,
            month,
            kind_key,
            at.tier_index(),
            u64::from(at.raw()),
            u64::from(p.character.0),
        ];
        if mandate_core::rng::keyed(r.meta.seed, Stream::Media, &parts).next_f64() >= *chance {
            continue;
        }
        let who = named_with(pol, r.world, at, creditors, None);
        if who.is_empty() {
            continue;
        }
        let mut pick = mandate_core::rng::keyed(
            r.meta.seed,
            Stream::Media,
            &[KEY_CREDITOR, month, kind_key, u64::from(p.character.0)],
        );
        let creditor = who[pick.below(who.len() as u64) as usize];
        let cast = vec![entry(SUBJECT, p.character), entry("creditor", creditor)];
        let h = make(
            r.meta.seed,
            r.date,
            r.media(),
            pol,
            r.content,
            k,
            cast,
            at,
            n.next_hidden,
        );
        n.hide(h);
    }
}

fn seed_plants(n: &mut NarrativeState, r: &Reads<'_>, k: &SecretKindDef, at: Jurisdiction) {
    let SecretSeed::Plant {
        status,
        managers,
        stewards,
    } = &k.seed
    else {
        return;
    };
    let pol = r.politics();
    let world = r.world;
    let plants: Vec<PlaceId> = r
        .economy()
        .plants
        .iter()
        .filter(|p| status.contains(&crate::condition::plant_state(&p.status)))
        .filter(|p| {
            world
                .places
                .get(p.place.index())
                .is_some_and(|pl| at.contains_hood(world, pl.neighborhood))
        })
        .map(|p| p.place)
        .collect();
    for place in plants {
        let Some(manager) = named_with(pol, world, at, managers, Some(place))
            .first()
            .copied()
        else {
            continue;
        };
        if has(n, r, &k.id, manager) || !room(n, r, at) {
            continue;
        }
        let mut cast = vec![entry(SUBJECT, manager)];
        if let Some(s) = named_with(pol, world, at, stewards, Some(place)).first() {
            cast.push(entry("steward", *s));
        }
        let h = make(
            r.meta.seed,
            r.date,
            r.media(),
            pol,
            r.content,
            k,
            cast,
            at,
            n.next_hidden,
        );
        n.hide(h);
    }
}

/// Put away a works' plan once the works is no longer in the state its
/// kind seeds from: it is out (a notice), or moot.
fn retire(n: &mut NarrativeState, r: &Reads<'_>) {
    let pol = r.politics();
    let econ = r.economy();
    let media = r.media();
    for h in n.hidden.iter_mut() {
        if !live(h, media) {
            continue;
        }
        let Some(SecretSeed::Plant { status, .. }) = kind(r.content, h).map(|k| &k.seed) else {
            continue;
        };
        let still = person(h, SUBJECT)
            .and_then(|m| workplace(pol, m))
            .and_then(|p| crate::economy::plants::at_place(econ, p))
            .is_some_and(|p| status.contains(&crate::condition::plant_state(&p.status)));
        if !still {
            h.surfaced = true;
        }
    }
}

fn entry(role: &str, id: CharacterId) -> CastEntry {
    CastEntry {
        role: role.into(),
        actor: Actor::Person { id },
    }
}

/// A secret of `kind` with its cast, to be recorded with the id `id`. A
/// subject who holds a post gets the media's fate, as any hidden fact of a
/// politician does (`media::fact`); anyone else's is private: it comes out
/// only through the player, or as the world moves on.
#[allow(clippy::too_many_arguments)]
pub fn make(
    seed: u64,
    date: SimDate,
    media: &crate::media::MediaState,
    pol: &crate::politics::PoliticsState,
    content: &ContentBundle,
    k: &SecretKindDef,
    cast: Vec<CastEntry>,
    at: Jurisdiction,
    id: u32,
) -> HiddenFact {
    let fact = content.fact_kind(&k.fact);
    let severity = fact.and_then(|f| f.severity).unwrap_or_default();
    let subject = super::person_of(&cast, SUBJECT);
    let politician = subject
        .and_then(|c| pol.characters.get(c))
        .and_then(|c| c.politician);
    let others: Vec<Actor> = cast
        .iter()
        .filter(|c| c.role != SUBJECT)
        .map(|c| c.actor)
        .collect();
    // The secret is its subject's own doing (a debt run up, a plan kept
    // back): the director only times it.
    let cause = subject.map_or(Cause::Process(Process::Director), Cause::Actor);
    let s = &content.secrets;
    let mut h = match politician {
        Some(p) => {
            let spec = mandate_content::HiddenSpec {
                kind: k.fact.clone(),
                severity,
                evidence: s.evidence,
                discoverers: Vec::new(),
            };
            crate::media::fact(seed, date, media, pol, content, &spec, p, others, cause, id)
        }
        None => HiddenFact {
            id,
            kind: k.fact.clone(),
            date,
            actors: subject
                .map(|id| Actor::Person { id })
                .into_iter()
                .chain(others)
                .collect(),
            window: [
                date.add_days(s.window_days[0]),
                date.add_days(s.window_days[1]),
            ],
            discoverable_on: None,
            surfaced: false,
            subject: None,
            severity,
            evidence: s.evidence as f32,
            town: at.municipality().map(|m| m.0),
            fate: None,
            cause: Some(cause),
            secret: None,
            cast: Vec::new(),
        },
    };
    h.secret = Some(k.id.clone());
    h.cast = cast;
    h
}

/// The frame's secret on arrival (E9; DEC-101 §2): the run's cast in the
/// kind's roles; the live secret of the kind about that subject, else one
/// seeded now. The player has heard of it, with its leads. Its id, or
/// `None` where the run casts no subject.
pub fn frame(
    state: &mut State,
    content: &ContentBundle,
    run: &crate::arcs::ArcRun,
    x: &mandate_content::arcs::FrameSecret,
) -> Option<u32> {
    let k = content.secrets.kind(&x.kind)?;
    let cast: Vec<CastEntry> = x
        .cast
        .iter()
        .filter_map(|(role, arc_role)| Some(entry(role, run.person(arc_role)?)))
        .collect();
    let subject = super::person_of(&cast, SUBJECT)?;
    let found = state
        .narrative
        .hidden
        .iter()
        .find(|h| {
            live(h, &state.media)
                && h.secret.as_deref() == Some(k.id.as_str())
                && person(h, SUBJECT) == Some(subject)
        })
        .map(|h| h.id);
    let id = match found {
        Some(id) => id,
        None => {
            let h = make(
                state.meta.seed,
                state.calendar.date,
                &state.media,
                &state.politics,
                content,
                k,
                cast,
                run.at,
                state.narrative.next_hidden,
            );
            state.narrative.hide(h)
        }
    };
    teach(
        state,
        content,
        id,
        Level::Heard,
        Source::Frame {
            template: run.template.clone(),
        },
    );
    Some(id)
}

/// The frame's secret about a run's cast, live and heard of by the player.
pub fn held_for(
    state: &State,
    content: &ContentBundle,
    run: &crate::arcs::ArcRun,
    x: &mandate_content::arcs::FrameSecret,
) -> Option<u32> {
    let subject = run.person(x.cast.get(SUBJECT)?)?;
    state
        .narrative
        .hidden
        .iter()
        .filter(|h| {
            live(h, &state.media)
                && h.secret.as_deref() == Some(x.kind.as_str())
                && person(h, SUBJECT) == Some(subject)
        })
        .find(|h| {
            kind(content, h).is_some()
                && knowledge::knows(state, &Subject::Secret { hidden: h.id }) >= Level::Heard
        })
        .map(|h| h.id)
}

/// Raise what the player knows of a secret (the ledger, player domain:
/// called by the player's own commands and the frame), and leave the
/// kind's leads to the next level. Whether it rose.
pub fn teach(
    state: &mut State,
    content: &ContentBundle,
    hidden: u32,
    level: Level,
    src: Source,
) -> bool {
    let subject = Subject::Secret { hidden };
    let raised = knowledge::teach_one(state, subject.clone(), level, src.clone());
    let Some(h) = state.narrative.hidden.iter().find(|h| h.id == hidden) else {
        return raised;
    };
    let Some(k) = kind(content, h) else {
        return raised;
    };
    let held = knowledge::knows(state, &subject);
    let next = match held {
        Level::Unknown | Level::Heard => Level::Known,
        Level::Known => Level::Detailed,
        Level::Detailed => return raised,
    };
    let town = at_of(h).and_then(|a| a.municipality());
    let leads: Vec<Lead> = k
        .leads
        .iter()
        .filter_map(|l| {
            let (key, to) = match l {
                SecretLead::Person { role } => (
                    "lead-secret-person",
                    LeadTarget::Person {
                        person: person(h, role)?,
                    },
                ),
                SecretLead::Place { kind } => (
                    "lead-secret-place",
                    LeadTarget::PlaceKind {
                        town: town?,
                        kind: kind.clone(),
                    },
                ),
            };
            Some(Lead {
                subject: subject.clone(),
                level: next,
                key: key.into(),
                to,
                since: state.calendar.date,
                source: src.clone(),
            })
        })
        .collect();
    let cap = content.knowledge.leads_cap as usize;
    if let Some(pl) = state.player.as_mut() {
        for l in leads {
            pl.knowledge.lead(l, cap);
        }
    }
    raised
}

/// How much `who` knows of a secret (`Unknown`: nothing): the most any of
/// its kind's `knows` rules gives them. The subject never tells their own
/// secret, whatever they know.
pub fn known_by(state: &State, content: &ContentBundle, h: &HiddenFact, who: CharacterId) -> Level {
    let Some(k) = kind(content, h) else {
        return Level::Unknown;
    };
    let pol = &state.politics;
    let at = at_of(h);
    let mut best = Level::Unknown;
    for w in &k.knows {
        let l = match w {
            SecretKnows::Role {
                role,
                level,
                workplace: shared,
            } => match person(h, role) {
                Some(p) if p == who => *level,
                Some(p)
                    if *shared
                        && workplace(pol, p).is_some()
                        && workplace(pol, p) == workplace(pol, who) =>
                {
                    Level::Heard.min(*level)
                }
                _ => Level::Unknown,
            },
            SecretKnows::Occupation { occupations, level } => {
                let fits = at.is_some_and(|a| {
                    named_with(pol, &state.world, a, occupations, None).contains(&who)
                });
                if fits { *level } else { Level::Unknown }
            }
        };
        best = best.max(l);
    }
    if person(h, SUBJECT) == Some(who) {
        return Level::Unknown;
    }
    best
}

/// How far `who` goes with the player on a secret they know to `level`
/// (`tell`): cool, a rumour; warm, up to `known`; trusting, all of it.
pub fn tells(state: &State, content: &ContentBundle, who: CharacterId, level: Level) -> Level {
    let Some(me) = crate::characters::player_character(state) else {
        return Level::Unknown;
    };
    let t = &content.secrets.tell;
    let pol = &state.politics;
    let warmth = if f64::from(crate::characters::trust(pol, content, who, me)) >= t.detailed_trust {
        Level::Detailed
    } else if f64::from(crate::characters::opinion(pol, who, me)) >= t.known_opinion {
        Level::Known
    } else {
        Level::Heard
    };
    warmth.min(level)
}

/// The chance a dig into this secret turns something up, as shown and
/// rolled (DEC-073): `base + intrigue × the player's intrigue + known`.
pub fn dig_odds(state: &State, content: &ContentBundle, hidden: u32) -> f64 {
    let d = &content.secrets.dig;
    let intrigue = crate::characters::player_character(state)
        .and_then(|c| state.politics.characters.get(c))
        .map_or(0.0, |c| f64::from(c.intrigue));
    let known = knowledge::knows(state, &Subject::Secret { hidden }) >= Level::Known;
    (d.base + d.intrigue * intrigue + if known { d.known } else { 0.0 }).clamp(0.0, d.max)
}

/// The secrets the player holds that a dig could raise: live, heard of,
/// not yet `detailed`.
pub fn diggable(state: &State) -> Vec<u32> {
    live_in_focus(state)
        .into_iter()
        .filter(|h| {
            let l = knowledge::knows(state, &Subject::Secret { hidden: h.id });
            l >= Level::Heard && l < Level::Detailed
        })
        .map(|h| h.id)
        .collect()
}

/// The secrets the player could tip off the press about: live, held at
/// `known` or more, about someone who holds a post (not the player): what
/// a story can be about.
pub fn tippable(state: &State) -> Vec<u32> {
    live_in_focus(state)
        .into_iter()
        .filter(|h| {
            h.subject
                .is_some_and(|s| state.player.as_ref().is_none_or(|p| p.politician != s))
                && knowledge::knows(state, &Subject::Secret { hidden: h.id }) >= Level::Known
        })
        .map(|h| h.id)
        .collect()
}
