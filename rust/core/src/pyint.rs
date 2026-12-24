//! Python `int(str)` and `float(str)` parsing rules.

/// `int(s)` validated: (negative, magnitude), the magnitude None past the i128 range.
fn int_parts(s: &str) -> Option<(bool, Option<i128>)> {
    let t = s.trim();
    let (neg, digits) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let mut v: Option<i128> = Some(0);
    for c in digits.chars() {
        if c == '_' {
            continue;
        }
        let d = c.to_digit(10).or_else(|| unicode_decimal(c))?;
        v = v.and_then(|v| v.checked_mul(10)?.checked_add(i128::from(d)));
    }
    Some((neg, v))
}

/// `int(s)`: surrounding whitespace, an optional sign, ASCII or Unicode decimal digits, single
/// underscores between digits. None where Python raises ValueError (and past the i128 range).
pub fn parse_int(s: &str) -> Option<i128> {
    let (neg, v) = int_parts(s)?;
    v.map(|v| if neg { -v } else { v })
}

/// `int(s)` clamped to the i64 range, for values the caller clamps further (Python ints are
/// unbounded, so an overlong number clamps instead of failing).
pub fn parse_i64(s: &str) -> Option<i64> {
    let (neg, v) = int_parts(s)?;
    Some(match v {
        Some(v) => (if neg { -v } else { v }).clamp(i64::MIN.into(), i64::MAX.into()) as i64,
        None if neg => i64::MIN,
        None => i64::MAX,
    })
}

fn unicode_decimal(c: char) -> Option<u32> {
    // Fullwidth and Arabic-Indic digits are the common non-ASCII decimals Python accepts.
    let u = c as u32;
    for base in [0x0660, 0x06F0, 0x0966, 0xFF10] {
        if (base..base + 10).contains(&u) {
            return Some(u - base);
        }
    }
    None
}

/// `float(s)`: whitespace, sign, digits with underscores, inf/nan words.
pub fn parse_float(s: &str) -> Option<f64> {
    let t = s.trim();
    let lower = t.to_ascii_lowercase();
    let body = lower.trim_start_matches(['+', '-']);
    if matches!(body, "inf" | "infinity" | "nan") {
        return lower
            .parse::<f64>()
            .ok()
            .or(Some(if lower.starts_with('-') {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }));
    }
    if t.contains("__") || t.starts_with('_') || t.ends_with('_') {
        return None;
    }
    t.replace('_', "").parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn python_int_rules() {
        assert_eq!(super::parse_int(" 42 "), Some(42));
        assert_eq!(super::parse_int("+1_000"), Some(1000));
        assert_eq!(super::parse_int("-7"), Some(-7));
        assert_eq!(super::parse_int("1__0"), None);
        assert_eq!(super::parse_int("1.5"), None);
        assert_eq!(super::parse_int(""), None);
        assert_eq!(super::parse_int(&"9".repeat(41)), None);
        for (s, want) in [
            (" 12 ", Some(12)),
            ("+5", Some(5)),
            ("-3", Some(-3)),
            ("1_000", Some(1000)),
            (" 1_0 ", Some(10)),
            ("1__0", None),
            ("_1", None),
            ("1.5", None),
            ("abc", None),
        ] {
            assert_eq!(super::parse_i64(s), want, "{s:?}");
        }
        assert_eq!(super::parse_i64(&"9".repeat(41)), Some(i64::MAX));
        assert_eq!(
            super::parse_i64(&format!("-{}", "9".repeat(41))),
            Some(i64::MIN)
        );
        assert_eq!(super::parse_i64(" \u{ff11}_0 "), Some(10));
        assert_eq!(super::parse_float("1_0.5"), Some(10.5));
    }
}
