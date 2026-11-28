// @AC-042 — `tldr --version` prints the tool name, version, and client
// specification version, then exits 0 (BR-31: `tldr <version> (Client Specification <spec>)`,
// version `1.0.0`, specification `2.3`).

use assert_cmd::Command;

#[test]
fn test_ac_042__version_prints_name_version_and_spec_and_exits_zero() {
    let assert = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .arg("--version")
        .assert()
        .success()
        .code(0);

    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).to_string();
    assert!(
        stdout.contains("tldr 1.0.0 (Client Specification 2.3)"),
        "stdout was: {stdout:?}"
    );
}
