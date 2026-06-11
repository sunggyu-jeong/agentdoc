use crate::detectors::find_files;
use crate::fsutil::{dir_exists, file_exists, read_to_string_opt};
use crate::models::scan::MonorepoDetection;
use std::path::Path;

/// Detect whether the project is a monorepo, with a confidence level and the
/// list of signals that contributed to the decision.
pub fn detect(root: &Path) -> MonorepoDetection {
    let mut reasons: Vec<String> = Vec::new();
    let mut strong = 0usize;

    if file_exists(root, "pnpm-workspace.yaml") {
        reasons.push("pnpm-workspace.yaml exists".to_string());
        strong += 1;
    }
    if file_exists(root, "turbo.json") {
        reasons.push("turbo.json exists".to_string());
        strong += 1;
    }
    if file_exists(root, "nx.json") {
        reasons.push("nx.json exists".to_string());
        strong += 1;
    }
    if file_exists(root, "lerna.json") {
        reasons.push("lerna.json exists".to_string());
        strong += 1;
    }
    if dir_exists(root, "apps") {
        reasons.push("apps/ directory exists".to_string());
    }
    if dir_exists(root, "packages") {
        reasons.push("packages/ directory exists".to_string());
    }
    if dir_exists(root, "frontend") && dir_exists(root, "backend") {
        reasons.push("frontend/ and backend/ both exist".to_string());
        strong += 1;
    }

    let package_jsons = find_files(root, "package.json", 3);
    if package_jsons.len() > 1 {
        reasons.push(format!(
            "multiple package.json files ({})",
            package_jsons.len()
        ));
    }

    if gradle_has_multiple_includes(root) {
        reasons.push("settings.gradle declares multiple includes".to_string());
    }

    let is_monorepo = !reasons.is_empty();
    let confidence = if !is_monorepo {
        "none"
    } else if strong >= 1 && reasons.len() >= 2 {
        "high"
    } else if strong >= 1 || reasons.len() >= 2 {
        "medium"
    } else {
        "low"
    };

    MonorepoDetection {
        is_monorepo,
        confidence: confidence.to_string(),
        reasons,
    }
}

fn gradle_has_multiple_includes(root: &Path) -> bool {
    for name in ["settings.gradle", "settings.gradle.kts"] {
        for path in find_files(root, name, 3) {
            if let Some(text) = read_to_string_opt(&path) {
                let includes = text
                    .lines()
                    .filter(|line| line.trim_start().starts_with("include"))
                    .count();
                if includes > 1 {
                    return true;
                }
            }
        }
    }
    false
}
