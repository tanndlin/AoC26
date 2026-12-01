//! Day 1
//! https://adventofcode.com/2026/day/1

use std::cmp::Reverse;

use crate::util::count_items;

pub fn part1(input: &str) -> u64 {
    let counts = count_items(parse_input(input));

    let mut sorted = counts.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|a| Reverse(a.1));

    sorted.iter().take(3).map(|c| c.0).product()
}

pub fn part2(input: &str) -> u64 {
    let counts = count_items(parse_input(input));

    let mut sorted = counts.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|a| a.1);

    sorted.iter().take(3).map(|c| c.0).product()
}

/// Splits by lines and parses each to u64
fn parse_input(input: &str) -> impl Iterator<Item = u64> {
    input.split_ascii_whitespace().map(|l| l.parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 186276);
    }

    #[test]
    #[ignore = "fill in EXAMPLE_2 and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 193050);
    }
}
