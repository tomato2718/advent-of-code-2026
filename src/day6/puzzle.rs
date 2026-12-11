use std::collections::HashMap;

pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: HashMap<u32, Vec<u32>>) -> u32 {
        todo!()
    }

    pub fn solve_part2(input: HashMap<u32, Vec<u32>>) -> u32 {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let input = HashMap::from_iter([
            (7, vec![8]),
            (6, vec![9, 8]),
            (1, vec![4, 6]),
            (5, vec![7, 6, 2]),
            (9, vec![2, 4]),
            (3, vec![1]),
            (8, vec![3]),
        ]);

        assert_eq!(Puzzle::solve_part1(input), 6);
    }

    #[test]
    fn test_part2() {}
}
