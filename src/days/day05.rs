use crate::util::{Day, DayNumber};

use regex::Regex;
use std::{collections::HashSet, sync::LazyLock, unreachable};

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub enum Button {
    Oct,
    Bksp,
    Num(char),
    Mul(usize),
    Div(usize),
    Convert(char, char),
    Null,
}
static RE_NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)\]").unwrap());
static RE_MUL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\*(\d)\]").unwrap());
static RE_DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[/(\d)\]").unwrap());
static RE_CONVERT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)->(\d)\]").unwrap());

pub struct Day05;

impl Day05 {
    fn parse_input(&self, raw_input: &str) -> Vec<Button> {
        raw_input
            .split(" ")
            .map(|button_string| match button_string {
                "[oct]" => Button::Oct,
                "[bksp]" => Button::Bksp,
                s => {
                    if let Some(captures) = RE_NUM.captures(s) {
                        Button::Num(captures[1].chars().next().unwrap())
                    } else if let Some(captures) = RE_MUL.captures(s) {
                        Button::Mul(captures[1].parse().unwrap())
                    } else if let Some(captures) = RE_DIV.captures(s) {
                        Button::Div(captures[1].parse().unwrap())
                    } else if let Some(captures) = RE_CONVERT.captures(s) {
                        Button::Convert(
                            captures[1].chars().next().unwrap(),
                            captures[2].chars().next().unwrap(),
                        )
                    } else {
                        unreachable!()
                    }
                }
            })
            .collect()
    }

    fn apply_transformation(&self, button: Button, current_display: String) -> String {
        let mut new_display = current_display;
        match button {
            Button::Null => unreachable!(),
            Button::Bksp => {
                new_display.pop();
                if new_display.is_empty() {
                    new_display.push('0');
                }
            }
            Button::Convert(old, new) => {
                new_display = new_display.replace(old, &new.to_string());
            }
            Button::Num(add) => {
                if new_display.len() == 1 && new_display.starts_with('0') {
                    new_display.pop();
                    new_display.push(add);
                } else if new_display.len() != 4 {
                    new_display.push(add);
                }
            }
            Button::Mul(val) => {
                let new_val = (new_display.parse::<usize>().unwrap() * val).to_string();
                if new_val.len() <= 4 {
                    new_display = (new_display.parse::<usize>().unwrap() * val).to_string();
                }
            }
            Button::Div(val) => {
                new_display = (new_display.parse::<usize>().unwrap() / val).to_string();
            }
            Button::Oct => {
                let num = new_display.parse::<usize>().unwrap();
                let new_val = format!("{num:o}");
                if new_val.len() <= 4 {
                    new_display = new_val;
                }
            }
        };
        new_display
    }
}

impl Day for Day05 {
    fn number(&self) -> DayNumber {
        5
    }

    fn title(&self) -> &'static str {
        "Rhythmic Factory"
    }

    fn part_1(&self, input: &str) -> String {
        let buttons = self.parse_input(input);
        let mut values = HashSet::new();
        values.insert(0);

        for _ in 1..=3 {
            let new_vals = values
                .iter()
                .flat_map(|x| {
                    buttons.iter().map(|button| {
                        self.apply_transformation(*button, x.to_string())
                            .parse::<usize>()
                            .unwrap()
                    })
                })
                .collect::<Vec<usize>>();
            values.extend(new_vals);
        }

        values.into_iter().sum::<usize>().to_string()
    }

    fn part_2(&self, input: &str) -> String {
        let buttons = self.parse_input(input);
        let mut values = HashSet::new();
        let mut prev_hashset_size = 0;

        values.insert(0);

        loop {
            let new_vals = values
                .iter()
                .flat_map(|x| {
                    buttons.iter().map(|button| {
                        self.apply_transformation(*button, x.to_string())
                            .parse::<usize>()
                            .unwrap()
                    })
                })
                .collect::<Vec<usize>>();
            values.extend(new_vals);

            if prev_hashset_size == values.len() {
                break;
            }
            prev_hashset_size = values.len();
        }

        values.into_iter().sum::<usize>().to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports functions from the parent module

    #[test]
    fn test_part_one_sample() {
        let day = Day05;
        const BUTTONS: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(day.part_1(BUTTONS), 4268.to_string());
    }

    #[test]
    fn test_part_two_sample() {
        let day = Day05;
        const BUTTONS: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(day.part_2(BUTTONS), 35332647.to_string());
    }
}
