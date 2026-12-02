/*
 * FILE: Day 02/Rust/sol.rs
 * Author: Alex Jones
 * Desc: Solution to day 2 problems (3 & 4) for Advent of Code 2026, solved in Rust.
 */
use std::{collections::{hash_map::Entry}, fs, ops::Rem};

use itertools::Itertools;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve() {
    let contents: String = fs::read_to_string("Day 02/data.txt")
        .expect("Could not read data file")
        .trim()
        .replace("\r", "");
    let data: Vec<&str> = contents
        .split("\n")
        .collect();

    let (mut dist, mut pos) = (0, 0);
    for next_waypoint in data[0].chars() {
        let travel = WAYPOINTS.iter().cycle().skip(pos + 1).position(|&c| c == next_waypoint).unwrap() + 1;
        dist += travel;
        pos = (pos + travel).rem(WAYPOINTS.len());
    }
    println!("Problem 3: {}", dist);

    let mut program_waypoints = data[0].chars().counts();
    let (mut dist, mut pos) = (0, 0);
    while !program_waypoints.is_empty() {
        let mut next_waypoints = WAYPOINTS;
        next_waypoints.rotate_left(pos);
        for (mut travel, &color) in next_waypoints.iter().enumerate().rev() {
            travel += 1;
            match program_waypoints.entry(color) {
                Entry::Vacant(_) => continue,
                Entry::Occupied(mut entry ) => {
                    *entry.get_mut() -= 1;
                    if *entry.get() == 0 {
                        entry.remove();
                    }
                },
            }
            dist += travel;
            pos = (pos + travel).rem(WAYPOINTS.len());
            break;
        }
    }
    println!("Problem 4: {}", dist);
}
