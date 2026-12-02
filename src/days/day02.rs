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
        let mut path = self.path();
        let mut counter = 0u64;
        let mut curr = program.next();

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

        (counter - 1).to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let mut program = self.parse_input(input);
        let mut program_vec = program.collect::<Vec<char>>();

        let mut chars_present = std::collections::HashMap::new();
        program_vec
            .iter()
            .for_each(|x| *chars_present.entry(x).or_insert(0) += 1);

        let path_snip_vec = Self::PATH.chars().collect::<Vec<char>>();

        let mut left = 0;
        let mut right = path_snip_vec.len() - 1;

        let mut sort_order = Vec::new();

        while !chars_present.contains_key(&path_snip_vec[left]) {
            left += 1;
        }
        sort_order.push(path_snip_vec[left]);

        while left < right {
            while !chars_present.contains_key(&path_snip_vec[right]) {
                right -= 1;
            }
            if left < right {
                sort_order.push(path_snip_vec[right]);
            }
            if right != 0 {
                right -= 1;
            }
        }

        let mut new_program_vec = Vec::new();
        sort_order.into_iter().for_each(|x| {
            for _ in 0..chars_present[&x] {
                new_program_vec.push(x);
            }
        });

        let mut new_program = new_program_vec.into_iter();

        let mut path = self.path();
        let mut counter = 0u64;
        let mut curr = new_program.next();

        if curr.unwrap() == 'r' {
            counter += 6;
        }

        path.try_for_each(|step| {
            if step == curr.unwrap() {
                curr = new_program.next();
            }
            counter += 1;
            curr.map(|_| ())
        });

        (counter - 1).to_string()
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
}
