# Advent of Code in Rust

This is where I keep my Rust solutions to [Advent of Code](https://adventofcode.com/), an annual series of programming puzzles by Eric Wastl. I solve the puzzles on my own and use this repo to keep the code and jot down what I learned along the way.

## Years

- [2026](2026/README.md)
- [2025](2025/README.md)

## Run a day

Use a Rust toolchain that supports edition 2024 and run these commands from the repository root. Each year is a Cargo package, and each day is a separate binary. This runs Day 1 of 2026 with your saved input.

```sh
./run 2026 1
```

The runner uses `inputs/2026/day01.txt` and passes it to your Rust binary on standard input. Pass a different file as the third argument, or use `-` to read from a pipe.

```sh
./run 2026 1 sample.txt
printf '4\n-2\n4\n' | ./run 2026 1 -
```

## Test a day

Use `./test YEAR DAY` to run the integration tests for the puzzle you’re working on. For example, this tests Day 1 of 2026.

```sh
./test 2026 1
```

The single-day helper looks for `<year>/tests/day<DD>.rs`. Each test can use the [shared runner](test-support/src/lib.rs) to pass sample input to its day’s binary and assert on the returned stdout.

## Add a day

```sh
./new_day 2026
```

The script creates `<year>/src/bin/day<DD>/main.rs` for the day after the highest existing day in that year's package, prepares `inputs/<year>/day<DD>.txt`, and adds the day to that year's README. Save your puzzle input in the generated file, then use the `./run` command printed by the script. Git ignores the `inputs/` directory.

The script also creates a passing integration test in `<year>/tests/day<DD>.rs` for the starter binary. Replace its two-line input and expected output with your puzzle example as you implement the solution.

If a solution grows, you can add modules alongside `main.rs`. Keep puzzle text on the [official site](https://adventofcode.com/about).
