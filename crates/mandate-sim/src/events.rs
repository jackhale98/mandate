//! Domain event log with causal references (OVERVIEW §4.4): the nodes of
//! the causal spine (`crate::spine`, S1).

use crate::spine::{self, Cause, Causes, EffectAudit, Link, Role, Thread};
use mandate_core::{IdAllocator, SimDate, define_id};
use serde::{Deserialize, Serialize};

define_id!(
    /// Identifier of a logged domain event.
    EventId
);

fn is_zero_u32(x: &u32) -> bool {
    *x == 0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    GameStarted {
        seed: u64,
    },
    HistoryBegan {
        year: u32,
    },
    YearBegan {
        year: u32,
    },
    TurnEnded {
        turn: u32,
    },
    GlobalRecessionBegan {
        depth_pct: u32,
    },
    GlobalRecoveryBegan,
    /// Commodity index: 0 agriculture, 1 minerals, 2 energy.
    CommodityShock {
        commodity: u8,
        change_pct: i32,
    },
    PlantClosure {
        municipality: u32,
        /// Content key of the sector (events are long-lived, so never an index).
        sector: mandate_content::ContentKey,
        jobs: u32,
        /// The industry, the plant and the weakest factor of its demand
        /// (DEC-110); absent in events from before named plants.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        industry: Option<mandate_content::ContentKey>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plant: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        factor: Option<crate::economy::industries::Factor>,
        /// The upstream industry or sector, when the factor is supply.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        upstream: Option<mandate_content::ContentKey>,
    },
    /// A plant went on short time (DEC-110): the first step of its review.
    PlantShortTime {
        municipality: u32,
        plant: u32,
        industry: mandate_content::ContentKey,
        jobs: u32,
        factor: crate::economy::industries::Factor,
    },
    /// A closure notice was served: the plant closes on `closes_on` unless
    /// demand comes back. The date shown is the date used.
    PlantThreatened {
        municipality: u32,
        plant: u32,
        industry: mandate_content::ContentKey,
        jobs: u32,
        closes_on: SimDate,
        factor: crate::economy::industries::Factor,
    },
    /// Short time ran its course (DEC-110, amended 2026-11-26): the review.
    /// Demand still under the review line gives a notice (the notice that
    /// follows names this as its cause); else full time again, with
    /// `jobs_cut` fewer jobs when demand is still under the full-time line.
    PlantReviewed {
        municipality: u32,
        plant: u32,
        industry: mandate_content::ContentKey,
        /// Its jobs after the review.
        jobs: u32,
        /// Months it had been on short time.
        months: u16,
        /// Its margin-adjusted demand and the review line, in percent of
        /// normal.
        demand_pct: u32,
        line_pct: u32,
        outcome: crate::economy::plants::ReviewOutcome,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        jobs_cut: u32,
        factor: crate::economy::industries::Factor,
    },
    /// The notice was lifted before its date.
    PlantReprieved {
        municipality: u32,
        plant: u32,
        industry: mandate_content::ContentKey,
        jobs: u32,
    },
    /// A plant opened (`reopened`: at a works that had closed).
    PlantOpened {
        municipality: u32,
        plant: u32,
        industry: mandate_content::ContentKey,
        jobs: u32,
        reopened: bool,
    },
    /// An industry's demand index in a market jumped (exogenous).
    IndustryShock {
        industry: mandate_content::ContentKey,
        /// Content key of the market.
        market: mandate_content::ContentKey,
        change_pct: i32,
    },
    InterestRateMove {
        change_bp: i32,
        rate_bp: u32,
    },
    Disaster {
        municipality: u32,
        hazard: crate::environment::HazardKind,
        severity_pct: u32,
    },
    /// A spell of heat is forecast for a town (STAGED_ARCS §8 item 6): it
    /// begins on `begins` (a day number) and lasts `days`. When it begins
    /// it is a `Disaster` like any strike.
    HeatForecast {
        municipality: u32,
        severity_pct: u32,
        begins: u32,
        days: u32,
    },
    NationalBudget {
        year: u32,
        balance: i64,
        debt_pct_gdp: u32,
    },
    PolicyIntroduced {
        policy: u32,
        municipality: u32,
        sponsor: u32,
    },
    PolicyEnacted {
        policy: u32,
        municipality: u32,
        yes: u32,
        no: u32,
        overrode_veto: bool,
    },
    PolicyFailed {
        policy: u32,
        municipality: u32,
        vetoed: bool,
        yes: u32,
        no: u32,
    },
    PolicyExpired {
        policy: u32,
        municipality: u32,
    },
    PolicyWithdrawn {
        policy: u32,
        municipality: u32,
    },
    /// A claim made on a bill as it was tabled, read against what the law
    /// did at the claim's horizon (DEC-111 §4): held up, overstated or
    /// understated. `claim` indexes the law's `claims`.
    ClaimScored {
        policy: u32,
        claim: u8,
        score: crate::policy::claims::Score,
    },
    /// Local campaign season begins (candidates declared).
    CampaignOpened {
        election_day: SimDate,
    },
    PollsPublished {
        count: u32,
    },
    RaceDecided {
        /// The jurisdiction's raw id (the town, for a local race).
        municipality: u32,
        /// The race was for an office (not a seat in a body).
        mayor: bool,
        winner: u32,
        incumbent_defeated: bool,
        player_won: bool,
        player_ran: bool,
        /// The post decided (DEC-098); absent in events from older saves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        post: Option<crate::politics::Post>,
    },
    ElectionHeld {
        races: u32,
    },
    /// A recount of a race decided on `decided` (STAGED_ARCS §8 item 11):
    /// `stage` is `asked`, `confirmed`, `overturned` (the count), `ordered`,
    /// `dismissed` (a petition's ruling) or `rerun`; `winner` holds the
    /// post after it.
    Recount {
        /// The jurisdiction's raw id (the town, for a local race).
        municipality: u32,
        post: crate::politics::Post,
        decided: SimDate,
        stage: String,
        winner: u32,
    },
    /// The player's party refused to renominate them (Standing too low).
    PlayerDeselected,
    /// The player filed for a post they do not hold and their party did not
    /// nominate them for it (play note 20). `reason`: `holder` (the party's
    /// sitting holder stands again), `standing` (below the post's gate,
    /// `min_standing`), `party` (the party fields no one there), `other`.
    /// `instead`: what the player stands for now (the seat they hold), or
    /// nothing.
    NominationRefused {
        post: crate::politics::Post,
        reason: String,
        /// The party's nominee for the post (the holder, for `holder`).
        nominee: Option<u32>,
        /// The player's Standing when the campaign opened.
        standing: u32,
        min_standing: Option<u32>,
        instead: Option<crate::politics::Post>,
    },
    /// The player challenged their own party's holder of an office (DEC-015;
    /// owner, 2026-12-16): `how` the office's candidate selection
    /// (`open_primary`, `party_members`, `party_leadership`), the holder,
    /// whether the player won the nomination, the chance shown and rolled
    /// and the share of the selectorate won, in per cent.
    PrimaryHeld {
        post: crate::politics::Post,
        how: String,
        holder: u32,
        won: bool,
        odds: u32,
        share: u32,
    },
    /// The director spotlighted a decision (DEC-033, DEC-077 §4).
    DecisionOpened {
        decision: u32,
        /// Dilemma content id.
        template: String,
    },
    /// A decision was answered (or its default happened at the deadline).
    DecisionResolved {
        decision: u32,
        template: String,
        option: String,
        by_default: bool,
    },
    /// A decision's situation dissolved before an answer.
    DecisionLapsed {
        decision: u32,
        template: String,
    },
    /// A chapter began (DEC-005): `session` or `campaign`.
    ChapterBegan {
        index: u32,
        kind: String,
    },
    /// A storyline reached a stage (DEC-032).
    StorylineStage {
        run: u32,
        storyline: String,
        stage: String,
    },
    /// A development the director spotlighted (an entry in the facts log).
    StoryDevelopment {
        fact: u32,
        municipality: u32,
    },
    /// A pressure track reached danger (DEC-006 fairness warning).
    TrackWarning {
        track: String,
        value: i32,
    },
    /// The director's exogenous lever was applied by the owning system
    /// (`hazard_held`, `hazard_struck_late`, `hazard_averted`,
    /// `recession_held`, `recession_released`).
    DirectorIntervention {
        lever: String,
        municipality: u32,
    },
    /// A hidden fact may now be discovered (DEC-034's hook).
    FactDiscoverable {
        hidden: u32,
    },
    /// A hidden fact came out (DEC-034): the story broke.
    ScandalBroke {
        scandal: u32,
        politician: u32,
        municipality: u32,
        /// `ethics` | `misconduct` | `crime`.
        severity: String,
        /// The fact kind (Fluent `fact-<kind>`).
        kind: String,
    },
    /// Prosecutors opened an investigation (DEC-006).
    CaseOpened {
        case: u32,
        politician: u32,
    },
    /// A case moved on: `charged`, `dropped`, `acquitted`, `convicted`.
    CaseDeveloped {
        case: u32,
        politician: u32,
        stage: String,
    },
    /// The player went to prison (out of politics until `until`).
    PlayerImprisoned {
        years: u32,
        until: SimDate,
    },
    PlayerReleased,
    /// The career is over (DEC-006 terminal ending): `prison`, `disqualified`.
    CareerEnded {
        reason: String,
    },
    /// An unverified claim began to spread (DEC-034 rumours).
    RumourSpread {
        rumour: u32,
        politician: u32,
    },
    RumourCorrected {
        rumour: u32,
        politician: u32,
    },
    /// A town's power broker changed hands (M6 note 27, DEC-096 §4):
    /// `broker` and `was` are character ids.
    BrokerChanged {
        municipality: u32,
        broker: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        was: Option<u32>,
    },
    /// The player's rival changed (DEC-077 §1; playtest 2026-12-09: twice,
    /// and nothing said so): `rival` and `was` are character ids, `why`
    /// the rule that names them (`characters::town::RivalWhy::word`).
    RivalChanged {
        municipality: u32,
        rival: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        was: Option<u32>,
        why: String,
    },
    /// A politician took an opening the power broker (a character id)
    /// offers (DEC-030): `opening` is `lobby` (on `policy`), `favour`,
    /// `oppose` or `expose` (`misfired`: the story fell apart).
    BrokerDealt {
        politician: u32,
        broker: u32,
        municipality: u32,
        opening: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        policy: Option<u32>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        misfired: bool,
    },
    /// The power broker (a character id) put money behind `politician`,
    /// the strongest opponent of `against` in a race (DEC-096 §3).
    BrokerFundedRival {
        broker: u32,
        politician: u32,
        against: u32,
        municipality: u32,
    },
    /// What the player did (DEC-097 §2): read by the asks system into the
    /// deed log; not news.
    PlayerDeed {
        deed: crate::asks::Deed,
    },
    /// Someone asked the player for something (an offer, DEC-097 §2).
    AskOffered {
        ask: u32,
        /// Ask template id.
        template: String,
        big: bool,
    },
    /// The player accepted an ask, or made a campaign promise.
    AskAccepted {
        ask: u32,
        template: String,
        big: bool,
    },
    /// An ask or promise ended: `kept`, `broken`, `declined` or `void`.
    AskResolved {
        ask: u32,
        template: String,
        outcome: String,
        public: bool,
    },
    /// The game's rules were updated under a running career (an app update).
    RulesUpdated {
        from_content: String,
        to_content: String,
        from_engine: String,
        to_engine: String,
    },
    /// A policy family's proposal came onto the table (DEC-092).
    ProposalOpened {
        proposal: u32,
        family: String,
        at: crate::world::Jurisdiction,
    },
    /// A proposal with no bill went away (expiry, eased, too long, removed).
    ProposalLapsed {
        proposal: u32,
        family: String,
        at: crate::world::Jurisdiction,
    },
    /// A calendar occasion of the turn just played (DEC-114): held on the
    /// day played (`part`), or reported as having happened on its own date
    /// (`part` none); whether the player came, and whether an expected
    /// absence cost them (`missed`).
    CalendarEvent {
        municipality: u32,
        /// Calendar event content id.
        event: String,
        /// Its name in the town (a Fluent key with `$town`).
        name_key: String,
        on: SimDate,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        part: Option<String>,
        attended: bool,
        missed: bool,
    },
    /// An arc was raised (DEC-109): its `raise` held at a jurisdiction and
    /// its cast was bound. Opens the run's thread.
    ArcRaised {
        arc: u32,
        /// Arc content id.
        template: String,
        at: crate::world::Jurisdiction,
    },
    /// A run entered a stage. `facts`: its dates and readings as they
    /// were (numbers and Fluent keys; names are resolved from its cast).
    ArcStage {
        arc: u32,
        template: String,
        stage: String,
        at: crate::world::Jurisdiction,
        facts: Vec<(String, String)>,
    },
    /// A beat of a run happened: `kind` is the beat's (`visit`, `talk`,
    /// `decision`, `ask`, `move`, `press`); `ok`: it was done (a reply
    /// agreed, a decision was answered, an ask was kept).
    ArcBeat {
        arc: u32,
        template: String,
        stage: String,
        beat: String,
        at: crate::world::Jurisdiction,
        kind: String,
        ok: bool,
        facts: Vec<(String, String)>,
    },
    /// A run reached an exit. Closes its thread.
    ArcEnded {
        arc: u32,
        template: String,
        exit: String,
        at: crate::world::Jurisdiction,
        facts: Vec<(String, String)>,
    },
    /// A round of an exchange scene was played (DEC-112): the prompt's
    /// `source`, the line the player said (`option`, empty when the round
    /// went unanswered) and whether it stood up.
    ArcExchange {
        arc: u32,
        template: String,
        stage: String,
        beat: String,
        at: crate::world::Jurisdiction,
        round: u8,
        source: String,
        option: String,
        stood: bool,
        /// How the room took it (`well`, `some`, `flat`, `badly`,
        /// `failed`; empty when unanswered), how strong the line was
        /// (`weak`, `fair`, `strong`), and whether the other side had an
        /// answer to it: what "Why?" says of the round (save v66).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        room: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        strength: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        answered: bool,
    },
    /// An exchange scene ended: `won`, `split`, `lost` or `absent`, with
    /// the weighted change in lean in thousandths.
    ArcExchangeEnded {
        arc: u32,
        template: String,
        stage: String,
        beat: String,
        at: crate::world::Jurisdiction,
        outcome: String,
        result_pm: i32,
        facts: Vec<(String, String)>,
        /// What decided it, most telling first (`unprepared`,
        /// `weak_lines`, `answered`, ...: `arcs::exchange::play::decided`),
        /// each with its count where it has one (save v66).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        decided: Vec<(String, i32)>,
    },
    /// A fault on a neighbourhood's streets (DEC-114, upkeep): opened,
    /// moved up the repair queue, paid for and being repaired (`other`: the
    /// fault it went ahead of), put back (`other`: the fault that took its
    /// money), or fixed.
    Fault {
        fault: u32,
        template: mandate_content::ContentKey,
        hood: u32,
        stage: crate::upkeep::FaultStage,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        other: Option<u32>,
    },
    /// A works project moved on (DEC-099): approved with its law, building
    /// began, stalled (`cause`), building resumed, opened, or given up. The
    /// press, "Why?" and Today cite it; its thread is the works'.
    Works {
        works: u32,
        /// Its kind (content id: `flood_wall`, `park`).
        kind: String,
        /// The neighbourhood it stands in.
        hood: u32,
        /// The jurisdiction it belongs to (DEC-098).
        at: crate::world::Jurisdiction,
        /// The bill or law that builds it.
        policy: u32,
        stage: crate::policy::works::WorksNews,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<crate::policy::works::StallCause>,
    },
    /// A treasury's news (DEC-115): what a budget year took to close a gap,
    /// the fiscal ladder's next step, a disaster's bill, an asset sold, a
    /// bailout, or the tier above taking it over. Its causes name the
    /// programmes that took the money (their bills' latest events).
    Fiscal {
        at: crate::world::Jurisdiction,
        news: crate::finance::FiscalNews,
        /// The step it stood on after.
        step: mandate_content::FiscalStep,
        /// Its debt over a year's budget, in whole per cent.
        debt_pct: u32,
        /// The local rate raised by and services cut by (per cent), and
        /// the share of the budget left to be borrowed.
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        rate_pct: u32,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        cut_pct: u32,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        gap_pct: u32,
        /// A shock's bill, an asset's price or a bailout, in per cent of
        /// the budget.
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        size_pct: u32,
        /// Luck finished what spending began (DEC-115 §3): a shock found
        /// the treasury already past `fiscal.watch`, and this step followed
        /// within a year.
        #[serde(default, skip_serializing_if = "is_false")]
        tipped: bool,
        /// Politicians who lost their posts the day the tier above stepped
        /// in.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        removed: Vec<u32>,
    },
}
mandate_core::internally_tagged!(EventKind, "type");

fn is_false(b: &bool) -> bool {
    !*b
}

/// How long an event is kept in full detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Retention {
    /// Kept by the spine's rule: age by salience, and while live state
    /// holds it (`spine::prune`).
    Recent,
    /// A landmark whatever its kind: kept for the run.
    Pinned,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainEvent {
    pub id: EventId,
    pub date: SimDate,
    pub kind: EventKind,
    /// What led to it (the causal spine, S1): links to earlier events and
    /// roots. Never empty.
    pub causes: Vec<Cause>,
    pub retention: Retention,
}

impl DomainEvent {
    /// The earlier events it names, with how each led here.
    pub fn links(&self) -> impl Iterator<Item = (EventId, Link)> + '_ {
        self.causes.iter().filter_map(Cause::event)
    }

    /// Its roots: every cause that is not a link.
    pub fn roots(&self) -> impl Iterator<Item = &Cause> + '_ {
        self.causes.iter().filter(|c| c.is_root())
    }
}

/// The event log: the causal graph's nodes, in id order (so in the order
/// recorded), bounded by `spine::prune`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EventLog {
    ids: IdAllocator,
    pub(crate) events: Vec<DomainEvent>,
    /// The latest kept event of each thread, sorted by thread
    /// (`spine::Thread`): the next event on a thread links to it. A thread
    /// leaves when its latest event leaves the log. The flag: that event
    /// closed the thread.
    #[serde(default)]
    heads: Vec<(Thread, EventId, bool)>,
    /// When the log was last pruned.
    #[serde(default)]
    pruned_on: Option<SimDate>,
    /// Effect requests applied (the spine's audit; not state).
    #[serde(skip)]
    audit: EffectAudit,
    /// Lab switch (not state): keep everything. For tools that must read
    /// every event (the proof that the spine changes no outcome).
    #[serde(skip)]
    keep_all: bool,
    /// While the player plays the turn (not state): the turn's first day
    /// and the day played. What they do is recorded on the day played, the
    /// one date the turn shows (DEC-114; playtest 2026-12-15: the bar said
    /// January 22 while the log said January 16).
    #[serde(skip)]
    played: Option<(SimDate, SimDate)>,
}

impl EventLog {
    /// Record an event with what led to it. The log adds the link to the
    /// event before it on its thread (a bill's introduction to its
    /// enactment), so a site names only what the thread cannot know: the
    /// root, and links across threads.
    pub fn record(&mut self, date: SimDate, kind: EventKind, causes: impl Into<Causes>) -> EventId {
        self.record_caused(date, kind, causes.into().into_vec())
    }

    /// Record what the player does on the day played (`Some((turn's first
    /// day, day played))`), or as the caller dates it (`None`).
    pub fn play_on(&mut self, played: Option<(SimDate, SimDate)>) {
        self.played = played;
    }

    /// `record`, once (not per cause type: the body is not small).
    fn record_caused(&mut self, date: SimDate, kind: EventKind, mut causes: Vec<Cause>) -> EventId {
        let date = match self.played {
            Some((first, day)) if date == first => day,
            _ => date,
        };
        let id: EventId = self.ids.alloc();
        if let Some((thread, role)) = spine::thread(&kind, date) {
            let at = self.heads.binary_search_by_key(&thread, |h| h.0);
            // A thread that ended starts afresh when something moves it on
            // again (the next recession is not the last one's sequel);
            // what only notes or closes it again still links to its end.
            let fresh = role == Role::Opens
                || (role == Role::Advances && at.is_ok_and(|i| self.heads[i].2));
            if let (Ok(i), false) = (at, fresh) {
                let head = self.heads[i].1;
                if !causes
                    .iter()
                    .any(|c| c.event().is_some_and(|e| e.0 == head))
                {
                    let link = if role == Role::Closes {
                        Link::Ended
                    } else {
                        Link::Continues
                    };
                    causes.push(Cause::Event(head, link));
                }
            }
            let closed = role == Role::Closes;
            match (role, at) {
                (Role::Notes, _) => {}
                (_, Ok(i)) => self.heads[i] = (thread, id, closed),
                (_, Err(i)) => self.heads.insert(i, (thread, id, closed)),
            }
        }
        self.events.push(DomainEvent {
            id,
            date,
            kind,
            causes,
            retention: Retention::Recent,
        });
        id
    }

    /// Keep an event for the run, whatever its kind.
    pub fn pin(&mut self, id: EventId) {
        if let Ok(i) = self.events.binary_search_by_key(&id, |e| e.id) {
            self.events[i].retention = Retention::Pinned;
        }
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &DomainEvent> {
        self.events.iter()
    }

    pub fn get(&self, id: EventId) -> Option<&DomainEvent> {
        self.events
            .binary_search_by_key(&id, |e| e.id)
            .ok()
            .map(|i| &self.events[i])
    }

    /// The events recorded after `id`, in order.
    pub fn after(&self, id: EventId) -> &[DomainEvent] {
        let from = self.events.partition_point(|e| e.id <= id);
        &self.events[from..]
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// The latest event of a thread (the closing one, once it is closed),
    /// while the log keeps it.
    pub fn head(&self, thread: Thread) -> Option<EventId> {
        self.heads
            .binary_search_by_key(&thread, |h| h.0)
            .ok()
            .map(|i| self.heads[i].1)
    }

    /// The latest event of a thread that is still open: none once it has
    /// closed (a lapsed proposal prompts no bill).
    pub fn open_head(&self, thread: Thread) -> Option<EventId> {
        self.heads
            .binary_search_by_key(&thread, |h| h.0)
            .ok()
            .filter(|i| !self.heads[*i].2)
            .map(|i| self.heads[i].1)
    }

    /// The threads, sorted, each with its latest event.
    pub fn heads(&self) -> &[(Thread, EventId, bool)] {
        &self.heads
    }

    /// The threads as replaying the kept events gives them (what a save
    /// from before the spine is given).
    pub fn replayed_heads(&self) -> Vec<(Thread, EventId, bool)> {
        let mut heads: Vec<(Thread, EventId, bool)> = Vec::new();
        for e in &self.events {
            let Some((thread, role)) = spine::thread(&e.kind, e.date) else {
                continue;
            };
            let at = heads.binary_search_by_key(&thread, |h| h.0);
            let closed = role == Role::Closes;
            match (role, at) {
                (Role::Notes, _) => {}
                (_, Ok(i)) => heads[i] = (thread, e.id, closed),
                (_, Err(i)) => heads.insert(i, (thread, e.id, closed)),
            }
        }
        heads
    }

    /// Threads whose latest event is no longer kept are forgotten.
    pub(crate) fn drop_dead_heads(&mut self) {
        let events = &self.events;
        self.heads
            .retain(|(_, id, _)| events.binary_search_by_key(id, |e| e.id).is_ok());
    }

    /// Prune by the spine's rule if a month has passed since the last
    /// time (`spine::prune`). `holds` is read only when it is time.
    pub fn prune_if_due(
        &mut self,
        today: SimDate,
        holds: impl FnOnce() -> spine::prune::Holds,
    ) -> Option<spine::prune::Pruned> {
        if self.keep_all
            || self
                .pruned_on
                .is_some_and(|on| on.days_until(today) < spine::prune::PRUNE_EVERY_DAYS)
        {
            return None;
        }
        self.pruned_on = Some(today);
        Some(spine::prune::prune(self, today, &holds()))
    }

    /// The id the next event will get.
    pub fn next_id(&self) -> EventId {
        EventId(self.ids.peek_next())
    }

    /// Lab switch: never prune (not saved; a loaded game prunes again).
    pub fn set_keep_all(&mut self, on: bool) {
        self.keep_all = on;
    }

    /// An effect request was applied (the spine's audit).
    pub fn note_effect(&mut self, cause: &Cause) {
        self.audit.note(cause);
    }

    pub fn effect_audit(&self) -> EffectAudit {
        self.audit
    }
}
