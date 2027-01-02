use async_trait::async_trait;
use rew_oracle::spec::{OracleResult, OracleSpec, ProbeRequest, ProbeResponse};
use uuid::Uuid;

use crate::error::RewResult;
use crate::types::{
    CodeOnlyFinding, EventRecord, Finding, LlmUsage, RedactedSecretRecord, RunConfig, RunId,
    RunOutcome, SecretHit, SemgrepHit, SnapshotManifest, SupplyChainIssue, Suspect,
    VerificationRecord, VerificationStatus,
};

#[async_trait]
pub trait SandboxProbeClient: Send + Sync {
    async fn send_probe(&self, request: &ProbeRequest) -> RewResult<ProbeResponse>;
    async fn run_oracle(&self, spec: &OracleSpec) -> RewResult<OracleResult>;
    async fn reset_db(&self) -> RewResult<()>;
}

pub trait SecretScrubber: Send + Sync {
    fn register_hit(&self, hit: &SecretHit);
    fn scrub_text(&self, input: &str) -> String;
    fn scrub_json(&self, value: &serde_json::Value) -> serde_json::Value;
    fn is_excluded_path(&self, rel_path: &str) -> bool;
}

#[async_trait]
pub trait EventSink: Send + Sync {
    async fn emit(&self, event: EventRecord) -> RewResult<()>;
}

#[async_trait]
pub trait RunStore: Send + Sync {
    async fn create_run(&self, config: &RunConfig, manifest: &SnapshotManifest) -> RewResult<()>;
    async fn update_run_outcome(
        &self,
        run_id: RunId,
        outcome: RunOutcome,
        summary: Option<&str>,
    ) -> RewResult<()>;
    async fn record_event(&self, event: &EventRecord) -> RewResult<()>;
    async fn record_secret_hit(
        &self,
        run_id: RunId,
        record: &RedactedSecretRecord,
    ) -> RewResult<()>;
    async fn record_supply_chain_issue(
        &self,
        run_id: RunId,
        issue: &SupplyChainIssue,
    ) -> RewResult<()>;
    async fn record_semgrep_hit(&self, run_id: RunId, hit: &SemgrepHit) -> RewResult<()>;
    async fn upsert_suspect(&self, run_id: RunId, suspect: &Suspect) -> RewResult<()>;
    async fn update_suspect_status(
        &self,
        run_id: RunId,
        suspect_id: Uuid,
        status: VerificationStatus,
    ) -> RewResult<()>;
    async fn record_verified_finding(
        &self,
        run_id: RunId,
        finding: &Finding,
        verification: &VerificationRecord,
    ) -> RewResult<()>;
    async fn record_oracle(
        &self,
        run_id: RunId,
        finding_id: Uuid,
        spec: &OracleSpec,
        yaml_path: Option<&str>,
        passed: bool,
    ) -> RewResult<()>;
    async fn record_code_only_finding(
        &self,
        run_id: RunId,
        finding: &CodeOnlyFinding,
    ) -> RewResult<()>;
    async fn record_llm_call(
        &self,
        run_id: RunId,
        usage: &LlmUsage,
        prompt_scrubbed: &str,
        response_scrubbed: &str,
    ) -> RewResult<()>;
    async fn record_artifact(
        &self,
        run_id: RunId,
        kind: &str,
        path: &str,
        sha256: &str,
    ) -> RewResult<()>;
}
