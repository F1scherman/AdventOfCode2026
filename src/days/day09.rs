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

    fn clean_up_edges(&self, grid: &mut Vec<Vec<CellType>>) {
        let start = 0;
        let end_rows = grid.len() - 1;
        let end_cols = grid[0].len() - 1;

        for row_idx in (start..=end_rows).step_by(end_rows - start) {
            for col_idx in start..=end_cols {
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
                grid[row_idx][col_idx] =
                    self.new_cell(grid[row_idx][col_idx].clone(), permissible_directions)
            }
        }

        for row_idx in start..=end_rows {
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
                grid[row_idx][col_idx] =
                    self.new_cell(grid[row_idx][col_idx].clone(), permissible_directions)
            }
        }
    }

    fn reduce_possibilities(&self, grid: &mut Vec<Vec<CellType>>) {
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

    fn solve_new_deductions(&self, grid: &mut Vec<Vec<CellType>>) {
        grid.iter_mut().for_each(|row| {
            row.iter_mut().for_each(|cell| match cell.clone() {
                CellType::Damaged(directions) => {
                    if directions.len() == 2 {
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
                }
                _ => {}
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

    fn calculate_cost(&self, grid: &Vec<Vec<CellType>>) -> u64 {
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
                Direction::North => match conn {
                    Connection::NorthSouth => true,
                    Connection::NorthWest => true,
                    Connection::NorthEast => true,
                    _ => false,
                },
                Direction::South => match conn {
                    Connection::NorthSouth => true,
                    Connection::SouthWest => true,
                    Connection::SouthEast => true,
                    _ => false,
                },
                Direction::East => match conn {
                    Connection::EastWest => true,
                    Connection::NorthEast => true,
                    Connection::SouthEast => true,
                    _ => false,
                },
                Direction::West => match conn {
                    Connection::EastWest => true,
                    Connection::NorthWest => true,
                    Connection::SouthWest => true,
                    _ => false,
                },
            },
        }
    }

    fn cell_is_solved(&self, cell: CellType) -> bool {
        if let CellType::Solved(_) = cell {
            true
        } else {
            false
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

    fn part_2(&self, input: &str) -> String {
        todo!()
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
}
