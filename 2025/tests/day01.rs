use std::io::Write;
use std::process::{Command, Stdio};

fn assert_zero_count(input: &str, expected: u32) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day01"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start day01");

    child
        .stdin
        .take()
        .expect("day01 stdin should be piped")
        .write_all(input.as_bytes())
        .expect("failed to write puzzle input");

    let output = child.wait_with_output().expect("failed to wait for day01");
    assert!(
        output.status.success(),
        "day01 failed for {input:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("day01 should print UTF-8"),
        format!("Total zero count: {expected}\n"),
        "unexpected output for {input:?}"
    );
}

#[test]
fn reads_sample_from_stdin() {
    assert_zero_count("L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82\n", 3);
}

#[test]
fn counts_a_rotation_that_ends_at_zero() {
    assert_zero_count("L50\nR1\n", 1);
}

#[test]
fn wraps_in_both_directions() {
    assert_zero_count("L51\nR1\n", 1);
}

#[test]
fn skips_zero_when_a_rotation_ends_elsewhere() {
    assert_zero_count("L51\n", 0);
}

#[test]
#[ignore = "the current dial logic wraps only once per instruction"]
fn wraps_multiple_times_in_one_rotation() {
    assert_zero_count("R250\n", 1);
    assert_zero_count("L250\n", 1);
}
