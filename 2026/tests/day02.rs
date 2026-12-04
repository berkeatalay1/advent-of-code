use test_support::run_day;

fn assert_distance(program: &str, distance: usize) {
    let output = run_day(env!("CARGO_BIN_EXE_day02"), program);
    assert_eq!(output, format!("{distance}\n"), "program {program}");
}

#[test]
fn follows_sample_route() {
    assert_distance("obbvb", 16);
}

#[test]
fn travels_full_laps_between_violet_waypoints() {
    assert_distance("vvvvvv", 35);
}

#[test]
fn visits_colors_in_reverse_order() {
    assert_distance("vbgyor", 30);
}

#[test]
fn starts_with_a_full_lap_to_red() {
    assert_distance("roygbv", 11);
}
