use crate::models::ScanResult;
use serde::{Deserialize, Serialize};

/// User-facing configuration persisted to `.agentdoc/profile.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Profile {
    #[serde(default)]
    pub project: ProjectSection,
    #[serde(default)]
    pub frontend: FrontendSection,
    #[serde(default)]
    pub backend: BackendSection,
    #[serde(default)]
    pub ci: CiSection,
    #[serde(default)]
    pub security: SecuritySection,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectSection {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub repository_type: String,
    #[serde(default)]
    pub package_manager: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FrontendSection {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub framework: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub bundler: String,
    #[serde(default)]
    pub router: String,
    #[serde(default)]
    pub server_state: String,
    #[serde(default)]
    pub client_state: String,
    #[serde(default)]
    pub styling: String,
    #[serde(default)]
    pub test_runner: String,
    #[serde(default)]
    pub lint: String,
    #[serde(default)]
    pub api_policy: String,
    #[serde(default)]
    pub state_policy: String,
    #[serde(default)]
    pub test_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackendSection {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub framework: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub build_tool: String,
    #[serde(default)]
    pub database: String,
    #[serde(default)]
    pub test_runner: String,
    #[serde(default)]
    pub layering: String,
    #[serde(default)]
    pub transaction_policy: String,
    #[serde(default)]
    pub test_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CiSection {
    #[serde(default)]
    pub provider: String,
    #[serde(default = "default_true")]
    pub prefer_remote_full_suite: bool,
    #[serde(default = "default_true")]
    pub require_feature_branch: bool,
    #[serde(default = "default_true")]
    pub require_pr_for_remote_ci: bool,
    #[serde(default)]
    pub has_workflow: bool,
    #[serde(default)]
    pub has_github_remote: bool,
}

impl Default for CiSection {
    fn default() -> Self {
        Self {
            provider: String::new(),
            prefer_remote_full_suite: true,
            require_feature_branch: true,
            require_pr_for_remote_ci: true,
            has_workflow: false,
            has_github_remote: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySection {
    #[serde(default = "default_true")]
    pub prevent_secret_commit: bool,
    #[serde(default = "default_true")]
    pub forbid_default_jwt_secret_in_deployed_profiles: bool,
    #[serde(default = "default_true")]
    pub forbid_env_commit: bool,
    #[serde(default = "default_true")]
    pub forbid_secret_logging: bool,
    #[serde(default = "default_true")]
    pub require_test_on_auth_change: bool,
}

impl Default for SecuritySection {
    fn default() -> Self {
        Self {
            prevent_secret_commit: true,
            forbid_default_jwt_secret_in_deployed_profiles: true,
            forbid_env_commit: true,
            forbid_secret_logging: true,
            require_test_on_auth_change: true,
        }
    }
}

fn default_true() -> bool {
    true
}

impl Profile {
    /// Build an initial profile by pre-filling detected values from a scan.
    pub fn from_scan(scan: &ScanResult) -> Self {
        let f = &scan.frontend;
        let b = &scan.backend;

        Profile {
            project: ProjectSection {
                name: derive_project_name(scan),
                repository_type: scan.repository_type.clone(),
                package_manager: scan.package_manager.clone().unwrap_or_default(),
            },
            frontend: FrontendSection {
                enabled: f.enabled,
                framework: f.framework.clone().unwrap_or_default(),
                language: f.language.clone().unwrap_or_default(),
                bundler: f.bundler.clone().unwrap_or_default(),
                router: f.router.clone().unwrap_or_default(),
                server_state: f.server_state.clone().unwrap_or_default(),
                client_state: f.client_state.clone().unwrap_or_default(),
                styling: f.styling.clone().unwrap_or_default(),
                test_runner: f.test_runner.clone().unwrap_or_default(),
                lint: f.lint.clone().unwrap_or_default(),
                ..FrontendSection::default()
            },
            backend: BackendSection {
                enabled: b.enabled,
                framework: b.framework.clone().unwrap_or_default(),
                language: b.language.clone().unwrap_or_default(),
                build_tool: b.build_tool.clone().unwrap_or_default(),
                database: b.database.join(", "),
                test_runner: b.test_runner.clone().unwrap_or_default(),
                ..BackendSection::default()
            },
            ci: CiSection {
                provider: scan.ci.provider.clone().unwrap_or_default(),
                has_workflow: scan.ci.has_workflow,
                has_github_remote: scan.git.has_github_remote,
                ..CiSection::default()
            },
            security: SecuritySection::default(),
        }
    }
}

fn derive_project_name(scan: &ScanResult) -> String {
    std::path::Path::new(&scan.root)
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "project".to_string())
}
