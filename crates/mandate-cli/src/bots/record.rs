//! The record twins (tuning pass, 2026-12-15; reported, never enforced):
//! does the player's record decide their seat? A bot plays its first
//! campaign up to the last week before election day; the world is then
//! forked, the player's record set to a strong or a poor one in each fork,
//! and both forks end their turns to the count. Same world, same campaign,
//! same luck: only the record differs.

use super::*;

/// The records each fork is given (the career meter's 90 and 10).
pub const STRONG: f32 = 0.9;
pub const POOR: f32 = 0.1;

/// Days before election day at which the world is forked.
const FORK_DAYS: u32 = 7;

/// One seed's twins: (won with a strong record, won with a poor one), or
/// `None` where the player never reached a campaign.
pub fn twins(content: &Arc<ContentBundle>, seed: u64, strategy: &str) -> Option<(bool, bool)> {
    let mut e = new_game(content, seed)?;
    let me = e.state().player.as_ref()?.politician;
    let start = e.state().calendar.date;
    let start_turn = e.state().calendar.turn;
    let mut forked = false;
    for _ in 0..80 {
        let st = e.state();
        if st
            .politics
            .elections
            .last_election
            .is_some_and(|d| d > start)
        {
            return None;
        }
        let due = st
            .politics
            .elections
            .races
            .iter()
            .find(|r| r.candidates.iter().any(|c| c.politician == me))
            .map(|r| r.election_day.0.saturating_sub(st.calendar.date.0));
        if due.is_some_and(|d| d <= FORK_DAYS) {
            forked = true;
            break;
        }
        if turn(&mut e, content, strategy, start_turn).is_err() {
            return None;
        }
    }
    if !forked {
        return None;
    }
    let won_with = |record: f32| -> Option<bool> {
        let mut f = Engine::from_state(e.state().clone(), content.clone()).ok()?;
        f.setup(|s| {
            if let Some(p) = s.politics.get_mut(me) {
                p.record = record;
            }
        });
        for _ in 0..8 {
            if f.state()
                .politics
                .elections
                .last_election
                .is_some_and(|d| d > start)
            {
                break;
            }
            if apply(&mut f, Command::EndTurn).is_err() {
                return Some(false);
            }
        }
        let st = f.state();
        let date = st.politics.elections.last_election?;
        let r = st
            .politics
            .elections
            .results
            .iter()
            .find(|r| r.date == date && r.candidates.iter().any(|c| c.politician == me))?;
        Some(r.winner == me)
    };
    Some((won_with(STRONG)?, won_with(POOR)?))
}

/// The twins over seeds for each strategy, on up to three threads.
pub fn report(
    content: &Arc<ContentBundle>,
    seeds: u64,
    strategies: &[&'static str],
) -> serde_json::Value {
    let jobs: Vec<(&'static str, u64)> = strategies
        .iter()
        .flat_map(|s| (1..=seeds).map(move |seed| (*s, seed)))
        .collect();
    let workers = super::skips::workers().min(jobs.len().max(1));
    let mut out: BTreeMap<(&'static str, u64), (bool, bool)> = BTreeMap::new();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let jobs = &jobs;
                scope.spawn(move || {
                    jobs.iter()
                        .skip(w)
                        .step_by(workers)
                        .filter_map(|(s, seed)| twins(content, *seed, s).map(|t| ((*s, *seed), t)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for h in handles {
            if let Ok(v) = h.join() {
                out.extend(v);
            }
        }
    });
    let mut rows = serde_json::Map::new();
    for s in strategies {
        let games: Vec<(bool, bool)> = out
            .iter()
            .filter(|((k, _), _)| k == s)
            .map(|(_, v)| *v)
            .collect();
        let n = games.len().max(1) as f64;
        let strong = games.iter().filter(|g| g.0).count();
        let poor = games.iter().filter(|g| g.1).count();
        let flipped = games.iter().filter(|g| g.0 != g.1).count();
        rows.insert(
            (*s).to_string(),
            json!({
                "worlds": games.len(),
                "won_strong": strong as f64 / n,
                "won_poor": poor as f64 / n,
                "decided_by_record": flipped as f64 / n,
            }),
        );
    }
    json!({ "strong": STRONG, "poor": POOR, "fork_days": FORK_DAYS, "by_strategy": rows })
}
