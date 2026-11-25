use rust_de_week7::{RawTransaction, parallel_total, sequential_total};
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut reader =
        csv::Reader::from_reader(include_bytes!("../data/transactions.csv").as_slice());
    let mut fixture_count = 0;
    for raw in reader.deserialize::<RawTransaction>() {
        let _raw = raw?;
        fixture_count += 1;
    }
    println!("Practice fixture: {fixture_count} raw CSV records.");
    println!(
        "Rayon worker threads available: {}",
        rayon::current_num_threads()
    );
    let amounts: Vec<i64> = (0..100_000).map(|value| (value % 1000) * 100).collect();
    let started = Instant::now();
    let total = sequential_total(&amounts, 8000);
    println!(
        "Sequential total: {total} cents; elapsed: {:?}",
        started.elapsed()
    );
    match parallel_total(&amounts, 8000) {
        Some(parallel) => assert_eq!(parallel, total, "Parallel output must match"),
        None => println!("Parallel experiment is unfinished; see README.md."),
    }
    println!("This measures transformation only, not CSV parsing or SQLite loading.");
    Ok(())
}
