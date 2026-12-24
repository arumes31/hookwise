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

/// A float as Python's json would emit it: a number with `repr` text ("1.0", not "1"), or for NaN
/// and the infinities, which no JSON number can hold, the string `float_repr` gives.
pub fn float_value(f: f64) -> Value {
    match float_repr(f).parse::<Number>() {
        Ok(n) => Value::Number(n),
        Err(_) => Value::String(float_repr(f)),
    }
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

/// Deepest nesting `loads` accepts. Python's json is bounded by its C stack (20000 levels pass on
/// 3.14, 100000 raise RecursionError); the recursive helpers here (dumps, masking, jsonpath, Drop)
/// run on 2 MiB tokio stacks: a debug build overflowed there between 500 and 700 levels (parse,
/// dumps, mask_secrets, jsonpath `$..`, minijinja), so the cap (up to about 384 with a RawValue string) keeps headroom and is still far
/// above real payloads (serde's own default is 128).
pub const MAX_DEPTH: usize = 256;

const SPECIALS: [&str; 3] = ["-Infinity", "Infinity", "NaN"];

fn custom(msg: &str) -> serde_json::Error {
    <serde_json::Error as serde::de::Error>::custom(msg)
}

/// `json.loads(str)`: also NaN, Infinity and -Infinity outside strings. Deviation from Python:
/// they load as the strings "NaN", "Infinity" and "-Infinity" (serde_json 1.0.157 holds only valid
/// JSON number text), so `dumps` writes them back quoted. Literals out of float
/// range such as 1e400 stay numbers. Lone surrogate escapes ("\ud800") cannot live in a Rust String
/// and stay refused, as does nesting deeper than MAX_DEPTH outside strings (a RawValue string can
/// add up to serde's 128 levels; 1.0.157 refuses nested RawValue, RUSTSEC-2026-0650).
pub fn loads(text: &str) -> Result<Value, serde_json::Error> {
    let (depth, specials) = scan(text);
    if depth > MAX_DEPTH {
        return Err(custom("JSON nested too deeply"));
    }
    if specials.is_empty() {
        return parse(text);
    }
    // Swap each bare token for a string no document contains, parse, and swap back.
    let nonce = format!("\u{0}{}", uuid::Uuid::new_v4().simple());
    let mut rewritten = String::with_capacity(text.len() + specials.len() * 48);
    let mut last = 0;
    for (at, tok) in &specials {
        rewritten.push_str(&text[last..*at]);
        rewritten.push_str(&format!("\"\\u0000{}{tok}\"", &nonce[1..]));
        last = at + tok.len();
    }
    rewritten.push_str(&text[last..]);
    let Ok(mut v) = parse(&rewritten) else {
        return parse(text); // the error (and its position) of the original text
    };
    if !restore_specials(&mut v, &nonce) {
        return parse(text); // a constant used as an object key: invalid for Python too
    }
    Ok(v)
}

/// `json.loads(text, parse_constant=reject)`: NaN, Infinity and -Infinity refused like invalid JSON
/// (1e400 still loads: it is a float literal, not a constant).
pub fn loads_without_constants(text: &str) -> Result<Value, serde_json::Error> {
    let (depth, specials) = scan(text);
    if depth > MAX_DEPTH || !specials.is_empty() {
        return Err(custom("JSON constant or nesting refused"));
    }
    parse(text)
}

/// The deepest `[`/`{` nesting and the bare NaN/Infinity tokens (byte offset, token) outside strings.
fn scan(text: &str) -> (usize, Vec<(usize, &'static str)>) {
    let b = text.as_bytes();
    let (mut i, mut depth, mut max) = (0, 0usize, 0usize);
    let mut specials = Vec::new();
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'[' | b'{' => {
                depth += 1;
                max = max.max(depth);
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            b'-' | b'I' | b'N' => {
                if let Some(tok) = SPECIALS
                    .into_iter()
                    .find(|t| b[i..].starts_with(t.as_bytes()))
                {
                    specials.push((i, tok));
                    i += tok.len() - 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    (max, specials)
}

fn parse(text: &str) -> Result<Value, serde_json::Error> {
    let mut de = serde_json::Deserializer::from_str(text);
    de.disable_recursion_limit(); // scan() already bounded the depth
    let v = serde::Deserialize::deserialize(&mut de)?;
    de.end()?;
    Ok(v)
}

/// Swap the sentinels back into the constants' names; false when one sits in key position.
fn restore_specials(v: &mut Value, nonce: &str) -> bool {
    match v {
        Value::String(s) => {
            if let Some(tok) = s.strip_prefix(nonce).filter(|t| SPECIALS.contains(t)) {
                *v = Value::String(tok.to_string());
            }
            true
        }
        Value::Array(items) => items.iter_mut().all(|i| restore_specials(i, nonce)),
        Value::Object(m) => {
            !m.keys().any(|k| k.starts_with(nonce))
                && m.values_mut().all(|i| restore_specials(i, nonce))
        }
        _ => true,
    }
}

/// `json.loads(bytes)` (what Flask's `request.get_json` runs): the encoding `json.detect_encoding`
/// picks (UTF-8/16/32 BOMs, else UTF-16/32 by the NUL pattern of the first bytes, else UTF-8).
pub fn loads_bytes(b: &[u8]) -> Result<Value, serde_json::Error> {
    let text = decode_json_bytes(b).ok_or_else(|| custom("JSON bytes are not valid text"))?;
    loads(&text)
}

fn decode_json_bytes(b: &[u8]) -> Option<std::borrow::Cow<'_, str>> {
    fn utf16(b: &[u8], be: bool) -> Option<String> {
        let (pairs, rest) = b.as_chunks::<2>();
        if !rest.is_empty() {
            return None; // "truncated data"
        }
        let units = pairs.iter().map(|&p| {
            if be {
                u16::from_be_bytes(p)
            } else {
                u16::from_le_bytes(p)
            }
        });
        char::decode_utf16(units).collect::<Result<_, _>>().ok()
    }
    fn utf32(b: &[u8], be: bool) -> Option<String> {
        let (quads, rest) = b.as_chunks::<4>();
        if !rest.is_empty() {
            return None;
        }
        quads
            .iter()
            .map(|&q| {
                char::from_u32(if be {
                    u32::from_be_bytes(q)
                } else {
                    u32::from_le_bytes(q)
                })
            })
            .collect()
    }
    fn utf8(b: &[u8]) -> Option<std::borrow::Cow<'_, str>> {
        std::str::from_utf8(b).ok().map(std::borrow::Cow::Borrowed)
    }
    match b {
        [0, 0, 0xFE, 0xFF, rest @ ..] => utf32(rest, true).map(Into::into),
        [0xFF, 0xFE, 0, 0, rest @ ..] => utf32(rest, false).map(Into::into),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, true).map(Into::into),
        [0xFF, 0xFE, rest @ ..] => utf16(rest, false).map(Into::into),
        [0xEF, 0xBB, 0xBF, rest @ ..] => utf8(rest),
        [0, b1, _, _, ..] if *b1 != 0 => utf16(b, true).map(Into::into),
        [0, _, _, _, ..] => utf32(b, true).map(Into::into),
        [_, 0, b2, b3, ..] if *b2 != 0 || *b3 != 0 => utf16(b, false).map(Into::into),
        [_, 0, _, _, ..] => utf32(b, false).map(Into::into),
        [0, _] => utf16(b, true).map(Into::into),
        [_, 0] => utf16(b, false).map(Into::into),
        _ => utf8(b),
    }
}

/// Whether Python's `json.loads` made this number a float (NaN and the infinities included).
pub fn is_float(n: &Number) -> bool {
    n.to_string().contains(['.', 'e', 'E', 'I', 'N'])
}

/// The first NaN or infinity in `v` as Python reprs it (`nan`, `inf`, `-inf`): what makes
/// `json.dumps(v, allow_nan=False)` (requests' `json=`) raise.
pub fn first_non_finite(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => n
            .to_string()
            .parse::<f64>()
            .is_ok_and(|f| !f.is_finite())
            .then(|| py_repr(v)),
        Value::Array(items) => items.iter().find_map(first_non_finite),
        Value::Object(m) => m.values().find_map(first_non_finite),
        _ => None,
    }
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
        // Python floats: NaN and 1e400 (inf) are truthy, 1e-400 is 0.0.
        Value::Number(n) => n.to_string().parse::<f64>() != Ok(0.0),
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
    fn loads_accepts_python_constants() {
        // Python: json.dumps(json.loads(src)), except that the bare constants come back as strings.
        for (src, want) in [
            (
                "[NaN, Infinity, -Infinity]",
                r#"["NaN", "Infinity", "-Infinity"]"#,
            ),
            (" NaN ", r#""NaN""#),
            (
                r#"{"k": "NaN", "v": NaN, "s": "a\"NaN"}"#,
                r#"{"k": "NaN", "v": "NaN", "s": "a\"NaN"}"#,
            ),
            ("[-Infinity,NaN]", r#"["-Infinity", "NaN"]"#),
            ("1e400", "Infinity"),
        ] {
            assert_eq!(dumps(&loads(src).unwrap(), DUMPS), want, "{src}");
        }
        for bad in [
            "-NaN",
            "[NaN1]",
            "NaNx",
            "nan",
            "[Infinity",
            "- Infinity",
            "\u{feff}[1]",
            "{NaN: 1}",
            r#"{"a": 1, Infinity: 2}"#,
            "[{-Infinity: 1}]",
        ] {
            assert!(loads(bad).is_err(), "{bad}");
        }
        let v = loads("[NaN, -Infinity, 1e-400, 0, 1e400]").unwrap();
        assert_eq!(py_repr(&v), "['NaN', '-Infinity', 0.0, 0, inf]");
        let flags: Vec<bool> = v.as_array().unwrap().iter().map(truthy).collect();
        assert_eq!(flags, [true, true, false, false, true]);
        assert_eq!(first_non_finite(&v).as_deref(), Some("inf"));
        assert_eq!(first_non_finite(&json!({"a": [1, 2.5, "NaN"]})), None);
        let Value::Number(n) = &v[2] else { panic!() };
        assert!(is_float(n));
        // A crafted private number object is refused, not stored as raw text.
        assert!(loads(r#"{"$serde_json::private::Number": "1, \"role\": \"admin\""}"#).is_err());
        assert!(loads_without_constants("[NaN]").is_err());
        assert_eq!(
            loads_without_constants(r#"{"a": "NaN", "b": 1e400}"#)
                .map(|v| dumps(&v, DUMPS))
                .ok(),
            Some(r#"{"a": "NaN", "b": Infinity}"#.into())
        );
        // Lone surrogates cannot be held by a Rust String (Python keeps them): still refused.
        assert!(loads(r#""\ud800""#).is_err());
    }

    #[test]
    fn loads_depth_and_bytes_like_python() {
        let nest = |d: usize| format!("{}{}", "[".repeat(d), "]".repeat(d));
        let deep = loads(&nest(MAX_DEPTH)).expect("well past serde's 128");
        assert_eq!(dumps(&deep, COMPACT).len(), 2 * MAX_DEPTH);
        assert!(loads(&nest(MAX_DEPTH + 1)).is_err());
        let enc16 = |s: &str, be: bool| -> Vec<u8> {
            s.encode_utf16()
                .flat_map(|u| if be { u.to_be_bytes() } else { u.to_le_bytes() })
                .collect()
        };
        let enc32 = |s: &str, be: bool| -> Vec<u8> {
            s.chars()
                .flat_map(|c| {
                    if be {
                        (c as u32).to_be_bytes()
                    } else {
                        (c as u32).to_le_bytes()
                    }
                })
                .collect()
        };
        let doc = r#"["é", NaN]"#;
        let cat = |a: &[u8], b: Vec<u8>| [a, &b[..]].concat();
        // Python: json.loads(bytes) for each encoding json.detect_encoding recognises.
        for (bytes, ok) in [
            (doc.as_bytes().to_vec(), true),
            (cat(b"\xef\xbb\xbf", doc.as_bytes().to_vec()), true),
            (cat(b"\xfe\xff", enc16(doc, true)), true),
            (cat(b"\xff\xfe", enc16(doc, false)), true),
            (enc16(doc, true), true),
            (enc16(doc, false), true),
            (cat(b"\x00\x00\xfe\xff", enc32(doc, true)), true),
            (cat(b"\xff\xfe\x00\x00", enc32(doc, false)), true),
            (enc32(doc, true), true),
            (enc32(doc, false), true),
            (b"\x001".to_vec(), true),
            (b"1\x00".to_vec(), true),
            (b"\xef\xbb\xbf\xef\xbb\xbf[1]".to_vec(), false),
            (b"\xff".to_vec(), false),
            (cat(b"\xff\xfe", b"1\x00\x00".to_vec()), false), // truncated UTF-16
            (b"\"\xed\xa0\x80\"".to_vec(), false),            // surrogatepass in Python
            (b"".to_vec(), false),
        ] {
            let got = loads_bytes(&bytes);
            assert_eq!(got.is_ok(), ok, "{bytes:?}");
            if ok && bytes.len() > 2 {
                assert_eq!(
                    dumps(&got.unwrap(), DUMPS),
                    "[\"\\u00e9\", \"NaN\"]",
                    "{bytes:?}"
                );
            }
        }
        assert_eq!(loads_bytes(b"\x001").unwrap(), json!(1));
    }

    #[test]
    fn str_and_repr_like_python() {
        for (v, want) in [
            (json!(42), "42"),
            (json!(true), "True"),
            (json!(null), "None"),
            (json!(["a", {"b": 1.0}]), "['a', {'b': 1.0}]"),
            (json!({"a": [true, null, "x"]}), "{'a': [True, None, 'x']}"),
        ] {
            assert_eq!(py_str(&v), want);
        }
        let v = loads(r#"{"a": [1, 1.50, true, null, "it's"], "b": 1E400}"#).unwrap();
        assert_eq!(py_str(&v["a"]), "[1, 1.5, True, None, \"it's\"]");
        assert_eq!(py_str(&v["b"]), "inf");
        assert_eq!(
            py_str(&v),
            "{'a': [1, 1.5, True, None, \"it's\"], 'b': inf}"
        );
        let v: Value = serde_json::from_str(r#"{"a": [1, 1.0, null, true, "it's"]}"#).unwrap();
        assert_eq!(py_repr(&v), r#"{'a': [1, 1.0, None, True, "it's"]}"#);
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
