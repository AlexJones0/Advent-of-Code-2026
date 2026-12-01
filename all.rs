//! Main entry point for running (automatically discovered) Advent of Code 2026
//! rust solutions.
use clap::Parser;

include!(concat!(env!("OUT_DIR"), "/days.rs"));

#[derive(Parser)]
struct Opts {
    #[arg(short, long, value_name = "DAY")]
    day: Option<u8>,
}

fn main() {
    let opts = Opts::parse();

    match opts.day {
        Some(day) => match DAYS.iter().find(|(d, _)| *d == day) {
            Some((_, solve)) => solve(),
            None => println!("Invalid day input - no solution exists for day {}", day),
        },
        None => DAYS.iter().for_each(|(_, solve)| solve()),
    }
}
