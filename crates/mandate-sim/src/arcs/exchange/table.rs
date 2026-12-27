//! The negotiation (EXCHANGE_SCENES §2.4, §6.2): a scene with a `table`.
//! What the other side wants, read from live state; the prompts that come
//! from it (`demand`, `debt_record`, `bind`, `terms`); the deal.
//!
//! **Offers are conditional.** A line of kind `offer` puts a term on the
//! table (`ArcExchangeState::table`) and moves the other side by what it
//! is worth to them, by the one formula. Nothing on the table happens
//! unless the scene ends in a deal: then each term's mark is set and its
//! effects requested, a vote is declared with the vote's own command, and
//! the watchers hear of it.
//!
//! **The deal is the other side's lean** (§2.4): at or over 0, with
//! something on the table and every round answered, it is struck (won);
//! under `walk_away` it is no deal (lost); between, nothing is agreed
//! (split). Nothing here reads what the player knows.

use super::attacks::{self, Opponent};
use super::state::{ArcExchangeState, Attack, Subject, What};
use crate::arcs::{ArcActor, ArcRun};
use crate::characters::{self, CharacterId, MemoryKind};
use crate::events::EventLog;
use crate::narrative::cast::View;
use crate::scheduler::Effect;
use crate::spine::Thread;
use mandate_content::exchange::{
    ArcExchangeDef, ExchangeParams, Outcome, SourceKind, TableOfferKind, TableVote, TableWant,
};
use mandate_core::math::PortableFloat;

/// What the other side wants, as it stands now.
#[derive(Clone, Debug, PartialEq)]
pub enum Wanted {
    /// The player's vote on a bill.
    Vote {
        person: CharacterId,
        policy: u32,
        vote: TableVote,
    },
    /// Relief for the plant at a place: its gap to its reprieve line.
    Relief { place: u32, gap: f64 },
}

impl Wanted {
    pub fn key(&self) -> &'static str {
        match self {
            Wanted::Vote { .. } => "vote",
            Wanted::Relief { .. } => "relief",
        }
    }

    /// What it is about: the bill, or the matter of the run.
    pub fn subject(&self, v: &View<'_>, p: &ExchangeParams) -> Subject {
        match self {
            Wanted::Vote { policy, .. } => Subject::of(
                What::Bill { policy: *policy },
                v.r.policy()
                    .instances
                    .get(*policy as usize)
                    .and_then(|i| attacks::worry_of(v, p, i, None)),
            ),
            Wanted::Relief { .. } => Subject::of(What::Arc, None),
        }
    }
}

/// The bill a person wants the player's vote on: the one they called a
/// favour in on, else the one a yes would cost the player (their own, or
/// one they back). Only a bill the player can still vote on.
pub fn bill_wanted(v: &View<'_>, person: CharacterId) -> Option<u32> {
    let me = v.me()?;
    v.pol
        .characters
        .favours
        .iter()
        .filter(|f| f.debtor == me && f.creditor == person)
        .find_map(|f| f.called)
        .filter(|b| v.can_vote(*b))
        .or_else(|| crate::condition::costly_bill(v, person, true).map(|x| x.0))
}

/// What the scene's table wants, read now (in the order listed).
pub fn wanted(v: &View<'_>, run: &ArcRun, def: &ArcExchangeDef) -> Vec<Wanted> {
    let Some(t) = &def.table else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for w in &t.wants {
        match w {
            TableWant::Vote { role, vote } => {
                if let Some(person) = run.person(role)
                    && let Some(policy) = bill_wanted(v, person)
                {
                    out.push(Wanted::Vote {
                        person,
                        policy,
                        vote: *vote,
                    });
                }
            }
            TableWant::Relief { place } => {
                let Some(ArcActor::Place { id }) = run.actor(place) else {
                    continue;
                };
                let econ = v.r.economy();
                let Some(plant) = crate::economy::plants::at_place(econ, id) else {
                    continue;
                };
                let Some(f) = crate::economy::plants::facts(econ, v.r.world, v.content(), plant.id)
                else {
                    continue;
                };
                let line = v.content().economy.industries.reprieve_line;
                out.push(Wanted::Relief {
                    place: id.0,
                    gap: (line - f.demand).pmax(0.0),
                });
            }
        }
    }
    out
}

/// The table's sources that read state (§4.1): what is asked, how the
/// player has paid this person before, what a yes would cost them.
#[allow(clippy::too_many_arguments)]
pub fn attacks(
    v: &View<'_>,
    log: &EventLog,
    p: &ExchangeParams,
    run: &ArcRun,
    def: &ArcExchangeDef,
    opp: &Opponent,
    source: SourceKind,
) -> Vec<Attack> {
    let at = |subject: Subject, size: f64, anchor| Attack {
        source,
        subject,
        size: size.clamp(0.0, 1.0) as f32,
        anchor,
        p: 1.0,
        group: None,
    };
    match source {
        SourceKind::Demand => wanted(v, run, def)
            .iter()
            .map(|w| match w {
                Wanted::Vote { policy, .. } => at(
                    w.subject(v, p),
                    p.size.demand,
                    log.head(Thread::Bill(*policy))
                        .filter(|e| log.get(*e).is_some()),
                ),
                Wanted::Relief { gap, .. } => at(
                    w.subject(v, p),
                    (gap * p.size.relief_scale).pmax(p.size.question),
                    log.head(Thread::Arc(run.id.0))
                        .filter(|e| log.get(*e).is_some()),
                ),
            })
            .collect(),
        // A word broken to them, or a call they made let pass: what they
        // remember of the player. A clean record gives nothing.
        SourceKind::DebtRecord => {
            let (Some(o), Some(me)) = (opp.id, v.me()) else {
                return Vec::new();
            };
            let n = v.pol.characters.get(o).map_or(0, |c| {
                c.memories
                    .iter()
                    .filter(|m| {
                        m.actor == me
                            && matches!(m.kind, MemoryKind::BrokePromise | MemoryKind::IgnoredMe)
                    })
                    .count()
            });
            if n == 0 {
                Vec::new()
            } else {
                vec![at(
                    Subject::of(What::Record, None),
                    p.size.debt_record * n as f64,
                    None,
                )]
            }
        }
        // What a yes would cost: the seat, the party's line, a promise.
        SourceKind::Bind => wanted(v, run, def)
            .iter()
            .filter_map(|w| match w {
                Wanted::Vote { policy, .. } => crate::condition::bind_of(v, *policy)
                    .map(|_| at(w.subject(v, p), p.size.bind, None)),
                Wanted::Relief { .. } => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The terms (§2.4, round 3): what the other side wants, put again; the
/// room's question where the table wants nothing that can be read.
pub fn terms(
    v: &View<'_>,
    p: &ExchangeParams,
    run: &ArcRun,
    def: &ArcExchangeDef,
) -> Option<Attack> {
    let w = wanted(v, run, def).into_iter().next()?;
    Some(Attack {
        source: SourceKind::Terms,
        subject: w.subject(v, p),
        size: p.size.question as f32,
        anchor: None,
        p: 1.0,
        group: None,
    })
}

/// The bind of a bill, for the prompt's words (`seat`, `party`,
/// `promise`).
pub fn bind(v: &View<'_>, policy: u32) -> Option<&'static str> {
    crate::condition::bind_of(v, policy)
}

/// How a table ends (§2.4): the other side's lean, what is on the table,
/// whether every round was answered.
pub fn outcome(
    p: &ExchangeParams,
    run: &ArcRun,
    def: &ArcExchangeDef,
    xs: &ArcExchangeState,
    absent: bool,
) -> Option<Outcome> {
    def.table.as_ref()?;
    if absent {
        return Some(Outcome::Absent);
    }
    let other = run.person(&def.sides.other);
    let lean = xs
        .groups
        .iter()
        .find(|g| other.is_some() && g.group.person() == other)
        .or_else(|| xs.groups.iter().find(|g| g.group.person().is_some()))
        .map_or(0.0, |g| f64::from(g.lean));
    let answered =
        xs.rounds.len() >= usize::from(def.rounds(p)) && xs.rounds.iter().all(|r| r.kind.is_some());
    Some(if lean < p.walk_away {
        Outcome::Lost
    } else if lean >= 0.0 && answered && !xs.table.is_empty() {
        Outcome::Won
    } else {
        Outcome::Split
    })
}

/// A deal struck: each term on the table sets its mark and asks for its
/// effects (the vote is declared by the command that ended the scene).
pub(crate) fn struck(
    v: &View<'_>,
    run: &mut ArcRun,
    def: &ArcExchangeDef,
    xs: &ArcExchangeState,
) -> Vec<Effect> {
    let Some(t) = &def.table else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for id in &xs.table {
        let Some(o) = t.offer(id) else {
            continue;
        };
        if let Some(m) = &o.sets {
            run.set_mark(m);
        }
        let asked = crate::arcs::effects::resolve(v, run, &o.effects);
        run.add_heat(asked.heat);
        out.extend(asked.requests);
    }
    out
}

/// The vote a deal puts on record, if a vote was on the table.
pub fn vote_struck(
    v: &View<'_>,
    run: &ArcRun,
    def: &ArcExchangeDef,
    tabled: &[String],
) -> Option<(u32, TableVote)> {
    let t = def.table.as_ref()?;
    let on = tabled
        .iter()
        .filter_map(|id| t.offer(id))
        .any(|o| o.kind == TableOfferKind::Vote);
    if !on {
        return None;
    }
    wanted(v, run, def).into_iter().find_map(|w| match w {
        Wanted::Vote { policy, vote, .. } => Some((policy, vote)),
        Wanted::Relief { .. } => None,
    })
}

/// Who hears how it ended (§2.4, `watchers`): holders of a power here
/// (the player and the other side aside), only those who owe the player
/// or are owed by them where it says so; their opinion moves by a deal or
/// by none.
pub(crate) fn watchers(
    v: &View<'_>,
    p: &ExchangeParams,
    run: &ArcRun,
    def: &ArcExchangeDef,
    outcome: Outcome,
) -> Vec<Effect> {
    let Some(w) = def.table.as_ref().and_then(|t| t.watchers.as_ref()) else {
        return Vec::new();
    };
    let (Some(power), Some(me), Some(pl)) = (w.power, v.me(), v.player()) else {
        return Vec::new();
    };
    let delta = match outcome {
        Outcome::Won => p.world.watch_paid,
        Outcome::Lost | Outcome::Absent => p.world.watch_burned,
        Outcome::Split => return Vec::new(),
    };
    let other = run.person(&def.sides.other);
    let mut out = Vec::new();
    for id in crate::arcs::cast::power_holders(v, run.at, power) {
        if id == pl.politician {
            continue;
        }
        let Some(c) = v.pol.get(id).map(|x| x.character) else {
            continue;
        };
        if Some(c) == other {
            continue;
        }
        let tied = characters::favours_owed(v.pol, c, me) > 0
            || characters::favours_owed(v.pol, me, c) > 0;
        if w.who.as_deref() == Some("owed_or_owing") && !tied {
            continue;
        }
        out.push(Effect::Opinion {
            holder: c,
            toward: me,
            delta,
            memory: None,
        });
    }
    out
}
