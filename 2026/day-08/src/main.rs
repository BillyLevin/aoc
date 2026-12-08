use std::time::Instant;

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

fn part_one(input: &str) -> String {
    let mut lines = input.lines();

    let mut seed: Vec<char> = lines
        .next()
        .map(|line| line.trim_prefix("Seed: "))
        .unwrap()
        .chars()
        .collect();

    let start: usize = lines
        .next()
        .map(|line| line.trim_prefix("Password start: ").parse().unwrap())
        .unwrap();

    let length: usize = lines
        .next()
        .map(|line| line.trim_prefix("Password length: ").parse().unwrap())
        .unwrap();

    for step in 1_usize.. {
        if seed.len() >= start + length {
            break;
        }

        let extension: Vec<char> = seed[step - 1..step + step - 1]
            .iter()
            .copied()
            .rev()
            .collect();
        seed.extend(extension);
    }

    seed[start - 1..start - 1 + length].iter().collect()
}

fn step_for_position(seed_length: usize, position: usize) -> usize {
    if position <= seed_length {
        return 0;
    }

    let diff = position - seed_length;

    let step = ((1 + 8 * (diff)).isqrt() - 1) / 2;

    if (step * (step + 1)) / 2 < (diff) {
        step + 1
    } else {
        step
    }
}

fn char_at_position(seed: &[char], position: usize) -> char {
    let step = step_for_position(seed.len(), position);

    if step == 0 {
        return seed[position - 1];
    }

    let chunk_end = seed.len() + step * (step + 1) / 2;
    let offset = chunk_end - position;
    char_at_position(seed, step + offset)
}

fn part_two(input: &str) -> String {
    let mut lines = input.lines();

    let seed: Vec<char> = lines
        .next()
        .map(|line| line.trim_prefix("Seed: "))
        .unwrap()
        .chars()
        .collect();

    let start: usize = lines
        .next()
        .map(|line| {
            line.trim_prefix("Password start: ")
                .parse::<usize>()
                .unwrap()
        })
        .unwrap()
        + 100000000000000;

    let length: usize = lines
        .next()
        .map(|line| line.trim_prefix("Password length: ").parse().unwrap())
        .unwrap();

    (start..start + length)
        .map(|position| char_at_position(&seed, position))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), String::from("dceacbed"));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), String::from("edebcaac"));
    }
}
