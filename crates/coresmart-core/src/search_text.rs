//! Deterministic text normalisation for local search (ADR-0023 decision 9).
//!
//! No stemming and no language-specific dictionary: one rule for English and
//! Persian keeps results reproducible and offline.

fn is_joiner(ch: char) -> bool {
    let code = ch as u32;
    code == 0x200c || code == 0x200d
}

/// Lowercase and remove Persian ZWNJ/ZWJ, without changing any other meaning.
pub fn normalize(text: &str) -> String {
    text.chars()
        .filter(|ch| !is_joiner(*ch))
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

/// Split text into Unicode-aware lowercase tokens.
pub fn tokenize(text: &str) -> Vec<String> {
    normalize(text)
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(String::from)
        .collect()
}

/// Levenshtein edit distance, capped at the given limit for bounded fuzzy work.
pub fn levenshtein_with_limit(left: &str, right: &str, limit: usize) -> usize {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    if left.len() > right.len() + limit || right.len() > left.len() + limit {
        return limit + 1;
    }
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0usize; right.len() + 1];
    for (row, left_ch) in left.iter().enumerate() {
        current[0] = row + 1;
        for (column, right_ch) in right.iter().enumerate() {
            let cost = usize::from(left_ch != right_ch);
            current[column + 1] = (previous[column] + cost)
                .min(previous[column + 1] + 1)
                .min(current[column] + 1);
        }
        if current.iter().min().copied().unwrap_or(0) > limit {
            return limit + 1;
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

/// Unbounded edit distance for small words and tests.
pub fn levenshtein(left: &str, right: &str) -> usize {
    levenshtein_with_limit(
        left,
        right,
        left.chars().count() + right.chars().count() + 1,
    )
}
