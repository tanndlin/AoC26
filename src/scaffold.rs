//! `aoc26 new N`: creates `src/days/dayNN.rs` from a template and registers it.

use std::fs;
use std::io;
use std::path::Path;

const MARKER: &str = "// @next-day";

const TEMPLATE: &str = r#"//! Day {DAY}
//! https://adventofcode.com/2026/day/{DAY}

pub fn part1(input: &str) -> u64 {
    let _ = input;
    todo!()
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example from the part 1 description. Paste it right after the `\`.
    const EXAMPLE_1: &str = "\
";

    /// Example from the part 2 description. Usually the same as part 1; if it
    /// differs, replace this with its own string literal.
    const EXAMPLE_2: &str = EXAMPLE_1;

    #[test]
    #[ignore = "fill in EXAMPLE_1 and the expected answer"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 0);
    }

    #[test]
    #[ignore = "fill in EXAMPLE_2 and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 0);
    }
}
"#;

pub fn run(day: u32) -> io::Result<()> {
    let days = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("days");
    let name = format!("day{day:02}");
    let file = days.join(format!("{name}.rs"));

    if file.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{} already exists", file.display()),
        ));
    }

    let registry = days.join("mod.rs");
    let src = fs::read_to_string(&registry)?;
    if !src.contains(MARKER) {
        return Err(io::Error::other(format!(
            "marker `{MARKER}` not found in {}",
            registry.display()
        )));
    }

    fs::write(&file, TEMPLATE.replace("{DAY}", &day.to_string()))?;
    fs::write(
        &registry,
        src.replacen(MARKER, &format!("{day} => {name},\n    {MARKER}"), 1),
    )?;

    println!("created {}", file.display());
    println!("its input downloads on the first run (or `cargo run -- fetch {day}`)");
    Ok(())
}
