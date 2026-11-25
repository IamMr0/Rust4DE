use clap::Parser;
use rust_de_week6::{Args, extract, run};
use std::process::ExitCode;

fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    if args.run {
        let stats = run(&args)?;
        eprintln!("{stats:?}");
    } else {
        let count = extract::preview_count(&args.input)?;
        eprintln!("Starter preview: {count} raw records; no validation or writes performed.");
        eprintln!(
            "Database: {} | Rejects: {}",
            args.db.display(),
            args.rejects.display()
        );
        eprintln!("Implement the exercises, then use --run to execute your pipeline.");
    }
    Ok(())
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
