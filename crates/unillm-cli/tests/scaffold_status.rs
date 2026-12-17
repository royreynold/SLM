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
