// @AC-041 — `tldr` with no arguments prints help to stderr and exits 1 (BR-30).

use assert_cmd::Command;

#[test]
fn test_ac_041__no_arguments_prints_help_to_stderr_and_exits_one() {
    let assert = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .assert()
        .failure()
        .code(1);

    let output = assert.get_output();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !stderr.trim().is_empty(),
        "stderr was empty; help is expected on stderr"
    );
    assert!(
        output.stdout.is_empty(),
        "stdout should be empty, help goes to stderr: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
}
