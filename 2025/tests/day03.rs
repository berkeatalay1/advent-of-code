#[path = "../../test_support.rs"]
mod test_support;

fn assert_total_voltage(input: &str, expected: u64) {
    let stdout = test_support::run_day(env!("CARGO_BIN_EXE_day03"), input);
    let expected_line = format!("Total Voltage is {expected}");
    assert!(
        stdout.lines().any(|line| line == expected_line),
        "expected {expected_line:?} for {input:?}, got {stdout:?}"
    );
}

#[test]
fn picks_the_second_digit_after_the_first() {
    assert_total_voltage("8192\n", 92);
}

#[test]
fn reserves_the_last_digit_for_the_second_pick() {
    assert_total_voltage("129\n", 29);
}

#[test]
fn picks_the_earlier_first_digit_on_a_tie() {
    assert_total_voltage("991\n", 99);
}

#[test]
fn searches_the_whole_suffix_for_the_second_digit() {
    assert_total_voltage("9128\n", 98);
}

#[test]
fn sums_the_voltage_across_banks() {
    assert_total_voltage("8192\n129\n991\n9128\n", 318);
}
