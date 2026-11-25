# Performance experiment

Complete this report during Week 7. No measurements have been recorded yet.

## Environment

- CPU and memory:
- Rust version:
- Build mode: release
- Measurement scope: transformation only or complete CSV-to-SQLite job
- Fresh database for each complete-load measurement:

## Measurements

| Input rows | Implementation | Run 1 | Run 2 | Run 3 | Median | Memory observations |
| --- | --- | --- | --- | --- | --- | --- |
| 10000 | Sequential | | | | | |
| 10000 | Parallel experiment | | | | | |
| 100000 | Sequential | | | | | |
| 100000 | Parallel experiment | | | | | |

## Findings

- How did you check that outputs matched?
- Which operation took most of the time?
- Which allocations grew with row count or unique customers?
- Did the parallel experiment help? What evidence supports keeping or removing it?
