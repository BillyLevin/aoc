def main [year: int, day: int] {
    let day = ($day | fill --alignment right --width 2 --character '0')
    let dir = ($env.FILE_PWD | path join $"($year)" $"day-($day)")
    let name = $"aoc-($year)-day-($day)"

    if ($dir | path exists) {
        error make { msg: $"($dir) already exists" }
    }

    mkdir ($dir | path join src)
    touch ($dir | path join input.txt)

    "*
!.gitignore

!Cargo.toml

!**/
!*.rs
" | save ($dir | path join .gitignore)

    $"[package]
name = \"($name)\"
version = \"0.1.0\"
edition = \"2024\"

[dependencies]
" | save ($dir | path join Cargo.toml)

    'use std::time::Instant;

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
' | save ($dir | path join src main.rs)

    print $"Created ($dir) — run with: cargo run -p ($name)"
}
