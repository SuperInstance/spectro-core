//! Tier-0 tokenizer: Unicode-letter words and ASCII numbers.
//!
//! The Python prototype NFKC-normalizes first. This crate does not ship
//! NFKC tables. On ASCII input, NFKC is the identity, and the frozen
//! goldens are ASCII. Non-ASCII input is lowercased without composition;
//! that gap is disclosed, not hidden.

use alloc::string::String;
use alloc::vec::Vec;

/// Stopwords copied from `scripts/spike_tier0.py`.
pub const STOP: &[&str] = &[
    "a", "an", "the", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
    "from", "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does",
    "did", "will", "would", "could", "should", "may", "might", "must", "shall", "can", "need",
    "this", "that", "these", "those", "it", "its", "as", "if", "then", "than", "so", "not", "no",
    "yes", "you", "your", "they", "their", "them", "he", "she", "his", "her", "we", "our", "us",
    "i", "my", "me", "him", "one", "two", "also", "more", "most", "some", "any", "all", "each",
    "every", "other", "same", "new", "about", "into", "over", "under", "out", "up", "down", "off",
    "again", "further", "once", "here", "there", "when", "where", "why", "how", "what", "which",
    "who", "whom", "whose", "above", "all",
];

/// True when `w` is in the prototype stop list.
pub fn is_stop(w: &str) -> bool {
    STOP.contains(&w)
}

/// Lowercase without NFKC. See the module note.
pub fn lowercase_no_nfkc(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        for l in c.to_lowercase() {
            out.push(l);
        }
    }
    out
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Letter-words of length ≥ 2, in scan order, after lowercasing.
pub fn letter_words(text_lower: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text_lower.chars() {
        if c.is_alphabetic() {
            cur.push(c);
        } else if !cur.is_empty() {
            if cur.chars().count() >= 2 {
                out.push(cur.clone());
            }
            cur.clear();
        }
    }
    if cur.chars().count() >= 2 {
        out.push(cur);
    }
    out
}

/// ASCII numbers matching `\d+(?:\.\d+)?`, in scan order.
pub fn ascii_numbers(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if let Ok(s) = core::str::from_utf8(&bytes[start..i]) {
                out.push(String::from(s));
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Prototype `tokens`: content words minus stopwords, then numbers.
pub fn tokens(text: &str) -> Vec<String> {
    let lower = lowercase_no_nfkc(text);
    let mut words: Vec<String> = letter_words(&lower)
        .into_iter()
        .filter(|w| !is_stop(w))
        .collect();
    words.extend(ascii_numbers(&lower));
    words
}

/// Prompt word set used to drop entities: letters of length ≥ 2, no stop filter.
pub fn prompt_letter_words(prompt: &str) -> Vec<String> {
    letter_words(&lowercase_no_nfkc(prompt))
}

/// Capitalized ASCII entities `[A-Z][a-z]{2,}` with word boundaries, original case.
pub fn capitalized_entities(text: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (_, c) = chars[i];
        let prev_ok = if i == 0 {
            true
        } else {
            !is_word_char(chars[i - 1].1)
        };
        if prev_ok && c.is_ascii_uppercase() {
            let start_byte = chars[i].0;
            let mut j = i + 1;
            while j < chars.len() && chars[j].1.is_ascii_lowercase() {
                j += 1;
            }
            let n_lower = j - (i + 1);
            let end_ok = if j == chars.len() {
                true
            } else {
                !is_word_char(chars[j].1)
            };
            if n_lower >= 2 && end_ok {
                let end_byte = if j == chars.len() {
                    text.len()
                } else {
                    chars[j].0
                };
                out.push(String::from(&text[start_byte..end_byte]));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}
