pub mod main_menu;

use crate::models::Profile;
use anyhow::Result;
use inquire::{Confirm, Select};

/// How the user wants to use the detected scan result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectionChoice {
    UseAsIs,
    Modify,
    FromScratch,
}

/// Ask whether to accept the detection result.
pub fn confirm_detection() -> Result<DetectionChoice> {
    let options = vec!["그대로 사용", "일부 수정", "처음부터 직접 선택"];
    let answer = Select::new("이 감지 결과를 사용할까요?", options).prompt()?;
    Ok(match answer {
        "일부 수정" => DetectionChoice::Modify,
        "처음부터 직접 선택" => DetectionChoice::FromScratch,
        _ => DetectionChoice::UseAsIs,
    })
}

/// Ask the frontend policy questions that cannot be auto-detected.
pub fn fill_frontend(profile: &mut Profile) -> Result<()> {
    profile.frontend.enabled = true;

    if profile.frontend.api_policy.is_empty() {
        let answer = Select::new(
            "API 호출 정책은?",
            vec![
                "컴포넌트에서 직접 API 호출 금지",
                "page/container까지 허용",
                "제한 없음",
            ],
        )
        .prompt()?;
        profile.frontend.api_policy = answer.to_string();
    }

    if profile.frontend.state_policy.is_empty() {
        let answer = Select::new(
            "상태관리 정책은?",
            vec![
                "서버 상태는 TanStack Query, 클라이언트 상태는 Zustand",
                "Redux Toolkit 중심",
                "Context API 최소 사용",
            ],
        )
        .prompt()?;
        profile.frontend.state_policy = answer.to_string();
    }

    if profile.frontend.test_policy.is_empty() {
        profile.frontend.test_policy = ask_test_policy()?;
    }

    Ok(())
}

/// Ask the backend policy questions that cannot be auto-detected.
pub fn fill_backend(profile: &mut Profile) -> Result<()> {
    profile.backend.enabled = true;

    if profile.backend.layering.is_empty() {
        let answer = Select::new(
            "API 계층 규칙은?",
            vec![
                "Controller-Service-Repository 분리",
                "Feature package 기준",
                "Clean Architecture 기준",
            ],
        )
        .prompt()?;
        profile.backend.layering = answer.to_string();
    }

    if profile.backend.transaction_policy.is_empty() {
        let answer = Select::new(
            "트랜잭션 정책은?",
            vec!["Service 계층에서만 transaction 처리", "Repository까지 허용"],
        )
        .prompt()?;
        profile.backend.transaction_policy = answer.to_string();
    }

    if profile.backend.test_policy.is_empty() {
        profile.backend.test_policy = ask_test_policy()?;
    }

    Ok(())
}

/// Confirm CI/verification policy switches.
pub fn fill_ci(profile: &mut Profile) -> Result<()> {
    profile.ci.prefer_remote_full_suite =
        Confirm::new("GitHub Actions CI에 full-suite 검증을 위임할까요?")
            .with_default(profile.ci.prefer_remote_full_suite)
            .prompt()?;
    profile.ci.require_feature_branch =
        Confirm::new("feature branch 작업을 강제할까요? (main 직접 push 금지)")
            .with_default(profile.ci.require_feature_branch)
            .prompt()?;
    profile.ci.require_pr_for_remote_ci =
        Confirm::new("remote CI 신뢰를 위해 open PR을 요구할까요?")
            .with_default(profile.ci.require_pr_for_remote_ci)
            .prompt()?;
    Ok(())
}

/// Confirm security policy switches.
pub fn fill_security(profile: &mut Profile) -> Result<()> {
    profile.security.prevent_secret_commit = Confirm::new("secrets/.env 커밋을 금지할까요?")
        .with_default(profile.security.prevent_secret_commit)
        .prompt()?;
    profile
        .security
        .forbid_default_jwt_secret_in_deployed_profiles =
        Confirm::new("운영 프로파일에서 기본 JWT secret 사용을 금지할까요?")
            .with_default(
                profile
                    .security
                    .forbid_default_jwt_secret_in_deployed_profiles,
            )
            .prompt()?;
    Ok(())
}

fn ask_test_policy() -> Result<String> {
    let answer = Select::new(
        "테스트 정책은?",
        vec![
            "변경 파일 중심 focused test",
            "전체 테스트 필수",
            "CI에 전체 검증 위임",
        ],
    )
    .prompt()?;
    Ok(answer.to_string())
}

/// Interactive overwrite confirmation, usable as a write callback.
pub fn confirm_overwrite(path: &str) -> bool {
    Confirm::new(&format!("{path} already exists. overwrite?"))
        .with_default(false)
        .prompt()
        .unwrap_or(false)
}
