use std::io::ErrorKind::InvalidInput;

pub struct Puzzle {}

// roygbv
impl Puzzle {
    pub fn solve_part1(input: &str) -> u32 {
        let mut prev = 0;
        input.chars().fold(0, |acc, c| {
            let index = Self::get_index(c);
            let distance = if index <= prev {
                6 + index - prev
            } else {
                index - prev
            };
            prev = index;
            acc + distance
        })
    }

    pub fn solve_part2(input: &str) -> u32 {
        let mut counter = [1, 0, 0, 0, 0, 0];
        input
            .chars()
            .for_each(|c| counter[Self::get_index(c) as usize] += 1);
        let same = counter
            .iter()
            .map(|count| if *count > 0 { count - 1 } else { 0 })
            .sum::<usize>()
            * 6;
        let move_ = {
            let mut move_ = 0;
            let mut zeroes = 0;
            for i in counter.iter().skip(1).skip_while(|count| **count == 0) {
                if *i == 0 {
                    zeroes += 1;
                } else {
                    move_ += 5 - zeroes;
                    zeroes = 0;
                }
            }
            move_
        };
        (same + move_) as u32
    }

    fn get_index(color: char) -> u32 {
        match color {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid input: {color}"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(Puzzle::solve_part1("roygbv"), 11);
        assert_eq!(Puzzle::solve_part1("vbgyor"), 30);
        assert_eq!(Puzzle::solve_part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Puzzle::solve_part2("vrvbvg"), 33);
        // assert_eq!(Puzzle::solve_part2("groovyyoyo"), 55);
        assert_eq!(Puzzle::solve_part2("roygbvroygbvroygbv"), 103);
    }
}
