//! Python `ipaddress` checks: `ip_address(x) in ip_network(range)` with strict networks.

use std::net::IpAddr;

use tokio_rustls::rustls::pki_types::CertificateDer;
use tokio_rustls::rustls::pki_types::pem::PemObject;

/// Extra TLS trust anchors on top of the bundled webpki roots: the PEM certificates in the files
/// named by REQUESTS_CA_BUNDLE (requests) and SSL_CERT_FILE (Python's ssl module), when set.
/// Read once; an unreadable file is logged and skipped.
pub fn extra_ca_certs() -> &'static [CertificateDer<'static>] {
    static CERTS: std::sync::LazyLock<Vec<CertificateDer<'static>>> =
        std::sync::LazyLock::new(|| {
            let mut out = Vec::new();
            for var in ["REQUESTS_CA_BUNDLE", "SSL_CERT_FILE"] {
                let Some(path) = std::env::var(var).ok().filter(|p| !p.is_empty()) else {
                    continue;
                };
                match std::fs::read(&path) {
                    Ok(pem) => {
                        let certs = pem_certs(&pem);
                        tracing::info!("{var}: {} CA certificate(s) from {path}", certs.len());
                        out.extend(certs);
                    }
                    Err(e) => tracing::warn!("{var}: CA bundle {path} not read: {e}"),
                }
            }
            out
        });
    &CERTS
}

/// TLS client settings: ring, the bundled webpki roots, plus `extra_ca_certs()` when `with_extras`.
pub fn rustls_config(with_extras: bool) -> tokio_rustls::rustls::ClientConfig {
    let mut roots = tokio_rustls::rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    if with_extras {
        let (added, ignored) = roots.add_parsable_certificates(extra_ca_certs().iter().cloned());
        if ignored > 0 {
            tracing::warn!("{ignored} extra CA certificate(s) ignored ({added} added)");
        }
    }
    let provider = std::sync::Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
    tokio_rustls::rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("TLS versions")
        .with_root_certificates(roots)
        .with_no_client_auth()
}

/// A reqwest client builder with reqwest 0.12's `rustls-tls` behaviour (0.13 defaults to aws-lc
/// and the OS trust store): ring, webpki roots (+ extra CAs when `with_extras`), ALPN http/1.1.
pub fn http_client(with_extras: bool) -> reqwest::ClientBuilder {
    let mut tls = rustls_config(with_extras);
    tls.alpn_protocols = vec![b"http/1.1".to_vec()];
    reqwest::Client::builder().tls_backend_preconfigured(tls)
}

/// The CERTIFICATE blocks of a PEM bundle (other blocks and broken ones are skipped).
pub fn pem_certs(pem: &[u8]) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(pem)
        .filter_map(Result::ok)
        .collect()
}

/// None when `range` is not a valid strict network (Python raises ValueError).
pub fn parse_network(range: &str) -> Option<(IpAddr, u8)> {
    let (addr, prefix) = match range.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (range, None),
    };
    let ip: IpAddr = addr.parse().ok()?;
    let max = if ip.is_ipv4() { 32 } else { 128 };
    let prefix: u8 = match prefix {
        None => max,
        Some(p) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            p.parse().ok().filter(|n| *n <= max)?
        }
        Some(p) if ip.is_ipv4() => netmask_prefix(p)?,
        Some(_) => return None,
    };
    if masked(ip, prefix) != ip {
        return None;
    }
    Some((ip, prefix))
}

fn netmask_prefix(mask: &str) -> Option<u8> {
    let m: std::net::Ipv4Addr = mask.parse().ok()?;
    let bits = u32::from(m);
    let ones = bits.leading_ones();
    if bits.checked_shl(ones).unwrap_or(0) == 0 {
        Some(ones as u8)
    } else {
        None
    }
}

pub fn masked(ip: IpAddr, prefix: u8) -> IpAddr {
    match ip {
        IpAddr::V4(v) => {
            let m = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            IpAddr::V4((u32::from(v) & m).into())
        }
        IpAddr::V6(v) => {
            let m = if prefix == 0 {
                0
            } else {
                u128::MAX << (128 - prefix)
            };
            IpAddr::V6((u128::from(v) & m).into())
        }
    }
}

/// `ip_address(addr) in ip_network(range)`; None when the network is invalid.
pub fn ip_in_network(addr: IpAddr, range: &str) -> Option<bool> {
    let (net, prefix) = parse_network(range)?;
    if net.is_ipv4() != addr.is_ipv4() {
        return Some(false);
    }
    Some(masked(addr, prefix) == net)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CA: &str = "-----BEGIN CERTIFICATE-----
MIIBjDCCATOgAwIBAgIUBVo8+CDuHnuLBdw9Zvyv8LIKGFYwCgYIKoZIzj0EAwIw
GzEZMBcGA1UEAwwQaG9va3dpc2UtdGVzdC1jYTAgFw0yNjEyMDExNDUzMThaGA8y
MTI2MTEwNzE0NTMxOFowGzEZMBcGA1UEAwwQaG9va3dpc2UtdGVzdC1jYTBZMBMG
ByqGSM49AgEGCCqGSM49AwEHA0IABMqYK8f9QsiF0IJ0+DXz2Mi5CO3n7AWirAq/
zWnS87m2sFpUPmoDkvcazvQxdIUacPHUUP63n5Z4tWs4WHntOX6jUzBRMB0GA1Ud
DgQWBBQp72sKVE8ibja6wQoPPb/c/C+9KDAfBgNVHSMEGDAWgBQp72sKVE8ibja6
wQoPPb/c/C+9KDAPBgNVHRMBAf8EBTADAQH/MAoGCCqGSM49BAMCA0cAMEQCIF3C
IAtjT/Rr7nnYyGX42EYp68t2qKgTDMaTQ8/1Q8OqAiAm2elIxFQJetBw+eUdHQid
rhssueQEVz2EFJZeaXKSzA==
-----END CERTIFICATE-----
";

    #[test]
    fn ca_bundle_certificates_are_trust_anchors() {
        let bundle = format!(
            "# comment\n{TEST_CA}-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n{TEST_CA}"
        );
        let certs = pem_certs(bundle.as_bytes());
        assert_eq!(certs.len(), 2);
        let mut roots = tokio_rustls::rustls::RootCertStore::empty();
        assert_eq!(roots.add_parsable_certificates(certs), (2, 0));
        assert!(reqwest::Certificate::from_der(pem_certs(TEST_CA.as_bytes())[0].as_ref()).is_ok());
        assert!(pem_certs(b"not a pem").is_empty());
    }

    #[test]
    fn http_clients_accept_the_preconfigured_rustls_config() {
        // reqwest downcasts the config at build(): a rustls version split would fail here.
        assert!(http_client(true).build().is_ok());
        assert!(http_client(false).build().is_ok());
    }

    #[test]
    fn strict_networks() {
        let a: IpAddr = "10.1.2.3".parse().unwrap();
        assert_eq!(ip_in_network(a, "10.0.0.0/8"), Some(true));
        assert_eq!(ip_in_network(a, "10.0.0.1/8"), None);
        assert_eq!(ip_in_network(a, "10.1.2.3"), Some(true));
        assert_eq!(ip_in_network(a, "192.168.0.0/16"), Some(false));
        assert_eq!(ip_in_network(a, "::/0"), Some(false));
    }
}
