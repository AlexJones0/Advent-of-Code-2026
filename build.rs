//! Build script to find all Rust solutions in day directories for ADvent of code 2026 and
//! generate a module declaration for each, as well as a `DAYS` table mapping day numbers
//! to their respective `solve` functions.

use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

fn main() {
    // Get the repository root via the `CARGO_MANIFEST_DIR` env var.
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());

    // Find 'Day XX' directories with a Rust solution.
    let mut days: Vec<(u8, PathBuf)> = fs::read_dir(&root)
        .expect("Could not read the repository root")
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let day = entry
                .file_name()
                .to_str()?
                .strip_prefix("Day ")?
                .parse()
                .ok()?;
            let sol = entry.path().join("Rust").join("sol.rs");
            sol.is_file().then_some((day, sol))
        })
        .collect();
    days.sort();

    // Write a module declaration for each discovered day, using the absolute paths.
    let mut out = String::new();
    for (day, sol) in &days {
        writeln!(
            out,
            "#[path = {:?}]\nmod day{:02};",
            sol.to_str().unwrap(),
            day
        )
        .unwrap();
    }

    // Create a `DAYS` table mapping each day to its `solve` functions.
    writeln!(out, "pub const DAYS: &[(u8, fn())] = &[").unwrap();
    for (day, _) in &days {
        writeln!(out, "    ({day}, day{day:02}::solve),").unwrap();
    }
    writeln!(out, "];").unwrap();

    // Find the build directory via `OUT_DIR` to create the new 'days.rs' file at.
    let path = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("days.rs");

    // Only write the file if the contents changed to avoid unnecessary rebuilds
    if fs::read_to_string(&path).ok().as_deref() != Some(out.as_str()) {
        fs::write(path, out).unwrap();
    }
}
