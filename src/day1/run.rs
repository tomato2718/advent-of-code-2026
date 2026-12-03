use super::puzzle::Puzzle;
use std::time::Instant;

pub fn run(raw: String) {
    let input = raw
        .lines()
        .map(|n| n.parse().expect("Invalid input file"))
        .collect();
    let i = Instant::now();
    println!(
        "day1.1: {}, Time spent: {}µs",
        Puzzle::solve(input),
        i.elapsed().as_micros()
    )
}
