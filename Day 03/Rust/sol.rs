/*
 * FILE: Day 03/Rust/sol.rs
 * Author: Alex Jones
 * Desc: Solution to day 3 problems (5 & 6) for Advent of Code 2026, solved in Rust.
 */
use std::{collections::HashSet, fs};

use itertools::Itertools;

fn tree_key(width: usize, x: i32, y: i32) -> i32 {
    y * width as i32 + x
}

fn in_bounds(dims: (i32, i32), x: i32, y: i32) -> bool {
    0 <= x && x < dims.0 && 0 <= y && y < dims.1
}

pub fn solve() {
    let contents: String = fs::read_to_string("Day 03/data.txt")
        .expect("Could not read data file")
        .trim()
        .replace("\r", "");
    let data: Vec<Vec<char>> = contents
        .split("\n")
        .map(|s| s.chars().collect())
        .collect();

    let height = data.len();
    let width = data.first().unwrap().len();

    let mut squares = 0usize;
    let start_positions = (1..height - 1).rev().map(|y| (0, y)).chain((0..width).map(|x| (x, 0)));
    for (sx, sy) in start_positions {
        let mut trees = Vec::with_capacity(width.max(height) - sx.max(sy));
        let mut z = 0;
        while sx + z < width && sy + z < height {
            if data[sy + z][sx + z] == '#' {
                trees.push(z);
            }
            z += 1
        }
        if trees.is_empty() {
            continue;
        }
        for (i, z1) in trees[..trees.len() - 1].iter().enumerate() {
            for z2 in trees[i + 1..].iter() {
                squares += (data[sy + z1][sx + z2] == '#' && data[sy + z2][sx + z1] == '#') as usize;
            }
        }
    }
    println!("Problem 5: {}", squares);

    let dims = (width as i32, height as i32);
    let mut trees = Vec::new();
    for (y, row) in data.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '#' {
                trees.push((x, y));
            }
        }
    }
    let mut seen = HashSet::new();
    for (i, t1) in trees[..trees.len()-1].iter().enumerate() {
        for t2 in trees[i+1..].iter() {
            let k1 = tree_key(width, t1.0 as i32, t1.1 as i32);
            let k2 = tree_key(width, t2.0 as i32, t2.1 as i32);
            if k1 >= k2 {
                continue;
            }
            let (dx, dy) = (t2.0 as i32 - t1.0 as i32, t2.1 as i32 - t1.1 as i32);
            let t3 = (t1.0 as i32 + dy, t1.1 as i32 - dx);
            let t4 = (t2.0 as i32 + dy, t2.1 as i32 - dx);
            if in_bounds(dims, t3.0, t3.1) && in_bounds(dims, t4.0, t4.1) && data[t3.1 as usize][t3.0 as usize] == '#' && data[t4.1 as usize][t4.0 as usize] == '#' {
                let k3 = tree_key(width, t3.0, t3.1);
                let k4 = tree_key(width, t4.0, t4.1);
                if k3 < k4 {
                    let key: (i32, i32, i32, i32) = [k1, k2, k3, k4].into_iter().sorted().collect_tuple().unwrap();
                    seen.insert(key);
                }
            }
        }
    }
    println!("Problem 6: {}", seen.len());
}
