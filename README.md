# REW.ai

**Review · Exploit-Verify · Worktree-Patch**

Open-source, local-first autonomous AI security reviewer and auto-fixer (8th-semester capstone).

Point REW.ai at a local or cloned GitHub repo via its local interactive dashboard. Fast deterministic checks scan and enforce supply-chain safety before any code runs, scoped agents discover and independently reproduce real exploits inside a zero-internet sandbox, isolated Fixers patch them under a sandboxed 3-way verification gate, and a deterministic 1-by-1 Merge Queue delivers verified local branches or GitHub Pull Requests.

> **Status:** Specification & documentation phase only. See [PRODUCT.md](PRODUCT.md) for the canonical product and architecture spec. Implementation language, frameworks, LLM provider/API, orchestration SDK, container runtime, database, UI framework, and packaging are **TBD**.

---

## Problem
AI-assisted ("vibe-coded") apps ship fast with hidden flaws:
- Leaked secrets in source or Git history
- Broken authorization / IDOR
- Hallucinated ("slopsquatted") or vulnerable packages
- Exposed admin/API/DB routes and injection flaws (SQLi, XSS, traversal, SSRF)

Existing static scanners drown users in false positives; naive single-prompt AI reviewers suffer context rot, hallucinate flaws, and create conflicting or breaking patches.

## Pipeline (Default Hardened Flow: Mode A + Tier 1)
1. **Pin & Strip Repo** — Pin immutable commit SHA (never mutating active working tree); strip `.git` and repo-planted agent config files from agent workspaces.
2. **Deterministic Pre-Checks & Offline Mirror (0 AI tokens)** — `Gitleaks` (secrets excluded from LLM context), `Semgrep` (patterns), 2-tier `OSV` + npm/PyPI gate (**Tier 1 hard stop** on missing/malware/disallowed specifiers; **Tier 2 flag** on known CVEs), host network-only offline mirror fetch.
3. **Zero-Internet Sandbox & Onboarding** — Offline build into an immutable snapshot (`max_sandboxes = 1–2` locally) with 3-tier onboarding (Tier 1 built-in templates, Tier 2 Escape Hatch post-MVP, Tier 3 honest **`Code-Only`** fallback with zero AI PRs) and synthetic-only HITL setup when needed.
4. **Hybrid Profiling & *N* Discovery Agents** — File tree + `Semgrep` + best-effort OpenAPI introspection + global auth-middleware summary; Orchestrator dispatches scoped read-only Discovery agents; host deduplicates and severity-orders the Suspect Sheet.
5. **Fresh-Eyes Verifier Wave** — Independent agents reproduce exploits against freshly reset DB state and freeze typed **Verification Oracles** across 4 classes (AuthZ/IDOR, AuthN/Admin, Injection, Static).
6. **Dual-Track Remediation** — **6A Code Fixers** (file-clustered sequential for shared files, parallel for disjoint handlers; diff-only; Host Diff Guard + sandboxed 3-way gate: **builds**, **exploit blocked**, **normal UX intact**, max 3 retries) and **6B Deterministic Dependency Upgrades** (Tier 2 `OSV` CVEs). Failures/manual items go to `SECURITY_ACTION_REQUIRED.md`.
7. **Deterministic 1-by-1 Merge Queue & Delivery** — Applies passing patches sequentially with cumulative verification; user approves delivery to a new local branch (`rew/fixes-<run-id>`) or verified GitHub PRs with permanent symbolic regression oracles (`.rew/oracles/`).

## Evaluation Plan (Mode A Benchmarks)
- **Targets (2):** Uncontaminated freshly built seeded multi-file app (~10 flaws across all 4 oracle classes + overlapping-file fix pair + leaked secret + Tier 2 CVE), scoped OWASP Juice Shop subset.
- **Baselines (2):** Deterministic tools only (`Gitleaks + Semgrep + OSV`), single-agent LLM reviewer without Verifier/3-Way Gate.
- **Metrics:** Precision & Recall, Clean Patch & Merge Queue Rate, Functional Regression Rate, Wall-Clock Time & Token Cost per Verified Fix.

## Repository Contents
| File | Purpose |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Canonical product & hardened v2 architecture specification |
| [AGENTS.md](AGENTS.md) | Rules and context for AI coding agents |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute |
| [SECURITY.md](SECURITY.md) | Security policy, trust invariants, and vulnerability disclosure |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Community standards |
| [LICENSE](LICENSE) | MIT License |
| [misc-docs/project_idea_overview.md](misc-docs/project_idea_overview.md) | Archived v1 concept overview (superseded by `PRODUCT.md`) |
| [misc-docs/rew_presentation_001.html](misc-docs/rew_presentation_001.html) | Interactive 11-slide capstone deck (reflects v1 overview) |
| [misc-docs/rew_architecture_v2.md](misc-docs/rew_architecture_v2.md) | Intermediate v2 architecture & sequence diagrams |

## Tech Stack
- **Planned external tools/targets:** Gitleaks, Semgrep, OSV, npm/PyPI registries, Git worktrees, GitHub, MCP connectors, OWASP Juice Shop.
- **TBD:** Implementation language, frameworks, LLM provider/API, orchestration SDK, container runtime, database, UI framework, packaging.

## License
[MIT](LICENSE)
