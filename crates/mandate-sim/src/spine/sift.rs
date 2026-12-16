//! Story sifting (W3.4, `docs/design/CAUSAL_SPINE.md` §8): the patterns of
//! `mandate_content::sift`, as content writes them, walked along the causal
//! graph.
//!
//! - **Steps as data.** A step's test is a list of conditions read with the
//!   event as its focus (`event`, `event_by`); `within` and `via` are the
//!   walk's ([`graph::within`]).
//! - **Bindings.** A step binds roles from the event's facets (a person, a
//!   town, a bill); a role bound again must bind the same thing. `player`
//!   is bound from the start.
//! - **Beside the chain.** An event after a step, within a window (days,
//!   or terms of the constitution), sharing a role: the first such event in
//!   the log. No link is invented.
//! - **Consumers** ask for the matches whose last event is after a cursor
//!   ([`Sifter::since`]). A match is facts and keys: its events, its
//!   bindings ([`facts`]) and the pattern's Fluent keys.
//!
//! Pure and deterministic (DEC-041): a match is a function of the log, the
//! content and who people are; events are walked in id order, patterns in
//! content order, nothing is drawn. Sifting stores nothing: a consumer
//! keeps its own cursor (the press's is `media.last_event`). A match over
//! events the log no longer keeps is not found.

use super::graph::{self, Forward};
use super::{Cause, Link, kind_key};
use crate::characters::CharacterId;
use crate::events::{DomainEvent, EventId, EventKind, EventLog};
use crate::politics::{PoliticianId, PoliticsState};
use crate::world::{Jurisdiction, MunicipalityId, World};
use mandate_content::condition::{Condition, EventAgent};
use mandate_content::sift::{EventFacet, PLAYER_ROLE, SiftLink, SiftPatternDef};
use mandate_content::{ConstitutionDef, ContentBundle};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The most matches one question returns (a backstop).
pub const MAX_MATCHES: usize = 64;

/// What a role is bound to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    Person { id: CharacterId },
    Town { at: Jurisdiction },
    Bill { id: u32 },
}
mandate_core::internally_tagged!(Bound, "type");

/// One way a pattern matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiftMatch {
    /// The pattern's index in `content.sift_patterns`.
    pub pattern: usize,
    /// One event per step, then one per event beside the chain, in the
    /// pattern's order.
    pub events: Vec<EventId>,
    /// How many of `events` are the chain's.
    pub chain: usize,
    /// The roles bound, in the order they were bound (`player` first).
    pub bound: Vec<(String, Bound)>,
}

impl SiftMatch {
    /// Its latest event: when the story was complete.
    pub fn last(&self) -> EventId {
        self.events.iter().copied().max().unwrap_or(EventId(0))
    }

    /// The chain's last event: what "Why?" walks back from.
    pub fn chain_end(&self) -> EventId {
        self.events[self.chain.saturating_sub(1)]
    }

    pub fn get(&self, role: &str) -> Option<Bound> {
        self.bound.iter().find(|(r, _)| r == role).map(|(_, b)| *b)
    }

    /// The roles bound to this person.
    pub fn roles_of(&self, who: CharacterId) -> impl Iterator<Item = &str> {
        self.bound
            .iter()
            .filter(move |(_, b)| *b == Bound::Person { id: who })
            .map(|(r, _)| r.as_str())
    }
}

/// What sifting reads besides the log: who people are (a politician's
/// person), where things are, the constitution's terms, the player.
#[derive(Clone, Copy)]
pub struct Lens<'a> {
    pub pol: &'a PoliticsState,
    pub world: &'a World,
    pub constitution: Option<&'a ConstitutionDef>,
    /// The player's person (`player` is bound to it).
    pub player: Option<CharacterId>,
}

impl<'a> Lens<'a> {
    pub fn new(
        pol: &'a PoliticsState,
        world: &'a World,
        content: &'a ContentBundle,
        constitution: &str,
        player: Option<PoliticianId>,
    ) -> Self {
        Lens {
            pol,
            world,
            constitution: content.constitutions.get(constitution),
            player: player.and_then(|p| pol.get(p)).map(|p| p.character),
        }
    }

    /// On the whole state.
    pub fn of_state(st: &'a crate::State, content: &'a ContentBundle) -> Self {
        Lens::new(
            &st.politics,
            &st.world,
            content,
            &st.meta.constitution,
            st.player.as_ref().map(|p| p.politician),
        )
    }

    fn person_of(&self, p: u32) -> Option<CharacterId> {
        self.pol.get(PoliticianId(p)).map(|x| x.character)
    }

    /// A town an event names (`u32::MAX`: none).
    fn town(&self, m: u32) -> Option<Jurisdiction> {
        (m != u32::MAX).then_some(Jurisdiction::town(MunicipalityId(m)))
    }

    /// Days in `n` terms of a post (else the constitution's longest term).
    fn term_days(&self, post: Option<crate::politics::Post>, n: u8) -> u32 {
        let c = self.constitution;
        let years = post
            .and_then(|p| c.and_then(|c| p.def(c)))
            .map(|d| d.term_years())
            .or_else(|| {
                c.and_then(|c| {
                    c.tiers
                        .iter()
                        .flat_map(|t| t.posts())
                        .map(|p| p.term_years())
                        .max()
                })
            })
            .unwrap_or(4);
        u32::from(n) * u32::from(years) * 365
    }
}

/// The spine's link for a pattern's `via`.
pub fn link(l: SiftLink) -> Link {
    match l {
        SiftLink::Caused => Link::Caused,
        SiftLink::Continues => Link::Continues,
        SiftLink::Prompted => Link::Prompted,
        SiftLink::Revealed => Link::Revealed,
        SiftLink::Ended => Link::Ended,
    }
}

/// An event's detail (`mandate_content::sift::EVENT_KINDS`): a race's
/// `won`, `lost` or `npc`, an ask's outcome, a case's stage, a template.
pub fn detail(kind: &EventKind) -> Option<Cow<'_, str>> {
    use EventKind as K;
    let b = |s: &'static str| Some(Cow::Borrowed(s));
    let s = |s: &str| Some(Cow::Owned(s.to_string()));
    match kind {
        K::CalendarEvent { event, .. } => s(event),
        K::PlantClosure {
            industry, sector, ..
        } => s(industry.as_ref().unwrap_or(sector).as_str()),
        K::PlantShortTime { industry, .. }
        | K::PlantThreatened { industry, .. }
        | K::PlantReprieved { industry, .. }
        | K::IndustryShock { industry, .. } => s(industry.as_str()),
        K::PlantReviewed { outcome, .. } => match outcome {
            crate::economy::plants::ReviewOutcome::Notice => b("notice"),
            crate::economy::plants::ReviewOutcome::FullTime => b("full_time"),
        },
        K::PlantOpened { reopened, .. } => b(if *reopened { "reopened" } else { "new" }),
        K::Disaster { hazard, .. } => b(crate::condition::hazard_arg(*hazard)),
        K::PolicyEnacted { overrode_veto, .. } => b(if *overrode_veto {
            "over_veto"
        } else {
            "passed"
        }),
        K::PolicyFailed { vetoed, .. } => b(if *vetoed { "vetoed" } else { "voted_down" }),
        K::RaceDecided {
            player_ran,
            player_won,
            ..
        } => b(match (player_ran, player_won) {
            (true, true) => "won",
            (true, false) => "lost",
            _ => "npc",
        }),
        K::Recount { stage, .. } => s(stage),
        K::NominationRefused { reason, .. } => s(reason),
        K::PrimaryHeld { won, .. } => b(if *won { "won" } else { "lost" }),
        K::DecisionOpened { template, .. }
        | K::DecisionResolved { template, .. }
        | K::DecisionLapsed { template, .. }
        | K::AskOffered { template, .. }
        | K::AskAccepted { template, .. }
        | K::ArcRaised { template, .. }
        | K::ArcStage { template, .. }
        | K::ArcBeat { template, .. }
        | K::ArcEnded { template, .. }
        | K::ArcExchange { template, .. } => s(template),
        K::ChapterBegan { kind, .. } | K::ScandalBroke { kind, .. } => s(kind),
        K::StorylineStage { storyline, .. } => s(storyline),
        K::TrackWarning { track, .. } => s(track),
        K::DirectorIntervention { lever, .. } => s(lever),
        K::CaseDeveloped { stage, .. } => s(stage),
        K::CareerEnded { reason } => s(reason),
        K::BrokerDealt { opening, .. } => s(opening),
        K::PlayerDeed { deed } => {
            use crate::asks::Deed as D;
            b(match deed {
                D::Vote { .. } => "vote",
                D::Statement { .. } => "statement",
                D::TownHall { .. } => "town_hall",
                D::Canvass { .. } => "canvass",
                D::Arrive { .. } => "arrive",
                D::Talk { .. } => "talk",
                D::Introduce { .. } => "introduce",
                D::Casework { .. } => "casework",
                D::Leak { .. } => "leak",
                D::Investigate { .. } => "investigate",
                D::TipPress { .. } => "tip_press",
            })
        }
        K::AskResolved { outcome, .. } | K::ArcExchangeEnded { outcome, .. } => s(outcome),
        K::ProposalOpened { family, .. } | K::ProposalLapsed { family, .. } => s(family),
        K::Fault { stage, .. } => b(stage.key()),
        K::Works { stage, .. } => b(stage.key()),
        K::Fiscal { news, .. } => b(news.key()),
        _ => None,
    }
}

/// What of an event a facet names, if it names anything.
pub fn facet(e: &DomainEvent, f: EventFacet, lens: &Lens<'_>) -> Option<Bound> {
    use EventKind as K;
    let person = |id: Option<CharacterId>| id.map(|id| Bound::Person { id });
    match f {
        EventFacet::Actor => person(actor(e, lens)),
        EventFacet::Person => {
            let p = match &e.kind {
                K::ScandalBroke { politician, .. }
                | K::CaseOpened { politician, .. }
                | K::CaseDeveloped { politician, .. }
                | K::RumourSpread { politician, .. }
                | K::RumourCorrected { politician, .. }
                | K::BrokerDealt { politician, .. }
                | K::BrokerFundedRival { politician, .. } => Some(*politician),
                K::RaceDecided { winner, .. } | K::Recount { winner, .. } => Some(*winner),
                K::PolicyIntroduced { sponsor, .. } => Some(*sponsor),
                _ => None,
            };
            match p {
                Some(p) => person(lens.person_of(p)),
                None => person(actor(e, lens)),
            }
        }
        EventFacet::Town => {
            let at = match &e.kind {
                K::RaceDecided {
                    post: Some(post), ..
                }
                | K::Recount { post, .. } => Some(post.at()),
                K::PlantClosure { municipality, .. }
                | K::PlantShortTime { municipality, .. }
                | K::PlantThreatened { municipality, .. }
                | K::PlantReviewed { municipality, .. }
                | K::PlantReprieved { municipality, .. }
                | K::PlantOpened { municipality, .. }
                | K::Disaster { municipality, .. }
                | K::HeatForecast { municipality, .. }
                | K::PolicyIntroduced { municipality, .. }
                | K::PolicyEnacted { municipality, .. }
                | K::PolicyFailed { municipality, .. }
                | K::PolicyExpired { municipality, .. }
                | K::PolicyWithdrawn { municipality, .. }
                | K::RaceDecided { municipality, .. }
                | K::StoryDevelopment { municipality, .. }
                | K::DirectorIntervention { municipality, .. }
                | K::ScandalBroke { municipality, .. }
                | K::BrokerChanged { municipality, .. }
                | K::RivalChanged { municipality, .. }
                | K::BrokerDealt { municipality, .. }
                | K::BrokerFundedRival { municipality, .. }
                | K::CalendarEvent { municipality, .. } => lens.town(*municipality),
                K::ProposalOpened { at, .. }
                | K::ProposalLapsed { at, .. }
                | K::ArcRaised { at, .. }
                | K::ArcStage { at, .. }
                | K::ArcBeat { at, .. }
                | K::ArcEnded { at, .. }
                | K::ArcExchange { at, .. }
                | K::ArcExchangeEnded { at, .. }
                | K::Works { at, .. }
                | K::Fiscal { at, .. } => Some(*at),
                K::Fault { hood, .. } => lens
                    .world
                    .neighborhoods
                    .get(*hood as usize)
                    .map(|n| Jurisdiction::town(n.municipality)),
                _ => None,
            };
            at.map(|at| Bound::Town { at })
        }
        EventFacet::Bill => {
            use crate::asks::Deed as D;
            let id = match &e.kind {
                K::PolicyIntroduced { policy, .. }
                | K::PolicyEnacted { policy, .. }
                | K::PolicyFailed { policy, .. }
                | K::PolicyExpired { policy, .. }
                | K::PolicyWithdrawn { policy, .. }
                | K::Works { policy, .. }
                | K::PlayerDeed {
                    deed: D::Vote { policy, .. } | D::Introduce { policy },
                } => Some(*policy),
                K::BrokerDealt { policy, .. } => *policy,
                _ => None,
            };
            id.map(|id| Bound::Bill { id })
        }
    }
}

/// Whoever chose an event: the first `Actor` among its causes, else the
/// player when it names the player's act.
fn actor(e: &DomainEvent, lens: &Lens<'_>) -> Option<CharacterId> {
    e.causes
        .iter()
        .find_map(|c| match c {
            Cause::Actor(a) => Some(*a),
            _ => None,
        })
        .or_else(|| {
            e.causes
                .iter()
                .any(|c| matches!(c, Cause::Player(_)))
                .then_some(lens.player)
                .flatten()
        })
}

/// Does an event-focused condition hold of the event? Anything else (the
/// validator refuses it in a pattern) does not.
pub fn event_holds(c: &Condition, e: &DomainEvent, bound: &[(String, Bound)]) -> bool {
    match c {
        Condition::Event { kinds, detail: d } => {
            let k = kind_key(&e.kind);
            kinds.iter().any(|x| x == k)
                && (d.is_empty() || detail(&e.kind).is_some_and(|x| d.iter().any(|w| *w == *x)))
        }
        Condition::EventBy { by, acts, role, is } => {
            let named = match by {
                EventAgent::Player => e.causes.iter().any(|c| {
                    c.player_act()
                        .is_some_and(|a| acts.is_empty() || acts.iter().any(|x| x == a.key()))
                }),
                EventAgent::Someone => {
                    let want = role
                        .as_ref()
                        .map(|r| bound.iter().find(|(x, _)| x == r).map(|(_, b)| *b));
                    e.causes.iter().any(|c| match (c, want) {
                        (Cause::Actor(_), None) => true,
                        (Cause::Actor(a), Some(Some(Bound::Person { id }))) => *a == id,
                        _ => false,
                    })
                }
            };
            named == *is
        }
        Condition::Any { of } => of.iter().any(|x| event_holds(x, e, bound)),
        _ => false,
    }
}

/// Bind a step's roles from the event; false (and nothing kept) when a
/// facet names nothing or a role is bound to something else already.
fn unify(
    bind: &BTreeMap<String, EventFacet>,
    e: &DomainEvent,
    lens: &Lens<'_>,
    bound: &mut Vec<(String, Bound)>,
) -> bool {
    let mark = bound.len();
    for (role, f) in bind {
        let Some(v) = facet(e, *f, lens) else {
            bound.truncate(mark);
            return false;
        };
        match bound.iter().find(|(r, _)| r == role) {
            Some((_, w)) if *w != v => {
                bound.truncate(mark);
                return false;
            }
            Some(_) => {}
            None => bound.push((role.clone(), v)),
        }
    }
    true
}

/// Sifting over one log: the forward index is built once.
pub struct Sifter<'a> {
    log: &'a EventLog,
    content: &'a ContentBundle,
    lens: Lens<'a>,
    fwd: Forward,
}

struct Walk<'s> {
    p: &'s SiftPatternDef,
    index: usize,
    /// Only matches whose last event is after this.
    since: Option<EventId>,
    path: Vec<EventId>,
    bound: Vec<(String, Bound)>,
    out: Vec<SiftMatch>,
    limit: usize,
}

impl<'a> Sifter<'a> {
    pub fn new(log: &'a EventLog, content: &'a ContentBundle, lens: Lens<'a>) -> Self {
        Sifter {
            log,
            content,
            lens,
            fwd: Forward::build(log),
        }
    }

    /// Every pattern's matches whose last event is after `since`, pattern
    /// by pattern in content order, each pattern's in id order of its
    /// events.
    pub fn since(&self, since: EventId) -> Vec<SiftMatch> {
        let mut out = Vec::new();
        for i in 0..self.content.sift_patterns.len() {
            out.extend(self.pattern(i, Some(since), MAX_MATCHES));
        }
        out
    }

    /// One pattern's matches whose last event is after `since` (all, if none).
    pub fn pattern(&self, index: usize, since: Option<EventId>, limit: usize) -> Vec<SiftMatch> {
        let Some(p) = self.content.sift_patterns.get(index) else {
            return Vec::new();
        };
        let mut w = Walk {
            p,
            index,
            since,
            path: Vec::with_capacity(p.steps.len() + p.beside.len()),
            bound: self
                .lens
                .player
                .map(|id| vec![(PLAYER_ROLE.to_string(), Bound::Person { id })])
                .unwrap_or_default(),
            out: Vec::new(),
            limit,
        };
        self.step(&mut w);
        w.out
    }

    /// Does this event list match the pattern? Its bindings, if so (the
    /// audit, REQ-003).
    pub fn verify(&self, index: usize, events: &[EventId]) -> Option<SiftMatch> {
        let last = *events.iter().max()?;
        self.pattern(index, Some(EventId(last.0.saturating_sub(1))), usize::MAX)
            .into_iter()
            .find(|m| m.events == events)
    }

    fn passes(
        &self,
        test: &[Condition],
        bind: &BTreeMap<String, EventFacet>,
        e: &DomainEvent,
        w: &mut Walk<'_>,
    ) -> bool {
        // The kind first: most events are of no kind a step asks for.
        if !test
            .iter()
            .all(|c| !matches!(c, Condition::Event { .. }) || event_holds(c, e, &[]))
        {
            return false;
        }
        let mark = w.bound.len();
        if !unify(bind, e, &self.lens, &mut w.bound) {
            return false;
        }
        if test.iter().all(|c| event_holds(c, e, &w.bound)) {
            return true;
        }
        w.bound.truncate(mark);
        false
    }

    fn step(&self, w: &mut Walk<'_>) {
        if w.out.len() >= w.limit {
            return;
        }
        let at = w.path.len();
        let Some(s) = w.p.steps.get(at) else {
            self.beside(w, 0);
            return;
        };
        let candidates: Vec<EventId> = match w.path.last() {
            None => self.log.iter().map(|e| e.id).collect(),
            Some(from) => graph::within(&self.fwd, *from, s.within, s.via.map(link))
                .into_iter()
                .map(|(id, _)| id)
                .collect(),
        };
        for id in candidates {
            let Some(e) = self.log.get(id) else { continue };
            let mark = w.bound.len();
            if self.passes(&s.test, &s.bind, e, w) {
                w.path.push(id);
                self.step(w);
                w.path.pop();
            }
            w.bound.truncate(mark);
            if w.out.len() >= w.limit {
                return;
            }
        }
    }

    /// The events beside the chain, from the `j`th: the first event of
    /// each that holds, then the match.
    fn beside(&self, w: &mut Walk<'_>, j: usize) {
        let p = w.p;
        let Some(x) = p.beside.get(j) else {
            let chain = p.steps.len();
            let m = SiftMatch {
                pattern: w.index,
                events: w.path.clone(),
                chain,
                bound: w.bound.clone(),
            };
            if w.since.is_none_or(|s| m.last() > s) {
                w.out.push(m);
            }
            return;
        };
        let anchor_at = x
            .after
            .map_or(p.steps.len() - 1, usize::from)
            .min(p.steps.len() - 1);
        let Some(anchor) = w.path.get(anchor_at).and_then(|id| self.log.get(*id)) else {
            return;
        };
        let start = anchor.date;
        // The widest the window can be (a term's length varies by post).
        let widest = match (x.within_days, x.within_terms) {
            (Some(d), _) => d,
            (None, Some(n)) => {
                self.lens.constitution.map_or(4, |c| {
                    c.tiers
                        .iter()
                        .flat_map(|t| t.posts())
                        .map(|p| u32::from(p.term_years()))
                        .max()
                        .unwrap_or(4)
                }) * 365
                    * u32::from(n)
            }
            (None, None) => 0,
        };
        for e in self.log.after(anchor.id) {
            let days = start.days_until(e.date);
            if days > widest {
                break;
            }
            if w.path.contains(&e.id) {
                continue;
            }
            let window = match (x.within_days, x.within_terms) {
                (Some(d), _) => d,
                (None, Some(n)) => {
                    let post = match &e.kind {
                        EventKind::RaceDecided { post, .. } => *post,
                        EventKind::Recount { post, .. }
                        | EventKind::NominationRefused { post, .. }
                        | EventKind::PrimaryHeld { post, .. } => Some(*post),
                        _ => None,
                    };
                    self.lens.term_days(post, n)
                }
                (None, None) => 0,
            };
            if days > window {
                continue;
            }
            let mark = w.bound.len();
            if self.passes(&x.test, &x.bind, e, w) {
                w.path.push(e.id);
                self.beside(w, j + 1);
                w.path.pop();
                w.bound.truncate(mark);
                // The first event beside that holds is the story's.
                return;
            }
            w.bound.truncate(mark);
        }
    }
}

/// A match's facts as Fluent arguments: each bound role as `$<role>` (a
/// person's name, a town's or region's name) or `$<role>_key` (a bill's
/// name key). A person is named only where `named` says so (DEC-091: a
/// name is shown once the player has heard of them); the player's own
/// role gives nothing (the text says "you").
pub fn facts(
    bound: &[(String, Bound)],
    st: &crate::State,
    content: &ContentBundle,
    named: impl Fn(CharacterId) -> bool,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (role, b) in bound {
        if role == PLAYER_ROLE {
            continue;
        }
        match b {
            Bound::Person { id } => {
                if named(*id)
                    && let Some(p) = crate::characters::profile(&st.politics, &st.world, *id)
                {
                    out.insert(role.clone(), p.full_name());
                }
            }
            Bound::Town { at } => {
                let name = match at {
                    Jurisdiction::Municipality { id } => {
                        st.world.municipalities.get(id.index()).map(|m| &m.name)
                    }
                    Jurisdiction::Region { id } => {
                        st.world.regions.get(id.0 as usize).map(|r| &r.name)
                    }
                    Jurisdiction::Nation => None,
                };
                if let Some(n) = name {
                    out.insert(role.clone(), n.clone());
                }
            }
            Bound::Bill { id } => {
                if let Some(t) = st
                    .policy
                    .instances
                    .get(*id as usize)
                    .and_then(|p| crate::policy::resolve(content, &st.policy, p))
                {
                    out.insert(format!("{role}_key"), t.name_key.clone());
                }
            }
        }
    }
    out
}
