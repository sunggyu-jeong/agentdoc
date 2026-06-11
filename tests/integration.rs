use agentdoc::commands::generate::{generate, load_profile, save_profile};
use agentdoc::commands::scan::scan;
use agentdoc::commands::validate::{all_passed, validate};
use agentdoc::detectors::{ci, monorepo};
use agentdoc::fsutil::WriteMode;
use agentdoc::models::profile::{BackendSection, FrontendSection, ProjectSection};
use agentdoc::models::Profile;
use agentdoc::render::{DocKind, Renderer};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn detects_frontend_from_package_json() {
    let scan = scan(&fixture("react-vite"));
    let f = &scan.frontend;
    assert!(f.enabled);
    assert_eq!(f.framework.as_deref(), Some("React"));
    assert_eq!(f.language.as_deref(), Some("TypeScript"));
    assert_eq!(f.bundler.as_deref(), Some("Vite"));
    assert_eq!(f.server_state.as_deref(), Some("tanstack-query"));
    assert_eq!(f.client_state.as_deref(), Some("zustand"));
    assert_eq!(f.test_runner.as_deref(), Some("vitest"));
    assert_eq!(scan.repository_type, "single");
}

#[test]
fn detects_monorepo_from_pnpm_workspace() {
    let detection = monorepo::detect(&fixture("pnpm-workspace"));
    assert!(detection.is_monorepo);
    assert_eq!(detection.confidence, "high");
    assert!(detection
        .reasons
        .iter()
        .any(|r| r.contains("pnpm-workspace.yaml")));
}

#[test]
fn detects_monorepo_from_frontend_and_backend() {
    let root = fixture("spring-react-monorepo");
    let scan = scan(&root);
    assert!(scan.monorepo.is_monorepo);
    assert_eq!(scan.repository_type, "monorepo");
    assert!(scan
        .monorepo
        .reasons
        .iter()
        .any(|r| r.contains("frontend/ and backend/")));
    assert_eq!(scan.frontend.framework.as_deref(), Some("Next.js"));
    assert_eq!(scan.backend.framework.as_deref(), Some("Spring Boot"));
    assert_eq!(scan.backend.language.as_deref(), Some("Java"));
    assert!(scan.backend.database.iter().any(|d| d == "PostgreSQL"));
}

#[test]
fn detects_github_actions_workflow() {
    let detection = ci::detect(&fixture("spring-react-monorepo"));
    assert!(detection.has_workflow);
    assert_eq!(detection.provider.as_deref(), Some("github-actions"));
    assert!(detection.workflow_files.iter().any(|f| f == "ci.yml"));
}

#[test]
fn renders_agents_document() {
    let root = fixture("spring-react-monorepo");
    let scan = scan(&root);
    let profile = Profile::from_scan(&scan);
    let renderer = Renderer::new().unwrap();
    let output = renderer.render(DocKind::Agents, &profile, &scan).unwrap();

    assert!(output.contains("Agent Instructions"));
    assert!(output.contains("Spring Boot"));
    assert!(output.contains("Next.js"));
    assert!(output.contains("monorepo"));
    // Deterministic: rendering twice yields identical output.
    let again = renderer.render(DocKind::Agents, &profile, &scan).unwrap();
    assert_eq!(output, again);
}

#[test]
fn renders_claude_document_importing_agents() {
    let root = fixture("react-vite");
    let scan = scan(&root);
    let profile = Profile::from_scan(&scan);
    let renderer = Renderer::new().unwrap();
    let output = renderer.render(DocKind::Claude, &profile, &scan).unwrap();
    assert!(output.contains("@AGENTS.md"));
}

#[test]
fn profile_round_trips_through_toml() {
    let dir = tempfile::tempdir().unwrap();
    let mut profile = Profile {
        project: ProjectSection {
            name: "demo".to_string(),
            repository_type: "monorepo".to_string(),
            package_manager: "pnpm".to_string(),
        },
        ..Profile::default()
    };
    profile.frontend.enabled = true;
    profile.frontend.framework = "React".to_string();

    save_profile(dir.path(), &profile).unwrap();
    let loaded = load_profile(dir.path()).unwrap().expect("profile present");

    assert_eq!(loaded.project.name, "demo");
    assert_eq!(loaded.project.repository_type, "monorepo");
    assert_eq!(loaded.project.package_manager, "pnpm");
    assert!(loaded.frontend.enabled);
    assert_eq!(loaded.frontend.framework, "React");
    // Defaulted booleans survive the round trip.
    assert!(loaded.ci.prefer_remote_full_suite);
    assert!(loaded.security.prevent_secret_commit);
}

#[test]
fn validate_passes_for_generated_project() {
    let dir = tempfile::tempdir().unwrap();
    let scan = scan(dir.path());
    let profile = Profile {
        project: ProjectSection {
            name: "demo".to_string(),
            repository_type: "single".to_string(),
            package_manager: "pnpm".to_string(),
        },
        frontend: FrontendSection {
            enabled: true,
            framework: "React".to_string(),
            ..FrontendSection::default()
        },
        backend: BackendSection {
            enabled: true,
            framework: "Spring Boot".to_string(),
            ..BackendSection::default()
        },
        ..Profile::default()
    };

    let mut confirm = |_: &str| true;
    generate(
        dir.path(),
        &profile,
        &scan,
        WriteMode::Overwrite,
        &mut confirm,
    )
    .unwrap();

    let checks = validate(dir.path());
    assert!(
        all_passed(&checks),
        "expected all checks to pass, got: {:?}",
        checks
    );
}

#[test]
fn validate_fails_for_empty_project() {
    let dir = tempfile::tempdir().unwrap();
    let checks = validate(dir.path());
    assert!(!all_passed(&checks));
}
