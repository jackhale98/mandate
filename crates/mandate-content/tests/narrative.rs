#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Narrative content validation (DEC-073, DEC-077 §4, DEC-032): every option
//! costs someone and buys something, exactly one default, roles resolve,
//! requests are raised by goals.
use mandate_content::{Severity, Source, bundle::read_dir_sources, load};
use std::path::Path;

fn with(extra: &str) -> Vec<String> {
    let mut src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    src.push(Source {
        path: "aa_test/dilemmas.jsonc".into(),
        text: extra.into(),
    });
    match load(&src) {
        Ok(_) => Vec::new(),
        Err(issues) => issues
            .into_iter()
            .filter(|i| i.severity == Severity::Error)
            .map(|i| i.to_string())
            .collect(),
    }
}

fn dilemma(options: &str, roles: &str) -> String {
    format!(
        r#"{{"kind":"dilemmas","items":[{{"id":"dilemma.test","category":"significant",
        "title_key":"dilemma-pollution","situation_key":"dilemma-pollution-situation",
        "roles":[{roles}],"cooldown_days":30,"asker":{ASKER},"options":[{options}]}}]}}"#
    )
}

const ASKER: &str = r#"{"role":"who","line_key":"dilemma-pollution-wait"}"#;
const ROLE: &str = r#"{"id":"who","cast":{"type":"office"}}"#;

fn opt(id: &str, default: bool, effects: &str) -> String {
    format!(
        r#"{{"id":"{id}","default":{default},"label_key":"dilemma-pollution-wait","aftermath_key":"dilemma-pollution-wait-after","effects":[{effects}]}}"#
    )
}

#[test]
fn the_base_narrative_content_is_valid() {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    let (b, warnings) = load(&src).unwrap();
    assert!(warnings.is_empty());
    let standalone = b
        .dilemmas
        .iter()
        .filter(|d| {
            d.category != mandate_content::DilemmaCategory::Request
                && !d.arc_only
                && d.raised_by.is_none()
        })
        .count();
    // DEC-100 asks for 90–110 templates (E3 grows the pool toward it).
    assert!(
        (8..=110).contains(&standalone),
        "{standalone} base dilemmas"
    );
    // Storylines are arcs (DEC-109): the three that were, and the budget round.
    assert!(b.arcs.len() >= 4);
    assert_eq!(b.storytellers.len(), 3);
}

#[test]
fn an_option_without_a_cost_is_an_error() {
    let good = r#"{"type":"opinion","role":"who","delta":-5}"#;
    let free = r#"{"type":"money","amount":500}"#;
    let e = with(&dilemma(
        &[opt("a", true, good), opt("b", false, free)].join(","),
        ROLE,
    ));
    assert!(e.iter().any(|x| x.contains("at least one cost")), "{e:?}");
}

#[test]
fn a_cast_names_no_office_by_a_word_of_its_own() {
    // DEC-098: the executive is `{ "type": "office" }` (or an office by
    // constitution id); the old `{ "type": "mayor" }` is refused.
    let both = r#"{"type":"opinion","role":"who","delta":-5},{"type":"money","amount":500}"#;
    let options = [opt("a", true, both), opt("b", false, both)].join(",");
    assert!(with(&dilemma(&options, ROLE)).is_empty());
    let old = r#"{"id":"who","cast":{"type":"mayor"}}"#;
    assert!(!with(&dilemma(&options, old)).is_empty());
}

/// Someone puts every decision to the player (DEC-121): a scene's people,
/// or an asker, who is a person of the cast with words the locale has.
#[test]
fn a_decision_has_someone_who_asks() {
    let both = r#"{"type":"opinion","role":"who","delta":-5},{"type":"money","amount":500}"#;
    let options = [opt("a", true, both), opt("b", false, both)].join(",");
    let asked = format!(r#""asker":{ASKER},"#);
    let good = dilemma(&options, ROLE);
    assert!(with(&good).is_empty());
    for (to, why) in [
        ("", "someone puts a decision to the player"),
        (
            r#""asker":{"role":"ghost","line_key":"dilemma-pollution-wait"},"#,
            "unknown role `ghost`",
        ),
        (
            r#""asker":{"role":"who","line_key":"dilemma-pollution-mislaid"},"#,
            "missing Fluent key `dilemma-pollution-mislaid`",
        ),
    ] {
        let e = with(&good.replace(&asked, to));
        assert!(e.iter().any(|x| x.contains(why)), "{why}: {e:?}");
    }
    let scene = format!(r#"{asked}"scene":"scene.pollution","#);
    let e = with(&good.replace(&asked, &scene));
    assert!(e.iter().any(|x| x.contains("with no scene")), "{e:?}");
    // A neighborhood says nothing.
    let hood = format!(r#"{ROLE},{{"id":"hood","cast":{{"type":"ward_neighborhood"}}}}"#);
    let e = with(
        &dilemma(&options, &hood).replace(r#""asker":{"role":"who""#, r#""asker":{"role":"hood""#),
    );
    assert!(e.iter().any(|x| x.contains("is not a person")), "{e:?}");
}

#[test]
fn defaults_and_roles_are_checked() {
    let both = r#"{"type":"opinion","role":"who","delta":-5},{"type":"money","amount":500}"#;
    // Two defaults.
    let e = with(&dilemma(
        &[opt("a", true, both), opt("b", true, both)].join(","),
        ROLE,
    ));
    assert!(e.iter().any(|x| x.contains("exactly one option")), "{e:?}");
    // An unknown role.
    let ghost = r#"{"type":"opinion","role":"ghost","delta":-5},{"type":"money","amount":500}"#;
    let e = with(&dilemma(
        &[opt("a", true, ghost), opt("b", false, both)].join(","),
        ROLE,
    ));
    assert!(
        e.iter().any(|x| x.contains("unknown role `ghost`")),
        "{e:?}"
    );
    // A default that costs time.
    let slow = r#"{"type":"slots","n":1},{"type":"money","amount":500}"#;
    let e = with(&dilemma(
        &[opt("a", true, slow), opt("b", false, both)].join(","),
        ROLE,
    ));
    assert!(e.iter().any(|x| x.contains("cannot cost time")), "{e:?}");
    // A request no goal raises.
    let req = r#"{"kind":"dilemmas","items":[{"id":"request.orphan","category":"request",
        "title_key":"dilemma-pollution","situation_key":"dilemma-pollution-situation",
        "roles":[{"id":"holder","cast":{"type":"goal_holder"}}],"cooldown_days":30,"options":[
        {"id":"a","default":true,"label_key":"dilemma-pollution-wait","aftermath_key":"dilemma-pollution-wait-after","effects":[{"type":"opinion","role":"holder","delta":-5},{"type":"money","amount":5}]},
        {"id":"b","label_key":"dilemma-pollution-wait","aftermath_key":"dilemma-pollution-wait-after","effects":[{"type":"opinion","role":"holder","delta":5},{"type":"money","amount":-5}]}]}]}"#;
    let e = with(req);
    assert!(e.iter().any(|x| x.contains("raised by a goal")), "{e:?}");
}
