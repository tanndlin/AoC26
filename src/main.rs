use std::panic;
use std::process::ExitCode;
use std::time::Instant;

use aoc26::days;
use clap::{Parser, Subcommand};

mod aoc;
mod scaffold;

/// Advent of Code 2026 solutions.
#[derive(Parser)]
#[command(args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Days to run (default: every registered day)
    days: Vec<u32>,

    /// Copy the last answer that ran to the clipboard
    #[arg(short, long)]
    copy: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Create src/days/dayNN.rs from the template
    New { day: u32 },
    /// Download a day's input into inputs/ (skipped if already there)
    Fetch {
        #[arg(value_parser = clap::value_parser!(u32).range(1..=25))]
        day: u32,
    },
    /// Submit an answer; without ANSWER, runs the part and submits its result
    Submit {
        #[arg(value_parser = clap::value_parser!(u32).range(1..=25))]
        day: u32,
        #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
        part: u8,
        answer: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(Command::New { day }) => scaffold::run(day).map_err(Into::into),
        Some(Command::Fetch { day }) => aoc::fetch_input(day),
        Some(Command::Submit { day, part, answer }) => return submit(day, part, answer),
        None => return run_days(cli.days, cli.copy),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn submit(day: u32, part: u8, answer: Option<String>) -> ExitCode {
    let answer = match answer {
        Some(a) => a,
        None => {
            let Some(parts) = days::get(day) else {
                eprintln!("day {day:02}: not registered (try `cargo run -- new {day}`)");
                return ExitCode::FAILURE;
            };
            let input = match aoc::load_or_fetch(day) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("day {day:02}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            install_todo_hook();
            let Some(answer) = solve(parts[part as usize - 1], &input) else {
                eprintln!("day {day:02} part {part}: still todo");
                return ExitCode::FAILURE;
            };
            answer
        }
    };

    println!("day {day:02} part {part}: submitting {answer}");
    match aoc::submit(day, part, &answer) {
        Ok(aoc::Outcome::Answered(aoc::Verdict::Correct)) => {
            println!("correct!");
            ExitCode::SUCCESS
        }
        Ok(aoc::Outcome::Answered(verdict)) => {
            println!("{verdict}");
            ExitCode::FAILURE
        }
        Ok(aoc::Outcome::AlreadyKnown(reason)) => {
            println!("not submitted: {reason}");
            ExitCode::FAILURE
        }
        Ok(aoc::Outcome::RateLimited(msg)) => {
            println!("rate limited: {msg}");
            ExitCode::FAILURE
        }
        Ok(aoc::Outcome::WrongLevel) => {
            println!("the site isn't expecting part {part} (already solved, or part 1 isn't done)");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Runs each day's parts in order. With `copy`, the last answer that came back
/// goes to the clipboard. A part that hits `todo!()` is reported and skipped; any other
/// panic is a real bug and propagates.
fn run_days(mut ids: Vec<u32>, copy: bool) -> ExitCode {
    if ids.is_empty() {
        ids = days::ALL.to_vec();
        ids.sort_unstable();
    }

    if ids.is_empty() {
        eprintln!("no days registered yet; try `cargo run -- new 1`");
        return ExitCode::FAILURE;
    }

    install_todo_hook();

    let mut latest = None;

    for day in ids {
        let Some(parts) = days::get(day) else {
            eprintln!("day {day:02}: not registered (try `cargo run -- new {day}`)");
            return ExitCode::FAILURE;
        };

        let input = match aoc::load_or_fetch(day) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("day {day:02}: {e}");
                continue;
            }
        };

        for (i, &part) in parts.iter().enumerate() {
            let start = Instant::now();
            let Some(answer) = solve(part, &input) else {
                println!("day {day:02} part {}: todo", i + 1);
                continue;
            };
            println!(
                "day {day:02} part {}: {answer:<20} {:?}",
                i + 1,
                start.elapsed()
            );
            latest = Some(answer);
        }
    }

    if let Some(answer) = latest.filter(|_| copy) {
        match arboard::Clipboard::new().and_then(|mut c| c.set_text(&answer)) {
            Ok(()) => println!("copied {answer} to clipboard"),
            Err(e) => eprintln!("warning: couldn't copy to clipboard: {e}"),
        }
    }

    ExitCode::SUCCESS
}

/// Silences the panic message for `todo!()` and keeps it for everything else.
fn install_todo_hook() {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if !is_todo(info.payload()) {
            default_hook(info);
        }
    }));
}

/// Runs one part; `None` if it hit `todo!()`. Any other panic propagates.
fn solve(part: days::Solver, input: &str) -> Option<String> {
    match panic::catch_unwind(|| part(input)) {
        Ok(answer) => Some(answer),
        Err(payload) if is_todo(&*payload) => None,
        Err(payload) => panic::resume_unwind(payload),
    }
}

/// Whether a panic payload came from `todo!()` ("not yet implemented").
fn is_todo(payload: &(dyn std::any::Any + Send)) -> bool {
    let msg = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    msg.is_some_and(|m| m.starts_with("not yet implemented"))
}
