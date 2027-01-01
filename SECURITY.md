# Security Policy

## Scope
REW.ai is currently **specification & documentation only** (no executable runtime yet). Security reports still apply to:
- Unsafe architecture, trust-boundary, or sandbox design flaws in [PRODUCT.md](PRODUCT.md) or [misc-docs/project_idea_overview.md](misc-docs/project_idea_overview.md)
- Accidentally committed secrets or sensitive data
- Malicious content or XSS issues in [misc-docs/rew_presentation_001.html](misc-docs/rew_presentation_001.html)

## Reporting a Vulnerability
- **Do not** open a public Issue for exploitable vulnerabilities or leaked secrets.
- Report privately via **GitHub Security Advisories** (`Security` tab → `Report a vulnerability`) or directly to the repository maintainers.
- Include: affected file/component, impact, reproduction steps, and suggested mitigation (if known).

## Response Targets
Best-effort (student capstone project):
- Acknowledgement: within 72 hours
- Assessment / status update: within 7 days

## Safe Testing & Execution Rules
When implementing or benchmarking REW.ai:
- Never scan or exploit repositories/services without explicit authorization.
- Never execute repo code during dependency fetching; enforce the Tier 1 supply-chain hard stop (`OSV MAL-*`, missing registry package, disallowed specifiers) before building an offline mirror.
- Run all install, build, test, and exploit checks strictly inside isolated, zero-internet, `.git`-stripped, agent-config-stripped sandboxes with zero host-filesystem mounts.
- Never execute LLM-authored PoC scripts or repo build/test commands on the host machine.
- Never mount `.env` files, paste real production credentials into Setup, send `Gitleaks`-flagged secrets to LLM APIs, or commit literal credentials into `.rew/oracles/` PR regression specs.
- Rotate any secret immediately if discovered in Git history.
