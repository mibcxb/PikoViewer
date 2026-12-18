//! OS-backed credential storage for saved network connection passwords.
//!
//! Uses the platform credential store via `keyring`:
//! - Windows Credential Manager
//! - macOS Keychain
//! - Linux Secret Service (D-Bus)
//!
//! Secrets are never written into `settings.json`.

use keyring::Entry;

const SERVICE: &str = "PikoViewer.SMB";

fn entry_for(service: &str, key: &str) -> Result<Entry, String> {
    Entry::new(service, key).map_err(|e| e.to_string())
}

pub(crate) fn save_password_for(service: &str, key: &str, password: &str) -> Result<(), String> {
    let entry = entry_for(service, key)?;
    if password.is_empty() {
        let _ = entry.delete_credential();
        return Ok(());
    }
    entry.set_password(password).map_err(|e| e.to_string())
}

pub(crate) fn load_password_for(service: &str, key: &str) -> Option<String> {
    let entry = Entry::new(service, key).ok()?;
    entry.get_password().ok()
}

pub(crate) fn delete_password_for(service: &str, key: &str) {
    if let Ok(entry) = Entry::new(service, key) {
        let _ = entry.delete_credential();
    }
}

/// Move an inline password into the credential store, clearing it from the
/// connection and marking it saved. A connection without an inline password is
/// left untouched.
pub(crate) fn persist_password(
    service: &str,
    key: &str,
    password: &mut String,
    password_saved: &mut bool,
) -> Result<(), String> {
    if password.is_empty() {
        return Ok(());
    }
    save_password_for(service, key, password)?;
    password.clear();
    *password_saved = true;
    Ok(())
}

/// Resolve the password for a connection: prefer an inline password, otherwise
/// load the saved credential when the connection is marked as saved.
pub(crate) fn effective_password(
    service: &str,
    key: &str,
    password: &str,
    password_saved: bool,
) -> Result<String, String> {
    if !password.is_empty() {
        return Ok(password.to_string());
    }
    if password_saved {
        return load_password_for(service, key).ok_or_else(|| {
            crate::i18n::t("系统凭据库中未找到该连接的密码，请重新添加路径").to_string()
        });
    }
    Ok(String::new())
}

/// Save or replace a saved SMB password. An empty password deletes any stored
/// credential for the key.
pub(crate) fn save_password(key: &str, password: &str) -> Result<(), String> {
    save_password_for(SERVICE, key, password)
}

pub(crate) fn load_password(key: &str) -> Option<String> {
    load_password_for(SERVICE, key)
}

pub(crate) fn delete_password(key: &str) {
    delete_password_for(SERVICE, key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_password_prefers_inline_and_returns_empty_when_unsaved() {
        assert_eq!(
            effective_password("test.service", "key", "inline", false).unwrap(),
            "inline"
        );
        assert_eq!(
            effective_password("test.service", "key", "", false).unwrap(),
            ""
        );
    }

    #[test]
    fn persist_password_ignores_empty_inline_passwords() {
        let mut password = String::new();
        let mut saved = false;
        persist_password("test.service", "key", &mut password, &mut saved).unwrap();
        assert!(password.is_empty());
        assert!(!saved);
    }
}
