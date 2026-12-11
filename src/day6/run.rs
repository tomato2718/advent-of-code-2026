use super::puzzle::Puzzle;
use std::collections::HashMap;
use std::time::Instant;

pub fn run(raw: String) {
    let input: HashMap<u32, Vec<u32>> = raw
        .lines()
        .map(|line| {
            let mut tmp = line.split("-");
            (
                tmp.next().unwrap().parse().unwrap(),
                tmp.next()
                    .unwrap()
                    .split(",")
                    .map(|n| n.parse().unwrap())
                    .collect(),
            )
        })
        .collect();
    let mut i = Instant::now();
    println!(
        "day6.1: {}, Time spent: {}µs",
        Puzzle::solve_part1(input.clone()),
        i.elapsed().as_micros()
    );
    // i = Instant::now();
    // println!(
    //     "day6.2: {}, Time spent: {}µs",
    //     Puzzle::solve_part2(input),
    //     i.elapsed().as_micros()
    // )
}
