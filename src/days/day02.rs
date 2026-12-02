use crate::util::{Day, DayNumber};

pub struct Day02;

impl Day02 {
    const PATH: &'static str = "roygbv";

    fn parse_input(&self, raw_input: &str) -> impl Iterator<Item = char> {
        raw_input.chars().filter(|x| *x != '\n')
    }

    fn path(&self) -> impl Iterator<Item = char> {
        Self::PATH.chars().cycle()
    }

    fn run_program(&self, program: &mut impl Iterator<Item = char>) -> u64 {
        let mut path = self.path();
        let mut counter = 0u64;
        let mut curr = program.next();

        // Bodge to handle if the first character is an 'r', seems to just always work lol
        if curr.unwrap() == 'r' {
            counter += 6;
        }

        path.try_for_each(|step| {
            if step == curr.unwrap() {
                curr = program.next();
            }
            counter += 1;
            curr.map(|_| ())
        });

        counter - 1
    }
}

impl Day for Day02 {
    fn number(&self) -> DayNumber {
        2
    }

    fn title(&self) -> &'static str {
        "Fulminating Farmland"
    }

    fn part_1(&self, input: &str) -> String {
        let mut program = self.parse_input(input);
        self.run_program(&mut program).to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let program = self.parse_input(input);
        let program_vec = program.collect::<Vec<char>>();

        let mut chars_present = std::collections::HashMap::new();
        program_vec
            .iter()
            .for_each(|x| *chars_present.entry(x).or_insert(0) += 1);

        let mut ordered_present_chars =
            Self::PATH.chars().filter(|x| chars_present.contains_key(x));
        let mut final_order = Vec::new();
        // If the first character is present (ie, 'r' in the normal path) then it it is the farthest. Otherwise, it's the rightmost (and is the rightmost for all afterward)
        if chars_present.contains_key(&Self::PATH.chars().next().unwrap()) {
            final_order.push(ordered_present_chars.next().unwrap());
        }
        final_order.extend(ordered_present_chars.rev());

        let mut new_program_vec = Vec::new();
        final_order.into_iter().for_each(|x| {
            for _ in 0..chars_present[&x] {
                new_program_vec.push(x);
            }
        });
        let mut new_program = new_program_vec.into_iter();

        self.run_program(&mut new_program).to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day02;
        const PROGRAM: &'static str = "obbvb";

        assert_eq!(day.part_1(PROGRAM), 16.to_string());
    }

    #[test]
    fn test_part_one_sample2() {
        let day = Day02;
        const PROGRAM: &'static str = "roygbv";

        assert_eq!(day.part_1(PROGRAM), 11.to_string());
    }

    #[test]
    fn test_part_one_sample3() {
        let day = Day02;
        const PROGRAM: &'static str = "vvvvvv";

        assert_eq!(day.part_1(PROGRAM), 35.to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day02;
        const PROGRAM: &'static str = "rybryb";

        assert_eq!(day.part_2(PROGRAM), 32.to_string());
    }

    #[test]
    fn test_part_two_sample2() {
        let day = Day02;
        const PROGRAM: &'static str = "groovyyoyo";

        assert_eq!(day.part_2(PROGRAM), 55.to_string());
    }

    #[test]
    fn test_part_two_sample3() {
        let day = Day02;
        const PROGRAM: &'static str = "roygbvroygbvroygbv";

        assert_eq!(day.part_2(PROGRAM), 103.to_string());
    }

    #[test]
    fn test_part_two_sample4() {
        let day = Day02;
        const PROGRAM: &'static str = "vrvbvg";

        assert_eq!(day.part_2(PROGRAM), 33.to_string());
    }

    #[test]
    fn test_part_two_my_sample() {
        let day = Day02;
        const PROGRAM: &'static str = "vvbvg";

        assert_eq!(day.part_2(PROGRAM), 27.to_string());
    }
}
