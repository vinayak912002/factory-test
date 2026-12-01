#![allow(non_snake_case)]

use std::io::{Cursor, Write};

use tldr::fetch::extract_bundle;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn bundle(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in entries {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .expect("start zip entry");
        writer.write_all(body.as_bytes()).expect("write zip entry");
    }
    writer.finish().expect("finish zip").into_inner()
}

// @AC-054:unit (BR-35): an entry whose path is absolute, contains `..`, or contains `\` is not
// extracted; the bundle's other pages are still returned.
#[test]
fn test_ac_054__unit__unsafe_entries_are_skipped_and_safe_pages_kept() {
    let zip_bytes = bundle(&[
        ("linux/ls.md", "# ls\n\n> Safe.\n"),
        ("/linux/absolute.md", "# absolute\n"),
        ("linux/../../dotdot.md", "# dotdot\n"),
        ("..\\linux/backslash.md", "# backslash\n"),
        ("common/tar.md", "# tar\n\n> Also safe.\n"),
    ]);

    let mut pages = extract_bundle(&zip_bytes).expect("bundle with unsafe entries still extracts");
    pages.sort();

    let expected = vec![
        (
            "common".to_string(),
            "tar".to_string(),
            b"# tar\n\n> Also safe.\n".to_vec(),
        ),
        (
            "linux".to_string(),
            "ls".to_string(),
            b"# ls\n\n> Safe.\n".to_vec(),
        ),
    ];
    assert_eq!(
        pages, expected,
        "BR-35: only the safe entries are extracted, and the other pages are kept"
    );
}
