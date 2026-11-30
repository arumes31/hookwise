//! Microsoft Entra ID sign-in (auth_entra.py): configuration and the client secret file.

/// `_secret_lesen`: the client secret comes only from a mounted file.
pub fn read_secret(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    match std::fs::read_to_string(path) {
        Ok(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
        Err(_) => {
            tracing::error!("Entra: Secret-Datei {path} nicht lesbar");
            None
        }
    }
}
