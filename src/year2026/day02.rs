#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

type Input = Vec<usize>;
const PATTERN: &str = "roygbv";
const N: usize = PATTERN.len();

#[must_use]
pub fn parse(input: &str) -> Input {
    input.chars().filter_map(|c| PATTERN.find(c)).collect()
}

fn distance(from: usize, to: usize) -> usize {
    (to + N - from - 1) % N + 1
}

fn next_colour(from: usize, distance: usize) -> usize {
    (from + distance) % N
}

#[must_use]
pub fn part1(input: &Input) -> usize {
    let mut colour = 0;

    input
        .iter()
        .map(|&to| {
            let d = distance(colour, to);
            colour = to;
            d
        })
        .sum()
}

#[must_use]
pub fn part2(input: &Input) -> usize {
    let mut counts = [0usize; N];
    for &c in input {
        counts[c] += 1;
    }

    let mut colour = 0;
    let mut position = 0;

    for _ in 0..input.len() {
        // 6 is the largest jump, so work backwards until we find the
        // highest possible jump available. Convert distance back to
        // a colour to check the available counts.
        let d = (1..=N)
            .rev()
            .find(|&d| counts[next_colour(colour, d)] > 0)
            .unwrap();

        colour = next_colour(colour, d);
        counts[colour] -= 1;
        position += d;
    }
    position
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(distance(0, 1), 1);
        assert_eq!(distance(3, 3), 6);
        assert_eq!(distance(5, 0), 1);
        assert_eq!(distance(1, 0), 5);
        assert_eq!(distance(0, 5), 5);
    }

    #[test]
    fn test_next_colour() {
        assert_eq!(next_colour(0, 2), 2);
        assert_eq!(next_colour(3, 3), 0);
        assert_eq!(next_colour(5, 1), 0);
        assert_eq!(next_colour(5, 6), 5);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
