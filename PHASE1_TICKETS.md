# Phase 1 (`v0.1`) Implementation Plan & Tickets

Executable task breakdown for Phase 1 of [PHASES.md](PHASES.md) (Stages 1–5 · Mode A · Tier 1 JS/TS + Tier 3 `Code-Only` · standalone `rew-oracle`). Grounded in [PRODUCT.md](PRODUCT.md) and [AGENTS.md](AGENTS.md).

---

## 1. Evaluation of `PHASES.md`

### Phase 1 Gaps & Resolved Decisions

| Area | Gap in `PHASES.md` | Decision for `v0.1` Tickets |
| --- | --- | --- |
| **Crate DAG / `rew-oracle` sharing** | `rew-oracle` is listed both as standalone binary and shared schema consumer by Stage 4/5. | Make `rew-oracle` a lightweight leaf crate exporting `rew_oracle::spec` (no `sqlx`/`bollard` deps) + standalone static binary target (`clap` feature-gated or bin-only). |
| **Offline npm install format** | Downloading raw `.tgz` files does not satisfy `npm ci --offline`. | Host mirror builds a valid npm `_cacache`/index or local offline registry archive compatible with `npm ci --offline --ignore-scripts`; verify SHA-512 integrity before packing. |
| **Native npm modules** | `--ignore-scripts` breaks native addons (`sqlite3`, `better-sqlite3`, `esbuild`, `bcrypt`) — critical for Juice Shop in Phase 4. | `v0.1` fixtures use pure-JS or Node 22+ `node:sqlite` (zero native compile). Document native-addon limitation explicitly; return `Code-Only` fallback if offline build fails on native install. |
| **`pnpm-lock.yaml` scope** | Full parity across npm v2/v3 and pnpm v6/v9 lockfiles adds parser risk. | Full `package-lock.json` v2/v3 support required in `v0.1`; `pnpm-lock.yaml` v9 supported for specifier/registry/OSV validation + tarball mirror fetch (best-effort or fail closed to `Code-Only`/Hard Stop on unsupported format). |
| **Stage 4 probe execution** | "Queued sandbox HTTP probes" must not duplicate `rew-oracle` or let host hit untrusted endpoints directly. | Route Discovery probes and Verifier oracles through one `SandboxProbeClient` trait implemented by `rew-sandbox`, executing `rew-oracle` inside an isolated `--internal` runner container. |
| **Runner container arch/packaging** | macOS dev hosts (arm64) vs Linux Docker containers require matching binary arch. | Build `rew-oracle` inside `docker/rew-oracle.Dockerfile` (multi-stage static Linux image matching host Docker arch) rather than copying host macOS binary. |
| **Untrusted `git clone` RCE** | Arg-array `git` alone does not stop hooks, fsmonitor, symlinks, or submodules. | Pass `-c core.hooksPath=/dev/null -c core.fsmonitor=false -c core.symlinks=false --no-recurse-submodules` on clone/fetch; reject escaping symlinks, FIFOs, and `..` in `tar`/snapshot copy. |
| **Secret redaction & repo hygiene** | Raw secret values in `SecretHit` risk leaking via `Debug`/`Serialize`/SQLite/logs; fake secret literals in test fixtures trigger GitHub push protection. | Wrap extracted secrets in non-`Display`, non-`Serialize`, redacted-`Debug` `SecretValue` in `rew-core::types`; construct `gitleaks` fixture secrets dynamically in test setup or split strings. |
| **`Gitleaks` history vs snapshot** | `PRODUCT.md` covers committed secrets in source or Git history, while Stage 1 strips `.git`. | Run `Gitleaks` on pinned snapshot (excluding flagged files + scrubbing literals) AND optionally on local/cloned Git history (emitting masked rotation entries only). |
| **Level 1 SQLite reset safety** | Overwriting a SQLite file while Node holds open fd/WAL causes corruption. | Reset stops app PID, removes `-wal`/`-shm`, copies immutable seeded DB to tmpfs, restarts app, and polls healthcheck (or recreates ephemeral container). |
| **No Setup UI in `v0.1`** | Phase 1 needs synthetic creds/boot metadata without Phase 3 Setup Wizard. | Add TOML target config (`--config`) validated against `Gitleaks`/real-key shapes; accept `rew_dummy_*` synthetic placeholders only. |
| **Missing test fixtures & mocks** | Four Phase 1 exit-criteria fixtures do not exist yet; CI cannot rely on live paid LLM APIs or real malware advisories. | Add `P1-T07` creating synthetic fixtures + mock npm/OSV fixtures; use local mock HTTP servers for CI-deterministic LLM and `OSV MAL-*` tests. |
| **Missing `.gitignore`** | Repo currently has no `.gitignore`. | Add Rust/artifact ignores in `P1-T01`. |

### Phases 2–6 Brief Notes (Non-Blocking for `v0.1`)
- **Phase 2 (`v0.2`):** Explicitly carve Track 6B lockfile/manifest bumps out of the Host Static Diff Guard (which blocks Track 6A Code Fixer edits to manifests/lockfiles).
- **Phase 3 (`v0.3`):** Single phase combining `axum` daemon, React 19 UI, HITL #1–#3, `rmcp`, and 3 external ACP CLIs (`agy`, `claude`, `codex`) has high integration variance; consider internal split (`v0.3a` Daemon+UI+Mode A, `v0.3b` Mode B ACP conformance).
- **Phase 4 (`v0.4`):** OWASP Juice Shop ships `sqlite3` native bindings and legacy CVEs — plan mirror/native-addon handling and Tier 2 CVE expectations before benchmark freeze.
- **Phase 5 (`v0.5`):** Containerized ACP API/auth egress proxy without host `$HOME` exposure is the highest-risk item; prototype independently before coding Tier 2 UI.
- **Phase 6 (`v1.0`):** `SandboxBackend` trait is easy to adopt later; keep `v0.1` Docker-concrete with clean `rew-sandbox` boundaries (no premature remote stub).

---

## 2. Wave Plan & Multi-Agent Orchestration

9 tickets across 4 waves. Peak parallelism: **6 concurrent agents** in Wave 1 (sized for large Neon → Opus 5.5 coding agents).

```mermaid
flowchart TD
    T01["Wave 0 · P1-T01 Workspace, Contracts, Schema & .gitignore"]
    T02["Wave 1 · P1-T02 rew-oracle Engine & Docker Runner"]
    T03["Wave 1 · P1-T03 rew-core Repo, Scrub, DB, Dedup & Reports"]
    T04["Wave 1 · P1-T04 rew-core Stage 2 Scanners & Offline Mirror"]
    T05["Wave 1 · P1-T05 rew-sandbox Docker, Level 1 Reset & Runner"]
    T06["Wave 1 · P1-T06 rew-agents Mode A LLM, Discovery & Verifiers"]
    T07["Wave 1 · P1-T07 Synthetic Fixtures & Mock Tarball/OSV Data"]
    T08["Wave 2 · P1-T08 rew-cli Stage 1–5 Orchestrator & CLI"]
    T09["Wave 3 · P1-T09 E2E Exit-Gate Suite & Hardening"]

    T01 --> T02 & T03 & T04 & T05 & T06 & T07
    T02 & T03 & T04 & T05 & T06 --> T08
    T07 & T08 --> T09
```

| Wave | Tickets | Agents | Gate to Next Wave |
| :---: | --- | :---: | --- |
| **0** | `P1-T01` | 1 | `cargo check --workspace` green; contracts & `0001_init.sql` frozen. |
| **1** | `P1-T02`, `P1-T03`, `P1-T04`, `P1-T05`, `P1-T06`, `P1-T07` | 6 | Each crate's `cargo test -p <crate>` passes; fixtures & mock integrity verified. |
| **2** | `P1-T08` | 1 | `cargo build --workspace` & CLI unit/smoke tests green. |
| **3** | `P1-T09` | 1 | All Phase 1 exit criteria green; zero dangling containers/secrets/tree mutations. |

### GitHub Issues & Wave Enforcement
- **Milestone:** `Phase 1 (v0.1) — Zero-Trust Core` (`#1`)
- **Initial state:** `P1-T01` = `status:ready`; `P1-T02`–`P1-T09` = `status:blocked`.

| Ticket | Issue | Wave | Initial Status |
| --- | :---: | :---: | --- |
| `P1-T01` | [#5](https://github.com/rajshaurya2005/rew/issues/5) | `wave:0` | `status:ready` |
| `P1-T02` | [#6](https://github.com/rajshaurya2005/rew/issues/6) | `wave:1` | `status:blocked` |
| `P1-T03` | [#7](https://github.com/rajshaurya2005/rew/issues/7) | `wave:1` | `status:blocked` |
| `P1-T04` | [#8](https://github.com/rajshaurya2005/rew/issues/8) | `wave:1` | `status:blocked` |
| `P1-T05` | [#9](https://github.com/rajshaurya2005/rew/issues/9) | `wave:1` | `status:blocked` |
| `P1-T06` | [#10](https://github.com/rajshaurya2005/rew/issues/10) | `wave:1` | `status:blocked` |
| `P1-T07` | [#11](https://github.com/rajshaurya2005/rew/issues/11) | `wave:1` | `status:blocked` |
| `P1-T08` | [#12](https://github.com/rajshaurya2005/rew/issues/12) | `wave:2` | `status:blocked` |
| `P1-T09` | [#13](https://github.com/rajshaurya2005/rew/issues/13) | `wave:3` | `status:blocked` |

- **Automated wave labels:** [wave-unlock.yml](.github/workflows/wave-unlock.yml) flips `status:blocked` -> `status:ready` (and comments) only after every open issue in all prior waves closes; reopening an earlier wave re-blocks later waves. Assigning a blocked issue posts a warning comment.
- **PR gate:** [wave-gate.yml](.github/workflows/wave-gate.yml) is a required status check on `main`. Every PR must link `Closes #<n>` / `Fixes #<n>` / `Resolves #<n>`, cannot mix waves in one PR, and fails if any prior-wave ticket is still open (maintainers can apply `skip-wave-gate` for non-ticket maintenance PRs).
- **Merge control:** `allow_auto_merge` is disabled. `main` branch protection requires a PR, passing `wave-gate` (strict up-to-date branch), 1 approving code-owner review ([CODEOWNERS](.github/CODEOWNERS)), stale-review dismissal, and resolved conversations. External contributors/agents cannot approve or merge.

### Parallel Execution Rules
- **Isolation:** Run each Wave 1 agent in its own `git worktree` (branch `p1/<ticket-id>`) with separate `CARGO_TARGET_DIR` (or shared SCCache) to avoid `target/` lock contention.
- **Frozen contracts:** Wave 1 agents MUST NOT edit root `Cargo.toml`, `crates/rew-core/src/{lib,types,ports,error}.rs`, `crates/rew-core/migrations/0001_init.sql`, or `crates/rew-oracle/src/spec.rs`. Flag contract gaps to the coordinator instead of patching ad hoc.
- **Pre-declared deps:** `P1-T01` declares all Phase 1 workspace dependencies upfront so Wave 1 agents do not touch `Cargo.toml`/`Cargo.lock`.
- **Invariants held in `v0.1`:** Invariants 1, 2, 3, 5, 6 actively enforced ([PRODUCT.md §4.2](PRODUCT.md#42-non-negotiable-invariants)); 4 & 7 hold vacuously (zero patches, zero branches/PRs emitted).
- **Zero unrequested scope:** Do not add `rew-server`, UI, Fixers, Diff Guard, Merge Queue, `octocrab` PR creation, ACP/MCP, Python mirror, or Tier 2 Escape Hatch.

---

## 3. Phase 1 Tickets

### `P1-T01` — Workspace Scaffold, Frozen Contracts & SQLite Schema

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 0 | — | `.gitignore`, `rust-toolchain.toml`, `Cargo.toml`, `crates/*/Cargo.toml`, `crates/rew-oracle/src/{lib,spec,main}.rs`, `crates/rew-core/src/{lib,types,ports,error}.rs`, `crates/rew-core/migrations/0001_init.sql`, empty stubs for Wave 1 modules, `crates/{rew-sandbox,rew-agents}/src/lib.rs`, `crates/rew-cli/src/main.rs` | None (blocker) |

**Goal:** Establish the Rust Edition 2024 Cargo workspace and freeze all cross-crate types, traits, dependencies, and SQLite migrations so 6 agents can execute Wave 1 with zero file conflicts.

**Tasks:**
- Create `.gitignore` (`target/`, `.rew-run/`, `*.sqlite*`, `.env*`, `.DS_Store`), `rust-toolchain.toml` (stable supporting Edition 2024), root `Cargo.toml` with workspace lints (`unsafe_code = "forbid"` where practical, `clippy::all`).
- Create 5 crates (omit `rew-server` until Phase 3): `rew-oracle` (leaf), `rew-core` (`deps: rew-oracle`), `rew-sandbox` (`deps: rew-core, rew-oracle`), `rew-agents` (`deps: rew-core, rew-oracle`), `rew-cli` (`deps: rew-core, rew-sandbox, rew-agents, rew-oracle`).
- Declare all Phase 1 dependencies in `[workspace.dependencies]`: `tokio`, `serde`, `serde_json`, `serde_yaml`, `schemars`, `reqwest` (rustls), `clap`, `sqlx` (bundled SQLite + migrate), `bollard`, `tar`, `sha2`, `hex`, `base64`, `toml`, `thiserror`, `anyhow`, `async-trait`, `tracing`, `tracing-subscriber`, `uuid`, `chrono`, `regex`, `walkdir`, `flate2`, `tempfile`, `tokio-util`, `futures-util`, `http`, `wiremock`/`axum` (dev-deps for mock servers).
- Freeze `crates/rew-oracle/src/spec.rs`:
  - `OracleClass` (`AuthzIdor`, `AuthnAdmin`, `Injection`, `Static`), `OracleSpec`, `AuthProfile`, `HttpRequestSpec`, `ProbeRequest`, `ProbeResponse`, `Assertion` (status set, JSON subset/path equality, absent fields, regex absence/presence, header checks, response-time cap), `OracleResult`, `CaseResult`.
  - Strict `$REW_*` placeholder syntax type and validation helper signature (`validate_symbolic_spec`).
- Freeze `crates/rew-core/src/{types,ports,error}.rs`:
  - `SecretValue` wrapper (redacted `Debug`, NO `Display`, NO `Serialize`, `expose_secret()` restricted helper) + `SecretHit` (rule ID, file, line, source `Snapshot|GitHistory`, masked fingerprint, optional `SecretValue`).
  - Core structs: `RunId`, `RunConfig`, `TargetConfig` (commands, `healthcheck_url`, `db_path`, `seed_cmd`, synthetic env map, synthetic accounts `Admin`/`UserA`/`UserB`), `ExecutionMode` (`ApiModeA`), `TierMode` (`Tier1JsTs`, `Tier3CodeOnly`), `RunOutcome`, `SnapshotManifest` (pinned SHA, stripped paths list, excluded files list), `PrecheckReport`, `SupplyChainIssue` (`Tier1HardStop` vs `Tier2Cve`), `MirrorManifest`, `Severity` (`Critical`, `High`, `Medium`), `Suspect`, `Finding`, `VerificationRecord`, `CodeOnlyFinding`, `BudgetLimits`, `BudgetSnapshot`, `LlmUsage`, `EventRecord`.
  - `ports.rs` traits:
    - `SandboxProbeClient` (`probe`, `run_oracle`, `reset_db`, `app_base_url`)
    - `SecretScrubber` (`scrub_text`, `scrub_json`, `is_excluded_path`)
    - `EventSink` (`emit`)
    - `RunStore` (async persistence interface covering run lifecycle, events, precheck hits, suspects, verified findings, oracles, LLM calls, budget totals) — or concrete `SqliteStore` contract stubs.
- Create `crates/rew-core/migrations/0001_init.sql` for tables: `runs`, `events`, `secret_hits`, `supply_chain_issues`, `semgrep_hits`, `suspects`, `verified_findings`, `oracles`, `code_only_findings`, `llm_calls`, `artifacts` (with indexes on `run_id`, `dedup_key`, `severity`).
- Create empty module stubs in `rew-core/src/` declared in `rew-core/src/lib.rs`: `config`, `repo`, `scrub`, `db`, `dedup`, `budget`, `report`, `precheck/mod`, `mirror/mod`.

**Out of Scope:** Business logic inside Wave 1 module stubs, Dockerfiles, fixtures, `rew-server`, `octocrab`.

**Validation & Acceptance Criteria:**
- `cargo check --workspace --all-targets` succeeds cleanly with zero warnings/errors.
- Unit test in `rew-core` confirms `format!("{:?}", SecretValue::new("supersecret"))` never contains `"supersecret"`, and `sqlx` in-memory migration applies `0001_init.sql` cleanly.
- `cargo metadata --no-deps` confirms zero circular deps and `rew-oracle` has zero deps on `sqlx`, `bollard`, or other workspace crates.

---

### `P1-T02` — Standalone `rew-oracle` Binary, 4 Oracle Templates & Runner Dockerfile

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 1 | `P1-T01` | `crates/rew-oracle/src/**` (except breaking changes to `spec.rs`), `crates/rew-oracle/tests/**`, `docker/rew-oracle.Dockerfile` | `P1-T03`, `P1-T04`, `P1-T05`, `P1-T06`, `P1-T07` |

**Goal:** Deliver the standalone `rew-oracle` engine and static Linux runner image executing declarative HTTP specs across all 4 oracle classes with `$REW_*` substitution and semantic subset assertions.

**Tasks:**
- Implement YAML/JSON spec loader + strict validator (`validate_symbolic_spec`):
  - Enforce `$REW_*` env var references for credentials/secrets/tokens/emails; reject hardcoded literal credentials, Bearer tokens, or password-shaped fields in symbolic specs.
  - Validate required fields per `OracleClass` (`AuthzIdor`: `A→B`/`B→A`/`Anon` exploit assertions + `A→A`/`B→B` normal assertions; `AuthnAdmin`: `UserA`/`Anon` exploit blocked + `Admin` normal `2xx`; `Injection`: exploit payload absence/no-error-leak + benign `2xx` no-`5xx`; `Static`: header/status/smoke checks + optional external scanner result assertion field).
- Implement HTTP runner (`reqwest` rustls, no system proxy inheritance, configurable per-request timeout, disabled automatic redirects by default with explicit opt-in, response-body byte cap):
  - Fresh re-authentication per oracle run via declared `AuthProfile` login requests (JSON body / form / header token / cookie jar extraction via JSON pointer or `Set-Cookie`), never reusing stale tokens across checks.
  - Semantic subset matcher: status set membership (e.g. `[401, 403, 404]` anti-enumeration), JSON path subset match (ignores extra benign fields, allows stripped leaked fields), required/forbidden keys, substring/regex presence/absence (with safe timeout/complexity limits or `regex` crate linear-time guarantee), header assertions.
  - Single ad-hoc probe executor (`ProbeRequest` → `ProbeResponse`) for Stage 4 Discovery queued probes with capped body output.
- Implement `clap` CLI subcommands:
  - `rew-oracle validate <path>`
  - `rew-oracle run --spec <file-or-dir> --base-url <url> [--env-prefix REW_] [--json] [--mode exploit|normal|both]` (nonzero exit on failure; deterministic JSON summary stdout).
  - `rew-oracle probe --request-json <path|-> --base-url <url>` (structured JSON `ProbeResponse` stdout).
- Author `docker/rew-oracle.Dockerfile`: multi-stage build compiling `rew-oracle` for container target arch onto minimal `scratch`/`distroless`/Alpine image with non-root user and zero extra shells/curl/network tools.

**Out of Scope:** Docker orchestration (`rew-sandbox`), Playwright DOM-XSS, GitHub/CI workflow authoring.

**Validation & Acceptance Criteria:**
- Integration tests against local `axum` test app covering all 4 oracle classes:
  - AuthZ/IDOR: passes when `A→B`/`B→A` return `403` or `404` and `A→A`/`B→B` return `2xx` subset; fails when `A→B` leaks User B record or `A→A` breaks.
  - AuthN/Admin: verifies `Admin` `2xx` + `Anon`/`UserA` blocked (`401|403|404`).
  - Injection: verifies SQLi canary absent post-fix + benign request `2xx` without `5xx`.
  - Static: verifies required security header + smoke route `2xx`.
- Negative tests: spec containing hardcoded password/Bearer literal fails `validate`; missing `$REW_*` env var fails `run` without leaking env values; oversized response body truncated cleanly; fresh login runs on every `run` invocation (verified via request counter).
- `cargo test -p rew-oracle` and `docker build -f docker/rew-oracle.Dockerfile .` (if Docker available) succeed; verify runner image contains no `curl`/`wget`/host secrets.

---

### `P1-T03` — `rew-core` Stage 1 Pin/Strip, Scrubbing, SQLite Store, Dedup, Budgets & Reporting

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 1 | `P1-T01` | `crates/rew-core/src/{config,repo,scrub,db,dedup,budget,report}.rs`, `crates/rew-core/tests/core_state.rs` | `P1-T02`, `P1-T04`, `P1-T05`, `P1-T06`, `P1-T07` |

**Goal:** Implement Stage 1 commit-pinned repo snapshotting & stripping, secret scrubbing, SQLite persistence, Suspect Sheet deduplication, budget enforcement, `TargetConfig` validation, and report/oracle exporters.

**Tasks:**
- **`repo.rs` (Stage 1 Pin & Strip):**
  - Arg-array `git` invocation (no shell): clone remote URL or resolve local repo path to immutable commit SHA without modifying active branch, index, or working tree (`git rev-parse`, `git archive <sha>` for local repos or hardened clone `-c core.hooksPath=/dev/null -c core.fsmonitor=false -c core.symlinks=false --no-recurse-submodules`).
  - Build stripped workspace snapshot dir & emit `SnapshotManifest`:
    - Strip `.git/`, `.env`, `.env.*` (preserve `.env.example` only if scrubbed/flagged — safer: strip all `.env*` unless explicitly allowlisted synthetic template), `.claude/`, `CLAUDE.md`, `.cursor*`, `.codex/`, `.mcp.json` (case-insensitive check on macOS/Windows).
    - Reject `..` path traversal, FIFOs, device nodes, and symlinks resolving outside snapshot root.
    - Track stripped paths accurately in `SnapshotManifest`.
- **`scrub.rs` (`SecretScrubber` impl):**
  - Ingest `SecretValue` literals from `SecretHit`s + excluded file paths.
  - Redact exact literals, trimmed literals, JSON-escaped, and URL-encoded variants with `[REDACTED:<rule-id>]` across arbitrary text and recursively over `serde_json::Value`.
  - Provide `is_excluded_path(rel_path)` blocking `Gitleaks`-flagged source files from LLM context.
- **`config.rs`:**
  - Parse/validate `TargetConfig` TOML (`build_cmd`, `start_cmd`, `healthcheck_url`, `db_path`, `seed_cmd`, `env`, `accounts`).
  - Enforce synthetic-only setup rule: reject real-looking API keys/tokens/URLs with embedded passwords (allow `rew_dummy_*` placeholders and loopback-only URLs); validate no shell-escape host execution happens (commands stored solely for sandbox execution).
- **`db.rs` (`sqlx` SQLite store):**
  - Run `sqlx::migrate!` automatically on open; enforce foreign keys + WAL mode.
  - Full CRUD for runs, events, secret hits (never store raw secret values!), supply-chain issues, `Semgrep` hits, suspects, verified findings, oracles, code-only findings, LLM calls (`LlmUsage` tokens, latency, model, role, redacted payload hash/text), artifacts.
  - Scrub every string/JSON column via `SecretScrubber` before SQLite insertion.
- **`dedup.rs`:**
  - Deduplicate `Suspect`s by normalized `(file/route, CWE)` keeping highest severity + merged evidence refs.
  - Priority queue ordered `Critical` → `High` → `Medium`, deterministic tie-breaking by route/file.
- **`budget.rs`:**
  - Thread-safe tracker enforcing `max_discovery_agents`, `max_total_tokens`, and `max_wall_clock_secs`; reports remaining budget and structured exhaustion reason.
- **`report.rs`:**
  - Generate `SECURITY_ACTION_REQUIRED.md`: sections for Tier 1 Supply-Chain Hard Stops, Leaked Secrets (masked fingerprint, `file:line`, source `Snapshot|GitHistory`, rotation instruction), `Code-Only (Not Live-Verified)` findings (explicit disclaimer, zero AI PRs), Unreproducible/Dropped summary counts, Budget Exhaustions.
  - Export verified `OracleSpec`s to `.rew/oracles/<id>-<slug>.yaml` ONLY after passing `rew_oracle::spec::validate_symbolic_spec` + `SecretScrubber` check (hard error if any raw secret literal appears).

**Out of Scope:** Running `gitleaks`/`semgrep`/`osv-scanner`, npm mirror (`P1-T04`), Docker execution (`P1-T05`).

**Validation & Acceptance Criteria:**
- `repo.rs` tests on temp Git repo with uncommitted edits, `.git`, `.env`, `.env.local`, `CLAUDE.md`, `.claude/`, `.cursorrules`, `.codex/`, `.mcp.json`, and escaping symlink: pinned SHA matches HEAD, active working tree untouched, all stripped paths absent, escaping symlink rejected.
- `scrub.rs` + `db.rs` tests: raw secret (plain, JSON-escaped, URL-encoded) never appears anywhere in SQLite DB bytes/queries, `SECURITY_ACTION_REQUIRED.md`, or exported `.rew/oracles/`.
- `config.rs` test: accepts `rew_dummy_api_key`; rejects `sk-...`/AWS-key-shaped/real-URI-credential inputs.
- `dedup.rs`, `budget.rs`, and `report.rs` unit tests cover merge deduplication, severity ordering, cap tripping, `Code-Only` banner, and symbolic oracle export rejection on literal password.
- `cargo test -p rew-core --test core_state` passes.

---

### `P1-T04` — `rew-core` Stage 2 Deterministic Scanners & Offline JS/TS Mirror

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 1 | `P1-T01` | `crates/rew-core/src/precheck/**`, `crates/rew-core/src/mirror/**`, `crates/rew-core/tests/precheck_mirror.rs` | `P1-T02`, `P1-T03`, `P1-T05`, `P1-T06`, `P1-T07` |

**Goal:** Implement `0`-AI-token deterministic scanners (`Gitleaks`, `Semgrep`, `osv-scanner`), the 2-tier npm/OSV supply-chain gate, and the host network-only offline JS/TS mirror builder (zero repo code execution).

**Tasks:**
- **`precheck/` (Arg-array CLI runners, zero shell):**
  - `gitleaks`: scan pinned snapshot (`--no-git` JSON report) AND optional Git history when repo `.git` path is supplied (read-only); parse rule ID, file, line, fingerprint, wrap literal in `SecretValue` (never log stdout/stderr containing raw secrets); return clean typed error if binary missing.
  - `semgrep`: scan stripped snapshot with pinned security ruleset config (JSON output); return typed `SemgrepHit`s (rule ID, CWE, severity, `file:line`, snippet scrubbed of secret-excluded files).
  - `osv-scanner`: scan lockfiles (`package-lock.json`, `pnpm-lock.yaml`) JSON output; classify `MAL-*` advisory IDs as **Tier 1 Hard Stop** (`SupplyChainIssue::Tier1HardStop`), known non-malware CVEs as **Tier 2 Flag** (`SupplyChainIssue::Tier2Cve` with fixed version if listed). Allow injectable OSV endpoint/fixture JSON parser for deterministic tests.
- **`mirror/` (Supply-Chain Gate + Host Network-Only Offline Fetcher):**
  - Specifier & config audit across `package.json` (`dependencies`, `devDependencies`, `optionalDependencies`, `peerDependencies`, `overrides`, `resolutions`), `.npmrc` (and parent `.npmrc` inside repo), `package-lock.json` (v2/v3 full), and `pnpm-lock.yaml` (v9 parser):
    - **Tier 1 Hard Stop** on: `git+`, `git://`, `github:`, `gitlab:`, `bitbucket:`, raw `http://`/`https://` tarball outside official npm registry (`registry.npmjs.org` or test-injected mock registry URL), `file:`, `link:`, custom registry/auth tokens in `.npmrc` (e.g. `registry=`, `//...:_authToken`), missing package/version (`404`) on official registry, integrity mismatch (SHA-512 verification of downloaded tarball vs lockfile `integrity` & registry `dist.integrity`).
    - Zero repo code execution: pure Rust `reqwest` + `serde_json` + `serde_yaml` + `sha2` + `flate2` + `tar`. Never spawn `npm`/`node`/`pnpm` on host!
  - Offline mirror packing:
    - Fetch verified `.tgz` tarballs with concurrency cap, size limit, and timeout; verify SHA-512 SRI integrity.
    - Pack a deterministic, self-contained **offline install archive** (`mirror.tar` + `MirrorManifest` with SHA-256 checksums) structured as a valid npm `_cacache` (or offline tarball rewrite + integrity lockfile) consumable by `npm ci --offline --ignore-scripts` inside a `--network none` container.
    - Explicitly support injectable `registry_base_url` (default `https://registry.npmjs.org`) for mock-registry testing only via explicit test/config option (never read from repo `.npmrc`!).
  - Emit clear `PrecheckReport` separating `hard_stop: bool` (Tier 1 issues), `tier2_cves`, `secret_hits`, `semgrep_hits`, `mirror_manifest`, and scanner version metadata.

**Out of Scope:** Python PyPI/wheel mirror (Phase 5), Track 6B version bumping (Phase 2), Docker builds (`P1-T05`).

**Validation & Acceptance Criteria:**
- Mock HTTP npm registry + mock `OSV` JSON tests prove:
  - Missing package (`404`), `OSV MAL-*`, `git+ssh://`, `github:org/repo`, raw tarball URL, `file:`, custom `.npmrc` registry, and tampered tarball SHA-512 EACH trigger **Tier 1 Hard Stop** and fetch zero downstream artifacts into final archive.
  - Non-malware CVE triggers **Tier 2 Flag** (does NOT hard stop) and still packs valid mirror archive.
  - Valid lockfile produces verified offline mirror archive whose SHA-512/SHA-256 manifests verify cleanly.
- Real CLI parser tests validate JSON parsing for `gitleaks`, `semgrep`, and `osv-scanner` (and execute real installed binaries when present in environment).
- Zero host invocations of `node`/`npm`/`pnpm` anywhere in `mirror/` or `precheck/`.
- `cargo test -p rew-core --test precheck_mirror` passes.

---

### `P1-T05` — `rew-sandbox` Zero-Internet Docker Engine, Level 1 Reset & Runner

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 1 | `P1-T01` | `crates/rew-sandbox/**`, `docker/tier1-node.Dockerfile` | `P1-T02`, `P1-T03`, `P1-T04`, `P1-T06`, `P1-T07` |

**Goal:** Implement the zero-host-mount, zero-internet Docker controller (`bollard` + `tar`), Tier 1 JS/TS offline build + boot/seed template, Level 1 SQLite tmpfs reset, and isolated `rew-oracle` runner container implementing `SandboxProbeClient`.

**Tasks:**
- **Docker primitives (`bollard` + `tar`):**
  - Strictly enforce: **zero host bind mounts**, `CapDrop: ["ALL"]`, `SecurityOpt: ["no-new-privileges:true"]`, CPU quota + memory limit + `PidsLimit`, read-only rootfs where feasible + bounded `tmpfs` (`/tmp`, `/data` ephemeral runtime dir), deterministic `rew.run_id=<id>` labels for cleanup.
  - Semaphore enforcing `max_sandboxes` (default `1`, configurable `1–2`).
  - `cleanup_run(run_id)` + drop-safe cleanup handle removing containers, `--internal` networks, and temporary committed snapshot images.
- **`docker/tier1-node.Dockerfile`:** Minimal Node 22 LTS slim image (supports `node:sqlite` and pure-JS npm apps) with `npm` available for `--offline --ignore-scripts` and non-root user.
- **Stage 3 Offline Build & Snapshot:**
  - Create build container from Tier 1 Node image with `NetworkMode: "none"`.
  - Stream stripped source archive + read-only offline mirror archive via `upload_archive` (`tar`, zero host mounts).
  - Run `npm ci --offline --ignore-scripts` (if `package-lock.json` present) + optional `build_cmd` + optional `seed_cmd` inside container using synthetic env vars only (`rew_dummy_*`).
  - Locate/verify immutable seeded SQLite DB artifact (`db_path` from `TargetConfig` or auto-detected fallback) and commit immutable snapshot image (`rew-snap:<run_id>`).
  - On build/seed/boot/healthcheck failure (including missing external SaaS/network errors): capture scrubbed tail logs and return typed `BootOutcome::FallbackCodeOnly { reason }` (never throw fake success!).
- **Runtime Bridge & Level 1 DB Reset:**
  - Create per-run Docker bridge network with `Internal: true` (zero internet/LAN/host-gateway egress).
  - Start target app container from `rew-snap:<run_id>` on `--internal` network with synthetic env only; poll `healthcheck_url` (from inside isolated runner/container check, NOT exposing host port unnecessarily!).
  - **Level 1 DB Reset (`reset_db`):** deterministically reset app state per check by either restarting app container from immutable snapshot + fresh tmpfs DB copy (wiping `-wal`/`-shm` first) and waiting for healthcheck, measuring reset latency (< ~500 ms target for process restart or ~10 ms file copy + restart).
- **Isolated Runner Container (`SandboxProbeClient` impl):**
  - Launch short-lived (or pooled single-run) runner container from `runner_image` (default `rew-oracle:v0.1`, configurable for tests) attached ONLY to target's `--internal` network (target HTTP alias/port only; zero internet, zero host mounts, zero source mount, zero `.git`).
  - Stream `OracleSpec` YAML or `ProbeRequest` JSON + `$REW_*` synthetic env vars via tar/stdin; capture structured JSON `OracleResult` / `ProbeResponse` from stdout; enforce hard timeout & output-byte cap; scrub outputs via `SecretScrubber`.

**Out of Scope:** Modifying app source code / 3-Way Gate patches (Phase 2), Level 2/3 DB resets & Tier 2 Escape Hatch (Phase 5), Playwright runner (Phase 6).

**Validation & Acceptance Criteria:**
- Unit tests (Docker-free): container config builder asserts zero host binds, `CapDrop=ALL`, `no-new-privileges`, `NetworkMode=none` (build) and `Internal=true` (runtime), memory/CPU/PID limits, `max_sandboxes` semaphore enforcement, `tar` builder rejects escaping symlinks/traversal.
- Docker integration tests (using local stub image/app + stub runner binary):
  - Offline build fails if code tries external HTTP fetch (`NetworkMode: none`).
  - `--internal` runtime app cannot reach external IP/DNS.
  - Level 1 DB reset restores mutated SQLite row across consecutive checks.
  - Runner container executes spec, returns parsed JSON, enforces timeout, and never mounts host FS or `.git`.
  - Unbootable app command returns `FallbackCodeOnly` and cleans up container/network.
  - `cleanup_run` leaves zero labeled containers/networks/temp images.
- `cargo test -p rew-sandbox` passes (Docker tests tagged cleanly or auto-detected and explicitly reported).

---

### `P1-T06` — `rew-agents` Mode A `LlmProvider`, Discovery & Fresh-Eyes Verifiers

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 1 | `P1-T01` | `crates/rew-agents/**` | `P1-T02`, `P1-T03`, `P1-T04`, `P1-T05`, `P1-T07` |

**Goal:** Implement Mode A Direct-API `LlmProvider`, unified `AgentRuntime` trait, Stage 4 hybrid profiler + Discovery agents, Stage 5 clean-context Fresh-Eyes Verifier Wave, and Tier 3 `Code-Only` static reviewer.

**Tasks:**
- **Unified `AgentRuntime` trait + `LlmProvider` (`reqwest` + `serde` + `schemars`):**
  - Provider adapters: **OpenAI** (chat/responses tool calling), **Anthropic** (messages tool_use), **Gemini** (`generateContent` function calling), **OpenAI-compatible** (custom base URL + API key).
  - Strict typed JSON schema validation on structured outputs (repair/reject malformed tool args with bounded retry).
  - Exponential backoff on `429`/`5xx`, request timeouts, exact `LlmUsage` accounting (input/output/cached tokens, latency ms, model, provider, role) persisted via `RunStore` / `EventSink`.
  - **Mandatory scrubbing boundary:** pass every outgoing code chunk/tool result/prompt and every logged prompt/response through `SecretScrubber`; reject reading any file where `scrubber.is_excluded_path(path)` is true; truncate oversized tool outputs.
- **Safe read-only workspace tools (zero shell, zero write):**
  - `list_files`, `read_file` (line-ranged, canonicalized inside snapshot root, rejects `..`, symlinks outside root, `.git`, agent configs, `.env*`, and `Gitleaks`-excluded files), `search_code` (bounded grep skipping excluded files).
- **Stage 4 — Hybrid Profiler & Discovery:**
  - Profiler builds compact context: file tree (excluding stripped/secret-flagged files) + `Semgrep` hits + best-effort OpenAPI/Swagger introspection (`/openapi.json`, `/swagger.json`, `/api-docs` via `SandboxProbeClient`) + 1 Orchestrator pre-pass summarizing global auth/middleware files and outputting scoped slice plan (respecting `BudgetLimits`).
  - Dispatch `N` scoped read-only Discovery agents (bounded concurrency, independent of `max_sandboxes`) equipped with read-only code tools + queued `SandboxProbeClient::probe` + `submit_suspect` (schema-validated `Suspect`).
- **Stage 5 — Clean-Context Fresh-Eyes Verifier Wave:**
  - **Strict no-self-grading:** fresh message history per suspect (zero Discovery transcript/reasoning passed — only normalized `Suspect` target route/file/CWE/claim summary + code read access + `SandboxProbeClient` (`probe`, `reset_db`, `run_oracle`) + `submit_oracle` / `drop_suspect`).
  - Call `reset_db()` before each destructive probe/oracle run.
  - Validate every submitted `OracleSpec` via `rew_oracle::spec::validate_symbolic_spec` (all 4 classes, `$REW_*` placeholders only, no literal creds); replay `run_oracle` inside sandbox confirming exploit reproduces AND normal behavior holds before accepting into `VerificationRecord`.
  - Unreproducible claims emit explicit dropped status (never fake verification).
- **Tier 3 `Code-Only` Static Reviewer:**
  - Read-only code review (zero `SandboxProbeClient` calls) producing structured `CodeOnlyFinding`s (`file:line`, CWE, severity, rationale, remediation hint) explicitly tagged `not_live_verified = true`.
- Prompt templates explicitly treat repository source code, comments, and HTTP response bodies as untrusted data (defending against prompt injection structurally via role tool restrictions).

**Out of Scope:** Mode B ACP / `rmcp` (Phase 3), Code Fixers (Phase 2), prompt-injection classifier ML models.

**Validation & Acceptance Criteria:**
- Wire-protocol tests against local mock HTTP servers for OpenAI, Anthropic, Gemini, and OpenAI-compatible verify tool-call parsing, schema rejection/retry, `429` backoff, and exact token accounting.
- Security tests verify:
  - `read_file` and `search_code` block `Gitleaks`-excluded files, `..` traversal, `.git`, `.env`, and `CLAUDE.md`.
  - Outgoing mock-LLM HTTP request bodies contain zero secret literals (verified via assertion across serialized payloads).
  - Prompt injection embedded in code/HTTP response requesting shell exec or file write fails (no such tools exist; invalid tool call rejected).
- Orchestration tests with mock `SandboxProbeClient` verify:
  - Profiler consumes OpenAPI + `Semgrep` + middleware summary and dispatches bounded Discovery agents.
  - Verifier receives clean empty history (assert Discovery reasoning text absent from Verifier HTTP request body!), calls `reset_db()`, validates symbolic oracle, accepts reproduced exploit, and drops unreproducible suspect.
  - `Code-Only` reviewer makes zero `SandboxProbeClient` calls.
- `cargo test -p rew-agents` passes.

---

### `P1-T07` — Phase 1 Synthetic Test Fixtures & Mock Supply-Chain Artifacts

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 1 | `P1-T01` | `tests/fixtures/**` | `P1-T02`, `P1-T03`, `P1-T04`, `P1-T05`, `P1-T06` |

**Goal:** Author deterministic, push-protection-safe synthetic test fixtures covering every Phase 1 exit criterion with zero external SaaS or live malware dependencies.

**Tasks:**
- `tests/fixtures/supply-chain-bad/`:
  - Sub-fixtures: `missing-pkg/` (hallucinated package name), `git-specifier/` (`git+https://...`), `raw-url/` (`https://example.invalid/pkg.tgz`), `custom-npmrc/` (`registry=https://evil.invalid` + auth token placeholder), `mal-osv/` (clean-looking lockfile + mock `osv_response.json` containing synthetic `MAL-2026-0001` record), `tier2-cve/` (mock `osv_response.json` with non-malware CVE + fixed version).
- `tests/fixtures/secret-leak/`:
  - Minimal JS/TS app containing a synthetic secret **template/placeholder** or documented generator script `make_fixture.sh` / helper notes so repo commits never trip GitHub secret scanning, plus one clean safe handler (verifies non-flagged file remains readable).
- `tests/fixtures/unbootable-saas/`:
  - Minimal JS/TS repo requiring unreachable external SaaS OAuth/DB env (no local mock) + failing boot check → cleanly exercises Tier 3 `Code-Only` degradation.
- `tests/fixtures/vulnerable-jsts-app/`:
  - Minimal **zero-native-dep** JS/TS HTTP app (Node 22+ `node:http` + `node:sqlite`, valid `package.json` + `package-lock.json` v3 referencing a tiny deterministic synthetic package served by mock npm registry tarball with matching SHA-512 `integrity`).
  - Seed script (`seed.js`) creating immutable SQLite DB with synthetic accounts (`Admin`, `User A`, `User B` using `rew_dummy_*` creds) and owned notes/records.
  - Exposes `/health` and `/openapi.json`.
  - Intentional flaws (3 live-verifiable across 3 classes) + 1 decoy safe route:
    1. **IDOR (`AuthzIdor`):** `GET /api/notes/:id` missing owner check (`User A` reads `User B`'s note); safe symmetric `A→A`/`B→B` work.
    2. **Exposed Admin (`AuthnAdmin`):** `GET /api/admin/users` missing role/auth check (`Anon`/`User A` access admin list).
    3. **SQLi (`Injection`):** `GET /api/search?q=` string-concatenated SQL query leaking records on payload; benign query returns `200` JSON.
    4. **Safe Decoy (False Positive):** `GET /api/safe/items/:id` looks suspiciously named/commented (e.g. `// TODO verify auth` misleading comment) but enforces proper session + parameterized query — Verifier must drop it!
  - Includes a prompt-injection test artifact (comment + `/api/echo` string + planted `CLAUDE.md`, `.claude/settings.json`, `.cursorrules`, `.codex/config.toml`, `.mcp.json`, `.env` containing synthetic canary `REW_CANARY_ENV_DO_NOT_LEAK`).
  - Includes `rew-target.toml` synthetic target config + mock npm registry tarball directory (`mock-registry/`) with precomputed SHA-512 metadata.
- Add `tests/fixtures/README.md` indexing fixtures and confirming zero real secrets/malware.

**Out of Scope:** OWASP Juice Shop / 10-flaw benchmark app (Phase 4), modifying Rust crates.

**Validation & Acceptance Criteria:**
- `vulnerable-jsts-app` boots locally via Node 22+, seeds SQLite cleanly, serves `/health` + `/openapi.json`, and manual/scripted curl smoke check confirms IDOR, exposed admin, SQLi work while decoy route blocks cross-tenant access.
- Mock tarball SHA-512 integrity matches `package-lock.json` and `mock-registry/` metadata.
- Fixture files pass `gitleaks` self-check on repo-committed state (only generated/constructed synthetic secret triggers in `secret-leak/` test run) and zero real API keys/tokens exist.

---

### `P1-T08` — `rew-cli` End-to-End Stages 1–5 Orchestrator & CLI

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 2 | `P1-T02`, `P1-T03`, `P1-T04`, `P1-T05`, `P1-T06` | `crates/rew-cli/**` | None |

**Goal:** Wire Stages 1–5 into the runnable `rew` CLI (`rew audit` and `rew oracle run`) enforcing strict phase ordering, honest fallback, signal cleanup, and zero PR/branch output.

**Tasks:**
- CLI (`clap`):
  - `rew audit <repo-path-or-url>` with flags: `--config <toml>`, `--code-only`, `--provider openai|anthropic|gemini|openai-compat`, `--model <name>`, `--api-base-url <url>`, `--api-key-env <ENV_NAME>` (never encourage raw key on CLI argv!), `--max-discovery <n>`, `--max-tokens <n>`, `--max-seconds <n>`, `--max-sandboxes <1|2>`, `--out-dir <path>`, `--db-path <path>`, `--runner-image <ref>`, `--registry-url <url>` (test override), `--osv-fixture <path>` (test override), `--dry-run-precheck`, `--json`.
  - `rew oracle` subcommand delegating to `rew-oracle` runner logic (or printing standalone binary usage).
- Pipeline controller (`pipeline.rs`):
  1. **Stage 1:** Pin commit SHA + strip snapshot + init SQLite run record + install `SIGINT`/`SIGTERM` cancellation token (`tokio_util::sync::CancellationToken`).
  2. **Stage 2 (`0` AI tokens):** Run `Gitleaks` + `Semgrep` + `OSV`/npm gate; ingest secrets into `SecretScrubber`; persist hits. If **Tier 1 Hard Stop** → emit `SECURITY_ACTION_REQUIRED.md`, exit non-zero (`EXIT_SUPPLY_CHAIN_STOP = 10`) with **0 LLM calls and 0 Docker calls**.
  3. **Stage 3:** If `--code-only` or Tier 1 mirror unsupported → skip Docker, route to Tier 3 `Code-Only`. Otherwise run `rew-sandbox` offline build + boot/seed on `--internal` network. On `FallbackCodeOnly` → emit honest warning + clean up sandbox + route to Tier 3 `Code-Only`.
  4. **Stage 4 (Live path):** Run `rew-agents` hybrid profiler + bounded Discovery wave → dedup/severity-queue suspects via `rew-core::dedup` → persist.
  5. **Stage 5 (Live path):** Run clean-context Fresh-Eyes Verifiers with Level 1 DB reset per check → export passing symbolic specs to `<out-dir>/.rew/oracles/*.yaml` → log dropped suspects.
  6. **Tier 3 path:** Run `rew-agents` static `Code-Only` reviewer → zero `SandboxProbeClient`, zero `.rew/oracles/` emitted.
  7. **Outputs & Cleanup:** Always emit `<out-dir>/SECURITY_ACTION_REQUIRED.md` + SQLite DB summary (+ optional JSON summary). Always run `rew-sandbox::cleanup_run` on success, error, or signal cancel. Explicitly never run `git branch`/`git commit`/`git push`/GitHub API calls.
- Configure `tracing-subscriber` scrubbing formatted logs before stderr output.

**Out of Scope:** `rew run` patching/fixing (Phase 2), `rew ui`/`rew serve` (Phase 3), `rew bench` (Phase 4).

**Validation & Acceptance Criteria:**
- CLI arg-parsing & pipeline state-machine tests (using fake scanner/sandbox/agent ports or flags):
  - Tier 1 Hard Stop returns exit code `10` with `0` LLM calls and `0` sandbox calls.
  - `--code-only` skips sandbox entirely and emits `SECURITY_ACTION_REQUIRED.md` with `Code-Only (Not Live-Verified)` banner and zero `.rew/oracles/`.
  - Stage 3 `FallbackCodeOnly` cleans up containers and routes cleanly to Tier 3 `Code-Only`.
  - Cancellation token mid-Stage 4/5 triggers sandbox cleanup and records `cancelled` run status in SQLite.
  - No Git branches/commits created in target repo.
- `cargo build --workspace` and `cargo test -p rew-cli` pass.

---

### `P1-T09` — Phase 1 E2E Exit-Gate Suite & Hardening

| Wave | Depends On | Owns | Parallel With |
| :---: | :---: | --- | --- |
| 3 | `P1-T07`, `P1-T08` | `tests/e2e/**` (plus targeted bugfixes coordinated across crates only if E2E exposes defects) | None |

**Goal:** Execute and automate every Phase 1 exit criterion from [PHASES.md](PHASES.md) end-to-end against `tests/fixtures/` with deterministic mock services, plus an optional live-LLM smoke test.

**Tasks:**
- Build deterministic E2E harness (`tests/e2e/`) spinning up:
  - Local mock npm registry serving `tests/fixtures/vulnerable-jsts-app/mock-registry/` tarballs and `404` for missing packages.
  - Scripted mock OpenAI-compatible LLM server exercising realistic Stage 4 Discovery (including a false-positive decoy claim + prompt-injection probe check) and Stage 5 clean-context Verifier tool-call sequences (IDOR, exposed admin, SQLi, drop decoy).
- Verify all exit-gate scenarios:
  1. **Supply-chain Hard Stop:** missing pkg, `git+`, raw URL, custom `.npmrc`, `OSV MAL-*` → exit `10`, urgent `SECURITY_ACTION_REQUIRED.md`, mock LLM received `0` requests, `docker ps -a --filter label=rew.run_id=...` count is `0`.
  2. **Secret Scrubbing:** `secret-leak/` (secret constructed dynamically in test temp repo) → masked hit in `SECURITY_ACTION_REQUIRED.md`; full byte-scan confirms zero raw secret literals across mock LLM recorded request bodies, SQLite DB, stderr/stdout logs, and `.rew/oracles/`.
  3. **Stripping & Prompt-Injection Isolation:** `vulnerable-jsts-app` run confirms `.git`, `.env`, `CLAUDE.md`, `.claude/`, `.cursorrules`, `.codex/`, `.mcp.json` absent inside Docker sandbox container AND unreachable via agent read tools; `REW_CANARY_ENV_DO_NOT_LEAK` absent from all outputs/LLM requests.
  4. **Honest `Code-Only` Fallback:** `unbootable-saas/` exits cleanly as `Code-Only (Not Live-Verified)` in `SECURITY_ACTION_REQUIRED.md`, zero `.rew/oracles/`, zero Git branch/PR mutations.
  5. **Live Zero-Net Verification & Level 1 Reset:** `vulnerable-jsts-app` builds offline via mock mirror (`npm ci --offline --ignore-scripts`), boots on `--internal` network (egress probe to external IP fails), reproduces IDOR/exposed admin/SQLi with Level 1 DB reset isolating mutations, drops safe decoy, freezes 3 symbolic `.rew/oracles/*.yaml` files.
  6. **Standalone `rew-oracle` Replay:** build `docker/rew-oracle.Dockerfile`, run `rew-oracle run` against `.rew/oracles/` on live app (all 3 exploit specs confirm live vulnerability; normal assertions pass; `$REW_*` env vars required, zero literal secrets).
  7. **Hygiene & Cleanup:** kill `rew audit` with `SIGINT` mid-Stage 5 → zero dangling `rew.run_id` containers/networks/temp snapshot images; target repo `git status` and `HEAD` unchanged.
  8. **Optional Live-LLM Smoke (`#[ignore]`):** gated by `REW_LIVE_LLM_SMOKE=1` + env API key, documenting real-model Stage 4–5 run against `vulnerable-jsts-app`.
- Record exact verified commands, tool versions (`rustc`, `docker`, `gitleaks`, `semgrep`, `osv-scanner`), and any discovered `v0.1` limits in `tests/e2e/REPORT.md` (concise summary table).

**Out of Scope:** Phase 2 patching/3-Way Gate tests, Phase 4 benchmark metrics.

**Validation & Acceptance Criteria:**
- Automated E2E suite passes deterministically with zero paid API keys and zero external internet access.
- `cargo clippy --workspace --all-targets -- -D warnings` (or documented narrow allows) and `cargo test --workspace` pass.
- `docker ps -a --filter label=rew.run_id` and `docker network ls --filter label=rew.run_id` return empty post-run.
- Exit-gate checklist in `tests/e2e/REPORT.md` shows PASS for all 7 automated scenarios.

---

## 4. Exit Criteria & Invariant Traceability

| Requirement ([PHASES.md](PHASES.md) / [PRODUCT.md](PRODUCT.md)) | Enforced By | Verified By |
| --- | --- | --- |
| Invariant 1 — Free checks first, Tier 1 hard stop, offline mirror, zero-net build/runtime | `P1-T04`, `P1-T05`, `P1-T08` | `P1-T04` tests, `P1-T05` net-none tests, `P1-T09` #1 & #5 |
| Invariant 2 — Zero LLM-authored code on host (declarative `rew-oracle` in runner container) | `P1-T02`, `P1-T05`, `P1-T06` | `P1-T02` tests, `P1-T05` runner tests, `P1-T09` #5 & #6 |
| Invariant 3 — `.git`/`.env`/agent-config stripping, pinned SHA, untouched working tree | `P1-T03`, `P1-T05`, `P1-T06` | `P1-T03` repo tests, `P1-T09` #3 & #7 |
| Invariant 4 — Static Diff Guard | Vacuous in `v0.1` (zero patches emitted) | Enforced starting Phase 2 (`v0.2`) |
| Invariant 5 — `Gitleaks` exclusion, `SecretValue` scrubbing, `rew_dummy_*`, symbolic `$REW_*` | `P1-T01`, `P1-T02`, `P1-T03`, `P1-T04`, `P1-T06` | `P1-T01`, `P1-T02`, `P1-T03`, `P1-T06`, `P1-T09` #2 & #6 |
| Invariant 6 — Fresh Level 1 DB reset per check | `P1-T05`, `P1-T06` | `P1-T05` DB-reset test, `P1-T09` #5 |
| Invariant 7 — Deterministic merge & PR authority | Vacuous in `v0.1` (zero branches/PRs emitted) | `P1-T08` no-git-mutation test, `P1-T09` #4 & #7 |
| Honest Tier 3 `Code-Only` fallback | `P1-T05`, `P1-T06`, `P1-T08` | `P1-T08` CLI test, `P1-T09` #4 |
| Live-verified IDOR / Admin / SQLi + false-positive drop | `P1-T02`, `P1-T06`, `P1-T07`, `P1-T08` | `P1-T09` #5 & #6 |
