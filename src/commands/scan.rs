use crate::detectors::{backend, ci, frontend, git, monorepo, package_manager};
use crate::fsutil::dir_exists;
use crate::models::ScanResult;
use anyhow::{Context, Result};
use console::style;
use std::path::Path;

/// Recognized top-level project areas, in display order.
const KNOWN_AREAS: &[&str] = &[
    "frontend", "backend", "apps", "packages", "services", "web", "api", "infra", "docs", "scripts",
];

/// Run all detectors and assemble a deterministic [`ScanResult`].
pub fn scan(root: &Path) -> ScanResult {
    let monorepo = monorepo::detect(root);
    let frontend = frontend::detect(root);
    let backend = backend::detect(root);

    let repository_type = if monorepo.is_monorepo {
        "monorepo"
    } else if frontend.enabled || backend.enabled {
        "single"
    } else {
        "unknown"
    };

    let areas = KNOWN_AREAS
        .iter()
        .filter(|a| dir_exists(root, a))
        .map(|a| a.to_string())
        .collect();

    ScanResult {
        root: root.display().to_string(),
        repository_type: repository_type.to_string(),
        monorepo,
        package_manager: package_manager::detect(root),
        frontend,
        backend,
        ci: ci::detect(root),
        git: git::detect(root),
        areas,
    }
}

/// Persist a scan result to `.agentdoc/scan-result.json`.
pub fn save_scan_result(root: &Path, scan: &ScanResult) -> Result<()> {
    let dir = root.join(".agentdoc");
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("failed to create directory: {}", dir.display()))?;
    let json = serde_json::to_string_pretty(scan).context("failed to serialize scan result")?;
    let path = dir.join("scan-result.json");
    std::fs::write(&path, json + "\n")
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

/// `agentdoc scan` entry point: detect and print a summary, then save the JSON.
pub fn run(root: &Path, save: bool) -> Result<ScanResult> {
    let result = scan(root);
    print_summary(&result);
    if save {
        save_scan_result(root, &result)?;
        println!(
            "\n{} .agentdoc/scan-result.json",
            style("saved").green().bold()
        );
    }
    Ok(result)
}

/// Print a human-readable detection summary.
pub fn print_summary(scan: &ScanResult) {
    println!("{}", style("Detection result").bold().underlined());
    println!();
    println!("- Repository Type: {}", value(&scan.repository_type));
    println!(
        "- Monorepo: {} (confidence: {})",
        scan.monorepo.is_monorepo, scan.monorepo.confidence
    );
    if !scan.monorepo.reasons.is_empty() {
        for reason in &scan.monorepo.reasons {
            println!("    - {reason}");
        }
    }
    println!(
        "- Package Manager: {}",
        value(scan.package_manager.as_deref().unwrap_or("-"))
    );

    if scan.frontend.enabled {
        println!(
            "- Frontend: {}{}{}",
            opt(&scan.frontend.framework),
            suffix(&scan.frontend.language),
            suffix(&scan.frontend.bundler),
        );
    } else {
        println!("- Frontend: not detected");
    }

    if scan.backend.enabled {
        println!(
            "- Backend: {}{}{}",
            opt(&scan.backend.framework),
            suffix(&scan.backend.language),
            suffix(&scan.backend.build_tool),
        );
        if !scan.backend.database.is_empty() {
            println!("    - Data: {}", scan.backend.database.join(", "));
        }
    } else {
        println!("- Backend: not detected");
    }

    println!(
        "- CI: {}",
        value(scan.ci.provider.as_deref().unwrap_or("not detected"))
    );
    println!(
        "- Git: repo={}, github_remote={}, branch={}",
        scan.git.is_git_repo,
        scan.git.has_github_remote,
        scan.git.current_branch.as_deref().unwrap_or("-"),
    );
}

fn value(s: &str) -> console::StyledObject<&str> {
    style(s).cyan()
}

fn opt(s: &Option<String>) -> String {
    s.clone().unwrap_or_else(|| "-".to_string())
}

fn suffix(s: &Option<String>) -> String {
    match s {
        Some(v) if !v.is_empty() => format!(" + {v}"),
        _ => String::new(),
    }
}
