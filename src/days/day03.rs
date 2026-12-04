use std::collections::HashMap;

use crate::util::{Day, DayNumber};

pub struct Day03;

type Coordinate = (usize, usize);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Vector {
    x: i64,
    y: i64,
}

impl Vector {
    fn build_from_coords(a: Coordinate, b: Coordinate) -> Self {
        Self {
            x: (b.0 as i64) - (a.0 as i64),
            y: (b.1 as i64) - (a.1 as i64),
        }
    }

    fn magnitude(&self) -> i64 {
        self.x.abs() + self.y.abs()
    }

    fn add(&self, b: Self) -> Self {
        Vector {
            x: self.x + b.x,
            y: self.y + b.y,
        }
    }

    fn rotate_90cw(&self) -> Self {
        Vector {
            x: self.y,
            y: -self.x,
        }
    }

    fn has_zero(&self) -> bool {
        self.x == 0 || self.y == 0
    }

    fn forms_corner(&self, b: Self) -> bool {
        self.rotate_90cw() == b || b.rotate_90cw() == *self
    }

    fn find_coord(&self, origin: Coordinate) -> Coordinate {
        (
            (self.x + (origin.0 as i64)) as usize,
            (self.y + (origin.1 as i64)) as usize,
        )
    }
}

struct TreeGraph {
    trees: Vec<Coordinate>,
    pseudo_matrix: Vec<Vec<Vector>>,
}

impl TreeGraph {
    fn build(trees: Vec<Coordinate>) -> Self {
        let pseudo_matrix: Vec<Vec<_>> = trees
            .iter()
            .enumerate()
            .map(|(i, curr_tree)| {
                trees[i + 1..]
                    .iter()
                    .map(|next_tree| Vector::build_from_coords(*curr_tree, *next_tree))
                    .collect()
            })
            .collect();

        Self {
            trees,
            pseudo_matrix,
        }
    }

    fn solve(&self, allow_rotations: bool) -> usize {
        self.pseudo_matrix
            .iter()
            .enumerate()
            .map(|(curr, row)| {
                let mut magnitude_map = HashMap::new();
                row.iter().enumerate().for_each(|(idx, vector)| {
                    let next = idx + curr + 1;
                    magnitude_map
                        .entry(vector.magnitude())
                        .or_insert(Vec::new())
                        .push((next, vector));
                });

                // magnitude_map pigeonhole sorts like-magnitudes
                let potential_coords = magnitude_map
                    .iter()
                    .filter_map(|(_magnitude, same_magnitude_vec)| {
                        // If this map doesn't have at least 2 entries, skip (no possible corner)
                        if same_magnitude_vec.len() < 2 {
                            None
                        } else {
                            Some(
                                same_magnitude_vec
                                    .iter()
                                    .filter(|(_, vector)| allow_rotations || vector.has_zero())
                                    .enumerate()
                                    .flat_map(|(i, (_, vector_a))| {
                                        same_magnitude_vec[i + 1..]
                                            .iter()
                                            .filter(|(_, vector_b)| {
                                                vector_a.forms_corner(**vector_b)
                                            })
                                            .map(|(_, vector_b)| {
                                                vector_a
                                                    .add(**vector_b)
                                                    .find_coord(self.trees[curr])
                                            })
                                    }),
                            )
                        }
                    })
                    .flatten();
                potential_coords
                    .map(|coord| Vector::build_from_coords(self.trees[curr], coord))
                    .filter(|vector| row.contains(vector))
                    .count()
            })
            .sum()
    }
}

impl Day03 {
    fn parse_input(&self, raw_input: &str) -> TreeGraph {
        let trees =
            raw_input
                .lines()
                .enumerate()
                .flat_map(|(x, line)| {
                    line.chars().enumerate().filter_map(move |(y, cell)| {
                        if cell == '#' { Some((x, y)) } else { None }
                    })
                })
                .collect::<Vec<Coordinate>>();

        TreeGraph::build(trees)
    }
}

impl Day for Day03 {
    fn number(&self) -> DayNumber {
        3
    }

    fn title(&self) -> &'static str {
        "Foggy Forest"
    }

    fn part_1(&self, input: &str) -> String {
        let tree_graph = self.parse_input(input);
        tree_graph.solve(false).to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let tree_graph = self.parse_input(input);
        tree_graph.solve(true).to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day03;
        const FOREST: &'static str = "#...#
.....
.....
.....
#...#";

        assert_eq!(day.part_1(FOREST), 1.to_string());
    }

    #[test]
    fn test_part_one_sample2() {
        let day = Day03;
        const FOREST: &'static str = ".#..#
.....
.....
.#..#
.....";

        assert_eq!(day.part_1(FOREST), 1.to_string());
    }

    #[test]
    fn test_part_one_sample3() {
        let day = Day03;
        const FOREST: &'static str = "#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(day.part_1(FOREST), 1.to_string());
    }

    #[test]
    fn test_part_one_sample4() {
        let day = Day03;
        const FOREST: &'static str = ".##..
.##.#
.....
#.##.
..##.";

        assert_eq!(day.part_1(FOREST), 2.to_string());
    }

    #[test]
    fn test_part_one_sample5() {
        let day = Day03;
        const FOREST: &'static str = "#.#.#
.....
#.#.#
.....
#.#.#";

        assert_eq!(day.part_1(FOREST), 5.to_string());
    }

    #[test]
    fn test_part_one_sample6() {
        let day = Day03;
        const FOREST: &'static str = "#####
#####
#####
#####
#####";

        assert_eq!(day.part_1(FOREST), 30.to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day03;
        const FOREST: &'static str = "#...#
.....
.....
.....
#...#";

        assert_eq!(day.part_2(FOREST), 1.to_string());
    }

    #[test]
    fn test_part_two_sample2() {
        let day = Day03;
        const FOREST: &'static str = ".#...
....#
.....
#....
...#.";

        assert_eq!(day.part_2(FOREST), 1.to_string());
    }

    #[test]
    fn test_part_two_sample3() {
        let day = Day03;
        const FOREST: &'static str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(day.part_2(FOREST), 6.to_string());
    }

    #[test]
    fn test_part_two_sample4() {
        let day = Day03;
        const FOREST: &'static str = "#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(day.part_2(FOREST), 196.to_string());
    }

    #[test]
    fn test_part_two_sample5() {
        let day = Day03;
        const FOREST: &'static str = "..#..
.....
#...#
.....
..#..";

        assert_eq!(day.part_2(FOREST), 1.to_string());
    }
}
