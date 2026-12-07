#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

use std::collections::{HashMap, HashSet};
use z3::{SatResult, Solver, ast::Int};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction<'a> {
    /// `NAME is at X,Y` → `name.x == x && name.y == y`
    At { name: &'a str, x: i64, y: i64 },
    /// `NAME is DX,DY from OTHER` → `name.x == from.x + dx && name.y == from.y + dy`
    Offset {
        name: &'a str,
        from: &'a str,
        dx: i64,
        dy: i64,
    },
    /// `NAME is between A and B` → `2 * name.x == a.x + b.x` (same for y)
    Between {
        name: &'a str,
        a: &'a str,
        b: &'a str,
    },
}

impl Instruction<'_> {
    /// The location this instruction constrains.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::At { name, .. } | Self::Offset { name, .. } | Self::Between { name, .. } => name,
        }
    }
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("bad coordinate pair: {s}"));
    // i64::from_str accepts a leading '+', so "+17" and "-0" parse fine.
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_line(line: &str) -> Instruction<'_> {
    let (name, rest) = line
        .split_once(" is ")
        .unwrap_or_else(|| panic!("bad instruction: {line}"));

    if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = parse_pair(coords);
        Instruction::At { name, x, y }
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair
            .split_once(" and ")
            .unwrap_or_else(|| panic!("bad between: {line}"));
        Instruction::Between { name, a, b }
    } else if let Some((delta, from)) = rest.split_once(" from ") {
        let (dx, dy) = parse_pair(delta);
        Instruction::Offset { name, from, dx, dy }
    } else {
        panic!("unknown instruction: {line}")
    }
}

#[must_use]
pub fn parse(input: &str) -> Vec<Instruction<'_>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect()
}

/// The instructions `target` depends on, directly or transitively.
///
/// The input is full of unrelated (and mutually contradictory) instructions,
/// so asserting all of them makes z3 report unsat.
fn relevant<'i, 'a>(input: &'i [Instruction<'a>], target: &'a str) -> Vec<&'i Instruction<'a>> {
    let mut by_name: HashMap<&str, Vec<&Instruction>> = HashMap::new();
    for instruction in input {
        by_name
            .entry(instruction.name())
            .or_default()
            .push(instruction);
    }

    let mut seen = HashSet::new();
    let mut stack = vec![target];
    let mut out = Vec::new();
    while let Some(name) = stack.pop() {
        if !seen.insert(name) {
            continue;
        }
        for &instruction in by_name.get(name).into_iter().flatten() {
            match *instruction {
                Instruction::At { .. } => {}
                Instruction::Offset { from, .. } => stack.push(from),
                Instruction::Between { a, b, .. } => stack.extend([a, b]),
            }
            out.push(instruction);
        }
    }
    out
}

#[must_use]
pub fn part1(input: &[Instruction]) -> String {
    let solver = Solver::new();

    // One (x, y) pair of z3 Ints per location name, created on first sight.
    let mut locations: HashMap<String, (Int, Int)> = HashMap::new();
    let mut location = |name: &str| -> (Int, Int) {
        locations
            .entry(name.to_owned())
            .or_insert_with(|| {
                (
                    Int::new_const(format!("{name}_x")),
                    Int::new_const(format!("{name}_y")),
                )
            })
            .clone()
    };

    for instruction in relevant(input, "SHOVEL") {
        let (nx, ny) = location(instruction.name());
        match *instruction {
            Instruction::At { x, y, .. } => {
                solver.assert(nx.eq(Int::from_i64(x)));
                solver.assert(ny.eq(Int::from_i64(y)));
            }
            Instruction::Offset { from, dx, dy, .. } => {
                let (fx, fy) = location(from);
                solver.assert(nx.eq(&fx + Int::from_i64(dx)));
                solver.assert(ny.eq(&fy + Int::from_i64(dy)));
            }
            Instruction::Between { a, b, .. } => {
                // Halfway, kept in integers: 2 * n == a + b.
                let (ax, ay) = location(a);
                let (bx, by) = location(b);
                solver.assert((&nx * Int::from_i64(2)).eq(&ax + &bx));
                solver.assert((&ny * Int::from_i64(2)).eq(&ay + &by));
            }
        }
    }

    let (sx, sy) = location("SHOVEL");
    assert_eq!(
        solver.check(),
        SatResult::Sat,
        "instructions are inconsistent"
    );
    let model = solver.get_model().unwrap();
    let x = model.eval(&sx, true).unwrap().as_i64().unwrap();
    let y = model.eval(&sy, true).unwrap().as_i64().unwrap();
    format!("{x},{y}")
}

#[must_use]
pub fn part2(_input: &[Instruction]) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn test_parse() {
        let input = template::read_file_part("examples", year!(2026), day!(7), 1);
        let instructions = parse(&input);
        assert_eq!(instructions.len(), 8);
        assert_eq!(
            instructions[0],
            Instruction::At {
                name: "A",
                x: 10606,
                y: 13707
            }
        );
        assert_eq!(
            instructions[1],
            Instruction::Offset {
                name: "B",
                from: "A",
                dx: 17,
                dy: -161
            }
        );
        assert_eq!(
            instructions[4],
            Instruction::Offset {
                name: "G",
                from: "H",
                dx: 0,
                dy: 0
            }
        );
        assert_eq!(
            instructions[5],
            Instruction::Between {
                name: "SHOVEL",
                a: "F",
                b: "C"
            }
        );
    }

    #[test]
    fn test_parse_input() {
        let input = template::read_file("inputs", year!(2026), day!(7));
        assert_eq!(parse(&input).len(), input.lines().count());
    }

    #[test]
    fn test_part_one() {
        let result = part1(&parse(&template::read_file_part(
            "examples",
            year!(2026),
            day!(7),
            1,
        )));
        assert_eq!(result, "10185,13797");
    }
}
