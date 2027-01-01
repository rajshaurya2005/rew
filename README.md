# REW.ai

**Review · Exploit-Verify · Worktree-Patch**

Open-source autonomous AI security reviewer and auto-fixer (8th-semester capstone).

Connect a GitHub repo. Fast deterministic checks scan and map the codebase, an AI Orchestrator dispatches scoped agents to discover and independently prove real exploits inside an isolated sandbox, parallel Git-worktree fixers patch them under a 3-way verification gate, and a Merger Agent opens clean, verified Pull Requests.

> **Status:** Design & documentation phase only. Implementation, tech stack, UI, and deployment target are **TBD**.

---

## Problem
AI-assisted ("vibe-coded") apps ship fast with hidden flaws:
- Leaked secrets in source or Git history
- Broken authorization / IDOR
- Hallucinated ("slopsquatted") or vulnerable packages
- Exposed admin/API/DB routes

Existing static scanners drown users in false positives; naive single-prompt AI reviewers suffer context rot, hallucinate flaws, and create conflicting or breaking patches.

## Pipeline
1. **Connect GitHub Repo** — Read code, open PRs for verified fixes.
2. **Deterministic Pre-Checks & Profiler (0 AI tokens)** — `Gitleaks` (secrets), `Semgrep` (patterns), `OSV` + npm/PyPI registry checks (**hard stop** on fake/unsafe packages), codebase map.
3. **Isolated Sandbox (zero internet)** — Boot app with test accounts, or fall back honestly to **Code-Only (Not Live-Verified)** mode.
4. **Lead Orchestrator + *N* Discovery Agents** — Profile-guided slicing prevents context rot; code + live UI/API testing outputs a structured suspect sheet.
5. **Fresh-Eyes Verifier Wave** — Independent agents reproduce exploits, drop hallucinations/noise, and record paired normal-user checks.
6. **Parallel Git-Worktree Fixers** — Isolated branches must pass the 3-way check: **builds**, **exploit blocked**, **normal UX intact** (max 3 retries). Failures/manual items go to `SECURITY_ACTION_REQUIRED.md`.
7. **Merger Agent & PRs** — Resolves conflicts, re-verifies combined code, opens PRs with permanent regression tests.

## Evaluation Plan
- **Targets:** OWASP Juice Shop, custom seeded "vibe-coded" test app (leaked secret, IDOR, SQLi, XSS, exposed admin).
- **Metrics:** False alarm filtering, verification rate, clean patch rate, token/time efficiency.

## Repository Contents
| File | Purpose |
| --- | --- |
| [project_idea_overview.md](project_idea_overview.md) | Detailed architecture, Mermaid flow, and evaluation plan |
| [rew_presentation.html](rew_presentation.html) | Interactive 11-slide capstone presentation deck |
| [AGENTS.md](AGENTS.md) | Rules and context for AI coding agents |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute |
| [SECURITY.md](SECURITY.md) | Security policy and vulnerability disclosure |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Community standards |
| [LICENSE](LICENSE) | MIT License |

## Tech Stack
- **Planned external tools/targets:** Gitleaks, Semgrep, OSV, npm/PyPI registries, Git worktrees, GitHub, MCP connectors, OWASP Juice Shop.
- **TBD:** Implementation language, frameworks, LLM provider/API, orchestration SDK, container runtime, database, UI, deployment target.

## License
[MIT](LICENSE)
