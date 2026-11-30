use std::io::Write;
use std::process::{Command, Stdio};

const SAMPLE: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82\n";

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
    assert_zero_count(SAMPLE, 3);
}

#[test]
fn follows_sample_dial_positions() {
    let expected_positions = [82, 52, 0, 95, 55, 0, 99, 0, 14, 32];
    assert_eq!(SAMPLE.lines().count(), expected_positions.len());
    assert_zero_count("R50\n", 1);

    let mut input = String::new();
    let mut zero_count = 0;
    for (rotation, position) in SAMPLE.lines().zip(expected_positions) {
        input.push_str(rotation);
        input.push('\n');
        if position == 0 {
            zero_count += 1;
        }
        assert_zero_count(&input, zero_count);

        // One extra turn should land on zero from the expected position.
        let steps_to_zero = 100 - position;
        let input_with_extra_turn = format!("{input}R{steps_to_zero}\n");
        assert_zero_count(&input_with_extra_turn, zero_count + 1);
    }
}

#[test]
fn turns_from_eleven_to_nineteen_then_zero() {
    // L39 puts the dial at 11 from its starting position of 50.
    assert_zero_count("L39\nR89\n", 1);
    assert_zero_count("L39\nR8\n", 0);
    assert_zero_count("L39\nR8\nL19\n", 1);
}

#[test]
fn turns_from_zero_to_ninety_nine_and_back() {
    assert_zero_count("L50\n", 1);
    assert_zero_count("L50\nL1\n", 1);
    assert_zero_count("L50\nL1\nR1\n", 2);
}

#[test]
fn turns_from_five_to_ninety_five_then_zero() {
    // L45 puts the dial at 5 from its starting position of 50.
    assert_zero_count("L45\nR95\n", 1);
    assert_zero_count("L45\nL10\n", 0);
    assert_zero_count("L45\nL10\nR5\n", 1);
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
fn wraps_multiple_times_in_one_rotation() {
    assert_zero_count("R250\n", 1);
    assert_zero_count("L250\n", 1);
}
