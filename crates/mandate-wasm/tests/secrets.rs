//! Secrets in the views (E9; ENGAGEMENT §5): the notebook words a secret as
//! far as the player knows it (its line, whose it is; the rest of its cast
//! and what is known only from `known`), and says what can be done with it:
//! dig (the odds shown are the odds rolled), tip off the press (the chance
//! its subject learns who it was), or that it is out. Also writes the
//! fixture the web reads
//! (`MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test secrets`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::*;
use mandate_sim::Engine;
use mandate_sim::actions::{Action, PlayerCommand};
use mandate_sim::characters::CharacterId;
use mandate_sim::narrative::secrets::{self, SUBJECT};
use mandate_sim::narrative::{Actor, CastEntry};
use mandate_sim::player::knowledge::{Level, Source};
use mandate_sim::world::Jurisdiction;
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn content() -> Arc<mandate_content::ContentBundle> {
    let (c, _) = mandate_content::load(&mandate_content::embedded::sources()).unwrap();
    Arc::new(c)
}

fn game(c: &Arc<mandate_content::ContentBundle>, seed: u64) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c.clone()).unwrap()
}

/// Colleagues of the player's town (not the player), as people.
fn colleagues(e: &Engine) -> Vec<CharacterId> {
    let st = e.state();
    let at = Jurisdiction::town(st.player.as_ref().unwrap().home());
    mandate_sim::politics::officials_at(&st.politics, at)
        .into_iter()
        .filter_map(|p| st.politics.get(p))
        .filter(|p| !p.is_player)
        .map(|p| p.character)
        .collect()
}

/// A debt secret about `subject`, held by the player at `level`.
fn debts(
    e: &mut Engine,
    c: &mandate_content::ContentBundle,
    subject: CharacterId,
    level: Level,
) -> u32 {
    let creditor = e
        .state()
        .politics
        .characters
        .people
        .iter()
        .find(|p| p.politician.is_none() && p.named.is_some())
        .map(|p| p.id)
        .unwrap();
    let k = c.secrets.kind("secret.debts").unwrap().clone();
    let cast = vec![
        CastEntry {
            role: SUBJECT.into(),
            actor: Actor::Person { id: subject },
        },
        CastEntry {
            role: "creditor".into(),
            actor: Actor::Person { id: creditor },
        },
    ];
    let mut id = 0;
    e.setup(|s| {
        let at = Jurisdiction::town(s.player.as_ref().unwrap().home());
        let h = secrets::make(
            s.meta.seed,
            s.calendar.date,
            &s.media,
            &s.politics,
            c,
            &k,
            cast,
            at,
            s.narrative.next_hidden,
        );
        id = s.narrative.hide(h);
        secrets::teach(s, c, id, level, Source::Lab);
    });
    id
}

fn entry(e: &Engine, id: u32) -> NotebookEntryView {
    notebook_view(e)
        .unwrap()
        .sections
        .into_iter()
        .flat_map(|s| s.entries)
        .find(|x| matches!(x.subject, SubjectDto::Secret { hidden } if hidden == id))
        .expect("the secret is in the notebook")
}

/// Three secrets: one heard of (dig, no tip), one known (dig and tip), one
/// tipped (out).
fn world(c: &Arc<mandate_content::ContentBundle>) -> (Engine, [u32; 3]) {
    let mut e = game(c, 6);
    let who = colleagues(&e);
    assert!(who.len() >= 3, "three colleagues");
    let heard = debts(&mut e, c, who[0], Level::Heard);
    let known = debts(&mut e, c, who[1], Level::Known);
    let out = debts(&mut e, c, who[2], Level::Known);
    let cmd = e.route(PlayerCommand::Act {
        action: Action::TipPress { hidden: out },
        late_night: false,
    });
    e.apply(cmd).unwrap();
    (e, [heard, known, out])
}

#[test]
fn the_notebook_words_a_secret_as_far_as_it_is_known() {
    let c = content();
    let (e, [heard, known, out]) = world(&c);
    let pct = |x: f64| (x * 100.0).round() as u32;
    // Heard of: its line and whose it is; no detail, no creditor; dig, no tip.
    let h = entry(&e, heard);
    assert_eq!(
        h.args.get("secret_key").map(String::as_str),
        Some("secret-debts")
    );
    assert!(h.args.contains_key("subject"));
    assert!(!h.args.contains_key("detail_key"));
    assert!(!h.args.contains_key("creditor"));
    let s = h.secret.unwrap();
    assert!(!s.out);
    assert_eq!(s.dig, Some(pct(secrets::dig_odds(e.state(), &c, heard))));
    assert_eq!(s.tip, None, "a rumour is not a story");
    assert!(s.tip_talk.is_none());
    // Known: the detail and the creditor; dig and tip.
    let k = entry(&e, known);
    assert_eq!(
        k.args.get("detail_key").map(String::as_str),
        Some("secret-debts-known")
    );
    assert!(k.args.contains_key("creditor"));
    let s = k.secret.unwrap();
    assert!(s.dig.is_some());
    assert_eq!(s.tip, Some(pct(c.secrets.source_exposed)));
    // Given to a reporter at the paper, at the tip's choice.
    let talk = s.tip_talk.expect("whom a tip is given to");
    assert_eq!(talk.topic, format!("choice.tip.{known}"));
    assert_eq!(talk.action, "tip_press");
    assert!(talk.person.id.is_some());
    // Tipped: out, nothing more to do.
    let s = entry(&e, out).secret.unwrap();
    assert!(s.out);
    assert_eq!((s.dig, s.tip), (None, None));
    // The story ran.
    assert!(e.state().media.scandals.iter().any(|x| x.hidden == out));
}

#[test]
fn every_secret_line_has_its_words() {
    let c = content();
    let text = c.locale_text("en");
    let keys = mandate_content::validate::fluent_keys(&text);
    let has = |k: &str| keys.iter().any(|x| x == k);
    for k in &c.secrets.kinds {
        for key in [
            k.name_key.clone(),
            format!("{}-known", k.name_key),
            format!("{}-detailed", k.name_key),
        ] {
            assert!(has(&key), "{key}");
        }
    }
    for key in [
        "talk-secret-ask",
        "outcome-secret-told-heard",
        "outcome-secret-told-known",
        "outcome-secret-told-detailed",
        "outcome-secret-nothing",
        "talk-secret-told-heard",
        "talk-secret-told-known",
        "talk-secret-told-detailed",
        "talk-secret-told-nothing",
        "outcome-investigate-found",
        "outcome-investigate-nothing",
        "outcome-tip-press",
        "outcome-tip-press-exposed",
        "tip-choice",
        "tip-cost-exposed",
        "ui-secret-dig",
        "ui-secret-tip",
        "ui-secret-out",
        "notebook-secret",
        "lead-secret-person",
        "lead-secret-person-unnamed",
        "lead-secret-place",
        "learned-frame",
        "why-player-investigate",
        "why-player-tip_press",
    ] {
        assert!(has(key), "{key}");
    }
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/components/fixtures/pocket")
}

/// The fixture the web reads (`Secrets.test.tsx`): a notebook with a secret
/// heard of, one known and one out.
#[test]
fn fixtures_are_secret_views_the_engine_made() {
    let c = content();
    let (e, _) = world(&c);
    let v = serde_json::to_value(notebook_view(&e).unwrap()).unwrap();
    let dir = fixture_dir();
    let file = "notebook-secrets.json";
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        std::fs::create_dir_all(&dir).unwrap();
        let mut text = serde_json::to_string_pretty(&v).unwrap();
        text.push('\n');
        std::fs::write(dir.join(file), text).unwrap();
    }
    let read = std::fs::read_to_string(dir.join(file)).unwrap_or_else(|_| {
        panic!("{file} is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test secrets fixtures")
    });
    let stale = "the fixture no longer reads as the view: write the fixtures again";
    let got: serde_json::Value = serde_json::from_str(&read).expect(stale);
    assert_eq!(got, v, "{stale}");
}
