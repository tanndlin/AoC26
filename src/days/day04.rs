//! Day 4
//! https://adventofcode.com/2026/day/4

use std::str::FromStr;

pub fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(|l| l.parse::<Barcode>().unwrap())
        .map(|b| b.cheapest())
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let joined = input.lines().collect::<String>();
    joined.parse::<Barcode>().unwrap().cheapest()
}

struct Barcode {
    codes: Vec<Option<Code>>,
}
impl Barcode {
    fn cheapest(&self) -> u64 {
        (1..=self.codes.len())
            .find(|&len| self.is_possible_period(len))
            .unwrap_or(0) as u64 // only hit on empty input
    }

    fn is_possible_period(&self, length: usize) -> bool {
        (0..length).all(|start| {
            let mut known = self.codes.iter().skip(start).step_by(length).flatten();
            match known.next() {
                Some(first) => known.all(|c| c == first),
                None => true,
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Code {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let codes = s.chars().map(|c| Code::try_from(c).ok()).collect();
        Ok(Self { codes })
    }
}

impl TryFrom<char> for Code {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Code::Red),
            'o' => Ok(Code::Orange),
            'y' => Ok(Code::Yellow),
            'g' => Ok(Code::Green),
            'b' => Ok(Code::Blue),
            'v' => Ok(Code::Violet),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }
}
