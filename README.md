# AgentDoc

`agentdoc` is a deterministic, offline CLI that generates tool-agnostic AI agent
instruction documents (`AGENTS.md`, `CLAUDE.md`, and `.claude/rules/*.md`) by
scanning a project, auto-detecting its stack, and asking only the questions it
cannot answer on its own.

It uses **no LLM API**. Given the same project tree and the same answers, it
always produces the same output.

## Install / Build

Requires a Rust toolchain (stable).

```bash
cargo build --release
# binary at target/release/agentdoc
```

## Usage

Run with no arguments for the interactive wizard:

```bash
agentdoc
```

```text
AgentDoc

? 무엇을 생성할까요?
> 전체 지침서
  프론트엔드 지침서
  백엔드 지침서
  CI/검증 지침서
  보안 지침서
  기존 프로젝트 지침 가져오기
  현재 프로젝트 스캔
  설정 보기
  종료
```

Subcommands are available for automation:

```bash
agentdoc scan                 # detect stack, print summary, save scan-result.json
agentdoc scan --no-save       # detect only, write nothing
agentdoc generate             # render docs (skips existing files)
agentdoc generate --force     # render docs (overwrite existing files)
agentdoc validate             # check generated docs against the scan + profile
agentdoc import               # inspect existing instruction assets
agentdoc doctor               # report toolchain / git / CI / permissions

agentdoc --path <dir> <cmd>   # operate on another directory
```

## What it detects

- **Repository type**: monorepo vs single package, with a confidence level and
  the signals behind the decision (`pnpm-workspace.yaml`, `turbo.json`,
  `nx.json`, `lerna.json`, `apps/`, `packages/`, `frontend/` + `backend/`,
  multiple `package.json`, multiple Gradle includes).
- **Package manager**: pnpm, yarn, bun, npm.
- **Frontend**: framework (Next.js/React/Vue/Svelte/Angular), language, bundler,
  router, server/client state, styling, test runner, lint — from
  `package.json` and config files.
- **Backend**: JVM (Spring Boot, Gradle/Maven), Node (Express/NestJS/Fastify),
  Rust (Axum/Actix), Go (Gin/Echo), Python (FastAPI/Django), plus data stores
  (PostgreSQL/MySQL/Oracle/Redis/...) and migration/ORM tooling.
- **CI**: GitHub Actions / GitLab CI workflow files.
- **Git**: repository, current branch, and whether a GitHub remote exists
  (read directly from `.git`, no `git` binary required).

## Generated files

| File | Purpose |
| --- | --- |
| `AGENTS.md` | Canonical, tool-agnostic instructions |
| `CLAUDE.md` | Claude Code entrypoint that imports `AGENTS.md` |
| `.claude/rules/frontend.md` | Frontend rules (when a frontend is present) |
| `.claude/rules/backend.md` | Backend rules (when a backend is present) |
| `.claude/rules/ci.md` | CI / verification delegation rules |
| `.claude/rules/security.md` | Secret-handling and auth rules |
| `.claude/rules/monorepo.md` | Subsystem boundary rules (monorepos only) |
| `.agentdoc/profile.toml` | Saved selections |
| `.agentdoc/scan-result.json` | Saved scan output |

## Design principles

- Deterministic, no network, no LLM.
- Detect what can be detected; ask only what cannot.
- Persist choices to `.agentdoc/profile.toml`.
- Never overwrite existing files without confirmation (wizard) or `--force`.
- Cross-platform paths; works on Windows.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Test fixtures live under `tests/fixtures/`.
