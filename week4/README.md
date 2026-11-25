# Week 4 CSV input and output

Validate real files and preserve rejected input with a reason. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week4
cargo run
```

`src/main.rs` reads embedded CSV as text records. `validate` is unfinished. `data/` includes the shared fixture and a quoted-name example. Reading the fixture is already tested.

## Five study sessions

1. Run the preview and inspect all eight raw records. Explain why amount_cents starts as text.
2. Complete W4.1 validation: trim ID/name, require both, parse cents, reject negatives.
3. Complete W4.2: read from a file and write output/clean.csv plus output/rejects.csv.
4. Add tests for missing columns, empty input, malformed records, and quoted names.
5. Process incrementally, report counts, and compare with Python's csv module.

## Reading

Rust Book Chapter 12; [CSV tutorial](https://docs.rs/csv/latest/csv/tutorial/) and [Serde derive](https://serde.rs/derive.html). Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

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

**Done when:** Five accepted rows and three validation rejects; duplicates remain accepted this week. Both exercise tests pass, and output files contain the original rejected values and reasons.

**Hint:** Separate CSV syntax errors from valid CSV rows with bad field values. Use the csv crate for writing too.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
