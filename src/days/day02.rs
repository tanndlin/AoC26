//! Day 2
//! https://adventofcode.com/2026/day/2

use crate::util::Counter;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn dist_to(cur_pos: u64, c: char) -> u64 {
    let mut dist = 0;
    if c == COLORS[(cur_pos + dist) as usize % 6] {
        dist += 1;
    }

    while c != COLORS[(cur_pos + dist) as usize % 6] {
        dist += 1;
    }

    dist
}

pub fn part1(input: &str) -> u64 {
    let mut dist = 0;
    for c in input.chars().filter(|c| c.is_alphabetic()) {
        let cur_dist = dist_to(dist, c);
        dist += cur_dist;
    }

    dist
}

pub fn part2(input: &str) -> u64 {
    let counter: Counter<_> = input.chars().collect();
    let mut dist = 6 * counter.count(&'r');
    for (i, c) in COLORS.iter().enumerate().skip(1).rev() {
        let count = counter.count(c);
        if count > 0 {
            dist += (i as u64 + 6 - dist % 6) % 6;
            dist += 6 * (count - 1); // first one already counted for
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
roygbv";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = "\
roygbvroygbvroygbv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 11);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 103);
    }
}
