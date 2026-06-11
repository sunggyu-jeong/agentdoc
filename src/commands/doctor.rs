use crate::detectors::{ci, git};
use anyhow::Result;
use console::style;
use std::path::Path;
use std::process::Command;

/// `agentdoc doctor` entry point: report environment readiness.
pub fn run(root: &Path) -> Result<()> {
    println!("{}", style("Doctor").bold().underlined());
    println!();

    tool("rustc", &["--version"]);
    tool("cargo", &["--version"]);
    tool("git", &["--version"]);
    tool("gh", &["--version"]);

    let git = git::detect(root);
    line(
        git.is_git_repo,
        "git repository",
        if git.is_git_repo {
            "present"
        } else {
            "not a git repo"
        },
    );
    line(
        git.current_branch.is_some(),
        "current branch",
        git.current_branch.as_deref().unwrap_or("unknown"),
    );
    line(
        git.has_github_remote,
        "GitHub remote",
        git.remote_url.as_deref().unwrap_or("none"),
    );

    let ci = ci::detect(root);
    line(
        ci.has_workflow,
        "CI workflow",
        ci.provider.as_deref().unwrap_or("not found"),
    );

    let writable = check_writable(root);
    line(
        writable,
        "write permission",
        if writable { "ok" } else { "denied" },
    );

    Ok(())
}

fn tool(name: &str, args: &[&str]) {
    match Command::new(name).args(args).output() {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout);
            let first = version.lines().next().unwrap_or("").trim();
            line(true, name, first);
        }
        _ => line(false, name, "not found"),
    }
}

fn check_writable(root: &Path) -> bool {
    let probe = root.join(".agentdoc-write-probe.tmp");
    let result = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(&probe);
    result
}

fn line(ok: bool, name: &str, detail: &str) {
    let mark = if ok {
        style("OK  ").green().bold()
    } else {
        style("MISS").red().bold()
    };
    println!("  {mark}  {name}: {detail}");
}
