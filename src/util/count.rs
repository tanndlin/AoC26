use std::{collections::HashMap, hash::Hash};

pub struct ItemCount<T> {
    pub item: T,
    pub count: u64,
}

/// Counts how many times each distinct item occurs. Build one with `collect()`.
pub struct Counter<T> {
    counts: HashMap<T, u64>,
}

impl<T: Eq + Hash> FromIterator<T> for Counter<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut counts = HashMap::new();
        for item in iter {
            *counts.entry(item).or_default() += 1;
        }

        Self { counts }
    }
}

impl<T: Eq + Hash + Ord> Counter<T> {
    /// Items sorted by count, most common first; ties broken by item.
    pub fn most_common(self) -> Vec<ItemCount<T>> {
        let mut items: Vec<_> = self.into_iter().collect();
        items.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.item.cmp(&b.item)));
        items
    }

    pub fn count(&self, item: &T) -> u64 {
        *self.counts.get(item).unwrap_or(&0)
    }
}

impl<T> IntoIterator for Counter<T> {
    type Item = ItemCount<T>;
    type IntoIter =
        std::iter::Map<std::collections::hash_map::IntoIter<T, u64>, fn((T, u64)) -> ItemCount<T>>;

    /// Yields every item with its count, in no particular order.
    fn into_iter(self) -> Self::IntoIter {
        self.counts
            .into_iter()
            .map(|(item, count)| ItemCount { item, count })
    }
}

impl<T> From<Counter<T>> for HashMap<T, u64> {
    fn from(value: Counter<T>) -> Self {
        value.counts
    }
}
