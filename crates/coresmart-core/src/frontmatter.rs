//! Read-only parser for the small YAML front matter subset used in v1.
//!
//! A Markdown file may start with a block delimited by --- lines. Only
//! top-level key/value scalars are exposed: plain scalars and quoted strings.
//! Comments, blank lines, nested maps and lists are ignored. Missing front
//! matter is not an error; an unclosed opening delimiter is.

use std::collections::BTreeMap;

use crate::error::{Error, Result};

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
