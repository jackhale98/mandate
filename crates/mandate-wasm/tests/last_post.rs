//! The last post held (M6 note 16): a politician who leaves office keeps
//! the post they held (by the constitution's ids, any tier) and the day it
//! ended; the character sheet shows it for someone out of office, from
//! `known` on.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_content::ContentBundle;
use mandate_protocol::*;
use mandate_sim::characters::{self, CharacterId, knows};
use mandate_sim::player::knowledge::{self, Level, Source, Subject};
use mandate_sim::politics::Role;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::sync::{Arc, OnceLock};

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        Arc::new(
            mandate_content::load(&mandate_content::embedded::sources())
                .unwrap()
                .0,
        )
    })
    .clone()
}

/// A game played through its first election (idle): seats change hands.
fn after_an_election(seed: u64) -> Engine {
    let mut e = generate(&WorldConfig::new(seed, WorldSize::Small), content()).unwrap();
    let start = e.state().calendar.date;
    for _ in 0..120 {
        if e.state()
            .politics
            .elections
            .last_election
            .is_some_and(|d| d > start)
        {
            break;
        }
        if e.apply(Command::EndTurn).is_err() {
            break;
        }
    }
    e
}

#[test]
fn leaving_office_records_the_post_and_the_day() {
    let e = after_an_election(2026);
    let st = e.state();
    let c = e
        .content()
        .constitutions
        .get(&st.meta.constitution)
        .unwrap();
    let held = st.politics.elections.last_election.unwrap();
    let mut left_now = 0;
    for p in &st.politics.politicians {
        let Some(last) = p.last_post else { continue };
        // The post is one of the constitution's, by its id.
        assert!(last.post.def(c).is_some(), "{:?}", last.post);
        assert!(last.ended <= st.calendar.date);
        if last.ended == held {
            left_now += 1;
            // Whoever lost a post at this election is out of office now, or
            // holds another post.
            assert!(p.role.post() != Some(last.post));
        }
    }
    assert!(left_now > 0, "nobody left office at the election");
    // The election's losers among the incumbents are exactly those.
    for r in st
        .politics
        .elections
        .results
        .iter()
        .filter(|r| r.date == held)
    {
        let Some(inc) = r.incumbent.filter(|i| *i != r.winner) else {
            continue;
        };
        let p = st.politics.get(inc).unwrap();
        if matches!(p.role, Role::Private { .. }) {
            let last = p.last_post.expect("an incumbent who left has a last post");
            assert_eq!((last.post, last.ended), (r.seat, held));
        }
    }
    // Nobody who never left a post has one recorded.
    assert!(
        st.politics
            .politicians
            .iter()
            .any(|p| p.last_post.is_none())
    );
}

#[test]
fn the_sheet_shows_it_once_the_person_is_known() {
    let mut e = after_an_election(2026);
    let (former, sitting) = {
        let st = e.state();
        let home = mandate_sim::player::home(st).map(|m| m.0);
        let me = st.player.as_ref().unwrap().politician;
        let former = st
            .politics
            .politicians
            .iter()
            .filter(|p| p.id != me && !p.in_office() && p.last_post.is_some())
            .find(|p| Some(p.municipality()) == home)
            .or_else(|| {
                st.politics
                    .politicians
                    .iter()
                    .find(|p| p.id != me && !p.in_office() && p.last_post.is_some())
            })
            .expect("a former officeholder");
        let sitting = st
            .politics
            .politicians
            .iter()
            .find(|p| p.id != me && p.in_office())
            .unwrap();
        (former.clone(), sitting.clone())
    };
    let teach = |e: &mut Engine, person, level| {
        e.setup(|s| {
            knowledge::teach_one(s, Subject::Person { person }, level, Source::Lab);
        })
    };
    // Below `known` the sheet says nothing of it.
    let before = character_view(&e, former.character.0).unwrap();
    if matches!(
        before.knowledge.level,
        KnowledgeLevelDto::Unknown | KnowledgeLevelDto::Heard
    ) {
        assert_eq!(before.last_post, None);
    } else {
        assert!(before.last_post.is_some());
    }
    teach(&mut e, former.character, Level::Known);
    let v = character_view(&e, former.character.0).unwrap();
    let last = v
        .last_post
        .expect("known: the sheet shows the last post held");
    let was = former.last_post.unwrap();
    assert_eq!(last.post, post_dto(&e, was.post));
    assert_eq!(last.post.id, was.post.id());
    assert!(!last.post.label_key.is_empty() && last.post.role_key.starts_with("role-"));
    assert_eq!(last.ended, DateView::of(was.ended));
    assert_eq!(last.years_in_office, former.years_in_office as u32);
    // Someone in office shows their post, not a last one.
    teach(&mut e, sitting.character, Level::Detailed);
    assert_eq!(
        character_view(&e, sitting.character.0).unwrap().last_post,
        None
    );
    // The field is left out of the JSON when absent.
    let j = serde_json::to_value(character_view(&e, sitting.character.0).unwrap()).unwrap();
    assert!(j.get("last_post").is_none());
}

/// A former officeholder of the player's town (not the player), and someone
/// still in office there.
fn former_and_sitting(e: &Engine) -> (CharacterId, CharacterId) {
    let st = e.state();
    let home = mandate_sim::player::home(st).unwrap();
    let me = st.player.as_ref().unwrap().politician;
    let local = |p: &&mandate_sim::politics::Politician| {
        characters::municipality_of(&st.politics, &st.world, p.character) == Some(home.0)
    };
    let former = st
        .politics
        .politicians
        .iter()
        .filter(local)
        .find(|p| p.id != me && !p.in_office() && p.last_post.is_some())
        .expect("a former officeholder in the player's town")
        .character;
    let sitting = st
        .politics
        .politicians
        .iter()
        .filter(local)
        .find(|p| p.id != me && p.in_office())
        .expect("someone in office in the player's town")
        .character;
    (former, sitting)
}

/// Put a person at exactly `level` in the player's ledger (test setup).
fn set_level(e: &mut Engine, person: CharacterId, level: Level) {
    let s = Subject::Person { person };
    e.setup(|st| {
        let on = st.calendar.date;
        let k = &mut st.player.as_mut().unwrap().knowledge;
        k.lab_omniscient = false;
        k.entries.remove(&s);
        if level > Level::Unknown {
            k.learn(s.clone(), level, on, Source::Lab);
        }
    });
}

/// How someone sees the player (test setup).
fn relate(e: &mut Engine, holder: CharacterId, opinion: f32, trust: f32) {
    let me = characters::player_character(e.state()).unwrap();
    e.setup(|st| {
        st.politics.characters.edges.insert(
            (holder.0, me.0),
            characters::Relationship {
                opinion,
                trust,
                bonds: Vec::new(),
                familiar: 0,
            },
        );
    });
}

/// Known well, a former officeholder's sheet says the post and the years;
/// known less (heard of, or not at all), it says nothing of either (DEC-091).
#[test]
fn the_former_post_shows_only_to_who_knows_them_well() {
    let mut e = after_an_election(2026);
    let (former, _) = former_and_sitting(&e);
    let years = e
        .state()
        .politics
        .politicians
        .iter()
        .find(|p| p.character == former)
        .unwrap()
        .years_in_office as u32;
    for level in [Level::Unknown, Level::Heard] {
        set_level(&mut e, former, level);
        let v = character_view(&e, former.0).unwrap();
        assert_eq!(v.last_post, None, "{level:?}: nothing of the post");
        let j = serde_json::to_value(&v).unwrap();
        assert!(j.get("last_post").is_none());
    }
    for level in [Level::Known, Level::Detailed] {
        set_level(&mut e, former, level);
        let last = character_view(&e, former.0)
            .unwrap()
            .last_post
            .expect("known well: the post");
        assert_eq!(last.years_in_office, years);
        assert!(last.post.role_key.starts_with("role-"));
    }
}

/// A politician out of office plies a trade at a real workplace of their
/// town (INDUSTRIES I9): one that hosts the trade, the same on every read;
/// the sheet says where, from `heard` on, and "laid off" once it shuts.
#[test]
fn the_trade_is_at_a_workplace_of_their_town() {
    let mut e = after_an_election(2026);
    let st = e.state();
    let mut placed = 0;
    for p in st
        .politics
        .politicians
        .iter()
        .filter(|p| !p.in_office() && !p.is_player)
    {
        let Some(place) = knows::trade_place(st, e.content(), p.character) else {
            continue;
        };
        placed += 1;
        let town = characters::municipality_of(&st.politics, &st.world, p.character).unwrap();
        assert_eq!(place.municipality.0, town);
        let trade = knows::trade_of(st, e.content(), p.character).unwrap();
        assert!(
            trade.places.iter().any(|k| k == place.kind.key()),
            "{}",
            trade.id
        );
        assert!(!trade.leader && !trade.presides);
        // Stable: the same place on every read.
        let again = knows::trade_place(st, e.content(), p.character).unwrap();
        assert_eq!(again.id, place.id);
    }
    assert!(placed > 0, "nobody out of office has a workplace");
    // Nobody in office, and no named character, has one derived.
    for p in st.politics.politicians.iter().filter(|p| p.in_office()) {
        assert!(knows::trade_place(st, e.content(), p.character).is_none());
    }
    // The sheet: the former officeholder of the player's town.
    let (former, _) = former_and_sitting(&e);
    let Some(place) = knows::trade_place(e.state(), e.content(), former).map(|p| p.id) else {
        return;
    };
    set_level(&mut e, former, Level::Unknown);
    assert_eq!(character_view(&e, former.0).unwrap().trade_at, None);
    set_level(&mut e, former, Level::Heard);
    let t = character_view(&e, former.0).unwrap().trade_at.unwrap();
    assert_eq!(t.key, "sheet-trade-at");
    assert!(t.args.contains_key("place") || t.args.contains_key("place_key"));
    // It shuts: the same place, now "laid off".
    e.setup(|st| {
        let pl = &mut st.world.places[place.index()];
        pl.status = mandate_sim::world::PlaceStatus::Closed {
            since: st.calendar.date,
        };
    });
    let t = character_view(&e, former.0).unwrap().trade_at.unwrap();
    assert_eq!(t.key, "sheet-trade-laid-off");
}

/// A conversation's context, as `Talk` builds it (the player's town and
/// where they stand).
fn ctx_for<'a>(
    e: &'a Engine,
    speaker: CharacterId,
    about: Option<&'a mandate_sim::talk::AboutRef>,
) -> mandate_sim::talk::context::Ctx<'a> {
    let st = e.state();
    let pl = st.player.as_ref().unwrap();
    let me = characters::player_character(st).unwrap();
    mandate_sim::talk::context::Ctx {
        st,
        content: e.content(),
        town: pl.home(),
        me,
        speaker,
        about,
        here: pl.location,
        cap: knows::discretion_cap(st, e.content(), speaker, me, knows::Openness::default()),
    }
}

/// Every line a reply on `topic` may say, over many weeks, with its arguments.
fn said(
    ctx: &mandate_sim::talk::context::Ctx<'_>,
    topic: &str,
) -> Vec<(String, std::collections::BTreeMap<String, String>)> {
    let t = ctx.content.talk_topic(topic).unwrap();
    let mut out = Vec::new();
    for week in 0..60 {
        for p in mandate_sim::talk::reply::compose(ctx, t, &[], week, 0).parts {
            out.push((p.line.key.clone(), p.args.clone()));
        }
    }
    out
}

/// Talk says it: asked about a former officeholder, a speaker who would
/// tell that much names the post and the years (`$former_post`,
/// `$former_years`); a former officeholder can be asked about their time
/// in office (offered to them, and to nobody in office), says their post,
/// and of someone still in office tells who owes whom (`detailed`) to a
/// player they trust.
#[test]
fn talk_names_the_former_post_and_they_can_be_asked() {
    use mandate_sim::talk::AboutRef;
    let mut e = after_an_election(2026);
    let (former, sitting) = former_and_sitting(&e);
    let me = characters::player_character(e.state()).unwrap();
    let home = mandate_sim::player::home(e.state()).unwrap();
    // Someone local, with a trade, who likes the player.
    let speaker = (0..e.state().politics.characters.people.len() as u32)
        .map(CharacterId)
        .find(|c| {
            let st = e.state();
            *c != me
                && *c != former
                && characters::municipality_of(&st.politics, &st.world, *c) == Some(home.0)
                && st
                    .politics
                    .characters
                    .get(*c)
                    .is_some_and(|x| x.named.is_some())
        })
        .unwrap();
    relate(&mut e, speaker, 40.0, 0.4);
    let about = AboutRef::Person { person: former };
    let lines = said(&ctx_for(&e, speaker, Some(&about)), "topic.about");
    let (_, args) = lines
        .iter()
        .find(|(k, _)| k == "talk-about-person-former")
        .expect("a line about them names their former post");
    assert!(args["former_post_key"].starts_with("talk-"));
    assert!(args["former_role_key"].starts_with("role-"));
    assert!(args.contains_key("former_years"));

    // Their time in office: offered to them, not to someone in office.
    let topic = e.content().talk_topic("topic.past_office").unwrap();
    let offered = |e: &Engine, who| {
        ctx_for(e, who, None).all_hold(&topic.offered.when, &mut Default::default())
    };
    assert!(offered(&e, former));
    assert!(!offered(&e, sitting));
    relate(&mut e, former, 40.0, 0.4);
    let lines = said(&ctx_for(&e, former, None), "topic.past_office");
    assert!(
        lines
            .iter()
            .any(|(k, a)| k == "talk-past-self" && a.contains_key("former_post_key")),
        "{lines:?}"
    );
    // Asked about someone in office, by a player they trust: who owes whom.
    relate(&mut e, former, 70.0, 0.8);
    let about = AboutRef::Person { person: sitting };
    let lines = said(&ctx_for(&e, former, Some(&about)), "topic.past_office");
    assert!(
        lines.iter().any(|(k, _)| k == "talk-past-person-detailed"),
        "{lines:?}"
    );
    // Cool: nothing but the safe answer.
    relate(&mut e, former, -30.0, 0.1);
    let lines = said(&ctx_for(&e, former, Some(&about)), "topic.past_office");
    assert!(
        lines
            .iter()
            .all(|(k, _)| !k.starts_with("talk-past-person"))
    );
}

/// The sheet the web builds against (`CharacterSheet.test.tsx`): a former
/// officeholder of the player's town, known in detail. Written with
/// `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test last_post`;
/// otherwise the file must still read as today's view.
#[test]
fn fixture_a_former_officeholder_sheet() {
    let mut e = after_an_election(2026);
    let (former, _) = former_and_sitting(&e);
    set_level(&mut e, former, Level::Detailed);
    let v = character_view(&e, former.0).unwrap();
    assert!(v.last_post.is_some());
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/components/fixtures/pocket/character-former.json");
    let json = serde_json::to_string_pretty(&v).unwrap() + "\n";
    if std::env::var("MANDATE_WRITE_FIXTURES").is_ok() {
        std::fs::write(&path, json).unwrap();
    } else {
        let on_disk = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{} missing: write the fixtures", path.display()));
        let back: CharacterView = serde_json::from_str(&on_disk)
            .unwrap_or_else(|e| panic!("{} no longer reads as today's view: {e}", path.display()));
        assert_eq!(back, v, "{} is stale: write the fixtures", path.display());
    }
}
