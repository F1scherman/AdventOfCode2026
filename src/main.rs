pub mod days;
mod util;

use clap::Parser;
use util::DayNumber;

#[derive(Debug, Parser)]
struct Args {
    day_number: DayNumber,
}

fn main() {
    let args = Args::parse();

    let day = util::get_day(args.day_number);

    println!("Day {}: {}", day.number(), day.title());

    let input = util::get_day_input(args.day_number);

    println!("Part 1: {}", day.part_1(&input));
    println!("Part 2: {}", day.part_2(&input));
}
