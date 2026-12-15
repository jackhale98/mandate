//! `secret_hunter` (E9; ENGAGEMENT §5.4, the `secrets_not_decisive` gate):
//! the blind mix, plus every way into a secret each turn. It asks around
//! (whoever a secret's lead names, else one person it knows and has not
//! asked yet), digs into every secret it could raise, and tips the press
//! about every one it could. It reads only what the player holds (the
//! ledger's secrets and leads), as the notebook shows them.

use super::*;
use mandate_sim::actions::secrets::ask_id;
use mandate_sim::narrative::secrets::{diggable, tippable};
use mandate_sim::player::knowledge::{LeadTarget, Subject};

/// How many people it asks around a turn.
const ASKS_PER_TURN: usize = 2;

/// One turn of hunting: ask, dig, tip (each while there is time).
pub(super) fn hunt(e: &mut Engine) {
    for person in to_ask(e) {
        if slots(e) == 0 {
            return;
        }
        talk(e, person, &ask_id());
    }
    for hidden in diggable(e.state()) {
        if slots(e) == 0 {
            return;
        }
        act(e, Action::Investigate { hidden });
    }
    for hidden in tippable(e.state()) {
        if slots(e) == 0 {
            return;
        }
        act(e, Action::TipPress { hidden });
    }
}

fn slots(e: &Engine) -> u8 {
    e.state()
        .player
        .as_ref()
        .map(|p| p.slots_left())
        .unwrap_or(0)
}

/// Whom to ask: the people a secret's lead names, then people of the home
/// town the player knows, each once, at most [`ASKS_PER_TURN`].
fn to_ask(e: &Engine) -> Vec<CharacterId> {
    let st = e.state();
    let Some(pl) = st.player.as_ref() else {
        return Vec::new();
    };
    let me = mandate_sim::characters::player_character(st);
    let topic = ask_id();
    let asked = |c: CharacterId| {
        pl.talk
            .log
            .iter()
            .any(|x| x.speaker == c && x.topic == topic)
    };
    let mut out: Vec<CharacterId> = pl
        .knowledge
        .leads
        .iter()
        .filter(|l| matches!(l.subject, Subject::Secret { .. }))
        .filter_map(|l| match l.to {
            LeadTarget::Person { person } => Some(person),
            _ => None,
        })
        .collect();
    let k = Knowing::of(e);
    let home = pl.home();
    out.extend(
        st.politics
            .characters
            .people
            .iter()
            .filter(|c| c.politician.is_none() && Some(c.id) != me)
            .filter(|c| {
                c.named
                    .as_deref()
                    .and_then(|n| n.place)
                    .and_then(|p| st.world.places.get(p.index()))
                    .is_some_and(|p| p.municipality == home)
            })
            .filter(|c| k.person(c.id) >= Level::Known)
            .map(|c| c.id),
    );
    let mut seen = Vec::new();
    out.retain(|c| {
        let fresh = !seen.contains(c) && !asked(*c) && whereabouts(e, *c).is_some();
        seen.push(*c);
        fresh
    });
    out.truncate(ASKS_PER_TURN);
    out
}
