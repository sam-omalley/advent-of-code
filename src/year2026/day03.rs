#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

/// Tree map: `grid[y][x]` is `true` where there is a tree (`#`).
type Input = Vec<Vec<bool>>;

#[must_use]
pub fn parse(input: &str) -> Input {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect()
}

#[must_use]
pub fn part1(input: &Input) -> usize {
    let mut count = 0;
    for (y, row) in input.iter().enumerate() {
        for (x, &val) in row.iter().enumerate() {
            if val {
                for s in 1..(input[0].len() - x).min(input.len() - y) {
                    if input[y][x + s] && input[y + s][x] && input[y + s][x + s] {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[must_use]
pub fn part2(_input: &Input) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn test_parse() {
        let grid = parse(".#..#\n.....\n\n");
        assert_eq!(grid.len(), 2);
        assert_eq!(grid[0], vec![false, true, false, false, true]);
        assert!(grid[1].iter().all(|&t| !t));
    }

    fn example(part: u8) -> Input {
        parse(&template::read_file_part(
            "examples",
            year!(2026),
            day!(3),
            part,
        ))
    }

    #[test]
    fn test_part1() {
        let expected = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        for (part, want) in (1..).zip(expected) {
            assert_eq!(part1(&example(part)), want, "example {part}");
        }
    }

    #[test]
    fn test_part2() {
        let input = parse(&template::read_file("examples", year!(2026), day!(3)));
        assert_eq!(part2(&input), 0);
    }
}
