#[derive(Debug, PartialEq, Eq)]
pub struct Transaction {
    pub transaction_id: String,
    pub customer: String,
    pub amount_cents: i64,
}

pub fn sample_records() -> Vec<Transaction> {
    vec![
        Transaction {
            transaction_id: "t1".into(),
            customer: "Alice".into(),
            amount_cents: 12000,
        },
        Transaction {
            transaction_id: "t2".into(),
            customer: "Bob".into(),
            amount_cents: 4500,
        },
        Transaction {
            transaction_id: "t3".into(),
            customer: "Alice".into(),
            amount_cents: 8000,
        },
    ]
}

// TODO W2.1: Read records by borrowing them, and sum matches without cloning.
pub fn total_for_customer(_records: &[Transaction], _customer: &str) -> i64 {
    0 // Exercise placeholder; see tests/exercises.rs.
}

// TODO W2.2: Return a borrowed record if its ID is found.
pub fn find_transaction<'a>(_records: &'a [Transaction], _id: &str) -> Option<&'a Transaction> {
    None
}
