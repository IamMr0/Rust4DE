use rust_de_week7::{parallel_total, sequential_total};

#[test]
fn baseline_handles_boundary_and_empty_input() {
    assert_eq!(sequential_total(&[12000, 4500, 8000], 8000), 20000);
    assert_eq!(sequential_total(&[], 0), 0);
}

#[test]
#[ignore = "W7.1: implement the parallel experiment"]
fn parallel_results_match_the_baseline() {
    for amounts in [vec![], vec![0], vec![12000, 4500, 8000], vec![100; 10000]] {
        for minimum in [0, 100, 8000, 20000] {
            assert_eq!(
                parallel_total(&amounts, minimum),
                Some(sequential_total(&amounts, minimum))
            );
        }
    }
}
