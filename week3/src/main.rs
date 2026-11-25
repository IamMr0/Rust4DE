use rust_de_week3::sample_records;

fn main() {
    println!(
        "Loaded {} in-memory example records.",
        sample_records().len()
    );
    println!("Implement parsing, grouping, and filtering in src/lib.rs.");
    println!("Run cargo test -- --ignored to see the exercise requirements.");
}
