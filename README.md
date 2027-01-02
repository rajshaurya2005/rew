# REW.ai

**Review · Exploit-Verify · Worktree-Patch** — open-source, local-first autonomous security auditor and patcher (8th-semester capstone).

> **Status:** Spec, roadmap, and CI rules only (code scaffolding pending).

## How It Works
1. Pin an immutable commit SHA and strip `.git`/agent configs.
2. Run free deterministic checks (`Gitleaks`, `Semgrep`, `OSV`/registry) and fetch an offline mirror (hard stop on Tier 1 supply-chain hazards).
3. Build/boot inside a zero-internet sandbox (or degrade honestly to `Code-Only` with zero AI PRs).
4. Scoped Discovery agents find suspects; fresh-context Verifiers reproduce exploits live and freeze symbolic `.rew/oracles/`.
5. Diff-only Fixers + Host Diff Guard + 3-way gate + deterministic 1-by-1 Merge Queue deliver a new local branch or GitHub PRs.

## Docs
- [PRODUCT.md](PRODUCT.md) — spec, trust zones, invariants, stack, evaluation.
- [PHASES.md](PHASES.md) — `v0.1`–`v1.0` delivery plan.
- [PHASE1_TICKETS.md](PHASE1_TICKETS.md) — Phase 1 wave plan & GitHub issues.
- [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [AGENTS.md](AGENTS.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

## Checks
```sh
python3 scripts/check_code.py
```

## License
[MIT](LICENSE)
