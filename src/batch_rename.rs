//! Batch rename planning and two-phase execution for local files.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::paths::{
    display_path, io_path, is_local_file, lexical_key, normalize_path, reserve_temp_file,
};

#[derive(Clone, Debug, Default)]
pub(crate) struct BatchRenamePlan {
    pub(crate) operations: Vec<(PathBuf, PathBuf)>,
    pub(crate) unchanged: usize,
}

pub(crate) fn expand_template(template: &str, stem: &str, index: u32) -> Result<String, String> {
    if template.trim().is_empty() {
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

fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(io_path(path)).is_ok()
}

pub(crate) fn plan_from_inputs(
    paths: &[PathBuf],
    template: &str,
    start: &str,
    step: &str,
) -> Result<BatchRenamePlan, String> {
    let start = start
        .trim()
        .parse::<u32>()
        .map_err(|_| crate::i18n::t("起始序号必须为非负整数"))?;
    let step = step
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| crate::i18n::t("步长必须为正整数"))?;
    plan_batch_rename(paths, template, start, step)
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
        let source_key = lexical_key(&parent_norm.join(file_name));
        let target_key = lexical_key(&parent_norm.join(&new_name));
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

fn rollback_errors_suffix(errors: &[String]) -> String {
    if errors.is_empty() {
        String::new()
    } else {
        format!(
            "; {}",
            crate::i18n::tf("回滚不完整：{}", &[&errors.join("; ")])
        )
    }
}

fn rollback_staged(staged: &[(PathBuf, PathBuf, PathBuf)]) -> Vec<String> {
    let mut errors = Vec::new();
    for (temp, _, source) in staged.iter().rev() {
        if let Err(e) = fs::rename(io_path(temp), io_path(source)) {
            errors.push(format!("{}: {}", display_path(temp), e));
        }
    }
    errors
}

fn rollback_phase2(staged: &[(PathBuf, PathBuf, PathBuf)], failed_index: usize) -> Vec<String> {
    let mut errors = Vec::new();
    let mut rollback_temps: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (_, target, source) in staged.iter().take(failed_index) {
        let parent = target
            .parent()
            .or_else(|| source.parent())
            .unwrap_or_else(|| Path::new("."));
        let Some(rt) = reserve_temp_file(parent, "rollback") else {
            errors.push(format!(
                "{}: {}",
                display_path(target),
                crate::i18n::t("无法创建临时文件")
            ));
            continue;
        };
        match fs::rename(io_path(target), io_path(&rt)) {
            Ok(()) => rollback_temps.push((rt, source.clone())),
            Err(e) => {
                let _ = fs::remove_file(io_path(&rt));
                errors.push(format!("{}: {}", display_path(target), e));
            }
        }
    }
    for (rt, source) in &rollback_temps {
        if let Err(e) = fs::rename(io_path(rt), io_path(source)) {
            errors.push(format!("{}: {}", display_path(rt), e));
        }
    }
    for (tmp, _, source) in staged.iter().skip(failed_index) {
        if let Err(e) = fs::rename(io_path(tmp), io_path(source)) {
            errors.push(format!("{}: {}", display_path(tmp), e));
        }
    }
    errors
}

pub(crate) fn execute_batch_rename(plan: &BatchRenamePlan) -> Result<usize, String> {
    if plan.operations.is_empty() {
        return Ok(0);
    }
    let mut staged: Vec<(PathBuf, PathBuf, PathBuf)> = Vec::with_capacity(plan.operations.len());
    for (source, target) in &plan.operations {
        let Some(parent) = source.parent() else {
            let detail = format!("{} → {}", display_path(source), display_path(target));
            let rollback_errors = rollback_staged(&staged);
            return Err(format!(
                "{}{}",
                crate::i18n::tf(
                    "重命名失败: {}",
                    &[&format!("{}: {}", detail, crate::i18n::t("无法获取父目录"))]
                ),
                rollback_errors_suffix(&rollback_errors)
            ));
        };
        let Some(temp) = reserve_temp_file(parent, "rename") else {
            let detail = format!(
                "{} → {}: {}",
                display_path(source),
                display_path(target),
                crate::i18n::t("无法创建临时文件")
            );
            let rollback_errors = rollback_staged(&staged);
            return Err(format!(
                "{}{}",
                crate::i18n::tf("重命名失败: {}", &[&detail]),
                rollback_errors_suffix(&rollback_errors)
            ));
        };
        if let Err(e) = fs::rename(io_path(source), io_path(&temp)) {
            let _ = fs::remove_file(io_path(&temp));
            let detail = format!("{} → {}: {}", display_path(source), display_path(target), e);
            let rollback_errors = rollback_staged(&staged);
            return Err(format!(
                "{}{}",
                crate::i18n::tf("重命名失败: {}", &[&detail]),
                rollback_errors_suffix(&rollback_errors)
            ));
        }
        staged.push((temp, target.clone(), source.clone()));
    }
    for (i, (temp, target, source)) in staged.iter().enumerate() {
        if path_exists(target) {
            let target_name = target
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| display_path(target));
            let detail = format!(
                "{} → {}: {}",
                display_path(source),
                display_path(target),
                crate::i18n::tf("目标文件已存在：{}", &[&target_name])
            );
            let rollback_errors = rollback_phase2(&staged, i);
            return Err(format!(
                "{}{}",
                crate::i18n::tf("重命名失败: {}", &[&detail]),
                rollback_errors_suffix(&rollback_errors)
            ));
        }
        if let Err(e) = fs::rename(io_path(temp), io_path(target)) {
            let detail = format!("{} → {}: {}", display_path(source), display_path(target), e);
            let rollback_errors = rollback_phase2(&staged, i);
            return Err(format!(
                "{}{}",
                crate::i18n::tf("重命名失败: {}", &[&detail]),
                rollback_errors_suffix(&rollback_errors)
            ));
        }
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
    fn expand_template_preserves_spaces_for_validation() {
        assert_eq!(expand_template("{name}", " a", 1).unwrap(), " a");
        assert_eq!(expand_template("{name} ", "a", 1).unwrap(), "a ");
        assert!(validate_stem(&expand_template("{name} ", "a", 1).unwrap()).is_err());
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
        assert_eq!(fs::read(&c).unwrap(), b"c");
        let leftovers: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
    }

    #[cfg(unix)]
    #[test]
    fn plan_batch_rename_rejects_existing_symlink_target() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.txt");
        let target = dir.path().join("a_1.txt");
        fs::write(&source, b"source").unwrap();
        symlink(&source, &target).unwrap();
        let err = plan_batch_rename(std::slice::from_ref(&source), "{name}_{n}", 1, 1).unwrap_err();
        assert!(err.contains("a_1.txt"), "unexpected error: {err}");
        assert_eq!(fs::read(&source).unwrap(), b"source");
        assert!(
            fs::symlink_metadata(&target)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn plan_batch_rename_supports_cross_directory_and_checks_step() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).unwrap();
        let a = dir.path().join("a.txt");
        let b = sub.join("b.txt");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let plan = plan_batch_rename(&[a.clone(), b.clone()], "{name}_{n}", 1, 1).unwrap();
        assert_eq!(
            plan.operations,
            vec![
                (a.clone(), dir.path().join("a_1.txt")),
                (b, sub.join("b_2.txt"))
            ]
        );
        assert!(plan_batch_rename(&[a], "{name}", 0, 0).is_err());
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
        let entries: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            entries.iter().any(|name| name == "Photo_1.jpg"),
            "case-only rename did not change entry casing: {entries:?}"
        );
    }

    #[test]
    fn execute_batch_rename_phase2_failure_restores_chain() {
        let dir = tempfile::tempdir().unwrap();
        let p1 = dir.path().join("1.txt");
        let p2 = dir.path().join("2.txt");
        let p3 = dir.path().join("3.txt");
        fs::write(&p1, b"1").unwrap();
        fs::write(&p2, b"2").unwrap();
        fs::write(&p3, b"3").unwrap();
        let plan = plan_batch_rename(&[p1, p2, p3], "{n}", 2, 1).unwrap();
        assert_eq!(plan.operations.len(), 3);
        let blocker = dir.path().join("4.txt");
        fs::create_dir(&blocker).unwrap();
        fs::write(blocker.join("keep"), b"k").unwrap();
        let err = execute_batch_rename(&plan).unwrap_err();
        assert!(
            err.contains("4.txt"),
            "error should identify the failed item: {err}"
        );
        assert_eq!(fs::read(dir.path().join("1.txt")).unwrap(), b"1");
        assert_eq!(fs::read(dir.path().join("2.txt")).unwrap(), b"2");
        assert_eq!(fs::read(dir.path().join("3.txt")).unwrap(), b"3");
        assert!(dir.path().join("4.txt").join("keep").exists());
    }

    #[test]
    fn execute_batch_rename_rejects_target_created_after_planning() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.txt");
        let target = dir.path().join("a_1.txt");
        fs::write(&source, b"source").unwrap();
        let plan = plan_batch_rename(std::slice::from_ref(&source), "{name}_{n}", 1, 1).unwrap();
        assert_eq!(plan.operations, vec![(source.clone(), target.clone())]);
        fs::write(&target, b"external").unwrap();
        let err = execute_batch_rename(&plan).unwrap_err();
        assert!(err.contains("a_1.txt"), "unexpected error: {err}");
        assert_eq!(fs::read(&source).unwrap(), b"source");
        assert_eq!(fs::read(&target).unwrap(), b"external");
        let leftovers: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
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
