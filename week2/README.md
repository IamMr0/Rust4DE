# Week 2 Ownership and typed records

Read the same records more than once through borrowed references. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week2
cargo run
```

`src/lib.rs` provides the record model and sample data. Complete `total_for_customer` and `find_transaction`. The zero and None return values are placeholders, not solutions.

## Five study sessions

1. Move a String in a small scratch example, read the error, then fix it with a borrow.
2. Compare String with &str and Vec<Transaction> with &[Transaction].
3. Explain each struct field and convert the Week 1 amounts to integer cents.
4. Complete W2.1: borrowed customer totals without cloning the vector.
5. Complete W2.2: lookup that returns a reference. Explain the supplied lifetime annotation.

## Reading

Rust Book Chapters 4 and 5, then Chapter 6 on Option and match. Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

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

**Done when:** Both exercise tests pass, and the caller can still read the original vector after both summaries.

**Hint:** Iterate over the borrowed slice. The lifetime on the lookup ties its result to records, not to the search ID.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
