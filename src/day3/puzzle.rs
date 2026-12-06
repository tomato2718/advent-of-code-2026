pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: Vec<Vec<char>>) -> u32 {
        let mut count = 0;
        let (rows, cols) = (input[0].len(), input.len());
        let forest = Forest::new(input);
        for row in 0..rows {
            for col in 0..cols {
                for i in 1..(rows - row).min(cols - col) {
                    if forest.is_square(col, row)
                        && forest.is_square(col, row + i)
                        && forest.is_square(col + i, row)
                        && forest.is_square(col + i, row + i)
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    pub fn solve_part2(input: Vec<Vec<char>>) -> u32 {
        let mut count = 0;
        let (rows, cols) = (input[0].len(), input.len());
        let forest = Forest::new(input);
        for row in 0..rows {
            for col in 0..cols {
                for i in 1..(rows - row).min(cols - col) {
                    for rotate in 0..=col {
                        if forest.is_square(col, row)
                            && forest.is_square(col + i, row + rotate)
                            && forest.is_square(col - rotate, row + i)
                            && forest.is_square(col + i - rotate, row + i + rotate)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}

struct Forest {
    grid: Vec<Vec<char>>,
}

impl Forest {
    pub fn new(grid: Vec<Vec<char>>) -> Self {
        Self { grid }
    }

    pub fn is_square(&self, x: usize, y: usize) -> bool {
        if x >= self.grid[0].len() {
            return false;
        }
        if y >= self.grid.len() {
            return false;
        }
        self.grid[y][x] == '#'
    }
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
    fn test_part2() {
        assert_eq!(
            Puzzle::solve_part2(vec![
                vec!['#', '.', '.', '#', '.', '.', '#'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['#', '.', '.', '#', '.', '.', '#'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '.', '.', '.'],
                vec!['#', '.', '.', '#', '.', '.', '#'],
            ]),
            6
        );
        assert_eq!(
            Puzzle::solve_part2(vec![
                vec!['.', '.', '#', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '#', '.', '.'],
                vec!['.', '#', '.', '.', '.', '.', '#'],
                vec!['.', '.', '.', '#', '.', '.', '.'],
                vec!['#', '.', '.', '.', '.', '#', '.'],
                vec!['.', '.', '#', '.', '.', '.', '.'],
                vec!['.', '.', '.', '.', '#', '.', '.'],
            ]),
            6
        );
        assert_eq!(
            Puzzle::solve_part2(vec![
                vec!['#', '.', '#', '#', '#'],
                vec!['.', '#', '#', '.', '#'],
                vec!['#', '#', '.', '#', '#'],
                vec!['.', '#', '.', '#', '.'],
                vec!['.', '#', '#', '.', '#'],
            ]),
            5
        );
    }
}
