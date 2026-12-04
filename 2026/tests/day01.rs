use test_support::run_day;

fn assert_rankings(input: &str, least_frequent: &str, most_frequent: &str) {
    let output = run_day(env!("CARGO_BIN_EXE_day01"), input);
    assert_eq!(output, format!("{least_frequent}{most_frequent}"));
}

#[test]
fn prints_three_least_and_most_frequent_ids_and_their_products() {
    assert_rankings(
        "1\n7\n5\n9\n7\n9\n5\n9\n7\n9\n",
        "1: 1\n5: 2\n7: 3\nTotal 35\n",
        "9: 4\n7: 3\n5: 2\nTotal 315\n",
    );
}

#[test]
fn smaller_numeric_ids_win_ties_at_the_cutoff() {
    let tied_ranking = "2: 1\n3: 1\n10: 1\nTotal 60\n";
    assert_rankings("20\n10\n3\n2\n", tied_ranking, tied_ranking);
}

#[test]
fn handles_fewer_than_three_distinct_ids() {
    assert_rankings(
        "4\n-2\n4\n",
        "-2: 1\n4: 2\nTotal -8\n",
        "4: 2\n-2: 1\nTotal -8\n",
    );
}
