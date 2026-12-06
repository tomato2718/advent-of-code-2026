use super::puzzle::Puzzle;
use std::time::Instant;

pub fn run(raw: String) {
    let input: Vec<Vec<char>> = raw.lines().map(|line| line.chars().collect()).collect();
    let mut i = Instant::now();
    println!(
        "day3.1: {}, Time spent: {}µs",
        Puzzle::solve_part1(input.clone()),
        i.elapsed().as_micros()
    );
    i = Instant::now();
    println!(
        "day1.2: {}, Time spent: {}µs",
        Puzzle::solve_part2(input),
        i.elapsed().as_micros()
    )
}
