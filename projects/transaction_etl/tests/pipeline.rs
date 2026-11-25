use std::sync::atomic::{AtomicUsize, Ordering};
use transaction_etl::{Args, RunStats, run};

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "transaction_etl-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "Complete the pipeline exercises before running this acceptance test"]
fn fixture_load_and_rerun_are_reconciled() {
    let scratch = Scratch::new();
    let args = Args {
        input: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/transactions.csv"),
        db: scratch.0.join("output/transactions.db"),
        rejects: scratch.0.join("output/rejects.csv"),
        min_amount_cents: 0,
        run: true,
    };
    assert_eq!(
        run(&args).unwrap(),
        RunStats {
            read: 8,
            rejected: 3,
            duplicates: 1,
            inserted: 4
        }
    );
    assert_eq!(
        run(&args).unwrap(),
        RunStats {
            read: 8,
            rejected: 3,
            duplicates: 5,
            inserted: 0
        }
    );
    let connection = rusqlite::Connection::open(&args.db).unwrap();
    let result: (i64, i64) = connection
        .query_row(
            "SELECT COUNT(*), SUM(amount_cents) FROM transactions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(result, (4, 27000));
    let mut rejects = csv::Reader::from_path(&args.rejects).unwrap();
    assert_eq!(
        rejects
            .records()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .len(),
        3
    );
}
