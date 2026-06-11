use serde::Serialize;

/// Result of scanning a project directory. Fully deterministic for a given tree.
#[derive(Debug, Clone, Serialize, Default)]
pub struct ScanResult {
    pub root: String,
    /// "monorepo" | "single" | "unknown"
    pub repository_type: String,
    pub monorepo: MonorepoDetection,
    pub package_manager: Option<String>,
    pub frontend: FrontendDetection,
    pub backend: BackendDetection,
    pub ci: CiDetection,
    pub git: GitDetection,
    /// Recognized top-level project areas, e.g. frontend, backend, infra, docs.
    pub areas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct MonorepoDetection {
    pub is_monorepo: bool,
    /// "high" | "medium" | "low" | "none"
    pub confidence: String,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct FrontendDetection {
    pub enabled: bool,
    pub framework: Option<String>,
    pub language: Option<String>,
    pub bundler: Option<String>,
    pub router: Option<String>,
    pub server_state: Option<String>,
    pub client_state: Option<String>,
    pub styling: Option<String>,
    pub test_runner: Option<String>,
    pub lint: Option<String>,
    pub detected: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct BackendDetection {
    pub enabled: bool,
    pub framework: Option<String>,
    pub language: Option<String>,
    pub build_tool: Option<String>,
    pub database: Vec<String>,
    pub test_runner: Option<String>,
    pub detected: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CiDetection {
    pub provider: Option<String>,
    pub has_workflow: bool,
    pub workflow_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct GitDetection {
    pub is_git_repo: bool,
    pub has_github_remote: bool,
    pub current_branch: Option<String>,
    pub remote_url: Option<String>,
}
