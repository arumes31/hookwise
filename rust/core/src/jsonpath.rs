//! `utils.resolve_jsonpath` with jsonpath-ng 1.16 semantics (`jsonpath_ng.parse`), and Python
//! `str()` of the JSON values it returns.
//!
//! Supported grammar, as jsonpath-ng parses it: `$`, `` `this` ``, field names (bare, quoted,
//! comma lists, numbers as names), `*`, `..`, `.`, `[n, m]`, `[a:b:c]`, `[*]`, `['x', "y"]`,
//! parentheses, `where`, `wherenot`, `|`, `&`. `` `parent` `` is the one construct left out; it
//! resolves to None (as any parse error does).

use serde_json::Value as Json;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Id(String),
    Num(i64),
    DoubleDot,
    Where,
    WhereNot,
    Named(String),
    Lit(char),
}

fn is_id_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '@' || ('\u{4E00}'..='\u{9FA5}').contains(&c) || ('\u{1F600}'..='\u{1F64F}').contains(&c)
}

fn is_id_cont(c: char) -> bool {
    is_id_start(c) || c.is_ascii_digit() || c == '-'
}

fn lex(s: &str) -> Option<Vec<Tok>> {
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < cs.len() {
        let c = cs[i];
        if c == ' ' || c == '\t' {
            i += 1;
        } else if is_id_start(c) {
            let st = i;
            while i < cs.len() && is_id_cont(cs[i]) {
                i += 1;
            }
            let w: String = cs[st..i].iter().collect();
            out.push(match w.as_str() {
                "where" => Tok::Where,
                "wherenot" => Tok::WhereNot,
                _ => Tok::Id(w),
            });
        } else if c.is_ascii_digit() || (c == '-' && cs.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let st = i;
            i += 1;
            while i < cs.len() && cs[i].is_ascii_digit() {
                i += 1;
            }
            let w: String = cs[st..i].iter().collect();
            out.push(Tok::Num(w.parse().ok()?));
        } else if c == '\'' || c == '"' || c == '`' {
            let q = c;
            i += 1;
            let mut v = String::new();
            loop {
                let ch = *cs.get(i)?;
                if ch == '\\' {
                    v.push(*cs.get(i + 1)?);
                    i += 2;
                } else if ch == q {
                    i += 1;
                    break;
                } else {
                    v.push(ch);
                    i += 1;
                }
            }
            out.push(if q == '`' { Tok::Named(v) } else { Tok::Id(v) });
        } else if c == '.' && cs.get(i + 1) == Some(&'.') {
            out.push(Tok::DoubleDot);
            i += 2;
        } else if "*.[]()$,:|&~".contains(c) {
            out.push(Tok::Lit(c));
            i += 1;
        } else {
            return None;
        }
    }
    Some(out)
}

#[derive(Debug, Clone)]
enum Path {
    Root,
    This,
    Fields(Vec<String>),
    Wildcard,
    Index(Vec<i64>),
    Slice(Option<i64>, Option<i64>, Option<i64>),
    Child(Box<Path>, Box<Path>),
    Descendants(Box<Path>, Box<Path>),
    Where(Box<Path>, Box<Path>),
    WhereNot(Box<Path>, Box<Path>),
    Union(Box<Path>, Box<Path>),
    Intersect(Box<Path>, Box<Path>),
}

struct Parser {
    t: Vec<Tok>,
    p: usize,
}

/// Binding power of the binary operators (PLY precedence list: later = tighter).
fn bp(t: &Tok) -> Option<u8> {
    match t {
        Tok::DoubleDot => Some(2),
        Tok::Lit('.') => Some(3),
        Tok::Lit('|') => Some(4),
        Tok::Lit('&') => Some(5),
        Tok::Where => Some(6),
        Tok::WhereNot => Some(7),
        _ => None,
    }
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.p)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.p).cloned();
        self.p += 1;
        t
    }
    fn expect(&mut self, c: char) -> Option<()> {
        (self.next()? == Tok::Lit(c)).then_some(())
    }

    fn expr(&mut self, min: u8) -> Option<Path> {
        let mut left = self.postfix()?;
        while let Some(op) = self.peek().cloned() {
            let Some(b) = bp(&op) else { break };
            if b < min {
                break;
            }
            self.p += 1;
            let right = self.expr(b + 1)?;
            let (l, r) = (Box::new(left), Box::new(right));
            left = match op {
                Tok::DoubleDot => Path::Descendants(l, r),
                Tok::Lit('.') => Path::Child(l, r),
                Tok::Lit('|') => Path::Union(l, r),
                Tok::Lit('&') => Path::Intersect(l, r),
                Tok::Where => Path::Where(l, r),
                _ => Path::WhereNot(l, r),
            };
        }
        Some(left)
    }

    fn postfix(&mut self) -> Option<Path> {
        let mut p = self.primary()?;
        while self.peek() == Some(&Tok::Lit('[')) {
            self.p += 1;
            let inner = self.bracket()?;
            p = Path::Child(Box::new(p), Box::new(inner));
        }
        Some(p)
    }

    fn fields(&mut self, first: String) -> Option<Vec<String>> {
        let mut v = vec![first];
        while self.peek() == Some(&Tok::Lit(',')) {
            self.p += 1;
            match self.next()? {
                Tok::Id(s) => v.push(s),
                _ => return None,
            }
        }
        Some(v)
    }

    /// After '[': fields, indices or a slice, then ']'.
    fn bracket(&mut self) -> Option<Path> {
        let r = match self.peek()?.clone() {
            Tok::Id(s) => {
                self.p += 1;
                Path::Fields(self.fields(s)?)
            }
            Tok::Lit('*') => {
                self.p += 1;
                Path::Wildcard
            }
            Tok::Num(n) if self.t.get(self.p + 1) != Some(&Tok::Lit(':')) => {
                self.p += 1;
                let mut v = vec![n];
                while self.peek() == Some(&Tok::Lit(',')) {
                    self.p += 1;
                    match self.next()? {
                        Tok::Num(m) => v.push(m),
                        _ => return None,
                    }
                }
                Path::Index(v)
            }
            _ => {
                let a = self.maybe_int();
                self.expect(':')?;
                let b = self.maybe_int();
                let c = if self.peek() == Some(&Tok::Lit(':')) {
                    self.p += 1;
                    self.maybe_int()
                } else {
                    None
                };
                Path::Slice(a, b, c)
            }
        };
        self.expect(']')?;
        Some(r)
    }

    fn maybe_int(&mut self) -> Option<i64> {
        if let Some(Tok::Num(n)) = self.peek().cloned() {
            self.p += 1;
            Some(n)
        } else {
            None
        }
    }

    fn primary(&mut self) -> Option<Path> {
        match self.next()? {
            Tok::Id(s) => Some(Path::Fields(self.fields(s)?)),
            Tok::Num(n) => Some(Path::Fields(vec![n.to_string()])),
            Tok::Lit('*') => Some(Path::Wildcard),
            Tok::Lit('$') => Some(Path::Root),
            Tok::Named(n) if n == "this" => Some(Path::This),
            Tok::Lit('[') => self.bracket(),
            Tok::Lit('(') => {
                let e = self.expr(0)?;
                self.expect(')')?;
                Some(e)
            }
            _ => None,
        }
    }
}

fn parse(s: &str) -> Option<Path> {
    let mut p = Parser { t: lex(s)?, p: 0 };
    let e = p.expr(0)?;
    (p.p == p.t.len()).then_some(e)
}

/// A match: the value and the root it was found under (for `$` inside `where`).
fn find<'a>(path: &Path, v: &'a Json, root: &'a Json) -> Vec<&'a Json> {
    match path {
        Path::Root => vec![root],
        Path::This => vec![v],
        Path::Fields(fs) => match v {
            Json::Object(m) => fs.iter().filter_map(|f| m.get(f)).collect(),
            _ => vec![],
        },
        Path::Wildcard => match v {
            Json::Array(a) => a.iter().collect(),
            Json::Object(m) => m.values().collect(),
            _ => vec![],
        },
        Path::Index(ix) => match v {
            Json::Array(a) if !a.is_empty() => {
                let n = a.len() as i64;
                ix.iter().filter(|i| -n <= **i && **i < n).map(|i| &a[if *i < 0 { (n + i) as usize } else { *i as usize }]).collect()
            }
            _ => vec![],
        },
        Path::Slice(a, b, c) => match v {
            Json::Array(arr) => {
                if *c == Some(0) {
                    return vec![];
                }
                py_slice(arr.len() as i64, *a, *b, *c).into_iter().map(|i| &arr[i]).collect()
            }
            _ => vec![],
        },
        Path::Child(l, r) => find(l, v, root).into_iter().flat_map(|m| find(r, m, root)).collect(),
        Path::Descendants(l, r) => {
            let mut out = Vec::new();
            let mut stack: Vec<&Json> = find(l, v, root).into_iter().rev().collect();
            while let Some(d) = stack.pop() {
                out.extend(find(r, d, root));
                match d {
                    Json::Array(a) => stack.extend(a.iter().rev()),
                    Json::Object(m) => stack.extend(m.values().rev()),
                    _ => {}
                }
            }
            out
        }
        Path::Where(l, r) => find(l, v, root).into_iter().filter(|m| !find(r, m, root).is_empty()).collect(),
        Path::WhereNot(l, r) => find(l, v, root).into_iter().filter(|m| find(r, m, root).is_empty()).collect(),
        Path::Union(l, r) => {
            let mut out = find(l, v, root);
            out.extend(find(r, v, root));
            out
        }
        Path::Intersect(..) => vec![],
    }
}

/// Python `range(n)[a:b:c]`.
fn py_slice(n: i64, a: Option<i64>, b: Option<i64>, c: Option<i64>) -> Vec<usize> {
    let step = c.unwrap_or(1);
    let norm = |x: i64, lo: i64, hi: i64| {
        let x = if x < 0 { x + n } else { x };
        x.clamp(lo, hi)
    };
    let mut out = Vec::new();
    if step > 0 {
        let start = a.map_or(0, |x| norm(x, 0, n));
        let stop = b.map_or(n, |x| norm(x, 0, n));
        let mut i = start;
        while i < stop {
            out.push(i as usize);
            i += step;
        }
    } else {
        let start = a.map_or(n - 1, |x| norm(x, -1, n - 1));
        let stop = b.map_or(-1, |x| norm(x, -1, n - 1));
        let mut i = start;
        while i > stop {
            out.push(i as usize);
            i += step;
        }
    }
    out
}

/// Whether a diagnostics JSONPath stays cheap (`bounded_jsonpath_allowed`).
pub fn bounded_allowed(path: &str) -> bool {
    path.chars().count() <= 256 && path.matches("..").count() <= 1
}

/// `resolve_jsonpath(data, path)`: the first match, None when nothing matches or the path is invalid.
pub fn resolve<'a>(data: &'a Json, path: &str) -> Option<&'a Json> {
    if path.is_empty() {
        return None;
    }
    let p = parse(path)?;
    find(&p, data, data).into_iter().next()
}

/// `resolve_jsonpath(..., bounded=True)`.
pub fn resolve_bounded<'a>(data: &'a Json, path: &str) -> Option<&'a Json> {
    if !bounded_allowed(path) {
        return None;
    }
    resolve(data, path)
}

/// `str(resolve_jsonpath(data, path))` ("None" when unresolved).
pub fn resolve_str(data: &Json, path: &str) -> String {
    resolve(data, path).map_or_else(|| "None".to_string(), py_str)
}

/// Python `str()` of a value `json.loads` produced.
pub fn py_str(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        _ => py_repr(v),
    }
}

/// Python `repr()` of a value `json.loads` produced.
pub fn py_repr(v: &Json) -> String {
    match v {
        Json::Null => "None".into(),
        Json::Bool(true) => "True".into(),
        Json::Bool(false) => "False".into(),
        Json::Number(n) => {
            let t = crate::pyjson::number(n);
            match t.as_str() {
                "Infinity" => "inf".into(),
                "-Infinity" => "-inf".into(),
                "NaN" => "nan".into(),
                _ => t,
            }
        }
        Json::String(s) => crate::pyrepr::repr_str(s),
        Json::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Json::Object(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("{}: {}", crate::pyrepr::repr_str(k), py_repr(v))).collect::<Vec<_>>().join(", ")),
    }
}

/// Python truthiness of a JSON value.
pub fn truthy(v: &Json) -> bool {
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Json::String(s) => !s.is_empty(),
        Json::Array(a) => !a.is_empty(),
        Json::Object(m) => !m.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn r(d: &Json, p: &str) -> String {
        resolve(d, p).map_or("<none>".into(), py_str)
    }

    #[test]
    fn jsonpath_ng_semantics() {
        let d: Json = crate::pyjson::loads(r#"{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}, "a": [{"b": 1}, {"b": 2.50}], "x-y": true, "0": "zero", "n": null}"#).unwrap();
        assert_eq!(r(&d, "heartbeat.status"), "0");
        assert_eq!(r(&d, "$.heartbeat.status"), "0");
        assert_eq!(r(&d, "$.a[1].b"), "2.5");
        assert_eq!(r(&d, "$.a[-1].b"), "2.5");
        assert_eq!(r(&d, "$.a[5]"), "<none>");
        assert_eq!(r(&d, "$..b"), "1");
        assert_eq!(r(&d, "$.a[*].b"), "1");
        assert_eq!(r(&d, "$.a[1:]"), "{'b': 2.5}");
        assert_eq!(r(&d, "$['monitor']['name']"), "web-1");
        assert_eq!(r(&d, "$.x-y"), "True");
        assert_eq!(r(&d, "$.0"), "zero");
        assert_eq!(r(&d, "$.n"), "None");
        assert_eq!(r(&d, "$.*"), "{'status': 0}");
        assert_eq!(r(&d, "$.missing"), "<none>");
        assert_eq!(r(&d, "$.a[?(@.b)]"), "<none>");
        assert_eq!(r(&d, "$..name"), "web-1");
        assert_eq!(r(&d, "$.monitor.name.x"), "<none>");
        assert_eq!(r(&d, "monitor,heartbeat"), "{'name': 'web-1'}");
        assert_eq!(resolve_str(&d, "$.a"), "[{'b': 1}, {'b': 2.5}]");
        assert_eq!(py_str(&json!({"k": "it's", "l": [true, null]})), r#"{'k': "it's", 'l': [True, None]}"#);
    }
}
