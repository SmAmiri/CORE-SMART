//! External board profiles: saved manifests with additive table fingerprints.
//!
//! One format only: `CORE-SMART Data/manifests/<workspace-hash>.toml`, the same
//! schema as an in-project `coresmart.toml`, with one optional `[bindings.<id>.fingerprint]`
//! section per table binding. Old saved manifests without a fingerprint still
//! load. Everything here lives in application data; an opened project is never
//! written (ADR-0006, ADR-0026).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{Error, Result};
use crate::manifest::{Binding, Manifest, Project, SUPPORTED_SCHEMA};
use crate::paths::ensure_entity_path;
use crate::proposal::sha256_hex;
use crate::table::parse_all;
use crate::unicode::{find_path, nfc};

/// Sub-folder of application data holding saved manifests.
pub const PROFILES_DIR: &str = "manifests";
pub const FINGERPRINT_KEY: &str = "fingerprint";

/// The single canonical workspace identity: SHA-256 of the canonical root path.
///
/// Proposals, audit, the full-text index, recent workspaces and saved profiles
/// all derive their identity from this one function. The path itself is never
/// stored or shown.
pub fn workspace_id(root: &Path) -> Result<String> {
    let canonical = root
        .canonicalize()
        .map_err(|source| Error::WorkspaceCanonicalize(root.display().to_string(), source))?;
    Ok(sha256_hex(canonical.as_os_str().as_encoded_bytes()))
}

/// Path of the saved manifest for `root`, entirely inside `data_dir`.
pub fn profile_path(data_dir: &Path, root: &Path) -> Result<PathBuf> {
    Ok(data_dir
        .join(PROFILES_DIR)
        .join(format!("{}.toml", workspace_id(root)?)))
}

/// NFC-normalised identity of one table inside one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableFingerprint {
    pub relative: String,
    pub ordinal: usize,
    pub headers: Vec<String>,
}

impl TableFingerprint {
    /// Read the additive fingerprint section of a binding, if present.
    pub fn from_binding(binding: &Binding) -> Option<Self> {
        let value = binding.extra.get(FINGERPRINT_KEY)?;
        let relative = value.get("relative")?.as_str()?.to_string();
        let ordinal = value.get("ordinal")?.as_integer()? as usize;
        let headers = value
            .get("headers")?
            .as_array()?
            .iter()
            .filter_map(|item| item.as_str())
            .map(nfc)
            .collect();
        if relative.is_empty() {
            return None;
        }
        Some(Self {
            relative,
            ordinal,
            headers,
        })
    }

    fn to_toml(&self) -> toml::Value {
        let mut table = toml::map::Map::new();
        table.insert(
            "relative".to_string(),
            toml::Value::String(self.relative.clone()),
        );
        table.insert(
            "ordinal".to_string(),
            toml::Value::Integer(self.ordinal as i64),
        );
        table.insert(
            "headers".to_string(),
            toml::Value::Array(
                self.headers
                    .iter()
                    .map(|header| toml::Value::String(header.clone()))
                    .collect(),
            ),
        );
        toml::Value::Table(table)
    }

    /// Recompute the identity from the opened project. No writes.
    pub fn check(&self, root: &Path) -> Result<FingerprintState> {
        ensure_entity_path("profile", &self.relative)?;
        let declared = find_path(root, &self.relative).unwrap_or_else(|| root.join(&self.relative));
        let canonical = root
            .canonicalize()
            .map_err(|source| Error::WorkspaceCanonicalize(root.display().to_string(), source))?;
        let target = match declared.canonicalize() {
            Ok(path) if path.starts_with(&canonical) && path.is_file() => path,
            _ => return Ok(FingerprintState::Stale),
        };
        let text = match fs::read_to_string(&target) {
            Ok(text) => text,
            Err(_) => return Ok(FingerprintState::Stale),
        };
        let tables = parse_all(&text);
        let matches: Vec<_> = tables
            .iter()
            .enumerate()
            .filter(|(index, table)| {
                *index == self.ordinal
                    && table
                        .header
                        .iter()
                        .map(|cell| nfc(cell))
                        .collect::<Vec<_>>()
                        == self.headers
            })
            .collect();
        match matches.len() {
            1 => Ok(FingerprintState::Valid),
            0 => Ok(FingerprintState::Stale),
            _ => Ok(FingerprintState::Ambiguous),
        }
    }
}

/// NFC-normalised identity of one front-matter key across a file set.
///
/// The fingerprint records the mapped key, the human's optional glob and the
/// sorted relative files that matched it; it never stores file content
/// (ADR-0027 clause 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontMatterFingerprint {
    pub key: String,
    pub glob: Option<String>,
    pub files: Vec<String>,
}

impl FrontMatterFingerprint {
    /// Read the additive fingerprint section of a front-matter binding.
    pub fn from_binding(binding: &Binding) -> Option<Self> {
        let value = binding.extra.get(FINGERPRINT_KEY)?;
        let key = nfc(value.get("key")?.as_str()?);
        if key.is_empty() {
            return None;
        }
        let glob = value
            .get("glob")
            .and_then(|item| item.as_str())
            .map(str::to_string);
        let files: Vec<String> = value
            .get("files")?
            .as_array()?
            .iter()
            .filter_map(|item| item.as_str())
            .map(str::to_string)
            .collect();
        if files.is_empty() {
            return None;
        }
        Some(Self { key, glob, files })
    }

    fn to_toml(&self) -> toml::Value {
        let mut table = toml::map::Map::new();
        table.insert("key".to_string(), toml::Value::String(self.key.clone()));
        if let Some(glob) = &self.glob {
            table.insert("glob".to_string(), toml::Value::String(glob.clone()));
        }
        table.insert(
            "files".to_string(),
            toml::Value::Array(
                self.files
                    .iter()
                    .map(|file| toml::Value::String(file.clone()))
                    .collect(),
            ),
        );
        toml::Value::Table(table)
    }

    /// Recompute the identity from the opened project. No writes.
    pub fn check(&self, root: &Path) -> Result<FingerprintState> {
        let canonical = root
            .canonicalize()
            .map_err(|source| Error::WorkspaceCanonicalize(root.display().to_string(), source))?;
        for relative in &self.files {
            ensure_entity_path("profile", relative)?;
            let declared = find_path(root, relative).unwrap_or_else(|| root.join(relative));
            let target = match declared.canonicalize() {
                Ok(path) if path.starts_with(&canonical) && path.is_file() => path,
                _ => return Ok(FingerprintState::Stale),
            };
            let text = match fs::read_to_string(&target) {
                Ok(text) => text,
                Err(_) => return Ok(FingerprintState::Stale),
            };
            match crate::frontmatter::key_lines(&text, &self.key) {
                Ok(lines) if lines.len() == 1 => {}
                Ok(lines) if lines.len() > 1 => return Ok(FingerprintState::Ambiguous),
                _ => return Ok(FingerprintState::Stale),
            }
        }
        if let Some(pattern) = &self.glob {
            let matched = expand_glob(root, pattern)?;
            if carrying_files(root, &matched, &self.key)? != self.files {
                return Ok(FingerprintState::Stale);
            }
        }
        Ok(FingerprintState::Valid)
    }
}

/// Keep only files whose opening block has at least one top-level `key`.
/// Unreadable or unclosed files are excluded and reported by the board.
fn carrying_files(root: &Path, relatives: &[String], key: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for relative in relatives {
        ensure_entity_path("profile", relative)?;
        let declared = find_path(root, relative).unwrap_or_else(|| root.join(relative));
        let Ok(text) = fs::read_to_string(&declared) else {
            continue;
        };
        if let Ok(lines) = crate::frontmatter::key_lines(&text, key) {
            if !lines.is_empty() {
                out.push(relative.clone());
            }
        }
    }
    Ok(out)
}

/// Expand a workspace-relative glob to sorted, relative regular files.
///
/// Symlinks and paths outside the opened root are skipped; nothing is written.
pub fn expand_glob(root: &Path, pattern: &str) -> Result<Vec<String>> {
    ensure_entity_path("profile", pattern)?;
    let canonical = root
        .canonicalize()
        .map_err(|source| Error::WorkspaceCanonicalize(root.display().to_string(), source))?;
    let full = root.join(pattern).to_string_lossy().into_owned();
    let options = glob::MatchOptions {
        case_sensitive: true,
        require_literal_separator: true,
        require_literal_leading_dot: false,
    };
    let paths = glob::glob_with(&full, options).map_err(|err| Error::InvalidGlob {
        id: "profile".to_string(),
        pattern: pattern.to_string(),
        reason: err.to_string(),
    })?;
    let mut out = Vec::new();
    for item in paths {
        let path = item.map_err(|err| Error::GlobWalk {
            id: "profile".to_string(),
            reason: err.to_string(),
        })?;
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            continue;
        }
        let Ok(real) = path.canonicalize() else {
            continue;
        };
        if !real.starts_with(&canonical) {
            continue;
        }
        let relative = real
            .strip_prefix(&canonical)
            .unwrap_or(&real)
            .to_string_lossy()
            .replace(char::from(92u8), "/");
        out.push(relative);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FingerprintState {
    Valid,
    Stale,
    Ambiguous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceSource {
    Project,
    Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileState {
    None,
    Shadowed,
    Active,
    Stale,
    Ambiguous,
}

/// The manifest actually in force plus where it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolution {
    pub manifest: Manifest,
    pub source: WorkspaceSource,
    pub state: ProfileState,
}

impl Resolution {
    /// Refuse a stale or ambiguous external profile on the write path.
    pub fn writable(&self) -> Result<()> {
        match self.state {
            ProfileState::Stale => Err(Error::ProfileStale(
                "file, table or headers changed".to_string(),
            )),
            ProfileState::Ambiguous => Err(Error::ProfileAmbiguous(
                "more than one table matches".to_string(),
            )),
            _ => Ok(()),
        }
    }
}

/// A human-made table and column selection for a manifest-free folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardProfileSelection {
    pub relative: String,
    pub line: usize,
    pub status_header: String,
    pub title_header: String,
    pub id_header: Option<String>,
}

fn validate_header(table: &crate::table::ParsedTable, header: &str, code: &str) -> Result<usize> {
    let positions: Vec<usize> = table
        .header
        .iter()
        .enumerate()
        .filter_map(|(index, cell)| (nfc(cell) == nfc(header)).then_some(index))
        .collect();
    match positions.len() {
        1 => Ok(positions[0]),
        0 => Err(Error::TargetRegionNotFound(format!("header `{header}`"))),
        _ => Err(Error::AmbiguousStatusMapping {
            header: code.to_string(),
        }),
    }
}

/// Build a saved-manifest text from a human selection; never writes the project.
pub fn manifest_from_selection(root: &Path, selection: &BoardProfileSelection) -> Result<Manifest> {
    ensure_entity_path("profile", &selection.relative)?;
    let declared =
        find_path(root, &selection.relative).unwrap_or_else(|| root.join(&selection.relative));
    let text = fs::read_to_string(&declared).map_err(|source| Error::EntryRead {
        path: selection.relative.clone(),
        source,
    })?;
    let tables = parse_all(&text);
    let (ordinal, table) = tables
        .into_iter()
        .enumerate()
        .find(|(_, table)| table.line == selection.line)
        .ok_or_else(|| Error::TableNotFound {
            path: selection.relative.clone(),
            line: selection.line,
        })?;
    validate_header(&table, &selection.status_header, "status")?;
    validate_header(&table, &selection.title_header, "title")?;
    if let Some(id) = &selection.id_header {
        validate_header(&table, id, "id")?;
    }
    let mut columns = BTreeMap::new();
    columns.insert("status".to_string(), selection.status_header.clone());
    columns.insert("title".to_string(), selection.title_header.clone());
    if let Some(id) = &selection.id_header {
        columns.insert("id".to_string(), id.clone());
    }
    let fingerprint = TableFingerprint {
        relative: selection.relative.clone(),
        ordinal,
        headers: table.header.iter().map(|cell| nfc(cell)).collect(),
    };
    let mut extra = BTreeMap::new();
    extra.insert(FINGERPRINT_KEY.to_string(), fingerprint.to_toml());
    let binding = Binding {
        kind: "table".to_string(),
        file: Some(selection.relative.clone()),
        path: None,
        glob: None,
        label: None,
        match_: None,
        heading: None,
        level: None,
        columns: Some(columns),
        append: None,
        index: Some(ordinal),
        view: None,
        keys: None,
        extra,
    };
    let manifest = Manifest {
        schema: SUPPORTED_SCHEMA.to_string(),
        project: Project {
            id: None,
            name: "Profile".to_string(),
            lang: "en".to_string(),
            root: ".".to_string(),
        },
        packs: Vec::new(),
        bindings: BTreeMap::from([("board".to_string(), binding)]),
        extra: BTreeMap::new(),
    };
    manifest.validate()?;
    Ok(manifest)
}

/// A human-made front-matter key and file-scope selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontMatterProfileSelection {
    pub key: String,
    pub glob: Option<String>,
    pub title_key: Option<String>,
}

/// Build a saved-manifest text from a front-matter selection; never writes the
/// project. The default scope is every Markdown file under the root.
pub fn manifest_from_frontmatter_selection(
    root: &Path,
    selection: &FrontMatterProfileSelection,
) -> Result<Manifest> {
    let key = nfc(selection.key.trim());
    if key.is_empty() {
        return Err(Error::TargetRegionNotFound("front-matter key".to_string()));
    }
    let glob = selection
        .glob
        .clone()
        .unwrap_or_else(|| "**/*.md".to_string());
    let matched = expand_glob(root, &glob)?;
    if matched.is_empty() {
        return Err(Error::TargetRegionNotFound(format!(
            "files for glob `{glob}`"
        )));
    }
    // Only files that carry the key belong to the board; files without it are
    // outside the scope and must not make the saved profile stale later.
    let files = carrying_files(root, &matched, &key)?;
    if files.is_empty() {
        return Err(Error::TargetRegionNotFound(format!(
            "front-matter key `{key}`"
        )));
    }
    let mut columns = BTreeMap::new();
    columns.insert("status".to_string(), key.clone());
    if let Some(title) = &selection.title_key {
        columns.insert("title".to_string(), title.clone());
    }
    let fingerprint = FrontMatterFingerprint {
        key,
        glob: Some(glob.clone()),
        files,
    };
    let mut extra = BTreeMap::new();
    extra.insert(FINGERPRINT_KEY.to_string(), fingerprint.to_toml());
    let binding = Binding {
        kind: "frontmatter".to_string(),
        file: None,
        path: Some(".".to_string()),
        glob: Some(glob),
        label: None,
        match_: None,
        heading: None,
        level: None,
        columns: Some(columns),
        append: None,
        index: None,
        view: None,
        keys: None,
        extra,
    };
    let manifest = Manifest {
        schema: SUPPORTED_SCHEMA.to_string(),
        project: Project {
            id: None,
            name: "Profile".to_string(),
            lang: "en".to_string(),
            root: ".".to_string(),
        },
        packs: Vec::new(),
        bindings: BTreeMap::from([("board-frontmatter".to_string(), binding)]),
        extra: BTreeMap::new(),
    };
    manifest.validate()?;
    Ok(manifest)
}

/// Merge one selected binding into the saved profile instead of replacing it.
///
/// Table and front-matter selections therefore coexist in one saved manifest;
/// each selection replaces only its own binding id.
pub fn merge_saved(root: &Path, data_dir: &Path, addition: Manifest) -> Result<Manifest> {
    let mut manifest = match load_saved(root, data_dir)? {
        Some(existing) => existing,
        None => Manifest {
            schema: SUPPORTED_SCHEMA.to_string(),
            project: Project {
                id: None,
                name: "Profile".to_string(),
                lang: "en".to_string(),
                root: ".".to_string(),
            },
            packs: Vec::new(),
            bindings: BTreeMap::new(),
            extra: BTreeMap::new(),
        },
    };
    for (id, binding) in addition.bindings {
        manifest.bindings.insert(id, binding);
    }
    manifest.validate()?;
    Ok(manifest)
}

/// Serialise a profile manifest; the on-disk format is the manifest schema.
pub fn to_text(manifest: &Manifest) -> Result<String> {
    toml::to_string_pretty(manifest).map_err(|source| Error::ProfileEncode(source.to_string()))
}

/// Read the saved manifest for `root`, if any. Old files without fingerprints decode.
pub fn load_saved(root: &Path, data_dir: &Path) -> Result<Option<Manifest>> {
    let path = profile_path(data_dir, root)?;
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(Error::ProfileIo(path.display().to_string(), source)),
    };
    let manifest: Manifest =
        toml::from_str(&text).map_err(|source| Error::ProfileDecode(source.to_string()))?;
    manifest.validate()?;
    Ok(Some(manifest))
}

/// Write or update a profile; only application data is touched.
pub fn save(root: &Path, data_dir: &Path, text: &str) -> Result<()> {
    let candidate: Manifest =
        toml::from_str(text).map_err(|source| Error::ProfileDecode(source.to_string()))?;
    candidate.validate()?;
    let path = profile_path(data_dir, root)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|source| Error::ProfileIo(parent.display().to_string(), source))?;
    }
    fs::write(&path, text).map_err(|source| Error::ProfileIo(path.display().to_string(), source))
}

/// Disable without deleting: keeps the file but makes the board unavailable.
pub fn disable(root: &Path, data_dir: &Path) -> Result<()> {
    let path = profile_path(data_dir, root)?;
    if path.exists() {
        let disabled = path.with_extension("disabled");
        fs::rename(&path, &disabled)
            .map_err(|source| Error::ProfileIo(disabled.display().to_string(), source))?;
    }
    Ok(())
}

/// Delete only the profile; proposals and audit are never removed.
pub fn delete(root: &Path, data_dir: &Path) -> Result<()> {
    let path = profile_path(data_dir, root)?;
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(Error::ProfileIo(path.display().to_string(), source)),
    }
}

/// Load the manifest in force: an in-project manifest always wins.
pub fn try_resolve(root: &Path, data_dir: &Path) -> Result<Option<Resolution>> {
    if let Some(manifest) = Manifest::try_load(root)? {
        let shadowed = profile_path(data_dir, root)?.is_file();
        return Ok(Some(Resolution {
            manifest,
            source: WorkspaceSource::Project,
            state: if shadowed {
                ProfileState::Shadowed
            } else {
                ProfileState::None
            },
        }));
    }
    let mut manifest = match load_saved(root, data_dir)? {
        Some(manifest) => manifest,
        None => return Ok(None),
    };
    let mut state = ProfileState::Active;
    for binding in manifest.bindings.values_mut() {
        let check = if let Some(fingerprint) = TableFingerprint::from_binding(binding) {
            Some(fingerprint.check(root)?)
        } else if let Some(fingerprint) = FrontMatterFingerprint::from_binding(binding) {
            Some(fingerprint.check(root)?)
        } else {
            None
        };
        if let Some(check) = check {
            state = match (state, check) {
                (ProfileState::Ambiguous, _) | (_, FingerprintState::Ambiguous) => {
                    ProfileState::Ambiguous
                }
                (_, FingerprintState::Stale) => ProfileState::Stale,
                (current, FingerprintState::Valid) => current,
            };
            // The fingerprint is profile metadata, not an unchecked binding key.
            binding.extra.remove(FINGERPRINT_KEY);
        }
    }
    Ok(Some(Resolution {
        manifest,
        source: WorkspaceSource::Profile,
        state,
    }))
}

/// Like `try_resolve`, but an error when no manifest or profile exists.
pub fn resolve(root: &Path, data_dir: &Path) -> Result<Resolution> {
    try_resolve(root, data_dir)?.ok_or(Error::ManifestNotFound(
        "coresmart.toml or saved profile".to_string(),
    ))
}

/// Convenience for callers that need only the manifest in force.
pub fn manifest(root: &Path, data_dir: &Path) -> Result<Manifest> {
    Ok(resolve(root, data_dir)?.manifest)
}

/// Render the canonical binding id used by a profile board.
pub const BOARD_BINDING: &str = "board";

/// Marker struct used by serialisation tests; no behaviour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileSummary {
    pub hash: String,
    pub source: &'static str,
    pub state: &'static str,
}
