//! Stored-secret formats shared with the Python app: Fernet columns (utils.get_fernet),
//! werkzeug password hashes, pyotp TOTP.

use std::sync::OnceLock;

use anyhow::{Result, anyhow, bail};
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use sha2::{Digest, Sha256};

const PUBLISHED_KEY_DIGESTS: &[&str] =
    &["023a65e6c03391603749bbe6d333c98ea7a93b0dc5d164e1e79c275eb5b99f49"];
const TEST_KEY_DIGESTS: &[&str] =
    &["a9242bb5b6ba398c000d70ad480fd1aafb6a2c70ac6b0fd4eea2129709e94a9a"];

pub fn reject_published_encryption_key(key: &str) -> Result<()> {
    let digest = hex::encode(Sha256::digest(key.trim().as_bytes()));
    let testing = std::env::var("TESTING").unwrap_or_default().to_lowercase() == "true";
    if PUBLISHED_KEY_DIGESTS.contains(&digest.as_str())
        || (TEST_KEY_DIGESTS.contains(&digest.as_str()) && !testing)
    {
        tracing::error!(
            "ENCRYPTION_KEY is a publicly known key; generate a new one and rotate stored secrets."
        );
        bail!(
            "ENCRYPTION_KEY is publicly known. Generate a new key and run 'flask rotate-encryption-key' with the old key in OLD_ENCRYPTION_KEY."
        );
    }
    Ok(())
}

static FERNET: OnceLock<std::result::Result<fernet::Fernet, String>> = OnceLock::new();

pub fn fernet() -> Result<&'static fernet::Fernet> {
    FERNET
        .get_or_init(|| {
            let key = std::env::var("ENCRYPTION_KEY")
                .map_err(|_| "ENCRYPTION_KEY environment variable is not set.".to_string())?;
            reject_published_encryption_key(&key).map_err(|e| e.to_string())?;
            // The lenient decoding below also accepts a published key wrapped in quotes or other noise.
            if let Some(canonical) = python_b64_canonical(key.as_bytes()) {
                reject_published_encryption_key(&canonical).map_err(|e| e.to_string())?;
            }
            fernet_from_key(&key).ok_or_else(|| {
                "Invalid ENCRYPTION_KEY: Fernet key must be 32 url-safe base64-encoded bytes."
                    .to_string()
            })
        })
        .as_ref()
        .map_err(|e| {
            // Logged on every use: without a key every stored secret is unreadable.
            tracing::error!("{e}");
            anyhow!("{e}")
        })
}

/// `base64.urlsafe_b64decode` as `cryptography` uses it on Python 3.14 (binascii.a2b_base64, non-strict):
/// `-_` and `+/` both count, characters outside the alphabet (whitespace, a trailing `\r` from a CRLF .env
/// file, quotes) are skipped, `=` never ends decoding, unused trailing bits are ignored, and the input must
/// end on a complete group or one completed by trailing `=` (checked against CPython 3.14.8).
pub fn python_b64_decode(raw: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(raw.len() * 3 / 4);
    let (mut quad_pos, mut left, mut pads) = (0u8, 0u8, 0u8);
    for &c in raw {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => {
                pads = pads.saturating_add(1);
                continue;
            }
            _ => continue,
        };
        pads = 0;
        match quad_pos {
            0 => {
                left = v;
                quad_pos = 1;
            }
            1 => {
                out.push((left << 2) | (v >> 4));
                left = v & 0x0f;
                quad_pos = 2;
            }
            2 => {
                out.push((left << 4) | (v >> 2));
                left = v & 0x03;
                quad_pos = 3;
            }
            _ => {
                out.push((left << 6) | v);
                quad_pos = 0;
            }
        }
    }
    // "cannot be 1 more than a multiple of 4" / "Incorrect padding".
    (quad_pos == 0 || (quad_pos >= 2 && pads >= 4 - quad_pos)).then_some(out)
}

/// The canonical padded url-safe form of what Python would decode (the form the `fernet` crate accepts).
pub fn python_b64_canonical(raw: &[u8]) -> Option<String> {
    use base64::Engine;
    Some(base64::engine::general_purpose::URL_SAFE.encode(python_b64_decode(raw)?))
}

/// `Fernet(key)`: accepts every key Python accepted (the crate alone refuses `+/`, whitespace and quotes).
pub fn fernet_from_key(key: &str) -> Option<fernet::Fernet> {
    fernet::Fernet::new(&python_b64_canonical(key.as_bytes())?)
}

/// `Fernet.decrypt(token)` without a TTL. The crate always refuses tokens dated more than 60 s ahead;
/// Python checks that only when a TTL is given, so tokens written while a clock ran ahead stay readable.
pub fn fernet_decrypt(f: &fernet::Fernet, token: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let raw = python_b64_decode(token.as_bytes())?;
    let stamped = u64::from_be_bytes(raw.get(1..9)?.try_into().ok()?);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // The stamp is unauthenticated here: keep `current_time + 60` inside the crate from overflowing.
    let current = now.max(stamped).min(u64::MAX - 60);
    let token = base64::engine::general_purpose::URL_SAFE.encode(raw);
    f.decrypt_at_time(&token, None, current).ok()
}

/// `encrypt_string`: empty stays empty.
pub fn encrypt_string(plain: &str) -> Result<String> {
    if plain.is_empty() {
        return Ok(String::new());
    }
    Ok(fernet()?.encrypt(plain.as_bytes()))
}

/// `decrypt_string`: empty stays empty; an undecryptable token is an error.
pub fn decrypt_string(token: &str) -> Result<String> {
    if token.is_empty() {
        return Ok(String::new());
    }
    let raw = fernet_decrypt(fernet()?, token)
        .ok_or_else(|| anyhow!("Encrypted secret could not be decrypted"))?;
    String::from_utf8(raw).map_err(|_| anyhow!("Encrypted secret could not be decrypted"))
}

/// `ensure_encrypted`: a value that already decrypts is kept as it is.
pub fn ensure_encrypted(value: &str) -> Result<String> {
    if value.is_empty() {
        return Ok(String::new());
    }
    if fernet_decrypt(fernet()?, value).is_some() {
        return Ok(value.to_string());
    }
    encrypt_string(value)
}

const SALT_CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// werkzeug `generate_password_hash` default: `scrypt:32768:8:1$<16 chars>$<hex>`.
pub fn generate_password_hash(password: &str) -> String {
    use rand::RngExt;
    let mut rng = rand::rng();
    let salt: String = (0..16)
        .map(|_| SALT_CHARS[rng.random_range(0..SALT_CHARS.len())] as char)
        .collect();
    let hash = scrypt_hex(password, &salt, 32768, 8, 1).expect("valid scrypt parameters");
    format!("scrypt:32768:8:1${salt}${hash}")
}

/// `generate_password_hash` on the blocking pool: scrypt must not stall the async workers.
pub async fn hash_password(password: &str) -> Result<String> {
    let password = password.to_string();
    Ok(tokio::task::spawn_blocking(move || generate_password_hash(&password)).await?)
}

/// `check_password_hash` on the blocking pool.
pub async fn verify_password(stored: &str, password: &str) -> Result<bool> {
    let (stored, password) = (stored.to_string(), password.to_string());
    Ok(tokio::task::spawn_blocking(move || check_password_hash(&stored, &password)).await?)
}

fn scrypt_hex(password: &str, salt: &str, n: u64, r: u32, p: u32) -> Result<String> {
    let log_n = n.trailing_zeros() as u8;
    if 1u64 << log_n != n {
        bail!("scrypt n must be a power of two");
    }
    let params = scrypt::Params::new(log_n, r, p).map_err(|e| anyhow!("{e}"))?;
    let mut out = [0u8; 64];
    scrypt::scrypt(password.as_bytes(), salt.as_bytes(), &params, &mut out)
        .map_err(|e| anyhow!("{e}"))?;
    Ok(hex::encode(out))
}

/// werkzeug `check_password_hash` for the scrypt and pbkdf2 methods it has produced.
pub fn check_password_hash(stored: &str, password: &str) -> bool {
    let mut parts = stored.splitn(3, '$');
    let (Some(method), Some(salt), Some(hash)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let computed = match method.split(':').collect::<Vec<_>>().as_slice() {
        ["scrypt", rest @ ..] => {
            let n = rest.first().and_then(|v| v.parse().ok()).unwrap_or(32768);
            let r = rest.get(1).and_then(|v| v.parse().ok()).unwrap_or(8);
            let p = rest.get(2).and_then(|v| v.parse().ok()).unwrap_or(1);
            scrypt_hex(password, salt, n, r, p).ok()
        }
        ["pbkdf2", rest @ ..] => {
            let digest = rest.first().copied().unwrap_or("sha256");
            let iterations: u32 = rest
                .get(1)
                .and_then(|v| v.parse().ok())
                .unwrap_or(1_000_000);
            match digest {
                "sha256" => {
                    let mut out = [0u8; 32];
                    pbkdf2::pbkdf2_hmac::<Sha256>(
                        password.as_bytes(),
                        salt.as_bytes(),
                        iterations,
                        &mut out,
                    );
                    Some(hex::encode(out))
                }
                "sha512" => {
                    let mut out = [0u8; 64];
                    pbkdf2::pbkdf2_hmac::<sha2::Sha512>(
                        password.as_bytes(),
                        salt.as_bytes(),
                        iterations,
                        &mut out,
                    );
                    Some(hex::encode(out))
                }
                _ => None,
            }
        }
        _ => None,
    };
    computed.is_some_and(|c| constant_eq(c.as_bytes(), hash.as_bytes()))
}

pub fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// pyotp `random_base32()`: 32 characters.
pub fn random_base32() -> String {
    use rand::RngExt;
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut rng = rand::rng();
    (0..32)
        .map(|_| ALPHABET[rng.random_range(0..32)] as char)
        .collect()
}

fn totp_at(secret: &str, counter: u64) -> Option<String> {
    let mut padded = secret.to_uppercase();
    while !padded.len().is_multiple_of(8) {
        padded.push('=');
    }
    // Like pyotp (Python's b32decode), accept trailing nonzero bits in the last symbol.
    let mut key = vec![0u8; base32::RFC4648.decoded_length(&padded).ok()?];
    match base32::RFC4648.decode_buf(&padded, &mut key) {
        Ok(_) | Err(base32::Error::Noncanonical { .. }) => {}
        Err(_) => return None,
    }
    let mut mac = Hmac::<Sha1>::new_from_slice(&key).ok()?;
    mac.update(&counter.to_be_bytes());
    let h = mac.finalize().into_bytes();
    let off = (h[19] & 0xf) as usize;
    let code = (u32::from(h[off] & 0x7f) << 24)
        | (u32::from(h[off + 1]) << 16)
        | (u32::from(h[off + 2]) << 8)
        | u32::from(h[off + 3]);
    Some(format!("{:06}", code % 1_000_000))
}

/// pyotp `TOTP(secret).verify(otp, valid_window=1)`.
pub fn totp_verify(secret: &str, otp: &str, window: i64) -> bool {
    let now = crate::flask_session::now_secs() as i64 / 30;
    (-window..=window).any(|d| {
        totp_at(secret, (now + d) as u64).is_some_and(|c| constant_eq(c.as_bytes(), otp.as_bytes()))
    })
}

/// pyotp `provisioning_uri(name, issuer_name)`.
pub fn totp_provisioning_uri(secret: &str, name: &str, issuer: &str) -> String {
    let q = |s: &str| crate::web::quote(s, "");
    format!(
        "otpauth://totp/{}:{}?secret={secret}&issuer={}",
        q(issuer),
        q(name),
        q(issuer)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_decodes_like_python_314() {
        // Expected values from base64.urlsafe_b64decode on CPython 3.14.8 (the Python release).
        let k = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
        let hex = |s: &str| python_b64_decode(s.as_bytes()).map(hex::encode);
        let key_hex = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
        assert_eq!(hex(k).as_deref(), Some(key_hex));
        assert_eq!(hex(&format!(" \"{k}\"\r\n")).as_deref(), Some(key_hex));
        assert_eq!(
            hex(&format!("{k}x")).as_deref(),
            Some(&*format!("{key_hex}31"))
        );
        assert_eq!(
            hex(&format!("{}B=", "A".repeat(42))).as_deref(),
            Some(&*"00".repeat(32))
        );
        for (input, want) in [
            ("QUJD", Some("414243")),
            ("QUI=", Some("4142")),
            ("QUI==", Some("4142")),
            ("QUJD====", Some("414243")),
            ("QUJD=QUJD", Some("414243414243")),
            ("QUI=x", Some("414231")),
            ("QUI", None),
            ("QUJDx", None),
            ("QUI=QUJD", None),
            ("QQ=x", None),
            ("QUJDQQ", None),
            ("QUI==QQ==", None),
        ] {
            assert_eq!(hex(input).as_deref(), want, "{input}");
        }
        assert!(python_b64_decode(&[b'='; 300]).is_some());
    }

    #[test]
    fn forged_far_future_stamp_does_not_overflow() {
        use base64::Engine;
        let f = fernet::Fernet::new(&fernet::Fernet::generate_key()).unwrap();
        let mut forged = vec![0x80];
        forged.extend([0xff; 8]);
        forged.extend([0u8; 48]);
        let token = base64::engine::general_purpose::URL_SAFE.encode(forged);
        assert!(fernet_decrypt(&f, &token).is_none());
    }

    #[test]
    fn keys_and_tokens_decode_like_cryptography() {
        // A key from `openssl rand -base64 32` (`+/`), with a CRLF .env's `\r` or quotes: Python accepted all.
        let key = fernet::Fernet::generate_key();
        let std_alphabet = key.replace('-', "+").replace('_', "/");
        for variant in [
            key.clone(),
            std_alphabet.clone(),
            format!("{key}\r"),
            format!("\"{key}\""),
            format!(" {std_alphabet}\n"),
        ] {
            let f = fernet_from_key(&variant).expect("Python accepts this key");
            let token = fernet::Fernet::new(&key).unwrap().encrypt(b"secret");
            assert_eq!(fernet_decrypt(&f, &token).as_deref(), Some(&b"secret"[..]));
        }
        assert!(fernet_from_key("too-short").is_none());

        // A token dated an hour ahead (a clock that ran fast): the crate refuses it, Python does not.
        let f = fernet::Fernet::new(&key).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let ahead = f.encrypt_at_time(b"later", now + 3600);
        assert!(f.decrypt(&ahead).is_err());
        assert_eq!(fernet_decrypt(&f, &ahead).as_deref(), Some(&b"later"[..]));
        // Tampering still fails.
        let mut bad = ahead.clone().into_bytes();
        let i = bad.len() - 5;
        bad[i] = if bad[i] == b'A' { b'B' } else { b'A' };
        assert!(fernet_decrypt(&f, std::str::from_utf8(&bad).unwrap()).is_none());
    }

    #[test]
    fn werkzeug_hashes_verify() {
        // Our scrypt default round-trips; a werkzeug "pbkdf2:sha256:<iterations>$salt$hex" hash
        // (built here with salt "salt", 1000 iterations) verifies too.
        let h = generate_password_hash("secret");
        assert!(check_password_hash(&h, "secret"));
        assert!(!check_password_hash(&h, "nope"));
        let mut out = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<Sha256>(b"pw", b"salt", 1000, &mut out);
        assert!(check_password_hash(
            &format!("pbkdf2:sha256:1000$salt${}", hex::encode(out)),
            "pw"
        ));
    }

    #[test]
    fn totp_rfc6238_vector() {
        // RFC 6238 SHA-1 secret "12345678901234567890" at T=59s -> 94287082 (8 digits) -> 287082.
        let secret = base32::RFC4648_NOPAD.encode(b"12345678901234567890");
        assert_eq!(totp_at(&secret, 1).as_deref(), Some("287082"));
    }

    #[test]
    fn totp_accepts_noncanonical_and_rejects_invalid_secrets() {
        // The two secrets differ only in the unused trailing bit of the last symbol (both are
        // b"abcdefgh"); pyotp, via Python's b32decode, accepts both.
        assert!(totp_at("MFRGGZDFMZTWQ", 1).is_some());
        assert_eq!(totp_at("MFRGGZDFMZTWR", 1), totp_at("MFRGGZDFMZTWQ", 1));
        assert!(totp_at("jbswy3dpehpk3pxp", 1).is_some());
        assert!(totp_at("not base32!", 1).is_none());
        assert!(totp_at("ABC", 1).is_none());
    }
}
