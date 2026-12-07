use std::collections::HashMap;
use std::hash::Hash;

pub mod template;

// Use this file to add helper functions and additional modules.
pub fn count_occurrences<I>(items: I) -> HashMap<I::Item, u64>
where
    I: IntoIterator,
    I::Item: Eq + Hash,
{
    let mut counts = HashMap::new();
    for item in items {
        let count = counts.entry(item).or_insert(0);
        *count += 1;
    }
    counts
}
