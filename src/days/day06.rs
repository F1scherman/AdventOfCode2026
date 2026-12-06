use crate::util::{Day, DayNumber};

use regex::Regex;

pub struct Day06;

impl Day06 {
    fn parse_input(&self, raw_input: &str) -> Vec<Vec<bool>> {
        let mut max_id = 0;
        let number_getter = Regex::new(r"(\d+)-(\d+)(?:,(\d+))?(?:,(\d+))?(?:,(\d+))?").unwrap();

        let parsed_lines = raw_input
            .lines()
            .map(|line| {
                let captures = number_getter.captures(line).unwrap();
                let mut captures_iter = captures.iter().skip(1).flatten();
                let root = captures_iter
                    .next()
                    .unwrap()
                    .as_str()
                    .parse::<usize>()
                    .unwrap();
                max_id = std::cmp::max(max_id, root);
                let edges_vec = captures_iter
                    .map(|capture| capture.as_str().parse::<usize>().unwrap())
                    .collect::<Vec<usize>>();
                edges_vec
                    .iter()
                    .for_each(|x| max_id = std::cmp::max(max_id, *x));

                (root, edges_vec)
            })
            .collect::<Vec<_>>();

        let mut matrix = vec![vec![false; max_id]; max_id];
        parsed_lines.into_iter().for_each(|(root, edges)| {
            edges.into_iter().for_each(|edge| {
                matrix[root - 1][edge - 1] = true;
                matrix[edge - 1][root - 1] = true;
            });
        });

        matrix
    }

    fn part_2_driver(
        &self,
        input: &str,
        target_id: usize,
        coord1: (usize, usize),
        coord2: (usize, usize),
        coord3: (usize, usize),
    ) -> String {
        let matrix = self.parse_input(input);
        let shifted_target_id = target_id - 1;

        let one_to_two = self.bfs(&matrix, 0, 1).len() - 1;

        println!(
            "{}, {}",
            self.manhattan_distance(coord1, coord2),
            one_to_two
        );
        let length_of_edge = self.manhattan_distance(coord1, coord2) / one_to_two;

        let one_to_target = (self.bfs(&matrix, 0, shifted_target_id).len() - 1) * length_of_edge;
        let two_to_target = (self.bfs(&matrix, 1, shifted_target_id).len() - 1) * length_of_edge;
        let three_to_target = (self.bfs(&matrix, 2, shifted_target_id).len() - 1) * length_of_edge;

        let matrix_dim = matrix.len().isqrt();

        let mut successful_trials = Vec::new();

        for trial_x in (coord1.0.saturating_sub(matrix_dim * length_of_edge))
            ..(coord1.0 + matrix_dim * length_of_edge)
        {
            for trial_y in (coord1.1.saturating_sub(matrix_dim * length_of_edge))
                ..(coord1.1 + matrix_dim * length_of_edge)
            {
                if self.manhattan_distance(coord1, (trial_x, trial_y)) == one_to_target
                    && self.manhattan_distance(coord2, (trial_x, trial_y)) == two_to_target
                    && self.manhattan_distance(coord3, (trial_x, trial_y)) == three_to_target
                {
                    successful_trials.push((trial_x, trial_y));
                }
            }
        }

        if successful_trials.len() != 1 {
            // Ok so in the current solution, this actually gives 10 outputs (for my input), so I'm missing a constraint.
            // It is correct based on trial and error, and the outputs are all in a line. There might have to be some other
            // geometric step to verify based on pythagorean theorem or something
            println!("{:?}", successful_trials);
            panic!();
        }

        format!("{},{}", successful_trials[0].0, successful_trials[0].1)
    }

    fn manhattan_distance(&self, coord1: (usize, usize), coord2: (usize, usize)) -> usize {
        coord1.0.abs_diff(coord2.0) + coord1.1.abs_diff(coord2.1)
    }

    fn bfs(&self, matrix: &[Vec<bool>], source: usize, target: usize) -> Vec<usize> {
        let mut q = std::collections::VecDeque::from([source]);
        let mut visited_from = std::collections::HashMap::new();

        while !q.is_empty() {
            let curr = q.pop_front().unwrap();
            if curr == target {
                break;
            }
            let neighbors = matrix[curr]
                .iter()
                .enumerate()
                .filter_map(|(id, is_edge)| {
                    if *is_edge && !visited_from.contains_key(&id) {
                        Some(id)
                    } else {
                        None
                    }
                })
                .collect::<Vec<usize>>();
            neighbors.iter().for_each(|x| {
                visited_from.insert(*x, curr);
            });
            q.extend(neighbors.into_iter());
        }

        let mut path = vec![target];
        loop {
            path.push(*visited_from.get(path.last().unwrap()).unwrap());
            if *path.last().unwrap() == source {
                break;
            }
        }
        path.reverse();
        path
    }
}

impl Day for Day06 {
    fn number(&self) -> DayNumber {
        6
    }

    fn title(&self) -> &'static str {
        "Obscured Airfield"
    }

    fn part_1(&self, input: &str) -> String {
        let mut matrix = self.parse_input(input);
        let mut removed_ids = std::collections::HashSet::new();

        loop {
            let removable_ids = matrix
                .iter()
                .enumerate()
                .filter(|(id, row)| {
                    (row.iter().filter(|x| **x).count() < 4) && !removed_ids.contains(id)
                })
                .map(|(id, _row)| id)
                .collect::<Vec<usize>>();

            if removable_ids.len() == 1 {
                return (removable_ids[0] + 1).to_string();
            }

            removable_ids.into_iter().for_each(|id| {
                (0..matrix.len()).for_each(|edge| {
                    matrix[edge][id] = false;
                    matrix[id][edge] = false;
                });
                removed_ids.insert(id);
            });
        }
    }

    fn part_2(&self, input: &str) -> String {
        self.part_2_driver(input, 2026, (47, 30), (29, 59), (56, 35))
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day06;
        const LIGHTS: &'static str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        assert_eq!(day.part_1(LIGHTS), 6.to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day06;
        const LIGHTS: &'static str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        assert_eq!(
            day.part_2_driver(LIGHTS, 7, (11, 20), (10, 22), (12, 20)),
            "12,22".to_string()
        );
    }
}
