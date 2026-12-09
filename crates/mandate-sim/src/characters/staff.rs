//! The people of a place opened during play (DEC-110 I3: a works on a new
//! plot). A place that stands as play begins gets its people from
//! `seed_named`; one the world opens later asks for them
//! (`Effect::StaffPlace`), and the characters domain seats them here by
//! the same rule and the same keyed draws (keyed by the place, never
//! reused): each occupation found at its kind, by its chance and in round
//! order, so a new works has its manager and its steward. Then the hands
//! it takes on: `hired` of each occupation of its kind that has them
//! (Named, like the people `made` makes for roles), keyed by the place,
//! the occupation and the ordinal. Staff answer to the place's leader.
//!
//! Nothing before people are seeded (history): `seed_named` seats a place
//! opened in history with everyone else's, as play begins.

use super::{KEY_NAMED, employ, key_of, rng, seat};
use crate::politics::PoliticsState;
use crate::scheduler::Reads;
use crate::world::PlaceId;
use mandate_core::StableSort;

/// Keyed-RNG tag (DEC-041): the hands taken on at a new place.
pub(crate) const KEY_HIRED: u64 = 0xC4C2;

/// Seat the people of a place opened during play. Nothing for a place
/// that already has Named people (it was asked twice, or stood before).
pub fn staff(pol: &mut PoliticsState, r: &Reads<'_>, place: PlaceId) {
    if !pol.characters.named_seeded {
        return;
    }
    let Some(p) = r.world.places.get(place.index()) else {
        return;
    };
    if pol
        .characters
        .people
        .iter()
        .any(|c| c.named.as_deref().is_some_and(|n| n.place == Some(place)))
    {
        return;
    }
    let content = r.content;
    let seed = r.meta.seed;
    let year = r.date.calendar().year;
    let (key, hood, kind) = (u64::from(place.0), p.neighborhood.0, p.kind.key());
    let at = |o: &&mandate_content::OccupationDef| o.places.iter().any(|k| k == kind);
    let mut rounds: Vec<u8> = content.occupations.iter().map(|o| o.round).collect();
    rounds.stable_sort();
    rounds.dedup();
    for round in rounds {
        for o in content
            .occupations
            .iter()
            .filter(at)
            .filter(|o| o.round == round && o.chance > 0.0)
        {
            let mut d = rng(seed, &[KEY_NAMED, key, key_of(&o.id)]);
            if !d.chance(o.chance) {
                continue;
            }
            seat(
                pol,
                r.world,
                r.population(),
                content,
                &mut d,
                o,
                hood,
                Some(place),
                year,
            );
        }
    }
    for o in content.occupations.iter().filter(at) {
        for n in 0..o.hired {
            let mut d = rng(seed, &[KEY_HIRED, key, key_of(&o.id), u64::from(n)]);
            seat(
                pol,
                r.world,
                r.population(),
                content,
                &mut d,
                o,
                hood,
                Some(place),
                year,
            );
        }
    }
    employ(pol, content, Some(place));
}
