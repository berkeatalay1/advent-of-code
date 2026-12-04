use test_support::run_day;

#[test]
fn reads_sample_from_stdin() {
    let output = run_day(env!("CARGO_BIN_EXE_day02"), "first\nsecond\n");
    assert_eq!(output, "Read 2 input lines.\n");
}
