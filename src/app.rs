use crate::commands::generate::{generate, load_profile};
use crate::commands::scan::{print_summary, scan};
use crate::commands::{import, validate};
use crate::fsutil::{resolve_root, WriteMode};
use crate::models::{Profile, ScanResult};
use crate::render::{applicable_docs, DocKind, Renderer};
use crate::wizard::main_menu::{main_menu, menu_labels, MenuChoice};
use crate::wizard::{
    confirm_detection, confirm_overwrite, fill_backend, fill_ci, fill_frontend, fill_security,
    DetectionChoice,
};
use anyhow::Result;
use console::{style, Term};
use inquire::Confirm;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Frontend,
    Backend,
    Ci,
    Security,
}

/// Entry point for the interactive wizard (`agentdoc` with no subcommand).
pub fn run() -> Result<()> {
    let root = resolve_root(None)?;
    print_banner();

    // Without a terminal we cannot prompt; show the menu preview and exit
    // cleanly so smoke tests and piped invocations succeed.
    if !Term::stdout().is_term() {
        print_non_interactive_hint(&root);
        return Ok(());
    }

    loop {
        match main_menu()? {
            MenuChoice::Quit => {
                println!("종료합니다.");
                break;
            }
            MenuChoice::Scan => {
                crate::commands::scan::run(&root, true)?;
            }
            MenuChoice::ShowConfig => show_config(&root)?,
            MenuChoice::Import => {
                import::run(&root)?;
            }
            MenuChoice::GenerateAll => generate_flow(
                &root,
                &[
                    Section::Frontend,
                    Section::Backend,
                    Section::Ci,
                    Section::Security,
                ],
            )?,
            MenuChoice::GenerateFrontend => generate_flow(&root, &[Section::Frontend])?,
            MenuChoice::GenerateBackend => generate_flow(&root, &[Section::Backend])?,
            MenuChoice::GenerateCi => generate_flow(&root, &[Section::Ci])?,
            MenuChoice::GenerateSecurity => generate_flow(&root, &[Section::Security])?,
        }
        println!();
    }
    Ok(())
}

fn print_banner() {
    println!("{}", style("AgentDoc").bold().cyan());
    println!();
}

fn print_non_interactive_hint(root: &Path) {
    println!("대화형 메뉴 (터미널에서 실행 시 표시됩니다):");
    println!();
    println!("? 무엇을 생성할까요?");
    for (i, label) in menu_labels().iter().enumerate() {
        let marker = if i == 0 { ">" } else { " " };
        println!("{marker} {label}");
    }
    println!();
    println!(
        "비대화형 환경에서는 서브커맨드를 사용하세요: {}",
        style("agentdoc scan | generate | validate | import | doctor").dim()
    );
    // Still surface a detection summary so the run is useful when piped.
    println!();
    print_summary(&scan(root));
}

fn generate_flow(root: &Path, sections: &[Section]) -> Result<()> {
    let scan = scan(root);
    print_summary(&scan);
    println!();

    let choice = confirm_detection()?;
    let mut profile = match choice {
        DetectionChoice::FromScratch => Profile::from_scan(&scan),
        _ => load_profile(root)?.unwrap_or_else(|| Profile::from_scan(&scan)),
    };
    // Keep detected stack values in sync with the latest scan.
    sync_detected(&mut profile, &scan);

    for section in sections {
        match section {
            Section::Frontend => fill_frontend(&mut profile)?,
            Section::Backend => fill_backend(&mut profile)?,
            Section::Ci => fill_ci(&mut profile)?,
            Section::Security => fill_security(&mut profile)?,
        }
    }

    preview(&profile, &scan)?;

    let proceed = Confirm::new("이 내용으로 파일을 생성할까요?")
        .with_default(true)
        .prompt()?;
    if !proceed {
        println!("{}", style("생성을 취소했습니다.").yellow());
        return Ok(());
    }

    let mut confirm = |path: &str| confirm_overwrite(path);
    let outcomes = generate(root, &profile, &scan, WriteMode::Prompt, &mut confirm)?;
    println!();
    crate::commands::generate::print_outcomes(&outcomes);

    println!();
    let checks = validate::validate(root);
    validate::print_checks(&checks);
    Ok(())
}

/// Refresh detected stack fields from the scan while keeping user policy answers.
fn sync_detected(profile: &mut Profile, scan: &ScanResult) {
    profile.project.repository_type = scan.repository_type.clone();
    if profile.project.package_manager.is_empty() {
        profile.project.package_manager = scan.package_manager.clone().unwrap_or_default();
    }
    let f = &scan.frontend;
    if f.enabled {
        profile.frontend.enabled = true;
        set_if_empty(&mut profile.frontend.framework, &f.framework);
        set_if_empty(&mut profile.frontend.language, &f.language);
        set_if_empty(&mut profile.frontend.bundler, &f.bundler);
        set_if_empty(&mut profile.frontend.router, &f.router);
        set_if_empty(&mut profile.frontend.server_state, &f.server_state);
        set_if_empty(&mut profile.frontend.client_state, &f.client_state);
        set_if_empty(&mut profile.frontend.styling, &f.styling);
        set_if_empty(&mut profile.frontend.test_runner, &f.test_runner);
        set_if_empty(&mut profile.frontend.lint, &f.lint);
    }
    let b = &scan.backend;
    if b.enabled {
        profile.backend.enabled = true;
        set_if_empty(&mut profile.backend.framework, &b.framework);
        set_if_empty(&mut profile.backend.language, &b.language);
        set_if_empty(&mut profile.backend.build_tool, &b.build_tool);
        set_if_empty(&mut profile.backend.test_runner, &b.test_runner);
        if profile.backend.database.is_empty() {
            profile.backend.database = b.database.join(", ");
        }
    }
    if profile.ci.provider.is_empty() {
        profile.ci.provider = scan.ci.provider.clone().unwrap_or_default();
    }
    profile.ci.has_workflow = scan.ci.has_workflow;
    profile.ci.has_github_remote = scan.git.has_github_remote;
}

fn set_if_empty(target: &mut String, source: &Option<String>) {
    if target.is_empty() {
        if let Some(value) = source {
            *target = value.clone();
        }
    }
}

fn preview(profile: &Profile, scan: &ScanResult) -> Result<()> {
    let renderer = Renderer::new()?;
    let content = renderer.render(DocKind::Agents, profile, scan)?;
    println!();
    println!("{}", style("미리보기: AGENTS.md").bold().underlined());
    println!("{}", style("────────────────────────────").dim());
    print!("{content}");
    println!("{}", style("────────────────────────────").dim());
    println!();
    println!(
        "생성될 파일: {}",
        applicable_docs(profile, scan)
            .iter()
            .map(|d| d.output_path())
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

fn show_config(root: &Path) -> Result<()> {
    match load_profile(root)? {
        Some(profile) => {
            println!(
                "{}",
                style("현재 설정 (.agentdoc/profile.toml)")
                    .bold()
                    .underlined()
            );
            println!();
            print!("{}", toml::to_string_pretty(&profile)?);
        }
        None => {
            println!("{}", style("저장된 설정이 없습니다.").yellow());
            println!("먼저 지침서를 생성하면 .agentdoc/profile.toml 이 만들어집니다.");
        }
    }
    Ok(())
}
