use std::{assert_matches, iter, time::Instant};

use itertools::Itertools;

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

#[derive(Debug)]
enum Button {
    Append { digit: u64 },
    Multiply { digit: u64 },
    Divide { digit: u64 },
    Replace { before: u64, after: u64 },
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, value: u64) -> u64 {
        match *self {
            Button::Append { digit } => value * 10 + digit,
            Button::Multiply { digit } => value * digit,
            Button::Divide { digit } => value / digit,
            Button::Replace { before, after } => replace_digits(value, before, after),
            Button::Octal => octal_representation(value),
            Button::Backspace => value / 10,
        }
    }
}

fn digit_to_u64(digit: u8) -> u64 {
    assert_matches!(digit, b'0'..=b'9');
    u64::from(digit - b'0')
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|button| {
            button
                .strip_prefix('[')
                .and_then(|button| button.strip_suffix(']'))
                .unwrap()
        })
        .map(|inner| match inner.as_bytes() {
            b"oct" => Button::Octal,
            b"bksp" => Button::Backspace,
            &[d @ b'0'..=b'9'] => Button::Append {
                digit: digit_to_u64(d),
            },
            &[b'*', d @ b'0'..=b'9'] => Button::Multiply {
                digit: digit_to_u64(d),
            },
            &[b'/', d @ b'0'..=b'9'] => Button::Divide {
                digit: digit_to_u64(d),
            },
            &[before @ b'0'..=b'9', b'-', b'>', after @ b'0'..=b'9'] => Button::Replace {
                before: digit_to_u64(before),
                after: digit_to_u64(after),
            },
            _ => panic!("invalid input"),
        })
        .collect()
}

fn octal_representation(value: u64) -> u64 {
    format!("{value:o}").parse().unwrap()
}

fn replace_digits(value: u64, before: u64, after: u64) -> u64 {
    value
        .to_string()
        .bytes()
        .map(|byte| {
            if digit_to_u64(byte) == before {
                after
            } else {
                digit_to_u64(byte)
            }
        })
        .join("")
        .parse()
        .unwrap()
}

fn part_one(input: &str) -> u64 {
    let buttons = parse_buttons(input);

    (0..=3)
        .flat_map(|presses| {
            iter::repeat_n(buttons.iter(), presses)
                .multi_cartesian_product()
                .map(|combo| combo.iter().fold(0, |value, &button| button.press(value)))
        })
        .unique()
        .sum()
}

fn part_two(input: &str) -> usize {
    let buttons = parse_buttons(input);

    let mut found_values = vec![false; 10_000];
    found_values[0] = true;

    let mut stack = vec![0_u64];

    while let Some(value) = stack.pop() {
        for button in &buttons {
            let new_value = button.press(value);

            if new_value < 10_000 && !found_values[new_value as usize] {
                stack.push(new_value);
                found_values[new_value as usize] = true
            }
        }
    }

    (0..10_000).filter(|&i| found_values[i]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), 4268);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), 35332647);
    }
}
