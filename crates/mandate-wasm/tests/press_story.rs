//! An arc's press beat in the paper: the log tells it as a sentence about
//! the story (`event-arc-press`), and the paper runs the beat's own
//! headline, a line the English pack has (never a key made from the log's).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_sim::Engine;
use mandate_sim::events::EventKind;
use mandate_testkit as kit;

/// A planted flood's first press beat, idle: the world and the beat's event.
fn pressed(seed: u64) -> Option<(Engine, u32)> {
    let c = kit::only(&["arc.flood"]);
    let mut e = kit::world(&c, seed);
    kit::plant_flood(&mut e, 0.9);
    for _ in 0..30 {
        let id = e.state().events.iter().find_map(|ev| match &ev.kind {
            EventKind::ArcBeat { kind, .. } if kind == "press" => Some(ev.id.0),
            _ => None,
        });
        if let Some(id) = id {
            return Some((e, id));
        }
        e.apply(mandate_sim::Command::EndTurn).ok()?;
    }
    None
}

#[test]
fn the_paper_runs_a_press_beat_under_its_own_headline() {
    let (e, id) = (100..140)
        .find_map(pressed)
        .expect("a planted flood reaches its press beat in some world");
    let keys = mandate_content::validate::fluent_keys(&e.content().locale_text("en"));
    // The log's line is the sentence, with the headline as an argument.
    let ev = e
        .state()
        .events
        .iter()
        .find(|ev| ev.id.0 == id)
        .map(|ev| mandate_protocol::event_view(ev, &e))
        .unwrap();
    assert_eq!(ev.text_key, "event-arc-press");
    assert!(ev.args.contains_key("headline_key"), "{:?}", ev.args);
    let paper = mandate_protocol::newspaper_view(&e, 64).expect("the town's paper");
    let story = paper
        .articles
        .iter()
        .find(|a| a.event == Some(id))
        .expect("the paper runs the press beat");
    assert!(
        story.headline_key.starts_with("headline-arc-"),
        "{}",
        story.headline_key
    );
    assert_ne!(story.headline_key, "headline-arc-press");
    assert!(
        keys.contains(&story.headline_key),
        "no English line for {}",
        story.headline_key
    );
}
