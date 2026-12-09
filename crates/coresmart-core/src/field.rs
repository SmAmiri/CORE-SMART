//! Read-only `Label: value` field reader shared by every view.
//!
//! Real control documents decorate labels: a list marker (`- `), a quote
//! marker (`> `) or Markdown emphasis around the label (`**Label:** value`).
//! The reader strips that decoration before comparing, so the label in the
//! manifest stays plain text. Reading never changes a byte of the file.

use crate::unicode::nfc;

/// Characters that wrap a label or value as Markdown emphasis.
fn is_emphasis(value: char) -> bool {
    matches!(value, '*' | '_')
}

/// Remove Markdown emphasis markers around a short span of text.
pub fn strip_emphasis(text: &str) -> String {
    text.trim()
        .trim_matches(is_emphasis)
        .trim()
        .replace("**", "")
        .replace("__", "")
}

/// Remove one leading list or quote marker, repeatedly (`> - ` is allowed).
fn strip_line_markers(line: &str) -> &str {
    let mut rest = line.trim_start();
    loop {
        let next = rest
            .strip_prefix("> ")
            .or_else(|| rest.strip_prefix("- "))
            .or_else(|| rest.strip_prefix("* "))
            .or_else(|| rest.strip_prefix("+ "))
            .map(str::trim_start);
        match next {
            Some(value) => rest = value,
            None => return rest,
        }
    }
}

/// Split one line into a cleaned label and value, if it has a colon.
pub fn split_line(line: &str) -> Option<(String, String)> {
    let body = strip_line_markers(line);
    let (left, right) = body.split_once(':')?;
    let label = nfc(&strip_emphasis(left));
    if label.is_empty() {
        return None;
    }
    // A closing emphasis marker after the colon belongs to the label.
    let value = right.trim_start().trim_start_matches(is_emphasis).trim();
    Some((label, value.to_string()))
}

/// Find the first line whose label matches and return its value.
///
/// `prefix` accepts a label that starts with `label` (for example a label
/// followed by a note in parentheses); otherwise the label must be equal.
pub fn read(text: &str, label: &str, prefix: bool) -> Option<String> {
    let wanted = nfc(label.trim());
    text.lines().find_map(|line| {
        let (found, value) = split_line(line)?;
        let hit = if prefix {
            found.starts_with(&wanted)
        } else {
            found == wanted
        };
        hit.then_some(value)
    })
}

#[cfg(test)]
mod tests {
    use super::{read, strip_emphasis};

    #[test]
    fn plain_label_is_read() {
        assert_eq!(
            read("Current plan: ship M7\n", "Current plan", false).as_deref(),
            Some("ship M7")
        );
    }

    #[test]
    fn bold_label_is_read_without_markers() {
        let text = "intro\n**Current plan:** ship M7\n";
        assert_eq!(
            read(text, "Current plan", false).as_deref(),
            Some("ship M7")
        );
    }

    #[test]
    fn list_and_quote_markers_are_ignored() {
        let text = "- **Current task:** wire the board\n";
        assert_eq!(
            read(text, "Current task", false).as_deref(),
            Some("wire the board")
        );
        let text = "> **Section:** one\n";
        assert_eq!(read(text, "Section", false).as_deref(), Some("one"));
    }

    #[test]
    fn first_matching_line_wins() {
        let text = "**Task:** new\n\n**Task:** old\n";
        assert_eq!(read(text, "Task", false).as_deref(), Some("new"));
    }

    #[test]
    fn prefix_mode_accepts_a_note_after_the_label() {
        let text = "Current plan (approved): ship\n";
        assert_eq!(read(text, "Current plan", true).as_deref(), Some("ship"));
        assert_eq!(read(text, "Current plan", false), None);
    }

    #[test]
    fn persian_label_with_emphasis_is_read() {
        let text = "**طرح جاری:** پیاده‌سازی نمونه\n";
        assert_eq!(
            read(text, "طرح جاری", false).as_deref(),
            Some("پیاده‌سازی نمونه")
        );
    }

    #[test]
    fn emphasis_is_stripped_inside_values() {
        assert_eq!(
            strip_emphasis("● **current** (since 2026-10-08)"),
            "● current (since 2026-10-08)"
        );
    }
}
