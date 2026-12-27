//! The player's lines (EXCHANGE_SCENES §3): every line the state supports
//! this round, the four or five shown, and the one locked line.
//!
//! **Lines are earned.** Each kind has a requirement in real state and a
//! strength computed from real quantities; only the safe move has neither.
//!
//! **Not a checklist** (DEC-091, binding on this file):
//! - a line that knowledge opens is a different line with its own cost
//!   and its own audience (`heard` names one group; `turn` makes an enemy
//!   and may not stand; `proof` may not stand), never a plain line made
//!   stronger for everyone: what the player knows changes no number of a
//!   line they could say anyway;
//! - second-hand knowledge gives the line with its risk shown (`hold`),
//!   not no line;
//! - the lines of the unprepared (`record`, `own`, `promise`, `offer`,
//!   `pass`) need nothing learned;
//! - the locked line names a route, one a round, and never what was
//!   missed.
//!
//! The choice of which lines to show ranks by truth (§3.3): what the
//! player knows changes what the preview can tell them, never the list
//! beyond the requirements.

use super::attacks;
use super::audience;
use super::landing::{self, Known, LineIn, RoundIn};
use super::state::{ArcExchangeState, Group, GroupLean, Subject, What};
use crate::arcs::ArcRun;
use crate::characters::CharacterId;
use crate::narrative::cast::View;
use crate::player::knowledge::{self, Subject as Learned};
use crate::state::State;
use crate::world::{Jurisdiction, NeighborhoodId};
use mandate_content::ContentBundle;
use mandate_content::exchange::{
    ArcExchangeDef, ExchangeParams, MoveKind, PrepRemoves, SourceKind, TableOfferKind,
};
use mandate_content::knowledge::Level;
use mandate_core::StableSort;
use mandate_core::math::PortableFloat;

/// A cost or a side effect of a line, as a key with its arguments. Always
/// exact: what an action does is never gated by what the player knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub key: String,
    pub args: Vec<(String, String)>,
}

fn note(key: &str, args: &[(&str, String)]) -> Note {
    Note {
        key: key.to_string(),
        args: args
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    }
}

/// What saying a line does besides moving the room: requests to the
/// owning systems, and the run's own changes.
#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    /// A real promise in the asks system.
    Promise {
        template: String,
        answer: Option<String>,
    },
    /// A draft exists.
    Draft { template: String },
    /// The player's Standing moves.
    Standing { delta: f64 },
    /// The other side remembers being pressed.
    Pressed { person: CharacterId },
    /// A hidden fact is out: the media open it as a story.
    Surface { hidden: u32 },
    /// A slot of the player's time.
    Slot,
    /// The prompt's attack cannot be used again in this scene.
    Retire,
    /// The room's temper falls.
    Cool { by: f64 },
    /// A term goes on the table (`offer:<id>`): it takes effect only if a
    /// deal is struck.
    Table { id: String },
}

/// What the player can know of the other side's answer to a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerSeen {
    /// The kind cannot be answered.
    Never,
    /// They have none.
    No,
    /// They have one.
    Yes,
    /// The player does not know them well enough to say.
    Maybe,
}

/// One line the player may say this round.
#[derive(Clone, Debug, PartialEq)]
pub struct Opt {
    /// Stable (`record:law.17`, `heard:hood.4`, `pass`): never a place in
    /// a list.
    pub id: String,
    pub kind: MoveKind,
    pub subject: Subject,
    /// The group a targeted line names.
    pub target: Option<usize>,
    pub line: LineIn,
    /// A `prep` mark added it.
    pub prep: bool,
    pub notes: Vec<Note>,
    pub deeds: Vec<Deed>,
    /// Arguments of its label and its sentence.
    pub args: Vec<(String, String)>,
    pub answer_seen: AnswerSeen,
    /// About another worry than the prompt's: never shown (§17, the
    /// round's topic). A line with no worry of its own is not, unless it
    /// offers something new (`Opt::changes_subject`).
    pub off_topic: bool,
}

impl Opt {
    /// Which of the line's wordings (`<text>-say-<kind>-<n>`) the player
    /// says this round. One draw for the choice and for the scene: the
    /// words on the button are the words said (playtest 2026-12-27).
    pub fn wording(
        &self,
        p: &ExchangeParams,
        seed: u64,
        run: &ArcRun,
        beat: &crate::arcs::BeatRef,
        round: u8,
    ) -> u8 {
        let key = mandate_core::hash::derive_u64(&self.id, &[]);
        attacks::keyed(seed, attacks::KEY_SAY, run, beat, round, key)
            .range_i64(1, i64::from(p.say_variants.max(1))) as u8
    }

    /// The words of this line in its `wording`: see [`say_key`].
    pub fn say_key(&self, def: &ArcExchangeDef, wording: u8) -> String {
        say_key(def, self.kind, &self.id, wording)
    }

    /// Whether this line, which does not answer the prompt, is about
    /// something else than the worry asked about. A record, a doorstep or a
    /// turn with no worry of its own is the player's to bring up anywhere;
    /// an offer of something new is not ("Clean politics", asked about
    /// rents): it has to speak to the worry, or to the arc's own matter.
    fn changes_subject(&self, topic: &str, arcs: &[String]) -> bool {
        match (&self.subject.concern, &self.subject.what) {
            (Some(c), _) => c != topic,
            (None, What::Template { template }) => !arcs.contains(template),
            (None, _) => self.kind == MoveKind::Promise,
        }
    }
}

/// The sentence a line is said in: `<text>-say-<kind>-<n>`, and for a term
/// put on a table `<text>-say-offer-<term>-<n>`. A table has several terms
/// on offer at once, so each is said in its own words.
pub fn say_key(def: &ArcExchangeDef, kind: MoveKind, option: &str, wording: u8) -> String {
    let term = option
        .strip_prefix("offer:")
        .filter(|_| kind == MoveKind::Offer && def.table.is_some());
    match term {
        Some(t) => format!("{}-say-{}-{t}-{wording}", def.text, kind.key()),
        None => format!("{}-say-{}-{wording}", def.text, kind.key()),
    }
}

/// The line the scene allows and the player cannot say, with a route.
#[derive(Clone, Debug, PartialEq)]
pub struct Locked {
    pub kind: MoveKind,
    /// `exchange-locked-<reason>`.
    pub key: String,
    pub args: Vec<(String, String)>,
}

/// The round as the formula sees it: the prompt's size and fit, the room.
pub fn round_in(
    v: &View<'_>,
    p: &ExchangeParams,
    run: &ArcRun,
    def: &ArcExchangeDef,
    xs: &ArcExchangeState,
) -> Option<RoundIn> {
    let prompt = xs.prompt.as_ref()?;
    let oratory = v
        .player()
        .and_then(|pl| v.pol.get(pl.politician))
        .map_or(0.5, |me| f64::from(me.oratory));
    Some(RoundIn {
        size: f64::from(prompt.attack.size),
        cold: cold(p, run, def, xs.round),
        voice: p.voice_base + p.voice_span * oratory,
        temper: temper(run, def),
        stood: prompt.stood,
        fit: audience::fit(
            v,
            p,
            &xs.groups,
            None,
            prompt.attack.subject.concern.as_deref(),
        ),
        lean: xs.groups.iter().map(|g| f64::from(g.lean)).collect(),
    })
}

/// `cold` in the first round unless the player knew what was coming.
pub fn cold(p: &ExchangeParams, run: &ArcRun, def: &ArcExchangeDef, round: u8) -> f64 {
    let warned = def
        .prep
        .iter()
        .any(|x| x.removes == Some(PrepRemoves::Cold) && run.has_mark(&x.mark));
    if round == 1 && !warned { p.cold } else { 1.0 }
}

/// `1 − drag × heat` where the scene has a temper (the run's own heat).
pub fn temper(run: &ArcRun, def: &ArcExchangeDef) -> f64 {
    match &def.temper {
        Some(t) => (1.0 - f64::from(t.drag) * f64::from(run.heat)).clamp(0.0, 1.0),
        None => 1.0,
    }
}

/// How well the player knows a hidden fact.
fn secret_known(v: &View<'_>, hidden: u32) -> Level {
    knowledge::level_of(v.player(), &Learned::Secret { hidden })
}

fn hold(p: &ExchangeParams, level: Level) -> f64 {
    match level {
        Level::Unknown => 0.0,
        Level::Heard => p.hold.heard,
        Level::Known => p.hold.known,
        Level::Detailed => p.hold.detailed,
    }
}

fn concern_key(content: &ContentBundle, id: &str) -> String {
    content
        .concerns
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.talk_key.clone().unwrap_or_else(|| c.name_key.clone()))
        .unwrap_or_default()
}

/// How far some attitudes lean the way a worry's worried voters do, −1..1
/// (`concerns::ranked`'s lean, for one person).
pub(crate) fn alignment(content: &ContentBundle, concern: &str, attitudes: &[f32]) -> f64 {
    let Some(c) = content.concerns.iter().find(|c| c.id == concern) else {
        return 0.0;
    };
    let norm: f64 = c.attitude_weights.iter().map(|w| w.abs()).sum();
    if norm <= 0.0 {
        return 0.0;
    }
    (c.attitude_weights
        .iter()
        .zip(attitudes)
        .map(|(w, a)| w * f64::from(*a))
        .sum::<f64>()
        / norm)
        .clamp(-1.0, 1.0)
}

/// The audience's neighbourhoods, once each.
fn room_hoods(v: &View<'_>, groups: &[GroupLean]) -> Vec<usize> {
    let mut hoods: Vec<usize> = groups
        .iter()
        .flat_map(|g| audience::hoods_of(v.r.world, &g.group))
        .collect();
    hoods.stable_sort();
    hoods.dedup();
    hoods
}

/// A worry's level in some neighbourhoods: (measured, felt), as a
/// statistic shows it and as the residents feel it (`concerns::ranked`).
fn level_in(v: &View<'_>, hoods: &[usize], concern: &str) -> Option<(f64, f64)> {
    if hoods.is_empty() {
        return None;
    }
    let content = v.content();
    let i = content.concerns.iter().position(|c| c.id == concern)?;
    let scope = crate::concerns::Scope::District(hoods);
    let pop = v.r.population();
    let at = |by| {
        crate::concerns::ranked(pop, content, v.r.world, scope, by)
            .into_iter()
            .find(|(ci, _)| *ci == i)
            .map_or(0.0, |(_, w)| w)
    };
    Some((
        at(mandate_content::condition::Worry::Measured),
        at(mandate_content::condition::Worry::Felt),
    ))
}

/// The room's worries as its residents feel them, strongest first, by
/// content id.
fn room_worries(v: &View<'_>, hoods: &[usize]) -> Vec<String> {
    if hoods.is_empty() {
        return Vec::new();
    }
    let ranking = crate::concerns::ranked(
        v.r.population(),
        v.content(),
        v.r.world,
        crate::concerns::Scope::District(hoods),
        mandate_content::condition::Worry::Felt,
    );
    crate::concerns::top(&ranking, usize::MAX)
        .filter_map(|(i, _)| v.content().concerns.get(i).map(|c| c.id.clone()))
        .collect()
}

/// The player's record against a worry they would speak for: each vote
/// they declared against a bill on it, and each public promise on it they
/// broke.
fn contrary(v: &View<'_>, p: &ExchangeParams, concern: &str) -> u32 {
    let (Some(pl), content) = (v.player(), v.content()) else {
        return 0;
    };
    let votes = attacks::declared(v, pl.politician)
        .into_iter()
        .filter(|(_, vote)| *vote < 0)
        .filter(|(policy, _)| {
            v.r.policy()
                .instances
                .get(*policy as usize)
                .and_then(|i| attacks::worry_of(v, p, i, Some(concern)))
                .as_deref()
                == Some(concern)
        })
        .count();
    let broken =
        v.r.asks()
            .asks
            .iter()
            .filter(|a| a.promise || a.public)
            .filter(|a| matches!(a.status, crate::asks::AskStatus::Broken { .. }))
            .filter(|a| {
                content
                    .promise(&a.template)
                    .is_some_and(|t| t.answers.about().is_some_and(|c| c == concern))
            })
            .count();
    u32::try_from(votes + broken).unwrap_or(u32::MAX)
}

/// The share of the holders of a power at a jurisdiction (the player
/// aside) who would back them: of their party, thinking well of them, or
/// owing them a favour (the reading the `body_support` condition takes).
fn backing(v: &View<'_>, at: Jurisdiction, power: mandate_content::Power) -> f64 {
    let (Some(pl), Some(me)) = (v.player(), v.me()) else {
        return 0.0;
    };
    let mine = v.pol.get(pl.politician).and_then(|x| x.party);
    let others: Vec<&crate::politics::Politician> = crate::arcs::cast::power_holders(v, at, power)
        .into_iter()
        .filter(|id| *id != pl.politician)
        .filter_map(|id| v.pol.get(id))
        .collect();
    if others.is_empty() {
        return 0.0;
    }
    let n = others
        .iter()
        .filter(|x| {
            (mine.is_some() && x.party == mine)
                || f64::from(crate::characters::opinion(v.pol, x.character, me)) >= 10.0
                || crate::characters::favours_owed(v.pol, x.character, me) > 0
        })
        .count();
    n as f64 / others.len() as f64
}

/// Every line the state supports this round (§3.3, step 1), in the
/// table's order then by id. The first is never "the right answer".
#[allow(clippy::too_many_lines)]
pub fn options(
    st: &State,
    content: &ContentBundle,
    p: &ExchangeParams,
    run: &ArcRun,
    arc: &mandate_content::arcs::ArcDef,
    def: &ArcExchangeDef,
    xs: &ArcExchangeState,
) -> Vec<Opt> {
    let Some(prompt) = xs.prompt.as_ref() else {
        return Vec::new();
    };
    let menu = if def.moves.contains(&MoveKind::Promise) {
        crate::asks::commands::promise_menu(st, content)
    } else {
        Vec::new()
    };
    // A scene where any line may slip (an interview): the press's own
    // gaffe risk, on every line but the safe one.
    let slip = if def.slip {
        crate::actions::press_gaffe_risk(st, content)
    } else {
        0.0
    };
    let topic = prompt.attack.subject.concern.clone();
    crate::condition::on_state(st, content, |v| {
        let Some(pl) = v.player() else {
            return Vec::new();
        };
        let opp = attacks::opponent(v, p, run, def);
        let groups = &xs.groups;
        let n = groups.len();
        let room = vec![1.0; n];
        let used_kind = |k: MoveKind| xs.used.iter().any(|u| u.split(':').next() == Some(k.key()));
        let repeat = |k: MoveKind| if used_kind(k) { p.repeat } else { 1.0 };
        let other_known = opp
            .id
            .map_or(Level::Unknown, |o| audience::person_known(v, o));
        let today = v.date();
        let mut out: Vec<Opt> = Vec::new();
        let mut push = |mut o: Opt, immune: bool| {
            if xs.used.contains(&o.id) {
                return;
            }
            // What the other side will answer (§4.3), and what the player
            // can know of it (§5.7).
            let held = (o.kind.answerable() && xs.answers_left > 0 && !immune)
                .then(|| {
                    xs.answers
                        .iter()
                        .find(|a| {
                            a.kind == o.kind && a.what.as_ref().is_none_or(|w| *w == o.subject.what)
                        })
                        .map(|a| f64::from(a.size))
                })
                .flatten()
                .unwrap_or(0.0);
            let seen_well = other_known >= Level::Known;
            o.answer_seen = if !o.kind.answerable() {
                AnswerSeen::Never
            } else if !seen_well {
                AnswerSeen::Maybe
            } else if held > 0.0 {
                AnswerSeen::Yes
            } else {
                AnswerSeen::No
            };
            o.line.answer = if !o.kind.answerable() || seen_well {
                Known::exact(held)
            } else {
                Known::between(held, 0.0, p.answer(o.kind))
            };
            o.line.answers = o.kind.always_answers()
                || o.subject.same(&prompt.attack.subject)
                || (o.kind == MoveKind::Proof
                    && (prompt.attack.source.fault() || prompt.attack.source.deniable()))
                // A term on the table answers what is asked for (§2.4);
                // the record answers whether the player is fit (§6.3).
                || (o.deeds.iter().any(|d| matches!(d, Deed::Table { .. }))
                    && matches!(
                        prompt.attack.source,
                        SourceKind::Demand | SourceKind::Terms | SourceKind::Bind
                    ))
                || (o.kind == MoveKind::Record && prompt.attack.source == SourceKind::Fitness);
            o.off_topic = !o.line.answers
                && topic
                    .as_deref()
                    .is_some_and(|t| o.changes_subject(t, &arc.answers));
            if slip > 0.0 && o.kind != MoveKind::Pass {
                o.line.p *= 1.0 - slip;
                o.notes.push(note(
                    "exchange-risk-slip",
                    &[("pct", format!("{}", (slip * 100.0).round() as i64))],
                ));
            }
            out.push(o);
        };
        let blank = |id: String, kind: MoveKind, subject: Subject, strength: f64| Opt {
            id,
            kind,
            line: LineIn {
                kind,
                strength: strength.clamp(0.0, 1.0),
                p: 1.0,
                answers: false,
                answer: Known::exact(0.0),
                fit: audience::fit(v, p, groups, Some(kind), subject.concern.as_deref()),
                reach: room.clone(),
            },
            subject,
            target: None,
            prep: false,
            notes: Vec::new(),
            deeds: Vec::new(),
            args: Vec::new(),
            answer_seen: AnswerSeen::Never,
            off_topic: false,
        };
        // A record line's chance where the record is thin (§17.3).
        let doubt = |o: &mut Opt, delivered: f64| {
            let x =
                (1.0 - p.lines.record_doubt * (1.0 - delivered.clamp(0.0, 1.0))).clamp(0.0, 1.0);
            if x < 1.0 {
                o.line.p *= x;
                o.notes.push(note("exchange-risk-record", &[]));
            }
        };
        // The room, and the worry a line of the player's own speaks to: the
        // round's, else the room's strongest.
        let hoods = room_hoods(v, groups);
        let worries = room_worries(v, &hoods);
        let theme = topic.clone().or_else(|| worries.first().cloned());
        let mine: Vec<f32> = v
            .pol
            .get(pl.politician)
            .map(|x| x.attitudes.clone())
            .unwrap_or_default();
        let integrity = v
            .pol
            .get(pl.politician)
            .map_or(0.5, |x| f64::from(x.integrity).clamp(0.0, 1.0));
        for kind in MoveKind::ALL {
            if !def.moves.contains(&kind) {
                continue;
            }
            match kind {
                MoveKind::Record => {
                    for (policy, concern, s) in attacks::laws(v, p, topic.as_deref()) {
                        let inst = v.r.policy().instances.get(policy as usize);
                        let subject = Subject::of(What::Law { policy }, Some(concern.clone()));
                        let mut o = blank(
                            format!("record:law.{policy}"),
                            kind,
                            subject,
                            s * repeat(kind),
                        );
                        // A thin record may not hold (§17.3): as far as the
                        // ledger falls short.
                        doubt(&mut o, s);
                        // A law's own area decides whom it reaches.
                        if let Some(area) = inst.and_then(|i| i.area()) {
                            for (gi, g) in groups.iter().enumerate() {
                                let hoods = audience::hoods_of(v.r.world, &g.group);
                                if g.group.crowd()
                                    && !area.iter().any(|h| hoods.contains(&h.index()))
                                {
                                    o.line.reach[gi] = p.spill;
                                }
                            }
                        }
                        // Works the player opened (the Legacy's works
                        // categories) speak as works, the rest as laws.
                        let works = inst
                            .and_then(|i| crate::policy::resolve(content, v.r.policy(), i))
                            .is_some_and(|t| {
                                content
                                    .act_flow
                                    .legacy
                                    .works_categories
                                    .contains(&t.category)
                            });
                        o.args = vec![
                            ("record".into(), if works { "works" } else { "law" }.into()),
                            ("worry_key".into(), concern_key(content, &concern)),
                        ];
                        o.args.extend(
                            crate::policy::law_args(content, v.r.policy(), policy)
                                .unwrap_or_default(),
                        );
                        // What it has done, in its own measure (playtest
                        // 2026-12-15: the record names the law's effect).
                        if let Some((reading, amount)) =
                            inst.and_then(|i| attacks::delivered_reading(v, p, i, &concern))
                        {
                            let n = amount.round() as i64;
                            // A sum paid is booked in fixed money: said at
                            // today's prices, as the law's card says it (on
                            // the note only: the result's arguments are kept).
                            let money =
                                (amount * v.r.economy().national.price_level).round() as i64;
                            o.notes.push(note(
                                "exchange-note-record-effect",
                                &[
                                    ("effect", reading.clone()),
                                    ("amount", n.to_string()),
                                    ("money", money.to_string()),
                                ],
                            ));
                            o.args.push(("effect".into(), reading));
                            o.args.push(("amount".into(), n.to_string()));
                        }
                        push(o, false);
                    }
                    // Their own bill before a vote, their own law too new to
                    // have done anything: said as what it is, and worth less
                    // than a law that is working.
                    let work = attacks::own_work(v, p, topic.as_deref());
                    for (policy, how, concern) in &work {
                        let (key, strength) = match how {
                            attacks::OwnWork::Bill => ("bill", p.lines.own_bill),
                            attacks::OwnWork::New => ("new", p.lines.new_law),
                        };
                        let mut o = blank(
                            format!("record:{key}.{policy}"),
                            kind,
                            Subject::of(What::Law { policy: *policy }, concern.clone()),
                            strength * repeat(kind),
                        );
                        o.args = vec![
                            ("record".into(), key.into()),
                            (
                                "worry_key".into(),
                                concern
                                    .as_deref()
                                    .map(|c| concern_key(content, c))
                                    .unwrap_or_default(),
                            ),
                        ];
                        o.args.extend(
                            crate::policy::law_args(content, v.r.policy(), *policy)
                                .unwrap_or_default(),
                        );
                        o.notes.push(note(
                            "exchange-note-record-early",
                            &[("record", key.into())],
                        ));
                        push(o, false);
                    }
                    // The rest of the record speaks too (§17): a vote cast
                    // the way the room leans, a promise kept, a crisis met
                    // with a law of the player's.
                    let laws: Vec<u32> = attacks::laws(v, p, None)
                        .iter()
                        .map(|x| x.0)
                        .chain(work.iter().map(|x| x.0))
                        .collect();
                    for (policy, vote) in attacks::declared(v, pl.politician) {
                        if laws.contains(&policy) {
                            continue;
                        }
                        let Some((_, with)) = attacks::against_lean(v, groups, policy, -vote)
                        else {
                            continue;
                        };
                        if with < p.size.lean_line {
                            continue;
                        }
                        let Some(inst) = v.r.policy().instances.get(policy as usize) else {
                            continue;
                        };
                        let concern = attacks::worry_of(v, p, inst, topic.as_deref());
                        let mut o = blank(
                            format!("record:vote.{policy}"),
                            kind,
                            Subject::of(What::Bill { policy }, concern.clone()),
                            with * p.public_share * repeat(kind),
                        );
                        doubt(&mut o, with);
                        o.args = vec![
                            (
                                "record".into(),
                                if vote > 0 { "vote_for" } else { "vote_against" }.into(),
                            ),
                            (
                                "worry_key".into(),
                                concern
                                    .as_deref()
                                    .map(|c| concern_key(content, c))
                                    .unwrap_or_default(),
                            ),
                        ];
                        o.args.extend(
                            crate::policy::law_args(content, v.r.policy(), policy)
                                .unwrap_or_default(),
                        );
                        push(o, false);
                    }
                    for a in v.r.asks().asks.iter().filter(|a| a.promise || a.public) {
                        let crate::asks::AskStatus::Kept { on } = a.status else {
                            continue;
                        };
                        let days = f64::from(on.days_until(today.max(on)));
                        let recency = mandate_core::math::pow(
                            0.5,
                            days / f64::from(p.size.recency_days.max(1)),
                        );
                        let concern = content
                            .promise(&a.template)
                            .and_then(|t| t.answers.about().cloned());
                        let name_key = content
                            .promise(&a.template)
                            .map(|t| t.name_key.clone())
                            .or_else(|| content.ask(&a.template).map(|t| t.name_key.clone()))
                            .unwrap_or_default();
                        let mut o = blank(
                            format!("record:kept.{}", a.id.0),
                            kind,
                            Subject::of(What::Promise { ask: a.id.0 }, concern.clone()),
                            p.size.kept * recency * repeat(kind),
                        );
                        o.args = vec![
                            ("record".into(), "kept".into()),
                            ("promise_key".into(), name_key),
                            // The ask, whose own arguments its name takes
                            // ("A meeting in { $asker_hood }").
                            ("ask".into(), a.id.0.to_string()),
                            (
                                "worry_key".into(),
                                concern
                                    .as_deref()
                                    .map(|c| concern_key(content, c))
                                    .unwrap_or_default(),
                            ),
                        ];
                        push(o, false);
                    }
                    for c in attacks::crises(v, p).into_iter().filter(|c| c.answered) {
                        let mut o = blank(
                            format!("record:crisis.{}", c.arc),
                            kind,
                            Subject::of(What::Crisis { arc: c.arc }, c.concern.clone()),
                            p.size.crisis * c.recency * repeat(kind),
                        );
                        o.args = vec![
                            ("record".into(), "crisis".into()),
                            ("crisis_key".into(), c.title_key.clone()),
                            (
                                "worry_key".into(),
                                c.concern
                                    .as_deref()
                                    .map(|x| concern_key(content, x))
                                    .unwrap_or_default(),
                            ),
                        ];
                        push(o, false);
                    }
                }
                MoveKind::Heard => {
                    for (gi, g) in groups.iter().enumerate() {
                        if !matches!(g.group, Group::Area { .. }) {
                            continue;
                        }
                        // Second-hand knowledge gives the line with its
                        // risk shown, not no line.
                        let level = audience::worries_known(v, &g.group);
                        if level == Level::Unknown {
                            continue;
                        }
                        // What the group said about the prompt's worry, where
                        // it feels it (§17: the line keeps to the round's
                        // topic); else its own strongest.
                        let on_topic = topic.as_deref().and_then(|t| {
                            let i = content.concerns.iter().position(|c| c.id == t)?;
                            audience::worries(v, &g.group, mandate_content::condition::Worry::Felt)
                                .into_iter()
                                .find(|(ci, w)| *ci == i && *w > 0.0)
                                .map(|(_, w)| (t.to_string(), w))
                        });
                        let Some((concern, felt)) =
                            on_topic.or_else(|| audience::top_worry(v, &g.group))
                        else {
                            continue;
                        };
                        let visits = audience::hoods_of(v.r.world, &g.group)
                            .into_iter()
                            .map(|h| {
                                pl.ground
                                    .visits_now(NeighborhoodId(h as u32), today, p.visits_keep)
                            })
                            .fold(0.0, f64::pmax);
                        let presence =
                            (visits / p.visits_full.pmax(1e-6)).clamp(p.heard_floor, 1.0);
                        let key = g.group.key();
                        // Better the better the player knows it (§17.3).
                        let depth = match level {
                            Level::Unknown | Level::Heard => p.lines.heard_depth.heard,
                            Level::Known => p.lines.heard_depth.known,
                            Level::Detailed => p.lines.heard_depth.detailed,
                        };
                        let mut o = blank(
                            format!("heard:{key}"),
                            kind,
                            Subject::of(What::Group { key }, Some(concern.clone())),
                            felt * presence * depth * repeat(kind),
                        );
                        o.target = Some(gi);
                        o.line.reach = (0..n)
                            .map(|i| if i == gi { 1.0 } else { p.spill })
                            .collect();
                        if level < Level::Known {
                            o.line.p = hold(p, level);
                            o.notes.push(note("exchange-risk-secondhand", &[]));
                        }
                        if def.temper.is_some() {
                            o.deeds.push(Deed::Cool {
                                by: p.temper.cool_heard,
                            });
                        }
                        o.args = vec![
                            (
                                "group".into(),
                                audience::name(v, &g.group).unwrap_or_default(),
                            ),
                            ("worry_key".into(), concern_key(content, &concern)),
                        ];
                        // One class of a place says whom it heard: two
                        // classes of one neighborhood never read alike.
                        if let Group::Area { class: Some(c), .. } = g.group {
                            o.args.push(("part".into(), "class".into()));
                            o.args
                                .push(("class_key".into(), format!("exchange-class-{c}")));
                        }
                        push(o, false);
                    }
                }
                MoveKind::Stance => {
                    // Where the player stands (§17.3): their own values on
                    // the worry. Only a worry they lean toward; the record
                    // checks it.
                    let Some(concern) = theme.clone() else {
                        continue;
                    };
                    let align = alignment(content, &concern, &mine);
                    if align <= 0.0 {
                        continue;
                    }
                    let full = p.lines.stance_full.pmax(1e-6);
                    let mut o = blank(
                        format!("stance:{concern}"),
                        kind,
                        Subject::of(What::Worry, Some(concern.clone())),
                        p.lines.stance_base * (align / full).pmin(1.0) * repeat(kind),
                    );
                    // Believed as far as the player's name for integrity
                    // goes, less for each time their record says otherwise.
                    let doubt = p.lines.stance_doubt.clamp(0.0, 1.0);
                    let n = contrary(v, p, &concern);
                    o.line.p = mandate_core::math::pow(1.0 - doubt, f64::from(n))
                        * (1.0 - doubt * (1.0 - integrity));
                    if n > 0 {
                        o.notes
                            .push(note("exchange-risk-stance", &[("n", n.to_string())]));
                    } else if o.line.p < 1.0 {
                        o.notes.push(note("exchange-risk-word", &[]));
                    }
                    o.args = vec![("worry_key".into(), concern_key(content, &concern))];
                    push(o, false);
                }
                MoveKind::Figures => {
                    // The town's own figures (§17.3): where the worry is
                    // measured worst. A room of one place's classes or
                    // communities hears its own figure; a room of places,
                    // the worst of them named.
                    let Some(concern) = theme.clone() else {
                        continue;
                    };
                    let whole: Vec<usize> = (0..n)
                        .filter(|gi| {
                            matches!(
                                groups[*gi].group,
                                Group::Area {
                                    class: None,
                                    community: None,
                                    ..
                                }
                            )
                        })
                        .collect();
                    let mut places: Vec<(Option<usize>, Vec<usize>)> = whole
                        .iter()
                        .map(|gi| (Some(*gi), audience::hoods_of(v.r.world, &groups[*gi].group)))
                        .collect();
                    if places.is_empty() && !hoods.is_empty() {
                        places.push((None, hoods.clone()));
                    }
                    for (gi, hs) in places {
                        let Some((measured, felt)) = level_in(v, &hs, &concern) else {
                            continue;
                        };
                        if measured <= 0.01 {
                            continue;
                        }
                        let id = match gi {
                            Some(gi) => format!("figures:{}", groups[gi].group.key()),
                            None => "figures:room".into(),
                        };
                        let mut o = blank(
                            id,
                            kind,
                            Subject::of(What::Worry, Some(concern.clone())),
                            p.lines.figures_base * measured.clamp(0.0, 1.0) * repeat(kind),
                        );
                        // The figures stand as far as people feel them.
                        let x = (felt / measured).clamp(p.lines.figures_floor, 1.0);
                        if x < 1.0 {
                            o.line.p = x;
                            o.notes.push(note("exchange-risk-figures", &[]));
                        }
                        o.args = vec![("worry_key".into(), concern_key(content, &concern))];
                        match gi {
                            Some(gi) => {
                                o.target = Some(gi);
                                o.line.reach = (0..n)
                                    .map(|i| if i == gi { 1.0 } else { p.spill })
                                    .collect();
                                o.args.push(("where".into(), "hood".into()));
                                o.args.push((
                                    "group".into(),
                                    audience::name(v, &groups[gi].group).unwrap_or_default(),
                                ));
                            }
                            None => o.args.push(("where".into(), "room".into())),
                        }
                        push(o, false);
                    }
                }
                MoveKind::Turn => {
                    // A public fault still has to be looked up: someone the
                    // player has only heard of gives the line with a risk.
                    let Some(other) = opp.id.filter(|_| other_known > Level::Unknown) else {
                        continue;
                    };
                    let public_p = if other_known >= Level::Known {
                        1.0
                    } else {
                        hold(p, other_known)
                    };
                    let their = v.pol.characters.get(other).and_then(|c| c.politician);
                    let name = crate::characters::profile(v.pol, v.r.world, other)
                        .map(|x| x.full_name())
                        .unwrap_or_default();
                    let mut faults: Vec<(String, Subject, f64, f64, Option<u32>)> = Vec::new();
                    if let Some(their) = their {
                        for (policy, vote) in attacks::declared(v, their) {
                            let Some((_, against)) = attacks::against_lean(v, groups, policy, vote)
                            else {
                                continue;
                            };
                            if against < p.size.lean_line {
                                continue;
                            }
                            let concern =
                                v.r.policy()
                                    .instances
                                    .get(policy as usize)
                                    .and_then(|i| attacks::worry_of(v, p, i, topic.as_deref()));
                            faults.push((
                                format!("turn:vote.{policy}"),
                                Subject::of(What::Bill { policy }, concern),
                                against * p.public_share,
                                public_p,
                                None,
                            ));
                        }
                        let record = v.pol.get(their).map_or(1.0, |x| f64::from(x.record));
                        if record < p.size.thin_line {
                            faults.push((
                                "turn:record".into(),
                                Subject::of(What::Record, None),
                                (1.0 - record) * p.public_share,
                                public_p,
                                None,
                            ));
                        }
                        for s in v.r.media().running_about(their) {
                            faults.push((
                                format!("turn:story.{}", s.id),
                                Subject::of(What::Scandal { id: s.id }, None),
                                f64::from(s.heat) * p.public_share,
                                public_p,
                                None,
                            ));
                        }
                        // A secret may be aired in public, never across a
                        // private table (DEC-112, the owner's answer 2).
                        if def.table.is_none() {
                            let media = v.r.media();
                            for h in v.r.narrative().hidden.iter().filter(|h| {
                                h.subject == Some(their) && !media.discovered.contains(&h.id)
                            }) {
                                let level = secret_known(v, h.id);
                                if level == Level::Unknown {
                                    continue;
                                }
                                let size = match h.severity {
                                    mandate_content::Gravity::Ethics => p.size.gravity_ethics,
                                    mandate_content::Gravity::Misconduct => {
                                        p.size.gravity_misconduct
                                    }
                                    mandate_content::Gravity::Crime => p.size.gravity_crime,
                                };
                                faults.push((
                                    format!("turn:secret.{}", h.id),
                                    Subject::of(What::Hidden { id: h.id }, None),
                                    size,
                                    hold(p, level),
                                    Some(h.id),
                                ));
                            }
                        }
                    }
                    for (id, subject, strength, chance, hidden) in faults {
                        // What the fault is, for its label (two faults never
                        // read alike): their vote on a bill, a story, what
                        // the player holds, their thin record.
                        let fault = match &subject.what {
                            What::Bill { .. } => "vote",
                            What::Scandal { .. } => "story",
                            What::Hidden { .. } => "secret",
                            _ => "record",
                        };
                        let law = match &subject.what {
                            What::Bill { policy } => {
                                crate::policy::law_args(content, v.r.policy(), *policy)
                                    .unwrap_or_default()
                            }
                            _ => Vec::new(),
                        };
                        let mut o = blank(id, kind, subject, strength * repeat(kind));
                        o.line.p = chance;
                        o.deeds.push(Deed::Pressed { person: other });
                        o.notes
                            .push(note("exchange-cost-remembers", &[("other", name.clone())]));
                        if let Some(h) = hidden {
                            o.deeds.push(Deed::Surface { hidden: h });
                            o.notes.push(note("exchange-cost-aired", &[]));
                        } else if chance < 1.0 {
                            o.notes.push(note("exchange-risk-secondhand", &[]));
                        }
                        o.args = vec![
                            ("other".into(), name.clone()),
                            ("fault".into(), fault.into()),
                            (
                                "worry_key".into(),
                                o.subject
                                    .concern
                                    .as_deref()
                                    .map(|c| concern_key(content, c))
                                    .unwrap_or_default(),
                            ),
                        ];
                        o.args.extend(law);
                        push(o, false);
                    }
                }
                MoveKind::Promise => {
                    let made = match audience::my_race(v) {
                        Some((race, _)) if v.r.asks().promises_race == Some(race) => {
                            v.r.asks().promises_this_campaign
                        }
                        _ => 0,
                    };
                    let rules = &content.ask_params.promises;
                    // The player's word: less for each public promise broken.
                    let word = mandate_core::math::pow(
                        rules.broken_discount,
                        f64::from(v.r.asks().broken_public_promises()),
                    );
                    for m in &menu {
                        // The worry it answers, or the one it speaks to.
                        let concern = m.concern.clone().or_else(|| {
                            content
                                .promise(&m.template)
                                .and_then(|t| t.answers.about().cloned())
                        });
                        let id = match &m.answer {
                            Some(a) => format!("promise:{}/{a}", m.template),
                            None => format!("promise:{}", m.template),
                        };
                        let mut o = blank(
                            id,
                            kind,
                            Subject::of(
                                What::Pledge {
                                    template: m.template.clone(),
                                    answer: m.answer.clone(),
                                },
                                concern.clone(),
                            ),
                            word * repeat(kind),
                        );
                        o.deeds.push(Deed::Promise {
                            template: m.template.clone(),
                            answer: m.answer.clone(),
                        });
                        o.notes.push(note(
                            "exchange-cost-promise",
                            &[
                                ("n", (made + 1).to_string()),
                                ("of", rules.max_per_campaign.to_string()),
                            ],
                        ));
                        // The same promise by two answers reads as two lines.
                        if let Some(t) = m.answer.as_deref().and_then(|a| content.policies.get(a)) {
                            o.args.push(("answer_key".into(), t.name_key.clone()));
                            o.args.push(("answered".into(), "yes".into()));
                        }
                        o.args.extend([
                            (
                                "promise_key".into(),
                                content
                                    .promise(&m.template)
                                    .map(|t| t.name_key.clone())
                                    .unwrap_or_default(),
                            ),
                            (
                                "worry_key".into(),
                                concern
                                    .as_deref()
                                    .map(|c| concern_key(content, c))
                                    .unwrap_or_default(),
                            ),
                        ]);
                        push(o, false);
                    }
                }
                MoveKind::Act => {
                    // A power that lets the player draft, and a template
                    // that answers: the arc's, and the live crisis's.
                    let home = pl.home();
                    let at = Jurisdiction::town(home);
                    let mut templates: Vec<String> = arc.answers.clone();
                    // A scene with no matter of its own (a verb's, §17; the
                    // rival's debate): a law that answers the round's worry.
                    if arc.answers.is_empty()
                        && let Some(topic) = topic.as_deref()
                    {
                        for (id, t) in &content.policies {
                            if !templates.contains(id)
                                && attacks::worry_of_template(content, p, t, Some(topic)).as_deref()
                                    == Some(topic)
                            {
                                templates.push(id.clone());
                            }
                        }
                    }
                    if let Some(k) = crate::asks::offers::live_crisis(v.r) {
                        for t in crate::asks::resolve::crisis_answers(content, &k) {
                            if !templates.contains(&t) {
                                templates.push(t);
                            }
                        }
                    }
                    for id in templates {
                        let Some(t) = content.policies.get(&id) else {
                            continue;
                        };
                        if t.retired
                            || t.tier != mandate_content::TierKey::Local
                            || !crate::actions::player_holds_power_at(st, content, t.requires, at)
                            || !crate::policy::unlocked(st, content, t, home.0)
                        {
                            continue;
                        }
                        // Not one already on the player's desk, nor one that
                        // is law here or before a vote, whoever wrote it
                        // (playtest 2026-12-27: the player offered to bring
                        // in a law the town already had).
                        if v.r.policy().instances.iter().any(|i| {
                            i.template == id
                                && match i.status {
                                    crate::policy::PolicyStatus::Ended => false,
                                    crate::policy::PolicyStatus::Draft => {
                                        i.sponsor == Some(pl.politician)
                                    }
                                    _ => i.sponsor == Some(pl.politician) || i.at() == at,
                                }
                        }) {
                            continue;
                        }
                        let concern = attacks::worry_of_template(content, p, t, topic.as_deref());
                        let votes = backing(v, at, t.requires) >= 0.5;
                        let strength = p.act_base + if votes { p.act_votes } else { 0.0 };
                        let mut o = blank(
                            format!("act:{id}"),
                            kind,
                            Subject::of(
                                What::Template {
                                    template: id.clone(),
                                },
                                concern.clone(),
                            ),
                            strength * repeat(kind),
                        );
                        o.deeds.push(Deed::Draft {
                            template: id.clone(),
                        });
                        o.notes.push(note("exchange-cost-draft", &[]));
                        if votes {
                            o.notes.push(note("exchange-note-votes", &[]));
                        }
                        o.args = vec![
                            ("law_key".into(), t.name_key.clone()),
                            (
                                "worry_key".into(),
                                concern
                                    .as_deref()
                                    .map(|c| concern_key(content, c))
                                    .unwrap_or_default(),
                            ),
                        ];
                        // "You have had N years" bites only where the
                        // player has no law on the subject.
                        let has_law = concern.as_deref().is_some_and(|c| {
                            attacks::laws(v, p, Some(c))
                                .iter()
                                .any(|(_, lc, _)| lc == c)
                        });
                        push(o, has_law);
                    }
                }
                MoveKind::Own => {
                    if !(prompt.attack.source.fault() && prompt.stood) {
                        continue;
                    }
                    let mut o = blank("own".into(), kind, Subject::default(), 0.0);
                    o.deeds.push(Deed::Retire);
                    o.deeds.push(Deed::Standing {
                        delta: p.world.own_standing,
                    });
                    o.notes.push(note("exchange-cost-retires", &[]));
                    o.notes.push(note(
                        "exchange-cost-standing",
                        &[(
                            "n",
                            format!("{}", p.world.own_standing.abs().round() as i64),
                        )],
                    ));
                    if def.temper.is_some() {
                        o.deeds.push(Deed::Cool {
                            by: p.temper.cool_own,
                        });
                        o.notes.push(note("exchange-note-cools", &[]));
                    }
                    push(o, false);
                }
                MoveKind::Deny => {
                    if !(prompt.attack.source.deniable() && prompt.stood) {
                        continue;
                    }
                    // It unravels with a chance equal to the evidence
                    // that exists.
                    let hidden = match prompt.attack.subject.what {
                        What::Hidden { id } => Some(id),
                        What::Scandal { id } => v.r.media().scandal(id).map(|s| s.hidden),
                        _ => None,
                    };
                    let evidence = hidden
                        .and_then(|h| v.r.narrative().hidden.iter().find(|x| x.id == h))
                        .map_or(0.5, |h| f64::from(h.evidence));
                    if evidence >= 1.0 {
                        continue;
                    }
                    let mut o = blank("deny".into(), kind, Subject::default(), 0.0);
                    o.line.p = (1.0 - evidence).clamp(0.0, 1.0);
                    o.notes.push(note("exchange-cost-denial", &[]));
                    push(o, false);
                }
                MoveKind::Offer if def.table.is_some() => {
                    // Across a table: a term, worth what it is to the other
                    // side, that takes effect only if a deal is struck.
                    let Some(t) = &def.table else {
                        continue;
                    };
                    let wanted = super::table::wanted(v, run, def);
                    let people = run.narrative_cast();
                    let about = wanted.first().map(|w| w.subject(v, p)).unwrap_or_default();
                    for off in &t.offers {
                        if xs.table.contains(&off.id)
                            || !crate::arcs::step::holds(v, run, &people, &off.when)
                        {
                            continue;
                        }
                        let mut args: Vec<(String, String)> = vec![
                            ("on_table".into(), "yes".into()),
                            ("offer_key".into(), format!("{}-offer-{}", def.text, off.id)),
                        ];
                        let mut notes = vec![note("exchange-cost-table", &[])];
                        let subject = match off.kind {
                            TableOfferKind::Vote => {
                                let Some((policy, w)) = wanted.iter().find_map(|w| match w {
                                    super::table::Wanted::Vote { policy, .. } => Some((*policy, w)),
                                    super::table::Wanted::Relief { .. } => None,
                                }) else {
                                    continue;
                                };
                                if !v.can_vote(policy) {
                                    continue;
                                }
                                args.extend(
                                    crate::policy::law_args(content, v.r.policy(), policy)
                                        .unwrap_or_default(),
                                );
                                if let Some(b) = super::table::bind(v, policy) {
                                    notes.push(note("exchange-cost-vote", &[("bind", b.into())]));
                                }
                                w.subject(v, p)
                            }
                            TableOfferKind::Term => about.clone(),
                        };
                        let mut o = blank(format!("offer:{}", off.id), kind, subject, off.worth);
                        o.deeds.push(Deed::Table { id: off.id.clone() });
                        o.notes = notes;
                        o.args = args;
                        push(o, false);
                    }
                }
                MoveKind::Offer => {
                    // Without a table: time. Stay for every question.
                    if pl.slots_left() == 0 {
                        continue;
                    }
                    let mut o = blank(
                        "offer:time".into(),
                        kind,
                        Subject::of(What::Time, None),
                        p.stay_strength * repeat(kind),
                    );
                    o.deeds.push(Deed::Slot);
                    o.notes.push(note("exchange-cost-slot", &[]));
                    if def.temper.is_some() {
                        o.deeds.push(Deed::Cool {
                            by: p.temper.cool_stay,
                        });
                        o.notes.push(note("exchange-note-cools", &[]));
                    }
                    push(o, false);
                }
                MoveKind::Second => {
                    let agreed = def
                        .prep
                        .iter()
                        .any(|x| x.adds == Some(kind) && run.has_mark(&x.mark));
                    let backer = def.sides.second.as_deref().and_then(|r| run.person(r));
                    let (true, Some(b)) = (agreed, backer) else {
                        continue;
                    };
                    let name = crate::characters::profile(v.pol, v.r.world, b)
                        .map(|x| x.full_name())
                        .unwrap_or_default();
                    let mut o = blank(
                        "second".into(),
                        kind,
                        Subject::of(What::Backer, None),
                        p.second_base * repeat(kind),
                    );
                    // Its fit is the backer's tie to each group, not a worry.
                    o.line.fit = audience::ties(v, p, groups, b);
                    o.prep = true;
                    o.notes
                        .push(note("exchange-cost-second", &[("second", name.clone())]));
                    o.args = vec![("second".into(), name)];
                    push(o, false);
                }
                MoveKind::Proof => {
                    for x in def
                        .prep
                        .iter()
                        .filter(|x| x.adds == Some(kind) && run.has_mark(&x.mark))
                    {
                        let e = f64::from(x.evidence.unwrap_or(1.0)).clamp(0.0, 1.0);
                        let mut o = blank(
                            format!("proof:{}", x.mark),
                            kind,
                            Subject::of(
                                What::Found {
                                    mark: x.mark.clone(),
                                },
                                None,
                            ),
                            e * repeat(kind),
                        );
                        o.line.p = e;
                        o.prep = true;
                        o.notes.push(note("exchange-cost-public", &[]));
                        push(o, false);
                    }
                }
                MoveKind::Pivot => {
                    // A deflection (§17.3): back to another worry the room
                    // feels, the one of its three strongest the player's
                    // own values lean toward most. Covers a little; a sharp
                    // questioner may call it a dodge.
                    let pick = worries
                        .iter()
                        .take(3)
                        .filter(|c| Some(*c) != topic.as_ref())
                        .filter(|c| !xs.used.contains(&format!("pivot:{c}")))
                        .map(|c| (c, alignment(content, c, &mine)))
                        .fold(None::<(&String, f64)>, |best, (c, a)| match best {
                            Some((_, b)) if b >= a => best,
                            _ => Some((c, a)),
                        });
                    let Some((concern, _)) = pick else {
                        continue;
                    };
                    let mut o = blank(
                        format!("pivot:{concern}"),
                        kind,
                        Subject::of(What::Worry, Some(concern.clone())),
                        p.lines.pivot_base * repeat(kind),
                    );
                    if let Some(other) = opp.id {
                        o.line.p = (1.0 - p.lines.pivot_caught * opp.skill).clamp(0.0, 1.0);
                        let name = crate::characters::profile(v.pol, v.r.world, other)
                            .map(|x| x.full_name())
                            .unwrap_or_default();
                        o.notes
                            .push(note("exchange-risk-dodge", &[("other", name)]));
                    }
                    o.args = vec![("worry_key".into(), concern_key(content, concern))];
                    push(o, false);
                }
                MoveKind::Pass => {
                    push(blank("pass".into(), kind, Subject::default(), 0.0), false);
                }
            }
        }
        out.stable_sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.id.cmp(&b.id)));
        out
    })
}

/// The lines shown (§3.3, step 3): the safe move; what preparation added;
/// the best that answers; the best that changes the subject; the best
/// that carries a chance; then the best of the rest. Ranked by the
/// engine's true numbers; shown in the table's order.
pub fn shown(p: &ExchangeParams, r: &RoundIn, weights: &[f64], opts: &[Opt]) -> Vec<usize> {
    let scores: Vec<f64> = opts
        .iter()
        .map(|o| {
            let (kr, kl) = landing::known(r, &o.line);
            landing::score(&landing::land(p, &kr, &kl), weights)
        })
        .collect();
    // Best first; ties to the kind earlier in the table, then the lower id
    // (the order `opts` is already in).
    let mut order: Vec<usize> = (0..opts.len()).collect();
    order.stable_sort_by(|a, b| scores[*b].pcmp(&scores[*a]).then(a.cmp(b)));
    let max = usize::from(p.list_max);
    let mut picked: Vec<usize> = Vec::new();
    // No two lines read alike (§17.3): one place (or one class of a place)
    // named once, one `figures`, and where the scene caps them, `heard_max`
    // doorsteps.
    let group_of = |i: usize| {
        let a = |k: &str| {
            opts[i]
                .args
                .iter()
                .find(|(x, _)| x == k)
                .map(|(_, v)| v.as_str())
        };
        a("group")
            .filter(|v| !v.is_empty())
            .map(|g| (g, a("class_key")))
    };
    let fits = |i: usize, picked: &[usize]| {
        let o = &opts[i];
        let count = |k: MoveKind| picked.iter().filter(|j| opts[**j].kind == k).count();
        let named_again =
            group_of(i).is_some_and(|g| picked.iter().any(|j| group_of(*j) == Some(g)));
        let capped = match o.kind {
            MoveKind::Heard => {
                p.lines.heard_max > 0 && count(o.kind) >= usize::from(p.lines.heard_max)
            }
            MoveKind::Figures => count(o.kind) >= 1,
            _ => false,
        };
        !named_again && !capped
    };
    let take = |i: Option<usize>, picked: &mut Vec<usize>| {
        if let Some(i) = i
            && !picked.contains(&i)
            && picked.len() < max
            && fits(i, picked)
        {
            picked.push(i);
        }
    };
    // A line on another worry than the prompt's is never shown (§17).
    order.retain(|i| !opts[*i].off_topic);
    take(
        opts.iter().position(|o| o.kind == MoveKind::Pass),
        &mut picked,
    );
    let preps: Vec<usize> = order
        .iter()
        .copied()
        .filter(|i| opts[*i].prep)
        .take(usize::from(p.prep_pins))
        .collect();
    for i in preps {
        take(Some(i), &mut picked);
    }
    let first = |f: &dyn Fn(&Opt) -> bool, picked: &Vec<usize>| {
        order
            .iter()
            .copied()
            .find(|i| !picked.contains(i) && f(&opts[*i]) && fits(*i, picked))
    };
    // The record speaks where the round touches it (playtest 2026-12-15:
    // five laws passed and never one offered): the best line from the
    // player's record that answers the prompt is always offered.
    let i = first(&|o| o.kind == MoveKind::Record && o.line.answers, &picked);
    take(i, &mut picked);
    let i = first(&|o| o.line.answers && o.kind != MoveKind::Pass, &picked);
    take(i, &mut picked);
    let i = first(&|o| !o.line.answers, &picked);
    take(i, &mut picked);
    let i = first(&|o| o.line.p < 1.0, &picked);
    take(i, &mut picked);
    // Where the scene asks for variety (§17.3), a kind not shown yet comes
    // before a second line of one that is.
    if p.lines.vary > 0 {
        while picked.len() < max {
            let kinds: Vec<MoveKind> = picked.iter().map(|j| opts[*j].kind).collect();
            let Some(i) = first(&|o| !kinds.contains(&o.kind), &picked) else {
                break;
            };
            take(Some(i), &mut picked);
        }
    }
    while picked.len() < max {
        let Some(i) = first(&|_| true, &picked) else {
            break;
        };
        take(Some(i), &mut picked);
    }
    picked.stable_sort();
    picked
}

/// Whether the player has given every promise this campaign allows.
fn promises_spent(v: &View<'_>) -> bool {
    audience::my_race(v).is_some_and(|(race, _)| {
        v.r.asks().promises_race == Some(race)
            && v.r.asks().promises_this_campaign >= v.content().ask_params.promises.max_per_campaign
    })
}

/// The locked line (§3.3, step 4; §9): one kind the scene allows that the
/// state gives no line for, with a route to it. At most one a round, a
/// different one each round, and never a list of what was missed.
pub fn locked(
    st: &State,
    content: &ContentBundle,
    run: &ArcRun,
    def: &ArcExchangeDef,
    xs: &ArcExchangeState,
    opts: &[Opt],
) -> Option<Locked> {
    crate::condition::on_state(st, content, |v| {
        let has = |k: MoveKind| opts.iter().any(|o| o.kind == k && !o.off_topic);
        let topic = xs
            .prompt
            .as_ref()
            .and_then(|x| x.attack.subject.concern.as_deref());
        let other = def.sides.other.as_str();
        let other_id = run.person(other);
        let other_name = other_id
            .and_then(|o| crate::characters::profile(v.pol, v.r.world, o))
            .map(|x| x.full_name())
            .unwrap_or_default();
        let mut routes: Vec<Locked> = Vec::new();
        for kind in &def.moves {
            if has(*kind)
                || xs
                    .used
                    .iter()
                    .any(|u| u.split(':').next() == Some(kind.key()))
            {
                continue;
            }
            let (reason, args): (&str, Vec<(String, String)>) = match kind {
                // On the round's worry, the route names it.
                MoveKind::Record => match topic {
                    Some(c) => (
                        "record-worry",
                        vec![("worry_key".into(), concern_key(content, c))],
                    ),
                    None => ("record", Vec::new()),
                },
                MoveKind::Heard => {
                    // The heaviest group the player has not heard from.
                    let g = xs
                        .groups
                        .iter()
                        .filter(|g| matches!(g.group, Group::Area { .. }))
                        .filter(|g| audience::worries_known(v, &g.group) == Level::Unknown)
                        .max_by(|a, b| a.weight.pcmp(&b.weight));
                    match g.and_then(|g| audience::name(v, &g.group)) {
                        Some(name) => ("heard", vec![("group".into(), name)]),
                        None => continue,
                    }
                }
                MoveKind::Turn => {
                    let known = other_id.map_or(Level::Unknown, |o| audience::person_known(v, o));
                    let reason = if known == Level::Unknown {
                        "turn-unknown"
                    } else {
                        "turn-nothing"
                    };
                    (reason, vec![("other".into(), other_name.clone())])
                }
                // Only when their promises are used up: asked about a worry
                // no promise answers, there is nothing to unlock.
                MoveKind::Promise if promises_spent(v) => ("promise", Vec::new()),
                MoveKind::Promise => continue,
                MoveKind::Act => ("act", Vec::new()),
                MoveKind::Second => ("second", Vec::new()),
                MoveKind::Proof => ("proof", Vec::new()),
                MoveKind::Own
                | MoveKind::Deny
                | MoveKind::Offer
                | MoveKind::Pass
                | MoveKind::Stance
                | MoveKind::Figures
                | MoveKind::Pivot => continue,
            };
            routes.push(Locked {
                kind: *kind,
                key: format!("exchange-locked-{reason}"),
                args,
            });
        }
        if routes.is_empty() {
            return None;
        }
        let i = usize::from(xs.round.saturating_sub(1)) % routes.len();
        Some(routes.swap_remove(i))
    })
}
