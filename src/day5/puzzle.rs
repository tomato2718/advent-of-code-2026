use std::collections::HashSet;

pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: Vec<&str>) -> u32 {
        let instructions: Vec<Instruction> =
            input.iter().map(|s| Instruction::from_str(s)).collect();
        let mut res: HashSet<u32> = HashSet::new();
        res.insert(0);
        for _ in 0..3 {
            res.extend(res.clone().iter().flat_map(|&n| {
                instructions
                    .iter()
                    .map(|i| i.operate(n))
                    .filter(|&res| res != 0)
                    .collect::<Vec<u32>>()
            }));
        }

        res.into_iter().sum::<u32>()
    }

    pub fn solve_part2(input: Vec<&str>) -> u32 {
        let instructions: Vec<Instruction> =
            input.iter().map(|s| Instruction::from_str(s)).collect();
        let mut res: HashSet<u32> = HashSet::new();
        res.insert(0);
        let mut size = 1;
        loop {
            res.extend(res.clone().iter().flat_map(|&n| {
                instructions
                    .iter()
                    .map(|i| i.operate(n))
                    .filter(|&res| res > 0 && res < 10000)
                    .collect::<Vec<u32>>()
            }));
            if res.len() == size {
                break;
            } else {
                size = res.len()
            }
        }

        res.into_iter().sum::<u32>()
    }
}

struct Instruction {
    operation: Box<dyn Fn(u32) -> u32>,
}

impl Instruction {
    pub fn from_str(input: &str) -> Self {
        let input = input.replace("[", "").replace("]", "");
        if input.contains('*') {
            let o = input[1..].parse::<u32>().unwrap();
            return Self {
                operation: Box::new(move |n| n * o),
            };
        }
        if input.contains('/') {
            let o = input[1..].parse::<u32>().unwrap();
            return Self {
                operation: Box::new(move |n| n / o),
            };
        }
        if input.contains("->") {
            let (a, b) = (input[0..1].to_string(), input[3..].to_string());
            return Self {
                operation: Box::new(move |n| n.to_string().replace(&a, &b).parse().unwrap()),
            };
        }
        if input.contains("oct") {
            return Self {
                operation: Box::new(|n| format!("{:o}", n).parse().unwrap()),
            };
        }
        if input.contains("bksp") {
            return Self {
                operation: Box::new(|n| n / 10),
            };
        }
        let o = input.parse::<u32>().unwrap();
        Self {
            operation: Box::new(move |n| 10 * n + o),
        }
    }

    fn operate(&self, input: u32) -> u32 {
        self.operation.as_ref()(input)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let input = vec!["[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"];

        assert_eq!(Puzzle::solve_part1(input), 4268)
    }

    #[test]
    fn test_part2() {
        let input = vec!["[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"];

        assert_eq!(Puzzle::solve_part2(input), 35332647)
    }

    #[test]
    fn test_instruction() {
        assert_eq!(Instruction::from_str("[3]").operate(0), 3);
        assert_eq!(Instruction::from_str("[3]").operate(3), 33);
        assert_eq!(Instruction::from_str("[*11]").operate(0), 0);
        assert_eq!(Instruction::from_str("[*11]").operate(123), 1353);
        assert_eq!(Instruction::from_str("[/7]").operate(118), 16);
        assert_eq!(Instruction::from_str("[/7]").operate(16), 2);
        assert_eq!(Instruction::from_str("[1->8]").operate(101), 808);
        assert_eq!(Instruction::from_str("[oct]").operate(123), 173);
        assert_eq!(Instruction::from_str("[oct]").operate(173), 255);
        assert_eq!(Instruction::from_str("[bksp]").operate(26), 2);
        assert_eq!(Instruction::from_str("[bksp]").operate(2), 0);
    }
}
