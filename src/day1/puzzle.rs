pub struct Puzzle {}

impl Puzzle {
    pub fn solve(input: Vec<u32>) -> u32 {
        let mut seen = std::collections::HashMap::<u32, u16>::new();
        for i in input {
            if let Some(counter) = seen.get_mut(&i) {
                *counter += 1;
            } else {
                seen.insert(i, 0);
            }
        }
        let mut res = seen.into_iter().collect::<Vec<(u32, u16)>>();
        res.sort_unstable_by(|(_, count_left), (_, count_right)| count_left.cmp(count_right));
        res.into_iter()
            .rev()
            .take(3)
            .fold(1, |product, (n, _)| product * n)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example() {
        let example = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(Puzzle::solve(example), 186276);
    }
}
