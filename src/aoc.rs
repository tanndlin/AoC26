//! Talks to adventofcode.com: downloads inputs and submits answers.
//!
//! Follows the site's automation rules: inputs are cached in `inputs/`, nothing is
//! requested before a puzzle unlocks, every request carries a User-Agent with
//! contact info, and an answer is never sent twice.

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aoc26::input;

pub const YEAR: i64 = 2026;
const USER_AGENT: &str = "github.com/tanndlin/AoC26 (ureq)";

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn load_or_fetch(day: u32) -> Result<String> {
    match input::load(day) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            fetch_input(day)?;
            Ok(input::load(day)?)
        }
        Err(e) => Err(format!("can't read {}: {e}", input::path(day).display()).into()),
    }
}

pub fn fetch_input(day: u32) -> Result<()> {
    let path = input::path(day);
    if path.exists() {
        println!("{} already exists", path.display());
        return Ok(());
    }
    ensure_unlocked(day)?;
    let session = session()?;

    println!("day {day:02}: downloading input");
    let url = format!("https://adventofcode.com/{YEAR}/day/{day}/input");
    let body = ureq::get(&url)
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", USER_AGENT)
        .call()
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|e| match e {
            ureq::Error::StatusCode(400) => {
                "the site rejected the session cookie; log in again and update .session".to_string()
            }
            ureq::Error::StatusCode(404) => format!("day {day} isn't available yet"),
            e => format!("couldn't download input: {e}"),
        })?;

    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, body)?;
    println!("saved {}", path.display());
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Correct,
    TooHigh,
    TooLow,
    Wrong,
}

impl Verdict {
    fn token(self) -> &'static str {
        match self {
            Verdict::Correct => "correct",
            Verdict::TooHigh => "too_high",
            Verdict::TooLow => "too_low",
            Verdict::Wrong => "wrong",
        }
    }

    fn from_token(s: &str) -> Option<Self> {
        [Self::Correct, Self::TooHigh, Self::TooLow, Self::Wrong]
            .into_iter()
            .find(|v| v.token() == s)
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Verdict::Correct => "correct",
            Verdict::TooHigh => "too high",
            Verdict::TooLow => "too low",
            Verdict::Wrong => "wrong",
        })
    }
}

pub enum Outcome {
    Answered(Verdict),
    AlreadyKnown(String),
    RateLimited(String),
    WrongLevel,
}

/// Submits `answer` unless the local log shows it's already decided: a correct answer
/// is on record, this exact answer was sent before, or an earlier "too high" / "too
/// low" rules it out.
pub fn submit(day: u32, part: u8, answer: &str) -> Result<Outcome> {
    let answer = answer.trim();
    if answer.is_empty() {
        return Err("refusing to submit an empty answer".into());
    }
    ensure_unlocked(day)?;

    let log = SubmissionLog::load()?;
    if let Some(reason) = log.rules_out(day, part, answer) {
        return Ok(Outcome::AlreadyKnown(reason));
    }

    let session = session()?;
    let url = format!("https://adventofcode.com/{YEAR}/day/{day}/answer");
    let level = part.to_string();
    let html = ureq::post(&url)
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", USER_AGENT)
        .send_form([("level", level.as_str()), ("answer", answer)])
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|e| format!("couldn't submit answer: {e}"))?;

    let text = article_text(&html);
    let outcome = if text.contains("That's the right answer") {
        Outcome::Answered(Verdict::Correct)
    } else if text.contains("That's not the right answer") {
        Outcome::Answered(if text.contains("too high") {
            Verdict::TooHigh
        } else if text.contains("too low") {
            Verdict::TooLow
        } else {
            Verdict::Wrong
        })
    } else if text.contains("You gave an answer too recently") {
        Outcome::RateLimited(text)
    } else if text.contains("You don't seem to be solving the right level") {
        Outcome::WrongLevel
    } else {
        return Err(format!("unrecognized response from the site:\n{text}").into());
    };

    if let Outcome::Answered(verdict) = outcome {
        SubmissionLog::append(day, part, verdict, answer)?;
    }
    Ok(outcome)
}

struct Submission {
    day: u32,
    part: u8,
    verdict: Verdict,
    answer: String,
}

struct SubmissionLog(Vec<Submission>);

impl SubmissionLog {
    fn path() -> PathBuf {
        input::path(1).with_file_name("submissions.txt")
    }

    fn load() -> Result<Self> {
        let text = match fs::read_to_string(Self::path()) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        let entries = text
            .lines()
            .filter_map(|line| {
                let mut f = line.splitn(4, ' ');
                Some(Submission {
                    day: f.next()?.parse().ok()?,
                    part: f.next()?.parse().ok()?,
                    verdict: Verdict::from_token(f.next()?)?,
                    answer: f.next()?.to_string(),
                })
            })
            .collect();
        Ok(Self(entries))
    }

    fn append(day: u32, part: u8, verdict: Verdict, answer: &str) -> Result<()> {
        use io::Write;
        let path = Self::path();
        fs::create_dir_all(path.parent().unwrap())?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        writeln!(file, "{day:02} {part} {} {answer}", verdict.token())?;
        Ok(())
    }

    fn rules_out(&self, day: u32, part: u8, answer: &str) -> Option<String> {
        let past: Vec<_> = self
            .0
            .iter()
            .filter(|s| s.day == day && s.part == part)
            .collect();

        if let Some(s) = past.iter().find(|s| s.verdict == Verdict::Correct) {
            return Some(if s.answer == answer {
                format!("already accepted: {answer}")
            } else {
                format!(
                    "already solved with {}, which differs from {answer}",
                    s.answer
                )
            });
        }
        if let Some(s) = past.iter().find(|s| s.answer == answer) {
            return Some(format!("{answer} was already submitted: {}", s.verdict));
        }

        let n: i128 = answer.parse().ok()?;
        past.iter().find_map(|s| {
            let prev: i128 = s.answer.parse().ok()?;
            match s.verdict {
                Verdict::TooHigh if n >= prev => Some(format!("{answer} is too high ({prev} was)")),
                Verdict::TooLow if n <= prev => Some(format!("{answer} is too low ({prev} was)")),
                _ => None,
            }
        })
    }
}

/// Reads the session cookie from `AOC_SESSION`, or else from `.session` in the repo root.
fn session() -> Result<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".session");
    let raw = std::env::var("AOC_SESSION")
        .or_else(|_| fs::read_to_string(&path))
        .map_err(|_| {
            format!(
                "no session cookie: set AOC_SESSION or put the `session` cookie from \
                 adventofcode.com in {}",
                path.display()
            )
        })?;
    let token = raw.trim();
    let token = token.strip_prefix("session=").unwrap_or(token);
    if token.is_empty() {
        return Err(format!("{} is empty", path.display()).into());
    }
    Ok(token.to_string())
}

/// Puzzles unlock at midnight US Eastern (UTC-5) on December `day`.
fn ensure_unlocked(day: u32) -> Result<()> {
    let unlock = (days_from_civil(YEAR, 12, day as i64) * 86_400 + 5 * 3600) as u64;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    if now < unlock {
        let wait = Duration::from_secs(unlock - now);
        let (h, m, s) = (
            wait.as_secs() / 3600,
            wait.as_secs() / 60 % 60,
            wait.as_secs() % 60,
        );
        return Err(format!("day {day} unlocks in {h}h {m:02}m {s:02}s").into());
    }
    Ok(())
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn article_text(html: &str) -> String {
    let body = html
        .split_once("<article")
        .and_then(|(_, rest)| rest.split_once("</article>"))
        .map_or(html, |(inner, _)| inner);
    let mut text = String::new();
    let mut in_tag = true;
    for c in body.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2026, 12, 1), 20_788);
    }

    #[test]
    fn strips_article_markup() {
        let html = "<html><main><article><p>That's not the right answer; \
                    your answer is <em>too high</em>.</p></article></main></html>";
        assert_eq!(
            article_text(html),
            "That's not the right answer; your answer is too high."
        );
    }

    #[test]
    fn log_rules_out_known_answers() {
        let log = SubmissionLog(vec![
            Submission {
                day: 3,
                part: 1,
                verdict: Verdict::TooHigh,
                answer: "500".into(),
            },
            Submission {
                day: 3,
                part: 1,
                verdict: Verdict::TooLow,
                answer: "100".into(),
            },
            Submission {
                day: 3,
                part: 2,
                verdict: Verdict::Correct,
                answer: "42".into(),
            },
        ]);
        assert!(log.rules_out(3, 1, "500").is_some());
        assert!(log.rules_out(3, 1, "600").is_some());
        assert!(log.rules_out(3, 1, "50").is_some());
        assert!(log.rules_out(3, 1, "250").is_none());
        assert!(log.rules_out(3, 2, "42").is_some());
        assert!(log.rules_out(3, 2, "43").is_some());
        assert!(log.rules_out(4, 1, "1").is_none());
    }
}
