# Rust for Data Engineering

This Cargo project is the starting point for Week 1. The program filters a small list of transactions and sums the amounts that pass the filter, like combining SQL's `WHERE` and `SUM`.

## Run the example

From the parent folder, run these commands in PowerShell.

```powershell
cd rust_de_basics
cargo run
```

With the default minimum amount of `100.0`, the program prints the following output.

```text
Customer: Alice, amount: 120.00
Total: 120.00
```

## First exercise

In [src/main.rs](src/main.rs), change `minimum_amount` from `100.0` to `80.0` and run `cargo run` again. Both of Alice's transactions should appear, and the total should be `200.00`. The `>=` comparison includes the transaction whose amount equals the minimum.
