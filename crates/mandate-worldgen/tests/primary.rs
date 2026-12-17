//! A primary to reach the top job (DEC-015; owner, 2026-12-16, decision 4):
//! a player who files for the office their own party holds challenges its
//! holder through the office's candidate selection, read from the
//! constitution. Winning makes them the party's nominee; losing leaves them
//! their seat and costs Standing; an office that declares no selection
//! takes no challenge. Offices and methods come from the constitution
//! (DEC-098).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use mandate_content::{ContentBundle, bundle::read_dir_sources, load};
use mandate_sim::events::EventKind;
use mandate_sim::politics::elections::{Filing, executive_filing, seat_filing};
use mandate_sim::politics::{PoliticianId, Post};
use mandate_sim::{Command, Engine, State};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn content() -> Arc<ContentBundle> {
    static C: OnceLock<Arc<ContentBundle>> = OnceLock::new();
    C.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        Arc::new(load(&read_dir_sources(&root).unwrap()).unwrap().0)
    })
    .clone()
}

/// The base content with no office declaring a candidate selection.
fn no_selection() -> Arc<ContentBundle> {
    let mut c = (*content()).clone();
    for k in c.constitutions.values_mut() {
        for t in k.tiers.iter_mut() {
            for o in t.offices.iter_mut() {
                o.candidate_selection = None;
            }
        }
    }
    Arc::new(c)
}

fn world_with(seed: u64, c: Arc<ContentBundle>) -> Engine {
    generate(&WorldConfig::new(seed, WorldSize::Small), c).unwrap()
}

fn post_of(f: Option<Filing>) -> Post {
    match f {
        Some(Filing::Stand { post }) => post,
        _ => panic!("no post"),
    }
}

/// The executive office of the player's town and its holder.
fn executive(e: &Engine) -> (Post, PoliticianId) {
    let post = post_of(executive_filing(e.state(), e.content()));
    let holder = e
        .state()
        .politics
        .politicians
        .iter()
        .find(|p| p.role.post() == Some(post))
        .map(|p| p.id)
        .expect("the executive office is held");
    (post, holder)
}

/// The player and the executive's holder, of one party; the holder young,
/// in their first term, so they usually stand again.
fn same_party(e: &mut Engine) {
    let (_, holder) = executive(e);
    e.setup(|st: &mut State| {
        let me = st.player.as_ref().unwrap().politician;
        let mine = st.politics.get(me).unwrap().party;
        let year = st.calendar.date.calendar().year;
        let h = st.politics.get_mut(holder).unwrap();
        h.party = mine;
        h.birth_year = year - 45;
        h.terms_in_office = 0;
    });
}

/// The figures a challenge weighs, held each turn: the player's Standing,
/// both records and the holder's scandal.
#[derive(Clone, Copy)]
struct Figures {
    standing: f32,
    mine: f32,
    theirs: f32,
    scandal: f32,
}

const STRONG: Figures = Figures {
    standing: 95.0,
    mine: 1.0,
    theirs: 0.0,
    scandal: 1.0,
};
const WEAK: Figures = Figures {
    standing: 45.0,
    mine: 0.0,
    theirs: 1.0,
    scandal: 0.0,
};

fn hold(e: &mut Engine, f: Figures, holder: PoliticianId) {
    e.setup(|st: &mut State| {
        let me = st.player.as_ref().unwrap().politician;
        st.player.as_mut().unwrap().tracks.standing = f.standing;
        st.politics.get_mut(me).unwrap().record = f.mine;
        st.politics.get_mut(me).unwrap().scandal = 0.0;
        let h = st.politics.get_mut(holder).unwrap();
        h.record = f.theirs;
        h.scandal = f.scandal;
    });
}

/// File for the executive office, then play until the campaign opens,
/// holding the figures; the player's Standing just before it opened.
fn open_campaign(e: &mut Engine, f: Figures) -> Option<f32> {
    let (exec, holder) = executive(e);
    e.setup(|st: &mut State| {
        st.player.as_mut().unwrap().filing = Some(Filing::Stand { post: exec })
    });
    for _ in 0..80 {
        hold(e, f, holder);
        let before = e.state().player.as_ref().unwrap().tracks.standing;
        e.apply(Command::EndTurn).unwrap();
        if !e.state().politics.elections.races.is_empty() {
            return Some(before);
        }
    }
    None
}

struct Held {
    post: Post,
    how: String,
    holder: u32,
    won: bool,
    odds: u32,
    share: u32,
}

fn primaries(e: &Engine) -> Vec<Held> {
    e.state()
        .events
        .iter()
        .filter_map(|ev| match &ev.kind {
            EventKind::PrimaryHeld {
                post,
                how,
                holder,
                won,
                odds,
                share,
            } => Some(Held {
                post: *post,
                how: how.clone(),
                holder: *holder,
                won: *won,
                odds: *odds,
                share: *share,
            }),
            _ => None,
        })
        .collect()
}

fn refusal_reason(e: &Engine) -> Option<String> {
    e.state().events.iter().find_map(|ev| match &ev.kind {
        EventKind::NominationRefused { reason, .. } => Some(reason.clone()),
        _ => None,
    })
}

/// The candidates for a post.
fn candidates(e: &Engine, post: Post) -> Vec<PoliticianId> {
    e.state()
        .politics
        .elections
        .races
        .iter()
        .find(|r| r.seat == post)
        .map(|r| r.candidates.iter().map(|c| c.politician).collect())
        .unwrap_or_default()
}

fn me(e: &Engine) -> PoliticianId {
    e.state().player.as_ref().unwrap().politician
}

#[test]
fn a_strong_challenger_wins_the_primary_and_is_the_party_s_nominee() {
    let mut held = 0;
    for seed in 1..=8u64 {
        let mut e = world_with(seed, content());
        same_party(&mut e);
        let (exec, holder) = executive(&e);
        if open_campaign(&mut e, STRONG).is_none() {
            continue;
        }
        let p = primaries(&e);
        // The holder's own draw: they may retire, and then there is no
        // challenge to make.
        if p.is_empty() {
            assert!(candidates(&e, exec).contains(&me(&e)), "seed {seed}");
            continue;
        }
        held += 1;
        assert_eq!(p.len(), 1, "seed {seed}");
        let h = &p[0];
        assert_eq!(h.post, exec);
        assert_eq!(h.how, "open_primary", "the constitution's method");
        assert_eq!(h.holder, holder.0);
        assert!(h.odds >= 95, "seed {seed}: odds {}", h.odds);
        assert!(h.won, "seed {seed}: lost at odds {}", h.odds);
        assert!(h.share > 50, "seed {seed}: a win is a majority");
        let cands = candidates(&e, exec);
        assert!(cands.contains(&me(&e)), "seed {seed}: the nominee");
        assert!(!cands.contains(&holder), "seed {seed}: the holder is out");
        assert_eq!(refusal_reason(&e), None, "seed {seed}");
        // On the spine: the parties' process and the holder.
        let ev = e
            .state()
            .events
            .iter()
            .find(|ev| matches!(ev.kind, EventKind::PrimaryHeld { .. }))
            .unwrap();
        assert!(ev.causes.len() >= 2, "seed {seed}");
    }
    assert!(held > 0, "no seed had the holder stand again");
}

#[test]
fn a_weak_challenger_loses_keeps_their_seat_and_pays_standing() {
    let mut held = 0;
    // Seeds 1 to 8 until the tuning pass of 2026-12-17 (party loyalty
    // capped) moved the worlds: seed 5's town is now discontented enough
    // to give the weak challenger odds of 7 (of 40 worlds, three are above
    // 5 both before and after it: 20, 23 and 30 before; 5, 20 and 30
    // after); 9 stands in for it.
    for seed in [1u64, 2, 3, 4, 6, 7, 8, 9] {
        let mut e = world_with(seed, content());
        let Some(seat) = seat_filing(e.state(), e.content()).map(|f| post_of(Some(f))) else {
            continue;
        };
        same_party(&mut e);
        let (exec, holder) = executive(&e);
        let Some(before) = open_campaign(&mut e, WEAK) else {
            continue;
        };
        let p = primaries(&e);
        if p.is_empty() {
            continue;
        }
        held += 1;
        let h = &p[0];
        assert!(h.odds <= 5, "seed {seed}: odds {}", h.odds);
        assert!(!h.won, "seed {seed}: won at odds {}", h.odds);
        assert!(h.share < 50, "seed {seed}");
        // The holder is the nominee; the player defends their seat.
        let cands = candidates(&e, exec);
        assert!(cands.contains(&holder), "seed {seed}");
        assert!(!cands.contains(&me(&e)), "seed {seed}");
        assert!(candidates(&e, seat).contains(&me(&e)), "seed {seed}");
        assert_eq!(refusal_reason(&e).as_deref(), Some("primary"));
        // The party marks down a lost challenge (about 10 Standing; a
        // month's other moves are a point or two).
        let after = e.state().player.as_ref().unwrap().tracks.standing;
        assert!(after <= before - 7.0, "seed {seed}: {before} → {after}");
    }
    assert!(held > 0, "no seed had the holder stand again");
}

#[test]
fn the_same_world_and_figures_decide_the_same_primary() {
    let run = || {
        let mut e = world_with(2, content());
        same_party(&mut e);
        open_campaign(&mut e, WEAK);
        primaries(&e)
            .iter()
            .map(|h| (h.won, h.odds, h.share))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn an_office_with_no_candidate_selection_takes_no_challenge() {
    let c = no_selection();
    for seed in 1..=8u64 {
        let mut e = world_with(seed, c.clone());
        same_party(&mut e);
        if open_campaign(&mut e, STRONG).is_none() {
            continue;
        }
        assert!(primaries(&e).is_empty(), "seed {seed}");
        if let Some(r) = refusal_reason(&e) {
            assert_eq!(r, "holder", "seed {seed}");
        }
    }
}
