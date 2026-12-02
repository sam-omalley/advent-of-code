#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

use itertools::Itertools;

#[must_use]
pub fn parse(input: &str) -> &str {
    input.trim()
}

#[must_use]
pub fn part1(input: &str) -> usize {
    let mut prev = input.to_string();
    for _ in 0..40 {
        prev = next(&prev);
    }
    prev.len()
}

#[must_use]
pub fn next(input: &str) -> String {
    input
        .chars()
        .chunk_by(|&c| c)
        .into_iter()
        .map(|(digit, group)| group.count().to_string() + &digit.to_string())
        .collect()
}

#[must_use]
pub fn part2(input: &str) -> usize {
    let mut prev = input.to_string();
    for _ in 0..50 {
        prev = next(&prev);
    }
    prev.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next() {
        assert_eq!(next("1"), "11");
        assert_eq!(next("11"), "21");
        assert_eq!(next("21"), "1211");
        assert_eq!(next("1211"), "111221");
        assert_eq!(next("111221"), "312211");
    }

    #[test]
    fn test_five_iterations() {
        let mut s = "1".to_string();
        for _ in 0..5 {
            s = next(&s);
        }
        assert_eq!(s, "312211");
    }
}
