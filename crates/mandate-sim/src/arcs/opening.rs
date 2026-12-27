//! Arriving into an opening (DEC-101 §2 and §3; STAGED_ARCS §6.6; task
//! A8): the frame, and the start of play on the opening the draft chose.
//!
//! An opening is a town, an arc template and how far the world was
//! advanced before the draft found it ([`OpeningChoice`]). Play begins
//! there by one rule, for the real game, its replays and every fork of the
//! audition alike ([`open`]):
//!
//! 1. the world is advanced `months_ahead` steps of
//!    [`super::audition::SCAN_STEP_DAYS`] with nobody playing (the
//!    audition's forward scan: the same days, the same draws);
//! 2. the frame ([`arrive`]): the player is seated afresh in the town by
//!    the start rule (`player::start`), in the seat for the district the
//!    frame names (`frame.post.seat_for`), and the arcs are asked to raise
//!    the template's run there ([`Effect::OpenArc`]);
//! 3. one day is stepped, on which the arcs raise it as their weekly step
//!    would, its first stage entered and its beats offered: the beats are
//!    on offer on turn 1 (the first-beat guarantee, [`first_beat`]).
//!
//! None of it is a command: the command log is empty after it, and a run
//! file records the choice (`mandate-save`'s `NewGameSetup::opening`), not
//! the days.
//!
//! What a frame leaves behind of the world before it: runs of the arcs in
//! jurisdictions the player no longer follows end without a word (nobody
//! played them), and the decisions and asks they had opened with them.

use super::audition::SCAN_STEP_DAYS;
use super::{ArcActor, ArcId, ArcRun, beats, cast};
use crate::condition::Args;
use crate::politics::Post;
use crate::scheduler::{Effect, Request};
use crate::spine::{Cause, PlayerAct};
use crate::state::State;
use crate::world::{Area, Jurisdiction, MunicipalityId, NeighborhoodId};
use crate::{Command, Engine};
use mandate_content::ContentBundle;
use mandate_content::arcs::ArcDef;
use serde::{Deserialize, Serialize};

/// The opening a new game starts on (the draft's choice; part of the run
/// file, so the same seed and choice give the same game).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpeningChoice {
    /// Steps of `SCAN_STEP_DAYS` the world is advanced first.
    pub months_ahead: u32,
    /// The municipality's id.
    pub town: u32,
    pub template: String,
}

/// What the frame did, read as play begins: day-0 facts.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrival {
    /// The opening's run (none: it could not be raised).
    pub run: Option<ArcId>,
    /// The post the player holds, or stands for ([`Arrival::stands`]).
    pub post: Option<Post>,
    /// The player holds no post and stands for `post` in a race now
    /// running (the challenger's start, `frame.challenger`).
    pub stands: bool,
    /// The day play begins (the challenger's is the race's, later than the
    /// draft's).
    pub opens: mandate_core::SimDate,
    /// The day the first turn is played on (DEC-114): what the game bar
    /// reads as play begins, and the date the town's front page carries.
    pub day: mandate_core::SimDate,
    /// A beat of the run is on offer on turn 1, and the player knows of it.
    pub first_beat: bool,
    /// The pitch's arguments: the run's text arguments now.
    pub args: Args,
    /// The run's people, by role, in the template's order (the draft's
    /// portraits).
    pub cast: Vec<(String, crate::characters::CharacterId)>,
    /// What the front page pictures: the frame's `picture` role as cast
    /// (a place or a neighbourhood). None: the town's centre.
    pub picture: Option<Picture>,
    /// The frame's secret, which the player has heard of (E9), when the
    /// frame has one.
    pub secret: Option<u32>,
    /// The run opened in a hidden stage: nothing of it is public yet, and
    /// the front page runs the frame's secret's line.
    pub hidden: bool,
}

/// The front page's picture: somewhere in the town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    Place(crate::world::PlaceId),
    Hood(NeighborhoodId),
    /// A plot in the neighbourhood (`frame.picture.plot`): the client
    /// picks which.
    Plot(NeighborhoodId),
}

/// Advance the world `months` steps of [`SCAN_STEP_DAYS`], as the
/// audition's forward scan did. Not logged.
pub fn advance(engine: &mut Engine, months: u32) -> Result<(), String> {
    let log = engine.command_log().to_vec();
    for _ in 0..months {
        engine
            .apply(Command::AdvanceDays {
                days: SCAN_STEP_DAYS,
            })
            .map_err(|e| e.to_string())?;
    }
    engine.restore_log(log);
    Ok(())
}

/// The neighbourhood a frame's seat is for: the area its `seat_for` role
/// is bound to, in a run already live there, else as a run would be cast
/// now.
fn seat_for(
    state: &State,
    content: &ContentBundle,
    def: &ArcDef,
    at: Jurisdiction,
) -> Option<NeighborhoodId> {
    let role = &def.frame.as_ref()?.post.as_ref()?.seat_for;
    let hood_of = |c: &[super::ArcCastEntry]| {
        c.iter()
            .find(|x| x.role == *role)
            .and_then(|x| match x.actor {
                ArcActor::Area {
                    area: Area::Hood { id },
                } => Some(id),
                _ => None,
            })
    };
    if let Some(r) = state.arcs.at(at).find(|r| r.template == def.id) {
        return hood_of(&r.cast);
    }
    let bound = crate::condition::on_state(state, content, |v| cast::cast(v, at, def))?;
    hood_of(&bound)
}

/// The most days the world is advanced to a challenger's race
/// ([`race_eve`]): a local term and a little more.
pub const RACE_EVE_MAX_DAYS: u32 = 5 * mandate_core::time::DAYS_PER_YEAR;

/// Days from today to the eve of the campaign for the next race of the
/// entry post in `town` (the challenger's start, `frame.challenger`): the
/// first election day of the constitution's cycle (`next_cycle`, as the
/// elections read it) on which the post is chosen and whose campaign has
/// not opened yet. On the eve the player files; the next day the campaign
/// opens with them on its ballot. `None`: no such race within
/// [`RACE_EVE_MAX_DAYS`], or no entry post.
pub fn race_eve(state: &State, content: &ContentBundle, town: MunicipalityId) -> Option<u32> {
    use crate::player::start::{Start, StartPost};
    use crate::politics::elections::{calendar_for, next_cycle, next_election_day};
    let c = content.constitutions.get(&state.meta.constitution)?;
    let start = Start::entry_challenger(state, content)?;
    let at = Jurisdiction::town(town);
    let post = match &start.post {
        StartPost::Body(id) => Post::Seat {
            body: mandate_content::PostKey::new(id)?,
            at,
            constituency: None,
        },
        StartPost::Office(id) => Post::Office {
            office: mandate_content::PostKey::new(id)?,
            at,
        },
    };
    let (cal, term) = calendar_for(c, post)?;
    let today = state.calendar.date;
    let mut after = mandate_core::SimDate(today.0.saturating_sub(1));
    loop {
        let (day, weeks) = next_cycle(c, after)?;
        let open = mandate_core::SimDate(day.0.saturating_sub(u32::from(weeks) * 7));
        let elected = next_election_day(cal, term, mandate_core::SimDate(day.0 - 1)) == day;
        if elected && open > today {
            let days = today.days_until(open) - 1;
            return (days <= RACE_EVE_MAX_DAYS).then_some(days);
        }
        if today.days_until(day) > RACE_EVE_MAX_DAYS {
            return None;
        }
        after = day;
    }
}

/// Advance the world `days` with nobody playing, in steps of
/// [`SCAN_STEP_DAYS`] (the audition's forward scan's), the last shorter:
/// the same steps however the days are cut ([`advance_step`]). Not
/// logged.
pub fn advance_days(engine: &mut Engine, days: u32) -> Result<(), String> {
    let mut left = days;
    while left > 0 {
        left -= advance_step(engine, left)?;
    }
    Ok(())
}

/// One step of [`advance_days`] with `left` days to go: the days stepped.
pub fn advance_step(engine: &mut Engine, left: u32) -> Result<u32, String> {
    let step = left.min(SCAN_STEP_DAYS);
    if step == 0 {
        return Ok(0);
    }
    let log = engine.command_log().to_vec();
    engine
        .apply(Command::AdvanceDays { days: step })
        .map_err(|e| e.to_string())?;
    engine.restore_log(log);
    Ok(step)
}

/// One day stepped with nobody playing. Not logged.
fn step_day(engine: &mut Engine) -> Result<(), String> {
    let log = engine.command_log().to_vec();
    engine
        .apply(Command::AdvanceDays { days: 1 })
        .map_err(|e| e.to_string())?;
    engine.restore_log(log);
    Ok(())
}

/// Arrive in `town` on the opening of `template` (the frame): the player
/// seated, the run raised on the one day stepped. A challenger's frame
/// (`frame.challenger`) first advances the world to the eve of the next
/// race's campaign ([`race_eve`]; nothing when it is there already), the
/// player starts with no post, filed for the marginal seat, and a day is
/// stepped for the campaign to open with them on its ballot before the
/// run is raised. Not logged.
pub fn arrive(
    engine: &mut Engine,
    town: MunicipalityId,
    template: &str,
) -> Result<Arrival, String> {
    let content = engine.content_arc();
    let def = content
        .arc(template)
        .ok_or_else(|| format!("no arc `{template}`"))?;
    let at = Jurisdiction::town(town);
    let challenger = def.frame.as_ref().is_some_and(|f| f.challenger);
    if challenger {
        let days = race_eve(engine.state(), &content, town).ok_or("no race to stand in")?;
        advance_days(engine, days)?;
    }
    let near = seat_for(engine.state(), &content, def, at);
    let mut seated = Ok(());
    engine.setup(|s| {
        seated = match challenger {
            true => crate::player::start::Start::entry_challenger(s, &content)
                .ok_or_else(|| "the constitution has no entry post".to_string())
                .and_then(|start| crate::player::start::start_in(s, &content, &start, town, near)),
            false => crate::player::start::seat_in(s, &content, town, near),
        };
        if seated.is_ok() {
            forget_elsewhere(s);
        }
    });
    seated?;
    if challenger {
        // The campaign opens, the player on its ballot.
        step_day(engine)?;
        if !crate::standin::campaigning(engine.state()) {
            return Err("the party did not put the challenger on the ballot".into());
        }
    }
    if !engine.state().arcs.at(at).any(|r| r.template == def.id) {
        engine.seed_request(Request {
            effect: Effect::OpenArc {
                template: def.id.clone(),
                at,
            },
            cause: Cause::Player(PlayerAct::Start),
        });
    }
    step_day(engine)?;
    engine.setup(|s| {
        // The act's record begins where the player does (DEC-006), and the
        // first turn's day played follows the day stepped.
        s.act.records.clear();
        crate::legacy::begin(s, &content);
        s.calendar.day = crate::characters::calendar::choose_day(s, &content);
    });
    // The frame's secret (E9): seeded unless it is there, and heard of.
    let mut secret = None;
    let raised = engine
        .state()
        .arcs
        .at(at)
        .find(|r| r.template == def.id)
        .cloned();
    if let Some(x) = def.frame.as_ref().and_then(|f| f.secret.as_ref())
        && let Some(run) = raised
    {
        engine.setup(|s| secret = crate::narrative::secrets::frame(s, &content, &run, x));
    }
    let st = engine.state();
    let run = st.arcs.at(at).find(|r| r.template == def.id);
    let held = crate::player::posts(st).first().cloned();
    let filed = match st.player.as_ref().and_then(|p| p.filing) {
        Some(crate::politics::elections::Filing::Stand { post }) => Some(post),
        _ => None,
    };
    Ok(Arrival {
        run: run.map(|r| r.id),
        post: held.or(filed),
        stands: held.is_none() && filed.is_some(),
        opens: st.calendar.date,
        day: st.calendar.day,
        first_beat: run.is_some_and(|r| first_beat(st, &content, r)),
        secret,
        hidden: run.is_some_and(|r| def.stage(&r.stage).is_some_and(|s| s.hidden)),
        args: run
            .map(|r| {
                let mut a = pitch_args(st, &content, def, r);
                if challenger {
                    a.extend(race_args(st, &content));
                }
                a
            })
            .unwrap_or_default(),
        cast: run
            .map(|r| {
                r.cast
                    .iter()
                    .filter_map(|x| match x.actor {
                        ArcActor::Person { id } => Some((x.role.clone(), id)),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default(),
        picture: run.and_then(|r| {
            let p = def.frame.as_ref()?.picture.as_ref()?;
            match r.cast.iter().find(|x| x.role == p.role)?.actor {
                ArcActor::Place { id } => Some(Picture::Place(id)),
                ArcActor::Area {
                    area: Area::Hood { id },
                } if p.plot => Some(Picture::Plot(id)),
                ArcActor::Area {
                    area: Area::Hood { id },
                } => Some(Picture::Hood(id)),
                _ => None,
            }
        }),
    })
}

/// Advance and arrive: the start of play on a chosen opening.
pub fn open(engine: &mut Engine, choice: &OpeningChoice) -> Result<Arrival, String> {
    advance(engine, choice.months_ahead)?;
    arrive(engine, MunicipalityId(choice.town), &choice.template)
}

/// A challenger's race as the front page tells it: its day
/// (`race_day`, `race_month_key`), whether the seat's holder stands again
/// (`holder_stands`, `yes` or `no`) and by how many points they won it
/// last time (`margin`), and how the first polls have the player (`poll`:
/// `ahead`, `behind`, `close`, or `none` before one; `lead`, in points): a
/// narrow win last time says little of this one. Facts, no prose (DEC-054).
pub fn race_args(state: &State, content: &ContentBundle) -> Args {
    let mut a = Args::new();
    let Some(me) = state.player.as_ref().map(|p| p.politician) else {
        return a;
    };
    let Some((index, race)) = state
        .politics
        .elections
        .races
        .iter()
        .enumerate()
        .find(|(_, r)| r.candidates.iter().any(|c| c.politician == me))
    else {
        return a;
    };
    let day = race.election_day.calendar();
    a.insert("race_day".into(), day.day.to_string());
    a.insert("race_month_key".into(), format!("month-{}", day.month));
    let stands = race
        .incumbent
        .is_some_and(|i| race.candidates.iter().any(|c| c.politician == i));
    a.insert(
        "holder_stands".into(),
        if stands { "yes" } else { "no" }.into(),
    );
    if let Some(i) = race.incumbent {
        let m = crate::player::start::margin(&state.politics, i);
        a.insert("margin".into(), format!("{:.0}", f64::from(m) * 100.0));
    }
    let poll = crate::politics::elections::poll_lead(&state.politics.elections, content, index, me);
    a.insert(
        "poll".into(),
        poll.map_or("none", |(_, s)| s.key()).to_string(),
    );
    a.insert("lead".into(), poll.map_or(0, |(l, _)| l.abs()).to_string());
    a
}

/// What was put to whoever the player was before lapses (they are someone
/// else now, and nobody answered it), except what a run the new player
/// follows opened; runs in jurisdictions the player no longer follows end
/// without a word: nobody played them.
fn forget_elsewhere(s: &mut State) {
    let Some(focus) = s.player.as_ref().map(|p| p.focus()) else {
        return;
    };
    s.arcs.runs.retain(|r| focus.contains(&r.at));
    let today = s.calendar.date;
    let runs: Vec<ArcId> = s.arcs.runs.iter().map(|r| r.id).collect();
    let kept = |a: &Option<super::ArcRef>| a.as_ref().is_some_and(|x| runs.contains(&x.run));
    for d in s.narrative.decisions.iter_mut() {
        if d.status == crate::narrative::DecisionStatus::Pending && !kept(&d.arc) {
            d.status = crate::narrative::DecisionStatus::Lapsed;
        }
    }
    for a in s.asks.asks.iter_mut() {
        if a.open() && !kept(&a.arc) {
            a.status = crate::asks::AskStatus::Declined {
                on: today,
                unanswered: true,
            };
        }
    }
}

/// Whether a beat of the run is on offer now, and the player knows of it:
/// its stage is in the open (the break never is hidden), a decision or an
/// ask of it is put to the player (the pocket's rule for a Today item), or
/// the player has heard of the frame's secret (E9: a hidden stage with a
/// way in).
pub fn first_beat(state: &State, content: &ContentBundle, run: &ArcRun) -> bool {
    let def = content.arc(&run.template);
    let known = def
        .and_then(|d| d.stage(&run.stage))
        .is_some_and(|s| !s.hidden)
        || !run.open.is_empty()
        // A hidden stage the player has a way into: the frame's secret,
        // heard of (E9), with its leads.
        || def
            .and_then(|d| d.frame.as_ref()?.secret.as_ref())
            .is_some_and(|x| crate::narrative::secrets::held_for(state, content, run, x).is_some());
    known
        && beats::offers(state, content)
            .iter()
            .any(|o| o.run == run.id)
}

/// The run's text arguments as they stand: its facts and dates, where it
/// runs (`place`), the player's home (`town`), its cast's names and
/// whether each optional role is cast (`<role>_cast`).
pub fn pitch_args(state: &State, content: &ContentBundle, def: &ArcDef, run: &ArcRun) -> Args {
    let mut args: Args = crate::condition::on_state(state, content, |v| cast::facts(v, def, run))
        .into_iter()
        .collect();
    args.insert(
        "place".into(),
        cast::jurisdiction_name(&state.world, run.at),
    );
    if let Some(home) = crate::player::home(state) {
        args.insert(
            "town".into(),
            cast::jurisdiction_name(&state.world, Jurisdiction::town(home)),
        );
    }
    for (role, name) in cast::names(&state.politics, &state.world, &run.cast) {
        args.insert(role, name);
    }
    args.extend(cast::presence(def, &run.cast));
    args
}
