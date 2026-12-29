use std::process::Command;

fn headless() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mycelium-headless"))
}

#[test]
fn rejects_invalid_options() {
    for (args, message) in [
        (vec!["--unknown", "1"], "Unknown option"),
        (vec!["--ticks"], "Missing value"),
        (vec!["--ticks", "--seed", "1"], "Missing value"),
        (vec!["--population", "0"], "Population must be"),
        (vec!["--ticks", "1", "--ticks", "2"], "Duplicate option"),
    ] {
        let output = headless().args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
    }
}

#[test]
fn reports_a_real_simulation() {
    let output = headless()
        .args(["--seed", "42", "--population", "20", "--ticks", "2"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(report.contains("\"tick\": 2"));
    assert!(report.contains("\"conservation_errors\": [0, 0, 0, 0]"));
}
