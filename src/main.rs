pub mod days;
mod util;

use clap::Parser;
use util::DayNumber;

#[derive(Debug, Parser)]
struct Args {
    day_number: Option<DayNumber>,
}

fn main() {
    let args = Args::parse();

    match args.day_number {
        Some(number) => {
            if !run_day(number) {
                panic!("Could not find day! Have you updated util.rs and mod.rs?");
            }
        }
        None => {
            (1..=12).for_each(|day| {
                if run_day(day) {
                    println!("");
                }
            });
        }
    }
}

fn run_day(number: u8) -> bool {
    let day = util::get_day(number);
    match day {
        Some(day) => {
            println!("Day {}: {}", day.number(), day.title());

            let input = util::get_day_input(number);

            println!("Part 1: {}", day.part_1(&input));
            println!("Part 2: {}", day.part_2(&input));
            true
        }
        None => false,
    }
}
