# Advent of Code 2026

Repository storing my solutions for Advent of Code 2026.
Solutions are in whatever language I feel like using that day.

## Running

Each day is stored in a separate `Day XX/language/sol.ext` file, with that day's input in `Day XX/data.txt`.
The templates in `stub/` provide a starting point for each day.

For Python, you can run an individual day by running e.g. `python3 'Day XX/Python/sol.py'` or `python3 all.py --day XX`.
All solutions can be run in one go using `python3 all.py`.

For Rust, you can run an individual day by running e.g. `cargo run -- --day XX`
All solutions can be run in one go by running `cargo run`, and `cargo run --release` gives an optimized build.

For Zig, you can run an individual day by running e.g. `zig build run -- --day XX`.
All solutions can be run in one go using `zig build run`, and `-Doptimize=ReleaseFast` gives an optimized build.
