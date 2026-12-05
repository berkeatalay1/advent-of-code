use test_support::run_day;

#[test]
fn counts_four_inner_squares_and_one_outer_square() {
    let grid = include_str!("fixtures/day03/five-squares.txt");
    let output = run_day(env!("CARGO_BIN_EXE_day03"), grid);
    assert_eq!(output, "Square count 5\n");
}

#[test]
fn counts_two_square() {
    let grid = include_str!("fixtures/day03/two-square-1.txt");
    let output = run_day(env!("CARGO_BIN_EXE_day03"), grid);
    assert_eq!(output, "Square count 2\n");
}

#[test]
fn counts_two_square_2() {
    let grid = include_str!("fixtures/day03/two-square-2.txt");
    let output = run_day(env!("CARGO_BIN_EXE_day03"), grid);
    assert_eq!(output, "Square count 2\n");
}

#[test]
fn squares_everywhere() {
    let grid = include_str!("fixtures/day03/30303030.txt");
    let output = run_day(env!("CARGO_BIN_EXE_day03"), grid);
    assert_eq!(output, "Square count 30\n");
}
