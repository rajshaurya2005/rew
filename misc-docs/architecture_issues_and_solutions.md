# REW.ai — Architecture Issues & Proposed Solutions (v1 → v2 Proposal)

> **Superseded Working Doc:** Reviewed and consolidated into the canonical specification at [PRODUCT.md](../PRODUCT.md).

> **Baseline:** v1 architecture documented in [project_idea_overview.md](project_idea_overview.md) and [rew_presentation_001.html](rew_presentation_001.html) (methodology rating: **74/100**).
> **Scope Rule:** Stack-agnostic per [AGENTS.md](../AGENTS.md). Unchosen languages, frameworks, LLM providers, container runtimes, DBs, UI, and deployment targets remain `TBD`.

---

## 1. Identified Issues & Proposed Solutions

### Issue 1: Zero-Internet Sandbox vs. Dependency Install & Arbitrary Repo Auto-Boot
- **Problem:**
  1. A zero-internet container cannot run `npm install`/`pip install` or pull base images.
  2. Arbitrary GitHub repos fail unassisted auto-boot ~40–75% of the time (missing `.env`, multi-service DBs/caches, external SaaS auth such as OAuth/hosted auth providers).
  3. Generic `User A` / `User B` database seeding breaks across arbitrary schemas/ORMs. High fallback rates to `Code-Only` collapse REW.ai's live exploit-verification value proposition.
- **Proposed Solution:**
  - **Two-Phase Sandbox Lifecycle:**
    - *Phase A — Build/Install (egress-allowlisted):* Runs only after Stage 2 supply-chain pass. Network strictly restricted to official package/base-image registries or a local artifact cache; zero host FS mounts, zero secrets; disable unsafe install hooks where supported. Outputs an immutable runnable snapshot/image.
    - *Phase B — Runtime/Exploit (zero-internet):* Boots the immutable snapshot with **zero external egress**, ephemeral local DB sidecars (only if declared), and an internal probe bus reachable solely by REW.ai test harnesses.
  - **MVP Boot Contract & Self-Seeding:** Scope initial live mode to 1–2 ecosystems (npm/PyPI web apps; framework `TBD`) with a standard boot manifest and auto-generated dummy `.env` from `.env.example`. Seed `User A` and `User B` via the app's own signup/auth endpoints rather than raw DB manipulation; immediately degrade to honest `Code-Only` if external SaaS dependencies block boot.

### Issue 2: Supply-Chain Hard Stop — Slopsquatting Blind Spot & CVE False-Stop Trap
- **Problem:**
  1. `OSV` tracks known CVEs and retroactively flagged malware (`MAL-*`); newly registered slopsquatted packages exist legally on npm/PyPI with zero OSV records.
  2. Hard-stopping execution on *any* OSV CVE aborts most real repositories—including benchmark target **OWASP Juice Shop**.
- **Proposed Solution — 3-Tier Pre-Install Supply-Chain Policy:**
  - **Tier 1 (Hard Stop — Never Execute):** Package missing from npm/PyPI registry, `OSV MAL-*` malware match, suspicious install lifecycle scripts (remote fetch/shell exec/env exfil), or slopsquatting risk signals (registry age `<30d` + low download count + missing repository provenance + typosquat/conflation score).
  - **Tier 2 (Flag & Continue in Sealed Sandbox):** Known non-malware `OSV` CVEs. Emit directly into the vulnerability report for dependency-upgrade Fixers without halting execution.
  - **Tier 3 (Pass):** Established, clean packages.

### Issue 3: Cross-Slice Blind Spots in `N`-Agent Discovery
- **Problem:** Partitioning a repo into `N` isolated slices by folder or LOC prevents context rot, but blinds agents to multi-hop vulnerabilities spanning frontend → router → auth middleware → controller → DB layer.
- **Proposed Solution — Vertical Attack-Surface Slicing:**
  - Stage 2 Profiler generates a compact **Route-to-Sink Map** (routes, middleware chain, handlers, DB/auth modules, plus `Semgrep`/`Gitleaks` hits).
  - Lead Orchestrator partitions by **vertical functional slice** (e.g., Auth/Session, User CRUD, Admin/Config) and injects a concise shared summary of auth middleware & role rules into every relevant slice.
  - Add 1 dedicated **Cross-Cutting Audit** pass specifically covering shared auth, RBAC, and config boundaries.

### Issue 4: Weak Regression Oracle & `Code-Only` Mode Loophole
- **Problem:**
  1. Vibe-coded apps rarely include unit/integration tests; 1 paired happy-path request per route misses side effects, error-handling regressions, and broken UI states.
  2. In `Code-Only` mode, the 3-way gate cannot execute live PoCs, reintroducing unverified LLM static reasoning and hallucinated patches.
- **Proposed Solution:**
  - **Live Mode — 3-Point Route Behavior Tuple:** Verifiers record baseline assertions before patching: (a) authorized happy path (`User A` → `2xx` + expected response structure), (b) cross-user boundary (`User B` → `401`/`403` post-fix), (c) unauthenticated boundary (`Anon` → `401`/`302` post-fix), plus semantic check for soft-200 error pages, build, and existing tests.
  - **Code-Only Mode — Strict Downgrade Cap:** Require explicit `source → sink` call-chain evidence (`file:line`). `Code-Only` findings **never** open "Verified PRs"—they emit either `Draft PR (Code-Only · Unverified)` for bounded deterministic fixes (passing build + `Semgrep` re-check) or escalate to `SECURITY_ACTION_REQUIRED.md`.

### Issue 5: Prompt Injection via Untrusted Repos & Live Responses
- **Problem:** Repo code, comments, READMEs, and live HTTP responses are attacker-controlled text ingested by tool/MCP-equipped agents (Orchestrator, Discovery, Verifier, Fixer, Merger). No isolation or defense exists in v1.
- **Proposed Solution — Privilege Separation & Deterministic Host Gatekeeping:**
  - **Per-role least privilege:** Discovery & Verifier agents get read-only repo + sandbox-only probes (no file writes, no GitHub PR API, no host shell). Fixers get write access strictly inside their assigned Git worktree (no GitHub PR API, no network).
  - **Tamper-proof 3-Way Gate:** Freeze Verifier PoC and Route Behavior Tuple scripts as **read-only** outside the Fixer's writable path. A **deterministic host controller** (not an LLM) executes the 3-way gate, verifies exit codes, and invokes GitHub PR creation.
  - **Typed stage contracts:** Delimit untrusted repo/HTTP text as data and enforce strict structured schemas between stages.

### Issue 6: Token, Compute & Latency Blowup (+ Optional System One Triage Layer)
- **Problem:** Multi-wave System Two reasoning agents (`Orchestrator` + `N` Discoverers + fresh Verifiers + parallel Fixers with ≤3 retries and sandbox rebuilds + Merger re-verification) create unbounded cost and latency.
- **Proposed Solution — 3-Tier Cost Cascade & Resource Caps:**
  - **Cascade:** `Deterministic ($0) → Optional Pluggable System One DecisionGate (fast/cheap calibrated probabilities) → System Two Reasoning Agents`.
  - **Pluggable `DecisionGate` (e.g., TypeSafe Jev or local classifier, `TBD`):** Non-generative atomic `Noul`/`Choice`/`Score` judgments evaluated in parallel with truth-table decisions in code (middle unsettled band `0.3–0.7` always escalates to System Two; secrets redacted via `Gitleaks` before any external call):
    - *Stage 2 → 4:* Filter `Semgrep`/`Gitleaks` test-fixture noise; route routes by sensitivity.
    - *Stage 4 → 5:* Pre-Verifier citation match (`cited file:line` vs. claim), non-code routing straight to `SECURITY_ACTION_REQUIRED.md`, priority ranking.
    - *Stage 5 & 6:* Non-agentic prompt-injection screening on untrusted text + soft-200 error detection on normal-UX checks.
    - *Stage 2:* Slopsquatting / install-script suspicion scoring combined with deterministic metadata rules.
  - **Hard Caps & Reuse:** Pre-Verifier deterministic deduplication by `(file/route, CWE)`; severity-first queue (`Critical`/`High` first); hard budgets for max `N`, tokens/run, wall-clock time, and concurrent sandboxes; reuse Phase A immutable snapshots across worktrees (rebuild diff layer only).

### Issue 7: Benchmark Contamination & Missing Baselines
- **Problem:** OWASP Juice Shop is heavily memorized in LLM pretraining weights (inflating recall/patch scores); a 5-bug self-authored app is too small; current 4 metrics omit false negatives, functional regressions, merge-conflict outcomes, and baseline comparisons.
- **Proposed Solution — 3-Target + Ablation Benchmark:**
  - **Targets:** (1) OWASP Juice Shop (comparability), (2) Expanded Seeded Vibe-Coded App (~10–15 flaws including multi-file auth/IDOR, deliberate overlapping-file conflict pair for Merger testing, secret rotation, slopsquatted package), (3) **Uncontaminated Holdout** (freshly built or structurally mutated/renamed private repo absent from pretraining).
  - **Baselines:** Compare against (a) `Gitleaks + Semgrep + OSV` only, (b) single-prompt LLM reviewer, (c) REW without Stage 5 Verifiers (ablation).
  - **Metrics:** Precision & Recall (false-negative tracking), Functional Regression Rate, Merge-Conflict Resolution Rate, Wall-Clock Time, and Cost/Tokens per Verified Fix.

### Issue 8: Repo Hygiene (Broken Relative Links)
- **Problem:** [README.md](../README.md), [AGENTS.md](../AGENTS.md), and [SECURITY.md](../SECURITY.md) link to `project_idea_overview.md` and `rew_presentation.html` at repo root instead of `misc-docs/`.
- **Proposed Solution:** Update links to `misc-docs/...` (or move files back to root) and enforce markdown link verification in CI/PR checklist.

---

## 2. Proposed v2 Invariant Delta

| Stage / Area | v1 Baseline | Proposed v2 |
| --- | --- | --- |
| Stage 2 Supply Chain | Binary hard stop on any fake/unsafe pkg | 3-tier: Hard stop (fake/malware/slopsquat) vs. Flag (known OSV CVEs) |
| Stage 3 Sandbox | Single zero-net container + arbitrary boot | Two-phase (allowlisted build snapshot → zero-net runtime) + MVP contract + app-signup seeding |
| Stage 4 Discovery | Generic profile slicing into `N` agents | Vertical route-to-sink slices + shared auth summary + cross-cutting pass |
| Triage / Guardrails | None between deterministic & System Two | Optional pluggable System One `DecisionGate` (truth tables in code; `0.3–0.7` escalates) |
| Stage 5 Verification | 1 paired normal-user check; loose Code-Only | 3-point Route Behavior Tuple; Code-Only capped at Draft PR / Action Checklist |
| Stage 6–7 Fix/Merge | Agent-driven gate & PR flow | Frozen read-only PoC tests; deterministic host 3-way gate & PR trigger; per-role least privilege |
| Evaluation | Juice Shop + 5-bug app, 4 metrics | + Uncontaminated holdout, 3 baseline ablations, recall/regression/conflict/cost metrics |
