//! Ordered maps and sets built by insertion (the engine's download size).
//!
//! `collect::<BTreeMap<_, _>>()` sorts its input first (a whole driftsort,
//! about 5 KB of WASM, compiled for each iterator type) and then bulk-builds
//! the tree. [`CollectBTree`] inserts the items one by one instead: the same
//! map, since a `BTreeMap` has one order and, as with `collect`, the last value
//! of equal keys stays (DEC-041).

use std::collections::{BTreeMap, BTreeSet};

/// `collect` into a `BTreeMap` or `BTreeSet` without a sort per call site.
pub trait CollectBTree: Iterator + Sized {
    /// As `collect::<BTreeMap<K, V>>()`: the last value of equal keys stays.
    fn collect_map<K: Ord, V>(self) -> BTreeMap<K, V>
    where
        Self: Iterator<Item = (K, V)>,
    {
        let mut map = BTreeMap::new();
        self.for_each(|(k, v)| {
            map.insert(k, v);
        });
        map
    }

    /// As `collect::<BTreeSet<T>>()`.
    fn collect_set<T: Ord>(self) -> BTreeSet<T>
    where
        Self: Iterator<Item = T>,
    {
        let mut set = BTreeSet::new();
        self.for_each(|t| {
            set.insert(t);
        });
        set
    }
}

impl<I: Iterator> CollectBTree for I {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_as_collect() {
        let pairs = [(3, "c"), (1, "a"), (3, "z"), (2, "b"), (1, "y")];
        let ours = pairs.iter().copied().collect_map();
        let theirs: BTreeMap<_, _> = pairs.iter().copied().collect();
        assert_eq!(ours, theirs);
        assert_eq!(ours[&3], "z");
        let ours = pairs.iter().map(|p| p.0).collect_set();
        let theirs: BTreeSet<_> = pairs.iter().map(|p| p.0).collect();
        assert_eq!(ours, theirs);
    }
}
