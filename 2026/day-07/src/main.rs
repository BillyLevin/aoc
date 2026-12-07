use std::{collections::HashMap, fmt, time::Instant};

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
struct Coord {
    x: i64,
    y: i64,
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug)]
struct Equation {
    terms: Vec<Term>,

    result_x: i128,
    result_y: i128,
}

#[derive(Debug)]
struct Term {
    id: usize,
    coefficient: i128,
}

fn solve(input: &str, location: &str) -> Coord {
    let mut ids = HashMap::new();

    let equations: Vec<Equation> = input
        .lines()
        .map(|instruction| {
            match instruction
                .split_whitespace()
                .collect::<Vec<_>>()
                .as_slice()
            {
                [location, "is", "at", coords] => {
                    let (x, y) = coords.split_once(',').unwrap();

                    Equation {
                        terms: vec![Term {
                            id: location_id(&mut ids, location),
                            coefficient: 1,
                        }],
                        result_x: x.parse().unwrap(),
                        result_y: y.parse().unwrap(),
                    }
                }

                [location, "is", offset, "from", other_location] => {
                    let (offset_x, offset_y) = offset.split_once(',').unwrap();

                    Equation {
                        terms: vec![
                            Term {
                                id: location_id(&mut ids, location),
                                coefficient: 1,
                            },
                            Term {
                                id: location_id(&mut ids, other_location),
                                coefficient: -1,
                            },
                        ],
                        result_x: offset_x.parse().unwrap(),
                        result_y: offset_y.parse().unwrap(),
                    }
                }

                [location, "is", "between", location1, "and", location2] => Equation {
                    terms: vec![
                        Term {
                            id: location_id(&mut ids, location),
                            coefficient: 2,
                        },
                        Term {
                            id: location_id(&mut ids, location1),
                            coefficient: -1,
                        },
                        Term {
                            id: location_id(&mut ids, location2),
                            coefficient: -1,
                        },
                    ],
                    result_x: 0,
                    result_y: 0,
                },

                _ => panic!("invalid input"),
            }
        })
        .collect();

    let variable_count = ids.len();

    let rows: Vec<_> = equations
        .iter()
        .map(|equation| {
            let mut row = vec![0; variable_count];

            for term in &equation.terms {
                row[term.id] += term.coefficient;
            }

            row
        })
        .collect();

    let x_results: Vec<_> = equations.iter().map(|equation| equation.result_x).collect();
    let y_results: Vec<_> = equations.iter().map(|equation| equation.result_y).collect();

    Coord {
        x: solve_location(rows.clone(), x_results, *ids.get(location).unwrap())
            .try_into()
            .unwrap(),
        y: solve_location(rows, y_results, *ids.get(location).unwrap())
            .try_into()
            .unwrap(),
    }
}

fn location_id<'map>(ids: &mut HashMap<&'map str, usize>, label: &'map str) -> usize {
    let next = ids.len();
    *ids.entry(label).or_insert(next)
}

fn solve_location(
    mut coefficients: Vec<Vec<i128>>,
    mut results: Vec<i128>,
    location_id: usize,
) -> i128 {
    let m = coefficients.len();
    let n = coefficients[0].len();

    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    for col in 0..n {
        if pivot_row == m {
            break;
        }

        let Some(swap_row) = (pivot_row..m).find(|&row| coefficients[row][col] != 0) else {
            continue;
        };

        coefficients.swap(pivot_row, swap_row);
        results.swap(pivot_row, swap_row);

        for row in (0..m).filter(|&i| i != pivot_row) {
            if coefficients[row][col] == 0 {
                continue;
            }

            let (denominator, numerator) = (coefficients[pivot_row][col], coefficients[row][col]);

            for i in 0..n {
                coefficients[row][i] =
                    denominator * coefficients[row][i] - numerator * coefficients[pivot_row][i];
            }

            results[row] = denominator * results[row] - numerator * results[pivot_row];

            // prevents overflows
            let row_gcd = coefficients[row]
                .iter()
                .fold(results[row], |acc, &current| gcd(acc, current));

            if row_gcd > 0 {
                for entry in coefficients[row].iter_mut() {
                    *entry /= row_gcd;
                }

                results[row] /= row_gcd;
            }
        }

        pivot_row += 1;
        pivot_cols.push(col);
    }

    let pivot = pivot_cols
        .iter()
        .position(|&c| c == location_id)
        .expect("given id should be found");

    results[pivot] / coefficients[pivot][location_id]
}

fn gcd(a: i128, b: i128) -> i128 {
    match b {
        0 => a.abs(),
        _ => gcd(b, a % b),
    }
}

fn part_one(input: &str) -> Coord {
    solve(input, "SHOVEL")
}

fn part_two(input: &str) -> Coord {
    solve(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Coord { x: 10185, y: 13797 });
    }
}
