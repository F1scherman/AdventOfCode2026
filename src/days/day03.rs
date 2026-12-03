use std::panic;

use crate::util::{Day, DayNumber};

pub struct Day03;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Cell {
    Tree,
    Ground,
}

impl Day03 {
    fn parse_input(&self, raw_input: &str) -> Vec<Vec<Cell>> {
        raw_input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|x| if x == '#' { Cell::Tree } else { Cell::Ground })
                    .collect::<Vec<Cell>>()
            })
            .collect::<Vec<Vec<Cell>>>()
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
        let forest = self.parse_input(input);
        let min_square_size = 1;
        let max_square_size = std::cmp::min(forest.len(), forest[0].len());

        let mut counter = 0;
        for x in 0..forest.len() {
            'vertical: for y in 0..forest[0].len() {
                match forest[x][y] {
                    Cell::Tree => {
                        for square_size in min_square_size..max_square_size {
                            let new_x = x + square_size;
                            let new_y = y + square_size;

                            if new_x >= forest.len() || new_y >= forest[0].len() {
                                continue 'vertical;
                            }

                            let top_right = forest[new_x][y];
                            let bottom_left = forest[x][new_y];
                            let bottom_right = forest[new_x][new_y];

                            if top_right == bottom_left
                                && bottom_left == bottom_right
                                && top_right == Cell::Tree
                            {
                                counter += 1;
                            }
                        }
                    }
                    Cell::Ground => {
                        continue;
                    }
                }
            }
        }

        counter.to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let forest = self.parse_input(input);
        let min_square_size = 0;
        let max_square_size = std::cmp::min(forest.len(), forest[0].len());

        let prev_hook = panic::take_hook();
        panic::set_hook(Box::new(|_| {}));

        let mut counter = 0;
        for x in 0..forest.len() {
            for y in 0..forest[0].len() {
                match forest[x][y] {
                    Cell::Tree => {
                        let min_xy = std::cmp::min(x, y);
                        for square_size_l in min_square_size..(max_square_size - min_xy) {
                            for square_size_r in square_size_l..(max_square_size - min_xy) {
                                if square_size_l == square_size_r && square_size_l == 0 {
                                    continue;
                                }

                                // println!("The next group is the first batch:");
                                match panic::catch_unwind(|| {
                                    // println!("{}, {}, {}, {}", x, y, square_size_l, square_size_r);
                                    let top_right = forest[x + square_size_l][y + square_size_r];
                                    let bottom_left = forest[x - square_size_r][y + square_size_l];
                                    let bottom_right = forest[x + square_size_l - square_size_r]
                                        [y + square_size_r + square_size_l];

                                    if !(top_right == bottom_left
                                        && bottom_left == bottom_right
                                        && top_right == Cell::Tree)
                                    {
                                        panic!();
                                    }
                                    // println!("The previous line did not panic!");
                                    1
                                }) {
                                    Ok(_) => counter += 1,
                                    Err(_) => {}
                                }

                                // println!("The next group is the second batch:");

                                if square_size_r == 0
                                    || square_size_l == 0
                                    || square_size_l == square_size_r
                                {
                                    continue;
                                }

                                match panic::catch_unwind(|| {
                                    // println!("{}, {}, {}, {}", x, y, square_size_l, square_size_r);
                                    let top_right = forest[x - square_size_l][y + square_size_r];
                                    let bottom_left = forest[x + square_size_r][y + square_size_l];
                                    let bottom_right = forest[x - square_size_l + square_size_r]
                                        [y + square_size_r + square_size_l];

                                    if !(top_right == bottom_left
                                        && bottom_left == bottom_right
                                        && top_right == Cell::Tree)
                                    {
                                        panic!();
                                    }
                                    // println!("The previous line did not panic!");
                                    1
                                }) {
                                    Ok(_) => counter += 1,
                                    Err(_) => continue,
                                }
                            }
                        }
                    }
                    Cell::Ground => {
                        continue;
                    }
                }
            }
        }

        panic::set_hook(prev_hook);

        counter.to_string()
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
