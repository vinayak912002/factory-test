mod common;

use assert_cmd::Command;
use tempfile::TempDir;

use common::ansi::{is_unstyled, no_colour_overrides, sgr_before};
use common::{isolate, GIT_COMMIT_BODY};

/// @AC-023 — BR-20: the default coloured output of `tldr git commit` has a bold name, unstyled
/// description, green example lines, red command lines, and unstyled `{{parameter}}` text.
#[test]
fn test_ac_023__default_styling_per_element() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/git-commit.md")
        .with_status(200)
        .with_body(GIT_COMMIT_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    no_colour_overrides(&mut cmd);
    let output = cmd
        .args(["-c", "git", "commit"])
        .output()
        .expect("run tldr");
    assert!(
        output.status.success(),
        "tldr exited with {:?}",
        output.status
    );
    let out = String::from_utf8(output.stdout).expect("utf-8 output");

    assert!(
        sgr_before(&out, "git commit").contains(&1),
        "name is not bold: {out:?}"
    );
    assert!(
        is_unstyled(&sgr_before(&out, "Record changes to the repository.")),
        "description is styled: {out:?}"
    );
    assert!(
        sgr_before(&out, "Commit staged changes with a message:").contains(&32),
        "example line is not green: {out:?}"
    );
    assert!(
        sgr_before(&out, "git commit -m").contains(&31),
        "command line is not red: {out:?}"
    );
    assert!(
        is_unstyled(&sgr_before(&out, "{{message}}")),
        "parameter is styled: {out:?}"
    );

    page.assert();
}
