# Week 5 SQLite loading and transactions

Load parameterized records atomically and handle repeat runs. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week5
cargo run
```

`sql/schema.sql` supplies constraints. `src/lib.rs` initializes SQLite; `load_batch` is unfinished. `sql/reconcile.sql` supplies reconciliation queries. The demo uses an in-memory database.

## Five study sessions

1. Run the schema example. Explain the primary key and nonnegative amount constraint.
2. Complete W5.1 using a transaction and parameterized inserts.
3. Ignore conflicts only on transaction_id; count only newly inserted records.
4. Run the rerun and rollback tests. Explain what happens when an insert fails.
5. Connect your Week 4 cleaner to the loader and verify the shared fixture with SQL.

## Reading

[rusqlite documentation](https://docs.rs/rusqlite/latest/rusqlite/), especially Connection, Transaction, and prepared statements. Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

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

**Done when:** The small three-record test inserts 3 then 0, totaling 24500. The full CSV fixture inserts 4 unique records totaling 27000. A failed batch inserts none.

**Hint:** Keep the prepared statement within a scope that ends before commit. ON CONFLICT(transaction_id) DO NOTHING preserves other constraint errors.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
