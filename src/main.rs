use std::process::ExitCode;
use std::time::Instant;

use aoc26::{days, input};

mod scaffold;

const USAGE: &str = "\
usage:
  aoc26            run every registered day
  aoc26 N [N...]   run the given days
  aoc26 new N      create src/days/dayNN.rs from the template";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.first().map(String::as_str) == Some("new") {
        let Some(Ok(day)) = args.get(1).map(|a| a.parse::<u32>()) else {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        };
        return match scaffold::run(day) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let ids: Vec<u32> = if args.is_empty() {
        let mut all = days::ALL.to_vec();
        all.sort_unstable();
        all
    } else {
        match args.iter().map(|a| a.parse()).collect() {
            Ok(ids) => ids,
            Err(_) => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    };

    if ids.is_empty() {
        eprintln!("no days registered yet; try `cargo run -- new 1`");
        return ExitCode::FAILURE;
    }

    for day in ids {
        let Some(parts) = days::get(day) else {
            eprintln!("day {day:02}: not registered (try `cargo run -- new {day}`)");
            return ExitCode::FAILURE;
        };

        let input = match input::load(day) {
            Ok(s) => s,
            Err(e) => {
                eprintln!(
                    "day {day:02}: can't read {}: {e}",
                    input::path(day).display()
                );
                return ExitCode::FAILURE;
            }
        };

        for (i, solve) in parts.iter().enumerate() {
            let start = Instant::now();
            let answer = solve(&input);
            println!(
                "day {day:02} part {}: {answer:<20} {:?}",
                i + 1,
                start.elapsed()
            );
        }
    }

    ExitCode::SUCCESS
}
