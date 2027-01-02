# Contributing

## Status
Spec, docs, and CI only. Do not open PRs adding app/backend/UI code unless targeting a `status:ready` Issue.

## Workflow
1. Enable local checks once: `git config core.hooksPath .githooks`.
2. Claim a `status:ready` issue, branch off `main`, keep changes minimal.
3. Run `python3 scripts/check_code.py` (enforced by CI `lint` check).
4. Open a PR with [PULL_REQUEST_TEMPLATE.md](.github/PULL_REQUEST_TEMPLATE.md) and `Closes #<n>` (`wave-gate` blocks out-of-order/mixed waves).
5. Collaborators approve and merge (no auto-merge).

## Rules
- Zero code comments and zero lint suppressions (enforced by `scripts/check_code.py`).
- No deeply nested loops; keep code simple, flat, and optimal.
- Keep docs concise and aligned with [PRODUCT.md](PRODUCT.md) and [PHASES.md](PHASES.md).
- No secrets or unauthorized targets.
- AI assistants must follow [AGENTS.md](AGENTS.md).

## License
Contributions are licensed under [MIT](LICENSE) and bound by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
