#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]

type Input = Vec<Vec<char>>;

#[must_use]
pub fn parse(input: &str) -> Input {
    input.lines().map(|line| line.chars().collect()).collect()
}

#[must_use]
pub fn part1(input: &Input) -> usize {
    let mut count = 0;
    for barcode in input {
        println!("Barcode: {barcode:#?}");
        for seq in 1..=barcode.len() {
            println!("Seq: {seq}");
            let mut all_match = false;
            for offset in 0..seq {
                println!("Offset: {offset}");
                let mut known = barcode
                    .iter()
                    .skip(offset)
                    .step_by(seq)
                    .filter(|&&c| c != '?');
                println!("{}", known.clone().collect::<String>());
                all_match = known.next().is_none_or(|first| known.all(|c| c == first));
                println!("{all_match:#?}");

                if !all_match {
                    break;
                }
            }

            if all_match {
                println!("Match: {seq}");
                count += seq;
                break;
            }
        }
    }
    count
}

#[must_use]
pub fn part2(input: &Input) -> usize {
    part1(&vec![input.concat()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn test_part1() {
        let text = template::read_file("examples", year!(2026), day!(4));
        for (line, want) in text.lines().zip([3, 2, 5, 4, 1, 1]) {
            assert_eq!(part1(&parse(line)), want, "barcode {line}");
        }
        assert_eq!(part1(&parse(&text)), 16);
    }

    #[test]
    fn test_part2() {
        let input = parse(&template::read_file_part(
            "examples",
            year!(2026),
            day!(4),
            2,
        ));
        assert_eq!(part2(&input), 16);
    }
}
