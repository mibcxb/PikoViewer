//! Local file operations: new folder and in-app copy/cut/paste.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::paths::{display_path, io_path, is_local_path, normalize_path, unique_temp_file};

#[derive(Clone, Debug)]
pub(crate) struct FileClipboard {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) cut: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasteConflictPolicy {
    Skip,
    Overwrite,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PastePlan {
    pub(crate) dest: PathBuf,
    pub(crate) cut: bool,
    pub(crate) operations: Vec<(PathBuf, PathBuf)>,
    pub(crate) conflicts: Vec<(PathBuf, PathBuf)>,
    pub(crate) skipped_same_path: usize,
    pub(crate) skipped_self_contained: usize,
    pub(crate) skipped_duplicates: usize,
    pub(crate) skipped_missing: usize,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PasteOutcome {
    pub(crate) copied: usize,
    pub(crate) moved: usize,
    pub(crate) skipped: usize,
    pub(crate) errors: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct FileOpDone {
    pub(crate) dest: PathBuf,
    pub(crate) cut: bool,
    pub(crate) outcome: PasteOutcome,
}

pub(crate) fn filter_local_paths(paths: &[PathBuf]) -> Vec<PathBuf> {
    paths.iter().filter(|p| is_local_path(p)).cloned().collect()
}

fn component_keys(path: &Path) -> Vec<String> {
    normalize_path(path)
        .components()
        .map(|c| {
            let s = c.as_os_str().to_string_lossy().to_string();
            #[cfg(any(windows, target_os = "macos"))]
            {
                s.to_lowercase()
            }
            #[cfg(not(any(windows, target_os = "macos")))]
            {
                s
            }
        })
        .collect()
}

fn same_path(a: &Path, b: &Path) -> bool {
    component_keys(a) == component_keys(b)
}

fn target_key(path: &Path) -> String {
    component_keys(path).join("\u{1f}")
}

fn is_within(base: &Path, candidate: &Path) -> bool {
    let base_k = component_keys(base);
    let cand_k = component_keys(candidate);
    cand_k.len() >= base_k.len() && cand_k[..base_k.len()] == base_k[..]
}

fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(io_path(path)).is_ok()
}

fn path_is_dir(path: &Path) -> bool {
    fs::metadata(io_path(path))
        .map(|m| m.is_dir())
        .unwrap_or(false)
}

pub(crate) fn plan_paste(sources: &[PathBuf], dest: &Path, cut: bool) -> PastePlan {
    let mut plan = PastePlan {
        dest: dest.to_path_buf(),
        cut,
        ..Default::default()
    };
    let dest_norm = normalize_path(dest);
    let mut seen: HashSet<String> = HashSet::new();
    for source in sources {
        if !path_exists(source) {
            plan.skipped_missing += 1;
            continue;
        }
        let Some(name) = source.file_name() else {
            plan.skipped_missing += 1;
            continue;
        };
        let target = dest_norm.join(name);
        let key = target_key(&target);
        if !seen.insert(key) {
            plan.skipped_duplicates += 1;
            continue;
        }
        if same_path(source, &target) {
            plan.skipped_same_path += 1;
            continue;
        }
        if path_is_dir(source) && is_within(source, &dest_norm) {
            plan.skipped_self_contained += 1;
            continue;
        }
        if path_exists(&target) {
            plan.conflicts.push((source.clone(), target));
        } else {
            plan.operations.push((source.clone(), target));
        }
    }
    plan
}

fn remove_existing(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(io_path(path)).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        fs::remove_dir_all(io_path(path)).map_err(|e| e.to_string())
    } else {
        fs::remove_file(io_path(path)).map_err(|e| e.to_string())
    }
}

fn copy_symlink(src: &Path, dst: &Path) -> Result<(), String> {
    let target = fs::read_link(io_path(src)).map_err(|e| e.to_string())?;
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(io_path(parent)).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&target, io_path(dst)).map_err(|e| e.to_string())
    }
    #[cfg(windows)]
    {
        let meta = fs::metadata(io_path(src)).map_err(|e| e.to_string())?;
        let result = if meta.is_dir() {
            std::os::windows::fs::symlink_dir(&target, io_path(dst))
        } else {
            std::os::windows::fs::symlink_file(&target, io_path(dst))
        };
        result.map_err(|e| e.to_string())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (&target, dst);
        Err(crate::i18n::t("不支持的文件类型"))
    }
}

fn copy_item(src: &Path, dst: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(io_path(src)).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        return copy_symlink(src, dst);
    }
    if meta.is_dir() {
        fs::create_dir_all(io_path(dst)).map_err(|e| e.to_string())?;
        let entries = fs::read_dir(io_path(src)).map_err(|e| e.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            copy_item(&entry.path(), &dst.join(entry.file_name()))?;
        }
        Ok(())
    } else if meta.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(io_path(parent)).map_err(|e| e.to_string())?;
        }
        fs::copy(io_path(src), io_path(dst))
            .map(|_| ())
            .map_err(|e| e.to_string())
    } else {
        Err(crate::i18n::t("不支持的文件类型"))
    }
}

fn move_item(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(io_path(parent)).map_err(|e| e.to_string())?;
    }
    match fs::rename(io_path(src), io_path(dst)) {
        Ok(()) => Ok(()),
        Err(_) => move_item_fallback(src, dst),
    }
}

fn move_item_fallback(src: &Path, dst: &Path) -> Result<(), String> {
    if let Err(e) = copy_item(src, dst) {
        if path_exists(dst) {
            let _ = remove_existing(dst);
        }
        return Err(e);
    }
    let meta = fs::symlink_metadata(io_path(src)).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        fs::remove_dir_all(io_path(src)).map_err(|e| e.to_string())
    } else {
        fs::remove_file(io_path(src)).map_err(|e| e.to_string())
    }
}

fn replace_target(
    source: &Path,
    target: &Path,
    overwrite: bool,
    op: impl FnOnce(&Path, &Path) -> Result<(), String>,
) -> Result<(), String> {
    let backup = if overwrite && path_exists(target) && !same_path(source, target) {
        let parent = target
            .parent()
            .ok_or_else(|| crate::i18n::t("无法获取父目录"))?;
        let backup = unique_temp_file(parent, "piko-backup");
        fs::rename(io_path(target), io_path(&backup)).map_err(|e| e.to_string())?;
        Some(backup)
    } else {
        None
    };
    match op(source, target) {
        Ok(()) => {
            if let Some(backup) = backup {
                let _ = remove_existing(&backup);
            }
            Ok(())
        }
        Err(e) => {
            if path_exists(target) {
                let _ = remove_existing(target);
            }
            if let Some(backup) = backup
                && let Err(restore) = fs::rename(io_path(&backup), io_path(target))
            {
                return Err(format!(
                    "{}; {}: {}",
                    e,
                    crate::i18n::t("无法恢复原有文件"),
                    restore
                ));
            }
            Err(e)
        }
    }
}

pub(crate) fn execute_paste(plan: &PastePlan, policy: PasteConflictPolicy) -> PasteOutcome {
    let mut outcome = PasteOutcome {
        skipped: plan.skipped_same_path
            + plan.skipped_self_contained
            + plan.skipped_duplicates
            + plan.skipped_missing,
        ..Default::default()
    };
    let mut items: Vec<(PathBuf, PathBuf)> = plan.operations.clone();
    match policy {
        PasteConflictPolicy::Skip => {
            outcome.skipped += plan.conflicts.len();
        }
        PasteConflictPolicy::Overwrite => {
            items.extend(plan.conflicts.iter().cloned());
        }
    }
    for (source, target) in items {
        if !path_exists(&source) {
            outcome.errors.push(crate::i18n::tf(
                "源文件不存在：{}",
                &[&display_path(&source)],
            ));
            continue;
        }
        let overwrite = policy == PasteConflictPolicy::Overwrite;
        let result = replace_target(&source, &target, overwrite, |s, t| {
            if plan.cut {
                move_item(s, t)
            } else {
                copy_item(s, t)
            }
        });
        match result {
            Ok(()) => {
                if plan.cut {
                    outcome.moved += 1;
                } else {
                    outcome.copied += 1;
                }
            }
            Err(e) => outcome.errors.push(e),
        }
    }
    outcome
}

pub(crate) fn validate_new_folder_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(crate::i18n::t("文件夹名称不能为空"));
    }
    if name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        return Err(crate::i18n::t("文件夹名称无效"));
    }
    Ok(name.to_string())
}

pub(crate) fn create_folder(parent: &Path, name: &str) -> Result<PathBuf, String> {
    let name = validate_new_folder_name(name)?;
    let target = parent.join(&name);
    if path_exists(&target) {
        return Err(crate::i18n::t("目标文件夹已存在"));
    }
    fs::create_dir(io_path(&target))
        .map_err(|e| crate::i18n::tf("创建文件夹失败：{}", &[&e.to_string()]))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn validate_new_folder_name_rejects_bad_names() {
        assert!(validate_new_folder_name("   ").is_err());
        assert!(validate_new_folder_name(".").is_err());
        assert!(validate_new_folder_name("..").is_err());
        assert!(validate_new_folder_name("a/b").is_err());
        assert!(validate_new_folder_name("a\\b").is_err());
        assert_eq!(validate_new_folder_name("  Photos  ").unwrap(), "Photos");
    }

    #[test]
    fn create_folder_creates_and_rejects_existing() {
        let dir = tempfile::tempdir().unwrap();
        let created = create_folder(dir.path(), "New").unwrap();
        assert_eq!(created, dir.path().join("New"));
        assert!(created.is_dir());
        assert!(create_folder(dir.path(), "New").is_err());
    }

    #[test]
    fn plan_paste_skips_same_path_for_copy_and_cut() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        fs::write(&a, b"x").unwrap();
        for cut in [false, true] {
            let plan = plan_paste(std::slice::from_ref(&a), dir.path(), cut);
            assert!(plan.operations.is_empty());
            assert!(plan.conflicts.is_empty());
            assert_eq!(plan.skipped_same_path, 1);
        }
    }

    #[test]
    fn plan_paste_skips_directory_into_itself() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder");
        let sub = folder.join("sub");
        fs::create_dir_all(&sub).unwrap();
        let plan = plan_paste(std::slice::from_ref(&folder), &folder, false);
        assert_eq!(plan.skipped_self_contained, 1);
        let plan = plan_paste(std::slice::from_ref(&folder), &sub, false);
        assert_eq!(plan.skipped_self_contained, 1);
    }

    #[test]
    fn plan_paste_conflict_and_batch_duplicate() {
        let dir = tempfile::tempdir().unwrap();
        let src1 = dir.path().join("s1");
        let src2 = dir.path().join("s2");
        let dest = dir.path().join("dest");
        fs::create_dir_all(&src1).unwrap();
        fs::create_dir_all(&src2).unwrap();
        fs::create_dir_all(&dest).unwrap();
        fs::write(src1.join("photo.jpg"), b"1").unwrap();
        fs::write(src2.join("photo.jpg"), b"2").unwrap();
        let plan = plan_paste(
            &[src1.join("photo.jpg"), src2.join("photo.jpg")],
            &dest,
            false,
        );
        assert_eq!(plan.operations.len(), 1);
        assert_eq!(plan.skipped_duplicates, 1);
        fs::write(dest.join("photo.jpg"), b"old").unwrap();
        let plan = plan_paste(&[src2.join("photo.jpg")], &dest, false);
        assert_eq!(plan.conflicts.len(), 1);
        assert!(plan.operations.is_empty());
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn plan_paste_batch_duplicate_is_case_insensitive() {
        let dir = tempfile::tempdir().unwrap();
        let src1 = dir.path().join("s1");
        let src2 = dir.path().join("s2");
        let dest = dir.path().join("dest");
        fs::create_dir_all(&src1).unwrap();
        fs::create_dir_all(&src2).unwrap();
        fs::create_dir_all(&dest).unwrap();
        fs::write(src1.join("Photo.jpg"), b"1").unwrap();
        fs::write(src2.join("photo.jpg"), b"2").unwrap();
        let plan = plan_paste(
            &[src1.join("Photo.jpg"), src2.join("photo.jpg")],
            &dest,
            false,
        );
        assert_eq!(plan.operations.len(), 1);
        assert_eq!(plan.skipped_duplicates, 1);
    }

    #[test]
    fn filter_local_paths_drops_archive_entries() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("a.jpg");
        let entry = crate::paths::archive_join_inner(&dir.path().join("x.zip"), "a.jpg");
        assert_eq!(filter_local_paths(&[real.clone(), entry]), vec![real]);
    }

    #[test]
    fn execute_paste_copies_moves_and_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        let dest = dir.path().join("dest");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dest).unwrap();
        fs::write(src.join("a.txt"), b"new").unwrap();
        let plan = plan_paste(&[src.join("a.txt")], &dest, false);
        let out = execute_paste(&plan, PasteConflictPolicy::Skip);
        assert_eq!(out.copied, 1);
        assert_eq!(fs::read(dest.join("a.txt")).unwrap(), b"new");

        fs::write(dest.join("a.txt"), b"old").unwrap();
        let plan = plan_paste(&[src.join("a.txt")], &dest, false);
        assert_eq!(plan.conflicts.len(), 1);
        let out = execute_paste(&plan, PasteConflictPolicy::Overwrite);
        assert_eq!(out.copied, 1);
        assert_eq!(fs::read(dest.join("a.txt")).unwrap(), b"new");

        let moved = dir.path().join("moved");
        fs::create_dir_all(&moved).unwrap();
        let plan = plan_paste(&[src.join("a.txt")], &moved, true);
        let out = execute_paste(&plan, PasteConflictPolicy::Skip);
        assert_eq!(out.moved, 1);
        assert!(moved.join("a.txt").exists());
        assert!(!src.join("a.txt").exists());

        let from = dir.path().join("from");
        let to = dir.path().join("to");
        fs::create_dir_all(from.join("album")).unwrap();
        fs::create_dir_all(to.join("album")).unwrap();
        fs::write(from.join("album").join("new.txt"), b"new").unwrap();
        fs::write(to.join("album").join("old.txt"), b"old").unwrap();
        let plan = plan_paste(&[from.join("album")], &to, false);
        assert_eq!(plan.conflicts.len(), 1);
        let out = execute_paste(&plan, PasteConflictPolicy::Overwrite);
        assert_eq!(out.copied, 1);
        assert!(to.join("album").join("new.txt").exists());
        assert!(!to.join("album").join("old.txt").exists());
    }

    #[test]
    fn execute_paste_reports_missing_source_and_continues() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("dest");
        fs::create_dir_all(&dest).unwrap();
        let src = dir.path().join("ok.txt");
        fs::write(&src, b"ok").unwrap();
        let missing = dir.path().join("missing.txt");
        let mut plan = plan_paste(&[src], &dest, false);
        plan.operations.push((missing, dest.join("missing.txt")));
        let out = execute_paste(&plan, PasteConflictPolicy::Skip);
        assert_eq!(out.copied, 1);
        assert_eq!(out.errors.len(), 1);
        assert!(dest.join("ok.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn move_fallback_preserves_nested_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        let dst = dir.path().join("dst");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("real.txt"), b"x").unwrap();
        std::os::unix::fs::symlink("real.txt", src.join("link.txt")).unwrap();
        move_item_fallback(&src, &dst).unwrap();
        let link = dst.join("link.txt");
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_link(&link).unwrap(), PathBuf::from("real.txt"));
        assert!(!src.exists());
    }

    #[test]
    fn move_fallback_failure_keeps_source() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("a.txt"), b"a").unwrap();
        let blocker = dir.path().join("blocker");
        fs::write(&blocker, b"file").unwrap();
        let dst = blocker.join("dst");
        assert!(move_item_fallback(&src, &dst).is_err());
        assert!(src.join("a.txt").exists());
    }

    #[test]
    fn long_paths_are_handled_via_io_path() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = dir.path().to_path_buf();
        for i in 0..8 {
            p.push(format!("segment_{}_xxxxxxxxxxxxxxxxxxxxxxxx", i));
        }
        fs::create_dir_all(io_path(&p)).unwrap();
        let file = p.join("photo.txt");
        fs::write(io_path(&file), b"x").unwrap();
        assert!(path_exists(&p));
        assert!(path_is_dir(&p));
        assert!(path_exists(&file));
        let dest = dir.path().join("dest");
        fs::create_dir_all(io_path(&dest)).unwrap();
        let plan = plan_paste(std::slice::from_ref(&file), &dest, false);
        assert_eq!(plan.skipped_missing, 0);
        assert_eq!(plan.operations.len(), 1);
        let plan = plan_paste(std::slice::from_ref(&p), &dest, false);
        assert_eq!(plan.skipped_self_contained, 0);
        assert_eq!(plan.operations.len(), 1);
    }

    #[test]
    fn overwrite_failure_restores_existing_target() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src.txt");
        let target = dir.path().join("target.txt");
        fs::write(&src, b"new").unwrap();
        fs::write(&target, b"old").unwrap();
        let res = replace_target(&src, &target, true, |_s, _t| Err("boom".to_string()));
        assert!(res.is_err());
        assert_eq!(fs::read(&target).unwrap(), b"old");
        let names: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names.len(), 2, "leftover temp files: {names:?}");
    }
}
