use coresmart_core::search_extract::{extract_markdown, DocKind};
use coresmart_core::search_query::{parse, SearchQuery, TaskFilter};
use coresmart_core::search_text::{levenshtein, tokenize};

#[test]
fn parser_splits_plain_terms_and_phrases() {
    let query = parse("authentication failure").expect("parse");
    assert_eq!(query.terms, vec!["authentication", "failure"]);
    assert!(query.phrases.is_empty());

    let query = parse(r#""reviewable proposal""#).expect("parse");
    assert!(query.terms.is_empty());
    assert_eq!(query.phrases, vec!["reviewable proposal"]);
}

#[test]
fn parser_reads_path_section_and_task_operators() {
    let query = parse("path:docs section:decision task:open release").expect("parse");
    assert_eq!(query.path.as_deref(), Some("docs"));
    assert_eq!(query.section.as_deref(), Some("decision"));
    assert_eq!(query.task, Some(TaskFilter::Open));
    assert_eq!(query.terms, vec!["release"]);

    let query = parse(r#"path:"architecture decisions" task:done"#).expect("parse");
    assert_eq!(query.path.as_deref(), Some("architecture decisions"));
    assert_eq!(query.task, Some(TaskFilter::Done));
    assert_eq!(
        parse("task:any").expect("parse").task,
        Some(TaskFilter::Any)
    );
}

#[test]
fn parser_accepts_negation_and_explicit_or() {
    let query = parse(r#"-path:archive -"deprecated flow" auth OR authentication"#).expect("parse");
    assert_eq!(query.exclude_path, vec!["archive"]);
    assert_eq!(query.exclude_phrases, vec!["deprecated flow"]);
    assert_eq!(query.or_terms, vec!["authentication"]);
    assert_eq!(query.terms, vec!["auth"]);
}

#[test]
fn parser_rejects_unknown_operators_and_parentheses() {
    assert!(parse("widget:foo").is_err());
    assert!(parse("(auth OR authentication)").is_err());
    assert!(parse("task:maybe").is_err());
}

#[test]
fn parser_empty_query_is_not_a_match_all() {
    let query = parse("   ").expect("parse");
    assert!(query.is_empty());
    assert!(query.terms.is_empty());
    assert!(query.phrases.is_empty());
}

const MARKDOWN: &str = r#"---
title: Search Contract
---

# Review Queue

Some introduction about authentication failure.

## Decision

- [ ] open reviewable proposal
- [x] done reviewable proposal

## Notes

~~~text
- [ ] not a real task
~~~

Persian: تصمیم گیری و نیم فاصله
"#;

#[test]
fn extractor_builds_section_documents_with_one_based_lines() {
    let documents = extract_markdown(MARKDOWN, "docs/review-file.md").expect("extract");
    assert!(!documents.is_empty());
    assert!(documents.iter().all(|doc| doc.line_start >= 1));
    assert!(documents.iter().all(|doc| doc.line_end >= doc.line_start));
    assert!(documents.iter().any(|doc| doc.title == "Search Contract"));
    assert!(documents
        .iter()
        .any(|doc| doc.section_name == "Review Queue"));
    assert!(documents
        .iter()
        .any(|doc| doc.section_name == "Decision" && doc.kind == DocKind::Task));
}

#[test]
fn extractor_keeps_code_text_but_never_treats_its_checkbox_as_a_task() {
    let documents = extract_markdown(MARKDOWN, "docs/review-file.md").expect("extract");
    assert!(documents
        .iter()
        .any(|doc| doc.body.contains("not a real task")));
    assert!(!documents
        .iter()
        .any(|doc| doc.kind == DocKind::Task && doc.task_text.contains("not a real task")));
}

#[test]
fn tokenizer_handles_english_persian_mixed_and_filename_forms() {
    let english = tokenize("Authentication-Failure reviewable_proposal");
    assert!(english.contains(&"authentication".to_string()));
    assert!(english.contains(&"failure".to_string()));
    assert!(english.contains(&"reviewable".to_string()));

    let zwnj = char::from_u32(0x200c).expect("zwnj");
    let persian = format!("تصمیم{}گیری و نیم{}فاصله", zwnj, zwnj);
    let tokens = tokenize(&persian);
    assert!(tokens.contains(&"تصمیمگیری".to_string()));
    assert!(tokens.contains(&"نیمفاصله".to_string()));

    let mixed = tokenize("authfailure تصمیم حقیقی");
    assert_eq!(mixed.len(), 3);
    assert_eq!(levenshtein("reviewable", "reviewabel"), 2);
    assert_eq!(levenshtein("reviewable", "reviewable"), 0);
}

#[test]
fn parser_result_is_a_search_query_contract() {
    let query: SearchQuery = parse("path:docs task:open alpha").expect("parse");
    assert_eq!(query.raw, "path:docs task:open alpha");
}
