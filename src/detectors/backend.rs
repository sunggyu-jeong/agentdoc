use crate::detectors::{collect_npm_dependencies, find_files};
use crate::fsutil::read_to_string_opt;
use crate::models::scan::BackendDetection;
use std::path::Path;

/// Detect the backend stack across JVM, Node, Rust, Go, and Python projects.
pub fn detect(root: &Path) -> BackendDetection {
    let mut result = BackendDetection::default();

    if detect_jvm(root, &mut result) {
        return result;
    }
    if detect_node(root, &mut result) {
        return result;
    }
    if detect_rust(root, &mut result) {
        return result;
    }
    if detect_go(root, &mut result) {
        return result;
    }
    if detect_python(root, &mut result) {
        return result;
    }

    result
}

fn gather_text(root: &Path, names: &[&str]) -> String {
    let mut combined = String::new();
    for name in names {
        for path in find_files(root, name, 3) {
            if let Some(text) = read_to_string_opt(&path) {
                combined.push_str(&text.to_lowercase());
                combined.push('\n');
            }
        }
    }
    combined
}

fn detect_jvm(root: &Path, result: &mut BackendDetection) -> bool {
    let gradle = !find_files(root, "build.gradle", 3).is_empty()
        || !find_files(root, "build.gradle.kts", 3).is_empty();
    let maven = !find_files(root, "pom.xml", 3).is_empty();
    if !gradle && !maven {
        return false;
    }

    result.enabled = true;
    result.build_tool = Some(if gradle { "Gradle" } else { "Maven" }.to_string());

    let text = gather_text(
        root,
        &[
            "build.gradle",
            "build.gradle.kts",
            "pom.xml",
            "settings.gradle",
        ],
    );

    let kotlin = text.contains("org.jetbrains.kotlin")
        || !find_files(root, "build.gradle.kts", 3).is_empty();
    result.language = Some(if kotlin { "Kotlin" } else { "Java" }.to_string());

    if text.contains("org.springframework.boot") || text.contains("spring-boot") {
        result.framework = Some("Spring Boot".to_string());
    }

    let signals = [
        (text.contains("mybatis"), "MyBatis"),
        (text.contains("spring-boot-starter-data-jpa"), "JPA"),
        (text.contains("flyway"), "Flyway"),
        (text.contains("liquibase"), "Liquibase"),
        (text.contains("lombok"), "Lombok"),
        (
            text.contains("spring-boot-starter-security"),
            "Spring Security",
        ),
        (text.contains("junit"), "JUnit"),
        (text.contains("mockito"), "Mockito"),
        (text.contains("testcontainers"), "Testcontainers"),
    ];
    result.detected = signals
        .iter()
        .filter(|(present, _)| *present)
        .map(|(_, label)| label.to_string())
        .collect();

    if text.contains("junit") || result.framework.is_some() {
        result.test_runner = Some("junit".to_string());
    }

    detect_databases_from_text(&text, result);
    true
}

fn detect_node(root: &Path, result: &mut BackendDetection) -> bool {
    let deps = collect_npm_dependencies(root);
    let has = |n: &str| deps.contains(n);
    let framework = if has("@nestjs/core") {
        Some("NestJS")
    } else if has("express") {
        Some("Express")
    } else if has("fastify") {
        Some("Fastify")
    } else {
        None
    };
    let Some(framework) = framework else {
        return false;
    };

    result.enabled = true;
    result.framework = Some(framework.to_string());
    result.language = Some(
        if has("typescript") {
            "TypeScript"
        } else {
            "JavaScript"
        }
        .to_string(),
    );
    result.build_tool = Some("npm".to_string());
    if has("vitest") {
        result.test_runner = Some("vitest".to_string());
    } else if has("jest") {
        result.test_runner = Some("jest".to_string());
    }

    let mut detected = Vec::new();
    for (dep, label) in [
        ("prisma", "Prisma"),
        ("typeorm", "TypeORM"),
        ("@prisma/client", "Prisma"),
        ("pg", "PostgreSQL"),
        ("mysql2", "MySQL"),
        ("ioredis", "Redis"),
    ] {
        if has(dep) {
            detected.push(label.to_string());
        }
    }
    if has("pg") {
        result.database.push("PostgreSQL".to_string());
    }
    if has("mysql2") || has("mysql") {
        result.database.push("MySQL".to_string());
    }
    if has("ioredis") || has("redis") {
        result.database.push("Redis".to_string());
    }
    result.detected = detected;
    true
}

fn detect_rust(root: &Path, result: &mut BackendDetection) -> bool {
    let files = find_files(root, "Cargo.toml", 3);
    if files.is_empty() {
        return false;
    }
    let text = gather_text(root, &["Cargo.toml"]);
    let framework = if text.contains("axum") {
        Some("Axum")
    } else if text.contains("actix-web") {
        Some("Actix")
    } else {
        None
    };
    let Some(framework) = framework else {
        return false;
    };
    result.enabled = true;
    result.framework = Some(framework.to_string());
    result.language = Some("Rust".to_string());
    result.build_tool = Some("Cargo".to_string());
    result.test_runner = Some("cargo test".to_string());
    detect_databases_from_text(&text, result);
    true
}

fn detect_go(root: &Path, result: &mut BackendDetection) -> bool {
    if find_files(root, "go.mod", 3).is_empty() {
        return false;
    }
    let text = gather_text(root, &["go.mod"]);
    result.enabled = true;
    result.language = Some("Go".to_string());
    result.build_tool = Some("go".to_string());
    result.framework = if text.contains("gin-gonic/gin") {
        Some("Gin".to_string())
    } else if text.contains("labstack/echo") {
        Some("Echo".to_string())
    } else {
        Some("Go".to_string())
    };
    result.test_runner = Some("go test".to_string());
    detect_databases_from_text(&text, result);
    true
}

fn detect_python(root: &Path, result: &mut BackendDetection) -> bool {
    let has_pyproject = !find_files(root, "pyproject.toml", 3).is_empty();
    let has_requirements = !find_files(root, "requirements.txt", 3).is_empty();
    if !has_pyproject && !has_requirements {
        return false;
    }
    let text = gather_text(root, &["pyproject.toml", "requirements.txt"]);
    let framework = if text.contains("fastapi") {
        Some("FastAPI")
    } else if text.contains("django") {
        Some("Django")
    } else {
        None
    };
    let Some(framework) = framework else {
        return false;
    };
    result.enabled = true;
    result.framework = Some(framework.to_string());
    result.language = Some("Python".to_string());
    result.build_tool = Some(if has_pyproject { "pyproject" } else { "pip" }.to_string());
    result.test_runner = Some("pytest".to_string());
    detect_databases_from_text(&text, result);
    true
}

fn detect_databases_from_text(text: &str, result: &mut BackendDetection) {
    let candidates = [
        ("postgres", "PostgreSQL"),
        ("oracle", "Oracle"),
        ("ojdbc", "Oracle"),
        ("mysql", "MySQL"),
        ("mariadb", "MariaDB"),
        ("redis", "Redis"),
        ("mongodb", "MongoDB"),
    ];
    for (needle, label) in candidates {
        if text.contains(needle) && !result.database.iter().any(|d| d == label) {
            result.database.push(label.to_string());
        }
    }
}
