use std::process::Command;

#[test]
fn help_describes_pipeline_options() {
    let output = Command::new(env!("CARGO_BIN_EXE_transaction_etl"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    for flag in [
        "--input",
        "--db",
        "--rejects",
        "--min-amount-cents",
        "--run",
    ] {
        assert!(help.contains(flag), "Missing option: {flag}");
    }
}

#[test]
fn missing_input_returns_failure() {
    let output = Command::new(env!("CARGO_BIN_EXE_transaction_etl"))
        .args(["--input", "data/this-file-does-not-exist.csv"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr).unwrap().contains("Error:"));
}
