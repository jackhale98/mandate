//! The paper on the player's work (E5) and two "Why?" text follow-ups, as
//! the client reads them: every variable a line uses has its argument (a
//! `_key` argument's own line in turn), so the web renders no raw `{$…}`.
//!
//! - a story about the player's work heads the paper with its own headline
//!   and a line in the outlet's slant;
//! - an arc's "A matter has opened…" line carries its first stage's facts
//!   (the water's title names a plant, whose name names its works);
//! - a storyline's title has every stage's arguments, and each stage line
//!   its own.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_sim::events::EventKind;
use mandate_sim::standin::{self, Kind, Seat};
use mandate_sim::{Command, Engine};
use mandate_testkit as kit;
use std::collections::{BTreeMap, BTreeSet};

type Placeholders = BTreeMap<String, BTreeSet<String>>;

fn placeholders(e: &Engine) -> Placeholders {
    mandate_content::validate::fluent_placeholders(&e.content().locale_text("en"))
}

/// What `key` with `args` leaves unrendered, the way the web's translator
/// renders it (`fluent.ts`: a `_key` argument is a line of its own, with
/// the same arguments): missing lines and variables with no argument.
fn unrendered(ph: &Placeholders, key: &str, args: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![key.to_string()];
    let mut seen = BTreeSet::new();
    while let Some(k) = todo.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        let Some(vars) = ph.get(&k) else {
            out.push(format!("no line `{k}`"));
            continue;
        };
        for v in vars {
            if let Some(sub) = args.get(&format!("{v}_key")) {
                todo.push(sub.clone());
            } else if !args.contains_key(v) {
                out.push(format!("`{k}` has no `${v}`"));
            }
        }
    }
    out
}

/// An engaged career until the paper reaches town with a story about the
/// player's work.
fn worked(seed: u64, turns: u32) -> Option<Engine> {
    let c = std::sync::Arc::new(kit::pack());
    let mut e = kit::world(&c, seed);
    for _ in 0..turns {
        let paper = mandate_protocol::newspaper_view(&e, 64)?;
        if paper
            .articles
            .iter()
            .any(|a| a.headline_key.starts_with("headline-work-"))
        {
            return Some(e);
        }
        if let Some(seat) = Seat::of_player(e.state(), e.content()) {
            standin::play_turn(&mut e, Kind::Engaged, seat);
        }
        e.apply(Command::EndTurn).ok()?;
    }
    None
}

#[test]
fn a_story_about_the_players_work_renders_whole() {
    // From seed 2 since members read the impact estimate (2026-12-08) moved
    // the worlds: seed 1's first story is a vote on a clean-air family law,
    // and the vote's event carries no `plant` for the family's name (a gap
    // in the work story's arguments, left for its owner).
    let e = (2..=5)
        .find_map(|s| worked(s, 60))
        .expect("an engaged career makes the paper within 60 turns");
    let ph = placeholders(&e);
    let paper = mandate_protocol::newspaper_view(&e, 64).unwrap();
    let mut n = 0;
    for a in paper
        .articles
        .iter()
        .filter(|a| a.headline_key.starts_with("headline-work-"))
    {
        n += 1;
        assert!(a.about_you, "{a:?}");
        assert!(a.event.is_some(), "a deed's story asks Why? of its event");
        let text = a.text_key.as_deref().expect("a line in the paper's slant");
        assert_eq!(
            text.strip_prefix("story-work-"),
            a.headline_key.strip_prefix("headline-work-")
        );
        assert_eq!(a.args.get("framing"), Some(&a.framing));
        for key in [a.headline_key.as_str(), text] {
            let missing = unrendered(&ph, key, &a.args);
            assert!(missing.is_empty(), "{key}: {missing:?} with {:?}", a.args);
        }
    }
    assert!(n > 0);
}

/// Fix 1: the water's "A matter has opened in …: the brook below …" names
/// the plant (three levels: the title, the plant's name, its works).
#[test]
fn an_arc_raised_names_what_its_first_stage_names() {
    let c = kit::only(&["arc.water"]);
    let mut e = kit::world(&c, 1);
    kit::raised(&mut e, "arc.water");
    let ph = placeholders(&e);
    let st = e.state();
    let raised = st
        .events
        .iter()
        .find(
            |x| matches!(&x.kind, EventKind::ArcRaised { template, .. } if template == "arc.water"),
        )
        .expect("the water was raised");
    let v = mandate_protocol::event_view(raised, &e);
    assert_eq!(v.text_key, "event-arc-raised");
    assert_eq!(
        v.args.get("title_key").map(String::as_str),
        Some("arc-water")
    );
    assert!(v.args.contains_key("plant_key"), "{:?}", v.args);
    let missing = unrendered(&ph, &v.text_key, &v.args);
    assert!(missing.is_empty(), "{missing:?} with {:?}", v.args);

    // Fix 2: the storyline's title has every stage's arguments; each stage
    // its own.
    let story = mandate_protocol::story_view(&e);
    let line = story
        .storylines
        .iter()
        .find(|s| s.title_key == "arc-water")
        .expect("the water on the story sheet");
    assert!(!line.stages.is_empty());
    for s in &line.stages {
        for k in s.args.keys() {
            assert!(line.args.contains_key(k), "the title lacks `{k}`");
        }
        let missing = unrendered(&ph, &s.text_key, &s.args);
        assert!(missing.is_empty(), "{}: {missing:?}", s.text_key);
    }
    let missing = unrendered(&ph, &line.title_key, &line.args);
    assert!(missing.is_empty(), "{missing:?}");
}

/// Small notes 8, item 1: a vote on a law drafted from a policy-family
/// proposal heads the paper with the family's name ("Clean air at
/// { $plant }"), whose slots the story must carry (as the bill view does),
/// else the headline renders with a missing variable. Every family, bound
/// where it can bind in a few small worlds (its trigger set aside: only the
/// name is read), enacted with the player's vote: the headline and the line
/// under it render whole, and so does the log's own line for the law.
#[test]
fn a_vote_on_a_family_law_names_the_family_whole() {
    use mandate_sim::events::EventId;
    use mandate_sim::media::{Story, StorySource, WorkKind};
    use mandate_sim::policy::families::{
        FamilyDraft, FamilyInstance, FamilyInstanceId, FamilyStatus, SponsorCast,
    };
    use mandate_sim::policy::{PolicyInstance, PolicyInstanceId, PolicyStatus};
    use mandate_sim::scheduler::Reads;
    use mandate_sim::spine::{Cause, Process};
    use mandate_sim::world::{Jurisdiction, MunicipalityId, RegionId};

    let c = std::sync::Arc::new(kit::pack());
    let mut left: BTreeSet<String> = c.policy_families.iter().map(|f| f.id.clone()).collect();
    let mut checked = 0;
    for seed in 1..=16 {
        if left.is_empty() {
            break;
        }
        let mut e = kit::world(&c, seed);
        let ph = placeholders(&e);
        let me = e.state().player.as_ref().unwrap().politician;
        let st = e.state();
        let outlet = st
            .media
            .town_outlet(kit::home(&e).0)
            .or(st.media.outlets.first())
            .expect("an outlet")
            .id;
        let mut places: Vec<Jurisdiction> = (0..e.state().world.municipalities.len() as u32)
            .map(|m| Jurisdiction::town(MunicipalityId(m)))
            .collect();
        places.extend(
            (0..e.state().world.regions.len() as u32)
                .map(|r| Jurisdiction::Region { id: RegionId(r) }),
        );
        places.push(Jurisdiction::Nation);
        let todo: Vec<_> = c
            .policy_families
            .iter()
            .filter(|f| left.contains(&f.id))
            .collect();
        for f in todo {
            let mut any = f.clone();
            any.trigger = None;
            let found = places.iter().find_map(|at| {
                mandate_sim::policy::families::probe(e.state(), &c, &any, *at)
                    .ok()
                    .map(|b| (*at, b))
            });
            let Some((at, bindings)) = found else {
                continue;
            };
            let args = {
                let r = Reads::of_state(e.state(), &c);
                mandate_sim::policy::families::binding_args(&r, &bindings)
            };
            let sponsors: Vec<SponsorCast> = Vec::new();
            let town = at.municipality().map_or(kit::home(&e).0, |m| m.0);
            let mut story = None;
            e.setup(|st| {
                let date = st.calendar.date;
                let inst: FamilyInstanceId = st.policy.families.ids.alloc();
                st.policy.families.instances.push(FamilyInstance {
                    id: inst,
                    family: f.id.clone(),
                    at,
                    bindings,
                    sponsors,
                    opened: date,
                    trigger_held: date,
                    status: FamilyStatus::Open,
                    drafts: Vec::new(),
                    args,
                });
                let id: PolicyInstanceId = st.policy.ids.alloc();
                st.policy.instances.push(PolicyInstance {
                    id,
                    template: f.id.clone(),
                    tier: f.tier,
                    jurisdiction: at.raw(),
                    sponsor: None,
                    params: Default::default(),
                    clauses: Vec::new(),
                    status: PolicyStatus::Enacted,
                    stage: 1,
                    next_stage_on: None,
                    votes: Vec::new(),
                    introduced_on: Some(date),
                    enacted_on: Some(date),
                    progress: 0.0,
                    awareness: 0.1,
                    end_reason: None,
                    cause: None,
                    ledger: Default::default(),
                    family: Some(FamilyDraft {
                        instance: inst,
                        choices: Vec::new(),
                        sponsor: None,
                        changed_axes: 0,
                    }),
                    estimate: None,
                    claims: None,
                    need: None,
                });
                let event: EventId = st.events.record(
                    date,
                    EventKind::PolicyEnacted {
                        policy: id.0,
                        municipality: town,
                        yes: 5,
                        no: 2,
                        overrode_veto: false,
                    },
                    Cause::Process(Process::Lawmaking),
                );
                story = Some(Story {
                    id: u32::MAX - checked,
                    outlet,
                    date,
                    source: StorySource::Work {
                        event,
                        kind: WorkKind::LawVoted,
                    },
                    subject: Some(me),
                    town,
                    framing: 0.0,
                    impact: 0.0,
                    aware: 0.0,
                    score: 1.0,
                });
            });
            let story = story.unwrap();
            let a = mandate_protocol::article(&e, &story).expect("the story's article");
            assert_eq!(a.headline_key, "headline-work-law-voted");
            assert_eq!(a.args.get("policy_key"), Some(&f.name_key), "{}", f.id);
            let text = a.text_key.clone().unwrap();
            for key in [a.headline_key.as_str(), text.as_str()] {
                let missing = unrendered(&ph, key, &a.args);
                assert!(
                    missing.is_empty(),
                    "{}: {key}: {missing:?} with {:?}",
                    f.id,
                    a.args
                );
            }
            // The log's own line for the law (`event-policy-enacted`).
            let StorySource::Work { event, .. } = story.source else {
                unreachable!()
            };
            let v = mandate_protocol::event_view(e.state().events.get(event).unwrap(), &e);
            let missing = unrendered(&ph, &v.text_key, &v.args);
            assert!(
                missing.is_empty(),
                "{}: {missing:?} with {:?}",
                f.id,
                v.args
            );
            if f.id == "family.clean_air" {
                paper_fixture(&e, a);
            }
            left.remove(&f.id);
            checked += 1;
        }
    }
    assert!(checked > 0);
    assert!(
        left.is_empty(),
        "families never bound in sixteen small worlds: {left:?}"
    );
}

/// The paper with the clean-air law's vote at its head, for the phone
/// screenshot (`web/e2e/small-notes-8-shots.spec.ts`). Written with
/// `MANDATE_WRITE_FIXTURES=1`; otherwise the file must still read as
/// today's view.
fn paper_fixture(e: &mandate_sim::Engine, a: mandate_protocol::ArticleView) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/components/fixtures/pocket/newspaper-family-law.json");
    if std::env::var("MANDATE_WRITE_FIXTURES").is_ok() {
        let mut paper = mandate_protocol::newspaper_view(e, 24).expect("the paper");
        paper.articles.insert(0, a);
        std::fs::write(&path, serde_json::to_string_pretty(&paper).unwrap() + "\n").unwrap();
    } else {
        let on_disk: mandate_protocol::NewspaperView = serde_json::from_str(
            &std::fs::read_to_string(&path).expect(
                "newspaper-family-law.json: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test press_work",
            ),
        )
        .unwrap();
        assert_eq!(on_disk.articles[0].headline_key, a.headline_key);
        assert_eq!(
            on_disk.articles[0].args.get("policy_key"),
            a.args.get("policy_key")
        );
    }
}
