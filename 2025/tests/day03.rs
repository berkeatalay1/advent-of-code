use std::io::Write;
use std::process::{Command, Stdio};

fn assert_total_voltage(input: &str, expected: u64) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day03"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start day03");

    child
        .stdin
        .take()
        .expect("day03 stdin should be piped")
        .write_all(input.as_bytes())
        .expect("failed to write puzzle input");

    let output = child.wait_with_output().expect("failed to wait for day03");
    assert!(
        output.status.success(),
        "day03 failed for {input:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("day03 should print UTF-8");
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
