// This file is stolen from Chase Harkcom
use crate::days;

pub type DayNumber = u8;

pub trait Day {
    fn number(&self) -> DayNumber;
    fn title(&self) -> &'static str;

    type ParsedInput;

    fn parse_input(&self, raw_input: &str) -> Option<Self::ParsedInput>;

    fn part_1(&self, input: &Self::ParsedInput) -> impl std::fmt::Display;
    fn part_2(&self, input: &Self::ParsedInput) -> impl std::fmt::Display;
}

pub fn get_day(day_number: DayNumber) -> impl Day {
    match day_number {
        1 => days::day01::Day01,
        _ => panic!("invalid/unimplemented day number: {day_number}"),
    }
}

pub fn get_day_input(day_number: DayNumber) -> String {
    let path = format!("inputs/day{day_number:02}.txt");
    std::fs::read_to_string(path).expect("should read day input")
}
