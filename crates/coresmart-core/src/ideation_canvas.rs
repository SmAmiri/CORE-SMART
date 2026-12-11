//! The ideation canvas of a project (ADR-0032, proposed): one visual board
//! where the user places, moves, groups and connects idea cards freely.
//!
//! The board is one file in the open JSON Canvas 1.0 format
//! (<https://jsoncanvas.org>) inside the ideation tree of ADR-0031:
//! `ایده‌پردازی/بوم ایده‌ها.canvas`. Other canvas tools can open it, and the
//! fields CORE-SMART does not know are kept as they are.
//!
//! Safety rules:
//! - Reading never writes anything.
//! - Only an explicit edit by the user writes, and only this one file (and an
//!   image the user chose to add, copied into `الهامات و منابع`).
//! - A write is refused when the file changed on disk since it was read, so
//!   an edit made outside CORE-SMART is never overwritten silently.
//! - A write goes to a temporary file first and replaces the board in one
//!   rename, so a failed write leaves the previous board intact.
//! - Links are never followed and nothing outside the ideation folder is
//!   read or written.

use std::collections::HashSet;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::ideation::{FOLDERS, ROOT};

/// The board's file name inside the ideation folder.
pub const CANVAS_FILE: &str = "بوم ایده‌ها.canvas";

/// Folder that receives images the user adds to the board.
pub const IMAGES_FOLDER: &str = FOLDERS[1];

/// Largest board file read or written.
pub const MAX_CANVAS_BYTES: u64 = 5 * 1024 * 1024;
/// Largest image added to or shown on the board.
pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
const MAX_NODES: usize = 2000;
const MAX_EDGES: usize = 4000;
const MAX_TEXT_CHARS: usize = 20_000;

/// Field of a card listing the resources attached to it (ADR-0033): an
/// array of project-relative paths inside the ideation folder.
pub const RESOURCES_FIELD: &str = "coresmartResources";
/// Top-level field holding the user's note about each resource, by path.
pub const NOTES_FIELD: &str = "coresmartResourceNotes";
const MAX_ATTACHED: usize = 200;
const MAX_NOTES: usize = 5000;

/// Image types the board shows. Vector images are left out on purpose: they
/// can carry scripts.
pub const IMAGE_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

/// The board's path relative to the project root.
pub fn relative_path() -> String {
    format!("{ROOT}/{CANVAS_FILE}")
}

/// One node of a JSON Canvas board. Unknown fields are kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One edge of a JSON Canvas board. Unknown fields are kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub id: String,
    #[serde(rename = "fromNode")]
    pub from_node: String,
    #[serde(rename = "toNode")]
    pub to_node: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A whole JSON Canvas board. Unknown top-level fields are kept.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Canvas {
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub edges: Vec<Edge>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// What the board looks like on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CanvasState {
    /// The ideation folder is missing or is not a plain folder.
    NoFolder,
    /// The folder exists and holds no board yet; the first edit creates it.
    Absent,
    /// The board was read and is valid.
    Ready,
    /// The board exists but is not a valid canvas; it is left untouched.
    Invalid,
    /// The board's name is taken by a folder or a link; it is left untouched.
    Blocked,
}

/// The board as read from disk.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CanvasDoc {
    pub state: CanvasState,
    /// The board's text, when it was read.
    pub text: Option<String>,
    /// SHA-256 of the bytes read, the token a later save must present.
    pub hash: Option<String>,
}

/// Why a board action was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanvasError {
    /// The ideation folder (or its images folder) is missing.
    NotReady,
    /// A name on the way is a link, a folder or another non-file.
    Blocked,
    /// The board changed on disk since it was read.
    Conflict,
    /// The board sent for saving is not a valid canvas.
    Invalid(String),
    /// A file is larger than allowed.
    TooLarge,
    /// The image type is not supported, or the path is not an allowed path.
    Unsupported,
    /// Reading or writing failed.
    Io,
}

impl CanvasError {
    /// Stable code for the interface.
    pub fn code(&self) -> &'static str {
        match self {
            CanvasError::NotReady => "canvas-not-ready",
            CanvasError::Blocked => "canvas-blocked",
            CanvasError::Conflict => "canvas-conflict",
            CanvasError::Invalid(_) => "canvas-invalid",
            CanvasError::TooLarge => "canvas-too-large",
            CanvasError::Unsupported => "canvas-unsupported",
            CanvasError::Io => "canvas-io",
        }
    }
}

impl From<std::io::Error> for CanvasError {
    fn from(_: std::io::Error) -> Self {
        CanvasError::Io
    }
}

fn is_plain_folder(path: &Path) -> std::io::Result<Option<bool>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta.file_type().is_dir())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn hash_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Read a regular file (never through a link) up to `limit` bytes.
fn read_regular(path: &Path, limit: u64) -> Result<Option<Vec<u8>>, CanvasError> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(CanvasError::Io),
    };
    if !meta.file_type().is_file() {
        return Err(CanvasError::Blocked);
    }
    if meta.len() > limit {
        return Err(CanvasError::TooLarge);
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(CanvasError::TooLarge);
    }
    Ok(Some(bytes))
}

/// The ideation folder, when it exists as a plain folder.
fn ideation_folder(root: &Path) -> Result<PathBuf, CanvasError> {
    let folder = root.join(ROOT);
    match is_plain_folder(&folder)? {
        Some(true) => Ok(folder),
        Some(false) => Err(CanvasError::Blocked),
        None => Err(CanvasError::NotReady),
    }
}

/// Read the board of the project at `root`. Writes nothing.
pub fn load(root: &Path) -> Result<CanvasDoc, CanvasError> {
    let folder = match ideation_folder(root) {
        Ok(folder) => folder,
        Err(CanvasError::NotReady) | Err(CanvasError::Blocked) => {
            return Ok(CanvasDoc {
                state: CanvasState::NoFolder,
                text: None,
                hash: None,
            })
        }
        Err(error) => return Err(error),
    };
    let bytes = match read_regular(&folder.join(CANVAS_FILE), MAX_CANVAS_BYTES) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            return Ok(CanvasDoc {
                state: CanvasState::Absent,
                text: None,
                hash: None,
            })
        }
        Err(CanvasError::Blocked) => {
            return Ok(CanvasDoc {
                state: CanvasState::Blocked,
                text: None,
                hash: None,
            })
        }
        Err(error) => return Err(error),
    };
    let hash = hash_bytes(&bytes);
    let state = match String::from_utf8(bytes.clone()) {
        Ok(text) if parse(&text).is_ok() => {
            return Ok(CanvasDoc {
                state: CanvasState::Ready,
                text: Some(text),
                hash: Some(hash),
            })
        }
        _ => CanvasState::Invalid,
    };
    Ok(CanvasDoc {
        state,
        text: None,
        hash: Some(hash),
    })
}

/// Parse and validate a board. An empty text is an empty board.
pub fn parse(text: &str) -> Result<Canvas, CanvasError> {
    let canvas: Canvas = if text.trim().is_empty() {
        Canvas::default()
    } else {
        serde_json::from_str(text).map_err(|error| CanvasError::Invalid(error.to_string()))?
    };
    validate(&canvas)?;
    Ok(canvas)
}

fn invalid(reason: &str) -> CanvasError {
    CanvasError::Invalid(reason.to_string())
}

/// A project-relative path that stays inside the ideation folder.
pub fn safe_ideation_path(relative: &str) -> bool {
    let path = Path::new(relative);
    let mut parts = path.components();
    match parts.next() {
        Some(Component::Normal(first)) if first == ROOT => {}
        _ => return false,
    }
    let mut depth = 0;
    for part in parts {
        match part {
            Component::Normal(_) => depth += 1,
            _ => return false,
        }
    }
    depth > 0
}

/// Check the board's structure before it is written.
pub fn validate(canvas: &Canvas) -> Result<(), CanvasError> {
    if canvas.nodes.len() > MAX_NODES {
        return Err(invalid("too many nodes"));
    }
    if canvas.edges.len() > MAX_EDGES {
        return Err(invalid("too many edges"));
    }
    let mut ids = HashSet::new();
    for node in &canvas.nodes {
        if node.id.trim().is_empty() || !ids.insert(node.id.as_str()) {
            return Err(invalid("node ids must be present and unique"));
        }
        if node.width <= 0 || node.height <= 0 {
            return Err(invalid("node size must be positive"));
        }
        for text in [&node.text, &node.label].into_iter().flatten() {
            if text.chars().count() > MAX_TEXT_CHARS {
                return Err(invalid("text too long"));
            }
        }
        if let Some(value) = node.extra.get(RESOURCES_FIELD) {
            let items = value
                .as_array()
                .ok_or_else(|| invalid("attached resources must be a list"))?;
            if items.len() > MAX_ATTACHED
                || !items
                    .iter()
                    .all(|item| item.as_str().is_some_and(safe_ideation_path))
            {
                return Err(invalid(
                    "attached resources must be paths inside the ideation folder",
                ));
            }
        }
        match node.node_type.as_str() {
            "text" => {
                if node.text.is_none() {
                    return Err(invalid("text node without text"));
                }
            }
            "file" => match &node.file {
                Some(file) if !file.is_empty() => {}
                _ => return Err(invalid("file node without file")),
            },
            "link" => {
                if node.url.as_deref().unwrap_or("").is_empty() {
                    return Err(invalid("link node without url"));
                }
            }
            "group" => {}
            _ => return Err(invalid("unknown node type")),
        }
    }
    if let Some(value) = canvas.extra.get(NOTES_FIELD) {
        let notes = value
            .as_object()
            .ok_or_else(|| invalid("resource notes must be an object"))?;
        if notes.len() > MAX_NOTES {
            return Err(invalid("too many resource notes"));
        }
        for (path, note) in notes {
            let ok = safe_ideation_path(path)
                && note
                    .as_str()
                    .is_some_and(|text| text.chars().count() <= MAX_TEXT_CHARS);
            if !ok {
                return Err(invalid("resource notes must be text by resource path"));
            }
        }
    }
    let mut edge_ids = HashSet::new();
    for edge in &canvas.edges {
        if edge.id.trim().is_empty() || !edge_ids.insert(edge.id.as_str()) {
            return Err(invalid("edge ids must be present and unique"));
        }
        if !ids.contains(edge.from_node.as_str()) || !ids.contains(edge.to_node.as_str()) {
            return Err(invalid("edge points to a missing node"));
        }
        if let Some(label) = &edge.label {
            if label.chars().count() > MAX_TEXT_CHARS {
                return Err(invalid("text too long"));
            }
        }
    }
    Ok(())
}

/// Serialise a board in a stable, readable form.
pub fn to_text(canvas: &Canvas) -> Result<String, CanvasError> {
    let mut text = serde_json::to_string_pretty(canvas).map_err(|_| CanvasError::Io)?;
    text.push('\n');
    Ok(text)
}

/// Write `bytes` to `target` through a temporary file in the same folder and
/// one rename. The temporary file is removed when anything fails.
fn replace_atomically(folder: &Path, target: &Path, bytes: &[u8]) -> Result<(), CanvasError> {
    let stamp = ulid::Ulid::from_datetime(std::time::SystemTime::now());
    let temp = folder.join(format!(".{CANVAS_FILE}.{stamp}.tmp"));
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temp, target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(CanvasError::from)
}

/// Save the board the user edited. `expected` is the hash the board had when
/// it was read (`None` when there was no board yet); a board that changed
/// meanwhile is not overwritten. Returns the board as written.
pub fn save(
    root: &Path,
    canvas: &Canvas,
    expected: Option<&str>,
) -> Result<CanvasDoc, CanvasError> {
    validate(canvas)?;
    let folder = ideation_folder(root)?;
    let target = folder.join(CANVAS_FILE);
    let current = read_regular(&target, MAX_CANVAS_BYTES)?.map(|bytes| hash_bytes(&bytes));
    if current.as_deref() != expected {
        return Err(CanvasError::Conflict);
    }
    let text = to_text(canvas)?;
    if text.len() as u64 > MAX_CANVAS_BYTES {
        return Err(CanvasError::TooLarge);
    }
    replace_atomically(&folder, &target, text.as_bytes())?;
    Ok(CanvasDoc {
        state: CanvasState::Ready,
        hash: Some(hash_bytes(text.as_bytes())),
        text: Some(text),
    })
}

fn image_extension(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_str()?.to_lowercase();
    IMAGE_EXTENSIONS.contains(&ext.as_str()).then_some(ext)
}

/// Copy an image the user chose into `ایده‌پردازی/الهامات و منابع`, under a
/// free name (an existing file is never replaced). Returns its path relative
/// to the project root.
pub fn import_image(root: &Path, source: &Path) -> Result<String, CanvasError> {
    if image_extension(source).is_none() {
        return Err(CanvasError::Unsupported);
    }
    let bytes = read_regular(source, MAX_IMAGE_BYTES)?.ok_or(CanvasError::Io)?;
    let folder = ideation_folder(root)?.join(IMAGES_FOLDER);
    match is_plain_folder(&folder)? {
        Some(true) => {}
        Some(false) => return Err(CanvasError::Blocked),
        None => return Err(CanvasError::NotReady),
    }
    let stem = source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty() && !stem.starts_with('.'))
        .unwrap_or("image");
    let ext = image_extension(source).unwrap_or_default();
    for n in 1..1000 {
        let name = if n == 1 {
            format!("{stem}.{ext}")
        } else {
            format!("{stem} ({n}).{ext}")
        };
        let path = folder.join(&name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                let written = file.write_all(&bytes).and_then(|_| file.sync_all());
                if written.is_err() {
                    let _ = fs::remove_file(&path);
                    return Err(CanvasError::Io);
                }
                return Ok(format!("{ROOT}/{IMAGES_FOLDER}/{name}"));
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(CanvasError::Io),
        }
    }
    Err(CanvasError::Io)
}

/// Read an image shown on the board. Only images inside the ideation folder
/// are read, never through a link. Returns the bytes and the extension.
pub fn read_image(root: &Path, relative: &str) -> Result<(Vec<u8>, String), CanvasError> {
    if !safe_ideation_path(relative) {
        return Err(CanvasError::Unsupported);
    }
    let ext = image_extension(Path::new(relative)).ok_or(CanvasError::Unsupported)?;
    let mut current = root.to_path_buf();
    let parts: Vec<&str> = relative.split('/').collect();
    for part in &parts[..parts.len() - 1] {
        current.push(part);
        if is_plain_folder(&current)? != Some(true) {
            return Err(CanvasError::Blocked);
        }
    }
    current.push(parts[parts.len() - 1]);
    let bytes = read_regular(&current, MAX_IMAGE_BYTES)?.ok_or(CanvasError::Io)?;
    Ok((bytes, ext))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ideation;

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        ideation::ensure(dir.path()).unwrap();
        dir
    }

    fn text_node(id: &str, text: &str) -> Node {
        Node {
            id: id.into(),
            node_type: "text".into(),
            x: 0,
            y: 0,
            width: 260,
            height: 140,
            color: None,
            text: Some(text.into()),
            file: None,
            url: None,
            label: None,
            extra: Map::new(),
        }
    }

    fn board() -> Canvas {
        Canvas {
            nodes: vec![text_node("a", "طبیعت"), text_node("b", "فناوری")],
            edges: vec![Edge {
                id: "e".into(),
                from_node: "a".into(),
                to_node: "b".into(),
                label: None,
                extra: Map::new(),
            }],
            extra: Map::new(),
        }
    }

    #[test]
    fn load_without_folder_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let doc = load(dir.path()).unwrap();
        assert_eq!(doc.state, CanvasState::NoFolder);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn absent_board_is_created_on_first_save_only() {
        let dir = project();
        assert_eq!(load(dir.path()).unwrap().state, CanvasState::Absent);
        assert!(!dir.path().join(relative_path()).exists());
        let saved = save(dir.path(), &board(), None).unwrap();
        let again = load(dir.path()).unwrap();
        assert_eq!(again.state, CanvasState::Ready);
        assert_eq!(again.hash, saved.hash);
        assert_eq!(parse(again.text.as_deref().unwrap()).unwrap(), board());
    }

    #[test]
    fn save_refuses_when_changed_on_disk() {
        let dir = project();
        let first = save(dir.path(), &board(), None).unwrap();
        let path = dir.path().join(relative_path());
        fs::write(&path, "{\"nodes\":[]}").unwrap();
        let error = save(dir.path(), &board(), first.hash.as_deref()).unwrap_err();
        assert_eq!(error, CanvasError::Conflict);
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"nodes\":[]}");
        // A board created meanwhile is not overwritten by a first save.
        let other = project();
        fs::write(other.path().join(relative_path()), "{}").unwrap();
        assert_eq!(
            save(other.path(), &board(), None).unwrap_err(),
            CanvasError::Conflict
        );
    }

    #[test]
    fn save_without_folder_creates_nothing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            save(dir.path(), &board(), None).unwrap_err(),
            CanvasError::NotReady
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn save_touches_only_the_board_file() {
        let dir = project();
        let raw = dir.path().join(ROOT).join(FOLDERS[0]).join("یادداشت.md");
        fs::write(&raw, "دست نخورده").unwrap();
        fs::write(dir.path().join("README.md"), "x").unwrap();
        save(dir.path(), &board(), None).unwrap();
        assert_eq!(fs::read_to_string(&raw).unwrap(), "دست نخورده");
        assert_eq!(
            fs::read_to_string(dir.path().join("README.md")).unwrap(),
            "x"
        );
        let mut names: Vec<String> = fs::read_dir(dir.path().join(ROOT))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| !FOLDERS.contains(&n.as_str()))
            .collect();
        names.sort();
        assert_eq!(names, vec![CANVAS_FILE.to_string()]);
    }

    #[test]
    fn unknown_fields_survive_a_round_trip() {
        let text = r#"{"nodes":[{"id":"a","type":"text","x":1,"y":2,"width":3,"height":4,"text":"t","styleAttributes":{"shape":"pill"}}],"edges":[],"metadata":{"v":"1.0"}}"#;
        let canvas = parse(text).unwrap();
        let out = to_text(&canvas).unwrap();
        let value: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["metadata"]["v"], "1.0");
        assert_eq!(value["nodes"][0]["styleAttributes"]["shape"], "pill");
    }

    #[test]
    fn invalid_boards_are_rejected_and_left_untouched() {
        let mut bad = board();
        bad.edges[0].to_node = "missing".into();
        assert!(matches!(validate(&bad), Err(CanvasError::Invalid(_))));
        let mut dup = board();
        dup.nodes[1].id = "a".into();
        assert!(validate(&dup).is_err());
        let dir = project();
        let path = dir.path().join(relative_path());
        fs::write(&path, "not json").unwrap();
        let doc = load(dir.path()).unwrap();
        assert_eq!(doc.state, CanvasState::Invalid);
        assert_eq!(fs::read_to_string(&path).unwrap(), "not json");
    }

    #[cfg(unix)]
    #[test]
    fn links_are_never_followed() {
        let dir = project();
        let outside = tempfile::tempdir().unwrap();
        let secret = outside.path().join("x.canvas");
        fs::write(&secret, "{}").unwrap();
        std::os::unix::fs::symlink(&secret, dir.path().join(relative_path())).unwrap();
        assert_eq!(load(dir.path()).unwrap().state, CanvasState::Blocked);
        assert_eq!(
            save(dir.path(), &board(), None).unwrap_err(),
            CanvasError::Blocked
        );
        assert_eq!(fs::read_to_string(&secret).unwrap(), "{}");
    }

    #[test]
    fn images_are_copied_under_a_free_name() {
        let dir = project();
        let src = tempfile::tempdir().unwrap();
        let image = src.path().join("گلخانه.png");
        fs::write(&image, [137, 80, 78, 71]).unwrap();
        let first = import_image(dir.path(), &image).unwrap();
        let second = import_image(dir.path(), &image).unwrap();
        assert_eq!(first, format!("{ROOT}/{IMAGES_FOLDER}/گلخانه.png"));
        assert_eq!(second, format!("{ROOT}/{IMAGES_FOLDER}/گلخانه (2).png"));
        let (bytes, ext) = read_image(dir.path(), &first).unwrap();
        assert_eq!(bytes, vec![137, 80, 78, 71]);
        assert_eq!(ext, "png");
        let svg = src.path().join("x.svg");
        fs::write(&svg, "<svg/>").unwrap();
        assert_eq!(
            import_image(dir.path(), &svg).unwrap_err(),
            CanvasError::Unsupported
        );
    }

    #[test]
    fn attached_resources_and_notes_are_checked() {
        let ok = r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":3,"height":4,"text":"t","coresmartResources":["ایده‌پردازی/الهامات و منابع/a.pdf"]}],"edges":[],"coresmartResourceNotes":{"ایده‌پردازی/الهامات و منابع/a.pdf":"یادداشت"}}"#;
        assert!(parse(ok).is_ok());
        let outside = ok.replace("ایده‌پردازی/الهامات و منابع/a.pdf\"]", "../etc/passwd\"]");
        assert!(parse(&outside).is_err());
        let not_list = r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":3,"height":4,"text":"t","coresmartResources":"x"}],"edges":[]}"#;
        assert!(parse(not_list).is_err());
        let bad_note = r#"{"nodes":[],"edges":[],"coresmartResourceNotes":{"/etc/x":"n"}}"#;
        assert!(parse(bad_note).is_err());
    }

    #[test]
    fn image_paths_must_stay_inside_the_ideation_folder() {
        assert!(safe_ideation_path("ایده‌پردازی/الهامات و منابع/a.png"));
        assert!(!safe_ideation_path("ایده‌پردازی/../README.png"));
        assert!(!safe_ideation_path("/etc/a.png"));
        assert!(!safe_ideation_path("other/a.png"));
        assert!(!safe_ideation_path("ایده‌پردازی"));
        let dir = project();
        assert_eq!(
            read_image(dir.path(), "ایده‌پردازی/../x.png").unwrap_err(),
            CanvasError::Unsupported
        );
    }
}
