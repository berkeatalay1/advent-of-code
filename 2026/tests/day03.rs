use test_support::run_day;

fn assert_part1(grid: &str, expected: usize) {
    let output = run_day(env!("CARGO_BIN_EXE_day03"), grid);
    let (part1, part2) = output.trim_end().split_once('\n').expect("expected both parts");
    assert_eq!(part1, format!("Square count {expected}"));
    part2.strip_prefix("Part 2: ").expect("missing Part 2 label").parse::<usize>().expect("expected a square count");
}

fn assert_one_square_at_any_rotation(grid: &str) {
    let output = run_day(env!("CARGO_BIN_EXE_day03"), grid);
    assert_eq!(output.lines().nth(1), Some("Part 2: 1"));
}

#[test]
fn counts_four_inner_squares_and_one_outer_square() {
    let grid = include_str!("fixtures/day03/five-squares.txt");
    assert_part1(grid, 5);
}

#[test]
fn counts_two_square() {
    let grid = include_str!("fixtures/day03/two-square-1.txt");
    assert_part1(grid, 2);
}

#[test]
fn counts_two_square_2() {
    let grid = include_str!("fixtures/day03/two-square-2.txt");
    assert_part1(grid, 2);
}

#[test]
fn squares_everywhere() {
    let grid = include_str!("fixtures/day03/30303030.txt");
    assert_part1(grid, 30);
}

#[test]
fn part2_axis_aligned_square() {
    assert_one_square_at_any_rotation(include_str!("fixtures/day03/axis-aligned.txt"));
}

#[test]
fn part2_tilted_square() {
    assert_one_square_at_any_rotation(include_str!("fixtures/day03/tilted.txt"));
}

#[test]
fn part2_diamond_square() {
    assert_one_square_at_any_rotation(include_str!("fixtures/day03/diamond.txt"));
}

#[test]
fn part2_tilted_wide_square() {
    assert_one_square_at_any_rotation(include_str!("fixtures/day03/tilted-wide.txt"));
}
