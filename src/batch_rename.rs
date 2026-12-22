//! Batch rename planning and two-phase execution for local files.
#![allow(dead_code)]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::paths::{io_path, is_local_file, normalize_path, unique_temp_file};

#[derive(Clone, Debug, Default)]
pub(crate) struct BatchRenamePlan {
    pub(crate) operations: Vec<(PathBuf, PathBuf)>,
    pub(crate) unchanged: usize,
}

pub(crate) fn expand_template(template: &str, stem: &str, index: u32) -> Result<String, String> {
    let template = template.trim();
    if template.is_empty() {
        return Err(crate::i18n::t("模板不能为空"));
    }
    let mut out = String::new();
    let mut rest = template;
    while let Some(pos) = rest.find('{') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        if let Some(stripped) = after.strip_prefix("{name}") {
            out.push_str(stem);
            rest = stripped;
        } else if let Some(stripped) = after.strip_prefix("{n}") {
            out.push_str(&index.to_string());
            rest = stripped;
        } else if let Some(end) = after.find('}') {
            let inner = &after[1..end];
            if let Some(width_str) = inner.strip_prefix("n:")
                && !width_str.is_empty()
                && width_str.len() <= 2
                && width_str.chars().all(|c| c.is_ascii_digit())
                && let Ok(width) = width_str.parse::<usize>()
                && (1..=6).contains(&width)
            {
                out.push_str(&format!("{:0width$}", index, width = width));
                rest = &after[end + 1..];
                continue;
            }
            out.push('{');
            rest = &after[1..];
        } else {
            out.push_str(after);
            rest = "";
        }
    }
    out.push_str(rest);
    let out = out.trim().to_string();
    if out.is_empty() {
        return Err(crate::i18n::t("文件名不能为空"));
    }
    Ok(out)
}

pub(crate) fn validate_stem(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(crate::i18n::t("文件名不能为空"));
    }
    if name == "." || name == ".." {
        return Err(crate::i18n::t("文件名无效"));
    }
    if name.chars().any(|c| {
        c.is_control() || matches!(c, '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*')
    }) {
        return Err(crate::i18n::t("文件名包含非法字符"));
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err(crate::i18n::t("文件名不能以点或空格结尾"));
    }
    let base = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if RESERVED.contains(&base.as_str()) {
        return Err(crate::i18n::t("文件名为保留名称"));
    }
    Ok(())
}

fn path_key(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    #[cfg(any(windows, target_os = "macos"))]
    let s = s.to_lowercase();
    s.trim_end_matches('/').to_string()
}

fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(io_path(path)).is_ok()
}

struct Candidate {
    source: PathBuf,
    target: PathBuf,
    target_name: String,
    source_key: String,
    target_key: String,
}

pub(crate) fn plan_batch_rename(
    paths: &[PathBuf],
    template: &str,
    start: u32,
    step: u32,
) -> Result<BatchRenamePlan, String> {
    if step == 0 {
        return Err(crate::i18n::t("步长必须为正整数"));
    }
    let files: Vec<&PathBuf> = paths.iter().filter(|p| is_local_file(p)).collect();
    if files.is_empty() {
        return Err(crate::i18n::t("仅支持本地文件"));
    }
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut unchanged = 0usize;
    for (pos, source) in files.iter().enumerate() {
        let pos_u32 = u32::try_from(pos).map_err(|_| crate::i18n::t("序号超出范围"))?;
        let index = pos_u32
            .checked_mul(step)
            .and_then(|v| v.checked_add(start))
            .ok_or_else(|| crate::i18n::t("序号超出范围"))?;
        let Some(file_name) = source.file_name().and_then(|s| s.to_str()) else {
            return Err(crate::i18n::t("文件名无效"));
        };
        let stem = source
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let ext = source
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();
        let new_stem = expand_template(template, &stem, index)?;
        validate_stem(&new_stem)?;
        let new_name = format!("{new_stem}{ext}");
        let Some(parent) = source.parent() else {
            return Err(crate::i18n::t("文件名无效"));
        };
        let parent_norm = normalize_path(parent);
        let source_key = path_key(&parent_norm.join(file_name));
        let target_key = path_key(&parent_norm.join(&new_name));
        let changed = new_name != file_name;
        if !changed {
            unchanged += 1;
        }
        candidates.push(Candidate {
            source: (*source).clone(),
            target: parent.join(&new_name),
            target_name: new_name,
            source_key,
            target_key,
        });
    }
    let mut seen_targets: HashSet<String> = HashSet::new();
    for c in &candidates {
        if !seen_targets.insert(c.target_key.clone()) {
            return Err(crate::i18n::tf("目标名称重复：{}", &[&c.target_name]));
        }
    }
    let moving_sources: HashSet<String> = candidates
        .iter()
        .filter(|c| c.target_name != c.source.file_name().and_then(|s| s.to_str()).unwrap_or(""))
        .map(|c| c.source_key.clone())
        .collect();
    let mut operations = Vec::new();
    for c in candidates {
        let original_name = c
            .source
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if c.target_name == original_name {
            continue;
        }
        let case_only = c.target_key == c.source_key;
        if !case_only && path_exists(&c.target) && !moving_sources.contains(&c.target_key) {
            return Err(crate::i18n::tf("目标文件已存在：{}", &[&c.target_name]));
        }
        operations.push((c.source, c.target));
    }
    Ok(BatchRenamePlan {
        operations,
        unchanged,
    })
}

fn rollback_staged(staged: &[(PathBuf, PathBuf, PathBuf)]) {
    for (temp, _, source) in staged.iter().rev() {
        let _ = fs::rename(io_path(temp), io_path(source));
    }
}

pub(crate) fn execute_batch_rename(plan: &BatchRenamePlan) -> Result<usize, String> {
    if plan.operations.is_empty() {
        return Ok(0);
    }
    let mut staged: Vec<(PathBuf, PathBuf, PathBuf)> = Vec::with_capacity(plan.operations.len());
    for (source, target) in &plan.operations {
        let Some(parent) = source.parent() else {
            rollback_staged(&staged);
            return Err(crate::i18n::tf("重命名失败: {}", &["无法获取父目录"]));
        };
        let temp = unique_temp_file(parent, "rename");
        if let Err(e) = fs::rename(io_path(source), io_path(&temp)) {
            rollback_staged(&staged);
            return Err(crate::i18n::tf("重命名失败: {}", &[&e.to_string()]));
        }
        staged.push((temp, target.clone(), source.clone()));
    }
    let mut finalized: Vec<usize> = Vec::with_capacity(staged.len());
    for (i, (temp, target, _source)) in staged.iter().enumerate() {
        if let Err(e) = fs::rename(io_path(temp), io_path(target)) {
            for &fi in finalized.iter().rev() {
                let (_, ftarget, fsource) = &staged[fi];
                let _ = fs::rename(io_path(ftarget), io_path(fsource));
            }
            for (rt, _, rsource) in staged.iter().skip(i) {
                let _ = fs::rename(io_path(rt), io_path(rsource));
            }
            return Err(crate::i18n::tf("重命名失败: {}", &[&e.to_string()]));
        }
        finalized.push(i);
    }
    Ok(plan.operations.len())
}

pub(crate) fn batch_rename_candidates(
    files: &[PathBuf],
    selected: &HashSet<PathBuf>,
) -> Vec<PathBuf> {
    files
        .iter()
        .filter(|p| selected.contains(*p) && is_local_file(p))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::fs;

    #[test]
    fn expand_template_handles_placeholders_and_literal_braces() {
        assert_eq!(
            expand_template("{name}_{n}", "IMG_1", 7).unwrap(),
            "IMG_1_7"
        );
        assert_eq!(expand_template("{name}_{n:3}", "a", 7).unwrap(), "a_007");
        assert_eq!(expand_template("{n:6}", "a", 123).unwrap(), "000123");
        assert_eq!(
            expand_template("x_{foo}_{name}", "a", 1).unwrap(),
            "x_{foo}_a"
        );
        assert_eq!(expand_template("{n:8}", "a", 5).unwrap(), "{n:8}");
        assert!(expand_template("", "a", 1).is_err());
    }

    #[test]
    fn validate_stem_rejects_platform_invalid_names() {
        assert!(validate_stem("").is_err());
        assert!(validate_stem(".").is_err());
        assert!(validate_stem("..").is_err());
        assert!(validate_stem("a/b").is_err());
        assert!(validate_stem("a\\b").is_err());
        assert!(validate_stem("a:b").is_err());
        assert!(validate_stem("a*b").is_err());
        assert!(validate_stem("a?b").is_err());
        assert!(validate_stem("a|b").is_err());
        assert!(validate_stem("a<b>c").is_err());
        assert!(validate_stem("a\"b").is_err());
        assert!(validate_stem("a\u{0001}b").is_err());
        assert!(validate_stem("trail ").is_err());
        assert!(validate_stem("trail.").is_err());
        assert!(validate_stem("CON").is_err());
        assert!(validate_stem("con.txt").is_err());
        assert!(validate_stem("LPT1").is_err());
        assert!(validate_stem("normal_1").is_ok());
        assert!(validate_stem("测试 01").is_ok());
    }

    #[test]
    fn plan_batch_rename_skips_unchanged_and_allows_case_only() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("photo_1.jpg");
        let b = dir.path().join("photo_2.jpg");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let plan = plan_batch_rename(&[a.clone(), b.clone()], "{name}", 1, 1).unwrap();
        assert!(plan.operations.is_empty());
        assert_eq!(plan.unchanged, 2);
        let plan = plan_batch_rename(std::slice::from_ref(&a), "Photo_1", 1, 1).unwrap();
        assert_eq!(plan.operations.len(), 1);
        assert_eq!(plan.unchanged, 0);
    }

    #[test]
    fn plan_batch_rename_handles_swap_and_rejects_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let plan = plan_batch_rename(&[a.clone(), b.clone()], "{n}", 1, 1).unwrap();
        assert_eq!(plan.operations.len(), 2);
        let c = dir.path().join("x.txt");
        let d = dir.path().join("y.txt");
        fs::write(&c, b"x").unwrap();
        fs::write(&d, b"y").unwrap();
        let err = plan_batch_rename(&[c, d], "same", 1, 1);
        assert!(err.is_err());
        let existing = dir.path().join("target.txt");
        fs::write(&existing, b"t").unwrap();
        let e = dir.path().join("e.txt");
        fs::write(&e, b"e").unwrap();
        let err = plan_batch_rename(&[e], "target", 1, 1);
        assert!(err.is_err());
    }

    #[test]
    fn execute_batch_rename_renames_and_rolls_back_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let plan = plan_batch_rename(&[a.clone(), b.clone()], "{name}_{n}", 1, 1).unwrap();
        assert_eq!(execute_batch_rename(&plan).unwrap(), 2);
        assert!(dir.path().join("a_1.txt").exists());
        assert!(dir.path().join("b_2.txt").exists());
        assert!(!a.exists() && !b.exists());

        let c = dir.path().join("c.txt");
        let d = dir.path().join("d.txt");
        fs::write(&c, b"c").unwrap();
        fs::write(&d, b"d").unwrap();
        let plan = plan_batch_rename(&[c.clone(), d.clone()], "{name}_{n}", 1, 1).unwrap();
        fs::remove_file(&d).unwrap();
        assert!(execute_batch_rename(&plan).is_err());
        assert!(c.exists());
    }

    #[test]
    fn execute_batch_rename_swaps_and_case_only() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let plan = BatchRenamePlan {
            operations: vec![(a.clone(), b.clone()), (b.clone(), a.clone())],
            unchanged: 0,
        };
        assert_eq!(execute_batch_rename(&plan).unwrap(), 2);
        assert_eq!(fs::read(&a).unwrap(), b"b");
        assert_eq!(fs::read(&b).unwrap(), b"a");

        let lower = dir.path().join("photo_1.jpg");
        fs::write(&lower, b"x").unwrap();
        let plan = plan_batch_rename(std::slice::from_ref(&lower), "Photo_1", 1, 1).unwrap();
        assert_eq!(execute_batch_rename(&plan).unwrap(), 1);
        let upper = dir.path().join("Photo_1.jpg");
        assert!(upper.exists());
    }

    #[test]
    fn batch_rename_candidates_preserves_order_and_filters() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("b.jpg");
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).unwrap();
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let files = vec![b.clone(), a.clone(), sub.clone()];
        let selected = HashSet::from([a.clone(), b.clone(), sub]);
        assert_eq!(batch_rename_candidates(&files, &selected), vec![b, a]);
    }
}
