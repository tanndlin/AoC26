//! Day 5
//! https://adventofcode.com/2026/day/5

use std::collections::HashSet;

use itertools::Itertools;

pub fn part1(input: &str) -> u64 {
    let actions = parse(input);
    (1..=3)
        .flat_map(|n| std::iter::repeat_n(actions.iter(), n).multi_cartesian_product())
        .map(simulate)
        .collect::<HashSet<_>>()
        .iter()
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let actions = parse(input);
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    while let Some(cur) = frontier.pop() {
        for action in &actions {
            let next = press(cur, action);
            if next < 10_000 && seen.insert(next) {
                frontier.push(next);
            }
        }
    }

    seen.iter().sum()
}

fn simulate<'a>(actions: impl IntoIterator<Item = &'a Action>) -> u64 {
    actions.into_iter().fold(0, press)
}

fn press(cur: u64, action: &Action) -> u64 {
    match *action {
        Action::Append(a) => format!("{cur}{a}").parse().unwrap(),
        Action::Mult(n) => cur * n,
        Action::Div(n) => cur / n,
        Action::Replace(a, b) => cur
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Action::Octal => format!("{cur:o}").parse().unwrap(),
        Action::Backspace => cur / 10,
    }
}

enum Action {
    Append(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl From<&str> for Action {
    fn from(s: &str) -> Self {
        let s = s.trim_start_matches('[').trim_end_matches(']');
        let num = |n: &str| n.parse().unwrap();
        match s {
            "oct" => Action::Octal,
            "bksp" => Action::Backspace,
            _ if s.starts_with('*') => Action::Mult(num(&s[1..])),
            _ if s.starts_with('/') => Action::Div(num(&s[1..])),
            _ => match s.split_once("->") {
                Some((a, b)) => Action::Replace(num(a), num(b)),
                None => Action::Append(num(s)),
            },
        }
    }
}

fn parse(input: &str) -> Vec<Action> {
    input.split_ascii_whitespace().map(Action::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 35332647);
    }
}
