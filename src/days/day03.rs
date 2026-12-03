//! Day 3
//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

pub fn part1(input: &str) -> u64 {
    let trees = count_trees(input);
    let rows: Vec<_> = input.lines().collect();
    let height = rows.len();
    let width = rows[0].len();
    let mut total = 0;
    for x1 in 0..width {
        for y1 in 0..height {
            let mut offset = 1;
            loop {
                let opposite = Pos {
                    x: x1 + offset,
                    y: y1 + offset,
                };

                if opposite.x >= width || opposite.y >= height {
                    break;
                }

                let a = Pos { x: x1, y: y1 };
                let b = Pos {
                    x: opposite.x,
                    y: y1,
                };
                let c = Pos {
                    x: x1,
                    y: opposite.y,
                };
                let d = opposite;

                if trees.contains(&a)
                    && trees.contains(&b)
                    && trees.contains(&c)
                    && trees.contains(&d)
                {
                    total += 1;
                }

                offset += 1;
            }
        }
    }

    total
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    todo!()
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Pos {
    x: usize,
    y: usize,
}

fn count_trees(input: &str) -> HashSet<Pos> {
    let mut ret = HashSet::new();

    for (y, line) in input.split_ascii_whitespace().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                ret.insert(Pos { x, y });
            }
        }
    }

    ret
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
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 5);
    }

    #[test]
    #[ignore = "fill in EXAMPLE_2 and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 0);
    }
}
