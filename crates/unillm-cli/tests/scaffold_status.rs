use std::process::Command;

#[test]
fn cli_reports_that_model_features_are_not_implemented() {
    let output = Command::new(env!("CARGO_BIN_EXE_unillm-cli"))
        .output()
        .expect("CLI binary should start");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("CLI output should be UTF-8");
    assert!(stdout.contains("model, training, and inference commands are not implemented"));
}

#[test]
fn hardware_command_reports_local_capabilities_and_profile() {
    let output = Command::new(env!("CARGO_BIN_EXE_unillm-cli"))
        .args(["hardware", "--profile", "mobile"])
        .output()
        .expect("CLI binary should start");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("CLI output should be UTF-8");
    assert!(stdout.contains("architecture="));
    assert!(stdout.contains("available_memory_bytes="));
    assert!(stdout.contains("profile=mobile"));
    assert!(stdout.contains("selected_backend=cpu"));
    assert!(stdout.contains("gpu_acceleration=unavailable"));
    assert!(stdout.contains("no network access"));
}

#[test]
fn hardware_command_rejects_unknown_profile() {
    let output = Command::new(env!("CARGO_BIN_EXE_unillm-cli"))
        .args(["hardware", "--profile", "cloud"])
        .output()
        .expect("CLI binary should start");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("CLI error should be UTF-8");
    assert!(stderr.contains("unknown execution profile"));
}
