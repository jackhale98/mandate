//! People made for roles (small notes 7): the occupations a story's role
//! list names that the town never seeds (residents and retirees, ambient
//! passers-by with no chance of being placed, `occupations.jsonc`) are
//! made Named in the player's town as the stories need them, so a list
//! that starts with a retiree casts one.
//!
//! In each neighbourhood of the player's home, the characters domain keeps
//! `characters.casting.made_per_hood` Named people of each `made`
//! occupation who have not been cast lately (`recent_days`), and makes one
//! when there are fewer, up to `made_max_per_hood` living there in all.
//! Each is made by the path a `Meet` or a doorstep speaker takes
//! (`named_character`) from a keyed draw on the neighbourhood, the
//! occupation and the new id, which is the next never-used one.

use super::{CharacterId, key_of, named_character, rng};
use crate::politics::PoliticsState;
use crate::scheduler::Reads;

/// Keyed-RNG tag (DEC-041): one per kind of draw, never reused.
pub(crate) const KEY_MADE: u64 = 0xC4C1;

/// Make the people the player's town is short of (the characters domain,
/// with the day's effects). Nothing without a player.
pub fn keep(pol: &mut PoliticsState, r: &Reads<'_>) {
    let Some(pl) = r.player else {
        return;
    };
    let p = &r.content.characters.casting;
    if p.made.is_empty() || p.made_per_hood == 0 {
        return;
    }
    let town = pl.home();
    let hoods: Vec<u32> = r.world.hoods_of(town).map(|h| h as u32).collect();
    if hoods.is_empty() {
        return;
    }
    // Who lives where, of each made occupation: (hood, occupation) → (all,
    // not cast lately).
    let recent = crate::narrative::cast::recently_cast(
        r.arcs(),
        Some(r.asks()),
        None,
        r.date,
        p.recent_days,
    );
    let mut short: Vec<(u32, usize)> = Vec::new();
    for h in &hoods {
        for (k, occ) in p.made.iter().enumerate() {
            let (mut all, mut fresh) = (0u32, 0u32);
            for c in &pol.characters.people {
                if c.named
                    .as_deref()
                    .is_some_and(|n| n.home == *h && n.occupation == *occ)
                {
                    all += 1;
                    if recent.binary_search(&c.id).is_err() {
                        fresh += 1;
                    }
                }
            }
            if fresh < u32::from(p.made_per_hood) && all < u32::from(p.made_max_per_hood) {
                let want =
                    (u32::from(p.made_per_hood) - fresh).min(u32::from(p.made_max_per_hood) - all);
                for _ in 0..want {
                    short.push((*h, k));
                }
            }
        }
    }
    if short.is_empty() {
        return;
    }
    let year = r.date.calendar().year;
    for (h, k) in short {
        let Some(occ) = r.content.occupation(&p.made[k]) else {
            continue;
        };
        let id: CharacterId = pol.characters.ids.alloc();
        let mut draw = rng(
            r.meta.seed,
            &[KEY_MADE, u64::from(h), key_of(&occ.id), u64::from(id.0)],
        );
        let c = named_character(r.content, r.population(), &mut draw, id, occ, h, None, year);
        pol.characters.people.push(c);
    }
}
