#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

use std::cmp::Reverse;
use std::collections::HashMap;

type Input = Vec<i32>;

#[must_use]
pub fn parse(input: &str) -> Input {
    input
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect()
}

#[must_use]
pub fn part1(input: &Input) -> i32 {
    let mut counts = HashMap::new();

    for &item in input {
        *counts.entry(item).or_insert(0) += 1;
    }

    //println!("{input:#?}");
    //println!("{counts:#?}");

    let mut sorted_counts: Vec<(i32, usize)> = counts.into_iter().collect();
    sorted_counts.sort_unstable_by_key(|&(_, count)| Reverse(count));
    //println!("{sorted_counts:#?}");
    sorted_counts
        .into_iter()
        .take(3)
        .map(|(val, _)| val)
        .product()
}

#[must_use]
pub fn part2(input: &Input) -> i32 {
    let mut counts = HashMap::new();

    for &item in input {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<(i32, usize)> = counts.into_iter().collect();
    sorted_counts.sort_unstable_by_key(|&(_, count)| count);
    sorted_counts
        .into_iter()
        .take(3)
        .map(|(val, _)| val)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn test_part1() {
        println!("Hello");
        let input = parse(&template::read_file("examples", year!(2026), day!(1)));
        assert_eq!(part1(&input), 186_276);
    }

    #[test]
    fn test_part2() {
        let input = parse(&template::read_file("examples", year!(2026), day!(1)));
        assert_eq!(part2(&input), 193050);
    }
}
