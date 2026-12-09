//! Hidden place kinds (DEC-090 D7, TOWN_GENERATION §11, M6 G2): the base
//! kinds load, and a broken `hidden` rule gives the expected error.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{Issue, Severity, Source, bundle::read_dir_sources, load};
use std::path::Path;

const PLACES: &str = "base/places.jsonc";
const KNOWLEDGE: &str = "base/knowledge.jsonc";

fn base_sources() -> Vec<Source> {
    read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()
}

/// Replace text in one base file (once; the text must be there).
fn with_change(path: &str, from: &str, to: &str) -> Vec<Source> {
    let mut s = base_sources();
    let src = s.iter_mut().find(|x| x.path == path).unwrap();
    assert!(src.text.contains(from), "fixture text not found: {from}");
    src.text = src.text.replacen(from, to, 1);
    s
}

fn errors(sources: &[Source]) -> String {
    match load(sources) {
        Ok(_) => String::new(),
        Err(issues) => issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .map(Issue::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

const BACK_ROOM_HIDDEN: &str = r#""hidden": { "hoods": ["core", "inner"], "walk": ["evening", "late_night"], "looks_like": "shop" }"#;

#[test]
fn base_hidden_kinds_load() {
    let (b, _) = load(&base_sources()).unwrap();
    let hidden: Vec<&str> = b
        .places
        .iter()
        .filter(|p| p.hidden.is_some())
        .map(|p| p.key.as_str())
        .collect();
    assert_eq!(hidden, ["back_room", "works_yard", "allotments", "lookout"]);
}

#[test]
fn a_hidden_rule_must_name_real_hoods_and_an_ordinary_look() {
    let e = errors(&with_change(
        PLACES,
        BACK_ROOM_HIDDEN,
        r#""hidden": { "hoods": [], "looks_like": "shop" }"#,
    ));
    assert!(e.contains("`hoods` names where it may stand"), "{e}");
    let e = errors(&with_change(
        PLACES,
        BACK_ROOM_HIDDEN,
        r#""hidden": { "hoods": ["harbour"], "looks_like": "shop" }"#,
    ));
    assert!(e.contains("`harbour` is not a neighbourhood kind"), "{e}");
    let e = errors(&with_change(
        PLACES,
        BACK_ROOM_HIDDEN,
        r#""hidden": { "hoods": ["core"], "chance": 1.5, "looks_like": "shop" }"#,
    ));
    assert!(e.contains("`chance` is a share"), "{e}");
    let e = errors(&with_change(
        PLACES,
        BACK_ROOM_HIDDEN,
        r#""hidden": { "hoods": ["core"], "looks_like": "castle" }"#,
    ));
    assert!(e.contains("`looks_like` `castle`"), "{e}");
}

#[test]
fn nothing_critical_lives_only_at_a_hidden_place() {
    // An action only home offers: auto-routing tries home after every
    // place, so it would lead to the back room before it was found.
    let e = errors(&with_change(
        PLACES,
        r#""actions": ["lobby", "trade_favor"],
      "late_night""#,
        r#""actions": ["lobby", "trade_favor", "rest"],
      "late_night""#,
    ));
    assert!(e.contains("hidden kind offers `rest`"), "{e}");
    // A fallback to a hidden kind.
    let e = errors(&with_change(
        PLACES,
        BACK_ROOM_HIDDEN,
        &format!(r#"{BACK_ROOM_HIDDEN}, "fallback": "diner""#),
    ));
    assert!(e.contains("a hidden kind has no fallback"), "{e}");
}

#[test]
fn hidden_places_are_shown_on_a_visit_never_given() {
    // A visit's introduction or a verb shows them (the base pack does both);
    // the primer may not hand them out.
    let e = errors(&with_change(
        KNOWLEDGE,
        r#"{ "subject": "council", "which": "town", "level": "heard" },"#,
        r#"{ "subject": "council", "which": "town", "level": "heard" },
      { "subject": "hidden_places", "which": "back_room", "level": "heard" },"#,
    ));
    assert!(
        e.contains("hidden places are shown on a visit, never given"),
        "{e}"
    );
}
