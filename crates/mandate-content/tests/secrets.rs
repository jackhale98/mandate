//! Secrets and the fact-kinds registry (E9): the base pack loads, every
//! hidden fact kind is registered, and a secret kind that leads nowhere,
//! or casts a role its seed does not, is an error.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{Issue, Severity, Source, bundle::read_dir_sources, load};
use std::path::Path;

const SECRETS: &str = "base/secrets.jsonc";
const FACTS: &str = "base/fact_kinds.jsonc";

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

#[test]
fn the_base_secrets_load_and_every_hidden_kind_is_registered() {
    let (b, _) = load(&base_sources()).unwrap();
    let kinds: Vec<&str> = b.secrets.kinds.iter().map(|k| k.id.as_str()).collect();
    assert_eq!(
        kinds,
        ["secret.envelope", "secret.debts", "secret.planned_closure"]
    );
    for k in mandate_content::media::hidden_kinds(&b) {
        assert!(b.fact_kind(&k).is_some(), "{k} is registered");
    }
    assert_eq!(b.fact_key("planned_closure"), "fact-planned-closure");
    assert_eq!(
        b.secrets.adopting("bribe").map(|k| k.id.as_str()),
        Some("secret.envelope")
    );
}

#[test]
fn every_find_leads_somewhere() {
    let e = errors(&with_change(
        SECRETS,
        r#""leads": [ { "type": "person", "role": "creditor" }, { "type": "place", "kind": "town_hall" } ],"#,
        r#""leads": [],"#,
    ));
    assert!(e.contains("give it at least one lead"), "{e}");
}

#[test]
fn a_lead_names_a_cast_role_and_a_place_where_one_can_dig() {
    let e = errors(&with_change(
        SECRETS,
        r#"{ "type": "person", "role": "creditor" }"#,
        r#"{ "type": "person", "role": "steward" }"#,
    ));
    assert!(e.contains("casts no `steward`"), "{e}");
    let e = errors(&with_change(
        SECRETS,
        r#"{ "type": "place", "kind": "news_office" }"#,
        r#"{ "type": "place", "kind": "park" }"#,
    ));
    assert!(e.contains("offers no `investigate`"), "{e}");
}

#[test]
fn a_hidden_kind_must_be_registered() {
    let e = errors(&with_change(
        FACTS,
        r#"{ "id": "debts", "name_key": "fact-debts" },"#,
        "",
    ));
    assert!(e.contains("`debts` is not a registered fact kind"), "{e}");
}
