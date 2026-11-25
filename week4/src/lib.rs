#[derive(Debug, serde::Deserialize)]
pub struct RawTransaction {
    pub transaction_id: String,
    pub customer: String,
    pub amount_cents: String,
}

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

// TODO W4.1: Trim required text, parse cents, and return a validated Transaction.
pub fn validate(_raw: RawTransaction) -> Result<Transaction, String> {
    Err("Exercise W4.1 is not implemented".into())
}
