//! The E3 dilemma pool (DEC-100 §3): every new template comes up in some
//! bot-played career (its triggers hold on live state and its roles can be
//! cast), and the decision the player would see then gives every Fluent
//! argument its text names: the cast, the details its triggers read
//! (a plant, a proposal's places, a disaster, a law, the treasury…) and the
//! tiers above the town in the constitution's words.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::testkit::base_sources;
use super::*;

/// The templates E3 added.
const POOL: [&str; 25] = [
    "dilemma.works_lorries",
    "dilemma.pay_claim",
    "dilemma.club_floodlights",
    "dilemma.market_stalls",
    "dilemma.last_bus",
    "dilemma.port_berths",
    "dilemma.clinic_evenings",
    "dilemma.mine_inspectors",
    "dilemma.empty_plot",
    "dilemma.chimney",
    "dilemma.disaster_inquiry",
    "dilemma.law_a_year_on",
    "dilemma.rival_credit",
    "dilemma.region_letter",
    "dilemma.region_health_money",
    "dilemma.region_air_limits",
    "dilemma.prices_queue",
    "dilemma.party_conference",
    "dilemma.young_leaving",
    "dilemma.trade_fair",
    "dilemma.broker_breakfast",
    "dilemma.paper_endorsement",
    "dilemma.worn_pavements",
    "dilemma.cross_party",
    "dilemma.shared_flats",
];

/// Templates no career in the sample reaches, with why (none today).
const UNREACHED: [(&str, &str); 0] = [];

const SEEDS: u64 = 32;
/// Worlds added to `1..=SEEDS` where a port-expansion proposal opens at the
/// player's home early (it is an uncommon draw, in about half the decks, and
/// opens in about one world in sixteen). Picked 2026-12-09, after the I3,
/// vote-impact and sifting merges left none in `1..=32`: in 46 and 64 the
/// proposal is open by turn 4.
const EXTRA: [u64; 2] = [46, 64];
const YEARS: u32 = 4;
/// How often (turns) the pool is checked.
const EVERY: u32 = 2;

/// Each message's `$arguments`, from the English Fluent files.
fn fluent_vars() -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut key: Option<String> = None;
    for s in base_sources()
        .iter()
        .filter(|s| s.path.contains("locale/en/") && s.path.ends_with(".ftl"))
    {
        for line in s.text.lines() {
            if line.starts_with(|c: char| c.is_ascii_lowercase()) {
                key = line.split_once(" =").map(|(k, _)| k.trim().to_string());
            } else if !line.starts_with(' ') {
                key = None;
            }
            let Some(k) = &key else { continue };
            let vars = out.entry(k.clone()).or_default();
            let mut rest = line;
            while let Some(i) = rest.find('$') {
                rest = &rest[i + 1..];
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    vars.insert(name);
                }
            }
        }
    }
    out
}

/// What one career gave: for each pool template, the first decision it could
/// open (as the player would see it), and for the rest what stopped them
/// (the explanation's first failure, counted).
#[derive(Default)]
struct Career {
    found: BTreeMap<&'static str, mandate_protocol::narrative::DecisionView>,
    blocked: BTreeMap<&'static str, BTreeMap<String, u32>>,
}

fn career(content: &Arc<ContentBundle>, seed: u64) -> Career {
    let mut e = generate(&WorldConfig::new(seed, WorldSize::Small), content.clone()).unwrap();
    let end = e.state().calendar.date.add_days(YEARS * 365);
    let start_turn = e.state().calendar.turn;
    let mut out = Career::default();
    let mut turn = 0u32;
    while e.state().calendar.date < end && out.found.len() < POOL.len() {
        bots::play_turn_from(&mut e, content, "mixed", start_turn);
        if e.apply(Command::EndTurn).is_err() {
            break;
        }
        turn += 1;
        if !turn.is_multiple_of(EVERY) {
            continue;
        }
        for id in POOL {
            if out.found.contains_key(id) {
                continue;
            }
            let Some(x) = explain::explain(
                e.state(),
                content,
                explain::ItemKind::Dilemma,
                id,
                Default::default(),
            ) else {
                continue;
            };
            let why = x.tree.first_failure().map(|n| match n.kind.as_str() {
                "condition" | "role" => format!("{} ({})", n.label, n.detail),
                _ => n.label.clone(),
            });
            match x.could_fire.then(|| preview(&e, id, x.cast)).flatten() {
                Some(d) => {
                    out.found.insert(id, d);
                }
                None => {
                    let why = why.unwrap_or_else(|| "no view".into());
                    *out.blocked.entry(id).or_default().entry(why).or_default() += 1;
                }
            }
        }
    }
    out
}

/// The decision the director would open now with this cast, as the player
/// would see it (never stored): what its triggers read is kept as the
/// director keeps it.
fn preview(
    e: &Engine,
    id: &str,
    cast: Vec<mandate_sim::narrative::CastEntry>,
) -> Option<mandate_protocol::narrative::DecisionView> {
    use mandate_sim::narrative::{Decision, DecisionId, DecisionStatus, Weight};
    let (st, content) = (e.state(), e.content());
    let def = content.dilemma(id)?;
    let r = mandate_sim::scheduler::Reads::of_state(st, content);
    let v = mandate_sim::narrative::cast::View::new(&r, &st.politics);
    let facts = mandate_sim::narrative::cast::trigger_facts(&v, &def.triggers, &cast);
    let date = st.calendar.date;
    let d = Decision {
        arc: None,
        id: DecisionId(u32::MAX),
        template: def.id.clone(),
        weight: Weight::Significant,
        cast,
        reasons: Vec::new(),
        opened: date,
        deadline: date.add_days(30),
        chapter: 0,
        relevance: 0.0,
        goal: None,
        place: None,
        status: DecisionStatus::Pending,
        resolution: None,
        about: None,
        facts,
    };
    mandate_protocol::narrative::decision_view(e, &d)
}

#[test]
fn every_pool_dilemma_comes_up_and_names_what_it_reads() {
    let content = Arc::new(mandate_content::load(&base_sources()).unwrap().0);
    let seeds: Vec<u64> = (1..=SEEDS).chain(EXTRA).collect();
    let mut found: BTreeMap<&'static str, (u64, mandate_protocol::narrative::DecisionView)> =
        BTreeMap::new();
    let mut blocked: BTreeMap<&'static str, BTreeMap<String, u32>> = BTreeMap::new();
    for chunk in seeds.chunks(4) {
        std::thread::scope(|s| {
            let hs: Vec<_> = chunk
                .iter()
                .map(|seed| {
                    let c = content.clone();
                    let seed = *seed;
                    s.spawn(move || (seed, career(&c, seed)))
                })
                .collect();
            for h in hs {
                let (seed, got) = h.join().unwrap();
                for (id, d) in got.found {
                    found.entry(id).or_insert((seed, d));
                }
                for (id, why) in got.blocked {
                    for (w, n) in why {
                        *blocked.entry(id).or_default().entry(w).or_default() += n;
                    }
                }
            }
        });
    }
    // What stopped each template that never came up, most often first.
    let missing: Vec<String> = POOL
        .iter()
        .copied()
        .filter(|id| !found.contains_key(id) && !UNREACHED.iter().any(|u| u.0 == *id))
        .map(|id| {
            let mut why: Vec<(&String, &u32)> = blocked
                .get(id)
                .map(|b| b.iter().collect())
                .unwrap_or_default();
            why.sort_by(|a, b| b.1.cmp(a.1));
            let top: Vec<String> = why
                .iter()
                .take(3)
                .map(|(w, n)| format!("{w} ×{n}"))
                .collect();
            format!("{id}: {}", top.join("; "))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "never came up in {} careers of {YEARS} years:\n{}",
        seeds.len(),
        missing.join("\n")
    );
    // Every argument the text names is given (a `*_key` argument is
    // translated and read as `$*`).
    let vars = fluent_vars();
    for (id, (seed, d)) in &found {
        let def = content.dilemma(id).unwrap();
        let mut keys = vec![def.title_key.clone(), def.situation_key.clone()];
        keys.extend(def.asker.as_ref().map(|a| a.line_key.clone()));
        for o in &def.options {
            keys.push(o.label_key.clone());
            keys.push(o.aftermath_key.clone());
        }
        for k in keys {
            for v in vars.get(&k).into_iter().flatten() {
                let given = d.args.contains_key(v) || d.args.contains_key(&format!("{v}_key"));
                assert!(
                    given,
                    "{id} (seed {seed}): `{k}` names ${v}, not among {:?}",
                    d.args.keys().collect::<Vec<_>>()
                );
            }
        }
    }
}
