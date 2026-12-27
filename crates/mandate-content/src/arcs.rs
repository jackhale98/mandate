//! Staged arcs (DEC-109; `docs/design/STAGED_ARCS.md`): one matter in one
//! jurisdiction, with a cast bound to real people and places, stages, a
//! clock, a heat and exits. Content kind `arcs`
//! (`content/base/arcs/*.jsonc`); the engine is `mandate_sim::arcs`.
//!
//! **Transitions read; beats write.** A stage's `next` edges fire on
//! conditions over simulated state, the run's own marks, heat and days, or
//! on the clock. Nothing a player picks names a stage: a beat sets marks
//! and posts effect requests, and the edges read the result.
//!
//! **One file per arc.** An `arcs` file may carry the dilemmas, asks,
//! scenes and overheard lines its beats name (`dilemmas`, `asks`, `scenes`,
//! `overheard`): they join the same registries after every other file's
//! items, so an arc never shifts the registry order that breaks ties and
//! keys draws.
//!
//! **Tiers (DEC-098).** A run is keyed by a jurisdiction and its
//! conditions are evaluated there. Roles bind through occupations, powers
//! and place kinds, never an office's or a body's name; `tiers` says where
//! a template may run, and every condition is checked against each.
//!
//! **Not yet.** The schema is the design's; the engine builds it in tasks
//! (STAGED_ARCS §9). What a template uses that the engine does not do yet
//! is listed by [`not_yet`]; the engine never raises such a template.
//!
//! Adding an arc: `docs/development/EXTENDING.md`, "Adding an arc".

use crate::bundle::ContentBundle;
use crate::condition::{Condition, ConditionUse, Site};
use crate::knowledge::Level;
use crate::types::{ContentKey, HazardKey, Indicator, Power, TierKey};
use crate::validate::Issue;
use crate::visits::VisitTime;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Arguments every arc text may use: the jurisdiction (`place`), the
/// player's home (`town`), the day the matter began (`day`, `month`,
/// `year`), weeks since (`weeks`), the clock's day (`clock_day`,
/// `clock_month`) and, in a stage with a scene, how the scene stands
/// (`held`: `no` while it is ahead, then its outcome). The months arrive as
/// `month_key` and `clock_month_key`.
pub const COMMON_ARGS: [&str; 9] = [
    "place",
    "town",
    "day",
    "month",
    "year",
    "weeks",
    "clock_day",
    "clock_month",
    "held",
];

/// The suffix of an optional role's presence argument: `$<role>_cast` is
/// `yes` when the role is cast and `no` when it is not, so a line can name
/// an optional person when there is one and fall back when there is not
/// (a Fluent select on it). Given for optional roles only.
pub const PRESENCE_SUFFIX: &str = "_cast";

/// An arc template.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArcDef {
    pub id: ContentKey,
    pub title_key: String,
    /// What the story is about, as the opening draft tells papers apart
    /// (STAGED_ARCS §6.6): `housing`, `works`, `budget`, `hazard`,
    /// `politics`. A draft never carries two openings of one kind while
    /// enough kinds qualify. A plain id (lowercase, `_`); omitted, the arc
    /// is a kind of its own (the doctor warns of a framed arc without one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Chapter themes it carries (`crisis`, `scheme`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub themes: Vec<String>,
    /// An opportunity (STAGED_ARCS §3 power 3): the director times its
    /// arrival. Its `raise` holding (and every other rule) is never enough
    /// on its own: it waits for a quiet place (`director.quiet_arc_turns`),
    /// for as long as its `raise` holds, and arrives there. It takes no
    /// `stagger_days` and is never a standing arc.
    #[serde(default)]
    pub opportunity: bool,
    /// A standing arc (DEC-109 §7): one the calendar raises every chapter
    /// of its kind, so a calm town still has a turn. It runs beside the
    /// director's cap on arcs (`director.arcs_active`), and a material arc
    /// outranks it for the chapter's lead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<Standing>,
    /// How it ranks for the places for arcs (`director.arcs_active`) and
    /// for the chapter's lead: a `crisis` (a flood, a plant closing) is
    /// never kept out of a place by a `matter` (a zoning fight, a debt), and
    /// leads a chapter over a standing arc. Omitted: a matter.
    #[serde(default, skip_serializing_if = "ArcRank::is_matter")]
    pub rank: ArcRank,
    /// Where it may run.
    pub tiers: Vec<TierKey>,
    /// Conditions over simulated state at a jurisdiction; never the ledger.
    pub raise: Vec<Condition>,
    pub roles: Vec<ArcRoleDef>,
    /// For stand-in players and the opening frame (task A4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<Sides>,
    #[serde(default)]
    pub heat: HeatDef,
    /// Policy templates NPC agendas favour while it runs (task A2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<ContentKey>,
    /// Conditions on the cast as bound (the arc's roles as slots): a run
    /// is raised only if they hold, so a matter too small to tell raises
    /// none (a flood that sent nobody from their home).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Condition>,
    /// Readings for the text: conditions evaluated for their arguments
    /// only (one without bounds always holds), with the arc's roles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<Condition>,
    /// Days before it may be raised again in the same jurisdiction.
    #[serde(default)]
    pub cooldown_days: u32,
    /// Days since play began before it may be raised.
    #[serde(default)]
    pub min_career_days: u32,
    /// Once its `raise` holds, the run is raised this many days later, a
    /// draw keyed on the world, the template, the jurisdiction and the day
    /// it first held (STAGED_ARCS correction 31): a story the calendar
    /// raises does not begin on the same day in every world. The wait ends
    /// if the `raise` stops holding; a quiet place (`director.quiet_arc_turns`)
    /// ends it early. Never for the opening the player chose. Omitted: raised
    /// as soon as it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stagger_days: Option<[u32; 2]>,
    /// Engine features it needs (`parties.membership`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// How the player arrives into it as an opening the draft offers
    /// (DEC-101 §2, STAGED_ARCS §6.6; task A8). Without one the arc is
    /// never offered as an opening.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<FrameDef>,
    /// An NPC's scheme (E4; ENGAGEMENT §4.5, DEC-033 B): its stages
    /// advance on what the schemer really does (`npc_did` edges), it runs
    /// beside the places for arcs (`director.arcs_active`), whatever the
    /// player knows, and the player sees it as far as they know the
    /// schemer's plans (the ledger subject it names): below `known`, a lead;
    /// from `known`, the stage and the schemer's next move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<SchemeDef>,
    /// A scene an everyday verb opens (EXCHANGE_SCENES §17; BEING_THERE
    /// §2): the director never raises it. The verb casts its roles where
    /// the player stands and begins its one scene at once, keeping the
    /// verb's own time and place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verb: Option<SceneVerbKey>,
    /// The first stage is where a run starts.
    pub stages: Vec<StageDef>,
}

/// The verbs whose result is a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SceneVerbKey {
    /// The press interview, across the desk from a reporter.
    Press,
    /// A public meeting in a neighborhood: the floor asks.
    TownHall,
    /// A campaign speech on a neighborhood's streets.
    Speech,
}

impl SceneVerbKey {
    /// Its action key (`action_costs`, the places that offer it).
    pub fn key(self) -> &'static str {
        match self {
            SceneVerbKey::Press => "press",
            SceneVerbKey::TownHall => "town_hall",
            SceneVerbKey::Speech => "speech",
        }
    }
}

/// Whose scheme an arc tells, and what knowing of it is (`ArcDef::scheme`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SchemeDef {
    /// The role cast to the schemer (a person).
    pub schemer: String,
    /// The ledger subject that is knowing their plans, at the arc's
    /// jurisdiction.
    pub plans: PlansSubject,
}

/// The ledger subject a scheme is known by (`SchemeDef::plans`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlansSubject {
    /// The rival's plans (`rival_plans`).
    RivalPlans,
    /// The power broker and their dealings (`broker`).
    Broker,
}

/// An arc as an opening (DEC-101 §2): the seat the player arrives in and
/// the draft's line. The run is raised the day play begins, so its first
/// stage's beats are on offer on turn 1 (the first-beat guarantee); the
/// ally and the opponent are the arc's `sides`; the clock is its stages'.
/// (The design's hidden fact to uncover, `secret`, is not built.)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FrameDef {
    /// Which seat of the entry post the player takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<FramePost>,
    /// The draft's line (`pitch-*`), with the arc's text arguments as
    /// they stand on the day play would begin (its cast, `place`, `town`,
    /// the dates and its `facts`). The draft's front page runs it as the
    /// headline.
    pub pitch_key: String,
    /// The paragraph under the headline (`pitch-*`), with the same
    /// arguments as the line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standfirst_key: Option<String>,
    /// What the front page pictures. None: the town's centre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<FramePicture>,
    /// Drafted only when nothing else qualifies: the audition fills the
    /// draft with every other opening first (owner, 2026-11-26: the
    /// budget round, which a calm town has every year).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last_resort: bool,
    /// The challenger's start (DEC-101, amended 2026-12-09; DEC-077 §2):
    /// the player arrives holding no post, standing against the holder of
    /// the entry post's marginal seat in its next race. The world is
    /// advanced to the eve of that race's campaign, the player files, and
    /// the run is raised once the campaign is open. The audition offers
    /// one such opening per draft (the race it finds most worth running),
    /// among the three or to be chosen outright.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub challenger: bool,
    /// A hidden fact to uncover (E9; DEC-101 §2): a secret about the run's
    /// cast, seeded on arrival if it is not there already, which the
    /// player has heard of (`heard`, with its leads). A run that opens in a
    /// hidden stage is drafted on it, and the front page runs its line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<FrameSecret>,
}

/// A frame's secret: a secret kind (`secrets.jsonc`), who in the run's
/// cast plays each of its roles (`subject` at least: secret role → arc
/// role, people), and the front page while the run is in a hidden stage
/// (`pitch-*`, with the line's arguments).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FrameSecret {
    pub kind: String,
    pub cast: BTreeMap<String, String>,
    pub pitch_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standfirst_key: Option<String>,
}

/// The arguments a challenger's front page has beside its run's
/// (`mandate_sim::arcs::opening::race_args`): the race's day, whether the
/// seat's holder stands again (`yes`, `no`), the points they won it by, and
/// how the first polls have the player (`ahead`, `behind`, `close`, `none`)
/// with their lead or gap in points.
pub const CHALLENGER_ARGS: &[&str] = &[
    "race_day",
    "race_month",
    "holder_stands",
    "margin",
    "poll",
    "lead",
];

/// The front page's picture: a role of the cast, a place (the works, the
/// hall) pictured at its door or an area (the neighbourhood), and its
/// caption (`pitch-*`, with the line's arguments).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramePicture {
    pub role: String,
    pub caption_key: String,
    /// A plot in the role's neighbourhood, not its streets: the matter is
    /// one piece of land (flats planned for a plot). The engine models no
    /// plot, so the client picks one there that could be built on (land
    /// set aside first, then a site, a derelict or boarded house).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plot: bool,
}

/// The seat a frame puts the player in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramePost {
    /// A role bound to an area (a neighbourhood): the seat for the
    /// district that holds it, if a member of the entry body sits for it;
    /// else the start's own choice (the most marginal seat).
    pub seat_for: String,
}

impl ArcDef {
    /// Its kind ([`ArcDef::kind`]), or its own id when it names none.
    pub fn kind(&self) -> &str {
        self.kind.as_deref().unwrap_or(self.id.as_str())
    }

    pub fn stage(&self, id: &str) -> Option<&StageDef> {
        self.stages.iter().find(|s| s.id == id)
    }

    pub fn role(&self, id: &str) -> Option<&ArcRoleDef> {
        self.roles.iter().find(|r| r.id == id)
    }

    /// Every beat with its stage.
    pub fn beats(&self) -> impl Iterator<Item = (&StageDef, &ArcBeat)> {
        self.stages
            .iter()
            .flat_map(|s| s.beats.iter().map(move |b| (s, b)))
    }

    /// Every mark something in the arc can leave on a run: its beats, the
    /// options and replies in them, a scene's outcomes and offers, and the
    /// kinds of line a scene allows.
    pub fn sets_marks(&self) -> BTreeSet<&str> {
        let mut out: BTreeSet<&str> = BTreeSet::new();
        for (_, b) in self.beats() {
            out.extend(b.sets.as_deref());
            match &b.kind {
                BeatKind::Decision { on, .. } => {
                    out.extend(on.values().filter_map(|o| o.sets.as_deref()));
                }
                BeatKind::Talk { choice, .. } => {
                    out.extend(choice.replies.iter().filter_map(|r| r.sets.as_deref()));
                }
                BeatKind::Exchange(x) => {
                    out.extend(x.outcome.values().filter_map(|o| o.sets.as_deref()));
                    out.extend(
                        x.table
                            .iter()
                            .flat_map(|t| &t.offers)
                            .filter_map(|o| o.sets.as_deref()),
                    );
                    out.extend(x.moves.iter().filter_map(|k| k.mark()));
                }
                _ => {}
            }
        }
        out
    }
}

/// How an arc ranks for a place (`ArcDef::rank`): later variants outrank
/// earlier ones.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ArcRank {
    /// A standing matter of the town: rules, a debt, a scheme.
    #[default]
    Matter,
    /// Something physical happening to the town: water in the streets, a
    /// works closing.
    Crisis,
}

impl ArcRank {
    pub fn is_matter(&self) -> bool {
        *self == ArcRank::Matter
    }

    pub fn key(self) -> &'static str {
        match self {
            ArcRank::Matter => "matter",
            ArcRank::Crisis => "crisis",
        }
    }
}

/// The kind of chapter a standing arc gives its turn to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// A budget year in office (the budget round).
    Session,
    /// The player's campaign (the rival).
    Campaign,
}

/// The two sides of an arc, by role.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sides {
    pub ally: String,
    pub opponent: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArcRoleDef {
    /// Role id: a Fluent argument (`$steward`, `$steward_role`, `$hood`)
    /// and the slot conditions name.
    pub id: String,
    pub cast: ArcCast,
    /// The arc runs without it (beats and effects naming it are skipped).
    #[serde(default)]
    pub optional: bool,
}

/// How a role binds to something real, relative to the arc's jurisdiction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[schemars(tag = "type", !remote)]
pub enum ArcCast {
    /// A named person there with one of these occupations (in list order,
    /// then the most influential); with `near`, one who lives in that area
    /// role first.
    Occupation {
        occupations: Vec<ContentKey>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        near: Option<String>,
        /// With `at`, one whose own workplace is the place cast in that
        /// role first (a plant's steward and its manager), before `near`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<String>,
    },
    /// A named plant there (DEC-110) in one of these states (none given:
    /// any open one): the most advanced in its review first (under notice,
    /// then on short time, then running), then the most jobs, then the
    /// lowest id. Bound to the plant's place.
    Plant {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        status: Vec<crate::condition::PlantState>,
    },
    /// A works that waits for a firm (DEC-110 §3): a closed plant whose
    /// place no open plant has taken, of an industry that reopens by
    /// investment; the one the town's investment would take (the most
    /// recently closed), in the town gathered furthest toward its works.
    /// Bound to the plant's place.
    Works,
    /// The old workings under a town (STAGED_ARCS §8 item 9): the
    /// extraction works over whose galleries the ground gives way (the
    /// environment's `workings`: the most recently closed one, else the
    /// largest open one). Bound to the plant's place.
    Workings,
    /// Whoever holds a post there whose constitution lists this power (not
    /// the player; an office before a seat). `party` is a preference,
    /// never a filter: one of the player's party first (`same`: whoever
    /// thinks most of the player), or of another first (`other`: whoever
    /// thinks least), then anyone else who holds the power.
    Post {
        power: Power,
        #[serde(default, skip_serializing_if = "is_any")]
        party: crate::narrative::PartyRel,
    },
    /// The player's named rival there (a town's; local-only).
    Rival,
    /// Someone there the player owes a favour (the largest debt).
    Creditor,
    /// The town's power broker (a town's; local-only): whoever the town's
    /// character names, never the player.
    Broker,
    /// An area one level down: of a town, a neighbourhood.
    Area {
        pick: AreaPick,
        /// The hazard `most_exposed` reads.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hazard: Option<HazardKey>,
        /// The concern `most_worried` reads.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        concern: Option<ContentKey>,
        /// With `place`, the area that holds the place cast in that earlier
        /// role comes first (a plant's own district), then `pick`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        place: Option<String>,
    },
    /// An open place of one of these kinds (in list order); with `near`,
    /// one in that area role first.
    Place {
        kinds: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        near: Option<String>,
    },
    /// Where the person cast in `of` works: the place their post sits (the
    /// constitution's `works_at`), else their own workplace.
    Workplace { of: String },
    /// Another jurisdiction.
    Jurisdiction { pick: JurisdictionPick },
    /// What raised the arc (a plant, a fact). Not yet: task A5.
    Subject,
    /// Whoever signed for the money missing from the jurisdiction's
    /// accounts (the latest open case, finance's `audit`): a holder of a
    /// post whose powers reach the accounts, never the player. Suspected
    /// whether they took it or not.
    Suspect,
    /// A candidate in the race a `recount` condition reads at the
    /// jurisdiction (the latest declared inside its margin, the player not
    /// standing): the winner the count declared, or the runner-up.
    Contender { side: ContenderSide },
    /// The subject of a hidden fact a `party_secret` condition reads: a
    /// holder of a post there of the player's party, never the player; the
    /// one whose fact is fated to come out soonest first, then the one
    /// whose story broke last.
    Accused,
    /// A colleague of the person cast in `of`: a holder of a post there of
    /// their party, never the player nor them, of their wing (`same`), of
    /// the other (`other`) or either (`any`; the party's wing whose
    /// position is nearest their views), the most ambitious first.
    PartyColleague {
        of: String,
        #[serde(default, skip_serializing_if = "is_any_wing")]
        wing: WingRel,
    },
}
mandate_core::internally_tagged!(ArcCast, "type");

fn is_any_wing(w: &WingRel) -> bool {
    *w == WingRel::Any
}

/// Which candidate of a contested race (`contender`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContenderSide {
    /// The winner the count declared.
    Declared,
    /// The candidate it declared second.
    RunnerUp,
}

/// A wing of a party relative to someone's (`colleague`, `colleagues`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WingRel {
    #[default]
    Any,
    Same,
    Other,
}

fn is_any(p: &crate::narrative::PartyRel) -> bool {
    *p == crate::narrative::PartyRel::Any
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AreaPick {
    /// The area where the hazard damaged the largest share of homes (those
    /// not yet repaired); where a strike fell evenly, where most people
    /// are away; else the most exposed to it. Without a `hazard`, the
    /// damage of any strike, then where most people are away.
    MostExposed,
    /// The area least pleased with the player (where a crisis bites).
    LeastPleased,
    /// The area whose streets are in the worst repair (the upkeep domain,
    /// DEC-114 §3): the lowest condition, then the most faults open, then
    /// the least pleased with the player.
    WorstKept,
    /// The area where `concern` ranks highest among its worries (measured,
    /// as `concern` conditions read them), then where its level is
    /// highest, then the least pleased with the player: a matter raised
    /// by a worry of a neighbourhood (`of: any_area`) is told where it is.
    MostWorried,
    /// The area with the smallest share of its homes standing empty
    /// (DEC-116), then the least pleased with the player: a matter raised
    /// by the shortest homes (`housing` with `tightest`) is told there.
    Tightest,
    /// The area where the largest share of adults are 65 and over, then
    /// the least pleased with the player: where a heatwave's cost falls.
    Oldest,
    /// The area of the seat a `recount` condition reads (its district, or
    /// the whole jurisdiction for an office) where the winner the count
    /// declared did worst: where the count was closest.
    Contested,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum JurisdictionPick {
    /// The tier above.
    Parent,
    /// Another town of the same region (a town's arc; none for a wider
    /// tier): one with a works waiting for a firm first, the investment
    /// gathered toward it, then the most jobs, then the lowest id.
    Sibling,
}

/// Heat: one number per run, 0 to 1, in the arc's own domain.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HeatDef {
    #[serde(default)]
    pub start: f32,
    /// Heat never falls below this simulated reading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<HeatFloor>,
}

/// A floor on heat: an indicator of the jurisdiction × `scale`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HeatFloor {
    pub indicator: Indicator,
    pub scale: f64,
}

/// A stage's deadline: a keyed draw in a range of days from its entry or
/// before the jurisdiction's budget year turns, or (not yet) the subject's
/// own date.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClockDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<[u32; 2]>,
    /// A director-owned clock (DEC-033 B; STAGED_ARCS §3.2): the draw
    /// stays inside `days`, and a storyteller with a tension curve places
    /// it inside the chapter's climax window where the two overlap, so the
    /// turn falls where the chapter wants it. Never a date the simulation
    /// owns.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub placed: bool,
    /// Days before the jurisdiction's budget year turns, [least, most]: a
    /// keyed draw between them (never before tomorrow). The budget
    /// calendar is the simulation's; where in the range is the draw's.
    /// With `days` too, the draw is where the two ranges overlap (else at
    /// the first day `days` allows).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_budget_year: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<ClockFrom>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClockFrom {
    /// The date the simulation owns (a review, a forecast). Not yet: A5.
    Subject,
}

/// A goal a role holds while a stage lasts (task A2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GoalGrant {
    pub role: String,
    pub goal: ContentKey,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StageDef {
    pub id: String,
    /// The story so far (an exit's: how it ended), with the cast and the
    /// arc's facts as arguments.
    pub key: String,
    /// Not shown until the ledger says so (task A3).
    #[serde(default)]
    pub hidden: bool,
    /// The turn: the chapter's climax when this arc leads. A run records
    /// the first turn it reaches (`ArcRun::turn`).
    #[serde(default)]
    pub climax: bool,
    /// A scheme's stage as the schemer's next move (E4): the line the
    /// next-move view shows when an edge on what the schemer does leads
    /// here, with the run's arguments. Omitted: the stage's own `key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_key: Option<String>,
    /// The matter waits on the world here (a debt until its creditor
    /// calls): a run resting in this stage holds no place for arcs
    /// (`director.arcs_active`), so a matter raised meanwhile is not kept
    /// out by it. It takes its place again when it moves on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aside: bool,
    /// A deadline set on entry; later stages keep it until one sets another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<ClockDef>,
    /// Heat added each week the stage lasts.
    #[serde(default)]
    pub rise: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goals: Vec<GoalGrant>,
    /// Effects on entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enter: Vec<GatedEffect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beats: Vec<ArcBeat>,
    /// Edges in priority order, checked weekly and on entry: the first
    /// that holds is taken.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<EdgeDef>,
    /// A terminal stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<ExitDef>,
}

impl StageDef {
    pub fn beat(&self, id: &str) -> Option<&ArcBeat> {
        self.beats.iter().find(|b| b.id == id)
    }
}

/// An edge fires when every part given holds: its conditions, the days
/// since the stage was entered, and the clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EdgeDef {
    pub to: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<Condition>,
    /// At least this many days in the stage.
    #[serde(default)]
    pub after_days: u32,
    /// The clock is at most this many days away (0: it has run out).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock_within_days: Option<u32>,
    /// An edge to an exit that may be taken however young the run is: the
    /// matter is over. Without it a run reaches no exit before it has been
    /// live `director.arc_least_turns` turns (STAGED_ARCS correction 30).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub immediate: bool,
}

impl EdgeDef {
    /// On time alone: nothing but the days or the clock.
    pub fn on_time(&self) -> bool {
        self.when.is_empty() && (self.after_days > 0 || self.clock_within_days.is_some())
    }
}

/// Who tells the player how a story ended, and what they say (DEC-121).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MomentDef {
    /// A person role of the arc, always cast.
    pub speaker: String,
    /// What they say: speech, with the arguments of the exit's own text.
    pub line_key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExitDef {
    /// A story the outlets may run as it ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headline_key: Option<String>,
    /// The Legacy record's line for how the arc ended (its `ArcEnded`
    /// entry; the career card, M6 note 23). Without one, the exit's own
    /// text (`key`) stands for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy_key: Option<String>,
    /// Someone of the cast says what it came to, on the conversation screen
    /// as the turn it ended in begins (DEC-121). A crisis's endings each
    /// have one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moment: Option<MomentDef>,
    /// An arc that may follow (task A2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up: Option<ContentKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_days: Option<[u32; 2]>,
    /// Effect requests to the owning systems, each gated on the run.
    pub effects: Vec<GatedEffect>,
}

/// An effect, applied when every `when` holds and no `unless` does (the
/// run's marks, heat and days; simulated state).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GatedEffect {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<Condition>,
    /// Applied unless all of these hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unless: Vec<Condition>,
    #[serde(flatten)]
    pub effect: ArcEffect,
}

/// Who a displacement effect moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DisplacedOf {
    /// Those still staying away from the area: they leave for good.
    StillAway,
}

/// One effect of an arc: a request to the system that owns what changes
/// (OVERVIEW §4.3), or a change to the run's own heat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[schemars(tag = "type", !remote)]
pub enum ArcEffect {
    /// The role's opinion of the player (or, with `toward`, of the person
    /// cast in that role), remembered as `memory` if given.
    Opinion {
        role: String,
        delta: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        memory: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toward: Option<String>,
    },
    /// Approval of the player in an area role (−1..1), by income class
    /// (empty: all).
    Approval {
        area: String,
        delta: f64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        classes: Vec<u8>,
    },
    /// A favour: the player owes the role one (or the reverse).
    Favour {
        role: String,
        #[serde(default)]
        owed_to_player: bool,
    },
    /// The player's record of visible work (0..1).
    Record { delta: f64 },
    /// The player's Standing.
    Standing { delta: f64 },
    /// Damaged homes in an area role are repaired `repair` times as fast
    /// for `months` months (the environment applies).
    Recovery {
        area: String,
        repair: f64,
        months: u16,
    },
    /// People of an area role leave their town (the population applies).
    Displacement { area: String, of: DisplacedOf },
    /// A change voted into the next budget of the arc's jurisdiction: one
    /// `category`'s line of its discretionary budget, or every line,
    /// × `factor` when its budget year turns (finance applies, to the
    /// tier's own treasury; DEC-098). A line funded or cut.
    Budget {
        factor: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        category: Option<crate::types::BudgetCategory>,
    },
    /// A lever on the treasury of the arc's jurisdiction (DEC-115): an
    /// asset sold, or a bailout with strings (finance applies, at the
    /// price `economy.fiscal` sets).
    Treasury { act: crate::types::TreasuryAct },
    /// The run's own heat.
    Heat { delta: f32 },
    /// The runner-up of the race a `recount` condition reads asks for its
    /// votes to be counted again (politics applies, `Effect::Recount`, by
    /// the election law: nothing outside its margin or its days, or once
    /// asked).
    Recount,
    /// Scrutineers at that race's recount, there to challenge the doubtful
    /// ballots: more are set aside in dispute (`politics.count.scrutiny`;
    /// politics applies; nothing once it is counted).
    Scrutiny,
    /// A petition to the court against that race's count (politics applies
    /// by the election law: a re-run ordered where the ballots in dispute
    /// at the recount were at least the margin it found, else dismissed;
    /// nothing before the recount, once ruled, or after `petition_days`).
    Petition,
    /// The wing of the person cast in `role` gains `delta` of its party's
    /// weight (politics applies; the platform, and so the party line,
    /// follow).
    FactionShift { role: String, delta: f64 },
    /// The person cast in `role` leaves their post, and their party fills
    /// it (politics applies, `Effect::Removal`; nothing if they hold none).
    Removal { role: String },
    /// The scandal valence of the person cast in `role` (politics applies,
    /// `Effect::Valence`; below zero it eases).
    Valence { role: String, delta: f32 },
    /// The colleagues of the person cast in `role` (their party group in
    /// the jurisdiction, the player aside), of a wing, change their opinion
    /// of them by `delta` (the characters domain applies).
    Colleagues {
        role: String,
        delta: f64,
        #[serde(default, skip_serializing_if = "is_any_wing")]
        wing: WingRel,
    },
    /// The player learns of a cast person, or of the worries of a cast
    /// area, to a level (the player applies; never lowered).
    Learn { role: String, level: Level },
    /// The player learns of the schemer's plans (an arc's `scheme`: the
    /// ledger subject it names, at the arc's jurisdiction) to a level (the
    /// player applies; never lowered).
    LearnPlans { level: Level },
    /// Relief on the margin of the plant at the place cast in `place` for
    /// some months (DEC-110: the economy applies it, and its own rule
    /// still decides the review).
    PlantRelief {
        place: String,
        relief: f64,
        months: u16,
    },
    /// One favour the player owes the role is paid off in another coin
    /// (the characters domain applies; nothing if none is owed).
    Repay { role: String },
    /// The role calls in a favour the player owes them on their bill: the
    /// first before the body that the player can still vote on and a yes
    /// would cost them, as `bill_costs` with `taken_up` finds it (one they
    /// sponsor first, then one they take up). A yes on it repays the
    /// favour; a no breaks it (the characters domain applies,
    /// `Effect::CallIn`; nothing if none is owed or no bill costs).
    CallIn { role: String },
    /// The role brings a measure of their own before the body of the
    /// arc's jurisdiction: the local measure their values lean for most
    /// among those a yes would cost the player (the seat the player holds
    /// leans against it, or their party's line would be against it),
    /// sponsored by them if their post can propose one, else by the member
    /// who can and whom they think most of (the policy domain applies,
    /// `Effect::Table`). Nothing when no such measure, nobody to table it,
    /// or that sponsor has a bill before the body already.
    Table { role: String },
    /// Approval of the jurisdiction's government in an area. Not yet: A5b.
    GovApproval { area: String, delta: f64 },
    /// A place's state for the dress pass (boarded, marked). Not yet: A5a.
    PlaceState { place: String, state: String },
    /// The place cast in `place` closes, where it stands (the world
    /// applies it as the day ends, as it does a works that shuts: DEC-090
    /// D3). A hall the town stops paying for.
    Close { place: String },
    /// A firm's investment brought forward to the works waiting in the
    /// town of the role `at` (a place: its town; a town cast as a
    /// jurisdiction): `share` of the smallest plant the town's class opens
    /// joins its pool (the economy applies it, `Effect::Investment`, and
    /// its own monthly rule still decides whether and what opens there).
    /// What a town gave away for it is a law with a cost, which the arc's
    /// gates read.
    Invest { at: String, share: f64 },
    /// An inquiry into the money missing from the accounts of the arc's
    /// jurisdiction (finance applies, `Effect::Inquiry`): called on its
    /// latest open case, it finds the case now if the audit has not, and
    /// reports `fiscal.audit.inquiry_days` later whether the money was
    /// taken or lost to an error. Nothing where no case is open or one is
    /// already called.
    Inquiry,
    /// The hidden fact of `kind` about the person cast in `role` comes out
    /// in public (`Effect::Surface`: the media open it as a story, by
    /// their own rules). `by`: the role who airs it (the player when left
    /// out). Nothing when there is none, or it is out already.
    Expose {
        role: String,
        kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<String>,
    },
    /// Recognition of the player in an area role, by income class (empty:
    /// all): a gain is × the room left, a loss is taken whole (the
    /// population applies it, as it does a room's). Being seen, or seen
    /// on the wrong side.
    Awareness {
        area: String,
        delta: f64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        classes: Vec<u8>,
    },
    /// A place of this registry kind opens (a club given a ground): in the
    /// area cast in `at`, the district of the place cast there, or a town
    /// cast as a jurisdiction (its suburb, else its first district). The
    /// world applies it as the day ends; nothing opens where the town has
    /// one of the kind open already.
    Open { kind: String, at: String },
    /// The works at the place cast in `place` stops for `months` (a
    /// walkout): its industry in the town loses the works' share of its
    /// output while it lasts, a disruption the closure rule does not read
    /// as a fall in demand (the economy applies it, `Effect::Stoppage`).
    Stoppage { place: String, months: u16 },
    /// The pay at the works cast in `place` rises by `share` (a claim
    /// paid): its industry's wage in the town, which the market then
    /// carries as it carries any wage (the economy applies it,
    /// `Effect::PayRise`). What the firm pays for it is `plant_relief`.
    PayRise { place: String, share: f64 },
    /// Care against the spell of heat in the arc's town (a hall opened as
    /// a cool room, people checked on): `share` more of its toll is
    /// spared, up to `heatwave.max_care` (the environment applies it,
    /// `Effect::HeatCare`; nothing when no spell is forecast or on).
    Cooling { share: f64 },
}
mandate_core::internally_tagged!(ArcEffect, "type");

impl ArcEffect {
    /// The roles it names, with the kind of thing each must be.
    pub fn roles(&self) -> Vec<(&str, RoleKind)> {
        match self {
            ArcEffect::Opinion { role, toward, .. } => std::iter::once(role)
                .chain(toward.iter())
                .map(|r| (r.as_str(), RoleKind::Person))
                .collect(),
            ArcEffect::Favour { role, .. }
            | ArcEffect::Repay { role }
            | ArcEffect::CallIn { role }
            | ArcEffect::Table { role }
            | ArcEffect::FactionShift { role, .. }
            | ArcEffect::Removal { role }
            | ArcEffect::Valence { role, .. }
            | ArcEffect::Colleagues { role, .. } => {
                vec![(role.as_str(), RoleKind::Person)]
            }
            ArcEffect::Expose { role, by, .. } => std::iter::once(role)
                .chain(by.iter())
                .map(|r| (r.as_str(), RoleKind::Person))
                .collect(),
            ArcEffect::PlantRelief { place, .. }
            | ArcEffect::Close { place }
            | ArcEffect::Stoppage { place, .. }
            | ArcEffect::PayRise { place, .. } => {
                vec![(place.as_str(), RoleKind::Place)]
            }
            ArcEffect::Approval { area, .. }
            | ArcEffect::Recovery { area, .. }
            | ArcEffect::Displacement { area, .. }
            | ArcEffect::GovApproval { area, .. } => vec![(area.as_str(), RoleKind::Area)],
            ArcEffect::PlaceState { place, .. } => vec![(place.as_str(), RoleKind::Spot)],
            ArcEffect::Invest { at, .. } => vec![(at.as_str(), RoleKind::Site)],
            ArcEffect::Awareness { area, .. } => vec![(area.as_str(), RoleKind::Area)],
            ArcEffect::Open { at, .. } => vec![(at.as_str(), RoleKind::Where)],
            ArcEffect::Learn { role, .. } => vec![(role.as_str(), RoleKind::Known)],
            ArcEffect::Record { .. }
            | ArcEffect::Standing { .. }
            | ArcEffect::Budget { .. }
            | ArcEffect::Treasury { .. }
            | ArcEffect::Inquiry
            | ArcEffect::Cooling { .. }
            | ArcEffect::Recount
            | ArcEffect::Scrutiny
            | ArcEffect::Petition
            | ArcEffect::LearnPlans { .. }
            | ArcEffect::Heat { .. } => Vec::new(),
        }
    }

    /// Material: more than an opinion, a memory or the run's own heat
    /// (the doctor's `arc-exit-flavour`).
    pub fn material(&self) -> bool {
        !matches!(
            self,
            ArcEffect::Opinion { .. }
                | ArcEffect::Favour { .. }
                | ArcEffect::Repay { .. }
                | ArcEffect::CallIn { .. }
                | ArcEffect::Colleagues { .. }
                | ArcEffect::Heat { .. }
        )
    }

    fn key(&self) -> &'static str {
        match self {
            ArcEffect::Opinion { .. } => "opinion",
            ArcEffect::Approval { .. } => "approval",
            ArcEffect::Favour { .. } => "favour",
            ArcEffect::Record { .. } => "record",
            ArcEffect::Standing { .. } => "standing",
            ArcEffect::Recovery { .. } => "recovery",
            ArcEffect::Displacement { .. } => "displacement",
            ArcEffect::Budget { .. } => "budget",
            ArcEffect::Treasury { .. } => "treasury",
            ArcEffect::Heat { .. } => "heat",
            ArcEffect::Learn { .. } => "learn",
            ArcEffect::LearnPlans { .. } => "learn_plans",
            ArcEffect::PlantRelief { .. } => "plant_relief",
            ArcEffect::Repay { .. } => "repay",
            ArcEffect::CallIn { .. } => "call_in",
            ArcEffect::Table { .. } => "table",
            ArcEffect::GovApproval { .. } => "gov_approval",
            ArcEffect::PlaceState { .. } => "place_state",
            ArcEffect::Close { .. } => "close",
            ArcEffect::Invest { .. } => "invest",
            ArcEffect::Inquiry => "inquiry",
            ArcEffect::Expose { .. } => "expose",
            ArcEffect::Awareness { .. } => "awareness",
            ArcEffect::Open { .. } => "open",
            ArcEffect::Stoppage { .. } => "stoppage",
            ArcEffect::PayRise { .. } => "pay_rise",
            ArcEffect::Cooling { .. } => "cooling",
            ArcEffect::Recount => "recount",
            ArcEffect::Scrutiny => "scrutiny",
            ArcEffect::Petition => "petition",
            ArcEffect::FactionShift { .. } => "faction_shift",
            ArcEffect::Removal { .. } => "removal",
            ArcEffect::Valence { .. } => "valence",
            ArcEffect::Colleagues { .. } => "colleagues",
        }
    }
}

/// What a role is cast to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleKind {
    Person,
    Area,
    Place,
    Jurisdiction,
    /// A place or an area (somewhere to be).
    Spot,
    /// A person or an area (something to learn of).
    Known,
    /// A place or a jurisdiction (a works, or a town: where a firm may go).
    Site,
    /// An area, a place or a jurisdiction (where something may open).
    Where,
    /// Whatever raised the arc.
    Subject,
}

impl ArcCast {
    pub fn kind(&self) -> RoleKind {
        match self {
            ArcCast::Occupation { .. }
            | ArcCast::Post { .. }
            | ArcCast::Rival
            | ArcCast::Creditor
            | ArcCast::Broker
            | ArcCast::Suspect
            | ArcCast::Contender { .. }
            | ArcCast::Accused
            | ArcCast::PartyColleague { .. } => RoleKind::Person,
            ArcCast::Area { .. } => RoleKind::Area,
            ArcCast::Place { .. }
            | ArcCast::Workplace { .. }
            | ArcCast::Plant { .. }
            | ArcCast::Works
            | ArcCast::Workings => RoleKind::Place,
            ArcCast::Jurisdiction { .. } => RoleKind::Jurisdiction,
            ArcCast::Subject => RoleKind::Subject,
        }
    }
}

impl RoleKind {
    fn accepts(self, got: RoleKind) -> bool {
        self == got
            || (self == RoleKind::Spot && matches!(got, RoleKind::Place | RoleKind::Area))
            || (self == RoleKind::Known && matches!(got, RoleKind::Person | RoleKind::Area))
            || (self == RoleKind::Site && matches!(got, RoleKind::Place | RoleKind::Jurisdiction))
            || (self == RoleKind::Where
                && matches!(
                    got,
                    RoleKind::Area | RoleKind::Place | RoleKind::Jurisdiction
                ))
    }

    fn word(self) -> &'static str {
        match self {
            RoleKind::Person => "a person",
            RoleKind::Area => "an area",
            RoleKind::Place => "a place",
            RoleKind::Jurisdiction => "a jurisdiction",
            RoleKind::Spot => "a place or an area",
            RoleKind::Known => "a person or an area",
            RoleKind::Site => "a place or a jurisdiction",
            RoleKind::Where => "an area, a place or a jurisdiction",
            RoleKind::Subject => "the subject",
        }
    }
}

/// A beat's weight in the chapter's budgets (task A2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BeatWeight {
    Climax,
    #[default]
    Significant,
    Minor,
}

/// What an option of a decision beat does to the run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OptionOutcome {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sets: Option<String>,
    /// Added to the run's heat.
    #[serde(default)]
    pub heat: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<GatedEffect>,
}

/// The arc's own choice in a conversation with a cast person (a talk
/// hook): the button, what the player says, and the replies, the first
/// whose conditions hold being said. The last has no conditions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArcChoiceDef {
    pub label_key: String,
    pub say_key: String,
    pub replies: Vec<ArcReplyDef>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArcReplyDef {
    pub key: String,
    /// Slots `speaker` and `player`, the arc's roles, the run's marks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<Condition>,
    /// They agree: the beat is done, and its own `sets`, `relief` and
    /// `effects` apply after this reply's.
    #[serde(default)]
    pub agrees: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sets: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<GatedEffect>,
    /// What the reply teaches about the arc (task A3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teaches: Option<Level>,
}

/// The beat kinds: seven riding on a system that exists, and the exchange
/// (DEC-112), a played scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(rename_all = "snake_case")]
#[schemars(tag = "type", !remote)]
pub enum BeatKind {
    /// A dilemma with the arc's cast (roles of the same ids). `on`: what
    /// each option does to the run; a default at the deadline counts.
    Decision {
        dilemma: ContentKey,
        #[serde(default)]
        weight: BeatWeight,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        on: BTreeMap<String, OptionOutcome>,
    },
    /// An ask (`from: ["arc"]`) from a cast person; the beat is done when
    /// it is kept.
    Ask { template: ContentKey, asker: String },
    /// The arc's own choice in a conversation with a cast person.
    Talk { with: String, choice: ArcChoiceDef },
    /// Something to do at a cast place or in a cast area.
    Visit {
        at: String,
        /// The button (no arguments: the place lists it).
        verb_key: String,
        outcome_key: String,
        #[serde(default)]
        time: VisitTime,
    },
    /// A story the outlets may run.
    Press { headline_key: String },
    /// An overheard line that holds while the stage does (its own
    /// conditions name the arc).
    Heard { line: ContentKey },
    /// A cast person acts: a keyed weekly draw at `weight`, scaled by
    /// their boldness.
    Move {
        actor: String,
        weight: f32,
        /// How Today and the skip summary report it.
        line_key: String,
    },
    /// A played scene of a few rounds (DEC-112; [`crate::exchange`]): the
    /// other side puts true things to the player, who answers with lines
    /// they have earned, before an audience bound from live state.
    Exchange(Box<crate::exchange::ArcExchangeDef>),
}
mandate_core::internally_tagged!(BeatKind, "type");

impl BeatKind {
    pub fn key(&self) -> &'static str {
        match self {
            BeatKind::Decision { .. } => "decision",
            BeatKind::Ask { .. } => "ask",
            BeatKind::Talk { .. } => "talk",
            BeatKind::Visit { .. } => "visit",
            BeatKind::Press { .. } => "press",
            BeatKind::Heard { .. } => "heard",
            BeatKind::Move { .. } => "move",
            BeatKind::Exchange(_) => "exchange",
        }
    }

    /// A beat the player takes with a command (quick mode and Places).
    pub fn player(&self) -> bool {
        matches!(
            self,
            BeatKind::Decision { .. }
                | BeatKind::Ask { .. }
                | BeatKind::Talk { .. }
                | BeatKind::Visit { .. }
                | BeatKind::Exchange(_)
        )
    }
}

/// Something a stage offers. `ArcBeat`, because `narrative::BeatDef` is a
/// scene's spoken line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ArcBeat {
    /// Unique in its stage.
    pub id: String,
    #[serde(flatten)]
    pub kind: BeatKind,
    /// Offered while these hold (the run's marks, heat and days; state).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<Condition>,
    /// Done at most once in a run (default).
    #[serde(default = "yes")]
    pub once: bool,
    /// A mark set when it is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sets: Option<String>,
    /// Heat it lowers when done.
    #[serde(default)]
    pub relief: f32,
    /// What doing it teaches about the arc (task A3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teaches: Option<Level>,
    /// Effects when it is done.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<GatedEffect>,
}

fn yes() -> bool {
    true
}

// --- What the engine does not do yet ----------------------------------------------------

/// What a template uses that the engine does not do yet (STAGED_ARCS §9),
/// in template order: the engine never raises a template with any.
pub fn not_yet(a: &ArcDef) -> Vec<String> {
    let mut out = Vec::new();
    if !a.requires.is_empty() {
        out.push(format!(
            "requires `{}` (no engine feature is registered yet)",
            a.requires.join("`, `")
        ));
    }
    for r in &a.roles {
        if matches!(r.cast, ArcCast::Subject) {
            out.push(format!(
                "role `{}`: a `subject` cast (the plant's and the fact's fuses, tasks A5a and A5c)",
                r.id
            ));
        }
    }
    let effect = |at: &str, e: &GatedEffect, out: &mut Vec<String>| {
        if matches!(
            e.effect,
            ArcEffect::GovApproval { .. } | ArcEffect::PlaceState { .. }
        ) {
            out.push(format!(
                "{at}: a `{}` effect (its owner's request, task A5)",
                e.effect.key()
            ));
        }
    };
    for s in &a.stages {
        if s.clock.as_ref().is_some_and(|c| c.from.is_some()) {
            out.push(format!(
                "stage `{}`: a clock read from the subject (task A5)",
                s.id
            ));
        }
        for e in &s.enter {
            effect(&format!("stage `{}`", s.id), e, &mut out);
        }
        for b in &s.beats {
            let at = format!("beat `{}.{}`", s.id, b.id);
            for e in &b.effects {
                effect(&at, e, &mut out);
            }
            match &b.kind {
                BeatKind::Decision { on, .. } => {
                    for e in on.values().flat_map(|o| o.effects.iter()) {
                        effect(&at, e, &mut out);
                    }
                }
                BeatKind::Talk { choice, .. } => {
                    for e in choice.replies.iter().flat_map(|r| r.effects.iter()) {
                        effect(&at, e, &mut out);
                    }
                }
                BeatKind::Exchange(x) => {
                    for e in x.outcome.values().flat_map(|o| o.effects.iter()) {
                        effect(&at, e, &mut out);
                    }
                    for n in x.not_yet() {
                        out.push(format!("{at}: {n}"));
                    }
                }
                _ => {}
            }
        }
        if let Some(x) = &s.exit {
            for e in &x.effects {
                effect(&format!("exit `{}`", s.id), e, &mut out);
            }
        }
    }
    out
}

/// What a template names that the engine parses and does nothing with
/// until its task (A3: the ledger and the view; A4: the stand-ins; A6: the
/// arcs that need it): the run is the same with or without it. A stage's
/// `climax` is not here: a run records its turn, and the director counts it.
pub fn inert(a: &ArcDef) -> Vec<String> {
    let mut out = Vec::new();
    if a.sides.is_some() {
        out.push("`sides`: for the stand-ins (A4)".to_string());
    }
    if !a.answers.is_empty() {
        out.push("`answers`: NPC agendas favour them (A6)".to_string());
    }
    for s in &a.stages {
        if s.hidden {
            out.push(format!("stage `{}`: `hidden` (the ledger, A3)", s.id));
        }
        if !s.goals.is_empty() {
            out.push(format!(
                "stage `{}`: `goals` (a goal's own conditions can read the `arc` condition)",
                s.id
            ));
        }
        if s.beats.iter().any(|b| {
            b.teaches.is_some()
                || matches!(&b.kind, BeatKind::Talk { choice, .. }
                    if choice.replies.iter().any(|r| r.teaches.is_some()))
        }) {
            out.push(format!(
                "stage `{}`: `teaches` (the arc's ledger subject, A3)",
                s.id
            ));
        }
        // An exit's `legacy_key` is the Legacy record's line for how the
        // arc ended (the career card, M6 note 23).
        if let Some(x) = &s.exit
            && x.follow_up.is_some()
        {
            out.push(format!("exit `{}`: `follow_up` (with the buyer, A6)", s.id));
        }
    }
    out
}

// --- Validation -------------------------------------------------------------------------

/// The marks a list of conditions reads (`arc_mark`), `any` included.
fn marks_read<'a>(cs: &'a [Condition], out: &mut BTreeSet<&'a str>) {
    let mut all = Vec::new();
    crate::condition::walk(cs, &mut all);
    for c in all {
        match c {
            Condition::ArcMark { mark, .. }
            | Condition::GroupOpinion {
                mark: Some(mark), ..
            } => {
                out.insert(mark.as_str());
            }
            _ => {}
        }
    }
}

struct Checker<'a> {
    b: &'a ContentBundle,
    a: &'a ArcDef,
    en: &'a BTreeSet<String>,
    en_text: &'a str,
    /// Arguments every key of this arc may use.
    provided: BTreeSet<String>,
    /// The people's role words (`$<role>_role`): only in text the view
    /// renders (a stage's story, a headline, a move), never in what the
    /// simulation's own commands hand back (a visit, a conversation).
    role_words: BTreeSet<String>,
    roles: Vec<&'a str>,
}

impl Checker<'_> {
    fn err(&self, issues: &mut Vec<Issue>, msg: String) {
        issues.push(Issue::error(&self.a.id, &msg));
    }

    /// A key the view renders: the cast's role words too.
    fn story(&self, key: &str, issues: &mut Vec<Issue>) {
        let words: Vec<&str> = self.role_words.iter().map(|s| s.as_str()).collect();
        self.key(key, &words, issues);
    }

    fn key(&self, key: &str, extra: &[&str], issues: &mut Vec<Issue>) {
        if !self.en.contains(key) {
            self.err(issues, format!("missing Fluent key `{key}` in locale en"));
            return;
        }
        for v in crate::asks::message_vars(self.en_text, key) {
            if !self.provided.contains(&v) && !extra.contains(&v.as_str()) {
                self.err(
                    issues,
                    format!("`{key}` uses `${v}`, which this arc does not provide"),
                );
            }
        }
    }

    fn role(&self, at: &str, role: &str, want: RoleKind, issues: &mut Vec<Issue>) {
        match self.a.role(role) {
            None => self.err(
                issues,
                format!("{at} names unknown role `{role}` (arc-role-uncast)"),
            ),
            Some(r) if !want.accepts(r.cast.kind()) => self.err(
                issues,
                format!("{at}: role `{role}` must be {}", want.word()),
            ),
            Some(_) => {}
        }
    }

    /// Conditions with the arc's roles as slots, checked for each tier.
    fn conditions(
        &self,
        at: ConditionUse,
        slots: &[&str],
        cs: &[Condition],
        issues: &mut Vec<Issue>,
    ) {
        for tier in &self.a.tiers {
            let site = Site::new(&self.a.id, at, slots).tier(*tier);
            let before = issues.len();
            crate::condition::check_all(self.b, &site, cs, issues);
            if issues.len() > before {
                // One tier's report is enough.
                break;
            }
        }
        // A scene read where the ending is decided names one of the arc's
        // own scenes.
        {
            let mut all = Vec::new();
            crate::condition::walk(cs, &mut all);
            for c in all {
                if let Condition::ArcScene { beat: Some(b), .. } = c {
                    let found = self.a.beats().any(|(st, x)| {
                        matches!(x.kind, BeatKind::Exchange(_))
                            && format!("{}.{}", st.id, x.id) == *b
                    });
                    if !found {
                        self.err(
                            issues,
                            format!("arc_scene: `{b}` is not a scene of this arc"),
                        );
                    }
                }
            }
        }
        // A run's conditions are decided inside the arcs' own step, where
        // the domain is not readable: they read the run, never other runs.
        if at != ConditionUse::ArcReply {
            let mut all = Vec::new();
            crate::condition::walk(cs, &mut all);
            if all.iter().any(|c| matches!(c, Condition::Arc { .. })) {
                self.err(
                    issues,
                    "an `arc` condition inside an arc: its own conditions read the run \
                     (`arc_mark`, `arc_heat`, `arc_days`), not other runs"
                        .into(),
                );
            }
        }
    }

    fn effects(&self, at: &str, es: &[GatedEffect], issues: &mut Vec<Issue>) {
        for e in es {
            self.conditions(ConditionUse::ArcGate, &self.roles, &e.when, issues);
            self.conditions(ConditionUse::ArcGate, &self.roles, &e.unless, issues);
            for (role, want) in e.effect.roles() {
                self.role(at, role, want, issues);
            }
            if matches!(e.effect, ArcEffect::LearnPlans { .. }) && self.a.scheme.is_none() {
                self.err(
                    issues,
                    format!("{at}: `learn_plans` teaches a scheme's plans, and the arc tells none"),
                );
            }
            let bad = match &e.effect {
                ArcEffect::Opinion { delta, memory, .. } => {
                    if let Some(m) = memory
                        && !crate::types::MEMORY_KINDS.contains(&m.as_str())
                    {
                        self.err(issues, format!("{at}: unknown memory kind `{m}`"));
                    }
                    !(-100.0..=100.0).contains(delta)
                }
                ArcEffect::Approval { delta, classes, .. } => {
                    !(-1.0..=1.0).contains(delta) || classes.iter().any(|c| *c > 2)
                }
                ArcEffect::GovApproval { delta, .. } => !(-1.0..=1.0).contains(delta),
                ArcEffect::Record { delta } => !(-1.0..=1.0).contains(delta),
                ArcEffect::Standing { delta } => !(-100.0..=100.0).contains(delta),
                ArcEffect::Recovery { repair, months, .. } => {
                    !(1.0..=4.0).contains(repair) || *months == 0 || *months > 36
                }
                ArcEffect::Heat { delta } => !(-1.0..=1.0).contains(delta),
                ArcEffect::Budget { factor, .. } => !(0.8..=1.25).contains(factor),
                ArcEffect::Learn { level, .. } | ArcEffect::LearnPlans { level } => {
                    *level == Level::Unknown
                }
                ArcEffect::PlantRelief { relief, months, .. } => {
                    !(-0.5..=0.5).contains(relief) || *months == 0 || *months > 36
                }
                ArcEffect::Invest { share, .. } => {
                    !(share.is_finite() && *share > 0.0 && *share <= 1.0)
                }
                ArcEffect::Stoppage { months, .. } => *months == 0 || *months > 12,
                ArcEffect::PayRise { share, .. } => {
                    !(share.is_finite() && *share > 0.0 && *share <= 0.3)
                }
                ArcEffect::Cooling { share } => {
                    !(share.is_finite() && *share > 0.0 && *share <= 1.0)
                }
                ArcEffect::FactionShift { delta, .. } => !(-0.5..=0.5).contains(delta),
                ArcEffect::Valence { delta, .. } => !(-1.0..=1.0).contains(delta),
                ArcEffect::Colleagues { delta, .. } => !(-100.0..=100.0).contains(delta),
                ArcEffect::Awareness { delta, classes, .. } => {
                    !(-1.0..=1.0).contains(delta) || classes.iter().any(|c| *c > 2)
                }
                ArcEffect::Open { kind, .. } => {
                    if self.b.place_kind(kind).is_none()
                        || crate::types::PSEUDO_PLACES.contains(&kind.as_str())
                    {
                        self.err(issues, format!("{at}: `open` names no place kind `{kind}`"));
                    }
                    false
                }
                ArcEffect::Favour { .. }
                | ArcEffect::Repay { .. }
                | ArcEffect::CallIn { .. }
                | ArcEffect::Table { .. }
                | ArcEffect::Displacement { .. }
                | ArcEffect::Treasury { .. }
                | ArcEffect::PlaceState { .. }
                | ArcEffect::Inquiry
                | ArcEffect::Recount
                | ArcEffect::Scrutiny
                | ArcEffect::Petition
                | ArcEffect::Removal { .. }
                | ArcEffect::Close { .. } => false,
                ArcEffect::Expose { kind, .. } => kind.is_empty(),
            };
            if bad {
                self.err(
                    issues,
                    format!("{at}: a `{}` effect is out of range", e.effect.key()),
                );
            }
        }
    }
}

/// Arguments an exchange's sentences may use beside the arc's own: the
/// thing a prompt or a line names, as names and keys (facts, never prose).
pub const EXCHANGE_ARGS: [&str; 29] = [
    "answer",
    "group",
    "worry",
    "law",
    "promise",
    "fact",
    "other",
    "second",
    "size",
    "n",
    "of",
    "round",
    "outcome",
    "last_day",
    "record",
    "crisis",
    "outlet",
    "pct",
    "matter",
    "where",
    "fault",
    "answered",
    "offer",
    "on_table",
    "bind",
    "law_state",
    "whose",
    "effect",
    "amount",
];

/// The sentences every scene shares (`locale/en/exchange.ftl`): labels,
/// costs and risks, locked reasons, how the room took it, the words the
/// audience strip needs.
pub fn exchange_shared_keys() -> Vec<String> {
    use crate::exchange::{MoveKind, Outcome};
    let mut out: Vec<String> = MoveKind::ALL
        .iter()
        .flat_map(|k| {
            // What it does, and what kind of line it is (its short name).
            [
                format!("exchange-label-{}", k.key()),
                format!("exchange-kind-{}", k.key()),
            ]
        })
        .collect();
    for k in [
        "record",
        "record-worry",
        "heard",
        "turn-unknown",
        "turn-nothing",
        "promise",
        "act",
        "second",
        "proof",
    ] {
        out.push(format!("exchange-locked-{k}"));
    }
    for k in [
        "cost-promise",
        "cost-remembers",
        "cost-aired",
        "cost-draft",
        "cost-retires",
        "cost-standing",
        "cost-denial",
        "cost-slot",
        "cost-second",
        "cost-public",
        "cost-table",
        "cost-vote",
        "risk-secondhand",
        "risk-slip",
        "risk-record",
        "risk-stance",
        "risk-word",
        "risk-figures",
        "risk-dodge",
        "note-votes",
        "note-cools",
        "room-well",
        "room-some",
        "room-flat",
        "room-badly",
        "room-failed",
        "group-elsewhere",
        "class-0",
        "class-1",
        "class-2",
        "answer-yes",
        "answer-no",
        "answer-maybe",
        "interrupt",
    ] {
        out.push(format!("exchange-{k}"));
    }
    for o in Outcome::ALL {
        out.push(format!("exchange-outcome-{}", o.key()));
    }
    out
}

/// `arc-turn-single-decision` (DEC-112, rule 1: a turn is never a single
/// decision): the stages marked `climax` whose only beat a player can take
/// is one decision, with no visit, talk, ask or exchange in them, as
/// (arc, stage).
pub fn single_decision_turns(b: &ContentBundle) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    for a in &b.arcs {
        for s in &a.stages {
            let taken: Vec<&ArcBeat> = s.beats.iter().filter(|x| x.kind.player()).collect();
            if s.climax && taken.len() == 1 && matches!(taken[0].kind, BeatKind::Decision { .. }) {
                out.push((a.id.as_str(), s.id.as_str()));
            }
        }
    }
    out
}

/// Lints of a pack that loads: findings that are warnings for now and
/// will be errors (`mandate-cli content validate` prints them and counts
/// them). They are kept out of `load`'s own warnings, which the base pack
/// keeps at none, until the arcs they name are rewritten (the arc content
/// task); then `arc-turn-single-decision` moves into validation as an
/// error.
pub fn lints(b: &ContentBundle) -> Vec<Issue> {
    let mut out: Vec<Issue> = single_decision_turns(b)
        .into_iter()
        .map(|(arc, stage)| {
            Issue::warning(
                arc,
                &format!(
                    "stage `{stage}`: its turn is one decision (arc-turn-single-decision): a \
                     turn is something the player does, with a visit, a talk, an ask or a scene"
                ),
            )
        })
        .collect();
    for (arc, beat) in unread_scenes(b) {
        out.push(Issue::warning(
            arc,
            &format!(
                "scene `{beat}`: how it ends reaches no ending (arc-scene-unread): no edge reads \
                 its outcome (`arc_scene`, or a mark an outcome sets) and no outcome acts on the \
                 matter itself (`recovery`, `plant_relief`, `displacement`, `budget`)"
            ),
        ));
    }
    out
}

/// The scenes (`<stage>.<beat>`) whose outcome reaches no ending: no edge
/// of the arc reads it (an `arc_scene` naming it or naming none, or a mark
/// one of its outcomes sets), and no outcome posts an effect on the matter
/// the edges read (repairs, a plant's margin, people leaving, a budget).
/// A room of the race's voters moves the race. An outcome that only moves
/// opinion, approval or the record changes how the ending is remembered,
/// not which ending it is.
pub fn unread_scenes(b: &ContentBundle) -> Vec<(&str, String)> {
    let mut out = Vec::new();
    // A verb's scene (`verb`) is the verb's result, not a turn of a story:
    // it has no ending to reach.
    for a in b.arcs.iter().filter(|a| a.verb.is_none()) {
        let mut edge_conds: Vec<&Condition> = Vec::new();
        for s in &a.stages {
            for e in &s.next {
                crate::condition::walk(&e.when, &mut edge_conds);
            }
        }
        for (s, beat) in a.beats() {
            let BeatKind::Exchange(x) = &beat.kind else {
                continue;
            };
            let key = format!("{}.{}", s.id, beat.id);
            let marks: Vec<&str> = x
                .outcome
                .values()
                .filter_map(|o| o.sets.as_deref())
                .collect();
            let read = edge_conds.iter().any(|c| match c {
                Condition::ArcScene { beat: b, .. } => b.as_ref().is_none_or(|b| *b == key),
                Condition::ArcMark { mark, .. } => marks.contains(&mark.as_str()),
                _ => false,
            });
            let acts = x.outcome.values().flat_map(|o| o.effects.iter()).any(|g| {
                matches!(
                    g.effect,
                    ArcEffect::Recovery { .. }
                        | ArcEffect::PlantRelief { .. }
                        | ArcEffect::Invest { .. }
                        | ArcEffect::Displacement { .. }
                        | ArcEffect::Budget { .. }
                        | ArcEffect::Treasury { .. }
                        | ArcEffect::Inquiry
                        | ArcEffect::Recount
                        | ArcEffect::Scrutiny
                        | ArcEffect::Petition
                        | ArcEffect::Expose { .. }
                )
            });
            // A room that is the race's voters moves the race itself,
            // which is what a campaign's ending reads.
            let race = x
                .audience
                .iter()
                .any(|d| d.of.as_deref() == Some(crate::exchange::OF_RACE));
            if !read && !acts && !race {
                out.push((a.id.as_str(), key));
            }
        }
    }
    out
}

impl Checker<'_> {
    /// An exchange beat (DEC-112; EXCHANGE_SCENES §9.4's static lints).
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn exchange<'m>(
        &self,
        at: &str,
        stage: &StageDef,
        beat: &'m ArcBeat,
        x: &'m crate::exchange::ArcExchangeDef,
        marks_set: &mut BTreeSet<&'m str>,
        marks_seen: &mut BTreeSet<&'m str>,
        marks_engine: &mut BTreeSet<&'static str>,
        issues: &mut Vec<Issue>,
    ) {
        use crate::exchange::{AudienceFrom, MoveKind, OF_HERE, OF_RACE, Outcome};
        let p = &self.b.exchange;
        let err = |issues: &mut Vec<Issue>, msg: String| self.err(issues, format!("{at}: {msg}"));
        if !stage.climax {
            err(
                issues,
                "a scene is held only at a turn: its stage is not `climax` \
                 (exchange-not-at-turn)"
                    .into(),
            );
        }
        if !beat.once {
            err(issues, "a scene is played once".into());
        }
        // A verb's scene may be held on a street (a speech): an area.
        let held = if self.a.verb.is_some() {
            RoleKind::Spot
        } else {
            RoleKind::Place
        };
        self.role(at, &x.at, held, issues);
        if self.a.role(&x.at).is_some_and(|r| r.optional) {
            err(issues, format!("its place `{}` must always be cast", x.at));
        }
        self.role(at, &x.sides.other, RoleKind::Person, issues);
        for r in x.sides.chair.iter().chain(x.sides.second.iter()) {
            self.role(at, r, RoleKind::Person, issues);
        }
        // Rounds and prompts.
        let rounds = x.rounds(p);
        if !(1..=5).contains(&rounds) {
            err(issues, "rounds are 1..5".into());
        }
        for n in 1..=rounds {
            let defs: Vec<_> = x.prompts.iter().filter(|r| r.round == n).collect();
            match defs.as_slice() {
                [] => err(issues, format!("round {n} has no prompts")),
                [r] => {
                    if r.from.is_empty() {
                        err(issues, format!("round {n} lists no source"));
                    } else if !r.from.last().is_some_and(|s| s.always()) {
                        err(
                            issues,
                            format!(
                                "round {n} can fall silent (exchange-no-fallback): its sources \
                                 can all be empty; end it in `top_worry` or `the_matter`"
                            ),
                        );
                    }
                    if r.by == crate::exchange::Speaker::Chair && x.sides.chair.is_none() {
                        err(
                            issues,
                            format!("round {n} is the chair's, and there is none"),
                        );
                    }
                }
                _ => err(issues, format!("round {n} is listed twice")),
            }
        }
        if x.prompts.iter().any(|r| r.round == 0 || r.round > rounds) {
            err(
                issues,
                format!("a prompt names a round outside 1..{rounds}"),
            );
        }
        // Moves.
        let has = |k: MoveKind| x.moves.contains(&k);
        let mut seen: Vec<MoveKind> = Vec::new();
        for k in &x.moves {
            if seen.contains(k) {
                err(issues, format!("move `{}` is listed twice", k.key()));
            }
            seen.push(*k);
        }
        if !has(MoveKind::Pass) {
            err(
                issues,
                "its `moves` lack `pass` (exchange-no-safe-move): one safe move is always there"
                    .into(),
            );
        }
        let campaign = {
            let mut all = Vec::new();
            crate::condition::walk(&self.a.raise, &mut all);
            all.iter()
                .any(|c| matches!(c, Condition::Campaigning { is: true }))
        };
        let adds = |k: MoveKind| x.prep.iter().any(|r| r.adds == Some(k));
        let sources: Vec<crate::exchange::SourceKind> = x
            .prompts
            .iter()
            .flat_map(|r| r.from.iter().copied())
            .collect();
        let never = |issues: &mut Vec<Issue>, k: MoveKind, why: &str| {
            err(
                issues,
                format!(
                    "move `{}` can never be offered (exchange-move-no-requirement): it needs {}, \
                     and {why}",
                    k.key(),
                    k.requirement().unwrap_or("nothing")
                ),
            );
        };
        if has(MoveKind::Second) && (x.sides.second.is_none() || !adds(MoveKind::Second)) {
            never(
                issues,
                MoveKind::Second,
                "the scene has no `second` side or no `prep` mark that adds it",
            );
        }
        if has(MoveKind::Promise) && !campaign {
            never(
                issues,
                MoveKind::Promise,
                "no campaign raises this arc (a promise outside one needs an ask, not built yet)",
            );
        }
        // `act` tables one of the arc's `answers`, or the live crisis's.
        // With neither in the pack it is never offered: a warning, since a
        // pack may drop its crises and keep the scene.
        if has(MoveKind::Act) && self.a.answers.is_empty() && self.b.crises.is_empty() {
            issues.push(Issue::warning(
                &self.a.id,
                &format!(
                    "{at}: move `act` can never be offered (exchange-move-no-requirement): the \
                     arc has no `answers` and the pack no crisis with any"
                ),
            ));
        }
        if has(MoveKind::Proof) && !adds(MoveKind::Proof) {
            never(issues, MoveKind::Proof, "no `prep` mark adds it");
        }
        if has(MoveKind::Own) && !sources.iter().any(|s| s.fault()) {
            never(
                issues,
                MoveKind::Own,
                "no round lists a fault of the player's",
            );
        }
        if has(MoveKind::Deny) && !sources.iter().any(|s| s.deniable()) {
            never(issues, MoveKind::Deny, "no round lists a fact to deny");
        }
        // A private table airs no secret, from either side (DEC-112,
        // the owner's answer 2).
        if x.table.is_some()
            && (sources.contains(&crate::exchange::SourceKind::HiddenFact)
                || has(MoveKind::Deny)
                || has(MoveKind::Proof))
        {
            err(
                issues,
                "a scene with a `table` is private (exchange-private-secret): it lists no \
                 `hidden_fact` source and no `deny` or `proof` line"
                    .into(),
            );
        }
        // The table (§2.4): what is wanted, and what may be put on it.
        if let Some(t) = &x.table {
            use crate::exchange::{TableOfferKind, TableWant};
            let mut votes = false;
            for w in &t.wants {
                match w {
                    TableWant::Vote { role, .. } => {
                        self.role(at, role, RoleKind::Person, issues);
                        votes = true;
                    }
                    TableWant::Relief { place } => {
                        self.role(at, place, RoleKind::Place, issues);
                    }
                }
            }
            if t.wants.is_empty() {
                err(issues, "a `table` names what is wanted (`wants`)".into());
            }
            if !has(MoveKind::Offer) || t.offers.is_empty() {
                err(
                    issues,
                    "a `table` has `offers` and the `offer` move (exchange-table-empty)".into(),
                );
            }
            let mut ids: Vec<&str> = Vec::new();
            for o in &t.offers {
                if o.id.is_empty() || ids.contains(&o.id.as_str()) {
                    err(issues, format!("offer `{}`: ids are unique", o.id));
                }
                ids.push(o.id.as_str());
                if !(0.0..=1.0).contains(&o.worth) {
                    err(issues, format!("offer `{}`: `worth` is 0..1", o.id));
                }
                if o.kind == TableOfferKind::Vote && !votes {
                    err(
                        issues,
                        format!("offer `{}` is a vote, and nothing wants one", o.id),
                    );
                }
                self.conditions(ConditionUse::ArcGate, &self.roles, &o.when, issues);
                marks_read(&o.when, marks_seen);
                self.effects(at, &o.effects, issues);
                for g in &o.effects {
                    marks_read(&g.when, marks_seen);
                    marks_read(&g.unless, marks_seen);
                }
                marks_set.extend(o.sets.as_deref());
            }
            if let Some(wt) = &t.watchers
                && (wt.from != AudienceFrom::Members || wt.power.is_none())
            {
                err(issues, "watchers are `members` with a `power`".into());
            }
        }
        // The audience.
        if x.audience.is_empty() || x.audience.len() > 5 {
            err(issues, "an audience is one to five sources".into());
        }
        let uncast = |issues: &mut Vec<Issue>, why: String| {
            err(issues, format!("{why} (exchange-audience-uncast)"));
        };
        let mut sure = false;
        for a in &x.audience {
            if a.max.is_some_and(|m| m == 0 || m > 5) {
                err(issues, "an audience's `max` is 1..5".into());
            }
            match a.from {
                AudienceFrom::Members => match a.power {
                    None => uncast(issues, "`members` needs a `power`".into()),
                    Some(power) => {
                        for tier in &self.a.tiers {
                            let held = self.b.constitutions.values().any(|c| {
                                c.tiers
                                    .iter()
                                    .filter(|t| t.tier == *tier)
                                    .any(|t| t.posts().any(|post| post.powers().contains(&power)))
                            });
                            if !held {
                                uncast(
                                    issues,
                                    format!(
                                        "no post of tier `{tier:?}` lists the power `{power:?}`"
                                    ),
                                );
                            }
                        }
                        sure = true;
                    }
                },
                AudienceFrom::Person => match a.role.as_deref() {
                    None => uncast(issues, "`person` needs a `role`".into()),
                    Some(r) => {
                        self.role(at, r, RoleKind::Person, issues);
                        sure |= self.a.role(r).is_some_and(|d| !d.optional);
                    }
                },
                _ => {
                    match a.of.as_deref().unwrap_or(OF_HERE) {
                        OF_HERE => {}
                        OF_RACE => {
                            if !campaign {
                                uncast(
                                    issues,
                                    "`of: race` in an arc a campaign does not raise".into(),
                                );
                            }
                        }
                        r => self.role(at, r, RoleKind::Spot, issues),
                    }
                    sure = true;
                }
            }
        }
        if !sure && !x.audience.is_empty() {
            uncast(
                issues,
                "its only groups are optional people: the scene could have no audience".into(),
            );
        }
        // Preparation.
        for r in &x.prep {
            let parts = usize::from(r.removes.is_some())
                + usize::from(r.adds.is_some())
                + usize::from(!r.bars.is_empty());
            if r.mark.is_empty() || parts != 1 {
                err(
                    issues,
                    "a `prep` names a mark and one of `removes`, `adds`, `bars`".into(),
                );
            }
            if r.adds
                .is_some_and(|k| !matches!(k, MoveKind::Second | MoveKind::Proof))
            {
                err(issues, "a `prep` adds `second` or `proof`".into());
            }
            if r.evidence.is_some_and(|e| !(0.0..=1.0).contains(&e))
                || (r.evidence.is_some() && r.adds != Some(MoveKind::Proof))
            {
                err(
                    issues,
                    "`evidence` is 0..1 and comes with `adds: proof`".into(),
                );
            }
            marks_seen.insert(r.mark.as_str());
        }
        // The features.
        if x.temper
            .as_ref()
            .is_some_and(|t| !(0.0..=1.0).contains(&t.drag))
        {
            err(issues, "a temper's `drag` is 0..1".into());
        }
        // Outcomes: what each end state does to the run.
        for (o, out) in &x.outcome {
            if !(-1.0..=1.0).contains(&out.heat) {
                err(issues, format!("outcome `{}`: heat is −1..1", o.key()));
            }
            self.effects(at, &out.effects, issues);
            for g in &out.effects {
                marks_read(&g.when, marks_seen);
                marks_read(&g.unless, marks_seen);
            }
            marks_set.extend(out.sets.as_deref());
        }
        // The marks a kind of line leaves (`promised`, `aired`, `owned`,
        // `denied`) are set by the engine: a gate may read one, and none
        // need be read.
        for k in &x.moves {
            marks_engine.extend(k.mark());
        }
        for (path, v) in &x.params {
            if let Err(e) = p.with(path, *v) {
                err(issues, format!("params: {e}"));
            }
        }
        // Text: every sentence the engine can name.
        let mut extra: Vec<&str> = EXCHANGE_ARGS.to_vec();
        extra.extend(self.role_words.iter().map(|s| s.as_str()));
        let key = |k: String, issues: &mut Vec<Issue>| self.key(&k, &extra, issues);
        let t = &x.text;
        let mut done: Vec<crate::exchange::SourceKind> = Vec::new();
        for s in &sources {
            if done.contains(s) {
                continue;
            }
            done.push(*s);
            for n in 1..=p.prompt_variants {
                key(format!("{t}-prompt-{}-{n}", s.key()), issues);
            }
        }
        for k in &x.moves {
            // A term on a table is said in its own words: several are on
            // offer at once.
            let terms: Vec<String> = match &x.table {
                Some(table) if *k == crate::exchange::MoveKind::Offer => {
                    table.offers.iter().map(|o| format!("-{}", o.id)).collect()
                }
                _ => vec![String::new()],
            };
            for term in &terms {
                for n in 1..=p.say_variants {
                    key(format!("{t}-say-{}{term}-{n}", k.key()), issues);
                }
            }
            if k.answerable() {
                key(format!("{t}-reply-{}", k.key()), issues);
            }
        }
        for o in Outcome::ALL {
            key(format!("{t}-result-{}", o.key()), issues);
            key(format!("{t}-headline-{}", o.key()), issues);
            // The other side's last word to the player's face.
            if o != Outcome::Absent {
                key(format!("{t}-closing-{}", o.key()), issues);
            }
        }
        // The scene's name on Today and on the arc's sheet.
        key(format!("{t}-title"), issues);
        key(format!("{t}-open"), issues);
        key(format!("{t}-left"), issues);
        key(format!("{t}-offer"), issues);
        if let Some(table) = &x.table {
            for o in &table.offers {
                key(format!("{t}-offer-{}", o.id), issues);
            }
            for w in &table.wants {
                let kind = match w {
                    crate::exchange::TableWant::Vote { .. } => "vote",
                    crate::exchange::TableWant::Relief { .. } => "relief",
                };
                key(format!("{t}-want-{kind}"), issues);
            }
        }
    }
}

/// The longest turn an arc can be played in: the campaign's and the
/// governing turns of the tiers it runs in (`tuning.turn_days`).
pub fn longest_turn_days(b: &ContentBundle, a: &ArcDef) -> u32 {
    let t = &b.tuning.turn_days;
    a.tiers
        .iter()
        .map(|tier| match tier {
            crate::TierKey::Local => t.governing_local,
            crate::TierKey::Regional => t.governing_regional,
            crate::TierKey::National => t.governing_national,
        })
        .chain([t.campaign])
        .max()
        .map_or(1, u32::from)
}

/// A stage with a scene whose clock can fall sooner than a turn
/// (`exchange-window-short`): the engine holds the clock to a turn's
/// length, so the content's range is not what is played.
pub fn short_scene_window(b: &ContentBundle, a: &ArcDef) -> Option<String> {
    let turn = longest_turn_days(b, a);
    let short: Vec<String> = a
        .stages
        .iter()
        .filter(|s| {
            s.beats
                .iter()
                .any(|x| matches!(x.kind, BeatKind::Exchange(_)))
        })
        .filter_map(|s| {
            let lo = s.clock.as_ref()?.days?[0];
            (lo < turn).then(|| format!("`{}` ({lo} days)", s.id))
        })
        .collect();
    (!short.is_empty()).then(|| {
        format!(
            "stage {}: a scene's clock is shorter than a turn of {turn} days \
             (exchange-window-short): the engine holds it to a turn, so the scene \
             is on offer for one turn the player can act in",
            short.join(", ")
        )
    })
}

pub(crate) fn validate(b: &ContentBundle, issues: &mut Vec<Issue>) {
    // The exchange's own constants.
    for msg in b.exchange.problems() {
        issues.push(Issue::error("exchange_params", &msg));
    }
    for c in b
        .exchange
        .unknown_worries(&|c| b.concerns.iter().any(|x| x.id == c))
    {
        issues.push(Issue::warning(
            "exchange_params",
            &format!("`worries`: unknown concern `{c}` (it has no reading)"),
        ));
    }
    if b.arcs.is_empty() {
        return;
    }
    let en_text = b.locale_text("en");
    let en = crate::validate::fluent_keys(&en_text);
    // The sentences every scene shares, once a pack has a scene.
    if b.arcs.iter().any(|a| {
        a.beats()
            .any(|(_, x)| matches!(x.kind, BeatKind::Exchange(_)))
    }) {
        for k in exchange_shared_keys() {
            if !en.contains(&k) {
                issues.push(Issue::error(
                    "exchange",
                    &format!("missing Fluent key `{k}` in locale en"),
                ));
            }
        }
    }
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    let mut verbs: Vec<SceneVerbKey> = Vec::new();
    for a in &b.arcs {
        let owner = a.id.as_str();
        let err = |issues: &mut Vec<Issue>, msg: String| issues.push(Issue::error(owner, &msg));
        if !ids.insert(owner) {
            err(issues, "arc ids must be unique".into());
        }
        if !a.id.starts_with("arc.") {
            err(issues, "arc ids start with `arc.`".into());
        }
        if a.tiers.is_empty() {
            err(issues, "an arc lists the tiers it may run in".into());
        }
        if let Some(k) = &a.kind
            && (k.is_empty()
                || !k
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
        {
            err(
                issues,
                format!("kind `{k}` is a plain id (lowercase letters, digits, `_`)"),
            );
        }
        if a.cooldown_days > 36_500 || a.min_career_days > 3650 {
            err(
                issues,
                "cooldown_days and min_career_days are out of range".into(),
            );
        }
        if let Some([lo, hi]) = a.stagger_days
            && (lo > hi || hi > 3650)
        {
            err(
                issues,
                "stagger_days is [least, most] days, at most 3650".into(),
            );
        }
        if a.opportunity && (a.stagger_days.is_some() || a.standing.is_some()) {
            err(
                issues,
                "an opportunity waits for a quiet place: it takes no stagger_days and is not a standing arc".into(),
            );
        }
        if !(0.0..=1.0).contains(&a.heat.start)
            || a.heat
                .floor
                .as_ref()
                .is_some_and(|f| !(0.0..=100.0).contains(&f.scale))
        {
            err(
                issues,
                "heat start is 0..1 and a floor's scale 0..100".into(),
            );
        }
        for t in &a.answers {
            if !b.policies.contains_key(t) && b.family(t).is_none() {
                err(issues, format!("answers: unknown policy or family `{t}`"));
            }
        }
        // A standing arc holds no place, so it has no rank for one.
        if a.standing.is_some() && !a.rank.is_matter() {
            err(
                issues,
                "a standing arc runs beside the places for arcs: it takes no `rank`".into(),
            );
        }
        if let Some(msg) = short_scene_window(b, a) {
            issues.push(Issue::warning(owner, &msg));
        }

        // Roles: unique, and a `near` names an earlier role of the right kind.
        let mut roles: Vec<&str> = Vec::new();
        for r in &a.roles {
            if roles.contains(&r.id.as_str())
                || ["speaker", "about", "player"].contains(&r.id.as_str())
                || COMMON_ARGS.contains(&r.id.as_str())
            {
                err(
                    issues,
                    format!("role `{}` is taken (unique, and not a common name)", r.id),
                );
            }
            let near = |n: &Option<String>, issues: &mut Vec<Issue>| {
                if let Some(n) = n {
                    let ok = a
                        .roles
                        .iter()
                        .take_while(|x| x.id != r.id)
                        .any(|x| &x.id == n && x.cast.kind() == RoleKind::Area);
                    if !ok {
                        err(
                            issues,
                            format!("role `{}`: `near` names an earlier area role", r.id),
                        );
                    }
                }
            };
            match &r.cast {
                ArcCast::Occupation {
                    occupations,
                    near: n,
                    at,
                } => {
                    if occupations.is_empty() {
                        err(issues, format!("role `{}` needs occupations", r.id));
                    }
                    for o in occupations {
                        if b.occupation(o).is_none() {
                            err(issues, format!("role `{}`: unknown occupation `{o}`", r.id));
                        }
                    }
                    near(n, issues);
                    if let Some(p) = at {
                        let ok = a
                            .roles
                            .iter()
                            .take_while(|x| x.id != r.id)
                            .any(|x| &x.id == p && x.cast.kind() == RoleKind::Place);
                        if !ok {
                            err(
                                issues,
                                format!("role `{}`: `at` names an earlier place role", r.id),
                            );
                        }
                    }
                }
                ArcCast::Place { kinds, near: n } => {
                    if kinds.is_empty() {
                        err(issues, format!("role `{}` needs place kinds", r.id));
                    }
                    for k in kinds {
                        if b.place_kind(k).is_none()
                            || crate::types::PSEUDO_PLACES.contains(&k.as_str())
                        {
                            err(issues, format!("role `{}`: unknown place kind `{k}`", r.id));
                        }
                    }
                    near(n, issues);
                }
                ArcCast::Area {
                    pick,
                    // `most_exposed` without a hazard reads the damage of
                    // any strike (a story told whatever struck: the clear-up).
                    hazard: _,
                    concern,
                    place,
                } => {
                    match (*pick == AreaPick::MostWorried, concern) {
                        (true, None) => err(
                            issues,
                            format!("role `{}`: `most_worried` needs a concern", r.id),
                        ),
                        // A pack may remove a concern: the pick then goes by
                        // the least pleased alone.
                        (true, Some(k)) if b.concern_index(k).is_none() => {
                            issues.push(Issue::warning(
                                owner,
                                &format!(
                                    "role `{}`: unknown concern `{k}` (the area least pleased is picked)",
                                    r.id
                                ),
                            ));
                        }
                        (false, Some(_)) => err(
                            issues,
                            format!("role `{}`: `concern` is read by `most_worried` only", r.id),
                        ),
                        _ => {}
                    }
                    if let Some(p) = place {
                        let ok = a
                            .roles
                            .iter()
                            .take_while(|x| x.id != r.id)
                            .any(|x| &x.id == p && x.cast.kind() == RoleKind::Place);
                        if !ok {
                            err(
                                issues,
                                format!("role `{}`: `place` names an earlier place role", r.id),
                            );
                        }
                    }
                }
                ArcCast::Workplace { of } | ArcCast::PartyColleague { of, .. } => {
                    let ok = a
                        .roles
                        .iter()
                        .take_while(|x| x.id != r.id)
                        .any(|x| &x.id == of && x.cast.kind() == RoleKind::Person);
                    if !ok {
                        err(
                            issues,
                            format!("role `{}`: `of` names an earlier person role", r.id),
                        );
                    }
                }
                ArcCast::Post { .. }
                | ArcCast::Rival
                | ArcCast::Creditor
                | ArcCast::Broker
                | ArcCast::Jurisdiction { .. }
                | ArcCast::Plant { .. }
                | ArcCast::Works
                | ArcCast::Suspect
                | ArcCast::Contender { .. }
                | ArcCast::Accused
                | ArcCast::Workings
                | ArcCast::Subject => {}
            }
            roles.push(&r.id);
        }
        if let Some(s) = &a.sides {
            for x in [&s.ally, &s.opponent] {
                if a.role(x).is_none() {
                    err(issues, format!("sides names unknown role `{x}`"));
                }
            }
        }
        // A scheme's schemer is a person the arc always casts.
        if let Some(sc) = &a.scheme {
            match a.role(&sc.schemer) {
                Some(r) if r.cast.kind() == RoleKind::Person && !r.optional => {}
                _ => err(
                    issues,
                    format!(
                        "scheme: the schemer `{}` is not a required person role",
                        sc.schemer
                    ),
                ),
            }
            if a.standing.is_some() || a.opportunity {
                err(
                    issues,
                    "a scheme is neither standing nor an opportunity".into(),
                );
            }
        }

        // What the text may use: the cast (and whether an optional role is,
        // `<role>_cast`), the common arguments, the facts'.
        let mut provided: BTreeSet<String> = COMMON_ARGS.iter().map(|s| s.to_string()).collect();
        let mut role_words = BTreeSet::new();
        for r in &a.roles {
            provided.insert(r.id.clone());
            if r.optional {
                provided.insert(format!("{}{PRESENCE_SUFFIX}", r.id));
            }
            if r.cast.kind() == RoleKind::Person {
                role_words.insert(format!("{}_role", r.id));
            }
        }
        for f in &a.facts {
            if let Some(p) = f.provides() {
                // An argument named `<x>_key` is the text of that key as
                // `$x` (the client resolves it).
                let stems: Vec<String> = p
                    .iter()
                    .filter_map(|k| k.strip_suffix("_key").map(String::from))
                    .collect();
                provided.extend(p);
                provided.extend(stems);
            }
        }
        let ck = Checker {
            b,
            a,
            en: &en,
            en_text: &en_text,
            provided,
            role_words,
            roles: roles.clone(),
        };
        ck.conditions(ConditionUse::ArcRaise, &[], &a.raise, issues);
        // Raised by the world: by conditions at the jurisdiction, or by
        // who its cast binds to and what holds of them (`given`).
        if a.raise.is_empty() && a.given.is_empty() && a.verb.is_none() {
            err(
                issues,
                "an arc is raised by conditions over simulated state: `raise` and `given` \
                 are both empty"
                    .into(),
            );
        }
        ck.conditions(ConditionUse::ArcGate, &roles, &a.given, issues);
        ck.conditions(ConditionUse::ArcFacts, &roles, &a.facts, issues);
        ck.story(&a.title_key, issues);
        if let Some(f) = &a.frame {
            if !f.pitch_key.starts_with("pitch-") {
                err(issues, "a frame's line is a `pitch-*` key".into());
            }
            // Built from facts, without the cast's role words; a
            // challenger's also from its race's.
            let extra: &[&str] = if f.challenger { CHALLENGER_ARGS } else { &[] };
            ck.key(&f.pitch_key, extra, issues);
            if let Some(k) = &f.standfirst_key {
                if !k.starts_with("pitch-") {
                    err(issues, "a frame's standfirst is a `pitch-*` key".into());
                }
                ck.key(k, extra, issues);
            }
            if let Some(p) = &f.post {
                ck.role("frame", &p.seat_for, RoleKind::Area, issues);
            }
            if let Some(x) = &f.secret {
                match b.secrets.kind(&x.kind) {
                    None => err(issues, format!("frame secret: no secret kind `{}`", x.kind)),
                    Some(k) => {
                        for role in x.cast.keys() {
                            if !k.seed.roles().contains(&role.as_str()) {
                                err(
                                    issues,
                                    format!("frame secret: `{}` casts no `{role}`", x.kind),
                                );
                            }
                        }
                    }
                }
                if !x.cast.contains_key("subject") {
                    err(issues, "frame secret: cast its `subject`".into());
                }
                for role in x.cast.values() {
                    ck.role("frame secret", role, RoleKind::Person, issues);
                }
                for k in std::iter::once(&x.pitch_key).chain(x.standfirst_key.as_ref()) {
                    if !k.starts_with("pitch-") {
                        err(issues, "a frame secret's lines are `pitch-*` keys".into());
                    }
                    ck.key(k, extra, issues);
                }
            }
            // A challenger stands for the seat the start rule picks, in a
            // campaign: the run is a standing arc of the campaign's.
            if f.challenger && f.post.is_some() {
                err(
                    issues,
                    "a challenger's frame names no seat (the start rule picks it)".into(),
                );
            }
            if f.challenger && a.standing != Some(Standing::Campaign) {
                err(
                    issues,
                    "a challenger's frame is a campaign's standing arc's".into(),
                );
            }
            if let Some(p) = &f.picture {
                let kind = if p.plot {
                    RoleKind::Area
                } else {
                    RoleKind::Spot
                };
                ck.role("frame picture", &p.role, kind, issues);
                if !p.caption_key.starts_with("pitch-") {
                    err(
                        issues,
                        "a frame's picture caption is a `pitch-*` key".into(),
                    );
                }
                ck.key(&p.caption_key, extra, issues);
            }
        }

        // A verb's scene (§17): one stage, its turn, holding one scene. It
        // is never raised and never ends by an edge: the graph's rules are
        // an arc's, not a scene's.
        if let Some(verb) = a.verb {
            if verbs.contains(&verb) {
                err(
                    issues,
                    format!("a second scene for the verb `{}`", verb.key()),
                );
            }
            verbs.push(verb);
            if a.frame.is_some() || a.standing.is_some() || a.opportunity || a.scheme.is_some() {
                err(
                    issues,
                    "a verb's scene is opened by its verb: no frame, standing, opportunity or scheme"
                        .into(),
                );
            }
            let (mut set, mut seen, mut engine) =
                (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
            match a.stages.as_slice() {
                [s] if s.exit.is_none() && s.next.is_empty() => match s.beats.as_slice() {
                    [beat] => match &beat.kind {
                        BeatKind::Exchange(x) => {
                            let at = format!("beat `{}.{}`", s.id, beat.id);
                            ck.exchange(&at, s, beat, x, &mut set, &mut seen, &mut engine, issues);
                            if !x.outcome.is_empty() {
                                err(
                                    issues,
                                    format!(
                                        "{at}: a verb's scene has no run to mark: no `outcome`"
                                    ),
                                );
                            }
                        }
                        _ => err(issues, "a verb's scene holds an exchange beat".into()),
                    },
                    _ => err(issues, "a verb's scene holds one beat".into()),
                },
                _ => err(
                    issues,
                    "a verb's scene is one stage, with no edges and no exit".into(),
                ),
            }
            continue;
        }

        // Stages: unique ids, a graph with exits, every stage ending on time.
        let n = a.stages.len();
        if n < 2 {
            err(issues, "an arc needs at least a stage and an exit".into());
        }
        let index = |id: &str| a.stages.iter().position(|s| s.id == id);
        let mut marks_set: BTreeSet<&str> = BTreeSet::new();
        let mut marks_seen: BTreeSet<&str> = BTreeSet::new();
        let mut exchange_stages: Vec<usize> = Vec::new();
        let mut marks_engine: BTreeSet<&'static str> = BTreeSet::new();
        let mut out_edges: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (si, s) in a.stages.iter().enumerate() {
            let at = format!("stage `{}`", s.id);
            if a.stages.iter().take(si).any(|x| x.id == s.id) {
                err(issues, format!("{at}: stage ids must be unique"));
            }
            ck.story(&s.key, issues);
            if let Some(k) = &s.move_key {
                ck.story(k, issues);
                if a.scheme.is_none() {
                    err(issues, format!("{at}: a `move_key` is a scheme's"));
                }
            }
            if !(0.0..=0.5).contains(&s.rise) {
                err(issues, format!("{at}: rise is 0..0.5 a week"));
            }
            if let Some(c) = &s.clock {
                if c.placed && c.from.is_some() {
                    err(
                        issues,
                        format!("{at}: a placed clock is a draw in a range (never the subject's)"),
                    );
                }
                if c.from.is_some() == (c.days.is_some() || c.before_budget_year.is_some()) {
                    err(
                        issues,
                        format!(
                            "{at}: a clock has `days`, `before_budget_year` (or both), or `from`"
                        ),
                    );
                }
                if let Some([lo, hi]) = c.days
                    && (lo == 0 || lo > hi || hi > 3650)
                {
                    err(issues, format!("{at}: clock days are 1..3650, min ≤ max"));
                }
                if let Some([least, most]) = c.before_budget_year
                    && (least == 0 || least > most || most > 366)
                {
                    err(
                        issues,
                        format!("{at}: `before_budget_year` is [least, most] days, 1..366"),
                    );
                }
            }
            for g in &s.goals {
                ck.role(&at, &g.role, RoleKind::Person, issues);
                if b.goal(&g.goal).is_none() {
                    err(issues, format!("{at}: unknown goal `{}`", g.goal));
                }
            }
            ck.effects(&at, &s.enter, issues);
            match &s.exit {
                Some(x) => {
                    if si == 0 {
                        err(issues, format!("{at}: the first stage is not an exit"));
                    }
                    if !s.next.is_empty() || !s.beats.is_empty() || s.clock.is_some() {
                        err(
                            issues,
                            format!("{at}: an exit has no beats, edges or clock"),
                        );
                    }
                    if x.effects.is_empty() {
                        err(
                            issues,
                            format!(
                                "{at}: an exit without effects (arc-exit-no-effects): an ending \
                                 has consequences the owning systems apply"
                            ),
                        );
                    }
                    ck.effects(&at, &x.effects, issues);
                    for g in &x.effects {
                        marks_read(&g.when, &mut marks_seen);
                        marks_read(&g.unless, &mut marks_seen);
                    }
                    for k in x.headline_key.iter().chain(x.legacy_key.iter()) {
                        ck.story(k, issues);
                    }
                    match &x.moment {
                        Some(m) => {
                            ck.story(&m.line_key, issues);
                            ck.role(&at, &m.speaker, RoleKind::Person, issues);
                            if a.role(&m.speaker).is_some_and(|r| r.optional) {
                                err(
                                    issues,
                                    format!(
                                        "{at}: `moment.speaker` `{}` is optional: it is a role \
                                         that is always cast",
                                        m.speaker
                                    ),
                                );
                            }
                        }
                        None if a.rank == ArcRank::Crisis => err(
                            issues,
                            format!("{at}: a crisis's ending is told by someone (`moment`)"),
                        ),
                        None => {}
                    }
                    if let Some(f) = &x.follow_up
                        && !b.arcs.iter().any(|y| &y.id == f)
                    {
                        err(issues, format!("{at}: unknown follow-up arc `{f}`"));
                    }
                }
                None => {
                    if s.next.is_empty() {
                        err(issues, format!("{at}: a stage needs edges or an exit"));
                    }
                    // §1.4: every stage ends on time.
                    if s.next.last().is_some_and(|e| !e.on_time()) {
                        err(
                            issues,
                            format!(
                                "{at}: its last edge is not on time alone (arc-stuck): a stage \
                                 ends on its days or its clock whatever else happens"
                            ),
                        );
                    }
                }
            }
            for e in &s.next {
                match index(&e.to) {
                    Some(t) if t == si => err(issues, format!("{at}: an edge to itself")),
                    Some(t) => out_edges[si].push(t),
                    None => err(issues, format!("{at}: an edge to unknown stage `{}`", e.to)),
                }
                ck.conditions(ConditionUse::ArcEdge, &roles, &e.when, issues);
                marks_read(&e.when, &mut marks_seen);
                if e.when.is_empty() && e.after_days == 0 && e.clock_within_days.is_none() {
                    err(
                        issues,
                        format!("{at}: the edge to `{}` has no condition at all", e.to),
                    );
                }
                if e.after_days > 3650 || e.clock_within_days.is_some_and(|d| d > 3650) {
                    err(issues, format!("{at}: an edge's days are at most 3650"));
                }
            }
            // Beats.
            for (bi, beat) in s.beats.iter().enumerate() {
                let at = format!("beat `{}.{}`", s.id, beat.id);
                if s.beats.iter().take(bi).any(|x| x.id == beat.id) {
                    err(issues, format!("{at}: beat ids are unique in a stage"));
                }
                if beat.id.is_empty() || beat.id.contains('.') || s.id.contains('.') {
                    err(issues, format!("{at}: ids are not empty and have no dot"));
                }
                if !(0.0..=1.0).contains(&beat.relief) {
                    err(issues, format!("{at}: relief is 0..1"));
                }
                ck.conditions(ConditionUse::ArcGate, &roles, &beat.when, issues);
                marks_read(&beat.when, &mut marks_seen);
                ck.effects(&at, &beat.effects, issues);
                for g in &beat.effects {
                    marks_read(&g.when, &mut marks_seen);
                    marks_read(&g.unless, &mut marks_seen);
                }
                marks_set.extend(beat.sets.as_deref());
                match &beat.kind {
                    BeatKind::Decision { dilemma, on, .. } => match b.dilemma(dilemma) {
                        None => err(issues, format!("{at}: unknown dilemma `{dilemma}`")),
                        Some(d) => {
                            // A role the arc shares is the run's (a person or
                            // an area it always casts); one it lacks (a bill)
                            // is cast by the narrative as the decision opens.
                            for r in &d.roles {
                                match a.role(&r.id) {
                                    None => {}
                                    Some(x)
                                        if matches!(
                                            x.cast.kind(),
                                            RoleKind::Person | RoleKind::Area
                                        ) && !x.optional => {}
                                    Some(_) => err(
                                        issues,
                                        format!(
                                            "{at}: `{dilemma}` casts role `{}`, which is not a \
                                             required person or area role of the arc",
                                            r.id
                                        ),
                                    ),
                                }
                            }
                            for (o, out) in on {
                                if !d.options.iter().any(|x| &x.id == o) {
                                    err(issues, format!("{at}: `{dilemma}` has no option `{o}`"));
                                }
                                if !(-1.0..=1.0).contains(&out.heat) {
                                    err(issues, format!("{at}: an option's heat is −1..1"));
                                }
                                ck.effects(&at, &out.effects, issues);
                                marks_set.extend(out.sets.as_deref());
                            }
                        }
                    },
                    BeatKind::Ask { template, asker } => {
                        ck.role(&at, asker, RoleKind::Person, issues);
                        match b.ask(template) {
                            None => err(issues, format!("{at}: unknown ask `{template}`")),
                            Some(t) => {
                                if t.from != [crate::asks::AskFrom::Arc] {
                                    err(
                                        issues,
                                        format!(
                                            "{at}: `{template}` must come `from: [\"arc\"]` only"
                                        ),
                                    );
                                }
                                for r in &t.roles {
                                    if a.role(&r.id)
                                        .is_some_and(|x| x.cast.kind() != RoleKind::Person)
                                    {
                                        err(
                                            issues,
                                            format!(
                                                "{at}: `{template}` shares role `{}` with the \
                                                 arc, where it is not a person",
                                                r.id
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    BeatKind::Talk { with, choice } => {
                        ck.role(&at, with, RoleKind::Person, issues);
                        let talk = ["speaker", "player"];
                        ck.key(&choice.label_key, &talk, issues);
                        ck.key(&choice.say_key, &talk, issues);
                        if choice.replies.is_empty() {
                            err(issues, format!("{at}: a choice needs replies"));
                        }
                        if choice.replies.last().is_some_and(|r| !r.when.is_empty()) {
                            err(
                                issues,
                                format!("{at}: the last reply has no conditions (always one)"),
                            );
                        }
                        if !choice.replies.iter().any(|r| r.agrees) {
                            err(issues, format!("{at}: no reply agrees"));
                        }
                        let slots: Vec<&str> = talk.iter().copied().chain(roles.clone()).collect();
                        for r in &choice.replies {
                            ck.key(&r.key, &talk, issues);
                            ck.conditions(ConditionUse::ArcReply, &slots, &r.when, issues);
                            marks_read(&r.when, &mut marks_seen);
                            ck.effects(&at, &r.effects, issues);
                            marks_set.extend(r.sets.as_deref());
                        }
                    }
                    BeatKind::Visit {
                        at: place,
                        verb_key,
                        outcome_key,
                        ..
                    } => {
                        ck.role(&at, place, RoleKind::Spot, issues);
                        // The place's verb list has no arguments.
                        if en.contains(verb_key)
                            && !crate::asks::message_vars(&en_text, verb_key).is_empty()
                        {
                            err(
                                issues,
                                format!("{at}: `{verb_key}` is a button: it takes no arguments"),
                            );
                        }
                        ck.key(verb_key, &[], issues);
                        ck.key(outcome_key, &[], issues);
                    }
                    BeatKind::Press { headline_key } => ck.story(headline_key, issues),
                    BeatKind::Heard { line } => match b.overheard.iter().find(|l| &l.id == line) {
                        None => err(issues, format!("{at}: unknown overheard line `{line}`")),
                        Some(l) => {
                            let mut all = Vec::new();
                            crate::condition::walk(&l.when, &mut all);
                            let names = all.iter().any(|c| {
                                matches!(c, Condition::Arc { arc, stages, .. }
                                        if arc == &a.id && stages.contains(&s.id))
                            });
                            if !names {
                                err(
                                    issues,
                                    format!(
                                        "{at}: `{line}` has no `arc` condition naming this \
                                             stage (it would be heard whatever the arc does)"
                                    ),
                                );
                            }
                        }
                    },
                    BeatKind::Move {
                        actor,
                        weight,
                        line_key,
                    } => {
                        ck.role(&at, actor, RoleKind::Person, issues);
                        if !(0.0..=1.0).contains(weight) {
                            err(issues, format!("{at}: a move's weekly weight is 0..1"));
                        }
                        ck.story(line_key, issues);
                    }
                    BeatKind::Exchange(x) => {
                        exchange_stages.push(si);
                        ck.exchange(
                            &at,
                            s,
                            beat,
                            x,
                            &mut marks_set,
                            &mut marks_seen,
                            &mut marks_engine,
                            issues,
                        );
                    }
                }
            }
        }

        // The graph: every stage reachable, an exit reachable from each,
        // a clock in force wherever an edge reads one.
        let mut reach = vec![false; n];
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            if i >= n || std::mem::replace(&mut reach[i], true) {
                continue;
            }
            stack.extend(out_edges[i].iter().copied());
        }
        let mut exits = vec![false; n];
        for (i, s) in a.stages.iter().enumerate() {
            exits[i] = s.exit.is_some();
        }
        loop {
            let mut changed = false;
            for i in 0..n {
                if !exits[i] && out_edges[i].iter().any(|t| exits[*t]) {
                    exits[i] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // A clock is in force in a stage that sets one, or whose every
        // (reachable) predecessor has one.
        let mut clocked: Vec<bool> = a.stages.iter().map(|_| true).collect();
        loop {
            let mut changed = false;
            for i in 0..n {
                if a.stages[i].clock.is_some() || !clocked[i] {
                    continue;
                }
                let preds: Vec<usize> = (0..n)
                    .filter(|p| reach[*p] && out_edges[*p].contains(&i))
                    .collect();
                if i == 0 || preds.iter().any(|p| !clocked[*p]) {
                    clocked[i] = false;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for (i, s) in a.stages.iter().enumerate() {
            if !reach[i] {
                err(
                    issues,
                    format!(
                        "stage `{}` cannot be reached from the first (arc-unreachable-stage)",
                        s.id
                    ),
                );
            } else if !exits[i] {
                err(
                    issues,
                    format!(
                        "no exit can be reached from stage `{}` (arc-no-exit-from)",
                        s.id
                    ),
                );
            }
            if !clocked[i] && exchange_stages.contains(&i) {
                err(
                    issues,
                    format!(
                        "stage `{}` holds a scene and no clock is in force there \
                         (exchange-no-clock): an empty chair needs a day",
                        s.id
                    ),
                );
            }
            if !clocked[i] && s.next.iter().any(|e| e.clock_within_days.is_some()) {
                err(
                    issues,
                    format!(
                        "stage `{}` has an edge on the clock, and no clock is in force there",
                        s.id
                    ),
                );
            }
        }
        // A stage aside waits on the world: never the turn, never an end.
        for s in a.stages.iter().filter(|s| s.aside) {
            if s.climax || s.exit.is_some() {
                err(
                    issues,
                    format!(
                        "stage `{}`: a stage aside is neither a turn nor an exit",
                        s.id
                    ),
                );
            }
        }
        let exit_count = a.stages.iter().filter(|s| s.exit.is_some()).count();
        if exit_count == 0 {
            err(issues, "an arc needs an exit".into());
        } else if exit_count < 3 {
            issues.push(Issue::warning(
                owner,
                &format!("{exit_count} exits: an arc has at least three (arc-few-exits)"),
            ));
        }
        // Marks: one read is set somewhere; one set is read somewhere.
        for m in marks_seen
            .difference(&marks_set)
            .filter(|m| !marks_engine.contains(**m))
        {
            err(
                issues,
                format!("mark `{m}` is read and never set (arc-mark-unset)"),
            );
        }
        for m in marks_set.difference(&marks_seen) {
            issues.push(Issue::warning(
                owner,
                &format!("mark `{m}` is set and never read (arc-mark-unread)"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> ArcDef {
        serde_json::from_str(s).unwrap_or_else(|e| panic!("{e}"))
    }

    const MINI: &str = r#"{
      "id": "arc.mini", "title_key": "arc-mini", "tiers": ["local"],
      "raise": [ { "type": "disaster", "within_months": 1 } ],
      "roles": [ { "id": "plant", "cast": { "type": "subject" } },
                 { "id": "hood", "cast": { "type": "area", "pick": "least_pleased" } } ],
      "stages": [
        { "id": "a", "key": "arc-mini-a", "clock": { "from": "subject" },
          "beats": [ { "id": "seen", "type": "visit", "at": "hood", "verb_key": "v", "outcome_key": "o",
                       "sets": "seen", "effects": [ { "type": "gov_approval", "area": "hood", "delta": 0.01 } ] } ],
          "next": [ { "to": "z", "after_days": 7 } ] },
        { "id": "z", "key": "arc-mini-z", "exit": { "effects": [
            { "when": [ { "type": "arc_mark", "mark": "seen" } ], "type": "place_state", "place": "hood", "state": "marked" } ] } }
      ] }"#;

    #[test]
    fn a_gated_effect_reads_flat() {
        let a = parse(MINI);
        let x = a.stage("z").and_then(|s| s.exit.as_ref()).unwrap();
        assert_eq!(x.effects[0].when.len(), 1);
        assert!(matches!(x.effects[0].effect, ArcEffect::PlaceState { .. }));
        let b = &a.stage("a").unwrap().beats[0];
        assert!(b.once, "a beat is done once unless it says otherwise");
        assert!(matches!(b.kind, BeatKind::Visit { .. }));
        // And it writes back as it reads.
        let again: ArcDef = serde_json::from_value(serde_json::to_value(&a).unwrap()).unwrap();
        assert_eq!(a, again);
    }

    /// The parts of the design the engine does not do yet: a template that
    /// uses one is parsed and validated, and never raised.
    #[test]
    fn not_yet_names_what_the_engine_lacks() {
        let a = parse(MINI);
        let n = not_yet(&a);
        assert_eq!(n.len(), 4, "{n:#?}");
        assert!(n[0].contains("`subject` cast"));
        assert!(n[1].contains("clock read from the subject"));
        assert!(n[2].contains("`gov_approval`"));
        assert!(n[3].contains("`place_state`"));
        let mut b = a.clone();
        b.requires = vec!["parties.membership".into()];
        assert!(not_yet(&b)[0].contains("parties.membership"));
    }
}
