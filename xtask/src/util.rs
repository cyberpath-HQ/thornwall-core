// SPDX-License-Identifier: Apache-2.0

//! Filesystem, output and workspace helpers shared by the xtask commands.

use std::error::Error;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Boxed error type used by every xtask command.
pub type DynError = Box<dyn Error>;

/// Returns the workspace root by walking up from the current directory.
///
/// A directory is accepted as the workspace root when it contains both the
/// root `Cargo.toml` and the canonical lint baseline file.
///
/// # Errors
///
/// Returns an error when no ancestor directory contains the workspace markers.
pub fn workspace_root() -> Result<PathBuf, DynError> {
    let current = std::env::current_dir()?;
    for ancestor in current.ancestors() {
        let cargo = ancestor.join("Cargo.toml");
        let baseline = ancestor.join("docs/lints/clippy-baseline.toml");
        if cargo.is_file() && baseline.is_file() {
            return Ok(ancestor.to_path_buf());
        }
    }
    Err("unable to locate the thornwall-core workspace root".into())
}

/// Returns the fixed directories where xtask may read and write files.
///
/// # Errors
///
/// Returns an error when the workspace root or temporary base cannot be
/// canonicalized.
fn allowed_roots() -> Result<Vec<PathBuf>, DynError> {
    let workspace = workspace_root()?.canonicalize()?;
    let test_base = std::env::temp_dir().join("thornwall-xtask-tests");
    let mut roots = vec![workspace];
    if test_base.exists() {
        roots.push(test_base.canonicalize()?);
    }
    Ok(roots)
}

/// Validates that a path resolves below a trusted root directory.
///
/// # Errors
///
/// Returns an error when the path cannot be canonicalized or escapes every
/// trusted root.
fn checked_workspace_path(path: &Path) -> Result<PathBuf, DynError> {
    let roots = allowed_roots()?;
    let candidate = if path.exists() {
        path.canonicalize()?
    } else {
        let parent = path
            .parent()
            .ok_or("path has no parent directory")?
            .canonicalize()?;
        let name = path.file_name().ok_or("path has no file name")?;
        parent.join(name)
    };
    if !roots.iter().any(|root| candidate.starts_with(root)) {
        return Err("path escapes the trusted workspace or test directories".into());
    }
    Ok(candidate)
}

/// Reads a UTF-8 file into a string.
///
/// # Errors
///
/// Returns an error when the file cannot be read or is not valid UTF-8.
pub fn read_text(path: &Path) -> Result<String, DynError> {
    let checked = checked_workspace_path(path)?;
    Ok(fs::read_to_string(checked)?)
}

/// Writes a UTF-8 string to a path, creating missing parent directories.
///
/// # Errors
///
/// Returns an error when a directory cannot be created or the file cannot be
/// written.
pub fn write_text(path: &Path, content: &str) -> Result<(), DynError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let checked = checked_workspace_path(path)?;
    fs::write(checked, content)?;
    Ok(())
}

/// Writes a single line to standard output.
///
/// # Errors
///
/// Returns an error when standard output cannot be written.
pub fn out(message: &str) -> Result<(), DynError> {
    writeln!(std::io::stdout().lock(), "{message}")?;
    Ok(())
}

/// Recursively lists regular files below a root directory in sorted order.
///
/// Symbolic links are not followed. Directory names listed in `skip_dirs` are
/// pruned from the walk.
///
/// # Errors
///
/// Returns an error when a directory entry cannot be read.
pub fn walk_files(root: &Path, skip_dirs: &[&str]) -> Result<Vec<PathBuf>, DynError> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let path = entry.path();
            if file_type.is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if skip_dirs.iter().any(|skip| name.as_ref() == *skip) {
                    continue;
                }
                pending.push(path);
            } else if file_type.is_symlink() {
                continue;
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Test-only helpers for creating isolated fixture directories.
#[cfg(test)]
pub mod test_support {
    use super::DynError;
    use std::fs;
    use std::path::{Component, Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Monotonic counter that keeps parallel test directories unique.
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    /// Validates a fixture label as a single safe path component.
    fn safe_label(label: &str) -> Result<String, DynError> {
        let valid = !label.is_empty()
            && label.len() <= 64
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        if !valid {
            return Err("fixture label must contain only ASCII letters, digits, '-' or '_'".into());
        }
        Ok(label.to_owned())
    }

    /// Joins a relative fixture path below a trusted base directory.
    ///
    /// Every component must be a plain name: absolute paths, parent
    /// traversal, prefixes and backslashes are rejected before touching disk.
    fn safe_join(base: &Path, relative: &str) -> Result<PathBuf, DynError> {
        if relative.is_empty() || relative.contains('\\') || relative.contains('\0') {
            return Err("fixture path must be a non-empty forward-slash relative path".into());
        }
        let mut joined = base.to_path_buf();
        for component in Path::new(relative).components() {
            match component {
                Component::Normal(part) => joined.push(part),
                Component::Prefix(_)
                | Component::RootDir
                | Component::CurDir
                | Component::ParentDir => {
                    return Err("fixture path must contain only plain relative components".into());
                }
            }
        }
        if !joined.starts_with(base) {
            return Err("fixture path escapes the temporary directory".into());
        }
        Ok(joined)
    }

    /// A temporary fixture directory that is removed explicitly by the test.
    pub struct TempDir {
        /// Absolute path of the temporary directory.
        path: PathBuf,
        /// Canonical temporary test base directory.
        base: PathBuf,
    }

    impl TempDir {
        /// Creates a unique temporary directory below the system temp dir.
        ///
        /// # Errors
        ///
        /// Returns an error when the directory cannot be created.
        pub fn new(label: &str) -> Result<Self, DynError> {
            let label = safe_label(label)?;
            let base = std::env::temp_dir().join("thornwall-xtask-tests");
            fs::create_dir_all(&base)?;
            let base = base.canonicalize()?;
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let candidate = base.join(format!("{label}-{}-{id}", std::process::id()));
            if candidate.exists() {
                fs::remove_dir_all(&candidate)?;
            }
            fs::create_dir_all(&candidate)?;
            let path = candidate.canonicalize()?;
            if !path.starts_with(&base) {
                return Err("temporary fixture path escapes the test base directory".into());
            }
            Ok(Self { path, base })
        }

        /// Returns the directory path.
        pub fn path(&self) -> &Path {
            &self.path
        }

        /// Writes a UTF-8 fixture file relative to the temporary directory.
        ///
        /// # Errors
        ///
        /// Returns an error when the file cannot be written.
        pub fn write(&self, relative: &str, content: &str) -> Result<(), DynError> {
            let target = safe_join(&self.path, relative)?;
            let parent = target
                .parent()
                .ok_or("fixture target has no parent directory")?;
            fs::create_dir_all(parent)?;
            let parent = parent.canonicalize()?;
            if !parent.starts_with(&self.path) {
                return Err("fixture target escapes the temporary directory".into());
            }
            let name = target
                .file_name()
                .ok_or("fixture target has no file name")?;
            let checked = parent.join(name);
            fs::write(checked, content)?;
            Ok(())
        }

        /// Removes the temporary directory tree.
        ///
        /// # Errors
        ///
        /// Returns an error when the directory cannot be removed.
        pub fn cleanup(self) -> Result<(), DynError> {
            if !self.path.starts_with(&self.base) {
                return Err("refusing to remove a directory outside the test base".into());
            }
            fs::remove_dir_all(&self.path)?;
            Ok(())
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::{read_text, walk_files, write_text};
    use crate::util::test_support::TempDir;
    use std::path::Path;

    /// Walking a fixture tree returns sorted files and skips ignored directories.
    #[test]
    fn walk_files_skips_ignored_directories() -> Result<(), super::DynError> {
        let temp = TempDir::new("util-walk")?;
        temp.write("b.txt", "b")?;
        temp.write("a.txt", "a")?;
        temp.write("target/ignored.txt", "ignored")?;
        let files = walk_files(temp.path(), &["target"])?;
        let names: Vec<String> = files
            .iter()
            .filter_map(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec!["a.txt".to_owned(), "b.txt".to_owned()],
            "walk must return sorted regular files and skip target"
        );
        temp.cleanup()?;
        Ok(())
    }

    /// Writing and reading a nested fixture file round-trips the content.
    #[test]
    fn write_text_creates_parents() -> Result<(), super::DynError> {
        let temp = TempDir::new("util-write")?;
        let target = temp.path().join("nested/file.txt");
        write_text(&target, "content")?;
        let read = read_text(Path::new(&target))?;
        assert_eq!(read, "content", "file content must round-trip");
        temp.cleanup()?;
        Ok(())
    }
}
