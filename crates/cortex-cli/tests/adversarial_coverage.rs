use std::process::Command;

fn get_cli_bin() -> Option<std::path::PathBuf> {
    if let Some(bin) = std::env::var_os("CARGO_BIN_EXE_cortex-cli") {
        return Some(std::path::PathBuf::from(bin));
    }
    let target_debug =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/cortex-cli");
    if target_debug.exists() {
        Some(target_debug)
    } else {
        None
    }
}

#[test]
fn test_cli_help_and_version_flags() {
    let Some(bin) = get_cli_bin() else {
        eprintln!("cortex-cli binary not built yet, skipping CLI invocation test");
        return;
    };

    let output = Command::new(&bin)
        .arg("--help")
        .output()
        .expect("failed to execute CLI --help");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("cortex-cli") || stdout.contains("Usage") || stdout.contains("cortex"));
}

#[test]
fn test_cli_invalid_subcommand_graceful_exit() {
    let Some(bin) = get_cli_bin() else {
        return;
    };

    let output = Command::new(&bin)
        .arg("non_existent_subcommand_12345")
        .output()
        .expect("failed to execute invalid subcommand");

    // Invalid subcommand should fail with non-zero status, without crashing/segfaulting
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unrecognized")
            || stderr.contains("error")
            || stderr.contains("subcommand")
    );
}

#[test]
fn test_cli_doctor_output() {
    let Some(bin) = get_cli_bin() else {
        return;
    };

    let output = Command::new(&bin)
        .arg("doctor")
        .output()
        .expect("failed to execute doctor");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{stdout}\n{stderr}");
    assert!(
        combined.contains("Health")
            || combined.contains("CodeCortex")
            || combined.contains("System"),
        "Doctor command should produce health diagnostic output"
    );
}
