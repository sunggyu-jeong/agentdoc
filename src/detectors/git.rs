use crate::fsutil::read_to_string_opt;
use crate::models::scan::GitDetection;
use std::path::Path;

/// Detect git repository state by reading `.git` metadata directly, so the
/// result does not depend on the `git` binary being installed.
pub fn detect(root: &Path) -> GitDetection {
    let mut result = GitDetection::default();
    let git_dir = root.join(".git");
    if !git_dir.is_dir() {
        return result;
    }
    result.is_git_repo = true;

    if let Some(head) = read_to_string_opt(&git_dir.join("HEAD")) {
        let head = head.trim();
        if let Some(rest) = head.strip_prefix("ref: refs/heads/") {
            result.current_branch = Some(rest.trim().to_string());
        }
    }

    if let Some(config) = read_to_string_opt(&git_dir.join("config")) {
        for line in config.lines() {
            let line = line.trim();
            if let Some(url) = line.strip_prefix("url = ") {
                let url = url.trim();
                if url.contains("github.com") {
                    result.has_github_remote = true;
                    result.remote_url = Some(url.to_string());
                    break;
                }
                if result.remote_url.is_none() {
                    result.remote_url = Some(url.to_string());
                }
            }
        }
    }

    result
}
