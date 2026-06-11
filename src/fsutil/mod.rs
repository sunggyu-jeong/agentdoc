use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Resolve the project root to operate on. Defaults to the current directory.
pub fn resolve_root(explicit: Option<&Path>) -> Result<PathBuf> {
    let root = match explicit {
        Some(p) => p.to_path_buf(),
        None => std::env::current_dir().context("current directory is not accessible")?,
    };
    if !root.exists() {
        anyhow::bail!(
            "target path does not exist: {}\nhint: pass an existing directory with --path",
            root.display()
        );
    }
    Ok(root)
}

/// Whether a regular file exists at `root/rel`.
pub fn file_exists(root: &Path, rel: &str) -> bool {
    root.join(rel).is_file()
}

/// Whether a directory exists at `root/rel`.
pub fn dir_exists(root: &Path, rel: &str) -> bool {
    root.join(rel).is_dir()
}

/// Read a file to a string if it exists, otherwise return None.
pub fn read_to_string_opt(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Decision about writing a generated file when a path already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteMode {
    /// Overwrite existing files without asking.
    Overwrite,
    /// Skip files that already exist.
    Skip,
    /// Ask the caller's callback for each conflict.
    Prompt,
}

/// Outcome of a single write attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    Created,
    Overwritten,
    Skipped,
}

/// Write `contents` to `root/rel`, creating parent directories as needed.
///
/// `confirm` is invoked only in `WriteMode::Prompt` when the file already
/// exists; returning `true` overwrites, `false` skips.
pub fn write_file<F>(
    root: &Path,
    rel: &str,
    contents: &str,
    mode: WriteMode,
    confirm: &mut F,
) -> Result<WriteOutcome>
where
    F: FnMut(&str) -> bool,
{
    let target = root.join(rel);
    let exists = target.exists();

    if exists {
        let overwrite = match mode {
            WriteMode::Overwrite => true,
            WriteMode::Skip => false,
            WriteMode::Prompt => confirm(rel),
        };
        if !overwrite {
            return Ok(WriteOutcome::Skipped);
        }
    }

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory: {}", parent.display()))?;
    }
    std::fs::write(&target, contents)
        .with_context(|| format!("failed to write file: {}", target.display()))?;

    Ok(if exists {
        WriteOutcome::Overwritten
    } else {
        WriteOutcome::Created
    })
}
