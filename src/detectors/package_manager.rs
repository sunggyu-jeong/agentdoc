use crate::fsutil::file_exists;
use std::path::Path;

/// Detect the JavaScript package manager from lockfiles and workspace files.
/// Returns `None` when no Node project is present.
pub fn detect(root: &Path) -> Option<String> {
    if file_exists(root, "pnpm-lock.yaml") || file_exists(root, "pnpm-workspace.yaml") {
        Some("pnpm".to_string())
    } else if file_exists(root, "yarn.lock") {
        Some("yarn".to_string())
    } else if file_exists(root, "bun.lockb") {
        Some("bun".to_string())
    } else if file_exists(root, "package-lock.json") || file_exists(root, "package.json") {
        Some("npm".to_string())
    } else {
        None
    }
}
