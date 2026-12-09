//! Registry of days. `cargo run -- new N` creates `dayNN.rs` and registers it
//! below. Each day exposes `part1` and `part2`, taking `&str` and returning
//! anything that implements `Display`.

macro_rules! days {
    ($($n:literal => $m:ident),* $(,)?) => {
        $(pub mod $m;)*

        /// All registered day numbers.
        pub const ALL: &[u32] = &[$($n),*];

        /// A solver for one part, with its answer rendered as a string.
        pub type Solver = fn(&str) -> String;

        /// The `[part1, part2]` solvers for day `n`.
        pub fn get(n: u32) -> Option<[Solver; 2]> {
            match n {
                $($n => Some([
                    |input| $m::part1(input).to_string(),
                    |input| $m::part2(input).to_string(),
                ]),)*
                _ => None,
            }
        }
    };
}

days! {
    1 => day01,
    2 => day02,
    3 => day03,
    4 => day04,
    5 => day05,
    6 => day06,
    7 => day07,
    8 => day08,
    // @next-day (scaffolding inserts above this line)
}
