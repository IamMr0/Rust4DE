use rust_de_week5::{RawTransaction, initialize};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connection = rusqlite::Connection::open_in_memory()?;
    initialize(&connection)?;
    println!("SQLite opened and the exercise schema was created in memory.");
    let mut reader =
        csv::Reader::from_reader(include_bytes!("../data/transactions.csv").as_slice());
    let mut count = 0;
    for raw in reader.deserialize::<RawTransaction>() {
        let _raw = raw?;
        count += 1;
    }
    println!("The CSV contains {count} raw records to validate and load.");
    println!("No records loaded yet. Implement load_batch in src/lib.rs.");
    Ok(())
}
