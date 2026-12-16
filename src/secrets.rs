//! OS-backed credential storage for saved SMB passwords.
//!
//! Uses the platform credential store via `keyring`:
//! - Windows Credential Manager
//! - macOS Keychain
//! - Linux Secret Service (D-Bus)
//!
//! Secrets are never written into `settings.json`.

use keyring::Entry;

const SERVICE: &str = "PikoViewer.SMB";

fn entry(key: &str) -> Result<Entry, String> {
    Entry::new(SERVICE, key).map_err(|e| e.to_string())
}

/// Save or replace a saved SMB password. An empty password deletes any stored
/// credential for the key.
pub(crate) fn save_password(key: &str, password: &str) -> Result<(), String> {
    let entry = entry(key)?;
    if password.is_empty() {
        let _ = entry.delete_credential();
        return Ok(());
    }
    entry.set_password(password).map_err(|e| e.to_string())
}

pub(crate) fn load_password(key: &str) -> Option<String> {
    let entry = Entry::new(SERVICE, key).ok()?;
    entry.get_password().ok()
}

pub(crate) fn delete_password(key: &str) {
    if let Ok(entry) = Entry::new(SERVICE, key) {
        let _ = entry.delete_credential();
    }
}
