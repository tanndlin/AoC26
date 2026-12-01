//! Puzzle inputs live in `inputs/dayNN.txt` (gitignored).

use std::io;
use std::path::PathBuf;

/// Where the input for `day` is expected, regardless of the current directory.
pub fn path(day: u32) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"))
}

/// Reads the input for `day`, normalizing CRLF line endings to LF.
pub fn load(day: u32) -> io::Result<String> {
    std::fs::read_to_string(path(day)).map(|s| s.replace("\r\n", "\n"))
}
