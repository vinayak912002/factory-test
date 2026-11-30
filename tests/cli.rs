use assert_cmd::Command;
use predicates::prelude::*;

// @AC-042 (BR-31): `tldr --version` prints `tldr <version> (Client Specification <spec>)`
// with version 1.0.0 and client specification 2.3, then exits 0.
#[test]
fn test_ac_042__version_prints_name_version_and_spec_then_exits_zero() {
    Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .arg("--version")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("tldr"))
        .stdout(predicate::str::contains("1.0.0"))
        .stdout(predicate::str::contains(
            "tldr 1.0.0 (Client Specification 2.3)",
        ));
}

// @AC-041 (BR-30): `tldr` with no arguments prints help to stderr and exits 1.
#[test]
fn test_ac_041__no_arguments_prints_help_to_stderr_and_exits_one() {
    Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::is_empty().not());
}

// @AC-043 (BR-14): `tldr --platform invalid_plat` is an argument parsing error and exits 2.
#[test]
fn test_ac_043__invalid_platform_flag_exits_two() {
    Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .args(["--platform", "invalid_plat"])
        .assert()
        .failure()
        .code(2);
}
