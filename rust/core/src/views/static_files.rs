//! Flask `send_static_file` / `send_from_directory` with werkzeug's `send_file`: Content-Type,
//! Content-Disposition, Last-Modified, ETag, conditional GET (304/412) and single byte ranges
//! (206/416). The Cache-Control for `static` is decided in web.rs `after_request`.

use std::time::UNIX_EPOCH;

use axum::http::Method;
use chrono::{DateTime, Utc};

use crate::web::{Ctx, Fail, Resp, Result};

pub async fn send_static_file(cx: &mut Ctx) -> Result<Resp> {
    let filename = cx.view_arg("filename").to_string();
    send_from_static(cx, &filename, None).await
}

/// Flask's static folder as werkzeug names it: `<root>/hookwise/../static`. Only the ETag checksum
/// uses this unnormalised spelling; files are read from `static/` itself, which keeps working once
/// the Python package is gone.
fn flask_static_folder(cx: &Ctx) -> String {
    format!(
        "{}/hookwise/../static",
        cx.app.root.to_string_lossy().trim_end_matches('/')
    )
}

/// `send_from_directory(static_folder, rel, mimetype=...)`.
pub async fn send_from_static(cx: &mut Ctx, rel: &str, mimetype: Option<&str>) -> Result<Resp> {
    let static_root = cx.app.static_assets.root.to_string_lossy().into_owned();
    let (Some(path), Some(flask_path)) = (
        safe_join(&static_root, rel),
        safe_join(&flask_static_folder(cx), rel),
    ) else {
        return Err(Fail::Abort(404));
    };
    let meta = match tokio::fs::metadata(&path).await {
        Ok(m) if m.is_file() => m,
        _ => return Err(Fail::Abort(404)),
    };
    let data = tokio::fs::read(&path).await?;
    // The bytes actually read: a file replaced after the stat must not make the Range slice panic.
    let size = data.len() as u64;
    let since = meta
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    // os.stat().st_mtime: (double)sec + nsec * 1e-9
    let mtime = since.as_secs() as f64 + f64::from(since.subsec_nanos()) * 1e-9;
    let download_name = path.rsplit('/').next().unwrap_or("").to_string();
    let content_type = match mimetype {
        Some(m) => content_type_with_charset(m),
        None => content_type_with_charset(guess_type(&download_name)),
    };
    let mut r = Resp {
        status: 200,
        headers: Vec::new(),
        body: data,
    };
    // shortcut: non-ASCII file names (filename* form) are not handled; static/ has none.
    r.add_header(
        "Content-Disposition",
        &format!("inline; filename={}", quote_header_value(&download_name)),
    );
    r.add_header("Content-Type", &content_type);
    let last_modified = http_date(since.as_secs() as i64);
    r.add_header("Last-Modified", &last_modified);
    r.add_header("Cache-Control", "no-cache");
    let etag = etag_for(mtime, size, &flask_path);
    r.add_header("ETag", &format!("\"{etag}\""));
    if (cx.method == Method::GET || cx.method == Method::HEAD)
        && !make_conditional(cx, &mut r, &etag, &last_modified, size)
    {
        // RequestedRangeNotSatisfiable: Flask answers with werkzeug's default page.
        let mut e = crate::web::werkzeug_error(
            416,
            "Requested Range Not Satisfiable",
            "The server cannot provide the requested range.",
        );
        e.add_header("Content-Range", &format!("bytes */{size}"));
        return Ok(e);
    }
    Ok(r)
}

/// werkzeug's ETag body: `{mtime}-{size}-{adler32(path)}`.
pub fn etag_for(mtime: f64, size: u64, path: &str) -> String {
    format!(
        "{}-{size}-{}",
        crate::pyjson::float_repr(mtime),
        adler32(path.as_bytes())
    )
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// `email.utils.formatdate(ts, usegmt=True)`.
pub fn http_date(secs: i64) -> String {
    DateTime::<Utc>::from_timestamp(secs, 0)
        .unwrap_or_default()
        .format("%a, %d %b %Y %H:%M:%S GMT")
        .to_string()
}

/// werkzeug `parse_date` (RFC 2822, naive means UTC); None when unparsable.
fn parse_date(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc2822(value.trim())
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// posixpath.normpath.
fn normpath(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let initial = if p.starts_with("//") && !p.starts_with("///") {
        2
    } else if p.starts_with('/') {
        1
    } else {
        0
    };
    let mut out: Vec<&str> = Vec::new();
    for comp in p.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        if comp != ".." || (initial == 0 && out.is_empty()) || out.last() == Some(&"..") {
            out.push(comp);
        } else if !out.is_empty() {
            out.pop();
        }
    }
    let joined = format!("{}{}", "/".repeat(initial), out.join("/"));
    if joined.is_empty() {
        ".".into()
    } else {
        joined
    }
}

/// werkzeug `safe_join(directory, untrusted)` on POSIX.
pub fn safe_join(directory: &str, untrusted: &str) -> Option<String> {
    if untrusted.is_empty() {
        return Some(directory.to_string());
    }
    // Defence in depth: werkzeug allows these on POSIX, but no static file has them (NUL is a 404 there too).
    if untrusted.contains(['\\', '\0']) {
        return None;
    }
    let part = normpath(untrusted);
    if part.starts_with('/') || part == ".." || part.starts_with("../") {
        return None;
    }
    Some(if directory.ends_with('/') {
        format!("{directory}{part}")
    } else {
        format!("{directory}/{part}")
    })
}

/// `mimetypes.guess_type` as the recording image answers it, for the types static/ serves.
fn guess_type(name: &str) -> &'static str {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "html" | "htm" => "text/html",
        "txt" => "text/plain",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/vnd.microsoft.icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
}

/// werkzeug `get_content_type(mimetype, "utf-8")`.
fn content_type_with_charset(m: &str) -> String {
    const CHARSET: &[&str] = &[
        "application/ecmascript",
        "application/javascript",
        "application/sql",
        "application/xml",
        "application/xml-dtd",
        "application/xml-external-parsed-entity",
    ];
    if (m.starts_with("text/") || CHARSET.contains(&m) || m.ends_with("+xml"))
        && !m.contains("charset")
    {
        format!("{m}; charset=utf-8")
    } else {
        m.to_string()
    }
}

/// werkzeug `quote_header_value` (token characters stay bare).
fn quote_header_value(v: &str) -> String {
    let token = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c);
    if !v.is_empty() && v.chars().all(token) {
        v.to_string()
    } else {
        format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

/// werkzeug `parse_etags`: (strong, weak, star).
fn parse_etags(value: Option<&str>) -> (Vec<String>, Vec<String>, bool) {
    let Some(value) = value.filter(|v| !v.is_empty()) else {
        return (vec![], vec![], false);
    };
    if value == "*" {
        return (vec![], vec![], true);
    }
    let (mut strong, mut weak) = (Vec::new(), Vec::new());
    for item in value.split(',') {
        let item = item.trim_matches([' ', '\t']);
        let (is_weak, rest) = match item.strip_prefix("W/").or_else(|| item.strip_prefix("w/")) {
            Some(r) => (true, r),
            None => (false, item),
        };
        let tag = if let Some(q) = rest.strip_prefix('"') {
            match q.strip_suffix('"') {
                Some(t) if !t.contains('"') => t,
                _ => continue,
            }
        } else if !rest.is_empty() && !rest.contains(['"', ' ', '\t']) {
            rest
        } else {
            continue;
        };
        if is_weak {
            weak.push(tag.to_string())
        } else {
            strong.push(tag.to_string())
        }
    }
    (strong, weak, false)
}

/// werkzeug `is_resource_modified`.
fn is_resource_modified(cx: &Ctx, etag: &str, last_modified: &str, ignore_if_range: bool) -> bool {
    let mut unmodified = false;
    let last = parse_date(last_modified);
    // If-Range only counts when a Range header came with it.
    let if_range = if !ignore_if_range && cx.header("range").is_some() {
        cx.header("if-range").filter(|v| !v.is_empty())
    } else {
        None
    };
    let (if_range_date, if_range_etag) = match if_range {
        Some(v) => match parse_date(v) {
            Some(d) => (Some(d), None),
            None => (None, Some(unquote_etag(v))),
        },
        None => (None, None),
    };
    let modified_since = match if_range_date {
        Some(d) => Some(d),
        None if if_range_etag.is_some() => cx.header("if-modified-since").and_then(parse_date),
        None => cx.header("if-modified-since").and_then(parse_date),
    };
    if let (Some(since), Some(last)) = (modified_since, last)
        && last <= since
    {
        unmodified = true;
    }
    if let Some(tag) = if_range_etag {
        unmodified = tag == etag;
    } else {
        let (strong, weak, star) = parse_etags(cx.header("if-none-match"));
        if star || !strong.is_empty() || !weak.is_empty() {
            unmodified = star || strong.iter().any(|t| t == etag) || weak.iter().any(|t| t == etag);
        }
        let (strong, weak, star) = parse_etags(cx.header("if-match"));
        if star || !strong.is_empty() || !weak.is_empty() {
            unmodified = !strong.iter().any(|t| t == etag);
        }
    }
    !unmodified
}

fn unquote_etag(v: &str) -> String {
    let start = if v.starts_with("W/") || v.starts_with("w/") {
        2
    } else {
        0
    };
    let rest = &v[start..];
    if rest.len() >= 2 && rest.starts_with('"') && rest.ends_with('"') {
        rest[1..rest.len() - 1].to_string()
    } else {
        rest.to_string()
    }
}

/// werkzeug `parse_range_header` + `Range.range_for_length`: Ok((start, stop)) for one
/// satisfiable range, Err(()) for 416.
fn byte_range(value: &str, length: u64) -> std::result::Result<(u64, u64), ()> {
    let plain_int = |s: &str| -> Option<i64> {
        let digits = s.strip_prefix('-').unwrap_or(s);
        (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    let (units, rng) = value.split_once('=').ok_or(())?;
    let units = units.trim_matches([' ', '\t']).to_lowercase();
    let mut ranges: Vec<(i64, Option<i64>)> = Vec::new();
    let mut last_end: i64 = 0;
    for item in rng.split(',') {
        let item = item.trim_matches([' ', '\t']);
        if !item.contains('-') {
            return Err(());
        }
        if item.starts_with('-') {
            if last_end < 0 {
                return Err(());
            }
            let begin = plain_int(item).ok_or(())?;
            if begin == 0 {
                return Err(());
            }
            ranges.push((begin, None));
            last_end = -1;
        } else {
            let (b, e) = item.split_once('-').ok_or(())?;
            let begin = plain_int(b.trim_matches([' ', '\t'])).ok_or(())?;
            if begin < last_end || last_end < 0 {
                return Err(());
            }
            let e = e.trim_matches([' ', '\t']);
            let end = if e.is_empty() {
                None
            } else {
                let end = plain_int(e).ok_or(())?.saturating_add(1);
                if begin >= end {
                    return Err(());
                }
                Some(end)
            };
            last_end = end.unwrap_or(-1);
            ranges.push((begin, end));
        }
    }
    if units != "bytes" || ranges.len() != 1 {
        return Err(());
    }
    let length = length as i64;
    let (mut start, end) = ranges[0];
    let end = match end {
        Some(e) => e,
        None => {
            if start < 0 {
                start += length;
            }
            length
        }
    };
    // is_byte_range_valid
    if !(0 <= start && start < end && start < length) {
        return Err(());
    }
    Ok((start as u64, end.min(length) as u64))
}

/// `Response.make_conditional(environ, accept_ranges=True, complete_length=size)` plus the
/// entity-header removal werkzeug applies to a 304. False means 416.
fn make_conditional(cx: &Ctx, r: &mut Resp, etag: &str, last_modified: &str, size: u64) -> bool {
    r.add_header("Accept-Ranges", "bytes");
    let mut is206 = false;
    if size > 0
        && let Some(range) = cx.header("range")
        && (cx.header("if-range").is_none()
            || !is_resource_modified(cx, etag, last_modified, false))
    {
        let Ok((start, stop)) = byte_range(range, size) else {
            return false;
        };
        r.body = r.body[start as usize..stop as usize].to_vec();
        r.add_header(
            "Content-Range",
            &format!("bytes {start}-{}/{size}", stop - 1),
        );
        r.status = 206;
        is206 = true;
    }
    if !is206 && !is_resource_modified(cx, etag, last_modified, true) {
        let (strong, weak, star) = parse_etags(cx.header("if-match"));
        r.status = if star || !strong.is_empty() || !weak.is_empty() {
            412
        } else {
            304
        };
    }
    if r.status == 304 {
        r.body.clear();
        const ENTITY: &[&str] = &[
            "allow",
            "content-encoding",
            "content-language",
            "content-length",
            "content-location",
            "content-md5",
            "content-range",
            "content-type",
            "last-modified",
        ];
        r.headers
            .retain(|(k, _)| !ENTITY.contains(&k.to_ascii_lowercase().as_str()));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn werkzeug_etag_and_dates() {
        // Python: f"{1764531191.1234567}-{30706}-{zlib.adler32(path.encode()) & 0xFFFFFFFF}"
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(
            etag_for(1764531191.1234567, 30706, "x"),
            format!("1764531191.1234567-30706-{}", adler32(b"x"))
        );
        assert_eq!(http_date(1764531191), "Sun, 30 Nov 2025 19:33:11 GMT");
        assert_eq!(
            parse_date("Sun, 30 Nov 2025 19:33:11 GMT").map(|d| d.timestamp()),
            Some(1764531191)
        );
    }

    #[test]
    fn paths_and_types() {
        assert_eq!(
            safe_join("/r/hookwise/../static", "css/./style.css").as_deref(),
            Some("/r/hookwise/../static/css/style.css")
        );
        assert_eq!(safe_join("/r/static", "../app.py"), None);
        assert_eq!(safe_join("/r/static", "a/../../x"), None);
        assert_eq!(
            content_type_with_charset(guess_type("a.svg")),
            "image/svg+xml; charset=utf-8"
        );
        assert_eq!(
            content_type_with_charset(guess_type("a.woff2")),
            "font/woff2"
        );
    }

    #[test]
    fn ranges_like_werkzeug() {
        assert_eq!(byte_range("bytes=0-99", 1000), Ok((0, 100)));
        assert_eq!(byte_range("bytes=-16", 1000), Ok((984, 1000)));
        assert_eq!(byte_range("bytes=990-2000", 1000), Ok((990, 1000)));
        assert_eq!(byte_range("bytes=1000-", 1000), Err(()));
        assert_eq!(byte_range("bytes=0-1,5-6", 1000), Err(()));
        assert_eq!(byte_range("bytes=-0", 1000), Err(()));
        assert_eq!(
            byte_range("bytes=5-9223372036854775807", 1000),
            Ok((5, 1000))
        );
        assert_eq!(safe_join("/r/static", "a\\b.css"), None);
        assert_eq!(safe_join("/r/static", "a\0.css"), None);
        assert_eq!(
            parse_etags(Some("\"a\", W/\"b\"")),
            (vec!["a".into()], vec!["b".into()], false)
        );
    }
}
