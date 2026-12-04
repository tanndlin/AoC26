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
    let _ = input;
    todo!()
}

struct Barcode {
    codes: Vec<Option<Code>>,
}
impl Barcode {
    fn cheapest(&self) -> u64 {
        let mut cur = vec![Code::Red];
        while !self.created_from(&cur) {
            let mut index = cur.len() - 1;
            loop {
                let last = cur[index];
                if last == Code::Violet {
                    cur[index] = Code::Red;
                    if index == 0 {
                        cur.insert(0, Code::Red);
                        break;
                    } else {
                        index -= 1;
                    }
                } else {
                    cur[index] = cur[index].next();
                    break;
                }
            }
        }
        cur.len() as u64
    }

    fn created_from(&self, cur: &[Code]) -> bool {
        let mut built = vec![];
        while built.len() < self.codes.len() {
            built.extend(cur.iter().map(|&c| Some(c)));
        }

        for (a, b) in built.iter().zip(&self.codes) {
            if let Some(b) = b {
                if a.unwrap() != *b {
                    return false;
                }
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
impl Code {
    fn next(&self) -> Self {
        match self {
            Code::Red => Code::Orange,
            Code::Orange => Code::Yellow,
            Code::Yellow => Code::Green,
            Code::Green => Code::Blue,
            Code::Blue => Code::Violet,
            Code::Violet => panic!(),
        }
    }
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut codes = vec![];
        for c in s.chars() {
            codes.push(Code::try_from(c).map_or_default(|c| Some(c)));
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
