//! Stable sorting compiled once (the engine's download size).
//!
//! `slice::sort_by` and its relatives compile a whole driftsort, about 5 KB of
//! WASM, for every element type and comparator: about 150 of them were 0.8 MB of
//! the engine (`docs/development/TEST_STRATEGY.md`, "Engine download size").
//! [`StableSort`] sorts the same way with one compiled sort behind `dyn`, so a
//! call site adds only its comparator.
//!
//! The order is the one the standard library's stable sorts give: a stable sort
//! by a total order has exactly one result (equal elements keep their order), so
//! no outcome moves (DEC-041). Short slices are sorted in place by insertion;
//! longer ones by a merge sort over indices, then permuted in place.

use core::cmp::Ordering;

/// Below this length a slice is sorted by insertion, in place, with no allocation.
const INSERTION_MAX: usize = 20;

/// Stable sorts with the standard library's results and one compiled copy.
pub trait StableSort<T> {
    /// As `slice::sort`.
    fn stable_sort(&mut self)
    where
        T: Ord;
    /// As `slice::sort_by`.
    fn stable_sort_by<F: FnMut(&T, &T) -> Ordering>(&mut self, compare: F);
    /// As `slice::sort_by_key`.
    fn stable_sort_by_key<K: Ord, F: FnMut(&T) -> K>(&mut self, key: F);
}

impl<T> StableSort<T> for [T] {
    #[inline]
    fn stable_sort(&mut self)
    where
        T: Ord,
    {
        sort_by_less(self, T::lt);
    }

    #[inline]
    fn stable_sort_by<F: FnMut(&T, &T) -> Ordering>(&mut self, mut compare: F) {
        sort_by_less(self, |a, b| compare(a, b) == Ordering::Less);
    }

    #[inline]
    fn stable_sort_by_key<K: Ord, F: FnMut(&T) -> K>(&mut self, mut key: F) {
        sort_by_less(self, |a, b| key(a).lt(&key(b)));
    }
}

/// What the one sort needs of a slice: compare and swap two positions.
trait Positions {
    fn less(&mut self, a: usize, b: usize) -> bool;
    fn swap(&mut self, a: usize, b: usize);
}

struct Slice<'a, T, F> {
    items: &'a mut [T],
    is_less: F,
}

impl<T, F: FnMut(&T, &T) -> bool> Positions for Slice<'_, T, F> {
    fn less(&mut self, a: usize, b: usize) -> bool {
        (self.is_less)(&self.items[a], &self.items[b])
    }
    fn swap(&mut self, a: usize, b: usize) {
        self.items.swap(a, b);
    }
}

#[inline]
fn sort_by_less<T, F: FnMut(&T, &T) -> bool>(items: &mut [T], is_less: F) {
    let len = items.len();
    if len < 2 {
        return;
    }
    sort_positions(len, &mut Slice { items, is_less });
}

#[inline(never)]
fn sort_positions(len: usize, p: &mut dyn Positions) {
    if len <= INSERTION_MAX {
        for i in 1..len {
            let mut j = i;
            while j > 0 && p.less(j, j - 1) {
                p.swap(j, j - 1);
                j -= 1;
            }
        }
        return;
    }
    let order = merge_order(len, p);
    permute(&order, p);
}

/// The stable sorted order of `0..len`: `order[i]` is the position of the
/// element that belongs at `i`. Runs of `INSERTION_MAX` are sorted by
/// insertion, then merged bottom-up; ties take the left run first.
fn merge_order(len: usize, p: &mut dyn Positions) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    for start in (0..len).step_by(INSERTION_MAX) {
        let end = (start + INSERTION_MAX).min(len);
        for i in start + 1..end {
            let x = order[i];
            let mut j = i;
            while j > start && p.less(x, order[j - 1]) {
                order[j] = order[j - 1];
                j -= 1;
            }
            order[j] = x;
        }
    }
    let mut buf = vec![0usize; len];
    let mut width = INSERTION_MAX;
    while width < len {
        let mut start = 0;
        while start < len {
            let mid = (start + width).min(len);
            let end = (start + 2 * width).min(len);
            let (mut l, mut r, mut k) = (start, mid, start);
            while l < mid && r < end {
                if p.less(order[r], order[l]) {
                    buf[k] = order[r];
                    r += 1;
                } else {
                    buf[k] = order[l];
                    l += 1;
                }
                k += 1;
            }
            buf[k..k + (mid - l)].copy_from_slice(&order[l..mid]);
            k += mid - l;
            buf[k..k + (end - r)].copy_from_slice(&order[r..end]);
            start = end;
        }
        core::mem::swap(&mut order, &mut buf);
        width *= 2;
    }
    order
}

/// Moves the element at `order[i]` to `i` for every `i`, one cycle at a time.
fn permute(order: &[usize], p: &mut dyn Positions) {
    let mut placed = vec![false; order.len()];
    for start in 0..order.len() {
        if placed[start] {
            continue;
        }
        let mut at = start;
        loop {
            placed[at] = true;
            let from = order[at];
            if from == start {
                break;
            }
            p.swap(at, from);
            at = from;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic generator (no RNG stream needed for a sort test).
    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *seed >> 33
    }

    #[test]
    #[allow(clippy::unnecessary_sort_by)] // `sort_by` itself is what is compared
    fn matches_the_standard_stable_sort() {
        let mut seed = 7;
        for len in (0..70).chain([127, 128, 129, 500, 1000, 4097]) {
            for keys in [2, 5, 1000] {
                // (key, original position): ties must keep their order.
                let v: Vec<(u64, usize)> = (0..len).map(|i| (lcg(&mut seed) % keys, i)).collect();
                let mut ours = v.clone();
                let mut theirs = v.clone();
                ours.stable_sort_by_key(|x| x.0);
                theirs.sort_by_key(|x| x.0);
                assert_eq!(ours, theirs, "len {len}, keys {keys}");
                let mut ours = v.clone();
                let mut theirs = v.clone();
                ours.stable_sort_by(|a, b| b.0.cmp(&a.0));
                theirs.sort_by(|a, b| b.0.cmp(&a.0));
                assert_eq!(ours, theirs, "len {len}, keys {keys}, descending");
                let mut ours = v.clone();
                let mut theirs = v;
                ours.stable_sort();
                theirs.sort();
                assert_eq!(ours, theirs, "len {len}, keys {keys}, whole");
            }
        }
    }

    #[test]
    fn sorts_owned_values_in_place() {
        let mut v: Vec<String> = ["pear", "fig", "apple", "fig", "kiwi"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut long: Vec<String> = (0..50).rev().map(|i| format!("{:03}", i % 17)).collect();
        let mut expected = long.clone();
        expected.sort();
        v.stable_sort();
        long.stable_sort();
        assert_eq!(v, ["apple", "fig", "fig", "kiwi", "pear"]);
        assert_eq!(long, expected);
    }
}
