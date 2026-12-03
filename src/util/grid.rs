use std::collections::HashSet;

use crate::util::Pos;

pub fn grid_cells(input: &str) -> impl Iterator<Item = (Pos, char)> + '_ {
    input.lines().enumerate().flat_map(|(y, line)| {
        line.chars()
            .enumerate()
            .map(move |(x, c)| (Pos::from((x, y)), c))
    })
}

pub fn positions_of(input: &str, target: char) -> HashSet<Pos> {
    grid_cells(input)
        .filter(|&(_, c)| c == target)
        .map(|(p, _)| p)
        .collect()
}
