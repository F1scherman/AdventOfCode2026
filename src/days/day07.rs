use crate::util::{Day, DayNumber};
use std::collections::HashMap;

use faer::{
    Mat,
    linalg::triangular_solve::solve_upper_triangular_in_place,
    prelude::Col,
    sparse::{SparseColMat, Triplet},
};

use regex::Regex;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Location {
    Known(String, (i64, i64)),
    Offset(String, (i64, i64), String),
    Between(String, String, String),
}

pub struct Day07;

impl Day07 {
    fn driver(&self, input: &str, target: &str) -> String {
        faer::set_global_parallelism(faer::Par::rayon(0));
        const EPS: f64 = 1e-6;
        let (id_map, locations) = self.parse_input(input);
        let (matrix, column) = self.build_matrix(&id_map, &locations);

        // Assume there's more columns than rows, seems to generally be true
        let dense_mat = matrix.to_dense();
        let (m, n) = dense_mat.shape();

        let qr = dense_mat.col_piv_qr();
        let r = qr.R();

        // numerical rank
        let k = m.min(n);
        let r00 = if k > 0 { r[(0, 0)].abs() } else { 0.0 };
        let cutoff = EPS * r00;

        let mut rank = 0;
        while rank < k && r[(rank, rank)].abs() > cutoff {
            rank += 1;
        }

        // Q^T * b
        let q_thin = qr.compute_thin_Q();
        let qtb = q_thin.transpose() * column;

        let mut y = Mat::<f64>::zeros(n, 1);
        if rank > 0 {
            let mut top_y = qtb.subrows(0, rank).to_owned();
            solve_upper_triangular_in_place(
                r.submatrix(0, 0, rank, rank),
                top_y.as_mat_mut(),
                faer::Par::Seq,
            );
            y.subrows_mut(0, rank).copy_from(top_y.as_mat());
        }

        let mut x = Mat::<f64>::zeros(n, 1);
        let perm = qr.P().arrays().0;
        for i in 0..n {
            x[(perm[i], 0)] = y[(i, 0)];
        }

        let target_id = id_map.get(target).unwrap();

        format!(
            "{},{}",
            x[(*target_id, 0)].round(),
            x[(*target_id + id_map.len(), 0)].round()
        )
    }

    fn parse_input(&self, raw_input: &str) -> (HashMap<String, usize>, Vec<Location>) {
        let location_match = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
        let between_match = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
        let offset_match = Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();

        let mut counter = 0;
        let mut name_to_id = HashMap::new();
        let mut locations = Vec::new();
        raw_input.lines().for_each(|line| {
            if let Some(cap) = location_match.captures(line) {
                let name = cap.get(1).unwrap().as_str().to_string();
                let x = cap.get(2).unwrap().as_str().parse::<i64>().unwrap();
                let y = cap.get(3).unwrap().as_str().parse::<i64>().unwrap();
                if !name_to_id.contains_key(&name) {
                    name_to_id.insert(name.clone(), counter);
                    counter += 1;
                }
                locations.push(Location::Known(name, (x, y)));
            } else if let Some(cap) = between_match.captures(line) {
                let name = cap.get(1).unwrap().as_str().to_string();
                let first = cap.get(2).unwrap().as_str().to_string();
                let second = cap.get(3).unwrap().as_str().to_string();
                if !name_to_id.contains_key(&name) {
                    name_to_id.insert(name.clone(), counter);
                    counter += 1;
                }
                if !name_to_id.contains_key(&first) {
                    name_to_id.insert(first.clone(), counter);
                    counter += 1;
                }
                if !name_to_id.contains_key(&second) {
                    name_to_id.insert(second.clone(), counter);
                    counter += 1;
                }
                locations.push(Location::Between(name, first, second));
            } else if let Some(cap) = offset_match.captures(line) {
                let name = cap.get(1).unwrap().as_str().to_string();
                let x = cap.get(2).unwrap().as_str().parse::<i64>().unwrap();
                let y = cap.get(3).unwrap().as_str().parse::<i64>().unwrap();
                let source = cap.get(4).unwrap().as_str().to_string();
                if !name_to_id.contains_key(&name) {
                    name_to_id.insert(name.clone(), counter);
                    counter += 1;
                }
                if !name_to_id.contains_key(&source) {
                    name_to_id.insert(source.clone(), counter);
                    counter += 1;
                }
                locations.push(Location::Offset(name, (x, y), source));
            }
        });
        (name_to_id, locations)
    }

    // x coords are at the id, y coords are at the id plus the number of ids
    // Same with x coord eqs relative to the number of rows
    fn build_matrix(
        &self,
        id_map: &HashMap<String, usize>,
        locations: &[Location],
    ) -> (SparseColMat<usize, f64>, Col<f64>) {
        let mut column = Col::zeros(locations.len() * 2);

        let triplets = locations
            .iter()
            .enumerate()
            .flat_map(|(row, location)| match location {
                Location::Known(name, (x_coord, y_coord)) => {
                    let id = id_map.get(name).unwrap();
                    column[row] = *x_coord as f64;
                    column[row + locations.len()] = *y_coord as f64;
                    vec![
                        Triplet::new(row, *id, 1.0),
                        Triplet::new(row + locations.len(), id + id_map.len(), 1.0),
                    ]
                }
                Location::Between(name, first, second) => {
                    let id = id_map.get(name).unwrap();
                    let first_id = id_map.get(first).unwrap();
                    let second_id = id_map.get(second).unwrap();
                    vec![
                        Triplet::new(row, *id, 1.0),
                        Triplet::new(row, *first_id, -0.5),
                        Triplet::new(row, *second_id, -0.5),
                        Triplet::new(row + locations.len(), id + id_map.len(), 1.0),
                        Triplet::new(row + locations.len(), first_id + id_map.len(), -0.5),
                        Triplet::new(row + locations.len(), second_id + id_map.len(), -0.5),
                    ]
                }
                Location::Offset(name, (x_coord, y_coord), source) => {
                    // name = source + x -> name - source = x
                    let id = id_map.get(name).unwrap();
                    let source_id = id_map.get(source).unwrap();
                    column[row] = *x_coord as f64;
                    column[row + locations.len()] = *y_coord as f64;
                    vec![
                        Triplet::new(row, *id, 1.0),
                        Triplet::new(row, *source_id, -1.0),
                        Triplet::new(row + locations.len(), id + id_map.len(), 1.0),
                        Triplet::new(row + locations.len(), source_id + id_map.len(), -1.0),
                    ]
                }
            })
            .collect::<Vec<Triplet<usize, usize, f64>>>();

        (
            SparseColMat::<usize, f64>::try_new_from_triplets(
                locations.len() * 2,
                id_map.len() * 2,
                &triplets,
            )
            .unwrap(),
            column,
        )
    }
}

impl Day for Day07 {
    fn number(&self) -> DayNumber {
        7
    }

    fn title(&self) -> &'static str {
        "Lava Flows"
    }

    fn part_1(&self, input: &str) -> String {
        self.driver(input, "SHOVEL")
    }

    fn part_2(&self, input: &str) -> String {
        self.driver(input, "X")
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day07;
        const INSTRUCTIONS: &'static str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        assert_eq!(day.part_1(INSTRUCTIONS), "10185,13797".to_string());
    }
}
