//! jsonpath-ng 1.16 (base grammar, `jsonpath_ng.parse`): lexer, precedence parser and `find`,
//! ported from the installed library (lexer.py, parser.py, jsonpath.py). Matches keep a parent
//! pointer like `DatumInContext`, so callers can use `match.context.value` and object identity.

use std::rc::Rc;

use serde_json::Value as Json;

#[derive(Debug, Clone, PartialEq)]
pub enum Path {
    Root,
    This,
    Parent,
    Fields(Vec<String>),
    Wildcard,
    Index(Vec<i64>),
    Slice(Option<i64>, Option<i64>, Option<i64>),
    Child(Box<Path>, Box<Path>),
    Descendants(Box<Path>, Box<Path>),
    Where(Box<Path>, Box<Path>),
    WhereNot(Box<Path>, Box<Path>),
    Union(Box<Path>, Box<Path>),
    /// `&`: jsonpath-ng raises NotImplementedError on find.
    Intersect(Box<Path>, Box<Path>),
}

/// One match: the value and the datum it was found in (`None` for the root).
#[derive(Debug, Clone)]
pub struct Datum<'a> {
    pub value: &'a Json,
    pub context: Option<Rc<Datum<'a>>>,
}

impl<'a> Datum<'a> {
    /// `match.context.value`.
    pub fn context_value(&self) -> Option<&'a Json> {
        self.context.as_ref().map(|c| c.value)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Lit(char),
    DoubleDot,
    Number(i64),
    Id(String),
    Named(String),
    Where,
    WhereNot,
}

fn is_id_start(c: char) -> bool {
    c.is_ascii_alphabetic()
        || c == '_'
        || c == '@'
        || ('\u{4E00}'..='\u{9FA5}').contains(&c)
        || ('\u{1F600}'..='\u{1F64F}').contains(&c)
}

fn is_id_char(c: char) -> bool {
    is_id_start(c) || c.is_ascii_digit() || c == '-'
}

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c == ' ' || c == '\t' || c == '\n' {
            i += 1;
            continue;
        }
        if is_id_start(c) {
            let start = i;
            while i < chars.len() && is_id_char(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            out.push(match word.as_str() {
                "where" => Tok::Where,
                "wherenot" => Tok::WhereNot,
                _ => Tok::Id(word),
            });
            continue;
        }
        // t_NUMBER: -?\d+ (Python \d is any Unicode decimal; int() accepts them).
        if c.is_numeric() || (c == '-' && chars.get(i + 1).is_some_and(|d| d.is_numeric())) {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i].is_numeric() {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            let n = crate::pyint::parse_int(&text).ok_or("number")?;
            out.push(Tok::Number(i64::try_from(n).map_err(|_| "number")?));
            continue;
        }
        if c == '.' && chars.get(i + 1) == Some(&'.') {
            out.push(Tok::DoubleDot);
            i += 2;
            continue;
        }
        if matches!(c, '\'' | '"' | '`') {
            let mut value = String::new();
            i += 1;
            loop {
                let Some(&d) = chars.get(i) else {
                    return Err("Unexpected EOF in string literal".into());
                };
                if d == '\\' {
                    let Some(&e) = chars.get(i + 1) else {
                        return Err("bad escape".into());
                    };
                    // `\\.` does not match a newline in PLY's regex.
                    if e == '\n' {
                        return Err("bad escape".into());
                    }
                    value.push(e);
                    i += 2;
                } else if d == c {
                    i += 1;
                    break;
                } else {
                    value.push(d);
                    i += 1;
                }
            }
            out.push(if c == '`' {
                Tok::Named(value)
            } else {
                Tok::Id(value)
            });
            continue;
        }
        if "*.[]()$,:|&~".contains(c) {
            out.push(Tok::Lit(c));
            i += 1;
            continue;
        }
        return Err(format!("Unexpected character: {c}"));
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    /// Open parentheses around the current position.
    parens: usize,
}

fn prec(t: &Tok) -> Option<u8> {
    Some(match t {
        Tok::DoubleDot => 2,
        Tok::Lit('.') => 3,
        Tok::Lit('|') => 4,
        Tok::Lit('&') => 5,
        Tok::Where => 6,
        Tok::WhereNot => 7,
        _ => return None,
    })
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.next() == Some(Tok::Lit(c)) {
            Ok(())
        } else {
            Err(format!("expected {c}"))
        }
    }

    fn expr(&mut self, min: u8) -> Result<Path, String> {
        let mut lhs = self.postfix()?;
        while let Some(p) = self.peek().and_then(prec) {
            if p < min {
                break;
            }
            let op = self.next().ok_or("eof")?;
            let rhs = self.expr(p + 1)?;
            let (l, r) = (Box::new(lhs), Box::new(rhs));
            lhs = match op {
                Tok::DoubleDot => Path::Descendants(l, r),
                Tok::Lit('.') => Path::Child(l, r),
                Tok::Lit('|') => Path::Union(l, r),
                Tok::Lit('&') => Path::Intersect(l, r),
                Tok::Where => Path::Where(l, r),
                _ => Path::WhereNot(l, r),
            };
        }
        Ok(lhs)
    }

    fn postfix(&mut self) -> Result<Path, String> {
        let mut p = self.primary()?;
        // An unprecedenced '[' always shifts, so brackets bind tighter than any operator.
        while self.peek() == Some(&Tok::Lit('[')) {
            let b = self.bracket()?;
            p = Path::Child(Box::new(p), Box::new(b));
        }
        Ok(p)
    }

    fn fields(&mut self) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        loop {
            match self.next() {
                Some(Tok::Id(s)) => out.push(s),
                _ => return Err("expected field".into()),
            }
            if self.peek() == Some(&Tok::Lit(','))
                && matches!(self.toks.get(self.pos + 1), Some(Tok::Id(_)))
            {
                self.pos += 1;
            } else {
                return Ok(out);
            }
        }
    }

    fn bracket(&mut self) -> Result<Path, String> {
        self.expect('[')?;
        let p = match self.peek().cloned() {
            Some(Tok::Lit('*')) => {
                self.pos += 1;
                Path::Wildcard
            }
            Some(Tok::Id(_)) => Path::Fields(self.fields()?),
            Some(Tok::Number(_)) | Some(Tok::Lit(':')) => {
                let first = if let Some(Tok::Number(n)) = self.peek().cloned() {
                    self.pos += 1;
                    Some(n)
                } else {
                    None
                };
                if self.peek() == Some(&Tok::Lit(':')) {
                    self.pos += 1;
                    let end = self.maybe_int();
                    let step = if self.peek() == Some(&Tok::Lit(':')) {
                        self.pos += 1;
                        self.maybe_int()
                    } else {
                        None
                    };
                    Path::Slice(first, end, step)
                } else {
                    let mut idx = vec![first.ok_or("index")?];
                    while self.peek() == Some(&Tok::Lit(',')) {
                        self.pos += 1;
                        match self.next() {
                            Some(Tok::Number(n)) => idx.push(n),
                            _ => return Err("index".into()),
                        }
                    }
                    Path::Index(idx)
                }
            }
            _ => return Err("bad bracket".into()),
        };
        self.expect(']')?;
        Ok(p)
    }

    fn maybe_int(&mut self) -> Option<i64> {
        if let Some(Tok::Number(n)) = self.peek().cloned() {
            self.pos += 1;
            Some(n)
        } else {
            None
        }
    }

    fn primary(&mut self) -> Result<Path, String> {
        match self.peek().cloned() {
            Some(Tok::Lit('$')) => {
                self.pos += 1;
                Ok(Path::Root)
            }
            Some(Tok::Lit('*')) => {
                self.pos += 1;
                Ok(Path::Wildcard)
            }
            Some(Tok::Number(n)) => {
                self.pos += 1;
                Ok(Path::Fields(vec![n.to_string()]))
            }
            Some(Tok::Id(_)) => Ok(Path::Fields(self.fields()?)),
            Some(Tok::Named(n)) => {
                self.pos += 1;
                match n.as_str() {
                    "this" => Ok(Path::This),
                    "parent" => Ok(Path::Parent),
                    _ => Err(format!("Unknown named operator `{n}`")),
                }
            }
            Some(Tok::Lit('[')) => self.bracket(),
            Some(Tok::Lit('(')) => {
                self.pos += 1;
                // Each level recurses through expr/postfix/primary; the cap keeps that off the
                // stack limit (deviation: jsonpath-ng parses deeper nesting).
                self.parens += 1;
                if self.parens > MAX_PARENS {
                    return Err("RecursionError".into());
                }
                let p = self.expr(0)?;
                self.expect(')')?;
                self.parens -= 1;
                Ok(p)
            }
            _ => Err("Parse error".into()),
        }
    }
}

/// `jsonpath_ng.parse(s)`; Err where it raises.
pub fn parse(s: &str) -> Result<Path, String> {
    let toks = lex(s)?;
    // Bounds the parser's and the tree's recursion before anything is built (stored paths are
    // user input); Python fails such paths too, with RecursionError, which resolve turns into None.
    if toks.len() > MAX_TOKENS {
        return Err("RecursionError".into());
    }
    let mut p = Parser {
        toks,
        pos: 0,
        parens: 0,
    };
    let path = p.expr(0)?;
    if p.pos != p.toks.len() {
        return Err("Parse error".into());
    }
    if depth(&path) > MAX_DEPTH {
        return Err("RecursionError".into());
    }
    Ok(path)
}

const MAX_TOKENS: usize = 2000;
const MAX_PARENS: usize = 100;
/// Nesting depth find recurses through (Python's own limit is ~1000 frames).
const MAX_DEPTH: usize = 256;

fn depth(p: &Path) -> usize {
    match p {
        Path::Child(l, r)
        | Path::Descendants(l, r)
        | Path::Where(l, r)
        | Path::WhereNot(l, r)
        | Path::Union(l, r)
        | Path::Intersect(l, r) => 1 + depth(l).max(depth(r)),
        _ => 1,
    }
}

/// `path.find(data)`; Err where jsonpath-ng raises (`parent` of the root, `&`).
pub fn find<'a>(path: &Path, data: &'a Json) -> Result<Vec<Rc<Datum<'a>>>, String> {
    find_in(
        path,
        Rc::new(Datum {
            value: data,
            context: None,
        }),
    )
}

fn child<'a>(value: &'a Json, ctx: &Rc<Datum<'a>>) -> Rc<Datum<'a>> {
    Rc::new(Datum {
        value,
        context: Some(ctx.clone()),
    })
}

fn find_in<'a>(path: &Path, d: Rc<Datum<'a>>) -> Result<Vec<Rc<Datum<'a>>>, String> {
    Ok(match path {
        Path::Root => {
            let mut cur = d;
            while let Some(c) = cur.context.clone() {
                cur = c;
            }
            vec![Rc::new(Datum {
                value: cur.value,
                context: None,
            })]
        }
        Path::This => vec![d],
        Path::Parent => vec![d.context.clone().ok_or("AssertionError")?],
        Path::Fields(names) => match d.value {
            Json::Object(m) => names
                .iter()
                .filter_map(|n| m.get(n).map(|v| child(v, &d)))
                .collect(),
            _ => vec![],
        },
        Path::Wildcard => match d.value {
            Json::Array(a) => a.iter().map(|v| child(v, &d)).collect(),
            Json::Object(m) => m.values().map(|v| child(v, &d)).collect(),
            _ => vec![],
        },
        Path::Index(idx) => match d.value {
            Json::Array(a) => {
                let len = a.len() as i64;
                idx.iter()
                    .filter(|i| !a.is_empty() && -len <= **i && **i < len)
                    .map(|i| {
                        child(
                            &a[if *i < 0 {
                                (len + i) as usize
                            } else {
                                *i as usize
                            }],
                            &d,
                        )
                    })
                    .collect()
            }
            _ => vec![],
        },
        Path::Slice(start, end, step) => match d.value {
            Json::Array(a) if *step != Some(0) => slice_indices(a.len(), *start, *end, *step)
                .into_iter()
                .map(|i| child(&a[i], &d))
                .collect(),
            _ => vec![],
        },
        Path::Child(l, r) => {
            let mut out = Vec::new();
            for sub in find_in(l, d)? {
                out.extend(find_in(r, sub)?);
            }
            out
        }
        Path::Descendants(l, r) => {
            let mut out = Vec::new();
            let mut stack: Vec<Rc<Datum<'a>>> = find_in(l, d)?;
            stack.reverse();
            while let Some(cur) = stack.pop() {
                out.extend(find_in(r, cur.clone())?);
                match cur.value {
                    Json::Array(a) => stack.extend(a.iter().rev().map(|v| child(v, &cur))),
                    Json::Object(m) => stack.extend(m.values().rev().map(|v| child(v, &cur))),
                    _ => {}
                }
            }
            out
        }
        Path::Where(l, r) => {
            let mut out = Vec::new();
            for sub in find_in(l, d)? {
                if !find_in(r, sub.clone())?.is_empty() {
                    out.push(sub);
                }
            }
            out
        }
        Path::WhereNot(l, r) => {
            let mut out = Vec::new();
            for sub in find_in(l, d)? {
                if find_in(r, sub.clone())?.is_empty() {
                    out.push(sub);
                }
            }
            out
        }
        Path::Union(l, r) => {
            let mut out = find_in(l, d.clone())?;
            out.extend(find_in(r, d)?);
            out
        }
        Path::Intersect(..) => return Err("NotImplementedError".into()),
    })
}

/// Python `range(0, len)[start:end:step]`.
fn slice_indices(
    len: usize,
    start: Option<i64>,
    end: Option<i64>,
    step: Option<i64>,
) -> Vec<usize> {
    let len = len as i64;
    let step = step.unwrap_or(1);
    let clamp = |v: i64, lo: i64, hi: i64| v.max(lo).min(hi);
    let norm = |v: i64, lo: i64, hi: i64| {
        if v < 0 {
            clamp(v + len, lo, hi)
        } else {
            clamp(v, lo, hi)
        }
    };
    let mut out = Vec::new();
    if step > 0 {
        let (mut i, e) = (
            start.map_or(0, |s| norm(s, 0, len)),
            end.map_or(len, |e| norm(e, 0, len)),
        );
        while i < e {
            out.push(i as usize);
            let Some(n) = i.checked_add(step) else { break };
            i = n;
        }
    } else {
        let (mut i, e) = (
            start.map_or(len - 1, |s| norm(s, -1, len - 1)),
            end.map_or(-1, |e| norm(e, -1, len - 1)),
        );
        while i > e {
            out.push(i as usize);
            let Some(n) = i.checked_add(step) else { break };
            i = n;
        }
    }
    out
}

/// `resolve_jsonpath(data, path)` (utils.py): the first match's value, None on no match or error.
pub fn resolve<'a>(data: &'a Json, path: &str) -> Option<&'a Json> {
    if path.is_empty() {
        return None;
    }
    let p = parse(path).ok()?;
    find(&p, data).ok()?.first().map(|m| m.value)
}

/// Whether a diagnostics JSONPath stays cheap (`bounded_jsonpath_allowed`).
pub fn bounded_allowed(path: &str) -> bool {
    path.chars().count() <= 256 && path.matches("..").count() <= 1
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
    resolve(data, path).map_or_else(|| "None".to_string(), crate::pyjson::py_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn vals(path: &str, data: &Json) -> Vec<Json> {
        find(&parse(path).unwrap(), data)
            .unwrap()
            .into_iter()
            .map(|m| m.value.clone())
            .collect()
    }

    #[test]
    fn parent_matches_jsonpath_ng_1_16() {
        // Values from jsonpath-ng 1.16.0 on the same document.
        let d = json!({"a": {"b": [1, 2, {"c": 3}]}, "m": {"n": {"o": 1}}, "r": [{"s": 1, "t": {"u": 2}}, {"s": 2}]});
        let b = json!([1, 2, {"c": 3}]);
        let r = json!([{"s": 1, "t": {"u": 2}}, {"s": 2}]);
        assert_eq!(vals("$.a.b.`parent`", &d), vec![d["a"].clone()]);
        assert_eq!(vals("$.a.b[2].c.`parent`", &d), vec![json!({"c": 3})]);
        assert_eq!(vals("$.m.n.o.`parent`.`parent`", &d), vec![d["m"].clone()]);
        assert_eq!(
            vals("$.r[*].s.`parent`", &d),
            vec![r[0].clone(), r[1].clone()]
        );
        assert_eq!(vals("$.r[*].t.u.`parent`.`parent`", &d), vec![r[0].clone()]);
        assert_eq!(vals("$..u.`parent`", &d), vec![json!({"u": 2})]);
        assert_eq!(vals("$.a.`parent`", &d), vec![d.clone()]);
        assert_eq!(vals("a.b[0].`parent`", &d), vec![b.clone()]);
        assert_eq!(vals("$.r[*].`parent`", &d), vec![r.clone(), r.clone()]);
        assert_eq!(vals("$.m.*.`parent`", &d), vec![d["m"].clone()]);
        assert_eq!(vals("$.a.b[*].`parent`", &d), vec![b.clone(), b.clone(), b]);
        assert!(find(&parse("$.`parent`").unwrap(), &d).is_err());
    }

    #[test]
    fn huge_steps_and_deep_paths_do_not_panic() {
        let d = json!({"a": [1, 2, 3]});
        let big = i64::MAX;
        assert_eq!(vals(&format!("$.a[0::{big}]"), &d), vec![json!(1)]);
        assert_eq!(vals(&format!("$.a[::-{big}]"), &d), vec![json!(3)]);
        let deep = format!("$.{}", vec!["a"; 5000].join("."));
        assert!(parse(&deep).is_err() && resolve(&d, &deep).is_none());
        let nested = format!("{}a{}", "(".repeat(5000), ")".repeat(5000));
        assert!(parse(&nested).is_err());
        // The deepest nesting allowed parses without overflowing the stack; one more is refused.
        let edge = format!("{}a{}", "(".repeat(MAX_PARENS), ")".repeat(MAX_PARENS));
        assert!(parse(&edge).is_ok());
        let over = format!("({edge})");
        assert!(parse(&over).is_err());
        // The deepest chain allowed is evaluated without overflowing the stack.
        let chain = format!("$.{}", vec!["a"; MAX_DEPTH - 2].join("."));
        assert!(parse(&chain).is_ok() && resolve(&d, &chain).is_none());
    }

    #[test]
    fn finds_like_jsonpath_ng() {
        let d = json!({"a": {"b": [1, 2, {"c": 3}]}, "heartbeat": {"status": 0}, "x-y": 5, "Results": [{"S": "high"}, {"S": "low"}]});
        assert_eq!(vals("heartbeat.status", &d), vec![json!(0)]);
        assert_eq!(vals("$.a.b[0]", &d), vec![json!(1)]);
        assert_eq!(vals("$.a.b[-1].c", &d), vec![json!(3)]);
        assert_eq!(vals("$.a.b[*]", &d).len(), 3);
        assert_eq!(vals("$.a.b[0:2]", &d), vec![json!(1), json!(2)]);
        assert_eq!(vals("$..c", &d), vec![json!(3)]);
        assert_eq!(
            vals("$.Results[*].S", &d),
            vec![json!("high"), json!("low")]
        );
        assert_eq!(vals("$.x-y", &d), vec![json!(5)]);
        assert_eq!(vals("$['a'].b[1]", &d), vec![json!(2)]);
        assert_eq!(vals("$.*", &d).len(), 4);
        assert!(vals("$.a[0]", &d).is_empty());
        assert!(vals("$.nope", &d).is_empty());
        assert!(parse("$.a[").is_err());
        assert!(parse("$.a b").is_err());
        assert!(find(&parse("$.a & $.b").unwrap(), &d).is_err());
        assert_eq!(resolve(&d, "monitor.name"), None);
        // match.context is the containing object; the same object for sibling fields.
        let m = find(&parse("$.Results[*].S").unwrap(), &d).unwrap();
        assert!(std::ptr::eq(
            m[0].context_value().unwrap(),
            &d["Results"][0]
        ));
        // Precedence: '|' binds tighter than '.', brackets bind tightest.
        assert_eq!(
            parse("a.b|c").unwrap(),
            Path::Child(
                Box::new(Path::Fields(vec!["a".into()])),
                Box::new(Path::Union(
                    Box::new(Path::Fields(vec!["b".into()])),
                    Box::new(Path::Fields(vec!["c".into()]))
                ))
            )
        );
        assert_eq!(slice_indices(5, None, None, Some(-2)), vec![4, 2, 0]);
        assert_eq!(slice_indices(5, Some(-2), None, None), vec![3, 4]);
    }
}
