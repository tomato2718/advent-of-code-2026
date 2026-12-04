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
        todo!()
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
    fn test_part2() {}
}
