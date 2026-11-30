use std::io::Write;
use std::process::{Command, Stdio};

fn run_day02(input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day02"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start day02");

    child
        .stdin
        .take()
        .expect("day02 stdin should be piped")
        .write_all(input.as_bytes())
        .expect("failed to write puzzle input");

    let output = child.wait_with_output().expect("failed to wait for day02");
    assert!(
        output.status.success(),
        "day02 failed for {input:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("day02 should print UTF-8")
}

fn chunk_checks(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("Checking current_control"))
        .collect()
}

#[test]
fn visits_each_id_in_comma_separated_inclusive_ranges() {
    let output = run_day02("7-8, 4-4\n");
    let checked_ids: Vec<_> = output
        .lines()
        .filter_map(|line| line.strip_prefix("Checking : "))
        .collect();

    assert_eq!(checked_ids, ["7", "8", "4"]);
    assert!(chunk_checks(&output).is_empty());
}

#[test]
fn checks_each_later_chunk_against_the_first() {
    let output = run_day02("121213-121213\n");

    assert_eq!(
        chunk_checks(&output),
        [
            "(1) with 2",
            "(1) with 1",
            "(1) with 2",
            "(1) with 1",
            "(1) with 3",
            "(12) with 12",
            "(12) with 13",
            "(121) with 213",
        ]
    );
}

#[test]
fn skips_chunk_sizes_that_do_not_divide_the_id_evenly() {
    let output = run_day02("12345-12345\n");

    assert!(
        output
            .lines()
            .any(|line| line == "Can't divide equal parts, 12345, 5, 2")
    );
    assert_eq!(
        chunk_checks(&output),
        ["(1) with 2", "(1) with 3", "(1) with 4", "(1) with 5"]
    );
}
