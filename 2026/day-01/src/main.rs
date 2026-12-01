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

fn part_one(input: &str) -> u64 {
    todo!()
}

fn part_two(input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), 0);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), 0);
    }
}
