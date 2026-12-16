//! A primary to reach the top job (DEC-015; owner, 2026-12-16, decision 4):
//! a player who files for an office their own party holds, against a holder
//! who stands again, challenges them through the office's candidate
//! selection (`OfficeDef::candidate_selection`: the party's voters in an
//! open primary, its members, or its leadership). Offices without one take
//! no challenge: the party backs its holder (play note 20).
//!
//! Decided the day the campaign opens, by [`odds`] (the same figures the
//! nomination card shows: shown = rolled) and one keyed draw ([`roll`]).
//! Pure: reads what it is given; the draw is keyed by the election day and
//! the post, so no sequential stream moves.

use super::{PoliticianId, PoliticsState, Post};
use crate::population::PopulationState;
use crate::world::World;
use mandate_content::{CandidateSelection, ConstitutionDef, ContentBundle};
use mandate_core::math::{clamp, sigmoid};
use mandate_core::{SimDate, Stream};

/// The parts of a challenger's chance, in logit units, each with its key
/// (`primary-part-<key>`).
pub const PARTS: [&str; 5] = ["edge", "record", "standing", "discontent", "scandal"];

/// A challenge's chance (0..1) and what makes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimaryOdds {
    pub how: CandidateSelection,
    pub holder: PoliticianId,
    /// The challenger's chance of the nomination.
    pub odds: f64,
    /// Each of [`PARTS`] in logit units (their sum is the logit of `odds`).
    pub parts: [f64; 5],
}

/// How the party chooses its candidate for `post`, when a member challenges
/// its holder: the office's candidate selection, if it declares one.
pub fn selection(c: &ConstitutionDef, post: Post) -> Option<CandidateSelection> {
    post.def(c).and_then(|d| d.candidate_selection())
}

/// The challenger's chance against `holder` for `post` (by the office's
/// candidate selection), with their Standing (0..100). `None` when the
/// office takes no challenge, or either politician is unknown.
#[allow(clippy::too_many_arguments)]
pub fn odds(
    content: &ContentBundle,
    c: &ConstitutionDef,
    pol: &PoliticsState,
    pop: &PopulationState,
    world: &World,
    post: Post,
    challenger: PoliticianId,
    standing: f64,
    holder: PoliticianId,
) -> Option<PrimaryOdds> {
    let how = selection(c, post)?;
    let me = pol.get(challenger)?;
    let h = pol.get(holder)?;
    let w = content.politics.vote.primary.weights(how);
    let hoods: Vec<u32> = post.hoods(world).into_iter().map(|h| h as u32).collect();
    let discontent = super::elections::national_approval(pop)
        - super::elections::approval_in(pop, &hoods);
    let parts = [
        w.edge,
        w.record * (f64::from(me.record) - f64::from(h.record)),
        w.standing * (standing - 50.0) / 100.0,
        w.discontent * discontent,
        w.scandal * (f64::from(h.scandal) - f64::from(me.scandal)),
    ];
    let logit: f64 = parts.iter().sum();
    Some(PrimaryOdds {
        how,
        holder,
        odds: clamp(sigmoid(logit), 0.0, 1.0),
        parts,
    })
}

/// The challenge decided: whether the challenger won, and their share of
/// the selectorate (above ½ exactly when they won). One draw keyed by the
/// election day and the post.
pub fn roll(seed: u64, day: SimDate, post: Post, odds: f64) -> (bool, f64) {
    let at = post.at();
    let mut rng = mandate_core::rng::keyed(
        seed,
        Stream::Elections,
        &[
            0xB41,
            u64::from(day.0),
            u64::from(at.raw()),
            at.tier_index(),
        ],
    );
    let u = rng.next_f64();
    let won = u < odds;
    // How far the draw fell from the line: a narrow win near the odds, a
    // wide one well inside them.
    let share = clamp(0.5 + 0.5 * (odds - u), 0.02, 0.98);
    (won, share)
}
