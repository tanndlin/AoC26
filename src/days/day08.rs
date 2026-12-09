//! Day 8
//! https://adventofcode.com/2026/day/8

#[derive(Debug, PartialEq)]
struct Puzzle<'a> {
    seed: &'a str,
    start: usize,
    len: usize,
}

pub fn part1(input: &str) -> String {
    let puzzle = parse(input);

    let mut n = 0;
    let mut ret = puzzle.seed.to_string();

    let target_len = puzzle.start + puzzle.len;

    while ret.len() < target_len {
        n += 1;
        let front = ret[n - 1..n - 1 + n].to_string();
        for c in front.chars().rev() {
            ret.push(c);
        }
    }

    ret[puzzle.start - 1..target_len - 1].to_string()
}

pub fn part2(input: &str) -> u64 {
    let _puzzle = parse(input);
    todo!()
}

fn parse(input: &str) -> Puzzle<'_> {
    let mut values = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1.trim());
    let mut next = || values.next().unwrap();
    Puzzle {
        seed: next(),
        start: next().parse().unwrap(),
        len: next().parse().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    fn parses_example() {
        assert_eq!(
            parse(EXAMPLE_1),
            Puzzle {
                seed: "abcde",
                start: 60,
                len: 8,
            }
        );
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), "dceacbed");
    }

    #[test]
    #[ignore = "fill in EXAMPLE_2 and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 0);
    }
}
