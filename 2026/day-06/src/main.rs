use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
    fmt, iter,
    time::Instant,
};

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

fn part_one(input: &str) -> u64 {
    let mut connections: HashMap<u64, HashSet<u64>> = HashMap::new();

    for instruction in input.lines() {
        let (id, neighbours) = instruction.split_once('-').unwrap();
        let id = id.parse().unwrap();

        let neighbours = neighbours.split(',').map(|id| id.parse::<u64>().unwrap());

        connections
            .entry(id)
            .or_default()
            .extend(neighbours.clone());

        for neighbour in neighbours {
            connections
                .entry(neighbour)
                .or_default()
                .extend(iter::once(id));
        }
    }

    let corners = connections
        .iter()
        .min_set_by_key(|(_id, connections)| connections.len());

    let distances = corners.iter().map(|corner| {
        let corner_id = *corner.0;
        let mut queue = VecDeque::from_iter([corner_id]);
        // distance from corner to the given vertex
        let mut distances: HashMap<u64, u64> = HashMap::from_iter([(corner_id, 0)]);

        while let Some(id) = queue.pop_front() {
            let prev_distance = *distances.get(&id).unwrap();

            for &neighbour in connections.get(&id).unwrap() {
                if let Entry::Vacant(entry) = distances.entry(neighbour) {
                    entry.insert(prev_distance + 1);
                    queue.push_back(neighbour);
                }
            }
        }

        distances
    });

    connections
        .iter()
        .find(|&(id, _)| {
            distances
                .clone()
                .map(|map| *map.get(id).unwrap())
                .all_equal()
        })
        .map(|(id, _)| *id)
        .unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: usize,
    y: usize,
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Right,
    Down,
}

fn solve_transformation(known_transforms: [(Coord, Coord); 3]) -> impl Fn(Coord) -> Coord {
    // T(v) = A(v) + b
    // this is all just crap i wrote on paper and translated to code here
    let [(p1, q1), (p2, q2), (p3, q3)] = known_transforms;

    let v1 = p1.x as i64;
    let v2 = p1.y as i64;

    let v3 = p2.x as i64;
    let v4 = p2.y as i64;

    let v5 = p3.x as i64;
    let v6 = p3.y as i64;

    let x1 = q1.x as i64;
    let y1 = q1.y as i64;

    let x2 = q2.x as i64;
    let y2 = q2.y as i64;

    let x3 = q3.x as i64;
    let y3 = q3.y as i64;

    let determinant: f64 = 1.0 / ((v6 - v4) * (v3 - v1) - (v4 - v2) * (v5 - v3)) as f64;

    let a1 = determinant * ((x2 - x1) * (v6 - v4) - (x3 - x2) * (v4 - v2)) as f64;
    let a2 = determinant * ((x3 - x2) * (v3 - v1) - (x2 - x1) * (v5 - v3)) as f64;
    let a3 = determinant * ((y2 - y1) * (v6 - v4) - (y3 - y2) * (v4 - v2)) as f64;
    let a4 = determinant * ((y3 - y2) * (v3 - v1) - (y2 - y1) * (v5 - v3)) as f64;

    let apply_a = move |(x, y)| (a1 * x + a2 * y, a3 * x + a4 * y);

    let to_subtract = apply_a((v1 as f64, v2 as f64));

    let b = (x1 - to_subtract.0 as i64, y1 - to_subtract.1 as i64);

    move |input| {
        let base = apply_a((input.x as f64, input.y as f64));

        Coord {
            x: (base.0 as i64 + b.0) as usize,
            y: (base.1 as i64 + b.1) as usize,
        }
    }
}

fn part_two(input: &str) -> Coord {
    let mut connections: HashMap<u64, HashSet<u64>> = HashMap::new();

    for instruction in input.lines() {
        let (id, neighbours) = instruction.split_once('-').unwrap();
        let id = id.parse().unwrap();

        let neighbours = neighbours.split(',').map(|id| id.parse::<u64>().unwrap());

        connections
            .entry(id)
            .or_default()
            .extend(neighbours.clone());

        for neighbour in neighbours {
            connections
                .entry(neighbour)
                .or_default()
                .extend(iter::once(id));
        }
    }

    let corners = connections
        .iter()
        .min_set_by_key(|(_id, connections)| connections.len());

    let grid_size = connections.len().isqrt();

    let top_left = *corners[0].0;

    let (&right, &down) = connections
        .get(&top_left)
        .unwrap()
        .iter()
        .collect_tuple()
        .unwrap();

    let mut placements: HashMap<u64, Coord> = HashMap::from_iter([
        (top_left, Coord { x: 0, y: 0 }),
        (right, Coord { x: 1, y: 0 }),
        (down, Coord { x: 0, y: 1 }),
    ]);

    let mut visits: HashMap<u64, (u64, Direction)> =
        HashMap::from_iter([(right, (1, Direction::Right)), (down, (1, Direction::Down))]);

    let mut queue = VecDeque::from_iter([right, down]);

    // TODO: this isn't deterministic and is probably overcomplicated also. but i found the answer so
    // i'll maybe come back to fix later
    while let Some(id) = queue.pop_front() {
        let direction = visits.get(&id).unwrap().1;
        let parent_coord = *placements.get(&id).unwrap();
        let is_corner = parent_coord.x == grid_size - 1 || parent_coord.y == grid_size - 1;

        for &neighbour in connections.get(&id).unwrap() {
            if let Entry::Vacant(entry) = placements.entry(neighbour) {
                let (count, visited_direction) = visits.entry(neighbour).or_insert((0, direction));

                *count += 1;

                if *count > 1 {
                    let placement_direction = if is_corner {
                        match visited_direction {
                            Direction::Right => Direction::Down,
                            Direction::Down => Direction::Right,
                        }
                    } else {
                        direction
                    };

                    entry.insert(match placement_direction {
                        Direction::Right => Coord {
                            x: parent_coord.x,
                            y: parent_coord.y + 1,
                        },
                        Direction::Down => Coord {
                            x: parent_coord.x + 1,
                            y: parent_coord.y,
                        },
                    });
                } else {
                    queue.push_back(neighbour);

                    // if it's not a neighbour of anything in the queue, we need to
                    // place it
                    if !queue
                        .iter()
                        .any(|queued_id| connections.get(queued_id).unwrap().contains(&neighbour))
                    {
                        let placement_direction = if is_corner {
                            match direction {
                                Direction::Right => Direction::Down,
                                Direction::Down => Direction::Right,
                            }
                        } else {
                            direction
                        };

                        entry.insert(match placement_direction {
                            Direction::Right => Coord {
                                x: parent_coord.x + 1,
                                y: parent_coord.y,
                            },
                            Direction::Down => Coord {
                                x: parent_coord.x,
                                y: parent_coord.y + 1,
                            },
                        });
                    }
                }
            }
        }
    }

    let transform = solve_transformation([
        (*placements.get(&1).unwrap(), Coord { x: 47, y: 30 }),
        (*placements.get(&2).unwrap(), Coord { x: 29, y: 59 }),
        (*placements.get(&3).unwrap(), Coord { x: 56, y: 35 }),
    ]);

    transform(*placements.get(&2026).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), 6);
    }
}
