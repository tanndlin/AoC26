//! Day 3
//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

use crate::util::{Line, Pos, positions_of};

pub fn part1(input: &str) -> u64 {
    count_squares(&positions_of(input, '#'), |a, b| a.y == b.y && b.x > a.x)
}

pub fn part2(input: &str) -> u64 {
    // Squares are 4 way rotationaly symetric
    count_squares(&positions_of(input, '#'), |a, b| a != b) / 4
}

fn count_squares(trees: &HashSet<Pos>, keep: impl Fn(Pos, Pos) -> bool) -> u64 {
    let mut total = 0;
    for &a in trees {
        for &b in trees {
            if keep(a, b) && completes_square(trees, a, b) {
                total += 1;
            }
        }
    }

    total
}

fn completes_square(trees: &HashSet<Pos>, a: Pos, b: Pos) -> bool {
    let ab = Line::new(a, b);
    let c = ab.rotate_ccw().b;
    let d = c + ab.dir_vector();
    trees.contains(&c) && trees.contains(&d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 5);
    }
}
