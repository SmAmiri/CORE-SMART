use std::fs;
use std::path::{Path, PathBuf};

use coresmart_cli::folder_board_report;

fn fixture() -> (PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("temp dir").keep();
    let packs = tempfile::tempdir().expect("pack dir").keep();
    let manifest = "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.tasks]\nkind = \"folder\"\npath = \"work\"\nglob = \"**/*.md\"\nview = \"test/board\"\n";
    fs::write(root.join("coresmart.toml"), manifest).expect("manifest");
    fs::create_dir_all(root.join("work/todo")).expect("folder");
    fs::write(root.join("work/todo/a.md"), "# A\n").expect("file");
    let pack = "schema = \"coresmart/pack@1\"\n\n[pack]\nid = \"test\"\nversion = \"0.1.0\"\n\n[[views]]\nid = \"board\"\nkind = \"board\"\n\n[[views.columns]]\nid = \"todo\"\nfolder = \"todo\"\nname_key = \"pack-col-todo\"\n";
    fs::write(packs.join("pack.toml"), pack).expect("pack");
    (root, packs)
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            let name = path
                .strip_prefix(base)
                .expect("relative")
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.push((name, fs::read(&path).expect("read file")));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort_by(|left, right| left.0.cmp(&right.0));
    out
}

#[test]
fn folder_board_report_uses_pack_columns_and_writes_nothing() {
    let (root, packs) = fixture();
    let before = snapshot(&root);

    let report = folder_board_report(&root, &packs).expect("report");

    assert!(report.contains("state=valid"));
    assert!(report.contains("column: todo cards=1"));
    assert!(!report.contains("# A"));
    assert_eq!(snapshot(&root), before);
}
