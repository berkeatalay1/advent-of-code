# Advent of Code in Rust

This is where I keep my Rust solutions to [Advent of Code](https://adventofcode.com/), an annual series of programming puzzles by Eric Wastl. I solve the puzzles on my own and use this repo to keep the code and jot down what I learned along the way.

## Years

- [2026](2026/README.md)
- [2025](2025/README.md)

## Run a day

From the repository root:

```sh
./run 2026 1
```

The runner uses `inputs/2026/day01.txt` and passes it to your Rust binary on standard input. You can also pass a different file or pipe input:

```sh
./run 2026 1 sample.txt
printf 'sample input\n' | ./run 2026 1 -
```

## Add a day

```sh
./new_day 2026
```

The script creates the next day's `main.rs`, prepares `inputs/<year>/day<DD>.txt`, and adds the day to that year's README. Save your puzzle input in the generated file, then use the `./run` command printed by the script. Git ignores the `inputs/` directory.

If a solution grows, you can add modules alongside `main.rs`. Keep puzzle text on the [official site](https://adventofcode.com/about).
