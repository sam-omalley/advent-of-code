#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

use std::collections::HashMap;
use z3::{
    SatResult, Solver,
    ast::{Bool, Real},
};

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

fn locate(input: &[Instruction], target: &str) -> String {
    let solver = Solver::new();

    // One (x, y) pair of z3 Reals per location name, created on first sight.
    let mut locations: HashMap<String, (Real, Real)> = HashMap::new();
    let mut location = |name: &str| -> (Real, Real) {
        locations
            .entry(name.to_owned())
            .or_insert_with(|| {
                (
                    Real::new_const(format!("{name}_x")),
                    Real::new_const(format!("{name}_y")),
                )
            })
            .clone()
    };
    let num = |n: i64| Real::from_rational(n, 1);

    for instruction in input {
        let (nx, ny) = location(instruction.name());
        match *instruction {
            Instruction::At { x, y, .. } => {
                solver.assert(nx.eq(num(x)));
                solver.assert(ny.eq(num(y)));
            }
            Instruction::Offset { from, dx, dy, .. } => {
                let (fx, fy) = location(from);
                solver.assert(nx.eq(&fx + num(dx)));
                solver.assert(ny.eq(&fy + num(dy)));
            }
            Instruction::Between { a, b, .. } => {
                // Halfway: 2 * n == a + b.
                let (ax, ay) = location(a);
                let (bx, by) = location(b);
                solver.assert((&nx * num(2)).eq(&ax + &bx));
                solver.assert((&ny * num(2)).eq(&ay + &by));
            }
        }
    }

    let (tx, ty) = location(target);
    assert_eq!(
        solver.check(),
        SatResult::Sat,
        "instructions are inconsistent"
    );
    let model = solver.get_model().unwrap();
    let x = model.eval(&tx, true).unwrap();
    let y = model.eval(&ty, true).unwrap();

    // The answer must be forced, not just one of many possible positions.
    solver.assert(Bool::or(&[tx.eq(&x).not(), ty.eq(&y).not()]));
    assert_eq!(
        solver.check(),
        SatResult::Unsat,
        "{target} is not uniquely determined"
    );

    let coord = |v: &Real| {
        let (n, d) = v.as_rational().unwrap();
        assert_eq!(d, 1, "{target} is not on an integer coordinate");
        n
    };
    format!("{},{}", coord(&x), coord(&y))
}

#[must_use]
pub fn part1(input: &[Instruction]) -> String {
    locate(input, "SHOVEL")
}

#[must_use]
pub fn part2(input: &[Instruction]) -> String {
    locate(input, "X")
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
