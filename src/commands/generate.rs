use crate::commands::scan::save_scan_result;
use crate::fsutil::{write_file, WriteMode, WriteOutcome};
use crate::models::{Profile, ScanResult};
use crate::render::{applicable_docs, Renderer};
use anyhow::{Context, Result};
use console::style;
use std::path::{Path, PathBuf};

/// Path to the persisted profile.
pub fn profile_path(root: &Path) -> PathBuf {
    root.join(".agentdoc").join("profile.toml")
}

/// Load a profile from `.agentdoc/profile.toml`, if present.
pub fn load_profile(root: &Path) -> Result<Option<Profile>> {
    let path = profile_path(root);
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let profile = toml::from_str::<Profile>(&text)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    Ok(Some(profile))
}

/// Write the profile to `.agentdoc/profile.toml`.
pub fn save_profile(root: &Path, profile: &Profile) -> Result<()> {
    let dir = root.join(".agentdoc");
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("failed to create directory: {}", dir.display()))?;
    let text = toml::to_string_pretty(profile).context("failed to serialize profile")?;
    let path = profile_path(root);
    std::fs::write(&path, text).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

/// Render every applicable document and persist the profile and scan result.
///
/// Returns the per-file outcome for reporting.
pub fn generate<F>(
    root: &Path,
    profile: &Profile,
    scan: &ScanResult,
    mode: WriteMode,
    confirm: &mut F,
) -> Result<Vec<(String, WriteOutcome)>>
where
    F: FnMut(&str) -> bool,
{
    let renderer = Renderer::new()?;
    let mut outcomes = Vec::new();

    for kind in applicable_docs(profile, scan) {
        let content = renderer.render(kind, profile, scan)?;
        let outcome = write_file(root, kind.output_path(), &content, mode, confirm)?;
        outcomes.push((kind.output_path().to_string(), outcome));
    }

    save_profile(root, profile)?;
    outcomes.push((".agentdoc/profile.toml".to_string(), WriteOutcome::Created));

    save_scan_result(root, scan)?;
    outcomes.push((
        ".agentdoc/scan-result.json".to_string(),
        WriteOutcome::Created,
    ));

    Ok(outcomes)
}

/// `agentdoc generate` entry point (non-interactive: overwrite by default).
pub fn run(root: &Path, force: bool) -> Result<()> {
    let scan = crate::commands::scan::scan(root);
    let profile = match load_profile(root)? {
        Some(p) => p,
        None => Profile::from_scan(&scan),
    };
    let mode = if force {
        WriteMode::Overwrite
    } else {
        WriteMode::Skip
    };
    let mut deny = |_: &str| false;
    let outcomes = generate(root, &profile, &scan, mode, &mut deny)?;
    print_outcomes(&outcomes);
    if !force {
        println!(
            "\n{}",
            style("note: existing files were skipped. re-run with --force to overwrite.").yellow()
        );
    }
    Ok(())
}

/// Print the result of a generation run.
pub fn print_outcomes(outcomes: &[(String, WriteOutcome)]) {
    println!("{}", style("Generated files").bold().underlined());
    println!();
    for (path, outcome) in outcomes {
        let label = match outcome {
            WriteOutcome::Created => style("created").green(),
            WriteOutcome::Overwritten => style("overwritten").yellow(),
            WriteOutcome::Skipped => style("skipped").dim(),
        };
        println!("  {label:>12}  {path}");
    }
}
