use crate::models::{Profile, ScanResult};
use anyhow::{Context, Result};
use serde_json::json;
use tera::Tera;

const T_AGENTS: &str = include_str!("../../templates/AGENTS.md.tera");
const T_CLAUDE: &str = include_str!("../../templates/CLAUDE.md.tera");
const T_FRONTEND: &str = include_str!("../../templates/rules/frontend.md.tera");
const T_BACKEND: &str = include_str!("../../templates/rules/backend.md.tera");
const T_CI: &str = include_str!("../../templates/rules/ci.md.tera");
const T_SECURITY: &str = include_str!("../../templates/rules/security.md.tera");
const T_MONOREPO: &str = include_str!("../../templates/rules/monorepo.md.tera");

/// A document the generator can produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    Agents,
    Claude,
    RulesFrontend,
    RulesBackend,
    RulesCi,
    RulesSecurity,
    RulesMonorepo,
}

impl DocKind {
    /// Output path relative to the project root.
    pub fn output_path(self) -> &'static str {
        match self {
            DocKind::Agents => "AGENTS.md",
            DocKind::Claude => "CLAUDE.md",
            DocKind::RulesFrontend => ".claude/rules/frontend.md",
            DocKind::RulesBackend => ".claude/rules/backend.md",
            DocKind::RulesCi => ".claude/rules/ci.md",
            DocKind::RulesSecurity => ".claude/rules/security.md",
            DocKind::RulesMonorepo => ".claude/rules/monorepo.md",
        }
    }

    fn template_name(self) -> &'static str {
        match self {
            DocKind::Agents => "AGENTS.md",
            DocKind::Claude => "CLAUDE.md",
            DocKind::RulesFrontend => "rules/frontend.md",
            DocKind::RulesBackend => "rules/backend.md",
            DocKind::RulesCi => "rules/ci.md",
            DocKind::RulesSecurity => "rules/security.md",
            DocKind::RulesMonorepo => "rules/monorepo.md",
        }
    }
}

/// Decide which documents to generate for the given profile/scan combination.
pub fn applicable_docs(profile: &Profile, scan: &ScanResult) -> Vec<DocKind> {
    let mut docs = vec![DocKind::Agents, DocKind::Claude];
    if profile.frontend.enabled {
        docs.push(DocKind::RulesFrontend);
    }
    if profile.backend.enabled {
        docs.push(DocKind::RulesBackend);
    }
    docs.push(DocKind::RulesCi);
    docs.push(DocKind::RulesSecurity);
    if scan.monorepo.is_monorepo {
        docs.push(DocKind::RulesMonorepo);
    }
    docs
}

/// Renders documents from embedded Tera templates.
pub struct Renderer {
    tera: Tera,
}

impl Renderer {
    pub fn new() -> Result<Self> {
        let mut tera = Tera::default();
        tera.add_raw_templates(vec![
            ("AGENTS.md", T_AGENTS),
            ("CLAUDE.md", T_CLAUDE),
            ("rules/frontend.md", T_FRONTEND),
            ("rules/backend.md", T_BACKEND),
            ("rules/ci.md", T_CI),
            ("rules/security.md", T_SECURITY),
            ("rules/monorepo.md", T_MONOREPO),
        ])
        .context("failed to register templates")?;
        Ok(Self { tera })
    }

    pub fn render(&self, kind: DocKind, profile: &Profile, scan: &ScanResult) -> Result<String> {
        let context = build_context(profile, scan)?;
        let rendered = self
            .tera
            .render(kind.template_name(), &context)
            .with_context(|| format!("failed to render {}", kind.output_path()))?;
        Ok(normalize(&rendered))
    }
}

fn build_context(profile: &Profile, scan: &ScanResult) -> Result<tera::Context> {
    let database: Vec<String> = split_list(&profile.backend.database);

    let value = json!({
        "project": {
            "name": profile.project.name,
            "repository_type": profile.project.repository_type,
            "package_manager": profile.project.package_manager,
        },
        "monorepo": {
            "is_monorepo": scan.monorepo.is_monorepo,
            "confidence": scan.monorepo.confidence,
            "reasons": scan.monorepo.reasons,
        },
        "areas": scan.areas,
        "frontend": {
            "enabled": profile.frontend.enabled,
            "framework": profile.frontend.framework,
            "language": profile.frontend.language,
            "bundler": profile.frontend.bundler,
            "router": profile.frontend.router,
            "server_state": profile.frontend.server_state,
            "client_state": profile.frontend.client_state,
            "styling": profile.frontend.styling,
            "test_runner": profile.frontend.test_runner,
            "lint": profile.frontend.lint,
            "api_policy": profile.frontend.api_policy,
            "state_policy": profile.frontend.state_policy,
            "test_policy": profile.frontend.test_policy,
            "detected": scan.frontend.detected,
        },
        "backend": {
            "enabled": profile.backend.enabled,
            "framework": profile.backend.framework,
            "language": profile.backend.language,
            "build_tool": profile.backend.build_tool,
            "test_runner": profile.backend.test_runner,
            "layering": profile.backend.layering,
            "transaction_policy": profile.backend.transaction_policy,
            "test_policy": profile.backend.test_policy,
            "database": database,
            "detected": scan.backend.detected,
        },
        "ci": {
            "provider": profile.ci.provider,
            "prefer_remote_full_suite": profile.ci.prefer_remote_full_suite,
            "require_feature_branch": profile.ci.require_feature_branch,
            "require_pr_for_remote_ci": profile.ci.require_pr_for_remote_ci,
            "has_workflow": profile.ci.has_workflow,
            "has_github_remote": profile.ci.has_github_remote,
        },
        "security": {
            "prevent_secret_commit": profile.security.prevent_secret_commit,
            "forbid_default_jwt_secret_in_deployed_profiles": profile.security.forbid_default_jwt_secret_in_deployed_profiles,
            "forbid_env_commit": profile.security.forbid_env_commit,
            "forbid_secret_logging": profile.security.forbid_secret_logging,
            "require_test_on_auth_change": profile.security.require_test_on_auth_change,
        },
    });

    tera::Context::from_value(value).context("failed to build template context")
}

fn split_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// Collapse runs of blank lines and ensure a single trailing newline so the
/// output is stable regardless of template whitespace.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank_run = 0usize;
    for line in text.lines() {
        let trimmed_end = line.trim_end();
        if trimmed_end.is_empty() {
            blank_run += 1;
            if blank_run > 1 {
                continue;
            }
            out.push('\n');
        } else {
            blank_run = 0;
            out.push_str(trimmed_end);
            out.push('\n');
        }
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}
