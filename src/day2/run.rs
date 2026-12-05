use super::puzzle::Puzzle;
use std::time::Instant;

pub fn run(raw: String) {
    let input = raw.strip_suffix("\n").unwrap();
    let mut i = Instant::now();
    println!(
        "day2.1: {}, Time spent: {}µs",
        Puzzle::solve_part1(input),
        i.elapsed().as_micros()
    );
    i = Instant::now();
    println!(
        "day2.2: {}, Time spent: {}µs",
        Puzzle::solve_part2(input),
        i.elapsed().as_micros()
    )
}
