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

experimental_wire! { empty_record;
    /// Acknowledgement that a workflow request was accepted.
    pub struct WorkflowAckResult {}

    /// Acknowledgement that a workflow request was accepted.
    pub struct WorkflowAbortResult {}
}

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
