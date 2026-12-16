//! Runtime UI localization.
//!
//! Chinese source strings are used as lookup keys (the `zh-CN` pack is the
//! identity map). English is embedded as a built-in pack; additional JSON
//! language packs can be dropped into `<data dir>/lang/` using the same schema
//! as winapp-updater (`schema_version`, `code`, `name`, `base`,
//! `translations`).

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

use serde::Deserialize;

const BUILTIN_EN_JSON: &str = include_str!("../locales/en.json");
const MAX_PACK_BYTES: u64 = 256 * 1024;
const MAX_TRANSLATIONS: usize = 4000;
const MAX_KEY_CHARS: usize = 200;
const MAX_VALUE_CHARS: usize = 4000;

#[derive(Clone, Debug)]
struct LocalePack {
    code: String,
    name: String,
    base: String,
    translations: HashMap<String, String>,
}

#[derive(Deserialize)]
struct RawPack {
    #[serde(default)]
    schema_version: u32,
    code: String,
    name: String,
    #[serde(default)]
    base: String,
    translations: HashMap<String, String>,
}

struct I18nState {
    current: String,
    packs: Vec<LocalePack>,
}

static STATE: OnceLock<RwLock<I18nState>> = OnceLock::new();

fn builtin_packs() -> Vec<LocalePack> {
    let en_map: HashMap<String, String> = serde_json::from_str(BUILTIN_EN_JSON).unwrap_or_default();
    vec![
        LocalePack {
            code: "zh-CN".into(),
            name: "简体中文".into(),
            base: String::new(),
            translations: HashMap::new(),
        },
        LocalePack {
            code: "en".into(),
            name: "English".into(),
            base: String::new(),
            translations: en_map,
        },
    ]
}

fn state() -> &'static RwLock<I18nState> {
    STATE.get_or_init(|| {
        RwLock::new(I18nState {
            current: "zh-CN".into(),
            packs: builtin_packs(),
        })
    })
}

fn valid_locale_code(code: &str) -> bool {
    let len = code.len();
    (2..=32).contains(&len)
        && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !code.starts_with('-')
        && !code.ends_with('-')
}

fn parse_pack(text: &str) -> Option<LocalePack> {
    let raw: RawPack = serde_json::from_str(text).ok()?;
    if raw.schema_version != 1 || !valid_locale_code(&raw.code) {
        return None;
    }
    let name = raw.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 120 {
        return None;
    }
    let base = if raw.base.trim().is_empty() {
        "en".to_string()
    } else {
        raw.base.trim().to_string()
    };
    if !valid_locale_code(&base) {
        return None;
    }
    if raw.translations.len() > MAX_TRANSLATIONS {
        return None;
    }
    let mut translations = HashMap::new();
    for (k, v) in raw.translations {
        let kc = k.chars().count();
        let vc = v.chars().count();
        if k.is_empty()
            || kc > MAX_KEY_CHARS
            || vc > MAX_VALUE_CHARS
            || matches!(k.as_str(), "__proto__" | "constructor" | "prototype")
        {
            return None;
        }
        translations.insert(k, v);
    }
    Some(LocalePack {
        code: raw.code,
        name,
        base,
        translations,
    })
}

fn load_custom_packs_from(dir: &Path) -> Vec<LocalePack> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        })
        .collect();
    files.sort();
    let mut packs: Vec<LocalePack> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for path in files {
        if fs::metadata(&path).map(|m| m.len()).unwrap_or(0) > MAX_PACK_BYTES {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Some(pack) = parse_pack(&text) else {
            continue;
        };
        if matches!(pack.code.as_str(), "zh-CN" | "en") || !seen.insert(pack.code.clone()) {
            continue;
        }
        packs.push(pack);
    }
    packs
}

fn env_locale() -> Option<String> {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(v) = std::env::var(key) {
            for part in v.split(':') {
                let part = part.trim();
                if !part.is_empty() {
                    return Some(part.to_string());
                }
            }
        }
    }
    None
}

pub(crate) fn detect_system_locale() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buf = [0u16; 128];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 {
            return String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]);
        }
    }
    if let Some(v) = env_locale() {
        return v.split('.').next().unwrap_or(&v).replace('_', "-");
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
            && out.status.success()
        {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return s.replace('_', "-");
            }
        }
    }
    "en".to_string()
}

fn resolve_locale(requested: &str, packs: &[LocalePack]) -> String {
    let req = requested.trim().to_lowercase();
    if req.is_empty() {
        let sys = detect_system_locale();
        return resolve_locale(&sys, packs);
    }
    if let Some(p) = packs.iter().find(|p| p.code.to_lowercase() == req) {
        return p.code.clone();
    }
    for p in packs {
        let code = p.code.to_lowercase();
        if req == code || req.starts_with(&format!("{code}-")) {
            return p.code.clone();
        }
    }
    if req.starts_with("zh") {
        if (req.contains("tw") || req.contains("hk") || req.contains("mo") || req.contains("hant"))
            && let Some(p) = packs.iter().find(|p| p.code.eq_ignore_ascii_case("zh-TW"))
        {
            return p.code.clone();
        }
        return "zh-CN".into();
    }
    if req.starts_with("en") {
        return "en".into();
    }
    "en".into()
}

pub(crate) fn init(locale_pref: &str, lang_dir: &Path) -> String {
    let mut packs = builtin_packs();
    packs.extend(load_custom_packs_from(lang_dir));
    let current = resolve_locale(locale_pref, &packs);
    if let Ok(mut st) = state().write() {
        st.current = current.clone();
        st.packs = packs;
    }
    current
}

pub(crate) fn available_locales() -> Vec<(String, String)> {
    let st = state().read().ok();
    st.map(|st| {
        st.packs
            .iter()
            .map(|p| (p.code.clone(), p.name.clone()))
            .collect()
    })
    .unwrap_or_else(|| {
        vec![
            ("zh-CN".into(), "简体中文".into()),
            ("en".into(), "English".into()),
        ]
    })
}

pub(crate) fn set_locale(code: &str) -> String {
    let Ok(mut st) = state().write() else {
        return "zh-CN".into();
    };
    let next = resolve_locale(code, &st.packs);
    st.current = next.clone();
    next
}

fn lookup(source: &str, code: &str, packs: &[LocalePack]) -> Option<String> {
    if code == "zh-CN" {
        return Some(source.to_string());
    }
    let pack = packs.iter().find(|p| p.code == code)?;
    if let Some(v) = pack.translations.get(source) {
        return Some(v.clone());
    }
    if !pack.base.is_empty() {
        if let Some(base) = packs.iter().find(|p| p.code == pack.base)
            && let Some(v) = base.translations.get(source)
        {
            return Some(v.clone());
        }
    } else if let Some(base) = packs.iter().find(|p| p.code == "en")
        && let Some(v) = base.translations.get(source)
    {
        return Some(v.clone());
    }
    None
}

/// Translate a Chinese source string into the active locale.
pub(crate) fn t(source: &str) -> String {
    let Ok(st) = state().read() else {
        return source.to_string();
    };
    lookup(source, &st.current, &st.packs).unwrap_or_else(|| source.to_string())
}

/// Translate a template containing `{}`-style placeholders and substitute the
/// supplied string arguments in order.
pub(crate) fn tf(source: &str, args: &[&str]) -> String {
    let template = t(source);
    let mut out = String::with_capacity(template.len());
    let mut rest = template.as_str();
    let mut idx = 0usize;
    while let Some(open) = rest.find('{') {
        let Some(close_rel) = rest[open + 1..].find('}') else {
            break;
        };
        out.push_str(&rest[..open]);
        if let Some(arg) = args.get(idx) {
            out.push_str(arg);
        }
        idx += 1;
        rest = &rest[open + 1 + close_rel + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_packs() {
        assert!(
            parse_pack(r#"{"schema_version":1,"code":"../evil","name":"Bad","translations":{}}"#)
                .is_none()
        );
        assert!(
            parse_pack(r#"{"schema_version":2,"code":"ja","name":"Japanese","translations":{}}"#)
                .is_none()
        );
        assert!(
            parse_pack(r#"{"schema_version":1,"code":"ja","name":"","translations":{}}"#).is_none()
        );
        assert!(
            parse_pack(
                r#"{"schema_version":1,"code":"ja","name":"Bad","base":"../x","translations":{}}"#
            )
            .is_none()
        );
        assert!(
            parse_pack(
                r#"{"schema_version":1,"code":"ja","name":"Bad","translations":{"__proto__":"x"}}"#
            )
            .is_none()
        );
    }

    #[test]
    fn accepts_valid_pack_and_base_fallback() {
        let pack = parse_pack(
            r#"{"schema_version":1,"code":"ja","name":"日本語","base":"en","translations":{"设置":"設定"}}"#,
        )
        .unwrap();
        assert_eq!(pack.code, "ja");
        assert_eq!(
            pack.translations.get("设置").map(String::as_str),
            Some("設定")
        );
        let packs = vec![
            LocalePack {
                code: "en".into(),
                name: "English".into(),
                base: String::new(),
                translations: HashMap::from([("删除".into(), "Delete".into())]),
            },
            pack.clone(),
        ];
        assert_eq!(lookup("设置", "ja", &packs).as_deref(), Some("設定"));
        assert_eq!(lookup("删除", "ja", &packs).as_deref(), Some("Delete"));
        assert_eq!(lookup("删除", "en", &packs).as_deref(), Some("Delete"));
        assert_eq!(lookup("未翻译", "ja", &packs), None);
    }

    #[test]
    fn loads_custom_packs_from_directory() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("ja.json"),
            r#"{"schema_version":1,"code":"ja","name":"日本語","translations":{"设置":"設定"}}"#,
        )
        .unwrap();
        fs::write(dir.path().join("bad.json"), "{bad").unwrap();
        fs::write(dir.path().join("readme.txt"), "ignored").unwrap();
        let packs = load_custom_packs_from(dir.path());
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].code, "ja");
        assert_eq!(packs[0].base, "en");
    }

    #[test]
    fn locale_resolution_falls_back_sensibly() {
        let packs = builtin_packs();
        assert_eq!(resolve_locale("zh-CN", &packs), "zh-CN");
        assert_eq!(resolve_locale("zh_CN.UTF-8", &packs), "zh-CN");
        assert_eq!(resolve_locale("en-US", &packs), "en");
        assert_eq!(resolve_locale("en", &packs), "en");
        assert_eq!(resolve_locale("fr-FR", &packs), "en");
    }

    #[test]
    fn builtin_english_pack_parses() {
        let packs = builtin_packs();
        let en = packs.iter().find(|p| p.code == "en").unwrap();
        assert!(en.translations.len() > 150);
        assert_eq!(
            en.translations.get("设置").map(String::as_str),
            Some("Settings")
        );
    }

    fn parse_rust_string(bytes: &[u8], start: usize) -> Option<(String, usize)> {
        if bytes.get(start) != Some(&b'"') {
            return None;
        }
        let mut out = String::new();
        let mut i = start + 1;
        while i < bytes.len() {
            match bytes[i] {
                b'"' => return Some((out, i + 1)),
                b'\\' => {
                    i += 1;
                    let esc = *bytes.get(i)?;
                    match esc {
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'0' => out.push('\0'),
                        b'\\' => out.push('\\'),
                        b'"' => out.push('"'),
                        b'\'' => out.push('\''),
                        b'u' => {
                            let rest = std::str::from_utf8(&bytes[i + 1..]).ok()?;
                            let close = rest.find('}')?;
                            let hex = rest.strip_prefix('{')?.get(..close)?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            out.push(char::from_u32(code)?);
                            i += 1 + close;
                        }
                        _ => out.push(esc as char),
                    }
                    i += 1;
                }
                _ => {
                    let ch = std::str::from_utf8(&bytes[i..]).ok()?.chars().next()?;
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        None
    }

    fn collect_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }

    #[test]
    fn every_literal_ui_key_has_english_translation() {
        let en: HashMap<String, String> = serde_json::from_str(BUILTIN_EN_JSON).unwrap();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        collect_rs_files(&src, &mut files);
        let mut missing = Vec::new();
        for file in files {
            let full = fs::read_to_string(&file).unwrap();
            let text = full.split("#[cfg(test)]").next().unwrap_or(&full);
            let bytes = text.as_bytes();
            for marker in ["crate::i18n::t(", "crate::i18n::tf("] {
                let mut pos = 0;
                while let Some(rel) = text[pos..].find(marker) {
                    let mut i = pos + rel + marker.len();
                    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if let Some((key, end)) = parse_rust_string(bytes, i) {
                        if !en.contains_key(&key) {
                            missing.push(format!("{}: {}", file.display(), key));
                        }
                        pos = end;
                    } else {
                        pos += rel + marker.len();
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(
            missing.is_empty(),
            "missing locales/en.json entries:\n{}",
            missing.join("\n")
        );
    }
}
