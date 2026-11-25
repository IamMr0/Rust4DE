// This sequential baseline is provided; measure before optimizing.
pub fn sequential_total(amounts: &[i64], minimum: i64) -> i64 {
    amounts
        .iter()
        .copied()
        .filter(|amount| *amount >= minimum)
        .sum()
}

// TODO W7.1: Implement the same calculation with rayon::prelude::*.
// Return Some(total) after implementing it; None means unfinished.
pub fn parallel_total(_amounts: &[i64], _minimum: i64) -> Option<i64> {
    None
}
#[derive(Debug, serde::Deserialize)]
pub struct RawTransaction {
    pub transaction_id: String,
    pub customer: String,
    pub amount_cents: String,
}
