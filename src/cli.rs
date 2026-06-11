use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// AgentDoc: deterministic generator for tool-agnostic AI agent instructions.
///
/// Run with no subcommand to launch the interactive wizard.
#[derive(Debug, Parser)]
#[command(name = "agentdoc", version, about, long_about = None)]
pub struct Cli {
    /// Project root to operate on (defaults to the current directory).
    #[arg(long, global = true, value_name = "DIR")]
    pub path: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Scan the project and print a detection summary.
    Scan {
        /// Do not write `.agentdoc/scan-result.json`.
        #[arg(long)]
        no_save: bool,
    },
    /// Generate instruction documents from the detected/saved profile.
    Generate {
        /// Overwrite existing files instead of skipping them.
        #[arg(long)]
        force: bool,
    },
    /// Validate generated instruction documents.
    Validate,
    /// Inspect existing instruction assets and resolve a profile.
    Import,
    /// Report environment readiness (toolchain, git, CI, permissions).
    Doctor,
}
