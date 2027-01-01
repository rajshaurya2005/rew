# Autonomous AI Security Reviewer & Auto-Fixer — Project Idea Overview

> **Archived v1 Concept:** Superseded by [PRODUCT.md](../PRODUCT.md), which is the canonical product and hardened architecture specification (local-first dashboard, deterministic 1-by-1 Merge Queue, trust boundaries, 4 oracle templates, and updated capstone evaluation plan).

> **One-Line Pitch:** Connect a GitHub repository; fast automated checks scan the basics and map the codebase, an AI Orchestrator dynamically dispatches specialist agents to find and double-check real security flaws, isolated fixer agents patch them in separate workspaces, and a Merger Agent opens clean, verified GitHub Pull Requests.

> **Note on Deployment & UI:** Whether this system runs locally on a developer's machine or remotely on a cloud server—and how its interface looks—is **TBD (to be decided later)**. This document focuses purely on **what the core engine does and how it works**.

---

## 1. The Problem (In Plain English)
Modern frameworks and AI coding tools ("vibe coding") let developers and students build working apps in days—but many ship with serious hidden security flaws:
- **Leaked secrets:** Passwords or API keys accidentally left in code or Git history.
- **Broken privacy:** User B viewing or editing User A's private data by changing an ID in a URL.
- **Fake or vulnerable packages:** AI tools sometimes suggest made-up library names (which attackers hijack) or outdated packages with known flaws.
- **Unprotected doors:** Admin routes, APIs, or databases accidentally left open without login checks.

**Why existing tools fall short:**
- **Traditional scanners** flood developers with false alarms and miss real-world logic bugs.
- **Basic AI reviewers** only skim code in one giant prompt (losing accuracy on larger repos), guess without proving issues, and suggest patches that conflict or break working features.

---

## 2. How the System Works (Visual Flow)

```mermaid
flowchart TD
    START["1. Connect GitHub Repo"] --> DET["2. Fast Free Checkup & Auto Codebase Map (No AI Yet)"]
    DET --> G1{"Fake or Unsafe Packages Found?"}
    G1 -- "Yes" --> STOP["Hard Stop: Do Not Run Code - Emit Urgent Report"]
    G1 -- "No" --> BOX["3. Spin Up Isolated Sandbox Computer (Zero Internet)"]

    BOX --> G2{"Did App Boot Cleanly?"}
    G2 -- "No" --> MODE1["Continue in Code-Only Mode (Marked Unverified)"]
    G2 -- "Yes" --> MODE2["Ready for Live + Code Testing"]

    MODE1 --> ORCH
    MODE2 --> ORCH

    ORCH["4. Lead Orchestrator Agent (Skills, Tools, MCPs, Plugins + Context-Rot Planning)"] --> DIS["Spawns N Moldable Discovery Agents (Text Review + Live Frontend & API Testing)"]
    DIS --> SHEET["Combined Suspect Sheet (Severity, Location, Impact, Repro Steps)"]

    SHEET --> VER["5. Orchestrator Spawns Separate Verifier Agents (Fresh Eyes Double-Check & Recreate)"]
    VER --> G3{"Real, Proven & Worth Fixing?"}
    G3 -- "No" --> DROP["Discard False Alarm or Low-Value Noise"]
    G3 -- "Yes" --> REP["Verified Vulnerability Report"]

    REP --> FIX["6. Fixer Agents Work in Separate Git Worktrees (Isolated Copies)"]
    FIX --> G4{"3-Way Check: Builds OK + Exploit Blocked + Normal User Works?"}
    G4 -- "No (Retry up to 3x)" --> FIX
    G4 -- "Failed 3x" --> MAN["Undo Fix + Add to SECURITY_ACTION_REQUIRED.md"]
    G4 -- "Yes (Fix Verified)" --> MRG

    MRG["7. Merger Agent Combines Worktrees, Resolves Conflicts & Re-Verifies"] --> PR["Open Clean GitHub PRs + Permanent Tests + Action Checklist"]
```

---

## 3. Step-by-Step Walkthrough

### Step 1: Connect GitHub Repository
The system connects to the target GitHub repository with read access to inspect the code and permission to open Pull Requests (PRs) for verified fixes.

### Step 2: Fast, Free Checkup & Auto Codebase Map (No AI Yet)
Before spending AI tokens or running code, fast **deterministic tools** (repeatable, non-AI programs) inspect the repo:
- **Secrets Scan (`Gitleaks`):** Finds leaked passwords and API keys in code and Git history.
- **Basic Pattern Scan (`Semgrep`):** Catches obvious dangerous coding patterns instantly.
- **Package Safety Check (`OSV` + npm/PyPI registries):** Checks packages for known flaws and fake/misspelled names *before* installing anything. **If unsafe/fake packages exist, hard stop—never execute the code.**
- **Automatic Codebase Profile:** Measures repo size (lines of code, file count), maps folder structure, separates frontend vs. backend, and lists pages, APIs, and routes. This profile becomes the map for the AI Orchestrator.

### Step 3: Isolated Sandbox Computer (Optional Fallback)
To test the app safely like a real attacker, the system boots the app inside an isolated **sandbox** (a sealed virtual container with **zero internet access** and zero access to host files, while still reachable by our internal test tools):
- Sets up test accounts (e.g., User A and User B) when login exists.
- **Honest Fallback:** If the app cannot compile or boot, the pipeline does not crash—it continues in **Code-Only Mode** and clearly labels those findings as *"Code-Only (Not Live-Verified)"*.

### Step 4: The Lead Orchestrator & `N` Moldable Agents (No Rigid Workflow)
Instead of a hardcoded pipeline with a fixed number of bots, **one Lead Orchestrator Agent** runs the entire security investigation:
- **Equipped with Context, Not Hardcoded Rules:** The Orchestrator is given modular **Skills** (security playbooks), **Tools**, **MCPs** (plug-in connectors for scanners, browsers, API callers, and threat databases), and **Plugins**.
- **Anti-"Context Rot" Planning:** AI models lose accuracy when stuffed with too much code at once (*context rot*). Using Step 2's codebase profile (lines of code, frontend/backend split, API count), the Orchestrator breaks the repo into clean, bite-sized chunks and spawns **whatever number `N` of subagents fits the job**—maybe 2 for a tiny app, or 10+ for a large one.
- **Code Reading + Live Penetration Testing:** Depending on what is available, spawned agents review raw code (text-based analysis) and/or actively probe the running frontend UI and backend APIs inside the sandbox.
- **Structured Suspect Sheet:** Every agent logs its findings into a single structured sheet containing:
  - **Severity Level** (`Critical`, `High`, `Medium`, `Low`)
  - Exact location (`file:line` and/or API route)
  - Plain-English explanation & real-world impact
  - Concrete steps or script to reproduce the flaw

### Step 5: Independent Double-Check (Dedicated Verifier Agents)
Discoverers never grade their own homework. Suppose 10 discovery agents bring back 25–30 suspected issues:
- The Orchestrator spawns a **separate wave of Verifier Agents** with fresh context.
- Each Verifier independently double-checks the claim and tries to **actually recreate/prove the vulnerability** (running exploit scripts against the sandbox or tracing full code paths in Code-Only mode).
- **Noise Filter:** Anything that cannot be reproduced, turns out to be an AI hallucination, or isn't practically worth fixing is dropped.
- **Paired Normal-User Check:** For every proven live flaw, the Verifier also records a quick check proving normal behavior on that same route (e.g., User A *can* view User A's own profile).
- All surviving real flaws are compiled into a clean **Verified Vulnerability Report**, grouped by root cause so duplicate alerts don't pile up.

### Step 6: Parallel Fixing in Separate Git Worktrees
Using the Verified Vulnerability Report, the Orchestrator spawns **Fixer Agents**:
- **Separate Git Worktrees:** A *Git worktree* gives each Fixer Agent its own isolated working folder and branch of the exact same repo. Multiple agents can fix different bugs at the same time without overwriting each other's code.
- **3-Way "Don't Cheat" Check (Per Fix):** Before a Fixer's patch is accepted (up to 3 retries), it must prove **all 3**:
  1. **App still builds** and existing tests pass.
  2. **The exploit is now blocked** (re-running the Verifier's proof fails).
  3. **Normal users still work** (the paired normal-user check passes—so the AI can't "fix" a bug by breaking the feature).
- Any bug that fails after 3 retries—or cannot be fixed in code (like rotating a leaked key)—is rolled back cleanly and added to `SECURITY_ACTION_REQUIRED.md`.

### Step 7: Merger Agent & Clean GitHub Pull Requests
When multiple Fixer Agents finish in separate worktrees, their changes might touch overlapping files (like shared login middleware or dependency files):
- A dedicated **Merger Agent** pulls together the verified worktree branches, resolves any **merge conflicts** intelligently, and re-runs the full verification suite on the combined code so fixes never break each other.
- **Final Output:**
  - **Clean GitHub Pull Requests (PRs):** Conflict-free fixes with clear explanations, severity tags, and the proof scripts saved as permanent automated tests so bugs never return.
  - **`SECURITY_ACTION_REQUIRED.md`:** Plain-English manual steps for anything code alone cannot fix (revoking leaked secrets, changing cloud dashboard settings, or complex unresolved bugs).

---

## 4. How We Will Measure Success (Capstone Evaluation Plan)
To evaluate the system objectively as an academic capstone, we can benchmark it on two targets:
1. **OWASP Juice Shop** (a standard open-source intentionally vulnerable web app).
2. **A Custom "Vibe-Coded" Test App** seeded with known vulnerabilities (leaked secret, broken privacy/IDOR, SQL injection, XSS, exposed admin route).

**4 Core Metrics:**
- **False Alarm Filtering:** How many suspect claims from Step 4 are accurately caught and dropped by Step 5 Verifiers.
- **Verification Rate:** % of real seeded bugs independently reproduced and confirmed.
- **Clean Patch Rate:** % of verified bugs fixed, cleanly merged by the Merger Agent, blocking the attack while keeping normal features working.
- **Efficiency:** Time and AI tokens saved by running free deterministic checks in Step 2 before waking up the Orchestrator.

---

## 5. What Makes This Idea Smart
1. **Free Checks First:** Deterministic tools handle obvious flaws and map the codebase before AI spends a single token.
2. **True Orchestration (Not Rigid Scripts):** One Orchestrator equipped with skills/tools/MCPs adapts agent count and scope to any repo size to avoid context rot.
3. **Zero Trust in Single-Agent Claims:** Separate Verifier Agents independently recreate and filter every finding before any code is touched.
4. **Conflict-Free Parallel Fixes:** Isolated Git worktrees + a dedicated Merger Agent prevent parallel AI fixers from trampling each other's code.
5. **Verified Fixes Only:** The 3-way check proves attacks are blocked without breaking legitimate users.
