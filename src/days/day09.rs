use rayon::{ThreadPool, prelude::*};

use crate::util::{Day, DayNumber};

pub struct Day09;

#[derive(PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Connection {
    NorthSouth,
    EastWest,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

#[derive(Clone, PartialEq, Eq)]
enum CellType {
    Obstruction,
    Damaged(Vec<Direction>),
    Solved(Connection),
}

impl Day09 {
    fn parse_input(&self, raw_input: &str) -> Vec<Vec<CellType>> {
        raw_input
            .lines()
            .map(|row| {
                row.chars()
                    .map(|x| match x {
                        '#' => CellType::Obstruction,
                        '.' => CellType::Damaged(vec![
                            Direction::North,
                            Direction::South,
                            Direction::West,
                            Direction::East,
                        ]),
                        other => CellType::Solved(match other {
                            'F' => Connection::SouthEast,
                            '7' => Connection::SouthWest,
                            'L' => Connection::NorthEast,
                            'J' => Connection::NorthWest,
                            '|' => Connection::NorthSouth,
                            '-' => Connection::EastWest,
                            _ => panic!(),
                        }),
                    })
                    .collect()
            })
            .collect()
    }

    fn clean_up_edges(&self, grid: &mut [Vec<CellType>]) {
        let start = 0;
        let end_rows = grid.len() - 1;
        let end_cols = grid[0].len() - 1;

        for row_idx in (start..=end_rows).step_by(end_rows - start) {
            // for col_idx in start..=end_cols {
            for (col_idx, item) in grid[row_idx]
                .iter_mut()
                .enumerate()
                .take(end_cols + 1)
                .skip(start)
            {
                let mut permissible_directions = vec![];
                if col_idx != end_cols {
                    permissible_directions.push(Direction::East)
                }
                if col_idx != start {
                    permissible_directions.push(Direction::West)
                }
                if row_idx != end_rows {
                    permissible_directions.push(Direction::South)
                }
                if row_idx != start {
                    permissible_directions.push(Direction::North)
                }
                *item = self.new_cell(item.clone(), permissible_directions)
            }
        }

        for (row_idx, item) in grid.iter_mut().enumerate().take(end_rows + 1).skip(start) {
            for col_idx in (start..=end_cols).step_by(end_cols - start) {
                let mut permissible_directions = vec![];
                if col_idx != end_cols {
                    permissible_directions.push(Direction::East)
                }
                if col_idx != start {
                    permissible_directions.push(Direction::West)
                }
                if row_idx != end_rows {
                    permissible_directions.push(Direction::South)
                }
                if row_idx != start {
                    permissible_directions.push(Direction::North)
                }
                item[col_idx] = self.new_cell(item[col_idx].clone(), permissible_directions)
            }
        }
    }

    fn reduce_possibilities(&self, grid: &mut [Vec<CellType>]) {
        let mut updates = Vec::new();

        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                if let CellType::Damaged(directions) = cell {
                    let permissible: Vec<_> = directions
                        .iter()
                        .copied()
                        .filter(|direction| match direction {
                            Direction::North => self.cell_has_direction(
                                grid[row_idx - 1][col_idx].clone(),
                                Direction::South,
                            ),
                            Direction::South => self.cell_has_direction(
                                grid[row_idx + 1][col_idx].clone(),
                                Direction::North,
                            ),
                            Direction::East => self.cell_has_direction(
                                grid[row_idx][col_idx + 1].clone(),
                                Direction::West,
                            ),
                            Direction::West => self.cell_has_direction(
                                grid[row_idx][col_idx - 1].clone(),
                                Direction::East,
                            ),
                        })
                        .collect();

                    updates.push((row_idx, col_idx, permissible));
                }
            }
        }

        for (row_idx, col_idx, permissible) in updates {
            let old_cell = grid[row_idx][col_idx].clone();
            let new_cell = self.new_cell(old_cell, permissible);
            grid[row_idx][col_idx] = new_cell;
        }
    }

    fn solve_new_deductions(&self, grid: &mut [Vec<CellType>]) {
        grid.iter_mut().for_each(|row| {
            row.iter_mut().for_each(|cell| {
                if let CellType::Damaged(directions) = cell.clone()
                    && directions.len() == 2
                {
                    let mut sorted_directions = directions.clone();
                    sorted_directions.sort();
                    let first = sorted_directions[0];
                    let second = sorted_directions[1];
                    *cell = CellType::Solved(match first {
                        Direction::North => match second {
                            Direction::South => Connection::NorthSouth,
                            Direction::East => Connection::NorthEast,
                            Direction::West => Connection::NorthWest,
                            _ => unreachable!(),
                        },
                        Direction::South => match second {
                            Direction::East => Connection::SouthEast,
                            Direction::West => Connection::SouthWest,
                            _ => unreachable!(),
                        },
                        Direction::East => Connection::EastWest,
                        _ => unreachable!(),
                    })
                }
            })
        });

        let mut updates = Vec::new();

        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                if let CellType::Damaged(directions) = cell {
                    let permissible: Vec<_> = directions
                        .iter()
                        .copied()
                        .filter(|direction| match direction {
                            Direction::North => {
                                self.cell_has_direction(
                                    grid[row_idx - 1][col_idx].clone(),
                                    Direction::South,
                                ) && self.cell_is_solved(grid[row_idx - 1][col_idx].clone())
                            }
                            Direction::South => {
                                self.cell_has_direction(
                                    grid[row_idx + 1][col_idx].clone(),
                                    Direction::North,
                                ) && self.cell_is_solved(grid[row_idx + 1][col_idx].clone())
                            }
                            Direction::East => {
                                self.cell_has_direction(
                                    grid[row_idx][col_idx + 1].clone(),
                                    Direction::West,
                                ) && self.cell_is_solved(grid[row_idx][col_idx + 1].clone())
                            }
                            Direction::West => {
                                self.cell_has_direction(
                                    grid[row_idx][col_idx - 1].clone(),
                                    Direction::East,
                                ) && self.cell_is_solved(grid[row_idx][col_idx - 1].clone())
                            }
                        })
                        .collect();

                    updates.push((row_idx, col_idx, permissible));
                }
            }
        }

        for (row_idx, col_idx, mut permissible) in updates {
            if permissible.len() == 2 {
                permissible.sort();
                let first = permissible[0];
                let second = permissible[1];

                grid[row_idx][col_idx] = CellType::Solved(match first {
                    Direction::North => match second {
                        Direction::South => Connection::NorthSouth,
                        Direction::East => Connection::NorthEast,
                        Direction::West => Connection::NorthWest,
                        _ => unreachable!(),
                    },
                    Direction::South => match second {
                        Direction::East => Connection::SouthEast,
                        Direction::West => Connection::SouthWest,
                        _ => unreachable!(),
                    },
                    Direction::East => Connection::EastWest,
                    _ => unreachable!(),
                });
            }
        }
    }

    fn calculate_cost(&self, grid: &[Vec<CellType>]) -> u64 {
        grid.iter()
            .enumerate()
            .map(|(row_num, row)| {
                row.iter()
                    .enumerate()
                    .map(|(col_num, cell)| match cell {
                        CellType::Solved(conn) => {
                            ((row_num + 1 + col_num * 1000)
                                * match conn {
                                    Connection::NorthSouth => 2,
                                    Connection::EastWest => 3,
                                    Connection::SouthEast => 5,
                                    Connection::SouthWest => 7,
                                    Connection::NorthEast => 11,
                                    Connection::NorthWest => 13,
                                }) as u64
                        }
                        _ => 0u64,
                    })
                    .sum::<u64>()
            })
            .sum()
    }

    fn new_cell(&self, old_cell: CellType, permissible_directions: Vec<Direction>) -> CellType {
        match old_cell {
            CellType::Damaged(old_vec) => CellType::Damaged(
                old_vec
                    .into_iter()
                    .filter(|item| permissible_directions.contains(item))
                    .collect(),
            ),
            other => other,
        }
    }

    fn cell_has_direction(&self, cell: CellType, direction: Direction) -> bool {
        match cell {
            CellType::Obstruction => false,
            CellType::Damaged(directions) => directions.contains(&direction),
            CellType::Solved(conn) => match direction {
                Direction::North => matches!(
                    conn,
                    Connection::NorthSouth | Connection::NorthWest | Connection::NorthEast
                ),
                Direction::South => matches!(
                    conn,
                    Connection::NorthSouth | Connection::SouthWest | Connection::SouthEast
                ),
                Direction::East => matches!(
                    conn,
                    Connection::EastWest | Connection::NorthEast | Connection::SouthEast
                ),
                Direction::West => matches!(
                    conn,
                    Connection::EastWest | Connection::NorthWest | Connection::SouthWest
                ),
            },
        }
    }

    fn cell_is_solved(&self, cell: CellType) -> bool {
        matches!(cell, CellType::Solved(_))
    }

    fn hamiltonian_path(
        &self,
        grid: &[Vec<CellType>],
        current_path: Vec<(usize, usize)>,
        obstruction_count: &usize,
        pool: &ThreadPool,
    ) -> Option<Vec<(usize, usize)>> {
        let curr_coords = current_path.last().unwrap();
        let curr = grid[curr_coords.0][curr_coords.1].clone();

        let neighbors = match curr {
            CellType::Obstruction => unreachable!(),
            CellType::Solved(conn) => {
                let prev_coords_opt = current_path
                    .len()
                    .checked_sub(2)
                    .and_then(|idx| current_path.get(idx));

                match prev_coords_opt {
                    Some(prev_coords) => {
                        let y_diff = (curr_coords.0 as i64) - (prev_coords.0 as i64);
                        let x_diff = (curr_coords.1 as i64) - (prev_coords.1 as i64);
                        match conn {
                            Connection::NorthSouth => {
                                if y_diff > 0 {
                                    vec![(curr_coords.0 + 1, curr_coords.1)]
                                } else {
                                    vec![(curr_coords.0 - 1, curr_coords.1)]
                                }
                            }
                            Connection::EastWest => {
                                if x_diff > 0 {
                                    vec![(curr_coords.0, curr_coords.1 + 1)]
                                } else {
                                    vec![(curr_coords.0, curr_coords.1 - 1)]
                                }
                            }
                            Connection::NorthWest => {
                                if y_diff != 0 {
                                    vec![(curr_coords.0, curr_coords.1 - 1)]
                                } else {
                                    vec![(curr_coords.0 - 1, curr_coords.1)]
                                }
                            }
                            Connection::NorthEast => {
                                if y_diff != 0 {
                                    vec![(curr_coords.0, curr_coords.1 + 1)]
                                } else {
                                    vec![(curr_coords.0 - 1, curr_coords.1)]
                                }
                            }
                            Connection::SouthWest => {
                                if y_diff != 0 {
                                    vec![(curr_coords.0, curr_coords.1 - 1)]
                                } else {
                                    vec![(curr_coords.0 + 1, curr_coords.1)]
                                }
                            }
                            Connection::SouthEast => {
                                if y_diff != 0 {
                                    vec![(curr_coords.0, curr_coords.1 + 1)]
                                } else {
                                    vec![(curr_coords.0 + 1, curr_coords.1)]
                                }
                            }
                        }
                    }
                    None => match conn {
                        Connection::NorthSouth => {
                            vec![
                                (curr_coords.0 + 1, curr_coords.1),
                                (curr_coords.0 - 1, curr_coords.1),
                            ]
                        }
                        Connection::EastWest => {
                            vec![
                                (curr_coords.0, curr_coords.1 + 1),
                                (curr_coords.0, curr_coords.1 - 1),
                            ]
                        }
                        Connection::NorthWest => {
                            vec![
                                (curr_coords.0, curr_coords.1 - 1),
                                (curr_coords.0 - 1, curr_coords.1),
                            ]
                        }
                        Connection::NorthEast => {
                            vec![
                                (curr_coords.0, curr_coords.1 - 1),
                                (curr_coords.0 + 1, curr_coords.1),
                            ]
                        }
                        Connection::SouthWest => {
                            vec![
                                (curr_coords.0, curr_coords.1 - 1),
                                (curr_coords.0 + 1, curr_coords.1),
                            ]
                        }
                        Connection::SouthEast => {
                            vec![
                                (curr_coords.0, curr_coords.1 + 1),
                                (curr_coords.0 + 1, curr_coords.1),
                            ]
                        }
                    },
                }
            }
            CellType::Damaged(directions) => directions
                .iter()
                .copied()
                .filter_map(|direction| match direction {
                    Direction::North => {
                        if self.cell_has_direction(
                            grid[curr_coords.0 - 1][curr_coords.1].clone(),
                            Direction::South,
                        ) {
                            Some((curr_coords.0 - 1, curr_coords.1))
                        } else {
                            None
                        }
                    }
                    Direction::South => {
                        if self.cell_has_direction(
                            grid[curr_coords.0 + 1][curr_coords.1].clone(),
                            Direction::North,
                        ) {
                            Some((curr_coords.0 + 1, curr_coords.1))
                        } else {
                            None
                        }
                    }
                    Direction::East => {
                        if self.cell_has_direction(
                            grid[curr_coords.0][curr_coords.1 + 1].clone(),
                            Direction::West,
                        ) {
                            Some((curr_coords.0, curr_coords.1 + 1))
                        } else {
                            None
                        }
                    }
                    Direction::West => {
                        if self.cell_has_direction(
                            grid[curr_coords.0][curr_coords.1 - 1].clone(),
                            Direction::East,
                        ) {
                            Some((curr_coords.0, curr_coords.1 - 1))
                        } else {
                            None
                        }
                    }
                })
                .collect(),
        };

        pool.install(|| {
            neighbors.into_par_iter().find_map_any(|neighbor| {
                if neighbor == current_path[0]
                    && current_path.len() == (grid.len() * grid[0].len() - obstruction_count)
                {
                    return Some(current_path.clone());
                }
                if current_path.contains(&neighbor) {
                    return None;
                }
                let mut new_path = current_path.clone();

                new_path.push(neighbor);

                self.hamiltonian_path(grid, new_path, obstruction_count, pool)
            })
        })
    }

    fn find_dir_for_coord(&self, curr: (usize, usize), neighbor: (usize, usize)) -> Direction {
        let y_diff = (curr.0 as i64) - (neighbor.0 as i64);
        let x_diff = (curr.1 as i64) - (neighbor.1 as i64);

        if y_diff != 0 {
            if y_diff < 0 {
                Direction::South
            } else {
                Direction::North
            }
        } else {
            if x_diff < 0 {
                Direction::East
            } else {
                Direction::West
            }
        }
    }
}

impl Day for Day09 {
    fn number(&self) -> DayNumber {
        9
    }

    fn title(&self) -> &'static str {
        "Peaceful Parlor"
    }

    fn part_1(&self, input: &str) -> String {
        let mut grid = self.parse_input(input);

        self.clean_up_edges(&mut grid);

        let mut old_grid = vec![];

        while old_grid != grid {
            old_grid = grid.clone();
            self.reduce_possibilities(&mut grid);
            self.solve_new_deductions(&mut grid);
        }

        self.calculate_cost(&grid).to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let pool = rayon::ThreadPoolBuilder::new()
            .stack_size(8 * 1024 * 1024)
            .num_threads(128)
            .build()
            .expect("Failed to initialize Rayon thread pool");

        let mut grid = self.parse_input(input);

        self.clean_up_edges(&mut grid);

        let mut old_grid = vec![];

        while old_grid != grid {
            old_grid = grid.clone();
            self.reduce_possibilities(&mut grid);
            self.solve_new_deductions(&mut grid);
        }

        let obstruction_count = grid
            .iter()
            .map(|row| {
                row.iter()
                    .filter(|x| matches!(x, CellType::Obstruction))
                    .count()
            })
            .sum::<usize>();

        let cycle = self
            .hamiltonian_path(&grid, vec![(0, 0)], &obstruction_count, &pool)
            .unwrap();
        // println!(
        //     "hamiltonian path: {:?}",
        //     cycle
        // );

        for i in 1..(cycle.len() - 1) {
            let prev = cycle[i - 1];
            let curr = cycle[i];
            let next = cycle[i + 1];

            let mut first = self.find_dir_for_coord(curr, prev);
            let mut second = self.find_dir_for_coord(curr, next);

            if first > second {
                std::mem::swap(&mut first, &mut second);
            }

            grid[curr.0][curr.1] = CellType::Solved(match first {
                Direction::North => match second {
                    Direction::South => Connection::NorthSouth,
                    Direction::East => Connection::NorthEast,
                    Direction::West => Connection::NorthWest,
                    _ => unreachable!(),
                },
                Direction::South => match second {
                    Direction::East => Connection::SouthEast,
                    Direction::West => Connection::SouthWest,
                    _ => unreachable!(),
                },
                Direction::East => Connection::EastWest,
                _ => unreachable!(),
            });
        }

        // Handle the last element by itself if it needs it, the first element is always known because it's a corner
        let last_in_path = cycle.last().unwrap();
        if !matches!(grid[last_in_path.0][last_in_path.1], CellType::Solved(_)) {
            let prev = cycle[cycle.len() - 2];
            let curr = *last_in_path;
            let next = cycle[0];

            let mut first = self.find_dir_for_coord(curr, prev);
            let mut second = self.find_dir_for_coord(curr, next);

            if first > second {
                std::mem::swap(&mut first, &mut second);
            }

            grid[curr.0][curr.1] = CellType::Solved(match first {
                Direction::North => match second {
                    Direction::South => Connection::NorthSouth,
                    Direction::East => Connection::NorthEast,
                    Direction::West => Connection::NorthWest,
                    _ => unreachable!(),
                },
                Direction::South => match second {
                    Direction::East => Connection::SouthEast,
                    Direction::West => Connection::SouthWest,
                    _ => unreachable!(),
                },
                Direction::East => Connection::EastWest,
                _ => unreachable!(),
            });
        }

        // println!(
        //     "{}",
        //     grid.iter()
        //         .map(|row| row
        //             .iter()
        //             .map(|cell| {
        //                 match cell {
        //                     CellType::Obstruction => '#',
        //                     CellType::Damaged(_) => '.',
        //                     CellType::Solved(connection) => match connection {
        //                         Connection::NorthSouth => '|',
        //                         Connection::EastWest => '-',
        //                         Connection::NorthWest => 'J',
        //                         Connection::NorthEast => 'L',
        //                         Connection::SouthWest => '7',
        //                         Connection::SouthEast => 'F',
        //                     },
        //                 }
        //             })
        //             .collect::<String>()
        //             + "\n")
        //         .collect::<String>()
        // );

        self.calculate_cost(&grid).to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day09;
        const MAINBOARD: &'static str = "...#..
......
F...F.
L..7..
......
...#..";

        assert_eq!(day.part_1(MAINBOARD), "290521".to_string());
    }

    #[test]
    fn test_part_one_sample2() {
        let day = Day09;
        const MAINBOARD: &'static str = "F-7
|#|
L-J";

        assert_eq!(day.part_1(MAINBOARD), "50104".to_string());
    }

    #[test]
    fn test_part_one_sample3() {
        let day = Day09;
        const MAINBOARD: &'static str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        assert_eq!(day.part_1(MAINBOARD), "1853455".to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day09;
        const MAINBOARD: &'static str = "...#..
......
F...F.
L..7..
......
...#..";

        assert_eq!(day.part_2(MAINBOARD), "662985".to_string());
    }

    #[test]
    fn test_part_two_sample2() {
        let day = Day09;
        const MAINBOARD: &'static str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        assert_eq!(day.part_2(MAINBOARD), "2663193".to_string());
    }

    #[test]
    fn test_part_two_sample3() {
        let day = Day09;
        const MAINBOARD: &'static str = "F-7
|#|
L-J";

        assert_eq!(day.part_2(MAINBOARD), "50104".to_string());
    }
}
