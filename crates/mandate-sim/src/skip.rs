//! Time skips (DEC-012 "Term in review"): standing directives, the points a
//! skip can run to, interrupts, and the summary of what happened.
//!
//! A skip plays the player's turns with the proxy (`crate::proxy`), which
//! sends the same commands a player can, and ends each turn as `EndTurn`
//! does: NPCs, the director and the economy run as normal (the world does
//! not wait). It stops at its target, at an interrupt (`act_flow.jsonc`
//! `interrupts`: a change during the skip, never what was so when it
//! began), when the act ends, or when the player cancels between turns
//! (the safe point). The summary is facts and Fluent keys (DEC-054); it is
//! also the homecoming summary after an absence (REQ-010).

use crate::politics::{PoliticianId, Post};
use mandate_content::ContentBundle;
use mandate_content::act::{
    ArcStopStages, DirectiveLever, InterruptWhen, SkipTargetKind, VoteStance, WeightKey,
};
use mandate_core::SimDate;
use mandate_core::StableSort;
use serde::{Deserialize, Serialize};

/// The player's standing directives (DEC-012): directive id → option id.
/// A directive not listed takes the content's default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Directives {
    pub choices: Vec<(String, String)>,
}

impl Directives {
    /// The option chosen for a directive (the default when unset or no
    /// longer offered).
    pub fn chosen<'a>(&'a self, d: &'a mandate_content::act::DirectiveDef) -> &'a str {
        self.choices
            .iter()
            .find(|(k, _)| *k == d.id)
            .map(|(_, v)| v.as_str())
            .filter(|v| d.option(v).is_some() || d.concern_options)
            .unwrap_or(d.default.as_str())
    }
}

/// Whether `option` is offered by a directive.
pub fn offered(
    d: &mandate_content::act::DirectiveDef,
    option: &str,
    content: &ContentBundle,
) -> bool {
    d.option(option).is_some() || (d.concern_options && content.concern_keys().any(|k| k == option))
}

/// Directives as the proxy reads them.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The worry to aim at; `None`: the strongest the player knows.
    pub focus: Option<String>,
    pub vote: VoteStance,
    pub ground: u8,
    pub fundraising: u8,
    pub press: u8,
    pub legislation: u8,
    pub max_risk: f32,
    pub rest_below: f32,
}

/// Resolve the player's directives against the content.
pub fn settings(dirs: &Directives, content: &ContentBundle) -> Settings {
    let mut s = Settings {
        focus: None,
        vote: VoteStance::WithParty,
        ground: 1,
        fundraising: 1,
        press: 0,
        legislation: 1,
        max_risk: 0.0,
        rest_below: 40.0,
    };
    for d in &content.act_flow.directives {
        let chosen = dirs.chosen(d);
        let opt = d.option(chosen);
        match d.lever {
            DirectiveLever::Focus => {
                s.focus = match opt {
                    Some(o) => o.concern.clone(),
                    None => Some(chosen.to_string()),
                }
            }
            DirectiveLever::Vote => {
                if let Some(v) = opt.and_then(|o| o.vote) {
                    s.vote = v;
                }
            }
            DirectiveLever::Caution => {
                if let Some(o) = opt {
                    s.max_risk = o.max_risk.unwrap_or(s.max_risk);
                    s.rest_below = o.rest_below.unwrap_or(s.rest_below);
                }
            }
            l => {
                let w = opt.and_then(|o| o.weight).unwrap_or(0);
                match l {
                    DirectiveLever::Ground => s.ground = w,
                    DirectiveLever::Fundraising => s.fundraising = w,
                    DirectiveLever::Press => s.press = w,
                    DirectiveLever::Legislation => s.legislation = w,
                    _ => {}
                }
            }
        }
    }
    s
}

/// What the player and their town looked like at a point (the summary's
/// before and after).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub date: SimDate,
    pub turn: u32,
    pub mandate: f32,
    pub standing: f32,
    pub viability: f32,
    pub legal_jeopardy: f32,
    pub health: f32,
    pub money: i64,
    pub posts: Vec<Post>,
    /// The home town's residents and unemployment rate (0..1).
    pub population: u64,
    pub unemployment: f32,
    /// Who holds the home jurisdiction's executive office.
    pub executive: Option<PoliticianId>,
    /// Laws in force at home.
    pub laws: u32,
    /// The player's approval across their focus (−1..1, residents
    /// weighted), their record of work (0..1, DEC-076) and the focus's
    /// strongest worry as residents feel it (a concern id): the night's
    /// recap reads their change (save v60; absent before).
    #[serde(default)]
    pub approval: f32,
    #[serde(default)]
    pub record: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worry: Option<String>,
    /// The day played then (DEC-114): the date the bar showed, which the
    /// summary's and the recap's span name (`date` is the turn's first day,
    /// which the night's events are counted from). Absent before v63: the
    /// turn's first day stands in ([`Snapshot::shown`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<SimDate>,
    /// The player's approval in their own district (−1..1, residents
    /// weighted): the Notebook's "You, in your ward", on the same scale as
    /// `approval` (save v66; absent before).
    #[serde(default)]
    pub approval_home: f32,
}

impl Snapshot {
    /// The date the player was shown at this point: the day played.
    pub fn shown(&self) -> SimDate {
        self.day.unwrap_or(self.date)
    }
}

/// Something that happened during a skip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum SummaryItem {
    /// An election the player stood in.
    Election {
        post: Post,
        won: bool,
    },
    /// A law enacted at home (`mine`: the player sponsored it).
    LawEnacted {
        policy: u32,
        mine: bool,
    },
    /// A bill of the player's failed.
    BillFailed {
        policy: u32,
    },
    /// The proxy answered a decision for the player.
    Answered {
        decision: u32,
        template: String,
        option: String,
    },
    /// A decision passed its deadline and took its default.
    Defaulted {
        decision: u32,
        template: String,
    },
    /// A story about the player broke.
    Scandal {
        scandal: u32,
        kind: String,
    },
    /// A new chapter began.
    Chapter {
        index: u32,
        kind: String,
    },
    /// A disaster struck the home town.
    Disaster {
        hazard: String,
    },
    /// A plant closed at home.
    PlantClosure {
        sector: String,
        jobs: u32,
    },
    /// The player declared a vote on a bill.
    Voted {
        policy: u32,
        vote: String,
    },
    /// A law at home stopped being in force: `expired` (a sunset clause),
    /// `repealed`.
    LawEnded {
        policy: u32,
        reason: String,
    },
    /// A bill of the player's was withdrawn.
    BillWithdrawn {
        policy: u32,
    },
    /// An ask or promise ended (DEC-097 §2): `kept`, `broken`, `void`, or
    /// `declined` (an offer left to lapse).
    AskResolved {
        ask: u32,
        template: String,
        outcome: String,
    },
    /// Someone asked the player for something (still open, or lapsed).
    AskOffered {
        ask: u32,
        template: String,
    },
    /// A crisis began (`began`) or ended at home.
    Crisis {
        kind: String,
        began: bool,
    },
    /// The party refused to renominate the player.
    Deselected,
    /// The party did not nominate the player for the post they filed for
    /// (`EventKind::NominationRefused`): why, and what they stand for now.
    NotNominated {
        post: Post,
        reason: String,
        nominee: Option<u32>,
        standing: u32,
        min_standing: Option<u32>,
        instead: Option<Post>,
    },
    /// A case against the player: `opened`, `charged`, `dropped`,
    /// `acquitted`, `convicted`.
    Case {
        case: u32,
        stage: String,
    },
    /// The player went to prison, or came out.
    Imprisoned {
        years: u32,
    },
    Released,
    /// A rumour about the player began to spread.
    Rumour {
        rumour: u32,
    },
    /// A national recession began (`began`) or recovery set in.
    Recession {
        began: bool,
    },
    /// A proposal (a policy family, DEC-092) came onto the table at home,
    /// or left it without a bill.
    Proposal {
        proposal: u32,
        family: String,
        opened: bool,
    },
    /// The player's rival changed (`EventKind::RivalChanged`): character
    /// ids, and the rule that names them.
    RivalChanged {
        rival: u32,
        was: Option<u32>,
        why: String,
    },
    /// A storyline in the player's focus moved (DEC-109): `raised`, a
    /// `stage` it entered (never a hidden one) or the exit it `ended` at.
    Arc {
        run: u32,
        template: String,
        stage: String,
        step: String,
    },
    /// A closure notice was served on a plant in the player's focus
    /// (`EventKind::PlantThreatened`).
    PlantNotice {
        plant: u32,
        jobs: u32,
        closes_on: SimDate,
    },
}
mandate_core::internally_tagged!(SummaryItem, "type");

impl SummaryItem {
    /// It keeps the log event it reports ([`SkipRun::events`]).
    pub fn keeps_event(&self) -> bool {
        matches!(
            self,
            SummaryItem::Election { .. }
                | SummaryItem::Disaster { .. }
                | SummaryItem::PlantClosure { .. }
                | SummaryItem::RivalChanged { .. }
                | SummaryItem::PlantNotice { .. }
                | SummaryItem::Arc { .. }
        )
    }
}

/// Why a skip stopped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
pub enum SkipStop {
    /// It reached its target.
    Reached,
    /// An interrupt fired: its content id and Fluent key, with arguments.
    Interrupted {
        interrupt: String,
        key: String,
        args: Vec<(String, String)>,
    },
    /// The player cancelled it.
    Cancelled,
    /// The act ended (the ending's content id).
    ActEnded { ending: String },
    /// It ran the longest skip allowed (`act_flow.max_turns`).
    Limit,
}
mandate_core::internally_tagged!(SkipStop, "type");

/// A skip in progress (it runs in chunks so the player can cancel).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkipRun {
    pub target: SkipTargetKind,
    /// It stops before a turn once the date is at or past this.
    pub until: SimDate,
    pub start: Snapshot,
    pub turns: u32,
    /// Interrupt keys already so (they do not fire again), sorted.
    pub seen: Vec<String>,
    /// The event log entry looked at last (exclusive).
    pub cursor: u32,
    pub items: Vec<SummaryItem>,
    /// The crises live at home when last looked (to tell when one begins
    /// or ends); `None` in a skip saved before it was kept (the next look
    /// starts it, reporting nothing).
    #[serde(default)]
    pub crises: Option<Vec<String>>,
    /// The log events of the items that keep one
    /// ([`SummaryItem::keeps_event`]: an election's result, a disaster or
    /// a plant closure at home, for its "Why?"), in item order (M6 note
    /// 24). They belong to the last `events.len()` such items: in a skip
    /// saved before they were kept, the earlier items have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<u32>,
}

/// Where a skip has got to (for a progress indicator).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkipProgress {
    pub target: SkipTargetKind,
    pub from: SimDate,
    pub date: SimDate,
    /// The days the bar shows (DEC-114): the day played when the skip
    /// began, and now.
    pub from_day: SimDate,
    pub day: SimDate,
    pub until: SimDate,
    pub turns: u32,
    /// The skip is over (the summary is `State::act.last_skip`).
    pub done: bool,
}

impl SkipProgress {
    pub fn of(run: &SkipRun, date: SimDate, day: SimDate, done: bool) -> Self {
        SkipProgress {
            target: run.target,
            from: run.start.date,
            date,
            from_day: run.start.shown(),
            day,
            until: run.until,
            turns: run.turns,
            done,
        }
    }
    /// The share of the way done (0..1).
    pub fn fraction(&self) -> f64 {
        let total = self.from.days_until(self.until).max(1) as f64;
        (self.from.days_until(self.date) as f64 / total).clamp(0.0, 1.0)
    }
}

/// A finished skip: the summary shown when play resumes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkipSummary {
    pub target: SkipTargetKind,
    pub start: Snapshot,
    pub end: Snapshot,
    pub turns: u32,
    pub stop: SkipStop,
    pub items: Vec<SummaryItem>,
    /// [`SkipRun::events`]: the log events of the items that keep one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<u32>,
}

/// Summary items kept.
pub const ITEMS_CAP: usize = 80;

/// A point the engine offers to skip to, with its date.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub target: SkipTargetKind,
    pub name_key: String,
    pub until: SimDate,
}

/// The post the player's next election is for: the one they file for, else
/// the one they hold.
pub fn election_post(state: &crate::State, content: &ContentBundle) -> Option<Post> {
    let pl = state.player.as_ref()?;
    match pl.filing {
        Some(crate::politics::elections::Filing::Stand { post }) => Some(post),
        Some(crate::politics::elections::Filing::Retire) => None,
        None => crate::player::posts(state).first().copied().or_else(|| {
            crate::politics::elections::seat_filing(state, content).and_then(|f| match f {
                crate::politics::elections::Filing::Stand { post } => Some(post),
                _ => None,
            })
        }),
    }
}

/// The next election day for the player's post (the running race's, if
/// they are a candidate), with its campaign length in days.
fn election_day(state: &crate::State, content: &ContentBundle) -> Option<(SimDate, u32)> {
    let pl = state.player.as_ref()?;
    let c = content.constitutions.get(&state.meta.constitution)?;
    let post = election_post(state, content)?;
    let (cal, term) = crate::politics::elections::calendar_for(c, post)?;
    let weeks = cal.campaign_weeks as u32 * 7;
    if let Some(r) = state
        .politics
        .elections
        .races
        .iter()
        .find(|r| r.candidates.iter().any(|x| x.politician == pl.politician))
    {
        return Some((r.election_day, weeks));
    }
    let today = state.calendar.date;
    Some((
        crate::politics::elections::next_election_day(cal, term, today),
        weeks,
    ))
}

/// The points a skip can run to now, in content order (none while the
/// act is over or the player is out of play). A target already reached is
/// not offered.
pub fn targets(state: &crate::State, content: &ContentBundle) -> Vec<Target> {
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    if !pl.status.active() || state.act.over() || content.act_flow.directives.is_empty() {
        return Vec::new();
    }
    let today = state.calendar.date;
    let election = election_day(state, content);
    let campaigning = state
        .politics
        .elections
        .races
        .iter()
        .any(|r| r.candidates.iter().any(|x| x.politician == pl.politician));
    let mut out = Vec::new();
    for t in &content.act_flow.targets {
        let until = match t.target {
            SkipTargetKind::NextSession => state.narrative.chapter.as_ref().map(|c| c.end),
            SkipTargetKind::Campaign => election
                .filter(|_| !campaigning)
                .map(|(d, w)| SimDate(d.0.saturating_sub(w))),
            // The eve of the final week: the player plays election week.
            SkipTargetKind::Election => election.map(|(d, _)| SimDate(d.0.saturating_sub(7))),
            // Up to the vote: election night is handed back, never played
            // by a skip (`hand_back`, the playtest of 2026-12-15).
            SkipTargetKind::EndOfTerm => election.map(|(d, _)| d),
        };
        if let Some(until) = until.filter(|u| *u > today) {
            out.push(Target {
                target: t.target,
                name_key: t.name_key.clone(),
                until,
            });
        }
    }
    out
}

/// The home town's figures for a snapshot.
pub fn snapshot(state: &crate::State, content: &ContentBundle) -> Snapshot {
    let pl = state.player.as_ref();
    let home = pl.map(|p| p.home());
    let population = home.map_or(0, |m| {
        state
            .world
            .hoods_of(m)
            .filter_map(|h| state.population.hoods.get(h))
            .map(|h| h.cohorts.iter().map(|c| c.count as u64).sum::<u64>())
            .sum()
    });
    let unemployment = home
        .and_then(|m| state.economy.munis.get(m.index()))
        .map_or(0.0, |e| e.unemployment as f32);
    let executive = home.and_then(|m| {
        let c = content.constitutions.get(&state.meta.constitution)?;
        crate::politics::executive_of(&state.politics, c, crate::world::Jurisdiction::town(m))
    });
    let laws = home.map_or(0, |m| {
        state
            .policy
            .in_municipality(m.0)
            .filter(|p| p.active())
            .count() as u32
    });
    Snapshot {
        date: state.calendar.date,
        turn: state.calendar.turn,
        mandate: pl.map_or(0.0, |p| p.mandate),
        standing: pl.map_or(0.0, |p| p.tracks.standing),
        viability: pl.map_or(0.0, |p| p.tracks.viability),
        legal_jeopardy: pl.map_or(0.0, |p| p.tracks.legal_jeopardy),
        health: pl.map_or(0.0, |p| p.tracks.health),
        money: pl.map_or(0, |p| p.money.units()),
        posts: crate::player::posts(state),
        population,
        unemployment,
        executive,
        laws,
        approval: pl.map_or(0.0, |p| focus_approval(state, &p.focus())),
        approval_home: pl.map_or(0.0, |p| {
            hoods_approval(state, crate::policy::ward_hoods(&state.world, p.district()))
        }),
        record: pl
            .and_then(|p| state.politics.get(p.politician))
            .map_or(0.0, |p| p.record),
        worry: pl
            .and_then(|p| p.focus().first().copied())
            .and_then(|j| top_worry(state, content, j)),
        day: Some(crate::characters::calendar::play_day(state, content)),
    }
}

/// The player's approval across jurisdictions (−1..1), weighted by
/// residents (each neighbourhood once).
fn focus_approval(state: &crate::State, focus: &[crate::world::Jurisdiction]) -> f32 {
    let mut hoods: Vec<usize> = focus.iter().flat_map(|j| j.hoods(&state.world)).collect();
    hoods.stable_sort();
    hoods.dedup();
    hoods_approval(state, hoods)
}

/// The player's approval across neighbourhoods (−1..1), residents weighted.
fn hoods_approval(state: &crate::State, hoods: Vec<usize>) -> f32 {
    let (mut acc, mut w) = (0.0f64, 0.0f64);
    for h in hoods {
        for c in state
            .population
            .hoods
            .get(h)
            .map_or(&[][..], |x| &x.cohorts[..])
        {
            acc += c.player_approval as f64 * c.count as f64;
            w += c.count as f64;
        }
    }
    if w > 0.0 { (acc / w) as f32 } else { 0.0 }
}

/// A jurisdiction's strongest worry as its residents feel it (the one
/// ranking, `concerns::ranked`): its concern id.
fn top_worry(
    state: &crate::State,
    content: &ContentBundle,
    at: crate::world::Jurisdiction,
) -> Option<String> {
    let ranking = crate::concerns::ranked(
        &state.population,
        content,
        &state.world,
        crate::concerns::Scope::Jurisdiction(at),
        mandate_content::condition::Worry::Felt,
    );
    crate::concerns::top(&ranking, 1)
        .next()
        .and_then(|(i, _)| content.concerns.get(i))
        .map(|c| c.id.clone())
}

/// Whether a town is in the player's focus, itself or within a region or
/// nation of it (tier-generic, DEC-098).
pub fn town_in_focus(state: &crate::State, focus: &[crate::world::Jurisdiction], m: u32) -> bool {
    let mut j = Some(crate::world::Jurisdiction::town(
        crate::world::MunicipalityId(m),
    ));
    while let Some(x) = j {
        if focus.contains(&x) {
            return true;
        }
        j = x.parent(&state.world);
    }
    false
}

fn weight_key(w: crate::narrative::Weight) -> WeightKey {
    match w {
        crate::narrative::Weight::Climax => WeightKey::Climax,
        crate::narrative::Weight::Significant => WeightKey::Significant,
        crate::narrative::Weight::Minor => WeightKey::Minor,
    }
}

/// A decision the proxy leaves to the player: a weight it does not answer,
/// or one about a story or a case.
pub fn reserved(d: &crate::narrative::Decision, content: &ContentBundle) -> bool {
    d.about.is_some()
        || !content
            .act_flow
            .proxy
            .answers
            .contains(&weight_key(d.weight))
}

/// Whether a beat of a run's stage is the player's to take now: asked of
/// them and not yet settled (a decision, an ask), or one the engine would
/// offer them (its conditions hold for this player: they hold the power a
/// decision needs, the person to talk to is cast).
fn can_act(
    state: &crate::State,
    content: &ContentBundle,
    run: &crate::arcs::ArcRun,
    stage: &mandate_content::arcs::StageDef,
) -> bool {
    if run.open.iter().any(|b| b.stage == stage.id) {
        return true;
    }
    let people = run.narrative_cast();
    crate::condition::on_state(state, content, |v| {
        stage.beats.iter().any(|beat| {
            beat.kind.player() && crate::arcs::step::available(v, run, &people, stage, beat)
        })
    })
}

/// An interrupt key that holds: (the interrupt's index, the key, the
/// arguments its message reads).
pub type InterruptKey = (usize, String, Vec<(String, String)>);

/// Every interrupt key that holds now, with the interrupt's index and the
/// arguments its message reads. A key fires when it was not so before.
pub fn interrupt_keys(state: &crate::State, content: &ContentBundle) -> Vec<InterruptKey> {
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    let me = pl.politician;
    let today = state.calendar.date;
    let mut out = Vec::new();
    for (i, def) in content.act_flow.interrupts.iter().enumerate() {
        let id = &def.id;
        let mut add =
            |k: String, args: Vec<(String, String)>| out.push((i, format!("{id}:{k}"), args));
        match &def.when {
            InterruptWhen::Track {
                track,
                threshold,
                below,
            } => {
                let v = crate::endings::track(pl, *track);
                let crossed = if *below {
                    v <= *threshold
                } else {
                    v >= *threshold
                };
                if crossed {
                    add(
                        track.key().into(),
                        vec![
                            ("track".into(), track.key().into()),
                            ("value".into(), format!("{}", v.round() as i64)),
                        ],
                    );
                }
            }
            InterruptWhen::Decision { weights, about } => {
                for d in state.narrative.pending() {
                    if weights.contains(&weight_key(d.weight)) || (*about && d.about.is_some()) {
                        add(
                            d.id.0.to_string(),
                            vec![
                                ("decision".into(), d.id.0.to_string()),
                                ("template".into(), d.template.clone()),
                            ],
                        );
                    }
                }
            }
            InterruptWhen::Scandal { min_severity } => {
                for s in
                    state.media.scandals.iter().filter(|s| {
                        s.subject == me && s.ended.is_none() && s.severity >= *min_severity
                    })
                {
                    add(
                        s.id.to_string(),
                        vec![
                            ("scandal".into(), s.id.to_string()),
                            ("kind".into(), s.kind.clone()),
                        ],
                    );
                }
            }
            InterruptWhen::Election => {
                for r in state
                    .politics
                    .elections
                    .races
                    .iter()
                    .filter(|r| r.candidates.iter().any(|c| c.politician == me))
                {
                    add(
                        format!("{}:{}", r.election_day.0, r.seat.id()),
                        vec![("days".into(), today.days_until(r.election_day).to_string())],
                    );
                }
            }
            InterruptWhen::SponsoredVote { days } => {
                let soon = today.add_days(*days as u32);
                for p in state.policy.instances.iter().filter(|p| {
                    p.sponsor == Some(me)
                        && p.status == crate::policy::PolicyStatus::UnderConsideration
                }) {
                    if let Some(on) = p.next_stage_on.filter(|d| *d <= soon) {
                        add(
                            format!("{}:{}", p.id.0, p.stage),
                            vec![
                                ("policy".into(), p.id.0.to_string()),
                                ("days".into(), today.days_until(on).to_string()),
                            ],
                        );
                    }
                }
            }
            InterruptWhen::ArcStage { material, standing } => {
                // The moments of a run that are the player's to meet
                // (DEC-102 clause 7), by the kind of arc. Keyed by run and
                // moment: one that comes during the skip is new; what was
                // so as it began is not.
                let focus = pl.focus();
                let lead = state.narrative.chapter.as_ref().and_then(|c| c.lead);
                let args = |template: &str, stage: &str, run: u32| {
                    vec![
                        ("arc".into(), template.to_string()),
                        ("stage".into(), stage.to_string()),
                        ("run".into(), run.to_string()),
                    ]
                };
                for run in state.arcs.runs.iter().filter(|r| focus.contains(&r.at)) {
                    let Some(def) = content.arc(&run.template) else {
                        continue;
                    };
                    let Some(stage) = def.stage(&run.stage) else {
                        continue;
                    };
                    // A hidden stage is not the player's to know of.
                    if stage.hidden {
                        continue;
                    }
                    let rule = if def.standing.is_some() {
                        standing
                    } else {
                        material
                    };
                    if rule.raised {
                        add(
                            format!("{}:+raised", run.id.0),
                            args(&run.template, &run.stage, run.id.0),
                        );
                    }
                    let listed = match rule.stages {
                        ArcStopStages::None => false,
                        ArcStopStages::Turn => stage.climax,
                        ArcStopStages::Every => true,
                    };
                    if !listed {
                        continue;
                    }
                    let acts = can_act(state, content, run, stage);
                    let theirs = !rule.lead_or_actor || lead == Some(run.id.0) || acts;
                    if theirs && (rule.idle || acts) {
                        add(
                            format!("{}:{}", run.id.0, run.stage),
                            args(&run.template, &run.stage, run.id.0),
                        );
                    }
                }
                // An exit has nothing for the player to do.
                for p in state.arcs.past.iter().filter(|p| focus.contains(&p.at)) {
                    let Some(def) = content.arc(&p.template) else {
                        continue;
                    };
                    let rule = if def.standing.is_some() {
                        standing
                    } else {
                        material
                    };
                    if rule.idle && rule.stages == ArcStopStages::Every {
                        add(
                            format!("{}:{}", p.id.0, p.exit),
                            args(&p.template, &p.exit, p.id.0),
                        );
                    }
                }
            }
            InterruptWhen::RequestDue {
                days,
                offers,
                big_offers,
            } => {
                let soon = today.add_days(*days as u32);
                // A request raised by someone's goal (DEC-032), or an
                // arc's decision beat.
                for d in state
                    .narrative
                    .pending()
                    .filter(|d| (d.goal.is_some() || d.arc.is_some()) && d.deadline <= soon)
                {
                    add(
                        d.id.0.to_string(),
                        vec![
                            ("decision".into(), d.id.0.to_string()),
                            ("template".into(), d.template.clone()),
                        ],
                    );
                }
                // Asks and promises the player accepted, falling due (DEC-097
                // §2), through the asks' read API. With `offers`, an ask
                // still on offer stops the skip too, as its last day to
                // answer nears: the stand-in makes no promises for the
                // player (DEC-102 clause 7). Without, offers do not stop a
                // skip: left unanswered, they lapse as declined. With
                // `big_offers`, only a big ask on offer stops it.
                for a in state
                    .asks
                    .due_within(today, *days as u32)
                    .into_iter()
                    .filter(|a| {
                        a.accepted() || (a.offered() && (*offers || (*big_offers && a.big)))
                    })
                {
                    // An offer and the promise it becomes are two stops.
                    let kind = if a.offered() { "offer" } else { "ask" };
                    add(
                        format!("{kind}:{}", a.id.0),
                        vec![
                            ("ask".into(), a.id.0.to_string()),
                            ("template".into(), a.template.clone()),
                            ("status".into(), a.status.key().into()),
                        ],
                    );
                }
            }
            InterruptWhen::Status => {
                let k = match pl.status {
                    crate::player::RunStatus::Active => None,
                    crate::player::RunStatus::Imprisoned { .. } => Some("imprisoned"),
                    crate::player::RunStatus::Ended { .. } => Some("ended"),
                };
                if let Some(k) = k {
                    add(k.into(), vec![("status".into(), k.into())]);
                }
            }
        }
    }
    out
}

/// Start a skip to `target` (it must be offered now).
pub fn start(
    state: &crate::State,
    content: &ContentBundle,
    target: SkipTargetKind,
) -> Option<SkipRun> {
    let t = targets(state, content)
        .into_iter()
        .find(|t| t.target == target)?;
    let mut seen: Vec<String> = interrupt_keys(state, content)
        .into_iter()
        .map(|(_, k, _)| k)
        .chain(exchange_keys(state, content).into_iter().map(|x| x.0))
        .collect();
    seen.stable_sort();
    seen.dedup();
    Some(SkipRun {
        target,
        until: t.until,
        start: snapshot(state, content),
        turns: 0,
        seen,
        cursor: state.events.iter().last().map_or(0, |e| e.id.0 + 1),
        items: Vec::new(),
        crises: Some(home_crises(state)),
        events: Vec::new(),
    })
}

/// The kinds of crisis live in the player's home town, in registry order.
fn home_crises(state: &crate::State) -> Vec<String> {
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    state
        .politics
        .characters
        .towns
        .get(pl.home().index())
        .map(|t| t.crises.iter().map(|c| c.kind.clone()).collect())
        .unwrap_or_default()
}

/// An exchange scene on offer (DEC-112; DEC-102 clause 7): a key for each,
/// with the arguments its message reads. A skip stops when one opens, and
/// the stand-in never plays one. (Built in until the act flow has a
/// data-driven interrupt for an arc's stage.)
fn exchange_keys(
    state: &crate::State,
    content: &ContentBundle,
) -> Vec<(String, Vec<(String, String)>)> {
    crate::arcs::exchange::view::open_scenes(state, content)
        .into_iter()
        .map(|(run, beat, _)| {
            let last = state
                .arcs
                .run(run)
                .and_then(crate::arcs::exchange::last_day)
                .map(|d| d.calendar());
            let mut args = vec![
                ("run".to_string(), run.0.to_string()),
                ("beat".to_string(), beat.key()),
            ];
            if let Some(c) = last {
                args.push(("last_day".into(), c.day.to_string()));
                args.push(("last_month_key".into(), format!("month-{}", c.month)));
            }
            (format!("interrupt.exchange:{}.{}", run.0, beat.key()), args)
        })
        .collect()
}

/// The first interrupt that newly holds, as a stop (and every key now so
/// is marked seen).
pub fn check_interrupts(
    run: &mut SkipRun,
    state: &crate::State,
    content: &ContentBundle,
) -> Option<SkipStop> {
    let mut fired: Option<SkipStop> = None;
    for (k, args) in exchange_keys(state, content) {
        if let Err(at) = run.seen.binary_search(&k) {
            run.seen.insert(at, k);
            if fired.is_none() {
                fired = Some(SkipStop::Interrupted {
                    interrupt: "interrupt.exchange".into(),
                    key: "exchange-interrupt".into(),
                    args,
                });
            }
        }
    }
    for (i, k, args) in interrupt_keys(state, content) {
        if run.seen.binary_search(&k).is_ok() {
            continue;
        }
        if fired.is_none()
            && let Some(def) = content.act_flow.interrupts.get(i)
        {
            fired = Some(SkipStop::Interrupted {
                interrupt: def.id.clone(),
                key: def.key.clone(),
                args,
            });
        }
        if let Err(at) = run.seen.binary_search(&k) {
            run.seen.insert(at, k);
        }
    }
    fired
}

/// One of the player's choices that the coming turn would settle without
/// them (`act_flow.hand_back`): its kind (`election_night`, `decision`,
/// `promise`, `offer`, `own_vote`), a key naming it with its date, and the
/// arguments its message reads.
#[derive(Clone, Debug, PartialEq)]
pub struct HandBack {
    pub kind: &'static str,
    pub key: String,
    pub args: Vec<(String, String)>,
}

/// What a skip hands back before it plays a turn (DEC-102 clause 7; the
/// 2026-12-15 playtest): what the turn about to be played would settle
/// without the player, in the order a stop names them. Election night
/// first: a skip never plays it.
pub fn hand_back(state: &crate::State, content: &ContentBundle) -> Vec<HandBack> {
    let rules = &content.act_flow.hand_back;
    let Some(pl) = state.player.as_ref() else {
        return Vec::new();
    };
    let me = pl.politician;
    let today = state.calendar.date;
    // The last day the coming turn plays (`Engine::end_one_turn`).
    let until = today.add_days(crate::characters::routines::turn_days(state, content));
    let mut out = Vec::new();
    if rules.election_night {
        let focus = pl.focus();
        if let Some(r) = state
            .politics
            .elections
            .races
            .iter()
            .filter(|r| r.election_day <= until)
            .filter(|r| {
                r.candidates.iter().any(|c| c.politician == me) || focus.contains(&r.seat.at())
            })
            .min_by_key(|r| r.election_day)
        {
            out.push(HandBack {
                kind: "election_night",
                key: format!("election:{}", r.election_day.0),
                args: vec![("days".into(), today.days_until(r.election_day).to_string())],
            });
        }
    }
    if rules.decisions {
        for d in state.narrative.pending().filter(|d| d.deadline <= until) {
            out.push(HandBack {
                kind: "decision",
                key: format!("decision:{}", d.id.0),
                args: vec![
                    ("decision".into(), d.id.0.to_string()),
                    ("template".into(), d.template.clone()),
                ],
            });
        }
    }
    if rules.promises || rules.offers {
        for a in state
            .asks
            .open()
            .filter(|a| a.next_date().is_some_and(|d| d <= until))
        {
            let kind = if a.offered() { "offer" } else { "promise" };
            if (kind == "offer" && !rules.offers) || (kind == "promise" && !rules.promises) {
                continue;
            }
            out.push(HandBack {
                kind,
                key: format!("{kind}:{}", a.id.0),
                args: vec![
                    ("ask".into(), a.id.0.to_string()),
                    ("template".into(), a.template.clone()),
                ],
            });
        }
    }
    if rules.own_votes {
        for p in state.policy.instances.iter().filter(|p| {
            p.sponsor == Some(me)
                && p.status == crate::policy::PolicyStatus::UnderConsideration
                && p.next_stage_on.is_some_and(|d| d <= until)
                && !state.politics.declared_votes.contains_key(&(me.0, p.id.0))
        }) {
            out.push(HandBack {
                kind: "own_vote",
                key: format!("own_vote:{}:{}", p.id.0, p.stage),
                args: vec![("policy".into(), p.id.0.to_string())],
            });
        }
    }
    out
}

/// The stop for what a skip hands back before its next turn, if any:
/// election night always; anything else the first time (`handed`: the
/// keys handed back by earlier stops, kept on the act; what is no longer
/// due is dropped from it, what this stop hands back is added).
pub fn hand_back_stop(
    state: &crate::State,
    content: &ContentBundle,
    handed: &mut Vec<String>,
) -> Option<SkipStop> {
    let now = hand_back(state, content);
    handed.retain(|k| now.iter().any(|h| &h.key == k));
    let first = now
        .iter()
        .find(|h| h.kind == "election_night" || !handed.contains(&h.key))?
        .clone();
    let more = now.len().saturating_sub(1);
    for h in &now {
        if h.kind != "election_night" && !handed.contains(&h.key) {
            handed.push(h.key.clone());
        }
    }
    handed.stable_sort();
    let mut args = first.args;
    args.push(("more".into(), more.to_string()));
    Some(SkipStop::Interrupted {
        interrupt: format!("hand_back.{}", first.kind),
        key: format!("skip-hand-back-{}", first.kind.replace('_', "-")),
        args,
    })
}

/// A run that reads one turn's end (the night's recap, `crate::recap`):
/// what a skip's summary would say of it. Its target and date are unused.
pub fn night(state: &crate::State, content: &ContentBundle) -> SkipRun {
    SkipRun {
        target: SkipTargetKind::NextSession,
        until: state.calendar.date,
        start: snapshot(state, content),
        turns: 0,
        seen: Vec::new(),
        cursor: state.events.next_id().0,
        items: Vec::new(),
        crises: Some(home_crises(state)),
        events: Vec::new(),
    }
}

/// Read the turn's events into the summary.
pub fn observe(run: &mut SkipRun, state: &crate::State, content: &ContentBundle) {
    let Some(pl) = state.player.as_ref() else {
        return;
    };
    let me = pl.politician;
    let home = pl.home().0;
    let focus = pl.focus();
    // A stage the player may know of (a hidden one is not theirs to know).
    let shown = |template: &str, stage: &str| {
        content
            .arc(template)
            .and_then(|d| d.stage(stage))
            .is_some_and(|s| !s.hidden)
    };
    // A story's raising, once it is in the open: one still in a hidden stage,
    // or that ended in one, is not told.
    let in_the_open = |arc: u32, template: &str| {
        let id = crate::arcs::ArcId(arc);
        let stage = state.arcs.run(id).map(|r| r.stage.as_str()).or_else(|| {
            let past = state.arcs.past.iter().find(|p| p.id == id);
            past.map(|p| p.exit.as_str())
        });
        stage.is_some_and(|s| shown(template, s))
    };
    // An ending in a hidden stage is told to who knew of the scheme.
    let ending_known = |template: &str, exit: &str, at: crate::world::Jurisdiction| {
        shown(template, exit)
            || content.arc(template).is_some_and(|d| {
                crate::arcs::scheme::plans_level(state, d, at)
                    >= crate::player::knowledge::Level::Known
            })
    };
    let cursor = run.cursor;
    let mut last = cursor;
    let mine = |policy: u32| {
        state
            .policy
            .instances
            .get(policy as usize)
            .is_some_and(|p| p.sponsor == Some(me))
    };
    for ev in state.events.iter().filter(|e| e.id.0 >= cursor) {
        last = ev.id.0 + 1;
        use crate::events::EventKind as K;
        let item = match &ev.kind {
            K::RaceDecided {
                player_ran: true,
                player_won,
                post: Some(post),
                ..
            } => Some(SummaryItem::Election {
                post: *post,
                won: *player_won,
            }),
            K::PolicyEnacted {
                policy,
                municipality,
                ..
            } if *municipality == home => Some(SummaryItem::LawEnacted {
                policy: *policy,
                mine: state
                    .policy
                    .instances
                    .get(*policy as usize)
                    .is_some_and(|p| p.sponsor == Some(me)),
            }),
            K::PolicyFailed { policy, .. } if mine(*policy) => {
                Some(SummaryItem::BillFailed { policy: *policy })
            }
            K::DecisionResolved {
                decision,
                template,
                by_default: true,
                ..
            } => Some(SummaryItem::Defaulted {
                decision: *decision,
                template: template.clone(),
            }),
            K::ScandalBroke {
                scandal,
                politician,
                kind,
                ..
            } if *politician == me.0 => Some(SummaryItem::Scandal {
                scandal: *scandal,
                kind: kind.clone(),
            }),
            K::ChapterBegan { index, kind } => Some(SummaryItem::Chapter {
                index: *index,
                kind: kind.clone(),
            }),
            K::Disaster {
                municipality,
                hazard,
                ..
            } if *municipality == home => Some(SummaryItem::Disaster {
                hazard: format!("{hazard:?}").to_lowercase(),
            }),
            K::PlantClosure {
                municipality,
                sector,
                jobs,
                ..
            } if *municipality == home => Some(SummaryItem::PlantClosure {
                sector: sector.clone(),
                jobs: *jobs,
            }),
            K::PolicyExpired {
                policy,
                municipality,
            } if *municipality == home => Some(SummaryItem::LawEnded {
                policy: *policy,
                reason: "expired".into(),
            }),
            K::PolicyWithdrawn { policy, .. } if mine(*policy) => {
                Some(SummaryItem::BillWithdrawn { policy: *policy })
            }
            K::AskOffered { ask, template, .. } => Some(SummaryItem::AskOffered {
                ask: *ask,
                template: template.clone(),
            }),
            K::AskResolved {
                ask,
                template,
                outcome,
                ..
            } => Some(SummaryItem::AskResolved {
                ask: *ask,
                template: template.clone(),
                outcome: outcome.clone(),
            }),
            K::PlayerDeselected => Some(SummaryItem::Deselected),
            K::NominationRefused {
                post,
                reason,
                nominee,
                standing,
                min_standing,
                instead,
            } => Some(SummaryItem::NotNominated {
                post: *post,
                reason: reason.clone(),
                nominee: *nominee,
                standing: *standing,
                min_standing: *min_standing,
                instead: *instead,
            }),
            K::CaseOpened { case, politician } if *politician == me.0 => Some(SummaryItem::Case {
                case: *case,
                stage: "investigation".into(),
            }),
            K::CaseDeveloped {
                case,
                politician,
                stage,
            } if *politician == me.0 => Some(SummaryItem::Case {
                case: *case,
                stage: stage.clone(),
            }),
            K::PlayerImprisoned { years, .. } => Some(SummaryItem::Imprisoned { years: *years }),
            K::PlayerReleased => Some(SummaryItem::Released),
            K::RumourSpread { rumour, politician } if *politician == me.0 => {
                Some(SummaryItem::Rumour { rumour: *rumour })
            }
            K::GlobalRecessionBegan { .. } => Some(SummaryItem::Recession { began: true }),
            K::GlobalRecoveryBegan => Some(SummaryItem::Recession { began: false }),
            K::ProposalOpened {
                proposal,
                family,
                at,
            } if *at == crate::world::Jurisdiction::town(pl.home()) => {
                Some(SummaryItem::Proposal {
                    proposal: *proposal,
                    family: family.clone(),
                    opened: true,
                })
            }
            K::ProposalLapsed {
                proposal,
                family,
                at,
            } if *at == crate::world::Jurisdiction::town(pl.home()) => {
                Some(SummaryItem::Proposal {
                    proposal: *proposal,
                    family: family.clone(),
                    opened: false,
                })
            }
            K::RivalChanged {
                rival, was, why, ..
            } => Some(SummaryItem::RivalChanged {
                rival: *rival,
                was: *was,
                why: why.clone(),
            }),
            K::ArcRaised { arc, template, at }
                if focus.contains(at) && in_the_open(*arc, template) =>
            {
                Some(SummaryItem::Arc {
                    run: *arc,
                    template: template.clone(),
                    stage: String::new(),
                    step: "raised".into(),
                })
            }
            K::ArcStage {
                arc,
                template,
                stage,
                at,
                ..
            } if focus.contains(at) && shown(template, stage) => Some(SummaryItem::Arc {
                run: *arc,
                template: template.clone(),
                stage: stage.clone(),
                step: "stage".into(),
            }),
            K::ArcEnded {
                arc,
                template,
                exit,
                at,
                ..
            } if focus.contains(at) && ending_known(template, exit, *at) => {
                Some(SummaryItem::Arc {
                    run: *arc,
                    template: template.clone(),
                    stage: exit.clone(),
                    step: "ended".into(),
                })
            }
            K::PlantThreatened {
                municipality,
                plant,
                jobs,
                closes_on,
                ..
            } if town_in_focus(state, &focus, *municipality) => Some(SummaryItem::PlantNotice {
                plant: *plant,
                jobs: *jobs,
                closes_on: *closes_on,
            }),
            _ => None,
        };
        if let Some(i) = item {
            if i.keeps_event() {
                run.events.push(ev.id.0);
            }
            push(run, i);
        }
    }
    run.cursor = last;
    // Crises have no event: compare the town's live ones with the last look.
    let now = home_crises(state);
    let before = run.crises.take().unwrap_or_else(|| now.clone());
    for k in now.iter().filter(|k| !before.contains(k)) {
        push(
            run,
            SummaryItem::Crisis {
                kind: k.clone(),
                began: true,
            },
        );
    }
    for k in before.into_iter().filter(|k| !now.contains(k)) {
        push(
            run,
            SummaryItem::Crisis {
                kind: k,
                began: false,
            },
        );
    }
    run.crises = Some(now);
}

/// Add an item, keeping the newest `ITEMS_CAP` (chapters go first).
/// An item that keeps its event has it pushed to `run.events` first.
pub fn push(run: &mut SkipRun, item: SummaryItem) {
    run.items.push(item);
    while run.items.len() > ITEMS_CAP {
        let i = run
            .items
            .iter()
            .position(|x| matches!(x, SummaryItem::Chapter { .. }))
            .unwrap_or(0);
        // The first item to keep an event goes with the first event, if
        // it had one.
        if run.items.remove(i).keeps_event()
            && run.items.iter().filter(|x| x.keeps_event()).count() < run.events.len()
        {
            run.events.remove(0);
        }
    }
}

/// Close a skip into its summary.
pub fn finish(
    run: SkipRun,
    state: &crate::State,
    content: &ContentBundle,
    stop: SkipStop,
) -> SkipSummary {
    SkipSummary {
        target: run.target,
        end: snapshot(state, content),
        start: run.start,
        turns: run.turns,
        stop,
        items: run.items,
        events: run.events,
    }
}
