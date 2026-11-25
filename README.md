# Rust for Data Engineering

An eight-week Rust learning path for a data engineer who already knows Python and SQL.

Start with the [8-week study plan](docs/STUDY_PLAN.md). Budget **6–8 hours per week**. You will grow from the existing transaction example into a tested CSV-to-SQLite pipeline.

## Repository layout

- `week1/`: existing Cargo project and transaction example.
- `week2/`–`week8/`: folders for weekly practice; initialize each when you reach it.
- `projects/`: final pipeline project, built in Week 8 from your earlier work.
- `docs/`: study plan and your learning notes.

## Run the example

From the `Rust4DE` folder, run this command in PowerShell. Each weekly project has its own `Cargo.toml`.

```powershell
cargo run --manifest-path .\week1\Cargo.toml
```

The program filters transactions and sums qualifying amounts, like SQL's `WHERE` and `SUM`. With the default minimum amount of `100.0`, it prints:

```text
Customer: Alice, amount: 120.00
Total: 120.00
```

## First exercise

In [week1/src/main.rs](week1/src/main.rs), change `minimum_amount` from `100.0` to `80.0` and run the command again. Both of Alice's transactions should appear, and the total should be `200.00`. The `>=` comparison includes the transaction whose amount equals the minimum.

Next, follow Week 1 in the study plan. Keep the first version simple; ownership and structured records follow in Week 2.
