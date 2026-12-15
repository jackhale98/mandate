//! No raw `{$…}` on screen (playtest fixes 1, bug 2): a family proposal's
//! name takes its slots (`family-clean-air` = "Clean air at { $plant }"), so
//! every view that names a family bill or law must carry its arguments.
//!
//! The guard plays a seed whose town has family proposals, drafts and
//! introduces them, and asks every view kind each turn (the people, places,
//! talks, decisions and arcs it lists too). In each view's JSON, every
//! Fluent key (`key`, `*_key`) must render whole with the arguments the web
//! can give it: its own (`args`, or `<name>_args`), the facts beside it in
//! the same object (a jurisdiction's `name`), and the arguments of the
//! objects it sits in (a proposal's options take the proposal's). An
//! argument named `x_key` is a line of its own that fills `$x`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_protocol::*;
use mandate_wasm::session::Session;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Placeholders = BTreeMap<String, BTreeSet<String>>;

fn req(id: u32, body: RequestBody) -> String {
    serde_json::to_string(&Request {
        protocol_version: PROTOCOL_VERSION,
        request_id: id,
        body,
    })
    .unwrap()
}

fn send(s: &mut Session, body: RequestBody) -> Option<ResponseBody> {
    let r: Response = serde_json::from_str(&s.handle_json(&req(1, body))).unwrap();
    match r.result {
        ResponseResult::Ok { body } => Some(body),
        ResponseResult::Err { .. } => None,
    }
}

/// What `key` with `args` leaves unrendered: its variables with no
/// argument (an `x_key` argument fills `$x` with its own line).
fn unrendered(ph: &Placeholders, key: &str, args: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![key.to_string()];
    let mut seen = BTreeSet::new();
    while let Some(k) = todo.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        let Some(vars) = ph.get(&k) else {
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

fn args_of(v: Option<&Value>) -> BTreeMap<String, String> {
    v.and_then(|a| a.as_object())
        .map(|m| {
            m.iter()
                .filter_map(|(k, x)| match x {
                    Value::String(s) => Some((k.clone(), s.clone())),
                    Value::Number(n) => Some((k.clone(), n.to_string())),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Keys the web renders with arguments of its own (a count, a date it
/// formats), never with the engine's.
fn web_supplied(key: &str) -> bool {
    key.starts_with("ui-") || key.starts_with("month-") || key.starts_with("weekday-")
}

/// Arguments the web builds from a view's fields under another name: an
/// outlet's place (`Newspaper.tsx`, `outletName`), a plant's name
/// (`PlacePanel.tsx`, `plantArgs`: `plant_key` from the plant's `name_key`),
/// a map layer's share and midpoint (`map/layers.ts`), and a bill's cost,
/// budget room and claims (`BillCard.tsx`: `costText`, `roomText`,
/// `ImpactClaims`, from `yearly`, `budget_pct`, `needs`, `who`, `line`).
const WEB_ARGS: &[(&str, &[&str])] = &[
    ("outlet-", &["outlet_place"]),
    ("plant-why-", &["plant"]),
    ("map-layer-", &["pct", "mid"]),
    ("impact-cost", &["amount", "share"]),
    ("impact-paid-", &["funded", "borrowed"]),
    (
        "impact-room",
        &["funded", "part", "amount", "paid_by", "later", "gap"],
    ),
    ("impact-claim", &["who", "line"]),
    // A memory's or favour's subject (`CharacterSheet.tsx`, `subjectText`:
    // `$post` from the post's `label_key`). Seen since the law-impact
    // tuning (2026-12-15): this seed's world now holds a memory about a
    // post that is not a ward.
    ("subject-office", &["post"]),
];

/// Number fields that are ids, never a line's argument.
const IDS: &[&str] = &[
    "id",
    "bill",
    "policy",
    "proposal",
    "arc",
    "event",
    "created",
    "character",
    "person",
    "place",
];

/// The variables each message always renders: those outside any select
/// expression. A select's selector falls back to its default variant, and
/// a variant renders only when chosen, so neither can leave a raw `{$x}`
/// that the arguments a line always has would not (a family bill's name,
/// "Clean air at { $plant }", is outside any select).
fn always_rendered(ftl: &str) -> Placeholders {
    let mut out = Placeholders::new();
    let mut cur: Option<(String, String)> = None;
    let mut flush = |cur: &mut Option<(String, String)>| {
        if let Some((k, body)) = cur.take() {
            out.insert(k, top_level_vars(&body));
        }
    };
    for line in ftl.lines() {
        let starts = line.starts_with(|c: char| c.is_ascii_lowercase());
        match line.split_once(" =") {
            Some((k, rest)) if starts && !k.contains(' ') => {
                flush(&mut cur);
                cur = Some((k.to_string(), rest.to_string()));
            }
            _ if line.starts_with([' ', '\t']) => {
                if let Some((_, body)) = cur.as_mut() {
                    body.push('\n');
                    body.push_str(line);
                }
            }
            _ => flush(&mut cur),
        }
    }
    flush(&mut cur);
    out
}

/// The `{ $x }` placeables of a message body that sit in no select.
fn top_level_vars(body: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    // For each open placeable: whether it is a select.
    let mut open: Vec<bool> = Vec::new();
    for (i, c) in body.char_indices() {
        match c {
            '{' => {
                let rest = &body[i + 1..];
                let end = rest.find(['{', '}']).unwrap_or(rest.len());
                let expr = &rest[..end];
                let select = expr.contains("->");
                if !select
                    && !open.iter().any(|s| *s)
                    && let Some(v) = expr.trim().strip_prefix('$')
                {
                    out.insert(v.trim().to_string());
                }
                open.push(select);
            }
            '}' => {
                open.pop();
            }
            _ => {}
        }
    }
    out
}

/// Every key in `v` that renders with a raw variable, with where it is;
/// `outer`: the arguments of the objects it sits in.
fn walk(
    v: &Value,
    path: &str,
    outer: &BTreeMap<String, String>,
    ph: &Placeholders,
    out: &mut BTreeSet<String>,
) {
    match v {
        Value::Object(m) => {
            // What this object gives its keys: the outer arguments, its
            // facts, then its own arguments.
            let mut here = outer.clone();
            for (k, x) in m {
                // A fact is a word (a name) or a figure the web formats;
                // a number that is an id is not an argument.
                match x {
                    Value::String(s) => {
                        here.insert(k.clone(), s.clone());
                    }
                    Value::Number(n) if !IDS.contains(&k.as_str()) => {
                        here.insert(k.clone(), n.to_string());
                    }
                    _ => {}
                }
            }
            here.extend(args_of(m.get("args")));
            // What the objects inside it inherit: the arguments, not the
            // facts; a family preview's options take its proposal's
            // (`ProposalSheet.tsx`: `fam.proposal.args`).
            let mut inner = outer.clone();
            inner.extend(args_of(m.get("args")));
            inner.extend(args_of(m.get("proposal").and_then(|p| p.get("args"))));
            for (k, x) in m {
                let at = format!("{path}.{k}");
                // Arguments are checked with the key they belong to.
                if k == "args" || k.ends_with("_args") {
                    continue;
                }
                if let Value::String(s) = x
                    && (k == "key" || k.ends_with("_key"))
                    && ph.get(s).is_some_and(|vars| !vars.is_empty())
                    && !web_supplied(s)
                {
                    let mut args = here.clone();
                    // The key itself is not an argument of its line.
                    args.remove(k);
                    args.extend(args_of(
                        m.get(&format!("{}_args", k.trim_end_matches("_key"))),
                    ));
                    // A talk choice's line takes its name's arguments.
                    if k == "say_key" {
                        args.extend(args_of(m.get("name_args")));
                    }
                    for (prefix, given) in WEB_ARGS {
                        if s.starts_with(prefix) {
                            for arg in *given {
                                args.insert(arg.to_string(), String::new());
                            }
                        }
                    }
                    for miss in unrendered(ph, s, &args) {
                        out.insert(format!("{at}: {miss}"));
                    }
                }
                walk(x, &at, &inner, ph, out);
            }
        }
        Value::Array(xs) => {
            for x in xs {
                walk(x, &format!("{path}[]"), outer, ph, out);
            }
        }
        _ => {}
    }
}

fn check(s: &mut Session, q: QueryDto, ph: &Placeholders, out: &mut BTreeSet<String>) {
    let name = format!("{q:?}");
    let name = name.split([' ', '{']).next().unwrap_or("").to_string();
    if let Some(body) = send(s, RequestBody::Query(q)) {
        let v = serde_json::to_value(&body).unwrap();
        walk(&v, &name, &BTreeMap::new(), ph, out);
    }
}

/// Every view kind as the game stands, and those of what it lists.
fn every_view(s: &mut Session, ph: &Placeholders, out: &mut BTreeSet<String>) {
    for q in [
        QueryDto::Overview,
        QueryDto::Office,
        QueryDto::Campaign,
        QueryDto::Map,
        QueryDto::MapLayers,
        QueryDto::Pocket,
        QueryDto::Town,
        QueryDto::TownMapLayers,
        QueryDto::Story,
        QueryDto::Newspaper,
        QueryDto::Notebook,
        QueryDto::TermReview,
        QueryDto::SkipSummary,
        QueryDto::Legacy,
        QueryDto::Asks,
        QueryDto::People,
        QueryDto::PromiseMenu,
        QueryDto::IdleWork,
    ] {
        check(s, q, ph, out);
    }
    let e = s.engine().unwrap();
    let st = e.state();
    let office = office_view(e).unwrap();
    let mut people: BTreeSet<u32> = office
        .bodies
        .iter()
        .flat_map(|b| &b.members)
        .map(|m| m.character)
        .collect();
    people.extend(office.executive.as_ref().map(|m| m.character));
    let places: Vec<LocationDto> = town_places_view(e)
        .map(|t| {
            t.neighborhoods
                .iter()
                .flat_map(|h| &h.spots)
                .map(|x| x.location.location)
                .collect()
        })
        .unwrap_or_default();
    let decisions: Vec<u32> = st.narrative.decisions.iter().map(|d| d.id.0).collect();
    let arcs: Vec<u32> = st.arcs.runs.iter().map(|r| r.id.0).collect();
    let proposals: Vec<u32> = office.proposals.iter().map(|p| p.id).collect();
    let m = st.player.as_ref().unwrap().home().0;
    check(s, QueryDto::Municipality { id: m }, ph, out);
    for id in people {
        check(s, QueryDto::Character { id }, ph, out);
        check(
            s,
            QueryDto::Talk {
                to: TalkTargetDto::Person { person: id },
                late_night: false,
            },
            ph,
            out,
        );
    }
    for location in places {
        check(s, QueryDto::Place { location }, ph, out);
    }
    for id in decisions {
        check(s, QueryDto::Decision { id }, ph, out);
    }
    for id in arcs {
        check(s, QueryDto::Arc { id }, ph, out);
    }
    for id in proposals {
        let family = office_view(s.engine().unwrap())
            .and_then(|o| o.proposals.into_iter().find(|p| p.id == id))
            .map(|p| p.family);
        if let Some(template) = family {
            check(
                s,
                QueryDto::PolicyPreview {
                    template,
                    params: Vec::new(),
                    proposal: Some(id),
                    choices: None,
                },
                ph,
                out,
            );
        }
    }
}

/// The town hall, where proposals are drafted.
fn town_hall(s: &Session) -> Option<LocationDto> {
    town_places_view(s.engine().unwrap())?
        .neighborhoods
        .iter()
        .flat_map(|h| &h.spots)
        .find(|x| x.location.kind_key == "town_hall")
        .map(|x| x.location.location)
}

/// Draft and introduce every proposal the player may draft whose name
/// takes arguments; how many.
fn draft_all(s: &mut Session, ph: &Placeholders) -> usize {
    let Some(hall) = town_hall(s) else {
        return 0;
    };
    send(
        s,
        RequestBody::Command(CommandDto::MoveTo { location: hall }),
    );
    let todo: Vec<u32> = office_view(s.engine().unwrap())
        .map(|o| {
            o.proposals
                .iter()
                .filter(|p| p.can_draft && p.bills.is_empty())
                .filter(|p| ph.get(&p.name_key).is_some_and(|v| !v.is_empty()))
                .map(|p| p.id)
                .collect()
        })
        .unwrap_or_default();
    let mut n = 0;
    for proposal in todo {
        let Some(ResponseBody::CommandApplied(a)) = send(
            s,
            RequestBody::Command(CommandDto::DraftFamily {
                proposal,
                choices: Vec::new(),
                params: Vec::new(),
                sponsor: None,
            }),
        ) else {
            continue;
        };
        if let Some(policy) = a.result.and_then(|r| r.created) {
            send(
                s,
                RequestBody::Command(CommandDto::IntroducePolicy { policy }),
            );
            n += 1;
        }
    }
    n
}

#[test]
fn no_view_shows_a_raw_variable() {
    let seed = mandate_seeds::seed("family_bill_with_slots");
    let mut s = Session::new().unwrap();
    send(
        &mut s,
        RequestBody::NewGame(NewGameParams {
            seed,
            size: WorldSizeDto::Small,
            scenario: None,
            storyteller: None,
            local_knowledge: true,
            recent_openings: Vec::new(),
        }),
    )
    .unwrap();
    let ph = always_rendered(&s.content().locale_text("en"));
    // The guard sees the playtest's raw names: a family bill's name with
    // no slots, and a select's variants left out.
    let none = BTreeMap::new();
    assert_eq!(
        unrendered(&ph, "family-clean-air", &none),
        vec!["`family-clean-air` has no `$plant`".to_string()]
    );
    assert!(unrendered(&ph, "ui-ask-respond-by", &none).is_empty());
    let mut out = BTreeSet::new();
    let mut drafted = 0;
    for turn in 0..10 {
        drafted += draft_all(&mut s, &ph);
        every_view(&mut s, &ph, &mut out);
        assert!(
            send(&mut s, RequestBody::Command(CommandDto::EndTurn)).is_some(),
            "turn {turn}"
        );
    }
    every_view(&mut s, &ph, &mut out);
    assert!(drafted > 0, "a family bill with slots was drafted");
    assert!(
        out.is_empty(),
        "{} keys render a raw variable:\n{}",
        out.len(),
        out.iter().cloned().collect::<Vec<_>>().join("\n")
    );
}
