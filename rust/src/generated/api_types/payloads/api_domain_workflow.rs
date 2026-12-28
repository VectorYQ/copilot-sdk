//! Auto-generated from api.schema.json — do not edit manually.

#![allow(clippy::large_enum_variant)]
#![allow(deprecated)]
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(rustdoc::invalid_html_tags)]

use std::collections::HashMap;

use super::api_domain_shared::*;
use crate::types::{RequestId, SessionEvent, SessionId};
use serde::{Deserialize, Serialize};

experimental_wire! { wire_struct;
    /// Parameters for cooperatively aborting a workflow body.
    pub struct WorkflowAbortRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
        /// Opaque token identifying the execution attempt to abort.
        "executionToken" => pub execution_token: String,
    }

    /// Options for one workflow-scoped subagent call.
    pub struct WorkflowAgentOptions {
        /// Optional built-in or custom agent name whose definition configures the subagent.
        "agent" if is_none => pub agent: Option<String>,
        /// Optional context tier override for the subagent.
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// Optional label distinguishing otherwise identical memoized agent calls.
        "label" if is_none => pub label: Option<String>,
        /// Optional model identifier for the subagent.
        "model" if is_none => pub model: Option<String>,
        /// Optional reasoning effort override for the subagent.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Optional JSON Schema for structured agent output.
        "schema" if is_none => pub schema: Option<serde_json::Value>,
        /// Optional service-tier preference for the subagent. When omitted, the parent session's preference is inherited.
        "serviceTier" if is_none => pub service_tier: Option<ServiceTierOptions>,
    }

    /// Parameters for one workflow-scoped subagent call.
    pub struct WorkflowAgentRequest {
        /// Opaque token identifying the current workflow execution attempt.
        "executionToken" => pub execution_token: String,
        /// Subagent execution options.
        "opts" => pub opts: WorkflowAgentOptions,
        /// Prompt to send to the subagent.
        "prompt" => pub prompt: String,
        /// Workflow run identifier that owns the subagent.
        "workflowRunId" => pub workflow_run_id: String,
    }

    /// Result of one workflow-scoped subagent call.
    pub struct WorkflowAgentResult {
        /// Agent result, omitted when the agent produced no result.
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Parameters for cancelling a workflow run.
    pub struct WorkflowCancelRequest {
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Parameters sent to the owning extension to execute a workflow closure.
    pub struct WorkflowExecuteRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Registered workflow name.
        "name" => pub name: String,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
        /// Opaque token identifying this workflow execution attempt.
        "executionToken" => pub execution_token: String,
        /// Workflow input value.
        "args" => pub args: serde_json::Value,
    }

    /// Result returned by an extension workflow closure.
    pub struct WorkflowExecuteResult {
        /// Workflow result value.
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Parameters for paging workflow progress.
    pub struct WorkflowGetRunProgressRequest {
        /// Exclusive forward cursor.
        "afterSeq" if is_none => pub after_seq: Option<i64>,
        /// Exclusive backward cursor.
        "beforeSeq" if is_none => pub before_seq: Option<i64>,
        /// Maximum records to return. Defaults to 200 and is capped at 500.
        "limit" if is_none => pub limit: Option<i32>,
        /// Optional phase identifier used to scope records and cursors.
        "phaseId" if is_none => pub phase_id: Option<String>,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Parameters for retrieving a workflow run.
    pub struct WorkflowGetRunRequest {
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Parameters for reading a workflow journal entry.
    pub struct WorkflowJournalGetRequest {
        /// Opaque token identifying the current workflow execution attempt.
        "executionToken" => pub execution_token: String,
        /// Namespaced journal key.
        "key" => pub key: String,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Result of reading a workflow journal entry.
    pub struct WorkflowJournalGetResult {
        /// Whether the journal contained the requested key.
        "hit" => pub hit: bool,
        /// Cached JSON result. The hit field distinguishes a cached JSON null from a miss.
        "resultJson" if is_none => pub result_json: Option<serde_json::Value>,
    }

    /// Parameters for storing a workflow journal entry.
    pub struct WorkflowJournalPutRequest {
        /// Opaque token identifying the current workflow execution attempt.
        "executionToken" => pub execution_token: String,
        /// Namespaced journal key.
        "key" => pub key: String,
        /// JSON result to memoize.
        "resultJson" => pub result_json: serde_json::Value,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Parameters for paging workflow runs.
    pub struct WorkflowListRunsRequest {
        /// Exclusive forward cursor.
        "afterSeq" if is_none => pub after_seq: Option<i64>,
        /// Exclusive backward cursor.
        "beforeSeq" if is_none => pub before_seq: Option<i64>,
        /// Maximum terminal runs to return. Defaults to 200 and is capped at 500.
        "limit" if is_none => pub limit: Option<i32>,
    }

    /// A page of workflow runs in durable creation order.
    pub struct WorkflowListRunsResult {
        /// Whether terminal runs newer than this page exist.
        "hasMoreNewer" if is_none => pub has_more_newer: Option<bool>,
        /// Newest terminal-run cursor in this page, or null when the terminal window is empty.
        "newestSeq" if is_none => pub newest_seq: Option<i64>,
        /// Oldest terminal-run cursor in this page, or null when the terminal window is empty.
        "oldestSeq" if is_none => pub oldest_seq: Option<i64>,
        /// Number of terminal runs older than this page.
        "omittedOlder" if is_none => pub omitted_older: Option<i64>,
        /// Workflow run summaries in durable creation order.
        "runs" => pub runs: Vec<WorkflowRunSummary>,
    }

    /// One ordered workflow progress line.
    pub struct WorkflowLogLine {
        /// Progress line kind.
        "kind" => pub kind: WorkflowLogLineKind,
        /// Monotonic sequence number within the workflow run.
        "seq" => pub seq: i64,
        /// Progress text.
        "text" => pub text: String,
    }

    /// Parameters for recording workflow progress.
    pub struct WorkflowLogRequest {
        /// Opaque token identifying the current workflow execution attempt.
        "executionToken" => pub execution_token: String,
        /// Ordered progress lines to append.
        "lines" => pub lines: Vec<WorkflowLogLine>,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Parameters for an owned durable pause checkpoint.
    pub struct WorkflowPauseCheckpointRequest {
        /// Opaque token identifying the execution attempt that reached the checkpoint.
        "executionToken" => pub execution_token: String,
        /// Stable author-defined checkpoint key.
        "key" => pub key: String,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    pub struct WorkflowPauseCheckpointResult {
        /// Whether this execution attempt must pause or may continue.
        "action" => pub action: WorkflowPauseCheckpointAction,
    }

    /// Parameters for pausing a running workflow.
    pub struct WorkflowPauseRequest {
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Wire-only per-invocation workflow resource ceiling overrides.
    pub struct WorkflowRunLimits {
        /// Maximum AI credits consumed by workflow subagents and their descendants. The post-paid ceiling is soft: parallel turns can settle beyond it before the run stops.
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
        /// Maximum number of workflow subagents that may run concurrently.
        "maxConcurrentSubagents" if is_none => pub max_concurrent_subagents: Option<i64>,
        /// Maximum total number of workflow subagents that may be admitted.
        "maxTotalSubagents" if is_none => pub max_total_subagents: Option<i64>,
        /// Maximum accumulated active-execution time in seconds. Active execution includes the entire extension body, subprocess waits, queued-agent waits, and sleeps; time between resumed attempts is not counted.
        "timeoutSeconds" if is_none => pub timeout_seconds: Option<f64>,
    }

    /// Parameters for resuming a workflow run from its persisted identity.
    pub struct WorkflowResumeRequest {
        /// Optional per-invocation resource ceiling overrides.
        "limits" if is_none => pub limits: Option<WorkflowRunLimits>,
        /// Whether to emit workflow phase names to the session transcript.
        "logPhaseNames" if is_none => pub log_phase_names: Option<bool>,
        /// Whether to notify the originating session when the workflow completes.
        "notifyOnComplete" if is_none => pub notify_on_complete: Option<bool>,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Resolved persisted workflow identity and resumed run envelope.
    pub struct WorkflowResumeResult {
        /// Terminal resumed run envelope.
        "run" => pub run: WorkflowRunResult,
        /// Persisted workflow name resolved for the resumed run.
        "workflowName" => pub workflow_name: String,
    }

    /// Full workflow run observability detail.
    pub struct WorkflowRunDetail {
        /// Epoch milliseconds when the current active segment started, or null while inactive.
        "activeSegmentStartedAt" => pub active_segment_started_at: Option<i64>,
        /// Durable identities and live statuses for direct workflow agents.
        "agents" => pub agents: Vec<WorkflowAgentSummary>,
        /// Approved effective resource ceilings, or null until approved.
        "approved" => pub approved: Option<WorkflowDeclaredLimits>,
        /// Whether the durable run state currently passes runtime resume eligibility checks.
        "canResume" => pub can_resume: bool,
        /// Epoch milliseconds when the run completed, or null while nonterminal.
        "completedAt" => pub completed_at: Option<i64>,
        /// Durable resource consumption.
        "consumed" => pub consumed: WorkflowRunConsumed,
        /// Epoch milliseconds when the run was created.
        "createdAt" => pub created_at: i64,
        /// Current phase identity, or null before any phase is entered.
        "currentPhase" => pub current_phase: Option<WorkflowCurrentPhase>,
        /// Resource ceilings declared by the workflow.
        "declaredLimits" => pub declared_limits: WorkflowDeclaredLimits,
        /// Number of phases declared by the workflow.
        "declaredPhaseCount" => pub declared_phase_count: i64,
        /// Human-readable workflow description.
        "description" => pub description: String,
        /// Number of direct workflow agents currently live.
        "liveAgentCount" => pub live_agent_count: i64,
        /// Epoch milliseconds when this live-overlay snapshot was observed.
        "observedAt" => pub observed_at: i64,
        /// Lifecycle and timing observations for each workflow phase.
        "phases" => pub phases: Vec<WorkflowPhaseObservation>,
        /// Bidirectional page of durable workflow progress.
        "progress" => pub progress: WorkflowProgressPage,
        /// Monotonic durable run revision.
        "revision" => pub revision: i64,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
        /// Epoch milliseconds when execution first started, or null before start.
        "startedAt" => pub started_at: Option<i64>,
        /// Current workflow run status.
        "status" => pub status: WorkflowRunStatus,
        /// Terminal run outcome, or null while nonterminal.
        "terminal" => pub terminal: Option<WorkflowRunTerminal>,
        /// Total direct workflow agents spawned across all attempts.
        "totalSpawnedAgentCount" => pub total_spawned_agent_count: i64,
        /// Epoch milliseconds when the durable run was last updated.
        "updatedAt" => pub updated_at: i64,
        /// Registered workflow name.
        "workflowName" => pub workflow_name: String,
    }

    /// Options controlling workflow invocation.
    pub struct WorkflowRunOptions {
        /// Per-invocation resource ceiling overrides.
        "limits" if is_none => pub limits: Option<WorkflowRunLimits>,
        /// Whether to emit workflow phase names to the session transcript.
        "logPhaseNames" if is_none => pub log_phase_names: Option<bool>,
        /// Whether to notify the originating session when the workflow completes.
        "notifyOnComplete" if is_none => pub notify_on_complete: Option<bool>,
        /// Run identifier whose journal and progress should seed this resumed run.
        "resumeFromRunId" if is_none => pub resume_from_run_id: Option<String>,
    }

    /// Parameters for invoking a registered workflow.
    pub struct WorkflowRunRequest {
        /// Workflow input value.
        "args" => pub args: serde_json::Value,
        /// Registered workflow name.
        "name" => pub name: String,
        /// Workflow invocation options.
        "options" if is_none => pub options: Option<WorkflowRunOptions>,
    }

    /// Internal parameters for resuming a workflow run from a tool.
    pub(crate) struct WorkflowToolResumeRequest {
        /// Optional per-invocation resource ceiling overrides.
        "limits" if is_none => pub limits: Option<WorkflowRunLimits>,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
        /// Opaque identifier of the originating tool call.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Options for an internal tool-originated workflow invocation.
    pub(crate) struct WorkflowToolRunOptions {
        /// Per-invocation resource ceiling overrides.
        "limits" if is_none => pub limits: Option<WorkflowRunLimits>,
        /// Run identifier whose journal and progress should seed this resumed run.
        "resumeFromRunId" if is_none => pub resume_from_run_id: Option<String>,
    }

    /// Internal parameters for invoking a registered workflow from a tool.
    pub(crate) struct WorkflowToolRunRequest {
        /// Workflow input value.
        "args" => pub args: serde_json::Value,
        /// Registered workflow name.
        "name" => pub name: String,
        /// Tool-originated workflow invocation options.
        #[doc(hidden)]
        "options" if is_none => pub(crate) options: Option<WorkflowToolRunOptions>,
        /// Opaque identifier of the originating tool call.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }
}

/// Acknowledgement that a workflow request was accepted.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowAckResult {}

/// Acknowledgement that a workflow request was accepted.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowAbortResult {}

experimental_wire! { closed_enum;
    /// Execution-critical workflow storage operation.
    pub enum WorkflowDurableOperation {
        /// Creating the durable run and declared phases.
        CreateRun => "createRun",
        /// Persisting the transition to running.
        MarkRunStarted => "markRunStarted",
        /// Persisting the terminal run envelope.
        FinishRun => "finishRun",
        /// Persisting subagent admission accounting.
        ReserveAgent => "reserveAgent",
        /// Rolling back an uncommitted subagent admission.
        ReleaseAgent => "releaseAgent",
        /// Persisting an idempotent model-usage charge.
        ChargeCredit => "chargeCredit",
        /// Persisting active execution time.
        AddElapsed => "addElapsed",
        /// Reading the authoritative AI-credit total.
        ReconcileCreditTotal => "reconcileCreditTotal",
        /// Reading a journal entry without treating storage failure as a cache miss.
        JournalGet => "journalGet",
        /// Persisting a journal entry before reporting success.
        JournalPut => "journalPut",
        /// Renewing the durable owner lease that proves this process still owns the run.
        RefreshLease => "refreshLease",
    }

    /// Cumulative resource ceiling that stopped a workflow run.
    pub enum WorkflowRunFailureKind {
        /// The run admitted the approved maximum total number of subagents.
        MaxTotalSubagents => "maxTotalSubagents",
        /// The run reached the approved accumulated active-execution time in seconds.
        TimeoutSeconds => "timeoutSeconds",
        /// The run's settled subagent model usage exceeded the approved AI-credit ceiling, or no headroom remained for another subagent.
        MaxAiCredits => "maxAiCredits",
    }
}
