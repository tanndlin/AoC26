use std::{collections::HashMap, hash::Hash};

pub fn count_items<T: Eq + Hash>(items: impl Iterator<Item = T>) -> HashMap<T, u64> {
    let mut counts = HashMap::new();
    for n in items {
        *counts.entry(n).or_default() += 1;
    }

    counts
}
