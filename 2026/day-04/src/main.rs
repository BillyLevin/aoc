use std::time::Instant;

use itertools::Itertools as _;

fn main() {
    let input = include_str!("../input.txt");

    let start = Instant::now();
    let answer = part_one(input);
    let elapsed = start.elapsed();
    println!("Part one: {}, took {:?}", answer, elapsed);

    let start = Instant::now();
    let answer = part_two(input);
    let elapsed = start.elapsed();
    println!("Part two: {}, took {:?}", answer, elapsed);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn new(ch: char) -> Option<Self> {
        match ch {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            '?' => None,
            _ => panic!("invalid input"),
        }
    }
}

fn part_one(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.chars().map(Color::new))
        .map(|barcode| {
            let barcode: Vec<_> = barcode.collect();

            (1..=barcode.len())
                .find(|&i| {
                    let instructions = &barcode[0..i];

                    instructions
                        .iter()
                        .enumerate()
                        .cycle()
                        .take(barcode.len())
                        .enumerate()
                        .all(|(barcode_index, (instruction_index, instruction_color))| {
                            match (instruction_color, &barcode[barcode_index]) {
                                (None, None) => true,
                                (None, Some(_)) => {
                                    // all explicit colours in the corresponding positions must be
                                    // the same
                                    (instruction_index..barcode.len())
                                        .step_by(i)
                                        .filter_map(|j| barcode[j])
                                        .tuple_windows()
                                        .all(|(c1, c2)| c1 == c2)
                                }
                                (Some(_), None) => true,
                                (Some(c1), Some(c2)) => c1 == c2,
                            }
                        })
                })
                .unwrap_or(barcode.len())
        })
        .sum()
}

fn part_two(input: &str) -> usize {
    let barcode: Vec<_> = input
        .lines()
        .flat_map(|line| line.chars().map(Color::new))
        .collect();

    (1..=barcode.len())
        .find(|&i| {
            let instructions = &barcode[0..i];

            instructions
                .iter()
                .enumerate()
                .cycle()
                .take(barcode.len())
                .enumerate()
                .all(|(barcode_index, (instruction_index, instruction_color))| {
                    match (instruction_color, &barcode[barcode_index]) {
                        (None, None) => true,
                        (None, Some(_)) => {
                            // all explicit colours in the corresponding positions must be
                            // the same
                            (instruction_index..barcode.len())
                                .step_by(i)
                                .filter_map(|j| barcode[j])
                                .tuple_windows()
                                .all(|(c1, c2)| c1 == c2)
                        }
                        (Some(_), None) => true,
                        (Some(c1), Some(c2)) => c1 == c2,
                    }
                })
        })
        .unwrap_or(barcode.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(
            part_one(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            ),
            16
        );
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            ),
            16
        );
    }
}
