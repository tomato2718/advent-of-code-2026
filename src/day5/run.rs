use super::puzzle::Puzzle;
use std::time::Instant;

pub fn run(raw: String) {
    let input: Vec<&str> = raw.strip_suffix("\n").unwrap().split(" ").collect();
    let mut i = Instant::now();
    println!(
        "day5.1: {}, Time spent: {}µs",
        Puzzle::solve_part1(input.clone()),
        i.elapsed().as_micros()
    );
    // i = Instant::now();
    // println!(
    //     "day5.2: {}, Time spent: {}µs",
    //     Puzzle::solve_part2(input),
    //     i.elapsed().as_micros()
    // )
}
