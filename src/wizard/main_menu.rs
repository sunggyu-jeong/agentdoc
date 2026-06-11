use anyhow::Result;
use inquire::Select;

/// Top-level menu choices shown when `agentdoc` runs with no subcommand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuChoice {
    GenerateAll,
    GenerateFrontend,
    GenerateBackend,
    GenerateCi,
    GenerateSecurity,
    Import,
    Scan,
    ShowConfig,
    Quit,
}

impl MenuChoice {
    const LABELS: &'static [(MenuChoice, &'static str)] = &[
        (MenuChoice::GenerateAll, "전체 지침서"),
        (MenuChoice::GenerateFrontend, "프론트엔드 지침서"),
        (MenuChoice::GenerateBackend, "백엔드 지침서"),
        (MenuChoice::GenerateCi, "CI/검증 지침서"),
        (MenuChoice::GenerateSecurity, "보안 지침서"),
        (MenuChoice::Import, "기존 프로젝트 지침 가져오기"),
        (MenuChoice::Scan, "현재 프로젝트 스캔"),
        (MenuChoice::ShowConfig, "설정 보기"),
        (MenuChoice::Quit, "종료"),
    ];

    fn from_label(label: &str) -> Option<MenuChoice> {
        Self::LABELS
            .iter()
            .find(|(_, l)| *l == label)
            .map(|(c, _)| *c)
    }
}

/// Show the interactive main menu and return the user's choice.
pub fn main_menu() -> Result<MenuChoice> {
    let options: Vec<&str> = MenuChoice::LABELS.iter().map(|(_, l)| *l).collect();
    let answer = Select::new("무엇을 생성할까요?", options).prompt()?;
    Ok(MenuChoice::from_label(answer).unwrap_or(MenuChoice::Quit))
}

/// The labels in menu order; used for the non-interactive menu preview.
pub fn menu_labels() -> Vec<&'static str> {
    MenuChoice::LABELS.iter().map(|(_, l)| *l).collect()
}
