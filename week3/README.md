# Week 3 Transformations and error handling

Write tested filters, grouping, and amount parsing. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week3
cargo run
```

`src/lib.rs` contains three exercise functions. Empty maps, zero totals, and the parsing error are explicit unfinished placeholders.

## Five study sessions

1. Build customer totals using HashMap and compare the logic with GROUP BY.
2. Complete inclusive filtering using iterators; compare iter with into_iter.
3. Parse i64 amounts using Result; reject negatives, invalid text, and overflow.
4. Run the exercise tests one at a time and explain each edge case.
5. Sort grouped output and add a blank-customer validation exercise of your own.

## Reading

Rust Book Chapters 8, 9, 11, and Chapter 13 on iterators. Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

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

**Done when:** Three exercise tests pass. You can explain Result, Option, and how ? propagates errors.

**Hint:** The HashMap entry API helps accumulate totals. Parse text first, then apply the nonnegative rule.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
