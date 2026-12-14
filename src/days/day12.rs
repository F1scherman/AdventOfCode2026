use crate::util::{Day, DayNumber};

use itertools::Itertools;
use std::collections::{HashMap, VecDeque};

type RoomId = char;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Direction {
    North(usize),
    South(usize),
    East(usize),
    West(usize),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum MundaneCell {
    Wall,
    Space,
}

#[derive(Debug, Clone)]
struct Room {
    id: RoomId,
    mundane_mode: Vec<Vec<MundaneCell>>,
    recursive_mode: Vec<Vec<RoomId>>,
    expansion_results: Vec<HashMap<(Direction, Direction), Option<usize>>>,
}

impl Room {
    fn new(
        id: RoomId,
        mundane_mode: Vec<Vec<MundaneCell>>,
        recursive_mode: Vec<Vec<RoomId>>,
    ) -> Self {
        Self {
            id,
            mundane_mode,
            recursive_mode,
            expansion_results: vec![],
        }
    }

    fn solve_or_get_path_cost(
        id: RoomId,
        expansion_level: usize,
        travel: (Direction, Direction),
        room_map: &mut HashMap<RoomId, Room>,
    ) -> Option<usize> {
        let room = room_map.get_mut(&id).unwrap();
        if expansion_level < room.expansion_results.len() {
            return room.expansion_results[expansion_level][&travel];
        }

        if expansion_level == 0 {
            room.solve_mundane_path();
            return room.expansion_results[expansion_level][&travel];
        }
        // Here, I have to turn the room into a graph where the travel costs on each cell are weighted edges.
        // Then I can run dijkstra's

        todo!()
    }

    fn how_many_directions(mundane_size: usize, expansion_level: usize) -> usize {
        usize::pow(mundane_size, expansion_level as u32)
    }

    fn solve_mundane_path(&mut self) {
        let results = vec![
            Direction::North(0),
            Direction::South(0),
            Direction::East(0),
            Direction::West(0),
        ]
        .into_iter()
        .flat_map(|start| {
            let bfs_results = self.bfs_from_start(start);
            bfs_results
                .into_iter()
                .map(move |(end, result)| ((start, end), result))
        })
        .collect();

        self.expansion_results.push(results);
    }

    fn bfs_from_start(&self, start: Direction) -> Vec<(Direction, Option<usize>)> {
        let mut q = VecDeque::new();
        let end = self.mundane_mode.len() - 1;
        let mid = end / 2;
        q.push_back(match start {
            Direction::North(_) => (0usize, mid),
            Direction::South(_) => (end, mid),
            Direction::East(_) => (mid, end),
            Direction::West(_) => (mid, 0),
        });

        let mut visited = HashMap::new();
        visited.insert(*q.back().unwrap(), 1usize);

        while !q.is_empty() {
            let curr = q.pop_front().unwrap();
            let neighbors = self
                .get_valid_neighbors(curr)
                .filter(|neighbor| !visited.contains_key(neighbor))
                .collect::<Vec<(usize, usize)>>();
            let curr_cost = *visited.get(&curr).unwrap();
            neighbors.iter().for_each(|neighbor| {
                visited.insert(*neighbor, curr_cost + 1);
            });
            q.extend(neighbors);
        }

        vec![
            Direction::North(0),
            Direction::South(0),
            Direction::East(0),
            Direction::West(0),
        ]
        .into_iter()
        .filter(|dir| *dir != start)
        .map(|dir| {
            let coords = match dir {
                Direction::North(_) => (0usize, mid),
                Direction::South(_) => (end, mid),
                Direction::East(_) => (mid, end),
                Direction::West(_) => (mid, 0),
            };
            (dir, visited.get(&coords).cloned())
        })
        .collect()
    }

    fn get_valid_neighbors(&self, coords: (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
        let max = self.mundane_mode.len() - 1;

        let mut neighbors = vec![];

        if coords.0 > 0 {
            neighbors.push((coords.0 - 1, coords.1));
        }
        if coords.0 < max {
            neighbors.push((coords.0 + 1, coords.1));
        }
        if coords.1 > 0 {
            neighbors.push((coords.0, coords.1 - 1));
        }
        if coords.1 < max {
            neighbors.push((coords.0, coords.1 + 1));
        }

        neighbors
            .into_iter()
            .filter(|coord| matches!(self.mundane_mode[coord.0][coord.1], MundaneCell::Space))
    }
}

pub struct Day12;

impl Day12 {
    fn part_1_driver(&self, input: &str, expansion_level: usize, starting_room: RoomId) -> String {
        let mut room_map = self.parse_input(input);

        let possible_directions = Room::how_many_directions(
            room_map.get(&starting_room).unwrap().mundane_mode.len(),
            expansion_level,
        );

        (0..possible_directions)
            .cartesian_product(0..possible_directions)
            .map(|(west, east)| {
                Room::solve_or_get_path_cost(
                    starting_room,
                    expansion_level,
                    (Direction::West(west), Direction::East(east)),
                    &mut room_map,
                )
                .unwrap()
            })
            .min()
            .unwrap()
            .to_string()
    }

    fn parse_input(&self, raw_input: &str) -> HashMap<RoomId, Room> {
        let lines: Vec<&str> = raw_input.lines().collect();
        let mut blocks = lines
            .chunk_by(|a, b| !a.trim().is_empty() && !b.trim().is_empty())
            .filter(|chunk| !chunk[0].trim().is_empty());

        let mut room_map = HashMap::new();

        while let Some(id_line) = blocks.next() {
            let id = id_line[0].chars().nth_back(2).unwrap();

            let recursive_mode = blocks
                .next()
                .unwrap()
                .iter()
                .map(|line| line.chars().collect())
                .collect();

            let mundane_mode = blocks
                .next()
                .unwrap()
                .iter()
                .map(|line| {
                    line.chars()
                        .map(|cell| match cell {
                            '#' => MundaneCell::Wall,
                            '.' => MundaneCell::Space,
                            _ => unreachable!(),
                        })
                        .collect()
                })
                .collect();

            room_map.insert(id, Room::new(id, mundane_mode, recursive_mode));
        }

        room_map
    }
}

impl Day for Day12 {
    fn number(&self) -> DayNumber {
        12
    }

    fn title(&self) -> &'static str {
        "Unfathomable Workshop"
    }

    fn part_1(&self, input: &str) -> String {
        self.part_1_driver(input, 8, 'T')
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
        let day = Day12;
        const SCHEMATIC: &'static str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

        assert_eq!(day.part_1(SCHEMATIC), "19472200".to_string());
    }

    #[test]
    fn test_part_one_sample_mundane_only() {
        let day = Day12;
        const SCHEMATIC: &'static str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

        assert_eq!(day.part_1_driver(SCHEMATIC, 0, 'T'), "7".to_string());
    }

    #[test]
    fn test_part_one_sample_one_expansion() {
        let day = Day12;
        const SCHEMATIC: &'static str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

        assert_eq!(day.part_1_driver(SCHEMATIC, 1, 'T'), "40".to_string());
    }
}
