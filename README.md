# Rust for Data Engineering

A Rust learning path for a data engineer who already knows Python and SQL.

Start with the [study plan](docs/STUDY_PLAN.md). Budget **6–8 hours per week**. Build a tested CSV-to-SQLite pipeline in Weeks 1–8, then use the same capstone to practice larger loads, daily Parquet queries, and recovery in Weeks 9–11.

## Repository layout

- `week1/`: existing Cargo project and transaction example.
- `week2/`–`week8/`: initialized Cargo projects with instructions and starter code.
- `projects/transaction_etl/`: prepared capstone scaffold for Week 8.
- `docs/`: study plan and your learning notes.

## Open your current week

| Week | Instructions | Focus |
| --- | --- | --- |
| 1 | [Start Week 1](week1/README.md) | Syntax and transactions |
| 2 | [Start Week 2](week2/README.md) | Ownership and borrowing |
| 3 | [Start Week 3](week3/README.md) | Transformations, errors, and tests |
| 4 | [Start Week 4](week4/README.md) | CSV and validation |
| 5 | [Start Week 5](week5/README.md) | SQLite loading |
| 6 | [Start Week 6](week6/README.md) | CLI and pipeline modules |
| 7 | [Start Week 7](week7/README.md) | Performance experiments |
| 8 | [Start Week 8](week8/README.md) | Capstone integration |
| 9 | [Start Week 9](docs/STUDY_PLAN.md#week-9-process-more-data-than-your-memory-budget) | Memory budget and throughput |
| 10 | [Start Week 10](docs/STUDY_PLAN.md#week-10-write-daily-parquet-and-verify-which-files-sql-reads) | Daily Parquet and SQL |
| 11 | [Start Week 11](docs/STUDY_PLAN.md#week-11-resume-a-failed-load-across-files) | Multi-file recovery and reconciliation |

Weeks 1–8 include starter packages and run commands. Weeks 9–11 have five practice sessions each in the study plan and build on your completed capstone. Sample CSV files are included from Week 4. SQL files and a deterministic benchmark-data generator are supplied where needed. Dependencies are declared in each starter package. Cargo downloads them on the first build. SQLite's bundled build requires the Windows C/C++ build tools.

The starter programs compile and run, while exercise functions are intentionally unfinished. Exercise tests have `#[ignore]` markers: **ignored tests are not completed exercises**. Inside your current week, use `cargo test -- --ignored` to try them, then remove each marker once you solve the exercise. Week 8's acceptance test lives in the capstone package.

The packages stay independent. Run commands inside the relevant week's folder; `.cargo/config.toml` shares compiled dependencies in the root `target/` folder.

## Check the setup

From the repository root:

```powershell
.\scripts\check-all.ps1
```

This checks formatting, Clippy, and active tests for all eight weeks plus the capstone. It does not run unfinished exercise tests. Track your explanations in [the learning log](docs/learning-log.md).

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
