/*
 * FILE: Day 01/Rust/sol.rs
 * Author: Alex Jones
 * Desc: Solution to day 1 problems (1 & 2) for Advent of Code 2026, solved in Rust.
 */
use std::fs;

use itertools::Itertools;

pub fn solve() {
    let contents: String = fs::read_to_string("Day 01/data.txt")
        .expect("Could not read data file")
        .trim()
        .replace("\r", "");
    let data: Vec<&str> = contents.split("\n").collect();

    let freqs: Vec<u64> = data
        .into_iter()
        .counts()
        .iter()
        .sorted_by_key(|&(_, v)| v)
        .map(|(&k, _)| k.parse().unwrap())
        .collect();
    println!(
        "Problem 1: {}",
        freqs.last_chunk::<3>().unwrap().iter().product::<u64>()
    );
    println!("Problem 2: {}", freqs.iter().take(3).product::<u64>());
}
