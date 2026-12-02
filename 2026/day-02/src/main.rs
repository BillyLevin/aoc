use std::time::Instant;

use itertools::Itertools as _;

fn main() {
    let input = include_str!("../input.txt").trim();

    let start = Instant::now();
    let answer = part_one(input);
    let elapsed = start.elapsed();
    println!("Part one: {}, took {:?}", answer, elapsed);

    let start = Instant::now();
    let answer = part_two(input);
    let elapsed = start.elapsed();
    println!("Part two: {}, took {:?}", answer, elapsed);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn distance_from_red(&self) -> u64 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("bad input: {value:?}"),
        }
    }
}

fn part_one(program: &str) -> u64 {
    let mut pattern = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ]
    .iter()
    .cycle();

    let mut distance = 0;

    for color in program.chars().map(Color::from) {
        distance += 1;

        while color != *pattern.next().unwrap() {
            distance += 1;
        }
    }

    distance - 1
}

fn part_two(program: &str) -> u64 {
    let mut counts = program.chars().map(Color::from).counts();

    let mut distance = counts.remove(&Color::Red).unwrap_or(0) as u64 * 6;

    let mut prev_color = Color::Red;

    while let Some(color) = counts
        .iter()
        .max_by_key(|color| color.0.distance_from_red())
        .map(|(color, _)| color)
        .copied()
    {
        distance += (color.distance_from_red() + 6 - prev_color.distance_from_red()) % 6;
        *counts.get_mut(&color).unwrap() -= 1;
        distance += counts.remove(&color).unwrap_or(0) as u64 * 6;

        prev_color = color;
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), 16);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), 32);
    }
}
