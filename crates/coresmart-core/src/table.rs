//! Read-only Markdown table parsing shared by the board and onboarding views.

use sha2::{Digest, Sha256};

/// One table found in a Markdown file, with its 1-based header line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTable {
    pub line: usize,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn split_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_start_matches('|').trim_end_matches('|');
    trimmed
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn is_separator(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|')
        && trimmed.ends_with('|')
        && trimmed.contains('-')
        && trimmed
            .chars()
            .all(|value| matches!(value, '|' | '-' | ':' | ' ' | '\t'))
}

/// Parse every well-formed pipe table in the text, in document order.
pub fn parse_all(text: &str) -> Vec<ParsedTable> {
    let lines: Vec<&str> = text.lines().collect();
    let mut tables = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if !lines[index].trim_start().starts_with('|')
            || index + 1 >= lines.len()
            || !is_separator(lines[index + 1])
        {
            index += 1;
            continue;
        }
        let header = split_cells(lines[index]);
        if header.is_empty() || header.iter().all(|cell| cell.is_empty()) {
            index += 2;
            continue;
        }
        let mut rows = Vec::new();
        let mut cursor = index + 2;
        while cursor < lines.len() && lines[cursor].trim_start().starts_with('|') {
            rows.push(split_cells(lines[cursor]));
            cursor += 1;
        }
        tables.push(ParsedTable {
            line: index + 1,
            header,
            rows,
        });
        index = cursor;
    }
    tables
}

/// Parse the first well-formed pipe table in the text.
pub fn parse_first(text: &str) -> Option<ParsedTable> {
    parse_all(text).into_iter().next()
}

/// SHA-256 of one raw table row, excluding its line ending.
///
/// The hash covers the exact row bytes between pipes, including table spacing
/// and Unicode, so reordering rows never changes a row's identity.
pub fn row_hash(line: &str) -> String {
    let bare = line.strip_suffix('\n').unwrap_or(line);
    let bare = bare.strip_suffix('\r').unwrap_or(bare);
    hex::encode(Sha256::digest(bare.as_bytes()))
}

/// Replace the content of one cell in a raw Markdown row.
///
/// Every byte outside the cell, including spacing, pipes and the line ending,
/// is left untouched. `cell` is zero-based and counts cells, not pipes.
pub fn replace_cell(line: &str, cell: usize, value: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let pipes: Vec<usize> = bytes
        .iter()
        .enumerate()
        .filter_map(|(index, byte)| (*byte == b'|').then_some(index))
        .collect();
    if cell + 1 >= pipes.len() {
        return None;
    }
    let start = pipes[cell] + 1;
    let end = pipes[cell + 1];
    if start > end {
        return None;
    }
    let mut from = start;
    while from < end && bytes[from].is_ascii_whitespace() {
        from += 1;
    }
    let mut to = end;
    while to > from && bytes[to - 1].is_ascii_whitespace() {
        to -= 1;
    }
    let mut out = String::with_capacity(line.len() + value.len());
    out.push_str(&line[..from]);
    out.push_str(value);
    out.push_str(&line[to..]);
    Some(out)
}
