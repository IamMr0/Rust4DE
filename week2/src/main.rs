use rust_de_week2::sample_records;

fn main() {
    let records = sample_records();
    for record in &records {
        println!(
            "{}: {} = {} cents",
            record.transaction_id, record.customer, record.amount_cents
        );
    }
    println!(
        "The vector still has {} records after borrowing.",
        records.len()
    );
    println!("Next: implement the functions in src/lib.rs. Read README.md.");
}
