//! Root confinement: every path is resolved under one canonical production root.
//!
//! The root is chosen, in order, by a `--root DIR` option, an environment variable whose name
//! the caller supplies (the bundled binaries use [`ROOT_ENV`]), then the current directory.
//! Paths given to the tools are resolved under the root; `..` and absolute paths outside it
//! are refused. Receipts never record an absolute path: they record root-relative,
//! `/`-separated paths, so a production can be moved or mounted elsewhere without
//! invalidating them.
use std::{
    error::Error,
    ffi::OsString,
    path::{Component, Path, PathBuf},
};

/// Environment variable the bundled binaries read when `--root` is not given.
pub const ROOT_ENV: &str = "PROGRAMME_ROOT";

/// Choose the production root: explicit option, then environment value, then `.`.
///
/// An empty environment value counts as unset. Pure, so it can be tested without touching
/// the process environment.
///
/// ```
/// use std::{ffi::OsString, path::PathBuf};
/// use programme_mix::paths::resolve_root;
/// let env = Some(OsString::from("share"));
/// assert_eq!(resolve_root(Some(PathBuf::from("cli")), env.clone()), PathBuf::from("cli"));
/// assert_eq!(resolve_root(None, env), PathBuf::from("share"));
/// assert_eq!(resolve_root(None, Some(OsString::new())), PathBuf::from("."));
/// ```
#[must_use]
pub fn resolve_root(cli: Option<PathBuf>, env: Option<OsString>) -> PathBuf {
    cli.or_else(|| env.filter(|value| !value.is_empty()).map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Remove a `--root DIR` pair from `args` and resolve the production root.
///
/// `env_var` names the environment variable read from the process environment as the
/// fallback when `--root` is absent.
///
/// # Errors
///
/// Fails when `--root` is the last argument and has no directory after it.
///
/// ```
/// use std::{ffi::OsString, path::PathBuf};
/// use programme_mix::paths::take_root_option;
/// let mut args: Vec<OsString> = ["--plan", "p.json", "--root", "work"].map(Into::into).into();
/// assert_eq!(take_root_option(&mut args, "PROGRAMME_ROOT")?, PathBuf::from("work"));
/// assert_eq!(args, ["--plan", "p.json"].map(OsString::from));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn take_root_option(
    args: &mut Vec<OsString>,
    env_var: &str,
) -> Result<PathBuf, Box<dyn Error>> {
    let mut cli = None;
    if let Some(i) = args.iter().position(|a| a == "--root") {
        if i + 1 >= args.len() {
            return Err("--root needs a directory".into());
        }
        cli = Some(PathBuf::from(args.remove(i + 1)));
        args.remove(i);
    }
    Ok(resolve_root(cli, std::env::var_os(env_var)))
}

/// A canonical production root that resolves paths under it and writes them in receipt form.
#[derive(Clone, Debug)]
pub struct Root {
    dir: PathBuf,
}

impl Root {
    /// Canonicalise `dir`, which must exist and be a directory.
    ///
    /// # Errors
    ///
    /// Fails when `dir` does not exist, cannot be canonicalised, or is not a directory.
    pub fn new(dir: &Path) -> Result<Self, Box<dyn Error>> {
        let dir = std::fs::canonicalize(dir)
            .map_err(|e| format!("production root {}: {e}", dir.display()))?;
        if !dir.is_dir() {
            return Err("production root must be a directory".into());
        }
        Ok(Self { dir })
    }

    /// The canonical root directory.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Resolve a path under the root: relative paths are joined to the root and must have
    /// normal components only; absolute paths must lie inside it.
    ///
    /// # Errors
    ///
    /// As [`Root::rel`].
    pub fn resolve(&self, path: &Path) -> Result<PathBuf, Box<dyn Error>> {
        Ok(self.dir.join(self.rel(path)?))
    }

    /// The root-relative, `/`-separated form of `path` for a receipt.
    ///
    /// # Errors
    ///
    /// Rejects `..`, empty paths, non-UTF-8 paths and absolute paths outside the root.
    ///
    /// ```
    /// # use std::path::Path;
    /// # use programme_mix::paths::Root;
    /// let root = Root::new(Path::new("."))?;
    /// assert_eq!(root.rel(Path::new("a/b.wav"))?, "a/b.wav");
    /// assert!(root.rel(Path::new("../x")).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn rel(&self, path: &Path) -> Result<String, Box<dyn Error>> {
        let relative = if path.is_absolute() {
            path.strip_prefix(&self.dir)
                .map(Path::to_path_buf)
                .or_else(|_| {
                    std::fs::canonicalize(path)
                        .ok()
                        .and_then(|p| p.strip_prefix(&self.dir).ok().map(Path::to_path_buf))
                        .ok_or_else(|| {
                            format!("{} lies outside the production root", path.display())
                        })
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
                _ => return Err(format!("unsafe receipt path: {}", path.display()).into()),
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
        let dir = std::env::temp_dir().join(format!("pm-paths-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn root_precedence_is_cli_then_env_then_cwd() {
        let env = || Some(OsString::from("from-env"));
        assert_eq!(
            resolve_root(Some("cli".into()), env()),
            PathBuf::from("cli")
        );
        assert_eq!(resolve_root(None, env()), PathBuf::from("from-env"));
        assert_eq!(resolve_root(None, None), PathBuf::from("."));
        assert_eq!(
            resolve_root(None, Some(OsString::new())),
            PathBuf::from(".")
        );
    }

    #[test]
    fn root_option_is_removed_from_arguments() {
        let mut args: Vec<OsString> = ["a", "--root", "r", "b"].map(Into::into).into();
        assert_eq!(
            take_root_option(&mut args, "PROGRAMME_MIX_TEST_UNSET").unwrap(),
            PathBuf::from("r")
        );
        assert_eq!(args, ["a", "b"].map(OsString::from));
        let mut dangling: Vec<OsString> = vec!["--root".into()];
        assert!(take_root_option(&mut dangling, "PROGRAMME_MIX_TEST_UNSET").is_err());
    }

    #[test]
    fn absolute_inside_root_becomes_relative_and_outside_is_rejected() {
        let dir = temp();
        std::fs::create_dir_all(dir.join("a")).unwrap();
        std::fs::write(dir.join("a/f.wav"), b"x").unwrap();
        let root = Root::new(&dir).unwrap();
        assert_eq!(root.rel(&root.dir().join("a/f.wav")).unwrap(), "a/f.wav");
        assert_eq!(root.rel(Path::new("./a//f.wav")).unwrap(), "a/f.wav");
        assert!(root.rel(Path::new("/definitely/elsewhere")).is_err());
        assert!(root.rel(Path::new("a/../../escape")).is_err());
        assert!(root.rel(Path::new("a/../f.wav")).is_err());
        assert!(root.rel(Path::new("")).is_err());
        assert_eq!(
            root.resolve(Path::new("a/f.wav")).unwrap(),
            root.dir().join("a/f.wav")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_root_that_is_a_file_is_refused() {
        let dir = temp();
        std::fs::write(dir.join("file"), b"x").unwrap();
        assert!(Root::new(&dir.join("file")).is_err());
        assert!(Root::new(&dir.join("missing")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
