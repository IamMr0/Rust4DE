# Transaction ETL capstone starter

Use this package during Week 8 to assemble your completed Rust data pipeline. The scaffold compiles, previews raw CSV, and handles CLI errors. Validation, loading, and pipeline orchestration remain exercises.

## Run

From this folder:

```powershell
cargo run -- --help
cargo run
# After completing src/lib.rs, src/transform.rs, and src/load.rs:
cargo run -- --run --input data/transactions.csv --db output/transactions.db --rejects output/rejects.csv --min-amount-cents 8000
```

Preview mode reads input without writing anything. The unfinished `--run` mode returns a nonzero exit status and explains that the exercise must be implemented.

## Data contract

- Trim IDs and customer names; reject blank values.
- Parse nonnegative integer cents. Invalid values reject the row with a reason.
- Validate before handling duplicates. The first valid record for each ID wins, including across reruns.
- Fail on input/output, schema, or database errors. Use a single database transaction for a file so fatal load errors roll back inserts.
- Create missing output directories. Reject output includes a header, input record number, original fields, and reason; replace it on each run.
- Reject files are diagnostics and do not roll back with the database.
- Query stored transactions for the summary. Filter individual amounts using the threshold before grouping, and sort customers for deterministic stdout. Send diagnostics to stderr.

## Expected fixture results

| Run | Read | Rejected | Duplicates | Inserted |
| --- | --- | --- | --- | --- |
| First, empty database | 8 | 3 | 1 | 4 |
| Second, same database | 8 | 3 | 5 | 0 |

Stored totals are Alice 20000 and Bob 7000 cents. With an 8000-cent threshold the summary contains Alice 20000 cents. See `sql/reconcile.sql`.

## Validate

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --ignored
```

The acceptance test is ignored until you implement the exercises. It checks both runs, the stored count and total, and the reject count. Remove its ignore marker once it passes. Add your own rollback, threshold, and fatal-error tests.

## Finish during Week 8

- [ ] Complete pipeline modules using your weekly work.
- [ ] Document dependencies and how to run on a fresh checkout.
- [ ] Include actual sample stdout/stderr and failure recovery instructions.
- [ ] Explain your ownership and error-handling decisions.
- [ ] Record measured performance with input size and build mode.
- [ ] Demonstrate a load, rejects, SQL reconciliation, and a rerun.
