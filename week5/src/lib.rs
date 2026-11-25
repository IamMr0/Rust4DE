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

pub fn initialize(connection: &rusqlite::Connection) -> rusqlite::Result<()> {
    connection.execute_batch(include_str!("../sql/schema.sql"))
}

// TODO W5.1: Use a transaction and parameterized inserts.
// Return the number of NEW rows; ignore conflicts only on transaction_id.
// Return an error on other constraint failures so the batch rolls back.
pub fn load_batch(
    _connection: &mut rusqlite::Connection,
    _records: &[Transaction],
) -> Result<usize, Box<dyn std::error::Error>> {
    Err(std::io::Error::other("Exercise W5.1 is not implemented").into())
}
#[derive(Debug, serde::Deserialize)]
pub struct RawTransaction {
    pub transaction_id: String,
    pub customer: String,
    pub amount_cents: String,
}
