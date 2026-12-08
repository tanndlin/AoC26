//! Day 7
//! https://adventofcode.com/2026/day/7

use std::collections::HashMap;

use crate::util::Pos;

#[derive(Debug, PartialEq)]
enum Fact<'a> {
    At(Pos),
    Offset(Pos, &'a str),
    Between(&'a str, &'a str),
}

pub fn part1(input: &str) -> String {
    let facts = parse(input);
    let mut locations: HashMap<String, Pos> = HashMap::new();

    while !locations.contains_key("SHOVEL") {
        for (key, fact) in &facts {
            if locations.contains_key(*key) {
                continue;
            }

            match fact {
                Fact::At(pos) => {
                    locations.insert(key.to_string(), *pos);
                }
                Fact::Offset(offset, other) => {
                    if let Some(&other_pos) = locations.get(*other) {
                        locations.insert(key.to_string(), other_pos + *offset);
                    }
                }
                Fact::Between(a, b) => {
                    if let Some(&pos_a) = locations.get(*a)
                        && let Some(&pos_b) = locations.get(*b)
                    {
                        let pos = (pos_a + pos_b) / 2;
                        locations.insert(key.to_string(), pos);
                    }
                }
            };
        }
    }

    locations["SHOVEL"].to_string()
}

pub fn part2(input: &str) -> u64 {
    let _facts = parse(input);
    todo!()
}

fn parse(input: &str) -> Vec<(&str, Fact<'_>)> {
    input
        .lines()
        .map(|line| {
            let (name, rest) = line.split_once(" is ").unwrap();
            let fact = if let Some(pos) = rest.strip_prefix("at ") {
                Fact::At(pos.parse().unwrap())
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").unwrap();
                Fact::Between(a, b)
            } else {
                let (delta, from) = rest.split_once(" from ").unwrap();
                Fact::Offset(delta.parse().unwrap(), from)
            };
            (name, fact)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    fn parses_each_statement() {
        let input =
            "RSGN is at 18679,16989\nKP is +145,-39 from SWSQBG\nCN is between WPF and QNSDKT";
        assert_eq!(
            parse(input),
            [
                ("RSGN", Fact::At(Pos::new(18679, 16989))),
                ("KP", Fact::Offset(Pos::new(145, -39), "SWSQBG")),
                ("CN", Fact::Between("WPF", "QNSDKT")),
            ]
        );
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), "10185,13797");
    }

    #[test]
    #[ignore = "fill in EXAMPLE_2 and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 0);
    }
}
