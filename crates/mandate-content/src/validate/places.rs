//! Place kinds (DEC-079).

use super::*;

/// Place-kind registry (DEC-079): known actions and services, pseudo-locations
/// present, fallbacks resolvable, and every action offered somewhere. That
/// every place kind worldgen can generate has an entry is checked by
/// `mandate_sim::places::registry_issues` (the kinds are a simulation enum).
pub(super) fn validate_places(b: &ContentBundle, issues: &mut Vec<Issue>) {
    use crate::types::{LATE_NIGHT_ACTIONS, PLACE_ACTIONS, PLACE_SERVICES, PSEUDO_PLACES};
    for (i, p) in b.places.iter().enumerate() {
        if !valid_key(&p.id) {
            issues.push(Issue::error(
                &p.id,
                "content id must be lowercase dot-separated segments of [a-z0-9_]",
            ));
        }
        let key_ok = p.key.starts_with(|c: char| c.is_ascii_lowercase())
            && p.key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !key_ok {
            issues.push(Issue::error(&p.id, "place key must be [a-z][a-z0-9_]*"));
        }
        if b.places[..i].iter().any(|x| x.key == p.key) {
            issues.push(Issue::error(
                &p.id,
                &format!("duplicate place key `{}`", p.key),
            ));
        }
        for a in &p.actions {
            if !PLACE_ACTIONS.contains(&a.as_str()) {
                issues.push(Issue::error(&p.id, &format!("unknown action `{a}`")));
            }
        }
        for a in &p.late_night {
            if !LATE_NIGHT_ACTIONS.contains(&a.as_str()) {
                issues.push(Issue::error(
                    &p.id,
                    &format!("action `{a}` has no late-night variant"),
                ));
            }
            if !p.actions.contains(a) {
                issues.push(Issue::error(
                    &p.id,
                    &format!("late-night action `{a}` must also be offered in `actions`"),
                ));
            }
        }
        for s in &p.services {
            if !PLACE_SERVICES.contains(&s.as_str()) {
                issues.push(Issue::error(&p.id, &format!("unknown service `{s}`")));
            }
        }
        if let Some(f) = &p.fallback {
            if f == &p.key {
                issues.push(Issue::error(&p.id, "a place cannot fall back to itself"));
            } else if b.place_kind(f).is_none() {
                issues.push(Issue::error(
                    &p.id,
                    &format!("fallback `{f}` is not a place kind"),
                ));
            }
        }
    }
    validate_hidden(b, issues);
    if b.places.is_empty() {
        issues.push(Issue::error("places", "no place kinds defined"));
        return;
    }
    for k in PSEUDO_PLACES {
        if b.place_kind(k).is_none() {
            issues.push(Issue::error(
                "places",
                &format!("the pseudo-location `{k}` needs an entry"),
            ));
        }
    }
    for a in PLACE_ACTIONS {
        if !b.places.iter().any(|p| p.actions.iter().any(|x| x == a)) {
            issues.push(Issue::error(
                "places",
                &format!("no place offers the action `{a}` (unplayable)"),
            ));
        }
    }
    for a in LATE_NIGHT_ACTIONS {
        if !b.places.iter().any(|p| p.late_night.iter().any(|x| x == a)) {
            issues.push(Issue::warning(
                "places",
                &format!("no place offers `{a}` late at night"),
            ));
        }
    }
}

/// Hidden kinds (DEC-090 D7, G2): where one stands and how it looks until
/// found, and nothing critical only there (DEC-079): every action it offers
/// is offered by an ordinary kind, it is no kind's fallback and has none.
fn validate_hidden(b: &ContentBundle, issues: &mut Vec<Issue>) {
    use crate::types::{HIDDEN_LOOKS, NEIGHBORHOOD_KINDS, PSEUDO_PLACES};
    for p in &b.places {
        if let Some(f) = &p.fallback
            && b.place_kind(f).is_some_and(|k| k.hidden.is_some())
        {
            issues.push(Issue::error(
                &p.id,
                &format!("fallback `{f}` is a hidden kind (nothing critical only at a hidden place, DEC-079)"),
            ));
        }
        let Some(h) = &p.hidden else { continue };
        if PSEUDO_PLACES.contains(&p.key.as_str()) {
            issues.push(Issue::error(&p.id, "a pseudo-location cannot be hidden"));
        }
        if h.hoods.is_empty() {
            issues.push(Issue::error(
                &p.id,
                "hidden: `hoods` names where it may stand",
            ));
        }
        for k in &h.hoods {
            if !NEIGHBORHOOD_KINDS.contains(&k.as_str()) {
                issues.push(Issue::error(
                    &p.id,
                    &format!("hidden: `{k}` is not a neighbourhood kind"),
                ));
            }
        }
        if !(h.chance.is_finite() && (0.0..=1.0).contains(&h.chance)) {
            issues.push(Issue::error(&p.id, "hidden: `chance` is a share, 0..1"));
        }
        if !HIDDEN_LOOKS.contains(&h.looks_like.as_str()) {
            issues.push(Issue::error(
                &p.id,
                &format!(
                    "hidden: `looks_like` `{}` is not one of {HIDDEN_LOOKS:?}",
                    h.looks_like
                ),
            ));
        }
        if h.no_walk && !h.walk.is_empty() {
            issues.push(Issue::warning(
                &p.id,
                "hidden: `walk` parts are unused with `no_walk`",
            ));
        }
        if p.layout.is_none() {
            issues.push(Issue::error(&p.id, "a hidden kind needs a `layout`"));
        }
        if p.fallback.is_some() {
            issues.push(Issue::error(&p.id, "a hidden kind has no fallback"));
        }
        // Offered at an ordinary place too (not only at home or on the
        // streets, which auto-routing tries after every place: it must never
        // lead to a hidden place the player has not found).
        for a in &p.actions {
            let elsewhere = b.places.iter().any(|o| {
                o.hidden.is_none()
                    && !PSEUDO_PLACES.contains(&o.key.as_str())
                    && o.actions.contains(a)
            });
            if !elsewhere {
                issues.push(Issue::error(
                    &p.id,
                    &format!(
                        "hidden kind offers `{a}`, which no ordinary place offers (DEC-079: nothing critical only at a hidden place)"
                    ),
                ));
            }
        }
    }
}
