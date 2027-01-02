use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use rew_oracle::spec::{OracleClass, OracleResult, OracleSpec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, PartialEq, Eq)]
pub struct SecretValue(String);

impl SecretValue {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose_secret(&self) -> &str {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretValue([REDACTED])")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretHit {
    pub rule_id: String,
    pub file_path: String,
    pub line: u32,
    pub commit: Option<String>,
    pub value: SecretValue,
    pub redacted_preview: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RedactedSecretRecord {
    pub rule_id: String,
    pub file_path: String,
    pub line: u32,
    pub commit: Option<String>,
    pub redacted_preview: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct RunId(pub Uuid);

impl RunId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for RunId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    ApiModeA,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TierMode {
    Tier1JsTs,
    Tier3CodeOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    Running,
    Completed,
    Tier1HardStop,
    FallbackCodeOnly,
    BudgetExhausted,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BudgetLimits {
    pub max_discovery_agents: usize,
    pub max_total_tokens: u64,
    pub max_wall_clock_secs: u64,
}

impl Default for BudgetLimits {
    fn default() -> Self {
        Self {
            max_discovery_agents: 4,
            max_total_tokens: 200_000,
            max_wall_clock_secs: 600,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BudgetSnapshot {
    pub discovery_agents_used: usize,
    pub total_tokens_used: u64,
    pub elapsed_secs: u64,
    pub exhausted: bool,
    pub exhausted_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TargetConfig {
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub healthcheck_path: Option<String>,
    #[serde(default)]
    pub build_cmd: Option<String>,
    #[serde(default)]
    pub start_cmd: Option<String>,
    #[serde(default)]
    pub seed_cmd: Option<String>,
    #[serde(default)]
    pub sqlite_path: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub auth_env: BTreeMap<String, String>,
}

impl TargetConfig {
    pub fn from_toml_str(raw: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(raw)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RunConfig {
    pub run_id: RunId,
    pub repo_source: String,
    pub out_dir: PathBuf,
    pub db_path: PathBuf,
    pub execution_mode: ExecutionMode,
    pub tier_mode: TierMode,
    pub force_code_only: bool,
    pub target_config: Option<TargetConfig>,
    pub budget: BudgetLimits,
    pub max_sandboxes: usize,
    pub runner_image: String,
    pub provider: String,
    pub model: String,
    pub api_base_url: Option<String>,
    pub api_key_env: String,
    pub registry_base_url: Option<String>,
    pub osv_fixture_path: Option<PathBuf>,
    pub dry_run_precheck: bool,
    pub json_output: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SnapshotManifest {
    pub run_id: RunId,
    pub repo_source: String,
    pub pinned_sha: String,
    pub snapshot_dir: PathBuf,
    pub stripped_paths: Vec<String>,
    pub file_count: usize,
    pub created_at: DateTime<Utc>,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SupplyChainTier {
    Tier1HardStop,
    Tier2Cve,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SupplyChainIssue {
    pub tier: SupplyChainTier,
    pub code: String,
    pub package: Option<String>,
    pub version: Option<String>,
    pub fixed_version: Option<String>,
    pub advisory_id: Option<String>,
    pub file_path: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SemgrepHit {
    pub rule_id: String,
    pub file_path: String,
    pub line: u32,
    pub severity: Severity,
    pub cwe: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PrecheckReport {
    pub secret_count: usize,
    pub excluded_paths: Vec<String>,
    pub semgrep_hits: Vec<SemgrepHit>,
    pub supply_chain_issues: Vec<SupplyChainIssue>,
    pub hard_stop: bool,
    pub hard_stop_reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MirrorArtifact {
    pub name: String,
    pub version: String,
    pub integrity_sha512: String,
    pub tarball_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MirrorManifest {
    pub archive_path: PathBuf,
    pub archive_sha256: String,
    pub package_manager: String,
    pub package_count: usize,
    pub packages: Vec<MirrorArtifact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Suspect {
    pub id: Uuid,
    pub dedup_key: String,
    pub file_path: String,
    pub route: Option<String>,
    pub cwe: String,
    pub oracle_class: OracleClass,
    pub severity: Severity,
    pub title: String,
    pub summary: String,
    pub evidence: Vec<String>,
    pub discovered_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    pub id: Uuid,
    pub suspect_id: Uuid,
    pub dedup_key: String,
    pub cwe: String,
    pub oracle_class: OracleClass,
    pub severity: Severity,
    pub title: String,
    pub summary: String,
    pub route: Option<String>,
    pub file_path: String,
    pub oracle_id: Option<String>,
    pub verified_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    Verified,
    Dropped,
    Error,
}

impl VerificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Dropped => "dropped",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VerificationRecord {
    pub suspect_id: Uuid,
    pub status: VerificationStatus,
    pub oracle_spec: Option<Box<OracleSpec>>,
    pub oracle_result: Option<OracleResult>,
    pub reason: String,
    pub verified_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CodeOnlyFinding {
    pub id: Uuid,
    pub dedup_key: String,
    pub file_path: String,
    pub line: Option<u32>,
    pub cwe: String,
    pub severity: Severity,
    pub title: String,
    pub summary: String,
    pub remediation: String,
    pub not_live_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LlmUsage {
    pub provider: String,
    pub model: String,
    pub role: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EventRecord {
    pub id: Uuid,
    pub run_id: RunId,
    pub stage: String,
    pub kind: String,
    pub message: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::{SecretValue, Severity, TargetConfig};

    #[test]
    fn secret_value_debug_redacts_inner_literal() {
        let secret = SecretValue::new("supersecret");
        let rendered = format!("{secret:?}");
        assert!(!rendered.contains("supersecret"));
        assert!(rendered.contains("REDACTED"));
        assert_eq!(secret.expose_secret(), "supersecret");
        assert_eq!(secret.len(), 11);
        assert!(!secret.is_empty());
    }

    #[test]
    fn severity_orders_critical_highest() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::High > Severity::Medium);
        assert!(Severity::Medium > Severity::Low);
        assert!(Severity::Low > Severity::Info);
    }

    #[test]
    fn target_config_parses_from_toml() {
        let raw = r#"
healthcheck_path = "/health"
[env]
APP_SECRET = "rew_dummy_secret"
"#;
        let cfg = TargetConfig::from_toml_str(raw).unwrap();
        assert_eq!(cfg.healthcheck_path.as_deref(), Some("/health"));
        assert_eq!(
            cfg.env.get("APP_SECRET").map(String::as_str),
            Some("rew_dummy_secret")
        );
    }
}
