use std::collections::HashMap;

pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: Vec<u32>) -> u32 {
        let counter = Self::create_counter(&input);
        let sorted = Self::create_sorted_counter(counter);
        sorted
            .into_iter()
            .rev()
            .take(3)
            .fold(1, |product, (n, _)| product * n)
    }

    pub fn solve_part2(input: Vec<u32>) -> u32 {
        let counter = Self::create_counter(&input);
        let sorted = Self::create_sorted_counter(counter);
        sorted
            .into_iter()
            .take(3)
            .fold(1, |product, (n, _)| product * n)
    }

    fn create_counter(input: &[u32]) -> HashMap<u32, u16> {
        let mut seen = std::collections::HashMap::<u32, u16>::new();
        for i in input {
            if let Some(counter) = seen.get_mut(&i) {
                *counter += 1;
            } else {
                seen.insert(*i, 0);
            }
        }
        seen
    }

    fn create_sorted_counter(counter: HashMap<u32, u16>) -> Vec<(u32, u16)> {
        let mut sorted = counter.into_iter().collect::<Vec<(u32, u16)>>();
        sorted.sort_unstable_by(|(_, count_left), (_, count_right)| count_left.cmp(count_right));
        sorted
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let example = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(Puzzle::solve_part1(example), 186276);
    }

    #[test]
    fn test_part2() {
        let example = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(Puzzle::solve_part2(example), 193050);
    }
}
