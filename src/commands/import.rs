use crate::commands::generate::load_profile;
use crate::commands::scan::scan;
use crate::fsutil::file_exists;
use crate::models::Profile;
use anyhow::Result;
use console::style;
use std::path::Path;

/// Known instruction files that may already exist in a project.
const KNOWN_FILES: &[&str] = &[
    "AGENTS.md",
    "CLAUDE.md",
    ".claude/rules/frontend.md",
    ".claude/rules/backend.md",
    ".claude/rules/ci.md",
    ".claude/rules/security.md",
    ".claude/rules/monorepo.md",
    ".agentdoc/profile.toml",
];

/// Inspect existing instruction assets and return a usable profile.
///
/// If a profile already exists it is loaded; otherwise one is derived from a
/// fresh scan so the user can continue from detected values.
pub fn import(root: &Path) -> Result<(Vec<String>, Profile)> {
    let found: Vec<String> = KNOWN_FILES
        .iter()
        .filter(|f| file_exists(root, f))
        .map(|f| f.to_string())
        .collect();

    let profile = match load_profile(root)? {
        Some(p) => p,
        None => Profile::from_scan(&scan(root)),
    };

    Ok((found, profile))
}

/// `agentdoc import` entry point.
pub fn run(root: &Path) -> Result<Profile> {
    let (found, profile) = import(root)?;

    println!("{}", style("Import").bold().underlined());
    println!();
    if found.is_empty() {
        println!("  no existing instruction files found; deriving profile from scan");
    } else {
        println!("  existing instruction files:");
        for file in &found {
            println!("    - {file}");
        }
    }

    println!();
    println!("  resolved profile:");
    println!("    project.name           = {}", profile.project.name);
    println!(
        "    project.repository_type= {}",
        profile.project.repository_type
    );
    println!(
        "    project.package_manager= {}",
        profile.project.package_manager
    );
    println!("    frontend.enabled       = {}", profile.frontend.enabled);
    if profile.frontend.enabled {
        println!(
            "    frontend.framework     = {}",
            profile.frontend.framework
        );
    }
    println!("    backend.enabled        = {}", profile.backend.enabled);
    if profile.backend.enabled {
        println!("    backend.framework      = {}", profile.backend.framework);
    }
    println!("    ci.provider            = {}", profile.ci.provider);

    Ok(profile)
}
