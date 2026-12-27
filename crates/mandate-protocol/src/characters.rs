//! Characters and town character for the client (DEC-031, DEC-077 §1): facts
//! and Fluent keys only — names, roles, coarse personality labels, opinion
//! and trust bands, bonds, favours, and the memories a character would quote.

use crate::knowledge::{Gate, KnowledgeLevelDto, KnowledgeView, gate_concerns};
use crate::office::ConcernView;
use crate::places::{LocationView, location_view};
use crate::views::DateView;
use mandate_sim::Engine;
use mandate_sim::characters::{self, CharacterId, MemoryKind, Tier, ambient};
use mandate_sim::places::Location;
use mandate_sim::player::knowledge::{LeadTarget, Level, Subject};
use mandate_sim::world::MunicipalityId;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Someone to show in a list: stored (`id`), or a passer-by (`ambient_slot`)
/// who becomes a character when the player meets them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PersonRefView {
    pub id: Option<u32>,
    pub ambient_slot: Option<u8>,
    /// Empty where the player has not heard of them (DEC-091): show the
    /// role ("a union steward"). Ids still travel: commands need them.
    pub name: String,
    /// Fluent key: `role-councillor`, `role-mayor`, `role-private`,
    /// `role-candidate`, or an occupation's name key.
    pub role_key: String,
    /// They are old enough to have gone grey ([`ELDER_AGE`]), which anyone
    /// can see: how the client draws them.
    pub elder: bool,
    /// `principal` | `named` | `ambient`.
    pub tier: String,
    /// What the player knows of them (passers-by: `unknown`).
    pub level: KnowledgeLevelDto,
    /// The name is only a rumour (the power broker, heard of).
    pub rumoured: bool,
    /// They are where the player is, so the player can talk to them now
    /// (DEC-093; a passer-by: meet them first). Elsewhere, `QueryDto::Talk`
    /// says where to find them.
    pub can_talk: bool,
    /// They have something for the player (the name tag's "!"; DEC-093,
    /// DEC-091; owner, 2026-12-01: rare, so it means something): an open
    /// ask of theirs, a part in a live arc the player knows of, a lead in
    /// the notebook to them, or something new they could tell since the
    /// player last asked them. The engine decides (`news`); a passer-by not
    /// met yet: never.
    pub has_news: bool,
    /// They are standing against the player for the same post in a race now
    /// running: public, so never gated (DEC-091).
    pub against: bool,
}

/// Whether someone is standing against the player now.
fn against(engine: &Engine, id: CharacterId) -> bool {
    let pol = &engine.state().politics;
    let them = pol.characters.get(id).and_then(|c| c.politician);
    match (engine.state().player.as_ref(), them) {
        (Some(pl), Some(them)) => characters::stands_against(pol, pl.politician, them).is_some(),
        _ => false,
    }
}

/// What a memory or favour is about.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SubjectView {
    /// Fluent key: a policy's name key, a decision's title, `subject-ward`
    /// (a districted seat, `$n`) or `subject-office` (any other post,
    /// `$post`: the post's label).
    pub key: String,
    /// The ward number, for `subject-ward`.
    pub n: Option<u32>,
    /// The post, for a seat or an office (DEC-098).
    pub post: Option<crate::post::PostDto>,
}

/// A memory the character would bring up (facts and keys, no prose).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MemoryView {
    /// Fluent key, e.g. `memory-broke-promise` (args: `subject`, `year`).
    pub key: String,
    pub subject: Option<SubjectView>,
    pub year: u32,
    /// `good` | `bad` | `mixed`, from the holder's side.
    pub tone: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FavourView {
    /// The player owes them (otherwise they owe the player).
    pub you_owe: bool,
    pub count: u32,
    /// Fluent key of the context, e.g. `favour-bill`.
    pub context_key: String,
    pub subject: Option<SubjectView>,
    pub since_year: u32,
}

/// A favour between this character and someone other than the player
/// (DEC-091: known only in detail).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FavourWithView {
    pub counterpart: PersonRefView,
    /// They owe the counterpart (otherwise the counterpart owes them).
    pub they_owe: bool,
    pub count: u32,
}

/// A character sheet (DEC-031), as far as the player knows them (DEC-091):
/// below `heard` no name; below `known` no personality, traits or
/// expertise, and no place below `heard`; goals and their favours with
/// others in detail only. How they see the player is never gated.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CharacterView {
    pub id: u32,
    pub name: String,
    pub role_key: String,
    pub ward_number: Option<u32>,
    pub party: Option<u32>,
    /// `principal` | `named`.
    pub tier: String,
    pub age: u32,
    pub home_neighborhood: String,
    /// Where to find them, if they have a regular place.
    pub place: Option<LocationView>,
    /// Coarse personality labels (Fluent keys such as `personality-warmth-high`);
    /// middling axes are left out.
    pub personality: Vec<String>,
    /// Trait name keys.
    pub traits: Vec<String>,
    /// Fluent key of the issue they know best (`issue-<attitude key>`).
    pub expertise_key: Option<String>,
    /// Their opinion of the player: `hostile` | `cool` | `neutral` | `warm` | `friendly`.
    pub opinion_band: String,
    /// Their trust in the player: `low` | `some` | `high`.
    pub trust_band: String,
    /// How well they know the player's face, in words (`familiar-*`,
    /// DEC-114 §5); none for a stranger. Never a count.
    pub familiar_key: Option<String>,
    /// Bonds they hold toward the player (`ally`, `rival`, `family`, …).
    pub bonds: Vec<String>,
    pub owes_you: u32,
    pub you_owe: u32,
    pub favours: Vec<FavourView>,
    /// Their three most salient memories of the player.
    pub memories: Vec<MemoryView>,
    pub is_player: bool,
    pub is_rival: bool,
    /// Once the player knows who really runs the town.
    pub is_broker: bool,
    /// Goal name keys (DEC-032), in detail only.
    pub goals: Option<Vec<String>>,
    /// Favours they hold with others, in detail only.
    pub favours_with_others: Option<Vec<FavourWithView>>,
    pub knowledge: KnowledgeView,
    /// Where the player last saw them, and where they usually are once seen
    /// at the same place and time twice (S1, DEC-031 routines).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_seen: Option<crate::knowledge::SeenView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub usually: Option<crate::knowledge::SeenView>,
    /// The last post they held, for someone out of office (M6 note 16):
    /// from `known` on, like the rest of who they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_post: Option<LastPostView>,
    /// Where a politician out of office plies their trade (INDUSTRIES I9),
    /// from `heard` on, like where to find someone: `sheet-trade-at`
    /// ("Works at the Garrowby cannery.") or, once the place has closed,
    /// `sheet-trade-laid-off`, with `place` (a proper name) or `place_key`
    /// (a plant's name, with `stem` and `works_key`; or the place's kind
    /// as talk names it, "the clinic").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub trade_at: Option<crate::pocket::TextView>,
}

/// A post someone held and left.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LastPostView {
    /// The post: its constitution id, its label key and its holder's role
    /// word key (`role-…`), and where.
    pub post: crate::post::PostDto,
    /// Years they spent in elected office in all (the engine keeps the
    /// total, not the years in each post).
    pub years_in_office: u32,
    /// When they left it.
    pub ended: crate::DateView,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CrisisView {
    pub id: String,
    pub name_key: String,
    /// 0..1, to one decimal.
    pub severity: f64,
    /// `mild` | `serious` | `severe`.
    pub severity_band: String,
    /// `worsening` | `easing` | `steady`.
    pub trend: String,
    pub since: DateView,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SectorRefView {
    pub id: String,
    pub name_key: String,
}

/// A town's character (DEC-077 §1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TownCharacterView {
    pub industry: Option<SectorRefView>,
    /// The industry's share of jobs, to 5 points.
    pub industry_share: f64,
    pub crisis: Option<CrisisView>,
    /// Who really runs the town, once heard of (`rumoured` until known).
    pub broker: Option<PersonRefView>,
    pub broker_knowledge: KnowledgeView,
    /// The broker's stake (the industry behind them), in detail only.
    pub broker_stake_key: Option<String>,
    /// How the player believes power is held here (POWER_SHAPES §4): the
    /// shape their claims point to, its holders as they believe them, the
    /// confidence word, and the claims with their sources. Once heard of.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<crate::beliefs::PowerBeliefView>,
    pub rival: Option<PersonRefView>,
    /// Why they are the rival (`rival-why-<word>`: `race`, `holder`,
    /// `runner_up`, `ambition`; `characters::town::RivalWhy`), for the
    /// player's home town: a rival who changes says why (playtest
    /// 2026-12-09).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rival_why_key: Option<String>,
    /// What the rival is planning, as far as the player knows.
    pub rival_plan: Option<RivalPlanView>,
    /// The town's top concerns, strongest first, as known: none, the top
    /// one (unweighted), three to 0.1, or exact.
    pub priorities: Vec<ConcernView>,
    pub priorities_knowledge: KnowledgeView,
}

/// What the rival is planning (DEC-091 `rival_plans`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RivalPlanView {
    /// Fluent key: `rival-plan-something` (heard), `rival-plan-seat`
    /// (known), `rival-plan-focus` (detailed: also `$focus_key`),
    /// `rival-plan-not-standing` (known: the player believes they will not
    /// stand).
    pub key: String,
    /// The post the player believes they will stand for, once known
    /// (FALLIBLE_ANSWERS §6.4: what the claims say, not the truth).
    pub post: Option<crate::post::PostDto>,
    /// The words for that post (`rival-seat-ward` for the player's own
    /// districted seat, `rival-seat-ward-other` for another,
    /// `rival-seat-office`).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat_key: Option<String>,
    /// The issue they campaign on (`issue-<attitude key>`), in detail.
    pub focus_key: Option<String>,
    pub knowledge: KnowledgeView,
    /// How sure the player can be of the plan, and what they heard
    /// (`crate::beliefs`).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub belief: Option<crate::beliefs::BeliefView>,
}

fn band(v: f64, cuts: &[(f64, &'static str)], top: &'static str) -> String {
    cuts.iter()
        .find(|(c, _)| v < *c)
        .map(|(_, s)| *s)
        .unwrap_or(top)
        .to_string()
}

pub fn opinion_band(v: f64) -> String {
    band(
        v,
        &[
            (-50.0, "hostile"),
            (-15.0, "cool"),
            (15.0, "neutral"),
            (50.0, "warm"),
        ],
        "friendly",
    )
}

pub fn trust_band(v: f64) -> String {
    band(v, &[(0.35, "low"), (0.65, "some")], "high")
}

fn tier_key(t: Tier) -> &'static str {
    match t {
        Tier::Principal => "principal",
        Tier::Named => "named",
    }
}

/// The label every name tag, list, card and speaker line uses (one rule:
/// `characters::knows::role_label`): `role-<word>`, `role-candidate`, a
/// trade's name key, or `role-private` for the player's own standing.
pub(crate) fn label_role_key(engine: &Engine, id: CharacterId) -> String {
    use characters::knows::{RoleLabel, role_label};
    match role_label(engine.state(), engine.content(), id) {
        RoleLabel::Post(w) => format!("role-{w}"),
        RoleLabel::Candidate => "role-candidate".into(),
        RoleLabel::Trade(key) => key,
        RoleLabel::OutOfOffice => "role-private".into(),
    }
}

/// A politician's ward number and party, for their sheet.
fn ward_and_party(engine: &Engine, id: CharacterId) -> (Option<u32>, Option<u32>) {
    let st = engine.state();
    let Some(p) = st
        .politics
        .characters
        .get(id)
        .and_then(|c| c.politician)
        .and_then(|p| st.politics.get(p))
    else {
        return (None, None);
    };
    let ward = p
        .role
        .constituency()
        .and_then(|w| st.world.constituencies.get(w.index()).map(|w| w.number));
    (ward, p.party.map(|x| x.0))
}

fn occupation_key(engine: &Engine, occ: Option<&str>) -> String {
    occ.and_then(|o| engine.content().occupation(o))
        .map(|o| o.name_key.clone())
        .unwrap_or_default()
}

/// The age from which the client draws someone grey.
pub const ELDER_AGE: u32 = 62;

/// Whether someone born in `birth_year` has reached [`ELDER_AGE`].
pub(crate) fn is_elder(engine: &Engine, birth_year: u32) -> bool {
    let year = engine.state().calendar.date.calendar().year;
    year.saturating_sub(birth_year) >= ELDER_AGE
}

/// Someone named in full, whatever the player knows of them: for what is
/// aimed at the player (decisions, stories), which is never gated. The
/// level still travels.
pub fn person_ref(engine: &Engine, id: CharacterId) -> Option<PersonRefView> {
    let st = engine.state();
    let p = characters::profile(&st.politics, &st.world, id)?;
    let role = label_role_key(engine, id);
    Some(PersonRefView {
        id: Some(id.0),
        ambient_slot: None,
        name: p.full_name(),
        role_key: role,
        elder: is_elder(engine, p.birth_year),
        tier: tier_key(characters::tier_of(&st.politics, engine.content(), id)).into(),
        level: Gate::of(engine).person(id).into(),
        rumoured: false,
        can_talk: mandate_sim::talk::can_talk(st, engine.content(), id),
        has_news: has_news(engine, id),
        against: against(engine, id),
    })
}

/// Why someone has something for the player (the name tag's "!"). The "!"
/// is only for someone with something for the player, so that it is rare
/// and means something (owner, 2026-12-01); anyone else the player can talk
/// to carries the quiet dot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// They asked the player for something that is still open (an offer
    /// waiting on an answer, or a promise not yet kept), or the next step
    /// of a promise is a word with them.
    Ask,
    /// They have a part in a live arc the player knows of (`known` or
    /// better, STAGED_ARCS §2): a cast role, which is also who holds its
    /// conversation beats.
    Arc,
    /// A lead in the player's notebook points to them.
    Lead,
    /// Something new they could tell: on a topic that tells things (`inform`,
    /// needing no subject) that the player has asked them before, they could
    /// now tell what they could not then, and the player does not know it
    /// (`talk::news_on`). Someone never asked has none.
    Topic,
}

/// What this person has for the player, first reason first; empty for the
/// player themselves or without a game. Read-only: from the asks, the arcs,
/// the knowledge ledger (leads) and what each topic could tell when the
/// player last asked it of them (`TalkState::told`).
pub fn news(engine: &Engine, id: CharacterId) -> Vec<News> {
    let st = engine.state();
    let content = engine.content();
    let (Some(pl), Some(me)) = (st.player.as_ref(), characters::player_character(st)) else {
        return Vec::new();
    };
    if id == me || characters::profile(&st.politics, &st.world, id).is_none() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let asks = st.asks.open().any(|a| {
        a.asker_person() == Some(id)
            || (a.accepted()
                && matches!(a.current(), Some(mandate_sim::asks::Need::Talk { person }) if *person == id))
    });
    if asks {
        out.push(News::Ask);
    }
    let cast = |run: &mandate_sim::arcs::ArcRun| {
        run.cast
            .iter()
            .any(|c| c.actor == mandate_sim::arcs::ArcActor::Person { id })
    };
    let arc = st.arcs.runs.iter().filter(|r| cast(r)).any(|run| {
        content
            .arc(&run.template)
            .is_some_and(|def| crate::arcs::arc_level(engine, run, def) >= Level::Known)
    });
    if arc {
        out.push(News::Arc);
    }
    if pl
        .knowledge
        .leads
        .iter()
        .any(|l| l.to == LeadTarget::Person { person: id })
    {
        out.push(News::Lead);
    }
    // Where a conversation with them would be: where their day has them.
    let here = characters::routines::whereabouts(st, content, id).unwrap_or(pl.location);
    let role = characters::knows::role_key(st, content, id);
    let ctx = mandate_sim::talk::context::Ctx {
        st,
        content,
        town: pl.home(),
        me,
        speaker: id,
        about: None,
        here,
        cap: characters::knows::discretion_cap(st, content, id, me, Default::default()),
    };
    let topic = content.talk_topics.iter().any(|t| {
        let o = &t.offered;
        mandate_sim::talk::tells_things(t)
            && (o.roles.is_empty() || role.as_ref().is_some_and(|r| o.roles.contains(r)))
            && (o.places.is_empty()
                || o.places
                    .iter()
                    .any(|k| k == mandate_sim::places::kind_key(st, here)))
            && ctx.all_hold(&o.when, &mut Default::default())
            && mandate_sim::talk::news_on(st, content, id, t, here)
    });
    if topic {
        out.push(News::Topic);
    }
    out
}

/// How well someone knows the player's face, as the words' Fluent key
/// (DEC-114 §5): none for a stranger, or without a player.
pub fn familiar_key(engine: &Engine, id: CharacterId) -> Option<String> {
    let st = engine.state();
    let me = characters::player_character(st)?;
    if id == me {
        return None;
    }
    characters::familiar::band(&st.politics, engine.content(), id, me)
        .key()
        .map(str::to_string)
}

/// Whether this person has something new for the player (`news`).
pub fn has_news(engine: &Engine, id: CharacterId) -> bool {
    !news(engine, id).is_empty()
}

/// Someone as the player knows them (DEC-091): no name below `heard`.
pub fn person_ref_known(
    engine: &Engine,
    gate: &Gate<'_>,
    id: CharacterId,
) -> Option<PersonRefView> {
    let mut p = person_ref(engine, id)?;
    p.name = gate.name(id, p.name);
    Some(p)
}

pub(crate) fn subject_view(engine: &Engine, s: Option<characters::Subject>) -> Option<SubjectView> {
    use characters::Subject;
    let st = engine.state();
    match s? {
        Subject::Policy { id } => {
            let inst = st.policy.instances.get(id as usize)?;
            let t = mandate_sim::policy::resolve(engine.content(), &engine.state().policy, inst)?;
            Some(SubjectView {
                key: t.name_key.clone(),
                n: None,
                post: None,
            })
        }
        Subject::Decision { id } => {
            let d = st
                .narrative
                .decision(mandate_sim::narrative::DecisionId(id))?;
            Some(SubjectView {
                key: engine.content().dilemma(&d.template)?.title_key.clone(),
                n: None,
                post: None,
            })
        }
        // A districted seat by its number; any other post by its label.
        Subject::Seat { seat } => {
            let post = crate::post::post_dto(engine, seat);
            Some(SubjectView {
                key: if post.constituency_number.is_some() {
                    "subject-ward"
                } else {
                    "subject-office"
                }
                .into(),
                n: post.constituency_number,
                post: Some(post),
            })
        }
    }
}

pub(crate) fn tone(sentiment: f32) -> String {
    if sentiment > 0.15 {
        "good"
    } else if sentiment < -0.15 {
        "bad"
    } else {
        "mixed"
    }
    .into()
}

/// A character's sheet as the player sees it.
pub fn character_view(engine: &Engine, id: u32) -> Option<CharacterView> {
    let st = engine.state();
    let content = engine.content();
    let id = CharacterId(id);
    let pol = &st.politics;
    let p = characters::profile(pol, &st.world, id)?;
    let me = characters::player_character(st);
    let is_player = me == Some(id);
    let gate = Gate::of(engine);
    let level = gate.person(id);
    let known = level >= Level::Known;
    let detailed = level >= Level::Detailed;
    let role = label_role_key(engine, id);
    let (ward, party) = ward_and_party(engine, id);
    let year = st.calendar.date.calendar().year;
    let px = &p.personality;
    let mut personality = Vec::new();
    for (k, v) in [
        ("ambition", px.ambition),
        ("integrity", px.integrity),
        ("warmth", px.warmth),
        ("boldness", px.boldness),
        ("loyalty", px.loyalty),
    ]
    .into_iter()
    .filter(|_| known)
    {
        if v >= 0.67 {
            personality.push(format!("personality-{k}-high"));
        } else if v <= 0.33 {
            personality.push(format!("personality-{k}-low"));
        }
    }
    let traits = p
        .traits
        .iter()
        .filter(|_| known)
        .filter_map(|t| content.trait_def(t))
        .map(|t| t.name_key.clone())
        .collect();
    let expertise_key = Some(&p.competencies.expertise)
        .filter(|e| known && content.attitude_index(e).is_some())
        .map(|e| format!("issue-{e}"));
    let goals = detailed.then(|| {
        pol.characters
            .goals
            .iter()
            .filter(|g| g.holder == id)
            .map(|g| {
                content
                    .goal(&g.goal)
                    .map(|d| d.name_key.clone())
                    .unwrap_or_else(|| g.goal.clone())
            })
            .collect()
    });
    // Favours with anyone but the player (those are the player's own, below).
    let favours_with_others = detailed.then(|| {
        let mut by: std::collections::BTreeMap<(u32, bool), u32> = Default::default();
        for f in &pol.characters.favours {
            let (other, they_owe) = if f.debtor == id {
                (f.creditor, true)
            } else if f.creditor == id {
                (f.debtor, false)
            } else {
                continue;
            };
            if Some(other) == me {
                continue;
            }
            *by.entry((other.0, they_owe)).or_default() += f.count as u32;
        }
        by.into_iter()
            .filter_map(|((other, they_owe), count)| {
                Some(FavourWithView {
                    counterpart: person_ref_known(engine, &gate, CharacterId(other))?,
                    they_owe,
                    count,
                })
            })
            .collect()
    });
    let (opinion, trust, bonds, owes, owe, favours, memories) = match me {
        Some(me) if !is_player => {
            let favours = pol
                .characters
                .favours
                .iter()
                .filter(|f| {
                    (f.debtor == me && f.creditor == id) || (f.debtor == id && f.creditor == me)
                })
                .map(|f| FavourView {
                    you_owe: f.debtor == me,
                    count: f.count as u32,
                    context_key: f.context.clone(),
                    subject: subject_view(engine, f.subject),
                    since_year: f.since.calendar().year,
                })
                .collect();
            let memories = characters::salient_memories(pol, id, Some(me), st.calendar.date, 3)
                .into_iter()
                .map(|m| MemoryView {
                    key: MemoryKind::fluent_key(m.kind),
                    subject: subject_view(engine, m.subject),
                    year: m.date.calendar().year,
                    tone: tone(m.sentiment),
                })
                .collect();
            (
                characters::opinion(pol, id, me) as f64,
                characters::trust(pol, content, id, me) as f64,
                characters::bonds(pol, id, me)
                    .into_iter()
                    .map(|b| b.key().to_string())
                    .collect(),
                characters::favours_owed(pol, id, me),
                characters::favours_owed(pol, me, id),
                favours,
                memories,
            )
        }
        _ => (0.0, 1.0, Vec::new(), 0, 0, Vec::new(), Vec::new()),
    };
    let m = characters::municipality_of(pol, &st.world, id);
    let town = m.and_then(|m| pol.characters.towns.get(m as usize));
    Some(CharacterView {
        id: id.0,
        name: gate.name(id, p.full_name()),
        role_key: role,
        ward_number: ward,
        party,
        tier: tier_key(characters::tier_of(pol, content, id)).into(),
        age: year.saturating_sub(p.birth_year),
        home_neighborhood: st
            .world
            .neighborhoods
            .get(p.home as usize)
            .map(|h| h.name.clone())
            .unwrap_or_default(),
        place: p
            .place
            .filter(|_| level >= Level::Heard)
            .map(|place| location_view(engine, Location::Place { place })),
        personality,
        traits,
        expertise_key,
        opinion_band: opinion_band(opinion),
        trust_band: trust_band(trust),
        familiar_key: familiar_key(engine, id),
        bonds,
        owes_you: owes,
        you_owe: owe,
        favours,
        memories,
        is_player,
        is_rival: town.is_some_and(|t| t.rival == Some(id)),
        // Whom the player believes runs the town (FALLIBLE_ANSWERS §6.4).
        is_broker: m.is_some_and(|m| {
            let s = Subject::Broker {
                town: MunicipalityId(m),
            };
            gate.level(&s) >= Level::Known
                && mandate_sim::player::knowledge::believed(st, &s).and_then(|(v, _)| v.person())
                    == Some(id)
        }),
        goals,
        favours_with_others,
        knowledge: {
            let mut k = gate.person_view(id);
            if k.lead.is_none() {
                k.lead = crate::knowledge::usual_lead(&gate, id);
            }
            k
        },
        last_seen: crate::knowledge::last_seen(engine, id),
        usually: crate::knowledge::usually_seen(engine, id),
        last_post: pol
            .characters
            .get(id)
            .and_then(|c| c.politician)
            .and_then(|p| pol.get(p))
            .filter(|p| known && !p.in_office())
            .and_then(|p| {
                let last = p.last_post?;
                Some(LastPostView {
                    post: crate::post::post_dto(engine, last.post),
                    years_in_office: p.years_in_office as u32,
                    ended: crate::DateView::of(last.ended),
                })
            }),
        trade_at: (level >= Level::Heard)
            .then(|| trade_at(engine, id))
            .flatten(),
    })
}

/// Where a politician out of office works (INDUSTRIES I9), as a sheet line:
/// open, or closed since (laid off). A plant is named as the town names it.
fn trade_at(engine: &Engine, id: CharacterId) -> Option<crate::pocket::TextView> {
    use mandate_sim::economy::plants;
    let st = engine.state();
    let place = characters::knows::trade_place(st, engine.content(), id)?;
    let plant = plants::at_place(&st.economy, place.id);
    let open = place.is_open() && plant.is_none_or(|p| p.is_open());
    let mut t = crate::pocket::TextView::new(if open {
        "sheet-trade-at"
    } else {
        "sheet-trade-laid-off"
    });
    if let Some(p) = plant {
        for (k, v) in plants::text_args(&st.economy, engine.content(), p.id) {
            let k = if k == "plant_key" { "place_key" } else { k };
            t.args.insert(k.into(), v);
        }
    } else if place.name.is_empty() {
        t.args.insert(
            "place_key".into(),
            mandate_sim::talk::context::place_talk_key(place.kind),
        );
    } else {
        t.args.insert("place".into(), place.name.clone());
    }
    Some(t)
}

/// People at a location: stored characters there, then passers-by.
/// Names are as the player knows them (DEC-091): a stranger shows only
/// their role, and a passer-by's name comes with meeting them.
pub fn people_at(engine: &Engine, loc: Location) -> Vec<PersonRefView> {
    let st = engine.state();
    let content = engine.content();
    let gate = Gate::of(engine);
    let max = content.characters.ambient.max_listed as usize;
    // A passer-by can be talked to (after meeting them) where the player is.
    let here = st.player.as_ref().is_some_and(|p| p.location == loc);
    let mut ids = ambient::stored_at(st, content, loc);
    // In a room, also whoever has come to see the player there for a verb
    // done there (DEC-114, B5: `sees_player`), whatever their day says: they
    // can be talked to here, so the room draws them too.
    if here && matches!(loc, Location::Place { .. }) {
        use mandate_sim::actions::verbs::{self, Verb};
        for v in Verb::ALL {
            for id in verbs::partners(st, content, v) {
                if !ids.contains(&id) && verbs::sees_player(st, content, id) {
                    ids.push(id);
                }
            }
        }
    }
    let mut out: Vec<PersonRefView> = ids
        .into_iter()
        .filter_map(|id| person_ref_known(engine, &gate, id))
        .collect();
    // Everyone whose routine has them inside a place is listed (the room
    // shows them all, DEC-031); a street's list is short, keeping room for
    // the passers-by there (a few a week), who are always listed.
    let passers = ambient::ambient_at(st, content, loc);
    let room = matches!(loc, Location::Place { .. });
    if !room {
        out.truncate(max.saturating_sub(passers.len()));
    }
    for (slot, c) in passers {
        let Some(n) = c.named.as_deref() else {
            continue;
        };
        // A passer-by is a stranger until met (lab runs see the name).
        let level = if st
            .player
            .as_ref()
            .is_some_and(|p| !p.knowledge.lab_omniscient)
        {
            Level::Unknown
        } else {
            Level::Detailed
        };
        out.push(PersonRefView {
            id: None,
            ambient_slot: Some(slot),
            name: if level >= Level::Heard {
                format!("{} {}", n.given, n.family)
            } else {
                String::new()
            },
            role_key: occupation_key(engine, Some(&n.occupation)),
            elder: is_elder(engine, n.birth_year),
            tier: "ambient".into(),
            level: level.into(),
            rumoured: false,
            can_talk: here,
            // A stranger has nothing for the player until met.
            has_news: false,
            against: false,
        });
    }
    out
}

/// The player's town's character.
pub fn town_character_view(engine: &Engine, m: usize) -> Option<TownCharacterView> {
    let st = engine.state();
    let content = engine.content();
    let t = st.politics.characters.towns.get(m)?;
    let crisis = t.crisis().and_then(|c| {
        let def = content.crises.iter().find(|d| d.id == c.kind)?;
        let trend = c.trend();
        Some(CrisisView {
            id: def.id.clone(),
            name_key: def.name_key.clone(),
            severity: crate::office::coarse(c.severity as f64, 0.1),
            severity_band: band(
                c.severity as f64,
                &[(0.34, "mild"), (0.67, "serious")],
                "severe",
            ),
            trend: if trend > 0.05 {
                "worsening"
            } else if trend < -0.05 {
                "easing"
            } else {
                "steady"
            }
            .into(),
            since: DateView::of(c.since),
        })
    });
    let town = MunicipalityId(m as u32);
    let gate = Gate::of(engine);
    let concerns_subject = Subject::TownConcerns { town };
    let priorities = gate_concerns(
        gate.level(&concerns_subject),
        crate::office::concerns_for(st, content, mandate_sim::concerns::Scope::town(town)),
        true,
        3,
    );
    let broker_subject = Subject::Broker { town };
    let broker_level = gate.level(&broker_subject);
    // Whom the player believes it is (FALLIBLE_ANSWERS §6.4), never the
    // truth they have not been told.
    let broker = mandate_sim::player::knowledge::believed(st, &broker_subject)
        .and_then(|(v, _)| v.person())
        .filter(|_| broker_level >= Level::Heard)
        .and_then(|id| person_ref(engine, id))
        .map(|p| PersonRefView {
            rumoured: broker_level == Level::Heard,
            ..p
        });
    let plans_subject = Subject::RivalPlans { town };
    let plans = gate.level(&plans_subject);
    let rival_plan = t.rival.filter(|_| plans >= Level::Heard).map(|r| {
        // What the player believes they will stand for (FALLIBLE_ANSWERS
        // §6.4), never the truth they have not been told.
        let believed = (plans >= Level::Known)
            .then(|| mandate_sim::player::knowledge::believed(st, &plans_subject))
            .flatten()
            .map(|(v, _)| v);
        let seat = match believed {
            Some(mandate_sim::player::knowledge::ClaimValue::Stands { post }) => Some(post),
            _ => None,
        };
        let not_standing = matches!(
            believed,
            Some(mandate_sim::player::knowledge::ClaimValue::NotStanding)
        );
        let focus_key = (plans >= Level::Detailed && seat.is_some())
            .then(|| crate::knowledge::rival_focus(engine, r))
            .flatten();
        RivalPlanView {
            key: match plans {
                _ if not_standing => "rival-plan-not-standing",
                Level::Detailed if focus_key.is_some() => "rival-plan-focus",
                Level::Known | Level::Detailed if seat.is_some() => "rival-plan-seat",
                _ => "rival-plan-something",
            }
            .into(),
            post: seat.map(|p| crate::post::post_dto(engine, p)),
            seat_key: seat.and_then(|p| {
                crate::beliefs::seat_args(engine, p)
                    .into_iter()
                    .find(|(k, _)| *k == "seat_key")
                    .map(|(_, v)| v)
            }),
            focus_key,
            knowledge: gate.view(&plans_subject),
            belief: crate::beliefs::belief_view(engine, &plans_subject),
        }
    });
    Some(TownCharacterView {
        industry: t
            .industry
            .as_deref()
            .and_then(|s| content.sector(s))
            .map(|s| SectorRefView {
                id: s.id.clone(),
                name_key: s.name_key.clone(),
            }),
        industry_share: crate::office::coarse(t.industry_share as f64, 0.05),
        crisis,
        broker,
        broker_knowledge: gate.view(&broker_subject),
        broker_stake_key: (broker_level >= Level::Detailed)
            .then(|| crate::knowledge::broker_stake(engine, town))
            .flatten(),
        power: crate::beliefs::power_view(engine, town),
        // The rival's identity is never gated (DEC-091).
        rival: t.rival.and_then(|id| person_ref(engine, id)),
        rival_why_key: st
            .player
            .as_ref()
            .filter(|pl| pl.home().index() == m)
            .and_then(|_| {
                mandate_sim::characters::town::rival_why(
                    &st.politics,
                    &st.world,
                    content.constitutions.get(&st.meta.constitution),
                    st.player.as_ref(),
                    m,
                )
            })
            .filter(|(id, _)| Some(*id) == t.rival)
            .map(|(_, why)| format!("rival-why-{}", why.word())),
        rival_plan,
        priorities,
        priorities_knowledge: gate.view(&concerns_subject),
    })
}
