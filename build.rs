use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn short_commit() -> Option<String> {
    if let Ok(value) = std::env::var("PIKOVIEWER_BUILD_COMMIT") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.chars().take(7).collect());
        }
    }
    let output = Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn emit_git_rerun_paths() {
    let output = Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .output()
        .ok();
    let Some(output) = output.filter(|output| output.status.success()) else {
        return;
    };
    let Ok(git_dir) = String::from_utf8(output.stdout) else {
        return;
    };
    let git_dir = PathBuf::from(git_dir.trim());
    let git_dir = if git_dir.is_absolute() {
        git_dir
    } else {
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default()).join(git_dir)
    };
    let mut paths = vec![
        git_dir.join("HEAD"),
        git_dir.join("packed-refs"),
        git_dir.join("refs/heads"),
    ];
    if let Ok(head) = fs::read_to_string(git_dir.join("HEAD"))
        && let Some(ref_name) = head.trim().strip_prefix("ref: ")
    {
        paths.push(git_dir.join(ref_name));
    }
    for path in paths {
        if path.exists() {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=PIKOVIEWER_BUILD_COMMIT");
    emit_git_rerun_paths();
    let commit = short_commit();
    if let Some(commit) = &commit {
        println!("cargo:rustc-env=PIKOVIEWER_GIT_COMMIT={commit}");
    }
    println!("cargo:rerun-if-changed=assets/branding/pikoviewer.ico");
    #[cfg(windows)]
    {
        let version = match &commit {
            Some(commit) => format!("{}_{}", env!("CARGO_PKG_VERSION"), commit),
            None => env!("CARGO_PKG_VERSION").to_string(),
        };
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/branding/pikoviewer.ico");
        res.set("ProductName", "PikoViewer");
        res.set("ProductVersion", &version);
        res.set("FileDescription", "PikoViewer");
        res.set("OriginalFilename", "PikoViewer.exe");
        res.set("LegalCopyright", "Copyright 2026 PikoViewer contributors");
        if let Err(e) = res.compile() {
            println!("cargo:warning=failed to embed Windows exe icon: {e}");
        }
    }
}
