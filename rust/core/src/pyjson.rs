//! Python `json.dumps` byte-for-byte (ADR-008): key order, separators, `ensure_ascii`, float repr.
//!
//! serde_json runs with `arbitrary_precision`, so a number keeps the text it was parsed from:
//! integers are written as Python writes an `int`, everything else as Python writes the `float`
//! that `json.loads` would have produced.

use serde_json::{Map, Number, Value};

#[derive(Clone, Copy)]
pub struct Opts {
    pub sort_keys: bool,
    pub ensure_ascii: bool,
    pub item_sep: &'static str,
    pub key_sep: &'static str,
    pub indent: Option<usize>,
}

/// `json.dumps(v)`: `", "` and `": "`, ensure_ascii, insertion order.
pub const DUMPS: Opts = Opts {
    sort_keys: false,
    ensure_ascii: true,
    item_sep: ", ",
    key_sep: ": ",
    indent: None,
};
/// Flask `jsonify` outside debug: compact, sorted keys, ensure_ascii.
pub const JSONIFY: Opts = Opts {
    sort_keys: true,
    ensure_ascii: true,
    item_sep: ",",
    key_sep: ":",
    indent: None,
};
/// Flask `app.json.dumps` (the `tojson` filter, session serializer): sorted keys, default separators.
pub const FLASK_DUMPS: Opts = Opts {
    sort_keys: true,
    ensure_ascii: true,
    item_sep: ", ",
    key_sep: ": ",
    indent: None,
};
/// `json.dumps(v, separators=(",", ":"))`.
pub const COMPACT: Opts = Opts {
    sort_keys: false,
    ensure_ascii: true,
    item_sep: ",",
    key_sep: ":",
    indent: None,
};

pub fn dumps(v: &Value, o: Opts) -> String {
    let mut out = String::new();
    write(&mut out, v, o, 0);
    out
}

pub fn dumps_default(v: &Value) -> String {
    dumps(v, DUMPS)
}

fn write(out: &mut String, v: &Value, o: Opts, level: usize) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => out.push_str(&number(n)),
        Value::String(s) => write_str(out, s, o.ensure_ascii),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(item_sep(o));
                }
                newline(out, o, level + 1);
                write(out, item, o, level + 1);
            }
            newline(out, o, level);
            out.push(']');
        }
        Value::Object(map) => write_map(out, map, o, level),
    }
}

fn item_sep(o: Opts) -> &'static str {
    // With an indent Python drops the trailing space of the default item separator.
    if o.indent.is_some() && o.item_sep == ", " {
        ","
    } else {
        o.item_sep
    }
}

fn newline(out: &mut String, o: Opts, level: usize) {
    if let Some(n) = o.indent {
        out.push('\n');
        out.extend(std::iter::repeat_n(' ', n * level));
    }
}

fn write_map(out: &mut String, map: &Map<String, Value>, o: Opts, level: usize) {
    if map.is_empty() {
        out.push_str("{}");
        return;
    }
    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    if o.sort_keys {
        // Python sorts str keys by code point; Rust's str order is UTF-8 byte order, the same.
        entries.sort_by(|a, b| a.0.cmp(b.0));
    }
    out.push('{');
    for (i, (k, v)) in entries.into_iter().enumerate() {
        if i > 0 {
            out.push_str(item_sep(o));
        }
        newline(out, o, level + 1);
        write_str(out, k, o.ensure_ascii);
        out.push_str(o.key_sep);
        write(out, v, o, level + 1);
    }
    newline(out, o, level);
    out.push('}');
}

pub fn write_str(out: &mut String, s: &str, ensure_ascii: bool) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if ensure_ascii && !(' '..='~').contains(&c) => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A JSON number as Python re-serializes it after `json.loads`.
pub fn number(n: &Number) -> String {
    let text = n.to_string();
    let is_int = !text.contains(['.', 'e', 'E']);
    if is_int {
        // Python's int(): "-0" is 0; leading zeros cannot occur in JSON.
        if text == "-0" {
            return "0".into();
        }
        return text;
    }
    match text.parse::<f64>() {
        Ok(f) => float_repr(f),
        Err(_) => text,
    }
}

/// Python `float.__repr__`, and `json.dumps` of a float (`Infinity`/`NaN` for the specials).
pub fn float_repr(f: f64) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if f == 0.0 {
        return if f.is_sign_negative() {
            "-0.0".into()
        } else {
            "0.0".into()
        };
    }
    // Rust's `{:e}` gives the shortest round-trip digits, as Python's repr does.
    let sci = format!("{f:e}");
    let (mantissa, exp) = sci.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent digits");
    let (sign, mantissa) = mantissa
        .strip_prefix('-')
        .map_or(("", mantissa), |m| ("-", m));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let decpt = exp + 1;
    if decpt <= -4 || decpt > 16 {
        let rest = &digits[1..];
        let frac = if rest.is_empty() {
            String::new()
        } else {
            format!(".{rest}")
        };
        let esign = if exp < 0 { '-' } else { '+' };
        return format!("{sign}{}{frac}e{esign}{:02}", &digits[..1], exp.abs());
    }
    let s = if decpt <= 0 {
        format!("0.{}{}", "0".repeat((-decpt) as usize), digits)
    } else if decpt as usize >= digits.len() {
        format!("{}{}.0", digits, "0".repeat(decpt as usize - digits.len()))
    } else {
        format!(
            "{}.{}",
            &digits[..decpt as usize],
            &digits[decpt as usize..]
        )
    };
    format!("{sign}{s}")
}

/// `json.loads` for text Python would accept (NaN/Infinity are rare enough to refuse).
pub fn loads(text: &str) -> Result<Value, serde_json::Error> {
    serde_json::from_str(text)
}

/// Python `str()` of a value `json.loads` produced.
pub fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        _ => py_repr(v),
    }
}

/// Python `repr()` of a value `json.loads` produced.
pub fn py_repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => {
            let t = number(n);
            match t.as_str() {
                "Infinity" => "inf".into(),
                "-Infinity" => "-inf".into(),
                "NaN" => "nan".into(),
                _ => t,
            }
        }
        Value::String(s) => crate::pyrepr::repr_str(s),
        Value::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("{}: {}", crate::pyrepr::repr_str(k), py_repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Python truthiness of a JSON value.
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn floats_match_python_repr() {
        for (f, want) in [
            (1.0, "1.0"),
            (0.1, "0.1"),
            (1e16, "1e+16"),
            (1.5e16, "1.5e+16"),
            (123456789012345.6, "123456789012345.6"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (-2.5e-7, "-2.5e-07"),
            (1e22, "1e+22"),
            (9999999999999998.0, "9999999999999998.0"),
        ] {
            assert_eq!(float_repr(f), want, "{f}");
        }
    }

    #[test]
    fn dumps_matches_python() {
        let v: Value = loads(r#"{"b": 1.50, "a": [1, "é✓", null, true], "c": {}}"#).unwrap();
        assert_eq!(
            dumps(&v, DUMPS),
            "{\"b\": 1.5, \"a\": [1, \"\\u00e9\\u2713\", null, true], \"c\": {}}"
        );
        assert_eq!(
            dumps(&v, JSONIFY),
            "{\"a\":[1,\"\\u00e9\\u2713\",null,true],\"b\":1.5,\"c\":{}}"
        );
        let o = Opts {
            ensure_ascii: false,
            indent: Some(2),
            ..DUMPS
        };
        assert_eq!(
            dumps(&json!({"x": [1, 2]}), o),
            "{\n  \"x\": [\n    1,\n    2\n  ]\n}"
        );
        assert_eq!(
            dumps(&json!("\u{1f600}\u{7f}"), DUMPS),
            "\"\\ud83d\\ude00\\u007f\""
        );
    }
}
