//! Text fields of a multipart/form-data body (file parts are read by the views that take uploads).

/// (name, value) for every part without a filename.
pub fn fields(content_type: &str, body: &[u8]) -> Vec<(String, String)> {
    parts(content_type, body)
        .into_iter()
        .filter(|p| p.filename.is_none())
        .map(|p| (p.name, String::from_utf8_lossy(&p.data).into_owned()))
        .collect()
}

pub struct Part {
    pub name: String,
    pub filename: Option<String>,
    pub data: Vec<u8>,
}

/// RFC 2046 allows 1 to 70 characters; the limit also bounds the cost of every search for it.
fn boundary(content_type: &str) -> Option<&str> {
    content_type
        .split(';')
        .find_map(|p| p.trim().strip_prefix("boundary="))
        .map(|b| b.trim_matches('"'))
        .filter(|b| (1..=70).contains(&b.len()))
}

pub fn parts(content_type: &str, body: &[u8]) -> Vec<Part> {
    let Some(b) = boundary(content_type) else {
        return Vec::new();
    };
    let delim = format!("--{b}").into_bytes();
    let mut out = Vec::new();
    let mut pos = match find(body, &delim, 0) {
        Some(p) => p + delim.len(),
        None => return out,
    };
    loop {
        if body.get(pos..pos + 2) == Some(b"--") {
            break;
        }
        pos += 2; // CRLF after the delimiter
        let Some(head_end) = find(body, b"\r\n\r\n", pos) else {
            break;
        };
        let head = String::from_utf8_lossy(&body[pos..head_end]).into_owned();
        let data_start = head_end + 4;
        let Some(next) = find(body, &delim, data_start) else {
            break;
        };
        let data = body[data_start..next.saturating_sub(2).max(data_start)].to_vec();
        let mut name = String::new();
        let mut filename = None;
        for line in head.lines() {
            if line.to_ascii_lowercase().starts_with("content-disposition") {
                for attr in line.split(';').skip(1) {
                    let attr = attr.trim();
                    if let Some(v) = attr.strip_prefix("name=") {
                        name = v.trim_matches('"').to_string();
                    } else if let Some(v) = attr.strip_prefix("filename=") {
                        filename = Some(v.trim_matches('"').to_string());
                    }
                }
            }
        }
        out.push(Part {
            name,
            filename,
            data,
        });
        pos = next + delim.len();
    }
    out
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if from > hay.len() {
        return None;
    }
    hay[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + from)
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_fields_and_files() {
        let body = b"--X\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--X\r\nContent-Disposition: form-data; name=\"f\"; filename=\"b.txt\"\r\n\r\nhi\r\n--X--\r\n";
        let p = super::parts("multipart/form-data; boundary=X", body);
        assert_eq!(p.len(), 2);
        assert_eq!(
            super::fields("multipart/form-data; boundary=X", body),
            vec![("a".to_string(), "1".to_string())]
        );
        assert_eq!(p[1].data, b"hi");
    }

    #[test]
    fn boundary_length_is_limited() {
        let count = |len: usize| {
            let b = "b".repeat(len);
            let body = format!(
                "--{b}\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--{b}--\r\n"
            );
            super::parts(
                &format!("multipart/form-data; boundary={b}"),
                body.as_bytes(),
            )
            .len()
        };
        assert_eq!([0, 1, 70, 71].map(count), [0, 1, 1, 0]);
    }
}
