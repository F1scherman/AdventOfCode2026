// This file is partially stolen from Chase Harkcom
use crate::days;

pub type DayNumber = u8;

pub trait Day {
    fn number(&self) -> DayNumber;
    fn title(&self) -> &'static str;

    fn part_1(&self, input: &str) -> String;
    fn part_2(&self, input: &str) -> String;
}

pub fn get_day(day_number: DayNumber) -> Option<Box<dyn Day>> {
    match day_number {
        1 => Some(Box::new(days::day01::Day01)),
        2 => Some(Box::new(days::day02::Day02)),
        3 => Some(Box::new(days::day03::Day03)),
        4 => Some(Box::new(days::day04::Day04)),
        5 => Some(Box::new(days::day05::Day05)),
        6 => Some(Box::new(days::day06::Day06)),
        7 => Some(Box::new(days::day07::Day07)),
        8 => Some(Box::new(days::day08::Day08)),
        9 => Some(Box::new(days::day09::Day09)),
        10 => Some(Box::new(days::day10::Day10)),
        11 => Some(Box::new(days::day11::Day11)),
        _ => None,
    }
}

pub fn get_day_input(day_number: DayNumber) -> String {
    let path = format!("inputs/day{day_number:02}.txt");
    std::fs::read_to_string(path).expect("should read day input")
}
