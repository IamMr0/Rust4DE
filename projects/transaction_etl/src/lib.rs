pub mod extract;
pub mod load;
pub mod model;
pub mod transform;

#[derive(Debug, clap::Parser)]
#[command(version, about = "Transaction pipeline learning starter")]
pub struct Args {
    #[arg(long, default_value = "data/transactions.csv")]
    pub input: std::path::PathBuf,
    #[arg(long, default_value = "output/transactions.db")]
    pub db: std::path::PathBuf,
    #[arg(long, default_value = "output/rejects.csv")]
    pub rejects: std::path::PathBuf,
    #[arg(long, default_value_t = 0)]
    pub min_amount_cents: i64,
    /// Execute the pipeline exercise instead of previewing configuration.
    #[arg(long)]
    pub run: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RunStats {
    pub read: usize,
    pub rejected: usize,
    pub duplicates: usize,
    pub inserted: usize,
}

// TODO: Wire extraction, validation, reject output, and transactional loading.
// Create output parents as needed. Fatal errors must not commit partial inserts.
// Print a sorted summary from the stored data, applying the threshold per row.
pub fn run(_args: &Args) -> Result<RunStats, Box<dyn std::error::Error>> {
    Err(std::io::Error::other("Pipeline exercise is not implemented; see README.md").into())
}
