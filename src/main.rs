use std::panic;
use std::process::ExitCode;
use std::time::Instant;

use aoc26::{days, input};
use clap::{Parser, Subcommand};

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
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::New { day }) => match scaffold::run(day) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        None => run_days(cli.days, cli.copy),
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

    // Silence the panic message for `todo!()`; keep it for everything else.
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if !is_todo(info.payload()) {
            default_hook(info);
        }
    }));

    let mut latest = None;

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
                continue;
            }
        };

        for (i, solve) in parts.iter().enumerate() {
            let start = Instant::now();
            let answer = match panic::catch_unwind(|| solve(&input)) {
                Ok(answer) => answer,
                Err(payload) if is_todo(&*payload) => {
                    println!("day {day:02} part {}: todo", i + 1);
                    continue;
                }
                Err(payload) => panic::resume_unwind(payload),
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

/// Whether a panic payload came from `todo!()` ("not yet implemented").
fn is_todo(payload: &(dyn std::any::Any + Send)) -> bool {
    let msg = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    msg.is_some_and(|m| m.starts_with("not yet implemented"))
}
