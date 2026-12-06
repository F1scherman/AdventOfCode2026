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

        let target_coord = self
            .find_target_coord(&matrix, shifted_target_id, coord1, coord2, coord3)
            .expect("expected a unique target coordinate");

        // rust-analyzer is buggy here if you don't use result, for some reason
        let result = format!("{},{}", target_coord.0, target_coord.1);
        result
    }

    fn find_target_coord(
        &self,
        matrix: &[Vec<bool>],
        target_id: usize,
        coord1: (usize, usize),
        coord2: (usize, usize),
        coord3: (usize, usize),
    ) -> Option<(usize, usize)> {
        let corner_ids: Vec<usize> = (0..matrix.len())
            .filter(|&v| matrix[v].iter().filter(|x| **x).count() == 2)
            .collect();
        if corner_ids.len() != 4 {
            return None;
        }

        let one_to_two = self.bfs(matrix, 0, 1).len() - 1;
        let length_of_edge = self.manhattan_distance(coord1, coord2) / one_to_two;

        let one_to_target = (self.bfs(matrix, 0, target_id).len() - 1) * length_of_edge;
        let two_to_target = (self.bfs(matrix, 1, target_id).len() - 1) * length_of_edge;
        let three_to_target = (self.bfs(matrix, 2, target_id).len() - 1) * length_of_edge;

        // Find side lengths of the grid
        let mut c0_to_others: Vec<usize> = corner_ids[1..]
            .iter()
            .map(|&c| (self.bfs(matrix, corner_ids[0], c).len() - 1) * length_of_edge)
            .collect();
        c0_to_others.sort_unstable();
        let (side_a, side_b) = (c0_to_others[0], c0_to_others[1]);

        // Sort manhattan distances from the 3 known vertices to each corner
        let mut corner_dists: Vec<[usize; 3]> = corner_ids
            .iter()
            .map(|&c| {
                [
                    (self.bfs(matrix, 0, c).len() - 1) * length_of_edge,
                    (self.bfs(matrix, 1, c).len() - 1) * length_of_edge,
                    (self.bfs(matrix, 2, c).len() - 1) * length_of_edge,
                ]
            })
            .collect();
        corner_dists.sort_unstable();

        // Determine origin in min_x, min_y based on known coords and corners
        let orientations = if side_a == side_b {
            vec![(side_a, side_b)]
        } else {
            vec![(side_a, side_b), (side_b, side_a)]
        };

        let valid_box = self.get_grid_bounds(
            coord1,
            coord2,
            coord3,
            length_of_edge,
            &orientations,
            &corner_dists,
        );

        // Pair each corner vertex ID with its exact (x, y) coordinate from box_corners
        let (min_x, min_y, span_x, span_y) = valid_box;

        let paired_corners = self.pair_corner_ids(
            matrix,
            valid_box,
            coord1,
            coord2,
            coord3,
            length_of_edge,
            &corner_ids,
        )?;

        // Precompute exact BFS distance from target to each specific corner
        let target_corner_dists: Vec<((usize, usize), usize)> = paired_corners
            .iter()
            .map(|&(c, bc)| {
                let dist = (self.bfs(matrix, target_id, c).len() - 1) * length_of_edge;
                (bc, dist)
            })
            .collect();

        let mut matches = Vec::new();
        for trial_x in (min_x..=(min_x + span_x)).step_by(length_of_edge.max(1)) {
            for trial_y in (min_y..=(min_y + span_y)).step_by(length_of_edge.max(1)) {
                let candidate = (trial_x, trial_y);

                let matches_all_corners = target_corner_dists
                    .iter()
                    .all(|&(bc, dist)| self.manhattan_distance(candidate, bc) == dist);

                if matches_all_corners
                    && self.manhattan_distance(coord1, candidate) == one_to_target
                    && self.manhattan_distance(coord2, candidate) == two_to_target
                    && self.manhattan_distance(coord3, candidate) == three_to_target
                {
                    matches.push(candidate);
                }
            }
        }

        if matches.len() == 1 {
            Some(matches[0])
        } else {
            None
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn pair_corner_ids(
        &self,
        matrix: &[Vec<bool>],
        valid_box: (usize, usize, usize, usize),
        coord1: (usize, usize),
        coord2: (usize, usize),
        coord3: (usize, usize),
        length_of_edge: usize,
        corner_ids: &[usize],
    ) -> Option<Vec<(usize, (usize, usize))>> {
        let (min_x, min_y, span_x, span_y) = valid_box;
        let box_corners = [
            (min_x, min_y),
            (min_x + span_x, min_y),
            (min_x, min_y + span_y),
            (min_x + span_x, min_y + span_y),
        ];

        let mut paired_corners: Vec<(usize, (usize, usize))> = Vec::with_capacity(4);
        for &c in corner_ids {
            let sig = [
                (self.bfs(matrix, 0, c).len() - 1) * length_of_edge,
                (self.bfs(matrix, 1, c).len() - 1) * length_of_edge,
                (self.bfs(matrix, 2, c).len() - 1) * length_of_edge,
            ];
            let matched_bc = box_corners
                .iter()
                .find(|&&bc| {
                    [
                        self.manhattan_distance(coord1, bc),
                        self.manhattan_distance(coord2, bc),
                        self.manhattan_distance(coord3, bc),
                    ] == sig
                })
                .copied()?;
            paired_corners.push((c, matched_bc));
        }
        Some(paired_corners)
    }

    fn get_grid_bounds(
        &self,
        coord1: (usize, usize),
        coord2: (usize, usize),
        coord3: (usize, usize),
        length_of_edge: usize,
        orientations: &[(usize, usize)],
        corner_dists: &[[usize; 3]],
    ) -> (usize, usize, usize, usize) {
        let mut valid_boxes = Vec::new();
        for (span_x, span_y) in orientations {
            let search_min_x = coord1.0.saturating_sub(*span_x);
            let search_max_x = coord1.0;
            let search_min_y = coord1.1.saturating_sub(*span_y);
            let search_max_y = coord1.1;

            for min_x in search_min_x..=search_max_x {
                if min_x.abs_diff(coord1.0) % length_of_edge != 0 {
                    continue;
                }
                for min_y in search_min_y..=search_max_y {
                    if min_y.abs_diff(coord1.1) % length_of_edge != 0 {
                        continue;
                    }

                    let coords_inside = [coord1, coord2, coord3].iter().all(|&(cx, cy)| {
                        cx >= min_x && cx <= min_x + span_x && cy >= min_y && cy <= min_y + span_y
                    });
                    if !coords_inside {
                        continue;
                    }

                    let box_corners = [
                        (min_x, min_y),
                        (min_x + span_x, min_y),
                        (min_x, min_y + span_y),
                        (min_x + span_x, min_y + span_y),
                    ];

                    let mut trial_dists: Vec<[usize; 3]> = box_corners
                        .iter()
                        .map(|&bc| {
                            [
                                self.manhattan_distance(coord1, bc),
                                self.manhattan_distance(coord2, bc),
                                self.manhattan_distance(coord3, bc),
                            ]
                        })
                        .collect();
                    trial_dists.sort_unstable();

                    if trial_dists == corner_dists {
                        valid_boxes.push((min_x, min_y, *span_x, *span_y));
                    }
                }
            }
        }

        // The sole element in valid_boxes should be the actual grid bounds
        if valid_boxes.len() != 1 {
            panic!();
        }

        valid_boxes[0]
    }

    fn manhattan_distance(&self, coord1: (usize, usize), coord2: (usize, usize)) -> usize {
        coord1.0.abs_diff(coord2.0) + coord1.1.abs_diff(coord2.1)
    }

    fn bfs(&self, matrix: &[Vec<bool>], source: usize, target: usize) -> Vec<usize> {
        if source == target {
            return vec![source];
        }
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
            q.extend(neighbors);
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
