CREATE TABLE IF NOT EXISTS runs (
    id TEXT PRIMARY KEY NOT NULL,
    repo_source TEXT NOT NULL,
    pinned_sha TEXT NOT NULL,
    execution_mode TEXT NOT NULL,
    tier_mode TEXT NOT NULL,
    outcome TEXT NOT NULL,
    summary TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS events (
    id TEXT PRIMARY KEY NOT NULL,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    stage TEXT NOT NULL,
    kind TEXT NOT NULL,
    message TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS secret_hits (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    rule_id TEXT NOT NULL,
    file_path TEXT NOT NULL,
    line INTEGER NOT NULL,
    commit_sha TEXT,
    redacted_preview TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS supply_chain_issues (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    tier TEXT NOT NULL,
    code TEXT NOT NULL,
    package_name TEXT,
    package_version TEXT,
    fixed_version TEXT,
    advisory_id TEXT,
    file_path TEXT,
    detail TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS semgrep_hits (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    rule_id TEXT NOT NULL,
    file_path TEXT NOT NULL,
    line INTEGER NOT NULL,
    severity TEXT NOT NULL,
    cwe TEXT,
    message TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS suspects (
    id TEXT PRIMARY KEY NOT NULL,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    dedup_key TEXT NOT NULL,
    file_path TEXT NOT NULL,
    route TEXT,
    cwe TEXT NOT NULL,
    oracle_class TEXT NOT NULL,
    severity TEXT NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    evidence_json TEXT NOT NULL,
    discovered_by TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (run_id, dedup_key)
);

CREATE TABLE IF NOT EXISTS verified_findings (
    id TEXT PRIMARY KEY NOT NULL,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    suspect_id TEXT NOT NULL REFERENCES suspects(id) ON DELETE CASCADE,
    dedup_key TEXT NOT NULL,
    cwe TEXT NOT NULL,
    oracle_class TEXT NOT NULL,
    severity TEXT NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    route TEXT,
    file_path TEXT NOT NULL,
    verification_json TEXT NOT NULL,
    verified_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS oracles (
    id TEXT PRIMARY KEY NOT NULL,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    finding_id TEXT NOT NULL REFERENCES verified_findings(id) ON DELETE CASCADE,
    spec_id TEXT NOT NULL,
    oracle_class TEXT NOT NULL,
    spec_json TEXT NOT NULL,
    yaml_path TEXT,
    passed INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS code_only_findings (
    id TEXT PRIMARY KEY NOT NULL,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    dedup_key TEXT NOT NULL,
    file_path TEXT NOT NULL,
    line INTEGER,
    cwe TEXT NOT NULL,
    severity TEXT NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    remediation TEXT NOT NULL,
    not_live_verified INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS llm_calls (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    role TEXT NOT NULL,
    input_tokens INTEGER NOT NULL,
    output_tokens INTEGER NOT NULL,
    total_tokens INTEGER NOT NULL,
    latency_ms INTEGER NOT NULL,
    prompt_scrubbed TEXT NOT NULL,
    response_scrubbed TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS artifacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_events_run_id ON events (run_id);
CREATE INDEX IF NOT EXISTS idx_secret_hits_run_id ON secret_hits (run_id);
CREATE INDEX IF NOT EXISTS idx_supply_chain_issues_run_id ON supply_chain_issues (run_id);
CREATE INDEX IF NOT EXISTS idx_semgrep_hits_run_id ON semgrep_hits (run_id);
CREATE INDEX IF NOT EXISTS idx_semgrep_hits_severity ON semgrep_hits (severity);
CREATE INDEX IF NOT EXISTS idx_suspects_run_id ON suspects (run_id);
CREATE INDEX IF NOT EXISTS idx_suspects_dedup_key ON suspects (dedup_key);
CREATE INDEX IF NOT EXISTS idx_suspects_severity ON suspects (severity);
CREATE INDEX IF NOT EXISTS idx_verified_findings_run_id ON verified_findings (run_id);
CREATE INDEX IF NOT EXISTS idx_verified_findings_dedup_key ON verified_findings (dedup_key);
CREATE INDEX IF NOT EXISTS idx_verified_findings_severity ON verified_findings (severity);
CREATE INDEX IF NOT EXISTS idx_oracles_run_id ON oracles (run_id);
CREATE INDEX IF NOT EXISTS idx_code_only_findings_run_id ON code_only_findings (run_id);
CREATE INDEX IF NOT EXISTS idx_code_only_findings_dedup_key ON code_only_findings (dedup_key);
CREATE INDEX IF NOT EXISTS idx_code_only_findings_severity ON code_only_findings (severity);
CREATE INDEX IF NOT EXISTS idx_llm_calls_run_id ON llm_calls (run_id);
CREATE INDEX IF NOT EXISTS idx_artifacts_run_id ON artifacts (run_id);
