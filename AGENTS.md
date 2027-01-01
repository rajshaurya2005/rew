# AGENTS.md

Instructions for AI coding agents working in this repository.

## Communication Style (Mandatory)
- Use the lowest possible verbosity.
- No filler words, pleasantries, apologies, or wasted language.
- Minimum words required for precision.
- Do not read unnecessary files or dump large outputs.
- Return concise bullets, tables, or direct diffs.

## Project Snapshot
- **Name:** REW.ai (Review · Exploit-Verify · Worktree-Patch)
- **Type:** Open-source 8th-semester capstone.
- **Current state:** Documentation and pitch deck only. No source code yet.
- **Key files:**
  - [README.md](README.md) — Project entry point.
  - [project_idea_overview.md](project_idea_overview.md) — Full engine architecture and methodology.
  - [rew_presentation.html](rew_presentation.html) — Slide deck (11 slides).
  - [CONTRIBUTING.md](CONTRIBUTING.md) — Contribution workflow.
  - [SECURITY.md](SECURITY.md) — Vulnerability reporting and execution safety rules.
  - [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — Community standards.
  - [LICENSE](LICENSE) — MIT License.

## Scope & Decisions
- **Named external tools/targets only:** Gitleaks, Semgrep, OSV, npm/PyPI registries, Git (worktrees), GitHub (repos/PRs), MCP connectors (unspecified), OWASP Juice Shop.
- **Undecided (do not assume or hardcode):** Language, framework, LLM provider/model/API, orchestration SDK, container runtime, database, UI, deployment target. Mark unchosen details as `TBD`.
- **No unrequested scaffolding:** Do not create backend, agent, frontend, or package manifests unless explicitly instructed.

## Engine Invariants (When Code Is Added)
1. **Free checks first:** Run deterministic scans (Gitleaks, Semgrep, OSV/registry) and repo profiling before LLM calls.
2. **Supply-chain hard stop:** Never execute/install repos with fake or unsafe packages.
3. **Zero-internet sandbox:** Live exploit checks run isolated with no internet or host access; fall back honestly to `Code-Only (Not Live-Verified)` if boot fails.
4. **No self-grading:** Separate fresh-context Verifier agents must reproduce Discovery findings and record paired normal-user checks.
5. **Isolated patching:** Fixers run in separate Git worktrees and pass the 3-way check (builds, exploit blocked, normal UX works; max 3 retries). Unresolved/manual items go to `SECURITY_ACTION_REQUIRED.md`.
6. **Clean merges:** Merger Agent resolves conflicts and re-verifies before opening PRs with regression tests.

## Repo Hygiene
- Keep docs concise and consistent across files.
- Never commit secrets, tokens, or real exploit payloads targeting external systems.
- Test/benchmark exploits only against authorized local targets (e.g., OWASP Juice Shop, seeded capstone app).
- Match existing markdown style and use relative links for internal repo files.
