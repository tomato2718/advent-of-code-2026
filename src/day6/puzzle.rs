use std::collections::HashMap;

pub struct Puzzle {}

impl Puzzle {
    pub fn solve_part1(input: HashMap<u32, Vec<u32>>) -> u32 {
        let connections = Self::arrange_connections(&input);
        let corners = Self::find_corners(&connections);
        let side_length = (connections.len() as f32).sqrt() as u32 - 1;
        let distance = Self::find_distance(&connections);
        for (k, v) in distance {
            if corners
                .iter()
                .all(|corner| v.get(corner).unwrap() == &side_length)
            {
                return k;
            }
        }
        panic!("Invalid graph");
    }

    pub fn solve_part2(input: HashMap<u32, Vec<u32>>) -> u32 {
        todo!()
    }

    fn arrange_connections(input: &HashMap<u32, Vec<u32>>) -> HashMap<u32, Vec<u32>> {
        let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
        for (k, v) in input.iter().flat_map(|(k, v)| v.iter().map(|n| (*k, *n))) {
            if let Some(i) = connections.get_mut(&k)
                && !i.contains(&v)
            {
                i.push(v);
            } else {
                connections.insert(k, vec![v]);
            }
            if let Some(i) = connections.get_mut(&v)
                && !i.contains(&k)
            {
                i.push(k);
            } else {
                connections.insert(v, vec![k]);
            }
        }
        for (_, v) in connections.iter_mut() {
            v.sort();
        }
        connections
    }

    fn find_distance(connections: &HashMap<u32, Vec<u32>>) -> HashMap<u32, HashMap<u32, u32>> {
        let mut dist: HashMap<u32, HashMap<u32, u32>> = {
            let base: HashMap<u32, u32> =
                HashMap::from_iter(connections.keys().map(|c| (*c, u32::MAX)));
            HashMap::from_iter(connections.keys().map(|c| (*c, base.clone())))
        };

        for (k, v) in dist.iter_mut() {
            *v.get_mut(k).unwrap() = 0;
        }
        for (node, connected) in connections {
            let d = dist.get_mut(node).unwrap();
            for c in connected {
                *d.get_mut(c).unwrap() = 1;
            }
        }

        for k in connections.keys() {
            for i in connections.keys() {
                for j in connections.keys() {
                    let (a, b, c) = (
                        dist.get(i).unwrap().get(j).unwrap(),
                        dist.get(i).unwrap().get(k).unwrap(),
                        dist.get(k).unwrap().get(j).unwrap(),
                    );
                    if *a > b.saturating_add(*c) {
                        *dist.get_mut(i).unwrap().get_mut(j).unwrap() = b + c;
                    }
                }
            }
        }

        dist
    }

    fn find_corners(connections: &HashMap<u32, Vec<u32>>) -> [u32; 4] {
        let mut corners = connections
            .iter()
            .filter(|(_, connected)| connected.len() == 2)
            .map(|(v, _)| *v)
            .take(4);
        [
            corners.next().unwrap(),
            corners.next().unwrap(),
            corners.next().unwrap(),
            corners.next().unwrap(),
        ]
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

    #[test]
    fn arrange_connections() {
        let input = HashMap::from_iter([
            (7, vec![8]),
            (6, vec![9, 8]),
            (1, vec![4, 6]),
            (5, vec![7, 6, 2]),
            (9, vec![2, 4]),
            (3, vec![1]),
            (8, vec![3]),
        ]);

        let connections = Puzzle::arrange_connections(&input);

        assert_eq!(
            connections,
            HashMap::from_iter([
                (1, vec![3, 4, 6]),
                (2, vec![5, 9]),
                (3, vec![1, 8]),
                (4, vec![1, 9]),
                (5, vec![2, 6, 7]),
                (6, vec![1, 5, 8, 9]),
                (7, vec![5, 8]),
                (8, vec![3, 6, 7]),
                (9, vec![2, 4, 6]),
            ])
        );
    }

    #[test]
    fn find_corners() {
        let connections = HashMap::from_iter([
            (1, vec![3, 4, 6]),
            (2, vec![5, 9]),
            (3, vec![1, 8]),
            (4, vec![1, 9]),
            (5, vec![2, 6, 7]),
            (6, vec![1, 5, 8, 9]),
            (7, vec![5, 8]),
            (8, vec![3, 6, 7]),
            (9, vec![2, 4, 6]),
        ]);

        let mut res = Puzzle::find_corners(&connections);
        res.sort();
        assert_eq!(res, [2, 3, 4, 7]);
    }
}
