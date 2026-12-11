//! Resources of the ideation space (ADR-0033, proposed): images, documents
//! and other files the user keeps next to the idea board.
//!
//! Resources live as ordinary files in `ایده‌پردازی/الهامات و منابع/`. The
//! board refers to them by their path relative to the project root, so the
//! references survive when the whole project folder is moved.
//!
//! Safety rules:
//! - Listing and reading never write anything.
//! - Adding copies the chosen file under a free name; an existing file is
//!   never replaced and the source is never moved or changed.
//! - Only files inside the ideation folder are read, and links are never
//!   followed on the way.
//! - Deleting is limited to regular files inside the resources folder and is
//!   refused while the board on disk still refers to the file, unless the
//!   caller says the user confirmed it.
//! - Program files are neither added nor opened.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ideation::{FOLDERS, ROOT};
use crate::ideation_canvas::{self as canvas, CanvasError, CANVAS_FILE};

/// Folder that receives the resources the user adds.
pub const RESOURCES_FOLDER: &str = FOLDERS[1];

/// Largest file added as a resource.
pub const MAX_RESOURCE_BYTES: u64 = 100 * 1024 * 1024;
/// Largest image or PDF shown inside the application.
pub const MAX_VIEW_BYTES: u64 = 40 * 1024 * 1024;
/// Largest amount of text shown for a text, Markdown, HTML or Word file.
pub const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;
/// Largest uncompressed Word body read.
const MAX_DOCX_XML_BYTES: u64 = 40 * 1024 * 1024;
const MAX_LIST_ENTRIES: usize = 5000;
const MAX_LIST_DEPTH: usize = 4;

/// What kind of resource a file is, decided by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResourceKind {
    Image,
    Pdf,
    Text,
    Markdown,
    Word,
    Html,
    Other,
}

impl ResourceKind {
    pub fn code(self) -> &'static str {
        match self {
            ResourceKind::Image => "image",
            ResourceKind::Pdf => "pdf",
            ResourceKind::Text => "text",
            ResourceKind::Markdown => "markdown",
            ResourceKind::Word => "word",
            ResourceKind::Html => "html",
            ResourceKind::Other => "other",
        }
    }
}

/// Extensions of files that run code. They are never added or opened.
pub const PROGRAM_EXTENSIONS: [&str; 40] = [
    "exe", "msi", "msix", "bat", "cmd", "com", "scr", "ps1", "psm1", "vbs", "vbe", "js", "jse",
    "wsf", "wsh", "hta", "cpl", "msc", "lnk", "pif", "reg", "sh", "bash", "zsh", "csh", "command",
    "app", "desktop", "jar", "apk", "deb", "rpm", "appimage", "run", "bin", "dmg", "pkg", "py",
    "pl", "rb",
];

fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase()
}

/// The kind of a file by its name.
pub fn kind_of(name: &str) -> ResourceKind {
    match extension(name).as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" => ResourceKind::Image,
        "pdf" => ResourceKind::Pdf,
        "md" | "markdown" => ResourceKind::Markdown,
        "txt" | "text" | "csv" | "tsv" | "json" | "log" | "xml" | "yaml" | "yml" | "ini" => {
            ResourceKind::Text
        }
        "docx" => ResourceKind::Word,
        "html" | "htm" => ResourceKind::Html,
        _ => ResourceKind::Other,
    }
}

/// True when the file runs code (or has no extension that says otherwise
/// and could be a program): such files are not added or opened.
pub fn is_program(name: &str) -> bool {
    PROGRAM_EXTENSIONS.contains(&extension(name).as_str())
}

/// One resource file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resource {
    /// Path relative to the project root, with `/` separators.
    pub path: String,
    /// File name as it is on disk.
    pub name: String,
    pub kind: ResourceKind,
    pub size: u64,
    /// Last change, seconds since 1970 (0 when unknown).
    pub modified: u64,
}

/// Text of a resource for reading inside the application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResourceText {
    pub kind: ResourceKind,
    pub text: String,
    /// True when only the beginning of a long file is shown.
    pub truncated: bool,
}

/// Why a resource action was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceError {
    /// The ideation folder or the resources folder is missing.
    NotReady,
    /// A name on the way is a link, a folder or another non-file.
    Blocked,
    /// The file is not there.
    Missing,
    /// The file is larger than allowed.
    TooLarge,
    /// The path is not allowed, or the type is not supported for this action.
    Unsupported,
    /// The board still refers to the file (number of references).
    InUse(usize),
    /// The file is not a readable document of its type.
    Damaged,
    /// Reading or writing failed.
    Io,
}

impl ResourceError {
    /// Stable code for the interface.
    pub fn code(&self) -> &'static str {
        match self {
            ResourceError::NotReady => "resource-not-ready",
            ResourceError::Blocked => "resource-blocked",
            ResourceError::Missing => "resource-missing",
            ResourceError::TooLarge => "resource-too-large",
            ResourceError::Unsupported => "resource-unsupported",
            ResourceError::InUse(_) => "resource-in-use",
            ResourceError::Damaged => "resource-damaged",
            ResourceError::Io => "resource-io",
        }
    }
}

impl From<std::io::Error> for ResourceError {
    fn from(_: std::io::Error) -> Self {
        ResourceError::Io
    }
}

fn plain_folder(path: &Path) -> Result<(), ResourceError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_dir() => Ok(()),
        Ok(_) => Err(ResourceError::Blocked),
        Err(error) if error.kind() == ErrorKind::NotFound => Err(ResourceError::NotReady),
        Err(_) => Err(ResourceError::Io),
    }
}

/// The resources folder, when it and the ideation folder are plain folders.
fn resources_folder(root: &Path) -> Result<PathBuf, ResourceError> {
    let ideation = root.join(ROOT);
    plain_folder(&ideation)?;
    let folder = ideation.join(RESOURCES_FOLDER);
    plain_folder(&folder)?;
    Ok(folder)
}

/// The file a project-relative path names, checked step by step: it must lie
/// inside the ideation folder, every folder on the way must be a plain folder
/// and the file itself a regular file. Returns the path and the file's size.
pub fn resolve(root: &Path, relative: &str) -> Result<(PathBuf, u64), ResourceError> {
    if !canvas::safe_ideation_path(relative) || relative.contains('\\') {
        return Err(ResourceError::Unsupported);
    }
    let parts: Vec<&str> = relative.split('/').collect();
    let mut current = root.to_path_buf();
    for part in &parts[..parts.len() - 1] {
        current.push(part);
        match plain_folder(&current) {
            Ok(()) => {}
            Err(ResourceError::NotReady) => return Err(ResourceError::Missing),
            Err(error) => return Err(error),
        }
    }
    current.push(parts[parts.len() - 1]);
    match fs::symlink_metadata(&current) {
        Ok(meta) if meta.file_type().is_file() => Ok((current, meta.len())),
        Ok(_) => Err(ResourceError::Blocked),
        Err(error) if error.kind() == ErrorKind::NotFound => Err(ResourceError::Missing),
        Err(_) => Err(ResourceError::Io),
    }
}

fn modified_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Every resource file in the resources folder (and its sub-folders), by
/// path. Hidden files and links are left out. Writes nothing.
pub fn list(root: &Path) -> Result<Vec<Resource>, ResourceError> {
    let folder = resources_folder(root)?;
    let prefix = format!("{ROOT}/{RESOURCES_FOLDER}");
    let mut out = Vec::new();
    let mut stack = vec![(folder, prefix, 0usize)];
    while let Some((dir, rel, depth)) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let meta = match fs::symlink_metadata(entry.path()) {
                Ok(meta) => meta,
                Err(_) => continue,
            };
            let path = format!("{rel}/{name}");
            if meta.file_type().is_dir() {
                if depth + 1 < MAX_LIST_DEPTH {
                    stack.push((entry.path(), path, depth + 1));
                }
            } else if meta.file_type().is_file() {
                out.push(Resource {
                    kind: kind_of(&name),
                    path,
                    name,
                    size: meta.len(),
                    modified: modified_secs(&meta),
                });
                if out.len() >= MAX_LIST_ENTRIES {
                    break;
                }
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// Copy a file the user chose into the resources folder under a free name
/// (an existing file is never replaced; the name keeps its Persian letters).
/// A file that already lies inside the ideation folder is not copied again:
/// its own path is returned.
pub fn import(root: &Path, source: &Path) -> Result<Resource, ResourceError> {
    let source_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(ResourceError::Unsupported)?
        .to_string();
    if is_program(&source_name) {
        return Err(ResourceError::Unsupported);
    }
    let meta = fs::metadata(source).map_err(|error| match error.kind() {
        ErrorKind::NotFound => ResourceError::Missing,
        _ => ResourceError::Io,
    })?;
    if !meta.is_file() {
        return Err(ResourceError::Unsupported);
    }
    if meta.len() > MAX_RESOURCE_BYTES {
        return Err(ResourceError::TooLarge);
    }
    let folder = resources_folder(root)?;

    // Already inside the ideation folder: refer to it where it is.
    if let (Ok(src), Ok(ideation)) = (source.canonicalize(), root.join(ROOT).canonicalize()) {
        if let Ok(inside) = src.strip_prefix(&ideation) {
            let parts: Vec<String> = inside
                .components()
                .filter_map(|c| c.as_os_str().to_str().map(str::to_string))
                .collect();
            let relative = format!("{ROOT}/{}", parts.join("/"));
            if let Ok((path, size)) = resolve(root, &relative) {
                let meta = fs::symlink_metadata(&path)?;
                return Ok(Resource {
                    kind: kind_of(&source_name),
                    name: source_name,
                    path: relative,
                    size,
                    modified: modified_secs(&meta),
                });
            }
        }
    }

    let stem = Path::new(&source_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty() && !stem.starts_with('.'))
        .unwrap_or("resource")
        .to_string();
    let ext = extension(&source_name);
    let mut input = fs::File::open(source)?;
    for n in 1..1000 {
        let name = match (n, ext.is_empty()) {
            (1, true) => stem.clone(),
            (1, false) => format!("{stem}.{ext}"),
            (_, true) => format!("{stem} ({n})"),
            (_, false) => format!("{stem} ({n}).{ext}"),
        };
        let path = folder.join(&name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                let copied = (|| -> std::io::Result<u64> {
                    let size =
                        std::io::copy(&mut (&mut input).take(MAX_RESOURCE_BYTES + 1), &mut file)?;
                    file.flush()?;
                    file.sync_all()?;
                    Ok(size)
                })();
                return match copied {
                    Ok(size) if size <= MAX_RESOURCE_BYTES => {
                        let meta = fs::symlink_metadata(&path)?;
                        Ok(Resource {
                            kind: kind_of(&name),
                            path: format!("{ROOT}/{RESOURCES_FOLDER}/{name}"),
                            name,
                            size,
                            modified: modified_secs(&meta),
                        })
                    }
                    Ok(_) => {
                        let _ = fs::remove_file(&path);
                        Err(ResourceError::TooLarge)
                    }
                    Err(_) => {
                        let _ = fs::remove_file(&path);
                        Err(ResourceError::Io)
                    }
                };
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(ResourceError::Io),
        }
    }
    Err(ResourceError::Io)
}

fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>, ResourceError> {
    let mut bytes = Vec::new();
    fs::File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The bytes of an image or PDF shown inside the application.
pub fn read_bytes(root: &Path, relative: &str) -> Result<(Vec<u8>, ResourceKind), ResourceError> {
    let kind = kind_of(relative);
    if !matches!(kind, ResourceKind::Image | ResourceKind::Pdf) {
        return Err(ResourceError::Unsupported);
    }
    let (path, size) = resolve(root, relative)?;
    if size > MAX_VIEW_BYTES {
        return Err(ResourceError::TooLarge);
    }
    let bytes = read_limited(&path, MAX_VIEW_BYTES + 1)?;
    if bytes.len() as u64 > MAX_VIEW_BYTES {
        return Err(ResourceError::TooLarge);
    }
    let looks_right = match kind {
        ResourceKind::Pdf => bytes.starts_with(b"%PDF"),
        _ => image_signature(&bytes),
    };
    if !looks_right {
        return Err(ResourceError::Damaged);
    }
    Ok((bytes, kind))
}

fn image_signature(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x89, b'P', b'N', b'G'])
        || bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        || bytes.starts_with(b"GIF87a")
        || bytes.starts_with(b"GIF89a")
        || (bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
}

/// Cut `text` to at most `limit` bytes on a character boundary.
fn cut(mut text: String, limit: usize) -> (String, bool) {
    if text.len() <= limit {
        return (text, false);
    }
    let mut end = limit;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    (text, true)
}

/// The text of a text, Markdown, HTML or Word file, for reading inside the
/// application. Invalid UTF-8 is shown with replacement characters.
pub fn read_text(root: &Path, relative: &str) -> Result<ResourceText, ResourceError> {
    let kind = kind_of(relative);
    let (path, size) = resolve(root, relative)?;
    match kind {
        ResourceKind::Text | ResourceKind::Markdown | ResourceKind::Html => {
            let bytes = read_limited(&path, MAX_TEXT_BYTES as u64)?;
            let text = String::from_utf8_lossy(&bytes);
            let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
            let (text, cut_here) = cut(text, MAX_TEXT_BYTES);
            Ok(ResourceText {
                kind,
                text,
                truncated: cut_here || size > MAX_TEXT_BYTES as u64,
            })
        }
        ResourceKind::Word => {
            if size > MAX_RESOURCE_BYTES {
                return Err(ResourceError::TooLarge);
            }
            let bytes = read_limited(&path, MAX_RESOURCE_BYTES)?;
            let xml = docx_document_xml(&bytes).ok_or(ResourceError::Damaged)?;
            let (text, truncated) = cut(docx_text(&xml), MAX_TEXT_BYTES);
            Ok(ResourceText {
                kind,
                text,
                truncated,
            })
        }
        _ => Err(ResourceError::Unsupported),
    }
}

fn u16_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// `word/document.xml` of a .docx (a ZIP archive), read from the central
/// directory. Only stored and deflated entries are read, and the
/// uncompressed size is capped.
fn docx_document_xml(bytes: &[u8]) -> Option<String> {
    const EOCD: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
    let search_from = bytes.len().saturating_sub(22 + 65_535);
    let eocd = (search_from..bytes.len().saturating_sub(21))
        .rev()
        .find(|&i| bytes[i..i + 4] == EOCD)?;
    let entries = u16_at(bytes, eocd + 10)?;
    let mut at = u32_at(bytes, eocd + 16)?;
    for _ in 0..entries {
        if bytes.get(at..at + 4)? != [0x50, 0x4b, 0x01, 0x02] {
            return None;
        }
        let method = u16_at(bytes, at + 10)?;
        let compressed = u32_at(bytes, at + 20)?;
        let name_len = u16_at(bytes, at + 28)?;
        let extra_len = u16_at(bytes, at + 30)?;
        let comment_len = u16_at(bytes, at + 32)?;
        let local = u32_at(bytes, at + 42)?;
        let name = bytes.get(at + 46..at + 46 + name_len)?;
        if name == b"word/document.xml" {
            if bytes.get(local..local + 4)? != [0x50, 0x4b, 0x03, 0x04] {
                return None;
            }
            let start = local + 30 + u16_at(bytes, local + 26)? + u16_at(bytes, local + 28)?;
            let data = bytes.get(start..start.checked_add(compressed)?)?;
            let mut out = Vec::new();
            match method {
                0 => out.extend_from_slice(data),
                8 => {
                    flate2::read::DeflateDecoder::new(data)
                        .take(MAX_DOCX_XML_BYTES)
                        .read_to_end(&mut out)
                        .ok()?;
                }
                _ => return None,
            }
            return String::from_utf8(out).ok();
        }
        at += 46 + name_len + extra_len + comment_len;
    }
    None
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|&e| e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entity.starts_with("#x") => u32::from_str_radix(&entity[2..], 16)
                .ok()
                .and_then(char::from_u32),
            _ if entity.starts_with('#') => entity[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Plain text of a WordprocessingML body: one line per paragraph, tabs and
/// line breaks kept, everything else (formatting, fields) dropped.
fn docx_text(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    let mut in_text = false;
    while let Some(open) = rest.find('<') {
        if in_text {
            out.push_str(&decode_entities(&rest[..open]));
        }
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        let tag = &rest[open + 1..open + close];
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("");
        let closing = tag.starts_with('/');
        let self_closing = tag.ends_with('/');
        match name {
            "w:t" => in_text = !closing && !self_closing,
            "w:p" if closing => out.push('\n'),
            "w:tab" => out.push('\t'),
            "w:br" | "w:cr" => out.push('\n'),
            _ => {}
        }
        rest = &rest[open + close + 1..];
    }
    out.trim_end().to_string()
}

/// How often the board refers to `relative`: as a file card or as a
/// resource attached to a card.
pub fn references(board: &canvas::Canvas, relative: &str) -> usize {
    board
        .nodes
        .iter()
        .map(|node| {
            let as_card =
                usize::from(node.node_type == "file" && node.file.as_deref() == Some(relative));
            let attached = node
                .extra
                .get(canvas::RESOURCES_FIELD)
                .and_then(|value| value.as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter(|item| item.as_str() == Some(relative))
                        .count()
                })
                .unwrap_or(0);
            as_card + attached
        })
        .sum()
}

/// References on the board as it is on disk (0 when there is no valid board).
fn references_on_disk(root: &Path, relative: &str) -> usize {
    match canvas::load(root) {
        Ok(doc) => doc
            .text
            .and_then(|text| canvas::parse(&text).ok())
            .map(|board| references(&board, relative))
            .unwrap_or(0),
        Err(_) => 0,
    }
}

/// Delete a resource file at the user's explicit request. Only regular files
/// inside the resources folder can be deleted, never the board. While the
/// board on disk still refers to the file the delete is refused with the
/// number of references, unless `confirmed_in_use` says the user agreed.
pub fn delete(root: &Path, relative: &str, confirmed_in_use: bool) -> Result<(), ResourceError> {
    let prefix = format!("{ROOT}/{RESOURCES_FOLDER}/");
    if !relative.starts_with(&prefix) || relative.ends_with(CANVAS_FILE) {
        return Err(ResourceError::Unsupported);
    }
    resources_folder(root)?;
    let (path, _) = resolve(root, relative)?;
    let count = references_on_disk(root, relative);
    if count > 0 && !confirmed_in_use {
        return Err(ResourceError::InUse(count));
    }
    fs::remove_file(path)?;
    Ok(())
}

/// The file a resource path names, for opening it with the system's own
/// application. Program files are refused.
pub fn path_for_system(root: &Path, relative: &str) -> Result<PathBuf, ResourceError> {
    if is_program(relative) {
        return Err(ResourceError::Unsupported);
    }
    Ok(resolve(root, relative)?.0)
}

/// The folder holding a resource, for showing it in the file manager.
pub fn folder_for_system(root: &Path, relative: &str) -> Result<PathBuf, ResourceError> {
    let (path, _) = resolve(root, relative)?;
    path.parent()
        .map(Path::to_path_buf)
        .ok_or(ResourceError::Io)
}

impl From<CanvasError> for ResourceError {
    fn from(error: CanvasError) -> Self {
        match error {
            CanvasError::NotReady => ResourceError::NotReady,
            CanvasError::Blocked => ResourceError::Blocked,
            CanvasError::TooLarge => ResourceError::TooLarge,
            CanvasError::Unsupported => ResourceError::Unsupported,
            _ => ResourceError::Io,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ideation;
    use serde_json::{json, Value};

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        ideation::ensure(dir.path()).unwrap();
        dir
    }

    fn source(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

    /// A minimal .docx with one deflated document part.
    fn docx(body: &str) -> Vec<u8> {
        use flate2::write::DeflateEncoder;
        let xml = format!(
            r#"<?xml version="1.0"?><w:document xmlns:w="x"><w:body>{body}</w:body></w:document>"#
        );
        let mut enc = DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(xml.as_bytes()).unwrap();
        let data = enc.finish().unwrap();
        let name = b"word/document.xml";
        let mut out = Vec::new();
        // Local header.
        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(xml.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name);
        out.extend_from_slice(&data);
        let cd = out.len();
        out.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(xml.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(name);
        let cd_len = out.len() - cd;
        out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 1, 0, 1, 0]);
        out.extend_from_slice(&(cd_len as u32).to_le_bytes());
        out.extend_from_slice(&(cd as u32).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn kinds_follow_the_extension() {
        assert_eq!(kind_of("a.PNG"), ResourceKind::Image);
        assert_eq!(kind_of("a.jpeg"), ResourceKind::Image);
        assert_eq!(kind_of("سند.pdf"), ResourceKind::Pdf);
        assert_eq!(kind_of("یادداشت.md"), ResourceKind::Markdown);
        assert_eq!(kind_of("a.txt"), ResourceKind::Text);
        assert_eq!(kind_of("a.docx"), ResourceKind::Word);
        assert_eq!(kind_of("a.htm"), ResourceKind::Html);
        assert_eq!(kind_of("a.doc"), ResourceKind::Other);
        assert!(is_program("x.EXE") && is_program("run.sh") && !is_program("a.pdf"));
    }

    #[test]
    fn import_copies_under_a_free_persian_name_and_keeps_the_source() {
        let dir = project();
        let src = tempfile::tempdir().unwrap();
        let file = source(src.path(), "طرح اولیه.pdf", b"%PDF-1.4 x");
        let first = import(dir.path(), &file).unwrap();
        let second = import(dir.path(), &file).unwrap();
        assert_eq!(
            first.path,
            format!("{ROOT}/{RESOURCES_FOLDER}/طرح اولیه.pdf")
        );
        assert_eq!(second.name, "طرح اولیه (2).pdf");
        assert_eq!(first.kind, ResourceKind::Pdf);
        assert_eq!(fs::read(&file).unwrap(), b"%PDF-1.4 x");
        assert_eq!(
            fs::read(dir.path().join(&first.path)).unwrap(),
            b"%PDF-1.4 x"
        );
    }

    #[test]
    fn import_refuses_programs_and_missing_folders() {
        let dir = project();
        let src = tempfile::tempdir().unwrap();
        let exe = source(src.path(), "setup.exe", b"MZ");
        assert_eq!(
            import(dir.path(), &exe).unwrap_err(),
            ResourceError::Unsupported
        );
        let bare = tempfile::tempdir().unwrap();
        let note = source(src.path(), "n.txt", b"x");
        assert_eq!(
            import(bare.path(), &note).unwrap_err(),
            ResourceError::NotReady
        );
        assert_eq!(fs::read_dir(bare.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_file_already_in_the_ideation_folder_is_not_copied_again() {
        let dir = project();
        let inside = dir.path().join(ROOT).join(FOLDERS[0]).join("خام.md");
        fs::write(&inside, "x").unwrap();
        let found = import(dir.path(), &inside).unwrap();
        assert_eq!(found.path, format!("{ROOT}/{}/خام.md", FOLDERS[0]));
        assert!(list(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn list_shows_files_but_not_hidden_ones_or_links() {
        let dir = project();
        let folder = dir.path().join(ROOT).join(RESOURCES_FOLDER);
        fs::write(folder.join("الف.png"), PNG).unwrap();
        fs::write(folder.join(".پنهان"), "x").unwrap();
        fs::create_dir(folder.join("زیرپوشه")).unwrap();
        fs::write(folder.join("زیرپوشه").join("ب.txt"), "متن").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc/hostname", folder.join("link.txt")).unwrap();
        let items = list(dir.path()).unwrap();
        let names: Vec<&str> = items.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["الف.png", "ب.txt"]);
        assert_eq!(
            items[1].path,
            format!("{ROOT}/{RESOURCES_FOLDER}/زیرپوشه/ب.txt")
        );
    }

    #[test]
    fn reading_checks_the_path_and_the_content() {
        let dir = project();
        let folder = dir.path().join(ROOT).join(RESOURCES_FOLDER);
        fs::write(folder.join("ok.png"), PNG).unwrap();
        fs::write(folder.join("bad.png"), b"not an image").unwrap();
        fs::write(folder.join("bad.pdf"), b"hello").unwrap();
        let rel = |n: &str| format!("{ROOT}/{RESOURCES_FOLDER}/{n}");
        assert_eq!(read_bytes(dir.path(), &rel("ok.png")).unwrap().0, PNG);
        assert_eq!(
            read_bytes(dir.path(), &rel("bad.png")).unwrap_err(),
            ResourceError::Damaged
        );
        assert_eq!(
            read_bytes(dir.path(), &rel("bad.pdf")).unwrap_err(),
            ResourceError::Damaged
        );
        assert_eq!(
            read_bytes(dir.path(), &rel("gone.png")).unwrap_err(),
            ResourceError::Missing
        );
        assert_eq!(
            read_bytes(dir.path(), "ایده‌پردازی/../x.png").unwrap_err(),
            ResourceError::Unsupported
        );
        assert_eq!(
            read_bytes(dir.path(), "README.png").unwrap_err(),
            ResourceError::Unsupported
        );
    }

    #[test]
    fn text_markdown_and_word_are_readable() {
        let dir = project();
        let folder = dir.path().join(ROOT).join(RESOURCES_FOLDER);
        fs::write(folder.join("یادداشت.md"), "\u{feff}# عنوان\nمتن فارسی").unwrap();
        fs::write(
            folder.join("گزارش.docx"),
            docx("<w:p><w:r><w:t>سلام</w:t></w:r><w:r><w:tab/><w:t xml:space=\"preserve\">A &amp; B</w:t></w:r></w:p><w:p><w:r><w:t>خط دوم</w:t></w:r></w:p>"),
        )
        .unwrap();
        fs::write(folder.join("خراب.docx"), b"PK not really").unwrap();
        let rel = |n: &str| format!("{ROOT}/{RESOURCES_FOLDER}/{n}");
        let md = read_text(dir.path(), &rel("یادداشت.md")).unwrap();
        assert_eq!(md.text, "# عنوان\nمتن فارسی");
        assert!(!md.truncated);
        let word = read_text(dir.path(), &rel("گزارش.docx")).unwrap();
        assert_eq!(word.text, "سلام\tA & B\nخط دوم");
        assert_eq!(
            read_text(dir.path(), &rel("خراب.docx")).unwrap_err(),
            ResourceError::Damaged
        );
    }

    #[test]
    fn long_text_is_cut_on_a_character_boundary() {
        let (text, cut_here) = cut("آب".repeat(10), 5);
        assert!(cut_here);
        assert_eq!(text, "آب");
    }

    fn board_with(file: &str) -> canvas::Canvas {
        let text: Value = json!({
            "nodes": [
                {"id": "a", "type": "text", "x": 0, "y": 0, "width": 10, "height": 10, "text": "x", canvas::RESOURCES_FIELD: [file]},
                {"id": "b", "type": "text", "x": 0, "y": 0, "width": 10, "height": 10, "text": "y", canvas::RESOURCES_FIELD: [file]},
                {"id": "c", "type": "file", "x": 0, "y": 0, "width": 10, "height": 10, "file": file}
            ],
            "edges": []
        });
        canvas::parse(&text.to_string()).unwrap()
    }

    #[test]
    fn delete_is_refused_while_in_use_and_never_reaches_outside() {
        let dir = project();
        let src = tempfile::tempdir().unwrap();
        let added = import(dir.path(), &source(src.path(), "مرجع.pdf", b"%PDF")).unwrap();
        let board = board_with(&added.path);
        assert_eq!(references(&board, &added.path), 3);
        canvas::save(dir.path(), &board, None).unwrap();
        assert_eq!(
            delete(dir.path(), &added.path, false).unwrap_err(),
            ResourceError::InUse(3)
        );
        assert!(dir.path().join(&added.path).is_file());
        delete(dir.path(), &added.path, true).unwrap();
        assert!(!dir.path().join(&added.path).exists());
        // Never the board, never outside the resources folder.
        assert_eq!(
            delete(dir.path(), &canvas::relative_path(), true).unwrap_err(),
            ResourceError::Unsupported
        );
        fs::write(dir.path().join("README.md"), "x").unwrap();
        assert_eq!(
            delete(dir.path(), "README.md", true).unwrap_err(),
            ResourceError::Unsupported
        );
        assert_eq!(
            delete(
                dir.path(),
                &format!("{ROOT}/{RESOURCES_FOLDER}/../../README.md"),
                true
            )
            .unwrap_err(),
            ResourceError::Unsupported
        );
        assert!(dir.path().join("README.md").is_file());
    }

    #[test]
    fn references_survive_moving_the_project() {
        let dir = project();
        let src = tempfile::tempdir().unwrap();
        let added = import(dir.path(), &source(src.path(), "a.png", PNG)).unwrap();
        canvas::save(dir.path(), &board_with(&added.path), None).unwrap();
        let parent = tempfile::tempdir().unwrap();
        let moved = parent.path().join("جابه‌جاشده");
        fs::rename(dir.path(), &moved).unwrap();
        let board = canvas::parse(&canvas::load(&moved).unwrap().text.unwrap()).unwrap();
        assert_eq!(references(&board, &added.path), 3);
        assert_eq!(read_bytes(&moved, &added.path).unwrap().0, PNG);
        fs::rename(&moved, dir.path()).unwrap();
    }

    #[test]
    fn programs_are_not_opened() {
        let dir = project();
        let folder = dir.path().join(ROOT).join(RESOURCES_FOLDER);
        fs::write(folder.join("x.sh"), "echo").unwrap();
        fs::write(folder.join("x.pdf"), "%PDF").unwrap();
        let rel = |n: &str| format!("{ROOT}/{RESOURCES_FOLDER}/{n}");
        assert_eq!(
            path_for_system(dir.path(), &rel("x.sh")).unwrap_err(),
            ResourceError::Unsupported
        );
        assert!(path_for_system(dir.path(), &rel("x.pdf")).is_ok());
        assert_eq!(
            folder_for_system(dir.path(), &rel("x.pdf")).unwrap(),
            folder
        );
    }
}
