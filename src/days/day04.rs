use std::collections::HashSet;

use crate::util::{Day, DayNumber};

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

struct Barcode {
    colors_in_use: HashSet<Color>,
    barcode: Vec<Color>,
}

impl Barcode {
    fn optimize_edges(&mut self) {
        let first_known_index = self
            .barcode
            .iter()
            .position(|x| *x != Color::Unknown)
            .unwrap_or(0);
        let last_known_index = self
            .barcode
            .iter()
            .rposition(|x| *x != Color::Unknown)
            .unwrap_or(0);
        let barcode_slice = self.barcode[first_known_index..last_known_index + 1].to_vec();
        self.barcode = barcode_slice;
    }

    fn solve(&mut self) -> usize {
        if (self.colors_in_use.contains(&Color::Unknown) && self.colors_in_use.len() == 2)
            || self.colors_in_use.len() == 1
        {
            return 1;
        }

        self.optimize_edges();

        let allowed_colors = self
            .barcode
            .iter()
            .map(|color| match color {
                Color::Unknown => self.colors_in_use.clone(),
                other => HashSet::from([*other]),
            })
            .collect::<Vec<HashSet<Color>>>();

        let mut draft_solution: Vec<&HashSet<Color>> = Vec::from([&allowed_colors[0]]);
        for i in 1..allowed_colors.len() {
            if allowed_colors.iter().enumerate().all(|(idx, allowed)| {
                let mod_idx = idx % draft_solution.len();
                let solution = draft_solution[mod_idx];
                if allowed.is_disjoint(solution) {
                    false
                } else if allowed.len() >= solution.len() {
                    true
                } else {
                    draft_solution[mod_idx] = allowed;
                    true
                }
            }) {
                break;
            }
            draft_solution = allowed_colors.iter().take(i + 1).collect();
        }
        draft_solution.len()
    }
}

pub struct Day04;

impl Day04 {
    fn inner_parse(&self, line: &str) -> Barcode {
        let barcode = line
            .chars()
            .filter(|x| *x != '\n')
            .map(|color| match color {
                'r' => Color::R,
                'o' => Color::O,
                'y' => Color::Y,
                'g' => Color::G,
                'b' => Color::B,
                'v' => Color::V,
                '?' => Color::Unknown,
                _ => panic!(),
            })
            .collect::<Vec<Color>>();

        let colors_in_use = barcode.iter().copied().collect::<HashSet<Color>>();

        Barcode {
            barcode,
            colors_in_use,
        }
    }

    fn parse_input_one(&self, raw_input: &str) -> impl Iterator<Item = Barcode> {
        raw_input.lines().map(|line| self.inner_parse(line))
    }

    fn parse_input_two(&self, raw_input: &str) -> Barcode {
        self.inner_parse(raw_input)
    }
}

impl Day for Day04 {
    fn number(&self) -> DayNumber {
        4
    }

    fn title(&self) -> &'static str {
        "Perilous Pier"
    }

    fn part_1(&self, input: &str) -> String {
        let barcodes = self.parse_input_one(input);

        barcodes
            .into_iter()
            .map(|mut x| x.solve())
            .sum::<usize>()
            .to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let mut barcode = self.parse_input_two(input);

        barcode.solve().to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day04;
        const BARCODES: &'static str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(day.part_1(BARCODES), 16.to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day04;
        const BARCODES: &'static str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(day.part_2(BARCODES), 16.to_string());
    }
}
