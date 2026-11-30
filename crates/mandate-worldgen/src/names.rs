//! Syllable-based fictional name generation from content pools (REQ-001).

use mandate_content::NamePoolDef;
use mandate_core::SimRng;
use std::collections::BTreeSet;

pub fn generate(pool: &NamePoolDef, rng: &mut SimRng) -> String {
    if !pool.words.is_empty()
        && rng.chance(0.15)
        && let Some(w) = rng.pick(&pool.words)
    {
        return w.clone();
    }
    // A prefix and a suffix may share a word ("Hill" and " Hill"): such a
    // pair is drawn again from the same stream, so "Hill Hill" never names
    // a place (the owner, 2026-11-30). A pool of nothing but such pairs
    // keeps its last draw.
    let mut name = String::new();
    for _ in 0..32 {
        let p = rng.pick(&pool.prefixes).cloned().unwrap_or_default();
        let m = rng.pick(&pool.middles).cloned().unwrap_or_default();
        let s = rng.pick(&pool.suffixes).cloned().unwrap_or_default();
        name = format!("{p}{m}{s}");
        if let Some(first) = name.get(..1) {
            name = first.to_uppercase() + &name[1..];
        }
        if !repeats_a_word(&name) {
            break;
        }
    }
    name
}

/// Whether a name holds one word twice (case aside).
pub fn repeats_a_word(name: &str) -> bool {
    let words: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
    words
        .iter()
        .enumerate()
        .any(|(i, w)| words[..i].contains(w))
}

/// Generate a name not yet in `used` (falls back to a numbered variant).
pub fn unique(pool: &NamePoolDef, rng: &mut SimRng, used: &mut BTreeSet<String>) -> String {
    for _ in 0..64 {
        let n = generate(pool, rng);
        if used.insert(n.clone()) {
            return n;
        }
    }
    let base = generate(pool, rng);
    let mut i = 2;
    loop {
        let n = format!("{base} {i}");
        if used.insert(n.clone()) {
            return n;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mandate_content::{ContentKey, NamePoolKind};

    fn pool(prefixes: &[&str], suffixes: &[&str]) -> NamePoolDef {
        NamePoolDef {
            id: ContentKey::from("names.test"),
            kind: NamePoolKind::Neighborhood,
            prefixes: prefixes.iter().map(|x| x.to_string()).collect(),
            middles: vec![String::new()],
            suffixes: suffixes.iter().map(|x| x.to_string()).collect(),
            words: Vec::new(),
        }
    }

    #[test]
    fn a_repeated_word_is_seen() {
        assert!(repeats_a_word("Hill Hill"));
        assert!(repeats_a_word("Green green"));
        assert!(!repeats_a_word("Hillside"));
        assert!(!repeats_a_word("Hill Cross"));
    }

    /// The base pack's neighbourhood words, over many seeds: no name holds a
    /// word twice ("Hill Hill", "Cross Cross", "Green Green").
    #[test]
    fn no_name_repeats_a_word() {
        let p = pool(
            &["North", "Mill", "Green", "Hill", "Cross", "Quarry"],
            &["side", "field", " Cross", " Hill", " Green", " Quarter"],
        );
        let mut clashes = 0;
        for seed in 0..2000u64 {
            let mut rng = mandate_core::rng::keyed(seed, mandate_core::Stream::Misc, &[7]);
            for _ in 0..20 {
                let n = generate(&p, &mut rng);
                assert!(!repeats_a_word(&n), "seed {seed}: {n}");
                clashes += usize::from(n.is_empty());
            }
        }
        assert_eq!(clashes, 0);
        // The same stream gives the same names.
        let a: Vec<String> = {
            let mut r = mandate_core::rng::keyed(5, mandate_core::Stream::Misc, &[7]);
            (0..50).map(|_| generate(&p, &mut r)).collect()
        };
        let b: Vec<String> = {
            let mut r = mandate_core::rng::keyed(5, mandate_core::Stream::Misc, &[7]);
            (0..50).map(|_| generate(&p, &mut r)).collect()
        };
        assert_eq!(a, b);
    }

    /// Every pool of the base pack, over many seeds.
    #[test]
    fn no_name_of_the_base_pack_repeats_a_word() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let src = mandate_content::bundle::read_dir_sources(&dir).expect("the content");
        let content = mandate_content::load(&src).expect("the base pack").0;
        for (id, pool) in &content.name_pools {
            for seed in 0..500u64 {
                let mut rng = mandate_core::rng::keyed(seed, mandate_core::Stream::Misc, &[11]);
                for _ in 0..40 {
                    let n = generate(pool, &mut rng);
                    assert!(!repeats_a_word(&n), "{id}, seed {seed}: {n}");
                }
            }
        }
    }
}
