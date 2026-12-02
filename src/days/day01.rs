use crate::util::{Day, DayNumber};

pub struct Day01;

impl Day01 {
    fn count_and_multiply(
        &self,
        input: &<Day01 as Day>::ParsedInput,
        cmp: fn(i32, i32) -> std::cmp::Ordering,
    ) -> u64 {
        let mut counts = std::collections::HashMap::new();
        input
            .iter()
            .for_each(|x| *counts.entry(x).or_insert(0) += 1);

        let mut count_vec = counts.into_iter().collect::<Vec<(&u64, i32)>>();
        count_vec.sort_by(|a, b| cmp(a.1, b.1));

        count_vec.into_iter().take(3).map(|x| *x.0).product::<u64>()
    }
}

impl Day for Day01 {
    fn number(&self) -> DayNumber {
        1
    }

    fn title(&self) -> &'static str {
        "Dusty Shed"
    }

    type ParsedInput = Vec<u64>;

    fn parse_input(&self, raw_input: &str) -> Option<Self::ParsedInput> {
        Some(
            raw_input
                .split("\n")
                .filter_map(|x| str::parse::<u64>(x).ok())
                .collect::<Vec<u64>>(),
        )
    }

    fn part_1(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        self.count_and_multiply(input, |a, b| b.cmp(&a))
    }

    fn part_2(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        self.count_and_multiply(input, |a, b| a.cmp(&b))
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    const SAMPLE_TEXT: &'static str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_one_sample() {
        let day = Day01;

        let parsed = day.parse_input(SAMPLE_TEXT);
        assert!(parsed.is_some());
        let input = parsed.unwrap();
        assert_eq!(input[0], 57);
        assert_eq!(day.part_1(&input).to_string(), "186276");
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day01;

        let parsed = day.parse_input(SAMPLE_TEXT);
        assert!(parsed.is_some());
        let input = parsed.unwrap();
        assert_eq!(input[0], 57);
        assert_eq!(day.part_2(&input).to_string(), "193050");
    }
}
