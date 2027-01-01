# Contributing to REW.ai

Contributions are welcome during both the design phase and future implementation.

## Current Phase
Specification, architecture docs, finalized Rust tech stack ([PRODUCT.md](PRODUCT.md)), and phased delivery roadmap ([PHASES.md](PHASES.md)). **Do not open PRs adding backend/agent/UI code** until the initial Phase 1 (`v0.1`) workspace scaffolding Issue/milestone is opened.

## Ways to Contribute
- Architecture feedback and edge cases
- Threat modeling and sandbox safety improvements
- Benchmark scenarios and evaluation metrics
- Documentation clarity and typo fixes
- Presentation improvements

## Workflow
1. Fork the repository and create a branch (`docs/<topic>`, `fix/<topic>`, or `feat/<topic>`).
2. Keep changes focused and minimal.
3. Update [PRODUCT.md](PRODUCT.md), [PHASES.md](PHASES.md), and related docs if you change architecture, invariants, or phase scope.
4. Open a Pull Request using [PULL_REQUEST_TEMPLATE.md](.github/PULL_REQUEST_TEMPLATE.md).

## Guidelines
- **Concise prose:** Avoid filler; prefer bullets and tables.
- **Follow finalized stack:** Keep docs and proposals aligned with the Rust + embedded React + Docker + ACP/Direct-API stack in [PRODUCT.md](PRODUCT.md).
- **No secrets:** Never commit API keys, tokens, credentials, or `.env` files.
- **Authorized targets only:** Any PoC or exploit example must target local/benchmark apps (e.g., OWASP Juice Shop) or synthetic code.
- **AI agents:** If using an AI assistant, follow [AGENTS.md](AGENTS.md).

## Code of Conduct
By participating, you agree to follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License
By contributing, you agree your contributions are licensed under the [MIT License](LICENSE).
