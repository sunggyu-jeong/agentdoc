use agentdoc::cli::{Cli, Command};
use agentdoc::fsutil::resolve_root;
use agentdoc::{app, commands};
use anyhow::Result;
use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    let cli = Cli::parse();

    let Some(command) = cli.command else {
        // No subcommand: launch the interactive wizard.
        app::run()?;
        return Ok(ExitCode::SUCCESS);
    };

    let root = resolve_root(cli.path.as_deref())?;

    match command {
        Command::Scan { no_save } => {
            commands::scan::run(&root, !no_save)?;
        }
        Command::Generate { force } => {
            commands::generate::run(&root, force)?;
        }
        Command::Validate => {
            let ok = commands::validate::run(&root)?;
            if !ok {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Import => {
            commands::import::run(&root)?;
        }
        Command::Doctor => {
            commands::doctor::run(&root)?;
        }
    }

    Ok(ExitCode::SUCCESS)
}
