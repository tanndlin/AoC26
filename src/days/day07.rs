//! Day 7
//! https://adventofcode.com/2026/day/7

use nalgebra::DMatrix;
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

pub fn part2(input: &str) -> String {
    solve(&parse(input))["X"].to_string()
}

/// Solves as system of equations
fn solve<'a>(facts: &[(&'a str, Fact<'a>)]) -> HashMap<&'a str, Pos> {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for (name, fact) in facts {
        let others = match *fact {
            Fact::At(_) => vec![],
            Fact::Offset(_, other) => vec![other],
            Fact::Between(a, b) => vec![a, b],
        };
        for n in [*name].into_iter().chain(others) {
            let next = ids.len();
            ids.entry(n).or_insert(next);
        }
    }

    let mut a = DMatrix::<f64>::zeros(facts.len(), ids.len());
    let mut b = DMatrix::<f64>::zeros(facts.len(), 2);
    for (row, (name, fact)) in facts.iter().enumerate() {
        match *fact {
            Fact::At(p) => {
                a[(row, ids[name])] += 1.0;
                b[(row, 0)] = p.x as f64;
                b[(row, 1)] = p.y as f64;
            }
            Fact::Offset(d, other) => {
                a[(row, ids[name])] += 1.0;
                a[(row, ids[other])] -= 1.0;
                b[(row, 0)] = d.x as f64;
                b[(row, 1)] = d.y as f64;
            }
            Fact::Between(p, q) => {
                a[(row, ids[name])] += 2.0;
                a[(row, ids[p])] -= 1.0;
                a[(row, ids[q])] -= 1.0;
            }
        }
    }

    let x = a.svd(true, true).solve(&b, 1e-9).unwrap();
    ids.into_iter()
        .map(|(name, i)| {
            (
                name,
                Pos::new(x[(i, 0)].round() as i32, x[(i, 1)].round() as i32),
            )
        })
        .collect()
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
}
