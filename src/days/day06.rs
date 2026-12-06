//! Day 6
//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, VecDeque};

pub fn part1(input: &str) -> u64 {
    let mut adj: HashMap<_, _> = input
        .lines()
        .map(|l| {
            let (a, rest) = l.split_once("-").unwrap();
            let a = a.parse::<u64>().unwrap();
            let connections: Vec<_> = rest.split(",").map(|s| s.parse::<u64>().unwrap()).collect();

            (a, connections)
        })
        .collect();

    for (a, connections) in adj.clone().iter() {
        for b in connections {
            let entry = adj.entry(*b).or_default();
            if !entry.contains(a) {
                entry.push(*a);
            }
        }
    }

    let mut dist: HashMap<u64, u64> = HashMap::new();
    let mut queue = VecDeque::new();
    for (&a, connections) in &adj {
        if connections.len() != 4 {
            dist.insert(a, 0);
            queue.push_back(a);
        }
    }

    let mut last = queue[0];
    while let Some(a) = queue.pop_front() {
        last = a;
        for &b in &adj[&a] {
            if !dist.contains_key(&b) {
                dist.insert(b, dist[&a] + 1);
                queue.push_back(b);
            }
        }
    }

    last
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 6);
    }

    #[test]
    #[ignore = "fill in EXAMPLE_2 and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 0);
    }
}
