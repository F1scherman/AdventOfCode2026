use crate::util::{Day, DayNumber};

pub struct Day10;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum CellType {
    Crystal,
    Path,
    Shelter,
    Robot,
}

type Region = Vec<Vec<CellType>>;

impl Day10 {
    fn parse_input(&self, raw_input: &str) -> Vec<Region> {
        let line_iter = raw_input.lines().map(|line| {
            if line.is_empty() {
                vec![]
            } else {
                line.chars()
                    .map(|c| match c {
                        '#' => CellType::Crystal,
                        'S' => CellType::Shelter,
                        '@' => CellType::Robot,
                        '.' => CellType::Path,
                        _ => unreachable!(),
                    })
                    .collect::<Vec<CellType>>()
            }
        });

        let mut counter = 0;
        let mut regions = vec![vec![]];

        for row in line_iter {
            if row.is_empty() {
                counter += 1;
                regions.push(vec![]);
            } else {
                regions[counter].push(row);
            }
        }

        regions
    }

    fn bfs(&self, region: &Region, robot_index: (usize, usize)) -> usize {
        let mut q = std::collections::VecDeque::new();
        let mut visited = std::collections::HashMap::new();
        let mut shelter_coords = None;
        visited.insert(robot_index, 0usize);
        q.push_back(robot_index);

        'q_loop: while !q.is_empty() {
            let curr = q.pop_front().unwrap();
            let neighbors = vec![
                (curr.0.saturating_sub(1), curr.1),
                (curr.0, curr.1.saturating_sub(1)),
                (curr.0 + 1, curr.1),
                (curr.0, curr.1 + 1),
            ];

            for neighbor in neighbors.into_iter() {
                if visited.contains_key(&neighbor) {
                    continue;
                }
                if region[neighbor.0][neighbor.1] == CellType::Crystal {
                    continue;
                }
                visited.insert(neighbor, visited.get(&curr).unwrap() + 1);
                if region[neighbor.0][neighbor.1] == CellType::Shelter {
                    shelter_coords = Some(neighbor);
                    break 'q_loop;
                }
                q.push_back(neighbor);
            }
        }

        if let Some(target) = shelter_coords {
            *visited.get(&target).unwrap()
        } else {
            panic!()
        }
    }
}

impl Day for Day10 {
    fn number(&self) -> DayNumber {
        10
    }

    fn title(&self) -> &'static str {
        "Icy Expanse"
    }

    fn part_1(&self, input: &str) -> String {
        let regions = self.parse_input(input);

        regions
            .into_iter()
            .map(|region| {
                let robot_coords = region.iter().enumerate().flat_map(|(row_idx, row)| {
                    row.iter().enumerate().filter_map(move |(col_idx, cell)| {
                        if *cell == CellType::Robot {
                            Some((row_idx, col_idx))
                        } else {
                            None
                        }
                    })
                });
                robot_coords
                    .map(|robot| self.bfs(&region, robot))
                    .sum::<usize>()
            })
            .product::<usize>()
            .to_string()
    }

    fn part_2(&self, _input: &str) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day10;
        const REGIONS: &'static str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        assert_eq!(day.part_1(REGIONS), "48384".to_string());
    }
}
