//! Two probes of the town's money (DEC-115, `lab fiscal`): `spendthrift`
//! drafts the costliest bill it may at its largest and votes for every bill
//! that costs money; `careful` drafts nothing and votes against every bill
//! that costs money. Both answer decisions as `mixed` does. Neither is a
//! way of playing the gate ladder compares (they are not in
//! [`super::STRATEGIES`]).

use super::*;
use mandate_sim::policy::PolicyStatus;
use mandate_sim::politics::Vote;

/// The fiscal probes.
pub const FISCAL: [&str; 2] = ["spendthrift", "careful"];

/// A fiscal probe's turn (not its end).
pub(super) fn fiscal_turn(e: &mut Engine, content: &ContentBundle, strategy: &str) {
    answer_decisions(e, content, "mixed");
    let spend = strategy == "spendthrift";
    vote_on_costs(e, content, spend);
    if spend {
        if own_bill(e).is_none() {
            draft_costliest(e, content);
        }
        if let Some(bill) = own_bill(e)
            && let Some(t) = lobby_target(e, content, bill)
        {
            lobby(e, content, t, bill);
        }
    }
}

/// A bill's yearly cost as the impact estimate states it (0: none, or no
/// estimate for its tier).
fn yearly_cost(e: &Engine, policy: u32) -> f64 {
    let st = e.state();
    let Some(p) = st.policy.instances.iter().find(|p| p.id.0 == policy) else {
        return 0.0;
    };
    let r = mandate_sim::scheduler::Reads::of_state(st, e.content());
    mandate_sim::policy::impact::estimate_for(&r, &st.policy, p)
        .map(|x| x.cost.yearly - x.cost.revenue)
        .unwrap_or(0.0)
}

/// Declare a vote on every bill before the player that costs money: for
/// (`spend`) or against.
fn vote_on_costs(e: &mut Engine, content: &ContentBundle, spend: bool) {
    let _ = content;
    let bills: Vec<u32> = {
        let st = e.state();
        let Some(pl) = st.player.as_ref() else { return };
        st.policy
            .instances
            .iter()
            .filter(|p| p.status == PolicyStatus::UnderConsideration)
            .filter(|p| p.sponsor != Some(pl.politician))
            .filter(|p| {
                !st.politics
                    .declared_votes
                    .contains_key(&(pl.politician.0, p.id.0))
            })
            .map(|p| p.id.0)
            .collect()
    };
    for policy in bills {
        if yearly_cost(e, policy) <= 0.0 {
            continue;
        }
        let vote = if spend { Vote::Yes } else { Vote::No };
        let cmd = e.route(PlayerCommand::CastVote { policy, vote });
        let _ = apply(e, cmd);
    }
}

/// Draft the costliest template the player may, every parameter at its
/// largest, and introduce it: the most a bill can ask of the budget.
fn draft_costliest(e: &mut Engine, content: &ContentBundle) {
    let pick = {
        let st = e.state();
        let Some(pl) = st.player.as_ref() else { return };
        let home = pl.home().0;
        // Bills of the town on the table or in force, and those the room
        // turned down in the last two years: the next costliest instead.
        let today = st.calendar.date;
        let taken: Vec<&str> = st
            .policy
            .instances
            .iter()
            .filter(|p| p.at() == mandate_sim::world::Jurisdiction::town(pl.home()))
            .filter(|p| {
                !matches!(p.status, PolicyStatus::Ended)
                    || (p.enacted_on.is_none()
                        && p.introduced_on.is_some_and(|d| d.days_until(today) <= 730))
            })
            .map(|p| p.template.as_str())
            .collect();
        let people = st.population.municipality_total(&st.world, pl.home()) as f64;
        content
            .policies
            .values()
            .filter(|t| !taken.contains(&t.id.as_str()))
            .filter(|t| mandate_sim::policy::unlocked(st, content, t, home))
            .filter(|t| t.tier == mandate_content::TierKey::Local)
            .map(|t| {
                let c = &t.cost;
                let units = c
                    .param
                    .as_ref()
                    .and_then(|k| t.params.iter().find(|p| p.id == *k))
                    .map_or(0.0, |p| p.max);
                let yearly = c.per_capita * people
                    + c.per_capita_per_unit * units * people
                    + c.per_unit * units;
                (yearly, t)
            })
            .filter(|(y, _)| *y > 0.0)
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.id.cmp(&a.1.id)))
            .map(|(_, t)| {
                let params: BTreeMap<String, f64> = t
                    .params
                    .iter()
                    .filter(|p| !p.hidden)
                    .map(|p| (p.id.clone(), p.max))
                    .collect();
                (t.id.clone(), params)
            })
    };
    let Some((template, params)) = pick else {
        return;
    };
    let cmd = e.route(PlayerCommand::DraftPolicy { template, params });
    if let Some(id) = apply(e, cmd)
        .ok()
        .and_then(|r| r.result)
        .and_then(|x| x.created)
    {
        let cmd = e.route(PlayerCommand::IntroducePolicy { policy: id });
        let _ = apply(e, cmd);
    }
}
