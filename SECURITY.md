# Security Policy

## Scope
REW.ai is currently spec, docs, and CI only. Reports cover unsafe design in [PRODUCT.md](PRODUCT.md), leaked secrets, or issues in `misc-docs/rew_presentation_001.html`.

## Reporting
- Do **not** open public Issues for vulnerabilities or leaked secrets.
- Report privately via **GitHub Security Advisories** (`Security` → `Report a vulnerability`) or directly to maintainers.
- Best-effort response: 72h ack, 7d assessment.

## Safe Execution Rules
- Test/benchmark only against authorized local or synthetic targets.
- Enforce Tier 1 supply-chain hard stops before fetching or building; never execute repo code on the host.
- Run install/build/test/exploit checks inside zero-internet, `.git`/agent-config-stripped sandboxes with zero host mounts.
- Never execute LLM-authored scripts on the host, mount `.env*`, send `Gitleaks`-flagged secrets to LLMs, or commit literal secrets in `.rew/oracles/`.
- Rotate any secret found in Git history immediately.
