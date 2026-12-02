//! Kernel tests: read-only YAML front matter subset.
//! Fixtures are synthetic; Unicode keys and CRLF files are first-class.

use coresmart_core::frontmatter::{parse, FrontMatter};
use coresmart_core::Error;

#[test]
fn parses_plain_and_quoted_scalars() {
    let text = "---\ntitle: Weekly review\ndate: 2026-12-02\nnote: \"quoted value\"\n---\n# Body\n";
    let fm = parse(text).unwrap();
    assert_eq!(fm.get("title"), Some("Weekly review"));
    assert_eq!(fm.get("date"), Some("2026-12-02"));
    assert_eq!(fm.get("note"), Some("quoted value"));
}

#[test]
fn no_front_matter_returns_empty_values() {
    let fm = parse("# Body only\n\ntitle: not front matter\n").unwrap();
    assert_eq!(fm, FrontMatter::default());
}

#[test]
fn closing_delimiter_stops_parsing() {
    let text = "---\ntitle: front\n---\ntitle: body\n";
    assert_eq!(parse(text).unwrap().get("title"), Some("front"));
}

#[test]
fn comments_and_blank_lines_are_ignored() {
    let text = "---\n# a comment\n\ntitle: kept\n\n# another\n---\n";
    let fm = parse(text).unwrap();
    assert_eq!(fm.values.len(), 1);
    assert_eq!(fm.get("title"), Some("kept"));
}

#[test]
fn crlf_and_unicode_keys_are_supported() {
    let text = "---\r\nتاریخ: ۱۴۰۵\r\ntitle: Report\r\n---\r\n";
    let fm = parse(text).unwrap();
    assert_eq!(fm.get("تاریخ"), Some("۱۴۰۵"));
    assert_eq!(fm.get("title"), Some("Report"));
}

#[test]
fn nested_and_list_lines_are_ignored() {
    let text = "---\ntitle: Kept\ntags:\n  - one\n  - two\n---\n";
    let fm = parse(text).unwrap();
    assert_eq!(fm.values.len(), 1);
    assert_eq!(fm.get("title"), Some("Kept"));
}

#[test]
fn unclosed_front_matter_is_an_error() {
    let err = parse("---\ntitle: broken\n").unwrap_err();
    assert!(matches!(err, Error::UnclosedFrontMatter));
}
