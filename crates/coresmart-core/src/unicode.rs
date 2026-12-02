//! Unicode normalisation for binding paths.
//!
//! A project's own file names may be in any script (e.g. an RTL/Persian
//! project). The same visible name can be stored on disk in different Unicode
//! normalisation forms (NFC vs NFD), so a manifest that declares a path in one
//! form must still resolve a file stored in the other. The workspace spec
//! (`docs/WORKSPACE-SPEC.md`) requires paths to be compared after **NFC**
//! normalisation.
//!
//! [`find_path`] resolves a declared relative path against the workspace root
//! under NFC equivalence and returns the *actual* on-disk path (which may differ
//! from the declared form). It only reads the file system (ADR-0006).

use std::fs;
use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

/// Return `s` in Unicode NFC (canonical composition) form.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// Resolve `relative` (a `/`-separated path) against `root`, matching each
/// segment after NFC normalisation.
///
/// Returns the actual on-disk path when every segment resolves, or `None` when
/// any segment is missing. When a segment's declared form does not exist
/// verbatim, the containing directory is scanned for an entry whose file name
/// is NFC-equal to the declared segment. Nothing is written.
pub fn find_path(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut current = root.to_path_buf();
    for segment in relative.split('/') {
        let direct = current.join(segment);
        if direct.exists() {
            current = direct;
            continue;
        }
        // Fallback: match a sibling entry by NFC-normalised name.
        let wanted = nfc(segment);
        let mut found = None;
        if let Ok(entries) = fs::read_dir(&current) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if nfc(&name.to_string_lossy()) == wanted {
                    found = Some(entry.path());
                    break;
                }
            }
        }
        current = found?;
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn nfc_composes_decomposed_sequences() {
        // "é" as e + combining acute (NFD) must compose to the single NFC code
        // point.
        assert_eq!(nfc("e\u{301}"), "\u{e9}");
        assert_eq!(nfc("\u{e9}"), "\u{e9}");
    }

    #[test]
    fn find_path_matches_across_normalisation_forms() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        // On disk: a decomposed (NFD) name — "cafe" + combining acute.
        let on_disk = "cafe\u{301}.md";
        fs::write(root.join(on_disk), "x").unwrap();

        // Declared in composed (NFC) form.
        let declared = nfc(on_disk);
        assert_ne!(declared, on_disk, "fixture must differ in form");
        let found = find_path(root, &declared).expect("NFC match should resolve");
        assert!(found.is_file());
    }
}
