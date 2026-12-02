//! Jinja templates from `templates/`, unchanged, rendered by minijinja with Jinja2 + markupsafe
//! output (ADR-008): markupsafe escapes, Python `str()` of values, Flask's `tojson`, Python
//! `round`. Request-bound helpers (`csrf_token`, `url_for`, `hw_kann`, ...) come in the context.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, Datelike, NaiveDateTime, Timelike, Utc};
use minijinja::value::{Enumerator, Kwargs, Object, ObjectRepr, Rest, Value, ValueKind};
use minijinja::{AutoEscape, Environment, Error, ErrorKind, Output, State};

use crate::pyjson;

/// markupsafe.escape
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Python `str()` of a template value.
pub fn py_str(v: &Value) -> String {
    match v.kind() {
        ValueKind::Undefined => String::new(),
        ValueKind::None => "None".into(),
        ValueKind::Bool => {
            if v.is_true() {
                "True".into()
            } else {
                "False".into()
            }
        }
        ValueKind::Number => {
            if let Some(f) = as_float_only(v) {
                pyjson::float_repr(f)
            } else {
                v.to_string()
            }
        }
        ValueKind::String => v.as_str().unwrap_or_default().to_string(),
        ValueKind::Seq | ValueKind::Map | ValueKind::Iterable => py_repr(v),
        _ => v.to_string(),
    }
}

/// A float value (not an integer kept as a number).
fn as_float_only(v: &Value) -> Option<f64> {
    if v.kind() != ValueKind::Number {
        return None;
    }
    if i128::try_from(v.clone()).is_ok() && !v.to_string().contains(['.', 'e', 'E', 'N', 'n']) {
        return None;
    }
    f64::try_from(v.clone()).ok()
}

/// Python `repr()` for lists and dicts that reach a template's output.
pub fn py_repr(v: &Value) -> String {
    match v.kind() {
        ValueKind::String => crate::pyrepr::repr_str(v.as_str().unwrap_or_default()),
        ValueKind::Seq | ValueKind::Iterable => {
            let items: Vec<String> = v
                .try_iter()
                .map(|it| it.map(|x| py_repr(&x)).collect())
                .unwrap_or_default();
            format!("[{}]", items.join(", "))
        }
        ValueKind::Map => {
            let mut parts = Vec::new();
            if let Ok(keys) = v.try_iter() {
                for k in keys {
                    let val = v.get_item(&k).unwrap_or_default();
                    parts.push(format!("{}: {}", py_repr(&k), py_repr(&val)));
                }
            }
            format!("{{{}}}", parts.join(", "))
        }
        _ => py_str(v),
    }
}

fn formatter(out: &mut Output, state: &mut State, value: &Value) -> Result<(), Error> {
    let text = py_str(value);
    let escaped = matches!(state.auto_escape(), AutoEscape::Html) && !value.is_safe();
    let s = if escaped { escape_html(&text) } else { text };
    out.write_str(&s)
        .map_err(|_| Error::new(ErrorKind::WriteFailure, "write"))
}

/// minijinja 2's `Value::from_serialize` (3.x moved serde conversion into `value::Serde`).
pub fn from_serialize<T: serde::Serialize>(v: T) -> Value {
    Value::from(minijinja::value::Serde(v))
}

/// Flask `tojson`: `app.json.dumps` (sorted keys, ensure_ascii) made safe for HTML.
pub fn tojson_text(v: &Value) -> String {
    let json: serde_json::Value = serde_json::to_value(v).unwrap_or(serde_json::Value::Null);
    pyjson::dumps(&json, pyjson::FLASK_DUMPS)
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

fn tojson(v: Value, _rest: Rest<Value>) -> Value {
    Value::from_safe_string(tojson_text(&v))
}

/// Python `round(x, n)` (correctly rounded, ties to even), as Jinja's `round` filter.
pub fn py_round(x: f64, n: i32) -> f64 {
    if n >= 0 {
        format!("{x:.prec$}", prec = n as usize)
            .parse()
            .unwrap_or(x)
    } else {
        let p = 10f64.powi(-n);
        (x / p).round_ties_even() * p
    }
}

fn round(v: Value, precision: Option<i32>) -> Result<Value, Error> {
    let x = f64::try_from(v)
        .map_err(|_| Error::new(ErrorKind::InvalidOperation, "round needs a number"))?;
    Ok(Value::from(py_round(x, precision.unwrap_or(0))))
}

fn forceescape(v: Value) -> Value {
    Value::from_safe_string(escape_html(&py_str(&v)))
}

/// Jinja's `int` filter: int(value), else int(float(value)), else the default 0.
fn int(v: Value, default: Option<i64>) -> i64 {
    let d = default.unwrap_or(0);
    if let Some(f) = as_float_only(&v) {
        return f.trunc() as i64;
    }
    if let Ok(i) = i64::try_from(v.clone()) {
        return i;
    }
    match v.as_str() {
        Some(s) => s
            .trim()
            .parse::<i64>()
            .ok()
            .or_else(|| s.trim().parse::<f64>().ok().map(|f| f.trunc() as i64))
            .unwrap_or(d),
        None => d,
    }
}

/// A Python `datetime` as templates see it: `isoformat()`, `strftime()`, `tzinfo`, `str()`.
#[derive(Debug, Clone)]
pub struct PyDateTime {
    pub naive: NaiveDateTime,
    pub aware: bool,
}

impl PyDateTime {
    pub fn naive(dt: NaiveDateTime) -> Value {
        Value::from_object(PyDateTime {
            naive: dt,
            aware: false,
        })
    }
    pub fn utc(dt: DateTime<Utc>) -> Value {
        Value::from_object(PyDateTime {
            naive: dt.naive_utc(),
            aware: true,
        })
    }
    pub fn isoformat(&self, sep: char) -> String {
        isoformat(&self.naive, self.aware, sep)
    }
}

/// Python `datetime.isoformat()` for a naive or UTC-aware value.
pub fn isoformat(dt: &NaiveDateTime, aware: bool, sep: char) -> String {
    let mut s = format!(
        "{:04}-{:02}-{:02}{sep}{:02}:{:02}:{:02}",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second()
    );
    let micros = dt.and_utc().timestamp_subsec_micros();
    if micros != 0 {
        let _ = write!(s, ".{micros:06}");
    }
    if aware {
        s.push_str("+00:00");
    }
    s
}

impl Object for PyDateTime {
    fn repr(self: &Arc<Self>) -> ObjectRepr {
        ObjectRepr::Plain
    }

    fn get_value(self: &Arc<Self>, key: &Value) -> Option<Value> {
        match key.as_str()? {
            "tzinfo" => Some(if self.aware {
                Value::from("UTC")
            } else {
                Value::from(())
            }),
            "year" => Some(Value::from(self.naive.year())),
            "month" => Some(Value::from(self.naive.month())),
            "day" => Some(Value::from(self.naive.day())),
            "hour" => Some(Value::from(self.naive.hour())),
            "minute" => Some(Value::from(self.naive.minute())),
            _ => None,
        }
    }

    fn enumerate(self: &Arc<Self>) -> Enumerator {
        Enumerator::NonEnumerable
    }

    fn call_method(
        self: &Arc<Self>,
        _state: &mut State,
        method: &str,
        args: &[Value],
    ) -> Result<Value, Error> {
        match method {
            "isoformat" => {
                let sep = args
                    .first()
                    .and_then(|a| a.as_str())
                    .and_then(|s| s.chars().next())
                    .unwrap_or('T');
                Ok(Value::from(self.isoformat(sep)))
            }
            "strftime" => {
                let fmt = args.first().and_then(|a| a.as_str()).unwrap_or("");
                Ok(Value::from(self.naive.format(fmt).to_string()))
            }
            _ => Err(Error::new(
                ErrorKind::UnknownMethod,
                format!("datetime has no method {method}"),
            )),
        }
    }

    fn render(self: &Arc<Self>, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.isoformat(' '))
    }
}

pub struct Templates {
    env: Environment<'static>,
}

impl Templates {
    pub fn load(root: &Path, globals: BTreeMap<&'static str, Value>) -> Templates {
        let mut env = Environment::new();
        // Jinja's lexer turns every \r\n or \r in template source into "\n"; minijinja does not.
        let dir = root.join("templates");
        env.set_loader(
            move |name: &str| -> std::result::Result<Option<String>, Error> {
                if name.split('/').any(|seg| seg == ".." || seg.contains('\\')) {
                    return Ok(None);
                }
                match std::fs::read_to_string(dir.join(name)) {
                    Ok(src) => Ok(Some(src.replace("\r\n", "\n").replace('\r', "\n"))),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(Error::new(
                        ErrorKind::InvalidOperation,
                        format!("reading template {name}: {e}"),
                    )),
                }
            },
        );
        env.set_auto_escape_callback(|name| {
            if [".html", ".htm", ".xml", ".xhtml", ".svg"]
                .iter()
                .any(|ext| name.ends_with(ext))
            {
                AutoEscape::Html
            } else {
                AutoEscape::None
            }
        });
        env.set_formatter(formatter);
        env.set_unknown_method_callback(minijinja_contrib::pycompat::unknown_method_callback);
        env.add_filter("tojson", tojson);
        env.add_filter("round", round);
        env.add_filter("forceescape", forceescape);
        env.add_filter("int", int);
        for (name, value) in globals {
            env.add_global(name, value);
        }
        Templates { env }
    }

    pub fn render(&self, name: &str, ctx: Value) -> Result<String, Error> {
        self.env.get_template(name)?.render(ctx)
    }
}

/// Keyword arguments as (name, value) pairs in call order, for url_for.
pub fn kwargs_pairs(kwargs: &Kwargs) -> Vec<(String, Value)> {
    kwargs
        .args()
        .map(|k| (k.to_string(), kwargs.peek::<Value>(k).unwrap_or_default()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_str_uses_python_repr() {
        let v = Value::from(vec!["a", "it's", "x\\'\"", "l1\nl2"]);
        // str(['a', "it's", 'x\\\'"', 'l1\nl2']) in Python
        assert_eq!(py_str(&v), r#"['a', "it's", 'x\\\'"', 'l1\nl2']"#);
    }

    #[test]
    fn python_rounding_and_str() {
        assert_eq!(py_round(2.5, 0), 2.0);
        assert_eq!(py_round(0.125, 2), 0.12);
        assert_eq!(py_str(&Value::from(py_round(12.34, 1))), "12.3");
        assert_eq!(py_str(&Value::from(3.0)), "3.0");
        assert_eq!(py_str(&Value::from(3)), "3");
        assert_eq!(py_str(&Value::from(true)), "True");
        assert_eq!(py_str(&Value::from(())), "None");
        assert_eq!(
            escape_html("<a href='x'>&\"</a>"),
            "&lt;a href=&#39;x&#39;&gt;&amp;&#34;&lt;/a&gt;"
        );
    }
}
