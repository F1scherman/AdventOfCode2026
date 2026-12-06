// This file is partially stolen from Chase Harkcom
use crate::days;

pub type DayNumber = u8;

pub trait Day {
    fn number(&self) -> DayNumber;
    fn title(&self) -> &'static str;

    fn part_1(&self, input: &str) -> String;
    fn part_2(&self, input: &str) -> String;
}

pub fn get_day(day_number: DayNumber) -> Box<dyn Day> {
    match day_number {
        1 => Box::new(days::day01::Day01),
        2 => Box::new(days::day02::Day02),
        3 => Box::new(days::day03::Day03),
        4 => Box::new(days::day04::Day04),
        5 => Box::new(days::day05::Day05),
        6 => Box::new(days::day06::Day06),
        _ => panic!("invalid/unimplemented day number: {day_number}"),
    }
}

pub fn get_day_input(day_number: DayNumber) -> String {
    let path = format!("inputs/day{day_number:02}.txt");
    std::fs::read_to_string(path).expect("should read day input")
}
