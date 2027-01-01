# REW.ai — Hardened Architecture (v2)

> **Superseded Intermediate Architecture:** Expanded with local-first UI, BYO-Agent trust boundaries, and 3-tier onboarding into the canonical specification at [PRODUCT.md](../PRODUCT.md).

> **Status:** Architecture specification post adversarial review (see [architecture_issues_and_solutions.md](architecture_issues_and_solutions.md)).
> **Stack Policy:** Implementation language, frameworks, LLM provider/API, orchestration SDK, container runtime, database, UI, and deployment target remain `TBD` per [AGENTS.md](../AGENTS.md).
> **Core Principle:** **Zero untrusted repo code or LLM-authored scripts ever run on the host or with live network egress. Deterministic host control gates every transition.**

---

## 1. End-to-End Architecture & Trust Boundaries

```mermaid
flowchart TD
    subgraph Z1["TRUST ZONE 1 · Trusted Host Controller (Zero Repo Code Executed)"]
        REPO["1. GitHub Repo Fetch (Read-Only Clone)"]
        DET["2. Deterministic Pre-Checks (0 AI Tokens): Gitleaks · Semgrep · OSV · Registry Check"]
        G_SC{"Tier 1 Fail? Missing Pkg · OSV MAL-* · Disallowed Specifier"}
        STOP["HARD STOP: Abort Execution · Emit Urgent Supply-Chain Report"]
        MIRROR["Host Network-Only Fetcher (Official Registries Only → Read-Only Offline Mirror)"]
        CTRL["Deterministic Host Controller: Budgets · Dedup · Diff Guard · Merge Queue · GitHub PR API"]
    end

    subgraph Z2["TRUST ZONE 2 · Zero-Internet Sealed Sandbox (.git-Stripped · Zero Host Mounts)"]
        BUILD["3. Offline Build & Immutable Base Snapshot (Zero Internet)"]
        G_BOOT{"Matches MVP Target & Seed Contract + Clean Boot?"}
        SNAP["Immutable Runtime Snapshot + Seeded Ephemeral DB (Admin · User A · User B · Resources)"]
        PROBE["Isolated PoC / Oracle Runner (Declarative Spec or Sealed Runner Container)"]
        GATE["Host-Orchestrated Sandboxed 3-Way Gate (Fresh CoW DB Reset Per Check)"]
    end

    subgraph Z3["TRUST ZONE 3 · Scoped LLM Agents (Least Privilege · No PR API · No Host Shell)"]
        ORCH["4. Lead Orchestrator: Auth-Middleware Pre-Pass + Hybrid Slice Plan"]
        DISC["N Scoped Discovery Agents (Read-Only Code + Live Sandbox Probe)"]
        VER["5. Fresh-Eyes Verifier Wave (Clean Context · Fresh DB Reset · 4 Oracle Templates)"]
        CFIX["6A. Code Fixer Agents (File-Clustered · Diff-Only Output · Manifests Read-Only)"]
    end

    DEP["6B. Deterministic Dependency Upgrade Track (Tier 2 OSV CVEs: Version Bump → Mirror Fetch → Rebuild → Smoke Test)"]
    CODEONLY["Honest Code-Only Mode (Zero AI PRs · Evidence → SECURITY_ACTION_REQUIRED.md)"]
    QUEUE["7. Deterministic 1-by-1 Merge Queue (Apply → Cumulative Suite → Commit or Revert/Escalate)"]
    OUT_PR["Verified GitHub PRs + Permanent Regression Oracles"]
    OUT_ACT["SECURITY_ACTION_REQUIRED.md (Secrets · Unresolved · Code-Only Findings)"]

    REPO --> DET --> G_SC
    G_SC -- "Yes" --> STOP
    G_SC -- "No (Tier 2 CVEs Logged)" --> MIRROR
    MIRROR --> BUILD --> G_BOOT

    G_BOOT -- "No" --> CODEONLY --> OUT_ACT
    G_BOOT -- "Yes" --> SNAP --> ORCH

    ORCH --> DISC --> CTRL
    CTRL -- "Dedup + Severity Queue + Caps" --> VER
    VER <--> PROBE
    PROBE <--> SNAP

    VER -- "Unreproducible / Noise" --> DROP["Dropped"]
    VER -- "Verified Live + Frozen Oracle" --> CTRL

    CTRL -- "Code Flaws" --> CFIX
    CTRL -- "Tier 2 OSV CVEs" --> DEP
    CFIX -- "Validated Text Diff Only" --> GATE
    GATE <--> SNAP
    GATE -- "Fail (<=3 Retries)" --> CFIX
    GATE -- "Failed 3x / Non-Code" --> OUT_ACT
    GATE -- "Pass" --> QUEUE
    DEP -- "Pass" --> QUEUE

    QUEUE -- "Cumulative Verification Passes" --> OUT_PR
    QUEUE -- "Interaction Failure (Revert + 1 Rebase Retry Fails)" --> OUT_ACT
```

---

## 2. Deterministic Merge Queue & Per-Check State Isolation

```mermaid
sequenceDiagram
    participant HC as Host Controller
    participant F1 as Fixer Cluster A (Shared Auth Files)
    participant F2 as Fixer B (Disjoint Route)
    participant SB as Zero-Net Sandbox (Fresh CoW DB Reset)
    participant MQ as Integration Branch (Host Git Worktree)
    participant GH as GitHub PR API

    Note over HC: Cluster findings by touched files:<br/>overlapping fixes run sequentially; disjoint fixes run in parallel.

    par Isolated Diff Generation (No .git Mounted)
        F1->>HC: Text diff (auth middleware + admin guard)
    and
        F2->>HC: Text diff (orders IDOR handler)
    end

    HC->>HC: Static Diff Guard (reject test/build/manifest edits)

    loop For Each Verified Patch (1-by-1 Merge Queue)
        HC->>MQ: Apply candidate diff to clean integration worktree
        HC->>SB: Strip .git + overlay integration tree onto Base Snapshot
        HC->>SB: Reset ephemeral DB to clean seeded state
        HC->>SB: Run build + existing tests + ALL cumulative frozen oracles + Semgrep/Gitleaks
        alt All Checks Pass
            SB-->>HC: Exit 0 (Verified)
            HC->>MQ: Commit patch to integration branch
        else Semantic Conflict / Regression
            SB-->>HC: Non-zero exit + failure trace
            HC->>MQ: Revert candidate patch
            HC->>F2: Optional 1x rebase retry against updated integration base
            Note over HC: If retry fails -> log to SECURITY_ACTION_REQUIRED.md
        end
    end

    HC->>GH: Open Verified PR(s) + Permanent Oracle Tests + Action Checklist
```

---

## 3. Non-Negotiable Security & Architecture Invariants

| # | Invariant | Mechanism |
| :-: | --- | --- |
| 1 | **Zero repo code on host or with network** | Trusted host fetcher resolves lockfiles/manifests against official registries only (rejecting `git+`, raw URLs, custom registries, non-binary Python `sdist`s) into a read-only offline mirror. All install, build, and test execution runs strictly inside the zero-internet sandbox. |
| 2 | **Zero LLM-authored code on host** | Verifier exploits and behavior checks are declarative specs (typed HTTP requests + assertions executed by a fixed trusted runner) or run inside a separate zero-internet, secret-free runner container networked solely to the app's HTTP port. |
| 3 | **Zero `.git` exposure to agents/sandboxes** | Host manages Git worktrees exclusively. Sandboxes and Fixers receive `.git`-stripped file snapshots and return validated text diffs. Host deterministically rejects Fixer diffs modifying existing tests, build/test runner configs, or (for code Fixers) dependency manifests. |
| 4 | **Per-check ephemeral state reset** | Every Verifier confirmation and every 3-way gate evaluation resets the sandbox DB/app state from an immutable seeded snapshot (CoW or fresh container) so destructive exploits (`DELETE`, stored XSS, password resets, lockouts) never corrupt adjacent checks. |
| 5 | **No secret leakage to models** | `Gitleaks`-flagged files, `.env` files, and private keys stay 100% deterministic—never sent to external LLM APIs—and route directly to `SECURITY_ACTION_REQUIRED.md`. |
| 6 | **No LLM PRs in `Code-Only` mode** | If the app fails the MVP Target/Seed Contract or fails to boot, REW.ai runs honest `Code-Only` analysis and writes `file:line` findings strictly to `SECURITY_ACTION_REQUIRED.md`. Automated AI PRs require live verification. |
| 7 | **Deterministic merge & PR authority** | No LLM holds GitHub PR tokens or unrestricted merge authority. The host controller enforces the 1-by-1 merge queue, cumulative verification, and PR creation. |

---

## 4. Hardened 7-Stage Pipeline

### Stage 1: Connect GitHub Repo
- Host controller clones target repo read-only. GitHub PR token remains strictly inside Trust Zone 1 (never passed to agents or sandboxes).

### Stage 2: Deterministic Pre-Checks & Tiered Supply-Chain Gate (`0` AI Tokens)
- **`Gitleaks`:** Scans source and Git history; flags secrets for `SECURITY_ACTION_REQUIRED.md` and marks files excluded from LLM prompts.
- **`Semgrep`:** Fast static pattern scan producing candidate sinks/locations.
- **2-Tier Deterministic Supply-Chain Gate (`OSV` + npm/PyPI registry):**
  - **Tier 1 — Hard Stop (Abort Execution):** Package missing in official registry, `OSV MAL-*` malware match, or disallowed dependency specifier (`git+`, raw URL, custom `.npmrc`/`pip.conf` registry override, non-binary `sdist`).
  - **Tier 2 — Flag (Proceed):** Known non-malware `OSV` CVEs. Logged directly to Stage 6B (Deterministic Dependency Upgrade Track) without blocking execution.
- **Host Network-Only Fetcher:** Resolves approved manifests/lockfiles into a read-only offline mirror cache without executing any repo code.

### Stage 3: Offline Build, MVP Contract & Seeded Runtime Sandbox (Zero Internet)
- **Offline Build:** Installs from the read-only offline mirror and builds an immutable base snapshot inside a zero-internet container (`.git`-stripped, zero host mounts).
- **MVP Target & Seed Contract:** Live mode targets repos matching a defined boot + seed contract (1–2 initial ecosystems, e.g., npm/PyPI web apps — specific runtime `TBD`, with reproducible seeded fixtures: `Admin`, `User A`, `User B`, plus sample owned records; public signup used only as narrow fallback for stateless self-service flows).
- **Honest Fallback:** Repos failing build, boot, or seed contract degrade cleanly to **`Code-Only` Mode** (findings labeled *"Code-Only — Not Live-Verified"*; zero AI PRs).

### Stage 4: Hybrid Profiling, Lead Orchestrator & `N` Scoped Discovery Agents
- **Honest Hybrid Profiling:** Combines repo file tree + `Semgrep` hits + runtime route/OpenAPI introspection (from the booted sandbox) + 1 lightweight Orchestrator pre-pass identifying global auth/middleware/config files.
- **Anti-Context-Rot Slicing:** Orchestrator dispatches `N` read-only Discovery Agents (bounded by `max_N` and token/time budgets) over functional slices, injecting the shared auth-middleware summary into each slice so cross-file auth chains remain visible.
- **Pre-Verifier Host Gate:** Host controller deterministically deduplicates the Suspect Sheet by `(file/route, CWE)`, orders by severity (`Critical` → `High` → `Medium`), and enforces per-run caps.

### Stage 5: Fresh-Eyes Verifier Wave & 4 Verification Oracle Templates
- Separate fresh-context Verifier Agents independently reproduce each suspect finding against a **freshly reset seeded sandbox snapshot** via the isolated PoC runner.
- Unreproducible claims and hallucinations are dropped.
- Every confirmed live vulnerability must record a **typed Verification Oracle** (re-authenticating fresh per run; checking semantic subset invariants rather than brittle full-body equality):

| Vulnerability Class | Exploit Assertion (Must Fail Post-Fix) | Normal-Behavior Assertion (Must Pass Post-Fix) |
| --- | --- | --- |
| **AuthZ / IDOR** | `User A → User B` and `User B → User A` return `401\|403\|404` | Symmetric `User A → A` (`2xx`) and `User B → B` (`2xx`) + required fields intact; `Anon → 401\|403\|404` |
| **AuthN / Exposed Admin** | `User A` and `Anon` accessing admin route return `401\|403\|404` | `Admin` user accesses admin route (`2xx`) + expected domain state |
| **Injection / Input** (SQLi, XSS, Traversal, SSRF) | Exploit payload yields no unauthorized rows, script execution, file read, or internal fetch | Benign input succeeds (`2xx` + expected response data, no `5xx`) |
| **Static / Supply-Chain** (Secrets, CVEs, Config) | Deterministic scanner (`Semgrep`/`OSV`/header check) returns clean | App builds and baseline smoke checks pass |

### Stage 6: Dual-Track Remediation (Code Fixers vs. Dependency Upgrades)
- **Track 6A — Code Fixer Agents (Zero-Internet, Diff-Only):**
  - Findings sharing overlapping files (e.g., auth middleware) are **clustered sequentially**; only disjoint handlers run in parallel.
  - Fixers operate on `.git`-stripped workspaces, cannot modify dependency manifests, existing test suites, or build/test configs, and emit text diffs only.
  - **Sandboxed 3-Way Gate (≤3 retries, fresh CoW DB reset per run):**
    1. App builds and existing test suite passes inside zero-internet sandbox.
    2. Frozen vulnerability oracle confirms exploit is blocked.
    3. Frozen normal-behavior oracle confirms legitimate UX works (no hardcoded user-ID bypasses, no `5xx`).
  - Failures after 3 retries roll back cleanly and escalate to `SECURITY_ACTION_REQUIRED.md`.
- **Track 6B — Deterministic Dependency Upgrade Track (Tier 2 OSV CVEs):**
  - Handled separately from zero-net code Fixers: deterministic safe-version bump → host offline mirror fetch → fresh offline sandbox build → baseline smoke/test suite check (no LLM retry loop).

### Stage 7: Deterministic 1-by-1 Merge Queue & Verified PRs
- Host controller integrates passing branches **sequentially** onto a host-managed integration Git worktree:
  1. Apply diff → strip `.git` → overlay onto Base Snapshot → reset ephemeral DB.
  2. Run cumulative verification: build + existing tests + **all previously merged frozen oracles** + `Semgrep`/`Gitleaks`.
  3. **Pass:** Commit to integration branch.
  4. **Fail (textual or semantic interaction):** Revert patch, allow 1 rebase retry against updated integration base; if still failing, escalate to `SECURITY_ACTION_REQUIRED.md`.
- **Deliverables (Host-Triggered Only):**
  - **Verified GitHub PR(s):** Conflict-free diffs, severity/root-cause summary, and frozen oracle specs committed as permanent regression tests.
  - **`SECURITY_ACTION_REQUIRED.md`:** Secret rotation steps, non-code config actions, unresolved (>3×) fixes, and any `Code-Only` findings.

---

## 5. Explicitly Cut / Deferred to Future Work

Cutting high-risk scope keeps REW.ai sound and shippable as an 8th-semester capstone:

| Cut / Deferred Component | Reason for Cut | Replacement in v2 |
| --- | --- | --- |
| **LLM Merger Agent** | Unconstrained privilege over auth/routing files; prompt-injection risk; silent semantic regressions; lacked rollback protocol | File-clustered sequential Fixers + deterministic 1-by-1 Merge Queue with cumulative verification & revert |
| **System One `DecisionGate` (TypeSafe Jev)** | Proprietary cloud API adds dual-vendor data-leak surface, false-negative risk on subtle flaws, and premature optimization for capstone volume | Deterministic dedup + severity queue + hard token/time/concurrency caps (revisit as optional pluggable adapter in Future Work) |
| **Static Route-to-Sink Call-Graph Profiler** | Undecidable statically in dynamic JS/Python apps without building a full custom SAST engine | Hybrid profiling: file tree + `Semgrep` + runtime route introspection + 1-pass Orchestrator auth summary |
| **Arbitrary Repo Auto-Boot & DIY Slopsquatting Engine** | 40–75% arbitrary boot failure rate; scanning 100s of transitive tarballs pre-install is massive scope bloat | Strict MVP Target & Seed Contract + deterministic Tier 1 registry/`OSV MAL-*`/specifier gate |
| **`Code-Only` LLM Draft PRs** | Contradicts core "exploit-verified" guarantee; ships unverified/breaking patches | `Code-Only` outputs `SECURITY_ACTION_REQUIRED.md` only |

---

## 6. Shippable Capstone Evaluation Plan

- **2 Targets:**
  1. **Uncontaminated Seeded Multi-File App (Primary):** Freshly built (absent from LLM pretraining), seeded with ~10 realistic flaws across all 4 oracle classes, including an overlapping-file fix pair (tests Merge Queue), a leaked secret (tests `Gitleaks` + exclusion), and a Tier 2 CVE (tests Track 6B).
  2. **Scoped OWASP Juice Shop Subset (Comparability):** Known open-source benchmark for external comparability (explicitly noting pretraining memorization caveat).
- **2 Baselines (Ablations):**
  1. **Deterministic Tools Only:** `Gitleaks + Semgrep + OSV`.
  2. **Single-Agent LLM Reviewer (No Verifier / No 3-Way Gate):** Measures exact value added by Stage 5 Verifiers, Stage 6 3-Way Gate, and Stage 7 Merge Queue.
- **Core Metrics:**
  - **Precision & Recall** (tracks both false-positive drop and false-negative leakage)
  - **Clean Patch & Merge Queue Rate** (% verified bugs patched & passing cumulative verification)
  - **Functional Regression Rate** (% patches breaking legitimate behavior)
  - **Efficiency:** Wall-clock time and LLM tokens per verified fix
