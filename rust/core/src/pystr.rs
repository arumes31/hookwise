//! Python `str` methods whose rules differ from Rust's: `isspace`, `strip`, `splitlines`, `casefold`.

/// `str.isspace()` for one character: Unicode White_Space plus the separators \x1c-\x1f.
pub fn isspace(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// `str.strip()`.
pub fn strip(s: &str) -> &str {
    s.trim_matches(isspace)
}

/// `str.split()` (no argument).
pub fn split_ws(s: &str) -> Vec<&str> {
    s.split(isspace).filter(|t| !t.is_empty()).collect()
}

/// `str.splitlines()` (line boundaries \n \r \r\n \v \f \x1c \x1d \x1e \x85    ).
pub fn splitlines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && it.peek().map(|&(_, n)| n) == Some('\n') {
                it.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// `str.casefold()` (full Unicode case folding).
pub fn casefold(s: &str) -> String {
    caseless::default_case_fold_str(s)
}

/// `unicodedata.normalize("NFKC", s)`.
pub fn nfkc(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfkc().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_rules() {
        assert_eq!(
            splitlines("a\r\nb\rc\x0bd\u{2028}e\n"),
            vec!["a", "b", "c", "d", "e"]
        );
        assert_eq!(splitlines(""), Vec::<&str>::new());
        assert_eq!(splitlines("\n\n"), vec!["", ""]);
        assert_eq!(strip("\x1f a \u{3000}"), "a");
        assert_eq!(strip("\u{1f} x \n"), "x");
        assert_eq!(casefold("Straße ΣΑΣ"), "strasse σασ");
        assert_eq!(nfkc("ＡＢＣ ﬁ"), "ABC fi");
    }
}
