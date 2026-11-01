//! Resolve asset / project roots for `cargo run` and release binaries.

use std::path::{Path, PathBuf};

/// Directory that contains the `assets/` folder.
pub fn assets_root() -> PathBuf {
    for candidate in candidate_roots() {
        if candidate.join("assets/placeholders").is_dir() {
            return candidate;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn candidate_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.to_path_buf());
        }
    }

    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        let crate_dir = PathBuf::from(&manifest);
        if let Some(workspace) = crate_dir.parent().and_then(|p| p.parent()) {
            roots.push(workspace.to_path_buf());
        }
        roots.push(crate_dir);
    }

    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }

    roots
}

pub fn placeholders_dir(root: &Path) -> PathBuf {
    root.join("assets/placeholders")
}
