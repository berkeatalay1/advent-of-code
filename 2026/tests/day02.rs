use test_support::run_day;

fn assert_distances(program: &str, part1: usize, part2: usize) {
    let output = run_day(env!("CARGO_BIN_EXE_day02"), program);
    assert_eq!(output, format!("{part1}\n{part2}\n"), "program {program}");
}

#[test]
fn follows_sample_route() {
    assert_distances("obbvb", 16, 25);
}

#[test]
fn travels_full_laps_between_violet_waypoints() {
    assert_distances("vvvvvv", 35, 35);
}

#[test]
fn visits_colors_in_reverse_order() {
    assert_distances("vbgyor", 30, 31);
}

#[test]
fn starts_with_a_full_lap_to_red() {
    assert_distances("roygbv", 11, 31);
}
