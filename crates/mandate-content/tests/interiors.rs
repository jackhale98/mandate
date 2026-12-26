//! Interior recipes (DEC-088, DEC-098 §4): the base recipes load and pass the
//! tile rules ported from the art pack's validator; broken recipes give the
//! expected errors.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use mandate_content::{Issue, Severity, Source, bundle::read_dir_sources, load};
use std::path::Path;

const FILE: &str = "base/interiors.jsonc";

fn base_sources() -> Vec<Source> {
    read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()
}

/// Replace one base file's text.
fn patched(path: &str, f: impl Fn(&str) -> String) -> Vec<Source> {
    let mut s = base_sources();
    let src = s.iter_mut().find(|x| x.path == path).unwrap();
    src.text = f(&src.text);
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

/// Replace text in the interiors file (once; the text must be there).
fn with_change(from: &str, to: &str) -> Vec<Source> {
    patched(FILE, |t| {
        assert!(t.contains(from), "fixture text not found: {from}");
        t.replacen(from, to, 1)
    })
}

#[test]
fn base_recipes_load_and_places_name_them() {
    let (b, warnings) = load(&base_sources()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let ids: Vec<String> = b
        .interiors
        .iter()
        .map(|r| format!("{}@{}", r.id, r.version))
        .collect();
    assert_eq!(
        ids,
        [
            "interior.council_chamber@1",
            "interior.town_hall@2",
            "interior.diner@1",
            "interior.news_office@1",
            "interior.party_office@1",
            "interior.community_centre@1",
            "interior.union_hall@1",
            "interior.works@1",
            "interior.clinic@1",
            "interior.school@1",
            "interior.business_association@1",
            "interior.market@1",
            "interior.hotel@1",
            "interior.university@1",
            "interior.tech_campus@1",
            "interior.assembly@1",
            "interior.executive_residence@1",
            "interior.back_room@1",
        ]
    );
    for key in [
        "council_chamber",
        "town_hall",
        "diner",
        "news_office",
        "party_office",
        "community_centre",
        "union_hall",
        "clinic",
        "school",
        "business_association",
        "market",
        "hotel",
        "university",
        "tech_campus",
        "executive_residence",
        "back_room",
    ] {
        let kind = b.place_kind(key).unwrap();
        assert_eq!(
            kind.interior.as_deref(),
            Some(format!("interior.{key}").as_str())
        );
    }
    // One room for the works (round 10): the factory's, also the mill's, the mine's, the quarry's, the oil field's and the port's.
    for key in ["factory", "mill", "mine", "quarry", "oil_field", "port"] {
        assert_eq!(
            b.place_kind(key).unwrap().interior.as_deref(),
            Some("interior.works"),
            "{key}"
        );
    }
    let works = b
        .interiors
        .iter()
        .find(|r| r.id == "interior.works")
        .unwrap();
    assert_eq!(works.place, "factory");
    assert_eq!(works.also, ["mill", "mine", "quarry", "oil_field", "port"]);
    // One public gallery for the seats of the tiers above (round 11).
    for key in ["regional_assembly", "parliament"] {
        assert_eq!(
            b.place_kind(key).unwrap().interior.as_deref(),
            Some("interior.assembly"),
            "{key}"
        );
    }
    // What is out of doors, and the player's own home, keep the panel; every other place has a room.
    let without: Vec<&str> = b
        .places
        .iter()
        .filter(|k| k.interior.is_none())
        .map(|k| k.key.as_str())
        .collect();
    assert_eq!(
        without,
        [
            "home",
            "streets",
            "park",
            "farm",
            "club",
            "works_yard",
            "allotments",
            "lookout"
        ]
    );
}

#[test]
fn every_room_offers_what_its_place_offers() {
    // Someone who walks in can do all that the place's panel lists, whatever
    // arrangement the seed picked. Two are had another way: the whips' count
    // comes with the vote, and a tip to the press is a conversation.
    const ELSEWHERE: [&str; 2] = ["whip_exact", "tip_press"];
    let (b, _) = load(&base_sources()).unwrap();
    let mut missing = Vec::new();
    for k in &b.places {
        let Some(id) = &k.interior else { continue };
        let r = b.interiors.iter().find(|r| &r.id == id).unwrap();
        let named = |h: &mandate_content::interiors::HotspotDef| -> Vec<String> {
            [&h.actions, &h.services, &h.verbs]
                .into_iter()
                .flatten()
                .cloned()
                .collect()
        };
        let agenda = r.hotspots.iter().any(|h| h.agenda)
            || r.choices.iter().any(|c| {
                c.options
                    .iter()
                    .all(|o| o.hotspots.iter().any(|h| h.agenda))
            });
        for what in k.actions.iter().chain(&k.services).chain(&k.verbs) {
            let at_all = r
                .hotspots
                .iter()
                .any(|h| !h.late && named(h).contains(what));
            let in_a_choice = r.choices.iter().any(|c| {
                c.options.iter().all(|o| {
                    o.hotspots
                        .iter()
                        .any(|h| !h.late && named(h).contains(what))
                })
            });
            let late = k.late_night.contains(what)
                && r.hotspots.iter().any(|h| h.late && named(h).contains(what));
            // An agenda hotspot lists the place's other verbs.
            let on_the_agenda = agenda && k.verbs.contains(what);
            if !(at_all
                || in_a_choice
                || late
                || on_the_agenda
                || ELSEWHERE.contains(&what.as_str()))
            {
                missing.push(format!("{}: {what}", k.key));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn every_hotspot_has_its_name() {
    let (b, _) = load(&base_sources()).unwrap();
    let ui = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/base/locale/en/ui.ftl"),
    )
    .unwrap();
    for r in &b.interiors {
        let chosen = r
            .choices
            .iter()
            .flat_map(|c| &c.options)
            .flat_map(|o| &o.hotspots);
        for h in r.hotspots.iter().chain(chosen) {
            let key = format!("\ninterior-hotspot-{} = ", h.id);
            assert!(
                ui.contains(&key),
                "{}: {} has no name in ui.ftl",
                r.id,
                h.id
            );
        }
    }
}

#[test]
fn a_hotspot_verb_is_the_kind_s_or_an_arc_visit_beat() {
    // The gate's verbs are every works kind's, and the plant arc's gate beat's button.
    assert_eq!(errors(&base_sources()), "");
    let e = errors(&with_change(
        r#""verbs": ["verb.tour_works", "visit-arc-plant-tour"]"#,
        r#""verbs": ["verb.tour_works", "verb.walk_fields", "visit-arc-no-such-beat"]"#,
    ));
    assert!(
        e.contains("hotspot shop_floor: `verb.walk_fields` is neither a verb of factory nor an arc's visit beat"),
        "{e}"
    );
    // An arc's beat that no arc offers (an arc removed or not loaded) is a
    // warning, not an error: content without that arc still loads, and the
    // hotspot offers nothing for it.
    assert!(!e.contains("`visit-arc-no-such-beat`"), "{e}");
    let (_, warnings) = load(&with_change(
        r#""verbs": ["verb.tour_works", "visit-arc-plant-tour"]"#,
        r#""verbs": ["verb.tour_works", "visit-arc-no-such-beat"]"#,
    ))
    .unwrap();
    assert!(
        warnings.iter().any(|w| w
            .to_string()
            .contains("`visit-arc-no-such-beat` is neither a verb of factory")),
        "{warnings:?}"
    );
    // A verb only some of the kinds have is refused for the others: the room serves them all.
    let e = errors(&patched("base/places.jsonc", |t| {
        t.replacen(
            r#""verbs": ["verb.tour_works", "verb.listen_at_gate", "verb.photo_op_gate"],
      "sector": "sector.resources""#,
            r#""verbs": ["verb.tour_works", "verb.photo_op_gate"],
      "sector": "sector.resources""#,
            1,
        )
    }));
    assert!(
        e.contains("hotspot works_gate: `verb.listen_at_gate` is neither a verb of mine"),
        "{e}"
    );
    // Verbs alone are something to offer.
    let ok = errors(&with_change(
        r#"{ "id": "consulting_room", "verbs": ["verb.talk_to_head"],"#,
        r#"{ "id": "consulting_room", "verbs": ["verb.visit_service"],"#,
    ));
    assert!(!ok.contains("offers nothing"), "{ok}");
}

#[test]
fn a_recipe_furnishes_its_place_and_also() {
    // A kind not in `place` or `also` cannot name the recipe; one named twice is refused.
    let e = errors(&with_change(
        r#""place": "factory", "also": ["mill", "mine", "quarry", "oil_field", "port"],"#,
        r#""place": "factory", "also": ["mill", "mine", "quarry", "oil_field", "factory"],"#,
    ));
    assert!(e.contains("place `factory` is named twice"), "{e}");
    assert!(
        e.contains("interior `interior.works` is not a recipe for port"),
        "{e}"
    );
    let e = errors(&with_change(
        r#""also": ["mill", "mine", "quarry", "oil_field", "port"],"#,
        r#""also": ["mill", "mine", "quarry", "oil_field", "port", "smithy"],"#,
    ));
    assert!(e.contains("place `smithy` is not a place kind"), "{e}");
}

#[test]
fn a_spot_out_of_reach_of_the_door_is_refused() {
    // Wall the town hall's waiting bench in: a filing cabinet on each open side of (0, 7)–(1, 7).
    let e = errors(&with_change(
        r#"{ "part": "waiting_bench", "x": 0, "y": 7, "len": 2 },"#,
        r#"{ "part": "waiting_bench", "x": 0, "y": 7, "len": 2 },
        { "part": "filing_cabinet", "x": 0, "y": 8 },
        { "part": "filing_cabinet", "x": 1, "y": 8 },
        { "part": "filing_cabinet", "x": 2, "y": 7 },
        { "part": "filing_cabinet", "x": 0, "y": 6 },
        { "part": "filing_cabinet", "x": 1, "y": 6 },"#,
    ));
    assert!(
        e.contains("spot waiting3 at (0, 7) is not reachable from the door"),
        "{e}"
    );
}

#[test]
fn a_spot_on_furniture_is_refused() {
    let e = errors(&with_change(
        r#"{ "id": "forms1", "role": "public", "x": 8, "y": 7, "facing": "right" },"#,
        r#"{ "id": "forms1", "role": "public", "x": 9, "y": 7, "facing": "right" },"#,
    ));
    assert!(
        e.contains("spot forms1 at (9, 7) is not on walkable floor"),
        "{e}"
    );
}

#[test]
fn a_hotspot_action_the_place_does_not_offer_is_refused() {
    // The town hall does not take bribes; the diner offers `take_bribe` only late.
    let e = errors(&with_change(
        r#"{ "id": "window2", "actions": ["draft"],"#,
        r#"{ "id": "window2", "actions": ["draft", "take_bribe"],"#,
    ));
    assert!(
        e.contains("hotspot window2: `take_bribe` is not an action of town_hall"),
        "{e}"
    );
    let e = errors(&with_change(
        r#"{ "id": "counter", "services": ["overheard"],"#,
        r#"{ "id": "counter", "services": ["overheard", "budget_papers"],"#,
    ));
    assert!(
        e.contains("hotspot counter: `budget_papers` is not a service of diner"),
        "{e}"
    );
}

#[test]
fn a_hotspot_offers_actions_services_or_the_agenda() {
    // The editor's desk without its actions still has the place's agenda.
    let ok = errors(&with_change(
        r#"{ "id": "editor_desk", "actions": ["press", "leak_file"], "agenda": true,"#,
        r#"{ "id": "editor_desk", "agenda": true,"#,
    ));
    assert!(!ok.contains("offers nothing"), "{ok}");
    let e = errors(&with_change(
        r#"{ "id": "editor_desk", "actions": ["press", "leak_file"], "agenda": true,"#,
        r#"{ "id": "editor_desk","#,
    ));
    assert!(e.contains("hotspot editor_desk offers nothing"), "{e}");
}

#[test]
fn unknown_parts_overlaps_and_seatless_sitters_are_refused() {
    let e = errors(&with_change(
        r#"{ "part": "leaflet_stand", "x": 11, "y": 4 },"#,
        r#"{ "part": "leaflet_stand", "x": 11, "y": 4 },
        { "part": "no_such_part", "x": 4, "y": 6 },
        { "part": "plant_tall", "x": 6, "y": 3 },"#,
    ));
    assert!(e.contains(r#"unknown part "no_such_part""#), "{e}");
    assert!(e.contains("plant_tall overlaps counter at (6, 3)"), "{e}");
    let e = errors(&with_change(
        r#"{ "id": "official", "role": "official", "x": 4, "y": 1, "facing": "down" },"#,
        r#"{ "id": "official", "role": "official", "x": 4, "y": 1, "facing": "down", "pose": "sit" },"#,
    ));
    assert!(
        e.contains("spot official sits but (4, 1) has no seat"),
        "{e}"
    );
}

#[test]
fn cast_roles_and_place_links_are_checked() {
    let e = errors(&with_change(
        r#""cast": { "presiding": ["official", "public"],"#,
        r#""cast": { "mayor": ["official"], "presiding": ["bouncer", "public"],"#,
    ));
    assert!(e.contains("cast: `mayor` is not one of"), "{e}");
    assert!(e.contains("cast `presiding`: no `bouncer` spot"), "{e}");
    let e = errors(&patched("base/places.jsonc", |t| {
        t.replacen(
            r#""interior": "interior.diner","#,
            r#""interior": "interior.bistro","#,
            1,
        )
    }));
    assert!(
        e.contains("interior `interior.bistro` is not a recipe for diner"),
        "{e}"
    );
}

/// Numbers as f64 (a file's `2` and a serialised `2.0` are the same weight).
fn norm(v: &serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Number(n) => serde_json::json!(n.as_f64()),
        serde_json::Value::Array(a) => serde_json::Value::Array(a.iter().map(norm).collect()),
        serde_json::Value::Object(o) => {
            serde_json::Value::Object(o.iter().map(|(k, x)| (k.clone(), norm(x))).collect())
        }
        other => other.clone(),
    }
}

#[test]
fn a_recipe_travels_as_the_content_says_it() {
    // The place view carries the recipe as JSON (the client's composer reads it): nothing lost or changed.
    let (b, _) = load(&base_sources()).unwrap();
    let text = base_sources()
        .into_iter()
        .find(|s| s.path == FILE)
        .unwrap()
        .text;
    let file: serde_json::Value =
        serde_json::from_str(&mandate_content::jsonc::to_strict_json(&text)).unwrap();
    let items = file["items"].as_array().unwrap();
    assert_eq!(items.len(), b.interiors.len());
    for (r, raw) in b.interiors.iter().zip(items) {
        let v = serde_json::to_value(r).unwrap();
        let back: mandate_content::interiors::InteriorRecipe =
            serde_json::from_value(v.clone()).unwrap();
        assert_eq!(&back, r);
        // Every field the file writes comes out the same (defaults may be added, never changed).
        for (k, val) in raw.as_object().unwrap() {
            assert_eq!(norm(&v[k]), norm(val), "{} {k}", r.id);
        }
    }
}

/// A talk hotspot (small notes 8) names a spot beside it whose sitter the
/// room offers a word with: the works' desk and tea table load; a spot that
/// is not there, or not beside it, is refused; talk alone is enough to offer.
#[test]
fn a_talk_hotspot_names_a_spot_beside_it() {
    let (b, _) = load(&base_sources()).unwrap();
    let works = b
        .interiors
        .iter()
        .find(|r| r.id == "interior.works")
        .unwrap();
    let talk: Vec<(&str, Option<&str>)> = works
        .hotspots
        .iter()
        .filter(|h| h.talk.is_some())
        .map(|h| (h.id.as_str(), h.talk.as_deref()))
        .collect();
    assert_eq!(
        talk,
        [
            ("managers_desk", Some("manager")),
            ("stewards_corner", Some("steward"))
        ]
    );
    let e = errors(&with_change(r#""talk": "steward""#, r#""talk": "nobody""#));
    assert!(
        e.contains("hotspot stewards_corner: no spot `nobody` to talk to"),
        "{e}"
    );
    let e = errors(&with_change(r#""talk": "steward""#, r#""talk": "lathe2""#));
    assert!(
        e.contains("hotspot stewards_corner: spot `lathe2` is not beside it"),
        "{e}"
    );
    assert!(!errors(&base_sources()).contains("offers nothing"));
}
