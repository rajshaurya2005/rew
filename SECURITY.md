# Security Policy

## Scope
REW.ai is currently **documentation only** (no executable runtime yet). Security reports still apply to:
- Unsafe architecture or sandbox design flaws in [project_idea_overview.md](project_idea_overview.md)
- Accidentally committed secrets or sensitive data
- Malicious content or XSS issues in [rew_presentation.html](rew_presentation.html)

## Reporting a Vulnerability
- **Do not** open a public Issue for exploitable vulnerabilities or leaked secrets.
- Report privately via **GitHub Security Advisories** (`Security` tab → `Report a vulnerability`) or directly to the repository maintainers.
- Include: affected file/component, impact, reproduction steps, and suggested mitigation (if known).

## Response Targets
Best-effort (student capstone project):
- Acknowledgement: within 72 hours
- Assessment / status update: within 7 days

## Safe Testing Rules
When implementing or benchmarking REW.ai:
- Never scan or exploit repositories/services without explicit authorization.
- Never install or execute target repo code before passing the supply-chain check (`OSV` + registry verification).
- Run dynamic testing strictly inside an isolated, zero-internet sandbox with zero host-filesystem mounts.
- Rotate any secret immediately if discovered in Git history.
