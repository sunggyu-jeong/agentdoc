use crate::fsutil::{dir_exists, file_exists};
use crate::models::scan::CiDetection;
use std::path::Path;

/// Detect the CI provider and workflow files.
pub fn detect(root: &Path) -> CiDetection {
    let mut result = CiDetection::default();

    let workflows_dir = root.join(".github").join("workflows");
    if dir_exists(root, ".github/workflows") {
        if let Ok(entries) = std::fs::read_dir(&workflows_dir) {
            let mut files: Vec<String> = entries
                .flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.ends_with(".yml") || name.ends_with(".yaml") {
                        Some(name)
                    } else {
                        None
                    }
                })
                .collect();
            files.sort();
            if !files.is_empty() {
                result.has_workflow = true;
                result.provider = Some("github-actions".to_string());
                result.workflow_files = files;
            }
        }
    }

    if result.provider.is_none() && file_exists(root, ".gitlab-ci.yml") {
        result.provider = Some("gitlab-ci".to_string());
        result.has_workflow = true;
        result.workflow_files = vec![".gitlab-ci.yml".to_string()];
    }

    result
}
