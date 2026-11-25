# Week 6 A pipeline command line interface

Configure and operate your pipeline with useful errors. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week6
cargo run
```

`src/main.rs` handles arguments and exit status. `model`, `extract`, `transform`, and `load` modules are ready. Validation, loading, and the run function are exercises. Preview mode reads raw input only.

## Five study sessions

1. Run --help, then the preview. Explain each option.
2. Bring your completed validation and loader into the matching modules.
3. Complete run: validate input, stream records, write rejects, and load atomically.
4. Use stderr for diagnostics and stdout for the sorted customer summary. Apply the threshold before aggregation.
5. Pass the acceptance test and document failures, duplicate policy, and reruns.

## Reading

Rust Book Chapter 7 and [clap documentation](https://docs.rs/clap/latest/clap/). Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

## Check your work

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Exercise tests in `tests/` have an `#[ignore]` marker so the starter compiles before you solve it. **Ignored means unfinished, not passed.** Run them explicitly:

```powershell
cargo test -- --ignored
```

To focus on one exercise, use `cargo test TEST_NAME -- --ignored`. Once it passes, remove its `#[ignore]` marker so normal tests keep checking it.

**Done when:** CLI smoke tests and the ignored acceptance test pass. First run reports 8 read, 3 rejected, 1 duplicate, 4 inserted; second run reports 8, 3, 5, 0.

**Hint:** Create output directories before opening files. Keep per-row validation errors separate from fatal I/O, schema, and database errors.

## Preview and pipeline commands

From `week6/`:

```powershell
cargo run -- --help
cargo run -- --input data/transactions.csv
# After completing the exercises:
cargo run -- --run --input data/transactions.csv --db output/transactions.db --rejects output/rejects.csv --min-amount-cents 8000
```

The preview does not validate or write records. `--run` returns a clear unfinished-exercise error until you implement the pipeline.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
