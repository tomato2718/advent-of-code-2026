use std::fmt::Debug;

pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: Vec<&str>) -> u32 {
        input
            .into_iter()
            .map(|line| {
                let target: Vec<u8> = line.bytes().chain(b"?".repeat(line.len())).collect();
                for width in 1..=line.len() {
                    let mut pattern = Pattern::new(width);

                    if target.windows(width).step_by(width).all(|s| pattern.fit(s)) {
                        return width as u32;
                    }
                }
                panic!("Shouldn't be here")
            })
            .sum()
    }

    pub fn solve_part2(input: Vec<&str>) -> u32 {
        Self::solve_part1(vec![&input.concat()])
    }
}

struct Pattern {
    base: Vec<u8>,
}

impl Pattern {
    pub fn new(size: usize) -> Self {
        Self {
            base: vec![b'?'; size],
        }
    }

    pub fn fit(&mut self, target: &[u8]) -> bool {
        for (b, t) in self
            .base
            .iter_mut()
            .zip(target)
            .filter(|(_, t)| **t != b'?')
        {
            if *b == b'?' {
                *b = *t;
            }
            if b != t {
                return false;
            }
        }
        true
    }
}

impl Debug for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", String::from_utf8(self.base.clone()).unwrap())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            Puzzle::solve_part1(vec![
                "rgbrgbrgbr", //3
                "?rv",        //2
                "o??v???y",   //5
                "??bg?v??",   //4
                "??b?????",   //1
                "???",        //1
            ]),
            16
        );
        assert_eq!(Puzzle::solve_part1(vec!["??r?g"]), 3);
        assert_eq!(Puzzle::solve_part1(vec!["??"]), 1);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Puzzle::solve_part1(vec![
                "rgbrgbrgbr",
                "?rv",
                "o??v???y",
                "??bg?v??",
                "??b?????",
                "???"
            ]),
            16
        );
    }
}
