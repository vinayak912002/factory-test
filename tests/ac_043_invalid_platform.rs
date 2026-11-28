// @AC-043 — `tldr --platform invalid_plat` exits with status 2 (argument parsing error, BR-14).

use assert_cmd::Command;

#[test]
fn test_ac_043__invalid_platform_flag_exits_two() {
    Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .args(["--platform", "invalid_plat"])
        .assert()
        .failure()
        .code(2);
}
