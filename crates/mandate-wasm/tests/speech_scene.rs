//! A campaign speech on the wire (EXCHANGE_SCENES §17; progress
//! 2026-12-10 interview variety: "The speech is checked by the shared rules
//! only: no test world is campaigning at the start"). The challenger's
//! start (DEC-101 amended) is on the campaign trail from turn 1 in every
//! draft, so a speech is reached in any world: chosen, the player goes to
//! a neighborhood their race covers and makes a speech; every round's
//! answers, and the scene's every other sentence, name a key in the English
//! locale and render whole with the arguments the view gives (the scene's
//! own, then each sentence's: no raw `{ $x }`), to the scene's end.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_protocol::*;
use mandate_wasm::session::Session;
use std::collections::{BTreeMap, BTreeSet};

fn req(id: u32, body: RequestBody) -> String {
    serde_json::to_string(&Request {
        protocol_version: PROTOCOL_VERSION,
        request_id: id,
        body,
    })
    .unwrap()
}

fn send(s: &mut Session, id: u32, body: RequestBody) -> ResponseBody {
    let r: Response = serde_json::from_str(&s.handle_json(&req(id, body))).unwrap();
    match r.result {
        ResponseResult::Ok { body } => body,
        ResponseResult::Err { error } => panic!("request {id} failed: {}", error.message),
    }
}

/// A small world begun on the challenger's start: campaigning from turn 1.
fn challenger(seed: u64) -> Session {
    let mut s = Session::new().unwrap();
    send(
        &mut s,
        1,
        RequestBody::NewGame(NewGameParams {
            seed,
            size: WorldSizeDto::Small,
            scenario: None,
            storyteller: None,
            local_knowledge: false,
            recent_openings: Vec::new(),
        }),
    );
    // The draft is made when it is first asked for.
    let ResponseBody::Draft(_) = send(&mut s, 2, RequestBody::Query(QueryDto::Draft)) else {
        panic!("seed {seed}: no draft");
    };
    match send(&mut s, 3, RequestBody::ChooseChallenger) {
        ResponseBody::GameStarted(_) => s,
        b => panic!("seed {seed}: challenge: {b:?}"),
    }
}

/// The `{ $x }` placeables of a message that sit in no select (a select
/// falls back to its default variant; these always render).
fn top_level_vars(body: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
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

/// Each message of the English locale, with the variables it always renders.
fn messages(ftl: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out = BTreeMap::new();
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

/// What a sentence leaves unrendered, or a key missing from the locale (an
/// `x_key` argument fills `$x` with a line of its own).
fn whole(
    en: &BTreeMap<String, BTreeSet<String>>,
    key: &str,
    args: &BTreeMap<String, String>,
    at: &str,
    out: &mut Vec<String>,
) {
    let mut todo = vec![key.to_string()];
    let mut seen = BTreeSet::new();
    while let Some(k) = todo.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        let Some(vars) = en.get(&k) else {
            out.push(format!("{at}: `{k}` is not in the English locale"));
            continue;
        };
        for v in vars {
            if let Some(sub) = args.get(&format!("{v}_key")) {
                todo.push(sub.clone());
            } else if !args.contains_key(v) {
                out.push(format!("{at}: `{k}` has no `${v}`"));
            }
        }
    }
}

/// Every sentence of a speech's view, with the arguments the screen gives
/// it (the scene's own, then the sentence's).
fn check(en: &BTreeMap<String, BTreeSet<String>>, v: &ArcSceneView, at: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut text = |t: &TextView, extra: Option<&BTreeMap<String, String>>, what: &str| {
        let mut args = v.args.clone();
        if let Some(x) = extra {
            args.extend(x.clone());
        }
        args.extend(t.args.clone());
        whole(en, &t.key, &args, &format!("{at}, {what}"), &mut out);
    };
    text(&v.title, None, "title");
    text(&v.opening, None, "opening");
    if let Some(p) = &v.prompt {
        text(&p.text, None, "prompt");
    }
    for o in &v.options {
        text(&o.label, None, &format!("answer {}", o.id));
        for n in &o.notes {
            text(n, Some(&o.label.args), &format!("answer {} note", o.id));
        }
    }
    if let Some(r) = &v.result {
        text(&r.text, None, "result");
        text(&r.headline, None, "headline");
    }
    out
}

#[test]
fn a_campaign_speech_renders_whole_round_by_round() {
    let mut rounds = 0;
    for seed in [3u64, 4, 7] {
        let mut s = challenger(seed);
        let en = messages(&s.content().locale_text("en"));
        let e = s.engine().unwrap();
        let st = e.state();
        let me = st.player.as_ref().unwrap().politician;
        let race = st
            .politics
            .elections
            .races
            .iter()
            .find(|r| r.candidates.iter().any(|c| c.politician == me))
            .unwrap_or_else(|| panic!("seed {seed}: the challenger is in no race"));
        let hood = *race
            .hoods
            .first()
            .unwrap_or_else(|| panic!("seed {seed}: the race covers no neighborhood"));
        let at = mandate_sim::places::best_for(st, e.content(), "speech", false, Some(hood))
            .unwrap_or_else(|| panic!("seed {seed}: nowhere to make a speech"));
        let ResponseBody::CommandApplied(a) = send(
            &mut s,
            3,
            RequestBody::Command(CommandDto::Go {
                location: LocationDto::of(at),
                then: Some(Box::new(CommandDto::Scene {
                    verb: SceneVerbDto::Speech { neighborhood: hood },
                })),
            }),
        ) else {
            panic!("seed {seed}: the speech was not made");
        };
        let r = a.result.expect("the speech's result");
        assert!(r.outcome_key.ends_with("-open"), "{}", r.outcome_key);
        let arc = r.created.expect("the scene's run");
        let beat = r
            .args
            .iter()
            .find(|(k, _)| *k == "beat")
            .map(|(_, v)| v.clone())
            .expect("the scene's beat");
        for step in 0..8 {
            let ResponseBody::ArcExchange(v) = send(
                &mut s,
                10 + step,
                RequestBody::Query(QueryDto::ArcExchange {
                    arc,
                    beat: beat.clone(),
                }),
            ) else {
                panic!("seed {seed}: no scene view");
            };
            assert_eq!(v.layout, "crowd", "seed {seed}: a speech is to a crowd");
            let missing = check(&en, &v, &format!("seed {seed}, round {}", v.round));
            assert!(missing.is_empty(), "{missing:#?}");
            if v.phase != "under_way" {
                assert!(
                    v.result.is_some() || v.phase == "open",
                    "seed {seed}: {}",
                    v.phase
                );
                break;
            }
            assert!(
                !v.options.is_empty(),
                "seed {seed}: a round with no answers"
            );
            rounds += 1;
            // A line that is not the safe one, where there is one.
            let o = v
                .options
                .iter()
                .find(|o| o.kind != "pass")
                .unwrap_or(&v.options[0])
                .id
                .clone();
            send(
                &mut s,
                30 + step,
                RequestBody::Command(CommandDto::ArcExchange {
                    arc,
                    beat: beat.clone(),
                    act: SceneActDto::Say { option: o },
                }),
            );
        }
    }
    assert!(rounds >= 3, "{rounds} rounds of a speech checked");
}
