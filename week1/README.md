# Week 1 Rust basics through transactions

Understand and modify the existing program. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week1
cargo run
```

`src/main.rs` is your starting example. Its current behavior is complete; the extensions below are your exercises.

## Five study sessions

1. Run the example and explain each line. Predict the result before changing it.
2. Try thresholds 80 and 200. Explain why the boundary uses >=.
3. Add qualifying count and average; handle the case with no qualifying rows.
4. Extract a typed function that checks the threshold.
5. Rebuild the calculation yourself and compare with Python or SQL.

## Reading

Rust Book Chapters 1 and 3; skim Chapter 2. Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

## Check your work

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

**Done when:** Original records total 120.00 at threshold 100, 200.00 at 80, and 0.00 at 200. An empty selection never divides by zero.

**Hint:** Rust bindings are immutable by default. Change only the bindings that must be updated.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
