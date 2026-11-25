# Week 8 Deliver the capstone

Integrate your completed weekly work into a project someone else can run. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week8
cargo run
```

This week's launcher points to the prepared package at `../projects/transaction_etl`. That package has module scaffolding, CLI, fixtures, SQL, and acceptance tests; its pipeline logic is still your work.

## Five study sessions

1. Open the capstone and bring forward completed modules from Weeks 4–6.
2. Complete the pipeline and verify both first load and rerun against the fixture.
3. Add tests for rollback, malformed headers, output failures, and summary thresholds.
4. Complete the capstone README and run formatting, Clippy, and all completed tests.
5. Give a five-minute demo and explain one ownership choice, one error path, and your performance result.

## Reading

Revisit the Book sections needed by your code and your notes from Weeks 2–7. Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

## Check your work

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

**Done when:** The capstone acceptance test passes; a fresh load and rerun preserve 4 rows totaling 27000 cents. Another person can reproduce the demo.

**Hint:** Reuse your own completed code. Reject files are diagnostics and do not roll back with SQLite.

## Open the prepared capstone

From `week8/`:

```powershell
cd ..\projects\transaction_etl
cargo run -- --help
cargo run
cargo test
# After implementing your pipeline:
cargo test -- --ignored
cargo run -- --run --min-amount-cents 8000
```

Complete the README in the capstone package with your actual implementation details and measured results.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
