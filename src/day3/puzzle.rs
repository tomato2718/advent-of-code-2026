pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: Vec<Vec<char>>) -> u32 {
        let mut count = 0;
        for row in 0..input.len() {
            for col in 0..input[0].len() {
                for i in 1..(input.len() - row).min(input[0].len() - col) {
                    if [
                        input[row][col],
                        input[row + i][col],
                        input[row][col + i],
                        input[row + i][col + i],
                    ]
                    .iter()
                    .all(|c| *c == '#')
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    // pub fn solve_part2(input: Vec<Vec<char>>) -> u32 {}
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Puzzle::solve_part1(vec![
                vec!['#', '.', '#', '#', '#'],
                vec!['.', '#', '#', '.', '#'],
                vec!['#', '#', '.', '#', '#'],
                vec!['.', '#', '.', '#', '.'],
                vec!['.', '#', '#', '.', '#'],
            ]),
            1
        );

        assert_eq!(
            Puzzle::solve_part1(vec![
                vec!['.', '#', '#', '.', '.'],
                vec!['.', '#', '#', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['#', '.', '#', '#', '.'],
                vec!['.', '.', '#', '#', '.'],
            ]),
            2
        );

        assert_eq!(
            Puzzle::solve_part1(vec![
                vec!['#', '#', '#', '#', '#'],
                vec!['#', '#', '#', '#', '#'],
                vec!['#', '#', '#', '#', '#'],
                vec!['#', '#', '#', '#', '#'],
                vec!['#', '#', '#', '#', '#'],
            ]),
            30
        );
    }

    #[test]
    fn test_part2() {}
}
