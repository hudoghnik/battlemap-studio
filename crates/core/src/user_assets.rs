use std::fs;
use std::path::{Path, PathBuf};

use crate::assets::{AssetCatalog, AssetKind, AssetError};

const IMAGE_EXT: &[&str] = &["png", "jpg", "jpeg", "webp"];

pub fn user_assets_root(assets_root: &Path) -> PathBuf {
    assets_root.join("user-assets")
}

pub fn ensure_user_dirs(assets_root: &Path) -> Result<(), AssetError> {
    for sub in ["objects", "floors", "backgrounds"] {
        fs::create_dir_all(user_assets_root(assets_root).join(sub))?;
    }
    Ok(())
}

pub fn scan_user_assets(catalog: &mut AssetCatalog, assets_root: &Path) {
    let base = user_assets_root(assets_root);
    scan_subdir(
        catalog,
        &base.join("floors"),
        AssetKind::Floor,
        "user_floor",
    );
    scan_subdir(
        catalog,
        &base.join("objects"),
        AssetKind::Object,
        "user_obj",
    );
    scan_subdir(
        catalog,
        &base.join("backgrounds"),
        AssetKind::Background,
        "user_bg",
    );
}

fn scan_subdir(catalog: &mut AssetCatalog, dir: &Path, kind: AssetKind, id_prefix: &str) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if !is_image_path(&path) {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("asset");
        let id = format!("{id_prefix}_{}", sanitize_id(stem));
        let name = format!("User: {}", stem.replace('_', " "));
        catalog.register_path(id, name, kind, path);
    }
}

pub fn import_user_image(
    catalog: &mut AssetCatalog,
    assets_root: &Path,
    source: &Path,
    kind: AssetKind,
) -> Result<String, AssetError> {
    ensure_user_dirs(assets_root)?;
    if !source.is_file() {
        return Err(AssetError::NotFound(source.to_path_buf()));
    }
    if !is_image_path(source) {
        return Err(AssetError::UnsupportedFormat(source.display().to_string()));
    }

    let sub = match kind {
        AssetKind::Floor => "floors",
        AssetKind::Object => "objects",
        AssetKind::Background => "backgrounds",
        AssetKind::Icon => "objects",
    };
    let dest_dir = user_assets_root(assets_root).join(sub);
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("import");
    let ext = source
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png");
    let mut dest = dest_dir.join(format!("{stem}.{ext}"));
    let mut n = 1;
    while dest.exists() {
        dest = dest_dir.join(format!("{stem}_{n}.{ext}"));
        n += 1;
    }
    fs::copy(source, &dest)?;

    let id_prefix = match kind {
        AssetKind::Floor => "user_floor",
        AssetKind::Object => "user_obj",
        AssetKind::Background => "user_bg",
        AssetKind::Icon => "user_obj",
    };
    let id = format!("{id_prefix}_{}", sanitize_id(dest.file_stem().unwrap().to_str().unwrap()));
    let name = format!(
        "User: {}",
        dest.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("import")
            .replace('_', " ")
    );
    catalog.register_path(id.clone(), name, kind, dest);
    Ok(id)
}

fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXT.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn sanitize_id(stem: &str) -> String {
    stem.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn import_persists_under_user_assets() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        ensure_user_dirs(root).unwrap();
        let mut cat = AssetCatalog::new();
        let src = root.join("src.png");
        {
            let mut f = fs::File::create(&src).unwrap();
            f.write_all(b"\x89PNG\r\n\x1a\n").unwrap();
        }
        let id = import_user_image(&mut cat, root, &src, AssetKind::Object).unwrap();
        assert!(cat.get(&id).is_some());
        assert!(user_assets_root(root).join("objects").exists());
    }
}
