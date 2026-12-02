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

#[must_use]
pub fn part1(input: &Input) -> usize {
    let mut colour: usize = 0;
    let mut position: usize = 0;

    for &to in input {
        let d = distance(colour, to);
        colour = to;
        position += d;
    }
    position
}

#[must_use]
pub fn part2(input: &Input) -> usize {
    let mut colour: usize = 0;
    let mut position: usize = 0;

    let mut counts = input.iter().fold([0usize; N], |mut acc, &n| {
        acc[n] += 1;
        acc
    });

    loop {
        let offset = position % N;

        for idx in 0..N {
            let to = (offset + N - idx) % N;
            if counts[to] > 0 {
                counts[to] -= 1;

                let d = distance(colour, to);
                colour = to;
                position += d;

                break;
            }
        }

        if counts.iter().sum::<usize>() == 0 {
            break;
        }
    }
    position
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_distance() {
        assert_eq!(distance(5, 6), 1);
        assert_eq!(distance(3, 3), 6);
        assert_eq!(distance(6, 5), 5);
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
