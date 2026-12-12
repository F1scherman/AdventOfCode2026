use crate::util::{Day, DayNumber};

pub struct Day11;

#[derive(Debug, Clone, Copy)]
enum Condition {
    None,
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Sum(i64, Condition),
    Diff(i64, Condition),
}

impl Day11 {
    fn parse_input(&self, raw_input: &str) -> Vec<Instruction> {
        let line_regex = regex::Regex::new(
            r"acc = (?:(?:acc \+ (-?\d+))|(?:(-?\d+) - acc))(?: if acc ([<>]) (-?\d+))?",
        )
        .unwrap();
        raw_input
            .lines()
            .map(|line| {
                let captures = line_regex.captures(line).expect("line matched");

                let condition = match captures.get(3) {
                    Some(sign) => match sign.as_str() {
                        "<" => Condition::LessThan(
                            captures.get(4).unwrap().as_str().parse::<i64>().unwrap(),
                        ),
                        ">" => Condition::GreaterThan(
                            captures.get(4).unwrap().as_str().parse::<i64>().unwrap(),
                        ),
                        _ => unreachable!(),
                    },
                    None => Condition::None,
                };

                match captures.get(1) {
                    Some(add) => Instruction::Sum(add.as_str().parse::<i64>().unwrap(), condition),
                    None => Instruction::Diff(
                        captures.get(2).unwrap().as_str().parse::<i64>().unwrap(),
                        condition,
                    ),
                }
            })
            .collect()
    }

    fn check_condition(&self, cond: &Condition, val: &i64) -> bool {
        match cond {
            Condition::None => true,
            Condition::GreaterThan(num) => val > num,
            Condition::LessThan(num) => val < num,
        }
    }

    fn run_program(&self, instructions: &[Instruction], mut start: i64) -> i64 {
        instructions.iter().for_each(|instr| match instr {
            Instruction::Sum(num, condition) => {
                if self.check_condition(condition, &start) {
                    start += num;
                }
            }
            Instruction::Diff(num, condition) => {
                if self.check_condition(condition, &start) {
                    start = num - start;
                }
            }
        });

        start
    }

    fn reverse_instruction(&self, instruction: Instruction, target: i64) -> Vec<i64> {
        match instruction {
            Instruction::Sum(num, condition) => match condition {
                Condition::None => vec![target - num],
                Condition::GreaterThan(bar) => {
                    let old_acc = target - num;
                    let mut return_vec = vec![];
                    if target <= bar {
                        return_vec.push(target);
                    }
                    if old_acc > bar {
                        return_vec.push(old_acc);
                    }
                    return_vec
                }
                Condition::LessThan(bar) => {
                    let old_acc = target - num;
                    let mut return_vec = vec![];
                    if target >= bar {
                        return_vec.push(target);
                    }
                    if old_acc < bar {
                        return_vec.push(old_acc);
                    }
                    return_vec
                }
            },
            Instruction::Diff(num, condition) => match condition {
                Condition::None => vec![num - target],
                Condition::GreaterThan(bar) => {
                    let old_acc = num - target;
                    let mut return_vec = vec![];
                    if target <= bar {
                        return_vec.push(target);
                    }
                    if old_acc > bar {
                        return_vec.push(old_acc);
                    }
                    return_vec
                }
                Condition::LessThan(bar) => {
                    let old_acc = num - target;
                    let mut return_vec = vec![];
                    if target >= bar {
                        return_vec.push(target);
                    }
                    if old_acc < bar {
                        return_vec.push(old_acc);
                    }
                    return_vec
                }
            },
        }
    }

    fn find_solutions(&self, instructions: &[Instruction], target: i64) -> Vec<i64> {
        if instructions.len() == 1 {
            self.reverse_instruction(instructions[0], target)
        } else {
            let old_solutions = self.find_solutions(&instructions[1..], target);
            old_solutions
                .iter()
                .flat_map(|solution| self.reverse_instruction(instructions[0], *solution))
                .collect()
        }
    }
}

impl Day for Day11 {
    fn number(&self) -> DayNumber {
        11
    }

    fn title(&self) -> &'static str {
        "Sprawling Warehouse"
    }

    fn part_1(&self, input: &str) -> String {
        let instructions = self.parse_input(input);
        self.run_program(&instructions, 2026).to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let instructions = self.parse_input(input);
        self.find_solutions(&instructions, 2026).len().to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day11;
        const INSTRUCTIONS: &'static str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        assert_eq!(day.part_1(INSTRUCTIONS), "3545".to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day11;
        const INSTRUCTIONS: &'static str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        assert_eq!(day.part_2(INSTRUCTIONS), "40".to_string());
    }
}
