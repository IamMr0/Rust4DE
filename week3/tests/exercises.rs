use rust_de_week3::{parse_amount, sample_records, total_at_least, totals_by_customer};

#[test]
#[ignore = "W3.1: parse amounts and reject invalid input"]
fn amount_validation() {
    assert_eq!(parse_amount("12000"), Ok(12000));
    assert_eq!(parse_amount("0"), Ok(0));
    assert!(parse_amount("-1").is_err());
    assert!(parse_amount("oops").is_err());
    assert!(parse_amount("999999999999999999999999").is_err());
}

#[test]
#[ignore = "W3.2: group records by customer"]
fn customer_totals_and_empty_input() {
    let totals = totals_by_customer(&sample_records());
    assert_eq!(totals.get("Alice"), Some(&20000));
    assert_eq!(totals.get("Bob"), Some(&4500));
    assert!(totals_by_customer(&[]).is_empty());
}

#[test]
#[ignore = "W3.3: include the threshold boundary"]
fn inclusive_threshold_and_empty_input() {
    assert_eq!(total_at_least(&sample_records(), 8000), 20000);
    assert_eq!(total_at_least(&sample_records(), 20000), 0);
    assert_eq!(total_at_least(&[], 0), 0);
}
