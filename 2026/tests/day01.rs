#[path = "../../test_support.rs"]
mod test_support;

fn run_day01(input: &str) -> String {
    test_support::run_day(env!("CARGO_BIN_EXE_day01"), input)
}

#[test]
fn prints_three_most_frequent_ids_and_their_product() {
    let input = "1\n7\n5\n9\n7\n9\n5\n9\n7\n9\n";
    assert_eq!(run_day01(input), "9: 4\n7: 3\n5: 2\nTotal 315\n");
}

#[test]
fn smaller_numeric_ids_win_ties_at_the_cutoff() {
    assert_eq!(run_day01("20\n10\n3\n2\n"), "2: 1\n3: 1\n10: 1\nTotal 60\n");
}

#[test]
fn handles_fewer_than_three_distinct_ids() {
    assert_eq!(run_day01("4\n-2\n4\n"), "4: 2\n-2: 1\nTotal -8\n");
}
