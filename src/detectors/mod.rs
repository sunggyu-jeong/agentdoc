pub mod backend;
pub mod ci;
pub mod frontend;
pub mod git;
pub mod monorepo;
pub mod package_manager;

use ignore::WalkBuilder;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Directory names that never contain meaningful project signals.
const NOISE_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "build",
    "dist",
    ".next",
    ".gradle",
    ".idea",
    "coverage",
    "vendor",
    ".venv",
    "out",
    "bin",
];

/// Find files named `name` under `root`, up to `max_depth`, skipping noise
/// directories. Results are sorted for deterministic output.
pub fn find_files(root: &Path, name: &str, max_depth: usize) -> Vec<PathBuf> {
    let mut results = Vec::new();
    let walker = WalkBuilder::new(root)
        .standard_filters(false)
        .hidden(false)
        .max_depth(Some(max_depth))
        .filter_entry(|entry| {
            entry
                .file_name()
                .to_str()
                .map(|n| !NOISE_DIRS.contains(&n))
                .unwrap_or(true)
        })
        .build();

    for entry in walker.flatten() {
        if entry.file_type().map(|t| t.is_file()).unwrap_or(false)
            && entry.file_name().to_str() == Some(name)
        {
            results.push(entry.into_path());
        }
    }
    results.sort();
    results
}

/// Collect the union of dependency and devDependency names across every
/// `package.json` found under `root`.
pub fn collect_npm_dependencies(root: &Path) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    for path in find_files(root, "package.json", 4) {
        let Some(text) = std::fs::read_to_string(&path).ok() else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        for section in ["dependencies", "devDependencies", "peerDependencies"] {
            if let Some(map) = value.get(section).and_then(|v| v.as_object()) {
                for key in map.keys() {
                    deps.insert(key.clone());
                }
            }
        }
    }
    deps
}
