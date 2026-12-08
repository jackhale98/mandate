//! A scheme's next move (E4; ENGAGEMENT §4.5): once the player knows the
//! schemer's plans at `known`, the arc view and the story show the stage
//! the schemer's next deed would take the matter to (its line, the deed,
//! whom it is likely aimed at and a from/until window); below `known`, a
//! lead and no move; knowing nothing, nothing at all (DEC-091). The view
//! is a view: asking for it writes nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use mandate_content::ContentBundle;
use mandate_content::knowledge::Level;
use mandate_protocol::*;
use mandate_sim::arcs::{ArcId, ArcRun, scheme};
use mandate_sim::player::knowledge::Source;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::sync::Arc;

fn content() -> Arc<ContentBundle> {
    let (c, _) = mandate_content::load(&mandate_content::embedded::sources()).unwrap();
    Arc::new(c)
}

fn game(seed: u64, c: &Arc<ContentBundle>) -> Engine {
    generate(
        &WorldConfig {
            seed,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap()
}

/// Put the plans a run's schemer keeps at exactly `level` (test setup).
fn plans_at(e: &mut Engine, run: &ArcRun, level: Level) {
    let def = e.content().arc(&run.template).unwrap().clone();
    let s = scheme::plans_subject(&def, run.at).unwrap();
    e.setup(|st| {
        let on = st.calendar.date;
        let k = &mut st.player.as_mut().unwrap().knowledge;
        k.lab_omniscient = false;
        k.entries.remove(&s);
        if level > Level::Unknown {
            k.learn(s, level, on, Source::Lab);
        }
    });
}

/// A live scheme run with a move ahead whose view the ledger alone gates
/// (no beat of it is aimed at the player, none was played, its stage is
/// hidden): play days until there is one.
fn scheme_with_a_move(e: &mut Engine) -> ArcRun {
    for _ in 0..1500 {
        e.apply(Command::EndTurn).unwrap();
        let runs: Vec<ArcRun> = e
            .state()
            .arcs
            .runs
            .iter()
            .filter(|r| e.content().arc(&r.template).unwrap().scheme.is_some())
            .cloned()
            .collect();
        for run in runs {
            let def = e.content().arc(&run.template).unwrap().clone();
            if scheme::next_move(e.state(), e.content(), &run).is_none() {
                continue;
            }
            plans_at(e, &run, Level::Unknown);
            if mandate_protocol::arcs::arc_level(e, &run, &def) == Level::Unknown {
                return run;
            }
        }
    }
    panic!("no scheme with a move ahead in 1500 turns");
}

#[test]
fn the_next_move_shows_from_known_and_below_it_a_lead() {
    let c = content();
    // 2026-12-08: seeds 7 and 41 each hold a scheme with a move ahead
    // within the search's turns.
    for seed in [7u64, 41] {
        let mut e = game(seed, &c);
        let run = scheme_with_a_move(&mut e);
        let def = c.arc(&run.template).unwrap().clone();
        let id = run.id.0;
        let m = scheme::next_move(e.state(), &c, &run).unwrap();
        let to = def.stage(&m.stage).unwrap();
        let storyline = |e: &Engine| story_view(e).storylines.into_iter().find(|s| s.arc == id);

        // Unknown: no such scheme, as far as any view says.
        let hash = e.state_hash();
        assert_eq!(arc_view(&e, id), None, "seed {seed}");
        assert!(storyline(&e).is_none(), "seed {seed}");
        assert_eq!(mandate_protocol::arcs::next_move_view(&e, &run, &def), None);

        // Heard: a lead, and no move.
        plans_at(&mut e, &run, Level::Heard);
        let v = arc_view(&e, id).expect("heard of: a lead");
        assert_eq!(v.level, KnowledgeLevelDto::Heard);
        assert!(v.lead.is_some(), "seed {seed}");
        assert!(v.next.is_none() && v.title.is_none() && v.stage.is_none());
        assert!(storyline(&e).is_none(), "seed {seed}: a lead is no story");

        // Known: the whole view, and the move ahead.
        for level in [Level::Known, Level::Detailed] {
            plans_at(&mut e, &run, level);
            let v = arc_view(&e, id).expect("known");
            assert!(v.lead.is_none() && v.title.is_some(), "seed {seed}");
            let next = v.next.clone().expect("the next move");
            assert_eq!(next.stage, m.stage);
            assert_eq!(
                next.text.key,
                to.move_key.clone().unwrap_or_else(|| to.key.clone())
            );
            assert_eq!(next.deed, m.deed.key());
            let today = e.state().calendar.date;
            assert!(next.from.day_number >= today.0, "never before today");
            if let Some(until) = &next.until {
                assert!(until.day_number >= next.from.day_number, "{seed}: a window");
            }
            if let Some(t) = &next.target {
                assert!(["player", "bill", "person"].contains(&t.kind.as_str()));
                if t.kind == "person" {
                    assert!(t.person.is_some() && !t.name.is_empty());
                }
            }
            let s = storyline(&e).expect("a known scheme is in the story");
            // Its title names the schemer (the run's own arguments).
            let schemer = &def.scheme.as_ref().unwrap().schemer;
            assert!(s.args.get(schemer.as_str()).is_some_and(|n| !n.is_empty()));
            assert_eq!(s.next, Some(next));
        }
        // Asking wrote nothing, and the run is as it was.
        plans_at(&mut e, &run, Level::Unknown);
        assert_eq!(e.state_hash(), hash, "seed {seed}: views write nothing");
        assert_eq!(e.state().arcs.run(ArcId(id)), Some(&run));
    }
}

/// The fixtures the web's story sheet and arc sheet build against: a
/// scheme known (with its next move), heard of (a lead), and the story with
/// it. Written with `MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm
/// --test schemes`; otherwise the files on disk must still read as views.
#[test]
fn scheme_fixtures_are_views_the_engine_made() {
    let c = content();
    let mut e = game(7, &c);
    let run = scheme_with_a_move(&mut e);
    let id = run.id.0;
    plans_at(&mut e, &run, Level::Heard);
    let heard = arc_view(&e, id).unwrap();
    plans_at(&mut e, &run, Level::Known);
    let known = arc_view(&e, id).unwrap();
    assert!(known.next.is_some() && heard.lead.is_some());
    let story = story_view(&e);
    assert!(
        story
            .storylines
            .iter()
            .any(|s| s.arc == id && s.next.is_some())
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/src/components/fixtures/pocket");
    let files = [
        ("arc-scheme.json", serde_json::to_value(&known).unwrap()),
        (
            "arc-scheme-heard.json",
            serde_json::to_value(&heard).unwrap(),
        ),
        ("story-scheme.json", serde_json::to_value(&story).unwrap()),
    ];
    if std::env::var_os("MANDATE_WRITE_FIXTURES").is_some() {
        for (name, v) in &files {
            let mut text = serde_json::to_string_pretty(v).unwrap();
            text.push('\n');
            std::fs::write(dir.join(name), text).unwrap();
        }
    }
    let read = |name: &str| -> String {
        std::fs::read_to_string(dir.join(name)).unwrap_or_else(|_| {
            panic!("{name} is missing: MANDATE_WRITE_FIXTURES=1 cargo test -p mandate-wasm --test schemes")
        })
    };
    let stale = "the fixture no longer reads as the view: write the fixtures again";
    let _: ArcView = serde_json::from_str(&read("arc-scheme.json")).expect(stale);
    let _: ArcView = serde_json::from_str(&read("arc-scheme-heard.json")).expect(stale);
    let _: StoryView = serde_json::from_str(&read("story-scheme.json")).expect(stale);
}
