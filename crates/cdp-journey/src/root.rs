//! Root confinement: every path the recorder reads or writes lies under one
//! canonical directory, and receipts carry root-relative paths only.
use std::path::{Component, Path, PathBuf};

/// A canonical root directory that resolves paths under it and converts them
/// to receipt form.
#[derive(Clone, Debug)]
pub(crate) struct Root {
    dir: PathBuf,
}

impl Root {
    /// Canonicalise `dir`, which must exist and be a directory.
    pub(crate) fn new(dir: &Path) -> Result<Self, String> {
        let dir = std::fs::canonicalize(dir).map_err(|e| format!("root {}: {e}", dir.display()))?;
        if !dir.is_dir() {
            return Err("root must be a directory".into());
        }
        Ok(Self { dir })
    }

    /// The canonical root directory.
    #[cfg(test)]
    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// Resolve a path: relative paths are joined to the root and must have
    /// normal components only; absolute paths must lie inside it.
    pub(crate) fn resolve(&self, path: &Path) -> Result<PathBuf, String> {
        Ok(self.dir.join(self.rel(path)?))
    }

    /// The root-relative, `/`-separated form of `path` for a receipt.
    ///
    /// Rejects `..`, empty paths and absolute paths outside the root.
    pub(crate) fn rel(&self, path: &Path) -> Result<String, String> {
        let relative = if path.is_absolute() {
            path.strip_prefix(&self.dir)
                .map(Path::to_path_buf)
                .or_else(|_| {
                    std::fs::canonicalize(path)
                        .ok()
                        .and_then(|p| p.strip_prefix(&self.dir).ok().map(Path::to_path_buf))
                        .ok_or_else(|| format!("{} lies outside the root", path.display()))
                })?
        } else {
            path.to_path_buf()
        };
        let mut parts = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(part) => parts.push(
                    part.to_str()
                        .ok_or("receipt paths must be valid UTF-8")?
                        .to_owned(),
                ),
                Component::CurDir => {}
                _ => return Err(format!("unsafe receipt path: {}", path.display())),
            }
        }
        if parts.is_empty() {
            return Err("empty receipt path".into());
        }
        Ok(parts.join("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("cdp-journey-root-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn absolute_inside_root_becomes_relative_and_outside_is_rejected() {
        let dir = temp();
        std::fs::create_dir_all(dir.join("a")).unwrap();
        std::fs::write(dir.join("a/f.png"), b"x").unwrap();
        let root = Root::new(&dir).unwrap();
        assert_eq!(root.rel(&root.dir().join("a/f.png")).unwrap(), "a/f.png");
        assert_eq!(root.rel(Path::new("./a//f.png")).unwrap(), "a/f.png");
        assert!(root.rel(Path::new("/definitely/elsewhere")).is_err());
        assert!(root.rel(Path::new("a/../../escape")).is_err());
        assert!(root.rel(Path::new("a/../f.png")).is_err());
        assert!(root.rel(Path::new("")).is_err());
        assert_eq!(
            root.resolve(Path::new("a/f.png")).unwrap(),
            root.dir().join("a/f.png")
        );
        assert!(root.resolve(Path::new("../x")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_or_non_directory_root_is_refused() {
        let dir = temp();
        std::fs::write(dir.join("file"), b"x").unwrap();
        assert!(Root::new(&dir.join("file")).is_err());
        assert!(Root::new(&dir.join("missing")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
