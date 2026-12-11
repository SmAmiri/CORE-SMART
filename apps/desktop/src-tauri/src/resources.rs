//! Desktop side of the ideation resources (ADR-0033, proposed). The rules
//! live in `coresmart_core::ideation_resources`; this module adapts them for
//! the interface and hands files to the system's own applications.

use std::path::{Path, PathBuf};
use std::process::Command;

use coresmart_core::ideation_resources::{self as core, Resource, ResourceError};
use serde::Serialize;
use ts_rs::TS;

/// One resource file as the interface sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ResourceView {
    /// Path relative to the project root, with `/` separators.
    pub path: String,
    pub name: String,
    /// `image`, `pdf`, `text`, `markdown`, `word`, `html` or `other`.
    pub kind: String,
    #[ts(type = "number")]
    pub size: u64,
    /// Seconds since 1970.
    #[ts(type = "number")]
    pub modified: u64,
}

/// A resource's content for viewing inside the application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ResourceContent {
    pub kind: String,
    /// MIME type of `data` (images and PDF).
    pub mime: Option<String>,
    /// Base64 bytes of an image or PDF.
    pub data: Option<String>,
    /// Text of a text, Markdown, HTML or Word file.
    pub text: Option<String>,
    /// True when only the beginning of a long text is shown.
    pub truncated: bool,
}

fn view(resource: Resource) -> ResourceView {
    ResourceView {
        kind: resource.kind.code().to_string(),
        path: resource.path,
        name: resource.name,
        size: resource.size,
        modified: resource.modified,
    }
}

fn root_dir(root: &Path) -> Result<PathBuf, ResourceError> {
    let canonical = root.canonicalize().map_err(|_| ResourceError::NotReady)?;
    if !canonical.is_dir() {
        return Err(ResourceError::NotReady);
    }
    Ok(canonical)
}

pub fn list(root: &Path) -> Result<Vec<ResourceView>, ResourceError> {
    Ok(core::list(&root_dir(root)?)?
        .into_iter()
        .map(view)
        .collect())
}

pub fn add(root: &Path, source: &Path) -> Result<ResourceView, ResourceError> {
    core::import(&root_dir(root)?, source).map(view)
}

pub fn content(root: &Path, relative: &str) -> Result<ResourceContent, ResourceError> {
    let root = root_dir(root)?;
    let kind = core::kind_of(relative);
    match kind {
        core::ResourceKind::Image | core::ResourceKind::Pdf => {
            let (bytes, _) = core::read_bytes(&root, relative)?;
            let mime = match relative
                .rsplit('.')
                .next()
                .map(str::to_lowercase)
                .as_deref()
            {
                Some("pdf") => "application/pdf",
                Some("jpg") | Some("jpeg") => "image/jpeg",
                Some("gif") => "image/gif",
                Some("webp") => "image/webp",
                _ => "image/png",
            };
            Ok(ResourceContent {
                kind: kind.code().to_string(),
                mime: Some(mime.to_string()),
                data: Some(crate::canvas::base64(&bytes)),
                text: None,
                truncated: false,
            })
        }
        core::ResourceKind::Other => {
            // Only checks that the file is there.
            core::resolve(&root, relative)?;
            Ok(ResourceContent {
                kind: kind.code().to_string(),
                mime: None,
                data: None,
                text: None,
                truncated: false,
            })
        }
        _ => {
            let text = core::read_text(&root, relative)?;
            Ok(ResourceContent {
                kind: kind.code().to_string(),
                mime: None,
                data: None,
                text: Some(text.text),
                truncated: text.truncated,
            })
        }
    }
}

pub fn delete(root: &Path, relative: &str, confirmed: bool) -> Result<(), ResourceError> {
    core::delete(&root_dir(root)?, relative, confirmed)
}

/// Hand a path to the system's own application. The path is passed as one
/// argument, never through a shell.
fn system_open(path: &Path) -> Result<(), ResourceError> {
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = Command::new("explorer.exe");
        c.arg(path);
        c
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = Command::new("open");
        c.arg("--").arg(path);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = {
        let mut c = Command::new("xdg-open");
        c.arg(path);
        c
    };
    let mut child = command.spawn().map_err(|_| ResourceError::Io)?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub fn open_external(root: &Path, relative: &str) -> Result<(), ResourceError> {
    system_open(&core::path_for_system(&root_dir(root)?, relative)?)
}

pub fn show_folder(root: &Path, relative: &str) -> Result<(), ResourceError> {
    system_open(&core::folder_for_system(&root_dir(root)?, relative)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_list_and_read_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        coresmart_core::ideation::ensure(dir.path()).unwrap();
        let src = tempfile::tempdir().unwrap();
        let note = src.path().join("یادداشت.md");
        std::fs::write(&note, "# الهام").unwrap();
        let added = add(dir.path(), &note).unwrap();
        assert_eq!(added.kind, "markdown");
        assert_eq!(list(dir.path()).unwrap(), vec![added.clone()]);
        let read = content(dir.path(), &added.path).unwrap();
        assert_eq!(read.text.as_deref(), Some("# الهام"));
        let png = src.path().join("a.png");
        std::fs::write(&png, [0x89, b'P', b'N', b'G']).unwrap();
        let image = add(dir.path(), &png).unwrap();
        let read = content(dir.path(), &image.path).unwrap();
        assert_eq!(read.mime.as_deref(), Some("image/png"));
        assert_eq!(read.data.as_deref(), Some("iVBORw=="));
        assert_eq!(
            content(dir.path(), "ایده‌پردازی/الهامات و منابع/none.pdf").unwrap_err(),
            ResourceError::Missing
        );
    }
}
