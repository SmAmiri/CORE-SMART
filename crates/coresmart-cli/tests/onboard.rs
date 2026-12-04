use std::fs;
use std::path::{Path, PathBuf};

use coresmart_cli::onboard_report;

fn fixture() -> PathBuf {
    let root = tempfile::tempdir().expect("temp dir").keep();
    fs::write(
        root.join("notes.md"),
        "# Notes\n\n| Task | Status |\n| --- | --- |\n| Alpha | todo |\n",
    )
    .expect("table");
    root
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root).expect("read dir") {
        let path = entry.expect("entry").path();
        out.push((
            path.file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned(),
            fs::read(&path).expect("read file"),
        ));
    }
    out.sort_by(|left, right| left.0.cmp(&right.0));
    out
}

#[test]
fn onboard_report_lists_candidates_and_gaps_without_cell_content() {
    let root = fixture();
    let before = snapshot(&root);

    let report = onboard_report(&root).expect("report");

    assert!(report.contains("notes.md"));
    assert!(report.contains("candidates=1"));
    assert!(report.contains("missing-binding"));
    assert!(!report.contains("Alpha"));
    assert_eq!(snapshot(&root), before);
}
