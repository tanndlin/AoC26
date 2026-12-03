//! Day 3
//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

pub fn part1(input: &str) -> u64 {
    let trees = count_trees(input);

    let mut total = 0;
    for a in &trees {
        for b in &trees {
            if a.y != b.y || b.x <= a.x {
                continue;
            }
            if completes_square(&trees, *a, *b) {
                total += 1;
            }
        }
    }

    total
}

pub fn part2(input: &str) -> u64 {
    let trees = count_trees(input);

    let mut total = 0;
    for a in &trees {
        for b in &trees {
            if a == b {
                continue;
            }

            if completes_square(&trees, *a, *b) {
                total += 1;
            }
        }
    }

    // Squares are 4 way rotationaly symetric
    total / 4
}

fn completes_square(trees: &HashSet<Pos>, a: Pos, b: Pos) -> bool {
    let ab = Line { a, b };
    let c = ab.rotate_90_clockwise().b;
    let dir = ab.dir_vector();
    let d = Pos {
        x: c.x + dir.x,
        y: c.y + dir.y,
    };
    trees.contains(&c) && trees.contains(&d)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Pos {
    x: i32,
    y: i32,
}

struct Line {
    a: Pos,
    b: Pos,
}

impl Line {
    pub fn dir_vector(&self) -> Pos {
        Pos {
            x: self.b.x - self.a.x,
            y: self.b.y - self.a.y,
        }
    }

    /// Rotates about A
    pub fn rotate_90_clockwise(&self) -> Line {
        let dir = self.dir_vector();
        let rotated = Pos {
            x: dir.y,
            y: -dir.x,
        };
        let b = Pos {
            x: self.a.x + rotated.x,
            y: self.a.y + rotated.y,
        };

        Line { a: self.a, b }
    }
}

impl Pos {
    #[allow(dead_code)]
    pub fn dist_sq(&self, other: &Pos) -> i32 {
        (self.x - other.x).pow(2) + (self.y - other.y).pow(2)
    }
}

fn count_trees(input: &str) -> HashSet<Pos> {
    let mut ret = HashSet::new();

    for (y, line) in input.split_ascii_whitespace().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                ret.insert(Pos {
                    x: x as i32,
                    y: y as i32,
                });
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
