use advent_of_code_2026::*;
use std::fs::read_to_string;

fn main() {
    ([
        ("day1", day1::run as fn(String)),
        ("day2", day2::run),
        ("day3", day3::run),
        ("day4", day4::run),
        ("day5", day5::run),
        ("day6", day6::run),
    ])
    .into_iter()
    .for_each(|(filename, runnable)| runnable(read_file(filename)));
}

fn read_file(name: &str) -> String {
    match read_to_string(format!(".inputs/{}.txt", name)) {
        Ok(s) => s,
        _ => panic!("Failed to open file"),
    }
}
