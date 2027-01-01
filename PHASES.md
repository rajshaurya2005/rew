# REW.ai — Phased Delivery Specification

Incremental vertical-slice delivery plan for implementing [PRODUCT.md](PRODUCT.md) while enforcing all [7 non-negotiable security invariants](PRODUCT.md#42-non-negotiable-invariants) from `v0.1` onward.

---

## 1. Overview & Phasing Strategy

### Core Principles
- **Runnable vertical slices only:** Every phase ships a complete, verifiable version (`v0.1` → `v1.0`) — zero non-runnable stubs or horizontal-only milestones.
- **Hardest trust boundaries first:** Phase 1 locks in Trust Zones 1–3, zero-host execution, offline mirroring, zero-internet Docker sandboxing, and non-self-grading exploit verification before introducing code mutation (Phase 2) or external ACP CLIs (Phase 3).
- **Invariants never relaxed:** Deferred capabilities fail closed (e.g., no automated PRs in `v0.1`; Tier 3 `Code-Only` fallback whenever a stack/app cannot boot; Local ACP requires explicit trust consent until Containerized ACP lands in `v0.5`).
- **Two clear release gates:**
  - **Capstone MVP (`v0.4`):** Full 7-stage pipeline, Mode A + Local Mode B ACP, embedded React dashboard, Tier 1 JS/TS + Tier 3 `Code-Only`, and 2×2 empirical benchmark suite ([PRODUCT.md §7–8](PRODUCT.md#7-capstone-mvp-vs-post-mvp-roadmap)).
  - **Full Release (`v1.0`):** Multi-stack Tier 1 Python + Tier 2A/2B Escape Hatch, Level 2/3 DB resets, Containerized ACP, SPA DOM-XSS runner, crash resume, pluggable remote sandbox backend, and optional desktop shell.

### High-Level Phase Matrix

| Phase | Version | Theme | Key Capabilities | Crates / UI Touched | Milestone / Verification Target |
| :---: | :---: | --- | --- | --- | --- |
| **1** | `v0.1` | Zero-Trust Core & Live Exploit-Verified Auditor | Stages 1–5 CLI; commit pin & strip; `Gitleaks`/`Semgrep`/2-tier `OSV` + npm gate; offline mirror; zero-net Docker sandbox + Level 1 DB reset; `rew-oracle` (4 templates); Mode A Discovery + Fresh-Eyes Verifiers; Tier 3 `Code-Only`; SQLite | `rew-core`, `rew-sandbox`, `rew-oracle`, `rew-agents` (Mode A), `rew-cli` | Live-verified exploits + `.rew/oracles/` on JS/TS target; Tier 1 hard-stop & `Code-Only` fallback pass |
| **2** | `v0.2` | Autonomous Patching, 3-Way Gate & Merge Queue | Stages 6–7 CLI; Track 6A file-clustered Code Fixers; Host Static Diff Guard; sandboxed 3-Way Gate (≤3 retries); Track 6B deterministic CVE upgrades; 1-by-1 Merge Queue (cumulative verification + 1 rebase retry); local branch & GitHub PR delivery | `rew-core`, `rew-sandbox`, `rew-agents` (Mode A Fixers), `rew-cli` | Full 7-stage headless audit→patch→merge→branch/PR loop on multi-file JS/TS target with overlapping-file fix pair |
| **3** | `v0.3` | Local Embedded Dashboard & Mode B ACP Adapter | `axum` WS/SSE daemon (`127.0.0.1`) + `rust-embed` React 19 UI; HITL #1–#3 (synthetic Setup Wizard, diff/oracle review, 1-click delivery); Mode B ACP (`agy`, `claude`, `codex`) + host `rmcp` MCP tools + permission callbacks | `rew-server`, embedded React UI, `rew-agents` (Mode B ACP + `rmcp`), `rew-cli` | Interactive browser run across Mode A and Local Mode B (`agy`/`claude`/`codex`) enforcing Diff Guard + 3-Way Gate |
| **4** | `v0.4` | **Capstone MVP** & 2×2 Empirical Benchmark Suite | Uncontaminated seeded multi-file target (~10 flaws); scoped OWASP Juice Shop harness; Mode A ablation baselines (deterministic-only, single-agent LLM); `rew bench` metrics runner; security & 16 GB RAM hardening | `rew-core`, `rew-cli`, benchmark fixtures & harnesses | **Capstone MVP Milestone:** Complete 2×2 Mode A empirical report + adversarial prompt-injection & secret-scrubbing audit |
| **5** | `v0.5` | Multi-Stack & Untrusted-Safe ACP | Tier 1 Python (wheel-only mirror); Tier 2A/2B Escape Hatch (5-field Runner Contract + unsafe-spec rejection); Level 2 (service DB layer) & Level 3 (`reset_cmd`) resets; Containerized ACP (untrusted Mode B) | `rew-core`, `rew-sandbox`, `rew-agents`, `rew-server`, UI | Live audit+patch on Python app, Go/Java Tier 2A/2B app with Postgres (Level 2), and untrusted repo via Containerized ACP |
| **6** | `v1.0` | **Full Release** (DOM-XSS, Resilience & Extensibility) | Isolated zero-net Playwright DOM-XSS runner; SQLite cross-reboot crash resume; pluggable `SandboxBackend` (remote sandbox interface); optional pre-verification triage filter; community template SDK; optional Tauri v2 wrapper | `rew-core`, `rew-sandbox`, `rew-oracle`, `rew-server`, UI, optional desktop shell | **Full `PRODUCT.md` v1.0:** End-to-end SPA DOM-XSS verification, mid-run kill/resume parity, CI `rew-oracle` validation |

> **Explicitly Excluded (All Phases):** LLM Merger Agent, automated AI PRs in `Code-Only` mode, multi-tenant SaaS control plane, and mandatory dual-API dependencies ([PRODUCT.md §7](PRODUCT.md#7-capstone-mvp-vs-post-mvp-roadmap)).

---

## 2. Detailed Phase Specifications

### Phase 1 (`v0.1`) — Zero-Trust Core & Live Exploit-Verified Auditor

- **Version & Deliverable:** `v0.1` — Runnable CLI (`rew audit <repo-path-or-url>`) and standalone `rew-oracle` static binary. Executes Stages 1–5 in **Mode A (Direct-API)** against **Tier 1 JS/TS** web apps with automatic **Tier 3 `Code-Only`** fallback. Outputs verified symbolic oracles (`.rew/oracles/*.yaml`), `SECURITY_ACTION_REQUIRED.md`, and SQLite run logs.
- **Why This Slice:** Proves REW.ai's foundational differentiator (*free checks first → zero-internet sandbox → independent exploit verification*) and establishes Cargo crate boundaries (`rew-core`, `rew-sandbox`, `rew-oracle`, `rew-agents`, `rew-cli`) before adding any code-mutating Fixers or UI complexity.
- **Features & Crate Scope:**
  - `rew-core`:
    - Stage 1: Commit-SHA pinning via arg-array `git` invocation (never mutating active branch/working tree); workspace snapshot stripping `.git`, `.env*`, and repo-planted agent configs (`.claude/`, `CLAUDE.md`, `.cursor*`, `.codex/`, `.mcp.json`).
    - Stage 2 (`0` AI tokens): `Gitleaks` (secret extraction → `SECURITY_ACTION_REQUIRED.md`, file exclusion & literal scrubbing from LLM prompts/logs), `Semgrep` (static patterns), 2-tier `OSV` (`osv-scanner`) + npm registry gate (**Tier 1 Hard Stop** on missing packages, `OSV MAL-*`, disallowed specifiers `git+`/raw URLs/custom `.npmrc`; **Tier 2 Flag** on known CVEs).
    - Host network-only JS/TS offline mirror (`reqwest` + `serde_json` parsing `package-lock.json`/`pnpm-lock.yaml`, fetching verified npm tarballs with zero script execution).
    - Bundled SQLite persistence (`sqlx` + migrations) for runs, events, findings, oracles, and exact token/latency accounting; Suspect Sheet deduplication by `(file/route, CWE)` + severity queue (`Critical` → `High` → `Medium`); `SECURITY_ACTION_REQUIRED.md` generator; budget enforcement (`max_N`, token, wall-clock caps).
  - `rew-sandbox`:
    - Docker Engine controller (`bollard` + `tar`, zero host mounts, `--cap-drop=ALL`, CPU/memory limits).
    - Stage 3: `--network none` offline build from read-only mirror + stripped source archive → immutable image commit; `--internal` runtime bridge (`max_sandboxes = 1–2`); Tier 1 JS/TS boot/seed/healthcheck template + **Level 1 DB Reset** (immutable seeded SQLite file copied to ephemeral tmpfs in ~10 ms); honest fallback to Tier 3 `Code-Only` on boot/seed failure.
    - Isolated zero-internet runner container networked solely to the target app's HTTP port.
  - `rew-oracle`:
    - Standalone static binary (`clap` + `reqwest` + `serde_yaml`/`serde_json`) executing declarative HTTP specs across all **4 Oracle Classes** (AuthZ/IDOR, AuthN/Admin, Injection, Static) with symbolic `$REW_*` env substitution, fresh re-authentication per run, and semantic subset assertions.
  - `rew-agents` (Mode A):
    - Unified `AgentRuntime` trait + thin Direct-API `LlmProvider` (`reqwest` + `serde` + `schemars` supporting OpenAI, Anthropic, Gemini, OpenAI-compatible).
    - Stage 4: Hybrid profiler (file tree + `Semgrep` hits + best-effort OpenAPI introspection + 1 Orchestrator pre-pass summarizing global auth/middleware files) + `N` scoped read-only Discovery agents (read-only code + queued sandbox HTTP probes).
    - Stage 5: Clean-context Fresh-Eyes Verifier Wave reproducing exploits against freshly reset DB state and freezing symbolic Verification Oracles; Tier 3 `Code-Only` static reviewer (outputs strictly to `SECURITY_ACTION_REQUIRED.md`).
  - `rew-cli`: `rew audit`, `rew oracle run`, config/synthetic fixture flags (`rew_dummy_*`).
- **Security Invariants Enforced:** Invariants 1, 2, 3, 5, 6 ([PRODUCT.md §4.2](PRODUCT.md#42-non-negotiable-invariants)). Invariants 4 & 7 hold vacuously because `v0.1` emits zero patches and zero PRs.
- **Deferred / Out of Scope:** Code Fixers, Host Diff Guard, 3-Way Gate, Track 6B upgrades, 1-by-1 Merge Queue, GitHub PRs, embedded Web UI, Mode B ACP, Tier 1 Python / Tier 2 Escape Hatch.
- **Exit Criteria / Verification Gate:**
  - Supply-chain fixture with hallucinated package / `git+` specifier / `OSV MAL-*` triggers Tier 1 Hard Stop with `0` LLM tokens and `0` containers started.
  - Fixture with committed secret logs to `SECURITY_ACTION_REQUIRED.md` and proves zero secret literals appear in serialized LLM prompt logs.
  - Unbootable repo (e.g., missing external SaaS auth) degrades cleanly to `Code-Only` with zero PR/branch artifacts.
  - Seeded JS/TS + SQLite fixture reproduces live IDOR, exposed admin, and SQLi flaws via `rew-oracle` in `--internal` zero-net sandbox with Level 1 DB reset between checks; unreproducible/false-positive suspects are dropped.

---

### Phase 2 (`v0.2`) — Autonomous Patching, 3-Way Gate & Deterministic Merge Queue

- **Version & Deliverable:** `v0.2` — Complete headless 7-stage CLI (`rew run <repo>`). Audits, live-verifies, patches both code flaws (Track 6A) and Tier 2 CVEs (Track 6B), validates every patch through the sandboxed 3-Way Gate, merges sequentially via the 1-by-1 Merge Queue, and delivers user-confirmed local branches (`rew/fixes-<run-id>`) or GitHub PRs with `.rew/oracles/`.
- **Why This Slice:** Completes the core **R**eview · **E**xploit-Verify · **W**orktree-Patch engine in deterministic Mode A before adding interactive UI or external ACP CLIs, enabling automated verification of all 7 security invariants end-to-end.
- **Features & Crate Scope:**
  - `rew-core`:
    - **Host Static Diff Guard:** Deterministic unified-diff parser rejecting any Code Fixer patch modifying existing test suites, build/test runner configs, or dependency manifests.
    - **Stage 6B (Deterministic Dependency Track):** Safe-version resolution for Tier 2 `OSV` CVEs → host offline mirror fetch → fresh offline rebuild → baseline smoke/test check (zero LLM retry loop).
    - **Stage 7 (Deterministic 1-by-1 Merge Queue):** Manages isolated Git worktree integration branch (`rew/fixes-<run-id>`), applies verified patches sequentially, overlays onto `.git`-stripped sandbox with fresh DB reset, runs build + existing tests + **all cumulative frozen oracles** + `Semgrep`/`Gitleaks`; reverts with 1 rebase retry on semantic regression, then escalates failures to `SECURITY_ACTION_REQUIRED.md`.
    - **Delivery:** CLI-confirmed local branch creation (leaving user's active working tree untouched) and GitHub PR creation (`octocrab`) committing symbolic `.rew/oracles/` specs.
  - `rew-sandbox`:
    - **Sandboxed 3-Way Gate:** Applies verified text diff onto `.git`-stripped workspace → `--network none` rebuild + existing tests → fresh Level 1 DB reset → runs frozen `rew-oracle` verifying (1) build/tests pass, (2) exploit blocked, (3) normal UX intact; supports cumulative multi-oracle Merge Queue verification.
  - `rew-agents` (Mode A):
    - **Stage 6A (Code Fixer Agents):** File-clustered scheduling (findings touching overlapping files run sequentially in one cluster; disjoint handlers run in parallel), read-only manifests, text-diff-only output, up to 3 retry attempts fed structured 3-Way Gate failure output; unresolved items roll back cleanly to `SECURITY_ACTION_REQUIRED.md`.
  - `rew-cli`: Full `rew run` workflow, interactive terminal confirmation for local branch vs. GitHub PR delivery, `--dry-run` inspection of diffs and oracles.
- **Security Invariants Enforced:** All **7/7 invariants** ([PRODUCT.md §4.2](PRODUCT.md#42-non-negotiable-invariants)) enforced end-to-end (adding Invariant 4 Static Diff Guard and Invariant 7 Deterministic Merge & PR Authority).
- **Deferred / Out of Scope:** Local web dashboard (`rew-server` + React UI), graphical HITL #1–#3 wizards, Mode B ACP external agents, benchmark suite, Tier 1 Python / Tier 2 Escape Hatch.
- **Exit Criteria / Verification Gate:**
  - Diff Guard unit/integration suite deterministically rejects Fixer patches touching `tests/`, `package.json`, `vitest.config.*`, or lockfiles.
  - Breaking patch (blocks exploit but fails normal UX assertion) fails 3-Way Gate and retries; after 3 failures rolls back and writes structured entry to `SECURITY_ACTION_REQUIRED.md`.
  - Overlapping-file fixture triggers sequential cluster fixing; forced semantic interaction regression triggers Merge Queue revert + 1 rebase retry.
  - Tier 2 `OSV` CVE fixture upgrades deterministically via Track 6B without LLM involvement.
  - End-to-end run leaves active working tree untouched, creates `rew/fixes-<run-id>` (and verified GitHub PR in mock/test repo) containing symbolic `.rew/oracles/` passing standalone `rew-oracle`.

---

### Phase 3 (`v0.3`) — Local Embedded Dashboard & Mode B ACP Adapter

- **Version & Deliverable:** `v0.3` — Full interactive local-first application (`rew` / `rew ui`). Launches the Rust daemon on `127.0.0.1`, serves the embedded React 19 dashboard in the user's browser (zero Electron RAM overhead), supports both **Mode A** (Direct-API) and **Mode B Local ACP** (`agy acp`, `claude-agent-acp`, `codex-acp` via existing subscription or API key), and wires all 3 HITL checkpoints.
- **Why This Slice:** Delivers the complete developer UX from [PRODUCT.md §2](PRODUCT.md#2-end-to-end-user-experience-functional-walkthrough) and BYOS/BYO-Key Mode B runtime ([PRODUCT.md §3.1](PRODUCT.md#31-agent-execution-modes-unified-agentruntime-trait)) directly on top of the verified 7-stage engine.
- **Features & Crate Scope:**
  - `rew-server`:
    - `axum` + `tower-http` HTTP/WebSocket daemon bound strictly to `127.0.0.1` (CSRF/origin-checked), JSON-RPC over WebSocket + SSE live run event streaming, `rust-embed` serving compiled frontend assets.
    - **HITL Checkpoint #1:** Interactive Setup Wizard accepting synthetic test placeholders (`rew_dummy_*`) while deterministically blocking real secret/credential patterns (`Gitleaks` check on user inputs), explicit opt-in to `Code-Only`, and explicit trust-scope acknowledgement for **Local ACP**.
    - **HITL Checkpoints #2 & #3:** Streaming audit progress, findings & replayable oracle inspection, diff approval, and one-click delivery to new local branch (`rew/fixes-<run-id>`) or GitHub PR(s).
  - **Embedded Local Dashboard UI** (React 19 + Vite + Radix UI + Tailwind CSS + Jotai + TanStack Query + Shiki):
    - Repo intake (local path / GitHub URL + runtime mode selector).
    - Setup Wizard & Trust Mode indicator (explicitly surfacing Mode A vs. Local Mode B and Tier 1 vs. `Code-Only` guarantees).
    - Live 7-stage pipeline monitor (Discovery/Verifier/Fixer/Merge Queue status, token & wall-clock counters).
    - Findings explorer with replayable HTTP oracle proof view, Shiki syntax-highlighted before/after diffs, `SECURITY_ACTION_REQUIRED.md` viewer, and branch/PR delivery controls.
  - `rew-agents` (Mode B — Local ACP):
    - `agent-client-protocol` (ACP) adapter driving `agy acp`, `claude-agent-acp`, and `codex-acp` over JSON-RPC 2.0 `stdio`.
    - Host-side `rmcp` MCP server injected via `session/new` exposing role-scoped Sandbox Probes and schema-validated `submit_suspect`, `submit_oracle`, `submit_patch`.
    - Strict role-scoped ACP permission callbacks denying `terminal/*` and unauthorized `fs/write*`; stripped repo agent configs; all returned patches pass identical Host Diff Guard + Zero-Net 3-Way Gate + 1-by-1 Merge Queue.
  - `rew-cli`: `rew ui` / `rew serve` daemon command (auto-opening browser) and `--mode api|acp` / `--acp-agent agy|claude|codex` flags.
- **Security Invariants Enforced:** All 7/7 invariants preserved; Local ACP enforces explicit user consent for trusted/self-authored repos ([PRODUCT.md §3.3](PRODUCT.md#33-trust--capability-comparison)) while keeping host-side verification, Diff Guard, and merge authority identical to Mode A. Setup Wizard enforces Invariant 5 (synthetic-only values).
- **Deferred / Out of Scope:** Containerized ACP (untrusted-repo Mode B), 2×2 empirical benchmark suite, Tier 1 Python, Tier 2A/2B Escape Hatch, Level 2/3 DB resets.
- **Exit Criteria / Verification Gate:**
  - Single release binary embeds React assets (`rust-embed`), binds strictly to `127.0.0.1`, and completes full browser-driven HITL #1 → #3 flow without external frontend servers.
  - Setup Wizard rejects real API-key-shaped inputs and accepts `rew_dummy_*` synthetic fixtures.
  - Mode B ACP adapter passes end-to-end smoke runs on `agy acp`, `claude-agent-acp`, and `codex-acp`, verifying `rmcp` tool invocation, denial of `terminal/*` and unauthorized `fs/write*`, and full 3-Way Gate + Merge Queue enforcement.

---

### Phase 4 (`v0.4`) — Capstone MVP Release & 2×2 Empirical Benchmark Suite *(Capstone MVP Milestone)*

- **Version & Deliverable:** `v0.4` — **Shipped & Benchmarked Capstone MVP** ([PRODUCT.md §7–8](PRODUCT.md#7-capstone-mvp-vs-post-mvp-roadmap)). Adds the reproducible Mode A empirical evaluation framework (`rew bench`), both benchmark targets, both ablation baselines, and release-grade security/resource hardening.
- **Why This Slice:** Capstone evaluation requires rigorous, repeatable Mode A benchmarking (exact token accounting, zero pretraining contamination on the primary target, quantitative ablation deltas) plus adversarial verification of every trust boundary before expanding to multi-stack post-MVP tiers.
- **Features & Crate Scope:**
  - **Benchmark Target 1 (Primary — Uncontaminated Seeded Multi-File App):** Freshly authored JS/TS + SQLite app (~10 realistic flaws spanning all 4 oracle classes, including an overlapping-file fix pair testing Fixer clustering & Merge Queue, a committed fake secret testing `Gitleaks` exclusion, and a Tier 2 `OSV` CVE testing Track 6B).
  - **Benchmark Target 2 (Comparability — Scoped OWASP Juice Shop Subset):** Pinned commit SHA harness, deterministic Level 1 seeded SQLite snapshot, and ground-truth vulnerability manifest.
  - **2 Ablation Baselines (Mode A):**
    - Baseline 1: Deterministic scanners only (`Gitleaks + Semgrep + OSV`).
    - Baseline 2: Single-Agent LLM reviewer (same model/budget, no Verifier Wave, no 3-Way Gate, no Merge Queue).
  - `rew-core` & `rew-cli`:
    - `rew bench` orchestrator executing REW.ai + both baselines strictly in Mode A, aggregating **Precision & Recall**, **Clean Patch & Merge Queue Rate**, **Functional Regression Rate**, and **Wall-Clock Time & LLM Tokens per Verified Fix** from SQLite into reproducible Markdown/JSON/CSV reports.
  - **MVP Hardening:**
    - Adversarial prompt-injection fixtures embedded in repo comments, HTTP responses, and spoofed agent configs (proving zero unauthorized host exec, zero Diff Guard bypass, zero PR exfiltration).
    - Resource-envelope verification on 16 GB RAM target (`max_sandboxes = 1–2`, container memory/CPU caps, zero dangling Docker images/containers on cancel or error).
    - Full audit of secret scrubbing across SQLite event logs, SSE streams, and `.rew/oracles/`.
- **Security Invariants Enforced:** All 7/7 invariants audited under adversarial test cases; Mode A benchmark isolation strictly enforced.
- **Deferred / Out of Scope:** Post-MVP items per [PRODUCT.md §7](PRODUCT.md#7-capstone-mvp-vs-post-mvp-roadmap) (Containerized ACP, Tier 1 Python, Tier 2A/2B Escape Hatch, Level 2/3 DB resets, Playwright DOM-XSS, remote sandbox, crash resume, Tauri v2 wrapper).
- **Exit Criteria / Verification Gate:**
  - `rew bench` produces complete 2×2 comparative metrics across both targets and both baselines with reproducible Mode A token/latency logs.
  - REW.ai demonstrates strictly higher precision and lower functional regression rate than Baseline 2 (Single-Agent LLM) and higher verified exploit recall than Baseline 1 (Deterministic Only).
  - Zero regressions across prompt-injection, secret-scrubbing, supply-chain hard-stop, and container-cleanup test suites.

---

### Phase 5 (`v0.5`) — Multi-Stack Onboarding & Containerized Untrusted ACP

- **Version & Deliverable:** `v0.5` — Stack-agnostic, untrusted-safe Mode A & Mode B engine. Adds **Tier 1 Python**, **Tier 2A/2B Universal Escape Hatch** (Go, Rust, Java, PHP, .NET, Ruby, etc.), **Level 2 & Level 3 DB Resets** (Postgres/MySQL/Mongo & custom reset scripts), and **Containerized ACP** (making Mode B safe on untrusted repositories).
- **Why This Slice:** Lifts the two biggest MVP scope boundaries — JS/TS+SQLite stack coupling and Local ACP trust limitation — using the stack-agnostic core already validated in `v0.4`.
- **Features & Crate Scope:**
  - `rew-core`:
    - **Tier 1 Python Offline Mirror:** Host network-only lockfile parser (`uv.lock`/`poetry.lock`/`requirements.txt` with hashes) validating against PyPI + `OSV`, enforcing wheel-only policy (Tier 1 Hard Stop on non-binary `sdist`s, `git+`, raw URLs, custom `pip.conf`).
    - **Tier 2 Runner Contract:** 5-field schema (`build_cmd`, `start_cmd`, `test_cmd`, `healthcheck_url`, `seed_and_reset_cmd`) + deterministic rejection of unsafe raw repo compose/container specs (host mounts, `privileged: true`, host networking, Docker socket mounts).
    - Track 6B deterministic dependency upgrader extended to Python lockfiles.
  - `rew-sandbox`:
    - **Tier 1 Python Template** (`--network none` offline wheel install + build + zero-net runtime).
    - **Tier 2A (Pre-Built Image):** Accepts user-provided pre-built local container image + Runner Contract; runs all discovery, verification, and 3-Way Gates strictly zero-internet.
    - **Tier 2B (Trusted-Repo Isolated Build, Opt-In):** One-time isolated build for user-owned repos (zero host mounts, zero secrets, LAN/metadata blocked) producing an immutable base image; all runtime execution and gates strictly zero-internet.
    - **Level 2 DB Reset (~1–3 s):** Seeds service DB (e.g., Postgres/MySQL/Mongo) in Stage 3, cleanly shuts down to flush WAL/storage, commits immutable data layer, launches ephemeral instance per mutating check.
    - **Level 3 DB Reset:** In-sandbox execution of `seed_and_reset_cmd` fallback.
    - **Containerized ACP Profile:** Runs external ACP CLIs inside a restricted container mounting only the `.git`/secret/agent-config-stripped workspace with API/auth proxy egress only (zero host `$HOME`, zero `.git`, zero GitHub tokens).
  - `rew-agents`: Containerized ACP stdio/socket transport bridging host-side `rmcp` MCP tools cleanly across the container boundary.
  - `rew-server` & UI: Tier 2A/2B Runner Contract onboarding form, Containerized vs. Local ACP toggle, and per-run Trust Matrix badge reflecting exact [PRODUCT.md §3.3](PRODUCT.md#33-trust--capability-comparison) guarantees.
- **Security Invariants Enforced:** All 7/7 invariants extended across Python (wheel-only mirror), Tier 2A/2B (zero-net runtime + unsafe-spec rejection + explicit trust-delta labeling), and Containerized ACP (OS-level isolation for Mode B on untrusted repos).
- **Deferred / Out of Scope:** SPA DOM-XSS headless browser runner, crash resume, pluggable remote sandbox backend, pre-verification triage filter, community template SDK, optional desktop shell.
- **Exit Criteria / Verification Gate:**
  - Python fixture with non-binary `sdist` or custom `pip.conf` triggers Tier 1 Hard Stop; valid wheel-only Python app passes full 7-stage offline pipeline.
  - Unsafe compose fixture (`privileged: true`, host mount, or Docker socket) is deterministically rejected.
  - Go or Java + Postgres fixture completes live audit, Level 2 DB-reset verification, 3-Way Gate patching, and Merge Queue under Tier 2A and Tier 2B.
  - Containerized ACP test proves external CLI container cannot read host `$HOME`, `.git`, or GitHub tokens while completing verified patch submission via host `rmcp` MCP tools.

---

### Phase 6 (`v1.0`) — Full Release: DOM-XSS, Operational Resilience & Extensible Runtime

- **Version & Deliverable:** `v1.0` — Complete implementation of all MVP, Post-MVP, and Stretch interfaces specified in [PRODUCT.md §7](PRODUCT.md#7-capstone-mvp-vs-post-mvp-roadmap): client-side SPA/DOM XSS verification, cross-reboot crash resume, pluggable remote sandbox backend, optional pre-verification triage filter, community template SDK, and optional Tauri v2 desktop wrapper.
- **Why This Slice:** Completes every remaining product capability and operational ergonomics feature cleanly on top of the multi-stack `v0.5` engine without adding risk to earlier releases.
- **Features & Crate Scope:**
  - `rew-sandbox` & `rew-oracle`:
    - **Isolated Playwright Headless-Browser Runner:** Optional zero-internet, secret-free browser runner container networked solely to the target app for client-side SPA/DOM XSS verification (completing Oracle Class 3 coverage).
    - **Pluggable `SandboxBackend` Trait:** Abstracts container lifecycle/snapshot/reset behind a clean interface with local Docker Engine as default and a documented remote-sandbox backend implementation.
  - `rew-core`:
    - **Cross-Reboot Crash Resume:** Durable SQLite stage/item checkpointing allowing interrupted Stage 4–7 runs to resume cleanly after host reboot or daemon restart without duplicating completed verifications or merged patches.
    - **Optional Pre-Verification Triage Filter:** Configurable lightweight filter deduplicating/ranking noisy suspects before Verifier dispatch (strictly additive — never bypasses Fresh-Eyes Verifier Wave).
    - **Community Template SDK:** Versioned declarative manifest format & validator for community-contributed Tier 1 templates.
  - `rew-server`, UI & Optional Desktop Wrapper:
    - Run history comparison view (diffing findings/metrics across commits), resume controls for interrupted runs, and CI export templates for running standalone `rew-oracle` against `.rew/oracles/`.
    - **Optional Tauri v2 Desktop Wrapper:** Thin native window reusing the exact `127.0.0.1` JSON-RPC WS / SSE daemon protocol (browser UI remains default lightweight mode).
- **Security Invariants Enforced:** All 7/7 invariants preserved; Playwright runner obeys Invariant 2 (zero host execution, zero internet, secret-free); crash resume re-validates commit SHA pinning and DB reset state; triage filter never relaxes Verifier or 3-Way Gate requirements.
- **Deferred / Out of Scope:** Explicitly excluded items remain excluded (LLM Merger Agent, `Code-Only` AI PRs, multi-tenant SaaS).
- **Exit Criteria / Verification Gate:**
  - SPA DOM-XSS fixture is live-verified inside isolated zero-net Playwright runner and blocked post-patch under 3-Way Gate.
  - Killing the daemon mid-Stage 5 and mid-Stage 7 and restarting resumes cleanly from SQLite checkpoints with identical final branch output and zero orphaned containers.
  - Standalone `rew-oracle` binary executes `.rew/oracles/` specs cleanly inside a fresh CI workflow against patched vs. unpatched commits.
  - Optional Tauri v2 wrapper connects cleanly to the `rew-server` daemon with full feature parity against the embedded browser dashboard.

---

## 3. Cross-Phase Dependency Flow

```mermaid
flowchart TD
    P1["Phase 1 (v0.1) · Zero-Trust Core & Live Auditor (Stages 1–5 · Mode A · Tier 1 JS/TS · Tier 3 Code-Only)"]
    P2["Phase 2 (v0.2) · Autonomous Patching & 1-by-1 Merge Queue (Stages 6–7 · Diff Guard · 3-Way Gate · Local/PR Delivery)"]
    P3["Phase 3 (v0.3) · Embedded React Dashboard & Mode B Local ACP (axum WS/SSE · HITL #1–#3 · rmcp MCP)"]
    P4["Phase 4 (v0.4) · CAPSTONE MVP & 2x2 Empirical Benchmark Suite (Seeded App · Juice Shop · Ablations · Hardening)"]
    P5["Phase 5 (v0.5) · Multi-Stack & Untrusted ACP (Tier 1 Python · Tier 2A/2B Escape Hatch · Level 2/3 DB · Containerized ACP)"]
    P6["Phase 6 (v1.0) · Full Release (Playwright DOM-XSS · Crash Resume · Remote Sandbox · Templates · Optional Tauri v2)"]

    P1 --> P2
    P2 --> P3
    P3 --> P4
    P4 --> P5
    P5 --> P6
```
