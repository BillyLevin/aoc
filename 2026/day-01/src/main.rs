use std::{cmp::Reverse, collections::HashMap, time::Instant};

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
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for id in input
        .trim()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
    {
        counts
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut ids: Vec<_> = counts.iter().collect();
    ids.sort_by_key(|(_id, count)| Reverse(*count));

    ids.iter().take(3).map(|(id, _count)| *id).product()
}

fn part_two(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for id in input
        .trim()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
    {
        counts
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut ids: Vec<_> = counts.iter().collect();
    ids.sort_by_key(|(_id, count)| *count);

    ids.iter().take(3).map(|(id, _count)| *id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), 186276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), 193050);
    }
}
