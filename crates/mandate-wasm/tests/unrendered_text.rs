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

/// Each message's pattern: its variables and its selects.
type Placeholders = BTreeMap<String, Vec<Part>>;

/// A piece of a message that can leave a raw `{ $x }`.
#[derive(Debug)]
enum Part {
    Var(String),
    /// `{ $on -> [a] … *[b] … }`: the variants by name, and the default.
    Select {
        on: String,
        variants: Vec<(String, Vec<Part>)>,
        default: usize,
    },
}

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

/// What `key` with `args` leaves unrendered: the variables of the variants
/// those arguments choose (Fluent's choice: the variant named by the
/// value, a number's plural category, else the default) with no argument;
/// an `x_key` argument fills `$x` with its own line.
fn unrendered(ph: &Placeholders, key: &str, args: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![key.to_string()];
    let mut seen = BTreeSet::new();
    while let Some(k) = todo.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        let Some(parts) = ph.get(&k) else {
            continue;
        };
        let mut vars = BTreeSet::new();
        shown(parts, args, &mut vars);
        for v in vars {
            if let Some(sub) = args.get(&format!("{v}_key")) {
                todo.push(sub.clone());
            } else if !args.contains_key(&v) {
                out.push(format!("`{k}` has no `${v}`"));
            }
        }
    }
    out
}

/// The variables a pattern shows with these arguments.
fn shown(parts: &[Part], args: &BTreeMap<String, String>, vars: &mut BTreeSet<String>) {
    for p in parts {
        match p {
            Part::Var(v) => {
                vars.insert(v.clone());
            }
            Part::Select {
                on,
                variants,
                default,
            } => {
                let named = |n: &str| variants.iter().position(|(x, _)| x == n);
                let chosen = args
                    .get(on)
                    .and_then(|v| {
                        named(v).or_else(|| {
                            v.parse::<f64>().ok()?;
                            named(if v == "1" { "one" } else { "other" })
                        })
                    })
                    .unwrap_or(*default);
                if let Some((_, pat)) = variants.get(chosen) {
                    shown(pat, args, vars);
                }
            }
        }
    }
}

/// Whether a message takes any argument at all.
fn has_vars(parts: &[Part]) -> bool {
    parts.iter().any(|p| match p {
        Part::Var(_) => true,
        Part::Select { variants, .. } => variants.iter().any(|(_, v)| has_vars(v)),
    })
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

/// Every message's pattern, parsed as far as a raw `{ $x }` goes: its
/// variables, and its selects with their variants (only the variant the
/// arguments choose renders, so a line's arguments are checked against
/// it: "I said I would: { $promise }" is the `[kept]` record's).
fn always_rendered(ftl: &str) -> Placeholders {
    let mut out = Placeholders::new();
    let mut cur: Option<(String, String)> = None;
    let mut flush = |cur: &mut Option<(String, String)>| {
        if let Some((k, body)) = cur.take() {
            let mut p = Parser {
                s: body.as_bytes(),
                i: 0,
            };
            out.insert(k, p.pattern(false));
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

/// A small reader of Fluent patterns: text, `{ $x }`, `{ "literal" }`,
/// `{ FUNC($x) }`, `{ other-message }` and selects.
struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn at(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn blank(&mut self) {
        while matches!(self.at(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn ident(&mut self) -> String {
        let from = self.i;
        while matches!(self.at(), Some(c) if c.is_ascii_alphanumeric() || c == b'_' || c == b'-') {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[from..self.i]).into_owned()
    }

    /// Text and placeables, to the end; in a variant, to the line that
    /// starts the next variant or closes the select.
    fn pattern(&mut self, variant: bool) -> Vec<Part> {
        let mut out = Vec::new();
        while let Some(c) = self.at() {
            if c == b'{' {
                self.i += 1;
                self.placeable(&mut out);
                continue;
            }
            if variant && c == b'\n' {
                let mut j = self.i + 1;
                while matches!(self.s.get(j), Some(b' ' | b'\t')) {
                    j += 1;
                }
                if matches!(self.s.get(j), Some(b'[' | b'*' | b'}')) {
                    self.i = j;
                    return out;
                }
            }
            self.i += 1;
        }
        out
    }

    /// After a `{`: its expression, and a select's variants.
    fn placeable(&mut self, out: &mut Vec<Part>) {
        self.blank();
        let mut var = None;
        match self.at() {
            Some(b'$') => {
                self.i += 1;
                var = Some(self.ident());
            }
            Some(b'"') => {
                self.i += 1;
                while !matches!(self.at(), Some(b'"') | None) {
                    self.i += 1;
                }
                self.i += 1;
            }
            Some(b'{') => {
                self.i += 1;
                self.placeable(out);
            }
            _ => {
                self.ident();
                if self.at() == Some(b'(') {
                    // A function's arguments: its variables render.
                    while !matches!(self.at(), Some(b')') | None) {
                        if self.at() == Some(b'$') {
                            self.i += 1;
                            var = Some(self.ident());
                        } else {
                            self.i += 1;
                        }
                    }
                    self.i += 1;
                }
            }
        }
        self.blank();
        if self.s[self.i.min(self.s.len())..].starts_with(b"->") {
            self.i += 2;
            let mut variants = Vec::new();
            let mut default = 0;
            loop {
                self.blank();
                match self.at() {
                    Some(b'}') => {
                        self.i += 1;
                        break;
                    }
                    None => break,
                    Some(b'*') => {
                        default = variants.len();
                        self.i += 1;
                    }
                    _ => {}
                }
                if self.at() != Some(b'[') {
                    self.i += 1;
                    continue;
                }
                self.i += 1;
                self.blank();
                let name = self.ident();
                while !matches!(self.at(), Some(b']') | None) {
                    self.i += 1;
                }
                self.i += 1;
                let pat = self.pattern(true);
                variants.push((name, pat));
            }
            out.push(Part::Select {
                on: var.unwrap_or_default(),
                variants,
                default,
            });
        } else {
            if let Some(v) = var {
                out.push(Part::Var(v));
            }
            while !matches!(self.at(), Some(b'}') | None) {
                self.i += 1;
            }
            self.i += 1;
        }
    }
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
                // A scene's rounds played are shown in the words of the
                // line as it was said (`SceneSheet.tsx`, `roundWords`: the
                // option's arguments, kept by the screen; without them
                // only the room's reaction), and their prompts not at all.
                let as_said = path.ends_with(".played[]")
                    && matches!(k.as_str(), "prompt_key" | "said_key" | "reply_key");
                if let Value::String(s) = x
                    && !as_said
                    && (k == "key" || k.ends_with("_key"))
                    && ph.get(s).is_some_and(|parts| has_vars(parts))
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
    // The brokers, whose lobbying names a bill ("Ask them to bring the
    // members around on A park for { $hood }", playtest 2), and everyone
    // an arc has cast.
    people.extend(
        st.politics
            .characters
            .towns
            .iter()
            .filter_map(|t| t.broker.map(|b| b.0)),
    );
    people.extend(
        st.arcs
            .runs
            .iter()
            .flat_map(|r| &r.cast)
            .filter_map(|c| match c.actor {
                mandate_sim::arcs::ArcActor::Person { id } => Some(id.0),
                _ => None,
            }),
    );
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
                .filter(|p| ph.get(&p.name_key).is_some_and(|v| has_vars(v)))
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
    // A select renders the variant its argument names (or its plural
    // category), else its default.
    let n = |n: &str| BTreeMap::from([("n".to_string(), n.to_string())]);
    assert!(unrendered(&ph, "ui-ask-respond-by", &n("0")).is_empty());
    assert_eq!(
        unrendered(&ph, "ui-ask-respond-by", &n("1")),
        vec!["`ui-ask-respond-by` has no `$date`".to_string()]
    );
    assert_eq!(
        unrendered(&ph, "ui-ask-respond-by", &n("3")),
        vec!["`ui-ask-respond-by` has no `$date`".to_string()]
    );
    let kept = BTreeMap::from([("record".to_string(), "kept".to_string())]);
    assert_eq!(
        unrendered(&ph, "exchange-debate-say-record-1", &kept),
        vec!["`exchange-debate-say-record-1` has no `$promise`".to_string()]
    );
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

/// A small world begun on the challenger's start: campaigning from turn 1,
/// with a rival, asks and promises, and scenes to play.
fn challenger(seed: u64) -> Session {
    let mut s = Session::new().unwrap();
    send(
        &mut s,
        RequestBody::NewGame(NewGameParams {
            seed,
            size: WorldSizeDto::Small,
            scenario: None,
            storyteller: None,
            local_knowledge: false,
            recent_openings: Vec::new(),
        }),
    )
    .unwrap();
    send(&mut s, RequestBody::Query(QueryDto::Draft)).unwrap();
    send(&mut s, RequestBody::ChooseChallenger).unwrap();
    s
}

/// Accept every ask on offer and make the promises the menu allows: what
/// the scenes later hold up ("A meeting in { $asker_hood }").
fn take_on_everything(s: &mut Session) {
    if let Some(ResponseBody::Asks(Some(a))) = send(s, RequestBody::Query(QueryDto::Asks)) {
        for ask in a.open.iter().filter(|x| x.status == "offered") {
            send(
                s,
                RequestBody::Command(CommandDto::RespondAsk {
                    ask: ask.id,
                    accept: true,
                }),
            );
        }
    }
    if let Some(ResponseBody::PromiseMenu(m)) = send(s, RequestBody::Query(QueryDto::PromiseMenu)) {
        for o in m.options.iter().take(m.max.saturating_sub(m.made) as usize) {
            send(
                s,
                RequestBody::Command(CommandDto::Promise {
                    template: o.template.clone(),
                    answer: o.answer.clone(),
                }),
            );
        }
    }
}

/// Play a scene to its end, walking its view each round; the line said is
/// a promise or record kept where there is one (they name an ask), else
/// each kind in turn. Whether a line named a promise.
fn play(
    s: &mut Session,
    arc: u32,
    beat: &str,
    ph: &Placeholders,
    out: &mut BTreeSet<String>,
) -> bool {
    let mut named = false;
    for step in 0..10 {
        let q = QueryDto::ArcExchange {
            arc,
            beat: beat.to_string(),
        };
        let Some(ResponseBody::ArcExchange(v)) = send(s, RequestBody::Query(q.clone())) else {
            return named;
        };
        check(s, q, ph, out);
        named |= serde_json::to_string(&v)
            .unwrap()
            .contains("\"promise_key\":\"ask-");
        if v.phase == "open" && step == 0 {
            let Some(to) = v.route.as_ref().and_then(|r| r.to.clone()) else {
                return named;
            };
            send(
                s,
                RequestBody::Command(CommandDto::Go {
                    location: to.location,
                    then: Some(Box::new(CommandDto::ArcExchange {
                        arc,
                        beat: beat.to_string(),
                        act: SceneActDto::Begin,
                    })),
                }),
            );
            continue;
        }
        if v.phase != "under_way" || v.options.is_empty() {
            return named;
        }
        let o = v
            .options
            .iter()
            .find(|o| o.args.contains_key("promise_key") || o.kind == "promise")
            .unwrap_or(&v.options[step % v.options.len()]);
        send(
            s,
            RequestBody::Command(CommandDto::ArcExchange {
                arc,
                beat: beat.to_string(),
                act: SceneActDto::Say {
                    option: o.id.clone(),
                },
            }),
        );
    }
    named
}

/// The game as it stands, in a new session, with every ask the player took
/// on made public and settled, kept or broken in turn: what a scene holds
/// up ("You kept your word: A meeting in { $asker_hood }"), which the
/// weeks of a short test seldom bring.
fn settled(s: &Session) -> Session {
    let e = s.engine().unwrap();
    let mut st = e.state().clone();
    let today = st.calendar.date;
    for (i, a) in st
        .asks
        .asks
        .iter_mut()
        .filter(|a| matches!(a.status, mandate_sim::asks::AskStatus::Accepted { .. }))
        .enumerate()
    {
        a.public = true;
        a.status = if i % 2 == 0 {
            mandate_sim::asks::AskStatus::Kept { on: today }
        } else {
            mandate_sim::asks::AskStatus::Broken { on: today }
        };
    }
    let req = mandate_save::SaveRequest {
        run_id: "ab".repeat(16),
        revision: 1,
        parent_revision: None,
        device_id: "d".into(),
        saved_at: "2026-12-15T00:00:00Z".into(),
        protocol_version: PROTOCOL_VERSION,
        run_mode: mandate_save::RunMode::Ironman,
    };
    let (bytes, _) = mandate_save::encode(&st, &req).unwrap();
    let mut t = Session::new().unwrap();
    t.import_save(&bytes).unwrap();
    t
}

/// A scene verb where the player can make it (EXCHANGE_SCENES §17): the
/// run and beat of the scene it opens.
fn open_verb(s: &mut Session, turn: u32) -> Option<(u32, String)> {
    let e = s.engine().unwrap();
    let st = e.state();
    let me = st.player.as_ref()?.politician;
    let hood = st
        .politics
        .elections
        .races
        .iter()
        .find(|r| r.candidates.iter().any(|c| c.politician == me))
        .and_then(|r| r.hoods.get(turn as usize % r.hoods.len().max(1)).copied())?;
    let (key, verb) = match turn % 3 {
        0 => ("speech", SceneVerbDto::Speech { neighborhood: hood }),
        1 => (
            "town_hall",
            SceneVerbDto::TownHall {
                neighborhood: hood,
                policy: None,
            },
        ),
        _ => (
            "interview",
            SceneVerbDto::Interview {
                with: None,
                policy: None,
            },
        ),
    };
    // The press is met anywhere it is; a meeting and a speech in the hood.
    let hood = (!matches!(verb, SceneVerbDto::Interview { .. })).then_some(hood);
    let at = mandate_sim::places::best_for(st, e.content(), key, false, hood)?;
    let Some(ResponseBody::CommandApplied(a)) = send(
        s,
        RequestBody::Command(CommandDto::Go {
            location: LocationDto::of(at),
            then: Some(Box::new(CommandDto::Scene { verb })),
        }),
    ) else {
        return None;
    };
    let r = a.result?;
    let beat = r.args.iter().find(|(k, _)| *k == "beat")?.1.clone();
    Some((r.created?, beat))
}

/// Playtest 2 (2026-12-15): "A meeting in { $asker_hood }" in a town hall's
/// lines, and "A park for { $hood }" on a broker's ask. The first guard
/// never played a scene, held a promise or talked to anyone outside the
/// council: here a challenger takes on every ask and promise, makes a
/// speech, a town hall or an interview each turn, plays every scene that
/// needs them, and asks everyone an arc has cast what there is to say.
#[test]
fn no_scene_or_arc_talk_shows_a_raw_variable() {
    let mut out = BTreeSet::new();
    let (mut scenes, mut promises, mut talks) = (0, 0, 0);
    for seed in [3u64, 4] {
        let mut s = challenger(seed);
        let ph = always_rendered(&s.content().locale_text("en"));
        for turn in 0..12u32 {
            take_on_everything(&mut s);
            check(&mut s, QueryDto::Pocket, &ph, &mut out);
            check(&mut s, QueryDto::Asks, &ph, &mut out);
            check(&mut s, QueryDto::PromiseMenu, &ph, &mut out);
            if let Some((arc, beat)) = open_verb(&mut s, turn) {
                scenes += 1;
                promises += usize::from(play(&mut s, arc, &beat, &ph, &mut out));
            }
            // The same verb where every ask taken on is settled in public.
            let mut t = settled(&s);
            if let Some((arc, beat)) = open_verb(&mut t, turn + 1) {
                scenes += 1;
                promises += usize::from(play(&mut t, arc, &beat, &ph, &mut out));
            }
            let needs = mandate_protocol::pocket::needs_you(s.engine().unwrap());
            for n in needs {
                if let NeedTargetDto::Scene { arc, beat, .. } = n.target {
                    scenes += 1;
                    promises += usize::from(play(&mut s, arc, &beat, &ph, &mut out));
                }
            }
            let e = s.engine().unwrap();
            let runs: Vec<u32> = e.state().arcs.runs.iter().map(|r| r.id.0).collect();
            let cast: BTreeSet<u32> = e
                .state()
                .arcs
                .runs
                .iter()
                .flat_map(|r| &r.cast)
                .filter_map(|c| match c.actor {
                    mandate_sim::arcs::ArcActor::Person { id } => Some(id.0),
                    _ => None,
                })
                .collect();
            for id in runs {
                check(&mut s, QueryDto::Arc { id }, &ph, &mut out);
            }
            for person in cast {
                talks += 1;
                check(
                    &mut s,
                    QueryDto::Talk {
                        to: TalkTargetDto::Person { person },
                        late_night: false,
                    },
                    &ph,
                    &mut out,
                );
            }
            if send(&mut s, RequestBody::Command(CommandDto::EndTurn)).is_none() {
                break;
            }
        }
    }
    assert!(scenes > 0, "a scene was played");
    assert!(talks > 0, "someone an arc cast was talked to");
    assert!(promises > 0, "a scene's line named an ask taken on");
    eprintln!("scenes {scenes}, lines naming a promise {promises}, talks {talks}");
    assert!(
        out.is_empty(),
        "{} keys render a raw variable:\n{}",
        out.len(),
        out.iter().cloned().collect::<Vec<_>>().join("\n")
    );
}
