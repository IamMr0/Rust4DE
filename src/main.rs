fn main() {
    // Each record contains: (customer, amount)
    let transactions = vec![
        ("Alice", 120.0),
        ("Bob", 45.0),
        ("Alice", 80.0),
    ];

    let mut total = 0.0;

    for (customer, amount) in transactions {
        if amount >= 100.0 {
            println!("Customer: {customer}, amount: {amount:.2}");
            total += amount;
        }
    }

    println!("Total: {total:.2}");
}