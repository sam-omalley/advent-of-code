#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Backspace,
}

type Input = Vec<Button>;

#[must_use]
pub fn parse(input: &str) -> Input {
    input
        .split('[')
        .skip(1)
        .map(|chunk| {
            let label = chunk.split(']').next().unwrap();
            if label == "oct" {
                Button::Oct
            } else if label == "bksp" {
                Button::Backspace
            } else if let Some(n) = label.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = label.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if let Some((a, b)) = label.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                Button::Append(label.to_string())
            }
        })
        .collect()
}

fn press(value: u64, button: &Button) -> u64 {
    let s = value.to_string();
    match button {
        Button::Oct => format!("{value:o}").parse().unwrap(),
        Button::Backspace => value / 10,
        Button::Mul(n) => value * n,
        Button::Div(n) => value / n,
        Button::Replace(a, b) => s.replace(a.as_str(), b).parse().unwrap(),
        Button::Append(a) if value == 0 => a.parse().unwrap(),
        Button::Append(a) => (s + a).parse().unwrap(),
    }
}

fn reachable_within(buttons: &[Button], presses: usize) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut frontier = HashSet::from([0]);
    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| press(v, b)))
            .collect();
        seen.extend(&frontier);
    }
    seen.iter().sum()
}

fn reachable_below(buttons: &[Button], limit: u64) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut stack = vec![0];
    while let Some(v) = stack.pop() {
        for b in buttons {
            let n = press(v, b);
            // A press that would exceed the display does nothing.
            if n <= limit && seen.insert(n) {
                stack.push(n);
            }
        }
    }
    seen.iter().sum()
}

#[must_use]
pub fn part1(input: &Input) -> u64 {
    reachable_within(input, 3)
}

#[must_use]
pub fn part2(input: &Input) -> u64 {
    reachable_below(input, 9999)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn test_parse() {
        let input = parse(&template::read_file("examples", year!(2026), day!(5)));
        assert_eq!(
            input,
            vec![
                Button::Append("9".into()),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace("1".into(), "9".into()),
                Button::Oct,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn test_press() {
        // Worked examples from the button descriptions.
        assert_eq!(press(0, &Button::Append("3".into())), 3);
        assert_eq!(press(3, &Button::Append("3".into())), 33);
        assert_eq!(press(0, &Button::Mul(11)), 0);
        assert_eq!(press(123, &Button::Mul(11)), 1353);
        assert_eq!(press(118, &Button::Div(7)), 16);
        assert_eq!(press(16, &Button::Div(7)), 2);
        assert_eq!(press(101, &Button::Replace("1".into(), "8".into())), 808);
        assert_eq!(press(0, &Button::Replace("0".into(), "8".into())), 8);
        assert_eq!(press(123, &Button::Oct), 173);
        assert_eq!(press(173, &Button::Oct), 255);
        assert_eq!(press(26, &Button::Backspace), 2);
        assert_eq!(press(2, &Button::Backspace), 0);
        assert_eq!(press(0, &Button::Backspace), 0);
    }

    #[test]
    fn test_part1() {
        let input = parse(&template::read_file("examples", year!(2026), day!(5)));
        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn test_part2() {
        let input = parse(&template::read_file("examples", year!(2026), day!(5)));
        assert_eq!(part2(&input), 35_332_647);
    }
}
