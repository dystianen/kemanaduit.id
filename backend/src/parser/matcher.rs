//! Tokenisasi dan pencocokan frasa berbasis kata utuh.

use std::ops::Range;

/// Token alfanumerik huruf kecil beserta rentang byte-nya di teks asal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub span: Range<usize>,
}

/// Pecah teks per kata; pemisahnya karakter non-alfanumerik.
pub fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if c.is_alphanumeric() {
            start.get_or_insert(i);
        } else if let Some(s) = start.take() {
            tokens.push(Token {
                text: text[s..i].to_lowercase(),
                span: s..i,
            });
        }
    }
    if let Some(s) = start {
        tokens.push(Token {
            text: text[s..].to_lowercase(),
            span: s..text.len(),
        });
    }
    tokens
}

/// Posisi awal pertama dari `phrase` (urutan token) di dalam `tokens`.
pub fn find_phrase(tokens: &[Token], phrase: &[String]) -> Option<usize> {
    if phrase.is_empty() || phrase.len() > tokens.len() {
        return None;
    }
    tokens
        .windows(phrase.len())
        .position(|w| w.iter().zip(phrase).all(|(t, p)| &t.text == p))
}

/// Token huruf kecil dari sebuah frasa (keyword/alias).
pub fn phrase_tokens(phrase: &str) -> Vec<String> {
    tokenize(phrase).into_iter().map(|t| t.text).collect()
}
