use rust_de_week5::{Transaction, initialize, load_batch, sample_records};

#[test]
fn schema_rejects_negative_amounts() {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    initialize(&connection).unwrap();
    assert!(
        connection
            .execute(
                "INSERT INTO transactions VALUES (?1, ?2, ?3)",
                ("bad", "Alice", -1),
            )
            .is_err()
    );
}

#[test]
#[ignore = "W5.1: implement inserts with an idempotent transaction"]
fn repeated_load_does_not_duplicate_rows() {
    let mut connection = rusqlite::Connection::open_in_memory().unwrap();
    initialize(&connection).unwrap();
    assert_eq!(load_batch(&mut connection, &sample_records()).unwrap(), 3);
    assert_eq!(load_batch(&mut connection, &sample_records()).unwrap(), 0);
    let totals: (i64, i64) = connection
        .query_row(
            "SELECT COUNT(*), SUM(amount_cents) FROM transactions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(totals, (3, 24500));
}

#[test]
#[ignore = "W5.1: roll back all inserts when a later insert fails"]
fn failed_batch_rolls_back() {
    let mut connection = rusqlite::Connection::open_in_memory().unwrap();
    initialize(&connection).unwrap();
    let mut records = sample_records();
    records.push(Transaction {
        transaction_id: "bad".into(),
        customer: "Alice".into(),
        amount_cents: -1,
    });
    assert!(load_batch(&mut connection, &records).is_err());
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM transactions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
}
