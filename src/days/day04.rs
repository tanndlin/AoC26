//! Day 4
//! https://adventofcode.com/2026/day/4

use std::str::FromStr;

pub fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(|l| Barcode::from_str(l).unwrap())
        .map(|b| b.cheapest())
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let joined = input.lines().collect::<Vec<_>>().join("");
    Barcode::from_str(&joined).unwrap().cheapest()
}

struct Barcode {
    codes: Vec<Option<Code>>,
}
impl Barcode {
    fn cheapest(&self) -> u64 {
        for length in 1..self.codes.len() {
            if self.is_possible_period(length) {
                return length as u64;
            }
        }

        self.codes.len() as u64
    }

    fn is_possible_period(&self, length: usize) -> bool {
        for index in 0..length {
            // Make sure all of these postions are the same color
            let mut forced_color = None;
            let mut cur_index = index;
            while cur_index < self.codes.len() {
                if let Some(force) = forced_color {
                    if let Some(cur_color) = self.codes[cur_index]
                        && cur_color != force
                    {
                        return false;
                    }
                } else {
                    forced_color = self.codes[cur_index];
                }

                cur_index += length;
            }
        }

        true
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
        let mut codes = vec![];
        for c in s.chars() {
            codes.push(Code::try_from(c).ok())
        }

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
