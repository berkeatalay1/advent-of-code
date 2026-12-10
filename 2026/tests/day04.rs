use test_support::run_day;

#[test]
fn reads_sample_from_stdin() {
    let output = run_day(env!("CARGO_BIN_EXE_day04"), "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n");
    assert_eq!(output, "16\nPart 2: 29\n");
}
