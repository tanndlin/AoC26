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
    let mut cur_pos = 0;
    for c in input.chars().filter(|c| c.is_alphabetic()) {
        if c == COLORS[cur_pos % 6] {
            cur_pos += 1;
            dist += 1;
        }

        while c != COLORS[cur_pos % 6] {
            cur_pos += 1;
            dist += 1;
        }
    }

    dist
}

pub fn part2(input: &str) -> u64 {
    let counter: Counter<_> = input.chars().collect();
    let mut dist = 0;

    dist += 6 * counter.count(&'r');

    if counter.count(&'v') > 0 {
        dist += dist_to(dist, 'v');
        dist += 6 * (counter.count(&'v') - 1);
    }

    if counter.count(&'b') > 0 {
        dist += dist_to(dist, 'b');
        dist += 6 * (counter.count(&'b') - 1);
    }

    if counter.count(&'g') > 0 {
        dist += dist_to(dist, 'g');
        dist += 6 * (counter.count(&'g') - 1);
    }

    if counter.count(&'y') > 0 {
        dist += dist_to(dist, 'y');
        dist += 6 * (counter.count(&'y') - 1);
    }

    if counter.count(&'o') > 0 {
        dist += dist_to(dist, 'o');
        dist += 6 * (counter.count(&'o') - 1);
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
