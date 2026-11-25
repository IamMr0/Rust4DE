use rust_de_week2::{find_transaction, sample_records, total_for_customer};

#[test]
#[ignore = "W2.1: implement borrowed customer totals"]
fn totals_can_reuse_the_same_records() {
    let records = sample_records();
    assert_eq!(total_for_customer(&records, "Alice"), 20000);
    assert_eq!(total_for_customer(&records, "Bob"), 4500);
    assert_eq!(total_for_customer(&records, "Missing"), 0);
    assert_eq!(records.len(), 3);
}

#[test]
#[ignore = "W2.2: implement borrowed lookup"]
fn lookup_distinguishes_present_and_missing_ids() {
    let records = sample_records();
    assert_eq!(
        find_transaction(&records, "t1").map(|r| r.amount_cents),
        Some(12000)
    );
    assert!(find_transaction(&records, "missing").is_none());
}
