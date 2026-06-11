use crate::commands::generate::load_profile;
use crate::commands::scan::scan;
use crate::fsutil::{dir_exists, file_exists, read_to_string_opt};
use crate::models::{Profile, ScanResult};
use anyhow::Result;
use console::style;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
pub struct Check {
    pub status: CheckStatus,
    pub message: String,
}

impl Check {
    fn ok(msg: impl Into<String>) -> Self {
        Check {
            status: CheckStatus::Ok,
            message: msg.into(),
        }
    }
    fn warn(msg: impl Into<String>) -> Self {
        Check {
            status: CheckStatus::Warn,
            message: msg.into(),
        }
    }
    fn fail(msg: impl Into<String>) -> Self {
        Check {
            status: CheckStatus::Fail,
            message: msg.into(),
        }
    }
}

/// Validate generated instruction documents against the scan and profile.
pub fn validate(root: &Path) -> Vec<Check> {
    let scan = scan(root);
    let profile = load_profile(root).ok().flatten();
    validate_with(root, &scan, profile.as_ref())
}

/// Core validation logic, separated for testability.
pub fn validate_with(root: &Path, scan: &ScanResult, profile: Option<&Profile>) -> Vec<Check> {
    let mut checks = Vec::new();

    // AGENTS.md
    if file_exists(root, "AGENTS.md") {
        checks.push(Check::ok("AGENTS.md exists"));
    } else {
        checks.push(Check::fail("AGENTS.md missing"));
    }

    // CLAUDE.md and its import of AGENTS.md
    let claude = read_to_string_opt(&root.join("CLAUDE.md"));
    match &claude {
        Some(text) if text.contains("AGENTS.md") => {
            checks.push(Check::ok("CLAUDE.md imports AGENTS.md"));
        }
        Some(_) => checks.push(Check::warn(
            "CLAUDE.md exists but does not reference AGENTS.md",
        )),
        None => checks.push(Check::fail("CLAUDE.md missing")),
    }

    // .claude/rules directory
    if dir_exists(root, ".claude/rules") {
        checks.push(Check::ok(".claude/rules/ exists"));
    } else {
        checks.push(Check::fail(".claude/rules/ missing"));
    }

    // CI rule
    if file_exists(root, ".claude/rules/ci.md") {
        checks.push(Check::ok(".claude/rules/ci.md exists"));
    } else {
        checks.push(Check::fail("CI rule missing: .claude/rules/ci.md"));
    }

    // Security rule
    if file_exists(root, ".claude/rules/security.md") {
        let text = read_to_string_opt(&root.join(".claude/rules/security.md")).unwrap_or_default();
        if text.to_lowercase().contains("secret") {
            checks.push(Check::ok(".claude/rules/security.md exists"));
        } else {
            checks.push(Check::warn(
                ".claude/rules/security.md exists but has no secret-handling rule",
            ));
        }
    } else {
        checks.push(Check::fail("security rule missing: no hardcoded secrets"));
    }

    // profile.toml
    match profile {
        Some(_) => checks.push(Check::ok(".agentdoc/profile.toml exists")),
        None => checks.push(Check::fail(".agentdoc/profile.toml missing")),
    }

    // monorepo consistency
    if let Some(profile) = profile {
        let profile_mono = profile.project.repository_type == "monorepo";
        if profile_mono != scan.monorepo.is_monorepo {
            checks.push(Check::warn(format!(
                "monorepo mismatch: detected={}, profile repository_type={}",
                scan.monorepo.is_monorepo, profile.project.repository_type
            )));
        } else {
            checks.push(Check::ok("monorepo detection matches profile"));
        }

        // frontend config presence and framework match
        if profile.frontend.enabled {
            if !file_exists(root, ".claude/rules/frontend.md") {
                checks.push(Check::fail(
                    "frontend enabled but .claude/rules/frontend.md missing",
                ));
            }
            if let Some(detected) = &scan.frontend.framework {
                if !profile.frontend.framework.is_empty() && &profile.frontend.framework != detected
                {
                    checks.push(Check::warn(format!(
                        "frontend framework detected as {} but profile says {}",
                        detected, profile.frontend.framework
                    )));
                }
            }
        }

        // backend config presence and framework match
        if profile.backend.enabled {
            if !file_exists(root, ".claude/rules/backend.md") {
                checks.push(Check::fail(
                    "backend enabled but .claude/rules/backend.md missing",
                ));
            }
            if let Some(detected) = &scan.backend.framework {
                if !profile.backend.framework.is_empty() && &profile.backend.framework != detected {
                    checks.push(Check::warn(format!(
                        "backend framework detected as {} but profile says {}",
                        detected, profile.backend.framework
                    )));
                }
            }
        }
    }

    // monorepo rule file
    if scan.monorepo.is_monorepo && !file_exists(root, ".claude/rules/monorepo.md") {
        checks.push(Check::warn(
            "monorepo detected but .claude/rules/monorepo.md missing",
        ));
    }

    checks
}

/// Whether the check set contains no failures.
pub fn all_passed(checks: &[Check]) -> bool {
    !checks.iter().any(|c| c.status == CheckStatus::Fail)
}

/// `agentdoc validate` entry point. Returns true when no checks fail.
pub fn run(root: &Path) -> Result<bool> {
    let checks = validate(root);
    print_checks(&checks);
    Ok(all_passed(&checks))
}

/// Print a formatted validation report.
pub fn print_checks(checks: &[Check]) {
    println!("{}", style("Validation result").bold().underlined());
    println!();
    for check in checks {
        let label = match check.status {
            CheckStatus::Ok => style("OK  ").green().bold(),
            CheckStatus::Warn => style("WARN").yellow().bold(),
            CheckStatus::Fail => style("FAIL").red().bold(),
        };
        println!("  {label}  {}", check.message);
    }
}
