//! Desktop side of the ideation canvas (ADR-0032, proposed). The rules live
//! in `coresmart_core::ideation_canvas`; this module only adapts them for the
//! interface.

use std::path::{Path, PathBuf};

use coresmart_core::ideation_canvas::{self as core, CanvasError, CanvasState};
use serde::Serialize;
use ts_rs::TS;

/// The board as the interface sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct CanvasView {
    /// `no-folder`, `absent`, `ready`, `invalid` or `blocked`.
    pub state: String,
    /// The board's JSON Canvas text when it was read or written.
    pub text: Option<String>,
    /// Token a later save presents, so a board changed on disk is never
    /// overwritten.
    pub hash: Option<String>,
    /// The board's path relative to the project root.
    pub file: String,
}

fn state_code(state: CanvasState) -> &'static str {
    match state {
        CanvasState::NoFolder => "no-folder",
        CanvasState::Absent => "absent",
        CanvasState::Ready => "ready",
        CanvasState::Invalid => "invalid",
        CanvasState::Blocked => "blocked",
    }
}

fn root_dir(root: &Path) -> Result<PathBuf, CanvasError> {
    let canonical = root.canonicalize().map_err(|_| CanvasError::NotReady)?;
    if !canonical.is_dir() {
        return Err(CanvasError::NotReady);
    }
    Ok(canonical)
}

fn view(doc: core::CanvasDoc) -> CanvasView {
    CanvasView {
        state: state_code(doc.state).to_string(),
        text: doc.text,
        hash: doc.hash,
        file: core::relative_path(),
    }
}

/// Read the board; writes nothing.
pub fn load(root: &Path) -> Result<CanvasView, CanvasError> {
    Ok(view(core::load(&root_dir(root)?)?))
}

/// Save the board the user edited.
pub fn save(root: &Path, text: &str, expected: Option<&str>) -> Result<CanvasView, CanvasError> {
    let canvas = core::parse(text)?;
    Ok(view(core::save(&root_dir(root)?, &canvas, expected)?))
}

/// Copy an image the user chose into the ideation folder.
pub fn add_image(root: &Path, source: &Path) -> Result<String, CanvasError> {
    core::import_image(&root_dir(root)?, source)
}

/// An image on the board as a data URL the webview can show.
pub fn image(root: &Path, relative: &str) -> Result<String, CanvasError> {
    let (bytes, ext) = core::read_image(&root_dir(root)?, relative)?;
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => "image/png",
    };
    Ok(format!("data:{mime};base64,{}", base64(&bytes)))
}

/// Standard base64 with padding.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn load_then_save_round_trip_in_a_new_project() {
        let dir = tempfile::tempdir().unwrap();
        coresmart_core::ideation::ensure(dir.path()).unwrap();
        let first = load(dir.path()).unwrap();
        assert_eq!(first.state, "absent");
        assert_eq!(first.file, "ایده‌پردازی/بوم ایده‌ها.canvas");
        let text = r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":200,"height":100,"text":"زندگی در پیوند با طبیعت","coresmartRole":"main-idea"}],"edges":[]}"#;
        let saved = save(dir.path(), text, None).unwrap();
        assert_eq!(saved.state, "ready");
        let again = load(dir.path()).unwrap();
        assert_eq!(again.hash, saved.hash);
        assert!(again.text.unwrap().contains("coresmartRole"));
        assert_eq!(
            save(dir.path(), text, None).unwrap_err(),
            CanvasError::Conflict
        );
    }

    #[test]
    fn missing_folder_reads_as_no_folder_and_refuses_save() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(dir.path()).unwrap().state, "no-folder");
        assert_eq!(
            save(dir.path(), "{}", None).unwrap_err(),
            CanvasError::NotReady
        );
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
