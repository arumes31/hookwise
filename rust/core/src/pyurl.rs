//! Python `urllib.parse.urlsplit` / `urlunsplit` for the URL checks the app makes.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Split {
    pub scheme: String,
    pub netloc: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
}

impl Split {
    /// `.hostname`: lowercased host without userinfo, port or IPv6 brackets.
    pub fn hostname(&self) -> Option<String> {
        let host = self
            .netloc
            .rsplit_once('@')
            .map_or(self.netloc.as_str(), |(_, h)| h);
        let host = if let Some(rest) = host.strip_prefix('[') {
            rest.split_once(']').map_or(rest, |(h, _)| h)
        } else {
            host.split_once(':').map_or(host, |(h, _)| h)
        };
        if host.is_empty() {
            None
        } else {
            Some(host.to_lowercase())
        }
    }
    pub fn userinfo(&self) -> Option<&str> {
        self.netloc.rsplit_once('@').map(|(u, _)| u)
    }
    pub fn username(&self) -> Option<&str> {
        self.userinfo()
            .map(|u| u.split_once(':').map_or(u, |(n, _)| n))
    }
    pub fn password(&self) -> Option<&str> {
        self.userinfo()
            .and_then(|u| u.split_once(':').map(|(_, p)| p))
    }
    /// `.port`: None when absent; Err for a non-numeric or out-of-range port.
    #[allow(clippy::result_unit_err)]
    pub fn port(&self) -> Result<Option<u16>, ()> {
        let host = self
            .netloc
            .rsplit_once('@')
            .map_or(self.netloc.as_str(), |(_, h)| h);
        let after = if host.starts_with('[') {
            host.split_once(']').map(|(_, r)| r).unwrap_or("")
        } else {
            host
        };
        match after.rsplit_once(':') {
            None => Ok(None),
            Some((_, "")) => Ok(None),
            Some((_, p)) => {
                if !p.chars().all(|c| c.is_ascii_digit()) {
                    return Err(());
                }
                p.parse::<u32>()
                    .ok()
                    .filter(|n| *n <= 65535)
                    .map(|n| Some(n as u16))
                    .ok_or(())
            }
        }
    }
}

const SCHEME_CHARS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+-.";

pub fn urlsplit(url: &str) -> Split {
    // Python strips leading C0/space and removes tab/CR/LF anywhere.
    let url: String = url
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let mut rest = url.as_str();
    let mut s = Split::default();
    if let Some(i) = rest.find(':')
        && i > 0
        && rest[..i]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
        && rest[..i].chars().all(|c| SCHEME_CHARS.contains(c))
    {
        s.scheme = rest[..i].to_lowercase();
        rest = &rest[i + 1..];
    }
    if let Some(r) = rest.strip_prefix("//") {
        let end = r.find(['/', '?', '#']).unwrap_or(r.len());
        s.netloc = r[..end].to_string();
        rest = &r[end..];
    }
    if let Some((before, frag)) = rest.split_once('#') {
        s.fragment = frag.to_string();
        rest = before;
    }
    if let Some((before, q)) = rest.split_once('?') {
        s.query = q.to_string();
        rest = before;
    }
    s.path = rest.to_string();
    s
}

pub fn urlunsplit(scheme: &str, netloc: &str, path: &str, query: &str, fragment: &str) -> String {
    let mut url = path.to_string();
    if !netloc.is_empty()
        || (!scheme.is_empty()
            && ["http", "https", "ftp", "ws", "wss", "file"].contains(&scheme)
            && url.starts_with("//"))
    {
        if !url.is_empty() && !url.starts_with('/') {
            url = format!("/{url}");
        }
        url = format!("//{netloc}{url}");
    }
    if !scheme.is_empty() {
        url = format!("{scheme}:{url}");
    }
    if !query.is_empty() {
        url = format!("{url}?{query}");
    }
    if !fragment.is_empty() {
        url = format!("{url}#{fragment}");
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_like_python() {
        let s = urlsplit("HTTPS://User:pw@Example.COM:8443/a/b?x=1#f");
        assert_eq!(s.scheme, "https");
        assert_eq!(s.netloc, "User:pw@Example.COM:8443");
        assert_eq!(s.hostname().as_deref(), Some("example.com"));
        assert_eq!(s.port(), Ok(Some(8443)));
        assert_eq!(
            (s.path.as_str(), s.query.as_str(), s.fragment.as_str()),
            ("/a/b", "x=1", "f")
        );
        assert_eq!(
            urlunsplit("https", "h", "/v4_6_release", "", ""),
            "https://h/v4_6_release"
        );
    }
}
