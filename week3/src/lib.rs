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

use std::collections::HashMap;

// TODO W3.1: Parse an integer amount and reject negatives; zero is valid.
pub fn parse_amount(_text: &str) -> Result<i64, String> {
    Err("Exercise W3.1 is not implemented".into())
}

// TODO W3.2: Aggregate borrowed records by customer.
pub fn totals_by_customer(_records: &[Transaction]) -> HashMap<String, i64> {
    HashMap::new()
}

// TODO W3.3: Use an inclusive threshold, as in SQL WHERE amount >= minimum.
pub fn total_at_least(_records: &[Transaction], _minimum: i64) -> i64 {
    0
}
