use rust_de_week4::RawTransaction;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = include_str!("../data/transactions.csv");
    let mut reader = csv::Reader::from_reader(data.as_bytes());
    let mut count = 0;
    for record in reader.deserialize::<RawTransaction>() {
        let raw = record?;
        println!("Raw input: {raw:?}");
        count += 1;
        // TODO W4.2: Validate, then write clean and rejected records separately.
    }
    println!("Read {count} raw records; validation and output are your exercises.");
    Ok(())
}
