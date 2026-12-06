//! Read-only parser for the small YAML front matter subset used in v1.
//!
//! A Markdown file may start with a block delimited by --- lines. Only
//! top-level key/value scalars are exposed: plain scalars and quoted strings.
//! Comments, blank lines, nested maps and lists are ignored. Missing front
//! matter is not an error; an unclosed opening delimiter is.

use std::collections::BTreeMap;

use crate::error::{Error, Result};
use crate::proposal::sha256_hex;
use crate::unicode::nfc;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrontMatter {
    pub values: BTreeMap<String, String>,
}

impl FrontMatter {
    /// Return the scalar stored under a key, if present.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }
}

/// Parse the front matter block at the start of text.
pub fn parse(text: &str) -> Result<FrontMatter> {
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return Ok(FrontMatter::default());
    };
    if first.trim_end_matches('\r').trim() != "---" {
        return Ok(FrontMatter::default());
    }

    let mut values = BTreeMap::new();
    for raw in lines {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "..." {
            return Ok(FrontMatter { values });
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty() || value.is_empty() {
            continue;
        }
        values.insert(key.to_string(), unquote(value).to_string());
    }
    Err(Error::UnclosedFrontMatter)
}

fn unquote(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

/// List every top-level key of the opening block, NFC-normalised, in order.
///
/// Used by read-only discovery; an unclosed block is an error.
pub fn keys(text: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return Ok(out);
    };
    if first.trim_end_matches('\r').trim() != "---" {
        return Ok(out);
    }
    for raw in lines {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "..." {
            return Ok(out);
        }
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || line.starts_with(' ')
            || line.starts_with('\t')
        {
            continue;
        }
        if let Some(colon) = line.find(':') {
            let key = line[..colon].trim();
            if !key.is_empty() {
                out.push(nfc(key));
            }
        }
    }
    Err(Error::UnclosedFrontMatter)
}

/// One top-level `key: value` line inside the opening front-matter block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyLine {
    /// Zero-based line number in the file.
    pub index: usize,
    /// Key exactly as written.
    pub key: String,
    /// Unquoted scalar value.
    pub value: String,
    /// SHA-256 of the exact line without its line ending.
    pub line_hash: String,
    /// Byte offset of the scalar content inside the line (inside quotes).
    pub scalar_start: usize,
    /// Byte offset one past the scalar content.
    pub scalar_end: usize,
    /// Quote byte around the scalar, when quoted.
    pub quote: Option<u8>,
}

fn is_comment_start(bytes: &[u8], index: usize) -> bool {
    bytes[index] == b'#' && (index == 0 || bytes[index - 1].is_ascii_whitespace())
}

/// Locate every top-level occurrence of `key` in the opening block.
///
/// Matching is exact after NFC and trim; an unclosed block is an error. Callers
/// treat zero or several results as ambiguous, never as a guess.
pub fn key_lines(text: &str, key: &str) -> Result<Vec<KeyLine>> {
    let wanted = nfc(key.trim());
    let mut found = Vec::new();
    let mut lines = text.lines().enumerate();
    let Some((_, first)) = lines.next() else {
        return Ok(found);
    };
    if first.trim_end_matches('\r').trim() != "---" {
        return Ok(found);
    }
    let mut open = false;
    for (index, raw) in lines {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "..." {
            return Ok(found);
        }
        open = true;
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || line.starts_with(' ')
            || line.starts_with('\t')
        {
            continue;
        }
        let Some(colon) = line.find(':') else {
            continue;
        };
        if nfc(line[..colon].trim()) != wanted {
            continue;
        }
        let bytes = line.as_bytes();
        let mut start = colon + 1;
        while start < bytes.len() && bytes[start].is_ascii_whitespace() {
            start += 1;
        }
        let mut end = bytes.len();
        while end > start && bytes[end - 1].is_ascii_whitespace() {
            end -= 1;
        }
        let mut quote = None;
        if start < end && (bytes[start] == b'"' || bytes[start] == b'\'') {
            quote = Some(bytes[start]);
            let closing = bytes[start + 1..end]
                .iter()
                .position(|byte| *byte == bytes[start])
                .map(|offset| start + 1 + offset);
            match closing {
                Some(close) => {
                    start += 1;
                    end = close;
                }
                None => continue,
            }
        } else {
            if let Some(comment) = (start..end).find(|position| is_comment_start(bytes, *position))
            {
                end = comment;
                while end > start && bytes[end - 1].is_ascii_whitespace() {
                    end -= 1;
                }
            }
        }
        let value = line[start..end].to_string();
        found.push(KeyLine {
            index,
            key: line[..colon].trim().to_string(),
            value,
            line_hash: sha256_hex(line.as_bytes()),
            scalar_start: start,
            scalar_end: end,
            quote,
        });
    }
    if open {
        return Err(Error::UnclosedFrontMatter);
    }
    Ok(found)
}

/// Replace one scalar with `value`, keeping quotes, comment, spacing and EOL.
///
/// Returns `None` when the value cannot be written safely in the line's style:
/// a line break anywhere, or the active quote character inside a quoted value.
pub fn replace_scalar(line: &str, found: &KeyLine, value: &str) -> Option<String> {
    if value.contains('\n') || value.contains('\r') {
        return None;
    }
    if let Some(quote) = found.quote {
        if value.as_bytes().contains(&quote) {
            return None;
        }
    }
    let mut out = String::with_capacity(line.len() + value.len());
    out.push_str(&line[..found.scalar_start]);
    out.push_str(value);
    out.push_str(&line[found.scalar_end..]);
    Some(out)
}
