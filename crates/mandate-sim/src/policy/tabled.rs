//! A bill brought for someone (the favour, DEC-109; story gaps,
//! 2026-12-02): `Effect::Table`. A person the player owes a favour brings
//! a measure of their own before the body so that the favour can be called
//! in on it: the local measure their values lean for most among those a yes
//! would cost the player (the seat the player holds leans against it, or
//! their party's line would be against it). They sponsor it if their post
//! can propose one; otherwise the member who can and whom they think most
//! of tables it for them. Nothing is made up: the measures are the town's
//! own templates, the leanings are the person's values, the seat's support
//! and the party's platform, and the bill goes through the body's ordinary
//! procedure. Nothing is tabled when no measure of theirs would cost the
//! player, nobody can table it, or the sponsor has a bill before the body
//! already.

use super::{Clause, PolicyInstance, PolicyState, PolicyStatus, resolve};
use crate::characters::CharacterId;
use crate::events::EventKind;
use crate::politics::{PoliticianId, alignment};
use crate::scheduler::{Effect, Outs, Reads};
use crate::world::{Jurisdiction, MunicipalityId};
use mandate_content::{Power, TierKey};
use mandate_core::StableSort;
use mandate_core::Stream;
use std::collections::BTreeMap;

/// The keyed draw of a tabled bill's sunset (`Stream::Npc`).
const KEY_TABLED: u64 = 0x7AB1_ED00;

/// Apply the day's `Effect::Table` requests (the policy domain).
pub fn apply(st: &mut PolicyState, r: &Reads<'_>, out: &mut Outs<'_>) {
    for q in out.take(|e| matches!(e, Effect::Table { .. })) {
        if let Effect::Table { person, at } = q.effect {
            table(st, r, out, person, at, q.cause);
        }
    }
}

/// The sponsor a person's bill would have at `at`: themselves if their
/// post can propose one there, else the holder there who can (never the
/// player) whom they think most of, then the lowest id.
fn sponsor_for(r: &Reads<'_>, person: CharacterId, at: Jurisdiction) -> Option<PoliticianId> {
    let pol = r.politics();
    let c = r.content.constitutions.get(&r.meta.constitution)?;
    let can = |id: PoliticianId| {
        pol.get(id).is_some_and(|p| !p.is_player)
            && crate::politics::holds_power_at(pol, c, id, Power::ProposeOrdinance, at)
    };
    if let Some(own) = pol.characters.get(person).and_then(|c| c.politician)
        && can(own)
    {
        return Some(own);
    }
    let mut holders: Vec<(i64, PoliticianId)> = crate::politics::officials_at(pol, at)
        .into_iter()
        .filter(|id| can(*id))
        .filter_map(|id| {
            let ch = pol.get(id)?.character;
            let op = crate::characters::opinion(pol, person, ch);
            Some((-((f64::from(op) * 1000.0).round() as i64), id))
        })
        .collect();
    holders.stable_sort();
    holders.first().map(|h| h.1)
}

fn table(
    st: &mut PolicyState,
    r: &Reads<'_>,
    out: &mut Outs<'_>,
    person: CharacterId,
    at: Jurisdiction,
    cause: crate::spine::Cause,
) {
    let Jurisdiction::Municipality { id: town } = at else {
        return;
    };
    let pol = r.politics();
    let content = r.content;
    let Some(pl) = r.player else { return };
    let Some(me) = pol.get(pl.politician) else {
        return;
    };
    let Some(values) = crate::characters::values_of(pol, person) else {
        return;
    };
    let Some(sponsor) = sponsor_for(r, person, at) else {
        return;
    };
    let local: Vec<&PolicyInstance> = st.in_municipality(town.0).collect();
    // One bill of a sponsor's before the body at a time.
    if local
        .iter()
        .any(|p| p.sponsor == Some(sponsor) && p.status == PolicyStatus::UnderConsideration)
    {
        return;
    }
    // The seat the player holds (a district's), else the whole town.
    let hoods: Vec<usize> = match me.role.constituency() {
        Some(ward) => super::ward_hoods(r.world, ward),
        None => r.world.hoods_of(MunicipalityId(town.0)).collect(),
    };
    let sponsor_party = pol.get(sponsor).and_then(|s| s.party);
    let governing = content
        .constitutions
        .get(&r.meta.constitution)
        .and_then(|c| crate::politics::executive_of(pol, c, at))
        .and_then(|e| pol.get(e))
        .and_then(|e| e.party);
    let mut best: Option<(f64, &str)> = None;
    for t in content
        .policies
        .values()
        .filter(|t| t.tier == TierKey::Local && !t.retired && t.unlock.is_none())
    {
        // Not one before the body or in force there already.
        if local.iter().any(|p| {
            p.template == t.id
                && matches!(
                    p.status,
                    PolicyStatus::UnderConsideration
                        | PolicyStatus::Enacted
                        | PolicyStatus::InEffect
                )
        }) {
            continue;
        }
        let want = alignment(&t.signature_weights, values);
        if want <= 0.0 {
            continue;
        }
        let need = super::need_of(r, r.population(), t, None, at);
        let seat = super::public_support(t, &need, &hoods) < -0.02;
        let line = crate::politics::party_line::member_stance(
            &content.politics.party_line,
            pol,
            me.party,
            sponsor_party,
            governing,
            &t.signature_weights,
        )
        .is_some_and(|s| s.line < 0);
        if !(seat || line) {
            continue;
        }
        if best.is_none_or(|b| want > b.0) {
            best = Some((want, t.id.as_str()));
        }
    }
    let Some((_, template)) = best else { return };
    let Some(t) = content.policies.get(template) else {
        return;
    };
    let date = r.date;
    let days = content
        .constitutions
        .get(&r.meta.constitution)
        .and_then(|c| c.tier(TierKey::Local))
        .and_then(|tier| tier.procedure("ordinance"))
        .map(|p| p.deliberation_days)
        .unwrap_or(21);
    let mut rng = mandate_core::rng::keyed(
        r.meta.seed,
        Stream::Npc,
        &[KEY_TABLED, u64::from(date.0), u64::from(person.0)],
    );
    let [lo, hi] = content.npc.bill_sunset_years;
    let years = lo + rng.below(u64::from(hi - lo) + 1) as u8;
    let pid: super::PolicyInstanceId = st.ids.alloc();
    let ev = out.events.record(
        date,
        EventKind::PolicyIntroduced {
            policy: pid.0,
            municipality: town.0,
            sponsor: sponsor.0,
        },
        // The sponsor's own act, prompted by the creditor's move.
        crate::spine::Causes::from(crate::spine::actor(pol, sponsor)).and(cause),
    );
    st.instances.push(PolicyInstance {
        id: pid,
        template: t.id.clone(),
        tier: TierKey::Local,
        jurisdiction: town.0,
        sponsor: Some(sponsor),
        params: t.params.iter().map(|p| (p.id.clone(), p.default)).collect(),
        // Time-limited, as NPCs' programmes are.
        clauses: vec![Clause::Sunset { years }],
        status: PolicyStatus::UnderConsideration,
        stage: 0,
        next_stage_on: Some(date.add_days(u32::from(days))),
        votes: Vec::new(),
        introduced_on: Some(date),
        enacted_on: None,
        progress: 0.0,
        awareness: content.actions.introduce.awareness as f32,
        end_reason: None,
        cause: Some(ev),
        ledger: BTreeMap::new(),
        family: None,
        estimate: None,
        claims: None,
        need: None,
    });
    debug_assert!(resolve(content, st, &st.instances[st.instances.len() - 1]).is_some());
}
