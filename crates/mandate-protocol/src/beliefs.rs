//! What the player believes on the subjects people can be wrong about
//! (FALLIBLE_ANSWERS §4 and §6.4–6.5, DEC-091 amended; POWER_SHAPES §4,
//! DEC-117): who runs a town, the rival's plans, and gossip about a person.
//!
//! The views show the belief, never the truth: the claim the ledger derives
//! (`KnowledgeLedger::belief`, through `knowledge::believed`), with its
//! confidence word, beside every claim heard with its sources (who said it,
//! when, and how close they stand to power, from what anyone can see), and
//! the claims an action showed wrong, marked refuted with what showed it.
//! A refuted claim never reveals the truth (FALLIBLE_ANSWERS §10.3).
//!
//! **The believed shape** ([`power_view`]) is read from the claims and from
//! public facts only, never from the town's drawn shape: believing nobody
//! runs things reads as nobody in charge; two standing claims naming the
//! leaders of two organizations of different kinds as two camps; the
//! holder of the executive office (from the constitution, DEC-098) as power
//! in the open; someone whose family name others in posts or at the head
//! of an organization share as a family; a leader of the occupations the
//! paper's owner comes from, where the town has a paper with the reach the
//! shape asks for, as the paper's owner; anyone else as one patron. The
//! shapes' names and ids come from the registry (`power_shapes.jsonc`).
//!
//! Facts and Fluent keys only (DEC-054): `confidence-<word>`, `claim-…`,
//! `closeness-<band>`, `refuted-…`, `learned-<source>`.

use crate::characters::{PersonRefView, person_ref};
use crate::knowledge::{Gate, learned_key, source_args};
use crate::post::PostDto;
use crate::views::DateView;
use mandate_content::condition::Condition;
use mandate_content::power_shapes::{HoldersDef, PowerShapeDef};
use mandate_sim::characters::{self, CharacterId};
use mandate_sim::player::knowledge::{
    self as k, Claim, ClaimSource, ClaimValue, Confidence, GossipFact, Level, Refuted, Source,
    Subject,
};
use mandate_sim::world::{Jurisdiction, MunicipalityId};
use mandate_sim::{Engine, State};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// How sure the player can be (FALLIBLE_ANSWERS §4): three words, never a
/// number (§10.2). Fluent `confidence-<word>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceDto {
    /// One person says (a single source, or several from one circle).
    OneSays,
    /// People agree (two independent sources, or what the player knew).
    PeopleAgree,
    /// You have seen it (first-hand).
    Seen,
}

impl From<Confidence> for ConfidenceDto {
    fn from(c: Confidence) -> Self {
        match c {
            Confidence::OneSays => ConfidenceDto::OneSays,
            Confidence::PeopleAgree => ConfidenceDto::PeopleAgree,
            Confidence::Seen => ConfidenceDto::Seen,
        }
    }
}

impl ConfidenceDto {
    /// Fluent key of the word.
    pub fn key(self) -> String {
        format!(
            "confidence-{}",
            match self {
                ConfidenceDto::OneSays => "one_says",
                ConfidenceDto::PeopleAgree => "people_agree",
                ConfidenceDto::Seen => "seen",
            }
        )
    }
}

/// One source of a claim: when, how, who said it and how close they stand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClaimSourceView {
    pub on: DateView,
    /// Fluent key `learned-<source type>` (as the notebook's history).
    pub key: String,
    pub args: BTreeMap<String, String>,
    /// Who said it, when a person did (a conversation, a meeting).
    pub person: Option<PersonRefView>,
    /// How close they stand to power on the subject, from what anyone can
    /// see of them (what their position lets them know, a post, an
    /// organization they lead): `near` | `middling` | `far` (Fluent
    /// `closeness-<band>`). `None` for a source that is no person.
    pub closeness: Option<String>,
    /// The player saw it first-hand (the holder admitting it, the filing).
    pub first_hand: bool,
    /// Said in a conversation still in the log (`QueryDto::Exchange`).
    pub exchange: Option<u32>,
}

/// An action showed a claim wrong (FALLIBLE_ANSWERS §5): when, and what.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RefutedView {
    pub on: DateView,
    /// Fluent key `refuted-<what>`: `refuted-broker-lobby`,
    /// `refuted-broker-favour`, `refuted-broker-oppose`,
    /// `refuted-broker-expose`, `refuted-filed`, `refuted-gossip` (word got
    /// back and they denied it), `refuted-lobby-broker` (naming them to a
    /// member moved nobody), else `refuted-other`.
    pub key: String,
}

/// One claim the player has heard, with its sources.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeardClaimView {
    /// Fluent key of what it says: `claim-person` (`$name`), `claim-nobody`,
    /// `claim-stands` (`$seat_key` with `$ward` or `$post_key`),
    /// `claim-not-standing`, `claim-gossip-close-to` / `claim-gossip-owes`
    /// (`$other`), `claim-gossip-hides`.
    pub key: String,
    pub args: BTreeMap<String, String>,
    /// The person it names (who runs things; the other in gossip).
    pub person: Option<PersonRefView>,
    /// The post it says the rival will stand for.
    pub post: Option<PostDto>,
    /// It is what the player believes (§4's rule).
    pub believed: bool,
    pub confidence: ConfidenceDto,
    /// When it was last heard.
    pub heard: DateView,
    /// Newest first.
    pub sources: Vec<ClaimSourceView>,
    /// Shown wrong by something the player did (never revealing the truth).
    pub refuted: Option<RefutedView>,
}

/// What the player believes of one subject, and every claim behind it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BeliefView {
    /// How sure they can be of the belief (`None`: no claim stands).
    pub confidence: Option<ConfidenceDto>,
    /// Sources disagree: another claim stands beside the belief, and the
    /// notebook lists them side by side.
    pub disagree: bool,
    /// The belief first, then the other claims standing (most independent
    /// sources first), then the refuted ones (newest first).
    pub claims: Vec<HeardClaimView>,
}

/// How the player believes power is held in a town (POWER_SHAPES §4): the
/// shape their claims point to, and whom they take for its holders.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PowerBeliefView {
    /// The shape's id in the registry (`shape.patron`, …): what the claims
    /// point to, never the town's own. `None` while no claim stands (every
    /// one heard was shown wrong): the player knows who it is not.
    pub shape: Option<String>,
    /// Fluent key of its name (`shape-patron`, …).
    pub name_key: Option<String>,
    /// Whom the player takes for its holders, the leading one first (empty:
    /// nobody runs things).
    pub holders: Vec<PersonRefView>,
    /// A family's name, for a family.
    pub family: Option<String>,
    pub confidence: Option<ConfidenceDto>,
    pub belief: BeliefView,
}

// --- Building them ------------------------------------------------------------------

fn full_name(st: &State, id: CharacterId) -> String {
    characters::profile(&st.politics, &st.world, id)
        .map(|p| p.full_name())
        .unwrap_or_default()
}

/// A person a claim names, by their name in full: the claim itself named
/// them to the player.
fn named(engine: &Engine, id: CharacterId) -> Option<PersonRefView> {
    person_ref(engine, id)
}

/// How well placed someone is to know a subject, from what anyone can
/// see of them (`talk_params.fallible`'s `level` and `post` terms, scaled
/// to 0..1): `near` from ⅔, `far` below ⅓. The terms that read who holds
/// the power (working beside them, a tie with them) are left out, so the
/// word never hints at the truth.
pub fn closeness_band(engine: &Engine, speaker: CharacterId, s: &Subject) -> &'static str {
    let st = engine.state();
    let content = engine.content();
    let f = &content.talk.fallible;
    let level = Level::ALL
        .iter()
        .position(|l| *l == characters::knows::expected_knows(st, content, speaker, s))
        .unwrap_or(0) as f64
        / (Level::ALL.len() - 1).max(1) as f64;
    let pol = &st.politics;
    let c = pol.characters.get(speaker);
    let post = c
        .and_then(|c| c.politician)
        .and_then(|p| pol.get(p))
        .is_some_and(|p| p.in_office())
        || c.and_then(|c| c.named.as_deref())
            .and_then(|n| content.occupation(&n.occupation))
            .is_some_and(|o| o.leader);
    let weight = f.level + f.post;
    let x = if weight > 0.0 {
        (f.level * level + f.post * f64::from(u8::from(post))) / weight
    } else {
        0.0
    };
    if x >= 2.0 / 3.0 {
        "near"
    } else if x >= 1.0 / 3.0 {
        "middling"
    } else {
        "far"
    }
}

/// Who a source names (a conversation, a meeting, a sponsor).
fn source_person(src: &Source) -> Option<CharacterId> {
    match src {
        Source::Talk { person, .. } | Source::Met { person } | Source::Sponsor { person, .. } => {
            Some(*person)
        }
        _ => None,
    }
}

fn source_view(gate: &Gate<'_>, s: &Subject, cs: &ClaimSource) -> ClaimSourceView {
    let engine = gate.engine();
    let who = source_person(&cs.source);
    ClaimSourceView {
        on: DateView::of(cs.on),
        key: learned_key(&cs.source),
        args: source_args(gate, &cs.source),
        person: who.and_then(|p| crate::characters::person_ref_known(engine, gate, p)),
        closeness: who.map(|p| closeness_band(engine, p, s).to_string()),
        first_hand: cs.first_hand,
        exchange: match &cs.source {
            Source::Talk { person, topic } => {
                crate::talk::exchange_for(engine.state(), *person, topic, cs.on, s)
            }
            _ => None,
        },
    }
}

fn refuted_view(r: &Refuted) -> RefutedView {
    let key = match &r.source {
        Source::Action { action, .. } => match action.as_str() {
            "broker.lobby" | "broker.favour" | "broker.oppose" | "broker.expose" | "filed"
            | "gossip" | "lobby.broker" => {
                format!("refuted-{}", action.replace(['.', '_'], "-"))
            }
            _ => "refuted-other".into(),
        },
        _ => "refuted-other".into(),
    };
    RefutedView {
        on: DateView::of(r.on),
        key,
    }
}

/// What a claim says, as a Fluent key and its arguments.
fn value_text(
    engine: &Engine,
    v: &ClaimValue,
) -> (
    String,
    BTreeMap<String, String>,
    Option<PersonRefView>,
    Option<PostDto>,
) {
    let st = engine.state();
    let mut args = BTreeMap::new();
    match v {
        ClaimValue::Person { person } => {
            args.insert("name".into(), full_name(st, *person));
            ("claim-person".into(), args, named(engine, *person), None)
        }
        ClaimValue::Nobody => ("claim-nobody".into(), args, None, None),
        ClaimValue::Stands { post } => {
            for (k, v) in seat_args(engine, *post) {
                args.insert(k.into(), v);
            }
            (
                "claim-stands".into(),
                args,
                None,
                Some(crate::post::post_dto(engine, *post)),
            )
        }
        ClaimValue::NotStanding => ("claim-not-standing".into(), args, None, None),
        ClaimValue::Gossip { fact } => match fact {
            GossipFact::CloseTo { other } | GossipFact::Owes { other } => {
                args.insert("other".into(), full_name(st, *other));
                (
                    format!("claim-gossip-{}", fact.key().replace('_', "-")),
                    args,
                    named(engine, *other),
                    None,
                )
            }
            GossipFact::Hides => ("claim-gossip-hides".into(), args, None, None),
        },
    }
}

/// The words for a post a rival may stand for: `rival-seat-ward` (`$ward`)
/// for the player's own districted seat, `rival-seat-ward-other` for
/// another, else `rival-seat-office` (`$post_key`, the constitution's label).
pub(crate) fn seat_args(
    engine: &Engine,
    post: mandate_sim::politics::Post,
) -> Vec<(&'static str, String)> {
    let dto = crate::post::post_dto(engine, post);
    let mine = crate::knowledge::rival_seat(engine) == Some(post)
        || mandate_sim::player::posts(engine.state()).contains(&post);
    match dto.constituency_number {
        Some(n) => vec![
            (
                "seat_key",
                if mine {
                    "rival-seat-ward"
                } else {
                    "rival-seat-ward-other"
                }
                .into(),
            ),
            ("ward", n.to_string()),
        ],
        None => vec![
            ("seat_key", "rival-seat-office".into()),
            ("post_key", dto.label_key),
        ],
    }
}

fn claim_view(
    gate: &Gate<'_>,
    s: &Subject,
    c: &Claim,
    believed: bool,
    confidence: Confidence,
) -> HeardClaimView {
    let (key, args, person, post) = value_text(gate.engine(), &c.value);
    HeardClaimView {
        key,
        args,
        person,
        post,
        believed,
        confidence: confidence.into(),
        heard: DateView::of(c.latest()),
        sources: c
            .sources
            .iter()
            .rev()
            .map(|x| source_view(gate, s, x))
            .collect(),
        refuted: c.refuted.as_ref().map(refuted_view),
    }
}

/// Whether a subject is one people can be wrong about.
pub fn fallible(s: &Subject) -> bool {
    matches!(
        s,
        Subject::Broker { .. } | Subject::RivalPlans { .. } | Subject::Person { .. }
    )
}

/// What the player believes of a subject people can be wrong about, with
/// every claim behind it: `None` for any other subject, or when there is
/// nothing to show (no claim, and the subject not heard of).
pub fn belief_view(engine: &Engine, s: &Subject) -> Option<BeliefView> {
    if !fallible(s) {
        return None;
    }
    let st = engine.state();
    let gate = Gate::of(engine);
    let believed = k::believed(st, s);
    let entry = st
        .player
        .as_ref()
        .filter(|p| !p.knowledge.lab_omniscient)
        .and_then(|p| p.knowledge.entry(s))
        .filter(|e| !e.claims.is_empty());
    let Some(e) = entry else {
        // No claim held: the belief is what `believed` reads (the truth, as
        // before claims, for a level set without one; the truth, seen, with
        // the lab switch or without a player). Gossip needs a claim.
        if matches!(s, Subject::Person { .. }) || gate.level(s) < Level::Heard {
            return None;
        }
        let (v, conf) = believed?;
        let c = Claim {
            value: v,
            sources: Vec::new(),
            refuted: None,
        };
        let mut view = claim_view(&gate, s, &c, true, conf);
        view.heard = DateView::of(st.calendar.date);
        return Some(BeliefView {
            confidence: Some(conf.into()),
            disagree: false,
            claims: vec![view],
        });
    };
    let belief = e.belief().map(|(c, conf)| (c.value.clone(), conf));
    let mut standing: Vec<&Claim> = e.claims.iter().filter(|c| c.refuted.is_none()).collect();
    // Strongest first: as `Entry::belief` ranks them.
    standing.sort_by(|a, b| {
        (b.first_hand(), b.independent(), b.latest()).cmp(&(
            a.first_hand(),
            a.independent(),
            a.latest(),
        ))
    });
    let mut refuted: Vec<&Claim> = e.claims.iter().filter(|c| c.refuted.is_some()).collect();
    refuted.sort_by_key(|c| std::cmp::Reverse(c.refuted.as_ref().map(|r| r.on)));
    let claims: Vec<HeardClaimView> = standing
        .iter()
        .chain(refuted.iter())
        .map(|c| {
            let is = belief.as_ref().is_some_and(|(v, _)| *v == c.value) && c.refuted.is_none();
            claim_view(&gate, s, c, is, c.confidence())
        })
        .collect();
    Some(BeliefView {
        confidence: belief.as_ref().map(|(_, c)| (*c).into()),
        disagree: standing.len() > 1,
        claims,
    })
}

// --- The believed shape -----------------------------------------------------------------

/// The registry's first shape whose holders are of this kind.
fn shape_of<'a>(
    content: &'a mandate_content::ContentBundle,
    kind: &str,
) -> Option<&'a PowerShapeDef> {
    content
        .power_shapes
        .iter()
        .find(|d| d.holders.key() == kind)
}

/// Whether someone leads an organization (their occupation leads one).
fn leads(engine: &Engine, id: CharacterId) -> Option<String> {
    engine
        .state()
        .politics
        .characters
        .get(id)
        .and_then(|c| c.named.as_deref())
        .filter(|n| {
            engine
                .content()
                .occupation(&n.occupation)
                .is_some_and(|o| o.leader)
        })
        .map(|n| n.occupation.clone())
}

/// The holder of a town's executive office (the constitution's), if a
/// person other than the player holds it.
fn executive(engine: &Engine, town: MunicipalityId) -> Option<CharacterId> {
    let st = engine.state();
    let c = engine.content().constitutions.get(&st.meta.constitution)?;
    let p = mandate_sim::politics::executive_of(&st.politics, c, Jurisdiction::town(town))?;
    st.politics
        .get(p)
        .filter(|p| !p.is_player)
        .map(|p| p.character)
}

/// The people of town who share someone's family name and hold a post or
/// lead an organization (public), them first.
fn kin(engine: &Engine, town: MunicipalityId, id: CharacterId) -> Vec<CharacterId> {
    let st = engine.state();
    let pol = &st.politics;
    let Some(name) = characters::town::family_name(pol, id).filter(|f| !f.is_empty()) else {
        return Vec::new();
    };
    let mut people: Vec<CharacterId> = pol
        .politicians
        .iter()
        .filter(|p| p.in_office() && !p.is_player && p.municipality() == town.0)
        .map(|p| p.character)
        .collect();
    people.extend(characters::town::leaders_in(
        pol,
        &st.world,
        engine.content(),
        town,
    ));
    let mut out = vec![id];
    for p in people {
        if !out.contains(&p) && characters::town::family_name(pol, p) == Some(name) {
            out.push(p);
        }
    }
    out
}

/// Whether the town has a paper of its own with the reach the paper's
/// shape asks for (its `outlet` condition; any reach when it names none).
fn has_paper(engine: &Engine, town: MunicipalityId, def: &PowerShapeDef) -> bool {
    let reach = def
        .when
        .iter()
        .find_map(|c| match c {
            Condition::Outlet { reach_min } => Some(*reach_min),
            _ => None,
        })
        .unwrap_or(0.0);
    let at = Jurisdiction::town(town);
    engine
        .state()
        .media
        .outlets
        .iter()
        .any(|o| !o.social && o.scope.at() == at && o.reach as f64 >= reach)
}

/// How the player believes power is held in a town (module doc): `None`
/// until they have heard of who runs it; without a shape while no claim
/// stands.
pub fn power_view(engine: &Engine, town: MunicipalityId) -> Option<PowerBeliefView> {
    let st = engine.state();
    let content = engine.content();
    let s = Subject::Broker { town };
    if k::knows(st, &s) < Level::Heard {
        return None;
    }
    let belief = belief_view(engine, &s)?;
    let Some((value, conf)) = k::believed(st, &s) else {
        return Some(PowerBeliefView {
            shape: None,
            name_key: None,
            holders: Vec::new(),
            family: None,
            confidence: None,
            belief,
        });
    };
    let people = |ids: &[CharacterId]| -> Vec<PersonRefView> {
        ids.iter().filter_map(|id| named(engine, *id)).collect()
    };
    let pick = |kind: &str| shape_of(content, kind);
    let (def, holders, family) = match value {
        ClaimValue::Nobody => (pick("nobody"), Vec::new(), None),
        ClaimValue::Person { person } => {
            // Another standing claim naming the leader of an organization of
            // another kind: two camps.
            let other = st
                .player
                .as_ref()
                .filter(|p| !p.knowledge.lab_omniscient)
                .and_then(|p| p.knowledge.entry(&s))
                .and_then(|e| {
                    let mine = leads(engine, person)?;
                    e.claims
                        .iter()
                        .filter(|c| c.refuted.is_none())
                        .filter_map(|c| c.value.person())
                        .filter(|p| *p != person)
                        .find(|p| leads(engine, *p).is_some_and(|o| o != mine))
                });
            let family_of = kin(engine, town, person);
            let paper = pick("outlet_owner").filter(|d| {
                matches!(&d.holders, HoldersDef::OutletOwner { occupations }
                    if leads(engine, person).is_some_and(|o| occupations.contains(&o)))
                    && has_paper(engine, town, d)
            });
            if let (Some(o), Some(d)) = (other, pick("camps")) {
                (Some(d), vec![person, o], None)
            } else if executive(engine, town) == Some(person) && pick("executive").is_some() {
                (pick("executive"), vec![person], None)
            } else if family_of.len() >= 2 && pick("family").is_some() {
                let name = characters::town::family_name(&st.politics, person).map(String::from);
                (pick("family"), family_of, name)
            } else if paper.is_some() {
                (paper, vec![person], None)
            } else {
                (pick("broker"), vec![person], None)
            }
        }
        _ => return None,
    };
    let def = def?;
    Some(PowerBeliefView {
        shape: Some(def.id.clone()),
        name_key: Some(def.name_key.clone()),
        holders: people(&holders),
        family,
        confidence: Some(conf.into()),
        belief,
    })
}
