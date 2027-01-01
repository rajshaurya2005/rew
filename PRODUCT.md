# REW.ai — Product & Architecture Specification

**REW.ai** (**R**eview · **E**xploit-Verify · **W**orktree-Patch) is an open-source, local-first autonomous security auditing and patching application (8th-semester capstone).

> **Scope & Stack Policy:** Implementation language, frameworks, LLM provider/API, orchestration SDK, container runtime, database, UI framework, and deployment packaging are **TBD** per [AGENTS.md](AGENTS.md). External tools/targets currently committed are strictly `Gitleaks`, `Semgrep`, `OSV`, npm/PyPI registries, Git (worktrees), GitHub (repos/PRs), MCP connectors (unspecified), and OWASP Juice Shop.

---

## 1. Executive Summary (Plain English)

### The Problem
AI-assisted ("vibe-coded") applications ship in days with recurring high-impact security flaws:
- **Leaked secrets:** API keys, passwords, and tokens committed to source code or Git history.
- **Broken access control (IDOR):** User B reading or modifying User A's private records by changing an identifier.
- **Exposed privileged routes:** Admin dashboards or internal endpoints left accessible without authentication or role checks.
- **Injection flaws:** SQL injection, path traversal, SSRF, and cross-site scripting (XSS).
- **Supply-chain threats:** Hallucinated ("slopsquatted") package names or dependencies with known vulnerabilities.

### Why Existing Tools Fall Short
- **Static scanners** flood developers with unverified alerts and miss runtime authorization logic.
- **Naive single-prompt AI reviewers** suffer context degradation on multi-file repos, hallucinate non-existent bugs, and propose patches that break working features or collide across files.
- **Manual security audits** do not scale to everyday developer or student shipping velocity.

### What REW.ai Guarantees
REW.ai runs locally on a developer's machine against a local or cloned GitHub repository and enforces a strict operational guarantee:
1. **Free deterministic checks run first (`0` AI tokens)** before any untrusted code executes or any LLM is called.
2. **No self-grading:** Independent Verifier agents must reproduce exploits live inside a zero-internet sandbox before a bug is accepted.
3. **No breaking patches:** Every automated code fix must pass a sandboxed **3-Way Verification Gate**—the app builds, the exploit is blocked, and legitimate user workflows still succeed.
4. **Honest degradation:** If an application cannot be safely booted or live-verified, REW.ai never fakes verification and never opens AI-generated Pull Requests; it reports structured evidence in `SECURITY_ACTION_REQUIRED.md`.

---

## 2. End-to-End User Experience (Functional Walkthrough)

Users download or clone REW.ai, connect their own LLM API key (or an opt-in external coding agent adapter), point it at a local or cloned GitHub repository, and operate it through a local interactive dashboard.

1. **Select Target Repository (Commit-Pinned):** User selects a local repo path or GitHub repo URL. REW.ai pins an immutable commit SHA snapshot—never touching the user's active branch or uncommitted work.
2. **Pre-Checks & Setup Checkpoint (HITL #1):** Deterministic tools scan for secrets, static patterns, and unsafe dependencies. If a Tier 1 supply-chain hazard is detected, execution halts immediately with an urgent report. Otherwise, REW.ai prepares the sandbox. If auto-detection lacks synthetic environment placeholders, start commands, or test accounts, the dashboard prompts the user once (accepting synthetic test values only—blocking real production credentials) or lets the user opt into `Code-Only` mode.
3. **Live Audit & Independent Verification:** The dashboard streams real-time progress as scoped Discovery agents inspect code and probe the sandboxed app, followed by fresh-eyes Verifiers reproducing each real exploit and filtering out false alarms.
4. **Isolated Patching & Merge Queue:** Fixer agents generate minimal patches against `.git`-stripped workspaces; the host controller validates every patch through the sandboxed 3-Way Gate and merges passing patches 1-by-1 with cumulative regression verification.
5. **Review & Delivery Checkpoint (HITL #2 & #3):** The dashboard presents verified findings, replayable exploit proofs, before/after diffs, and `SECURITY_ACTION_REQUIRED.md` items (e.g., leaked key rotation, unresolved bugs). With one click, the user either:
   - **Applies locally** to a new isolated branch (`rew/fixes-<run-id>`), leaving their working tree untouched, or
   - **Opens verified GitHub Pull Request(s)** containing the patches and committed regression oracle specs (`.rew/oracles/`).

---

## 3. Product Modes & Honest Trust Matrix

REW.ai explicitly separates **Agent Execution Modes** and **Repository Onboarding Tiers** so security guarantees are never overstated.

### 3.1 Agent Execution Modes
- **Mode A — Hardened Managed Harness (Default, Untrusted-Repo Safe, Benchmark Mode):** User supplies an LLM API key via REW's managed agentic harness (`TBD`). REW controls the tool loop end-to-end: zero host shell, strict per-role least-privilege tool schemas, typed JSON/Oracle enforcement, exact token accounting, and automatic stripping of repo-planted agent config files.
- **Mode B — BYO External Coding Agent Adapter (Post-MVP / Opt-In, Scoped):** Lets users plug in an existing external CLI coding agent. Because host `cwd` confinement is **not** a security boundary, Mode B operates strictly under one of two explicit contracts:
  1. *Sandboxed BYO:* External agent executes inside a container/OS sandbox mounting only the `.git`-stripped, secret-stripped, agent-config-stripped workspace with API-proxy egress only; OR
  2. *Local-CLI Fixer-Only (Trusted/Self-Authored Repos Only):* User explicitly accepts local-CLI trust downgrade; REW restricts the external agent to diff generation (Track 6A) and enforces the Host Static Diff Guard + Zero-Net 3-Way Gate on every returned diff.

### 3.2 Repository Onboarding Tiers (Stack-Agnostic Core)
REW.ai's orchestration, verification oracles, diff guards, and deterministic merge queue are stack-agnostic; dependency mirroring, runtime boot, and DB reset are ecosystem-specific.

- **Tier 1 — Zero-Net Strict Templates (MVP Default, Untrusted-Safe):** Built-in zero-config templates (JS/TS web apps in MVP; Python next) with full pre-install registry/`OSV`/specifier hard stop, host network-only offline mirror, and zero-internet build + runtime.
- **Tier 2 — Universal Escape Hatch (Any Stack — Go, Rust, Java, PHP, .NET, Ruby, etc.; Post-MVP):** Uses a 5-field **Runner Contract** (`build_cmd`, `start_cmd`, `test_cmd`, `healthcheck_url`, `seed_and_reset_cmd` or test fixtures):
  - *Tier 2A (Pre-Built Image):* User provides a pre-built local container image (deps pre-cached) + Runner Contract; discovery, verification, and 3-Way Gates run strictly zero-internet.
  - *Tier 2B (Trusted-Repo Isolated Build, Opt-In):* For user-owned repos only, a one-time isolated build (zero host mounts, zero secrets, LAN/metadata blocked) produces an immutable base image; all runtime execution and gates run strictly zero-internet.
  - *Rule:* Raw repo compose/privileged specs (host mounts, `privileged: true`, host networking, container runtime socket mounts) are deterministically rejected.
- **Tier 3 — Honest `Code-Only` Fallback (Any Stack, Day 1):** Runs `Gitleaks`, `Semgrep`, `OSV`, and static LLM review when a repo cannot boot (e.g., missing external SaaS auth/DB) or when the user skips live setup. Emits structured `file:line` findings strictly to `SECURITY_ACTION_REQUIRED.md` (**zero LLM PRs**).

### 3.3 Trust & Capability Comparison

| Mode / Tier | Untrusted-Repo Safe? | Supply-Chain Hard Stop | Zero-Net Build | Zero-Net Runtime | Automated AI PRs |
| --- | :---: | :---: | :---: | :---: | :---: |
| **Mode A + Tier 1** (MVP Default) | **Yes** | Full (Registry + `OSV` + Specifiers) | **Yes** | **Yes** | **Yes** (Live-Verified) |
| **Mode A + Tier 2A** (Pre-Built Image) | Moderate (No mirror audit) | Partial (`Gitleaks`/`Semgrep`/Lockfile `OSV`) | N/A (Pre-built) | **Yes** | **Yes** (Live-Verified) |
| **Mode A + Tier 2B** (Trusted Build) | Self-authored repos only | Partial (`Gitleaks`/`Semgrep`/Lockfile `OSV`) | No (1-time isolated) | **Yes** | **Yes** (Live-Verified) |
| **Mode B** (BYO External Agent) | Only if containerized/proxied (Local-CLI Fixer-Only: self-authored repos only) | Same as selected Tier | Same as Tier | **Yes** | Fixer diffs gated by 3-Way Gate |
| **Tier 3** (`Code-Only` Fallback) | **Yes** (No code executed) | Static (`Gitleaks`/`Semgrep`/`OSV`) | N/A | N/A | **No** (`SECURITY_ACTION_REQUIRED.md` only) |

---

## 4. System Architecture & Non-Negotiable Invariants

### 4.1 Trust-Zone Architecture

*Depicts default hardened flow (Mode A + Tier 1); see Section 3.3 for Tier 2 and Mode B trust deltas.*

```mermaid
flowchart TD
    subgraph Z1["TRUST ZONE 1 · Local Host Orchestrator & Dashboard (Zero Repo Code Executed)"]
        UI["Local Dashboard UI (Progress · Setup · Review · Approve)"]
        PIN["1. Repo Connector (Pin Immutable Commit SHA · Strip Agent Configs)"]
        DET["2. Deterministic Pre-Checks (0 AI Tokens): Gitleaks · Semgrep · OSV · Registry Gate"]
        G_SC{"Tier 1 Fail? Missing Pkg · OSV MAL-* · Disallowed Specifier"}
        STOP["HARD STOP: Abort Execution · Urgent Supply-Chain Report"]
        MIRROR["Host Network-Only Fetcher (Official Registries → Read-Only Offline Mirror)"]
        CTRL["Host Orchestrator & Event Bus: Budgets · Dedup · Static Diff Guard · 1-by-1 Merge Queue · Local Branch / GitHub PR API"]
    end

    subgraph Z2["TRUST ZONE 2 · Zero-Internet Sealed Sandbox (.git-Stripped · Zero Host Mounts · max_sandboxes = 1–2)"]
        BUILD["3. Offline Build & Immutable Seeded Snapshot (Zero Internet)"]
        G_BOOT{"Boot + Seed Contract Ready? (Auto or Synthetic HITL Setup)"}
        SNAP["Immutable Runtime Snapshot + 3-Level DB Reset Pool"]
        PROBE["Isolated PoC / Oracle Runner (Declarative HTTP Spec or Sealed Runner Container)"]
        GATE["Sandboxed 3-Way Gate (Fresh DB Reset Per Check)"]
    end

    subgraph Z3["TRUST ZONE 3 · Pluggable Agent Layer (Mode A Hardened Default · Mode B Scoped BYO)"]
        ORCH["4. Lead Orchestrator (Auth-Middleware Pre-Pass + Slice Plan)"]
        DISC["N Scoped Discovery Agents (Read-Only Code + Queued Sandbox Probes)"]
        VER["5. Fresh-Eyes Verifier Wave (Clean Context · 4 Oracle Templates)"]
        CFIX["6A. Code Fixer Agents (File-Clustered · Diff-Only · Manifests Read-Only)"]
    end

    DEP["6B. Deterministic Dependency Track (Tier 2 OSV CVEs: Version Bump → Mirror → Rebuild → Smoke Test)"]
    CODEONLY["Tier 3 Honest Code-Only Mode (Zero AI PRs)"]
    OUT_DEV["Approved Output: New Local Branch (rew/fixes-id) OR Verified GitHub PR + .rew/oracles/"]
    OUT_ACT["SECURITY_ACTION_REQUIRED.md (Secrets · Unresolved · Code-Only Findings)"]

    UI <--> CTRL
    PIN --> DET --> G_SC
    G_SC -- "Yes" --> STOP --> UI
    G_SC -- "No (Tier 2 CVEs Logged)" --> MIRROR --> BUILD --> G_BOOT

    G_BOOT -- "No / Skipped" --> CODEONLY --> OUT_ACT
    G_BOOT -- "Yes" --> SNAP --> ORCH

    ORCH --> DISC --> CTRL
    CTRL -- "Dedup + Severity Queue + Caps" --> VER
    VER <--> PROBE <--> SNAP
    VER -- "Unreproducible" --> DROP["Dropped"]
    VER -- "Verified Live + Frozen Oracle" --> CTRL

    CTRL -- "Code Flaws" --> CFIX
    CTRL -- "Tier 2 OSV CVEs" --> DEP
    CFIX -- "Text Diff Only" --> CTRL
    CTRL -- "Diff Guard Pass" --> GATE <--> SNAP
    GATE -- "Fail (<=3 Retries)" --> CFIX
    GATE -- "Failed 3x / Non-Code" --> OUT_ACT
    GATE -- "Pass" --> CTRL
    DEP -- "Pass" --> CTRL

    CTRL -- "1-by-1 Merge Queue + Cumulative Suite Pass + User Approval" --> OUT_DEV
    CTRL -- "Interaction Fail (Revert + 1 Rebase Retry Fails)" --> OUT_ACT
```

### 4.2 Non-Negotiable Invariants
1. **Zero untrusted repo code on host or with live network (Tier 1):** Trusted host fetcher resolves lockfiles against official registries only (rejecting `git+`, raw URLs, custom `.npmrc`/`pip.conf` overrides, non-binary Python `sdist`s) into a read-only offline mirror. All install, compile, build, and test commands run inside Trust Zone 2 with zero internet.
2. **Zero LLM-authored code executed on the host:** Verifier exploits and behavior assertions are declarative specs (typed HTTP requests + assertions run by a fixed trusted runner) or execute inside an isolated, zero-internet, secret-free runner container networked solely to the target app's HTTP port.
3. **Zero `.git` or agent-config exposure:** Host manages Git exclusively. Sandboxes and agents receive `.git`-stripped, agent-config-stripped (`.claude/`, `CLAUDE.md`, `.cursor*`, `.codex/`, `.mcp.json`) snapshots from a pinned commit SHA and return validated text diffs only.
4. **Static Diff Guard:** Host deterministically rejects any Code Fixer diff touching existing test suites, build/test runner configs, or dependency manifests.
5. **No real secrets sent to LLMs, injected via Setup, or committed to PRs:** `.env` files are never mounted; Setup enforces synthetic placeholders (`rew_dummy_*`); `Gitleaks`-flagged source files and secret literals are excluded/scrubbed from LLM prompts and logs; zero-internet sandboxes prevent exfiltration of any secret already hardcoded in source; committed regression oracles use symbolic variables (`$REW_ADMIN_USER`, `$REW_USER_A_PASS`) only.
6. **Fresh DB state per check:** Destructive exploits never contaminate subsequent checks (enforced via the 3-Level DB Reset Hierarchy).
7. **Deterministic merge & PR authority:** No LLM holds GitHub PR tokens or unrestricted merge authority. All patches integrate through the host's 1-by-1 Merge Queue with cumulative verification.

---

## 5. Pipeline Mechanics & Core Contracts

### 5.1 Stages 1–7 Summary
- **Stage 1 (Pin & Strip):** Clone or snapshot local repo at an immutable commit SHA; strip `.git` and repo-planted agent instruction files from agent workspaces.
- **Stage 2 (Deterministic Pre-Checks — `0` AI Tokens):** `Gitleaks` (secrets → `SECURITY_ACTION_REQUIRED.md`, excluded from LLM context), `Semgrep` (static patterns), 2-Tier `OSV` + npm/PyPI gate (**Tier 1 Hard Stop** on missing/malware/disallowed specifiers; **Tier 2 Flag** on known non-malware CVEs), and host offline mirror fetch.
- **Stage 3 (Zero-Net Sandbox & Onboarding):** Offline build into an immutable snapshot; boot with bounded local sandbox concurrency (`max_sandboxes = 1–2` by default to protect 16 GB laptops; LLM calls parallelize independently). Seed test accounts (`Admin`, `User A`, `User B`) + sample owned resources via template fixtures or HITL synthetic setup; degrade honestly to Tier 3 `Code-Only` if boot fails (including unmocked external SaaS auth).
- **Stage 4 (Hybrid Profiling & Discovery):** Combines file tree + `Semgrep` hits + best-effort OpenAPI/Swagger introspection (when exposed) + 1 Orchestrator pre-pass summarizing global auth/middleware files. Orchestrator dispatches `N` scoped read-only Discovery agents (bounded by `max_N`, token, and wall-clock caps). Host deduplicates the Suspect Sheet by `(file/route, CWE)` and prioritizes `Critical` → `High` → `Medium`.
- **Stage 5 (Fresh-Eyes Verification & 4 Oracle Templates):** Fresh-context Verifiers reproduce each claim against a freshly reset sandbox and record a frozen, typed Verification Oracle (fresh re-authentication per run; semantic subset assertions to allow valid security changes like returning `404` anti-enumeration or stripping leaked fields):

| Oracle Class | Exploit Assertion (Must Fail Post-Fix) | Normal-Behavior Assertion (Must Pass Post-Fix) |
| --- | --- | --- |
| **AuthZ / IDOR** | Cross-tenant (`A→B`, `B→A`) returns `401\|403\|404` | Symmetric `A→A` (`2xx`) and `B→B` (`2xx`) with required domain fields; `Anon` returns `401\|403\|404` |
| **AuthN / Exposed Admin** | `User A` and `Anon` blocked (`401\|403\|404`) | `Admin` succeeds (`2xx`) with expected state |
| **Injection / Input** (SQLi, XSS, Traversal, SSRF) | Exploit payload produces no unauthorized data, file read, internal fetch, or script execution* | Benign input returns `2xx` + expected data (no `5xx`) |
| **Static / Supply-Chain** (Secrets, CVEs, Config) | `Semgrep` / `OSV` / header assertion clean | Build and baseline smoke checks pass |

*\*MVP verifies API, AuthZ, AuthN, SQLi, and server-side injection via declarative HTTP oracles; client-side SPA/DOM XSS verification requires an optional isolated zero-net headless-browser runner container.*

- **Stage 6 (Dual-Track Remediation):**
  - **Track 6A — Code Fixers (Zero-Internet):** Findings touching overlapping files (e.g., shared auth middleware) run sequentially in one Fixer cluster; disjoint handlers run in parallel. Each diff passes Host Diff Guard + sandboxed 3-Way Gate (**builds & tests pass**, **exploit blocked**, **normal UX intact**; ≤3 retries) on a freshly reset DB. Failures roll back and escalate to `SECURITY_ACTION_REQUIRED.md`.
  - **Track 6B — Deterministic Dependency Upgrades (Tier 2 OSV CVEs):** Handled separately from zero-net code Fixers: safe-version bump → host offline mirror fetch → fresh offline rebuild → smoke/test check (no LLM retry loop).
- **Stage 7 (Deterministic 1-by-1 Merge Queue & Delivery):** Host applies verified patches one at a time onto an isolated integration branch, overlays onto the `.git`-stripped sandbox with fresh DB reset, and runs build + existing tests + **all cumulative frozen oracles** + `Semgrep`/`Gitleaks`. Passing patches commit; semantic regressions revert with 1 rebase retry against the updated base, then escalate to `SECURITY_ACTION_REQUIRED.md`. User approves delivery as either a new local branch (`rew/fixes-<run-id>`) or GitHub PR(s) committing symbolic oracle specs under `.rew/oracles/` (runnable via REW's open-source oracle runner CLI).

### 5.2 Honest 3-Level DB Reset Hierarchy
1. **Level 1 — File-Backed DB Copy (~10 ms, MVP Default):** Copies an immutable seeded DB file (e.g., SQLite in Juice Shop / seeded app) into ephemeral tmpfs per check.
2. **Level 2 — Clean-Stopped Seeded DB Layer (~1–3 s, Tier 1 Service DBs):** Seeds service DB once in Stage 3, shuts down cleanly to flush WAL/storage, commits immutable data layer, and launches an ephemeral instance per mutating check.
3. **Level 3 — Logical `reset_cmd` Fallback (Tier 2 Universal):** Executes user-supplied truncate/re-seed script inside the sandbox.

---

## 6. Threat Model & Known Limitations

| Threat / Limitation | Mitigation or Explicit Boundary |
| --- | --- |
| **Malicious repo / slopsquatted dependency** | Tier 1 hard stop before install; host network-only fetcher (zero repo code); zero-internet build & runtime; zero host mounts. |
| **Prompt injection in code / comments / HTTP bodies** | Architectural isolation—not ML classifiers: repo agent configs stripped, read-only Discovery/Verifier roles, zero host execution, read-only frozen oracles, Host Diff Guard, deterministic host merge & PR authority. |
| **Secret leakage into LLMs or PRs** | `Gitleaks` files excluded from LLM prompts; synthetic-only Setup Wizard; log scrubbing; symbolic oracle variables in `.rew/oracles/`. |
| **Concurrent local edits by developer** | Stage 1 pins immutable commit SHA; delivery always creates a new branch (`rew/fixes-<run-id>`) without mutating active working tree. |
| **External SaaS auth / third-party APIs** (hosted auth, payment APIs) | Unreachable inside zero-internet sandbox; degrades cleanly to Tier 3 `Code-Only` unless local/mock adapters are configured. |
| **Out-of-scope bug classes (MVP)** | Race conditions/TOCTOU, cryptographic protocol proofs, binary/native memory exploits, and multi-service distributed business logic without seeded fixtures. |

---

## 7. Capstone MVP vs. Post-MVP Roadmap

To keep 8th-semester delivery focused and empirically validated, REW.ai separates core MVP from clean extension points:

| Track | Scope |
| --- | --- |
| **Capstone MVP (Shipped & Benchmarked)** | Local host orchestrator + minimal functional local dashboard (progress, Setup, Review/Apply/PR checkpoints) · **Mode A** Managed API-Key Harness · Local zero-internet sandbox (`max_sandboxes = 1–2`) + Level 1 DB reset · **Tier 1** JS/TS web app template + **Tier 3** `Code-Only` fallback · Full 7-stage pipeline (4 oracle templates, Track 6A/6B, 1-by-1 Merge Queue) · 2×2 empirical evaluation suite |
| **Post-MVP / Stretch Interfaces** | **Mode B** BYO External Coding Agent adapter · **Tier 1** Python template & community templates · **Tier 2A/2B** Universal Escape Hatch · Level 2/3 DB resets · Optional isolated headless-browser runner for SPA DOM-XSS · Pluggable Remote Sandbox Backend · Cross-reboot crash resume · Optional lightweight pre-verification triage filter |

**Intentionally Excluded:** LLM Merger Agent (replaced by deterministic 1-by-1 Merge Queue), automated LLM PRs in `Code-Only` mode, multi-tenant SaaS control plane, and mandatory dual-API dependencies.

---

## 8. Capstone Evaluation & Benchmarking Plan

All benchmarks run strictly in **Mode A (Hardened Managed Harness)** to guarantee deterministic role boundaries and exact token accounting.

- **2 Benchmark Targets:**
  1. **Uncontaminated Seeded Multi-File App (Primary):** Freshly authored (absent from LLM pretraining), seeded with ~10 realistic vulnerabilities spanning all 4 oracle classes, including an overlapping-file fix pair (tests Merge Queue & semantic interaction), a leaked secret (tests `Gitleaks` exclusion), and a Tier 2 `OSV` CVE (tests Track 6B).
  2. **Scoped OWASP Juice Shop Subset (Comparability):** Industry-standard vulnerable web app for external comparability (explicitly noting pretraining memorization caveat in analysis).
- **2 Baselines (Ablations):**
  1. **Deterministic Tools Only:** `Gitleaks + Semgrep + OSV`.
  2. **Single-Agent LLM Reviewer (No Verifier Wave / No 3-Way Gate):** Measures exact precision and safety gains of REW.ai's verification and merge gates.
- **Core Metrics:**
  - **Precision & Recall** (captures both false-positive elimination and false-negative leakage)
  - **Clean Patch & Merge Queue Rate** (% verified bugs patched and passing cumulative regression checks)
  - **Functional Regression Rate** (% patches breaking legitimate user workflows)
  - **Efficiency:** Wall-clock time and LLM tokens per verified fix
