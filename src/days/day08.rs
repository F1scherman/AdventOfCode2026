use crate::util::{Day, DayNumber};

pub struct Day08;

impl Day08 {
    fn parse_input(&self, raw_input: &str) -> (Vec<char>, usize, usize) {
        let mut lines = raw_input.lines();
        let seed = lines
            .next()
            .unwrap()
            .rsplit_once(": ")
            .map(|(_, tail)| tail.chars().collect())
            .unwrap();

        let start = lines
            .next()
            .unwrap()
            .rsplit_once(": ")
            .and_then(|(_, tail)| tail.parse().ok())
            .unwrap();

        let length = lines
            .next()
            .unwrap()
            .rsplit_once(": ")
            .and_then(|(_, tail)| tail.parse().ok())
            .unwrap();

        (seed, start, length)
    }

    fn char_predictor(&self, seed: &Vec<char>, index: usize) -> char {
        if index < seed.len() {
            return seed[index];
        }

        // index = seed.len() + (x(x+1))/2 describes the number of iterations (x)
        // you need to make the index. Thanks Gauss.
        // c and minimum_required_iterations come from that quadratic equation
        // (c just for organization)
        let c = 2 * (index - seed.len());
        let minimum_required_iterations = ((1 + 4 * c).isqrt() - 1) / 2 + 1;
        let end_of_cycle =
            seed.len() + minimum_required_iterations * (minimum_required_iterations + 1) / 2 - 1;
        let distance_to_cycle_end = end_of_cycle - index;
        let cycle_end_prev_location = minimum_required_iterations - 1;

        self.char_predictor(seed, cycle_end_prev_location + distance_to_cycle_end)
    }
}

impl Day for Day08 {
    fn number(&self) -> DayNumber {
        8
    }

    fn title(&self) -> &'static str {
        "Word Pass"
    }

    fn part_1(&self, input: &str) -> String {
        let (seed, start, length) = self.parse_input(input);
        let password_indices = (start - 1)..(start - 1 + length);
        password_indices
            .map(|idx| self.char_predictor(&seed, idx))
            .collect()
    }

    fn part_2(&self, input: &str) -> String {
        const EXTRA: usize = 100000000000000;
        let (seed, start, length) = self.parse_input(input);
        let password_indices = (start - 1 + EXTRA)..(start - 1 + length + EXTRA);
        password_indices
            .map(|idx| self.char_predictor(&seed, idx))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day08;
        const INSTRUCTIONS: &'static str = "Seed: abcde
Password start: 60
Password length: 8";

        assert_eq!(day.part_1(INSTRUCTIONS), "dceacbed".to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day08;
        const INSTRUCTIONS: &'static str = "Seed: abcde
Password start: 60
Password length: 8";

        assert_eq!(day.part_2(INSTRUCTIONS), "edebcaac".to_string());
    }

    #[test]
    fn char_predictor_works() {
        let day = Day08;

        let mut seed = "abcde".chars().collect::<Vec<char>>();
        let og_seed = seed.clone();

        let mut counter = 1;

        while seed.len() < 10000 {
            let copy_indices = (counter - 1)..(2 * counter - 1);
            copy_indices.rev().for_each(|idx| {
                seed.push(seed[idx]);
            });
            counter += 1;
        }

        seed.iter()
            .enumerate()
            .for_each(|(idx, character)| assert_eq!(day.char_predictor(&og_seed, idx), *character));
    }
}
