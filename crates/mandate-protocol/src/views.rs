//! View models: read-only, per-screen projections of simulation state
//! (OVERVIEW §4.5). Text is never prose: events carry Fluent keys and args.

use mandate_sim::Engine;
use mandate_sim::economy::plants::ReviewOutcome;
use mandate_sim::events::{DomainEvent, EventKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DateView {
    pub day_number: u32,
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

impl DateView {
    pub fn of(d: mandate_core::SimDate) -> Self {
        let c = d.calendar();
        DateView {
            day_number: d.0,
            year: c.year,
            month: c.month,
            day: c.day,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RegionView {
    pub id: u32,
    pub name: String,
    pub population: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EventView {
    pub id: u32,
    pub date: DateView,
    /// Fluent message key, e.g. `event-year-began`.
    pub text_key: String,
    pub args: BTreeMap<String, String>,
    /// The event to ask "Why?" about (`QueryDto::Why`) where `id` is not
    /// one the log keeps for it: a story-so-far line (a fact) names the
    /// event it was recorded with, and an arc's stage its own event (note
    /// 24). Absent elsewhere (an overview line's `id` is its event) and
    /// once the log no longer keeps it.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OverviewView {
    /// The turn's first day.
    pub date: DateView,
    /// The day played (DEC-114, one date per turn): the bar shows it, with
    /// its weekday (`weekday-<mon…sun>`), and people's routines follow it.
    pub day: DateView,
    pub weekday_key: String,
    /// What the turn just played held (its calendar occasions, with their
    /// dates): the turn's passage tells them.
    pub passage: Vec<EventView>,
    /// What the turn just played changed because of the player
    /// (`crate::mark`): at most `PASSAGE_LINES`; left out when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub impact: Option<Vec<crate::mark::ImpactLineView>>,
    pub turn: u32,
    pub turn_days: u32,
    pub seed: String,
    pub content_hash: String,
    pub state_hash: String,
    pub total_population: f64,
    pub regions: Vec<RegionView>,
    pub recent_events: Vec<EventView>,
    pub economy: NationalView,
    /// The run's storyteller profile (DEC-033): id and Fluent name key.
    pub storyteller: String,
    pub storyteller_name_key: String,
    /// The act flow (DEC-012, DEC-006): over, and a skip in progress.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub act: Option<crate::ActStatusView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NationalView {
    pub unemployment: f64,
    pub inflation: f64,
    pub policy_rate: f64,
    pub gdp: f64,
    pub gdp_growth_annual: f64,
    pub debt_pct_gdp: f64,
    pub in_recession: bool,
    /// Monthly, oldest first (up to 10 years).
    pub unemployment_history: Vec<f64>,
    pub inflation_history: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CommandAppliedView {
    pub days_advanced: u32,
    pub overview: OverviewView,
    pub result: Option<crate::ActionResultView>,
    /// A skip's progress (`CommandDto::Skip`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub skip: Option<crate::SkipProgressView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LocaleView {
    pub lang: String,
    pub ftl: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiagnosticsView {
    pub engine_version: String,
    pub protocol_version: u32,
    pub systems: Vec<String>,
    pub event_count: u32,
    pub state_hash: String,
}

/// A plant's name parts, product and industry as Fluent arguments.
fn plant_args(engine: &Engine, plant: u32) -> Vec<(&'static str, String)> {
    mandate_sim::economy::plants::text_args(
        &engine.state().economy,
        engine.content(),
        mandate_sim::economy::plants::PlantId(plant),
    )
}

fn muni_name(engine: &Engine, m: u32) -> String {
    engine
        .state()
        .world
        .municipalities
        .get(m as usize)
        .map(|x| x.name.clone())
        .unwrap_or_default()
}

fn pol_name(engine: &Engine, p: u32) -> String {
    engine
        .state()
        .politics
        .get(mandate_sim::politics::PoliticianId(p))
        .map(|x| x.full_name())
        .unwrap_or_default()
}

fn char_name(engine: &Engine, c: u32) -> String {
    let st = engine.state();
    mandate_sim::characters::profile(
        &st.politics,
        &st.world,
        mandate_sim::characters::CharacterId(c),
    )
    .map(|p| p.full_name())
    .unwrap_or_default()
}

fn snake_debug<T: std::fmt::Debug>(v: &T) -> String {
    let s = format!("{v:?}");
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// A bill's name (`policy_key`) and its town. A bill drafted from a
/// policy-family proposal is named by the family ("Clean air at { $plant }"):
/// its slots' arguments come too, as the bill view gives them but ungated,
/// the record's (`proposals::family_record_args`), so every line that names
/// the bill (the log's, a paper's headline that retells it) renders whole.
/// The event's own arguments, put after, win a clash.
fn put_policy(put: &mut dyn FnMut(&str, String), engine: &Engine, policy: u32, municipality: u32) {
    let st = engine.state();
    let p = st.policy.instances.get(policy as usize);
    let record = p
        .map(|p| crate::proposals::family_record_args(engine, p))
        .unwrap_or_default();
    for (k, v) in &record {
        put(k, v.clone());
    }
    let key = p
        .and_then(|p| mandate_sim::policy::resolve(engine.content(), &st.policy, p))
        .map(|t| t.name_key.clone())
        .unwrap_or_default();
    // A family's law is titled by its proposal's names (`$plant`, `$hood`
    // in "Clean air at { $plant }"), as its bill view is. The log is never
    // gated (DEC-091): the title's knowledge-gated names only fill keys the
    // record left unset, so they never blank a name the record carries.
    if let Some((_, names)) = st
        .policy
        .instances
        .get(policy as usize)
        .and_then(|p| p.family.as_ref())
        .and_then(|d| st.policy.families.get(d.instance))
        .and_then(|i| crate::proposals::title(engine, i))
    {
        for (k, v) in names {
            if !record.iter().any(|(r, _)| *r == k) {
                put(&k, v);
            }
        }
    }
    put("policy_key", key);
    put("town", muni_name(engine, municipality));
}

/// An ask's or a promise's name key, by template id.
fn ask_name_key(engine: &Engine, template: &str) -> String {
    let c = engine.content();
    c.ask(template)
        .map(|t| t.name_key.clone())
        .or_else(|| c.promise(template).map(|t| t.name_key.clone()))
        .unwrap_or_default()
}

/// An arc event's line (DEC-109), until the arc view (task A3): a stage's
/// story so far (an exit's: how it ended), a story's headline, a cast
/// person's move, a visit's outcome; with the run's cast by role, the
/// facts recorded with the event, and its dates. Facts and keys only.
fn arc_event(e: &DomainEvent, engine: &Engine) -> Option<(String, BTreeMap<String, String>)> {
    use mandate_content::arcs::BeatKind;
    use mandate_sim::arcs::{ArcId, cast};
    let st = engine.state();
    let content = engine.content();
    let mut args: BTreeMap<String, String> = BTreeMap::new();
    let (arc, template, at, key) = match &e.kind {
        EventKind::ArcRaised { arc, template, at } => {
            let title = content.arc(template).map(|a| a.title_key.clone());
            args.insert("title_key".into(), title.unwrap_or_default());
            // The title names what the first stage names (the plant of
            // "the brook below { $plant }"): its facts, as the log keeps them.
            if let Some(EventKind::ArcStage { facts, .. }) = st
                .events
                .iter()
                .filter(|x| x.id > e.id)
                .map(|x| &x.kind)
                .find(|k| matches!(k, EventKind::ArcStage { arc: a, .. } if a == arc))
            {
                args.extend(facts.iter().cloned());
            }
            (*arc, template, *at, "event-arc-raised".to_string())
        }
        EventKind::ArcStage {
            arc,
            template,
            stage: id,
            at,
            facts,
        }
        | EventKind::ArcEnded {
            arc,
            template,
            exit: id,
            at,
            facts,
        } => {
            args.extend(facts.iter().cloned());
            let key = content.arc(template)?.stage(id)?.key.clone();
            (*arc, template, *at, key)
        }
        EventKind::ArcBeat {
            arc,
            template,
            stage,
            beat,
            at,
            kind,
            ok,
            facts,
        } => {
            args.extend(facts.iter().cloned());
            args.insert("ok".into(), if *ok { "yes" } else { "no" }.into());
            let b = content.arc(template)?.stage(stage)?.beat(beat)?;
            let key = match &b.kind {
                // The story as a sentence ("The paper ran …"): the headline
                // itself is the paper's, not a line of the chain.
                BeatKind::Press { headline_key } => {
                    args.insert("headline_key".into(), headline_key.clone());
                    "event-arc-press".into()
                }
                BeatKind::Move { line_key, .. } => line_key.clone(),
                BeatKind::Visit { outcome_key, .. } => outcome_key.clone(),
                BeatKind::Talk { with, .. } => {
                    args.insert("with_role".into(), with.clone());
                    "event-arc-talk".into()
                }
                _ => format!("event-arc-{kind}"),
            };
            (*arc, template, *at, key)
        }
        // An exchange scene (DEC-112), until its own view (task X2): how
        // it ended, in the scene's own words; a round, in the shared ones.
        EventKind::ArcExchangeEnded {
            arc,
            template,
            stage,
            beat,
            at,
            outcome,
            facts,
            ..
        } => {
            args.extend(facts.iter().cloned());
            args.insert("outcome".into(), outcome.clone());
            let b = content.arc(template)?.stage(stage)?.beat(beat)?;
            let BeatKind::Exchange(x) = &b.kind else {
                return None;
            };
            (*arc, template, *at, format!("{}-result-{outcome}", x.text))
        }
        EventKind::ArcExchange {
            arc,
            template,
            at,
            round,
            option,
            stood,
            room,
            strength,
            answered,
            ..
        } => {
            args.insert("round".into(), round.to_string());
            args.insert("stood".into(), if *stood { "yes" } else { "no" }.into());
            // How it landed (playtest 2026-12-15: a lost debate's rounds
            // all read "it stood").
            args.insert("room".into(), room.clone());
            args.insert("strength".into(), strength.clone());
            args.insert(
                "answered".into(),
                if *answered { "yes" } else { "no" }.into(),
            );
            let key = if option.is_empty() {
                "event-arc-exchange-unanswered"
            } else {
                "event-arc-exchange-round"
            };
            (*arc, template, *at, key.to_string())
        }
        _ => return None,
    };
    args.insert("place".into(), cast::jurisdiction_name(&st.world, at));
    let id = ArcId(arc);
    if let Some(c) = st.arcs.cast_of(id) {
        for (role, name) in cast::names(&st.politics, &st.world, c) {
            args.entry(role).or_insert(name);
        }
        // Whether each optional role is cast (`<role>_cast`).
        for (k, v) in cast::presence_of(engine.content(), template, c) {
            args.entry(k).or_insert(v);
        }
        // People with their role words (and only as the player knows them).
        let people: Vec<mandate_sim::narrative::CastEntry> = c
            .iter()
            .filter_map(|x| match x.actor {
                mandate_sim::arcs::ArcActor::Person { id } => {
                    Some(mandate_sim::narrative::CastEntry {
                        role: x.role.clone(),
                        actor: mandate_sim::narrative::Actor::Person { id },
                    })
                }
                _ => None,
            })
            .collect();
        for (k, v) in crate::narrative::cast_args(engine, &people) {
            args.insert(k, v);
        }
        if let Some(role) = args.get("with_role").cloned() {
            let name = args.get(&role).cloned().unwrap_or_default();
            args.insert("with".into(), name);
        }
    }
    // A beat's event carries no facts of its own: its run's dates.
    let began = st
        .arcs
        .run(id)
        .map(|r| r.began)
        .or_else(|| st.arcs.past.iter().find(|p| p.id == id).map(|p| p.began));
    if let Some(b) = began {
        let c = b.calendar();
        args.entry("day".into()).or_insert(c.day.to_string());
        args.entry("month_key".into())
            .or_insert(format!("month-{}", c.month));
        args.entry("year".into()).or_insert(c.year.to_string());
        let days = if e.date >= b { b.days_until(e.date) } else { 0 };
        args.entry("weeks".into()).or_insert((days / 7).to_string());
    }
    Some((key, args))
}

/// A day as Fluent arguments: `weekday_key`, `day`, `month_key`.
pub fn day_args(d: mandate_core::SimDate) -> [(&'static str, String); 3] {
    let c = d.calendar();
    [
        ("weekday_key", format!("weekday-{}", weekday(d))),
        ("day", c.day.to_string()),
        ("month_key", format!("month-{}", c.month)),
    ]
}

/// A day's weekday as content writes it (`mon` ... `sun`).
pub fn weekday(d: mandate_core::SimDate) -> &'static str {
    mandate_content::routines::RoutineDay::of(d).key()
}

pub fn event_view(e: &DomainEvent, engine: &Engine) -> EventView {
    if let Some((text_key, args)) = arc_event(e, engine) {
        return EventView {
            id: e.id.0,
            date: DateView::of(e.date),
            text_key,
            args,
            event: None,
        };
    }
    let mut args = BTreeMap::new();
    let mut put = |k: &str, v: String| {
        args.insert(k.to_string(), v);
    };
    let key = match &e.kind {
        EventKind::GameStarted { seed } => {
            put("seed", seed.to_string());
            "event-game-started"
        }
        EventKind::HistoryBegan { year } => {
            put("year", year.to_string());
            "event-history-began"
        }
        EventKind::YearBegan { year } => {
            put("year", year.to_string());
            "event-year-began"
        }
        EventKind::TurnEnded { turn } => {
            put("turn", turn.to_string());
            "event-turn-ended"
        }
        // A calendar occasion (DEC-114), with its date and part.
        EventKind::CalendarEvent {
            municipality,
            name_key,
            on,
            part,
            attended,
            missed,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put("event_key", name_key.clone());
            for (k, v) in day_args(*on) {
                put(k, v);
            }
            if let Some(p) = part {
                put("part_key", format!("day-part-{}", p.replace('_', "-")));
            }
            match (part.is_some(), attended, missed) {
                (_, _, true) => "event-calendar-missed",
                (true, true, _) => "event-calendar-attended",
                (true, false, _) => "event-calendar-held",
                (false, _, _) => "event-calendar-reported",
            }
        }
        EventKind::GlobalRecessionBegan { depth_pct } => {
            put("depth", depth_pct.to_string());
            "event-global-recession"
        }
        EventKind::GlobalRecoveryBegan => "event-global-recovery",
        EventKind::CommodityShock {
            commodity,
            change_pct,
        } => {
            put(
                "commodity_key",
                format!(
                    "commodity-{}",
                    ["agriculture", "minerals", "energy"]
                        .get(*commodity as usize)
                        .copied()
                        .unwrap_or("energy")
                ),
            );
            put("change", change_pct.to_string());
            if *change_pct >= 0 {
                "event-commodity-spike"
            } else {
                "event-commodity-slump"
            }
        }
        EventKind::PlantClosure {
            municipality,
            sector,
            jobs,
            plant,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put(
                "sector_key",
                engine
                    .content()
                    .sector(sector)
                    .map(|d| d.name_key.clone())
                    .unwrap_or_default(),
            );
            put("jobs", jobs.to_string());
            // A named plant's closure names it (DEC-110); an older event,
            // or one of unnamed firms, reads as the sector's line.
            let named = plant.map(|p| plant_args(engine, p)).unwrap_or_default();
            let has_name = !named.is_empty();
            for (k, v) in named {
                put(k, v);
            }
            if has_name {
                "event-plant-closed"
            } else {
                "event-plant-closure"
            }
        }
        EventKind::PlantShortTime {
            municipality,
            plant,
            jobs,
            factor,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put("jobs", jobs.to_string());
            put("factor", factor.key().to_string());
            for (k, v) in plant_args(engine, *plant) {
                put(k, v);
            }
            "event-plant-short-time"
        }
        EventKind::PlantThreatened {
            municipality,
            plant,
            jobs,
            closes_on,
            factor,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put("jobs", jobs.to_string());
            put("factor", factor.key().to_string());
            let c = closes_on.calendar();
            put("month_key", format!("month-{}", c.month));
            put("year", c.year.to_string());
            for (k, v) in plant_args(engine, *plant) {
                put(k, v);
            }
            "event-plant-threatened"
        }
        EventKind::PlantReviewed {
            municipality,
            plant,
            jobs,
            months,
            demand_pct,
            line_pct,
            outcome,
            jobs_cut,
            factor,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put("jobs", jobs.to_string());
            put("months", months.to_string());
            put("demand", demand_pct.to_string());
            put("line", line_pct.to_string());
            put("cut", jobs_cut.to_string());
            put("factor", factor.key().to_string());
            for (k, v) in plant_args(engine, *plant) {
                put(k, v);
            }
            match (outcome, *jobs_cut > 0) {
                (ReviewOutcome::Notice, _) => "event-plant-reviewed-notice",
                (ReviewOutcome::FullTime, true) => "event-plant-reviewed-cut",
                (ReviewOutcome::FullTime, false) => "event-plant-reviewed-full",
            }
        }
        EventKind::PlantReprieved {
            municipality,
            plant,
            jobs,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put("jobs", jobs.to_string());
            for (k, v) in plant_args(engine, *plant) {
                put(k, v);
            }
            "event-plant-reprieved"
        }
        EventKind::PlantOpened {
            municipality,
            plant,
            jobs,
            reopened,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            put("jobs", jobs.to_string());
            for (k, v) in plant_args(engine, *plant) {
                put(k, v);
            }
            if *reopened {
                "event-plant-reopened"
            } else {
                "event-plant-opened"
            }
        }
        EventKind::IndustryShock {
            industry,
            market,
            change_pct,
        } => {
            put(
                "market_key",
                engine
                    .content()
                    .market(market)
                    .map(|d| d.name_key.clone())
                    .unwrap_or_default(),
            );
            put(
                "industry_key",
                engine
                    .content()
                    .industry(industry)
                    .map(|d| d.name_key.clone())
                    .unwrap_or_default(),
            );
            put("change", change_pct.abs().to_string());
            if *change_pct >= 0 {
                "event-industry-surge"
            } else {
                "event-industry-slump"
            }
        }
        EventKind::InterestRateMove { change_bp, rate_bp } => {
            put("rate", format!("{:.2}", *rate_bp as f64 / 100.0));
            if *change_bp >= 0 {
                "event-rate-rise"
            } else {
                "event-rate-cut"
            }
        }
        EventKind::Disaster {
            municipality,
            hazard,
            severity_pct,
        } => {
            put("town", muni_name(engine, *municipality));
            put("hazard_key", format!("hazard-{}", snake_debug(hazard)));
            put("severity", severity_pct.to_string());
            "event-disaster"
        }
        EventKind::HeatForecast {
            municipality,
            begins,
            days,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            let c = mandate_core::SimDate(*begins).calendar();
            put("day", c.day.to_string());
            put("month_key", format!("month-{}", c.month));
            put("days", days.to_string());
            "event-heat-forecast"
        }
        EventKind::PolicyIntroduced {
            policy,
            municipality,
            ..
        } => {
            put_policy(&mut put, engine, *policy, *municipality);
            "event-policy-introduced"
        }
        EventKind::PolicyEnacted {
            policy,
            municipality,
            yes,
            no,
            overrode_veto,
        } => {
            put_policy(&mut put, engine, *policy, *municipality);
            put("yes", yes.to_string());
            put("no", no.to_string());
            if *overrode_veto {
                for (k, v) in crate::narrative::power_args(engine, *municipality) {
                    put(k, v);
                }
                "event-policy-override"
            } else {
                "event-policy-enacted"
            }
        }
        EventKind::PolicyFailed {
            policy,
            municipality,
            vetoed,
            yes,
            no,
        } => {
            put_policy(&mut put, engine, *policy, *municipality);
            put("yes", yes.to_string());
            put("no", no.to_string());
            if *vetoed {
                for (k, v) in crate::narrative::power_args(engine, *municipality) {
                    put(k, v);
                }
                "event-policy-vetoed"
            } else {
                "event-policy-defeated"
            }
        }
        EventKind::PolicyExpired {
            policy,
            municipality,
        } => {
            put_policy(&mut put, engine, *policy, *municipality);
            "event-policy-expired"
        }
        EventKind::PolicyWithdrawn {
            policy,
            municipality,
        } => {
            put_policy(&mut put, engine, *policy, *municipality);
            "event-policy-withdrawn"
        }
        // A claim on a law, read against what it did (DEC-111 §4): who
        // made it by their part, never by name (the log is never gated).
        EventKind::ClaimScored {
            policy,
            claim,
            score,
        } => {
            let p = engine.state().policy.instances.get(*policy as usize);
            put_policy(
                &mut put,
                engine,
                *policy,
                p.map(|p| p.jurisdiction).unwrap_or_default(),
            );
            if let Some(c) = p
                .and_then(|p| p.claims.as_ref())
                .and_then(|c| c.get(*claim as usize))
            {
                put("role_key", format!("claim-role-{}", c.role.key()));
            }
            match score {
                mandate_sim::policy::claims::Score::Held => "event-claim-scored-held",
                mandate_sim::policy::claims::Score::Overstated => "event-claim-scored-overstated",
                mandate_sim::policy::claims::Score::Understated => "event-claim-scored-understated",
            }
        }
        EventKind::CampaignOpened { election_day } => {
            let d = election_day.calendar();
            put("day", d.day.to_string());
            put("month_key", format!("month-{}", d.month));
            put("year", d.year.to_string());
            "event-campaign-opened"
        }
        EventKind::PollsPublished { count } => {
            put("count", count.to_string());
            "event-polls-published"
        }
        EventKind::RaceDecided {
            municipality,
            mayor,
            winner,
            incumbent_defeated,
            player_won,
            player_ran,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            let name = engine
                .state()
                .politics
                .get(mandate_sim::politics::PoliticianId(*winner))
                .map(|p| p.full_name())
                .unwrap_or_default();
            put("name", name);
            match (*player_ran, *player_won, *mayor, *incumbent_defeated) {
                (true, true, true, _) => "event-player-elected-mayor",
                (true, true, false, _) => "event-player-elected",
                (true, false, _, _) => "event-player-defeated",
                (false, _, true, true) => "event-mayor-ousted",
                (false, _, true, false) => "event-mayor-elected",
                (false, _, false, true) => "event-councillor-ousted",
                (false, _, false, false) => "event-councillor-elected",
            }
        }
        EventKind::Recount {
            municipality,
            winner,
            stage,
            ..
        } => {
            put("town", muni_name(engine, *municipality));
            let name = engine
                .state()
                .politics
                .get(mandate_sim::politics::PoliticianId(*winner))
                .map(|p| p.full_name())
                .unwrap_or_default();
            put("name", name);
            match stage.as_str() {
                "asked" => "event-recount-asked",
                "confirmed" => "event-recount-confirmed",
                "overturned" => "event-recount-overturned",
                "dismissed" => "event-recount-dismissed",
                "ordered" => "event-recount-ordered",
                _ => "event-recount-rerun",
            }
        }
        EventKind::ElectionHeld { races } => {
            put("races", races.to_string());
            "event-election-held"
        }
        EventKind::PlayerDeselected => "event-player-deselected",
        EventKind::NominationRefused {
            post,
            reason,
            nominee,
            standing,
            min_standing,
            instead,
        } => crate::campaign::refusal_args(
            engine,
            *post,
            reason,
            *nominee,
            *standing,
            *min_standing,
            *instead,
            &mut args,
        ),
        EventKind::PrimaryHeld {
            post,
            how,
            holder,
            won,
            odds,
            share,
        } => {
            put("post_key", crate::post::post_dto(engine, *post).label_key);
            put("how_key", format!("primary-method-{how}"));
            put(
                "holder",
                crate::campaign::name_of(engine, mandate_sim::politics::PoliticianId(*holder)),
            );
            put("odds", odds.to_string());
            put("share", share.to_string());
            if *won {
                "event-primary-won"
            } else {
                "event-primary-lost"
            }
        }
        EventKind::DecisionOpened { template, .. } => {
            let t = engine.content().dilemma(template);
            put(
                "title_key",
                t.map(|t| t.title_key.clone()).unwrap_or_default(),
            );
            "event-decision-opened"
        }
        EventKind::DecisionResolved {
            template,
            by_default,
            ..
        } => {
            let t = engine.content().dilemma(template);
            put(
                "title_key",
                t.map(|t| t.title_key.clone()).unwrap_or_default(),
            );
            if *by_default {
                "event-decision-defaulted"
            } else {
                "event-decision-answered"
            }
        }
        EventKind::DecisionLapsed { template, .. } => {
            let t = engine.content().dilemma(template);
            put(
                "title_key",
                t.map(|t| t.title_key.clone()).unwrap_or_default(),
            );
            "event-decision-lapsed"
        }
        EventKind::ChapterBegan { kind, .. } => {
            put("kind_key", format!("chapter-kind-{kind}"));
            "event-chapter-began"
        }
        // A storyline's stage, in a log from before storylines were arcs
        // (save v27 and older): its run is gone, the plain line remains.
        EventKind::StorylineStage { .. } => "event-storyline-advanced",
        EventKind::StoryDevelopment { fact, .. } => {
            let st = engine.state();
            if let Some(f) = st.narrative.facts.iter().find(|f| f.id == *fact)
                && let Some(v) = crate::narrative::fact_event(engine, f)
            {
                return EventView {
                    id: e.id.0,
                    date: DateView::of(e.date),
                    text_key: v.text_key,
                    args: v.args,
                    event: None,
                };
            }
            "event-storyline-advanced"
        }
        EventKind::TrackWarning { track, .. } => {
            put("track_key", format!("track-{track}"));
            "event-track-warning"
        }
        EventKind::DirectorIntervention {
            lever,
            municipality,
        } => {
            put("lever", lever.clone());
            put("town", muni_name(engine, *municipality));
            "event-director-intervention"
        }
        EventKind::FactDiscoverable { .. } => "event-fact-discoverable",
        EventKind::ScandalBroke {
            politician,
            municipality,
            kind,
            ..
        } => {
            put("name", pol_name(engine, *politician));
            put("town", muni_name(engine, *municipality));
            put("fact_key", format!("fact-{}", kind.replace('_', "-")));
            "event-scandal-broke"
        }
        EventKind::CaseOpened { politician, .. } => {
            put("name", pol_name(engine, *politician));
            "event-case-opened"
        }
        EventKind::CaseDeveloped {
            politician, stage, ..
        } => {
            put("name", pol_name(engine, *politician));
            put("stage_key", format!("case-stage-{stage}"));
            "event-case-developed"
        }
        EventKind::PlayerImprisoned { years, until } => {
            put("years", years.to_string());
            put("year", until.calendar().year.to_string());
            "event-player-imprisoned"
        }
        EventKind::PlayerReleased => "event-player-released",
        EventKind::CareerEnded { reason } => {
            put("reason_key", format!("ending-{reason}"));
            "event-career-ended"
        }
        EventKind::RumourSpread { politician, .. } => {
            put("name", pol_name(engine, *politician));
            "event-rumour-spread"
        }
        EventKind::RumourCorrected { politician, .. } => {
            put("name", pol_name(engine, *politician));
            "event-rumour-corrected"
        }
        // The power broker (M6 note 27). A change of hands names them only
        // to a player who knows who runs the town (DEC-091).
        EventKind::BrokerChanged {
            municipality,
            broker,
            was,
        } => {
            put("town", muni_name(engine, *municipality));
            let known = mandate_sim::player::knowledge::knows(
                engine.state(),
                &mandate_sim::player::knowledge::Subject::Broker {
                    town: mandate_sim::world::MunicipalityId(*municipality),
                },
            ) >= mandate_sim::player::knowledge::Level::Known;
            if known {
                put("broker", char_name(engine, *broker));
                put("was", was.map(|w| char_name(engine, w)).unwrap_or_default());
                "event-broker-changed"
            } else {
                "event-broker-changed-unknown"
            }
        }
        // The player's rival changed (DEC-077 §1): who, whom they replace,
        // and the rule that names them.
        EventKind::RivalChanged {
            municipality,
            rival,
            was,
            why,
        } => {
            put("town", muni_name(engine, *municipality));
            put("rival", char_name(engine, *rival));
            put("why_key", format!("rival-why-{why}"));
            match was {
                Some(w) => {
                    put("was", char_name(engine, *w));
                    "event-rival-changed"
                }
                None => "event-rival-named",
            }
        }
        EventKind::BrokerDealt {
            politician,
            broker,
            municipality,
            opening,
            policy,
            misfired,
        } => {
            put("name", pol_name(engine, *politician));
            put("broker", char_name(engine, *broker));
            if let Some(p) = policy {
                put_policy(&mut put, engine, *p, *municipality);
            } else {
                put("town", muni_name(engine, *municipality));
            }
            match (opening.as_str(), misfired) {
                ("lobby", _) => "event-broker-dealt-lobby",
                ("favour", _) => "event-broker-dealt-favour",
                ("oppose", _) => "event-broker-dealt-oppose",
                (_, true) => "event-broker-dealt-expose-misfired",
                _ => "event-broker-dealt-expose",
            }
        }
        EventKind::BrokerFundedRival {
            broker,
            politician,
            against,
            municipality,
        } => {
            put("broker", char_name(engine, *broker));
            put("name", pol_name(engine, *politician));
            put("against", pol_name(engine, *against));
            put("town", muni_name(engine, *municipality));
            "event-broker-funded-rival"
        }
        // Asks and promises (DEC-097 §2); the full view is E7's `AskView`.
        EventKind::PlayerDeed { .. } => "event-player-deed",
        // An ask's name takes the ask's own arguments (who asked, where,
        // about which bill), so they travel with the line.
        EventKind::AskOffered { ask, template, .. } => {
            put("ask_key", ask_name_key(engine, template));
            crate::asks::outcome_args(engine, *ask, &mut args);
            "event-ask-offered"
        }
        EventKind::AskAccepted { ask, template, .. } => {
            put("ask_key", ask_name_key(engine, template));
            crate::asks::outcome_args(engine, *ask, &mut args);
            "event-ask-accepted"
        }
        EventKind::AskResolved {
            ask,
            template,
            outcome,
            ..
        } => {
            put("ask_key", ask_name_key(engine, template));
            put("outcome", outcome.clone());
            crate::asks::outcome_args(engine, *ask, &mut args);
            "event-ask-resolved"
        }
        // A fault (DEC-114): its name, its neighbourhood, and the fault the
        // queue set it against.
        EventKind::Fault {
            template,
            hood,
            stage,
            other,
            ..
        } => {
            let st = engine.state();
            let content = engine.content();
            let name = |kind: &str| {
                content
                    .fault(kind)
                    .map(|d| format!("{}name", d.text))
                    .unwrap_or_default()
            };
            let hood_name = |h: u32| {
                st.world
                    .neighborhoods
                    .get(h as usize)
                    .map(|n| n.name.clone())
                    .unwrap_or_default()
            };
            put("fault_key", name(template));
            put("hood", hood_name(*hood));
            let o = other.and_then(|o| st.upkeep.get(mandate_sim::upkeep::FaultId(o)));
            if let Some(o) = o {
                put("other_key", name(&o.kind));
                put("other_hood", hood_name(o.hood.0));
            }
            use mandate_sim::upkeep::FaultStage as S;
            match stage {
                S::Opened => "event-fault-opened",
                S::Expedited => "event-fault-expedited",
                S::Repairing if o.is_some() => "event-fault-repairing-ahead",
                S::Repairing => "event-fault-repairing",
                S::Delayed => "event-fault-delayed",
                S::Fixed => "event-fault-fixed",
            }
        }
        // A works project (DEC-099): its kind as a noun, its neighbourhood
        // and town, the law that builds it, and a stall's cause.
        EventKind::Works {
            kind,
            hood,
            at,
            policy,
            stage,
            cause,
            ..
        } => {
            let st = engine.state();
            put("kind_key", crate::mark::works_noun(kind));
            put(
                "hood",
                st.world
                    .neighborhoods
                    .get(*hood as usize)
                    .map(|n| n.name.clone())
                    .unwrap_or_default(),
            );
            put(
                "place",
                mandate_sim::arcs::cast::jurisdiction_name(&st.world, *at),
            );
            let key = st
                .policy
                .instances
                .get(*policy as usize)
                .and_then(|p| mandate_sim::policy::resolve(engine.content(), &st.policy, p))
                .map(|t| t.name_key.clone())
                .unwrap_or_default();
            // A family law's name takes its slots ("Clean air at { $plant }").
            if let Some(p) = st.policy.instances.get(*policy as usize) {
                for (k, v) in crate::proposals::family_record_args(engine, p) {
                    if k != "place" {
                        put(&k, v);
                    }
                }
            }
            put("policy_key", key);
            use mandate_sim::policy::works::{StallCause as C, WorksNews as N};
            match (stage, cause) {
                (N::Approved, _) => "event-works-approved",
                (N::Began, _) => "event-works-began",
                (N::Resumed, _) => "event-works-resumed",
                (N::Opened, _) => "event-works-opened",
                (N::Abandoned, _) => "event-works-abandoned",
                (N::Stalled, Some(C::FundingCut)) => "event-works-stalled-funding",
                (N::Stalled, Some(C::Repealed | C::Cancelled)) => "event-works-stalled-law",
                (N::Stalled, Some(C::ContractorFailed)) => "event-works-stalled-contractor",
                (N::Stalled, None) => "event-works-stalled",
            }
        }
        EventKind::RulesUpdated { to_engine, .. } => {
            put("version", to_engine.clone());
            "event-rules-updated"
        }
        // Policy families (DEC-092); their own views come with F3.
        EventKind::ProposalOpened { family, .. } => {
            put("family", family.clone());
            "event-proposal-opened"
        }
        EventKind::ProposalLapsed { family, .. } => {
            put("family", family.clone());
            "event-proposal-lapsed"
        }
        // An arc's events have their own lines (`arc_event`); one whose
        // template an update removed has only this.
        EventKind::ArcRaised { .. }
        | EventKind::ArcStage { .. }
        | EventKind::ArcBeat { .. }
        | EventKind::ArcExchange { .. }
        | EventKind::ArcExchangeEnded { .. }
        | EventKind::ArcEnded { .. } => "event-arc-raised",
        // A treasury's news (DEC-115): the place, the step and its sizes;
        // the client words it. Who took over names the constitution's post.
        EventKind::Fiscal {
            at,
            news,
            step,
            debt_pct,
            rate_pct,
            cut_pct,
            gap_pct,
            size_pct,
            tipped,
            removed,
        } => {
            use mandate_sim::finance::FiscalNews;
            let st = engine.state();
            put(
                "place",
                mandate_sim::arcs::cast::jurisdiction_name(&st.world, *at),
            );
            put("debt", debt_pct.to_string());
            put("rate", rate_pct.to_string());
            put("cut", cut_pct.to_string());
            put("gap", gap_pct.to_string());
            put("size", size_pct.to_string());
            put("tipped", if *tipped { "yes" } else { "no" }.into());
            put("removed", removed.len().to_string());
            // Fluent selects on words: whether each part is there at all.
            let any = |n: u32| if n > 0 { "yes" } else { "no" }.to_string();
            put("rate_any", any(*rate_pct));
            put("cut_any", any(*cut_pct));
            put("gap_any", any(*gap_pct));
            put("removed_any", any(removed.len() as u32));
            let by = engine
                .content()
                .constitutions
                .get(&st.meta.constitution)
                .and_then(|c| {
                    let x = c.tier(at.tier())?.insolvency.as_ref()?;
                    c.post(&x.administrator)
                        .map(|(_, p)| p.name_key().to_string())
                })
                .unwrap_or_default();
            put("by_key", by);
            match news {
                FiscalNews::Budget => "event-fiscal-budget",
                FiscalNews::Step => match step {
                    mandate_content::FiscalStep::Sound => "event-fiscal-step-sound",
                    mandate_content::FiscalStep::Underfunded => "event-fiscal-step-underfunded",
                    mandate_content::FiscalStep::RatesUp => "event-fiscal-step-rates_up",
                    mandate_content::FiscalStep::ServicesCut => "event-fiscal-step-services_cut",
                    mandate_content::FiscalStep::Borrowing => "event-fiscal-step-borrowing",
                    mandate_content::FiscalStep::Lenders => "event-fiscal-step-lenders",
                    mandate_content::FiscalStep::Hole => "event-fiscal-step-hole",
                    mandate_content::FiscalStep::Administered => "event-fiscal-administered",
                },
                FiscalNews::Shock => "event-fiscal-shock",
                FiscalNews::Sale => "event-fiscal-sale",
                FiscalNews::Bailout => "event-fiscal-bailout",
                FiscalNews::Administered => "event-fiscal-administered",
                FiscalNews::Missing => "event-fiscal-missing",
                FiscalNews::Inquiry => "event-fiscal-inquiry",
                FiscalNews::Taken => "event-fiscal-taken",
                FiscalNews::Error => "event-fiscal-error",
                FiscalNews::Recovered => "event-fiscal-recovered",
            }
        }
        EventKind::NationalBudget {
            year,
            balance,
            debt_pct_gdp,
        } => {
            put("year", year.to_string());
            put("balance", balance.to_string());
            put("debt", debt_pct_gdp.to_string());
            if *balance >= 0 {
                "event-budget-surplus"
            } else {
                "event-budget-deficit"
            }
        }
    };
    EventView {
        id: e.id.0,
        date: DateView::of(e.date),
        text_key: key.into(),
        args,
        event: None,
    }
}

/// Whether the overview's recent events list an event of this kind: news,
/// not the turn's bookkeeping, the director's levers or the player's own
/// deeds.
fn listed(kind: &EventKind) -> bool {
    !matches!(
        kind,
        EventKind::TurnEnded { .. }
            | EventKind::YearBegan { .. }
            // The director's levers are logged, not news (diagnostics).
            | EventKind::DirectorIntervention { .. }
            | EventKind::FactDiscoverable { .. }
            // What the player did is in their action log.
            | EventKind::PlayerDeed { .. }
            // An arc's first stage tells of its raising.
            | EventKind::ArcRaised { .. }
    ) && !matches!(kind, EventKind::ArcBeat { kind, .. }
        if kind != "press" && kind != "move")
        // A scene's rounds are in its own view; its result is news.
        && !matches!(kind, EventKind::ArcExchange { .. })
}

/// The storyteller's spotlight on an event the list shows itself (news of
/// the town: a `StoryDevelopment` of a `TownEvent`). It reads as that
/// event (`event_view`), so listing both says the event twice: the event's
/// own line stays, at its own date, and the spotlight is not listed (the
/// Why chain says it once the same way, `why::reads_as`).
fn spotlight_of_a_listed_event(engine: &Engine, kind: &EventKind) -> bool {
    let EventKind::StoryDevelopment { fact, .. } = kind else {
        return false;
    };
    let s = engine.state();
    match s
        .narrative
        .facts
        .iter()
        .find(|f| f.id == *fact)
        .map(|f| &f.kind)
    {
        Some(mandate_sim::narrative::FactKind::TownEvent { event }) => {
            s.events.get(*event).is_some_and(|x| listed(&x.kind))
        }
        _ => false,
    }
}

pub fn overview(engine: &Engine) -> OverviewView {
    let s = engine.state();
    let recent_events = s
        .events
        .iter()
        .rev()
        .filter(|e| {
            listed(&e.kind)
                && !spotlight_of_a_listed_event(engine, &e.kind)
                // A storyline's hidden stage is not theirs to read.
                && crate::arcs::event_known(engine, e)
        })
        .take(15)
        .map(|e| event_view(e, engine))
        .collect();
    let hash = engine.state_hash();
    let n = &s.economy.national;
    let debt = s
        .finance
        .national
        .as_ref()
        .map(|t| t.debt.units() as f64)
        .unwrap_or(0.0);
    let profile = s.narrative.profile(engine.content());
    let (day, weekday_key) = crate::calendar::day_played(engine);
    OverviewView {
        day,
        weekday_key,
        passage: crate::calendar::passage(engine),
        impact: Some(crate::mark::passage_impact(engine)).filter(|v| !v.is_empty()),
        act: s.player.as_ref().map(|_| crate::act_status(engine)),
        storyteller: profile.map(|p| p.id.clone()).unwrap_or_default(),
        storyteller_name_key: profile.map(|p| p.name_key.clone()).unwrap_or_default(),
        date: DateView::of(s.calendar.date),
        turn: s.calendar.turn,
        turn_days: engine.turn_days(),
        seed: s.meta.seed.to_string(),
        content_hash: s.meta.content_hash.chars().take(12).collect(),
        state_hash: hash.chars().take(16).collect(),
        total_population: s.population.total() as f64,
        regions: s
            .world
            .regions
            .iter()
            .map(|r| RegionView {
                id: r.id.0,
                name: r.name.clone(),
                population: s.population.region_total(&s.world, r.id) as f64,
            })
            .collect(),
        recent_events,
        economy: NationalView {
            unemployment: n.unemployment,
            inflation: n.inflation,
            policy_rate: n.policy_rate,
            gdp: n.gdp,
            gdp_growth_annual: n.gdp_growth * 12.0,
            debt_pct_gdp: if n.gdp > 0.0 { debt / n.gdp } else { 0.0 },
            in_recession: s.economy.global.recession.is_some(),
            unemployment_history: n
                .history
                .iter()
                .rev()
                .take(120)
                .rev()
                .map(|h| h.unemployment as f64)
                .collect(),
            inflation_history: n
                .history
                .iter()
                .rev()
                .take(120)
                .rev()
                .map(|h| h.inflation as f64)
                .collect(),
        },
    }
}

pub fn diagnostics(engine: &Engine) -> DiagnosticsView {
    DiagnosticsView {
        engine_version: mandate_core::ENGINE_VERSION.to_string(),
        protocol_version: crate::PROTOCOL_VERSION,
        systems: engine
            .system_names()
            .iter()
            .map(|s| s.to_string())
            .collect(),
        event_count: engine.state().events.len() as u32,
        state_hash: engine.state_hash(),
    }
}
