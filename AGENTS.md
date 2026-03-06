# Repository Guidelines

## Project Structure & Module Organization
This repository is a Rust workspace. Core code is under `crates/`, with `uaip-hub` as the main API/WebSocket service and domain crates (`uaip-core`, `uaip-auth`, `uaip-registry`, `uaip-router`, `uaip-security`, `uaip-orchestrator`, `uaip-adapters`) providing shared logic.

Other key paths:
- `migrations/`: SQL schema evolution
- `tests/integration/`: integration test harness
- `config/`, `docker-compose*.yml`, `k8s/`, `grafana/`: runtime/deployment setup
- `docs/` and `docs/api/openapi.yaml`: project/API documentation

## Build, Test, and Development Commands
- `cargo check --workspace`: compile-check all crates quickly.
- `cargo build --workspace`: full workspace build.
- `cargo run --bin uaip-hub`: run the hub service locally.
- `cargo test -p uaip-hub --lib`: run main unit tests.
- `make up`: start local dependencies (Postgres, Redis, NATS, Prometheus, Grafana).
- `make quick-start`: start infra and run baseline migrations.
- `make check`: run formatting, linting, and tests together.

## Coding Style & Naming Conventions
- Use `cargo fmt --all` and keep `clippy` clean:
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- Naming conventions: `snake_case` (functions/modules), `PascalCase` (types/traits), `SCREAMING_SNAKE_CASE` (constants).
- Prefer explicit error handling with `Result<T, UaipError>`.
- Document public APIs with `///` comments.

## Testing Guidelines
- Keep unit tests close to implementation (`#[cfg(test)]` blocks).
- Run integration tests from the harness, for example:
  `cargo test --manifest-path tests/integration/Cargo.toml --test api_integration`.
- Some SQLx macro checks (notably in `uaip-auth`) require a reachable `DATABASE_URL` at compile/test time.

## Commit & Pull Request Guidelines
- Follow Conventional Commits (used in git history): `feat:`, `fix(scope):`, `docs:`, `test:`, `ci:`, `chore:`.
- Example: `fix(auth): validate refresh token audience`.
- PRs should include: clear summary, linked issue(s), test evidence, and migration/config impact when relevant.
- Before opening a PR, run formatting, clippy, and affected tests locally.

## Security & Configuration Tips
- Use `.env`/`.env.example` for local setup.
- Never commit real secrets (`JWT_SECRET`, DB/Redis credentials).
- Sanitize logs and config snippets before sharing publicly.
