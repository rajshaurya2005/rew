# REW.ai — Product & Architecture Specification

**REW.ai** (**R**eview · **E**xploit-Verify · **W**orktree-Patch) is an open-source, local-first autonomous security auditor and patcher (8th-semester capstone).

## 1. Problem & Guarantees
AI-assisted apps commonly ship leaked secrets, IDOR/broken access control, exposed admin routes, injection flaws (SQLi/XSS/traversal/SSRF), and slopsquatted/vulnerable packages. Static scanners flood developers with false positives; naive single-prompt LLM reviewers hallucinate bugs and produce breaking or colliding patches.

Guarantees:
1. Free deterministic checks run before any code executes or LLM is called.
2. Independent fresh-context Verifiers reproduce exploits live in a zero-internet sandbox (no self-grading).
3. Every automated fix passes a sandboxed 3-Way Gate: builds, exploit blocked, normal UX intact.
4. Unbootable targets degrade honestly to `Code-Only` (`SECURITY_ACTION_REQUIRED.md` only; zero AI PRs).

## 2. User Flow
1. Select local repo path or GitHub URL → REW.ai pins an immutable commit SHA (working tree untouched).
2. Deterministic pre-checks run; Tier 1 supply-chain failure halts immediately. Otherwise sandbox prepares; HITL #1 collects synthetic-only setup values (`rew_dummy_*`) or opts into `Code-Only`.
3. Dashboard streams live Discovery probes and fresh-eyes Verifier exploit reproduction.
4. Fixers return diff-only patches; Host Diff Guard + 3-Way Gate + 1-by-1 Merge Queue verify cumulatively.
5. HITL #2/#3 reviews findings, replayable oracles, diffs, and `SECURITY_ACTION_REQUIRED.md`, then delivers to `rew/fixes-<run-id>` or GitHub PR(s) with `.rew/oracles/`.

## 3. Modes & Onboarding Tiers

### 3.1 Agent Execution Modes (`AgentRuntime`)
- **Mode A — Direct-API Harness (untrusted-safe, benchmark mode):** Rust `LlmProvider` (OpenAI, Anthropic, Gemini, OpenAI-compatible); zero host shell, strict per-role tool schemas, exact token accounting.
- **Mode B — ACP Adapter (BYOS/BYO-Key):** Drives `agy acp`, `claude-agent-acp`, `codex-acp` over JSON-RPC 2.0 `stdio` with host-side `rmcp` MCP tools and role-scoped permission callbacks.
  - *Containerized ACP (post-MVP):* runs CLI in container with stripped workspace + auth proxy egress only (untrusted-safe).
  - *Local ACP (MVP):* trusted/self-authored repos only; explicit user consent; denies `terminal/*` and unauthorized `fs/write*`.

### 3.2 Onboarding Tiers
- **Tier 1 — Zero-Net Templates (MVP JS/TS; Python post-MVP):** full registry/`OSV`/specifier gate, host offline mirror, zero-net build & runtime.
- **Tier 2 — Escape Hatch (post-MVP, any stack):** 5-field Runner Contract (`build_cmd`, `start_cmd`, `test_cmd`, `healthcheck_url`, `seed_and_reset_cmd`). *2A:* user pre-built image; *2B:* opt-in isolated build for user-owned repos. Rejects host mounts, `privileged: true`, host networking, Docker socket mounts.
- **Tier 3 — `Code-Only` Fallback (any stack):** static scanners + static LLM review → `SECURITY_ACTION_REQUIRED.md` only, zero AI PRs.

### 3.3 Trust Matrix
| Mode / Tier | Untrusted-Safe | Supply-Chain Stop | Zero-Net Build | Zero-Net Run | AI PRs |
| --- | :---: | :---: | :---: | :---: | :---: |
| Mode A + Tier 1 | Yes | Full | Yes | Yes | Yes |
| Mode A + Tier 2A | Moderate | Partial | N/A | Yes | Yes |
| Mode A + Tier 2B | Own repos | Partial | 1-time isolated | Yes | Yes |
| Mode B (ACP) | Container: Yes · Local: own repos | Same as Tier | Same as Tier | Yes | Yes |
| Tier 3 (`Code-Only`) | Yes | Static | N/A | N/A | No |

## 4. Architecture & Invariants

```mermaid
flowchart TD
    subgraph Z1["Zone 1 · Host Orchestrator & Dashboard"]
        PIN["1. Pin SHA & Strip"] --> DET["2. Gitleaks/Semgrep/OSV/Registry"]
        DET -- "Tier 1 fail" --> STOP["Hard Stop Report"]
        DET -- "Pass" --> MIR["Host Offline Mirror"]
        CTRL["Dedup · Budgets · Diff Guard · 1-by-1 Merge Queue · PR/Branch"]
    end
    subgraph Z2["Zone 2 · Zero-Internet Sandbox (.git-stripped, no host mounts)"]
        BUILD["3. Offline Build & Snapshot"] --> SNAP["Immutable Image + DB Reset"]
        PROBE["Isolated rew-oracle Runner"] <--> SNAP
        GATE["3-Way Gate"] <--> SNAP
    end
    subgraph Z3["Zone 3 · AgentRuntime (Mode A / Mode B ACP+MCP)"]
        ORCH["4. Profiler + Discovery"] --> VER["5. Fresh-Eyes Verifiers"]
        CFIX["6A. Code Fixers (diff-only)"]
    end
    DEP["6B. Deterministic CVE Upgrade"]
    CO["Tier 3 Code-Only -> SECURITY_ACTION_REQUIRED.md"]
    MIR --> BUILD
    BUILD -- "Boot fail" --> CO
    BUILD -- "OK" --> SNAP --> ORCH --> CTRL --> VER
    VER <--> PROBE
    VER -- "Verified + Oracle" --> CTRL
    CTRL --> CFIX --> CTRL
    CTRL --> DEP --> CTRL
    CTRL -- "Diff Guard OK" --> GATE --> CTRL
    CTRL -- "Merged + Approved" --> OUT["rew/fixes-<run-id> / GitHub PR + .rew/oracles/"]
```

### Non-Negotiable Invariants
1. **Zero untrusted code on host/network (Tier 1):** host fetches verified tarballs/wheels only (`git+`, raw URLs, custom registries, non-binary `sdist`s hard-stopped); install/build/test run zero-internet.
2. **Zero LLM-authored code on host:** probes/oracles are declarative specs run by `rew-oracle` inside an isolated zero-net runner container.
3. **Zero `.git`/agent-config exposure:** snapshots strip `.git`, `.env*`, `.claude/`, `CLAUDE.md`, `.cursor*`, `.codex/`, `.mcp.json`; working tree untouched.
4. **Static Diff Guard:** Code Fixer diffs editing existing tests, build/runner configs, or manifests are deterministically rejected.
5. **Secret isolation:** `Gitleaks` files/literals excluded & scrubbed from prompts/logs/SQLite/PRs; Setup accepts `rew_dummy_*` only; `.rew/oracles/` uses `$REW_*` symbols only.
6. **Fresh DB state per check:** mutating checks reset DB via the 3-level hierarchy.
7. **Deterministic merge/PR authority:** no LLM holds GitHub tokens; host 1-by-1 Merge Queue integrates sequentially.

## 5. Tech Stack
| Layer | Choice |
| --- | --- |
| Engine / CLI | Rust (Edition 2024, `tokio`) workspace: `rew-core`, `rew-sandbox`, `rew-agents`, `rew-oracle`, `rew-server`, `rew-cli` |
| Daemon / UI | `axum` + `tower-http` + WS JSON-RPC + SSE + `rust-embed` serving React 19 + Vite + Radix + Tailwind + Jotai + TanStack Query + Shiki on `127.0.0.1` |
| Agents | `agent-client-protocol` + `rmcp` + thin `reqwest`/`serde`/`schemars` `LlmProvider` |
| Sandbox | Docker Engine (`bollard` + `tar`, zero host mounts, `--cap-drop=ALL`, `max_sandboxes = 1–2`) |
| Tools / Storage | `gitleaks`, `semgrep`, `osv-scanner`, `git`, `octocrab`, bundled SQLite (`sqlx`), standalone `rew-oracle` binary |

## 6. Pipeline Mechanics
- **Stages 1–3:** Commit pin & strip → deterministic scans + Tier 1 hard stop / Tier 2 CVE flag + offline mirror → zero-net build/seed snapshot or `Code-Only` fallback.
- **Stage 4 (Discovery):** Hybrid profiler (file tree + `Semgrep` + OpenAPI + auth-middleware pre-pass) dispatches `N` bounded read-only Discovery agents; host dedups by `(file/route, CWE)` and queues `Critical` → `High` → `Medium`.
- **Stage 5 (Verifiers & 4 Oracle Classes):** Clean-context Verifiers reproduce findings on fresh DB and freeze symbolic specs (fresh re-auth, semantic subset assertions):

| Class | Exploit Assertion (post-fix blocked) | Normal Assertion (post-fix pass) |
| --- | --- | --- |
| AuthZ / IDOR | `A->B`, `B->A`, `Anon` return `401\|403\|404` | `A->A`, `B->B` return `2xx` subset |
| AuthN / Admin | `User A`, `Anon` return `401\|403\|404` | `Admin` returns `2xx` |
| Injection | No data leak, file read, SSRF, or XSS* | Benign input returns `2xx`, no `5xx` |
| Static / Supply | `Semgrep` / `OSV` / header clean | Build & smoke checks pass |

*\*SPA/DOM XSS requires post-MVP isolated zero-net Playwright runner.*

- **Stage 6 (Remediation):** *6A Code Fixers:* overlapping files sequential in one cluster, disjoint parallel; diff-only, Diff Guard + 3-Way Gate (<=3 retries), failures → `SECURITY_ACTION_REQUIRED.md`. *6B Dependency Track:* deterministic Tier 2 `OSV` safe bump → mirror → rebuild → smoke test.
- **Stage 7 (Merge Queue):** Apply 1-by-1 on isolated worktree branch, run build + tests + all cumulative oracles + `Semgrep`/`Gitleaks`; revert + 1 rebase retry on regression; deliver via user-approved local branch or GitHub PRs.
- **DB Reset Levels:** (1) SQLite file copy to tmpfs (~10 ms, MVP); (2) clean-stopped DB layer (~1–3 s, post-MVP); (3) `reset_cmd` fallback (Tier 2).

## 7. Known Limits & Scope
- **Out-of-scope MVP bugs:** race conditions/TOCTOU, crypto proofs, native/binary exploits, unmocked external SaaS/distributed logic.
- **Capstone MVP (`v0.1`–`v0.4`):** Mode A + Local Mode B ACP, Tier 1 JS/TS + Tier 3 `Code-Only`, Level 1 reset, full 7-stage pipeline, embedded React UI, 2×2 Mode A benchmark suite.
- **Post-MVP (`v0.5`–`v1.0`):** Containerized ACP, Tier 1 Python, Tier 2A/2B Escape Hatch, Level 2/3 resets, Playwright DOM-XSS, remote sandbox trait, crash resume, template SDK, optional Tauri v2 shell.
- **Excluded:** LLM Merger Agent, `Code-Only` AI PRs, multi-tenant SaaS.

## 8. Evaluation Plan (Mode A Only)
- **Targets:** (1) freshly built uncontaminated JS/TS+SQLite app (~10 flaws across 4 classes + overlapping-file pair + secret + Tier 2 CVE); (2) scoped OWASP Juice Shop subset.
- **Baselines:** deterministic only (`Gitleaks + Semgrep + OSV`); single-agent LLM (no Verifier/3-Way Gate).
- **Metrics:** precision & recall, clean patch/merge-queue rate, functional regression rate, wall-clock & tokens per verified fix.
