# Week 7 Measure performance and memory

Measure a correct baseline before trying parallel work. Budget 6–8 hours across five sessions.

## Start here

From the repository root:

```powershell
cd .\week7
cargo run
```

A sequential transformation is provided. Complete `parallel_total` if time permits. The data generator and `performance.md` are ready for your measurements.

## Five study sessions

1. Generate 10000 and 100000 deterministic records using the supplied PowerShell script.
2. Build in release mode; time the built binary three times and record the median.
3. Bring forward the CSV pipeline and compare collecting all records with processing incrementally.
4. Complete the optional W7.1 parallel transform within a fixed-size batch; verify equal results.
5. Fill in performance.md with timings, memory growth, and a decision on whether parallelism helps.

## Reading

Rust Book Chapter 16 and [Rayon documentation](https://docs.rs/rayon/latest/rayon/). Use [the Rust Book](https://doc.rust-lang.org/book/) and the [full study plan](../docs/STUDY_PLAN.md) for context.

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

**Done when:** The baseline test passes, measurements are reproducible, and the report distinguishes transformation timing from end-to-end CSV/database timing.

**Hint:** Use rayon::prelude::* and a parallel iterator. Do not parallelize SQLite writes. A speedup is not required; correct measurements are.

## Generate benchmark input

From `week7/`:

```powershell
.\scripts\generate-data.ps1 -Rows 10000
.\scripts\generate-data.ps1 -Rows 100000
cargo build --release
# Shared build output is at the repository root:
..\target\release\rust_de_week7.exe
```

The default binary benchmarks an in-memory transform. Adapting it to benchmark the generated CSV files and the complete loader is your exercise. Use fresh databases for full-load measurements.

## Reflection

Record one thing you learned, one compiler error you resolved, and one remaining question in [the learning log](../docs/learning-log.md).
