//! Day 6
//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, VecDeque, hash_map::Entry};

use itertools::Itertools;

type Adj = HashMap<u64, Vec<u64>>;
type Coord = (i64, i64);

pub fn part1(input: &str) -> u64 {
    let adj = parse(input);
    let border = adj.iter().filter(|(_, n)| n.len() != 4).map(|(&id, _)| id);
    let (&center, _) = bfs(border, &adj).iter().max_by_key(|&(_, &d)| d).unwrap();
    center
}

pub fn part2(input: &str) -> String {
    let (x, y) = locate(input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    format!("{x},{y}")
}

fn parse(input: &str) -> Adj {
    let mut adj = Adj::new();
    for line in input.lines() {
        let (a, rest) = line.split_once('-').unwrap();
        let a = a.parse().unwrap();
        for b in rest.split(',').map(|s| s.parse().unwrap()) {
            adj.entry(a).or_default().push(b);
            adj.entry(b).or_default().push(a);
        }
    }
    for neighbors in adj.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }
    adj
}

/// Orients the grid so each anchor id sits at its coordinate, then returns where `id` ends up.
fn locate(input: &str, anchors: [(u64, Coord); 3], id: u64) -> Coord {
    let adj = parse(input);
    let (coords, w, h) = layout(&adj);

    let (t, (dx, dy)) = (0..8)
        .find_map(|t| {
            anchors
                .iter()
                .map(|&(id, (ax, ay))| {
                    let (x, y) = transform(t, coords[&id], w, h);
                    (ax - x, ay - y)
                })
                .all_equal_value()
                .ok()
                .map(|offset| (t, offset))
        })
        .expect("no orientation matches the anchors");

    let (x, y) = transform(t, coords[&id], w, h);
    (x + dx, y + dy)
}

/// Places every node on a w x h grid with an arbitrary corner at the origin
fn layout(adj: &Adj) -> (HashMap<u64, Coord>, i64, i64) {
    let corners: Vec<u64> = adj
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    let origin = corners[0];
    let from_origin = bfs([origin], adj);
    let adjacent = *corners[1..].iter().min_by_key(|c| from_origin[c]).unwrap();
    let from_adjacent = bfs([adjacent], adj);
    let w = from_origin[&adjacent] as i64;

    let coords: HashMap<_, _> = adj
        .keys()
        .map(|&id| {
            let a = from_origin[&id] as i64;
            let b = from_adjacent[&id] as i64;
            (id, ((a - b + w) / 2, (a + b - w) / 2))
        })
        .collect();
    let h = coords.values().map(|&(_, y)| y).max().unwrap();

    (coords, w, h)
}

fn transform(t: u8, (x, y): Coord, w: i64, h: i64) -> Coord {
    match t {
        0 => (x, y),         // identity
        1 => (w - x, y),     // flip horizontally
        2 => (x, h - y),     // flip vertically
        3 => (w - x, h - y), // rotate 180
        4 => (y, x),         // transpose (flip over main diagonal)
        5 => (h - y, x),     // rotate 90 clockwise
        6 => (y, w - x),     // rotate 90 counter-clockwise
        7 => (h - y, w - x), // flip over anti-diagonal
        _ => unreachable!(),
    }
}

/// Distance from the nearest of `starts` to every node.
fn bfs(starts: impl IntoIterator<Item = u64>, adj: &Adj) -> HashMap<u64, u64> {
    let mut queue: VecDeque<u64> = starts.into_iter().collect();
    let mut dist: HashMap<u64, u64> = queue.iter().map(|&s| (s, 0)).collect();
    while let Some(cur) = queue.pop_front() {
        let d = dist[&cur];
        for &n in &adj[&cur] {
            if let Entry::Vacant(e) = dist.entry(n) {
                e.insert(d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(locate(EXAMPLE, anchors, 7), (12, 22));
    }
}
