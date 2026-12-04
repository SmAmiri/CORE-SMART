//! Markdown extraction into section-scoped search documents (ADR-0023 decision 4).
//!
//! Every document keeps a one-based line range so a hit can point back to the
//! exact place in the project file. Front matter provides a title but is not
//! body text. Code fences are indexed as text, never as tasks.

use std::path::Path;

use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    Text,
    Task,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchDocument {
    pub relative_path: String,
    pub file_name: String,
    pub title: String,
    pub headings: Vec<String>,
    pub body: String,
    pub task_text: String,
    pub section_name: String,
    pub line_start: usize,
    pub line_end: usize,
    pub content_hash: String,
    pub kind: DocKind,
    pub task_open: bool,
}

#[derive(Debug, Clone)]
struct Section {
    name: String,
    headings: Vec<String>,
    body: Vec<(usize, String)>,
    tasks: Vec<(usize, bool, String)>,
}

impl Section {
    fn new(name: String) -> Self {
        Self {
            headings: vec![name.clone()],
            name,
            body: Vec::new(),
            tasks: Vec::new(),
        }
    }
}

fn heading(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|ch| *ch == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &trimmed[level..];
    if !rest.starts_with(' ') {
        return None;
    }
    Some(rest.trim())
}

fn checkbox(line: &str) -> Option<(bool, String)> {
    let trimmed = line.trim_start();
    let mut chars = trimmed.chars();
    if !matches!(chars.next(), Some('-') | Some('*') | Some('+')) {
        return None;
    }
    if chars.next() != Some(' ') || chars.next() != Some('[') {
        return None;
    }
    let mark = chars.next()?;
    if chars.next() != Some(']') || chars.next() != Some(' ') {
        return None;
    }
    let open = match mark {
        ' ' => true,
        'x' | 'X' => false,
        _ => return None,
    };
    Some((open, trimmed[6..].trim().to_string()))
}

fn is_fence(line: &str) -> bool {
    let trimmed = line.trim_start();
    let tick: String = std::iter::repeat_n(char::from(96u8), 3).collect();
    trimmed.starts_with(&tick) || trimmed.starts_with("~~~")
}

/// Split one Markdown file into section documents and task documents.
pub fn extract_markdown(text: &str, relative: &str) -> Result<Vec<SearchDocument>> {
    let lines: Vec<&str> = text.lines().collect();
    let mut frontmatter_end = 0usize;
    let mut frontmatter_title = None;
    if lines.first().map(|line| line.trim()) == Some("---") {
        if let Some(end) = lines
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, line)| line.trim() == "---")
        {
            for line in &lines[1..end.0] {
                if let Some((key, value)) = line.split_once(':') {
                    if key.trim() == "title" {
                        frontmatter_title = Some(value.trim().trim_matches('"').to_string());
                    }
                }
            }
            frontmatter_end = end.0 + 1;
        }
    }

    let mut sections: Vec<Section> = Vec::new();
    let mut current = Section::new(String::new());
    let mut in_fence = false;
    let mut first_heading = None;
    for (index, line) in lines.iter().enumerate().skip(frontmatter_end) {
        let line_number = index + 1;
        if is_fence(line) {
            in_fence = !in_fence;
            current.body.push((line_number, (*line).to_string()));
            continue;
        }
        if !in_fence {
            if let Some(text) = heading(line) {
                if !current.name.is_empty()
                    && (!current.body.is_empty() || !current.tasks.is_empty())
                {
                    sections.push(current);
                }
                let name = text.to_string();
                if first_heading.is_none() {
                    first_heading = Some(name.clone());
                }
                current = Section::new(name);
                continue;
            }
            if let Some((open, task)) = checkbox(line) {
                current.tasks.push((line_number, open, task));
                continue;
            }
        }
        current.body.push((line_number, (*line).to_string()));
    }
    if !current.name.is_empty() && (!current.body.is_empty() || !current.tasks.is_empty()) {
        sections.push(current);
    }

    let title = frontmatter_title.or(first_heading).unwrap_or_else(|| {
        Path::new(relative)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| relative.to_string())
    });
    let file_name = Path::new(relative)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| relative.to_string());
    let content_hash = crate::proposal::sha256_hex(text.as_bytes());
    let newline = char::from(10u8).to_string();

    let mut out = Vec::new();
    for section in sections {
        if !section.body.is_empty() {
            let start = section.body.first().map(|item| item.0).unwrap_or(1);
            let end = section.body.last().map(|item| item.0).unwrap_or(start);
            out.push(SearchDocument {
                relative_path: relative.to_string(),
                file_name: file_name.clone(),
                title: title.clone(),
                headings: section.headings.clone(),
                body: section
                    .body
                    .iter()
                    .map(|item| item.1.as_str())
                    .collect::<Vec<&str>>()
                    .join(&newline),
                task_text: String::new(),
                section_name: section.name.clone(),
                line_start: start,
                line_end: end,
                content_hash: content_hash.clone(),
                kind: DocKind::Text,
                task_open: false,
            });
        }
        for (line, open, task) in section.tasks {
            out.push(SearchDocument {
                relative_path: relative.to_string(),
                file_name: file_name.clone(),
                title: title.clone(),
                headings: section.headings.clone(),
                body: String::new(),
                task_text: task,
                section_name: section.name.clone(),
                line_start: line,
                line_end: line,
                content_hash: content_hash.clone(),
                kind: DocKind::Task,
                task_open: open,
            });
        }
    }
    Ok(out)
}
