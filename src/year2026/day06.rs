#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

use std::collections::{HashMap, VecDeque};

/// Undirected wiring: each light ID maps to its sorted, deduplicated neighbours.
type Input = HashMap<u32, Vec<u32>>;

#[must_use]
pub fn parse(input: &str) -> Input {
    let mut graph: Input = HashMap::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let (light, others) = line.split_once('-').unwrap();
        let light: u32 = light.parse().unwrap();
        for other in others.split(',') {
            let other: u32 = other.parse().unwrap();
            // Connections aren't directional, so record both ends.
            graph.entry(light).or_default().push(other);
            graph.entry(other).or_default().push(light);
        }
    }
    for neighbours in graph.values_mut() {
        neighbours.sort_unstable();
        neighbours.dedup();
    }
    graph
}

type Point = (i64, i64);

/// Side length of the grid and its four corners (the only lights with two wires).
fn corners(input: &Input) -> (usize, Vec<u32>) {
    let n = input.len().isqrt();
    assert!(n * n == input.len(), "grid must be square");

    let corners: Vec<u32> = input
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    assert_eq!(corners.len(), 4, "expected exactly four corners");
    (n, corners)
}

/// Multi-source BFS: distance from each light to the nearest source.
fn distances(input: &Input, sources: &[u32]) -> HashMap<u32, usize> {
    let mut dist: HashMap<u32, usize> = sources.iter().map(|&s| (s, 0)).collect();
    let mut queue: VecDeque<u32> = sources.iter().copied().collect();
    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &next in &input[&light] {
            dist.entry(next).or_insert_with(|| {
                queue.push_back(next);
                d + 1
            });
        }
    }
    dist
}

/// Grid coordinates for every light, correct up to rotation and reflection.
///
/// With corner A at (0, 0) and a neighbouring corner B at (n-1, 0), a light at
/// (x, y) is x+y steps from A and (n-1-x)+y steps from B.
fn grid_coords(input: &Input) -> HashMap<u32, Point> {
    let (n, corners) = corners(input);
    let a = corners[0];
    let from_a = distances(input, &[a]);
    let b = *corners[1..]
        .iter()
        .find(|c| from_a[c] == n - 1)
        .expect("a corner next to A");
    let from_b = distances(input, &[b]);

    let side = i64::try_from(n).unwrap() - 1;
    input
        .keys()
        .map(|&light| {
            let da = i64::try_from(from_a[&light]).unwrap();
            let db = i64::try_from(from_b[&light]).unwrap();
            (light, (i64::midpoint(da - db, side), (da + db - side) / 2))
        })
        .collect()
}

/// One way to lay the grid down: optionally mirror it, then turn it.
/// The 2 × 4 combinations cover all eight ways a square can face.
#[derive(Clone, Copy)]
struct Orientation {
    mirrored: bool,
    quarter_turns: u8,
}

impl Orientation {
    fn all() -> impl Iterator<Item = Orientation> {
        [false, true].into_iter().flat_map(|mirrored| {
            (0..4).map(move |quarter_turns| Orientation {
                mirrored,
                quarter_turns,
            })
        })
    }

    fn apply(self, (x, y): Point) -> Point {
        // Mirror left-to-right.
        let mut p = if self.mirrored { (-x, y) } else { (x, y) };
        // Each quarter turn sends (x, y) to (-y, x).
        for _ in 0..self.quarter_turns {
            p = (-p.1, p.0);
        }
        p
    }
}

/// The scale s > 0 with `to == s * from`, if there is a whole-number one.
fn scale(from: Point, to: Point) -> Option<i64> {
    let s = if from.0 == 0 {
        to.1 / from.1
    } else {
        to.0 / from.0
    };
    (s > 0 && (from.0 * s, from.1 * s) == to).then_some(s)
}

/// Where `light` ends up once the grid is placed so that each anchor light
/// sits at its target: target = s * orientation(grid position) + offset.
fn place(input: &Input, anchors: &[(u32, Point); 3], light: u32) -> Point {
    let coords = grid_coords(input);
    let fits: Vec<Point> = Orientation::all()
        .filter_map(|orientation| {
            let p: Vec<Point> = anchors
                .iter()
                .map(|(id, _)| orientation.apply(coords[id]))
                .collect();
            let t: Vec<Point> = anchors.iter().map(|&(_, t)| t).collect();
            let s = scale(
                (p[1].0 - p[0].0, p[1].1 - p[0].1),
                (t[1].0 - t[0].0, t[1].1 - t[0].1),
            )?;
            let offset = (t[0].0 - s * p[0].0, t[0].1 - s * p[0].1);
            let map = |(x, y): Point| (s * x + offset.0, s * y + offset.1);
            (map(p[2]) == t[2]).then(|| map(orientation.apply(coords[&light])))
        })
        .collect();
    assert_eq!(
        fits.len(),
        1,
        "expected exactly one placement to fit the anchors"
    );
    fits[0]
}

/// The centre of the grid is the only light at distance n-1 from every corner,
/// so it is the light furthest from its nearest corner.
#[must_use]
pub fn part1(input: &Input) -> u32 {
    let (n, corners) = corners(input);
    assert!(n % 2 == 1, "an even grid has no single centre");
    let dist = distances(input, &corners);
    let (&centre, &d) = dist.iter().max_by_key(|&(_, &d)| d).unwrap();
    assert_eq!(d, n - 1, "centre should be n-1 from every corner");
    centre
}

#[must_use]
pub fn part2(input: &Input) -> String {
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = place(input, &anchors, 2026);
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn test_parse() {
        let input = parse(&template::read_file("examples", year!(2026), day!(6)));
        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7
        let expected: Input = HashMap::from([
            (1, vec![3, 4, 6]),
            (2, vec![5, 9]),
            (3, vec![1, 8]),
            (4, vec![1, 9]),
            (5, vec![2, 6, 7]),
            (6, vec![1, 5, 8, 9]),
            (7, vec![5, 8]),
            (8, vec![3, 6, 7]),
            (9, vec![2, 4, 6]),
        ]);
        assert_eq!(input, expected);
    }

    #[test]
    fn test_part1() {
        let input = parse(&template::read_file("examples", year!(2026), day!(6)));
        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn test_part2() {
        // The example uses its own anchor coordinates, not the real ones in part2.
        let input = parse(&template::read_file("examples", year!(2026), day!(6)));
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(place(&input, &anchors, 7), (12, 22));
    }
}
