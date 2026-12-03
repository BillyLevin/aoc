use std::{cmp, time::Instant};

use itertools::iproduct;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Tree,
    Ground,
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => panic!("invalid input"),
        }
    }
}

fn part_one(input: &str) -> usize {
    let grid: Vec<Vec<Cell>> = input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect())
        .collect();

    let height = grid.len();
    let width = grid[0].len();

    iproduct!(0..height, 0..width)
        .filter(|&(row, col)| grid[row][col] == Cell::Tree)
        .map(|(row, col)| {
            let max_square_size = cmp::min(height - row - 1, width - col - 1);

            (1..=max_square_size)
                .filter(|square_size| {
                    [
                        grid[row][col + square_size],
                        grid[row + square_size][col],
                        grid[row + square_size][col + square_size],
                    ]
                    .iter()
                    .all(|&corner| corner == Cell::Tree)
                })
                .count()
        })
        .sum()
}

fn part_two(input: &str) -> usize {
    let grid: Vec<Vec<Cell>> = input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect())
        .collect();

    let height = grid.len();
    let width = grid[0].len();

    iproduct!(0..height, 0..width)
        .map(|(row, col)| {
            let max_square_size = cmp::min(height - row - 1, width - col - 1);

            (1..=max_square_size)
                .map(|square_size| {
                    (0..square_size)
                        .filter(|i| {
                            [
                                // from top left
                                grid[row][col + i],
                                // from top right
                                grid[row + i][col + square_size],
                                // from bottom left
                                grid[row + square_size - i][col],
                                // from bottom right
                                grid[row + square_size][col + square_size - i],
                            ]
                            .iter()
                            .all(|&corner| corner == Cell::Tree)
                        })
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1() {
        assert_eq!(
            part_one(
                "#...#
.....
.....
.....
#...#
"
            ),
            1
        );
    }

    #[test]
    fn test_part_one_2() {
        assert_eq!(
            part_one(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            ),
            1
        );
    }

    #[test]
    fn test_part_one_3() {
        assert_eq!(
            part_one(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
            ),
            2
        );
    }

    #[test]
    fn test_part_one_4() {
        assert_eq!(
            part_one(
                "#####
#####
#####
#####
#####
"
            ),
            30
        );
    }

    #[test]
    fn test_part_two_1() {
        assert_eq!(
            part_two(
                ".#...
....#
.....
#....
...#.
"
            ),
            1
        );
    }

    #[test]
    fn test_part_two_2() {
        assert_eq!(
            part_two(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        )
    }
}
