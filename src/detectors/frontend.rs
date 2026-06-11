use crate::detectors::{collect_npm_dependencies, find_files};
use crate::fsutil::dir_exists;
use crate::models::scan::FrontendDetection;
use std::collections::BTreeSet;
use std::path::Path;

/// Detect the frontend stack from `package.json` dependencies and config files.
pub fn detect(root: &Path) -> FrontendDetection {
    let deps = collect_npm_dependencies(root);
    let mut result = FrontendDetection::default();
    let has = |name: &str| deps.contains(name);

    // Framework.
    if has("next") {
        result.framework = Some("Next.js".to_string());
    } else if has("react") || has("react-dom") {
        result.framework = Some("React".to_string());
    } else if has("vue") {
        result.framework = Some("Vue".to_string());
    } else if has("svelte") {
        result.framework = Some("Svelte".to_string());
    } else if has("@angular/core") {
        result.framework = Some("Angular".to_string());
    }

    result.enabled = result.framework.is_some();
    if !result.enabled {
        return result;
    }

    // Language.
    let has_ts = has("typescript") || !find_files(root, "tsconfig.json", 4).is_empty();
    result.language = Some(if has_ts { "TypeScript" } else { "JavaScript" }.to_string());

    // Bundler.
    result.bundler = if result.framework.as_deref() == Some("Next.js") {
        Some("Next.js (Turbopack/Webpack)".to_string())
    } else if has("vite") {
        Some("Vite".to_string())
    } else if has("webpack") {
        Some("Webpack".to_string())
    } else {
        None
    };

    // Router.
    result.router = if result.framework.as_deref() == Some("Next.js") {
        let app_router = dir_exists(root, "frontend/src/app")
            || dir_exists(root, "src/app")
            || dir_exists(root, "app");
        Some(
            if app_router {
                "next-app-router"
            } else {
                "next-pages-router"
            }
            .to_string(),
        )
    } else if has("react-router-dom") || has("react-router") {
        Some("react-router".to_string())
    } else {
        None
    };

    // Server state.
    result.server_state = if has("@tanstack/react-query") {
        Some("tanstack-query".to_string())
    } else if has("swr") {
        Some("swr".to_string())
    } else {
        None
    };

    // Client state.
    result.client_state = if has("zustand") {
        Some("zustand".to_string())
    } else if has("@reduxjs/toolkit") || has("redux") {
        Some("redux-toolkit".to_string())
    } else if has("recoil") {
        Some("recoil".to_string())
    } else if has("jotai") {
        Some("jotai".to_string())
    } else {
        None
    };

    // Styling.
    result.styling = if has("tailwindcss") {
        Some("tailwind".to_string())
    } else if has("styled-components") {
        Some("styled-components".to_string())
    } else if has("@emotion/react") || has("@emotion/styled") {
        Some("emotion".to_string())
    } else {
        None
    };

    // Test runner.
    result.test_runner = if has("vitest") {
        Some("vitest".to_string())
    } else if has("jest") {
        Some("jest".to_string())
    } else {
        None
    };

    // Lint.
    result.lint = if has("eslint") {
        Some("eslint".to_string())
    } else {
        None
    };

    result.detected = build_detected(&deps);
    result
}

fn build_detected(deps: &BTreeSet<String>) -> Vec<String> {
    const KNOWN: &[(&str, &str)] = &[
        ("next", "Next.js"),
        ("react", "React"),
        ("vue", "Vue"),
        ("svelte", "Svelte"),
        ("@angular/core", "Angular"),
        ("typescript", "TypeScript"),
        ("vite", "Vite"),
        ("webpack", "Webpack"),
        ("react-router-dom", "React Router"),
        ("@tanstack/react-query", "TanStack Query"),
        ("swr", "SWR"),
        ("zustand", "Zustand"),
        ("@reduxjs/toolkit", "Redux Toolkit"),
        ("recoil", "Recoil"),
        ("jotai", "Jotai"),
        ("react-hook-form", "React Hook Form"),
        ("zod", "Zod"),
        ("yup", "Yup"),
        ("vitest", "Vitest"),
        ("jest", "Jest"),
        ("@playwright/test", "Playwright"),
        ("cypress", "Cypress"),
        ("eslint", "ESLint"),
        ("prettier", "Prettier"),
        ("tailwindcss", "Tailwind CSS"),
        ("styled-components", "styled-components"),
        ("@emotion/react", "Emotion"),
        ("axios", "Axios"),
    ];
    KNOWN
        .iter()
        .filter(|(dep, _)| deps.contains(*dep))
        .map(|(_, label)| label.to_string())
        .collect()
}
