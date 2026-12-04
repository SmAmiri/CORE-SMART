//! Local search query grammar (ADR-0023 decision 7).
//!
//! Unknown operators and parentheses are errors, never silently ignored.
//! An empty query is a help state, not a match-all request.

use std::error::Error as StdError;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFilter {
    Any,
    Open,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchQuery {
    pub raw: String,
    pub terms: Vec<String>,
    pub or_terms: Vec<String>,
    pub phrases: Vec<String>,
    pub path: Option<String>,
    pub section: Option<String>,
    pub task: Option<TaskFilter>,
    pub exclude_path: Vec<String>,
    pub exclude_terms: Vec<String>,
    pub exclude_phrases: Vec<String>,
}

impl SearchQuery {
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
            && self.or_terms.is_empty()
            && self.phrases.is_empty()
            && self.path.is_none()
            && self.section.is_none()
            && self.task.is_none()
            && self.exclude_path.is_empty()
            && self.exclude_terms.is_empty()
            && self.exclude_phrases.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryError {
    UnknownOperator(String),
    UnsupportedParentheses,
    InvalidTaskValue(String),
    MissingOperatorValue(String),
    DanglingQuote,
}

impl fmt::Display for QueryError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            QueryError::UnknownOperator(value) => write!(formatter, "unknown operator: {value}"),
            QueryError::UnsupportedParentheses => {
                write!(formatter, "parentheses are not supported in this version")
            }
            QueryError::InvalidTaskValue(value) => {
                write!(formatter, "task must be any, open or done: {value}")
            }
            QueryError::MissingOperatorValue(value) => {
                write!(formatter, "missing value for {value}")
            }
            QueryError::DanglingQuote => write!(formatter, "unterminated quote"),
        }
    }
}

impl StdError for QueryError {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Lexeme {
    text: String,
    quoted: bool,
    negated: bool,
}

fn lex(raw: &str) -> Result<Vec<Lexeme>, QueryError> {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = Vec::new();
    let mut index = 0usize;
    let mut negated = false;
    while index < chars.len() {
        if chars[index].is_whitespace() {
            index += 1;
            continue;
        }
        if chars[index] == '(' || chars[index] == ')' {
            out.push(Lexeme {
                text: chars[index].to_string(),
                quoted: false,
                negated,
            });
            negated = false;
            index += 1;
            continue;
        }
        if chars[index] == '-' && index + 1 < chars.len() && !chars[index + 1].is_whitespace() {
            negated = true;
            index += 1;
            continue;
        }
        if chars[index] == '"' {
            index += 1;
            let start = index;
            while index < chars.len() && chars[index] != '"' {
                index += 1;
            }
            if index >= chars.len() {
                return Err(QueryError::DanglingQuote);
            }
            out.push(Lexeme {
                text: chars[start..index].iter().collect(),
                quoted: true,
                negated,
            });
            negated = false;
            index += 1;
            continue;
        }
        let start = index;
        while index < chars.len()
            && !chars[index].is_whitespace()
            && chars[index] != '"'
            && chars[index] != '('
            && chars[index] != ')'
        {
            index += 1;
        }
        out.push(Lexeme {
            text: chars[start..index].iter().collect(),
            quoted: false,
            negated,
        });
        negated = false;
    }
    Ok(out)
}

fn task_value(value: &str) -> Result<TaskFilter, QueryError> {
    match value {
        "any" => Ok(TaskFilter::Any),
        "open" => Ok(TaskFilter::Open),
        "done" => Ok(TaskFilter::Done),
        other => Err(QueryError::InvalidTaskValue(other.to_string())),
    }
}

/// Parse one query into an explicit, testable contract.
pub fn parse(raw: &str) -> Result<SearchQuery, QueryError> {
    let lexemes = lex(raw)?;
    let mut query = SearchQuery {
        raw: raw.to_string(),
        ..SearchQuery::default()
    };
    let mut index = 0usize;
    let mut or_mode = false;
    while index < lexemes.len() {
        let lexeme = &lexemes[index];
        if lexeme.text == "(" || lexeme.text == ")" {
            return Err(QueryError::UnsupportedParentheses);
        }
        if !lexeme.quoted && lexeme.text.eq_ignore_ascii_case("OR") {
            or_mode = true;
            index += 1;
            continue;
        }
        if !lexeme.quoted && lexeme.text.contains(':') {
            let (operator, attached) = lexeme.text.split_once(':').expect("colon present");
            let value = if attached.is_empty() {
                if let Some(next) = lexemes.get(index + 1) {
                    if next.text.contains(':') || next.text == "(" || next.text == ")" {
                        None
                    } else {
                        index += 1;
                        Some(next.text.clone())
                    }
                } else {
                    None
                }
            } else {
                Some(attached.to_string())
            };
            let Some(value) = value else {
                return Err(QueryError::MissingOperatorValue(operator.to_string()));
            };
            match operator {
                "path" => {
                    if lexeme.negated {
                        query.exclude_path.push(value);
                    } else {
                        query.path = Some(value);
                    }
                }
                "section" => query.section = Some(value),
                "task" => query.task = Some(task_value(&value)?),
                other => return Err(QueryError::UnknownOperator(other.to_string())),
            }
            index += 1;
            continue;
        }
        if lexeme.quoted {
            if lexeme.negated {
                query.exclude_phrases.push(lexeme.text.clone());
            } else {
                query.phrases.push(lexeme.text.clone());
            }
        } else if lexeme.negated {
            query.exclude_terms.push(lexeme.text.clone());
        } else if or_mode {
            query.or_terms.push(lexeme.text.clone());
        } else {
            query.terms.push(lexeme.text.clone());
        }
        index += 1;
    }
    Ok(query)
}
