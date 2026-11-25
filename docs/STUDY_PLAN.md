# Rust Study Plan for Data Engineering

You already know Python and SQL, so use familiar data tasks to learn Rust: filtering records, grouping values, validating input, and loading tables. By the end, aim to build and explain a small, tested batch pipeline that reads CSV, rejects invalid records, loads SQLite, and produces a customer summary.

Plan for **6–8 hours per week**, or **48–64 hours for the eight-week foundation**. Weeks 9–11 extend your finished capstone with memory measurements, daily Parquet files, and restartable loads. Allow another 18–24 study hours, plus machine time for larger runs. Treat each week as five sessions and stretch a study week across two calendar weeks if needed.

## How to study

Spend roughly 25% of your time reading and 75% coding, debugging, and explaining your work. For each session, read one small section, write code yourself, then explain one decision in your own words. When asking for help, ask for a hint or an explanation of a compiler message before asking for a complete solution.

Keep short notes in `docs/learning-log.md`: what you built, one error you resolved, and one question to revisit. At the end of each week, demonstrate the checkpoint before moving on. Allow extra time for ownership in Week 2; understanding moves and borrows makes the later projects easier.

Use [The Rust Programming Language](https://doc.rust-lang.org/book/) as the main reference. [Rustlings](https://rustlings.rust-lang.org/) provides small exercises to use alongside it. Both are free; completing every Rustlings exercise is optional.

## Weekly roadmap

| Week | Main skill | Data engineering practice | Deliverable |
| --- | --- | --- | --- |
| 1 | Syntax, types, functions, Cargo | Filter and sum transactions | Transaction summarizer |
| 2 | Ownership, borrowing, structs | Reuse records without consuming them | Typed transaction model |
| 3 | Collections, iterators, errors, tests | Group records and reject invalid values | Tested transformation functions |
| 4 | Files, CSV, Serde | Read, validate, and write records | CSV cleaning pipeline |
| 5 | Database access and transactions | Load SQLite and reconcile with SQL | Repeatable database loader |
| 6 | Modules and command line interfaces | Configure and operate a batch job | Pipeline CLI with useful errors |
| 7 | Performance and memory | Measure streaming and parallel transforms | Performance report |
| 8 | Integration and documentation | Deliver a complete local ETL job | Portfolio capstone |
| 9 | Bounded-memory processing | Measure a load larger than its memory budget | Benchmark and 1 TB runtime estimate |
| 10 | Partitioned Parquet | Process and query a single day | Daily files and a verified SQL query plan |
| 11 | Checkpoints and recovery | Resume a multi-file load after a failure | Recovery test reconciled against a clean run |

## Use your existing repository

All eight weekly folders are initialized as independent Cargo packages using Rust edition 2024. `week1/` keeps the original package name `rust_de_basics`. Each week has a README with five sessions and starter code; Week 8 also uses the prepared `projects/transaction_etl` package. Rust and Cargo are installed. Shared build output lives in the root `target/` folder through `.cargo/config.toml`.

Run Week 1 from the `Rust4DE` root:

```powershell
cargo run --manifest-path .\week1\Cargo.toml
```

When you reach Week 2, open its prepared package from the repo root:

```powershell
cd .\week2
cargo run
```

Open the matching folder for each later week. Bring forward your completed logic where a starter asks for it, and write down what you changed. Dependency declarations and fixtures are already provided. Keep each package's `Cargo.lock` in Git for reproducible application dependencies.

Exercise tests are marked `#[ignore]` so each starter builds before you solve it. Run `cargo test -- --ignored` inside the active package to try them; failures are expected until the corresponding exercise is complete. Remove the ignore marker from each completed test. Passing starter checks alone does not mean a study week is complete.

Inside the active weekly package, use:

```powershell
cargo check
cargo run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo check` checks compilation without producing the final executable. `cargo fmt` without `--check` formats your code. Start adding meaningful tests in Week 3. If formatting or Clippy is unavailable, install those components with `rustup component add rustfmt clippy`.

## Week 1 Rust basics through transactions

**Goal:** Understand and change the program already in `week1/src/main.rs`.

**Read:** Rust Book Chapters 1 and 3; skim Chapter 2 for a worked example. Practice Rustlings variables, functions, primitive types, and control flow.

1. Run the existing example. Explain `fn main`, `let`, `mut`, `vec!`, tuple destructuring, and `println!`. Predict the output before each run.
2. Change the threshold from `100.0` to `80.0`, then to `200.0`. Check the inclusive boundary and the case where no rows qualify.
3. Add records for another customer. Compute qualifying row count, total, and average. Decide what to print when the count is zero.
4. Extract a function that decides whether an amount meets the threshold. Add explicit parameter and return types. Compare the function with a Python equivalent.
5. Rebuild the filter-and-sum logic from a blank file, then compare the output with Python or a SQL query over the same records. Write a short explanation of your implementation.

**Checkpoint:** The original data yields `120.00` at threshold `100.0`, `200.00` at `80.0`, and `0.00` at `200.0`. An empty result does not divide by zero. You can explain why updating the total requires `mut`.

## Week 2 Ownership and typed records

**Goal:** Understand when Rust moves a value and when a function borrows it.

**Read:** Rust Book Chapters 4 and 5, plus Chapter 6 sections on `Option` and `match`. Practice Rustlings move semantics and structs.

1. Open the prepared `week2` package. Deliberately move a `String` in a scratch example, try to use it again, and read the compiler message. Fix the example with a borrow.
2. Compare `String` with `&str`, and `Vec<T>` with `&[T]`. Experiment with one mutable reference and with shared references. Record what the compiler accepts and why.
3. Replace transaction tuples with a `Transaction` struct containing an ID, customer name, and amount. Use owned `String` values for stored names and borrowed references when reading them.
4. Store amounts as integer cents using `i64`: `120.00` becomes `12000`. Write `total_for_customer(records: &[Transaction], customer: &str) -> i64` and call it twice on the same records.
5. Add a method to the struct and a lookup returning `Option<&Transaction>`. Handle both a found and missing ID with `match` or `if let`.

**Checkpoint:** Two summaries can read the same vector without moving it. You can explain a move, a shared borrow, a mutable borrow, and the reason for any `.clone()` you use. You can distinguish `None` from an actual zero amount.

## Week 3 Transformations and error handling

**Goal:** Write transformation functions that handle bad data predictably.

**Read:** Rust Book Chapters 8 and 9, Chapter 11 on tests, and Chapter 13 on closures and iterators. Practice the corresponding Rustlings topics. Read only the sections needed for these exercises.

1. Use `HashMap<String, i64>` to calculate totals per customer, equivalent to SQL `GROUP BY`. Sort the results by customer name for stable output.
2. Rewrite one loop using `.iter()`, `.filter()`, `.map()`, and `.sum()`. Compare `.iter()` with `.into_iter()` and explain which consumes the collection.
3. Parse an amount from text into `Result<i64, _>`. Learn `?`, then return a descriptive error for a blank customer or a negative amount. Avoid `unwrap()` for external input.
4. Add unit tests for the exact threshold, an empty input, repeated customers, invalid numbers, and negative amounts. Keep business logic separate from printing.
5. Combine parsing, validation, and grouping. Decide which errors reject one record and which errors fail the whole job. Compare the result with Python on a small hand-checked input.

**Checkpoint:** `cargo test` passes. Invalid input produces an error value rather than a panic. You can explain how `Option<T>` differs from `Result<T, E>`.

## Week 4 CSV input and output

**Goal:** Process real files and make rejected records visible.

**Read:** Rust Book Chapter 12 sections on file reading and error handling, the [CSV tutorial](https://docs.rs/csv/latest/csv/tutorial/), and [Serde derive](https://serde.rs/derive.html). The CSV tutorial covers reading, writing, validation, and Serde integration.

The `week4` manifest already includes the dependencies below. These are the commands you would use when starting a new package yourself; you do not need to rerun them:

```powershell
cargo add csv
cargo add serde --features derive
```

1. Inspect the supplied `data/transactions.csv` and run the starter preview. Read its header and records with the `csv` crate, which handles quoted fields; avoid parsing CSV with `split(',')`.
2. Deserialize into a raw record struct with text fields, then validate into your typed `Transaction`. This lets you attach the original values and a reason to invalid records.
3. Write valid records to `clean.csv` and invalid records to `rejects.csv`. Include the input record number and reason in the reject output. Treat an invalid header or unreadable file as a job failure.
4. Add tests for a quoted customer name containing a comma, a blank customer, a bad amount, an empty file, and a missing required column. Define how structurally malformed CSV should fail.
5. Process records one at a time and print counts for rows read, accepted, and rejected. Compare cleaned output with a Python `csv` implementation. Deduplication comes in Week 5.

**Checkpoint:** The fixture produces five accepted rows and three rejected rows before deduplication. File failures give useful messages. Reading and writing do not require collecting all raw records into one vector.

## Week 5 SQLite loading and SQL reconciliation

**Goal:** Load data safely and make rerunning a batch predictable.

**Read:** The [rusqlite documentation](https://docs.rs/rusqlite/latest/rusqlite/), focusing on connections, prepared statements, query results, and transactions.

The `week5` manifest already includes rusqlite with its bundled feature. For reference, the setup command for a new package is:

```powershell
cargo add rusqlite --features bundled
```

The `bundled` feature builds SQLite with the crate. Its native compilation needs a working C/C++ build toolchain on Windows; if compilation fails there, resolve the build-tools error before continuing.

1. Create a SQLite database with `transactions(transaction_id TEXT PRIMARY KEY, customer TEXT NOT NULL, amount_cents INTEGER NOT NULL)`. Add appropriate nonblank and nonnegative checks.
2. Insert validated records with parameterized SQL and a prepared statement. Use `ON CONFLICT(transaction_id) DO NOTHING` for the exercise's first-write-wins duplicate policy.
3. Load a small batch in a transaction. On a database failure, roll back the batch and return a failure. For this exercise, one transaction covers the entire input file.
4. Query totals by customer in SQL and compare them with the Rust aggregation. Track newly inserted rows separately from IDs already present.
5. Run the fixture twice against the same database. Add a test that forces a database error partway through a load and confirms the transaction leaves no partial inserts.

**Checkpoint:** A fresh database contains four unique transactions totaling `27000` cents. Rerunning leaves four rows and the same total. SQL and Rust return identical customer totals. You can explain why a transaction and a primary key matter to a batch job.

## Week 6 A usable pipeline command

**Goal:** Turn the loader into a command you could run from a scheduler.

**Read:** Rust Book Chapter 7 on packages and modules; revisit Chapter 12 for application structure. Use the [clap documentation](https://docs.rs/clap/latest/clap/) for argument parsing.

The `week6` manifest already includes clap and the earlier pipeline dependencies. For reference, the command to add clap to a new package is:

```powershell
cargo add clap --features derive
```

1. Split code into `model`, `extract`, `transform`, and `load` modules. Keep reusable functions in `src/lib.rs` and argument handling in `src/main.rs`.
2. Add `--input`, `--db`, `--rejects`, and `--min-amount-cents` options, with generated `--help`. Define the threshold as a filter on the summary, applied after validation and loading.
3. Send diagnostics and run counts to stderr; send only the customer summary to stdout. Return a nonzero process exit status for file, schema, or database failures.
4. Add an integration test using temporary input and an isolated test database. Check exit status, row counts, totals, and the reject file. Exercise a missing input file too.
5. Write a short runbook: example invocation, expected outputs, duplicate policy, what a failed run means, and how to rerun it. Compare the CLI with Python's `argparse`.

**Checkpoint:** Another person can run your command using `--help` and the runbook. A bad path fails clearly. A successful run reports validation rejects and duplicates separately.

## Week 7 Measure performance and memory

**Goal:** Measure a bottleneck and evaluate one improvement without changing results.

**Read:** Rust Book Chapter 16 for concurrency concepts, then the [Rayon documentation](https://docs.rs/rayon/latest/rayon/) on parallel iterators. Rayon supports parallel transformations; use it for an experiment on independent CPU work.

1. Generate reproducible input files with 10,000 and 100,000 rows using `week7/scripts/generate-data.ps1`. Read the generator, then optionally rewrite it in Python. It uses fixed values and unique transaction IDs.
2. Build with `cargo build --release`. Measure end-to-end time with `std::time::Instant`; run the already-built executable three times per input and record the median. Use a fresh database for each full-load measurement.
3. Compare collecting records in a `Vec` with processing records incrementally. Record which structures grow with row count or unique customer count. Observe memory if your tools allow; otherwise document the allocation model.
4. In a separate transformation experiment, try Rayon on a fixed-size batch using `par_iter()`. Keep SQLite writes on one thread. Compare sequential and parallel outputs before comparing times.
5. Write `week7/performance.md` with input size, build mode, machine details, timings, and the result. Keep a simple sequential implementation if parallel overhead outweighs the benefit.

**Checkpoint:** You can explain the measured result, including a result with no speedup. The optimized version produces the same records and totals. You understand that streaming raw input does not bound a `HashMap` that stores every unique customer.

**Time limit:** Spend at most two hours on the Rayon experiment. A correct streaming pipeline and a reproducible baseline are the required outcome; parallel speedup is optional.

## Week 8 Deliver the capstone

**Goal:** Assemble and explain a local transaction ETL pipeline using the code you have already built.

1. Open the prepared `projects/transaction_etl` package. Reuse and tidy your completed weekly modules rather than rebuilding every feature from scratch. Its README describes the unfinished pipeline functions and acceptance test.
2. Integrate extraction, validation, duplicate handling, transactional SQLite loading, and a customer summary. Include the fixture, its expected results, and a small SQL reconciliation query.
3. Add end-to-end tests for a fresh load, a repeated load, invalid records, and a fatal failure. Confirm fatal load errors roll back database changes. Document that reject files are diagnostic artifacts and are not rolled back with the database.
4. Write a README with setup, exact run commands, data rules, sample output, tests, and the measured performance result. Run formatting, Clippy, and tests inside the capstone package.
5. Give a five-minute demo: process the fixture, inspect rejects, query SQLite, rerun the job, then explain an ownership decision and an error path. Write down the next skill your job needs.

**Checkpoint:** You can run and explain the pipeline without following a tutorial line by line. Someone else can reproduce its results from the README. This is a foundation for small Rust data tools; deepen it with tasks from your actual job.

## Week 9 Process more data than your memory budget

Continue in `projects/transaction_etl` for Weeks 9–11. Use your completed capstone as the correctness reference. Keep measurements in your [learning log](learning-log.md) so you can compare runs on the same machine.

1. Pick a peak process memory budget you can test locally, such as 128 MiB. Adapt the [Week 7 generator](../week7/scripts/generate-data.ps1) to write numbered CSV files with one continuous sequence of transaction IDs. Starting IDs at 1 in every file would turn most of the benchmark into duplicate lookups.
2. Generate three increasing input sizes, for example 32, 128, and 512 MiB. Record actual file bytes, expected row count, and expected total cents as you generate them. Generate the inputs before timing the loader.
3. Run your release executable on each input set using a fresh SQLite database. Stream rows in fixed-size batches and reuse the on-disk primary key for deduplication. Record elapsed seconds, input MiB/s, peak process memory, and database size. On Windows, Task Manager’s Details tab can show **Peak working set (memory)** for a running process.
4. Repeat the largest run with one customer per transaction. Check whether keeping a Rust map of all customer totals breaks your memory budget. Try an indexed SQL aggregation or write intermediate results to disk. Reconcile both row count and total cents against the generator after each run.
5. Estimate a full historical load using `1,000,000,000,000 / measured input bytes per second`. A one-hour window for 1 TB requires about 278 MB/s end to end. Record your estimate, the storage needed for input, database, and temporary files, and one reason throughput might change as the index grows.

**Checkpoint.** Demonstrate a correct load whose input exceeds your chosen budget while measured peak process memory stays within it. Include the batch size, input bytes, peak memory, elapsed time, and SQL totals so another person can repeat the measurement.

## Week 10 Write daily Parquet and verify which files SQL reads

1. Make a dated copy of the eight-row capstone fixture. Put its first three data records in a file for January 1 and the remaining five in a file for January 2. Add a `transaction_date` column to both files. Load in filename order and keep the first valid row for each ID across both dates.
2. Store the date with each accepted transaction. Write a Rust export that reads one date from SQLite in batches and writes a file such as `output/daily/transaction_date=2026-01-01/part-000.parquet`. Carry integer cents through the export. The Rust writer buffers a row group, so include it in your memory measurements. [Rust Parquet writer](https://docs.rs/parquet/latest/parquet/arrow/arrow_writer/struct.ArrowWriter.html)
3. Load and export January 1, then process January 2. Check that the January 1 file stays the same. The repeated `t1` belongs to January 1, even though its duplicate arrived in the second file.
4. From the capstone directory, run the query below in DuckDB, either through Python or its CLI. Run it again with `EXPLAIN ANALYZE` before `SELECT`. Locate the file filter or count of files read, then remove the date predicate and compare the scans. [DuckDB partition filtering](https://duckdb.org/docs/stable/data/partitioning/hive_partitioning)
5. Repeat with at least seven dates from your generator. Record files scanned and elapsed time for one day and for the whole history. Use SQLite to verify both results.

```sql
SELECT COUNT(*) AS rows_loaded, SUM(amount_cents) AS total_cents
FROM read_parquet('output/daily/transaction_date=*/*.parquet', hive_partitioning = true)
WHERE transaction_date = DATE '2026-01-02';
```

**Checkpoint.** January 2 returns one row totaling 2,500 cents. Both dates together return four rows totaling 27,000 cents. Show from the query plan how DuckDB skipped the January 1 file.

## Week 11 Resume a failed load across files

1. Use the two dated input files from Week 10 in stable filename and row order. Give the second occurrence of `t1` a different valid amount, such as 999 cents. This makes it possible to prove which occurrence won. Save the rows, rejects, and daily totals from an uninterrupted run as your reference.
2. Add a SQLite table of completed inputs keyed by filename for this exercise’s immutable input files. Process one file per transaction. Save its accepted rows, reject records with source filename and record number, and completion marker in the same commit. A restart can then skip a completed file and retry an interrupted one.
3. Make daily exports reproducible from committed data. Write a complete day to a temporary file outside the query path, close it, then replace the day’s output. On restart, regenerate any pending export even when its input was already committed. Use the same approach to reproduce the reject report from saved rejects.
4. Test two interruptions. First, stop after processing some records in the second file but before its commit. Next, in a separate fresh run, stop after committing the second file but before publishing its Parquet output. Restart each run, then rerun once more and log which inputs were skipped or retried.
5. Compare the recovered outputs with the reference. Use SQL differences in both directions on transaction IDs, dates, customers, and cents. Also compare rejects by source file and record number, query the published Parquet files, and check that exactly two inputs are marked complete.

**Checkpoint.** Both recovered runs and the extra rerun produce four distinct transactions totaling 27,000 cents, three rejects, and the original 12,000-cent value for `t1`. A reader querying the daily files sees the same rows as in the uninterrupted run.

### Optional full-terabyte benchmark

Once the local checkpoints pass, use the same generator and pipeline on progressively larger sets, for example 10 GB, 100 GB, then 1 TB of distinct input files. Before each increase, use the prior run’s disk use and elapsed time to choose a size that fits your machine or work environment. Time a fresh historical load separately from adding one new day. For each run record actual input bytes, wall time, peak memory, disk use, and reconciled counts and totals. Label the Week 9 projection as an estimate and report a measured 1 TB result only after processing at least 10¹² input bytes in a full load.

## Shared practice data and rules

Starting in Week 4, this fixture is supplied as `data/transactions.csv` inside the relevant weekly packages and the capstone. Run commands from the active package so relative paths are consistent.

```csv
transaction_id,customer,amount_cents
t1,Alice,12000
t2,Bob,4500
t3,Alice,8000
t1,Alice,12000
t4,,500
t5,Bob,-100
t6,Alice,oops
t7,Bob,2500
```

Use these rules consistently:

- Trim IDs and customer names; reject blanks. Parse amounts as `i64` cents; reject negative or nonnumeric values. Zero is valid.
- Validate before duplicate handling. From Week 5, keep the first valid record for an ID; later records with the same ID count as duplicates, including on reruns. For this exercise, later corrected records do not replace existing values.
- Reject individual records for validation errors. Fail the job for unreadable input, invalid headers, structurally malformed CSV, failed output writes, or database errors.
- Report logical data records read, excluding the header. A quoted field may span physical lines, so distinguish a record number from a line number.

Expected results on an empty database after deduplication:

| Measure | Expected result |
| --- | --- |
| Input records | 8 |
| Validation rejects | 3 |
| Duplicate records | 1 |
| Newly inserted records | 4 |
| Alice total | 20000 cents |
| Bob total | 7000 cents |
| Overall total | 27000 cents |

On the second load into that database, expect three validation rejects, five duplicates, and zero inserts. With a summary threshold of `8000` cents, only Alice's two qualifying transactions contribute, totaling `20000` cents. The threshold does not remove stored records.

## Translate what you already know

| Familiar concept | Rust concept to practice |
| --- | --- |
| Python list and dictionary | `Vec<T>` and `HashMap<K, V>` |
| Python dataclass or a typed row | `struct` |
| Python `None` or SQL `NULL` | `Option<T>`; use explicit handling |
| Python exceptions | `Result<T, E>`, `match`, and `?` |
| Python generators and comprehensions | Iterators and closures |
| SQL `WHERE`, projection, and aggregates | `.filter()`, `.map()`, and reductions |
| SQL `GROUP BY` | Aggregation into a `HashMap`, or a database query |
| Python shared object references | Learn Rust moves and borrows explicitly; the models differ |
| Python environments and packages | Cargo manages Rust builds and dependencies; it is not a virtual environment |

After Week 11, choose a further extension that matches your role, such as a Rust DataFrame library, PostgreSQL loading, or asynchronous API ingestion.

## Completion tracker

- [ ] Week 1: Explain and change the transaction example.
- [ ] Week 2: Reuse typed records through borrowing.
- [ ] Week 3: Test transformations and handle invalid values.
- [ ] Week 4: Read and write CSV with visible rejects.
- [ ] Week 5: Load SQLite safely and verify reruns with SQL.
- [ ] Week 6: Operate the pipeline through a documented CLI.
- [ ] Week 7: Measure performance and explain memory growth.
- [ ] Week 8: Deliver and demonstrate the capstone.
- [ ] Week 9: Reconcile an input larger than the measured memory budget and estimate 1 TB runtime.
- [ ] Week 10: Verify daily Parquet totals and show which files a date filter skips.
- [ ] Week 11: Recover from both interruptions and match an uninterrupted run.
