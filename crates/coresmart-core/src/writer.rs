//! Hash-checked, atomic writes into an existing workspace file.
//! The target is read and hashed first; a mismatched base hash means the
//! file changed after the proposal was made, so nothing is written
//! (ADR-0014). A successful write replaces the file through a temporary file
//! and `rename`, preserving its permissions and every byte outside the edit
//! region.

use std::fs::{self, OpenOptions, Permissions};
use std::io::Write;
use std::path::Path;

use crate::error::{Error, Result};
use crate::paths;
use crate::proposal::{new_id, sha256_hex};

/// How a `field` binding matches its label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldMatch {
    Exact,
    Prefix,
}

/// The single region of a file that an approved proposal may change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Replace the value on a `Label: value` line.
    Field {
        label: String,
        value: String,
        match_mode: FieldMatch,
    },
    /// Append one Markdown table row after the last row of the first table.
    AppendRow { row: String },
}

/// Apply `edit` to `relative` under `root` after verifying `base_hash`.
/// Nothing in the workspace changes when the hash is stale or the edit
/// region cannot be found.
pub fn apply(root: &Path, relative: &str, base_hash: &str, edit: &Edit) -> Result<()> {
    if paths::ensure_entity_path("write target", relative).is_err() {
        return Err(Error::WriteTargetEscape(relative.to_string()));
    }

    let canonical_root = root
        .canonicalize()
        .map_err(|source| Error::WriteIo(root.display().to_string(), source))?;
    let declared = crate::unicode::find_path(root, relative).unwrap_or_else(|| root.join(relative));
    let target = declared
        .canonicalize()
        .map_err(|source| Error::WriteIo(declared.display().to_string(), source))?;
    if target == canonical_root || !target.starts_with(&canonical_root) {
        return Err(Error::WriteTargetEscape(relative.to_string()));
    }

    let bytes =
        fs::read(&target).map_err(|source| Error::WriteIo(target.display().to_string(), source))?;
    let current = sha256_hex(&bytes);
    if current != base_hash {
        return Err(Error::StaleHash {
            expected: base_hash.to_string(),
            actual: current,
        });
    }

    let text =
        std::str::from_utf8(&bytes).map_err(|_| Error::TargetNotUtf8(relative.to_string()))?;
    let updated = render(text, edit)?;
    let permissions = fs::metadata(&target)
        .map_err(|source| Error::WriteIo(target.display().to_string(), source))?
        .permissions();

    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("target");
    let temp = target.with_file_name(format!(".{name}.{}.tmp", new_id()));
    let result = write_and_replace(&temp, &target, &updated, permissions);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn write_and_replace(
    temp: &Path,
    target: &Path,
    content: &str,
    permissions: Permissions,
) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp)
        .map_err(|source| Error::WriteIo(temp.display().to_string(), source))?;
    file.write_all(content.as_bytes())
        .map_err(|source| Error::WriteIo(temp.display().to_string(), source))?;
    file.sync_all()
        .map_err(|source| Error::WriteIo(temp.display().to_string(), source))?;
    drop(file);
    fs::set_permissions(temp, permissions)
        .map_err(|source| Error::WriteIo(temp.display().to_string(), source))?;
    fs::rename(temp, target).map_err(|source| Error::WriteIo(target.display().to_string(), source))
}

fn render(text: &str, edit: &Edit) -> Result<String> {
    match edit {
        Edit::Field {
            label,
            value,
            match_mode,
        } => render_field(text, label, value, *match_mode),
        Edit::AppendRow { row } => render_row(text, row),
    }
}

fn split_ending(segment: &str) -> (&str, &str, &str) {
    let (body, ending) = match segment.strip_suffix('\n') {
        Some(body) => (body, "\n"),
        None => (segment, ""),
    };
    let bare = body.strip_suffix('\r').unwrap_or(body);
    let carriage = if bare.len() == body.len() { "" } else { "\r" };
    (bare, carriage, ending)
}

fn matches_label(line: &str, label: &str, match_mode: FieldMatch) -> bool {
    let Some((left, _)) = line.split_once(':') else {
        return false;
    };
    let left = left.trim();
    match match_mode {
        FieldMatch::Exact => left == label,
        FieldMatch::Prefix => left.starts_with(label),
    }
}

fn render_field(text: &str, label: &str, value: &str, match_mode: FieldMatch) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    for segment in text.split_inclusive('\n') {
        let (bare, carriage, ending) = split_ending(segment);
        if !changed && matches_label(bare, label, match_mode) {
            if let Some(colon) = bare.find(':') {
                let prefix = &bare[..=colon];
                let rest = &bare[colon + 1..];
                let spaces = rest.len() - rest.trim_start().len();
                out.push_str(prefix);
                out.push_str(&rest[..spaces]);
                out.push_str(value);
                out.push_str(carriage);
                out.push_str(ending);
                changed = true;
                continue;
            }
        }
        out.push_str(segment);
    }
    if !changed {
        return Err(Error::TargetRegionNotFound(format!("field `{label}`")));
    }
    Ok(out)
}

fn is_separator(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('|')
        && line.ends_with('|')
        && line.contains('-')
        && line
            .chars()
            .all(|char| matches!(char, '|' | '-' | ':' | ' ' | '\t'))
}

fn render_row(text: &str, row: &str) -> Result<String> {
    let segments: Vec<&str> = text.split_inclusive('\n').collect();
    let separator = segments
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, segment)| {
            let (bare, _, _) = split_ending(segment);
            bare.trim_start().starts_with('|') && is_separator(bare)
        })
        .map(|(index, _)| index)
        .ok_or_else(|| Error::TargetRegionNotFound("markdown table".to_string()))?;

    let mut last_row = separator;
    while last_row + 1 < segments.len() {
        let (bare, _, _) = split_ending(segments[last_row + 1]);
        if bare.trim_start().starts_with('|') {
            last_row += 1;
        } else {
            break;
        }
    }

    let (_, carriage, ending) = split_ending(segments[separator]);
    let line_ending = if ending.is_empty() { "\n" } else { ending };
    let mut out = String::with_capacity(text.len() + row.len() + 2);
    for (index, segment) in segments.iter().enumerate() {
        out.push_str(segment);
        if index == last_row {
            if !segment.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(row);
            out.push_str(carriage);
            out.push_str(line_ending);
        }
    }
    Ok(out)
}
