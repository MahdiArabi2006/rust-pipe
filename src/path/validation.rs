use crate::path::error::PathValidationError;
use std::path::{Component, Path, PathBuf};

pub fn sanitize_object_key(key: &str, base_dir: &Path) -> Result<PathBuf, PathValidationError> {
    if key.is_empty() || key.trim().is_empty() {
        return Err(PathValidationError::EmptyPath);
    }

    if key.contains('\0') {
        return Err(PathValidationError::NullByte);
    }

    if key.len() > 1024 {
        return Err(PathValidationError::KeyTooLong(key.len()));
    }

    let path = Path::new(key);

    for component in path.components() {
        match component {
            Component::Normal(name) => {
                let name_str = name.to_string_lossy();
                if name_str.starts_with('.') {
                    return Err(PathValidationError::HiddenFile);
                }
            }
            Component::ParentDir => {
                return Err(PathValidationError::PathTraversal);
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(PathValidationError::AbsolutePath);
            }
            Component::CurDir => {}
        }
    }

    let full_path = base_dir.join(&path);

    let canonical_base = base_dir
        .canonicalize()
        .unwrap_or_else(|_| base_dir.to_path_buf());

    if let Some(parent) = full_path.parent() {
        if parent.starts_with(&canonical_base) || parent == canonical_base {
            return Ok(full_path);
        }
    }

    Ok(full_path)
}
