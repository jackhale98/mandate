//! The opening draft (DEC-101 §3; STAGED_ARCS §6.6): the openings a new
//! game offers, as the player may see them before choosing.
//!
//! Each opening is a real place and a real situation, read from the world
//! before any fork was played: the town, the arc template's title key, its
//! frame's line (`pitch_key`, with the run's text arguments on the day
//! play would begin) and the seat the player would hold, as the frame
//! seats them (`arcs::opening`). The forks decide only the order. No score
//! is shown: "nothing from a fork is shown or kept, except the scores in
//! the run log for the lab" (§6.6).

use crate::{DateView, OutletView, PostDto, outlet_view, post_dto};
use mandate_sim::Engine;
use mandate_sim::arcs::audition::{self, Auditioned, Draft, Params, SCAN_STEP_DAYS};
use mandate_sim::arcs::opening::Picture;
use mandate_sim::arcs::score::Opening;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// What an opening is compared by for variety (§6.5, §6.7): kept by the
/// device and passed back as `NewGameParams.recent_openings`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpeningTagDto {
    pub template: String,
    /// The hazard, else the town's defining industry (a content id).
    pub matter: String,
    /// The post's role word (the constitution's).
    pub post: String,
    pub town_class: String,
}

impl OpeningTagDto {
    pub fn of(o: &Opening) -> Self {
        OpeningTagDto {
            template: o.template.clone(),
            matter: o.matter.clone(),
            post: o.post.clone(),
            town_class: o.town_class.clone(),
        }
    }

    pub fn opening(&self) -> Opening {
        Opening {
            template: self.template.clone(),
            matter: self.matter.clone(),
            post: self.post.clone(),
            town_class: self.town_class.clone(),
        }
    }
}

/// One opening on offer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpeningView {
    pub town: u32,
    pub town_name: String,
    /// `village`, `town`, `city` (the settlement class).
    pub town_class: String,
    /// The arc template's id and its title key (`arc-plant`).
    pub template: String,
    pub title_key: String,
    /// The line's arguments: the facts its `raise` gave in the town, and
    /// the run's text arguments as play would begin (its cast by role,
    /// `place`, `town`, the dates, its facts).
    pub args: BTreeMap<String, String>,
    /// The matter is under way there already (else it opens on the first
    /// day of play).
    pub live: bool,
    /// The seat the player would hold, or stand for ([`OpeningView::stands`]).
    pub post: Option<PostDto>,
    /// The challenger's start (DEC-101, amended): the player holds no post
    /// and stands for `post` in a race whose campaign is open as play
    /// begins.
    pub stands: bool,
    /// The day play begins on this opening: the draft's (`DraftView.opens`),
    /// or for a challenger the day after their race's campaign opens.
    pub opens: DateView,
    /// The frame's line (`pitch-*`): the front page's headline.
    pub pitch_key: Option<String>,
    /// The paragraph under it (`pitch-*`, the same arguments), if the
    /// frame has one.
    pub standfirst_key: Option<String>,
    /// The town's own paper (its newspaper office's outlet), else the
    /// regional paper that covers it: the front page's masthead.
    pub paper: Option<OutletView>,
    /// The run's people as play would begin, by role in the template's
    /// order (the front page's portraits).
    pub cast: Vec<OpeningCastView>,
    pub tag: OpeningTagDto,
    /// What the front page pictures (the arc frame's `picture`): a place
    /// (its building), or a neighbourhood. None: the town's centre.
    pub picture: Option<OpeningPictureDto>,
    /// The picture's caption (`pitch-*`, the line's arguments), with it.
    pub picture_caption_key: Option<String>,
}

/// Somewhere in the town for the front page's picture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[ts(tag = "kind")]
pub enum OpeningPictureDto {
    Place {
        id: u32,
    },
    Hood {
        id: u32,
    },
    /// A plot in the neighbourhood: the client picks one that could be
    /// built on (the engine models no plot).
    Plot {
        id: u32,
    },
}
mandate_core::internally_tagged!(OpeningPictureDto, "kind");

/// Someone in an opening's matter, named in full (the line names them).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpeningCastView {
    /// The role in the arc (the argument the line names them by).
    pub role: String,
    /// The character's id (the client's look for their portrait).
    pub id: u32,
    pub name: String,
    /// Their own role word (`role-councillor`, an occupation's name key).
    pub role_key: String,
    /// Whether to draw them grey (`PersonRefView::elder`).
    pub elder: bool,
}

/// The paper a town reads: its own, else its region's.
fn paper_of(engine: &Engine, town: u32) -> Option<OutletView> {
    use mandate_sim::media::Scope;
    let st = engine.state();
    let outlets = st.media.outlets.iter().filter(|o| !o.social);
    let own = outlets
        .clone()
        .find(|o| matches!(o.scope, Scope::Town { municipality } if municipality == town));
    let region = || {
        outlets
            .clone()
            .find(|o| matches!(o.scope, Scope::Region { .. }) && o.covers(&st.world, town))
    };
    own.or_else(region)
        .map(|o| outlet_view(engine.content(), o))
}

/// The draft: best first. It may hold fewer than three (fewer situations
/// built in their forks, or gave a beat on turn 1), or none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DraftView {
    pub openings: Vec<OpeningView>,
    /// The challenger's opening (DEC-101, amended 2026-12-09): the race the
    /// audition found most worth running, with the player holding no post
    /// and standing in it. Always to be chosen outright
    /// (`RequestBody::ChooseChallenger`), whether or not it is also among
    /// `openings` (then it is the one whose `stands` is set). None: no
    /// race to stand in.
    pub challenger: Option<OpeningView>,
    /// Steps of `scan_step_days` the world is advanced, with nobody
    /// playing, before play begins (0: it begins as generated).
    pub months_ahead: u32,
    pub scan_step_days: u32,
    /// The day play begins (the day after the world the draft was found
    /// in: the frame steps one, on which the opening's run is raised).
    pub opens: DateView,
}

/// The audition under way (`QueryDto::DraftStep`): forks played of those
/// planned. The total grows once the second pass is planned. While the
/// forward scan runs (`scanning`) no fork is planned yet: `months` is how
/// far ahead it has looked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DraftProgressView {
    pub done: u32,
    pub total: u32,
    pub scanning: bool,
    pub months: u32,
}

fn opening_view(engine: &Engine, a: &Auditioned) -> OpeningView {
    let c = &a.candidate;
    let world = &engine.state().world;
    let m = world.municipalities.get(c.town.index());
    let mut args = c.args.clone();
    args.extend(a.arrival.args.clone());
    let frame = engine
        .content()
        .arc(&c.template)
        .and_then(|d| d.frame.as_ref());
    let secret_line = frame
        .and_then(|f| f.secret.as_ref())
        .filter(|_| a.arrival.hidden);
    OpeningView {
        town: c.town.0,
        town_name: m.map(|m| m.name.clone()).unwrap_or_default(),
        town_class: c.opening.town_class.clone(),
        template: c.template.clone(),
        title_key: c.title_key.clone(),
        args,
        live: matches!(c.situation, audition::Situation::Live { .. }),
        post: a.arrival.post.or(c.post).map(|p| post_dto(engine, p)),
        stands: a.arrival.stands,
        opens: DateView::of(a.arrival.opens),
        // A run that opens before anything is public runs its frame's
        // secret's line (E9).
        pitch_key: match secret_line {
            Some(x) => Some(x.pitch_key.clone()),
            None => frame.map(|f| f.pitch_key.clone()),
        },
        standfirst_key: match secret_line {
            Some(x) => x.standfirst_key.clone(),
            None => frame.and_then(|f| f.standfirst_key.clone()),
        },
        paper: paper_of(engine, c.town.0),
        cast: a
            .arrival
            .cast
            .iter()
            .filter_map(|(role, id)| {
                let p = crate::person_ref(engine, *id)?;
                Some(OpeningCastView {
                    role: role.clone(),
                    id: id.0,
                    name: p.name,
                    role_key: p.role_key,
                    elder: p.elder,
                })
            })
            .collect(),
        tag: OpeningTagDto::of(&c.opening),
        picture: a.arrival.picture.map(|p| match p {
            Picture::Place(id) => OpeningPictureDto::Place { id: id.0 },
            Picture::Hood(id) => OpeningPictureDto::Hood { id: id.0 },
            Picture::Plot(id) => OpeningPictureDto::Plot { id: id.0 },
        }),
        picture_caption_key: a
            .arrival
            .picture
            .and(frame.and_then(|f| f.picture.as_ref()))
            .map(|p| p.caption_key.clone()),
    }
}

/// The view of a draft already auditioned.
pub fn draft_view_of(engine: &Engine, d: &Draft) -> DraftView {
    DraftView {
        openings: d.offered().map(|a| opening_view(engine, a)).collect(),
        challenger: d.challenger().map(|a| opening_view(engine, a)),
        months_ahead: d.months_ahead,
        scan_step_days: SCAN_STEP_DAYS,
        opens: DateView::of(d.opens.add_days(1)),
    }
}

/// The audition's parameters for the running game: by its size, against
/// the device's last openings.
pub fn draft_params(engine: &Engine, recent: &[Opening]) -> Params {
    let mut p = Params::for_state(engine.state());
    p.recent = recent.to_vec();
    p
}
