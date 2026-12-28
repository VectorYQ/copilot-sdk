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

#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedEnqueueCommandResult {
    /// True because the command was accepted into the local execution queue.
    #[serde(
        deserialize_with = "AcceptedEnqueueCommandResult::deserialize_queued",
        serialize_with = "AcceptedEnqueueCommandResult::serialize_queued"
    )]
    pub queued: bool,
    /// Stable opaque ID of the queued command.
    pub queue_id: String,
}

impl AcceptedEnqueueCommandResult {
    fn deserialize_queued<'de, D>(deserializer: D) -> Result<bool, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = bool::deserialize(deserializer)?;
        if !value {
            return Err(serde::de::Error::custom("expected true"));
        }
        Ok(value)
    }

    fn serialize_queued<S>(value: &bool, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if !*value {
            return Err(serde::ser::Error::custom("expected true"));
        }
        value.serialize(serializer)
    }
}

#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsupportedEnqueueCommandResult {
    /// False because the target session does not support local command queueing (e.g. remote sessions).
    #[serde(
        deserialize_with = "UnsupportedEnqueueCommandResult::deserialize_queued",
        serialize_with = "UnsupportedEnqueueCommandResult::serialize_queued"
    )]
    pub queued: bool,
    /// Legacy null queue ID accepted for compatibility with older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<serde_json::Value>,
}

impl UnsupportedEnqueueCommandResult {
    fn deserialize_queued<'de, D>(deserializer: D) -> Result<bool, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = bool::deserialize(deserializer)?;
        if value {
            return Err(serde::de::Error::custom("expected false"));
        }
        Ok(value)
    }

    fn serialize_queued<S>(value: &bool, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if *value {
            return Err(serde::ser::Error::custom("expected false"));
        }
        value.serialize(serializer)
    }
}

experimental_wire! { wire_struct;
    /// Parameters for aborting the current turn
    pub struct AbortRequest {
        /// Finite reason code describing why the current turn was aborted
        "reason" if is_none => pub reason: Option<AbortReason>,
    }

    /// Result of aborting the current turn
    pub struct AbortResult {
        /// Error message if the abort failed
        "error" if is_none => pub error: Option<String>,
        /// Whether the abort completed successfully
        "success" => pub success: bool,
    }

    /// ACP transport configuration for an existing in-process SDK engine.
    pub struct AcpServeRequest {
        /// The host application version.
        "agentVersion" => pub agent_version: String,
        /// The session options resolved by the embedding host.
        "bootOptions" if is_none => pub boot_options: Option<serde_json::Value>,
        /// The TCP interface, or absent for loopback.
        "host" if is_none => pub host: Option<String>,
        /// The authentication command arguments.
        "loginArgs" => pub login_args: Vec<String>,
        /// The executable an editor can use to authenticate.
        "loginCommand" => pub login_command: String,
        /// The TCP port, required unless stdio is selected.
        "port" if is_none => pub port: Option<i64>,
        /// The SDK engine that owns the calling connection.
        "serverId" => pub server_id: i64,
        /// Whether to serve the process's standard input and output.
        "stdio" => pub stdio: bool,
        /// Whether the SDK client supplies the ACP telemetry callback.
        "telemetry" => pub telemetry: bool,
        /// An absolute attachment directory, or absent for the platform default.
        "tempDir" if is_none => pub temp_dir: Option<String>,
    }

    /// Already loaded and selected custom-agent definitions without discovery, plugin admission, or events.
    pub(crate) struct AgentAvailableSnapshotResult {
        /// Available custom-agent definitions in session order, after the agents lockdown filter. Each record keeps the runtime-owned definition fields, including `hasPromptCallback` and `hasBuildSystemPrompt` markers for host-registered callbacks.
        "agents" => pub agents: Vec<serde_json::Value>,
        /// Selected custom-agent definition record as the session stores it, with the same callback markers. Omitted when no custom agent is selected, or when the agents lockdown blocks the selected agent.
        "selectedAgent" if is_none => pub selected_agent: Option<serde_json::Value>,
    }

    /// Canonical directory where custom agents can be discovered or created, with scope, preference, and optional project path.
    pub struct AgentDiscoveryPath {
        /// Absolute path of the search/create directory (may not exist on disk yet)
        "path" => pub path: String,
        /// Whether this is the canonical directory to create a new agent in its tier. At most one entry per tier is preferred.
        "preferredForCreation" => pub preferred_for_creation: bool,
        /// The input project path this directory was derived from (only for project scope)
        "projectPath" if is_none => pub project_path: Option<String>,
        /// Which tier this directory belongs to
        "scope" => pub scope: AgentDiscoveryPathScope,
    }

    /// Repository and name of a remote custom agent whose authored prompt to fetch.
    pub struct AgentFetchRemotePromptRequest {
        /// Name of the remote agent.
        "agentName" => pub agent_name: String,
        /// Name of the repository that defines the remote agent.
        "repoName" => pub repo_name: String,
        /// Owner of the repository that defines the remote agent.
        "repoOwner" => pub repo_owner: String,
    }

    /// The authored prompt of a remote custom agent.
    pub struct AgentFetchRemotePromptResult {
        /// Authored prompt text. Omitted when the service does not find the agent.
        "prompt" if is_none => pub prompt: Option<String>,
    }

    /// Validated metadata for a custom agent.
    pub(crate) struct AgentGeneratedMetadata {
        /// The nonempty agent description.
        "description" => pub description: String,
        /// The nonempty agent instructions.
        "instructions" => pub instructions: String,
        /// The nonempty agent name.
        "name" => pub name: String,
    }

    /// The currently selected custom agent, or null when using the default agent.
    pub struct AgentGetCurrentResult {
        /// Currently selected custom agent, or null if using the default agent
        "agent" => pub agent: Option<AgentInfo>,
    }

    /// Agents available to the session.
    pub struct AgentList {
        /// Available agents
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// Controls whether built-in agents and authored prompt text are included.
    pub struct AgentListRequest {
        /// When true, request the session's configured built-in agents alongside custom agents. Listing applies feature, context, inclusion, exclusion, and user-disabled-agent policy, but does not evaluate transient invocation requirements such as model availability. Built-in metadata may be omitted when the session cannot project it, such as a relay session.
        "includeBuiltInAgents" if is_none => pub include_built_in_agents: Option<bool>,
        /// When true, request authored base prompt text on each AgentInfo. Prompt text may be omitted when unavailable, such as for agents projected through a relay session.
        "includePrompt" if is_none => pub include_prompt: Option<bool>,
    }

    /// A metadata attempt owned by the accepting connection and session incarnation.
    pub(crate) struct AgentMetadataGeneration {
        /// The runtime-generated attempt identifier.
        "generationId" => pub generation_id: String,
    }

    /// Identifies an accepted metadata attempt for result consumption or cancellation.
    pub(crate) struct AgentMetadataGenerationRequest {
        /// The runtime-generated attempt identifier.
        "generationId" => pub generation_id: String,
    }

    /// The model returned valid metadata.
    pub(crate) struct AgentMetadataGenerationResultSuccess {
        /// The validated agent metadata.
        #[doc(hidden)]
        "agent" => pub(crate) agent: AgentGeneratedMetadata,
        /// Agent metadata generation outcome.
        "kind" => pub kind: AgentMetadataGenerationResultSuccessKind,
    }

    /// Generation failed or was cancelled.
    pub(crate) struct AgentMetadataGenerationResultError {
        /// Agent metadata generation outcome.
        "kind" => pub kind: AgentMetadataGenerationResultErrorKind,
        /// The error message to display to the author.
        "message" => pub message: String,
    }

    /// Model facts used to select an agent metadata model and preserve inherited reasoning effort.
    pub(crate) struct AgentMetadataModel {
        /// The catalog's resolved adaptive thinking capability.
        "adaptiveThinking" if is_none => pub adaptive_thinking: Option<AdaptiveThinkingSupport>,
        /// The billing multiplier, when the catalog supplies one.
        "billingMultiplier" if is_none => pub billing_multiplier: Option<f64>,
        /// The model family reported by the catalog.
        "family" if is_none => pub family: Option<String>,
        /// The model identifier from the caller's displayed model list.
        "id" => pub id: String,
        /// The model display name.
        "name" => pub name: String,
        /// The reasoning effort levels reported by the catalog.
        "reasoningEfforts" if is_none => pub reasoning_efforts: Option<Vec<String>>,
        /// The supported provider endpoints used to interpret reasoning capabilities.
        "supportedEndpoints" if is_none => pub supported_endpoints: Option<Vec<String>>,
        /// The catalog vendor used to interpret local reasoning capabilities.
        "vendor" if is_none => pub vendor: Option<String>,
    }

    /// A filesystem error, with its original platform code.
    pub struct AgentRegistryError {
        /// The platform error code.
        "code" => pub code: String,
        /// The filesystem error detail.
        "message" if is_none => pub message: Option<String>,
        /// The affected path.
        "path" if is_none => pub path: Option<String>,
    }

    /// The resolved registry directory and any creation failure.
    pub struct AgentRegistryEnsureDirResult {
        /// The creation failure, if any.
        "error" if is_none => pub error: Option<AgentRegistryError>,
        /// The resolved directory, also present on failure.
        "path" => pub path: String,
    }

    /// Options for local agent discovery.
    pub struct AgentRegistryListEntriesRequest {
        /// Explicit Copilot home, or absent to use the home directory.
        "copilotHome" if is_none => pub copilot_home: Option<String>,
        /// A publisher to exclude.
        "excludePid" if is_none => pub exclude_pid: Option<i64>,
        /// The caller's home directory.
        "homeDir" => pub home_dir: String,
        /// Override the current epoch time for deterministic discovery.
        "nowMs" if is_none => pub now_ms: Option<f64>,
        /// Override process liveness checks.
        "pidAliveOverride" if is_none => pub pid_alive_override: Option<bool>,
        /// Maximum heartbeat age in milliseconds.
        "staleMs" if is_none => pub stale_ms: Option<f64>,
    }

    /// Full registry entry for the spawned child. Lets the controller call `handleLiveTargetSelected(entry)` directly without re-reading the registry (avoids a TOCTOU window).
    pub struct AgentRegistryLiveTargetEntry {
        /// Kind of attention required when status === "attention". Meaningful only when status === "attention".
        "attentionKind" if is_none => pub attention_kind: Option<AgentRegistryLiveTargetEntryAttentionKind>,
        /// Git branch of the session (when known)
        "branch" if is_none => pub branch: Option<String>,
        /// Copilot CLI version that wrote the entry
        "copilotVersion" => pub copilot_version: String,
        /// Working directory of the session (when known)
        "cwd" if is_none => pub cwd: Option<String>,
        /// Bind host for the entry's JSON-RPC server
        "host" => pub host: String,
        /// Process kind tag for the registry entry
        "kind" => pub kind: AgentRegistryLiveTargetEntryKind,
        /// Wall-clock milliseconds since the watcher last observed this entry (heartbeat freshness)
        "lastSeenMs" => pub last_seen_ms: i64,
        /// How the most recent turn ended (clean vs aborted). Lets the renderer distinguish done from done_cancelled.
        "lastTerminalEvent" if is_none => pub last_terminal_event: Option<AgentRegistryLiveTargetEntryLastTerminalEvent>,
        /// Model identifier currently selected for the session
        "model" if is_none => pub model: Option<String>,
        /// Operating-system pid of the process owning this entry
        "pid" => pub pid: i64,
        /// TCP port the entry's JSON-RPC server is listening on
        "port" => pub port: i64,
        /// Registry entry schema version (1 = ui-server, 2 = managed-server)
        "schemaVersion" => pub schema_version: i64,
        /// Session ID of the foreground session for this entry
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Friendly session name (when set)
        "sessionName" if is_none => pub session_name: Option<String>,
        /// ISO 8601 timestamp captured at registration
        "startedAt" => pub started_at: String,
        /// Coarse lifecycle status of the foreground session
        "status" if is_none => pub status: Option<AgentRegistryLiveTargetEntryStatus>,
        /// Monotonic per-publisher revision counter incremented on every status update. Lets watchers detect transient flips.
        "statusRevision" if is_none => pub status_revision: Option<i64>,
        /// Connection token (null when the target is unauthenticated)
        #[doc(hidden)]
        "token" if is_none => pub(crate) token: Option<String>,
    }

    /// Live agent metadata without connection credentials.
    pub struct AgentRegistryListEntriesResult {
        /// The live local agents.
        "entries" => pub entries: Vec<AgentRegistryLiveTargetEntry>,
        /// The discovery failure, if any.
        "error" if is_none => pub error: Option<AgentRegistryError>,
    }

    /// The location of a local agent registry.
    pub struct AgentRegistryLocationRequest {
        /// Explicit Copilot home, or absent to use the home directory.
        "copilotHome" if is_none => pub copilot_home: Option<String>,
        /// The caller's home directory.
        "homeDir" => pub home_dir: String,
    }

    /// Canonical process-log discovery outcome; populated from spawnLiveTarget.
    pub struct AgentRegistryLogCapture {
        /// Whether a canonical process log was discovered for this managed spawn
        "enabled" => pub enabled: bool,
        /// Why no canonical process log could be opened for this managed spawn (set only when enabled is false)
        "openError" if is_none => pub open_error: Option<String>,
        /// Categorized reason no canonical process log could be opened (set only when enabled is false)
        "openErrorReason" if is_none => pub open_error_reason: Option<AgentRegistryLogCaptureOpenErrorReason>,
        /// Absolute path to the managed spawn's process-`<timestamp>`-`<pid>`.log file (only set when enabled)
        "path" if is_none => pub path: Option<String>,
    }

    /// A local agent entry identified by its publisher.
    pub struct AgentRegistryPidRequest {
        /// Explicit Copilot home, or absent to use the home directory.
        "copilotHome" if is_none => pub copilot_home: Option<String>,
        /// The caller's home directory.
        "homeDir" => pub home_dir: String,
        /// The publisher's process identifier.
        "pid" => pub pid: i64,
    }

    /// The outcome of removing a registry entry, with no success payload.
    pub struct AgentRegistryRemoveEntryResult {
        /// The operation failure, if any.
        "error" if is_none => pub error: Option<AgentRegistryError>,
    }

    /// `child_process.spawn` itself failed before the child entered the registry.
    pub struct AgentRegistrySpawnError {
        /// Underlying errno code (e.g. ENOENT, EACCES) when available
        "code" if is_none => pub code: Option<String>,
        /// Discriminator: child_process.spawn itself failed
        "kind" => pub kind: AgentRegistrySpawnErrorKind,
        /// Human-readable error message
        "message" => pub message: String,
    }

    /// Spawn succeeded but the child did not publish a matching managed-server entry within the timeout.
    pub struct AgentRegistrySpawnRegistryTimeout {
        /// Process ID of the orphaned child (so the caller can offer 'kill the pid' guidance)
        "childPid" => pub child_pid: i64,
        /// Discriminator: spawn succeeded but child never registered
        "kind" => pub kind: AgentRegistrySpawnRegistryTimeoutKind,
        /// Per-spawn log-capture outcome; populated from spawnLiveTarget.
        "logCapture" if is_none => pub log_capture: Option<AgentRegistryLogCapture>,
    }

    /// Inputs to spawn a managed-server child via the controller's spawn delegate.
    pub struct AgentRegistrySpawnRequest {
        /// Custom or built-in agent name (e.g. 'explore'). When omitted, the child uses its own default.
        "agentName" if is_none => pub agent_name: Option<String>,
        /// Working directory for the spawned child (must be an existing directory)
        "cwd" => pub cwd: String,
        /// Optional first user message. Forwarded to the caller (the CLI's spawn wrapper sends it post-attach via the standard LocalRpcSession.send path).
        "initialPrompt" if is_none => pub initial_prompt: Option<String>,
        /// Model identifier to apply to the new session
        "model" if is_none => pub model: Option<String>,
        /// Friendly session name. Must satisfy validateSessionName: non-empty, no leading/trailing whitespace, <=100 chars, no control chars, no double quotes.
        "name" if is_none => pub name: Option<String>,
        /// Permission posture for the new session. 'yolo' requires the controller-local session to currently be in allow-all mode.
        "permissionMode" if is_none => pub permission_mode: Option<AgentRegistrySpawnPermissionMode>,
    }

    /// Managed-server child was spawned and registered successfully.
    pub struct AgentRegistrySpawnSpawned {
        /// Full registry entry for the spawned child. Lets the controller call `handleLiveTargetSelected(entry)` directly without re-reading the registry (avoids a TOCTOU window).
        "entry" => pub entry: AgentRegistryLiveTargetEntry,
        /// If the delegate attempted to send the initial prompt and failed, the categorized error message.
        "initialPromptError" if is_none => pub initial_prompt_error: Option<String>,
        /// Whether the delegate already sent the initial prompt. Always omitted in the current wiring: the controller sends the prompt post-attach via the standard LocalRpcSession.send path.
        "initialPromptSent" if is_none => pub initial_prompt_sent: Option<bool>,
        /// Discriminator: managed-server child spawned successfully
        "kind" => pub kind: AgentRegistrySpawnSpawnedKind,
        /// Per-spawn log-capture outcome; populated from spawnLiveTarget.
        "logCapture" if is_none => pub log_capture: Option<AgentRegistryLogCapture>,
    }

    /// Synchronous pre-validation rejected the spawn request.
    pub struct AgentRegistrySpawnValidationError {
        /// Which parameter field was invalid. Omitted when the rejection is not field-specific.
        "field" if is_none => pub field: Option<AgentRegistrySpawnValidationErrorField>,
        /// Discriminator: synchronous pre-validation rejected the request
        "kind" => pub kind: AgentRegistrySpawnValidationErrorKind,
        /// Human-readable explanation; safe to surface in the UI banner. Never logged to unrestricted telemetry.
        "message" => pub message: String,
        /// Categorized reason for the rejection. Low-cardinality enum so telemetry can aggregate by reason without leaking raw paths or agent/model names.
        "reason" => pub reason: AgentRegistrySpawnValidationErrorReason,
    }

    /// Custom agents available to the session after reloading definitions from disk.
    pub struct AgentReloadResult {
        /// Reloaded custom agents
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// An agent file to create without replacing an existing file.
    pub struct AgentsCreateFileRequest {
        /// The agent description.
        "description" => pub description: String,
        /// Enabled groups. Omit for all tools; an empty list enables no tools.
        "enabledCategories" if is_none => pub enabled_categories: Option<Vec<AgentToolCategoryId>>,
        /// The agent instructions.
        "instructions" => pub instructions: String,
        /// The directory owner.
        "location" => pub location: AgentFileLocation,
        /// The display name used to derive the filename.
        "name" => pub name: String,
        /// The project root.
        "projectPath" => pub project_path: String,
        /// The user configuration root.
        "userConfigDir" => pub user_config_dir: String,
    }

    /// The models a custom agent asks for, and the models actually available.
    pub(crate) struct AgentsCustomAgentInitialModelDecisionParams {
        /// The agent's declared `model:` entry, serialized. A single name or an ordered list of acceptable names.
        "agentModelsJson" => pub agent_models_json: String,
        /// The models available to this session, serialized in the shape the model list carries.
        "availableModelsJson" => pub available_models_json: String,
    }

    /// The model to switch to, and the warning to show when the agent's preference could not be met.
    pub(crate) struct AgentsCustomAgentInitialModelDecisionResult {
        /// The reasoning effort attached to the selected model preference. Absent when that preference does not specify an effort.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// The first available model that matches the agent's preferences. Absent when none of the requested models is available.
        "targetModel" if is_none => pub target_model: Option<String>,
        /// What to tell the user about an unmet preference. Absent when the preference was met. A warning with no `targetModel` means the agent's models are all unavailable.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Optional project paths to include in agent discovery.
    pub struct AgentsDiscoverRequest {
        /// Explicit discovery-only agent roots, separate from customAgents and filesystem grants. Available without ambient discovery, subject to managed/source disables. Relative paths resolve against the request's effective working directory when supplied. Null and omission are equivalent; an empty array contributes no explicit roots.
        "agentDirectories" if is_none => pub agent_directories: Option<Vec<String>>,
        /// When true, omit the host's agents (the user-level agent directory and all plugin agents), leaving only project and remote agents. For multitenant deployments.
        "excludeHostAgents" if is_none => pub exclude_host_agents: Option<bool>,
        /// Optional list of project directory paths to scan for project-scoped agents. When omitted or empty, no project is scanned: user-level and globally enabled plugin agents are still returned, but agents of a plugin enabled only in a repository's settings are not.
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
    }

    /// Name of the custom agent to select for subsequent turns.
    pub struct AgentSelectRequest {
        /// Name of the custom agent to select
        "name" => pub name: String,
    }

    /// The newly selected custom agent.
    pub struct AgentSelectResult {
        /// The newly selected custom agent
        "agent" => pub agent: AgentInfo,
    }

    /// An in-memory authored prompt override for an available agent.
    pub struct AgentSetPromptRequest {
        /// Stable effective agent id. Plugin namespace separators are normalized.
        "id" => pub id: String,
        /// Replacement authored prompt. Empty text is valid.
        "prompt" => pub prompt: String,
    }

    /// Agent content to render without file access.
    pub struct AgentsGenerateFileContentRequest {
        /// The agent description.
        "description" => pub description: String,
        /// The agent instructions.
        "instructions" => pub instructions: String,
        /// The display name.
        "name" => pub name: String,
        /// Tool names to emit. Omit for all tools; an empty list enables no tools.
        "tools" if is_none => pub tools: Option<Vec<String>>,
    }

    /// Rendered agent Markdown.
    pub struct AgentsGenerateFileContentResult {
        /// The complete agent file content.
        "content" => pub content: String,
    }

    /// The feature flags to evaluate shipped agents against.
    pub(crate) struct AgentsGetAvailableBuiltinsRequest {
        /// The surface asking, which gates agents that only apply to one client. Omit or pass null to apply no client filter.
        "context" if is_none => pub context: Option<String>,
        /// Feature flag values keyed by name, evaluated with the runtime's truthiness rules. Omit or pass null for no flags.
        "featureFlags" if is_none => pub feature_flags: Option<HashMap<String, serde_json::Value>>,
        /// Flag overrides keyed by name. A null entry uses the corresponding base flag; false explicitly disables it. Omit or pass null for no overrides.
        "overrides" if is_none => pub overrides: Option<HashMap<String, serde_json::Value>>,
    }

    /// A shipped agent, named and described.
    pub(crate) struct BuiltinAgentSummary {
        /// One-line description of what the agent does.
        "description" => pub description: String,
        /// The agent name, as it appears in `getBuiltins`.
        "name" => pub name: String,
    }

    /// The shipped agents available under the requested flags.
    pub(crate) struct AgentsGetAvailableBuiltinsResult {
        /// Available shipped agents, in the runtime's own order.
        #[doc(hidden)]
        "agents" => pub(crate) agents: Vec<BuiltinAgentSummary>,
    }

    /// The shipped agent whose definition to load.
    pub(crate) struct AgentsGetBuiltinDefinitionRequest {
        /// The agent name, which must be one of `getBuiltins`'s `yamlBasedNames`. A name outside that list is special-cased in code and has no definition, and is reported as an error rather than as an empty definition.
        "name" => pub name: String,
    }

    /// One shipped agent's definition.
    pub(crate) struct AgentsGetBuiltinDefinitionResult {
        /// The agent's definition, serialized as JSON. It carries the authored keys plus the runtime's projected `__nativeCustomAgent` view of the same agent. It is a string rather than an object because the runtime parses it with the agent schema's tolerant shape, which accepts keys this contract does not name.
        "definitionJson" => pub definition_json: String,
    }

    /// The shipped agent whose listing entry to load.
    pub(crate) struct AgentsGetBuiltinListingDefinitionRequest {
        /// The agent name, taken from `getAvailableBuiltins`. Unlike `getBuiltinDefinition`, the agent that `getBuiltins` reports as special-cased rather than YAML-based is answered here too, from its in-code definition.
        "name" => pub name: String,
    }

    /// One shipped agent, projected for a listing.
    pub(crate) struct AgentsGetBuiltinListingDefinitionResult {
        /// The agent projected as a custom agent, serialized as JSON. It is a string rather than an object for the same reason as `getBuiltinDefinition`: the runtime parses the underlying definition with the agent schema's tolerant shape, which accepts keys this contract does not name.
        "definitionJson" => pub definition_json: String,
    }

    /// The agents this runtime ships, named so a consumer can tell them apart from authored ones.
    pub(crate) struct AgentsGetBuiltinsResult {
        /// The subset of `names` a user is allowed to turn off. A shipped agent outside this list is always active and a client should not offer a toggle for it.
        "disableableNames" => pub disableable_names: Vec<String>,
        /// Every agent name this runtime ships.
        "names" => pub names: Vec<String>,
        /// The subset of `names` defined by a shipped YAML definition. The remainder are special-cased in code and have no definition to load.
        "yamlBasedNames" => pub yaml_based_names: Vec<String>,
    }

    /// Optional project paths to include when enumerating agent discovery directories.
    pub struct AgentsGetDiscoveryPathsRequest {
        /// Explicit discovery-only agent roots to enumerate, including configured missing directories. Relative paths resolve against the request's effective working directory when supplied. These are not filesystem grants or preferred creation targets. Null and omission are equivalent.
        "agentDirectories" if is_none => pub agent_directories: Option<Vec<String>>,
        /// When true, omit the host's user-level agent directory, leaving only project directories. For multitenant deployments (mirrors `discover`'s `excludeHostAgents`).
        "excludeHostAgents" if is_none => pub exclude_host_agents: Option<bool>,
        /// Optional list of project directory paths. When omitted or empty, only the user-level directory is returned.
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
    }

    /// A selectable agent tool group.
    pub struct AgentToolCategory {
        /// The stable, closed category identifier.
        "id" => pub id: AgentToolCategoryId,
        /// The display label.
        "label" => pub label: String,
        /// Tool names in their canonical order.
        "tools" => pub tools: Vec<String>,
    }

    /// The canonical tool groups in display order.
    pub struct AgentsListToolCategoriesResult {
        /// The selectable tool groups.
        "categories" => pub categories: Vec<AgentToolCategory>,
    }

    /// An agent Markdown file to read.
    pub struct AgentsLoadFilePromptRequest {
        /// Path of the agent Markdown file.
        "path" => pub path: String,
    }

    /// The authored prompt of an agent file.
    pub struct AgentsLoadFilePromptResult {
        /// The Markdown body after the frontmatter.
        "prompt" => pub prompt: String,
    }

    /// Agent Markdown to validate without file access or session state.
    pub(crate) struct AgentsParseMarkdownRequest {
        /// The complete agent Markdown, including its frontmatter.
        "markdown" => pub markdown: String,
    }

    /// The authored values and parser defaults of an agent Markdown document.
    pub(crate) struct ParsedAgentMarkdown {
        /// Whether to defer tool loading.
        "deferredToolLoading" if is_none => pub deferred_tool_loading: Option<bool>,
        /// The required agent description.
        "description" => pub description: String,
        /// Whether model-driven invocation is disabled. Defaults to false.
        "disableModelInvocation" => pub disable_model_invocation: bool,
        /// The display name, which defaults to the authored name.
        "displayName" => pub display_name: String,
        /// Authored GitHub configuration, including additional authored properties.
        "github" if is_none => pub github: Option<HashMap<String, serde_json::Value>>,
        /// Normalized declarative hook actions, keyed by event name.
        "hooks" if is_none => pub hooks: Option<HashMap<String, Vec<HashMap<String, serde_json::Value>>>>,
        /// Whether to include repository custom instructions.
        "includeCustomInstructions" if is_none => pub include_custom_instructions: Option<bool>,
        /// Materialized MCP server configurations, keyed by server name.
        "mcpServers" if is_none => pub mcp_servers: Option<HashMap<String, serde_json::Value>>,
        /// The scalar model name, absent when the author supplied a list.
        "model" if is_none => pub model: Option<String>,
        /// Whether authored models are preferences or required constraints.
        "modelPolicy" if is_none => pub model_policy: Option<AgentModelPolicy>,
        /// Authored model names in priority order, including a scalar as one entry.
        "models" if is_none => pub models: Option<Vec<String>>,
        /// The authored name, or the parser's empty default.
        "name" => pub name: String,
        /// The Markdown body after the frontmatter.
        "prompt" => pub prompt: String,
        /// The authored reasoning effort.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Skill names to preload.
        "skills" if is_none => pub skills: Option<Vec<String>>,
        /// Whether the authored tool list is strict.
        "strictToolsList" if is_none => pub strict_tools_list: Option<bool>,
        /// Allowed tool names. The default is all tools.
        "tools" => pub tools: Vec<String>,
        /// Whether users can select the agent. Defaults to true.
        "userInvocable" => pub user_invocable: bool,
    }

    /// Accepts one metadata attempt under the bound session's model, provider, and renewable credential owner.
    pub(crate) struct AgentStartMetadataGenerationRequest {
        /// The displayed models. Omission uses the session cache; an empty list remains empty before BYOK models are merged.
        #[doc(hidden)]
        "availableModels" if is_none => pub(crate) available_models: Option<Vec<AgentMetadataModel>>,
        /// The user's description of the agent to create.
        "description" => pub description: String,
    }

    /// A proposed agent name.
    pub struct AgentsValidateNameRequest {
        /// The name to check for a usable filename.
        "name" => pub name: String,
    }

    /// Whether the name produces a nonempty filename.
    pub struct AgentsValidateNameResult {
        /// True when the name contains an ASCII letter or digit.
        "valid" => pub valid: bool,
    }

    /// Identifiers of a custom agent available to the caller.
    pub struct SpawnValidatableAgent {
        /// Optional namespaced agent identifier.
        "id" if is_none => pub id: Option<String>,
        /// Agent name.
        "name" => pub name: String,
    }

    /// Caller-visible agent identifiers for spawn validation. This operation does not load agents.
    pub struct AgentsValidateSpawnAgentNameRequest {
        /// Builtin names available in the caller's context.
        "builtinNames" => pub builtin_names: Vec<String>,
        /// Custom agents already loaded by the caller.
        "customAgents" => pub custom_agents: Vec<SpawnValidatableAgent>,
        /// Requested agent name or identifier.
        "name" => pub name: String,
    }

    /// Agent-name validation outcome. A rejection includes its reason and display message.
    pub struct AgentsValidateSpawnAgentNameResult {
        /// Display message, absent on success.
        "message" if is_none => pub message: Option<String>,
        /// Whether the name matches an available identifier.
        "ok" => pub ok: bool,
        /// Rejection category, absent on success.
        "reason" if is_none => pub reason: Option<SpawnAgentNameValidationReason>,
    }

    /// Local working directory to validate before spawn.
    pub struct AgentsValidateSpawnCwdRequest {
        /// Path to stat on the runtime host.
        "cwd" => pub cwd: String,
    }

    /// Working directory validation outcome. All stat errors produce cwd-not-found.
    pub struct AgentsValidateSpawnCwdResult {
        /// Display message, absent on success.
        "message" if is_none => pub message: Option<String>,
        /// Whether the path exists and is a directory.
        "ok" => pub ok: bool,
        /// Rejection category, absent on success.
        "reason" if is_none => pub reason: Option<SpawnCwdValidationReason>,
    }

    /// Authenticates pending protected resources with the connection's renewable credential source.
    pub struct AhpConnectionAuthenticateRequest {
        /// Opaque connection identifier.
        "connectionId" => pub connection_id: String,
        /// Additional resources to authenticate. An omitted list is empty.
        "extraResources" if is_none => pub extra_resources: Option<Vec<String>>,
    }

    /// Seeds a model selection on a newly created AHP session.
    pub struct AhpConnectionModelSelection {
        /// Provider-defined model configuration.
        "config" if is_none => pub config: Option<HashMap<String, serde_json::Value>>,
        /// Host-advertised model identifier.
        "id" => pub id: String,
    }

    /// Seeds project provisioning on a newly created AHP session.
    pub struct AhpConnectionProjectOptions {
        /// Optional branch for the session worktree.
        "baseBranch" if is_none => pub base_branch: Option<String>,
        /// Credential-free HTTPS clone URL.
        "cloneUrl" => pub clone_url: String,
    }

    /// Options understood by the remote AHP session source.
    pub struct AhpConnectionSessionOptions {
        /// Agent-specific initial configuration.
        "config" if is_none => pub config: Option<HashMap<String, serde_json::Value>>,
        /// Initial model selection.
        "model" if is_none => pub model: Option<AhpConnectionModelSelection>,
        /// Optional project to provision before session creation.
        "project" if is_none => pub project: Option<AhpConnectionProjectOptions>,
        /// Host-advertised agent provider.
        "provider" if is_none => pub provider: Option<String>,
        /// UUID for the created session. Omission picks a fresh one. A Mission Control multiplayer
        /// task passes its allocated root session ID, which other participants' clients bind to.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Directory on the remote host. Omission uses its default.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Creates a session at the remote source, not a local SDK attachment.
    pub struct AhpConnectionCreateSessionRequest {
        /// Owned outgoing connection identifier.
        "connectionId" => pub connection_id: String,
        /// Source-side creation options.
        "options" if is_none => pub options: Option<AhpConnectionSessionOptions>,
        /// Optional initial turn text.
        "text" if is_none => pub text: Option<String>,
    }

    /// Disposes a remote source session for every attached client.
    pub struct AhpConnectionDisposeSessionRequest {
        /// Owned outgoing connection identifier.
        "connectionId" => pub connection_id: String,
        /// Remote AHP session URI.
        "sessionUri" => pub session_uri: String,
    }

    /// Opens a diagnostic log before outgoing authentication starts.
    pub struct AhpConnectionLogOpenRequest {
        /// Serialized environment metadata for the log header.
        "environmentJson" => pub environment_json: String,
        /// Absolute destination for the connection log.
        "path" => pub path: String,
        /// Initial values to redact, in addition to the runtime's live secret filter.
        "secretValues" => pub secret_values: Vec<String>,
    }

    /// Appends a redacted diagnostic message to a connection log.
    pub struct AhpConnectionLogWriteRequest {
        /// Opaque connection-owned log identifier.
        "logId" => pub log_id: String,
        /// Diagnostic text to redact and append.
        "message" => pub message: String,
    }

    /// Selects an outgoing connection owned by this SDK connection.
    pub struct AhpConnectionRequest {
        /// Opaque identifier returned by ahp.connections.create.
        "connectionId" => pub connection_id: String,
    }

    /// The outcome for one protected resource.
    pub struct AhpConnectionResourceAuthResult {
        /// Failure detail when the host rejected the credential.
        "error" if is_none => pub error: Option<String>,
        /// Whether the host accepted the credential.
        "ok" => pub ok: bool,
        /// Protected resource URI.
        "resource" => pub resource: String,
    }

    /// Selects a remote source session without opening a session subscription.
    pub struct AhpConnectionSelectSessionRequest {
        /// Owned outgoing connection identifier.
        "connectionId" => pub connection_id: String,
        /// Optional session identifier. Omission selects the host's default session.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// One request-owned admission decision, sent only to its originating SDK connection.
    pub(crate) struct AhpSessionAdmissionCallbackRequest {
        /// Invocation identity supplied by the same client that owns the send.
        "admissionId" => pub admission_id: String,
        /// Recheck a deferred guard, or acknowledge the final irreversible admission.
        #[doc(hidden)]
        "phase" => pub(crate) phase: AhpSessionAdmissionPhase,
    }

    /// A decision for one callback, with JavaScript errors retained by its originating client.
    pub(crate) struct AhpSessionAdmissionCallbackResult {
        /// Whether this invocation may cross the requested admission boundary.
        "allowed" => pub allowed: bool,
    }

    /// Attaches a runtime session facade to an existing AHP session.
    pub struct AhpSessionAttachRequest {
        /// Connection returned by ahp.connections.create, owned by this caller.
        "connectionId" => pub connection_id: String,
        /// Controller feature service configuration, without live native handles.
        "featureFlagServiceJson" => pub feature_flag_service_json: String,
        /// Serialized session options. The runtime retains its existing auth owner.
        "optionsJson" => pub options_json: String,
        /// Controller working directory used only by local UI services.
        "processWorkingDirectory" => pub process_working_directory: String,
        /// Session URI advertised by that connection's host.
        "sessionUri" => pub session_uri: String,
    }

    /// Host timestamps and title for the attached session.
    pub struct AhpSessionMetadata {
        /// Host modification time in ISO 8601 format.
        "modifiedTime" => pub modified_time: String,
        /// Runtime identity used by all standard session methods.
        "sessionId" => pub session_id: SessionId,
        /// Host creation time in ISO 8601 format.
        "startTime" => pub start_time: String,
        /// Host session title.
        "summary" if is_none => pub summary: Option<String>,
    }

    /// Releases this caller's runtime facade without disposing the host's session.
    pub struct AhpSessionDetachRequest {
        /// Lease returned to this facade by attachSession.
        "attachmentId" => pub attachment_id: String,
        /// Runtime session identity returned by ahp.connections.attachSession.
        "sessionId" => pub session_id: SessionId,
    }

    /// Request for one phase of replacing an attached session's transport subscription.
    pub struct AhpSessionLeaseRequest {
        /// Release or restore operation for the caller's attachment lease.
        "phase" => pub phase: serde_json::Value,
    }

    /// Runtime generation that fences the two subscription replacement phases.
    pub struct AhpSessionLeaseResult {
        /// Generation released or restored by this operation.
        "generation" => pub generation: i64,
    }

    /// Reads the host-owned collaboration and pending-request projection.
    pub struct AhpSessionProjectionRequest {
        /// Last observed revision. An unchanged projection waits for an update.
        "afterRevision" if is_none => pub after_revision: Option<i64>,
    }

    /// A read-only host projection for clients with synchronous render paths.
    pub struct AhpSessionProjectionResult {
        /// Whether this attachment has closed.
        "closed" => pub closed: bool,
        /// Monotonic revision within this attachment.
        "revision" => pub revision: i64,
        /// Serialized collaboration, approval, and pending-request snapshot.
        "snapshotJson" => pub snapshot_json: String,
    }

    /// Publishes this client's collaboration state through the AHP host.
    pub struct AhpSessionPublishRequest {
        /// Latest composer text, when the composer changes.
        "draftText" if is_none => pub draft_text: Option<String>,
        /// Serialized peer view, when the visible surfaces change.
        "viewJson" if is_none => pub view_json: Option<String>,
    }

    /// One trusted CLI host's message and its invocation-local admission identity.
    pub(crate) struct AhpSessionSendAdmissionRequest {
        /// Opaque identity registered by the originating client before this request.
        "admissionId" => pub admission_id: String,
        /// Serialized canonical SendRequest, including clientTurnId and all supplied message options.
        /// The runtime validates these options and owns their preparation and routing.
        "requestJson" => pub request_json: String,
    }

    /// Blob attachment with inline base64-encoded data
    pub struct AttachmentBlob {
        /// Content-addressed id of the session.binary_asset record holding this attachment's model-facing bytes (e.g. "sha256:..."). Present in persisted events and in history reads with binaryReferences 'keep', which omit data; read the bytes with sessions.readBinaryAsset. Absent from other external reads, which return data instead.
        "assetId" if is_none => pub asset_id: Option<String>,
        /// Decoded byte length of the attachment's model-facing bytes. Present alongside assetId.
        "byteLength" if is_none => pub byte_length: Option<i64>,
        /// Base64-encoded content. Present on input and for external consumers; replaced by an `assetId` reference in persisted events when interned to a content-addressed asset. A history read with binaryReferences 'keep' returns that reference without data.
        "data" if is_none => pub data: Option<String>,
        /// User-facing display name for the attachment
        "displayName" if is_none => pub display_name: Option<String>,
        /// MIME type of the inline data
        "mimeType" => pub mime_type: String,
        /// Internal: why model-facing bytes are absent from persistence. Absent externally.
        "omittedReason" if is_none => pub omitted_reason: Option<OmittedBinaryOmittedReason>,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentBlobType,
    }

    /// Directory attachment
    pub struct AttachmentDirectory {
        /// User-facing display name for the attachment
        "displayName" => pub display_name: String,
        /// Absolute directory path
        "path" => pub path: String,
        /// Frozen rendered line this attachment contributed to the `<tagged_files>` prompt block (e.g. "* /path (12 items)"). Captured at send time so resumed history reproduces the exact text the model saw, independent of later filesystem changes.
        "taggedFilesEntry" if is_none => pub tagged_files_entry: Option<String>,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentDirectoryType,
    }

    /// Structured context contributed by an extension. Composer pills displayed in the host are forwarded back through session.send.attachments, then rendered into the model prompt as an <extension_context> XML block.
    pub struct AttachmentExtensionContext {
        /// Provider-local canvas identifier when the push was bound to a canvas instance
        "canvasId" if is_none => pub canvas_id: Option<String>,
        /// ISO 8601 timestamp captured by the runtime when the push was accepted
        "capturedAt" => pub captured_at: String,
        /// Owning extension identifier. Runtime-derived from the caller's connection when produced via session.extensions.sendAttachmentsToMessage; preserved verbatim on subsequent transports.
        "extensionId" => pub extension_id: String,
        /// Open canvas instance identifier when the push was bound to a canvas instance
        "instanceId" if is_none => pub instance_id: Option<String>,
        /// Caller-supplied JSON payload
        "payload" if is_none => pub payload: Option<serde_json::Value>,
        /// Optional provider-reported sensitivity label. Attachment metadata only; never included in model context or used for access control.
        #[doc = experimental_type_docs!()]
        "sensitivityLabel" if is_none => pub sensitivity_label: Option<SensitivityLabel>,
        /// Human-readable composer pill label
        "title" => pub title: String,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentExtensionContextType,
    }

    /// File attachment
    pub struct AttachmentFile {
        /// Internal: content-addressed id of the session.binary_asset event holding this attachment's model-facing bytes (e.g. "sha256:..."). Absent externally.
        "assetId" if is_none => pub asset_id: Option<String>,
        /// Internal: decoded byte length of the attachment's model-facing bytes. Absent externally.
        "byteLength" if is_none => pub byte_length: Option<i64>,
        /// User-facing display name for the attachment
        "displayName" => pub display_name: String,
        /// Optional line range to scope the attachment to a specific section of the file
        "lineRange" if is_none => pub line_range: Option<AttachmentFileLineRange>,
        /// Internal: MIME type of the file's model-facing bytes (post-resize for images). Set when the file's bytes are interned to an asset. Absent externally.
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Internal: why model-facing bytes are absent from persistence. Absent externally.
        "omittedReason" if is_none => pub omitted_reason: Option<OmittedBinaryOmittedReason>,
        /// Absolute file path
        "path" => pub path: String,
        /// Frozen rendered line this attachment contributed to the `<tagged_files>` prompt block (e.g. "* /path (123 lines)"). Captured at send time so resumed history reproduces the exact text the model saw, independent of later filesystem changes. Present only for attachments routed to `<tagged_files>` (mutually exclusive with assetId, which marks bytes sent natively).
        "taggedFilesEntry" if is_none => pub tagged_files_entry: Option<String>,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentFileType,
    }

    /// Pointer to a GitHub Actions job.
    pub struct AttachmentGitHubActionsJob {
        /// Terminal conclusion of the job when finished (e.g., success, failure, cancelled). Absent for in-progress jobs.
        "conclusion" if is_none => pub conclusion: Option<String>,
        /// Job id within the workflow run
        "jobId" => pub job_id: i64,
        /// Display name of the job
        "jobName" => pub job_name: String,
        /// Repository the workflow run belongs to
        "repo" => pub repo: GitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubActionsJobType,
        /// URL to the job on GitHub
        "url" => pub url: String,
        /// Display name of the workflow the job ran in
        "workflowName" => pub workflow_name: String,
    }

    /// Pointer to a GitHub commit.
    pub struct AttachmentGitHubCommit {
        /// First line of the commit message
        "message" => pub message: String,
        /// Full commit SHA
        "oid" => pub oid: String,
        /// Repository the commit belongs to
        "repo" => pub repo: GitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubCommitType,
        /// URL to the commit on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a file in a GitHub repository at a specific ref.
    pub struct AttachmentGitHubFile {
        /// Repository-relative path to the file
        "path" => pub path: String,
        /// Git ref the file is read at (branch, tag, or commit SHA)
        "ref" => pub r#ref: String,
        /// Repository the file lives in
        "repo" => pub repo: GitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubFileType,
        /// URL to the file on GitHub
        "url" => pub url: String,
    }

    /// One side of a file diff (head or base)
    pub struct AttachmentGitHubFileDiffSide {
        /// Repository-relative path to the file
        "path" => pub path: String,
        /// Git ref (branch, tag, or commit SHA) the file is read at
        "ref" => pub r#ref: String,
        /// Repository the file lives in
        "repo" => pub repo: GitHubRepoRef,
    }

    /// Pointer to a single-file diff. At least one of `head` and `base` must be present.
    pub struct AttachmentGitHubFileDiff {
        /// File location on the base side of the diff. Absent for additions.
        "base" if is_none => pub base: Option<AttachmentGitHubFileDiffSide>,
        /// File location on the head side of the diff. Absent for deletions.
        "head" if is_none => pub head: Option<AttachmentGitHubFileDiffSide>,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubFileDiffType,
        /// URL to the diff on GitHub (e.g., a commit, compare, or PR-file URL)
        "url" => pub url: String,
    }

    /// GitHub issue, pull request, or discussion reference
    pub struct AttachmentGitHubReference {
        /// Issue, pull request, or discussion number
        "number" => pub number: i64,
        /// Type of GitHub reference
        "referenceType" => pub reference_type: AttachmentGitHubReferenceType,
        /// Current state of the referenced item (e.g., open, closed, merged)
        "state" => pub state: String,
        /// Title of the referenced item
        "title" => pub title: String,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubReferenceType,
        /// URL to the referenced item on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a GitHub release.
    pub struct AttachmentGitHubRelease {
        /// Human-readable release name
        "name" => pub name: String,
        /// Repository the release belongs to
        "repo" => pub repo: GitHubRepoRef,
        /// Git tag the release is anchored to
        "tagName" => pub tag_name: String,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubReleaseType,
        /// URL to the release on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a GitHub repository.
    pub struct AttachmentGitHubRepository {
        /// Short description of the repository
        "description" if is_none => pub description: Option<String>,
        /// Git ref this attachment is anchored at (branch, tag, or commit). When absent the default branch is implied.
        "ref" if is_none => pub r#ref: Option<String>,
        /// Repository pointer
        "repo" => pub repo: GitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubRepositoryType,
        /// URL to the repository on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a line range inside a file in a GitHub repository.
    pub struct AttachmentGitHubSnippet {
        /// Line range the snippet covers
        "lineRange" => pub line_range: AttachmentFileLineRange,
        /// Repository-relative path to the file
        "path" => pub path: String,
        /// Git ref the file is read at (branch, tag, or commit SHA)
        "ref" => pub r#ref: String,
        /// Repository the file lives in
        "repo" => pub repo: GitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubSnippetType,
        /// URL to the snippet on GitHub (with line anchor)
        "url" => pub url: String,
    }

    /// One side of a tree comparison (head or base)
    pub struct AttachmentGitHubTreeComparisonSide {
        /// Repository the revision belongs to
        "repo" => pub repo: GitHubRepoRef,
        /// Git revision (branch, tag, or commit SHA)
        "revision" => pub revision: String,
    }

    /// Pointer to a comparison between two git revisions.
    pub struct AttachmentGitHubTreeComparison {
        /// Base side of the comparison
        "base" => pub base: AttachmentGitHubTreeComparisonSide,
        /// Head side of the comparison
        "head" => pub head: AttachmentGitHubTreeComparisonSide,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubTreeComparisonType,
        /// URL to the comparison on GitHub
        "url" => pub url: String,
    }

    /// Generic GitHub URL reference.
    pub struct AttachmentGitHubUrl {
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentGitHubUrlType,
        /// URL to the GitHub resource
        "url" => pub url: String,
    }

    /// Position range of the selection within the file
    pub struct AttachmentSelectionDetails {
        /// End position of the selection
        "end" => pub end: AttachmentSelectionDetailsEnd,
        /// Start position of the selection
        "start" => pub start: AttachmentSelectionDetailsStart,
    }

    /// Code selection attachment from an editor
    pub struct AttachmentSelection {
        /// User-facing display name for the selection
        "displayName" => pub display_name: String,
        /// Absolute path to the file containing the selection
        "filePath" => pub file_path: String,
        /// Position range of the selection within the file
        "selection" => pub selection: AttachmentSelectionDetails,
        /// The selected text content
        "text" => pub text: String,
        /// Attachment type discriminator
        "type" => pub r#type: AttachmentSelectionType,
    }

    /// An ID-bound reference to an eligible live session. Supplies identity context only, without sending a message, reading history, or granting permission.
    pub struct AttachmentSessionReference {
        /// User-visible mention label captured when the reference was selected.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Character offset of the selected mention in the displayed prompt.
        "mentionIndex" if is_none => pub mention_index: Option<i64>,
        /// Stable identity of the selected session, never resolved from its title.
        "sessionId" => pub session_id: SessionId,
        /// Attachment type discriminator.
        "type" => pub r#type: AttachmentSessionReferenceType,
    }

    /// Result of applying the ordinary session-idle Autopilot continuation decision.
    pub struct AutopilotEvaluateIdleContinuationResult {
        /// Applied continuation outcome.
        "outcome" => pub outcome: AutopilotEvaluateIdleContinuationOutcome,
    }

    /// Canonical runtime state for the session's current autopilot objective.
    pub struct AutopilotObjectiveGetStateResult {
        /// Current objective state, or `null` when the session has no objective.
        "state" => pub state: Option<AutopilotObjectiveState>,
    }

    /// Client-resolved preference for retaining autopilot mode after objective completion or pause.
    pub struct AutopilotObjectiveSetStayInAutopilotRequest {
        /// Whether an objective's requested return to interactive mode is suppressed.
        "value" => pub value: bool,
    }

    /// Lists models eligible for local use before a chat session exists.
    pub struct AzureMlCatalogRequest {
        /// Ask for the staff registry; the server also verifies its own authenticated identity.
        "includeDev" => pub include_dev: bool,
        /// An explicit user refresh retries a cached sign-in failure.
        "retryMode" if is_none => pub retry_mode: Option<AzureMlCatalogRetryMode>,
    }

    /// License published with an eligible Azure ML model.
    pub struct AzureMlLicense {
        /// Bounded display label for the model license.
        "name" => pub name: String,
    }

    /// Validated local runtime requirements for an Azure ML model.
    pub struct AzureMlProfile {
        /// Sanitized model-picker display label.
        "displayName" => pub display_name: String,
        /// Published download size, when available.
        "downloadBytes" if is_none => pub download_bytes: Option<i64>,
        /// Published license, when available.
        "license" if is_none => pub license: Option<AzureMlLicense>,
        /// Maximum context window accepted by the model.
        "maxContextWindowTokens" => pub max_context_window_tokens: i64,
        /// Maximum output tokens produced by the model.
        "maxOutputTokens" => pub max_output_tokens: i64,
        /// Maximum input tokens accepted by the model.
        "maxPromptTokens" => pub max_prompt_tokens: i64,
        /// Peak disk use during installation, when available.
        "peakDiskBytes" if is_none => pub peak_disk_bytes: Option<i64>,
        /// Recommended graphics memory, when available.
        "recommendedVramBytes" if is_none => pub recommended_vram_bytes: Option<i64>,
        /// Validated local runtime configuration.
        "serveOptions" => pub serve_options: serde_json::Value,
        /// Whether the model supports tool calls.
        "supportsToolCalls" => pub supports_tool_calls: bool,
    }

    /// Redacted warning for a skipped model or registry.
    pub struct AzureMlCatalogWarning {
        /// Safe reason without signed access details.
        "kind" => pub kind: String,
        /// Model family, or `catalog` for registry-wide errors.
        "modelName" => pub model_name: String,
        /// Registry associated with the warning.
        "registry" => pub registry: AzureMlRegistry,
        /// Version, if one was available.
        "version" if is_none => pub version: Option<String>,
    }

    /// Eligible models and redacted validation warnings.
    pub struct AzureMlCatalogResult {
        /// Model versions suitable for local use.
        "models" => pub models: Vec<AzureMlModel>,
        /// Skipped model and catalog errors without sensitive access details.
        "warnings" => pub warnings: Vec<AzureMlCatalogWarning>,
    }

    /// Selects an inactive Azure ML version for cleanup.
    pub struct AzureMlDiscardRequest {
        /// Version directory under this server's Azure ML library.
        "destination" => pub destination: String,
        /// Optional connection-owned lease that spans the caller's complete family mutation.
        "leaseId" if is_none => pub lease_id: Option<String>,
    }

    /// Selects an active connection-owned download.
    pub struct AzureMlDownloadIdRequest {
        /// Identifier supplied when this connection started the download.
        "requestId" => pub request_id: RequestId,
    }

    /// Downloads a model version to its configured local library.
    pub struct AzureMlDownloadRequest {
        /// Version directory under this server's Azure ML library.
        "destination" => pub destination: String,
        /// Optional connection-owned lease that spans the caller's complete family mutation.
        "leaseId" if is_none => pub lease_id: Option<String>,
        /// Exact model-family name.
        "name" => pub name: String,
        /// Registry that owns the model.
        "registry" => pub registry: AzureMlRegistry,
        /// Unique request identifier for progress and explicit cancellation.
        "requestId" => pub request_id: RequestId,
        /// Exact published version.
        "version" => pub version: String,
    }

    /// Completed and verified Azure ML model files.
    pub struct AzureMlDownloadResult {
        /// Installed companion file paths.
        "extraFiles" => pub extra_files: Vec<String>,
        /// Published manifest path.
        "manifestPath" => pub manifest_path: String,
        /// Maximum supported local concurrency.
        "maxConcurrent" => pub max_concurrent: i64,
        /// Installed GGUF path.
        "primaryPath" => pub primary_path: String,
        /// Bytes received over the network during this run, including discarded bytes.
        "receivedBytes" if is_none => pub received_bytes: Option<i64>,
        /// Whether a partial from a prior run continued after the server accepted its range.
        "resumed" if is_none => pub resumed: Option<bool>,
        /// Whether all prior verified files were reused.
        "reused" => pub reused: bool,
        /// Validated local runtime settings.
        "serveOptions" => pub serve_options: serde_json::Value,
        /// Exact bytes across the model version.
        "totalBytes" => pub total_bytes: i64,
        /// Transient transfer failures retried during this run.
        "totalFailures" if is_none => pub total_failures: Option<i64>,
    }

    /// Progress and retry facts for one active download.
    pub struct AzureMlDownloadStatus {
        /// Bytes completed across all files.
        "completedBytes" => pub completed_bytes: i64,
        /// Configured retry limit, if the transfer is retrying.
        "maxAttempts" if is_none => pub max_attempts: Option<i64>,
        /// Current transfer phase.
        "phase" => pub phase: String,
        /// Next retry attempt, if the transfer is retrying.
        "retryAttempt" if is_none => pub retry_attempt: Option<i64>,
        /// Planned delay before retry, if the transfer is retrying.
        "retryDelayMs" if is_none => pub retry_delay_ms: Option<i64>,
        /// Redacted failure reason, if the transfer is retrying.
        "retryReason" if is_none => pub retry_reason: Option<String>,
        /// Exact bytes expected across all files.
        "totalBytes" => pub total_bytes: i64,
    }

    /// Releases a family mutation interval owned by this SDK connection.
    pub struct AzureMlFamilyReleaseRequest {
        /// Server-generated handle from `azureMl.acquireFamily`.
        "leaseId" => pub lease_id: String,
        /// Exact model-family name.
        "name" => pub name: String,
        /// Registry that owns the acquired family.
        "registry" => pub registry: AzureMlRegistry,
    }

    /// Identifies a family in the server's Azure ML model library.
    pub struct AzureMlFamilyRequest {
        /// Exact model-family name.
        "name" => pub name: String,
        /// Registry that owns the model family.
        "registry" => pub registry: AzureMlRegistry,
    }

    /// Graphics memory available for an on-device model.
    pub struct AzureMlGpuMemory {
        /// Dedicated graphics memory, in bytes.
        "dedicatedBytes" => pub dedicated_bytes: f64,
        /// Adapter description reported by the host.
        "description" => pub description: String,
        /// Shared memory usable by a unified adapter, in bytes.
        "sharedBytes" => pub shared_bytes: f64,
        /// Dedicated and usable shared memory, in bytes.
        "totalBytes" => pub total_bytes: f64,
    }

    /// Measured graphics capability; missing memory means the adapter is unknown.
    pub struct AzureMlHardwareResult {
        /// Selected hardware adapter, absent when the platform cannot measure it.
        "gpuMemory" if is_none => pub gpu_memory: Option<AzureMlGpuMemory>,
    }

    /// Selects an Azure ML model family.
    pub struct AzureMlLatestRequest {
        /// Exact model-family name.
        "name" => pub name: String,
        /// Registry that owns the model.
        "registry" => pub registry: AzureMlRegistry,
    }

    /// Managed Azure ML registration changes under a connection-owned family lease.
    pub struct AzureMlRegistrationRequest {
        /// Exact prior rows returned by a successful upsert, required for restoration.
        "before" if is_none => pub before: Option<serde_json::Value>,
        /// Provider and model entries for an upsert.
        "entries" if is_none => pub entries: Option<ModelProviderSaveConfigurationRequest>,
        /// Lease retained through transfer, registration, activation, and compensation.
        "leaseId" => pub lease_id: String,
        /// Exact model family associated with the lease.
        "name" => pub name: String,
        /// Scoped registration change to perform.
        "operation" => pub operation: AzureMlRegistrationOperation,
        /// Registry associated with the acquired family lease.
        "registry" => pub registry: AzureMlRegistry,
    }

    /// Observable outcome of a scoped registration change.
    pub struct AzureMlRegistrationResult {
        /// Prior managed rows captured under the write lock, for an upsert.
        "before" if is_none => pub before: Option<serde_json::Value>,
        /// Refusal reason or write error, absent after success.
        "detail" if is_none => pub detail: Option<String>,
        /// Whether the change succeeded, was refused, or failed.
        "kind" => pub kind: AzureMlRegistrationKind,
        /// Effective providers file, including the configured environment override.
        "path" => pub path: String,
    }

    /// Selects an immutable model version.
    pub struct AzureMlResolveRequest {
        /// Exact model-family name.
        "name" => pub name: String,
        /// Registry that owns the model.
        "registry" => pub registry: AzureMlRegistry,
        /// Exact published version.
        "version" => pub version: String,
    }

    /// Resolved artifact facts without signed download URLs.
    pub struct AzureMlResolveResult {
        /// Other paths relative to the version directory.
        "extraFiles" => pub extra_files: Vec<String>,
        /// Maximum supported local concurrency.
        "maxConcurrent" => pub max_concurrent: i64,
        /// GGUF path relative to the version directory.
        "primaryPath" => pub primary_path: String,
        /// Validated local runtime settings.
        "serveOptions" => pub serve_options: serde_json::Value,
        /// Exact bytes across all files in this version.
        "totalBytes" => pub total_bytes: i64,
    }

    /// The running runtime's complete catalog of well-known built-in model IDs, including supported models and additional IDs with built-in metadata.
    pub struct BuiltInModelCatalog {
        /// Built-in model entries.
        "models" => pub models: Vec<BuiltInModelCatalogEntry>,
    }

    /// Per-field telemetry-safety policy for a built-in tool.
    pub struct BuiltinToolSafeTelemetryFields {
        /// Whether tool input names may be included in telemetry without obfuscation.
        "inputsNames" if is_none => pub inputs_names: Option<bool>,
        /// Whether the tool name may be included in telemetry without obfuscation.
        "name" if is_none => pub name: Option<bool>,
    }

    /// Existing initial interactive CLI readiness observation.
    pub(crate) struct CafeMetricsRecordCliReadyRequest {
        /// Existing startup_duration_ms, without rounding or a new clock. Absent when unavailable.
        "durationMs" if is_none => pub duration_ms: Option<f64>,
        /// Intent captured before the first interactive mount.
        #[doc(hidden)]
        "launchScenario" => pub(crate) launch_scenario: CafeMetricsLaunchScenario,
    }

    /// Terminal result of one resume attempt.
    pub(crate) struct CafeMetricsRecordResumeResultRequest {
        /// Terminal outcome.
        #[doc(hidden)]
        "outcome" => pub(crate) outcome: CafeMetricsResumeOutcome,
        /// Bounded result classification.
        #[doc(hidden)]
        "reason" => pub(crate) reason: CafeMetricsResumeReason,
        /// Whether an event-log recovery projection was used.
        "recovered" => pub recovered: bool,
        /// Last phase reached.
        #[doc(hidden)]
        "stage" => pub(crate) stage: CafeMetricsResumeStage,
    }

    /// Release metadata without credentials or links.
    pub(crate) struct CafeMetricsRelease {
        /// Whether this is a draft.
        "draft" if is_none => pub draft: Option<bool>,
        /// Whether this is a prerelease.
        "prerelease" => pub prerelease: bool,
        /// Raw release tag.
        "tagName" => pub tag_name: String,
    }

    /// Preliminary flush or final disposal.
    pub(crate) struct CafeMetricsShutdownRequest {
        /// Send at most one batch without stopping recording. Omission means disposal.
        "flushOnly" if is_none => pub flush_only: Option<bool>,
    }

    /// Versions and provider configuration for CAFE.
    pub(crate) struct CafeMetricsStartRequest {
        /// Effective comparison version and appVersion tag.
        "appVersion" => pub app_version: String,
        /// Raw package build version.
        "buildVersion" => pub build_version: String,
        /// Whether the host uses a custom model provider.
        "customProviderConfigured" => pub custom_provider_configured: bool,
        /// Embedded package identity. Omission enables the unbundled development fallback.
        #[doc(hidden)]
        "embeddedPackageIdentity" if is_none => pub(crate) embedded_package_identity: Option<CafeMetricsEmbeddedPackageIdentity>,
    }

    /// CAFE startup result.
    pub(crate) struct CafeMetricsStartResult {
        /// Refusal reason, absent on success.
        #[doc(hidden)]
        "reason" if is_none => pub(crate) reason: Option<CafeMetricsStartRefusal>,
        /// Whether this call started CAFE.
        "started" => pub started: bool,
    }

    /// Cancellation result for a user-requested shell command.
    pub struct CancelUserRequestedShellCommandResult {
        /// Whether an in-flight execution was found and signalled to cancel
        "cancelled" => pub cancelled: bool,
    }

    /// What installing an Agent Plugin would do, for the user to review and confirm. Provisional: the catalogue install data it is built from is not final.
    pub struct CatalogAgentPluginInstallPlan {
        /// Canvas IDs the plugin contributes. Non-empty exactly when components include `canvas`.
        "canvasIds" => pub canvas_ids: Vec<String>,
        /// Exact full commit ID to install, in lowercase hex. Always present when the plan has a repository source; a plan with a marketplace source carries at least one of version and commit.
        "commit" if is_none => pub commit: Option<String>,
        /// Components the plugin contributes, in canonical order. Empty only in a materialisation-only plan, where the verified manifests list them in the plugins.planInstall review.
        "components" => pub components: Vec<CatalogAgentPluginComponent>,
        /// Connectors the plugin depends on.
        "connectorDependencies" => pub connector_dependencies: Vec<String>,
        /// Extension IDs the plugin contributes. Non-empty exactly when components include `extension`.
        "extensionIds" => pub extension_ids: Vec<String>,
        /// MCP servers the plugin depends on but does not bundle.
        "mcpDependencies" => pub mcp_dependencies: Vec<String>,
        /// The plugin's name, as named in its marketplace or manifest. Omitted from a materialisation-only plan, whose sources are only `materialization`: the verified manifests supply the name in the plugins.planInstall review.
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Every valid install source, in preference order: materialization, then marketplace, then repository. Each kind appears at most once.
        "sources" => pub sources: Vec<CatalogAgentPluginInstallSource>,
        /// Exact plugin version to install. A plan with a marketplace source carries at least one of version and commit.
        "version" if is_none => pub version: Option<String>,
    }

    /// Where and when an Agent Plugin catalog reference was observed. Discovery provenance deliberately carries no descriptor URL, raw data, candidate handle, or content digest.
    pub struct CatalogAgentPluginCandidateProvenance {
        /// Host of the catalog authority that advertised the reference, without path, query, or credentials. Inert untrusted data.
        "authority" => pub authority: String,
        /// Media type naming the plugin's format.
        "mediaType" => pub media_type: CatalogAgentPluginMediaType,
        /// ISO 8601 timestamp at which the runtime observed the catalog reference. This is not a retrieval or validation timestamp.
        "observedAt" => pub observed_at: String,
    }

    /// Syntactically validated GitHub repository provenance declared by catalog metadata. This is a source claim rather than proof that the descriptor URL resolves to the repository.
    pub struct CatalogPluginRepositorySource {
        /// Case-preserving safe relative POSIX path derived from metadata.repoPath. Absent when the catalog declared sourceSet without repoPath, meaning the plugin is at the repository root; only callers that require agent-plugin-confirmed-installation receive such a source.
        "path" if is_none => pub path: Option<String>,
        /// Canonical lowercase owner/repository name derived from metadata.sourceSet.
        "repository" => pub repository: String,
    }

    /// Candidate whose card is retrieved from a URL through the runtime's hardened fetch boundary.
    pub struct CatalogCandidateSourceUrl {
        /// Discriminator: the card is URL-backed, and carries no embedded data
        "kind" => pub kind: CatalogCandidateSourceUrlKind,
        /// Card URL as advertised. Inert untrusted data: the runtime retrieves it only through its own hardened boundary, and it is never logged.
        "url" => pub url: String,
    }

    /// Candidate whose card reference arrived inline. The document and its content-derived properties stay behind the runtime boundary.
    pub struct CatalogCandidateSourceEmbedded {
        /// Discriminator: the card is embedded, and carries no URL
        "kind" => pub kind: CatalogCandidateSourceEmbeddedKind,
    }

    /// Where and when an MCP server catalog reference was observed. Discovery provenance deliberately carries no content digest because search does not establish the exact validated content a later plan will bind.
    pub struct CatalogMcpServerCandidateProvenance {
        /// Host of the catalog authority that advertised the reference, without path, query, or credentials. Inert untrusted data.
        "authority" => pub authority: String,
        /// JSON MCP media type advertised for the referenced card.
        "mediaType" => pub media_type: McpServerCardMediaType,
        /// ISO 8601 timestamp at which the runtime observed the catalog reference. This is not a retrieval or validation timestamp.
        "observedAt" => pub observed_at: String,
    }

    /// A generated feed's identity. It has no version; generatedAt is its only freshness signal.
    pub struct CatalogGeneratedFeedDescription {
        /// When the feed was computed, as reported by the authority. Omitted when the authority reports no valid timestamp.
        "generatedAt" if is_none => pub generated_at: Option<String>,
        /// Feed key that was requested.
        "key" => pub key: String,
        /// Generation strategy that was requested.
        "strategy" => pub strategy: String,
    }

    /// Retrieves one generated feed, computed on every request, by strategy and key, such as `telemetry` and `popular`. Requires catalog-feeds and catalog-search-credential-required; add catalog-search-session-bound with policySessionId to retain the selected session's authority for installation, exactly as for catalog.search.
    pub struct CatalogGetGeneratedFeedRequest {
        /// Protocol version and capabilities the caller requires.
        "contract" => pub contract: CatalogClientContract,
        /// Feed key within the strategy, such as `popular`.
        "key" => pub key: String,
        /// Select an existing attached local session. Requires authenticated, session-bound catalogue support.
        /// The runtime never creates, resumes or reconfigures a session to honour this selector.
        "policySessionId" if is_none => pub policy_session_id: Option<String>,
        /// Generation strategy, such as `telemetry`.
        "strategy" => pub strategy: String,
        /// Accept only resources currently assessed at one of these trust tiers. Entries whose resource is in another tier, or has none, are returned as filtered in their original position. Omit for an unfiltered feed.
        "trustTiers" if is_none => pub trust_tiers: Option<Vec<CatalogTrustTier>>,
    }

    /// A retrieved generated feed. Entries keep the feed's order and are never more than 100.
    pub struct CatalogGetGeneratedFeedSucceeded {
        /// Feed entries in the feed's order.
        "entries" => pub entries: Vec<CatalogFeedEntry>,
        /// The feed's own identity and freshness.
        "feed" => pub feed: CatalogGeneratedFeedDescription,
        /// Discriminator: the feed was retrieved
        "kind" => pub kind: CatalogGetGeneratedFeedSucceededKind,
        /// Protocol version and capabilities the runtime honoured.
        "negotiated" => pub negotiated: CatalogNegotiatedContract,
        /// Runtime-issued identifier for this retrieval, with the same meaning as a catalog.search searchId, so a plan can be tied to the feed that produced its candidate. Derived from no user, account, device or feed data.
        "searchId" => pub search_id: String,
    }

    /// Retrieves one saved feed by its opaque ID. Requires catalog-feeds and catalog-search-credential-required; add catalog-search-session-bound with policySessionId to retain the selected session's authority for installation, exactly as for catalog.search.
    pub struct CatalogGetSavedFeedRequest {
        /// Protocol version and capabilities the caller requires.
        "contract" => pub contract: CatalogClientContract,
        /// Opaque saved feed ID. Treat it as an indivisible string.
        "feedId" => pub feed_id: String,
        /// Select an existing attached local session. Requires authenticated, session-bound catalogue support.
        /// The runtime never creates, resumes or reconfigures a session to honour this selector.
        "policySessionId" if is_none => pub policy_session_id: Option<String>,
        /// Accept only resources currently assessed at one of these trust tiers. Entries whose resource is in another tier, or has none, are returned as filtered in their original position. Omit for an unfiltered feed.
        "trustTiers" if is_none => pub trust_tiers: Option<Vec<CatalogTrustTier>>,
    }

    /// A saved feed's identity. Its version changes only when the feed's definition is replaced, not when a referenced resource changes.
    pub struct CatalogSavedFeedDescription {
        /// Opaque feed ID.
        "id" => pub id: String,
        /// Feed name as saved by its creator. Inert untrusted text.
        "name" => pub name: String,
        /// Version of the saved feed definition.
        "version" => pub version: i64,
    }

    /// A retrieved saved feed. Entries keep the feed's order and are never more than 100.
    pub struct CatalogGetSavedFeedSucceeded {
        /// Feed entries in the feed's order.
        "entries" => pub entries: Vec<CatalogFeedEntry>,
        /// The feed's own identity and freshness.
        "feed" => pub feed: CatalogSavedFeedDescription,
        /// Discriminator: the feed was retrieved
        "kind" => pub kind: CatalogGetSavedFeedSucceededKind,
        /// Protocol version and capabilities the runtime honoured.
        "negotiated" => pub negotiated: CatalogNegotiatedContract,
        /// Runtime-issued identifier for this retrieval, with the same meaning as a catalog.search searchId, so a plan can be tied to the feed that produced its candidate. Derived from no user, account, device or feed data.
        "searchId" => pub search_id: String,
    }

    /// An Agent Finder materialisation reference pinning one exact resource revision.
    ///
    /// It carries no origin or URL: the runtime always builds the descriptor URL on its fixed Agent
    /// Finder authority. It carries no display data either; every reviewed field comes from the
    /// verified descriptor and Skill files.
    pub struct CatalogMaterializationReference {
        /// Expected `sha256:<lowercase hex>` digest of the descriptor's bundle manifest.
        "bundleDigest" => pub bundle_digest: String,
        /// Expected `sha256:<lowercase hex>` digest of the canonical descriptor.
        "descriptorDigest" => pub descriptor_digest: String,
        /// Agent Finder resource identifier, a positive decimal integer.
        "resourceId" => pub resource_id: String,
        /// Agent Finder materialisation revision identifier, a positive decimal integer. This is not a Git commit.
        "revisionId" => pub revision_id: String,
        /// Materialisation descriptor schema version, currently `1.0.0`.
        "schemaVersion" => pub schema_version: String,
    }

    /// Side-effect-free planning of whatever resource a materialisation reference pins, rather than a search candidate.
    pub struct CatalogPlanInstallFromReferenceRequest {
        /// Required authenticated bound catalogue and catalog-reference-installation capabilities, plus the installation capability of each kind the caller can apply. An MCP reference also needs mcp-confirmed-remote-installation and catalog-reference-mcp-installation.
        "contract" => pub contract: CatalogClientContract,
        /// Existing local session attached to this connection.
        "policySessionId" => pub policy_session_id: String,
        /// Materialisation reference to verify and plan.
        "reference" => pub reference: CatalogMaterializationReference,
    }

    /// Initial-page official-product recommendations for a complete task. The runtime fixes recommendationPolicy to official-product and pageSize to 10; callers cannot override the policy, request pagination or fall back to search.
    pub struct CatalogRecommendRequest {
        /// Required contract, including catalog-recommend, catalog-search-session-bound and catalog-search-credential-required.
        "contract" => pub contract: CatalogClientContract,
        /// Existing attached local session whose account, host and connection own the candidate references. Never creates or resumes a session.
        "policySessionId" => pub policy_session_id: String,
        /// Requested product. Agent Finder resolves aliases and applies its versioned official-product approvals before limiting results.
        "product" => pub product: String,
        /// Full original task, including action, account, output and host requirements. Forwarded without trimming or rewriting and excluded from telemetry.
        "query" => pub query: String,
    }

    /// Discards unconsumed catalog handles in one collection without installing anything.
    pub(crate) struct CatalogReleaseHandlesRequest {
        /// Handles to discard. Results retain this order, including repeated handles.
        #[doc(hidden)]
        "handles" => pub(crate) handles: Vec<CatalogReleasableHandle>,
    }

    /// An explicit numbered-page request. SDK consumers treat the token as opaque. For bound search, the runtime unwraps an expiring owner-bound reference to the private authority token; only the runtime changes the authority token's targetPage. Legacy unbound navigation keeps its authority-issued token semantics. No snapshot stability is promised.
    pub struct CatalogSearchPage {
        /// Requested one-based page. Must not exceed either the token's signed pageCount or the navigation window ceil(1000 / pageSize). Repeat the search without page to discover newly available pages beyond that signed pageCount.
        "number" => pub number: i32,
        /// Opaque pagination token from an earlier response, owner-bound when session-bound search was requested. Never decode, modify or log it in an SDK consumer. Expired or foreign bound references require a fresh bound search, not a legacy retry.
        "token" => pub token: String,
    }

    /// A bounded catalog search. Both the query length and the result count are capped by the schema so a caller cannot request an unbounded scan.
    pub struct CatalogSearchRequest {
        /// Restrict results to resources in at least one of these server-defined workflow categories, such as `design` or `test`. Requires the `catalog-search-categories` capability. Each value is a lowercase slug; the known set is not exhaustive, and a category the server does not recognise matches nothing. Omit to search every category.
        "categories" if is_none => pub categories: Option<Vec<String>>,
        /// Protocol version and capabilities the caller requires.
        "contract" => pub contract: CatalogClientContract,
        /// Restrict results to these candidate kinds. Agent Plugins are opt-in and require the `agent-plugin-discovery` capability so protocol-v3 clients generated before that variant cannot receive an unknown result; when omitted, the backwards-compatible MCP server and AI skill kinds are searched.
        "kinds" if is_none => pub kinds: Option<Vec<CatalogCandidateKind>>,
        /// Maximum number of candidates to return. Defaults to 10 when omitted.
        "limit" if is_none => pub limit: Option<i32>,
        /// Numbered navigation using metadata from an earlier response. Requires catalog-search-pagination and the same query, kinds, categories and effective limit. Omit for a fresh first-page search.
        "page" if is_none => pub page: Option<CatalogSearchPage>,
        /// Select an existing attached local session. Requires authenticated, session-bound search.
        /// The runtime never creates, resumes or reconfigures a session to honour this selector.
        "policySessionId" if is_none => pub policy_session_id: Option<String>,
        /// Free-text search query. Persisted as tool input for session continuity, but omitted from telemetry.
        "query" => pub query: String,
    }

    /// A completed catalog search containing inert candidate summaries. MCP server and AI skill variants carry a single-use handle; the Agent Plugin variant is handleless.
    pub struct CatalogSearchSucceeded {
        /// Matching candidates, never more than the requested limit. All text is inert untrusted data.
        "candidates" => pub candidates: Vec<CatalogCandidate>,
        /// Discriminator: the search completed
        "kind" => pub kind: CatalogSearchSucceededKind,
        /// Protocol version and capabilities the runtime honoured.
        "negotiated" => pub negotiated: CatalogNegotiatedContract,
        /// Navigation metadata for callers explicitly requiring catalog-search-pagination. Omitted when the authority returns no token, including tokenless first-page and continuation responses. Counts are never substituted from candidates.length.
        "pagination" if is_none => pub pagination: Option<CatalogSearchPagination>,
        /// Pseudonymous identifier for this search, issued by the runtime or by the catalog authority it queried and never by the caller, so it cannot be forged or replayed to attribute an install to a search that never happened. Always present on a success, so a result set can be tied to the installs it leads to. It identifies a search rather than a person: it is derived from no user, account, device, or query data, and must never be joined with user identity to re-identify anyone.
        "searchId" => pub search_id: String,
        /// Legacy indication that the authority returned a page token. Preserved for compatibility; this is not a has-next-page indicator. Use pagination.hasNextPage when pagination metadata is present.
        "truncated" => pub truncated: bool,
    }

    /// The request asked for a candidate kind this runtime does not serve.
    pub struct CatalogUnsupportedKindError {
        /// Discriminator: an unsupported candidate kind was requested
        "kind" => pub kind: CatalogUnsupportedKindErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// The kinds from the request that are not supported.
        "requestedKinds" => pub requested_kinds: Vec<CatalogCandidateKind>,
        /// Every candidate kind this runtime can serve.
        "supportedKinds" => pub supported_kinds: Vec<CatalogCandidateKind>,
    }

    /// The caller cancelled the selection interaction and the retained search state was released.
    pub struct CatalogSelectionCancelled {
        /// Discriminator: selection was cancelled
        "kind" => pub kind: CatalogSelectionCancelledKind,
        /// The search identifier privately bound to the released selection group.
        "searchId" => pub search_id: String,
    }

    /// The caller explicitly declined every candidate and the retained search state was released.
    pub struct CatalogSelectionDeclined {
        /// Discriminator: the candidates were declined
        "kind" => pub kind: CatalogSelectionDeclinedKind,
        /// The search identifier privately bound to the released selection group.
        "searchId" => pub search_id: String,
    }

    /// The selection reference belongs to another runtime instance or session.
    pub struct CatalogSelectionForeign {
        /// Discriminator for this typed selection rejection
        "kind" => pub kind: CatalogSelectionForeignKind,
        /// Human-readable explanation safe to surface. Never contains the presented reference or private candidate state.
        "message" => pub message: String,
    }

    /// The selection reference was malformed or unknown.
    pub struct CatalogSelectionInvalid {
        /// Discriminator for this typed selection rejection
        "kind" => pub kind: CatalogSelectionInvalidKind,
        /// Human-readable explanation safe to surface. Never contains the presented reference or private candidate state.
        "message" => pub message: String,
    }

    /// The selection group was already terminated or its pending host hand-off was already claimed.
    pub struct CatalogSelectionReplayed {
        /// Discriminator for this typed selection rejection
        "kind" => pub kind: CatalogSelectionReplayedKind,
        /// Human-readable explanation safe to surface. Never contains the presented reference or private candidate state.
        "message" => pub message: String,
    }

    /// Terminates one retained catalog selection group through an opaque reference previously returned by the model-safe search projection.
    pub struct CatalogSelectionRequest {
        /// Protocol version and capabilities the caller requires.
        "contract" => pub contract: CatalogClientContract,
        /// The terminal outcome declared by the caller. Timed-out means the host's live interaction deadline elapsed; a reference whose runtime TTL elapsed is rejected separately as stale.
        "outcome" => pub outcome: CatalogSelectionDecision,
        /// Opaque runtime-instance scoped reference to one visible candidate. For a non-selected outcome, any candidate reference from the same search closes that search's retained group.
        "selectionRef" => pub selection_ref: String,
        /// Locally owned root session whose retained search state is being resolved.
        "sessionId" => pub session_id: SessionId,
    }

    /// The chosen candidate was transferred into a fresh bounded single-use handle for a later explicit planning request.
    pub struct CatalogSelectionSelected {
        /// Fresh single-use candidate handle accepted by mcp.planInstall. Returned only to the native host and never included in model-tool output.
        "candidateHandle" => pub candidate_handle: String,
        /// Discriminator: one candidate was selected
        "kind" => pub kind: CatalogSelectionSelectedKind,
        /// The exact search identifier privately bound to the selected candidate.
        "searchId" => pub search_id: String,
    }

    /// The host declared that its live selection interaction timed out, and the retained search state was released.
    pub struct CatalogSelectionTimedOut {
        /// Discriminator: the host's live interaction timed out
        "kind" => pub kind: CatalogSelectionTimedOutKind,
        /// The search identifier privately bound to the released selection group.
        "searchId" => pub search_id: String,
    }

    /// The runtime-enforced selection reference lifetime elapsed before the request arrived.
    pub struct CatalogSelectionStale {
        /// Discriminator for this typed selection rejection
        "kind" => pub kind: CatalogSelectionStaleKind,
        /// Human-readable explanation safe to surface. Never contains the presented reference or private candidate state.
        "message" => pub message: String,
    }

    /// The presented opaque handle was issued for another catalog operation.
    pub struct CatalogSelectionWrongKind {
        /// Discriminator for this typed selection rejection
        "kind" => pub kind: CatalogSelectionWrongKindKind,
        /// Human-readable explanation safe to surface. Never contains the presented reference or private candidate state.
        "message" => pub message: String,
    }

    /// Where and when the runtime observed the trust metadata. Observation time is not the authority's evaluation time and must not be used to infer staleness.
    pub struct CatalogTrustProvenance {
        /// ISO 8601 timestamp with a timezone offset at which the runtime observed the search result carrying this trust field.
        "observedAt" => pub observed_at: String,
        /// Bounded authority that supplied the trust field.
        "source" => pub source: CatalogTrustSource,
    }

    /// Recorded Mission Control logs and the prompt for one remote session.
    pub(crate) struct CloudTasksSessionLogsInput {
        /// JSON array of Mission Control logs, as returned by cloudTasks.getSessionLogs. Use [] for absent logs.
        "logsJson" => pub logs_json: String,
        /// Prompt to insert before this session's events. Missing, null, or empty inserts no prompt.
        "prompt" if is_none => pub prompt: Option<String>,
    }

    /// Recorded remote sessions in the order their events must appear.
    pub(crate) struct CloudTasksAssembleSessionEventsParams {
        /// Ordered sessions. Sessions with empty logs contribute no events or prompt.
        #[doc(hidden)]
        "sessions" => pub(crate) sessions: Vec<CloudTasksSessionLogsInput>,
    }

    /// The event timeline assembled from recorded remote sessions.
    pub(crate) struct CloudTasksAssembleSessionEventsResult {
        /// JSON event array with one session.start, followed by ordered prompts and converted logs. Empty when no logs produce events.
        "eventsJson" => pub events_json: String,
    }

    /// Inputs for reconstructing host metadata from an accepted cloud task.
    pub(crate) struct CloudTasksBuildSessionMetadataParams {
        /// Account owner used when the repository has no nonempty owner.
        "owner" if is_none => pub owner: Option<String>,
        /// Repository supplied when the host created the task.
        "repository" if is_none => pub repository: Option<RemoteSessionRepository>,
        /// Task record returned by Mission Control; service-owned fields remain unrestricted.
        "task" => pub task: serde_json::Value,
    }

    /// Session metadata and the first nonempty environment id carried by the task.
    pub(crate) struct CloudTasksBuildSessionMetadataResult {
        /// Environment id from the task's sessions, or null when none is present.
        "environmentId" if is_none => pub environment_id: Option<String>,
        /// Metadata the host registers for the new remote session.
        "metadata" => pub metadata: RemoteSessionMetadataValue,
    }

    /// Describes the cloud coding-agent task to start and the credential to start it under. Target it either by repository, supplying both `repositoryOwner` and `repositoryName`, or by `owner` alone for an account-level run.
    pub(crate) struct CloudTasksCreateParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the task is created under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Explicit Mission Control endpoint selected by the host. Omission derives it from the identity.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Name of the embedding client, reported to the service so it can attribute the request.
        "integrationId" => pub integration_id: String,
        /// Creates an organization-owned, unlisted multiplayer task when true.
        "multiplayer" if is_none => pub multiplayer: Option<bool>,
        /// Account the task is created for when it is not tied to a repository. Supply it only when `repositoryOwner` and `repositoryName` are omitted.
        "owner" if is_none => pub owner: Option<String>,
        /// Name of the repository the task runs against. Supply it together with `repositoryOwner`.
        "repositoryName" if is_none => pub repository_name: Option<String>,
        /// Account or organization owning the repository the task runs against. Supply it together with `repositoryName`.
        "repositoryOwner" if is_none => pub repository_owner: Option<String>,
    }

    /// The outcome of starting a cloud task. A rejected request and a failed one are reported separately: `reason` and `message` describe a request the service declined, while `statusCode` and `errorMessage` describe the HTTP call itself and appear only when one was actually made.
    pub(crate) struct CloudTasksCreateResult {
        /// Human-readable explanation of a failed HTTP call, when one failed.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// The error body the service returned, preserved verbatim so a host can surface the service's own message.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// The explanation to show for a declined request, when the service supplied one. This describes the rejection itself, unlike `errorMessage`, which describes a failed HTTP call.
        "message" if is_none => pub message: Option<String>,
        /// Whether the task was created.
        "ok" => pub ok: bool,
        /// Why the request was declined, when it was. Carried as a free-form string rather than a fixed set because the vocabulary is the service's and grows with it; `policy_blocked`, `validation`, `rate_limited` and `error` are the values seen so far, and a caller should treat an unrecognised one as a generic failure rather than rejecting the response.
        "reason" if is_none => pub reason: Option<String>,
        /// The created task record, as returned by the service. Present only when `ok` is true; a caller parses it itself because the runtime does not narrow the service's own shape.
        "responseJson" if is_none => pub response_json: Option<String>,
        /// HTTP status code of the response, when one was received.
        "statusCode" if is_none => pub status_code: Option<i32>,
    }

    /// Identifies one cloud coding-agent task to delete, and the credential to delete it under.
    pub(crate) struct CloudTasksDeleteParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the deletion is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it. Required: the task endpoint is per-account, so there is no unauthenticated form of this call.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Explicit Mission Control endpoint selected by the host. Omission derives it from the identity.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Name of the embedding client, reported to Mission Control so the service can attribute the request.
        "integrationId" => pub integration_id: String,
        /// When true, stop without an HTTP request if the identity has no nonempty GitHub credential. Omission preserves the existing request behavior, including the Mission Control access-token override.
        "requireCredential" if is_none => pub require_credential: Option<bool>,
        /// Identifier of the cloud task to delete.
        "taskId" => pub task_id: String,
    }

    /// The HTTP outcome of deleting a cloud task. When `requireCredential` is true, `credentialResolved` distinguishes missing credentials from an HTTP outcome. HTTP failures retain the service's explanation instead of being raised as errors.
    pub(crate) struct CloudTasksDeleteResult {
        /// Present when requireCredential is true. False means no credential was resolved and no HTTP request was made.
        "credentialResolved" if is_none => pub credential_resolved: Option<bool>,
        /// Human-readable failure explanation, when the call failed.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// The error body the service returned, preserved verbatim so a host can surface the service's own message.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// Whether the service accepted the deletion.
        "ok" => pub ok: bool,
        /// HTTP status code of the response, when one was received.
        "statusCode" if is_none => pub status_code: Option<i32>,
    }

    /// Checks whether the supplied GitHub repository can host a multiplayer cloud task.
    pub(crate) struct CloudTasksGetMultiplayerEligibilityParams {
        /// Selects which stored credential to resolve when the host holds more than one.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the repository lookup and Mission Control request use, carried opaquely so no raw token crosses the SDK boundary.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Optional Mission Control base URL override. When omitted, the runtime selects the credential owner's route, including any configured staging override.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Name of the embedding client, reported to Mission Control.
        "integrationId" => pub integration_id: String,
        /// GitHub repository name.
        "repositoryName" => pub repository_name: String,
        /// GitHub repository owner.
        "repositoryOwner" => pub repository_owner: String,
    }

    /// The repository lookup and Mission Control eligibility outcome. `repositoryFound` is false when the supplied credential cannot see that repository; `ok` describes the Mission Control request and is meaningful only when the repository was found.
    pub(crate) struct CloudTasksGetMultiplayerEligibilityResult {
        /// Whether Mission Control allows multiplayer for the repository. Absent when the request failed.
        "eligible" if is_none => pub eligible: Option<bool>,
        /// Human-readable explanation when the Mission Control request failed.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Whether the Mission Control request succeeded. Meaningful only when `repositoryFound` is true.
        "ok" => pub ok: bool,
        /// The service-provided eligibility reason, or `repository_required` when the repository is unavailable to this credential.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the supplied GitHub credential can resolve the repository.
        "repositoryFound" => pub repository_found: bool,
        /// HTTP status code when the Mission Control request failed.
        "statusCode" if is_none => pub status_code: Option<i32>,
    }

    /// Identifies one cloud coding-agent task and the credential to read it under.
    pub(crate) struct CloudTasksGetParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the read is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token from it. Required: the task endpoint is per-account, so there is no unauthenticated form of this read.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Name of the embedding client, reported to the task API so the service can attribute the request.
        "integrationId" => pub integration_id: String,
        /// Identifier of the cloud task to read.
        "taskId" => pub task_id: String,
    }

    /// Identifies one cloud coding-agent session whose logs are to be read, and the credential to read them under.
    pub(crate) struct CloudTasksGetSessionLogsParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the read is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Identifier of the cloud session whose logs are read.
        "sessionId" => pub session_id: SessionId,
    }

    /// The outcome of reading a cloud session's logs. `resolved` distinguishes "this credential has no Copilot API endpoint" from "the request was made and failed"; every other field describes a request that was actually attempted.
    pub(crate) struct CloudTasksGetSessionLogsResult {
        /// Diagnostics the retrieval produced, in order. Worth logging whatever the outcome, because they explain a partial or empty result that is otherwise reported as success.
        "debugMessages" if is_none => pub debug_messages: Option<Vec<String>>,
        /// Categorised failure kind, when the call failed.
        "errorKind" if is_none => pub error_kind: Option<String>,
        /// Human-readable failure explanation, when the call failed.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// The error body the API returned, preserved verbatim so a host can surface the service's own message.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// A retrieval fault that is not an HTTP status, such as a malformed response body.
        "errorString" if is_none => pub error_string: Option<String>,
        /// The logs, as returned by the API. Absent when none were returned; a caller that wants a list should treat absence as empty.
        "logsJson" if is_none => pub logs_json: Option<String>,
        /// Whether the API returned the logs successfully. Meaningful only when `resolved` is true.
        "ok" => pub ok: bool,
        /// Whether a Copilot API endpoint could be resolved for the credential at all. When false no request was attempted and every other field is absent or empty, which a caller must not report as a transport failure.
        "resolved" => pub resolved: bool,
        /// HTTP status code of the response, when one was received.
        "statusCode" if is_none => pub status_code: Option<i32>,
    }

    /// Identifies a Mission Control session and the identity that reads its connection target.
    pub(crate) struct CloudTasksGetSessionParams {
        /// Registered credential owner, when the host uses one.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// Identity whose credential and Copilot endpoint the runtime resolves for this request.
        "authInfo" => pub auth_info: AuthIdentity,
        /// Live session owned by this SDK server whose retained credential authenticates the lookup.
        /// The identity must match that session. Cannot be combined with authContextId.
        "credentialSessionId" if is_none => pub credential_session_id: Option<String>,
        /// Integration identifier sent to Mission Control.
        "integrationId" => pub integration_id: String,
        /// Remote Mission Control session identifier.
        "sessionId" => pub session_id: SessionId,
    }

    /// Identifies one cloud coding-agent task whose recorded session is to be replayed, and the credential to read it under.
    pub(crate) struct CloudTasksGetSessionReplayParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the read is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Explicit Mission Control endpoint selected by the host. Omission derives it from the identity.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Name of the embedding client, reported to the service so it can attribute the request.
        "integrationId" => pub integration_id: String,
        /// Identifier of the cloud task whose recorded events are replayed.
        "taskId" => pub task_id: String,
    }

    /// A cloud task's recorded events, ordered for replay. Read `preStart` first: it selects which of the two event lists a caller should use, and they differ deliberately.
    pub(crate) struct CloudTasksGetSessionReplayResult {
        /// Every recorded event in the same replay order, as a JSON array, whether or not the session has started. This is the list to hand to a subsequent ingress so it can tell which events it has already seen, and unlike `replayEventsJson` it is never emptied.
        "observedEventsJson" => pub observed_events_json: String,
        /// True when the task has recorded events but the session has not started yet, so only queued work exists. A started session is anchored by either `session.start` or, for a resumed one, `session.resume`.
        "preStart" => pub pre_start: bool,
        /// The events to replay in order to reconstruct the session, as a JSON array. Empty when `preStart` is true, because a session that has not started has nothing to reconstruct and replaying its pending events would invent a history it never had.
        "replayEventsJson" => pub replay_events_json: String,
    }

    /// Identifies one cloud coding-agent task whose sharing status is to be read, and the credential to read it under.
    pub(crate) struct CloudTasksGetSharingStatusParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the read is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it. The token itself is never carried across the door.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Explicit Mission Control endpoint selected by the host. Omission derives it from the identity.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Name of the embedding client, reported to the service so it can attribute the request.
        "integrationId" => pub integration_id: String,
        /// Identifier of the cloud task whose sharing status is read.
        "taskId" => pub task_id: String,
    }

    /// Lists Mission Control task metadata under an explicit account, preserving numbered pagination.
    pub(crate) struct CloudTasksListParams {
        /// Fetch all numbered pages instead of only the first page.
        "allPages" => pub all_pages: bool,
        /// Retained credential context for the account, when supplied by the host.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// Account whose remote tasks are listed.
        "authInfo" => pub auth_info: serde_json::Value,
        /// GitHub repository-enrichment endpoint override.
        "debugGithubApiUrl" if is_none => pub debug_github_api_url: Option<String>,
        /// Include archived tasks as well as active tasks.
        "includeArchived" => pub include_archived: bool,
        /// Embedding client attribution sent to Mission Control.
        "integrationId" => pub integration_id: String,
        /// List the multiplayer tasks the user created or joined instead of the tasks they own.
        "joined" if is_none => pub joined: Option<bool>,
        /// Maximum tasks requested per service page.
        "limit" => pub limit: f64,
        /// Maximum raw records to read before filtering and deduplication.
        "maxRecords" if is_none => pub max_records: Option<i64>,
        /// Positive numbered page to fetch; cannot be combined with allPages.
        "page" if is_none => pub page: Option<i64>,
        /// Preserve all tasks instead of only resumable remote sessions.
        "taskCatalog" => pub task_catalog: bool,
        /// Overall listing deadline in milliseconds.
        "timeoutMs" => pub timeout_ms: f64,
    }

    /// Remote task metadata and pagination, including structured HTTP or partial-archive failures.
    pub(crate) struct CloudTasksListResult {
        /// Archived-task failure accompanying a successful active listing.
        "archivedFailure" if is_none => pub archived_failure: Option<String>,
        /// Service failure classification.
        "errorKind" if is_none => pub error_kind: Option<String>,
        /// Explanation of a failed listing.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Original service error payload serialized as JSON.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// Whether raw task pages indicate more records may remain.
        "hasMore" => pub has_more: bool,
        /// Whether the active task listing succeeded.
        "ok" => pub ok: bool,
        /// Raw task records read before filtering and deduplication.
        "recordCount" => pub record_count: i64,
        /// Server-requested cooldown in milliseconds.
        "retryAfterMs" if is_none => pub retry_after_ms: Option<f64>,
        /// JSON array of remote session metadata on success.
        "sessionsJson" if is_none => pub sessions_json: Option<String>,
        /// HTTP status for a failed listing.
        "statusCode" if is_none => pub status_code: Option<i64>,
        /// Whether the overall listing deadline expired.
        "timedOut" => pub timed_out: bool,
    }

    /// Looks up the cloud task recorded for a cloud history session, without opening or transferring the remote session.
    pub(crate) struct CloudTasksLookupCloudHistoryIdParams {
        /// Retained credential owner used to renew credentials for this request.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// Account identity used to resolve the current credential and Copilot endpoint.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Local credential-owning session attached to this connection on this SDK engine. This routes to the session's current auth owner; it grants no access. Its identity must match authInfo. Never supply the target cloud UUID. Omit for the connection's default credential owner.
        "authSessionId" if is_none => pub auth_session_id: Option<String>,
        /// Expected Copilot API endpoint. When supplied, it must match the credential owner's configured endpoint.
        "copilotApiUrl" if is_none => pub copilot_api_url: Option<String>,
        /// Client integration identifier sent with the history request.
        "integrationId" => pub integration_id: String,
        /// Cloud history session UUID to look up.
        "sessionId" => pub session_id: SessionId,
    }

    /// Cloud history lookup outcome. This result never opens the mapped task.
    pub(crate) struct CloudTasksLookupCloudHistoryIdResult {
        /// Failure detail when cloud history is unavailable.
        "diagnostic" if is_none => pub diagnostic: Option<String>,
        /// Outcome: task-id, cloud-only, ambiguous, not-found, or unavailable.
        "kind" => pub kind: String,
        /// Canonical session UUID, or the unchanged input when it is not a UUID.
        "sessionId" => pub session_id: SessionId,
        /// Unique mapped task identifier when the outcome is task-id.
        "taskId" if is_none => pub task_id: Option<String>,
    }

    /// Selects the recorded sessions a host will read for a remote task.
    pub(crate) struct CloudTasksPlanSessionLogsParams {
        /// Remote resource identifier included in the diagnostic result.
        "resourceId" => pub resource_id: String,
        /// Explicit session order. An empty list falls back to the task's sessions.
        "sessionIds" if is_none => pub session_ids: Option<Vec<String>>,
        /// Service-owned task record, or null when the task lookup produced no record.
        "task" => pub task: serde_json::Value,
    }

    /// One selected session and the prompt to insert before its recorded events.
    pub(crate) struct CloudTasksSessionLog {
        /// Task-session prompt, or null when that session has no recorded prompt.
        "prompt" if is_none => pub prompt: Option<String>,
        /// Session whose logs the host reads.
        "sessionId" => pub session_id: SessionId,
    }

    /// Ordered session-log requests without fetching logs or opening a session.
    pub(crate) struct CloudTasksPlanSessionLogsResult {
        /// Diagnostic for the selected sessions, or null when no diagnostic exists.
        "debugMessage" if is_none => pub debug_message: Option<String>,
        /// Whether at least one underlying session was selected.
        "found" => pub found: bool,
        /// Explicit caller order, or task sessions ordered by creation time.
        "sessionIds" => pub session_ids: Vec<String>,
        /// Session identifiers and prompts in the selected order.
        #[doc(hidden)]
        "sessionLogs" => pub(crate) session_logs: Vec<CloudTasksSessionLog>,
        /// Task name, then the first task-session name, or null when neither exists.
        "sessionName" if is_none => pub session_name: Option<String>,
    }

    /// A cloud task's recorded event timeline to replay.
    pub(crate) struct CloudTasksReplaySessionEventsParams {
        /// JSON event array, as cloudTasks.assembleSessionEvents returns in eventsJson or cloudTasks.getSessionReplay returns in replayEventsJson.
        "eventsJson" => pub events_json: String,
    }

    /// The event log a session resumed from the timeline holds.
    pub(crate) struct CloudTasksReplaySessionEventsResult {
        /// Every event, in order, as session.eventLog.read returns it for the resumed session.
        "events" => pub events: Vec<SessionEvent>,
    }

    /// Repository context of the working directory that would host a resumed remote session.
    pub(crate) struct CloudTasksResumeWorkingDirectory {
        /// Checked-out branch.
        "branch" if is_none => pub branch: Option<String>,
        /// Repository host type, for example `github`.
        "hostType" if is_none => pub host_type: Option<String>,
        /// Repository in `owner/name` form.
        "repository" if is_none => pub repository: Option<String>,
    }

    /// Identifies one resume value to resolve to an openable session, the credential for its Mission Control steps, and the candidates the caller has already rejected.
    pub(crate) struct CloudTasksResolveResumeTargetParams {
        /// Whether a task with no recorded CLI run can be hosted locally. Set it when the caller resumes with a remote session.
        "allowEmptyCliTask" => pub allow_empty_cli_task: bool,
        /// Retained credential owner used to renew credentials for this request. Omit it to resolve the default credential for `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// Account identity for the Mission Control steps. The runtime resolves the current token for each request. Omit it to run only the local lookups.
        "authInfo" if is_none => pub auth_info: Option<serde_json::Value>,
        /// Overrides the GitHub API base URL the task lookup goes to. Intended for testing against a non-production service; omit it in normal use.
        "debugGithubApiUrl" if is_none => pub debug_github_api_url: Option<String>,
        /// Whether the caller can open a cloud session. When false, a task that resolves only to a remote run is reported as unresumable.
        "hasRemoteSessionManager" => pub has_remote_session_manager: bool,
        /// The resume value to resolve: a local session identifier or prefix, or a cloud task identifier.
        "id" => pub id: String,
        /// Local session identifiers the caller has already rejected, so resolution skips them and returns the next candidate. Pass the identifiers accumulated across earlier calls.
        "ignoredLocalSessionIds" => pub ignored_local_session_ids: Vec<String>,
        /// Name of the embedding client, reported to Mission Control so the service can attribute the request.
        "integrationId" => pub integration_id: String,
        /// Directory holding persisted session state to scan for a local match. Omit it to use the default session home.
        "sessionsHome" if is_none => pub sessions_home: Option<String>,
        /// Skip the exact and prefix local-session lookups, because the caller already rejected their candidate.
        "skipExactLocal" => pub skip_exact_local: bool,
        /// Skip the local lookup by task identifier, because the caller already rejected its candidate.
        "skipTaskLocal" => pub skip_task_local: bool,
        /// Working-directory repository context used to check whether a remote session can be hosted here. Omit it when the caller has no context.
        #[doc(hidden)]
        "workingDirectory" if is_none => pub(crate) working_directory: Option<CloudTasksResumeWorkingDirectory>,
    }

    /// One step of resume-target resolution. Read `kind` before any other field. A caller that rejects a `session` candidate calls again with the matching skip flag or ignored identifier.
    pub(crate) struct CloudTasksResolveResumeTargetResult {
        /// True when the caller must create a local session that hosts the remote session, instead of resuming a persisted one.
        "createLocal" => pub create_local: bool,
        /// Repository of the current working directory. Present only when `kind` is `repo-mismatch`.
        "current" if is_none => pub current: Option<String>,
        /// Why the cloud lookup produced less than it could have, for logging. It can accompany a successful outcome, so it is not a failure signal.
        "diagnostic" if is_none => pub diagnostic: Option<String>,
        /// Machine-readable classification of the failure, when the service supplied one. Treat an unrecognized value as a generic failure.
        "errorKind" if is_none => pub error_kind: Option<String>,
        /// Human-readable explanation of a failed Mission Control call. Resolution still reports its outcome.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// The error body the service returned, preserved verbatim so a host can surface the service's own message.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// HTTP status code of the failed call, when one was received.
        "errorStatusCode" if is_none => pub error_status_code: Option<i32>,
        /// Existing Mission Control session identifier for a hosted remote session, when the task already has one.
        "existingMcSessionId" if is_none => pub existing_mc_session_id: Option<String>,
        /// Repository the remote session expects. Present only when `kind` is `repo-mismatch`.
        "expected" if is_none => pub expected: Option<String>,
        /// Outcome: `session` when a session to open matched, `handoff` when the remote session must be handed off, `repo-mismatch` when the remote session belongs to another repository, and `not-found` when nothing matched.
        "kind" => pub kind: String,
        /// Mission Control task identifier for a hosted remote session.
        "mcTaskId" if is_none => pub mc_task_id: Option<String>,
        /// The remote session record, serialized. Present only when `kind` is `handoff`. It is carried as text because its shape is the service's own.
        "metadataJson" if is_none => pub metadata_json: Option<String>,
        /// True when the value resolved to an existing local session, remote session, or known but unresumable task.
        "resolvedToExisting" => pub resolved_to_existing: bool,
        /// Identifier of the session to open. Present only when `kind` is `session`.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Where the session candidate came from: `exact-local`, `task-local`, `task-api-local`, or `hosted-remote`.
        "sessionSource" if is_none => pub session_source: Option<String>,
        /// Warning to show before the caller hosts the remote session.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Resolves task-derived metadata before a host reconstructs a remote session.
    pub(crate) struct CloudTasksResolveSessionFacetsParams {
        /// Explicit session state that takes precedence over the task's state.
        "state" if is_none => pub state: Option<String>,
        /// Mission Control task record, with its service-owned fields preserved.
        "task" if is_none => pub task: Option<serde_json::Value>,
        /// Explicit task type that takes precedence over the task's collaborators.
        "taskType" if is_none => pub task_type: Option<String>,
    }

    /// Metadata for a reconstructed remote session, after explicit overrides apply.
    pub(crate) struct CloudTasksResolveSessionFacetsResult {
        /// Nonempty task expiration timestamp; the host retains its own Date override.
        "staleAt" if is_none => pub stale_at: Option<String>,
        /// Resolved session state, including an explicit empty-string override.
        "state" if is_none => pub state: Option<String>,
        /// Resolved task type, absent when neither a task nor an override exists.
        "taskType" if is_none => pub task_type: Option<String>,
    }

    /// Identifies one cloud coding-agent task to resolve to an openable session, the credential to resolve it under, and the local candidates the caller has already rejected.
    pub(crate) struct CloudTasksResolveTaskIdParams {
        /// Whether a task carrying no recorded CLI run still counts as a match. Set it when the caller wants the task itself, not only a run that already produced a session.
        "allowEmptyCliTask" => pub allow_empty_cli_task: bool,
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the lookup is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it. Required: the task endpoint is per-account, so there is no unauthenticated form of this call.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Overrides the GitHub API base URL the task lookup goes to. Intended for testing against a non-production service; omit it in normal use.
        "debugGithubApiUrl" if is_none => pub debug_github_api_url: Option<String>,
        /// Whether the caller can open a cloud session. When false, a task that resolves only to a remote run is reported as unresumable instead, because the caller could not act on it.
        "hasRemoteSessionManager" => pub has_remote_session_manager: bool,
        /// Local session identifiers the caller has already rejected, so resolution skips them and returns the next candidate. Pass the identifiers accumulated across earlier calls, not only the last one.
        "ignoredLocalSessionIds" => pub ignored_local_session_ids: Vec<String>,
        /// Name of the embedding client, reported to Mission Control so the service can attribute the request.
        "integrationId" => pub integration_id: String,
        /// Directory holding persisted session state to scan for a local match. Omit it to use the default session home.
        "sessionsHome" if is_none => pub sessions_home: Option<String>,
        /// Identifier of the cloud task to resolve.
        "taskId" => pub task_id: String,
    }

    /// What a caller should open for the task. The four outcomes are distinct and carry different payloads, so read `kind` before any other field.
    pub(crate) struct CloudTasksResolveTaskIdResult {
        /// Why the cloud lookup produced less than it could have, for logging. It accompanies a successful outcome as well, so it is not a failure signal.
        "diagnostic" if is_none => pub diagnostic: Option<String>,
        /// Machine-readable classification of the failure, when the service supplied one. The vocabulary is the service's and grows with it, so treat an unrecognized value as a generic failure.
        "errorKind" if is_none => pub error_kind: Option<String>,
        /// Human-readable explanation of a failed service call. Present only when `kind` is `error`.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// The error body the service returned, preserved verbatim so a host can surface the service's own message.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// HTTP status code of the failed call, when one was received.
        "errorStatusCode" if is_none => pub error_status_code: Option<i32>,
        /// Outcome of the resolution: `local-session` when a persisted session matched, `remote-session` when only a cloud run did, `unresumable-task` when the task exists but cannot be continued, `none` when nothing matched, and `error` when the service call failed.
        "kind" => pub kind: String,
        /// The cloud session record, serialized, describing the run to open. Present only when `kind` is `remote-session`. It is carried as text because its shape is the service's own and the runtime does not narrow it.
        "metadataJson" if is_none => pub metadata_json: Option<String>,
        /// Identifier of the matched local session. Present only when `kind` is `local-session`.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Identifies one cloud coding-agent task whose sharing status is to be changed, the status to set, and the credential to change it under.
    pub(crate) struct CloudTasksSetSharingStatusParams {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the change is performed under, carried opaquely because its shape is the host's own and the runtime only resolves a token and an API endpoint from it. The token itself is never carried across the door.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Explicit Mission Control endpoint selected by the host. Omission derives it from the identity.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Name of the embedding client, reported to the service so it can attribute the request.
        "integrationId" => pub integration_id: String,
        /// The sharing status to set, sent to the service verbatim. It is a free-form string rather than a closed set because the service owns these values and may add one; narrowing it here would reject a status the service accepts.
        "sharingStatus" => pub sharing_status: String,
        /// Identifier of the cloud task whose sharing status is changed.
        "taskId" => pub task_id: String,
    }

    /// Slash commands available in the session, after applying any include/exclude filters.
    pub struct CommandListWithMetadata {
        /// Commands available in this session
        "commands" => pub commands: Vec<SlashCommandInfoWithMetadata>,
    }

    /// Slash-command metadata with name, aliases, description, kind, input hint, execution allowance, and schedulability.
    pub struct SlashCommandInfoWithMetadata {
        /// Canonical aliases without leading slashes
        "aliases" if is_none => pub aliases: Option<Vec<String>>,
        /// Whether the command may run while an agent turn is active
        "allowDuringAgentExecution" => pub allow_during_agent_execution: bool,
        /// Whether the command can be the first message in a session.
        "availableAtSessionStart" if is_none => pub available_at_session_start: Option<bool>,
        /// Nested terminal argument grammar, serialized as ArgsSpec JSON.
        "cliArgsJson" if is_none => pub cli_args_json: Option<String>,
        /// Human-readable command description
        "description" => pub description: String,
        /// Display name, including the leading slash.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Whether the command is experimental
        "experimental" if is_none => pub experimental: Option<bool>,
        /// Optional unstructured input hint
        "input" if is_none => pub input: Option<SlashCommandInput>,
        /// Coarse command category for grouping and behavior: runtime built-in, skill-backed command, or SDK/client-owned command
        "kind" => pub kind: SlashCommandKind,
        /// Canonical command name without a leading slash
        "name" => pub name: String,
        /// Plugin that provides this command.
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Whether the command may be the target of `/every` / `/after` schedules. Resolution happens at every tick, so only set this when the command is safe to re-invoke and produces an agent prompt.
        "schedulable" if is_none => pub schedulable: Option<bool>,
        /// Skill that provides this command.
        "skillName" if is_none => pub skill_name: Option<String>,
        /// Command source, such as runtime, skill, or protocol-client.
        "source" if is_none => pub source: Option<String>,
        /// Whether invocation stops processing the queued commands.
        "stopsQueueProcessing" if is_none => pub stops_queue_processing: Option<bool>,
    }

    /// The pending slash-command invocation effect to finalize, plus whether the host applied or cancelled it.
    pub struct CommandsFinalizeInvocationEffectRequest {
        /// The slash-command result object that produced the pending effect, echoed back unchanged.
        "effect" => pub effect: serde_json::Value,
        /// Whether the host applied or cancelled the pending invocation effect.
        "outcome" => pub outcome: CommandsInvocationEffectOutcome,
    }

    /// Whether finalizing the invocation effect succeeded, and the failure reason when it did not.
    pub struct CommandsFinalizeInvocationEffectResult {
        /// Failure reason when the invocation effect could not be finalized.
        "error" if is_none => pub error: Option<String>,
        /// Whether the pending invocation effect was finalized successfully.
        "success" => pub success: bool,
    }

    /// Pending command request ID and an optional error if the client handler failed.
    pub struct CommandsHandlePendingCommandRequest {
        /// Error message if the command handler failed
        "error" if is_none => pub error: Option<String>,
        /// Request ID from the command invocation event
        "requestId" => pub request_id: RequestId,
    }

    /// Indicates whether the pending client-handled command was completed successfully.
    pub struct CommandsHandlePendingCommandResult {
        /// Whether the command was handled successfully
        "success" => pub success: bool,
    }

    /// Slash command name and optional raw input string to invoke.
    pub struct CommandsInvokeRequest {
        /// Raw input after the command name
        "input" if is_none => pub input: Option<String>,
        /// Command name. Leading slashes are stripped and the name is matched case-insensitively.
        "name" => pub name: String,
        /// Optional client surface that initiated the invocation
        "origin" if is_none => pub origin: Option<CommandsInvocationOrigin>,
    }

    /// Optional filters controlling which command sources to include in the listing.
    pub struct CommandsListRequest {
        /// Include runtime built-in commands
        "includeBuiltins" if is_none => pub include_builtins: Option<bool>,
        /// Include commands registered by protocol clients, including SDK clients and extensions
        "includeClientCommands" if is_none => pub include_client_commands: Option<bool>,
        /// Include enabled user-invocable skills and commands
        "includeSkills" if is_none => pub include_skills: Option<bool>,
    }

    /// Host report that its execution of a queued command started or stopped waiting for runtime state. The report is observational and never changes command execution.
    pub struct CommandsReportQueuedCommandWaitRequest {
        /// Stable identity of the account whose managed policy the host awaits.
        "accountIdentity" => pub account_identity: Option<String>,
        /// Request ID from the `command.queued` event the host is executing.
        "requestId" => pub request_id: RequestId,
        /// Runtime state the host waits for.
        "requirement" => pub requirement: QueuedCommandWaitRequirement,
        /// True when the wait starts and false when it ends.
        "waiting" => pub waiting: bool,
    }

    /// Whether the runtime recorded the queued-command wait.
    pub struct CommandsReportQueuedCommandWaitResult {
        /// False when the queued command is no longer pending or the awaited state is not observed.
        "recorded" => pub recorded: bool,
    }

    /// Queued-command request ID and the result indicating whether the host executed it (and whether to stop processing further queued commands).
    pub struct CommandsRespondToQueuedCommandRequest {
        /// Request ID from the `command.queued` event the host is responding to.
        "requestId" => pub request_id: RequestId,
        /// Result of the queued command execution.
        "result" => pub result: serde_json::Value,
    }

    /// Indicates whether the queued-command response was matched to a pending request.
    pub struct CommandsRespondToQueuedCommandResult {
        /// Whether a pending queued command with the given request ID was found and resolved. False when the request was already resolved, cancelled, or unknown.
        "success" => pub success: bool,
    }

    /// Characters that, when typed in the composer, should trigger a `completions.request`. Empty when the session has no host-driven completions (e.g. local sessions, or a relay host that does not advertise `completionTriggerCharacters`).
    pub struct CompletionsGetTriggerCharactersResult {
        /// Trigger characters advertised by the host (e.g. `["@", "#"]`). Empty disables host-driven completions for the session.
        "triggerCharacters" => pub trigger_characters: Vec<String>,
    }

    /// Request host-driven completions for the current composer input.
    pub struct CompletionsRequestRequest {
        /// Cursor offset within `text`, in UTF-16 code units.
        "offset" => pub offset: i64,
        /// The full composed composer input.
        "text" => pub text: String,
    }

    /// Host-driven completion items for the current composer input. Empty when the host returns no items or does not support completions.
    pub struct CompletionsRequestResult {
        /// Completion items in host-ranked order.
        "items" => pub items: Vec<SessionCompletionItem>,
    }

    /// Identity of the integrating host, declared once on the `server.connect` handshake so telemetry from this connection is attributed to a single, consistent surface. All fields are optional; omit them to keep the default attribution.
    pub(crate) struct ConnectClientInfo {
        /// Name of the host editor, e.g. `"vscode"`.
        "editorName" if is_none => pub editor_name: Option<String>,
        /// Version of the host editor, e.g. `"1.124.2"`. Ignored unless it looks like a version string.
        "editorVersion" if is_none => pub editor_version: Option<String>,
        /// Name of the Copilot extension within the host, e.g. `"copilot-chat"`.
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Version of the Copilot extension within the host, e.g. `"0.54.0"`. Ignored unless it looks like a version string.
        "extensionVersion" if is_none => pub extension_version: Option<String>,
    }

    /// Pins a Connector operation to one host-owned GitHub account through its opaque selection ID. Provider tokens are never accepted.
    pub struct ConnectorAccountRequest {
        /// Opaque account selection ID previously returned by an account discovery API.
        "accountId" => pub account_id: String,
    }

    /// Feature detection and hard polling limits for the EXPERIMENTAL session connector API.
    pub struct ConnectorCapabilities {
        /// Connector API contract version.
        "apiVersion" => pub api_version: i64,
        /// Current session availability. Disabled availability is reported without making a Connector request.
        "availability" => pub availability: ConnectorAvailability,
        /// Whether connect and reconnect can return an opaque continuation for bounded consent polling.
        "consentContinuation" => pub consent_continuation: bool,
        /// Maximum accepted wall-clock deadline in milliseconds for one continuation call.
        "maxDeadlineMs" => pub max_deadline_ms: i64,
        /// Maximum accepted polling attempts for one continuation call.
        "maxPollAttempts" => pub max_poll_attempts: i64,
        /// Maximum accepted delay in milliseconds between polling attempts.
        "maxPollIntervalMs" => pub max_poll_interval_ms: i64,
        /// Whether callers select a host-owned GitHub account through an opaque selection ID rather than supplying a provider token.
        "opaqueAccountSelection" => pub opaque_account_selection: bool,
        /// Whether getAccount is supported. Absence means false.
        "sessionAccountSelection" if is_none => pub session_account_selection: Option<bool>,
        /// Whether reconcile accepts forceConnectorName. Absence means false.
        "targetedReconcile" if is_none => pub targeted_reconcile: Option<bool>,
    }

    /// Selects one Connector and the pinned host-owned account used for its service and MCP authorization.
    pub struct ConnectorConnectRequest {
        /// Opaque account selection ID. It must match the account already pinned to the session, if any.
        "accountId" => pub account_id: String,
        /// Canonical Connector name from the current catalog.
        "connectorName" => pub connector_name: String,
    }

    /// The service is connected and the session MCP graph was reconciled.
    pub struct ConnectorConnectResultConnected {
        /// The service is connected and the session MCP graph was reconciled.
        "kind" => pub kind: ConnectorConnectResultConnectedKind,
        /// Fresh authoritative Connector state after MCP reconciliation.
        "status" => pub status: ConnectorStatus,
    }

    /// Host-owned consent is required before bounded continuation can complete.
    pub struct ConnectorConnectResultConsentRequired {
        /// Validated HTTPS consent URL. The runtime does not open it.
        "consentUrl" => pub consent_url: String,
        /// Opaque ID accepted by continueConnection.
        "continuationId" => pub continuation_id: String,
        /// Host-owned consent is required before bounded continuation can complete.
        "kind" => pub kind: ConnectorConnectResultConsentRequiredKind,
    }

    /// The service is still completing the connection without a consent URL.
    pub struct ConnectorConnectResultPending {
        /// Opaque ID accepted by continueConnection.
        "continuationId" => pub continuation_id: String,
        /// The service is still completing the connection without a consent URL.
        "kind" => pub kind: ConnectorConnectResultPendingKind,
    }

    /// Explicitly bounded continuation of a pending Connector connection.
    pub struct ConnectorContinueRequest {
        /// Opaque continuation ID returned by connect, reconnect, or an earlier continuation.
        "continuationId" => pub continuation_id: String,
        /// Maximum wall-clock duration in milliseconds for this call. Must be between one and the capability limit.
        "deadlineMs" => pub deadline_ms: i32,
        /// Maximum catalog requests made by this call. Must be between one and the capability limit.
        "maxAttempts" => pub max_attempts: i32,
        /// Delay in milliseconds between attempts. Must not exceed the capability limit.
        "pollIntervalMs" => pub poll_interval_ms: i32,
    }

    /// Authoritative result after disconnect and MCP reconciliation.
    pub struct ConnectorDisconnectResult {
        /// Whether the service accepted the idempotent disconnect.
        "disconnected" => pub disconnected: bool,
        /// Fresh authoritative session state after removing Connector-owned MCP servers.
        "status" => pub status: ConnectorStatus,
    }

    /// Account metadata.
    pub struct ConnectorDiscoveryAuthInfo {
        /// Host.
        "host" => pub host: String,
        /// Login.
        "login" => pub login: String,
        /// Authentication type.
        "type" => pub r#type: AuthInfoType,
    }

    /// Eligible account.
    pub struct ConnectorDiscoveryAccount {
        /// Opaque account ID.
        "accountId" => pub account_id: String,
        /// Account metadata.
        "authInfo" => pub auth_info: ConnectorDiscoveryAuthInfo,
    }

    /// Selected account.
    pub struct ConnectorDiscoveryAccountRequest {
        /// Opaque account ID.
        "accountId" => pub account_id: String,
    }

    /// Entry.
    pub struct ConnectorDiscoveryCatalogEntry {
        /// Description.
        "description" if is_none => pub description: Option<String>,
        /// Display name.
        "displayName" => pub display_name: String,
        /// Provider documentation HTTPS URL without userinfo, query, or fragment.
        "documentation" if is_none => pub documentation: Option<String>,
        /// Display-only canonical upstream MCP HTTPS endpoints without userinfo, query, or fragment; connections still use the GitHub proxy.
        "endpoints" if is_none => pub endpoints: Option<ConnectorEndpoints>,
        /// Logo.
        "logo" if is_none => pub logo: Option<String>,
        /// Name.
        "name" => pub name: String,
        /// Release tag.
        "releaseTag" if is_none => pub release_tag: Option<String>,
        /// Status.
        "status" => pub status: ConnectorCatalogStatus,
        /// Tier.
        "tier" if is_none => pub tier: Option<String>,
    }

    /// Starts GitHub CLI scope expansion for the session's current GitHub CLI account.
    pub struct ConnectorGitHubCliAuthorizationBeginRequest {
        /// Opaque selection ID of the session's current credential. The flow fails when the session uses another credential.
        "selectionId" => pub selection_id: String,
    }

    /// A started GitHub CLI scope expansion.
    pub struct ConnectorGitHubCliAuthorizationBegun {
        /// Opaque flow ID, owned by the session and the connection that started it.
        "flowId" => pub flow_id: String,
    }

    /// Transient GitHub CLI instructions.
    pub struct ConnectorGitHubCliAuthorizationOutput {
        /// Output gh has written so far. It can contain a one-time code; do not persist or log it.
        "output" => pub output: String,
    }

    /// Identifies one GitHub CLI scope expansion.
    pub struct ConnectorGitHubCliAuthorizationRequest {
        /// Flow ID returned by begin.
        "flowId" => pub flow_id: String,
    }

    /// Requests authoritative Connector-to-MCP reconciliation for the pinned account.
    pub struct ConnectorReconcileRequest {
        /// Opaque account selection ID. It must match the account already pinned to the session, if any.
        "accountId" => pub account_id: String,
        /// Optional Connector name to reinitialize. Requires the targetedReconcile capability.
        "forceConnectorName" if is_none => pub force_connector_name: Option<String>,
        /// When true, refresh the catalog before reconciling. A disabled Connector API performs no service request.
        "refreshCatalog" if is_none => pub refresh_catalog: Option<bool>,
    }

    /// Remote session connection parameters.
    pub struct ConnectRemoteSessionParams {
        /// Session ID to connect to.
        "sessionId" => pub session_id: SessionId,
    }

    /// The host application's Microsoft Entra registration, shared by its sessions. This identifies the application requesting tokens, not their target resource.
    pub struct EntraAuthConfig {
        /// Application (client) ID of the host's Microsoft Entra registration. Must be nonblank. The runtime does not supply a default application.
        "clientId" => pub client_id: String,
        /// Application name reported by OneAuth to Microsoft Auth Telemetry System (MATS). Omit or leave blank to disable MATS telemetry without disabling authentication. OneAuth normalizes the name and may group applications into shared event tables.
        "matsAppName" if is_none => pub mats_app_name: Option<String>,
        /// Native OneAuth application descriptor ID. Omit or leave blank to use clientId. This does not change the OAuth client ID or isolate accounts from other applications.
        "oneAuthApplicationId" if is_none => pub one_auth_application_id: Option<String>,
    }

    /// Handshake result reporting the server's protocol version and package version on success.
    pub(crate) struct ConnectResult {
        /// Acknowledges that this connection's host-owned Entra token provider is enabled. Clients requesting it must reject a missing or false acknowledgement.
        #[doc = experimental_type_docs!()]
        "entraTokenProvider" if is_none => pub entra_token_provider: Option<bool>,
        /// Always true on success
        "ok" => pub ok: bool,
        /// Server protocol version number
        "protocolVersion" => pub protocol_version: i64,
        /// Reports support for typed SDK host configuration in the existing startup arguments.
        /// SDKs that supply host configuration must reject an absent or false acknowledgement.
        "runtimeHostConfiguration" if is_none => pub runtime_host_configuration: Option<bool>,
        /// True when authenticated SDK peers can read session.model.getSelectionCatalog.
        /// If absent, probe older owners before using the local cached catalog.
        "sessionModelSelectionCatalog" if is_none => pub session_model_selection_catalog: Option<bool>,
        /// Task kinds the server may return to this connection.
        "taskKinds" if is_none => pub task_kinds: Option<Vec<TaskKind>>,
        /// Server package version
        "version" => pub version: String,
    }

    /// Local file system absolute paths within the session working directory to check against its content-exclusion policy.
    pub struct ContentExclusionCheckPathsRequest {
        /// Local file system absolute paths within the session working directory to check. Results are returned in the same order, including duplicates.
        "paths" => pub paths: Vec<String>,
    }

    /// Batch content-exclusion result. Callers must fail closed when policy evaluation is unavailable.
    pub struct ContentExclusionCheckPathsResult {
        /// Whether the session's policy service was available for the complete batch. When false, checks is empty and callers must treat every requested path as excluded.
        "available" => pub available: bool,
        /// Per-path decisions in request order. Empty when available is false.
        "checks" => pub checks: Vec<ContentExclusionPathCheck>,
    }

    /// Candidate content-exclusion policies to validate, as the raw JSON text a host received. The text is supplied unparsed so that a syntax error and a schema violation are both reported by the runtime's own validator rather than by the caller's JSON parser.
    pub struct ContentExclusionValidatePoliciesRequest {
        /// Unparsed JSON text expected to hold an array of content-exclusion policies.
        "policiesJson" => pub policies_json: String,
    }

    /// The accepted policies, parsed and normalized. A rejected input is reported as an error rather than in this result.
    pub struct ContentExclusionValidatePoliciesResult {
        /// Validated policy objects in input order. Raw JSON preserves every field returned by the runtime's policy parser.
        "policies" => pub policies: Vec<serde_json::Value>,
    }

    /// JSON-RPC error.data for application code -32004. Carries no credentials or provider error details.
    pub struct CredentialContextErrorData {
        /// Stable discriminator. Consumers use this value instead of the error message.
        "code" => pub code: CredentialContextErrorCode,
    }

    /// Current enterprise restrictions on session customizations. Malformed managed policy fails closed. MCP also remains restricted while its policy is pending; other surfaces reflect resolved policy.
    pub(crate) struct CustomizationPolicy {
        /// Whether only managed and managed-plugin hooks are eligible.
        #[doc(hidden)]
        "allowManagedHooksOnly" => pub(crate) allow_managed_hooks_only: bool,
        /// Whether only managed MCP servers are eligible.
        #[doc(hidden)]
        "allowManagedMcpServersOnly" => pub(crate) allow_managed_mcp_servers_only: bool,
        /// Surfaces whose user and workspace customizations are blocked: skills, agents, hooks, mcp, or extensions.
        #[doc(hidden)]
        "lockedSurfaces" => pub(crate) locked_surfaces: Vec<String>,
        /// Plugin keys forced on by managed policy. Only a full plugin-name@marketplace-name identity authorizes a plugin under managed-only restrictions; bare names do not.
        #[doc(hidden)]
        "managedForceEnabledPluginKeys" => pub(crate) managed_force_enabled_plugin_keys: Vec<String>,
    }

    /// Result of one customization reload component.
    pub struct CustomizationReloadOutcome {
        /// Reason for a skipped component or description of a failure, when available
        "detail" if is_none => pub detail: Option<String>,
        /// Whether the component reloaded, was skipped, or failed
        "status" => pub status: CustomizationReloadStatus,
        /// Component whose reload was attempted or skipped
        "subsystem" => pub subsystem: CustomizationReloadSubsystem,
    }

    /// Results of reloading discovered session customizations. Inspect outcomes for reloaded, skipped, or failed subsystems; a rejection may follow partial mutation. Changes to the model-facing prompt and tools apply on the next turn.
    pub struct CustomizationsReloadResult {
        /// Errors from any component that could not be refreshed
        "errors" => pub errors: Vec<String>,
        /// Outcome of each component in reload order; a skipped component was not configured or loaded
        "outcomes" => pub outcomes: Vec<CustomizationReloadOutcome>,
        /// Warnings from skill discovery
        "warnings" => pub warnings: Vec<String>,
    }

    /// A caller-provided server-local file or directory to include in the debug bundle.
    pub struct DebugCollectLogsEntry {
        /// Relative path to use inside the staged bundle/archive.
        "bundlePath" => pub bundle_path: String,
        /// Kind of source path to include.
        "kind" => pub kind: DebugCollectLogsEntryKind,
        /// Server-local source path to read.
        "path" => pub path: String,
        /// How text content from this entry should be redacted. Defaults to plain-text. With none, no redaction is applied; the caller must ensure any necessary redaction is performed before this call.
        "redaction" if is_none => pub redaction: Option<DebugCollectLogsRedaction>,
        /// When true, collection fails if this entry cannot be read. Defaults to false, which records the entry in `skippedEntries`.
        "required" if is_none => pub required: Option<bool>,
    }

    /// Built-in session diagnostics to include in the bundle. Omitted fields default to true.
    pub struct DebugCollectLogsInclude {
        /// Server-local path to the current process log. When set, it is included as `process.log` and its directory is searched for prior logs from the same session.
        "currentProcessLogPath" if is_none => pub current_process_log_path: Option<String>,
        /// Include the session event log (`events.jsonl`). Defaults to true.
        "events" if is_none => pub events: Option<bool>,
        /// Server-local path to the session's events.jsonl file. Internal callers normally omit this and let the runtime derive it from the session.
        "eventsPath" if is_none => pub events_path: Option<String>,
        /// Maximum number of previous process logs to include. Defaults to 5.
        "previousProcessLogLimit" if is_none => pub previous_process_log_limit: Option<i64>,
        /// Server-local process log directory to search when `currentProcessLogPath` is unavailable, useful for collecting logs for inactive sessions.
        "processLogDirectory" if is_none => pub process_log_directory: Option<String>,
        /// Include process logs for the session. Defaults to true.
        "processLogs" if is_none => pub process_logs: Option<bool>,
        /// Include interactive shell logs written under the session's `shell-logs` directory. Defaults to true.
        "shellLogs" if is_none => pub shell_logs: Option<bool>,
    }

    /// Result of collecting a session debug bundle.
    pub struct DebugCollectLogsResult {
        /// Files included in the bundle.
        "entries" => pub entries: Vec<DebugCollectLogsCollectedEntry>,
        /// Destination kind that was written.
        "kind" => pub kind: DebugCollectLogsResultKind,
        /// Actual archive path or staging directory path written. This may differ from the requested path when no-overwrite suffixing or fallback-to-temp-directory was needed.
        "path" => pub path: String,
        /// Optional files or directories that could not be included.
        "skippedEntries" if is_none => pub skipped_entries: Option<Vec<DebugCollectLogsSkippedEntry>>,
    }

    /// Probability of one choice option.
    pub struct DecisionOptionProbability {
        /// Probability from 0 to 1.
        "probability" => pub probability: f64,
        /// Option value.
        "value" => pub value: String,
    }

    /// Probability of one score level.
    pub struct DecisionLevelProbability {
        /// Level label.
        "label" => pub label: String,
        /// Probability from 0 to 1.
        "probability" => pub probability: f64,
    }

    /// One rule or limit a request broke.
    pub struct DecisionViolation {
        /// The value the request had, when numeric.
        "actual" if is_none => pub actual: Option<i64>,
        /// The limit it broke, when numeric.
        "limit" if is_none => pub limit: Option<i64>,
        /// Where in the request, for example `questions[2].options`.
        "path" => pub path: String,
        /// Stable rule identifier, for example `minOptions` or `requestBytes`.
        "rule" => pub rule: String,
    }

    /// `data` of a JSON-RPC error returned by a `decisions.*` method.
    pub struct DecisionErrorData {
        /// Error category to branch on.
        "kind" => pub kind: DecisionErrorKind,
        /// How long to wait before retrying, for `rateLimited`.
        "retryAfterMs" if is_none => pub retry_after_ms: Option<i64>,
        /// HTTP status the backend returned, when the error came from it.
        "statusCode" if is_none => pub status_code: Option<i32>,
        /// Every limit or rule the request broke, for `invalidRequest` and `tooLarge`.
        "violations" if is_none => pub violations: Option<Vec<DecisionViolation>>,
    }

    /// One level of a score question's scale.
    pub struct DecisionLevel {
        /// Optional description of when this level applies.
        "description" if is_none => pub description: Option<String>,
        /// Short, unique name of the level, such as `Low`.
        "label" => pub label: String,
    }

    /// One candidate answer to a choice question.
    pub struct DecisionOption {
        /// Optional description of when this option applies.
        "description" if is_none => pub description: Option<String>,
        /// Identifier returned when the model picks this option. Letters, digits and `._:/@-`, 1-64 characters. The model reads it, so it must not hold anything the caller would not put in the context.
        "value" => pub value: String,
    }

    /// Token usage the backend reported for one request.
    pub struct DecisionUsage {
        /// Input tokens served from the backend's prompt cache, when reported.
        "cachedInputTokens" if is_none => pub cached_input_tokens: Option<i64>,
        /// Input tokens written to the backend's prompt cache, when reported.
        "cacheWriteTokens" if is_none => pub cache_write_tokens: Option<i64>,
        /// Input tokens, including cached and cache-write tokens.
        "inputTokens" => pub input_tokens: i64,
        /// Output tokens, including reasoning tokens.
        "outputTokens" => pub output_tokens: i64,
        /// Reasoning tokens, when reported.
        "reasoningTokens" if is_none => pub reasoning_tokens: Option<i64>,
    }

    /// The decision model's answers.
    pub struct DecisionsAskResult {
        /// One answer per question, in request order.
        "answers" => pub answers: Vec<DecisionAnswer>,
        /// Milliseconds from receiving the request to producing the result.
        "latencyMs" => pub latency_ms: i64,
        /// Decision model id that answered; valid as `model` in a later request.
        "model" => pub model: String,
        /// Model name the backend reported, when it differs from `model`. Informational only.
        "upstreamModel" if is_none => pub upstream_model: Option<String>,
        /// Token usage, when the backend reports it.
        "usage" if is_none => pub usage: Option<DecisionUsage>,
    }

    /// Extensions discovered from persisted Copilot home state and their effective loading mode. Launch-scoped additional plugins are not included.
    pub struct DiscoveredExtensions {
        /// Discovered user and enabled installed-plugin extensions from persisted Copilot home state
        "extensions" => pub extensions: Vec<DiscoveredExtension>,
        /// Effective extension loading mode. Defaults to load_and_augment when unset.
        "mode" => pub mode: DiscoveredExtensionMode,
    }

    /// Source-qualified extension identifiers to persistently disable for future sessions.
    pub struct DiscoveredExtensionsDisableRequest {
        /// Source-qualified user or plugin extension IDs to disable
        "ids" => pub ids: Vec<String>,
    }

    /// Source-qualified extension identifiers to persistently enable for future sessions.
    pub struct DiscoveredExtensionsEnableRequest {
        /// Source-qualified user or plugin extension IDs to enable
        "ids" => pub ids: Vec<String>,
    }

    /// One server-discovered hook action from user, repository, plugin, or managed-policy configuration.
    pub struct DiscoveredHook {
        /// File URI of the document defining this action on the selected runtime host, not the command or script it executes. Inline hooks point to their containing settings document or plugin manifest. Omitted for sources without a backing file, such as registry policy.
        "definitionFileUri" if is_none => pub definition_file_uri: Option<String>,
        /// Durable content hash used by hook enablement. Identical actions may intentionally share this key. Omitted when changing the user's disabled-hooks setting cannot change the action's current server-discovered state, including managed-policy hooks, session-start prompt actions, actions blocked by managed hooks lockdown or suppressed by disable-all settings, and projectless plugin actions that require project-directory expansion.
        "disableKey" if is_none => pub disable_key: Option<String>,
        /// Whether this action is enabled under the server-side discovery settings and managed hooks policy. Concrete sessions may differ because they can add session-specific directories, plugins, or trust. False when suppressed by managed hooks lockdown, `disableAllHooks`, or the user's `disabledHooks` setting.
        "enabled" => pub enabled: bool,
        /// Hook event that invokes this action.
        "hookType" => pub hook_type: HookType,
        /// Deterministic identifier for this server-discovered action row. It remains stable while the project, origin, source, event, action content, and duplicate ordinal are unchanged. This is row identity, not the key persisted in disabledHooks.
        "id" => pub id: String,
        /// The enabled state required by enterprise managed settings when managed policy controls this hook. True for managed-policy hooks and hooks of plugins strictly required by managed policy and loaded from the runtime-owned `installed-plugins` cache; false when managed hooks lockdown (`strictPluginOnlyCustomization` locking "hooks" or `allowManagedHooksOnly`) blocks this hook; omitted when managed settings do not control this hook.
        "managedDesiredEnabled" if is_none => pub managed_desired_enabled: Option<bool>,
        /// Configuration tier that contributed this hook action.
        "origin" => pub origin: HookOrigin,
        /// Opaque identity of the plugin owning this action. Matches plugins.list().plugins[].id and MCP effectiveSource.plugin.id on the same runtime host. Compare the complete value without parsing it. Omitted for non-plugin hooks.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// Input project path for which this server-side action was resolved. Set on every row returned for project-scoped discovery, including repeated user and policy actions.
        "projectPath" if is_none => pub project_path: Option<String>,
        /// Human-readable source label, such as a hook file path, settings source, or plugin name.
        "source" if is_none => pub source: Option<String>,
    }

    /// Models offered for agent conversations by one provider instance. Adapters exclude known-incompatible models, but retain candidates with unknown capabilities. Listing does not guarantee compatibility.
    pub struct DiscoveredModelList {
        /// Provider-native models in provider order.
        "models" => pub models: Vec<DiscoveredModel>,
        /// Typed operation outcome.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
    }

    /// Terminal foreground change that the runtime already admits.
    pub struct EmbedderForegroundRequest {
        /// Original connection that requests the UI change.
        "connectionId" => pub connection_id: i64,
        /// Whether the runtime already owns the active session.
        "nativeSessionActive" => pub native_session_active: bool,
        /// Canonical public session ID to display.
        "sessionId" => pub session_id: SessionId,
    }

    /// Result of a terminal foreground change.
    pub struct EmbedderForegroundResult {
        /// User-facing refusal when the UI cannot display the session.
        "error" if is_none => pub error: Option<String>,
        /// Whether the UI displays the requested session.
        "success" => pub success: bool,
    }

    /// Slash-prefixed command string to enqueue for FIFO processing.
    pub struct EnqueueCommandParams {
        /// Slash-prefixed command string to enqueue, e.g. '/compact' or '/model gpt-4'. Queued FIFO with any in-flight items; if the session is idle, processing kicks off immediately.
        "command" => pub command: String,
        /// Optional user-facing text for the queue row. The command string is shown when omitted.
        "displayText" if is_none => pub display_text: Option<String>,
    }

    pub struct EntraTokenAcquireRequestIdentity {
        /// Host account to revalidate. When supplied, the response must identify this exact account.
        "accountId" if is_none => pub account_id: Option<String>,
        /// Effective application client ID. Treat it as opaque.
        "clientId" => pub client_id: String,
        /// Entra identity or resource-token acquisition discriminator.
        "kind" => pub kind: EntraTokenAcquireRequestIdentityKind,
        /// Interaction policy. Only a fresh explicit sign-in may select an unpinned account.
        "reason" => pub reason: EntraTokenAcquireReason,
    }

    pub struct EntraTokenAcquireRequestToken {
        /// Pinned opaque host account ID. The response must identify this exact account.
        "accountId" => pub account_id: String,
        /// Target resource audience, when known.
        "audience" if is_none => pub audience: Option<String>,
        /// Effective application client ID, including any resource-specific override.
        "clientId" => pub client_id: String,
        /// Entra identity or resource-token acquisition discriminator.
        "kind" => pub kind: EntraTokenAcquireRequestTokenKind,
        /// Interaction policy. Renewal must remain silent.
        "reason" => pub reason: EntraTokenAcquireReason,
        /// Scopes required for this resource token.
        "scopes" => pub scopes: Vec<String>,
        /// Bypass cached access tokens without changing account selection or interaction policy.
        "skipCachedAccessToken" => pub skip_cached_access_token: bool,
        /// Target Entra tenant, when different from the host's default.
        "tenant" if is_none => pub tenant: Option<String>,
    }

    pub struct EntraTokenAcquireResultIdentity {
        /// Stable, account-specific opaque host ID, preserved exactly as the suffix of entra:`<accountId>` and echoed on later requests. Must remain stable across renewal, reauthentication, reconnect and restart. Nonblank, without control characters, and at most 480 UTF-8 bytes; hosts may namespace their IDs.
        "accountId" => pub account_id: String,
        /// Entra acquisition response variant discriminator.
        "kind" => pub kind: EntraTokenAcquireResultIdentityKind,
        /// Required Entra tenant ID, stored as non-secret parent-account metadata for service routing. Microsoft internal tenants use MSIT Loki; other tenants use production. Does not affect account identity.
        "tenantId" => pub tenant_id: String,
        /// Optional human-readable account label. Never used as account identity.
        "username" if is_none => pub username: Option<String>,
    }

    pub struct EntraTokenAcquireResultToken {
        /// Nonblank resource access token. The host owns its caching and renewal.
        "accessToken" => pub access_token: String,
        /// Exact host account ID supplied in the request.
        "accountId" => pub account_id: String,
        /// Entra acquisition response variant discriminator.
        "kind" => pub kind: EntraTokenAcquireResultTokenKind,
    }

    pub struct EntraTokenAcquireResultUnavailable {
        /// Entra acquisition response variant discriminator.
        "kind" => pub kind: EntraTokenAcquireResultUnavailableKind,
    }

    pub struct EntraTokenAcquireResultCancelled {
        /// Entra acquisition response variant discriminator.
        "kind" => pub kind: EntraTokenAcquireResultCancelledKind,
    }

    /// Hosting capabilities and session capacity advertised by an environment.
    pub struct EnvironmentCapabilities {
        /// Advertised Agent Host Protocol version.
        "ahpVersion" if is_none => pub ahp_version: Option<String>,
        /// Current session count, when advertised.
        "currentSessions" if is_none => pub current_sessions: Option<i64>,
        /// Feature identifiers advertised by the environment.
        "features" => pub features: Vec<String>,
        /// Maximum session capacity, when advertised.
        "maxSessions" if is_none => pub max_sessions: Option<i64>,
    }

    /// Identify a user-managed Mission Control environment to delete.
    pub struct EnvironmentsDeleteRequest {
        /// User-managed environment to delete. GitHub-managed environments cannot be deleted.
        "environmentId" => pub environment_id: String,
    }

    /// Identify a Mission Control environment to retrieve.
    pub struct EnvironmentsGetRequest {
        /// Identifier assigned by Mission Control.
        "environmentId" => pub environment_id: String,
    }

    /// Safe discovery information. Host-side relay bootstrap credentials are never included.
    pub struct GitHubEnvironment {
        /// Hosting capabilities advertised by the environment.
        "capabilities" if is_none => pub capabilities: Option<EnvironmentCapabilities>,
        /// Identifier assigned by Mission Control.
        "id" => pub id: String,
        /// Compute kind reported by Mission Control.
        "kind" => pub kind: EnvironmentKind,
        /// Discovery labels attached to the environment.
        "labels" if is_none => pub labels: Option<HashMap<String, String>>,
        /// Timestamp of the last heartbeat received by Mission Control.
        "lastHeartbeatAt" if is_none => pub last_heartbeat_at: Option<String>,
        /// Human-readable environment name.
        "name" => pub name: String,
        /// Organization identifier, when the environment belongs to an organization.
        "orgId" if is_none => pub org_id: Option<String>,
        /// Identifier of the environment owner.
        "ownerId" if is_none => pub owner_id: Option<String>,
        /// Owner category reported by Mission Control.
        "ownerType" if is_none => pub owner_type: Option<String>,
        /// Open-ended operational status vocabulary.
        "status" => pub status: String,
    }

    /// Safe discovery information for the requested environment.
    pub struct EnvironmentsGetResult {
        /// The requested environment without relay bootstrap credentials.
        "environment" => pub environment: GitHubEnvironment,
    }

    /// Optional discovery filters supported by GitHub Mission Control.
    pub struct EnvironmentsListRequest {
        /// Restrict discovery to this compute kind.
        "kind" if is_none => pub kind: Option<EnvironmentKind>,
        /// Operational status, such as online, offline, degraded, waking, or draining.
        "status" if is_none => pub status: Option<String>,
    }

    /// Environments visible to the authenticated caller and matching the supplied filters.
    pub struct EnvironmentsListResult {
        /// Safe discovery records without relay bootstrap credentials.
        "environments" => pub environments: Vec<GitHubEnvironment>,
        /// Server-requested minimum delay before automatically listing again, in milliseconds.
        "retryAfterMs" if is_none => pub retry_after_ms: Option<i64>,
    }

    /// Parameters for escalating the current or most recent Auto/Fusion turn to a stronger pre-minted model or plan (Escalate & Fix).
    pub struct EscalateRequest {
        /// Optional user guidance appended to the escalated Escalate & Fix handoff turn.
        "userMessage" if is_none => pub user_message: Option<String>,
    }

    /// Result of escalating a session turn to a stronger model or Fusion plan (Escalate & Fix).
    pub struct EscalateResult {
        /// Model ID that was active before escalation.
        "fromModel" => pub from_model: String,
        /// Message ID of the newly dispatched escalated turn.
        "messageId" if is_none => pub message_id: Option<String>,
        /// Validated model or Fusion workflow plan that escalation switched to.
        "target" => pub target: EscalationTarget,
    }

    /// Cursor, batch size, and optional long-poll/filter parameters for reading session events.
    pub struct EventLogReadRequest {
        /// Optional non-empty list of subagent identifiers. When provided, only events owned by one of these agents are returned; ownership recognizes the event envelope's agentId plus legacy data.agentId and data.parentToolCallId markers. This filter takes precedence over agentScope.
        "agentIds" if is_none => pub agent_ids: Option<Vec<String>>,
        /// Agent-scope filter: 'primary' returns only main-agent events plus events whose type starts with 'subagent.' (matching the typed-subscription default behavior); 'all' returns events from all agents (matching wildcard-subscription behavior). Default is 'all' to preserve wildcard semantics for catch-up callers.
        "agentScope" if is_none => pub agent_scope: Option<EventsAgentScope>,
        /// Opaque cursor returned by a previous read in the same view. Omit on the first call to start from the beginning of the selected view.
        "cursor" if is_none => pub cursor: Option<String>,
        /// Direction to page through the session's persisted event history. 'forward' (default) pages from the cursor toward newer events (or from the start of history when no cursor is given). 'backward' enables tail-first reads: with no cursor it returns the NEWEST `max` events, and the returned cursor pages toward OLDER events on subsequent backward reads. Events within a returned batch are always in chronological (oldest-to-newest) order, even for a backward read. Backward reads cover PERSISTED history only; ephemeral events are never returned by a backward read. `direction` selects the INITIAL read only: the returned cursor is self-describing, so a continuation read pages in the cursor's own direction regardless of the `direction` passed alongside it — a forward cursor always pages forward and a backward cursor always pages backward. Pass the direction that matches the cursor to avoid confusion.
        "direction" if is_none => pub direction: Option<EventsReadDirection>,
        /// When false, skip ephemeral events entirely and return only durable (persisted) events. History-backfill callers that discard ephemerals anyway should set this so the read is bounded by the durable log length instead of racing the ephemeral ring on a busy session. Defaults to true (ephemerals are interleaved with durable events in creation order). Ignored by backward reads, which always cover persisted history only.
        "includeEphemeral" if is_none => pub include_ephemeral: Option<bool>,
        /// Maximum number of events to return in this batch (1–1000, default 200).
        "max" if is_none => pub max: Option<i64>,
        /// Either '*' to receive all event types, or a non-empty list of event types to receive
        "types" if is_none => pub types: Option<serde_json::Value>,
        /// Event stream to read. 'history' (default) returns original events and lazily follows predecessor journals, excluding checkpoint copies. 'replay' reads only the active replay head, including checkpoint state, without opening predecessor journals. Use replay for current state and fast transcript previews; use history to reconstruct the original visible transcript. Cursors must remain within the view that produced them.
        "view" if is_none => pub view: Option<EventsReadView>,
        /// Milliseconds to wait for new events when the cursor is at the tail of history. 0 (default) returns immediately even if no events are available. Capped at 30000ms. Ephemeral events that arrive during the wait are delivered in this batch but are NOT replayable on a subsequent read (use a non-zero waitMs in your next call to capture future ephemerals as they happen). This applies to forward reads only: a backward read always returns immediately and ignores `waitMs`, because backward paging covers persisted history only while new events append at the tail (the opposite end from a backward page), so no blocking or ephemeral delivery can occur.
        "waitMs" if is_none => pub wait_ms: Option<i32>,
    }

    /// Indicates whether the operation succeeded.
    pub struct EventLogReleaseInterestResult {
        /// Whether the operation succeeded
        "success" => pub success: bool,
    }

    /// Snapshot of the current tail cursor without returning any events. Use this when a consumer wants to subscribe to live events going forward without first paginating through the entire persisted history (which would happen if `read` were called without a cursor on a long-lived session).
    pub struct EventLogTailResult {
        /// Opaque cursor pointing at the current tail of the session's persisted-events history. Pass back to `read` to receive only events that arrive AFTER this snapshot. When the session has no events, this returns the same sentinel as an unset cursor (i.e. equivalent to omitting the cursor on a first read).
        "cursor" => pub cursor: String,
    }

    /// Batch of session events returned by a read, with cursor and continuation metadata.
    pub struct EventsReadResult {
        /// Opaque cursor for the next read. Pass back unchanged in the next read.cursor to continue from where this read left off. Always present, even when no events were returned. For a backward read this cursor pages toward OLDER events; keep passing `direction: backward` with it (the cursor is also self-describing, so backward paging continues correctly).
        "cursor" => pub cursor: String,
        /// Cursor status: 'ok' means the cursor was applied successfully. For session.eventLog.read, 'expired' means the cursor referred to an event that no longer exists in active history and the read fell back to a boundary of the remaining history: the beginning for a forward read or the newest window for a backward read. That fallback may overlap already rendered events, so active-session consumers should reset, rebase, or deduplicate before continuing. sessions.readPersistedEvents has stricter snapshot semantics: 'expired' returns an empty terminal page and never switches to a replacement journal generation. Other persisted-read I/O failures are RPC errors with diagnostics, not cursor expiry.
        "cursorStatus" => pub cursor_status: EventsCursorStatus,
        /// Session events for this batch, merged into a single stream in creation order: durable (persisted) events and ephemeral events interleave exactly as they were emitted. Set `includeEphemeral: false` to receive only durable events. Ephemeral events are never replayable once pruned from the in-memory ring, so a consumer that needs them should keep reading with a non-zero `waitMs`. For a backward (tail-first) read, the returned window contains persisted events only, still in chronological (oldest-to-newest) append order.
        "events" => pub events: Vec<SessionEvent>,
        /// True when more events are available in the read's direction. For a backward read, true means older persisted events remain before the returned window. A persisted-event page may contain fewer than `max` events because of its byte budget while still reporting hasMore true; continue according to this flag rather than the event count.
        "hasMore" => pub has_more: bool,
    }

    /// Slash command name and argument string to execute synchronously.
    pub struct ExecuteCommandParams {
        /// Argument string to pass to the command (empty string if none).
        "args" => pub args: String,
        /// Name of the slash command to invoke (without the leading '/').
        "commandName" => pub command_name: String,
    }

    /// Error message produced while executing the command, if any.
    pub struct ExecuteCommandResult {
        /// Error message produced while executing the command, if any. Omitted when the handler succeeded.
        "error" if is_none => pub error: Option<String>,
    }

    /// Expanded external tool result payload
    pub struct ExternalToolTextResultForLlm {
        /// Base64-encoded binary results returned to the model
        "binaryResultsForLlm" if is_none => pub binary_results_for_llm: Option<Vec<ExternalToolTextResultForLlmBinaryResultsForLlm>>,
        /// Structured content blocks from the tool
        "contents" if is_none => pub contents: Option<Vec<serde_json::Value>>,
        /// Optional error message for failed executions
        "error" if is_none => pub error: Option<String>,
        /// Execution outcome classification. Optional for back-compat; normalized to 'success' (or 'failure' when error is present) when missing or unrecognized.
        "resultType" if is_none => pub result_type: Option<String>,
        /// Detailed log content for timeline display
        "sessionLog" if is_none => pub session_log: Option<String>,
        /// When true, bypass spill-to-file processing for this result. False or omitted uses the session's normal large-output policy.
        "skipLargeOutputProcessing" if is_none => pub skip_large_output_processing: Option<bool>,
        /// Text result returned to the model
        "textResultForLlm" => pub text_result_for_llm: String,
        /// Tool references returned by a tool-search override: names of deferred tools to surface to the model. When set, the tool result is materialized as `tool_reference` content blocks (rather than plain text) so the model knows which deferred tools are now available.
        "toolReferences" if is_none => pub tool_references: Option<Vec<String>>,
        /// Optional tool-specific telemetry
        "toolTelemetry" if is_none => pub tool_telemetry: Option<HashMap<String, serde_json::Value>>,
    }

    /// Audio content block with base64-encoded data
    pub struct ExternalToolTextResultForLlmContentAudio {
        /// Base64-encoded audio data
        "data" => pub data: String,
        /// MIME type of the audio (e.g., audio/wav, audio/mpeg)
        "mimeType" => pub mime_type: String,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentAudioType,
    }

    /// Image content block with base64-encoded data
    pub struct ExternalToolTextResultForLlmContentImage {
        /// Base64-encoded image data
        "data" => pub data: String,
        /// MIME type of the image (e.g., image/png, image/jpeg)
        "mimeType" => pub mime_type: String,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentImageType,
    }

    /// Embedded resource content block with inline text or binary data
    pub struct ExternalToolTextResultForLlmContentResource {
        /// The embedded resource contents, either text or base64-encoded binary
        "resource" => pub resource: serde_json::Value,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentResourceType,
    }

    /// Icon image for a resource
    pub struct ExternalToolTextResultForLlmContentResourceLinkIcon {
        /// MIME type of the icon image
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Available icon sizes (e.g., ['16x16', '32x32'])
        "sizes" if is_none => pub sizes: Option<Vec<String>>,
        /// URL or path to the icon image
        "src" => pub src: String,
        /// Theme variant this icon is intended for
        "theme" if is_none => pub theme: Option<ExternalToolTextResultForLlmContentResourceLinkIconTheme>,
    }

    /// Resource link content block referencing an external resource
    pub struct ExternalToolTextResultForLlmContentResourceLink {
        /// Human-readable description of the resource
        "description" if is_none => pub description: Option<String>,
        /// Icons associated with this resource
        "icons" if is_none => pub icons: Option<Vec<ExternalToolTextResultForLlmContentResourceLinkIcon>>,
        /// MIME type of the resource content
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Resource name identifier
        "name" => pub name: String,
        /// Size of the resource in bytes
        "size" if is_none => pub size: Option<i64>,
        /// Human-readable display title for the resource
        "title" if is_none => pub title: Option<String>,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentResourceLinkType,
        /// URI identifying the resource
        "uri" => pub uri: String,
    }

    /// Shell command exit metadata with optional output preview
    pub struct ExternalToolTextResultForLlmContentShellExit {
        /// Working directory where the shell command was executed
        "cwd" if is_none => pub cwd: Option<String>,
        /// Exit code from the completed shell command
        "exitCode" => pub exit_code: i64,
        /// Path reported in the shell session's filesystem namespace when shell output exceeded the configured large-output threshold.
        "outputFilePath" if is_none => pub output_file_path: Option<String>,
        /// Output associated with this shell command, if available. May be partial, truncated, or a preview; not guaranteed to be full output.
        "outputPreview" if is_none => pub output_preview: Option<String>,
        /// Whether outputPreview is known to be incomplete or truncated
        "outputTruncated" if is_none => pub output_truncated: Option<bool>,
        /// Shell id, as assigned by Copilot runtime
        "shellId" => pub shell_id: String,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentShellExitType,
    }

    /// Terminal/shell output content block with optional exit code and working directory
    pub struct ExternalToolTextResultForLlmContentTerminal {
        /// Working directory where the command was executed
        "cwd" if is_none => pub cwd: Option<String>,
        /// Process exit code, if the command has completed
        "exitCode" if is_none => pub exit_code: Option<i64>,
        /// Terminal/shell output text
        "text" => pub text: String,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentTerminalType,
    }

    /// Plain text content block
    pub struct ExternalToolTextResultForLlmContentText {
        /// The text content
        "text" => pub text: String,
        /// Content block type discriminator
        "type" => pub r#type: ExternalToolTextResultForLlmContentTextType,
    }

    /// Acknowledges a local cancellation request, not remote erasure.
    pub(crate) struct FeedbackUploadCancelResult {
        /// Whether cancellation was requested before the operation became terminal.
        "cancelRequested" => pub cancel_requested: bool,
    }

    /// Identifies the upload owned by this connection.
    pub(crate) struct FeedbackUploadOperationRequest {
        /// Opaque operation identifier returned by start; never grants ownership itself.
        "operationId" => pub operation_id: String,
    }

    /// Terminal outcome. The saved local file is retained on every outcome.
    pub(crate) struct FeedbackUploadOutcome {
        /// Fixed safe error text, excluding raw service responses and credentials.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// HTTP status associated with a failure when available.
        "httpStatus" if is_none => pub http_status: Option<i32>,
        /// Acceptance, failure, or local cancellation.
        #[doc(hidden)]
        "status" => pub(crate) status: FeedbackUploadStatus,
        /// Total compressed archive size, or zero when unavailable.
        "totalBytes" => pub total_bytes: i64,
        /// Acknowledged archive bytes.
        "uploadedBytes" => pub uploaded_bytes: i64,
    }

    /// Latest local progress snapshot for the saved archive.
    pub(crate) struct FeedbackUploadProgress {
        /// Current upload phase.
        #[doc(hidden)]
        "phase" => pub(crate) phase: FeedbackUploadPhase,
        /// True when no further upload work remains.
        "terminal" => pub terminal: bool,
        /// Compressed archive byte count once the file has been hashed.
        "totalBytes" if is_none => pub total_bytes: Option<i64>,
        /// Bytes acknowledged by the service, excluding repeated part retries.
        "uploadedBytes" => pub uploaded_bytes: i64,
    }

    /// Read local progress, optionally waiting for a changed revision or terminal outcome. Does not poll the service.
    pub(crate) struct FeedbackUploadReadRequest {
        /// When supplied, wait until this revision changes or the operation settles.
        "afterRevision" if is_none => pub after_revision: Option<i64>,
        /// Opaque operation identifier returned by start.
        "operationId" => pub operation_id: String,
    }

    /// Fresh consent to upload one saved CLI feedback archive with one saved GitHub.com account of this connection's original account owner.
    pub(crate) struct FeedbackUploadStartForAccountRequest {
        /// True only after the user has reviewed and affirmatively accepted the upload disclosure.
        "affirmativeConsent" => pub affirmative_consent: bool,
        /// Path of the saved gzip-compressed tar archive to upload. The runtime never deletes it.
        "archivePath" => pub archive_path: String,
        /// Opaque credential selector returned by account.getAllUsers.
        "selectionId" => pub selection_id: String,
    }

    /// Fresh consent to upload the one archive and account authorized at host launch.
    pub(crate) struct FeedbackUploadStartRequest {
        /// True only after the user has reviewed and affirmatively accepted the upload disclosure.
        "affirmativeConsent" => pub affirmative_consent: bool,
    }

    /// Result of disposing a fetch handle.
    pub struct FetchCancelResult {
        /// True if this connection owned a live handle. False for unknown, disposed, or foreign handles.
        "canceled" => pub canceled: bool,
    }

    /// The connection-owned HTTP request handle allocated by fetch.create.
    pub struct FetchCreateResult {
        /// Opaque handle. Other connections cannot start, read, or cancel it.
        "requestId" => pub request_id: RequestId,
    }

    /// JSON-RPC error.data for file creation, writes, completion, or incomplete-file cleanup failures (-32603).
    pub struct FetchFileErrorData {
        /// Always fileSystem; these errors do not describe an HTTP transport failure.
        "kind" => pub kind: FetchFileErrorKind,
        /// The failed filesystem operation.
        "operation" => pub operation: FetchFileOperation,
        /// Platform error number, when supplied by the operating system.
        "osErrorCode" if is_none => pub os_error_code: Option<i64>,
    }

    /// One HTTP header entry. Repeated names retain their value order.
    pub struct FetchHeader {
        /// HTTP header name.
        "name" => pub name: String,
        /// HTTP header value.
        "value" => pub value: String,
    }

    /// Per-request proxy environment. An empty object disables ambient proxies.
    pub struct FetchProxyEnv {
        /// Proxy for HTTP targets.
        "httpProxy" if is_none => pub http_proxy: Option<String>,
        /// Proxy for HTTPS targets.
        "httpsProxy" if is_none => pub https_proxy: Option<String>,
        /// Comma-separated proxy bypass patterns.
        "noProxy" if is_none => pub no_proxy: Option<String>,
    }

    /// One candidate route, in the order the fetch engine tries them.
    pub struct FetchProxyRoute {
        /// Proxy URL for this candidate, without user information; the runtime removes any proxy credentials. Absent means a direct connection.
        "proxyUrl" if is_none => pub proxy_url: Option<String>,
    }

    /// A response byte range, or EOF. EOF and transport failures dispose the handle.
    pub struct FetchReadResult {
        /// Response bytes encoded as standard base64. Empty at EOF.
        "body" => pub body: String,
        /// True at EOF. Do not read the handle again after EOF.
        "done" => pub done: bool,
        /// At EOF, whether TLS did not attest to the end of a close-delimited event stream.
        "endedAtUnverifiedEof" => pub ended_at_unverified_eof: bool,
    }

    /// A fetch handle owned by the SDK connection that created it.
    pub struct FetchRequestId {
        /// Opaque handle. Other connections cannot start, read, or cancel it.
        "requestId" => pub request_id: RequestId,
    }

    /// A target URL whose proxy route the shared fetch engine should report.
    pub struct FetchResolveProxyRequest {
        /// Absolute http or https target URL.
        "url" => pub url: String,
    }

    /// The proxy routes the shared fetch engine would use for the target, without network work to the target.
    pub struct FetchResolveProxyResult {
        /// Candidate routes in fallback order. Never empty.
        "routes" => pub routes: Vec<FetchProxyRoute>,
        /// Where the decision came from: environment, bypass, client, none, os_static, pac, wpad, or unavailable. Routing provenance only; it does not show that the caller can authenticate to the proxy.
        "source" => pub source: String,
    }

    /// An HTTP request through the shared network transport.
    pub struct FetchSendParams {
        /// Permit loopback DNS pins. Defaults to false. This is not a general URL admission policy.
        "allowLocalhost" if is_none => pub allow_localhost: Option<bool>,
        /// Request bytes encoded as standard base64. Omission sends no body.
        "body" if is_none => pub body: Option<String>,
        /// Maximum decoded response bytes. Only text mode defaults to 1048576; file and stream modes have no default limit.
        /// Explicit zero permits only an empty body. Exceeding the limit fails without truncation.
        "bodyLimitBytes" if is_none => pub body_limit_bytes: Option<i64>,
        /// An existing connection-owned credential capability. Each same-origin hop resolves fresh credentials.
        /// Conflicting headers fail. Cross-origin redirects drop credentials but retain the original authority.
        /// HTTPS downgrades fail. Omission adds no service credentials.
        "credentialContextId" if is_none => pub credential_context_id: Option<String>,
        /// Destination on the runtime host, required only for file mode. Must not already exist.
        /// The caller owns completed files. Failed or canceled requests remove their incomplete files.
        "destinationPath" if is_none => pub destination_path: Option<String>,
        /// Disable idle connection reuse. Defaults to false.
        "disableConnectionReuse" if is_none => pub disable_connection_reuse: Option<bool>,
        /// Header entries in input order. Repeated names are not combined.
        "headers" if is_none => pub headers: Option<Vec<FetchHeader>>,
        /// HTTP method. Defaults to GET.
        "method" if is_none => pub method: Option<String>,
        /// DNS address pins. Internal pins bypass proxies; public pins yield to configured proxies.
        "pinnedAddresses" if is_none => pub pinned_addresses: Option<Vec<String>>,
        /// Proxy overrides. Omission reads the process proxy environment per request.
        "proxyEnv" if is_none => pub proxy_env: Option<FetchProxyEnv>,
        /// Force proxy Negotiate authentication when supported. Defaults to false; automatic proxy negotiation remains enabled.
        "proxyNegotiateAuth" if is_none => pub proxy_negotiate_auth: Option<bool>,
        /// Optional proxy Kerberos service principal override.
        "proxyNegotiateSpn" if is_none => pub proxy_negotiate_spn: Option<String>,
        /// Read timeout in milliseconds. Defaults to 700000. Explicit zero is preserved.
        "readTimeoutMs" if is_none => pub read_timeout_ms: Option<i64>,
        /// Redirect policy. Defaults to follow.
        "redirect" if is_none => pub redirect: Option<FetchRedirect>,
        /// Connection-owned handle returned by fetch.create. Each handle can start only once.
        "requestId" => pub request_id: RequestId,
        /// Response consumption mode. Stream returns headers immediately; text and file consume the complete body.
        "responseMode" => pub response_mode: FetchResponseMode,
        /// Total request timeout in milliseconds, including body consumption. Omission sets no total deadline.
        "timeoutMs" if is_none => pub timeout_ms: Option<i64>,
        /// Absolute target URL.
        "url" => pub url: String,
    }

    /// JSON-RPC error.data for fetch.send/read transport failures (-32603). The transport-code token remains unchanged.
    pub struct FetchTransportErrorData {
        /// The engine transport code, when available. An unclassified HTTP client failure uses "unknown".
        "code" if is_none => pub code: Option<String>,
        /// The shared engine's failure category.
        "kind" => pub kind: FetchTransportErrorKind,
        /// The engine's network-error classification. This does not select a retry policy.
        "networkError" => pub network_error: bool,
        /// The engine's permanent-request-failure classification. This does not select a retry policy.
        "permanentRequestFailure" => pub permanent_request_failure: bool,
    }

    /// Folder path to add to trusted folders.
    pub struct FolderTrustAddParams {
        /// Folder path to mark as trusted
        "path" => pub path: String,
    }

    /// Local folder and configuration root for persistent trust.
    pub struct FolderTrustAddTrustedParams {
        /// Configuration directory override. When absent, use COPILOT_HOME or the OS home, not a session or server root.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Local folder to trust. The runtime applies its existing canonicalization and Git-root rules.
        "path" => pub path: String,
    }

    /// Folder path to check for trust.
    pub struct FolderTrustCheckParams {
        /// Folder path to check
        "path" => pub path: String,
    }

    /// Folder trust check result.
    pub struct FolderTrustCheckResult {
        /// Whether the folder is trusted
        "trusted" => pub trusted: bool,
    }

    /// A folder to check against a persisted trusted-folders list, and the configuration directory holding that list.
    pub(crate) struct FolderTrustIsTrustedParams {
        /// Configuration directory to read the trusted-folders list from. Omit it to read the default location; supply it when the host has redirected its configuration, or the check answers from a list the host is not using.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Folder to check. A folder counts as trusted when it is itself listed, when an ancestor is listed, or when its git root is listed.
        "path" => pub path: String,
    }

    /// Repository and branch that own a canonical Forge proposal.
    pub struct ForgeProposalScope {
        /// Branch name, or the existing unknown sentinel.
        "branch_name" => pub branch_name: String,
        /// Working tree root, in the existing persisted path format.
        "git_root_path" => pub git_root_path: String,
        /// Repository name, absent when the checkout has no known remote.
        "repo_name" if is_none => pub repo_name: Option<String>,
        /// Repository owner, absent when the checkout has no known remote.
        "repo_owner" if is_none => pub repo_owner: Option<String>,
    }

    /// Starts an on-demand or automatic Forge proposal generation.
    pub(crate) struct ForgeProposalBeginRequest {
        /// Repository and branch that own the new generation.
        "scope" => pub scope: ForgeProposalScope,
        /// Generation trigger.
        "triggerMode" => pub trigger_mode: ForgeProposalTriggerMode,
        /// Original path-to-content workspace capture.
        "workspaceBeforeByPath" if is_none => pub workspace_before_by_path: Option<HashMap<String, String>>,
        /// Exact path-to-base64 workspace capture. An empty map still marks an exact capture.
        "workspaceBinaryBeforeByPath" if is_none => pub workspace_binary_before_by_path: Option<HashMap<String, String>>,
    }

    /// Generating proposal created by the runtime.
    pub(crate) struct ForgeProposalBeginResult {
        /// New proposal in the generating state, with its runtime-assigned identifier.
        "proposal" => pub proposal: ForgeProposalRecord,
    }

    /// Proposal identifier whose exact binary before-generation capture is requested.
    pub(crate) struct ForgeProposalBinaryBeforeRequest {
        /// Canonical proposal identifier.
        "id" => pub id: String,
    }

    /// Exact binary before-generation capture of one proposal.
    pub(crate) struct ForgeProposalBinaryBeforeResult {
        /// Path-to-base64 capture. Absent when the proposal has no exact capture; an empty map still
        /// marks an exact capture.
        "contents" if is_none => pub contents: Option<HashMap<String, String>>,
    }

    /// Fails stale generations in one canonical proposal scope.
    pub struct ForgeProposalFailStaleRequest {
        /// Repository and branch to inspect.
        "scope" => pub scope: ForgeProposalScope,
        /// Generation age in milliseconds. Defaults to fifteen minutes.
        "timeoutMs" if is_none => pub timeout_ms: Option<f64>,
    }

    /// Number of generations that the canonical store marked failed.
    pub struct ForgeProposalFailStaleResult {
        /// Number of changed proposal rows.
        "count" => pub count: i64,
    }

    /// Lists canonical Forge proposals in one scope.
    pub(crate) struct ForgeProposalListRequest {
        /// Repository and branch to list.
        "scope" => pub scope: ForgeProposalScope,
        /// Statuses to include. Absent or empty includes every status.
        "statuses" if is_none => pub statuses: Option<Vec<ForgeProposalStatus>>,
    }

    /// Canonical Forge proposals in one scope.
    pub(crate) struct ForgeProposalListResult {
        /// Matching proposals, most recently updated first.
        "proposals" => pub proposals: Vec<ForgeProposalRecord>,
    }

    /// Reconciles a generated artifact with the configured canonical store.
    pub struct ForgeProposalReconcileRequest {
        /// Content-addressed artifact identity.
        "fingerprint" => pub fingerprint: String,
        /// Ordered restoration metadata.
        "manifest" => pub manifest: Vec<ForgeProposalManifestEntry>,
        /// Existing generation identifier, when generation started earlier.
        "proposalId" if is_none => pub proposal_id: Option<String>,
        /// Repository and branch that own the proposal.
        "scope" => pub scope: ForgeProposalScope,
        /// File-change counts.
        "summary" => pub summary: ForgeProposalSummary,
        /// Whether a new generation may start when no existing generation completes.
        "triggerMode" => pub trigger_mode: ForgeProposalTriggerMode,
        /// Original workspace capture for an on-demand generation.
        "workspaceBeforeByPath" if is_none => pub workspace_before_by_path: Option<HashMap<String, String>>,
    }

    /// Existing ready proposal or completed generation; null for an ineligible automatic generation.
    pub struct ForgeProposalReconcileResult {
        /// Canonical proposal selected or completed by reconciliation.
        "proposal" => pub proposal: Option<ForgeProposalRecord>,
    }

    /// Moves one canonical Forge proposal to another status.
    pub(crate) struct ForgeProposalTransitionRequest {
        /// Current statuses that permit the transition. Absent or empty permits any status.
        "expectedStatuses" if is_none => pub expected_statuses: Option<Vec<ForgeProposalStatus>>,
        /// Failure classification to store with the new status.
        "failureReason" if is_none => pub failure_reason: Option<String>,
        /// Canonical proposal identifier.
        "id" => pub id: String,
        /// New status.
        "status" => pub status: ForgeProposalStatus,
    }

    /// Whether the canonical store changed the proposal.
    pub(crate) struct ForgeProposalTransitionResult {
        /// False when the proposal does not exist or its status was not expected.
        "transitioned" => pub transitioned: bool,
    }

    /// Proposal identifier whose before-generation capture is requested.
    pub struct ForgeProposalWorkspaceBeforeRequest {
        /// Canonical proposal identifier.
        "id" => pub id: String,
    }

    /// Stored before-generation capture, or null when no capture exists.
    pub struct ForgeProposalWorkspaceBeforeResult {
        /// Original path-to-content mapping; an empty map remains distinct from no capture.
        "contents" => pub contents: Option<HashMap<String, String>>,
    }

    /// Selects the configuration directory whose machine-wide state to read.
    pub(crate) struct GlobalStateLoadForConfigDirRequest {
        /// Copilot configuration directory to read the state document from, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to read the directory the server resolved for itself.
        "configDir" if is_none => pub config_dir: Option<String>,
    }

    /// An account the host has signed in to, identified by the server it lives on and the login it uses there. The same person can appear more than once when they use both github.com and an Enterprise server.
    pub(crate) struct LoggedInUser {
        /// Source account this account was derived from, when one was recorded.
        "derivedFrom" if is_none => pub derived_from: Option<String>,
        /// Host the account belongs to, such as `github.com` or an Enterprise server.
        "host" => pub host: String,
        /// Account kind, when the host recorded one. Consumers must tolerate new strings.
        "kind" if is_none => pub kind: Option<String>,
        /// Account login on that host.
        "login" => pub login: String,
    }

    /// A single top-level key to record in the host's machine-wide state. The write replaces only that key and leaves the rest of the document untouched, so two writers recording different one-off flags do not overwrite each other. The stored credential keys cannot be written through this method.
    pub(crate) struct GlobalStateWriteKeyRequest {
        /// Copilot configuration directory to write the state document in, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to write the directory the server resolved for itself. Mirrors `globalState.loadForConfigDir`, so a caller can read and write the same directory.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Top-level key to write, named as it appears in the result of `globalState.load`. It must be one of the writable keys that `globalState.writeKey` lists.
        "key" => pub key: String,
        /// Value to store for the key. Omit it, or pass null, to remove the key instead.
        "value" if is_none => pub value: Option<serde_json::Value>,
    }

    /// Pending external tool call request ID, with the tool result or an error describing why it failed.
    pub struct HandlePendingToolCallRequest {
        /// Error message if the tool call failed
        "error" if is_none => pub error: Option<String>,
        /// Request ID of the pending tool call
        "requestId" => pub request_id: RequestId,
        /// Tool call result (string or expanded result object)
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Indicates whether the external tool call result was handled successfully.
    pub struct HandlePendingToolCallResult {
        /// Whether the tool call result was handled successfully
        "success" => pub success: bool,
    }

    /// Indicates whether an in-progress manual compaction was aborted.
    pub struct HistoryAbortManualCompactionResult {
        /// Whether an in-progress manual compaction was aborted. False when no manual compaction was running, when its abort controller was already aborted, or when the session is remote.
        "aborted" => pub aborted: bool,
    }

    /// Indicates whether an in-progress background compaction was cancelled.
    pub struct HistoryCancelBackgroundCompactionResult {
        /// Whether an in-progress background compaction was cancelled. False when no compaction was running, when the session is remote, or when the underlying processor was unavailable.
        "cancelled" => pub cancelled: bool,
    }

    /// Parameters for clearing the conversation and seeding the window that replaces it.
    pub struct HistoryClearContextRequest {
        /// First user message of the fresh context window. Required: a cleared window holding only system and developer messages is not a conversation a model can answer, so every clear seeds the window it creates. Delivered by the enclosing turn driver once the agentic loop exits, which is why the call must be made from inside a tool handler.
        "prompt" => pub prompt: String,
    }

    /// What a successful clear removed. A clear that could not be applied rejects instead of reporting a count.
    pub struct HistoryClearContextResult {
        /// Number of non-system, non-developer messages that were removed from the conversation. Zero only when the window already held no conversation.
        "messagesCleared" => pub messages_cleared: i64,
    }

    /// Optional compaction parameters.
    pub struct HistoryCompactRequest {
        /// Optional user-provided instructions to focus the compaction summary
        "customInstructions" if is_none => pub custom_instructions: Option<String>,
        /// Context window token limit this compaction is targeting, recorded as the `tokenLimit` on the persisted `session.compaction_start` / `session.compaction_complete` events. Set it when the compaction targets a window other than the compacting model's own, e.g. switching to a model with a smaller context window: the compaction still runs on the current model, so the limit that motivated it would otherwise be lost. When absent, the events record the compacting model's own resolved limit. Attribution metadata only - it does not change how much the compaction removes.
        "tokenLimit" if is_none => pub token_limit: Option<i64>,
        /// What initiated this compaction request, recorded as the `trigger` on the persisted `session.compaction_start` / `session.compaction_complete` events. When absent, the compaction is persisted without trigger attribution (initiator unknown).
        "trigger" if is_none => pub trigger: Option<HistoryCompactRequestTrigger>,
    }

    /// Compaction outcome with the number of tokens and messages removed, summary text, and the resulting context window breakdown.
    pub struct HistoryCompactResult {
        /// Post-compaction context window usage breakdown
        "contextWindow" if is_none => pub context_window: Option<HistoryCompactContextWindow>,
        /// Number of messages removed during compaction
        "messagesRemoved" => pub messages_removed: i64,
        /// Whether compaction completed successfully
        "success" => pub success: bool,
        /// Summary text produced by compaction. Omitted when compaction did not produce a summary (e.g. failure path).
        "summaryContent" if is_none => pub summary_content: Option<String>,
        /// Number of tokens freed by compaction
        "tokensRemoved" => pub tokens_removed: i64,
    }

    /// Where deferred shell output is written while the chat history is hydrated.
    pub(crate) struct HistoryGetChatMessagesRequest {
        /// Session filesystem directory that receives deferred shell output that is too large to return inline.
        #[doc(hidden)]
        "outputDir" => pub(crate) output_dir: String,
        /// Path separator of the session filesystem.
        #[doc(hidden)]
        "pathSeparator" => pub(crate) path_separator: String,
    }

    /// The session's chat history with deferred shell output hydrated.
    pub(crate) struct HistoryGetChatMessagesResult {
        /// Chat completion messages in conversation order, without runtime-private fields.
        #[doc(hidden)]
        "messages" => pub(crate) messages: Vec<serde_json::Value>,
    }

    /// Conversation history to append through the session's canonical event writer.
    pub struct HistoryImportConversationRequest {
        /// Conversation records in their original order. The runtime generates event IDs and timestamps.
        "events" => pub events: Vec<HistoryImportConversationEvent>,
    }

    /// Rewind points and file-change-tracking availability for the session.
    pub struct HistoryListRewindPointsResult {
        /// Whether this session captured file changes from its first turn.
        "fileChangeTrackingEnabled" => pub file_change_tracking_enabled: bool,
        /// Root user turns in chronological order. Empty when `unavailableReason` is set.
        "points" => pub points: Vec<HistoryRewindPoint>,
        /// Why the listed points could not be produced, when applicable; the points list is empty whenever it is set. `unsupported-remote-session` is permanent for the session and comes with `fileChangeTrackingEnabled: false`. `session-busy` is transient and only ever reported by a session that *is* tracking (`fileChangeTrackingEnabled: true`), because the file-change captures cannot be read while work that may still mutate them is in flight; the same request succeeds once the session settles, so a client that wants points should retry rather than treat it as a failure. It is never `file-change-tracking-disabled`: an untracked local session still lists conversation-only points and reports that through `fileChangeTrackingEnabled: false`.
        "unavailableReason" if is_none => pub unavailable_reason: Option<HistoryRewindUnavailableReason>,
    }

    /// Event boundary to preview for conversation-and-files rewind.
    pub struct HistoryPreviewRewindRequest {
        /// ID of the user.message event that begins the discarded suffix.
        "eventId" => pub event_id: String,
    }

    /// Files and aggregate changes for a prospective rewind.
    pub struct HistoryPreviewRewindResult {
        /// Whether file restore is available for this session. This is authoritative: switch on it and read `reason` only when it is false.
        "available" => pub available: bool,
        /// Number of unique files in the preview.
        "fileCount" => pub file_count: i64,
        /// Files ordered by path.
        "files" => pub files: Vec<HistoryRewindFilePreview>,
        /// Why file restore is unavailable, when applicable. Populated only when `available` is false and never set when `available` is true.
        "reason" if is_none => pub reason: Option<HistoryRewindUnavailableReason>,
    }

    /// Boundary and mode for rewinding session history.
    pub struct HistoryRewindRequest {
        /// ID of the user.message event that begins the discarded suffix.
        "eventId" => pub event_id: String,
        /// Whether to rewind only conversation history or also restore captured files.
        "mode" => pub mode: HistoryRewindMode,
    }

    /// Structured outcome of a rewind request.
    pub struct HistoryRewindResult {
        /// Failure detail. Set only for the failure and partial-failure outcomes (`files-rolled-back`, `rollback-incomplete`, `truncation-failed`, `checkpoint-cleanup-failed`, `snapshot-prune-failed`); omitted for `success` and for the unavailable outcomes (`session-busy`, `file-change-tracking-disabled`, `unsupported-remote-session`).
        "error" if is_none => pub error: Option<String>,
        /// Number of persisted events removed by conversation truncation. Present only when truncation succeeded (outcomes `success`, `checkpoint-cleanup-failed`, and `snapshot-prune-failed`); omitted for every unavailable outcome (`session-busy`, `file-change-tracking-disabled`, `unsupported-remote-session`) and for `truncation-failed`, `files-rolled-back`, and `rollback-incomplete`.
        "eventsRemoved" if is_none => pub events_removed: Option<i64>,
        /// Overall rewind outcome. This discriminates the result: it governs which of the remaining fields are populated, so consumers must switch on it before reading `eventsRemoved`, `restoredFiles`, `skippedFiles`, or `error`. See each field for the outcomes that populate it.
        "outcome" => pub outcome: HistoryRewindOutcome,
        /// Absolute paths restored to their captured preimages. Always empty for conversation-only rewinds and for the unavailable outcomes (`session-busy`, `file-change-tracking-disabled`, `unsupported-remote-session`); only conversation-and-files outcomes that reached the file-restore stage populate it.
        "restoredFiles" => pub restored_files: Vec<String>,
        /// Captured files intentionally left unchanged. Always empty for conversation-only rewinds and for the unavailable outcomes (`session-busy`, `file-change-tracking-disabled`, `unsupported-remote-session`); only conversation-and-files outcomes that reached the file-restore stage populate it.
        "skippedFiles" => pub skipped_files: Vec<HistorySkippedFileRestore>,
    }

    /// Compaction settings for this session. Each call replaces the previous settings: an omitted field returns to its default. Settings live in memory until the session ends; re-apply them after resuming a session in a new process.
    pub struct HistorySetCompactionConfigRequest {
        /// Model that summarizes this session's conversation when it compacts,
        /// instead of the session's own model. A Copilot session can name another
        /// Copilot model it may use. A session on a custom provider can name
        /// another model that provider serves: for a single `provider` config, a
        /// model name it accepts, sent with default limits for that name; for a
        /// named provider, another of that provider's model selection IDs. An Azure
        /// provider, a model from a different provider, or a model the session's
        /// catalog or allowed-model policy rejects leaves compaction on the
        /// session's model. Takes precedence over the model the runtime picks for
        /// some session models, such as GPT-6 Luna for GPT-6 Astra. Blank values
        /// are ignored.
        "model" if is_none => pub model: Option<String>,
        /// Summarization instruction sent as the final user message of a
        /// compaction request, replacing the built-in prompt entirely; the caller
        /// owns the summary's format. `/compact` focus instructions and a note that
        /// tools are unavailable are appended to it. Blank values are ignored.
        "prompt" if is_none => pub prompt: Option<String>,
        /// Reasoning effort for compaction requests: one of `none`, `minimal`,
        /// `low`, `medium`, `high`, `xhigh` or `max`. Applies when the model that
        /// summarizes supports it; otherwise the request keeps its usual effort.
        /// Takes precedence over any runtime experiment that adjusts compaction
        /// reasoning effort. Any other value is rejected.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Markdown summary of the conversation context (empty when not available).
    pub struct HistorySummarizeForHandoffResult {
        /// Markdown summary of the conversation context produced by an LLM. Empty string when there are no messages or when the session does not support local summarization.
        "summary" => pub summary: String,
    }

    /// Identifier of the event to truncate to; this event and all later events are removed.
    pub struct HistoryTruncateRequest {
        /// Event ID to truncate to. This event and all events after it are removed from the session.
        "eventId" => pub event_id: String,
    }

    /// Number of events that were removed by the truncation.
    pub struct HistoryTruncateResult {
        /// Failure detail when checkpointCleanupFailed is true.
        "checkpointCleanupError" if is_none => pub checkpoint_cleanup_error: Option<String>,
        /// True when conversation truncation succeeded but post-truncation workspace checkpoint cleanup failed. History is already truncated; callers may still prune snapshots but should report a checkpoint-cleanup rather than a truncation failure.
        "checkpointCleanupFailed" if is_none => pub checkpoint_cleanup_failed: Option<bool>,
        /// Number of events that were removed
        "eventsRemoved" => pub events_removed: i64,
    }

    /// Whether the session's local state directory holds durable evidence of earlier file-change tracking.
    pub(crate) struct HistoryWasFileChangeTrackingActiveResult {
        /// True when file-change tracking was active in an earlier run of this session, so a resume can continue tracking without a capture gap.
        #[doc(hidden)]
        "active" => pub(crate) active: bool,
    }

    /// One user or managed-policy hook action with its persisted enabled state.
    pub(crate) struct HookResourceRow {
        /// Display description of the hook action.
        "description" => pub description: String,
        /// Durable content-hash key that user.settings.setHookDisabled accepts.
        "disableKey" => pub disable_key: String,
        /// False when the user disabledHooks setting contains the disable key.
        "enabled" => pub enabled: bool,
        /// Hook event name.
        "event" => pub event: String,
        /// Loader identity of the hook action.
        "id" => pub id: String,
        /// Index of the action within its source event.
        "index" => pub index: i64,
        /// Whether managed policy supplies the action. Policy actions cannot be disabled.
        "isPolicy" => pub is_policy: bool,
        /// Display name of the hook.
        "name" => pub name: String,
        /// Source label. Absent when the loader supplies no source.
        "source" if is_none => pub source: Option<String>,
    }

    /// Optional project paths and host-exclusion behavior for server-scoped hook discovery.
    pub struct HooksDiscoverRequest {
        /// When true, omit host-owned user and plugin hook rows and their diagnostics. Managed-policy hooks and trusted repository hooks remain visible, and host disabledHooks still contribute to each remaining row's effective enabled state. This filters sources rather than simulating a host with no settings.
        "excludeHostHooks" if is_none => pub exclude_host_hooks: Option<bool>,
        /// Explicit discovery-only file-hook roots, separate from callback hooks and filesystem grants. Available without ambient discovery or repository file-hook enablement, subject to managed/hook disables. Relative paths resolve against the request's effective working directory when supplied. Null and omission are equivalent; an empty array contributes no explicit roots.
        "hookDirectories" if is_none => pub hook_directories: Option<Vec<String>>,
        /// Optional project directory paths whose trusted repository and project-expanded plugin hooks should be discovered. When omitted or empty, user, managed-policy, and globally enabled installed or explicit plugin hooks are returned without project expansion.
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
    }

    /// Server-discovered hook actions and partial-load diagnostics from user, repository, plugin, and managed-policy sources. Concrete sessions may include additional session-specific hook sources.
    pub struct HooksDiscoverResult {
        /// Errors for hook sources or actions that could not be loaded, making the result partially incomplete. Other valid actions are still returned. Project-resolution and repository-settings errors are prefixed with their project path.
        "errors" => pub errors: Vec<String>,
        /// All discovered hook actions. Byte-identical actions remain separate rows even when they share a disable key.
        "hooks" => pub hooks: Vec<DiscoveredHook>,
        /// Non-fatal source-loading warnings. Discovery remains complete for the affected source, although the source had a recoverable issue. Repository-settings warnings are prefixed with their project path when attribution is available.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Working directory and optional configuration directory for listing user and managed-policy hook resources.
    pub(crate) struct HooksListResourcesRequest {
        /// Copilot configuration directory whose settings and `hooks` directory to read, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to read the directory the server resolved for itself.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Absolute working directory used as the hook source root and the repository root for managed-policy discovery.
        "workingDirectory" => pub working_directory: String,
    }

    /// User and managed-policy hook actions from the server's configuration, including disabled user actions.
    pub(crate) struct HooksListResourcesResult {
        /// Hook actions in loader order.
        #[doc(hidden)]
        "hooks" => pub(crate) hooks: Vec<HookResourceRow>,
    }

    /// ACP host inputs. These values belong to the embedding application, not an incoming ACP client.
    pub struct HostAcpTransportOptions {
        /// Agent version announced during ACP initialization.
        "agentVersion" => pub agent_version: String,
        /// Arguments advertised for interactive authentication.
        "loginArgs" => pub login_args: Vec<String>,
        /// Program advertised for interactive authentication.
        "loginCommand" => pub login_command: String,
        /// Host-resolved session defaults, with the same authority as ACP launcher options.
        "sessionDefaults" if is_none => pub session_defaults: Option<HashMap<String, serde_json::Value>>,
        /// Directory for materialized ACP prompt attachments.
        "tempDirectory" => pub temp_directory: String,
    }

    /// Successful validation without a child launch or retained request resources.
    pub struct HostAgentRegistrySpawnPrepared {
        /// Discriminator for successful pure validation, not launch authorization.
        "kind" => pub kind: HostAgentRegistrySpawnPreparedKind,
    }

    /// Runtime-derived identity of the connection that requested a host interaction.
    pub struct HostCallbackCaller {
        /// Connection identifier assigned by this runtime, not supplied by the request.
        "connectionId" => pub connection_id: i64,
        /// Whether this runtime admitted the caller as an extension.
        "isExtension" => pub is_extension: bool,
    }

    /// A controller-local launch request shared unchanged by preparation and commit, not an SDK session creation callback.
    /// Preparation must not launch a child or retain request resources.
    /// The launch callback must not await validation or controller queries before launch. It may await registry readiness afterward.
    pub struct HostAgentRegistrySpawnRequest {
        /// Runtime-derived identity of the requesting connection.
        "caller" => pub caller: HostCallbackCaller,
        /// Controller session whose runtime permission policy governs launch admission after preparation.
        "controllerSessionId" => pub controller_session_id: String,
        /// Original launch inputs. Preparation validates them without launch effects or retained request resources.
        "request" => pub request: AgentRegistrySpawnRequest,
        /// Runtime-issued identity shared by preparation and the launch commit for these exact inputs.
        "requestId" => pub request_id: RequestId,
    }

    /// Application callbacks from the original SDK-owned runtime controller.
    pub(crate) struct HostApplicationCallbacksRegisterRequest {
        /// Ask the original application for its CLI documentation help.
        "cliDocumentationHelp" if is_none => pub cli_documentation_help: Option<bool>,
        /// Notify the original application when extension negotiation or configuration settles.
        "extensionHostStateChanged" if is_none => pub extension_host_state_changed: Option<bool>,
        /// Forward host-driven MCP OAuth store, progress, and authorization requests to this application.
        "mcpOauth" if is_none => pub mcp_oauth: Option<bool>,
        /// Allow memory snapshot requests to the original application.
        "memorySnapshots" if is_none => pub memory_snapshots: Option<bool>,
        /// Ask the application to release session-local resources during canonical shutdown.
        "sessionDisposal" if is_none => pub session_disposal: Option<bool>,
        /// Ask the original application to finish its cleanup and final telemetry before runtime shutdown.
        "shutdown" if is_none => pub shutdown: Option<bool>,
    }

    /// A decrypted credential presented by a supervised hosting participant.
    pub struct HostAuthenticateRequest {
        /// Unique validation attempt, scoped to this host.
        "requestId" => pub request_id: RequestId,
        /// Decrypted admission token, never an inference credential.
        "token" => pub token: String,
    }

    /// Notifies the owning application that validation ended.
    pub struct HostAuthenticationCancelledNotification {
        /// Owning listener UUID.
        "hostId" => pub host_id: String,
        /// Validation attempt whose signal must be aborted.
        "requestId" => pub request_id: RequestId,
    }

    /// A validated credential with a required, future RFC3339 expiration.
    pub struct HostAuthenticationResult {
        /// Required future expiration in RFC3339 format.
        "expiresAt" => pub expires_at: String,
        /// Stable identity, required to match the configured owner exactly.
        "identity" => pub identity: String,
    }

    /// Callback file sinks currently stored for the session.
    pub(crate) struct HostCallbackFileSinksResult {
        /// Session events log directory override, when one is set.
        "eventsLogDirectory" if is_none => pub events_log_directory: Option<String>,
        /// Trajectory output file, when one is set.
        "trajectoryFile" if is_none => pub trajectory_file: Option<String>,
    }

    /// Callbacks supplied by the original SDK-owned runtime controller.
    pub struct HostCallbacksRegisterRequest {
        /// Enable controller-local preparation and launch callbacks. The host's SESSIONS_SIDEBAR_TAB flag must also be enabled.
        "agentRegistrySpawn" if is_none => pub agent_registry_spawn: Option<bool>,
        /// Local session owned by this connection whose permission policy governs spawn. Required when spawn is enabled.
        "controllerSessionId" if is_none => pub controller_session_id: Option<String>,
        /// Ask this connection to select the session displayed by its user interface. Defaults to false.
        "foregroundSessionChange" if is_none => pub foreground_session_change: Option<bool>,
    }

    /// Cancels a pending validation on the supervised participant's connection.
    pub struct HostCancelAuthenticationRequest {
        /// Validation attempt to cancel.
        "requestId" => pub request_id: RequestId,
    }

    /// GitHub Mission Control registration options. The compute ID is application-owned and stable.
    pub struct HostGitHubEnvironmentOptions {
        /// Stable application installation identity, reused across host restarts.
        "computeId" => pub compute_id: String,
        /// Human-readable environment display name.
        "name" => pub name: String,
        /// Require sealed, connection-bound authentication for relay clients (default true). False permits unbound sealed relay credentials for compatibility; these credentials are replayable. Direct listeners always require sealed, connection-bound authentication. Relay token encryption remains mandatory.
        "requireConnectionBinding" if is_none => pub require_connection_binding: Option<bool>,
    }

    /// Normalized local WebSocket listener settings.
    pub struct HostLocalServerConfiguration {
        /// Hostname or IP address to bind.
        "hostname" => pub hostname: String,
        /// Port to bind, with zero requesting OS allocation.
        "port" => pub port: i32,
        /// Whether the listener requires token authentication.
        "requireConnectionToken" => pub require_connection_token: bool,
        /// Secret connection token, absent when authentication is disabled.
        "token" if is_none => pub token: Option<String>,
    }

    /// Private host protocol for one runtime-owned credential transaction. Only the admitted in-process CLI host can use this protocol.
    pub struct HostCredentialLifecycleRequest {
        /// Credential lifecycle transition or host-owned credential observation.
        "action" => pub action: HostCredentialLifecycleAction,
        /// Whether the original connection owns a renewable SDK callback rather than a static token context.
        "callback" if is_none => pub callback: Option<bool>,
        /// Original callback connection. The runtime verifies that it belongs to this host's engine.
        "connectionId" if is_none => pub connection_id: Option<i64>,
        /// Registration retained by a resident ambient-auth rollback.
        "previousRegistrationId" if is_none => pub previous_registration_id: Option<String>,
        /// Existing credential registration, never a bearer token.
        "registrationId" if is_none => pub registration_id: Option<String>,
        /// Whether begin resumes an existing session.
        "resume" if is_none => pub resume: Option<bool>,
        /// Session resolved by the original host lifecycle.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Opaque runtime transaction capability returned by begin.
        "transactionId" if is_none => pub transaction_id: Option<String>,
    }

    /// Cached error-reporting policy for the runtime. This data does not grant ownership or confirm network delivery.
    pub struct HostDiagnostics {
        /// Whether host error reporting awaits policy, is enabled, or is disabled.
        "errorReporting" => pub error_reporting: HostErrorReportingStatus,
    }

    /// Stops a connection-owned listener and joins its teardown.
    pub struct HostDisposeRequest {
        /// Listener UUID. Unknown or successfully stopped IDs are harmless.
        "hostId" => pub host_id: String,
    }

    /// Editor identity for the trusted host's process-wide usage attribution.
    pub(crate) struct HostEditorAttributionRequest {
        /// Editor name from negotiated protocol metadata. Omission clears attribution.
        "editorName" if is_none => pub editor_name: Option<String>,
        /// Editor version from negotiated protocol metadata.
        "editorVersion" if is_none => pub editor_version: Option<String>,
    }

    /// Reports a supervised listener's hosting-task termination and cleanup outcome.
    pub struct HostExitedNotification {
        /// Explicit startup or teardown failure, when present.
        "error" if is_none => pub error: Option<String>,
        /// Process exit status when available; absent for in-process listener tasks.
        "exitCode" if is_none => pub exit_code: Option<i64>,
        /// Listener UUID.
        "hostId" => pub host_id: String,
        /// Cause of termination.
        "reason" => pub reason: HostExitReason,
    }

    /// Runtime identity of one foreground publication.
    pub(crate) struct HostForegroundSessionPublication {
        /// Identity of this publication, including repeated selection of the same session.
        "selectionId" => pub selection_id: i64,
        /// Canonical session incarnation admitted by this publication.
        "sessionGeneration" => pub session_generation: i64,
        /// Session displayed by this view.
        "sessionId" => pub session_id: SessionId,
    }

    /// A request to select a session in the controller's user interface.
    pub struct HostForegroundSessionRequest {
        /// Runtime-derived identity of the requesting connection.
        "caller" => pub caller: HostCallbackCaller,
        /// Requested session, or null to clear a rejected selection. Create or resume inactive sessions before accepting.
        "sessionId" => pub session_id: Option<SessionId>,
    }

    /// The controller's decision on a foreground-session request.
    pub struct HostForegroundSessionResult {
        /// Reason for a refused request, when available.
        "error" if is_none => pub error: Option<String>,
        /// Whether the controller selected the requested SDK session or cleared its selection.
        "success" => pub success: bool,
    }

    /// Outcome of an explicit foreground publication or conditional clear.
    pub(crate) struct HostForegroundSessionUpdate {
        /// False when the expected publication or session incarnation has changed.
        "applied" => pub applied: bool,
        /// New identity when returnPublication is enabled.
        #[doc(hidden)]
        "publication" if is_none => pub(crate) publication: Option<HostForegroundSessionPublication>,
    }

    /// Foreground-session inputs for a locally discoverable background host.
    pub(crate) struct HostManagedSessionOptions {
        /// Custom agent selected before discovery publication.
        "agent" if is_none => pub agent: Option<String>,
        /// Approve tools and allow unrestricted paths and URLs.
        "allowAll" if is_none => pub allow_all: Option<bool>,
        /// Allow unrestricted paths.
        "allowAllPaths" if is_none => pub allow_all_paths: Option<bool>,
        /// Approve tool requests without an interactive prompt.
        "allowAllTools" if is_none => pub allow_all_tools: Option<bool>,
        /// Allow unrestricted URLs.
        "allowAllUrls" if is_none => pub allow_all_urls: Option<bool>,
        /// Optional application state root used for local discovery.
        "copilotHome" if is_none => pub copilot_home: Option<String>,
        /// Operating-system home directory used for local discovery.
        "homeDirectory" => pub home_directory: String,
        /// Initial execution limits.
        "limits" if is_none => pub limits: Option<SessionLimitsConfig>,
        /// Initial model selection.
        "model" if is_none => pub model: Option<String>,
        /// Initial friendly session name.
        "name" if is_none => pub name: Option<String>,
        /// Application launch identity used by ownership-checked exit cleanup.
        "startedAt" => pub started_at: String,
        /// Application version recorded in discovery.
        "version" => pub version: String,
        /// Working directory for the foreground session.
        "workingDirectory" => pub working_directory: String,
    }

    /// Startup inputs for a hosted JSON-RPC service, including IDE background hosts and automation workers.
    pub(crate) struct HostJsonRpcBootstrapOptions {
        /// Create a foreground session and publish local discovery until this transport stops.
        #[doc(hidden)]
        "managedSession" if is_none => pub(crate) managed_session: Option<HostManagedSessionOptions>,
        /// Reserve unused local storage and use this default ID for standard-stream session creation.
        "newSessionId" if is_none => pub new_session_id: Option<String>,
        /// Provider configuration used to preload a session.
        "providerContextId" if is_none => pub provider_context_id: Option<String>,
        /// Enable remote task hosting and steering.
        "remote" if is_none => pub remote: Option<bool>,
        /// Host preference for session export.
        "remoteExport" if is_none => pub remote_export: Option<bool>,
        /// Whether this host allows remote sessions.
        "remoteSessions" if is_none => pub remote_sessions: Option<bool>,
        /// Resolve and preload a local session or a hostable remote task before accepting connections.
        "resume" if is_none => pub resume: Option<String>,
        /// Explicit session synchronization preference.
        "syncSession" if is_none => pub sync_session: Option<bool>,
    }

    /// Reads a running host's catalog or the runtime's saved default catalog.
    pub struct HostListSessionsRequest {
        /// Listener UUID returned by host.start; the caller must own it. Omit to read
        /// the saved default compute-identity catalog without starting a listener.
        "hostId" if is_none => pub host_id: Option<String>,
    }

    /// Metadata advertised by the AHP host, not a guarantee that history can be resumed.
    pub struct HostSessionSummary {
        /// Optional activity description advertised by the host.
        "activity" if is_none => pub activity: Option<String>,
        /// Session creation time as an ISO 8601 timestamp.
        "createdAt" => pub created_at: String,
        /// Last modification time as an ISO 8601 timestamp.
        "modifiedAt" => pub modified_at: String,
        /// Stable AHP resource URI identifying the session on this host.
        "resource" => pub resource: String,
        /// Unsigned 32-bit AHP session status bitset (0..=4294967295); unknown bits must be preserved.
        "status" => pub status: i64,
        /// Authoritative title advertised by the host.
        "title" => pub title: String,
    }

    /// The complete live and dormant advertised catalog, without subscribing to sessions.
    pub struct HostListSessionsResult {
        /// Complete advertised session summaries, in the host's catalog order.
        "sessions" => pub sessions: Vec<HostSessionSummary>,
    }

    /// Local WebSocket transport options.
    pub struct HostLocalServerOptions {
        /// Listener hostname. Defaults to 127.0.0.1; explicit non-loopback binds are allowed.
        "hostname" if is_none => pub hostname: Option<String>,
        /// Listener port. Omitted or zero requests an OS-allocated port.
        "port" if is_none => pub port: Option<i32>,
        /// Require token authentication (default true). Cannot be false with a token.
        "requireConnectionToken" if is_none => pub require_connection_token: Option<bool>,
        /// Nonempty connection token. Generated randomly when required and omitted.
        "token" if is_none => pub token: Option<String>,
    }

    /// Authorization URL from a specific host-driven MCP OAuth flow.
    pub(crate) struct HostMcpOauthAuthorizationUrlRequest {
        /// URL the application presents to the user.
        "authorizationUrl" => pub authorization_url: String,
        /// Identifier of the active host-driven flow.
        "flowId" => pub flow_id: String,
        /// Canonical native session identifier.
        "sessionId" => pub session_id: SessionId,
    }

    /// Progress from a specific host-driven MCP OAuth flow.
    pub(crate) struct HostMcpOauthFlowStatusRequest {
        /// Identifier of the active host-driven flow.
        "flowId" => pub flow_id: String,
        /// Optional explanation for the status.
        "message" => pub message: Option<String>,
        /// Optional serialized flow details.
        "payloadJson" => pub payload_json: Option<String>,
        /// Canonical native session identifier.
        "sessionId" => pub session_id: SessionId,
        /// Runtime OAuth flow status.
        "status" => pub status: String,
    }

    /// An MCP OAuth store operation on the application's registered store.
    pub(crate) struct HostMcpOauthStoreRequest {
        /// Arguments for that store method.
        "args" => pub args: serde_json::Value,
        /// Store method already selected by the runtime's OAuth store implementation.
        "method" => pub method: String,
        /// Canonical native session identifier.
        "sessionId" => pub session_id: SessionId,
        /// Application store identifier from the host-driven flow.
        "storeId" => pub store_id: String,
    }

    /// The application store's response to a read or write.
    pub(crate) struct HostMcpOauthStoreResult {
        /// Store failure text.
        "error" if is_none => pub error: Option<String>,
        /// Whether the store operation succeeded.
        "ok" => pub ok: bool,
        /// Successful store result, including null for an absent grant.
        "value" if is_none => pub value: Option<serde_json::Value>,
    }

    /// A runtime request for an application memory snapshot.
    pub(crate) struct HostMemorySnapshotRequest {
        /// Include the application's detailed memory information.
        "captureFullMemory" => pub capture_full_memory: bool,
    }

    /// Memory information returned by the original application.
    pub(crate) struct HostMemorySnapshotResult {
        /// Application memory snapshot, or null when no snapshot is available.
        "snapshot" => pub snapshot: Option<String>,
    }

    /// One non-prompting host-policy decision requested before the runtime invokes the Assisted Permissions judge.
    pub struct HostPolicyPreCheckRequest {
        /// Agent mode captured for the request, when available.
        "agentMode" if is_none => pub agent_mode: Option<SessionMode>,
        /// Exact permission request being evaluated, with the same shape as `permission.requested.data.permissionRequest`.
        "permissionRequest" => pub permission_request: serde_json::Value,
        /// Live host policy revision whose decision the runtime will accept.
        "policyRevision" => pub policy_revision: i64,
        /// Exact user-facing gate the host may settle without prompting, with the same shape as `permission.requested.data.promptRequest`.
        "promptRequest" => pub prompt_request: serde_json::Value,
        /// Runtime-generated correlation identifier for this permission request.
        "requestId" => pub request_id: RequestId,
        /// Session whose owning connection declared the host-policy pre-check.
        "sessionId" => pub session_id: SessionId,
    }

    /// Host policy decision and the exact policy revision used to make it.
    pub struct HostPolicyPreCheckResult {
        /// Whether host policy approves or defers this request.
        "decision" => pub decision: HostPolicyPreCheckDecision,
        /// Policy revision used for the decision.
        "policyRevision" => pub policy_revision: i64,
    }

    /// A public sealing key in the host endpoint-record shape; never contains private key material.
    pub struct HostSealingKey {
        /// Backend-supported sealing algorithm.
        "algorithm" => pub algorithm: String,
        /// Backend-generated identifier selecting the recipient key.
        "keyId" => pub key_id: String,
        /// Standard base64-encoded public recipient key.
        "publicKey" => pub public_key: String,
        /// Trust domain served by this key, such as auth-token or mcp-auth-token.
        "use" => pub r#use: String,
    }

    /// Public metadata from a live host; obtaining it does not authorize a connection.
    pub struct HostPublicIdentity {
        /// Actual bound WebSocket endpoint, without connection credentials.
        "address" => pub address: String,
        /// Stable compute identity selecting the host's catalog within its runtime data directory.
        "computeId" => pub compute_id: String,
        /// Current backend sealing keys. An empty set means sealing is unavailable.
        "encryptionKeys" => pub encryption_keys: Vec<HostSealingKey>,
        /// Runtime-generated listener UUID, fresh on every start even when the caller reuses hostId; not a compute identity.
        "generation" => pub generation: String,
    }

    /// Publishes a resident session attached to the listener's owning connection.
    pub struct HostPublishSessionRequest {
        /// Listener UUID returned by host.start.
        "hostId" => pub host_id: String,
        /// Canonical runtime session ID attached to the listener's owning connection.
        "sessionId" => pub session_id: SessionId,
    }

    /// The existing runtime identity and its resource on the listener.
    pub struct HostPublishSessionResult {
        /// Canonical runtime ID of the published session.
        "sessionId" => pub session_id: SessionId,
        /// AHP resource URI for the session on this listener.
        "sessionUri" => pub session_uri: String,
    }

    /// Readiness reported by the supervised hosting participant on its own SDK connection.
    pub struct HostReadyRequest {
        /// Actual bound WebSocket URL.
        "address" if is_none => pub address: Option<String>,
        /// Registered environment ID, reported only once the relay transport is connected.
        "environmentId" if is_none => pub environment_id: Option<String>,
        /// Configured secret token, absent when authentication is disabled.
        "token" if is_none => pub token: Option<String>,
    }

    /// Listener-scoped registration, not a copy or durable adoption of a session.
    pub struct HostRegisterSessionRequest {
        /// Additional directories already granted to the resident session.
        "additionalDirectories" if is_none => pub additional_directories: Option<Vec<String>>,
        /// Session creation time in milliseconds since the Unix epoch, when available.
        "createdAtUnixMs" if is_none => pub created_at_unix_ms: Option<i64>,
        /// Last session modification time in milliseconds since the Unix epoch, when available.
        "modifiedAtUnixMs" if is_none => pub modified_at_unix_ms: Option<i64>,
        /// Canonical ID of the existing resident runtime session.
        "sessionId" => pub session_id: SessionId,
        /// Current display title of the resident session, when available.
        "title" if is_none => pub title: Option<String>,
        /// Absolute working directory of the resident session.
        "workingDirectory" => pub working_directory: String,
    }

    /// Release a session retention lease from its original controller connection.
    pub(crate) struct HostReleaseSessionRetentionRequest {
        /// Runtime lease identifier from host.retainSession.
        "retentionId" => pub retention_id: i64,
        /// Session associated with the lease.
        "sessionId" => pub session_id: SessionId,
    }

    /// Whether the caller released its session retention lease.
    pub(crate) struct HostReleaseSessionRetentionResult {
        /// False for an unknown, foreign, or already released lease.
        "released" => pub released: bool,
    }

    /// A session retained by the original runtime controller.
    pub(crate) struct HostRetainSessionRequest {
        /// Existing local session to retain independently of foreground selection.
        "sessionId" => pub session_id: SessionId,
    }

    /// A connection-owned session retention lease.
    pub(crate) struct HostRetainSessionResult {
        /// Runtime lease identifier, released automatically when its connection closes.
        "retentionId" => pub retention_id: i64,
    }

    /// The application rendered the original failure.
    pub(crate) struct HostSessionCleanupErrorRendered {
        /// Rendered cleanup error or a native error from failed rendering.
        "kind" => pub kind: HostSessionCleanupErrorRenderedKind,
        /// Original failure text, sanitized by the runtime before publication.
        "message" => pub message: String,
    }

    /// An error from the native callback boundary while rendering a cleanup failure.
    pub(crate) struct HostSessionCleanupRenderingFailure {
        /// The boundary error's cause, when present.
        "cause" => pub cause: Option<Box<HostSessionCleanupRenderingFailure>>,
        /// Native callback error discriminator.
        #[doc(hidden)]
        "kind" => pub(crate) kind: HostSessionCleanupRenderingFailureKind,
        /// Boundary error message.
        "message" => pub message: String,
        /// Native callback status.
        "status" => pub status: String,
    }

    /// Rendering the original application error failed.
    pub(crate) struct HostSessionCleanupErrorRenderingFailure {
        /// Rendered cleanup error or a native error from failed rendering.
        "kind" => pub kind: HostSessionCleanupErrorRenderingFailureKind,
        /// Native boundary error from the failed rendering operation.
        #[doc(hidden)]
        "secondary" => pub(crate) secondary: HostSessionCleanupRenderingFailure,
    }

    /// An application cleanup request within the runtime-owned session close operation.
    pub(crate) struct HostSessionCleanupRequest {
        /// Whether session-end hooks may finish independently of the caller.
        "detachSessionEndHooks" => pub detach_session_end_hooks: bool,
        /// Canonical public session identifier.
        "sessionId" => pub session_id: SessionId,
    }

    /// Result of application cleanup before native shutdown.
    pub(crate) struct HostSessionCleanupResult {
        /// Application shutdown failure bound to its original native session generation.
        #[doc(hidden)]
        "facadeShutdownFailure" if is_none => pub(crate) facade_shutdown_failure: Option<HostSessionCleanupFailure>,
    }

    /// A request to release application references after canonical session shutdown.
    pub(crate) struct HostSessionClosedRequest {
        /// Canonical public session identifier.
        "sessionId" => pub session_id: SessionId,
    }

    /// Application callback routed over its existing SDK connection.
    pub struct HostSessionCreateCallback {
        /// Trusted admission identity, separate from inference credentials. Always supplied by the runtime for admitted handoffs.
        "authentication" if is_none => pub authentication: Option<serde_json::Value>,
        /// Host-selected SDK creation or resume settings, without executable callbacks or tools.
        "config" => pub config: HashMap<String, serde_json::Value>,
        /// Unique identity of the session participation being requested.
        "handoffId" => pub handoff_id: String,
        /// Listener UUID identifying the owning application's host.
        "hostId" => pub host_id: String,
        /// Resume an app-owned durable session instead of creating a new session.
        "resume" if is_none => pub resume: Option<bool>,
    }

    /// One application-owned session handoff, requested by the supervised hosting participant.
    pub struct HostSessionCreateRequest {
        /// Trusted admission identity supplied by the hosting participant. Required by the runtime before a handoff is admitted.
        "authentication" if is_none => pub authentication: Option<serde_json::Value>,
        /// Host-selected SDK creation or resume settings, without executable callbacks or tools.
        "config" => pub config: HashMap<String, serde_json::Value>,
        /// Unique identity for this participation, independent of the session lifetime.
        "handoffId" => pub handoff_id: String,
        /// For an explicit publication, borrow an existing owning-connection resident
        /// instead of invoking the resume factory. Cold sessions still use the factory.
        "preferResident" if is_none => pub prefer_resident: Option<bool>,
        /// Resume an app-owned durable session instead of creating a new session.
        "resume" if is_none => pub resume: Option<bool>,
    }

    /// Releases the original application session object retained for one handoff.
    pub struct HostSessionReleasedNotification {
        /// Identity of the handoff retaining the original application session object.
        "handoffId" => pub handoff_id: String,
        /// Listener UUID whose application session participation ended.
        "hostId" => pub host_id: String,
    }

    /// Ends one participation, not the application's session lifetime.
    pub struct HostSessionReleaseRequest {
        /// Identity of the participation to release without destroying the session.
        "handoffId" => pub handoff_id: String,
    }

    /// The foreground selection already made by the original runtime controller.
    pub(crate) struct HostSetForegroundSessionRequest {
        /// Clear only this matching publication and session incarnation. Requires a null sessionId.
        #[doc(hidden)]
        "expectedPublication" if is_none => pub(crate) expected_publication: Option<HostForegroundSessionPublication>,
        /// Return a new publication identity for conditional cleanup. Requires a non-null sessionId. Defaults to false.
        #[doc(hidden)]
        "returnPublication" if is_none => pub(crate) return_publication: Option<bool>,
        /// Existing local session, or null to clear the foreground selection.
        "sessionId" => pub session_id: Option<SessionId>,
    }

    /// Changes remote session creation admission without disconnecting clients.
    pub struct HostSetSessionCreationPolicyRequest {
        /// After acknowledgement, subsequent remote creation admissions use this policy. Already-admitted requests may finish.
        "allowCreatingNewSessions" => pub allow_creating_new_sessions: bool,
        /// Listener UUID owned by the calling SDK connection.
        "hostId" => pub host_id: String,
    }

    /// Starts a supervised AHP host with at least one explicitly selected transport.
    pub struct HostStartRequest {
        /// Whether remote clients may create new sessions. Defaults to denied when omitted. Does not restrict owner work, publication, or existing sessions.
        "allowCreatingNewSessions" if is_none => pub allow_creating_new_sessions: Option<bool>,
        /// Explicit admission policy, required by the runtime before hosting. Optional in the wire DTO only to preserve generated client construction.
        "authentication" if is_none => pub authentication: Option<serde_json::Value>,
        /// Stable application identity selecting its durable host catalog. Defaults to the persisted runtime compute GUID; must agree with githubEnvironment.computeId when both are supplied.
        "computeId" if is_none => pub compute_id: Option<String>,
        /// Registers a GitHub Mission Control environment and enables its relay transport.
        "githubEnvironment" if is_none => pub github_environment: Option<HostGitHubEnvironmentOptions>,
        /// Caller-generated UUID identifying this connection-owned listener.
        "hostId" => pub host_id: String,
        /// Enables a local WebSocket listener.
        "localServer" if is_none => pub local_server: Option<HostLocalServerOptions>,
        /// Ask the owning application to resume its durable AHP sessions.
        "resumeFactory" if is_none => pub resume_factory: Option<bool>,
        /// Ask the owning SDK application to materialize AHP sessions.
        "sessionFactory" if is_none => pub session_factory: Option<bool>,
        /// Absolute directory on the runtime host to serve through AHP. Defaults to the runtime's configured working directory. Does not change process or session working directories.
        "workspace" if is_none => pub workspace: Option<String>,
    }

    /// Listener readiness, returned only after binding and the supervised participant's SDK handshake.
    pub struct HostStartResult {
        /// GitHub Mission Control environment ID, present when its relay transport is ready.
        "environmentId" if is_none => pub environment_id: Option<String>,
        /// Caller-generated listener UUID.
        "hostId" => pub host_id: String,
        /// Separate host process ID, when provided by a legacy runtime. Absent for in-process listeners.
        "pid" if is_none => pub pid: Option<i64>,
        /// Secret connection token, absent when authentication is disabled.
        "token" if is_none => pub token: Option<String>,
        /// Actual bound WebSocket URL, including the allocated port.
        "url" if is_none => pub url: Option<String>,
    }

    /// Resolved attribution and policy for an application-owned runtime.
    pub(crate) struct HostTelemetryOptions {
        /// First-party client type: cli-interactive, cli-prompt, cli-acp, or cli-server.
        "clientType" => pub client_type: String,
        /// Whether this application has staff configuration.
        "configStaff" => pub config_staff: bool,
        /// Whether a custom model provider disables first-party uploads.
        "hasCustomProvider" => pub has_custom_provider: bool,
        /// Whether this application runs in server mode.
        "serverMode" => pub server_mode: bool,
        /// Whether streamer mode disables sensitive diagnostics.
        "streamerMode" => pub streamer_mode: bool,
    }

    /// Application facts for the runtime-owned process telemetry pipeline.
    pub(crate) struct HostTelemetryConfiguration {
        /// Runtime telemetry service configuration serialized by the host.
        "hostConfigJson" => pub host_config_json: String,
        /// Resolved application telemetry policy and attribution.
        #[doc(hidden)]
        "options" => pub(crate) options: HostTelemetryOptions,
    }

    /// Selects a transport owned by this SDK connection.
    pub struct HostTransportRequest {
        /// Runtime-generated identity returned by host.transports.start.
        "transportId" => pub transport_id: String,
    }

    /// Starts a transport on the caller's existing runtime host. Requires private admission of the owning native SDK connection.
    pub struct HostTransportStartRequest {
        /// Required ACP launcher inputs. Omit for JSON-RPC.
        "acp" if is_none => pub acp: Option<HostAcpTransportOptions>,
        /// SDK JSON-RPC connection token. Required for non-loopback JSON-RPC listeners; unsupported for ACP.
        "connectionToken" if is_none => pub connection_token: Option<String>,
        /// TCP address. Omitted values bind the IPv4 loopback address.
        /// ACP accepts only loopback addresses. Non-loopback JSON-RPC requires a connection token.
        "hostname" if is_none => pub hostname: Option<String>,
        /// TCP port. Zero or omission requests an available port.
        "port" if is_none => pub port: Option<i32>,
        /// Protocol to serve.
        "protocol" => pub protocol: HostTransportProtocol,
        /// TCP listener or process standard streams.
        "transport" => pub transport: HostTransportKind,
    }

    /// Withdraws an application publication without deleting its underlying local session.
    pub struct HostUnpublishSessionRequest {
        /// Listener UUID returned by host.start; the caller must own the live listener.
        "hostId" => pub host_id: String,
        /// Canonical session ID in the durable catalog, whether resident or dormant.
        "sessionId" => pub session_id: SessionId,
    }

    /// Publication withdrawal outcome; local history, worktrees and ongoing work are preserved.
    pub struct HostUnpublishSessionResult {
        /// True when a publication was removed; false when it was already absent.
        "unpublished" => pub unpublished: bool,
    }

    /// Removes a durable application publication and revokes its AHP attachments.
    pub struct HostUnregisterSessionRequest {
        /// Canonical ID of the application publication to withdraw.
        "sessionId" => pub session_id: SessionId,
    }

    /// Transient controls owned by the original embedding host.
    pub struct HostUpdateControlsRequest {
        /// Whether the original host supplies the plan-approval callback.
        "exitPlanModeCallbackEnabled" if is_none => pub exit_plan_mode_callback_enabled: Option<bool>,
        /// Whether managed-policy reconciliation pauses queued prompt processing.
        "managedPolicyQueueDrainPaused" if is_none => pub managed_policy_queue_drain_paused: Option<bool>,
        /// Whether the original host currently shows this session's shell password prompts.
        "shellAuthenticationPromptsShown" if is_none => pub shell_authentication_prompts_shown: Option<bool>,
    }

    /// Queue scheduling work released by a host control update.
    pub struct HostUpdateControlsResult {
        /// Whether the update released queued work for processing.
        "scheduleProcessQueue" => pub schedule_process_queue: bool,
    }

    /// Application-owned token validation callback.
    pub struct HostValidateAuthenticationRequest {
        /// Owning listener UUID.
        "hostId" => pub host_id: String,
        /// Unique validation attempt.
        "requestId" => pub request_id: RequestId,
        /// Decrypted admission token.
        "token" => pub token: String,
    }

    /// Live IDE state. This state never restores a connection from session history.
    pub struct IdeConnectionState {
        /// Currently available IDE, absent during an outage.
        "connectedIde" if is_none => pub connected_ide: Option<IdeConnectedInfo>,
        /// IDE whose tool definitions remain registered, including during an outage.
        "retainedIde" if is_none => pub retained_ide: Option<IdeConnectedInfo>,
        /// Latest observed selection, absent after disconnect.
        "selection" if is_none => pub selection: Option<IdeSelection>,
    }

    /// Which of the session's repository indexes to request.
    pub struct IndexRequestParams {
        /// The index to request.
        "index" => pub index: IndexKind,
    }

    /// Result of asking for the session's repository to be indexed. Describes the
    /// repository as a whole.
    pub struct IndexRequestResult {
        /// What came of the request.
        "outcome" => pub outcome: IndexRequestOutcome,
        /// The repository as `owner/name`, absent when the session has none the index covers.
        "repository" if is_none => pub repository: Option<String>,
    }

    /// Source descriptor for a direct GitHub plugin install, with `owner/repo`, optional ref or full commit SHA, and optional subpath.
    pub struct InstalledPluginSourceGitHub {
        /// Optional repository-relative path to the plugin.
        "path" if is_none => pub path: Option<String>,
        /// Optional Git ref to resolve.
        "ref" if is_none => pub r#ref: Option<String>,
        /// GitHub repository in `owner/repo` form.
        "repo" => pub repo: String,
        /// Optional full 40-character hexadecimal commit SHA.
        "sha" if is_none => pub sha: Option<String>,
        /// Constant value. Always "github".
        "source" => pub source: InstalledPluginSourceGitHubSource,
    }

    /// Source descriptor for a direct local plugin install, with a local filesystem path.
    pub struct InstalledPluginSourceLocal {
        /// Local filesystem path to the plugin.
        "path" => pub path: String,
        /// Constant value. Always "local".
        "source" => pub source: InstalledPluginSourceLocalSource,
    }

    /// Source descriptor for a direct URL plugin install, with URL, optional ref or full commit SHA, and optional subpath.
    pub struct InstalledPluginSourceUrl {
        /// Optional source-relative path to the plugin.
        "path" if is_none => pub path: Option<String>,
        /// Optional Git ref to resolve.
        "ref" if is_none => pub r#ref: Option<String>,
        /// Optional full 40-character hexadecimal commit SHA.
        "sha" if is_none => pub sha: Option<String>,
        /// Constant value. Always "url".
        "source" => pub source: InstalledPluginSourceUrlSource,
        /// URL of the plugin source.
        "url" => pub url: String,
    }

    /// Canonical file or directory where custom instructions can be discovered or created, with location, kind, preference, and project path.
    pub struct InstructionDiscoveryPath {
        /// Whether the target is a single file or a directory of instruction files
        "kind" => pub kind: InstructionDiscoveryPathKind,
        /// Which tier this target belongs to
        "location" => pub location: InstructionDiscoveryPathLocation,
        /// Absolute path of the file or directory (may not exist on disk yet)
        "path" => pub path: String,
        /// Whether this is the canonical target to create new instructions in its tier. At most one entry per tier is preferred.
        "preferredForCreation" => pub preferred_for_creation: bool,
        /// The input project path this target was derived from (only for repository targets)
        "projectPath" if is_none => pub project_path: Option<String>,
    }

    /// Explicit discovery arguments for one location, supplied by the caller rather than derived from a session.
    pub(crate) struct InstructionsDiscoverRepoSourcesRequest {
        /// Extra directories to scan alongside instruction directories configured in the runtime environment.
        "additionalDirs" if is_none => pub additional_dirs: Option<Vec<String>>,
        /// Copilot configuration directory for user-level sources. An omitted or empty value uses the server's configuration home.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Working directory whose instruction sources should also be included. Omission adds no separate working-directory scope.
        "cwdPath" if is_none => pub cwd_path: Option<String>,
        /// When true, also discover instruction files nested below the location.
        "enableChildInstructions" if is_none => pub enable_child_instructions: Option<bool>,
        /// When true, include the sources a command-line host reads. Hosts that are not the CLI omit it.
        "isCli" if is_none => pub is_cli: Option<bool>,
        /// Repository location to discover. An empty string selects no repository scope; cwdPath can still supply working-directory sources.
        "location" => pub location: String,
    }

    /// Optional project paths to include in instruction discovery.
    pub struct InstructionsDiscoverRequest {
        /// Optional configuration root for personal instructions and plugins. Omission retains the connection's root.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// When true, omit the host's instruction sources (user/home-level files and plugin rules), leaving only repository and working-directory sources. For multitenant deployments.
        "excludeHostInstructions" if is_none => pub exclude_host_instructions: Option<bool>,
        /// Explicit discovery-only instruction roots using existing SDK instruction formats, not filesystem grants. Available without ambient discovery, subject to instruction/managed disables. Relative paths resolve against the request's effective working directory when supplied. Null and omission are equivalent; an empty array contributes no explicit roots.
        "instructionDirectories" if is_none => pub instruction_directories: Option<Vec<String>>,
        /// Optional list of project directory paths to scan for repository/working-directory instruction sources. When omitted or empty, only user-level and plugin instruction sources are returned (no project scan).
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
    }

    /// Optional project paths to include when enumerating instruction discovery targets.
    pub struct InstructionsGetDiscoveryPathsRequest {
        /// When true, omit the host's user-level instruction targets, leaving only repository targets. For multitenant deployments (mirrors `discover`'s `excludeHostInstructions`).
        "excludeHostInstructions" if is_none => pub exclude_host_instructions: Option<bool>,
        /// Explicit discovery-only instruction roots to enumerate, including configured missing directories. Relative paths resolve against the request's effective working directory when supplied. These are not filesystem grants or preferred creation targets. Null and omission are equivalent.
        "instructionDirectories" if is_none => pub instruction_directories: Option<Vec<String>>,
        /// Optional list of project directory paths. When omitted or empty, only the user-level targets are returned.
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
    }

    /// Instruction sources loaded for the session, in merge order.
    pub struct InstructionsGetSourcesResult {
        /// Instruction sources for the session
        "sources" => pub sources: Vec<InstructionSource>,
    }

    /// Parameters for interrupting the main agent turn.
    pub struct InterruptMainTurnRequest {
        /// When true, the user's queued prompts are preserved and run as the next turn once the interrupted turn unwinds; when false (the default), the queue is cleared like a plain abort.
        "flushQueued" if is_none => pub flush_queued: Option<bool>,
    }

    /// Result of interrupting the main agent turn.
    pub struct InterruptMainTurnResult {
        /// Whether an in-flight main agent turn was interrupted. False when the main loop was not processing.
        "interrupted" => pub interrupted: bool,
    }

    /// A JSON Schema output contract. OpenAI receives the name, description, schema and strict setting; Anthropic receives the schema in output_config.format and always uses its native strict enforcement.
    pub struct JsonSchemaResponseFormat {
        /// Optional description passed to OpenAI providers.
        "description" if is_none => pub description: Option<String>,
        /// Name of the output schema, subject to the provider's naming restrictions.
        "name" => pub name: String,
        /// JSON Schema passed unchanged to the inference provider. Schemas larger than 32 MiB when JSON-encoded are rejected before admission, using the runtime's existing request-size ceiling. This is not a guarantee that the entire model request fits. Supported keywords and schema restrictions are determined by the provider.
        "schema" => pub schema: serde_json::Value,
        /// Optional strict enforcement setting for OpenAI providers. Omitted uses the provider default. Anthropic always enforces its supported schema subset.
        "strict" if is_none => pub strict: Option<bool>,
    }

    /// Cursor-based request for experimental runtime lifecycle diagnostic events. The default max is 100 (maximum 500); the default waitMs is zero (maximum 30000).
    pub(crate) struct LifecycleDiagnosticsReadRequest {
        /// Opaque cursor returned by an earlier lifecycle diagnostics read. Omit to start at the oldest retained event.
        "cursor" if is_none => pub cursor: Option<String>,
        /// Maximum number of events to return, from 1 through 500. Omit for 100.
        "max" if is_none => pub max: Option<i64>,
        /// Maximum time in milliseconds to wait for a new event, from 0 through 30000.
        "waitMs" if is_none => pub wait_ms: Option<i32>,
    }

    /// One cursor-addressed page of retained experimental runtime lifecycle diagnostic events.
    pub(crate) struct LifecycleDiagnosticsReadResult {
        /// Opaque cursor for the next independent lifecycle diagnostics read.
        "cursor" => pub cursor: String,
        /// Whether the requested cursor remained within the retained activation window.
        "cursorStatus" => pub cursor_status: DiagnosticCursorStatus,
        /// Number of events lost before this page when known. Omitted when an activation change makes the count unknowable.
        "droppedCount" if is_none => pub dropped_count: Option<i64>,
        /// Retained lifecycle diagnostic events beginning at the requested cursor.
        "events" => pub events: Vec<LifecycleDiagnosticEvent>,
        /// Whether additional retained lifecycle diagnostic events follow this page.
        "hasMore" => pub has_more: bool,
    }

    /// Set to terminate the response with a transport-level failure. Implies end-of-stream; any further chunks for this requestId are ignored.
    pub struct LlmInferenceHttpResponseChunkError {
        /// Optional machine-readable error code.
        "code" if is_none => pub code: Option<String>,
        /// Human-readable failure description.
        "message" => pub message: String,
    }

    /// A response body chunk or terminal error.
    pub struct LlmInferenceHttpResponseChunkRequest {
        /// When true, `data` is base64-encoded bytes. When absent or false, `data` is UTF-8 text.
        "binary" if is_none => pub binary: Option<bool>,
        /// Body byte range. UTF-8 text when `binary` is absent or false; base64-encoded bytes when `binary` is true. May be empty (e.g. when the response body is empty: send a single chunk with empty data and end=true).
        "data" => pub data: String,
        /// When true, this is the final body chunk for the response. The runtime treats the response body as complete after receiving an end-marked chunk.
        "end" if is_none => pub end: Option<bool>,
        /// Set to terminate the response with a transport-level failure. Implies end-of-stream; any further chunks for this requestId are ignored.
        "error" if is_none => pub error: Option<LlmInferenceHttpResponseChunkError>,
        /// Matches the requestId from the originating httpRequestStart frame.
        "requestId" => pub request_id: RequestId,
    }

    /// Whether the chunk was accepted.
    pub struct LlmInferenceHttpResponseChunkResult {
        /// True when the chunk was matched to a pending request; false when unknown.
        "accepted" => pub accepted: bool,
    }

    /// Response head.
    pub struct LlmInferenceHttpResponseStartRequest {
        /// HTTP response headers, preserving multiple values per name.
        "headers" => pub headers: HashMap<String, Vec<String>>,
        /// Matches the requestId from the originating httpRequestStart frame.
        "requestId" => pub request_id: RequestId,
        /// HTTP status code.
        "status" => pub status: i64,
        /// Optional HTTP status reason phrase.
        "statusText" if is_none => pub status_text: Option<String>,
    }

    /// Whether the start frame was accepted.
    pub struct LlmInferenceHttpResponseStartResult {
        /// True when the response start was matched to a pending request; false when unknown.
        "accepted" => pub accepted: bool,
    }

    /// Indicates whether the calling client was registered as the LLM inference provider.
    pub struct LlmInferenceSetProviderResult {
        /// Whether the provider was set successfully
        "success" => pub success: bool,
    }

    /// Automatic registration identity and concurrency.
    pub struct LocalModelAutoRegistration {
        /// Corresponding Copilot model identifier.
        "capiId" => pub capi_id: String,
        /// Maximum simultaneous inference requests.
        "maxConcurrent" => pub max_concurrent: f64,
    }

    /// Exact registry identity of a downloadable model.
    pub struct LocalModelAzureMlIdentity {
        /// Exact model family name.
        "name" => pub name: String,
        /// Azure ML registry name.
        "registry" => pub registry: String,
        /// Exact model asset version.
        "version" => pub version: String,
    }

    /// Published token limits of a local model.
    pub struct LocalModelLimits {
        /// Maximum context tokens.
        "maxContextWindowTokens" => pub max_context_window_tokens: f64,
        /// Maximum output tokens.
        "maxOutputTokens" => pub max_output_tokens: f64,
        /// Maximum prompt tokens.
        "maxPromptTokens" => pub max_prompt_tokens: f64,
    }

    /// Catalog source and its display order.
    pub struct LocalModelSource {
        /// Stable source identifier.
        "id" => pub id: String,
        /// Source display name.
        "label" => pub label: String,
        /// Display order among catalog sources.
        "ordering" => pub ordering: f64,
    }

    /// Current transfer progress.
    pub struct LocalModelDownloadProgress {
        /// Bytes received so far.
        "receivedBytes" => pub received_bytes: f64,
        /// Inference engine installation, when applicable.
        "stage" if is_none => pub stage: Option<String>,
        /// Total transfer bytes, when known.
        "totalBytes" if is_none => pub total_bytes: Option<f64>,
    }

    /// Detected files and resource requirements.
    pub struct LocalModelMachineView {
        /// Detected standalone llama-server executable, if available.
        "llamaServerPath" if is_none => pub llama_server_path: Option<String>,
        /// Models directory under the connection's configuration root.
        "modelsDirectory" => pub models_directory: String,
        /// Catalog models with their current local state.
        "rows" => pub rows: Vec<LocalModelMachineRow>,
    }

    /// A notice that remains visible until dismissed or replaced.
    pub struct LocalModelNotice {
        /// Catalog identifier associated with this notice.
        "modelId" => pub model_id: String,
        /// Notice text.
        "text" => pub text: String,
        /// Information, warning, or error.
        "tone" => pub tone: String,
    }

    /// Host preferences for its connection-owned manager, not authorization claims.
    pub struct LocalModelsConfigureRequest {
        /// Whether the host currently displays the downloadable catalog.
        "catalogEnabled" => pub catalog_enabled: bool,
        /// Host diagnostic log path, used only in failure guidance.
        "diagnosticLogPath" if is_none => pub diagnostic_log_path: Option<String>,
        /// Whether the host currently offers local model management.
        "enabled" => pub enabled: bool,
        /// Request the internal registry only when runtime-owned staff admission also permits it.
        "includeDev" => pub include_dev: bool,
        /// Attached source session for live registration and selection. Its lifetime does not change.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Suppress internal model facts while the host displays shared content.
        "streamerMode" => pub streamer_mode: bool,
    }

    /// A message for a host's activity view.
    pub struct LocalModelTimelineMessage {
        /// Whether the text uses Markdown.
        "markdown" if is_none => pub markdown: Option<bool>,
        /// Message text.
        "text" => pub text: String,
        /// Information, warning, or error.
        "type" => pub r#type: LocalModelTimelineMessageType,
    }

    /// A transient presentation update. Logs and telemetry remain runtime-owned.
    pub struct LocalModelsEvent {
        /// Message absent for a model-list refresh.
        "message" if is_none => pub message: Option<LocalModelTimelineMessage>,
        /// Whether current internal-registry access is necessary to display this notification.
        "requiresDevAccess" => pub requires_dev_access: bool,
        /// Monotonic manager revision associated with this update.
        "revision" => pub revision: i64,
        /// Host notification or model-list refresh.
        "type" => pub r#type: LocalModelsEventType,
    }

    /// Identifier of a job or notice owned by this connection.
    pub struct LocalModelsModelIdRequest {
        /// Catalog identifier. Identifiers from another connection confer no access.
        "modelId" => pub model_id: String,
    }

    /// A model returned by this connection's catalog.
    pub struct LocalModelsModelRequest {
        /// Model whose acquisition or registration the runtime manages.
        "model" => pub model: LocalModelDescriptor,
    }

    /// Catalog refresh intent.
    pub struct LocalModelsRefreshRequest {
        /// Use the background catalog policy instead of an explicit user refresh.
        "background" => pub background: bool,
    }

    /// Setup intent for one catalog model.
    pub struct LocalModelsSetupRequest {
        /// Download, update, or repair intent.
        "intent" => pub intent: LocalModelsSetupRequestIntent,
        /// Requested catalog model. The runtime validates its identity and resolves current artifact access.
        "model" => pub model: LocalModelDescriptor,
    }

    /// Connection-owned local model state.
    pub struct LocalModelsView {
        /// Catalog error, when the refresh failed.
        "catalogError" if is_none => pub catalog_error: Option<String>,
        /// Whether a catalog refresh is active.
        "catalogLoading" => pub catalog_loading: bool,
        /// Active download progress by catalog identifier.
        "downloads" => pub downloads: HashMap<String, LocalModelDownloadProgress>,
        /// Whether the host offers local model management.
        "enabled" => pub enabled: bool,
        /// Whether internal registry models must remain hidden.
        "hideDevModels" => pub hide_dev_models: bool,
        /// Whether the downloadable catalog must remain hidden.
        "hideWinMlModels" => pub hide_win_ml_models: bool,
        /// Local files, runtime detection, and resource requirements.
        "machine" => pub machine: LocalModelMachineView,
        /// Persistent presentation notices by catalog identifier.
        "notices" => pub notices: HashMap<String, LocalModelNotice>,
        /// Active setup or removal stage by catalog identifier.
        "operations" => pub operations: HashMap<String, LocalModelOperation>,
        /// Inference runtime prerequisite guidance.
        "prerequisiteNotice" => pub prerequisite_notice: String,
    }

    /// Acknowledged position in this connection's manager updates.
    pub struct LocalModelsWatchRequest {
        /// Last consumed revision. The call waits when no newer update exists.
        "afterRevision" => pub after_revision: i64,
    }

    /// This runtime's current session capabilities, in the `SessionCapabilities` shape.
    pub(crate) struct LocalSessionCapabilities {
        /// Billing and feature entitlements for the active session.
        "entitlements" => pub entitlements: SessionEntitlements,
        /// Original provider readings for the active account, including observation times.
        #[doc(hidden)]
        "providerQuotas" if is_none => pub(crate) provider_quotas: Option<Vec<ProviderQuotaState>>,
        /// Cached budgets for the same account as the entitlements, keyed by quota identifier.
        "snapshots" => pub snapshots: HashMap<String, CopilotQuotaSnapshot>,
        /// UI capabilities of this runtime's session representation.
        #[doc(hidden)]
        "ui" => pub(crate) ui: LocalSessionUICapabilities,
    }

    /// Local definitions and diagnostics from an admitted runtime session.
    pub struct LocalSkillDefinitionList {
        /// Working directory used for relative diagnostic paths.
        "displayCwd" => pub display_cwd: String,
        /// Diagnostics for definitions that could not load.
        "errors" => pub errors: Vec<String>,
        /// Definitions in canonical precedence order, including disabled local skills.
        "skills" => pub skills: Vec<LocalSkillDefinition>,
        /// Nonfatal diagnostics for loaded definitions.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Which stored location permissions were dropped because their directory is gone.
    pub(crate) struct LocationPermissionsCleanupResult {
        /// Location keys whose grants were removed. Empty when every stored location still exists.
        "removedLocationKeys" => pub removed_location_keys: Vec<String>,
    }

    /// Message text, optional severity level, persistence flag, optional follow-up URL, and optional tip.
    pub struct LogRequest {
        /// When true, the message is transient and not persisted to the session event log on disk
        "ephemeral" if is_none => pub ephemeral: Option<bool>,
        /// Log severity level. Determines how the message is displayed in the timeline. Defaults to "info".
        "level" if is_none => pub level: Option<SessionLogLevel>,
        /// Human-readable message
        "message" => pub message: String,
        /// Optional actionable tip displayed alongside the message. Only honored on `level: "info"`.
        "tip" if is_none => pub tip: Option<String>,
        /// Domain category for this log entry (e.g., "mcp", "subscription", "policy", "model"). Maps to `infoType`/`warningType`/`errorType` on the emitted event. Defaults to "notification".
        "type" if is_none => pub r#type: Option<String>,
        /// Optional URL the user can open in their browser for more details
        "url" if is_none => pub url: Option<String>,
    }

    /// Identifier of the session event that was emitted for the log message.
    pub struct LogResult {
        /// The unique identifier of the emitted session event
        "eventId" => pub event_id: String,
    }

    /// Parameters for a process-wide, read-only language-server inventory.
    pub struct LspGlobalConfigurationRequest {
        /// Absolute working directory used for project and plugin discovery.
        "workingDirectory" => pub working_directory: String,
    }

    /// Parameters for (re)loading the merged LSP configuration set.
    pub struct LspInitializeRequest {
        /// Force re-initialization even when LSP configs were already loaded for the working directory.
        "force" if is_none => pub force: Option<bool>,
        /// Git root used as the boundary when traversing for project-level LSP configs (supports monorepos).
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Working directory used to load project-level LSP configs. Defaults to the session working directory when omitted.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// A server selected for a startup probe.
    pub struct LspProbeRequest {
        /// Configured server identifier.
        "serverId" => pub server_id: String,
    }

    /// Result of a language-server startup probe.
    pub struct LspProbeResult {
        /// Effective server identifiers, used when the requested server is absent.
        "availableServers" => pub available_servers: Vec<String>,
        /// Child exit observed during the startup window.
        "immediateExit" if is_none => pub immediate_exit: Option<LspProbeExitStatus>,
        /// Child process identifier, or null when no process identifier exists.
        "pid" => pub pid: Option<i64>,
        /// Whether the runtime confined the probe in the session sandbox.
        "sandboxed" => pub sandboxed: bool,
        /// Time spent on process startup, in milliseconds.
        "spawnTimeMs" => pub spawn_time_ms: i64,
        /// Runtime selection outcome: started, disabled, missing, or unavailable.
        "status" => pub status: String,
    }

    /// A persistent user-level server toggle.
    pub struct LspSetEnabledRequest {
        /// True to remove the user-level disable override.
        "enabled" => pub enabled: bool,
        /// Configured server identifier.
        "serverId" => pub server_id: String,
    }

    /// The servers retained by the session after warmup.
    pub struct LspWarmupResult {
        /// Individual server startup failures.
        "errors" => pub errors: Vec<LspWarmupError>,
        /// Successfully acquired server identifiers.
        "servers" => pub servers: Vec<String>,
    }

    /// Result of registering a new marketplace.
    pub struct MarketplaceAddResult {
        /// Final name of the marketplace as resolved from its manifest
        "name" => pub name: String,
    }

    /// Plugins advertised by the marketplace.
    pub struct MarketplaceBrowseResult {
        /// Plugins advertised by the marketplace
        "plugins" => pub plugins: Vec<MarketplacePluginInfo>,
    }

    /// All registered marketplaces, including built-in defaults.
    pub struct MarketplaceListResult {
        /// Registered marketplaces
        "marketplaces" => pub marketplaces: Vec<MarketplaceInfo>,
    }

    /// The retired marketplace migration result for the runtime's configured profile.
    pub struct MarketplaceMigrationResult {
        /// The marketplace registered by this call. Present only when status is migrated.
        "marketplace" if is_none => pub marketplace: Option<String>,
        /// Whether the migration changed the profile or why it left the profile unchanged.
        "status" => pub status: MarketplaceMigrationStatus,
    }

    /// Result of refreshing one or more marketplace catalogs.
    pub struct MarketplaceRefreshResult {
        /// Per-marketplace refresh results in deterministic order.
        "results" => pub results: Vec<MarketplaceRefreshEntry>,
    }

    /// Outcome of the remove attempt, including dependent-plugin info when applicable.
    pub struct MarketplaceRemoveResult {
        /// Names of installed plugins that prevented removal. Populated only when `removed=false`.
        "dependentPlugins" if is_none => pub dependent_plugins: Option<Vec<String>>,
        /// True when the marketplace was actually removed. False when removal was skipped because the marketplace has dependent plugins and `force` was not set.
        "removed" => pub removed: bool,
    }

    /// Memory import input. Authentication remains bound to the calling runtime owner.
    pub struct MemoriesImportSemanticRequest {
        /// Validate without authentication, network access, or writes.
        "dryRun" if is_none => pub dry_run: Option<bool>,
        /// Semantic memory JSONL.
        "jsonl" => pub jsonl: String,
        /// Conflict policy, defaulting to error.
        "onConflict" if is_none => pub on_conflict: Option<SemanticMemoryConflictPolicy>,
        /// Runtime settings overrides, with the original caller's configuration root.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
        /// Working directory for temporary, scoped memory sessions.
        "workingDirectory" => pub working_directory: String,
    }

    /// Number of submitted memories and their outcomes.
    pub struct SemanticMemoryImportCounts {
        /// Failed records.
        "failed" => pub failed: i64,
        /// Successfully stored records.
        "imported" => pub imported: i64,
        /// Duplicate or conflicting records skipped by policy.
        "skipped" => pub skipped: i64,
        /// Total validated input records.
        "total" => pub total: i64,
    }

    /// One semantic memory record outcome.
    pub struct SemanticMemoryImportItemResult {
        /// Stable operation code.
        "code" => pub code: String,
        /// External record identifier, when present.
        "externalId" if is_none => pub external_id: Option<String>,
        /// One-based input line.
        "line" => pub line: i64,
        /// Human-readable operation result.
        "message" => pub message: String,
        /// Outcome: imported, skipped, failed, or validated.
        "status" => pub status: SemanticMemoryImportItemStatus,
    }

    /// Semantic memory import outcome.
    pub struct MemoriesImportSemanticResult {
        /// Stable aggregate result code.
        "code" => pub code: String,
        /// Input validation diagnostics.
        "diagnostics" => pub diagnostics: Vec<SemanticImportDiagnostic>,
        /// Whether the call only validated input.
        "dryRun" => pub dry_run: bool,
        /// Record outcome counts.
        "imported" => pub imported: SemanticMemoryImportCounts,
        /// Human-readable aggregate result.
        "message" => pub message: String,
        /// Whether every record succeeded or was skipped.
        "ok" => pub ok: bool,
        /// Individual record outcomes, in input order.
        "records" => pub records: Vec<SemanticMemoryImportItemResult>,
    }

    /// Counts of memory batch outcomes.
    pub struct MemoryImportCounts {
        /// Number of failed records.
        "failed" => pub failed: i64,
        /// Number of records stored.
        "imported" => pub imported: i64,
        /// Number of conflicts skipped.
        "skipped" => pub skipped: i64,
        /// Number of validated input records.
        "total" => pub total: i64,
    }

    /// Outcome for one memory record.
    pub struct MemoryImportItemResult {
        /// Stable record result code.
        "code" => pub code: String,
        /// External memory identifier.
        "externalId" if is_none => pub external_id: Option<String>,
        /// Physical input line number.
        "line" => pub line: i64,
        /// Description of the record outcome.
        "message" => pub message: String,
        /// Record outcome: imported, skipped, failed, or validated.
        "status" => pub status: String,
    }

    /// One memory to import through the session's cloud memory service.
    pub struct MemoryImportRecordRequest {
        /// Sources that support the fact.
        "citations" => pub citations: String,
        /// Fact to preserve.
        "fact" => pub fact: String,
        /// Reason to preserve the fact.
        "reason" => pub reason: String,
        /// Memory scope. Repository scope uses the session's resolved repository.
        "scope" => pub scope: MemoryImportScope,
        /// Short description of the memory's subject.
        "subject" => pub subject: String,
    }

    /// Result from the session's cloud memory service, without a local fallback.
    pub struct MemoryImportRecordResult {
        /// Machine-readable result code.
        "code" => pub code: String,
        /// Result description from the service or runtime.
        "message" => pub message: String,
        /// Whether the service stored the memory.
        "ok" => pub ok: bool,
        /// Import outcome, including conflicts and policy refusals.
        "status" => pub status: MemoryImportStatus,
    }

    /// Input for a semantic memory import.
    pub struct MemoryImportRequest {
        /// Validate without submitting records.
        "dryRun" if is_none => pub dry_run: Option<bool>,
        /// Complete semantic JSONL input.
        "jsonl" => pub jsonl: String,
        /// Conflict policy, either skip or error.
        "onConflict" if is_none => pub on_conflict: Option<String>,
        /// Directory used by the memory service.
        "workingDirectory" => pub working_directory: String,
    }

    /// A memory the agent stored after validation, secret filtering and approval.
    pub struct MemoryStoreRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Short topic the memory is about.
        "subject" => pub subject: String,
        /// The fact to remember.
        "fact" => pub fact: String,
        /// Sources supporting the fact, such as file paths with line numbers or a quotation of the user.
        "citations" => pub citations: String,
        /// Why the agent considers the fact worth remembering.
        "reason" => pub reason: String,
    }

    /// Per-source attribution breakdown for the session's current context window, or null if uninitialized.
    pub struct MetadataContextAttributionResult {
        /// Per-source context-window attribution, or null if the session has not yet been initialized (no system prompt or tool metadata cached).
        "contextAttribution" => pub context_attribution: Option<MetadataContextAttributionResultContextAttribution>,
    }

    /// Parameters for the heaviest-messages query.
    pub struct MetadataContextHeaviestMessagesRequest {
        /// Maximum number of messages to return, most-expensive first. Omit for the server default.
        "limit" if is_none => pub limit: Option<i64>,
    }

    /// The heaviest individual messages in the session's context window, most-expensive first.
    pub struct MetadataContextHeaviestMessagesResult {
        /// Heaviest messages, most-expensive first.
        "messages" => pub messages: Vec<ContextHeaviestMessage>,
        /// Total token count of the current context window, so callers can compute each message's share without a second call.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Model identifier and token limits used to compute the context-info breakdown.
    pub struct MetadataContextInfoRequest {
        /// Requested output allowance to reserve against the combined context ceiling. Pass 0 to resolve the session's request cap, falling back to the model's advertised output limit.
        "outputTokenLimit" => pub output_token_limit: i64,
        /// Advertised prompt allowance. Pass 0 to resolve the selected model and context tier from the session.
        "promptTokenLimit" => pub prompt_token_limit: i64,
        /// Provider owning selectedModel. Omit to use the current provider for the current model, or deterministic legacy lookup for a different model.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Whether a zero outputTokenLimit may resolve a live provider's request cap. Defaults to true. Set false for a cached-only measurement that must not start a managed provider; capacity values use advertised limits, while occupied token counts are unchanged.
        "resolveOutputTokenLimit" if is_none => pub resolve_output_token_limit: Option<bool>,
        /// Model identifier used for tokenization. Omit to use the session default. Used both for token counting and to compute display values.
        "selectedModel" if is_none => pub selected_model: Option<String>,
    }

    /// Token breakdown for the session's current context window, or null if uninitialized.
    pub struct MetadataContextInfoResult {
        /// Token breakdown for the current context window, or null if the session has not yet been initialized (no system prompt or tool metadata cached).
        "contextInfo" => pub context_info: Option<MetadataContextInfoResultContextInfo>,
    }

    /// Identifying metadata held by the live session, read without workspace I/O or execution-directory restoration.
    pub(crate) struct MetadataGetLiveMetadataResult {
        /// Whether the host granted authoritative trust to the session's workspace. False when trust comes only from persisted folder-trust state.
        #[doc(hidden)]
        "authoritativeWorkspaceTrust" if is_none => pub(crate) authoritative_workspace_trust: Option<bool>,
        /// SDK client name that identifies the session's consumer, when one is set.
        #[doc(hidden)]
        "clientName" if is_none => pub(crate) client_name: Option<String>,
        /// ID of the parent session that spawned this detached session, when the session is detached.
        #[doc(hidden)]
        "detachedFromSpawningParentSessionId" if is_none => pub(crate) detached_from_spawning_parent_session_id: Option<String>,
        /// Whether runtime discovery of supported configuration is enabled for the session.
        #[doc(hidden)]
        "enableConfigDiscovery" if is_none => pub(crate) enable_config_discovery: Option<bool>,
        /// Repository name in the session's current options, when one is set.
        #[doc(hidden)]
        "repositoryName" if is_none => pub(crate) repository_name: Option<String>,
        /// ISO 8601 time when the session started.
        #[doc(hidden)]
        "startTime" => pub(crate) start_time: String,
        /// Current session summary, when one is set.
        #[doc(hidden)]
        "summary" if is_none => pub(crate) summary: Option<String>,
    }

    /// Working directory context options. Git access follows the original session host's authority.
    pub struct MetadataGetWorkingDirectoryContextRequest {
        /// Requested working directory, echoed without normalization.
        "cwd" => pub cwd: String,
        /// Resolve the default branch when true; defaults to false.
        "includeDefaultBranch" if is_none => pub include_default_branch: Option<bool>,
    }

    /// Session host's working directory and optional repository context.
    pub struct MetadataGetWorkingDirectoryContextResult {
        /// Merge-base commit, when available.
        "baseCommit" if is_none => pub base_commit: Option<String>,
        /// Current branch, when available.
        "branch" if is_none => pub branch: Option<String>,
        /// Requested working directory.
        "cwd" => pub cwd: String,
        /// Default branch, only when requested and available.
        "defaultBranch" if is_none => pub default_branch: Option<String>,
        /// Repository working tree root.
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Current HEAD commit, when available.
        "headCommit" if is_none => pub head_commit: Option<String>,
        /// Recognized repository host platform.
        "hostType" if is_none => pub host_type: Option<SessionWorkingDirectoryContextHostType>,
        /// Repository identifier from the existing Git owner.
        "repository" if is_none => pub repository: Option<String>,
        /// Repository remote host.
        "repositoryHost" if is_none => pub repository_host: Option<String>,
    }

    /// Indicates whether the local session is currently processing a turn or background continuation.
    pub struct MetadataIsProcessingResult {
        /// Whether the session is currently processing user/agent messages. False for non-local sessions (which don't run a local agentic loop). Reflects an in-flight turn or background continuation.
        "processing" => pub processing: bool,
    }

    /// Model identifier to use when re-tokenizing the session's existing messages.
    pub struct MetadataRecomputeContextTokensRequest {
        /// Model identifier used for tokenization. The runtime token-counts both chat-context and system-context messages against this model.
        "modelId" => pub model_id: String,
    }

    /// Re-tokenize the session's existing messages against `modelId` and return the token totals. Useful for hosts that want an initial estimate of context usage on session resume, before the next agent turn fires `session.usage_info` events. Returns zeros for an empty session.
    pub struct MetadataRecomputeContextTokensResult {
        /// Tokens contributed by user/assistant/tool messages (excludes system/developer prompts).
        "messagesTokenCount" => pub messages_token_count: i64,
        /// Tokens contributed by system/developer prompt snapshots.
        "systemTokenCount" => pub system_token_count: i64,
        /// Sum of tokens across chat-context and system-context messages currently held by the session.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Updated working directory and git context. Emitted as the new payload of `session.context_changed`.
    pub struct SessionWorkingDirectoryContext {
        /// Merge-base commit SHA (fork point from the remote default branch)
        "baseCommit" if is_none => pub base_commit: Option<String>,
        /// Current git branch name
        "branch" if is_none => pub branch: Option<String>,
        /// Current working directory path
        "cwd" => pub cwd: String,
        /// Root directory of the git repository, resolved via git rev-parse
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Head commit of the current git branch
        "headCommit" if is_none => pub head_commit: Option<String>,
        /// Hosting platform type of the repository
        "hostType" if is_none => pub host_type: Option<SessionWorkingDirectoryContextHostType>,
        /// Repository identifier derived from the git remote URL ("owner/name" for GitHub, "org/project/repo" for Azure DevOps)
        "repository" if is_none => pub repository: Option<String>,
        /// Raw host string from the git remote URL (e.g. "github.com", "dev.azure.com")
        "repositoryHost" if is_none => pub repository_host: Option<String>,
    }

    /// Updated working-directory/git context to record on the session.
    pub struct MetadataRecordContextChangeRequest {
        /// Updated working directory and git context. Emitted as the new payload of `session.context_changed`.
        "context" => pub context: SessionWorkingDirectoryContext,
    }

    /// Absolute path to set as the session's new working directory. For local sessions the path must be absolute and exist on disk: it is validated before any session state changes, and a failing validation rejects the call with nothing mutated, persisted, or emitted. Remote sessions record the path as-is.
    pub struct MetadataSetWorkingDirectoryRequest {
        /// Absolute path to set as the session's working directory. The runtime updates the session's recorded cwd so subsequent operations (shell tools, file lookups, telemetry) anchor to it.
        "workingDirectory" => pub working_directory: String,
    }

    /// Update the session's working directory. Used by the host when the user explicitly changes cwd (e.g., the `/cd` slash command). The host is responsible for any related side-effects (file index, etc.); it does NOT change the process working directory (a session's cwd is per-session, not process-global). For local sessions the runtime validates the target first (an absolute path that exists on disk) and re-bases the permission primary directory; a rejected validation fails the call before anything is mutated, persisted, or emitted. Location-scoped permission rules are then re-keyed to the new directory (best-effort). Remote sessions only record the path.
    pub struct MetadataSetWorkingDirectoryResult {
        /// Working directory after the update
        "workingDirectory" => pub working_directory: String,
    }

    /// Atomic patch for client-owned session metadata. Operations apply in clear, remove, then set order. The resulting bag must satisfy the ClientMetadata entry and serialized-size limits. Local storage coordinates concurrent runtime processes; custom SessionFs providers must serialize writers that access the same session from multiple processes.
    pub struct MetadataUpdateClientMetadataRequest {
        /// Remove every existing client metadata entry before applying remove and set. Defaults to false.
        "clear" if is_none => pub clear: Option<bool>,
        /// Case-sensitive keys to remove. Missing keys are ignored. Each key must be non-empty, at most 256 UTF-8 bytes, and outside the reserved `copilot/` and `github/` namespaces.
        "remove" if is_none => pub remove: Option<Vec<String>>,
        /// String entries to add or replace. Set wins when a key also appears in remove. Each key must be non-empty, at most 256 UTF-8 bytes, and outside the reserved `copilot/` and `github/` namespaces. Each value may contain at most 16 KiB of UTF-8 data.
        "set" if is_none => pub set: Option<HashMap<String, String>>,
    }

    /// Agent interaction mode to apply to the session.
    pub struct ModeSetRequest {
        /// Explicit response to a model-switch compaction preflight.
        "compactionDecision" if is_none => pub compaction_decision: Option<String>,
        /// Mode the session must currently be in for the change to apply. When set and the session is in a different mode the request is a no-op and reports status 'unchanged'.
        "expectedMode" if is_none => pub expected_mode: Option<SessionMode>,
        /// Session whose plan-mode base state should be inherited.
        "inheritPlanBaseFromSessionId" if is_none => pub inherit_plan_base_from_session_id: Option<String>,
        /// The session mode the agent is operating in
        "mode" => pub mode: SessionMode,
        /// Whether the selected plan model should be persisted.
        "persistPlanSelection" if is_none => pub persist_plan_selection: Option<bool>,
        /// Settings context used when persisting the selected plan model.
        "pickerSettingsContext" if is_none => pub picker_settings_context: Option<ModelPickerSettingsContext>,
        /// Context tier to use with the dedicated plan model.
        "planContextTier" if is_none => pub plan_context_tier: Option<String>,
        /// Action to perform when leaving plan mode.
        "planExitAction" if is_none => pub plan_exit_action: Option<String>,
        /// Dedicated model to use in plan mode, when configured.
        "planModel" if is_none => pub plan_model: Option<String>,
        /// Whether a dedicated plan model is configured.
        "planModelConfigured" if is_none => pub plan_model_configured: Option<bool>,
        /// Provider owning planModel. Omit for legacy bare-model selection.
        "planModelProviderId" if is_none => pub plan_model_provider_id: Option<String>,
        /// Reasoning effort to use with the dedicated plan model.
        "planReasoningEffort" if is_none => pub plan_reasoning_effort: Option<String>,
        /// Whether leaving plan mode should restore the session's previous model.
        "restorePlanModel" if is_none => pub restore_plan_model: Option<bool>,
    }

    /// Outcome of a session mode change, including any model switch it triggered and follow-up the host must perform.
    pub struct ModeSetResult {
        /// Whether the host should arm an interactive continuation after the mode change.
        "armInteractiveContinuation" if is_none => pub arm_interactive_continuation: Option<bool>,
        /// Compaction confirmation required before the mode change can complete.
        "confirmation" if is_none => pub confirmation: Option<ModelSwitchConfirmation>,
        /// Whether the host must defer implementing the requested mode change.
        "deferImplementation" if is_none => pub defer_implementation: Option<bool>,
        /// Deprecation warnings associated with the model selected by the mode change.
        "deprecationWarnings" if is_none => pub deprecation_warnings: Option<Vec<String>>,
        /// User-facing outcome message for the model switch triggered by the mode change.
        "message" if is_none => pub message: Option<String>,
        /// Whether the requested mode was applied to the session. False only when an 'expectedMode' precondition did not hold, in which case any model change reported alongside it was still applied.
        "modeApplied" if is_none => pub mode_applied: Option<bool>,
        /// Whether applying the mode changed the active model.
        "modelChanged" => pub model_changed: bool,
        /// Lifecycle status of the requested mode change.
        "status" => pub status: String,
        /// User-facing warning produced while applying the mode change.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Result of moving in-flight MCP loading to the background.
    pub struct MoveMcpLoadingToBackgroundResult {
        /// Whether an in-flight MCP load was moved to the background, releasing turns that were waiting on it. False when no MCP load was in flight or the waiting turns had already been released.
        "movedToBackground" => pub moved_to_background: bool,
    }

    /// Input for utility-model session name generation.
    pub(crate) struct NameGenerateRequest {
        /// Whether a user explicitly requested the name. Defaults to false.
        "manual" if is_none => pub manual: Option<bool>,
        /// Conversation text from which to derive a name.
        "userMessage" => pub user_message: String,
    }

    /// The session's friendly name, or null when not yet set.
    pub struct NameGetResult {
        /// The session name (user-set or auto-generated), or null if not yet set
        "name" => pub name: Option<String>,
    }

    /// Auto-generated session summary to apply as the session's name when no user-set name exists.
    pub struct NameSetAutoRequest {
        /// Auto-generated session summary. Empty/whitespace-only values are ignored; values are trimmed before persisting.
        "summary" => pub summary: String,
    }

    /// Indicates whether the auto-generated summary was applied as the session's name.
    pub struct NameSetAutoResult {
        /// Whether the auto-generated summary was persisted. False if the session already has a user-set name, the summary normalized to empty, the normalized summary already is the session's name, or the session does not have a workspace.
        "applied" => pub applied: bool,
    }

    /// New friendly name to apply to the session.
    pub struct NameSetRequest {
        /// New session name (1–100 characters, trimmed of leading/trailing whitespace)
        "name" => pub name: String,
    }

    /// Registers the calling SDK connection's network callbacks, replacing any previous registration.
    pub struct NetworkSetProviderRequest {
        /// Present when the client answers `network.authenticateBasic`.
        "authenticateBasic" if is_none => pub authenticate_basic: Option<NetworkAuthenticateBasicOptions>,
        /// Present when the client answers `network.authenticateNegotiate`.
        "authenticateNegotiate" if is_none => pub authenticate_negotiate: Option<NetworkAuthenticateNegotiateOptions>,
        /// Present when the client answers `network.resolveProxy`.
        "resolveProxy" if is_none => pub resolve_proxy: Option<NetworkResolveProxyOptions>,
        /// Traffic the callbacks serve; defaults to `connection`.
        "scope" if is_none => pub scope: Option<NetworkScope>,
    }

    /// What the user did with a Next Action Prediction suggestion.
    pub struct NextActionPredictionReportInteractionRequest {
        /// What the user did.
        "action" => pub action: NextActionInteractionAction,
        /// For `applied` to a message, the ordinary send's message ID. Report after its `user.message` event.
        "messageId" if is_none => pub message_id: Option<String>,
        /// Optional explanation for a dismissal, retained only in private learning.
        "reason" if is_none => pub reason: Option<String>,
        /// For `applied` to a question or plan, its completed request ID. Mutually exclusive with `messageId`.
        "requestId" if is_none => pub request_id: Option<RequestId>,
        /// For `applied`, the suggestion's `text`, so the edits are measured even once the runtime no longer has the suggestion.
        "suggestedText" if is_none => pub suggested_text: Option<String>,
        /// The suggestion's `id`.
        "suggestionId" => pub suggestion_id: String,
    }

    /// A turn of a reported session: what the user sent and the agent's reply.
    pub struct NextActionReportedTurn {
        /// The agent's final reply, once it gave one.
        "assistantResponse" if is_none => pub assistant_response: Option<String>,
        /// When the user sent it, in milliseconds since the Unix epoch.
        "at" => pub at: f64,
        /// What the user sent.
        "userMessage" => pub user_message: String,
    }

    /// A session the client lists that the runtime doesn't run.
    pub struct NextActionReportedSession {
        /// Its branch.
        "branch" if is_none => pub branch: Option<String>,
        /// The client's ID for it.
        "id" => pub id: String,
        /// Its repository, as `owner/name`.
        "repository" if is_none => pub repository: Option<String>,
        /// Its title.
        "title" => pub title: String,
        /// Its first turn and its latest ones, oldest first.
        "turns" => pub turns: Vec<NextActionReportedTurn>,
        /// When it was last active, in milliseconds since the Unix epoch.
        "updatedAt" => pub updated_at: f64,
    }

    /// The user's sessions the client lists that the runtime doesn't run. This session keeps them in memory only.
    pub struct NextActionPredictionReportSessionsRequest {
        /// Every such session active in the last 7 days, replacing the last list.
        "sessions" => pub sessions: Vec<NextActionReportedSession>,
    }

    /// What came of a `suggest` request: a suggestion's `id`, or why there is none. The suggestion is also in `next_action_prediction.changed`.
    pub struct NextActionPredictionSuggestResult {
        /// Why there is no suggestion, set exactly when `suggestionId` is absent: `disabled` (suggestions are off), `ineligible` (none can be made now), `declined` (the prediction offered nothing that still fits), `failed` or `cancelled` (newer context replaced it).
        "reason" if is_none => pub reason: Option<String>,
        /// The suggestion's `id`: the open suggestion that already fits, or the one a prediction made. Absent exactly when `reason` is set.
        "suggestionId" if is_none => pub suggestion_id: Option<String>,
    }

    /// The state of one of the client's inputs, keyed by connection and `inputId`; debounce updates to about 0.4 s.
    pub struct NextActionPredictionUpdateInputRequest {
        /// Whether the input has focus.
        "focused" => pub focused: bool,
        /// The client's name for the input box.
        "inputId" => pub input_id: String,
        /// In characters; zero reports the input empty.
        "length" => pub length: i64,
        /// For a question's answer box, its form field or the request's only question.
        "questionId" if is_none => pub question_id: Option<String>,
        /// For a question's answer box, the pending request's ID; absent for the chat composer.
        "requestId" if is_none => pub request_id: Option<RequestId>,
        /// The input's text; omit it only for a secret field.
        "text" if is_none => pub text: Option<String>,
        /// Bumped on every change; an older version never overwrites a newer one.
        "version" => pub version: i64,
    }

    /// External tool calls still waiting for a result.
    pub struct PendingExternalToolRequestList {
        /// External tool calls of the session and its sub-agents that session.tools.handlePendingToolCall would still accept, in the order they were requested. Includes calls that were pending when the session was last suspended and resumed with pending work continued, so a host that did not observe the original external_tool.requested event can answer them.
        "items" => pub items: Vec<PendingExternalToolRequest>,
    }

    /// List of pending permission requests reconstructed from event history.
    pub struct PendingPermissionRequestList {
        /// Pending permission prompts reconstructed from the session's event history. Equivalent to the set of `permission.requested` events that have not yet been followed by a matching `permission.completed` event. Used by clients (e.g. the CLI) to hydrate UI for prompts that were emitted before the client attached to the session.
        "items" => pub items: Vec<PendingPermissionRequest>,
    }

    /// A complete JSON snapshot to write under the runtime's per-path file lock.
    pub struct PersistenceWriteRawJsonLockedRequest {
        /// The serialized JSON document to write. It replaces the file's contents entirely; nothing is merged.
        "dataJson" => pub data_json: String,
        /// Comment lines to emit above the document, for a format that tolerates them. Omit for strict JSON.
        "fileHeader" if is_none => pub file_header: Option<String>,
        /// Absolute path of the file to replace. Parent directories are created when missing.
        "path" => pub path: String,
    }

    /// The outcome of a locked snapshot write.
    pub struct PersistenceWriteRawJsonLockedResult {
        /// Why the write failed. Absent when `success` is true. A lock the runtime could not acquire in time reports here rather than raising.
        "error" if is_none => pub error: Option<String>,
        /// Whether the file now holds the requested contents.
        "success" => pub success: bool,
    }

    /// Optional message to echo back to the caller.
    pub struct PingRequest {
        /// Optional message to echo back
        "message" if is_none => pub message: Option<String>,
    }

    /// Server liveness response, including the echoed message, current server timestamp, and protocol version.
    pub struct PingResult {
        /// Echoed message (or default greeting)
        "message" => pub message: String,
        /// Server protocol version number
        "protocolVersion" => pub protocol_version: i64,
        /// ISO 8601 timestamp when the server handled the ping
        "timestamp" => pub timestamp: String,
    }

    /// Existence, contents, and resolved path of the session plan file.
    pub struct PlanReadResult {
        /// The content of the plan file, or null if it does not exist
        "content" => pub content: Option<String>,
        /// Whether the plan file exists in the workspace
        "exists" => pub exists: bool,
        /// Absolute file path of the plan file, or null if workspace is not enabled
        "path" => pub path: Option<String>,
    }

    /// Todo rows read from the session SQL database. Empty when no session database is available.
    pub struct PlanReadSqlTodosResult {
        /// Rows from the session SQL todos table, ordered by creation time with insertion order used to break ties when available and id used for WITHOUT ROWID tables.
        "rows" => pub rows: Vec<PlanSqlTodosRow>,
    }

    /// Todo rows + dependency edges read from the session SQL database.
    pub struct PlanReadSqlTodosWithDependenciesResult {
        /// Edges from the session SQL todo_deps table. Empty when no database, no todo_deps table, or the SELECT failed. Read independently from `rows`, so a broken todo_deps table does not affect the rows result and vice versa.
        "dependencies" => pub dependencies: Vec<PlanSqlTodoDependency>,
        /// Rows from the session SQL todos table, ordered by creation time with insertion order used to break ties when available and id used for WITHOUT ROWID tables. Empty when no database, no todos table, or the SELECT failed.
        "rows" => pub rows: Vec<PlanSqlTodosRow>,
    }

    /// Replacement contents to write to the session plan file.
    pub struct PlanUpdateRequest {
        /// The new content for the plan file
        "content" => pub content: String,
    }

    /// Start or replace the runtime-owned pull request automation controller for the session.
    pub struct PrAutoStartRequest {
        /// Target goal for the pull request automation loop.
        "goal" => pub goal: PrAutoGoal,
        /// Optional GitHub host name (defaults to github.com).
        "host" if is_none => pub host: Option<String>,
        /// Optional additional user instructions carried into bounded action turns.
        "instructions" if is_none => pub instructions: Option<String>,
        /// Pull request number.
        "number" => pub number: i64,
        /// GitHub repository owner (organization or user login).
        "owner" => pub owner: String,
        /// GitHub repository name.
        "repo" => pub repo: String,
    }

    /// Stop the session's runtime-owned pull request automation controller.
    pub struct PrAutoStopRequest {
        /// Optional target goal that must match the active controller for stop to detach it.
        "expectedGoal" if is_none => pub expected_goal: Option<PrAutoGoal>,
    }

    /// Result of stopping the session's runtime-owned pull request automation controller.
    pub struct PrAutoStopResult {
        /// Controller status after stop.
        "status" => pub status: PrAutoStatusResult,
        /// Whether an active controller was running and stopped by this call.
        "stopped" => pub stopped: bool,
    }

    pub struct ProtocolStaticSectionOverride {
        /// Declarative operation applied to the section.
        "action" => pub action: ProtocolStaticSectionAction,
        /// Optional content used by replace, append, and prepend operations.
        "content" if is_none => pub content: Option<String>,
    }

    /// The `status.get` response, including optional cached error-reporting policy.
    pub struct ProtocolStatusResponse {
        /// Cached host policy. This field does not grant ownership or confirm network delivery.
        "hostDiagnostics" if is_none => pub host_diagnostics: Option<HostDiagnostics>,
        /// The runtime SDK protocol version.
        "protocolVersion" => pub protocol_version: i64,
        /// The runtime package version.
        "version" => pub version: String,
    }

    pub struct ProtocolSystemMessageAppendConfig {
        /// Text appended to the standard system prompt.
        "content" if is_none => pub content: Option<String>,
        /// Append-mode discriminator. Omission also selects append mode.
        "mode" if is_none => pub mode: Option<ProtocolAppendMode>,
    }

    pub struct ProtocolSystemMessageCustomizeConfig {
        /// Text appended after the customized sections.
        "content" if is_none => pub content: Option<String>,
        /// Customize-mode discriminator.
        "mode" => pub mode: ProtocolCustomizeMode,
        /// Named standard-prompt section overrides.
        "sections" if is_none => pub sections: Option<HashMap<String, serde_json::Value>>,
    }

    pub struct SystemMessageBlock {
        /// Whether providers with explicit prompt caching should place a cache breakpoint after this block.
        "cacheBreakpoint" if is_none => pub cache_breakpoint: Option<bool>,
        /// Text content for this system-message block.
        "content" => pub content: String,
        /// Whether the block is static and may be cached independently of dynamic prompt content.
        "isStatic" if is_none => pub is_static: Option<bool>,
    }

    pub struct ProtocolSystemMessageReplaceConfig {
        /// Complete replacement system-message text.
        "content" => pub content: String,
        /// Optional structured blocks corresponding to the replacement content.
        "contentBlocks" if is_none => pub content_blocks: Option<Vec<SystemMessageBlock>>,
        /// Replace-mode discriminator.
        "mode" => pub mode: ProtocolReplaceMode,
    }

    /// Blob attachment with inline base64-encoded data
    pub struct PushAttachmentBlob {
        /// Base64-encoded content
        "data" => pub data: String,
        /// User-facing display name for the attachment
        "displayName" if is_none => pub display_name: Option<String>,
        /// MIME type of the inline data
        "mimeType" => pub mime_type: String,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentBlobType,
    }

    /// Directory attachment
    pub struct PushAttachmentDirectory {
        /// User-facing display name for the attachment
        "displayName" => pub display_name: String,
        /// Absolute directory path
        "path" => pub path: String,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentDirectoryType,
    }

    /// File attachment
    pub struct PushAttachmentFile {
        /// User-facing display name for the attachment
        "displayName" => pub display_name: String,
        /// Optional line range to scope the attachment to a specific section of the file
        "lineRange" if is_none => pub line_range: Option<PushAttachmentFileLineRange>,
        /// Absolute file path
        "path" => pub path: String,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentFileType,
    }

    /// Pointer to a GitHub repository.
    pub struct PushGitHubRepoRef {
        /// Numeric GitHub repository id
        "id" if is_none => pub id: Option<i64>,
        /// Repository name (without owner)
        "name" => pub name: String,
        /// Repository owner login (user or organization)
        "owner" => pub owner: String,
    }

    /// Pointer to a GitHub Actions job.
    pub struct PushAttachmentGitHubActionsJob {
        /// Terminal conclusion of the job when finished (e.g., success, failure, cancelled). Absent for in-progress jobs.
        "conclusion" if is_none => pub conclusion: Option<String>,
        /// Job id within the workflow run
        "jobId" => pub job_id: i64,
        /// Display name of the job
        "jobName" => pub job_name: String,
        /// Repository the workflow run belongs to
        "repo" => pub repo: PushGitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubActionsJobType,
        /// URL to the job on GitHub
        "url" => pub url: String,
        /// Display name of the workflow the job ran in
        "workflowName" => pub workflow_name: String,
    }

    /// Pointer to a GitHub commit.
    pub struct PushAttachmentGitHubCommit {
        /// First line of the commit message
        "message" => pub message: String,
        /// Full commit SHA
        "oid" => pub oid: String,
        /// Repository the commit belongs to
        "repo" => pub repo: PushGitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubCommitType,
        /// URL to the commit on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a file in a GitHub repository at a specific ref.
    pub struct PushAttachmentGitHubFile {
        /// Repository-relative path to the file
        "path" => pub path: String,
        /// Git ref the file is read at (branch, tag, or commit SHA)
        "ref" => pub r#ref: String,
        /// Repository the file lives in
        "repo" => pub repo: PushGitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubFileType,
        /// URL to the file on GitHub
        "url" => pub url: String,
    }

    /// One side of a file diff (head or base)
    pub struct PushAttachmentGitHubFileDiffSide {
        /// Repository-relative path to the file
        "path" => pub path: String,
        /// Git ref (branch, tag, or commit SHA) the file is read at
        "ref" => pub r#ref: String,
        /// Repository the file lives in
        "repo" => pub repo: PushGitHubRepoRef,
    }

    /// Pointer to a single-file diff. At least one of `head` and `base` must be present.
    pub struct PushAttachmentGitHubFileDiff {
        /// File location on the base side of the diff. Absent for additions.
        "base" if is_none => pub base: Option<PushAttachmentGitHubFileDiffSide>,
        /// File location on the head side of the diff. Absent for deletions.
        "head" if is_none => pub head: Option<PushAttachmentGitHubFileDiffSide>,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubFileDiffType,
        /// URL to the diff on GitHub (e.g., a commit, compare, or PR-file URL)
        "url" => pub url: String,
    }

    /// GitHub issue, pull request, or discussion reference
    pub struct PushAttachmentGitHubReference {
        /// Issue, pull request, or discussion number
        "number" => pub number: i64,
        /// Type of GitHub reference
        "referenceType" => pub reference_type: PushAttachmentGitHubReferenceType,
        /// Current state of the referenced item (e.g., open, closed, merged)
        "state" => pub state: String,
        /// Title of the referenced item
        "title" => pub title: String,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubReferenceType,
        /// URL to the referenced item on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a GitHub release.
    pub struct PushAttachmentGitHubRelease {
        /// Human-readable release name
        "name" => pub name: String,
        /// Repository the release belongs to
        "repo" => pub repo: PushGitHubRepoRef,
        /// Git tag the release is anchored to
        "tagName" => pub tag_name: String,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubReleaseType,
        /// URL to the release on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a GitHub repository.
    pub struct PushAttachmentGitHubRepository {
        /// Short description of the repository
        "description" if is_none => pub description: Option<String>,
        /// Git ref this attachment is anchored at (branch, tag, or commit). When absent the default branch is implied.
        "ref" if is_none => pub r#ref: Option<String>,
        /// Repository pointer
        "repo" => pub repo: PushGitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubRepositoryType,
        /// URL to the repository on GitHub
        "url" => pub url: String,
    }

    /// Pointer to a line range inside a file in a GitHub repository.
    pub struct PushAttachmentGitHubSnippet {
        /// Line range the snippet covers
        "lineRange" => pub line_range: PushAttachmentFileLineRange,
        /// Repository-relative path to the file
        "path" => pub path: String,
        /// Git ref the file is read at (branch, tag, or commit SHA)
        "ref" => pub r#ref: String,
        /// Repository the file lives in
        "repo" => pub repo: PushGitHubRepoRef,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubSnippetType,
        /// URL to the snippet on GitHub (with line anchor)
        "url" => pub url: String,
    }

    /// One side of a tree comparison (head or base)
    pub struct PushAttachmentGitHubTreeComparisonSide {
        /// Repository the revision belongs to
        "repo" => pub repo: PushGitHubRepoRef,
        /// Git revision (branch, tag, or commit SHA)
        "revision" => pub revision: String,
    }

    /// Pointer to a comparison between two git revisions.
    pub struct PushAttachmentGitHubTreeComparison {
        /// Base side of the comparison
        "base" => pub base: PushAttachmentGitHubTreeComparisonSide,
        /// Head side of the comparison
        "head" => pub head: PushAttachmentGitHubTreeComparisonSide,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubTreeComparisonType,
        /// URL to the comparison on GitHub
        "url" => pub url: String,
    }

    /// Generic GitHub URL reference.
    pub struct PushAttachmentGitHubUrl {
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentGitHubUrlType,
        /// URL to the GitHub resource
        "url" => pub url: String,
    }

    /// Position range of the selection within the file
    pub struct PushAttachmentSelectionDetails {
        /// End position of the selection
        "end" => pub end: PushAttachmentSelectionDetailsEnd,
        /// Start position of the selection
        "start" => pub start: PushAttachmentSelectionDetailsStart,
    }

    /// Code selection attachment from an editor
    pub struct PushAttachmentSelection {
        /// User-facing display name for the selection
        "displayName" => pub display_name: String,
        /// Absolute path to the file containing the selection
        "filePath" => pub file_path: String,
        /// Position range of the selection within the file
        "selection" => pub selection: PushAttachmentSelectionDetails,
        /// The selected text content
        "text" => pub text: String,
        /// Attachment type discriminator
        "type" => pub r#type: PushAttachmentSelectionType,
    }

    /// Append to one pending steering message without changing its identity or delivery position.
    pub struct QueueAppendSteeringRequest {
        /// Mode captured at submission. Only steering messages in the same mode may be combined.
        "agentMode" => pub agent_mode: SendAgentMode,
        /// Attachments to add after the message's existing attachments. An empty list preserves the existing attachments.
        "attachments" => pub attachments: Vec<serde_json::Value>,
        /// Display text to append to the existing preview after a blank line.
        "displayPrompt" => pub display_prompt: String,
        /// Expected current prompt, including any previous appends. The runtime applies plan-mode normalization before comparing and refuses a changed message.
        "expectedPrompt" => pub expected_prompt: String,
        /// Message identity returned by send, not the queue item id. Only unclaimed user steering messages are eligible.
        "messageId" => pub message_id: String,
        /// Text to append after a blank line.
        "prompt" => pub prompt: String,
    }

    /// Inputs for starting a deferred-idle drain.
    pub struct QueueBeginDeferredIdleDrainRequest {
        /// Whether the host still has active background work.
        "activeBackgroundWork" => pub active_background_work: bool,
    }

    /// Whether a deferred-idle drain should run.
    pub struct QueueBeginDeferredIdleDrainResult {
        /// True when the host should run finishDeferredIdleDrain asynchronously.
        "shouldDrain" => pub should_drain: bool,
    }

    /// Internal filter for consuming queued system notifications.
    pub struct QueueConsumeSystemNotificationsRequest {
        /// Opaque runtime-owned filter object.
        "filter" => pub filter: serde_json::Value,
    }

    /// Queued-command response indicating the host executed the command, with an optional flag to stop queue processing.
    pub struct QueuedCommandHandled {
        /// The host actually executed the queued command.
        "handled" => pub handled: bool,
        /// When true, the runtime will not process subsequent queued commands until a new request comes in.
        "stopProcessingQueue" if is_none => pub stop_processing_queue: Option<bool>,
    }

    /// Queued-command response indicating the host did not execute the command and the queue may continue.
    pub struct QueuedCommandNotHandled {
        /// Failure reason when the host rejected the command or execution failed. Omit when the host only declines to execute it.
        "error" if is_none => pub error: Option<String>,
        /// The host did not execute the queued command. Unblocks the queue without claiming the command was processed (e.g. when the handler threw before completing).
        "handled" => pub handled: bool,
    }

    /// Inputs for marking session.idle deferred in native state.
    pub struct QueueDeferSessionIdleRequest {
        /// Whether the deferred idle was caused by an aborted foreground turn.
        "aborted" => pub aborted: bool,
    }

    /// Parameters for duplicating a queued item.
    pub struct QueueDuplicateAtRequest {
        /// Stable opaque ID of the queued item to duplicate.
        "id" => pub id: String,
    }

    /// Result of duplicating a queued item.
    pub struct QueueDuplicateAtResult {
        /// Fresh stable opaque id assigned to the duplicate.
        "id" => pub id: String,
    }

    /// Result of enqueueing the resume-pending wake item.
    pub struct QueueEnqueueResumePendingResult {
        /// True when a wake item was newly queued.
        "queued" => pub queued: bool,
    }

    /// Inputs for completing a deferred-idle drain.
    pub struct QueueFinishDeferredIdleDrainRequest {
        /// Whether the host still has active background work.
        "activeBackgroundWork" => pub active_background_work: bool,
        /// Whether native queued work remains.
        "hasPending" => pub has_pending: bool,
    }

    /// Action selected by the native deferred-idle drain.
    pub struct QueueFinishDeferredIdleDrainResult {
        /// Whether the deferred idle was caused by an aborted foreground turn.
        "aborted" => pub aborted: bool,
        /// One of none, processQueue, or emitSessionIdle.
        "action" => pub action: String,
    }

    /// Whether the native queue has pending work.
    pub struct QueueHasPendingResult {
        /// True when queued or immediate native work is pending.
        "hasPending" => pub has_pending: bool,
    }

    /// Serializable message fields accepted by queue.insertAt.
    pub struct QueueInsertMessage {
        /// Optional explicit agent mode. When omitted, the session's current mode is assigned.
        "agentMode" if is_none => pub agent_mode: Option<SendAgentMode>,
        /// Optional attachments for the message.
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// Whether the message is billable.
        "billable" if is_none => pub billable: Option<bool>,
        /// Accepted for internal SendOptions compatibility but ignored; delivery is derived from current session activity.
        "delivery" if is_none => pub delivery: Option<String>,
        /// Optional user-facing display text.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Accepted for SendOptions compatibility but ignored; inserted items always use queued delivery semantics.
        "mode" if is_none => pub mode: Option<SendMode>,
        /// Accepted for SendOptions compatibility but ignored; the requested public position controls placement.
        "prepend" if is_none => pub prepend: Option<bool>,
        /// The user message text.
        "prompt" => pub prompt: String,
        /// Per-turn request headers.
        "requestHeaders" if is_none => pub request_headers: Option<HashMap<String, String>>,
        /// Required tool name for the turn, when any.
        "requiredTool" if is_none => pub required_tool: Option<String>,
        /// Optional provenance source. `system` is rejected: it would hide the inserted row from `pendingItems` and make it unaddressable while still executing, so inserted items must stay visible.
        "source" if is_none => pub source: Option<String>,
        /// Accepted for SendOptions compatibility but ignored; insertion scheduling is controlled by the queue drain state.
        "wait" if is_none => pub wait: Option<bool>,
    }

    /// Parameters for inserting a queued message at a public visible position.
    pub struct QueueInsertAtRequest {
        /// Queued message contents and delivery metadata.
        "message" => pub message: QueueInsertMessage,
        /// Zero-based position in the public visible queue. Values outside the queue clamp to an end.
        "position" => pub position: i64,
    }

    /// Result of inserting a queued message.
    pub struct QueueInsertAtResult {
        /// Fresh stable opaque id assigned to the inserted item.
        "id" => pub id: String,
    }

    /// Parameters for moving a queued item by stable id.
    pub struct QueueMoveItemRequest {
        /// Stable opaque queued-item id.
        "id" => pub id: String,
        /// Zero-based target position in the public visible queue. Values outside the queue clamp to an end.
        "toPosition" => pub to_position: i64,
    }

    /// Result of moving a queued item.
    pub struct QueueMoveItemResult {
        /// True when the item changed position; false when it was already at the requested position.
        "changed" => pub changed: bool,
    }

    /// Snapshot of the session's pending queued items and immediate-steering messages.
    pub struct QueuePendingItemsResult {
        /// How many leading entries of `steeringMessages` have already been folded into the running turn (and so have an emitted `user.message`), as opposed to still waiting for one. Absent for hosts that do not distinguish the two.
        "inFlightSteeringCount" if is_none => pub in_flight_steering_count: Option<i64>,
        /// Pending queued items in submission order. Includes user messages, queued slash commands, and queued model changes; omits internal system items.
        "items" => pub items: Vec<QueuePendingItems>,
        /// Display text for messages currently in the immediate steering queue (interjections sent during a running turn).
        "steeringMessages" => pub steering_messages: Vec<String>,
        /// ID of the running turn's user message while the model has not answered it, so `withdrawMessage` can still take it back once nothing sent after it is pending. A message leaves `items` when its turn starts, before its `user.message` is recorded; this tells that message apart from one that was removed. Absent when no turn prompt can be taken back.
        "withdrawableTurnMessageId" if is_none => pub withdrawable_turn_message_id: Option<String>,
    }

    /// Parameters for removing a queued item by stable id.
    pub struct QueueRemoveAtRequest {
        /// Stable opaque ID of the queued item to remove.
        "id" => pub id: String,
    }

    /// Result of removing a queued item.
    pub struct QueueRemoveAtResult {
        /// True when the addressed item was removed.
        "removed" => pub removed: bool,
    }

    /// Indicates whether a user-facing pending item was removed.
    pub struct QueueRemoveMostRecentResult {
        /// True if a user-facing pending item was removed (LIFO across both queues); false when no removable items remained.
        "removed" => pub removed: bool,
    }

    /// Parameters for steering a queued message into a live turn.
    pub struct QueueSendNowRequest {
        /// Stable opaque ID of the queued item to steer into the live turn.
        "id" => pub id: String,
    }

    /// Result of trying to steer a queued message into a live turn.
    pub struct QueueSendNowResult {
        /// True when the item was accepted into the steering lane; false when no main turn was live.
        "steered" => pub steered: bool,
    }

    /// Parameters for acquiring or releasing the queued-lane drain pause. Acquisition is exclusive and non-idempotent: `paused: true` against an already-paused session fails with `queue_already_paused`. The pause is never released automatically — it is not tied to the caller's lifetime, so a client that exits without sending `paused: false` leaves the lane frozen. Release is unowned: `paused: false` clears the pause for any caller, including one that never acquired it.
    pub struct QueueSetDrainPausedRequest {
        /// Whether queued-lane draining should be paused.
        "paused" => pub paused: bool,
    }

    /// Internal snapshot of native queue state for local session orchestration.
    pub struct QueueSnapshotResult {
        /// Queue item identifier of a model switch that has been dequeued but not yet applied.
        "inFlightModelChangeId" if is_none => pub in_flight_model_change_id: Option<String>,
        /// Insertion orders for queued items, aligned with `items`.
        "itemOrders" if is_none => pub item_orders: Option<Vec<i64>>,
        /// User-facing pending items in FIFO order.
        "items" => pub items: Vec<QueuePendingItems>,
        /// Insertion orders for immediate steering messages, aligned with `steeringMessages`.
        "steeringMessageOrders" if is_none => pub steering_message_orders: Option<Vec<i64>>,
        /// Immediate steering messages waiting for an active turn.
        "steeringMessages" => pub steering_messages: Vec<String>,
    }

    /// Parameters for editing a single queued message.
    pub struct QueueUpdateTextRequest {
        /// Optional replacement prompt displayed to the user.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Stable opaque ID of the queued item to edit.
        "id" => pub id: String,
        /// Replacement prompt sent to the model.
        "prompt" => pub prompt: String,
    }

    /// Result of editing a queued message.
    pub struct QueueUpdateTextResult {
        /// True when the stored text changed.
        "updated" => pub updated: bool,
    }

    /// Conditional withdrawal of a single user message, from its queue or from the running turn it started.
    pub struct QueueWithdrawMessageRequest {
        /// The prompt originally sent. A message edited since submission is not withdrawn, so an obsolete draft cannot replace the edit.
        "expectedPrompt" => pub expected_prompt: String,
        /// Message identity returned by send, not the queue item id. Batch messages are not eligible.
        "messageId" => pub message_id: String,
    }

    /// Result of withdrawing a user message.
    pub struct QueueWithdrawMessageResult {
        /// True when the running turn was interrupted to withdraw the message. With removed false, the turn was interrupted but its events could not be removed, for example because the model answered first, so the message stays in the interrupted turn.
        "interrupted" => pub interrupted: bool,
        /// True when the message left the queue or, for a running turn, history.
        "removed" => pub removed: bool,
    }

    /// Event type to register consumer interest for, used by runtime gating logic.
    pub struct RegisterEventInterestParams {
        /// The event type the consumer wants the runtime to treat as 'observed' for behavior-switching gating. Some runtime code paths inspect whether any consumer is interested in a specific event type and choose a different implementation accordingly (e.g. `mcp.oauth_required`: when interest is registered the runtime delegates interactive OAuth token acquisition to the consumer via `mcp.oauth_required` events; when no interest is registered the runtime still attempts non-interactive reconnect from cached or refreshable tokens, and only marks the server `needs-auth` if usable credentials are unavailable — it does not open a browser or start interactive OAuth without a consumer). SDK clients that long-poll events do NOT automatically appear as listeners to these gating checks — they must explicitly call `registerInterest` for each event type they want the runtime to count as having a consumer. Multiple registrations for the same event type from the same or different consumers are tracked independently and must each be released. See: `mcp.oauth_required`, `sampling.requested`, `auto_mode_switch.requested`, `session_limits_exhausted.requested`, `user_input.requested`, `elicitation.requested`, `command.queued`, `exit_plan_mode.requested`.
        "eventType" => pub event_type: String,
    }

    /// Opaque handle representing an event-type interest registration.
    pub struct RegisterEventInterestResult {
        /// Opaque handle for this registration. Pass to releaseInterest to release. Each call to registerInterest produces a fresh handle, even when the same eventType is registered multiple times.
        "handle" => pub handle: String,
    }

    /// Opaque handle previously returned by `registerInterest` to release.
    pub struct ReleaseEventInterestParams {
        /// Handle returned by a previous `registerInterest` call. Idempotent: releasing an unknown or already-released handle is a no-op (returns success). When the last outstanding handle for an event type is released, the runtime reverts to its 'no consumer' code path for that event type.
        "handle" => pub handle: String,
    }

    /// One atomic edit of an allowed top-level repository setting.
    pub(crate) struct RepoSettingsEditRequest {
        /// One canonical top-level repository setting that the allowlist permits.
        "key" => pub key: String,
        /// Set a scalar, add or remove a string list item, or remove the setting. The handler rejects a missing or incompatible value.
        #[doc(hidden)]
        "operation" => pub(crate) operation: SettingsEditOperation,
        /// Absolute path of the repository root.
        "repoRoot" => pub repo_root: String,
        /// Shared or local repository settings file.
        #[doc(hidden)]
        "scope" => pub(crate) scope: RepoSettingsEditScope,
        /// Required boolean, string or number for set, required string for add-item and remove-item, and forbidden for remove. The runtime rejects all other JSON values.
        "value" if is_none => pub value: Option<serde_json::Value>,
    }

    /// Which repository settings file to read.
    pub(crate) struct RepoSettingsReadRawRequest {
        /// Absolute path of the repository root.
        "repoRoot" => pub repo_root: String,
        /// Use repo for shared settings or local for settings.local.json. Other scopes are rejected.
        "scope" => pub scope: String,
    }

    /// Parsed repository settings without normalization or layering.
    pub(crate) struct RepoSettingsReadRawResult {
        /// Stored JSON values after the existing JSONC parser and prototype-safety checks. Empty when the file is missing, blank, or invalid.
        "config" => pub config: serde_json::Value,
        /// True when the file exists but did not parse, so `config` is empty for that reason rather than because nothing is set.
        "invalid" => pub invalid: bool,
    }

    /// The complete set of repository-overridable settings to store.
    pub(crate) struct RepoSettingsWriteAllRequest {
        /// Absolute path of the repository root.
        "repoRoot" => pub repo_root: String,
        /// Use repo for shared settings or local for settings.local.json. Other scopes are rejected.
        "scope" => pub scope: String,
        /// Object of allowed settings to store. Missing allowlisted keys are removed. Other input keys are ignored, while unknown stored keys are preserved.
        "settings" => pub settings: serde_json::Value,
    }

    /// One key to write or remove in a repository settings file.
    pub(crate) struct RepoSettingsWriteKeyRequest {
        /// True to remove the key instead of writing it.
        "delete" if is_none => pub delete: Option<bool>,
        /// Canonical top-level key permitted by the repository settings allowlist.
        "key" => pub key: String,
        /// Absolute path of the repository root.
        "repoRoot" => pub repo_root: String,
        /// Use repo for shared settings or local for settings.local.json. Other scopes are rejected.
        "scope" => pub scope: String,
        /// Value to validate and write. Required unless delete is true; a null value is validated, not treated as deletion.
        "value" if is_none => pub value: Option<serde_json::Value>,
    }

    /// Reads only the trusted repository contribution to one resource disable list.
    pub(crate) struct RepositoryDisabledNamesRequest {
        /// Host paths and environment that select the user document.
        "context" => pub context: UserSettingsHostContext,
        /// Resource disable list to inspect.
        "key" => pub key: RepositoryDisabledKey,
        /// Directory whose repository and persisted trust determine the overlay.
        "workingDirectory" => pub working_directory: String,
    }

    /// The advisory repository disable list. A read failure returns no names and a diagnostic, rather than blocking a listing or mutation.
    pub struct RepositoryDisabledNamesResult {
        /// Repository-owned names, excluding the user contribution.
        "names" => pub names: Vec<String>,
        /// Debug diagnostic for a repository that could not be inspected.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Stored Markdown reports, newest first, from the selected session.
    pub struct ResearchListReportsResult {
        /// Reports sorted by descending modification time with stable ties.
        "reports" => pub reports: Vec<ResearchStoredReport>,
    }

    /// Provider-native structured output format. JSON Schema is forwarded without rewriting or validating the schema or the generated output.
    pub struct ResponseFormat {
        /// JSON Schema and provider options for the turn's output.
        "jsonSchema" => pub json_schema: JsonSchemaResponseFormat,
        /// Output format discriminator. Currently only json_schema is supported.
        "type" => pub r#type: ResponseFormatType,
    }

    /// Presentation flags for the complete built-in command catalog.
    pub struct RuntimeCommandCatalogRequest {
        /// Show Forge chronicle choices. This affects metadata only, not command admission.
        "forgeAgentEnabled" if is_none => pub forge_agent_enabled: Option<bool>,
        /// Include commands unavailable before session creation. Defaults to false.
        "includeUnavailable" if is_none => pub include_unavailable: Option<bool>,
    }

    /// Host experiment audience inputs. These values do not contain credentials.
    pub struct RuntimeHostExpAudience {
        /// Time of the first launch, in milliseconds since the Unix epoch.
        "firstLaunchAtMillis" if is_none => pub first_launch_at_millis: Option<f64>,
        /// Whether the host enables experimental features.
        "isExperimental" => pub is_experimental: bool,
        /// Whether the host enables streamer mode.
        "streamerMode" => pub streamer_mode: bool,
    }

    /// Session defaults for an SDK-owned in-process runtime. Omitted values retain runtime defaults.
    ///
    /// Authentication remains with the live auth owner or the SDK's authentication configuration.
    pub struct RuntimeHostConfiguration {
        /// Additional MCP server defaults. Explicit session entries take precedence.
        "additionalMcpServers" if is_none => pub additional_mcp_servers: Option<HashMap<String, serde_json::Value>>,
        /// Additional host plugin descriptors.
        "additionalPlugins" if is_none => pub additional_plugins: Option<Vec<serde_json::Value>>,
        /// Whether sessions accept instructions from all configured MCP servers.
        "allowAllMcpServerInstructions" if is_none => pub allow_all_mcp_server_instructions: Option<bool>,
        /// Host-owned built-in plugin descriptors.
        "builtinPlugins" if is_none => pub builtin_plugins: Option<Vec<serde_json::Value>>,
        /// Directory that contains host-provided built-in skills.
        "builtinSkillsDirectory" if is_none => pub builtin_skills_directory: Option<String>,
        /// Claim existing local storage before reading a resumed session, including resident resumes.
        "claimSessionOnResume" if is_none => pub claim_session_on_resume: Option<bool>,
        /// State and configuration directory. Applied before authentication and settings initialization.
        "configDirectory" if is_none => pub config_directory: Option<String>,
        /// Host flag-resolution environment, separate from the live credential owner.
        "connectorFlagEnvironment" if is_none => pub connector_flag_environment: Option<HashMap<String, String>>,
        /// Host-owned connectors setting, when it replaces the stored user preference.
        "connectorsHostConfigPreference" if is_none => pub connectors_host_config_preference: Option<bool>,
        /// Explicit host override for the CONNECTORS flag.
        "connectorsHostOverride" if is_none => pub connectors_host_override: Option<bool>,
        /// Explicit host preference for context-management tools.
        "contextManagementToolsConfigPreference" if is_none => pub context_management_tools_config_preference: Option<bool>,
        /// Explicit host preference for subagent context-management tools.
        "contextManagementToolsSubagentsConfigPreference" if is_none => pub context_management_tools_subagents_config_preference: Option<bool>,
        /// Optional destination for session event logs.
        "eventsLogDirectory" if is_none => pub events_log_directory: Option<String>,
        /// Include subagent events in the configured event logs.
        "eventsLogIncludesSubagents" if is_none => pub events_log_includes_subagents: Option<bool>,
        /// Audience inputs used by the host's experiment assignment cache.
        "expAudience" if is_none => pub exp_audience: Option<RuntimeHostExpAudience>,
        /// Resolved host experimental feature flags.
        "experimentalFeatureFlags" if is_none => pub experimental_feature_flags: Option<serde_json::Value>,
        /// Resolved host feature flags. Session construction retains caller-specific flags separately.
        "featureFlags" if is_none => pub feature_flags: Option<serde_json::Value>,
        /// Consumer integration identity for sessions created by the host.
        "integrationId" if is_none => pub integration_id: Option<String>,
        /// Explicit host override for the managed MCP experiment.
        "managedMcpExpOverride" if is_none => pub managed_mcp_exp_override: Option<serde_json::Value>,
        /// Resolved host value of the MANAGED_MCP_SERVERS flag.
        "managedMcpHostOverride" if is_none => pub managed_mcp_host_override: Option<bool>,
        /// Whether the host supports MCP App requests.
        "mcpAppsRequestEnabled" if is_none => pub mcp_apps_request_enabled: Option<bool>,
        /// Default model family for new sessions.
        "modelFamily" if is_none => pub model_family: Option<String>,
        /// Resolved host non-experimental feature flags.
        "nonExperimentalFeatureFlags" if is_none => pub non_experimental_feature_flags: Option<serde_json::Value>,
        /// Persist local sessions that have no user-supplied name.
        "persistUnnamedSessions" if is_none => pub persist_unnamed_sessions: Option<bool>,
        /// Refuse cold resume when another live process owns the session. Claims before reading history.
        "rejectResumeOfSessionInUse" if is_none => pub reject_resume_of_session_in_use: Option<bool>,
        /// Require managed settings even when a session request does not opt in.
        "requireManagedSettings" if is_none => pub require_managed_settings: Option<bool>,
        /// Capabilities that the host provides to its sessions.
        "sessionCapabilities" if is_none => pub session_capabilities: Option<Vec<String>>,
        /// Hook default for SDK creation and cold resume. Raw sessions.open retains its existing defaults.
        "sessionLifecycleMode" if is_none => pub session_lifecycle_mode: Option<SessionLifecycleMode>,
        /// Working directory for host defaults and relative launcher paths; does not change process cwd.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Forwards the runtime's own `tracing` records to the calling host.
    pub(crate) struct RuntimeLogForwardRequest {
        /// The most verbose record level to forward when forwarding starts.
        "maxLevel" => pub max_level: FileLogLevel,
    }

    /// An authorization URL for the host browser.
    pub struct RuntimeOpenBrowserRequest {
        /// The URL to open.
        "url" => pub url: String,
    }

    /// Request to add a model to the server-owned saved provider configuration.
    pub struct SavedProviderConfigurationAddModelRequest {
        /// Optional replacement API key. Stored in the OS keychain and never returned.
        "credential" if is_none => pub credential: Option<String>,
        /// Model to add to the provider.
        "model" => pub model: ProviderModelConfig,
        /// Provider settings to create when this provider is not already saved.
        "provider" => pub provider: SavedProviderConfigurationProviderInput,
    }

    /// Result of adding a model to the saved provider configuration.
    pub struct SavedProviderConfigurationAddModelResult {
        /// True when this operation created the provider row.
        "providerAdded" => pub provider_added: bool,
    }

    /// Saved configuration. Reading does not activate, select, or load a model.
    pub struct SavedProviderConfigurationReadResult {
        /// Saved model definitions in file order.
        "models" => pub models: Vec<ProviderModelConfig>,
        /// Providers in saved order.
        "providers" => pub providers: Vec<SavedProviderConfigurationProvider>,
    }

    /// Request to remove one saved provider-local model definition.
    pub struct SavedProviderConfigurationRemoveModelRequest {
        /// Provider-local model id to remove.
        "modelId" => pub model_id: String,
        /// Name of the provider that owns the model.
        "providerName" => pub provider_name: String,
    }

    /// Result of removing one saved provider model.
    pub struct SavedProviderConfigurationRemoveModelResult {
        /// True when removing the final model also removed its provider and managed credential.
        "providerRemoved" => pub provider_removed: bool,
    }

    /// Request to replace one saved provider-local model definition.
    pub struct SavedProviderConfigurationUpdateModelRequest {
        /// Replacement model definition. Its provider and id identify the saved row to replace.
        "model" => pub model: ProviderModelConfig,
    }

    /// Result of updating one saved provider model.
    pub struct SavedProviderConfigurationUpdateModelResult {
        /// Provider-local id of the updated model.
        "modelId" => pub model_id: String,
        /// Name of the provider that owns the updated model.
        "providerName" => pub provider_name: String,
    }

    /// Request to replace shared settings for one saved provider.
    pub struct SavedProviderConfigurationUpdateProviderRequest {
        /// Optional replacement API key. Stored in the OS keychain and never returned.
        "credential" if is_none => pub credential: Option<String>,
        /// Replacement provider settings. Existing credentials and custom headers are retained; omitted local-model settings are retained.
        "provider" => pub provider: SavedProviderConfigurationProviderInput,
    }

    /// Result of updating shared saved provider settings.
    pub struct SavedProviderConfigurationUpdateProviderResult {
        /// Name of the provider whose settings were updated.
        "providerName" => pub provider_name: String,
    }

    /// Register an absolute-time scheduled prompt.
    pub struct ScheduleAddAtRequest {
        /// Epoch milliseconds when the prompt should fire.
        "at" => pub at: i64,
        /// Optional display-only prompt label.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Prompt text to enqueue when the schedule fires.
        "prompt" => pub prompt: String,
        /// Whether the schedule should re-arm after each tick. Defaults to false.
        "recurring" if is_none => pub recurring: Option<bool>,
    }

    /// Register a cron scheduled prompt.
    pub struct ScheduleAddCronRequest {
        /// 5-field cron expression.
        "cron" => pub cron: String,
        /// Optional display-only prompt label.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Prompt text to enqueue when the schedule fires.
        "prompt" => pub prompt: String,
        /// Whether the schedule should re-arm after each tick. Defaults to true.
        "recurring" if is_none => pub recurring: Option<bool>,
        /// IANA timezone for evaluating the cron expression.
        "tz" if is_none => pub tz: Option<String>,
    }

    /// Register a relative-interval scheduled prompt.
    pub struct ScheduleAddRequest {
        /// Optional display-only prompt label.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Human-readable interval such as `30s`, `5m`, or `2h`.
        "interval" => pub interval: String,
        /// Prompt text to enqueue when the schedule fires.
        "prompt" => pub prompt: String,
        /// Whether the schedule should re-arm after each tick. Defaults to true.
        "recurring" if is_none => pub recurring: Option<bool>,
    }

    /// Result of registering or re-arming a scheduled prompt.
    pub struct ScheduleAddResult {
        /// The registered or updated schedule entry.
        "entry" if is_none => pub entry: Option<ScheduleEntry>,
        /// User-facing validation error, when registration failed.
        "error" if is_none => pub error: Option<String>,
    }

    /// Register a self-paced scheduled prompt.
    pub struct ScheduleAddSelfPacedRequest {
        /// Optional display-only prompt label.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Prompt text to enqueue when the schedule fires.
        "prompt" => pub prompt: String,
    }

    /// Whether the session currently has an active self-paced schedule.
    pub struct ScheduleHasSelfPacedResult {
        /// True when at least one active schedule is self-paced.
        "hasSelfPaced" => pub has_self_paced: bool,
    }

    /// Snapshot of the currently active recurring prompts for this session.
    pub struct ScheduleList {
        /// Active scheduled prompts, ordered by id.
        "entries" => pub entries: Vec<ScheduleEntry>,
    }

    /// Re-arm a self-paced scheduled prompt.
    pub struct ScheduleRearmSelfPacedRequest {
        /// Epoch milliseconds when the prompt should next fire.
        "at" => pub at: i64,
        /// Id of the self-paced scheduled prompt.
        "id" => pub id: i64,
    }

    /// Identifier of the scheduled prompt to remove.
    pub struct ScheduleStopRequest {
        /// Id of the scheduled prompt to remove.
        "id" => pub id: i64,
    }

    /// Remove a scheduled prompt by id. The result entry is omitted if the id was unknown.
    pub struct ScheduleStopResult {
        /// The removed entry, or omitted if no entry matched.
        "entry" if is_none => pub entry: Option<ScheduleEntry>,
    }

    /// Secret values to add to the redaction filter.
    pub struct SecretsAddFilterValuesRequest {
        /// Raw secret values to register for redaction
        "values" => pub values: Vec<String>,
    }

    /// Confirmation that the secret values were registered.
    pub struct SecretsAddFilterValuesResult {
        /// Whether the values were successfully registered
        "ok" => pub ok: bool,
    }

    /// Content to redact with the runtime's process filter.
    pub struct SecretsFilterRequest {
        /// Content representation. Defaults to plain text.
        "format" if is_none => pub format: Option<SecretFilterFormat>,
        /// Content to redact. The runtime never returns its registered secret values.
        "text" => pub text: String,
    }

    /// Secret values this client no longer needs redacted.
    pub struct SecretsRemoveFilterValuesRequest {
        /// Raw secret values previously added by this client.
        "values" => pub values: Vec<String>,
    }

    /// Confirmation that this client's registrations were released.
    pub struct SecretsRemoveFilterValuesResult {
        /// Whether removal completed successfully.
        "ok" => pub ok: bool,
    }

    /// Internal request-correlated completion of one submitted message.
    pub struct SendAndWaitResult {
        /// Whether the request was aborted or removed before completing normally.
        "aborted" => pub aborted: bool,
        /// Existing event at the completion boundary. SDK helpers drain its synchronous subscriber delivery before returning. Absent for quiet queue removal.
        "completionEventId" if is_none => pub completion_event_id: Option<String>,
        /// Identifier assigned to the submitted user message.
        "messageId" => pub message_id: String,
        /// The exact existing root assistant event owned by this request. Absent when the request completed without an assistant response.
        "response" if is_none => pub response: Option<SessionEvent>,
    }

    /// Parameters for session.extensions.sendAttachmentsToMessage.
    pub struct SendAttachmentsToMessageParams {
        /// Attachments to push into the next user-message turn. extension_context entries take the slim shape; standard variants take their full AttachmentSchema shape.
        "attachments" => pub attachments: Vec<serde_json::Value>,
        /// Optional canvas instance binding the push for provenance. When supplied, the runtime resolves the canvas, verifies it is owned by the calling extension, and stamps canvasId/instanceId onto each extension_context entry. When omitted, no resolution runs and those fields stay unset on the attachment.
        "instanceId" if is_none => pub instance_id: Option<String>,
    }

    /// A message to apply to the session as part of a `session.sendMessages` turn.
    pub struct SendMessageItem {
        /// Optional attachments (files, directories, selections, blobs, GitHub references) to include with this message
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// If false, this message will not trigger a Premium Request Unit charge. User messages default to billable.
        #[doc(hidden)]
        "billable" if is_none => pub(crate) billable: Option<bool>,
        /// If provided, this is shown in the timeline instead of `prompt`
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Defaults to `session`. Only `system` and `developer` messages may use `turn`.
        /// A `turn` instruction stays in every model request of the agent
        /// turn this batch starts, including tool-call iterations and steering that turn
        /// consumes. Compaction keeps `start` instructions before the summary and
        /// keeps other active turn instructions after the summary. It is
        /// removed when that turn ends. It is not recorded in session
        /// events, history, or resumed sessions, and later turns and subagents never see
        /// it. Removing it changes the conversation prefix, so the next turn's prompt
        /// cache diverges where it was.
        "lifetime" if is_none => pub lifetime: Option<SendMessageLifetime>,
        /// Only `system` and `developer` messages accept this option. Omitted or `end`
        /// preserves ordered-batch append behavior. `start` requires `lifetime: "turn"`
        /// and places the instruction after the runtime system prefix, before existing
        /// conversation history. Positions use the same pre-batch boundaries and keep
        /// submitted order on each side, including user messages in the appended portion.
        /// Placement happens once before the agent loop, not on each model request.
        /// Provider-format adaptation described by `role` still applies.
        "position" if is_none => pub position: Option<SendMessagePosition>,
        /// User prompt or, for `system` and `developer`, literal nonblank instruction text.
        "prompt" => pub prompt: String,
        /// If set, the request will fail if the named tool is not available when this message is among the user messages at the start of the current exchange
        "requiredTool" if is_none => pub required_tool: Option<String>,
        /// Defaults to `user`. Only the owning in-process SDK host can send `system` or
        /// `developer` on supported BYOK routes. These roles use literal `prompt` text,
        /// bypass user prompt hooks, and ignore options other than `lifetime` and `position`. History preserves
        /// their role and position; they are not user inputs or fixed session policy.
        /// OpenAI Responses and Chat Completions routes with inline support send them
        /// in place. Other Chat Completions routes send them as leading system instructions.
        /// Anthropic Messages maps them to system instructions and may move them before
        /// the conversation; Gemini Interactions always moves them there. Moving
        /// instructions can invalidate the prompt cache.
        "role" if is_none => pub role: Option<SendMessageRole>,
        /// Optional provenance tag copied to the resulting user.message event. Must be `user`, `system`, `command-<command-id>` for command-originated messages, `schedule-<numeric-id>` for scheduled prompts, `agent-<agent-id>` for prompts sent by another agent, or `automation-<automation-id>` for turns a host sends on behalf of an automation the user configured. An automation turn defines the session's task like a user message but carries no human authority.
        #[doc(hidden)]
        "source" if is_none => pub(crate) source: Option<String>,
    }

    /// Parameters for submitting an ordered batch of messages in a single turn. Remote-backed (Mission Control) sessions do not support this method and will return an error.
    pub struct SendMessagesRequest {
        /// The UI mode the agent was in when these messages were sent. Defaults to the session's current mode.
        "agentMode" if is_none => pub agent_mode: Option<SendAgentMode>,
        /// Opaque caller-chosen ID for the turn this batch starts. The runtime copies it unchanged into `params._meta["com.github.copilot/turnId"]` on every MCP `tools/call` the agent makes while serving that turn, including calls from sub-agents it spawns and from Autopilot continuations of it. Steering (`mode: "immediate"`) that a running turn consumes hands its value, whatever the steering's source, to a successor turn: the value replaces the running turn's from the next model call onward. Visible user steering without one clears it; other steering without one leaves it unchanged. A turn started without one, including one the runtime starts itself, carries no turn ID. The `user.message` event for each message the send delivers echoes it as `clientTurnId` when the message is consumed, and is persisted like other events; the value stamped on MCP calls is held in memory only and is not restored on resume.
        "clientTurnId" if is_none => pub client_turn_id: Option<String>,
        /// Messages to apply before running one agent loop. Messages append in order unless a host instruction uses position `start`. The last user message initiates the turn. An empty array runs over existing history. Batches with host instructions require a user message and do not support immediate delivery.
        "messages" => pub messages: Vec<SendMessageItem>,
        /// How to deliver the messages. `enqueue` (default) appends to the message queue. `immediate` interjects during an in-progress turn.
        "mode" if is_none => pub mode: Option<SendMode>,
        /// If true, adds the messages to the front of the queue instead of the end
        "prepend" if is_none => pub prepend: Option<bool>,
        /// Custom HTTP headers to include in outbound model requests for this turn. Merged with session-level provider headers; per-turn headers augment and overwrite session-level headers with the same key.
        "requestHeaders" if is_none => pub request_headers: Option<HashMap<String, String>>,
        /// Provider-native output format for the whole turn, including an empty message batch and all tool-call iterations. Not inherited by later turns or subagents. Ordinary steering inherits the active format; specifying responseFormat with mode: immediate is an error, even while idle. Returned assistant content remains text; the runtime does not parse or validate it. Unsupported models or schemas produce provider errors.
        "responseFormat" if is_none => pub response_format: Option<SendMessagesRequestResponseFormat>,
        /// W3C Trace Context traceparent header for distributed tracing of this agent turn
        "traceparent" if is_none => pub traceparent: Option<String>,
        /// W3C Trace Context tracestate header for distributed tracing
        "tracestate" if is_none => pub tracestate: Option<String>,
        /// If true, await completion of the agentic loop for this turn before returning. Defaults to false (fire-and-forget). When true, the result still contains the same `messageIds`; the caller can rely on the agent having processed the messages before the call resolves. Transport-dependent tail semantics: on a LOCAL (in-process) session the wait additionally blocks until the completed turn's event tail has been dispatched to this session's in-process subscribers, so a subsequent read of subscriber state already reflects the turn; on a REMOTE session the wait resolves once the loop completes and mirrored delivery follows over the wire. Callers that need the stronger local guarantee on remote sessions should await the event stream explicitly.
        "wait" if is_none => pub wait: Option<bool>,
    }

    /// Result of sending an ordered batch of messages
    pub struct SendMessagesResult {
        /// Unique identifiers assigned to the messages, one per provided message in order. For a batch that starts a run, assistant messages use the last user message's ID as originatingMessageId throughout that run, including tool iterations and stop-hook corrections. Immediate steering does not replace the active run's origin. Empty when no messages were provided; that run has no originatingMessageId.
        "messageIds" => pub message_ids: Vec<String>,
    }

    /// Parameters for sending a user message to the session
    pub struct SendRequest {
        /// Set to true when an agent, not the user, wrote this message, such as the kickoff of a session another agent created. Automatic permission decisions then treat it as another agent's message, never as the user's own words or authorization. Compaction repeats a limited number of the original messages word for word next to its summary. The user's own messages and the conversation's first message take priority there, so any other marked message can be cut short or survive only in the summary. Otherwise, delivery and what the model sees do not change. Copied to the resulting user.message event. Remote sessions, hosted by Mission Control or over AHP, drop the mark.
        "agentAuthored" if is_none => pub agent_authored: Option<bool>,
        /// The UI mode the agent was in when this message was sent. Defaults to the session's current mode.
        "agentMode" if is_none => pub agent_mode: Option<SendAgentMode>,
        /// Optional attachments (files, directories, selections, blobs, GitHub references) to include with the message
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// If false, this message will not trigger a Premium Request Unit charge. User messages default to billable.
        "billable" if is_none => pub billable: Option<bool>,
        /// Opaque caller-chosen ID for the turn this message starts. The runtime copies it unchanged into `params._meta["com.github.copilot/turnId"]` on every MCP `tools/call` the agent makes while serving that turn, including calls from sub-agents it spawns and from Autopilot continuations of it. Steering (`mode: "immediate"`) that a running turn consumes hands its value, whatever the steering's source, to a successor turn: the value replaces the running turn's from the next model call onward. Visible user steering without one clears it; other steering without one leaves it unchanged. A turn started without one, including one the runtime starts itself, carries no turn ID. The `user.message` event for each message the send delivers echoes it as `clientTurnId` when the message is consumed, and is persisted like other events; the value stamped on MCP calls is held in memory only and is not restored on resume.
        "clientTurnId" if is_none => pub client_turn_id: Option<String>,
        /// If provided, this is shown in the timeline instead of `prompt`
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// How to deliver the message. `enqueue` (default) appends to the message queue. `immediate` interjects during an in-progress turn.
        "mode" if is_none => pub mode: Option<SendMode>,
        /// If true, adds the message to the front of the queue instead of the end
        "prepend" if is_none => pub prepend: Option<bool>,
        /// The user message text
        "prompt" => pub prompt: String,
        /// Custom HTTP headers to include in outbound model requests for this turn. Merged with session-level provider headers; per-turn headers augment and overwrite session-level headers with the same key.
        "requestHeaders" if is_none => pub request_headers: Option<HashMap<String, String>>,
        /// If set, the request will fail if the named tool is not available when this message is among the user messages at the start of the current exchange
        "requiredTool" if is_none => pub required_tool: Option<String>,
        /// Provider-native output format for this turn, including all tool-call iterations. Not inherited by later turns or subagents. Ordinary steering inherits the active format; specifying responseFormat with mode: immediate is an error, even while idle. Returned assistant content remains text; the runtime does not parse or validate it. Unsupported models or schemas produce provider errors.
        "responseFormat" if is_none => pub response_format: Option<SendRequestResponseFormat>,
        /// SDK-owned invocation identifier for an embedder.sendAdmission callback after canonical queue admission. Only the original trusted in-process host may request it. Does not change wait or turn completion semantics.
        #[doc(hidden)]
        "sendAdmissionId" if is_none => pub(crate) send_admission_id: Option<String>,
        /// Optional provenance tag copied to the resulting user.message event. Must be `user`, `system`, `command-<command-id>` for command-originated messages, `schedule-<numeric-id>` for scheduled prompts, `agent-<agent-id>` for prompts sent by another agent, or `automation-<automation-id>` for turns a host sends on behalf of an automation the user configured. An automation turn defines the session's task like a user message but carries no human authority.
        #[doc(hidden)]
        "source" if is_none => pub(crate) source: Option<String>,
        /// W3C Trace Context traceparent header for distributed tracing of this agent turn
        "traceparent" if is_none => pub traceparent: Option<String>,
        /// W3C Trace Context tracestate header for distributed tracing
        "tracestate" if is_none => pub tracestate: Option<String>,
        /// If true, await completion of the agentic loop for this message before returning. Defaults to false (fire-and-forget). When true, the result still contains the same `messageId`; the caller can rely on the agent having processed the message before the call resolves. Transport-dependent tail semantics: on a LOCAL (in-process) session the wait additionally blocks until the completed turn's event tail has been dispatched to this session's in-process subscribers, so a subsequent read of subscriber state already reflects the turn; on a REMOTE session the wait resolves once the loop completes and mirrored delivery follows over the wire. Callers that need the stronger local guarantee on remote sessions should await the event stream explicitly.
        "wait" if is_none => pub wait: Option<bool>,
    }

    /// Result of sending a user message
    pub struct SendResult {
        /// Unique identifier assigned to the message
        "messageId" => pub message_id: String,
    }

    /// Internal request for sending a system notification.
    pub struct SendSystemNotificationRequest {
        /// Optional structured notification kind.
        "kind" if is_none => pub kind: Option<serde_json::Value>,
        /// Notification text to deliver to the model.
        "message" => pub message: String,
        /// Internal delivery options, including passive policy.
        "options" if is_none => pub options: Option<serde_json::Value>,
    }

    /// A settings value to redact before showing it.
    pub(crate) struct SettingsRedactValueForDisplayRequest {
        /// Where the value sits in the settings tree, which decides which parts of it are secret.
        "basePath" => pub base_path: Vec<String>,
        /// The value to redact.
        "value" => pub value: serde_json::Value,
    }

    /// A settings value with its secret-bearing parts replaced.
    pub(crate) struct SettingsRedactValueForDisplayResult {
        /// The value with every secret-bearing part replaced by a redacted placeholder.
        "value" => pub value: serde_json::Value,
    }

    /// One key to remove from a settings file, named exactly as it appears in the file.
    pub(crate) struct SettingsRemoveRawKeyRequest {
        /// Absolute path of the settings file to edit.
        "filePath" => pub file_path: String,
        /// The key to remove, spelled as it appears in the file. It need not be a recognized setting: this exists to remove keys the loader rejected.
        "rawKey" => pub raw_key: String,
    }

    /// The outcome of the settings-file edit.
    pub(crate) struct SettingsRemoveRawKeyResult {
        /// `ok` when the edit completed, including an absent key. `invalid` means the existing file could not be parsed and remained unchanged.
        "status" => pub status: String,
    }

    /// User-requested shell execution cancellation handle.
    pub struct ShellCancelUserRequestedRequest {
        /// Request ID previously passed to executeUserRequested
        "requestId" => pub request_id: RequestId,
    }

    /// Shell command to run, with optional working directory and timeout in milliseconds. Spawn failures return an RPC error.
    pub struct ShellExecRequest {
        /// Shell command to execute
        "command" => pub command: String,
        /// Working directory (defaults to session working directory)
        "cwd" if is_none => pub cwd: Option<String>,
        /// Timeout in milliseconds (default: 30000)
        "timeout" if is_none => pub timeout: Option<i64>,
    }

    /// Identifier of the spawned shell process, usable with shell.kill while the process is running.
    pub struct ShellExecResult {
        /// Identifier usable with shell.kill while the process is running
        "processId" => pub process_id: String,
    }

    /// User-requested shell command and cancellation handle.
    pub struct ShellExecuteUserRequestedRequest {
        /// Shell command to execute
        "command" => pub command: String,
        /// Caller-provided cancellation handle for this execution
        "requestId" => pub request_id: RequestId,
    }

    /// Identifier of a process previously returned by "shell.exec" and the signal to send.
    pub struct ShellKillRequest {
        /// Process identifier returned by shell.exec
        "processId" => pub process_id: String,
        /// Signal to send (default: SIGTERM)
        "signal" if is_none => pub signal: Option<ShellKillSignal>,
    }

    /// Indicates whether the signal was delivered; false if the process was unknown or already exited.
    pub struct ShellKillResult {
        /// Whether the signal was sent successfully
        "killed" => pub killed: bool,
    }

    /// Parameters for shutting down the session
    pub struct ShutdownRequest {
        /// Dispatch deferred sessionEnd hooks in the background with their full per-hook timeoutSec instead of awaiting them under the short shared shutdown budget. Set this when the host process keeps running after the session closes (for example the CLI's /clear), so a slow hook neither blocks the close nor is aborted. Hooks still detached when the process later exits are terminated with it. Defaults to false.
        "detachSessionEndHooks" if is_none => pub detach_session_end_hooks: Option<bool>,
        /// Optional human-readable reason. Typically the message of the error that triggered shutdown when type is 'error'.
        "reason" if is_none => pub reason: Option<String>,
        /// Why the session is being shut down. Defaults to "routine" when omitted.
        "type" if is_none => pub r#type: Option<ShutdownType>,
    }

    pub struct SlashCommandTimelineEntry {
        /// What the user must do to recover, when the entry reports a failure the runtime knows an action for. The `text` never names a client affordance, so a client that offers one renders it from this value.
        "remediation" if is_none => pub remediation: Option<RemediationAction>,
        /// Text displayed for the timeline entry.
        "text" => pub text: String,
        /// Timeline entry presentation type.
        "type" => pub r#type: String,
        /// Optional URL associated with the timeline entry.
        "url" if is_none => pub url: Option<String>,
    }

    pub struct SlashCommandAddTimelineEntryResult {
        /// Timeline entry the host should append.
        "entry" => pub entry: SlashCommandTimelineEntry,
        /// Discriminator for an add-timeline-entry result.
        "kind" => pub kind: SlashCommandAddTimelineEntryResultKind,
        /// Optional text the host should prefill into the input editor.
        "prefillInput" if is_none => pub prefill_input: Option<String>,
        /// Whether command execution changed persisted runtime settings.
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
    }

    /// Slash-command invocation result that submits an agent prompt, with display prompt, optional mode, optional user-facing notice, settings-change flag, and opaque reservation finalization token.
    pub struct SlashCommandAgentPromptResult {
        /// Prompt text to display to the user
        "displayPrompt" => pub display_prompt: String,
        /// Agent prompt result discriminator
        "kind" => pub kind: SlashCommandAgentPromptResultKind,
        /// Optional target session mode for the agent prompt
        "mode" if is_none => pub mode: Option<SessionMode>,
        /// Optional user-facing notice to show before the prompt is submitted
        "notice" if is_none => pub notice: Option<String>,
        /// Prompt to submit to the agent
        "prompt" => pub prompt: String,
        /// Opaque token used to finalize this invocation's objective prompt reservation
        "reservationToken" if is_none => pub reservation_token: Option<String>,
        /// True when the invocation mutated user runtime settings; consumers caching settings should refresh
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
    }

    /// Slash-command invocation result indicating completion, with optional message and settings-change flag.
    pub struct SlashCommandCompletedResult {
        /// Completed result discriminator
        "kind" => pub kind: SlashCommandCompletedResultKind,
        /// Optional user-facing message describing the completed command
        "message" if is_none => pub message: Option<String>,
        /// Optional target session mode applied without submitting an agent prompt
        "mode" if is_none => pub mode: Option<SessionMode>,
        /// True when the invocation mutated user runtime settings; consumers caching settings should refresh
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
    }

    /// Slash-command invocation result containing text output plus Markdown/ANSI rendering flags.
    pub struct SlashCommandTextResult {
        /// Resolved directory granted by this invocation. Does not include grants made by other callers or confer repository-hook trust.
        "directoryGranted" if is_none => pub directory_granted: Option<String>,
        /// Text result discriminator
        "kind" => pub kind: SlashCommandTextResultKind,
        /// Whether text contains Markdown
        "markdown" if is_none => pub markdown: Option<bool>,
        /// Whether ANSI sequences should be preserved
        "preserveAnsi" if is_none => pub preserve_ansi: Option<bool>,
        /// True when the invocation mutated user runtime settings; consumers caching settings should refresh
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
        /// Present when the invocation changed the sandbox for this session only. Nothing was persisted, so consumers must mirror the change onto the live session rather than reloading settings, and must not treat it as a settings change.
        "sandboxSessionChange" if is_none => pub sandbox_session_change: Option<SandboxSessionChange>,
        /// Text output for the client to render
        "text" => pub text: String,
    }

    /// Selectable slash-command subcommand option with name, description, and optional group label.
    pub struct SlashCommandSelectSubcommandOption {
        /// Human-readable description of the subcommand
        "description" => pub description: String,
        /// Optional group label for organizing options
        "group" if is_none => pub group: Option<String>,
        /// Subcommand name to invoke
        "name" => pub name: String,
    }

    /// Slash-command invocation result asking the client to present subcommand options for a parent command.
    pub struct SlashCommandSelectSubcommandResult {
        /// Parent command name that requires subcommand selection
        "command" => pub command: String,
        /// Select subcommand result discriminator
        "kind" => pub kind: SlashCommandSelectSubcommandResultKind,
        /// Available subcommand options for the client to present
        "options" => pub options: Vec<SlashCommandSelectSubcommandOption>,
        /// True when the invocation mutated user runtime settings; consumers caching settings should refresh
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
        /// Human-readable title for the selection UI
        "title" => pub title: String,
    }

    pub struct SlashCommandModelPickerDialog {
        /// Discriminator for a model-picker dialog.
        "kind" => pub kind: SlashCommandModelPickerDialogKind,
        /// Model that should be enabled before it can be selected.
        "modelToEnable" if is_none => pub model_to_enable: Option<String>,
        /// Settings scope the picker should modify.
        "scope" if is_none => pub scope: Option<String>,
        /// Model-selection target represented by the picker.
        "target" if is_none => pub target: Option<String>,
    }

    pub struct SlashCommandShowDialogResult {
        /// Dialog the host should display.
        "dialog" => pub dialog: SlashCommandModelPickerDialog,
        /// Discriminator for a show-dialog result.
        "kind" => pub kind: SlashCommandShowDialogResultKind,
        /// Whether command execution changed persisted runtime settings.
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
    }

    pub struct SlashCommandSetModelResult {
        /// Auto routing profile selected by the command, when the model is Auto.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// Discriminator for a set-model result.
        "kind" => pub kind: SlashCommandSetModelResultKind,
        /// Model selected by the command.
        "model" => pub model: String,
        /// Reasoning effort selected for the model.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Repository settings scope modified by the command.
        "repoScope" if is_none => pub repo_scope: Option<String>,
        /// User-settings snapshot to restore if the host cancels the model switch.
        "revertOnCancel" if is_none => pub revert_on_cancel: Option<serde_json::Value>,
        /// Whether command execution changed persisted runtime settings.
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
        /// Settings scope modified by the command.
        "scope" if is_none => pub scope: Option<String>,
        /// User-facing warning produced while selecting the model.
        "warning" if is_none => pub warning: Option<String>,
    }

    pub struct SlashCommandSetPlanModelResult {
        /// Discriminator for a set-plan-model result.
        "kind" => pub kind: SlashCommandSetPlanModelResultKind,
        /// User-facing confirmation message for the plan-model selection.
        "message" => pub message: String,
        /// Dedicated model selected for plan mode.
        "planModel" if is_none => pub plan_model: Option<String>,
        /// Whether command execution changed persisted runtime settings.
        "runtimeSettingsChanged" if is_none => pub runtime_settings_changed: Option<bool>,
    }

    /// Feature override key/value pairs to attach to subsequent telemetry events from this session.
    pub struct TelemetrySetFeatureOverridesRequest {
        /// Override key/value pairs to attach to subsequent telemetry events from this session. Replaces any previously-set overrides.
        "features" => pub features: HashMap<String, String>,
    }

    /// Selectable option for a UI elicitation multi-select array item, with submitted value and display label.
    pub struct UIElicitationArrayAnyOfFieldItemsAnyOf {
        /// Value submitted when this option is selected.
        "const" => pub r#const: String,
        /// Display label for this option.
        "title" => pub title: String,
    }

    /// Schema applied to each item in the array.
    pub struct UIElicitationArrayAnyOfFieldItems {
        /// Selectable options, each with a value and a display label.
        "anyOf" => pub any_of: Vec<UIElicitationArrayAnyOfFieldItemsAnyOf>,
    }

    /// Multi-select string field where each option pairs a value with a display label.
    pub struct UIElicitationArrayAnyOfField {
        /// Default values selected when the form is first shown.
        "default" if is_none => pub default: Option<Vec<String>>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Schema applied to each item in the array.
        "items" => pub items: UIElicitationArrayAnyOfFieldItems,
        /// Maximum number of items the user may select.
        "maxItems" if is_none => pub max_items: Option<i64>,
        /// Minimum number of items the user must select.
        "minItems" if is_none => pub min_items: Option<i64>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Type discriminator. Always "array".
        "type" => pub r#type: UIElicitationArrayAnyOfFieldType,
    }

    /// Schema applied to each item in the array.
    pub struct UIElicitationArrayEnumFieldItems {
        /// Allowed string values for each selected item.
        "enum" => pub r#enum: Vec<String>,
        /// Type discriminator. Always "string".
        "type" => pub r#type: UIElicitationArrayEnumFieldItemsType,
    }

    /// Multi-select string field whose allowed values are defined inline.
    pub struct UIElicitationArrayEnumField {
        /// Default values selected when the form is first shown.
        "default" if is_none => pub default: Option<Vec<String>>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Schema applied to each item in the array.
        "items" => pub items: UIElicitationArrayEnumFieldItems,
        /// Maximum number of items the user may select.
        "maxItems" if is_none => pub max_items: Option<i64>,
        /// Minimum number of items the user must select.
        "minItems" if is_none => pub min_items: Option<i64>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Type discriminator. Always "array".
        "type" => pub r#type: UIElicitationArrayEnumFieldType,
    }

    /// JSON Schema describing the form fields to present to the user
    pub struct UIElicitationSchema {
        /// Form field definitions, keyed by field name
        "properties" => pub properties: HashMap<String, serde_json::Value>,
        /// List of required field names
        "required" if is_none => pub required: Option<Vec<String>>,
        /// Schema type indicator (always 'object')
        "type" => pub r#type: UIElicitationSchemaType,
    }

    /// Prompt message and JSON schema describing the form fields to elicit from the user.
    pub struct UIElicitationRequest {
        /// MCP request metadata.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Message describing what information is needed from the user
        "message" => pub message: String,
        /// Elicitation mode. Omitted and form are equivalent for structured elicitation.
        "mode" if is_none => pub mode: Option<McpElicitationFormMode>,
        /// JSON Schema describing the form fields to present to the user
        "requestedSchema" => pub requested_schema: UIElicitationSchema,
        /// MCP task metadata.
        "task" if is_none => pub task: Option<McpTaskMetadata>,
    }

    /// The elicitation response (accept with form values, decline, or cancel)
    pub struct UIElicitationResponse {
        /// MCP response metadata.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// The user's response: accept (submitted), decline (rejected), or cancel (dismissed)
        "action" => pub action: UIElicitationResponseAction,
        /// The form values submitted by the user (present when action is 'accept')
        "content" if is_none => pub content: Option<HashMap<String, serde_json::Value>>,
    }

    /// Indicates whether the elicitation response was accepted; false if it was already resolved by another client.
    pub struct UIElicitationResult {
        /// Whether the response was accepted. False if the request was already resolved by another client.
        "success" => pub success: bool,
    }

    /// Boolean field rendered as a yes/no toggle.
    pub struct UIElicitationSchemaPropertyBoolean {
        /// Default value selected when the form is first shown.
        "default" if is_none => pub default: Option<bool>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Type discriminator. Always "boolean".
        "type" => pub r#type: UIElicitationSchemaPropertyBooleanType,
    }

    /// Numeric field accepting either a number or an integer.
    pub struct UIElicitationSchemaPropertyNumber {
        /// Default value populated in the input when the form is first shown.
        "default" if is_none => pub default: Option<f64>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Maximum allowed value (inclusive).
        "maximum" if is_none => pub maximum: Option<f64>,
        /// Minimum allowed value (inclusive).
        "minimum" if is_none => pub minimum: Option<f64>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Numeric type accepted by the field.
        "type" => pub r#type: UIElicitationSchemaPropertyNumberType,
    }

    /// Free-text string field with optional length and format constraints.
    pub struct UIElicitationSchemaPropertyString {
        /// Default value populated in the input when the form is first shown.
        "default" if is_none => pub default: Option<String>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Optional format hint that constrains the accepted input.
        "format" if is_none => pub format: Option<UIElicitationSchemaPropertyStringFormat>,
        /// Maximum number of characters allowed.
        "maxLength" if is_none => pub max_length: Option<i64>,
        /// Minimum number of characters required.
        "minLength" if is_none => pub min_length: Option<i64>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Type discriminator. Always "string".
        "type" => pub r#type: UIElicitationSchemaPropertyStringType,
    }

    /// Single-select string field whose allowed values are defined inline.
    pub struct UIElicitationStringEnumField {
        /// Default value selected when the form is first shown.
        "default" if is_none => pub default: Option<String>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Allowed string values.
        "enum" => pub r#enum: Vec<String>,
        /// Optional display labels for each enum value, in the same order as `enum`.
        "enumNames" if is_none => pub enum_names: Option<Vec<String>>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Type discriminator. Always "string".
        "type" => pub r#type: UIElicitationStringEnumFieldType,
    }

    /// Selectable option for a UI elicitation single-select string field, with submitted value and display label.
    pub struct UIElicitationStringOneOfFieldOneOf {
        /// Value submitted when this option is selected.
        "const" => pub r#const: String,
        /// Display label for this option.
        "title" => pub title: String,
    }

    /// Single-select string field where each option pairs a value with a display label.
    pub struct UIElicitationStringOneOfField {
        /// Default value selected when the form is first shown.
        "default" if is_none => pub default: Option<String>,
        /// Help text describing the field.
        "description" if is_none => pub description: Option<String>,
        /// Selectable options, each with a value and a display label.
        "oneOf" => pub one_of: Vec<UIElicitationStringOneOfFieldOneOf>,
        /// Human-readable label for the field.
        "title" if is_none => pub title: Option<String>,
        /// Type discriminator. Always "string".
        "type" => pub r#type: UIElicitationStringOneOfFieldType,
    }

    /// Transient question to answer without adding it to conversation history.
    pub struct UIEphemeralQueryRequest {
        /// In-process `AbortSignal` forwarded to the model client to cancel an in-flight request. Internal and excluded from the public SDK surface.
        #[doc(hidden)]
        "abortSignal" if is_none => pub(crate) abort_signal: Option<serde_json::Value>,
        /// In-process streaming callback `(text) => void` invoked with each token as the model emits it. Internal and excluded from the public SDK surface.
        #[doc(hidden)]
        "onChunk" if is_none => pub(crate) on_chunk: Option<serde_json::Value>,
        /// Question to answer from the current conversation context.
        "question" => pub question: String,
    }

    /// Completed transient query. Ordered chunks and the terminal outcome are also delivered through `ui.ephemeral_query` session events while it runs.
    pub struct UIEphemeralQueryResult {
        /// Answer returned by the model
        "answer" => pub answer: String,
    }

    /// User response for a pending exit-plan-mode request, with approval state, selected action, auto-approve flag, and feedback.
    pub struct UIExitPlanModeResponse {
        /// Whether the plan was approved.
        "approved" => pub approved: bool,
        /// Whether subsequent edits should be auto-approved without confirmation.
        "autoApproveEdits" if is_none => pub auto_approve_edits: Option<bool>,
        /// When true, the agent is instructed to end its turn without starting implementation so the client can restore the session model and auto-submit a fresh implementation turn on it. Set only when a distinct plan configuration (a different model, reasoning effort, or context tier) actually ran the planning turn.
        "deferImplementation" if is_none => pub defer_implementation: Option<bool>,
        /// Feedback from the user when they declined the plan or requested changes.
        "feedback" if is_none => pub feedback: Option<String>,
        /// The action the user selected. Defaults to 'autopilot' when autoApproveEdits is true, otherwise 'interactive'.
        "selectedAction" if is_none => pub selected_action: Option<UIExitPlanModeAction>,
    }

    /// Rate one live Fusion feedback request. Invalid, unknown, and duplicate submissions return RPC errors.
    pub struct UIFusionFeedbackRequest {
        /// Optional nonempty written detail, accepted only with a negative rating.
        "detail" if is_none => pub detail: Option<String>,
        /// Runtime-owned identity from the session's live feedback request.
        "requestId" => pub request_id: RequestId,
        /// Positive or negative rating; ignoring the invitation is not a response.
        "response" => pub response: FusionFeedbackResponse,
    }

    /// Request ID of a pending `auto_mode_switch.requested` event and the user's response.
    pub struct UIHandlePendingAutoModeSwitchRequest {
        /// The unique request ID from the auto_mode_switch.requested event
        "requestId" => pub request_id: RequestId,
        /// User's choice for auto-mode switching: yes (allow this turn), yes_always (allow + persist as setting), or no (decline).
        "response" => pub response: UIAutoModeSwitchResponse,
    }

    /// Pending elicitation request ID and the user's response (accept/decline/cancel + form values).
    pub struct UIHandlePendingElicitationRequest {
        /// Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers.
        "decisionContext" if is_none => pub decision_context: Option<PermissionDecisionContext>,
        /// The unique request ID from the elicitation.requested event
        "requestId" => pub request_id: RequestId,
        /// The elicitation response (accept with form values, decline, or cancel)
        "result" => pub result: UIElicitationResponse,
    }

    /// Request ID of a pending `exit_plan_mode.requested` event and the user's response.
    pub struct UIHandlePendingExitPlanModeRequest {
        /// Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers.
        "decisionContext" if is_none => pub decision_context: Option<PermissionDecisionContext>,
        /// The unique request ID from the exit_plan_mode.requested event
        "requestId" => pub request_id: RequestId,
        /// User response for a pending exit-plan-mode request, with approval state, selected action, auto-approve flag, and feedback.
        "response" => pub response: UIExitPlanModeResponse,
    }

    /// Indicates whether the pending UI request was resolved by this call.
    pub struct UIHandlePendingResult {
        /// True if the request was still pending and was resolved by this call. False if the request ID was unknown, already resolved by another client (e.g. GitHub), expired, or otherwise no longer pending.
        "success" => pub success: bool,
    }

    /// Request ID of a pending `sampling.requested` event and an optional sampling result payload (omit to reject).
    pub struct UIHandlePendingSamplingRequest {
        /// The unique request ID from the sampling.requested event
        "requestId" => pub request_id: RequestId,
        /// Optional sampling result payload. Omit to reject/cancel the sampling request without providing a result.
        "response" if is_none => pub response: Option<UIHandlePendingSamplingResponse>,
    }

    /// The user's selected action for an exhausted session limit.
    pub struct UISessionLimitsExhaustedResponse {
        /// Action selected by the user.
        "action" => pub action: UISessionLimitsExhaustedResponseAction,
        /// AI Credits to add to the current max when action is 'add'.
        "additionalAiCredits" if is_none => pub additional_ai_credits: Option<f64>,
        /// New absolute max AI Credits when action is 'set'.
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
    }

    /// Request ID of a pending `session_limits_exhausted.requested` event and the user's selected limit action.
    pub struct UIHandlePendingSessionLimitsExhaustedRequest {
        /// The unique request ID from the session_limits_exhausted.requested event
        "requestId" => pub request_id: RequestId,
        /// The selected session-limit action.
        "response" => pub response: UISessionLimitsExhaustedResponse,
    }

    /// User response for a pending user-input request, with answer text and whether it was typed freeform.
    pub struct UIUserInputResponse {
        /// The user's answer text
        "answer" => pub answer: String,
        /// True if the user typed a freeform response, false if they selected a presented choice. Used by telemetry to differentiate between free text input and choice selection.
        "wasFreeform" => pub was_freeform: bool,
    }

    /// Request ID of a pending `user_input.requested` event and the user's response.
    pub struct UIHandlePendingUserInputRequest {
        /// Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers.
        "decisionContext" if is_none => pub decision_context: Option<PermissionDecisionContext>,
        /// The unique request ID from the user_input.requested event
        "requestId" => pub request_id: RequestId,
        /// User response for a pending user-input request, with answer text and whether it was typed freeform.
        "response" => pub response: UIUserInputResponse,
    }

    /// Optional recovery-aware enrollment for an in-process Auto-switch handler.
    pub struct UIRegisterDirectAutoModeSwitchHandlerRequest {
        /// Opt into active-request Auto recovery before starting a turn. Attach the handler separately, show the failure reason, and return the user's choice for the originating live session. Require a positive acknowledgment in the registration result. Dismiss offers on auto_mode_recovery_consent.completed and on session resume or disconnect. Omitted or false preserves legacy rate-limit switching.
        "autoModeRecovery" if is_none => pub auto_mode_recovery: Option<bool>,
    }

    /// Registers an in-process Auto-switch responder and suppresses server-bridge dispatch to avoid competing responders for the same requestId. When requested, also enrolls the responder for active-request Auto recovery and acknowledges support. Attach the actual listener separately through standard event subscriptions before starting a turn, and release the handle when the responder is removed.
    pub struct UIRegisterDirectAutoModeSwitchHandlerResult {
        /// Positive acknowledgment of recovery-aware enrollment. Absence on an older runtime means recovery is unsupported.
        "autoModeRecovery" if is_none => pub auto_mode_recovery: Option<bool>,
        /// Opaque handle representing the registration. Pass this same handle to `unregisterDirectAutoModeSwitchHandler` when the in-process handler is no longer active. Multiple registrations are reference-counted; the server bridge will only dispatch auto-mode-switch requests when no handles are active.
        "handle" => pub handle: String,
    }

    /// Current transient prompts and native service state for an attached conversation view.
    pub struct UISnapshot {
        /// Whether the main agent turn is active.
        "agentTurnActive" => pub agent_turn_active: bool,
        /// Whether a turn, queue reservation, resume continuation, or native send is active.
        "hasActiveResumeWork" if is_none => pub has_active_resume_work: Option<bool>,
        /// Whether the current hook generation has repository hooks left to load.
        "hasPendingRepoHooks" if is_none => pub has_pending_repo_hooks: Option<bool>,
        /// Number of services that have not completed initialization.
        "initializingServiceCount" => pub initializing_service_count: i64,
        /// Whether this session enables experimental CLI behavior.
        "isExperimentalMode" if is_none => pub is_experimental_mode: Option<bool>,
        /// Whether the session's current telemetry pipeline accepts events.
        "isSessionTelemetryEnabled" if is_none => pub is_session_telemetry_enabled: Option<bool>,
        /// Canonical identifying state and retained workspace metadata without a disk read. Older runtimes can omit it.
        "metadata" if is_none => pub metadata: Option<SessionMetadataSnapshotDetails>,
        /// Unanswered elicitation requests, including their source and runtime request IDs.
        "pendingElicitationRequests" => pub pending_elicitation_requests: Vec<UIPendingElicitation>,
        /// Unanswered plan-approval requests, including their runtime request IDs.
        "pendingExitPlanModeRequests" => pub pending_exit_plan_mode_requests: Vec<UIPendingPlanApproval>,
        /// Unanswered user-input requests, including their runtime request IDs.
        "pendingUserInputRequests" => pub pending_user_input_requests: Vec<UIPendingUserInput>,
        /// Runtime-owned plugin discovery and trust policy, or null when absent.
        "pluginActivationPolicy" if is_none => pub plugin_activation_policy: Option<UIPluginActivationPolicy>,
        /// Current effective plugin activation, or null before activation resolves.
        "pluginActivationSnapshot" if is_none => pub plugin_activation_snapshot: Option<UIPluginActivationSnapshot>,
        /// Durable event counts by type for the primary agent, excluding subagent events.
        "primaryEventCounts" if is_none => pub primary_event_counts: Option<HashMap<String, i64>>,
        /// Whether the session currently processes queued or active messages.
        "processing" => pub processing: bool,
        /// Long-lived services and their current status, progress, and display logs.
        "serviceTasks" => pub service_tasks: Vec<UIServiceTask>,
        /// Background agents managed by the session's sidekick registry.
        "sidekickBackgroundTasks" => pub sidekick_background_tasks: Vec<UIBackgroundAgentTask>,
        /// Startup prompts from the runtime-owned hook configuration.
        "startupPrompts" => pub startup_prompts: Vec<String>,
        /// Whether the session supports interactive MCP Apps.
        "supportsMcpApps" => pub supports_mcp_apps: bool,
        /// Canonical working-directory revision for this live session.
        "workingDirectoryRevision" if is_none => pub working_directory_revision: Option<i64>,
    }

    /// Add written detail once to an already accepted negative Fusion rating.
    pub struct UISubmitFusionFeedbackDetailRequest {
        /// Nonempty user-authored detail, accepted only once.
        "detail" => pub detail: String,
        /// Runtime-owned identity of the negatively rated request in this session.
        "requestId" => pub request_id: RequestId,
    }

    /// Identifies one runtime-owned native action for an in-process SDK UI dispatcher.
    pub struct UiThreadRunRequest {
        /// Opaque, one-shot action identifier scoped to the receiving native connection. Execute only through the synchronous native UI-action entry point.
        "actionId" => pub action_id: i64,
    }

    /// Opaque handle previously returned by `registerDirectAutoModeSwitchHandler` to release.
    pub struct UIUnregisterDirectAutoModeSwitchHandlerRequest {
        /// Handle previously returned by `registerDirectAutoModeSwitchHandler`
        "handle" => pub handle: String,
    }

    /// Indicates whether the handle was active and the registration count was decremented.
    pub struct UIUnregisterDirectAutoModeSwitchHandlerResult {
        /// True if the handle was active and decremented the counter; false if the handle was unknown.
        "unregistered" => pub unregistered: bool,
    }

    /// Subagent settings to apply to the current session
    pub struct UpdateSubagentSettingsRequest {
        /// Subagent settings to apply, or null to clear the live session override
        "subagents" => pub subagents: Option<SubagentSettingsConfig>,
    }

    /// Internal absolute code-change totals reported by the owning host.
    pub(crate) struct UsageSetCodeChangesRequest {
        /// Absolute changed-file count; omission preserves the previous count.
        "filesCount" if is_none => pub files_count: Option<f64>,
        /// Absolute added-line total, replacing the previous reading.
        "linesAdded" => pub lines_added: f64,
        /// Absolute removed-line total, replacing the previous reading.
        "linesRemoved" => pub lines_removed: f64,
    }

    /// Utility generation outcome under the session's model and credential policy.
    pub(crate) struct UtilityPromptResult {
        /// Whether generation produced a value.
        #[doc(hidden)]
        "kind" => pub(crate) kind: UtilityPromptResultKind,
        /// User-facing explanation, when the requested operation needs one.
        "message" if is_none => pub message: Option<String>,
        /// Generated value, or absent when the utility model is unavailable.
        "value" if is_none => pub value: Option<String>,
    }

    /// Current sharing status and shareable GitHub URL for a session.
    pub struct VisibilityGetResult {
        /// Shareable GitHub URL for the session. Present when the session is synced and the URL can be resolved.
        "shareUrl" if is_none => pub share_url: Option<String>,
        /// Current sharing status. Absent when the session is not synced or the status could not be retrieved (e.g. the user is not authenticated).
        "status" if is_none => pub status: Option<SessionVisibilityStatus>,
        /// Whether the session has been synced to Mission Control (i.e. has a GitHub task). When false, the session cannot be shared and `status`/`shareUrl` are absent.
        "synced" => pub synced: bool,
    }

    /// Desired sharing status for the session.
    pub struct VisibilitySetRequest {
        /// Sharing status to apply. "repo" makes the session visible to repository readers; "unshared" restricts it to the creator and collaborators.
        "status" => pub status: SessionVisibilityStatus,
    }

    /// Effective sharing status and shareable GitHub URL after updating session visibility.
    pub struct VisibilitySetResult {
        /// Shareable GitHub URL for the session. Present when the session is synced and the URL can be resolved.
        "shareUrl" if is_none => pub share_url: Option<String>,
        /// Effective sharing status after the update. May differ from the requested status for task types that are already visible to repository readers by default. Absent when the update could not be applied (e.g. the session is not synced or the user is not authenticated).
        "status" if is_none => pub status: Option<SessionVisibilityStatus>,
        /// Whether the session has been synced to Mission Control (i.e. has a GitHub task). When false, the visibility change could not be applied and `status`/`shareUrl` are absent.
        "synced" => pub synced: bool,
    }

    /// Explicit GitHub-account approvals for MCP servers supplied by the runtime owner.
    pub(crate) struct HostPrepareMcpGitHubAuthRequest {
        /// Unprepared explicit MCP server configuration, serialized as JSON.
        "additionalConfigJson" => pub additional_config_json: String,
        /// Explicit server-name and approved-origin pairs from the application.
        "specifications" => pub specifications: Vec<String>,
    }

    /// Remaining MCP configuration after the canonical runtime records GitHub-account approvals.
    pub(crate) struct HostPrepareMcpGitHubAuthResult {
        /// Explicit MCP configuration after approved servers move into native grant storage.
        "additionalConfigJson" => pub additional_config_json: String,
    }

    /// Request ID of a pending `user_input.requested` event and the user's response.
    pub struct UIHandlePendingUserInputWithImagesRequest {
        /// Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers.
        "decisionContext" if is_none => pub decision_context: Option<PermissionDecisionContext>,
        /// The unique request ID from the user_input.requested event
        "requestId" => pub request_id: RequestId,
        "response" => pub response: UIUserInputResponseWithImages,
    }

    /// Identifies a file logger owned by the originating SDK connection generation.
    pub struct LoggingFileOpenResult {
        /// Opaque identifier returned by logging.file.open.
        "logId" => pub log_id: String,
    }

    /// The AHP companion log of an owned process log.
    pub(crate) struct LoggingFileAhpPathResult {
        /// The companion file, once its writer has created it. Absent before then and after close.
        "path" if is_none => pub path: Option<String>,
    }

    /// Agents discovered across user, project, plugin, and remote sources.
    pub struct AgentsDiscoverResult {
        /// All discovered agents across all sources
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// A typed request to the original host's retained persistence resources.
    pub(crate) struct PersistenceBarrierParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Resource barrier to await.
        "phase" => pub phase: SessionPersistenceBarrierPhase,
        /// Runtime-assigned identity for this flush, independent of concurrent flushes.
        "operationId" => pub operation_id: String,
        /// Whether the original writer must persist an otherwise empty session.
        "force" => pub force: bool,
        /// Native flush failure, combined with retained callback failures at completion.
        "nativeFailure" if is_none => pub native_failure: Option<String>,
    }
}

wire_struct! {
    /// The result of one host-owned ACP telemetry step.
    pub struct AcpTelemetryReply {
        /// Whether apply bound the captured credentials.
        "applied" if is_none => pub applied: Option<bool>,
        /// The reservation produced by prepare.
        "preparationId" if is_none => pub preparation_id: Option<String>,
        /// The captured managed sandbox policy.
        "sandboxFloor" if is_none => pub sandbox_floor: Option<serde_json::Value>,
        /// Whether the host cannot use its saved sandbox setting.
        "sandboxHostUnsupported" if is_none => pub sandbox_host_unsupported: Option<bool>,
        /// The captured account selection.
        "selectionId" if is_none => pub selection_id: Option<String>,
    }

    /// One host-owned step in the ACP telemetry transaction.
    pub struct AcpTelemetryRequest {
        /// The transaction step.
        "action" => pub action: AcpTelemetryAction,
        /// The reservation produced by the prepare step.
        "preparationId" if is_none => pub preparation_id: Option<String>,
        /// The session admitted by this transaction.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// The new file exists.
    pub struct AgentsCreateFileResultSuccess {
        /// The created file path.
        "filePath" => pub file_path: String,
        /// Agent file creation outcome.
        "kind" => pub kind: AgentsCreateFileResultSuccessKind,
    }

    /// Creation failed without replacing an existing agent.
    pub struct AgentsCreateFileResultError {
        /// Agent file creation outcome.
        "kind" => pub kind: AgentsCreateFileResultErrorKind,
        /// The error message to show to the author.
        "message" => pub message: String,
    }

    /// Parsing and MCP configuration materialization succeeded.
    pub(crate) struct AgentsParseMarkdownResultSuccess {
        /// The authored values with parser defaults applied.
        #[doc(hidden)]
        "agent" => pub(crate) agent: ParsedAgentMarkdown,
        /// Agent Markdown validation outcome.
        "kind" => pub kind: AgentsParseMarkdownResultSuccessKind,
        /// Warnings for ignored or unsupported fields, in parser order.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Parsing or MCP configuration materialization failed.
    pub(crate) struct AgentsParseMarkdownResultError {
        /// Agent Markdown validation outcome.
        "kind" => pub kind: AgentsParseMarkdownResultErrorKind,
        /// The complete error message, including all validation issues.
        "message" => pub message: String,
        /// Empty on failure, matching the parser's legacy result.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Connect directly to an AHP WebSocket endpoint.
    pub struct AhpConnectionTransportDirect {
        /// Permit this endpoint to receive the original owner's GitHub credential. Defaults to false.
        "authenticateWithGitHub" if is_none => pub authenticate_with_git_hub: Option<bool>,
        /// Outgoing AHP transport discriminator.
        "kind" => pub kind: AhpConnectionTransportDirectKind,
        /// WebSocket URL of the AHP endpoint.
        "url" => pub url: String,
    }

    /// Ask Mission Control to allocate the connection.
    pub struct AhpConnectionTransportMissionControl {
        /// Mission Control service URL. Defaults to the original owner's COPILOT_MC_BASE_URL or GitHub API URL.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Target environment identifier.
        "environmentId" => pub environment_id: String,
        /// Saved GitHub.com account to use for this connection's reauthorization retry.
        "gitHubAccountId" if is_none => pub git_hub_account_id: Option<String>,
        /// Outgoing AHP transport discriminator.
        "kind" => pub kind: AhpConnectionTransportMissionControlKind,
        /// Mission Control reported this as a multiplayer participant lane.
        "multiplayer" if is_none => pub multiplayer: Option<bool>,
        /// Mission Control session a participant is joining.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// A complete connection snapshot.
    pub struct AhpConnectionEventState {
        /// Outgoing AHP event discriminator.
        "kind" => pub kind: AhpConnectionEventStateKind,
        /// Serialized relay state, ordered by its revision field.
        "stateJson" => pub state_json: String,
    }

    /// A projected action from an acquired session subscription.
    pub struct AhpConnectionEventProjected {
        /// Serialized projected action.
        "dispatchJson" => pub dispatch_json: String,
        /// Outgoing AHP event discriminator.
        "kind" => pub kind: AhpConnectionEventProjectedKind,
        /// Original AHP session URI.
        "sessionUri" => pub session_uri: String,
    }

    /// Public, persistence-independent projection of an autopilot objective.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `AutopilotObjectiveState` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct AutopilotObjectiveStateDetails {
        /// Optional summary recorded when the objective completed.
        "completionSummary" if is_none => pub completion_summary: Option<String>,
        /// UTC timestamp when this objective was created, retained across resumes.
        "createdAt" if is_none => pub created_at: Option<String>,
        /// Exact lifetime AI-credit consumption in non-negative integer nano-AIU, encoded as a decimal string.
        "creditCountNanoAiu" => pub credit_count_nano_aiu: String,
        /// Current per-window consumption and optional cap, when a credit-tracking window is present.
        "creditLimit" if is_none => pub credit_limit: Option<AutopilotObjectiveCreditLimit>,
        /// Session-local objective identifier.
        "id" => pub id: i64,
        /// User-provided objective text.
        "objective" => pub objective: String,
        /// Optional reason the objective is paused.
        "pauseReason" if is_none => pub pause_reason: Option<String>,
        /// Number of times this objective resumed, identifying its current credit window.
        "resumeCount" if is_none => pub resume_count: Option<i64>,
        /// Current normalized lifecycle status.
        "status" => pub status: AutopilotObjectiveStatus,
        /// Number of objective turns started.
        "turnCount" => pub turn_count: i64,
    }

    pub struct CafeMetricsResolveAdmissionRequestSuccess {
        "kind" => pub kind: CafeMetricsResolveAdmissionRequestSuccessKind,
        /// Finite non-negative lookup duration in milliseconds.
        "lookupDurationMs" => pub lookup_duration_ms: f64,
        /// Release metadata from the lookup shared with auto-update.
        #[doc(hidden)]
        "releases" => pub(crate) releases: Vec<CafeMetricsRelease>,
    }

    pub struct CafeMetricsResolveAdmissionRequestFailed {
        "kind" => pub kind: CafeMetricsResolveAdmissionRequestFailedKind,
        /// Finite non-negative lookup duration in milliseconds.
        "lookupDurationMs" => pub lookup_duration_ms: f64,
    }

    pub struct CafeMetricsResolveAdmissionResultApplied {
        "kind" => pub kind: CafeMetricsResolveAdmissionResultAppliedKind,
    }

    pub struct CafeMetricsResolveAdmissionResultNotStarted {
        "kind" => pub kind: CafeMetricsResolveAdmissionResultNotStartedKind,
    }

    pub struct CafeMetricsResolveAdmissionResultAlreadyResolved {
        "kind" => pub kind: CafeMetricsResolveAdmissionResultAlreadyResolvedKind,
    }

    pub struct CafeMetricsResolveAdmissionResultShutdown {
        "kind" => pub kind: CafeMetricsResolveAdmissionResultShutdownKind,
    }

    /// The reference pins an Agent Plugin. Apply the plan with plugins.applyInstall.
    pub struct CatalogReferenceInstallationOutcomePluginInstallPlanned {
        /// Reference planning outcome discriminator naming the planned kind.
        "kind" => pub kind: CatalogReferenceInstallationOutcomePluginInstallPlannedKind,
        /// Prepared Agent Plugin install plan.
        "plan" => pub plan: PluginInstallPlan,
    }

    /// Nothing was planned.
    pub struct CatalogReferenceInstallationOutcomeRefused {
        /// Reference planning outcome discriminator naming the planned kind.
        "kind" => pub kind: CatalogReferenceInstallationOutcomeRefusedKind,
        /// Bounded refusal reason.
        "reason" => pub reason: CatalogReferenceInstallationFailureReason,
        /// Whole seconds GitHub asked the caller to wait, present only with source-rate-limited.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i64>,
    }

    pub struct DebugCollectLogsDestinationArchive {
        /// Destination variant discriminator.
        "kind" => pub kind: DebugCollectLogsDestinationArchiveKind,
        /// When true, create the archive atomically without overwriting an existing file by appending ` (N)` before the extension as needed. Defaults to false.
        "noOverwrite" if is_none => pub no_overwrite: Option<bool>,
        /// Absolute or server-relative path for the .tgz archive to create.
        "outputPath" => pub output_path: String,
    }

    pub struct DebugCollectLogsDestinationDirectory {
        /// Destination variant discriminator.
        "kind" => pub kind: DebugCollectLogsDestinationDirectoryKind,
        /// Directory where files should be staged. The directory is created if needed.
        "outputDirectory" => pub output_directory: String,
    }

    /// Answer to a boolean question.
    pub struct DecisionAnswerBoolean {
        /// Answered question kind discriminator.
        "kind" => pub kind: DecisionAnswerBooleanKind,
        /// Name of the question this answers.
        "name" => pub name: String,
        /// Probability, from 0 to 1, that the answer is yes.
        "probability" => pub probability: f64,
    }

    /// Answer to a choice question.
    pub struct DecisionAnswerChoice {
        /// How peaked the distribution is: `(p_max - 1/n) / (1 - 1/n)`. Not a probability of being correct.
        "confidence" => pub confidence: f64,
        /// Answered question kind discriminator.
        "kind" => pub kind: DecisionAnswerChoiceKind,
        /// Name of the question this answers.
        "name" => pub name: String,
        /// Probability of every option, in request order, summing to 1.
        "probabilities" => pub probabilities: Vec<DecisionOptionProbability>,
        /// True when another option has exactly the same probability as `value`. Check this, not only `confidence`.
        "tied" => pub tied: bool,
        /// Value of the most probable option. On a tie, the tied option listed first.
        "value" => pub value: String,
        /// The backend's own confidence, which may use a different formula. Diagnostic only.
        "vendorConfidence" if is_none => pub vendor_confidence: Option<f64>,
    }

    /// Answer to a score question.
    pub struct DecisionAnswerScore {
        /// How peaked the distribution is: `(p_max - 1/n) / (1 - 1/n)`. Not a probability of being correct.
        "confidence" => pub confidence: f64,
        /// Answered question kind discriminator.
        "kind" => pub kind: DecisionAnswerScoreKind,
        /// Label of the most probable level. On a tie, the lower level.
        "level" => pub level: String,
        /// Name of the question this answers.
        "name" => pub name: String,
        /// Probability of every level, from lowest to highest, summing to 1.
        "probabilities" => pub probabilities: Vec<DecisionLevelProbability>,
        /// Expected level position: the sum of each level's zero-based position times its probability.
        "score" => pub score: f64,
        /// True when another level has exactly the same probability as `level`. Check this, not only `confidence`.
        "tied" => pub tied: bool,
        /// The backend's own confidence, which may use a different formula. Diagnostic only.
        "vendorConfidence" if is_none => pub vendor_confidence: Option<f64>,
    }

    /// The model declined to answer this question. Other answers in the request are unaffected.
    pub struct DecisionAnswerRefused {
        /// Answered question kind discriminator.
        "kind" => pub kind: DecisionAnswerRefusedKind,
        /// Name of the question that was refused.
        "name" => pub name: String,
    }

    /// Plain-text context.
    pub struct DecisionContextText {
        /// Context format discriminator.
        "kind" => pub kind: DecisionContextTextKind,
        /// The text the questions are about.
        "text" => pub text: String,
    }

    /// Structured context: a JSON object or an array of objects.
    pub struct DecisionContextJson {
        /// Context format discriminator.
        "kind" => pub kind: DecisionContextJsonKind,
        /// A JSON object, or an array of JSON objects. Other JSON values are rejected with `invalidRequest`.
        "value" => pub value: serde_json::Value,
    }

    /// A yes/no question, answered with the probability that the answer is yes.
    pub struct DecisionQuestionBoolean {
        /// The yes/no question.
        "instructions" => pub instructions: String,
        /// Question kind discriminator.
        "kind" => pub kind: DecisionQuestionBooleanKind,
        /// Caller-chosen name, unique within the request, that identifies this question's answer. Never sent to the model.
        "name" => pub name: String,
        /// Optional description of when the answer is no.
        "whenFalse" if is_none => pub when_false: Option<String>,
        /// Optional description of when the answer is yes.
        "whenTrue" if is_none => pub when_true: Option<String>,
    }

    /// A pick-one question, answered with one of the supplied options. The model always picks one; ask a separate boolean question when none may fit.
    pub struct DecisionQuestionChoice {
        /// The question whose answer is one of `options`.
        "instructions" => pub instructions: String,
        /// Question kind discriminator.
        "kind" => pub kind: DecisionQuestionChoiceKind,
        /// Caller-chosen name, unique within the request, that identifies this question's answer. Never sent to the model.
        "name" => pub name: String,
        /// Candidate answers. Values must be unique identifiers; the model reads value and any description.
        "options" => pub options: Vec<DecisionOption>,
    }

    /// A rating question, answered on the supplied ordered scale.
    pub struct DecisionQuestionScore {
        /// The question whose answer is a rating on `levels`.
        "instructions" => pub instructions: String,
        /// Question kind discriminator.
        "kind" => pub kind: DecisionQuestionScoreKind,
        /// Scale levels from lowest to highest. A level's zero-based position is its numeric value.
        "levels" => pub levels: Vec<DecisionLevel>,
        /// Caller-chosen name, unique within the request, that identifies this question's answer. Never sent to the model.
        "name" => pub name: String,
    }

    /// The delegate rejected the request with a structured protocol error.
    pub struct EmbedderAgentRegistrySpawnResultResponse {
        /// Original JSON-RPC error code.
        "code" => pub code: i64,
        /// Original structured error data.
        "data" if is_none => pub data: Option<serde_json::Value>,
        /// Controller delegate result or error classification.
        "kind" => pub kind: EmbedderAgentRegistrySpawnResultResponseKind,
        /// Original error message.
        "message" => pub message: String,
    }

    /// The delegate threw an error with a message.
    pub struct EmbedderAgentRegistrySpawnResultMessage {
        /// Controller delegate result or error classification.
        "kind" => pub kind: EmbedderAgentRegistrySpawnResultMessageKind,
        /// Original error message.
        "message" => pub message: String,
    }

    /// The delegate threw a value without an error message.
    pub struct EmbedderAgentRegistrySpawnResultUnexpected {
        /// Controller delegate result or error classification.
        "kind" => pub kind: EmbedderAgentRegistrySpawnResultUnexpectedKind,
    }

    /// Runtime-owned wire payload for a server-to-client hook callback invocation.
    pub(crate) struct HookInvokeRequest {
        "hookType" => pub hook_type: HookType,
        "input" => pub input: serde_json::Value,
        "sessionId" => pub session_id: SessionId,
    }

    /// Optional output returned by an SDK callback hook.
    pub(crate) struct HookInvokeResponse {
        "output" if is_none => pub output: Option<serde_json::Value>,
    }

    /// Listener readiness, returned only after binding and the supervised participant's SDK handshake.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `HostStartResult` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct HostStartResultDetails {
        /// GitHub Mission Control environment ID, present when its relay transport is ready.
        "environmentId" if is_none => pub environment_id: Option<String>,
        /// Caller-generated listener UUID.
        "hostId" => pub host_id: String,
        /// Separate host process ID, when provided by a legacy runtime. Absent for in-process listeners.
        "pid" if is_none => pub pid: Option<i64>,
        /// Credential-free direct-listener identity, present only with STANDALONE_SSH_HOST enabled.
        "publicIdentity" if is_none => pub public_identity: Option<HostPublicIdentity>,
        /// Secret connection token, absent when authentication is disabled.
        "token" if is_none => pub token: Option<String>,
        /// Actual bound WebSocket URL, including the allocated port.
        "url" if is_none => pub url: Option<String>,
    }

    /// A request body chunk or cancellation signal.
    pub struct LlmInferenceHttpRequestChunkRequest {
        /// Identity of the agent invocation (one agentic loop) this body chunk belongs to, matching the `agentInvocationId` semantics on httpRequestStart. Carried per chunk so a persistent transport can attribute successive turns correctly: when a WebSocket connection is reused across turns, the httpRequestStart identity reflects only the turn that opened the connection, so each later turn stamps its own invocation id here. Absent when the runtime has no invocation context for the request, or on the plain-HTTP transport where every request has its own httpRequestStart.
        "agentInvocationId" if is_none => pub agent_invocation_id: Option<String>,
        /// When true, `data` is base64-encoded bytes. When absent or false, `data` is UTF-8 text.
        "binary" if is_none => pub binary: Option<bool>,
        /// When true, the runtime is cancelling the in-flight request (e.g. upstream consumer aborted). `data` is ignored. Implies end-of-request.
        "cancel" if is_none => pub cancel: Option<bool>,
        /// Optional human-readable reason for the cancellation, propagated for logging.
        "cancelReason" if is_none => pub cancel_reason: Option<String>,
        /// Body byte range. UTF-8 text when `binary` is absent or false; base64-encoded bytes when `binary` is true. May be empty.
        "data" => pub data: String,
        /// When true, this is the final body chunk for the request. The SDK may rely on having received an end-marked chunk before treating the request body as complete.
        "end" if is_none => pub end: Option<bool>,
        /// Matches the requestId from the originating httpRequestStart frame.
        "requestId" => pub request_id: RequestId,
    }

    /// The head of an outbound model-layer HTTP request.
    pub struct LlmInferenceHttpRequestStartRequest {
        /// Stable identity of the agent trajectory that issued this request. Present when the request originates from an agent turn; absent for requests outside any agent context. This is the same identity used by lifecycle and bridged session events and remains constant across turns and retries.
        "agentId" if is_none => pub agent_id: Option<String>,
        /// Identity of the agent invocation (one agentic loop) that issued this request. It remains fixed across physical retries within the invocation and is distinct from the stable trajectory `agentId`. A caller-supplied invocation id always takes precedence (this covers auxiliary calls that have no model call id). Otherwise, first-party CAPI requests fall back to the runtime's agent task id — the same value the runtime emits as the `X-Agent-Task-Id` header — while custom-provider requests fall back to the model call id.
        "agentInvocationId" if is_none => pub agent_invocation_id: Option<String>,
        /// HTTP request headers, preserving multiple values per name.
        "headers" => pub headers: HashMap<String, Vec<String>>,
        /// Coarse classification of the interaction that produced this request. Open string for forward-compatibility; known values include `conversation-agent`, `conversation-subagent`, `conversation-sampling`, `conversation-background`, `conversation-compaction`, and `conversation-user`. Absent when the runtime did not classify the request. Comes from the runtime's per-request agent context independently of transport; on the CAPI transport the runtime derives the upstream `X-Interaction-Type` header from this same context.
        "interactionType" if is_none => pub interaction_type: Option<String>,
        /// HTTP method, e.g. GET, POST.
        "method" => pub method: String,
        /// Stable identity of the immediate parent trajectory. Present for child trajectories such as subagents and conversation-sampling requests; absent for root-agent and non-agent requests.
        "parentAgentId" if is_none => pub parent_agent_id: Option<String>,
        /// Opaque runtime-minted id, unique per in-flight request. The SDK uses this to correlate httpRequestChunk frames and to address its httpResponseStart / httpResponseChunk replies back to the runtime.
        "requestId" => pub request_id: RequestId,
        /// Id of the runtime session that triggered this request, when one is in scope. Absent for requests issued outside any session (e.g. startup model-catalog or capability resolution). This is a payload field — not a dispatch key — because the client-global API is registered process-wide rather than per session.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// W3C Trace Context traceparent for the OpenTelemetry span of the model call that issued this request: the turn's `chat` span, or for tool-issued calls such as image generation, the call's own span under the owning tool's span. Present when OpenTelemetry tracing is active for the session; absent for WebSocket requests and requests outside a traced model call. `headers` carries it only when the runtime itself propagates trace context to the provider, so forward it to continue the trace.
        "traceparent" if is_none => pub traceparent: Option<String>,
        /// W3C Trace Context tracestate accompanying `traceparent`, when the span has one.
        "tracestate" if is_none => pub tracestate: Option<String>,
        /// Transport the runtime would otherwise use for this request. `http` (the default when absent) covers plain HTTP and SSE responses; `websocket` indicates a full-duplex message channel where each body chunk maps to one WebSocket message and the `binary` flag distinguishes text from binary frames. The SDK consumer uses this to decide whether to service the request with an HTTP client or a WebSocket client. It is the one piece of request metadata the consumer cannot reliably infer from the URL or headers alone.
        "transport" if is_none => pub transport: Option<LlmInferenceHttpRequestStartTransport>,
        /// Absolute request URL.
        "url" => pub url: String,
    }

    /// Available space could not be determined.
    pub struct LocalModelDiskRequirementUnknown {
        /// Local disk requirement evaluation.
        "kind" => pub kind: LocalModelDiskRequirementUnknownKind,
    }

    /// Known disk space meets the installation requirement.
    pub struct LocalModelDiskRequirementOk {
        /// Available bytes on the destination filesystem.
        "freeBytes" => pub free_bytes: f64,
        /// Local disk requirement evaluation.
        "kind" => pub kind: LocalModelDiskRequirementOkKind,
    }

    /// Known disk space does not meet the installation requirement.
    pub struct LocalModelDiskRequirementInsufficient {
        /// Destination used for the disk evaluation.
        "directory" => pub directory: String,
        /// Available bytes on the destination filesystem.
        "freeBytes" => pub free_bytes: f64,
        /// Local disk requirement evaluation.
        "kind" => pub kind: LocalModelDiskRequirementInsufficientKind,
        /// Required bytes, including the safety allowance.
        "requiredBytes" => pub required_bytes: f64,
    }

    /// Graphics memory could not be determined.
    pub struct LocalModelGpuRequirementUnknown {
        /// Graphics memory requirement evaluation.
        "kind" => pub kind: LocalModelGpuRequirementUnknownKind,
    }

    /// The catalog publishes no graphics memory requirement.
    pub struct LocalModelGpuRequirementUnspecified {
        /// Graphics memory requirement evaluation.
        "kind" => pub kind: LocalModelGpuRequirementUnspecifiedKind,
    }

    /// Detected graphics memory meets the published requirement.
    pub struct LocalModelGpuRequirementOk {
        /// Available graphics memory.
        "availableBytes" => pub available_bytes: f64,
        /// Graphics adapter description.
        "description" => pub description: String,
        /// Graphics memory requirement evaluation.
        "kind" => pub kind: LocalModelGpuRequirementOkKind,
        /// Published recommended graphics memory.
        "requiredBytes" => pub required_bytes: f64,
    }

    /// Detected graphics memory falls below the published requirement.
    pub struct LocalModelGpuRequirementInsufficient {
        /// Available graphics memory.
        "availableBytes" => pub available_bytes: f64,
        /// Graphics adapter description.
        "description" => pub description: String,
        /// Graphics memory requirement evaluation.
        "kind" => pub kind: LocalModelGpuRequirementInsufficientKind,
        /// Published recommended graphics memory.
        "requiredBytes" => pub required_bytes: f64,
    }

    /// No active installation exists.
    pub struct LocalModelStatusNotDownloaded {
        /// Effective local installation or transfer state.
        "kind" => pub kind: LocalModelStatusNotDownloadedKind,
    }

    /// A valid activation references the local model files.
    pub struct LocalModelStatusDownloaded {
        /// Effective local installation or transfer state.
        "kind" => pub kind: LocalModelStatusDownloadedKind,
        /// Local file size, when known.
        "sizeBytes" if is_none => pub size_bytes: Option<f64>,
        /// Whether the catalog offers another version.
        "updateAvailable" if is_none => pub update_available: Option<bool>,
    }

    /// A transfer or inference engine installation is active.
    pub struct LocalModelStatusDownloading {
        /// Effective local installation or transfer state.
        "kind" => pub kind: LocalModelStatusDownloadingKind,
        /// Bytes received so far.
        "receivedBytes" => pub received_bytes: f64,
        /// Inference engine installation, when applicable.
        "stage" if is_none => pub stage: Option<String>,
        /// Total transfer bytes, when known.
        "totalBytes" if is_none => pub total_bytes: Option<f64>,
    }

    /// The six normalized `/context` header buckets, computed from the same tokenization as `entries` so the two never disagree. Convenience rollups: `freeSpace` and `buffer` describe window capacity rather than occupied context, so the values do not sum to `totalTokens`.
    pub struct MetadataContextAttributionResultContextAttributionCategories {
        /// Overlapping output reservation plus post-blocking-threshold buffer.
        "buffer" => pub buffer: i64,
        /// Custom-instructions tokens (0 when none are configured).
        "customInstructions" => pub custom_instructions: i64,
        /// Remaining unused window capacity (clamped at 0).
        "freeSpace" => pub free_space: i64,
        /// MCP tool-definition tokens.
        "mcpTools" => pub mcp_tools: i64,
        /// Conversation (user/assistant/tool) message tokens.
        "messages" => pub messages: i64,
        /// System prompt tokens, excluding custom instructions.
        "systemPrompt" => pub system_prompt: i64,
        /// Non-MCP tool-definition tokens.
        "systemTools" => pub system_tools: i64,
    }

    /// Successful compaction history for the session.
    pub struct MetadataContextAttributionResultContextAttributionCompactions {
        /// Number of successful compactions in this session.
        "count" => pub count: i64,
    }

    pub struct MetadataContextAttributionResultContextAttributionEntriesItem {
        /// Supplementary per-entry metadata (e.g. `messageCount`, `role`, `evictable`, `pluginSource`). Values are stringified; parse as needed and ignore unrecognized keys.
        "attributes" if is_none => pub attributes: Option<HashMap<String, String>>,
        /// Identifier for this entry, formed by joining its `kind` and source name (e.g. `tool:bash`, `skill:tmux`, `toolDefinition:bash`); unique within the snapshot. Use it to match the same entry across snapshots, to correlate with other APIs (skill/agent/MCP registries), and as the `parentId` target for nesting. Distinct from the human-facing `label`.
        "id" => pub id: String,
        /// Source category for this entry. Not a closed set — tolerate unknown values. Known values today: `skill`, `subagent`, `mcpServer`, `tool`, `system`, `toolDefinition`, `plugin`.
        "kind" => pub kind: String,
        /// Human-readable display label, e.g. `bash` or `skill: tmux`. Presentation-only; may be localized/reformatted without notice — do not key off it.
        "label" => pub label: String,
        /// Optional `id` of the parent entry: e.g. a `plugin` entry parenting its `skill`/`mcpServer` entries, or the `system` entry parenting `toolDefinition` entries. Omitted for top-level entries.
        "parentId" if is_none => pub parent_id: Option<String>,
        /// Token count currently in context attributable to this entry.
        "tokens" => pub tokens: i64,
    }

    /// Token-usage breakdown for the session's current context window
    pub struct MetadataContextInfoResultContextInfo {
        /// Output reservation overlapping the displayed prompt allowance plus tokens after the effective input budget's buffer-exhaustion blocking threshold (default 95%).
        "bufferTokens" => pub buffer_tokens: i64,
        /// Token count at which background compaction starts (configurable percentage of promptTokenLimit)
        "compactionThreshold" => pub compaction_threshold: i64,
        /// Tokens consumed by user/assistant/tool messages
        "conversationTokens" => pub conversation_tokens: i64,
        /// Provider-owned model display label, or the Auto routing label. Presentation only; modelName remains the tokenization identity.
        "displayModelName" if is_none => pub display_model_name: Option<String>,
        /// Advertised prompt allowance for the selected context tier, without adding output tokens. The denominator for context-usage displays.
        "limit" => pub limit: i64,
        /// Tokens consumed by MCP tool definitions (subset of toolDefinitionsTokens, excludes deferred tools)
        "mcpToolsTokens" => pub mcp_tools_tokens: i64,
        /// The model used for token counting
        "modelName" => pub model_name: String,
        /// Effective input budget: the selected tier's prompt allowance bounded by the combined context ceiling minus the requested output allowance. Uses DEFAULT_TOKEN_LIMIT when limits are unspecified.
        "promptTokenLimit" => pub prompt_token_limit: i64,
        /// Provider whose catalog supplies this context window. Omitted when provider identity is unavailable.
        "provider" if is_none => pub provider: Option<ModelProviderRef>,
        /// Tokens consumed by the system prompt
        "systemTokens" => pub system_tokens: i64,
        /// Tokens consumed by tool definitions sent to the model (excludes deferred tools)
        "toolDefinitionsTokens" => pub tool_definitions_tokens: i64,
        /// Sum of system, conversation and tool-definition tokens
        "totalTokens" => pub total_tokens: i64,
    }

    /// Requests credentials for a proxy's Basic authentication challenge.
    pub struct NetworkAuthenticateBasicRequest {
        /// True when the proxy rejected the credentials the connection sent last, including ones the runtime remembered from an earlier answer: answer with different credentials, for example by asking the user, or with none. False when the connection has not sent credentials yet.
        "previousRejected" => pub previous_rejected: bool,
        /// Proxy that challenged, as `http://host:port` or `https://host:port`.
        "proxy" => pub proxy: String,
        /// Realm the proxy named in its challenge, if any. The proxy supplies it, so treat it as untrusted text.
        "realm" if is_none => pub realm: Option<String>,
    }

    /// Requests a fresh initial SPNEGO token for a Kerberos service principal.
    pub struct NetworkAuthenticateNegotiateRequest {
        /// Service principal in the platform-independent `service/host` form, optionally followed by `@REALM`.
        "spn" => pub spn: String,
    }

    /// Requests the proxies for a request target.
    pub struct NetworkResolveProxyRequest {
        /// Request target as a PAC script sees it: without credentials or fragment, and for `https` and `wss` also without path and query.
        "url" => pub url: String,
    }

    /// Proxies for a request target, in the order to try them.
    pub struct NetworkResolveProxyResult {
        /// PAC-style proxy list such as `PROXY proxy.example:8080; HTTPS proxy.example:443; DIRECT`, as returned by a PAC script or Electron's `session.resolveProxy`; `DIRECT` connects directly. Omitted, null or empty leaves the request to the runtime's own proxy resolution, as if no callback were registered: proxy environment variables, `NO_PROXY`, then the operating system's proxy settings and PAC. Entry types the runtime doesn't support, such as SOCKS and QUIC, are skipped.
        "proxy" if is_none => pub proxy: Option<String>,
    }

    pub struct SendMessagesRequestResponseFormat {
        /// JSON Schema and provider options for the turn's output.
        "jsonSchema" => pub json_schema: JsonSchemaResponseFormat,
        /// Output format discriminator. Currently only json_schema is supported.
        "type" => pub r#type: SendMessagesRequestResponseFormatType,
    }

    pub struct SendRequestResponseFormat {
        /// JSON Schema and provider options for the turn's output.
        "jsonSchema" => pub json_schema: JsonSchemaResponseFormat,
        /// Output format discriminator. Currently only json_schema is supported.
        "type" => pub r#type: SendRequestResponseFormatType,
    }

    /// User response for a pending user-input request, with answer text and whether it was typed freeform.
    pub struct UIUserInputResponseWithImages {
        /// The user's answer text
        "answer" => pub answer: String,
        /// Optional images, accepted only when the request advertises image attachment constraints. For an image-only answer, use an empty answer and wasFreeform true.
        "attachments" if is_none => pub attachments: Option<Vec<UserInputImageAttachment>>,
        /// True if the user typed a freeform response, false if they selected a presented choice. Used by telemetry to differentiate between free text input and choice selection.
        "wasFreeform" => pub was_freeform: bool,
    }
}

/// Creates an inert outgoing connection under the named owned session's account, else the caller's original auth owner or server auth context.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AhpConnectionCreateRequest {
    /// Optional stable client identity. Omission uses Mission Control's assigned identity or the engine default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Optional connection-owned diagnostic log created before authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_id: Option<String>,
    /// The one transport this connection uses.
    pub transport: AhpConnectionTransport,
}

/// Extensible [`AhpConnectionCreateRequest`], including inputs added after it was published.
///
/// Required inputs are [`AhpConnectionCreateOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AhpConnectionCreateOptions {
    #[serde(flatten)]
    legacy: AhpConnectionCreateRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    session_id: Option<SessionId>,
}

impl AhpConnectionCreateOptions {
    /// Creates options with the required inputs.
    pub fn new(transport: AhpConnectionTransport) -> Self {
        Self {
            legacy: AhpConnectionCreateRequest {
                transport,
                client_id: None,
                log_id: None,
            },
            session_id: None,
        }
    }

    /// Optional stable client identity. Omission uses Mission Control's assigned identity or the engine default.
    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.client_id = Some(value.into());
        self
    }

    /// Optional connection-owned diagnostic log created before authentication.
    pub fn log_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.log_id = Some(value.into());
        self
    }

    /// A session this SDK connection owns. Its account supplies the GitHub credential. Omission selects the original owner or server auth context.
    pub(crate) fn session_id(mut self, value: SessionId) -> Self {
        self.session_id = Some(value);
        self
    }
}

/// Agent Finder's verified materialisation of the plugin. Present only when the candidate carries a complete materialisation reference; the reference itself stays runtime-private.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAgentPluginMaterializationSource {
    /// Discriminator: the plugin installs from Agent Finder's materialisation.
    #[serde(deserialize_with = "CatalogAgentPluginMaterializationSource::deserialize_kind")]
    pub kind: CatalogAgentPluginMaterializationSourceKind,
}

impl CatalogAgentPluginMaterializationSource {
    fn deserialize_kind<'de, D>(
        deserializer: D,
    ) -> Result<CatalogAgentPluginMaterializationSourceKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "materialization" {
            return Err(serde::de::Error::unknown_variant(
                &value,
                &["materialization"],
            ));
        }
        <CatalogAgentPluginMaterializationSourceKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// A plugin marketplace named by verified catalogue install data, installed as `pluginName@name`.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAgentPluginMarketplaceSource {
    /// Discriminator: the plugin installs from a marketplace.
    #[serde(deserialize_with = "CatalogAgentPluginMarketplaceSource::deserialize_kind")]
    pub kind: CatalogAgentPluginMarketplaceSourceKind,
    /// Marketplace name.
    pub name: String,
    /// Canonical lowercase GitHub owner/repository hosting the marketplace.
    pub repository: String,
}

impl CatalogAgentPluginMarketplaceSource {
    fn deserialize_kind<'de, D>(
        deserializer: D,
    ) -> Result<CatalogAgentPluginMarketplaceSourceKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "marketplace" {
            return Err(serde::de::Error::unknown_variant(&value, &["marketplace"]));
        }
        <CatalogAgentPluginMarketplaceSourceKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// A GitHub repository holding the plugin, installed directly as `owner/repo[:path]` at the plan's commit, without a marketplace.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAgentPluginRepositorySource {
    /// Discriminator: the plugin installs directly from a repository.
    #[serde(deserialize_with = "CatalogAgentPluginRepositorySource::deserialize_kind")]
    pub kind: CatalogAgentPluginRepositorySourceKind,
    /// Relative POSIX path of the plugin directory in the repository. Omitted when the plugin is at the repository root.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Canonical lowercase GitHub owner/repository holding the plugin.
    pub repository: String,
}

impl CatalogAgentPluginRepositorySource {
    fn deserialize_kind<'de, D>(
        deserializer: D,
    ) -> Result<CatalogAgentPluginRepositorySourceKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "repository" {
            return Err(serde::de::Error::unknown_variant(&value, &["repository"]));
        }
        <CatalogAgentPluginRepositorySourceKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An inert Agent Plugin catalog result. Its canonical catalog identity, declared version, repository source claim, and explicit compatibility tags are safe to correlate, while its descriptor, URL, raw data, materialisation reference, and installed-plugin state remain runtime-private. A handle is minted only under agent-plugin-confirmed-installation, for a candidate with a complete materialisation reference.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAgentPluginCandidate {
    /// Category slugs reported by the feed, such as `build` or `review`, without repeats. Values are passed through, so clients must tolerate slugs they do not recognise. Inert untrusted text. Omitted when the feed reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Explicit validated compatibility tags, in canonical order. An empty list means the source declared no recognised compatibility; clients must not infer compatibility from other fields. `canvas-only` requires both `canvas` and `github-copilot`.
    pub compatibility_tags: Vec<CatalogAgentPluginCompatibilityTag>,
    /// Identifiers of the connectors the resource works with, as reported by the feed, without repeats. Inert untrusted text. Omitted when the feed reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connector_ids: Option<Vec<String>>,
    /// Description taken verbatim from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Display name taken verbatim from the card. Inert untrusted text.
    pub display_name: String,
    /// Opaque, runtime-instance scoped, TTL-bound, single-use handle for planning this plugin's installation through plugins.planInstall. Present only when the caller requires the agent-plugin-confirmed-installation capability and the candidate carries a complete Agent Finder materialisation reference, which stays runtime-private. Never logged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// ISO 8601 timestamp after which the handle is stale and will be rejected. Present exactly when handle is present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle_expires_at: Option<String>,
    /// HTTPS URL of the resource's icon on raw.githubusercontent.com, as reported by the feed. Untrusted external content: load it without credentials. Omitted when absent or outside the feed's icon host policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Validated, normalised catalogue resource URN. This identity comes only from the catalog identifier and is never inferred from display text or installed-plugin state.
    pub identity: String,
    /// Whether this plugin can be installed in the selected session. Present only when the caller requires the agent-plugin-confirmed-installation capability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installability: Option<CatalogAgentPluginInstallability>,
    /// How many times the resource has been installed, as reported by the feed. Omitted when the feed reports no count or an invalid one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_count: Option<i64>,
    /// Reviewable install plan built only from verified catalogue install data. Present exactly when installability is `installable`; the runtime never derives it from the repository source, display text, or identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_plan: Option<CatalogAgentPluginInstallPlan>,
    /// Discriminator: this candidate describes an Agent Plugin.
    #[serde(deserialize_with = "CatalogAgentPluginCandidate::deserialize_kind")]
    pub kind: CatalogAgentPluginCandidateKind,
    /// Media type naming the plugin's format.
    pub media_type: CatalogAgentPluginMediaType,
    /// Where the Agent Plugin catalog reference was observed, without its descriptor, URL, raw data, or content digest.
    pub provenance: CatalogAgentPluginCandidateProvenance,
    /// Publisher taken verbatim from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Bounded repository provenance declared through the catalog's sourceSet and repoPath metadata. It contains no descriptor URL. Always present, with a path, unless the caller requires agent-plugin-confirmed-installation. Such a caller also receives a repository-root plugin (sourceSet without repoPath) whose source has no path, and a plugin with no usable declaration (neither key, or repoPath alone) and no source; the latter carries a complete materialisation reference and a handle, and the verified descriptor supplies the repository, commit and root when it is planned. Never derived from the catalogue URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<CatalogPluginRepositorySource>,
    /// Versioned trust metadata observed from the catalog authority. Optional for protocol-3 compatibility and emitted only when the caller also requires the trust-snapshot capability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<serde_json::Value>,
    /// Optional version declared by the catalog source. Omitted rather than guessed when the source supplies no version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl CatalogAgentPluginCandidate {
    fn deserialize_kind<'de, D>(
        deserializer: D,
    ) -> Result<CatalogAgentPluginCandidateKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "plugin" {
            return Err(serde::de::Error::unknown_variant(&value, &["plugin"]));
        }
        <CatalogAgentPluginCandidateKind>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Where and when an AI skill catalog reference was observed. Discovery provenance deliberately carries no content digest because search does not establish the exact validated content a later plan will bind.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAiSkillCandidateProvenance {
    /// Host of the catalog authority that advertised the reference, without path, query, or credentials. Inert untrusted data.
    pub authority: String,
    /// Media type advertised for the referenced AI skill card
    #[serde(deserialize_with = "CatalogAiSkillCandidateProvenance::deserialize_media_type")]
    pub media_type: CatalogAiSkillMediaType,
    /// ISO 8601 timestamp at which the runtime observed the catalog reference. This is not a retrieval or validation timestamp.
    pub observed_at: String,
}

impl CatalogAiSkillCandidateProvenance {
    fn deserialize_media_type<'de, D>(deserializer: D) -> Result<CatalogAiSkillMediaType, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "application/ai-skill" {
            return Err(serde::de::Error::unknown_variant(
                &value,
                &["application/ai-skill"],
            ));
        }
        <CatalogAiSkillMediaType>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An inert AI skill catalog result. Verified Skill candidates may be installable only when the runtime reports installability and the selected session is permitted to plan installation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAiSkillCandidate {
    /// Category slugs reported by the feed, such as `build` or `review`, without repeats. Values are passed through, so clients must tolerate slugs they do not recognise. Inert untrusted text. Omitted when the feed reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Identifiers of the connectors the resource works with, as reported by the feed, without repeats. Inert untrusted text. Omitted when the feed reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connector_ids: Option<Vec<String>>,
    /// Description taken verbatim from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Display name taken verbatim from the card. Inert untrusted text.
    pub display_name: String,
    /// Opaque, runtime-instance scoped, TTL-bound, single-use handle for this candidate. Carries no readable information and is rejected when stale, replayed, or presented to a different runtime instance. Never logged.
    pub handle: String,
    /// ISO 8601 timestamp after which the handle is stale and will be rejected.
    pub handle_expires_at: String,
    /// HTTPS URL of the resource's icon on raw.githubusercontent.com, as reported by the feed. Untrusted external content: load it without credentials. Omitted when absent or outside the feed's icon host policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Whether this AI skill candidate can be planned for verified installation in the selected session.
    pub installability: CatalogAiSkillInstallability,
    /// How many times the resource has been installed, as reported by the feed. Omitted when the feed reports no count or an invalid one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_count: Option<i64>,
    /// Discriminator: this candidate describes an AI skill
    #[serde(deserialize_with = "CatalogAiSkillCandidate::deserialize_kind")]
    pub kind: CatalogAiSkillCandidateKind,
    /// Media type of the underlying AI skill card
    #[serde(deserialize_with = "CatalogAiSkillCandidate::deserialize_media_type")]
    pub media_type: CatalogAiSkillMediaType,
    /// Where the catalog reference was observed, without the card itself or any content digest.
    pub provenance: CatalogAiSkillCandidateProvenance,
    /// Publisher taken verbatim from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Where the card came from: exactly one of a URL or embedded data, encoded as a tagged union so neither both nor neither can be represented.
    pub source: CatalogCandidateSource,
    /// Versioned trust metadata observed from the catalog authority. Optional for protocol-3 compatibility with runtimes that predate trust snapshots. A trust-capable runtime emits an explicit snapshot even when the authority omitted or malformed its trust field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<serde_json::Value>,
}

impl CatalogAiSkillCandidate {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<CatalogAiSkillCandidateKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "ai-skill" {
            return Err(serde::de::Error::unknown_variant(&value, &["ai-skill"]));
        }
        <CatalogAiSkillCandidateKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }

    fn deserialize_media_type<'de, D>(deserializer: D) -> Result<CatalogAiSkillMediaType, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "application/ai-skill" {
            return Err(serde::de::Error::unknown_variant(
                &value,
                &["application/ai-skill"],
            ));
        }
        <CatalogAiSkillMediaType>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An inert MCP server catalog result. Every free-text field is untrusted external data and must never be treated as an instruction, and the handle is the only way to refer to the candidate in a later operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogMcpServerCandidate {
    /// Category slugs reported by the feed, such as `build` or `review`, without repeats. Values are passed through, so clients must tolerate slugs they do not recognise. Inert untrusted text. Omitted when the feed reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Identifiers of the connectors the resource works with, as reported by the feed, without repeats. Inert untrusted text. Omitted when the feed reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connector_ids: Option<Vec<String>>,
    /// Description taken verbatim from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Display name taken verbatim from the card. Inert untrusted text.
    pub display_name: String,
    /// Opaque, runtime-instance scoped, TTL-bound, single-use handle for this candidate. Carries no readable information and is rejected when stale, replayed, or presented to a different runtime instance. Never logged.
    pub handle: String,
    /// ISO 8601 timestamp after which the handle is stale and will be rejected.
    pub handle_expires_at: String,
    /// HTTPS URL of the resource's icon on raw.githubusercontent.com, as reported by the feed. Untrusted external content: load it without credentials. Omitted when absent or outside the feed's icon host policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Whether this MCP server can be planned for installation, and if policy prevents it.
    pub installability: CatalogMcpServerInstallability,
    /// How many times the resource has been installed, as reported by the feed. Omitted when the feed reports no count or an invalid one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_count: Option<i64>,
    /// Discriminator: this candidate describes an MCP server
    #[serde(deserialize_with = "CatalogMcpServerCandidate::deserialize_kind")]
    pub kind: CatalogMcpServerCandidateKind,
    /// JSON MCP media type of the underlying card.
    pub media_type: McpServerCardMediaType,
    /// Where the catalog reference was observed, without the card itself or any content digest.
    pub provenance: CatalogMcpServerCandidateProvenance,
    /// Publisher taken verbatim from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Where the card came from: exactly one of a URL or embedded data, encoded as a tagged union so neither both nor neither can be represented.
    pub source: CatalogCandidateSource,
    /// Versioned trust metadata observed from the catalog authority. Optional for protocol-3 compatibility with runtimes that predate trust snapshots. A trust-capable runtime emits an explicit snapshot even when the authority omitted or malformed its trust field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<serde_json::Value>,
}

impl CatalogMcpServerCandidate {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<CatalogMcpServerCandidateKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "mcp-server" {
            return Err(serde::de::Error::unknown_variant(&value, &["mcp-server"]));
        }
        <CatalogMcpServerCandidateKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An entry whose resource resolves and is presented as the same candidate catalog.search would return.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogFeedAvailableEntry {
    /// The entry's resource, with the same projection, installability, handle and display metadata as a catalog.search candidate.
    pub candidate: CatalogCandidate,
    /// The entry's resource identifier as saved in the feed.
    pub identifier: String,
    /// Discriminator: the entry's resource is available.
    #[serde(deserialize_with = "CatalogFeedAvailableEntry::deserialize_status")]
    pub status: CatalogFeedAvailableStatus,
}

impl CatalogFeedAvailableEntry {
    fn deserialize_status<'de, D>(deserializer: D) -> Result<CatalogFeedAvailableStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "available" {
            return Err(serde::de::Error::unknown_variant(&value, &["available"]));
        }
        <CatalogFeedAvailableStatus>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An entry whose resource resolves but is not in one of the requested trust tiers.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogFeedFilteredEntry {
    /// The entry's resource identifier as saved in the feed.
    pub identifier: String,
    /// Discriminator: the entry was filtered by trust tier.
    #[serde(deserialize_with = "CatalogFeedFilteredEntry::deserialize_status")]
    pub status: CatalogFeedFilteredStatus,
}

impl CatalogFeedFilteredEntry {
    fn deserialize_status<'de, D>(deserializer: D) -> Result<CatalogFeedFilteredStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "filtered" {
            return Err(serde::de::Error::unknown_variant(&value, &["filtered"]));
        }
        <CatalogFeedFilteredStatus>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An entry that cannot be presented, kept in its position so clients decide how to render it.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogFeedUnavailableEntry {
    /// The entry's resource identifier as saved in the feed.
    pub identifier: String,
    /// Why the entry cannot be presented.
    pub reason: CatalogFeedUnavailableReason,
    /// Discriminator: the entry's resource is unavailable.
    #[serde(deserialize_with = "CatalogFeedUnavailableEntry::deserialize_status")]
    pub status: CatalogFeedUnavailableStatus,
}

impl CatalogFeedUnavailableEntry {
    fn deserialize_status<'de, D>(deserializer: D) -> Result<CatalogFeedUnavailableStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "unavailable" {
            return Err(serde::de::Error::unknown_variant(&value, &["unavailable"]));
        }
        <CatalogFeedUnavailableStatus>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// The reference pins a Skill. Apply the plan with skills.applyInstall.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogReferenceInstallationOutcomeSkillInstallPlanned {
    /// Reference planning outcome discriminator naming the planned kind.
    pub kind: CatalogReferenceInstallationOutcomeSkillInstallPlannedKind,
    /// Prepared Skill install plan.
    pub plan: SkillInstallPlan,
}

/// The reference pins a remote MCP server. Present only to callers that require catalog-reference-mcp-installation. Continue with mcp.prepareInstall, passing the plan handle, one of its transport choices and the pinned source, then mcp.applyInstall.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogReferenceInstallationOutcomeMcpInstallPlanned {
    /// Reference planning outcome discriminator naming the planned kind.
    pub kind: CatalogReferenceInstallationOutcomeMcpInstallPlannedKind,
    /// Prepared MCP install plan, in the same shape mcp.planInstall returns.
    pub plan: McpInstallPlan,
    /// Pinned server description the plan was reviewed from. Pass it unchanged as the source of mcp.prepareInstall.
    pub source: McpServerCardReference,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogReferenceInstallationResultOutcome {
    /// Discriminator: handled planning outcome.
    pub kind: CatalogReferenceInstallationResultOutcomeKind,
    /// Capabilities honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Planning outcome.
    pub outcome: CatalogReferenceInstallationOutcome,
}

/// One unconsumed search candidate or installation plan to discard.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogReleasableHandle {
    /// Opaque handle returned by a catalog search or installation plan. Never log this value.
    pub handle: String,
    /// Kind of disposable handle. Selection references require catalog.select instead.
    #[doc(hidden)]
    pub(crate) kind: CatalogReleasableHandleKind,
}

impl std::fmt::Debug for CatalogReleasableHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CatalogReleasableHandle")
            .field("handle", &"<redacted>")
            .field("kind", &self.kind)
            .finish()
    }
}

/// Discriminator: the authority omitted trust metadata.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotAbsent {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: the authority omitted trust metadata.
    #[serde(deserialize_with = "CatalogTrustSnapshotAbsent::deserialize_status")]
    pub status: CatalogTrustSnapshotAbsentStatus,
}

impl CatalogTrustSnapshotAbsent {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotAbsentStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "absent" {
            return Err(serde::de::Error::unknown_variant(&value, &["absent"]));
        }
        <CatalogTrustSnapshotAbsentStatus>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// A recognised current Agent Finder T1 or T2 trust tier.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotCurrent {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: a recognised current trust tier was observed.
    #[serde(deserialize_with = "CatalogTrustSnapshotCurrent::deserialize_status")]
    pub status: CatalogTrustSnapshotCurrentStatus,
    /// Service-computed T1 or T2 trust tier.
    pub tier: CatalogTrustTier,
}

impl CatalogTrustSnapshotCurrent {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotCurrentStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "current" {
            return Err(serde::de::Error::unknown_variant(&value, &["current"]));
        }
        <CatalogTrustSnapshotCurrentStatus>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Discriminator: the authority explicitly reported a downgraded assessment.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotDowngraded {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: the authority explicitly reported a downgraded assessment.
    #[serde(deserialize_with = "CatalogTrustSnapshotDowngraded::deserialize_status")]
    pub status: CatalogTrustSnapshotDowngradedStatus,
}

impl CatalogTrustSnapshotDowngraded {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotDowngradedStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "downgraded" {
            return Err(serde::de::Error::unknown_variant(&value, &["downgraded"]));
        }
        <CatalogTrustSnapshotDowngradedStatus>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Discriminator: the trust field was empty, unbounded, or had the wrong JSON type.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotMalformed {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: the trust field was empty, unbounded, or had the wrong JSON type.
    #[serde(deserialize_with = "CatalogTrustSnapshotMalformed::deserialize_status")]
    pub status: CatalogTrustSnapshotMalformedStatus,
}

impl CatalogTrustSnapshotMalformed {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotMalformedStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "malformed" {
            return Err(serde::de::Error::unknown_variant(&value, &["malformed"]));
        }
        <CatalogTrustSnapshotMalformedStatus>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Discriminator: the authority explicitly revoked the assessment.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotRevoked {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: the authority explicitly revoked the assessment.
    #[serde(deserialize_with = "CatalogTrustSnapshotRevoked::deserialize_status")]
    pub status: CatalogTrustSnapshotRevokedStatus,
}

impl CatalogTrustSnapshotRevoked {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotRevokedStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "revoked" {
            return Err(serde::de::Error::unknown_variant(&value, &["revoked"]));
        }
        <CatalogTrustSnapshotRevokedStatus>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Discriminator: the authority explicitly marked the assessment stale.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotStale {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: the authority explicitly marked the assessment stale.
    #[serde(deserialize_with = "CatalogTrustSnapshotStale::deserialize_status")]
    pub status: CatalogTrustSnapshotStaleStatus,
}

impl CatalogTrustSnapshotStale {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotStaleStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "stale" {
            return Err(serde::de::Error::unknown_variant(&value, &["stale"]));
        }
        <CatalogTrustSnapshotStaleStatus>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Discriminator: the authority supplied a bounded trust value this runtime does not understand.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrustSnapshotUnsupported {
    /// Service-computed exposure eligibility. `unknown` is required while Agent Finder returns no explicit eligibility field.
    pub eligibility: CatalogTrustEligibility,
    /// Bounded source and observation time for this snapshot. This is distinct from evidence used by the authority to calculate trust.
    pub provenance: CatalogTrustProvenance,
    /// Schema version of this runtime-owned snapshot envelope.
    pub schema_version: CatalogTrustSnapshotSchemaVersion,
    /// Discriminator: the authority supplied a bounded trust value this runtime does not understand.
    #[serde(deserialize_with = "CatalogTrustSnapshotUnsupported::deserialize_status")]
    pub status: CatalogTrustSnapshotUnsupportedStatus,
}

impl CatalogTrustSnapshotUnsupported {
    fn deserialize_status<'de, D>(
        deserializer: D,
    ) -> Result<CatalogTrustSnapshotUnsupportedStatus, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "unsupported" {
            return Err(serde::de::Error::unknown_variant(&value, &["unsupported"]));
        }
        <CatalogTrustSnapshotUnsupportedStatus>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// Connection-level opt-ins for the `server.connect` handshake. Transport authentication is consumed by the native protocol boundary before dispatch.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConnectRequest {
    /// Identity of the integrating host. Optional; omit it to keep the default attribution.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) client_info: Option<ConnectClientInfo>,
    /// Opt this connection in to GitHub telemetry forwarding for its lifetime. When set, the runtime forwards this host's telemetry across all its sessions, its sessionless events, and explicitly process-wide events over the `gitHubTelemetry.event` notification. Connections intentionally sharing one server receive that server's events; independently embedded runtime hosts do not receive each other's host-owned events. Regular events are also written to the runtime's normal GitHub/CTS path (dual-write); host-only compatibility events are forward-only and intentionally skip that path. Intended for first-party hosts that re-emit the events into their own telemetry stores. Both unrestricted and restricted events are forwarded, each tagged with a `restricted` discriminator; a backstop drops restricted events when restricted telemetry is disabled — using the process-global gate for ordinary events and an explicit session-scoped decision for host-only events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_git_hub_telemetry_forwarding: Option<bool>,
    /// Entra application used by this client's authentication flows. Required to enable built-in Microsoft Entra sign-in and token renewal; other authentication methods remain available.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entra: Option<EntraAuthConfig>,
    /// Opt this connection in to host-owned Entra identity and token acquisition through entraToken.getToken. Requires entra.clientId and an explicit true acknowledgement in the response. SDKs set this internally when a callback is configured.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entra_token_provider: Option<bool>,
    /// GitHub.com OAuth application client ID for runtime-managed sign-in and Entra token exchange.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_client_id: Option<String>,
    /// Matching OAuth application secret for browser sign-in. Not required for Entra token exchange or device sign-in. Omit both fields to use the built-in CLI registration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_client_secret: Option<String>,
    /// Task kinds this connection can decode when observing session tasks. Omit to retain agent and shell compatibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported_task_kinds: Option<Vec<TaskKind>>,
    /// Connection token; required when the server was started with COPILOT_CONNECTION_TOKEN
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl std::fmt::Debug for ConnectRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectRequest")
            .field("client_info", &self.client_info)
            .field(
                "enable_git_hub_telemetry_forwarding",
                &self.enable_git_hub_telemetry_forwarding,
            )
            .field("entra", &self.entra)
            .field("entra_token_provider", &self.entra_token_provider)
            .field("github_client_id", &self.github_client_id)
            .field(
                "github_client_secret",
                &self.github_client_secret.as_ref().map(|_| "<redacted>"),
            )
            .field("supported_task_kinds", &self.supported_task_kinds)
            .field("token", &self.token)
            .finish()
    }
}

/// Collects host diagnostics without creating or looking up a live session.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DebugCollectLogsForHostRequest {
    /// Caller-provided server-local files or directories to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_entries: Option<Vec<DebugCollectLogsEntry>>,
    /// Child environment snapshots whose selected secrets must also be redacted. Values are not registered globally.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_environments: Option<Vec<HashMap<String, String>>>,
    /// Where the bundle should be written.
    pub destination: DebugCollectLogsDestination,
    /// Caller environment snapshot. Only runtime-selected sensitive values affect this collection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<HashMap<String, String>>,
    /// Explicit diagnostic paths and selection. No session defaults are inferred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<DebugCollectLogsInclude>,
    /// Archive metadata and process-log selection identity, not a live session reference.
    pub session_id: SessionId,
}

/// Options for collecting a session debug bundle with configurable redaction.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugCollectLogsRequest {
    /// Caller-provided server-local files or directories to include in addition to the runtime's built-in session diagnostics. This lets host applications add their own diagnostics without changing the API shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_entries: Option<Vec<DebugCollectLogsEntry>>,
    /// Where the bundle should be written. Use `archive` to produce a .tgz, or `directory` to stage files for caller-managed upload/post-processing.
    pub destination: DebugCollectLogsDestination,
    /// Which built-in session diagnostics to include. Omitted fields default to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<DebugCollectLogsInclude>,
}

/// One request to a decision model: shared context plus the questions to answer about it.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionsAskRequest {
    /// Shared context every question sees. The runtime never truncates it; an oversized request fails with `tooLarge`.
    pub context: DecisionContext,
    /// GitHub token to ask as. When provided, it is used instead of the current account or `selectionId`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_hub_token: Option<String>,
    /// Decision model id from `models.list` `decisionModels`. When omitted, the runtime uses its default decision model for the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Static identifier of the calling feature, used only for telemetry and never sent to the model, for example `vscode.chat.route`. Unrecognized values are reported as `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// Questions to answer about the context. Names must be unique; answers come back in the same order.
    pub questions: Vec<DecisionQuestion>,
    /// Opaque account identifier returned by `account.getAllUsers`. When omitted, the current account is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_id: Option<String>,
    /// End-to-end deadline in milliseconds, covering credential resolution, queueing, the model call and parsing. Defaults to 5000; allowed range 250-30000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i32>,
}

/// The delegate completed the spawn request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmbedderAgentRegistrySpawnResultResult {
    /// Controller delegate result or error classification.
    pub kind: EmbedderAgentRegistrySpawnResultResultKind,
    /// Canonical process-launch result.
    pub result: AgentRegistrySpawnResult,
}

/// Process-resource callback from an owned in-process runtime.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmbedderLifecycleRequest {}

/// Parameters for one connection-owned Entra acquisition callback.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntraTokenGetTokenRequest {
    /// Typed identity or resource-token acquisition request.
    pub request: EntraTokenAcquireRequest,
}

/// Acknowledgement that the requested environment was deleted.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentsDeleteResult {}

/// Extensible [`EnvironmentsListRequest`], including inputs added after it was published.
///
/// Required inputs are [`EnvironmentsListOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentsListOptions {
    #[serde(flatten)]
    legacy: EnvironmentsListRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    use_configured_account: Option<bool>,
}

impl EnvironmentsListOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: EnvironmentsListRequest {
                kind: None,
                status: None,
            },
            use_configured_account: None,
        }
    }

    /// Restrict discovery to this compute kind.
    pub fn kind(mut self, value: EnvironmentKind) -> Self {
        self.legacy.kind = Some(value);
        self
    }

    /// Operational status, such as online, offline, degraded, waking, or draining.
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.legacy.status = Some(value.into());
        self
    }

    /// Use the server's configured account instead of the connection's foreground account.
    /// Omit or set false to retain connection authentication.
    pub(crate) fn use_configured_account(mut self, value: bool) -> Self {
        self.use_configured_account = Some(value);
        self
    }
}

impl Default for EnvironmentsListOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Extensible [`EventLogReadRequest`], including inputs added after it was published.
///
/// Required inputs are [`EventLogReadOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventLogReadOptions {
    #[serde(flatten)]
    legacy: EventLogReadRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    binary_references: Option<EventsBinaryReferences>,
}

impl EventLogReadOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: EventLogReadRequest {
                cursor: None,
                view: None,
                max: None,
                wait_ms: None,
                types: None,
                agent_scope: None,
                agent_ids: None,
                direction: None,
                include_ephemeral: None,
            },
            binary_references: None,
        }
    }

    /// Opaque cursor returned by a previous read in the same view. Omit on the first call to start from the beginning of the selected view.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.legacy.cursor = Some(value.into());
        self
    }

    /// Event stream to read. 'history' (default) returns original events and lazily follows predecessor journals, excluding checkpoint copies. 'replay' reads only the active replay head, including checkpoint state, without opening predecessor journals. Use replay for current state and fast transcript previews; use history to reconstruct the original visible transcript. Cursors must remain within the view that produced them.
    pub fn view(mut self, value: EventsReadView) -> Self {
        self.legacy.view = Some(value);
        self
    }

    /// Maximum number of events to return in this batch (1–1000, default 200).
    pub fn max(mut self, value: i64) -> Self {
        self.legacy.max = Some(value);
        self
    }

    /// Milliseconds to wait for new events when the cursor is at the tail of history. 0 (default) returns immediately even if no events are available. Capped at 30000ms. Ephemeral events that arrive during the wait are delivered in this batch but are NOT replayable on a subsequent read (use a non-zero waitMs in your next call to capture future ephemerals as they happen). This applies to forward reads only: a backward read always returns immediately and ignores `waitMs`, because backward paging covers persisted history only while new events append at the tail (the opposite end from a backward page), so no blocking or ephemeral delivery can occur.
    pub fn wait_ms(mut self, value: i32) -> Self {
        self.legacy.wait_ms = Some(value);
        self
    }

    /// Either '*' to receive all event types, or a non-empty list of event types to receive
    pub fn types(mut self, value: serde_json::Value) -> Self {
        self.legacy.types = Some(value);
        self
    }

    /// Agent-scope filter: 'primary' returns only main-agent events plus events whose type starts with 'subagent.' (matching the typed-subscription default behavior); 'all' returns events from all agents (matching wildcard-subscription behavior). Default is 'all' to preserve wildcard semantics for catch-up callers.
    pub fn agent_scope(mut self, value: EventsAgentScope) -> Self {
        self.legacy.agent_scope = Some(value);
        self
    }

    /// Optional non-empty list of subagent identifiers. When provided, only events owned by one of these agents are returned; ownership recognizes the event envelope's agentId plus legacy data.agentId and data.parentToolCallId markers. This filter takes precedence over agentScope.
    pub fn agent_ids(mut self, value: Vec<String>) -> Self {
        self.legacy.agent_ids = Some(value);
        self
    }

    /// Direction to page through the session's persisted event history. 'forward' (default) pages from the cursor toward newer events (or from the start of history when no cursor is given). 'backward' enables tail-first reads: with no cursor it returns the NEWEST `max` events, and the returned cursor pages toward OLDER events on subsequent backward reads. Events within a returned batch are always in chronological (oldest-to-newest) order, even for a backward read. Backward reads cover PERSISTED history only; ephemeral events are never returned by a backward read. `direction` selects the INITIAL read only: the returned cursor is self-describing, so a continuation read pages in the cursor's own direction regardless of the `direction` passed alongside it — a forward cursor always pages forward and a backward cursor always pages backward. Pass the direction that matches the cursor to avoid confusion.
    pub fn direction(mut self, value: EventsReadDirection) -> Self {
        self.legacy.direction = Some(value);
        self
    }

    /// When false, skip ephemeral events entirely and return only durable (persisted) events. History-backfill callers that discard ephemerals anyway should set this so the read is bounded by the durable log length instead of racing the ephemeral ring on a busy session. Defaults to true (ephemerals are interleaved with durable events in creation order). Ignored by backward reads, which always cover persisted history only.
    pub fn include_ephemeral(mut self, value: bool) -> Self {
        self.legacy.include_ephemeral = Some(value);
        self
    }

    /// How to present binary data that events reference by assetId. 'resolve' (default) inlines each reference's base64 data. 'keep' returns binaryResultsForLlm entries and user.message blob attachments as references with assetId, mimeType and byteLength but no data, without loading the asset bytes; read each asset's bytes with sessions.readBinaryAsset.
    pub fn binary_references(mut self, value: EventsBinaryReferences) -> Self {
        self.binary_references = Some(value);
        self
    }
}

impl Default for EventLogReadOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Headers are available; fetch.read consumes the body and fetch.cancel discards it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchSendResultStream {
    /// Headers including repeated names in value order. Distinct-name order is transport-dependent.
    pub headers: Vec<FetchHeader>,
    /// Selected HTTP response representation.
    #[serde(
        deserialize_with = "FetchSendResultStream::deserialize_response_mode",
        serialize_with = "FetchSendResultStream::serialize_response_mode"
    )]
    pub response_mode: FetchResponseMode,
    /// HTTP status code, including non-success statuses.
    pub status: i32,
    /// HTTP reason phrase.
    pub status_text: String,
    /// Final URL after redirects.
    pub url: String,
}

impl Default for FetchSendResultStream {
    fn default() -> Self {
        Self {
            headers: Default::default(),
            response_mode: FetchResponseMode::Stream,
            status: Default::default(),
            status_text: Default::default(),
            url: Default::default(),
        }
    }
}

impl FetchSendResultStream {
    fn deserialize_response_mode<'de, D>(deserializer: D) -> Result<FetchResponseMode, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "stream" {
            return Err(serde::de::Error::unknown_variant(&value, &["stream"]));
        }
        <FetchResponseMode>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(
            value,
        ))
    }

    fn serialize_response_mode<S>(
        value: &FetchResponseMode,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if *value != FetchResponseMode::Stream {
            return Err(serde::ser::Error::custom(
                "invalid responseMode for FetchSendResultStream",
            ));
        }
        serializer.serialize_str("stream")
    }
}

/// Complete response text with replacement for malformed UTF-8 and the initial UTF-8 BOM omitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchSendResultText {
    /// Complete text decoded as WHATWG Response.text(), independent of the Content-Type charset.
    pub body_text: String,
    /// Whether TLS did not attest to the end of a close-delimited event stream.
    pub ended_at_unverified_eof: bool,
    /// Headers including repeated names in value order. Distinct-name order is transport-dependent.
    pub headers: Vec<FetchHeader>,
    /// Selected HTTP response representation.
    #[serde(
        deserialize_with = "FetchSendResultText::deserialize_response_mode",
        serialize_with = "FetchSendResultText::serialize_response_mode"
    )]
    pub response_mode: FetchResponseMode,
    /// HTTP status code, including non-success statuses.
    pub status: i32,
    /// HTTP reason phrase.
    pub status_text: String,
    /// Final URL after redirects.
    pub url: String,
}

impl Default for FetchSendResultText {
    fn default() -> Self {
        Self {
            body_text: Default::default(),
            ended_at_unverified_eof: Default::default(),
            headers: Default::default(),
            response_mode: FetchResponseMode::Text,
            status: Default::default(),
            status_text: Default::default(),
            url: Default::default(),
        }
    }
}

impl FetchSendResultText {
    fn deserialize_response_mode<'de, D>(deserializer: D) -> Result<FetchResponseMode, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "text" {
            return Err(serde::de::Error::unknown_variant(&value, &["text"]));
        }
        <FetchResponseMode>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(
            value,
        ))
    }

    fn serialize_response_mode<S>(
        value: &FetchResponseMode,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if *value != FetchResponseMode::Text {
            return Err(serde::ser::Error::custom(
                "invalid responseMode for FetchSendResultText",
            ));
        }
        serializer.serialize_str("text")
    }
}

/// Completed caller-owned file. Cancellation and disconnect do not remove it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchSendResultFile {
    /// Whether TLS did not attest to the end of a close-delimited event stream.
    pub ended_at_unverified_eof: bool,
    /// Headers including repeated names in value order. Distinct-name order is transport-dependent.
    pub headers: Vec<FetchHeader>,
    /// Caller-specified path on the runtime host. Remote clients do not receive the file bytes.
    pub path: String,
    /// Selected HTTP response representation.
    #[serde(
        deserialize_with = "FetchSendResultFile::deserialize_response_mode",
        serialize_with = "FetchSendResultFile::serialize_response_mode"
    )]
    pub response_mode: FetchResponseMode,
    /// Number of decoded response bytes written.
    pub size_bytes: i64,
    /// HTTP status code, including non-success statuses.
    pub status: i32,
    /// HTTP reason phrase.
    pub status_text: String,
    /// Final URL after redirects.
    pub url: String,
}

impl Default for FetchSendResultFile {
    fn default() -> Self {
        Self {
            ended_at_unverified_eof: Default::default(),
            headers: Default::default(),
            path: Default::default(),
            response_mode: FetchResponseMode::File,
            size_bytes: Default::default(),
            status: Default::default(),
            status_text: Default::default(),
            url: Default::default(),
        }
    }
}

impl FetchSendResultFile {
    fn deserialize_response_mode<'de, D>(deserializer: D) -> Result<FetchResponseMode, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "file" {
            return Err(serde::de::Error::unknown_variant(&value, &["file"]));
        }
        <FetchResponseMode>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(
            value,
        ))
    }

    fn serialize_response_mode<S>(
        value: &FetchResponseMode,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if *value != FetchResponseMode::File {
            return Err(serde::ser::Error::custom(
                "invalid responseMode for FetchSendResultFile",
            ));
        }
        serializer.serialize_str("file")
    }
}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostEmptyResult {}

/// A cleanup failure whose attribution the runtime verifies before publication.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HostSessionCleanupFailure {
    /// Rendered application error.
    #[doc(hidden)]
    pub(crate) failure: HostSessionCleanupError,
    /// Original native resource generation.
    pub generation: String,
    /// Native resource of the application facade.
    pub native_session_id: String,
    /// Original application binding token.
    pub registration_token: String,
}

/// Extensible [`HostStartRequest`], including inputs added after it was published.
///
/// Required inputs are [`HostStartOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostStartOptions {
    #[serde(flatten)]
    legacy: HostStartRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    home_working_roots: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    workspaces: Option<Vec<String>>,
}

impl HostStartOptions {
    /// Creates options with the required inputs.
    pub fn new(host_id: impl Into<String>) -> Self {
        Self {
            legacy: HostStartRequest {
                host_id: host_id.into(),
                authentication: None,
                compute_id: None,
                workspace: None,
                local_server: None,
                github_environment: None,
                session_factory: None,
                resume_factory: None,
                allow_creating_new_sessions: None,
            },
            home_working_roots: None,
            workspaces: None,
        }
    }

    /// Explicit admission policy, required by the runtime before hosting. Optional in the wire DTO only to preserve generated client construction.
    pub fn authentication(mut self, value: serde_json::Value) -> Self {
        self.legacy.authentication = Some(value);
        self
    }

    /// Stable application identity selecting its durable host catalog. Defaults to the persisted runtime compute GUID; must agree with githubEnvironment.computeId when both are supplied.
    pub fn compute_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.compute_id = Some(value.into());
        self
    }

    /// Absolute directory on the runtime host to serve through AHP. Defaults to the runtime's configured working directory. Does not change process or session working directories.
    pub fn workspace(mut self, value: impl Into<String>) -> Self {
        self.legacy.workspace = Some(value.into());
        self
    }

    /// Enables a local WebSocket listener.
    pub fn local_server(mut self, value: HostLocalServerOptions) -> Self {
        self.legacy.local_server = Some(value);
        self
    }

    /// Registers a GitHub Mission Control environment and enables its relay transport.
    pub fn github_environment(mut self, value: HostGitHubEnvironmentOptions) -> Self {
        self.legacy.github_environment = Some(value);
        self
    }

    /// Ask the owning SDK application to materialize AHP sessions.
    pub fn session_factory(mut self, value: bool) -> Self {
        self.legacy.session_factory = Some(value);
        self
    }

    /// Ask the owning application to resume its durable AHP sessions.
    pub fn resume_factory(mut self, value: bool) -> Self {
        self.legacy.resume_factory = Some(value);
        self
    }

    /// Whether remote clients may create new sessions. Defaults to denied when omitted. Does not restrict owner work, publication, or existing sessions.
    pub fn allow_creating_new_sessions(mut self, value: bool) -> Self {
        self.legacy.allow_creating_new_sessions = Some(value);
        self
    }

    /// Existing absolute directories strictly inside the runtime data directory (for example its repository clones and worktrees) that AHP may serve even though that data directory is otherwise excluded. Each must not equal, contain or sit inside the host catalog, policy configuration or runtime state such as session-state or config.json. Does not add workspace roots.
    pub fn home_working_roots(mut self, value: Vec<String>) -> Self {
        self.home_working_roots = Some(value);
        self
    }

    /// Exact absolute directories on the runtime host to serve through AHP, in default-directory order. Must be nonempty and cannot be combined with workspace.
    pub fn workspaces(mut self, value: Vec<String>) -> Self {
        self.workspaces = Some(value);
        self
    }
}

/// Acknowledgement. The SDK is free to ignore the ack and treat chunk delivery as fire-and-forget.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmInferenceHttpRequestChunkResult {}

/// Acknowledgement. Returning successfully simply means the SDK accepted the start frame; it does not imply the request will succeed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmInferenceHttpRequestStartResult {}

/// One local model and its current files, progress, and requirements.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelMachineRow {
    /// Resolved catalog model.
    pub descriptor: LocalModelDescriptor,
    /// Disk availability and required space.
    pub disk: LocalModelDiskRequirement,
    /// Whether known disk facts permit installation.
    pub disk_met: bool,
    /// Remaining peak space with the existing safety allowance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_required_bytes: Option<f64>,
    /// Graphics memory availability and required space.
    pub gpu: LocalModelGpuRequirement,
    /// Published recommended graphics memory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_required_bytes: Option<f64>,
    /// Bytes in inactive version directories.
    pub leftover_bytes: f64,
    /// Partial bytes in the selected version directory.
    pub staged_bytes: f64,
    /// Effective installation or download state.
    pub status: LocalModelStatus,
}

/// Per-source token attribution snapshot for the current context window. The heaviest individual messages are available separately via `metadata.getContextHeaviestMessages`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataContextAttributionResultContextAttribution {
    /// Output reservation overlapping the displayed prompt allowance plus the tokens past the effective input budget's buffer-exhaustion blocking threshold. Mirrors `SessionContextInfo.bufferTokens`.
    pub buffer_tokens: i64,
    /// The six normalized `/context` header buckets, computed from the same tokenization as `entries` so the two never disagree. Convenience rollups: `freeSpace` and `buffer` describe window capacity rather than occupied context, so the values do not sum to `totalTokens`.
    pub categories: MetadataContextAttributionResultContextAttributionCategories,
    /// Successful compaction history for the session.
    pub compactions: MetadataContextAttributionResultContextAttributionCompactions,
    /// Token count at which background compaction starts. Mirrors `SessionContextInfo.compactionThreshold`.
    pub compaction_threshold: i64,
    /// Flat list of per-source attribution entries. Group by `kind` and render unrecognized kinds generically. Nesting and rollups are expressed via `parentId`.
    pub entries: Vec<MetadataContextAttributionResultContextAttributionEntriesItem>,
    /// Advertised prompt allowance for the selected context tier: the denominator for context-usage displays and capacity for `categories.freeSpace` and `categories.buffer`. Mirrors `SessionContextInfo.limit`.
    pub limit: i64,
    /// The concrete model id the entire breakdown was tokenized against (feeds the per-model token multiplier). Under `Auto` (Free/Student) this is the resolved model, not the literal `auto` sentinel, so totals are not undercounted. A single-model approximation of a potentially multi-model Auto session.
    pub model_id: String,
    /// How `modelId` was chosen. Not a closed set — tolerate unknown values. Known values today: `autoResolved` (the model Auto resolved to), `selected` (the user's explicitly selected model), `default` (a fallback before any model is known).
    pub model_source: String,
    /// Effective input budget after reserving requested output against the combined context ceiling. Mirrors `SessionContextInfo.promptTokenLimit`.
    pub prompt_token_limit: i64,
    /// Total token count of the current context window the entries are measured against (system message + conversation messages + tool definitions — the same total reported by /context). Divide an entry's `tokens` by this to derive its share.
    pub total_tokens: i64,
}

/// Notify the session that its working directory context has changed. Emits a `session.context_changed` event so consumers (telemetry, OTel tracker, ACP, the timeline UI) can react. Use this when the host has detected a cwd/branch/repo change outside the session's normal lifecycle (e.g., after a shell command in interactive mode). For a local session, a report whose `cwd` diverges from the session's current working directory is ignored (the call still succeeds but records nothing and emits no event); move a local session's working directory via `metadata.setWorkingDirectory` instead.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataRecordContextChangeResult {}

/// Registers the Basic authentication callback, which then supplies the credentials for proxies that challenge with Basic authentication.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkAuthenticateBasicOptions {}

/// Credentials for a proxy's Basic authentication challenge.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkAuthenticateBasicResult {
    /// Password; omitted for an empty password. Must not contain control characters. Never log or persist it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// User name; omitted or empty when no credentials are available, which fails the request with the proxy's challenge. Must not contain a colon or control characters. Never log or persist it with the password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl std::fmt::Debug for NetworkAuthenticateBasicResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkAuthenticateBasicResult")
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("username", &self.username)
            .finish()
    }
}

/// Registers the Negotiate authentication callback, which then supplies the Kerberos tokens instead of native credential lookup.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkAuthenticateNegotiateOptions {}

/// Client credentials for a single Negotiate authentication exchange.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkAuthenticateNegotiateResult {
    /// Base64 initial SPNEGO token without the Negotiate prefix; omitted when unavailable. Never log or persist it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl std::fmt::Debug for NetworkAuthenticateNegotiateResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkAuthenticateNegotiateResult")
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

/// Registers the proxy resolution callback, which then decides the proxies for every request the runtime would otherwise route by ambient proxy settings, or leaves a request to that routing.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkResolveProxyOptions {}

/// Extensible [`SendMessagesRequest`], including inputs added after it was published.
///
/// Required inputs are [`SendMessagesOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessagesOptions {
    #[serde(flatten)]
    legacy: SendMessagesRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tool_turns: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    send_admission_id: Option<String>,
}

impl SendMessagesOptions {
    /// Creates options with the required inputs.
    pub fn new(messages: Vec<SendMessageItem>) -> Self {
        Self {
            legacy: SendMessagesRequest {
                messages,
                mode: None,
                prepend: None,
                agent_mode: None,
                request_headers: None,
                response_format: None,
                traceparent: None,
                tracestate: None,
                client_turn_id: None,
                wait: None,
            },
            max_tool_turns: None,
            send_admission_id: None,
        }
    }

    /// How to deliver the messages. `enqueue` (default) appends to the message queue. `immediate` interjects during an in-progress turn.
    pub fn mode(mut self, value: SendMode) -> Self {
        self.legacy.mode = Some(value);
        self
    }

    /// If true, adds the messages to the front of the queue instead of the end
    pub fn prepend(mut self, value: bool) -> Self {
        self.legacy.prepend = Some(value);
        self
    }

    /// The UI mode the agent was in when these messages were sent. Defaults to the session's current mode.
    pub fn agent_mode(mut self, value: SendAgentMode) -> Self {
        self.legacy.agent_mode = Some(value);
        self
    }

    /// Custom HTTP headers to include in outbound model requests for this turn. Merged with session-level provider headers; per-turn headers augment and overwrite session-level headers with the same key.
    pub fn request_headers(mut self, value: HashMap<String, String>) -> Self {
        self.legacy.request_headers = Some(value);
        self
    }

    /// Provider-native output format for the whole turn, including an empty message batch and all tool-call iterations. Not inherited by later turns or subagents. Ordinary steering inherits the active format; specifying responseFormat with mode: immediate is an error, even while idle. Returned assistant content remains text; the runtime does not parse or validate it. Unsupported models or schemas produce provider errors.
    pub fn response_format(mut self, value: SendMessagesRequestResponseFormat) -> Self {
        self.legacy.response_format = Some(value);
        self
    }

    /// W3C Trace Context traceparent header for distributed tracing of this agent turn
    pub fn traceparent(mut self, value: impl Into<String>) -> Self {
        self.legacy.traceparent = Some(value.into());
        self
    }

    /// W3C Trace Context tracestate header for distributed tracing
    pub fn tracestate(mut self, value: impl Into<String>) -> Self {
        self.legacy.tracestate = Some(value.into());
        self
    }

    /// Opaque caller-chosen ID for the turn this batch starts. The runtime copies it unchanged into `params._meta["com.github.copilot/turnId"]` on every MCP `tools/call` the agent makes while serving that turn, including calls from sub-agents it spawns and from Autopilot continuations of it. Steering (`mode: "immediate"`) that a running turn consumes hands its value, whatever the steering's source, to a successor turn: the value replaces the running turn's from the next model call onward. Visible user steering without one clears it; other steering without one leaves it unchanged. A turn started without one, including one the runtime starts itself, carries no turn ID. The `user.message` event for each message the send delivers echoes it as `clientTurnId` when the message is consumed, and is persisted like other events; the value stamped on MCP calls is held in memory only and is not restored on resume.
    pub fn client_turn_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.client_turn_id = Some(value.into());
        self
    }

    /// If true, await completion of the agentic loop for this turn before returning. Defaults to false (fire-and-forget). When true, the result still contains the same `messageIds`; the caller can rely on the agent having processed the messages before the call resolves. Transport-dependent tail semantics: on a LOCAL (in-process) session the wait additionally blocks until the completed turn's event tail has been dispatched to this session's in-process subscribers, so a subsequent read of subscriber state already reflects the turn; on a REMOTE session the wait resolves once the loop completes and mirrored delivery follows over the wire. Callers that need the stronger local guarantee on remote sessions should await the event stream explicitly.
    pub fn wait(mut self, value: bool) -> Self {
        self.legacy.wait = Some(value);
        self
    }

    /// Overrides the maximum logical model turns for the entire batch, including an empty batch. Zero permits no model turns. Not supported for immediate steering.
    pub fn max_tool_turns(mut self, value: i64) -> Self {
        self.max_tool_turns = Some(value);
        self
    }

    /// SDK-owned invocation identifier for an embedder.sendAdmission callback after canonical queue admission. Only the original trusted in-process host may request it. Does not change wait or turn completion semantics.
    pub(crate) fn send_admission_id(mut self, value: impl Into<String>) -> Self {
        self.send_admission_id = Some(value.into());
        self
    }
}

/// Extensible [`SendRequest`], including inputs added after it was published.
///
/// Required inputs are [`SendOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendOptions {
    #[serde(flatten)]
    legacy: SendRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tool_turns: Option<i64>,
}

impl SendOptions {
    /// Creates options with the required inputs.
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            legacy: SendRequest {
                prompt: prompt.into(),
                display_prompt: None,
                attachments: None,
                mode: None,
                prepend: None,
                billable: None,
                required_tool: None,
                source: None,
                agent_authored: None,
                agent_mode: None,
                request_headers: None,
                response_format: None,
                traceparent: None,
                tracestate: None,
                client_turn_id: None,
                send_admission_id: None,
                wait: None,
            },
            max_tool_turns: None,
        }
    }

    /// If provided, this is shown in the timeline instead of `prompt`
    pub fn display_prompt(mut self, value: impl Into<String>) -> Self {
        self.legacy.display_prompt = Some(value.into());
        self
    }

    /// Optional attachments (files, directories, selections, blobs, GitHub references) to include with the message
    pub fn attachments(mut self, value: Vec<serde_json::Value>) -> Self {
        self.legacy.attachments = Some(value);
        self
    }

    /// How to deliver the message. `enqueue` (default) appends to the message queue. `immediate` interjects during an in-progress turn.
    pub fn mode(mut self, value: SendMode) -> Self {
        self.legacy.mode = Some(value);
        self
    }

    /// If true, adds the message to the front of the queue instead of the end
    pub fn prepend(mut self, value: bool) -> Self {
        self.legacy.prepend = Some(value);
        self
    }

    /// If false, this message will not trigger a Premium Request Unit charge. User messages default to billable.
    pub fn billable(mut self, value: bool) -> Self {
        self.legacy.billable = Some(value);
        self
    }

    /// If set, the request will fail if the named tool is not available when this message is among the user messages at the start of the current exchange
    pub fn required_tool(mut self, value: impl Into<String>) -> Self {
        self.legacy.required_tool = Some(value.into());
        self
    }

    /// Optional provenance tag copied to the resulting user.message event. Must be `user`, `system`, `command-<command-id>` for command-originated messages, `schedule-<numeric-id>` for scheduled prompts, `agent-<agent-id>` for prompts sent by another agent, or `automation-<automation-id>` for turns a host sends on behalf of an automation the user configured. An automation turn defines the session's task like a user message but carries no human authority.
    pub(crate) fn source(mut self, value: impl Into<String>) -> Self {
        self.legacy.source = Some(value.into());
        self
    }

    /// Set to true when an agent, not the user, wrote this message, such as the kickoff of a session another agent created. Automatic permission decisions then treat it as another agent's message, never as the user's own words or authorization. Compaction repeats a limited number of the original messages word for word next to its summary. The user's own messages and the conversation's first message take priority there, so any other marked message can be cut short or survive only in the summary. Otherwise, delivery and what the model sees do not change. Copied to the resulting user.message event. Remote sessions, hosted by Mission Control or over AHP, drop the mark.
    pub fn agent_authored(mut self, value: bool) -> Self {
        self.legacy.agent_authored = Some(value);
        self
    }

    /// The UI mode the agent was in when this message was sent. Defaults to the session's current mode.
    pub fn agent_mode(mut self, value: SendAgentMode) -> Self {
        self.legacy.agent_mode = Some(value);
        self
    }

    /// Custom HTTP headers to include in outbound model requests for this turn. Merged with session-level provider headers; per-turn headers augment and overwrite session-level headers with the same key.
    pub fn request_headers(mut self, value: HashMap<String, String>) -> Self {
        self.legacy.request_headers = Some(value);
        self
    }

    /// Provider-native output format for this turn, including all tool-call iterations. Not inherited by later turns or subagents. Ordinary steering inherits the active format; specifying responseFormat with mode: immediate is an error, even while idle. Returned assistant content remains text; the runtime does not parse or validate it. Unsupported models or schemas produce provider errors.
    pub fn response_format(mut self, value: SendRequestResponseFormat) -> Self {
        self.legacy.response_format = Some(value);
        self
    }

    /// W3C Trace Context traceparent header for distributed tracing of this agent turn
    pub fn traceparent(mut self, value: impl Into<String>) -> Self {
        self.legacy.traceparent = Some(value.into());
        self
    }

    /// W3C Trace Context tracestate header for distributed tracing
    pub fn tracestate(mut self, value: impl Into<String>) -> Self {
        self.legacy.tracestate = Some(value.into());
        self
    }

    /// Opaque caller-chosen ID for the turn this message starts. The runtime copies it unchanged into `params._meta["com.github.copilot/turnId"]` on every MCP `tools/call` the agent makes while serving that turn, including calls from sub-agents it spawns and from Autopilot continuations of it. Steering (`mode: "immediate"`) that a running turn consumes hands its value, whatever the steering's source, to a successor turn: the value replaces the running turn's from the next model call onward. Visible user steering without one clears it; other steering without one leaves it unchanged. A turn started without one, including one the runtime starts itself, carries no turn ID. The `user.message` event for each message the send delivers echoes it as `clientTurnId` when the message is consumed, and is persisted like other events; the value stamped on MCP calls is held in memory only and is not restored on resume.
    pub fn client_turn_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.client_turn_id = Some(value.into());
        self
    }

    /// SDK-owned invocation identifier for an embedder.sendAdmission callback after canonical queue admission. Only the original trusted in-process host may request it. Does not change wait or turn completion semantics.
    pub(crate) fn send_admission_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.send_admission_id = Some(value.into());
        self
    }

    /// If true, await completion of the agentic loop for this message before returning. Defaults to false (fire-and-forget). When true, the result still contains the same `messageId`; the caller can rely on the agent having processed the message before the call resolves. Transport-dependent tail semantics: on a LOCAL (in-process) session the wait additionally blocks until the completed turn's event tail has been dispatched to this session's in-process subscribers, so a subsequent read of subscriber state already reflects the turn; on a REMOTE session the wait resolves once the loop completes and mirrored delivery follows over the wire. Callers that need the stronger local guarantee on remote sessions should await the event stream explicitly.
    pub fn wait(mut self, value: bool) -> Self {
        self.legacy.wait = Some(value);
        self
    }

    /// Overrides the maximum logical model turns for this request. Zero permits no model turns; needing another turn after the limit is an error. Not supported for immediate steering.
    pub fn max_tool_turns(mut self, value: i64) -> Self {
        self.max_tool_turns = Some(value);
        self
    }
}

/// Caller-owned environment to filter under the runtime's interactive-shell credential policy.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellBuildInteractiveEnvironmentRequest {
    /// Additional variable names to omit, in addition to the runtime's required filters.
    pub additional_blocked_names: Vec<String>,
    /// Whether the shell host treats environment names as case-insensitive. Defaults to the runtime platform when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_insensitive: Option<bool>,
    /// Environment supplied by the host that will launch the shell.
    pub host_environment: HashMap<String, String>,
}

impl std::fmt::Debug for ShellBuildInteractiveEnvironmentRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShellBuildInteractiveEnvironmentRequest")
            .field("additional_blocked_names", &self.additional_blocked_names)
            .field("case_insensitive", &self.case_insensitive)
            .field("host_environment", &"<redacted>")
            .finish()
    }
}

/// Filtered caller environment with the runtime's Git hardening applied; never includes the runtime process environment.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellBuildInteractiveEnvironmentResult {
    /// Environment for the host's interactive shell.
    pub environment: HashMap<String, String>,
}

impl std::fmt::Debug for ShellBuildInteractiveEnvironmentResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShellBuildInteractiveEnvironmentResult")
            .field("environment", &"<redacted>")
            .finish()
    }
}

/// Optional sampling result payload. Omit to reject/cancel the sampling request without providing a result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UIHandlePendingSamplingResponse {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostReleaseSessionResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostTransportsStopResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostTransportsWaitResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostDisposeResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSetSessionCreationPolicyResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostCancelAuthenticationResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostReadyResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AzureMlReleaseFamilyResult {}

/// Empty acknowledgement for a completed host lifecycle operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AzureMlDiscardResult {}

/// Acknowledges completion of one original-host persistence barrier.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersistenceBarrierResult {}

/// Whether an active connection-owned transfer accepted cancellation.
#[doc = experimental_type_docs!()]
pub type AzureMlCancelResult = bool;

/// Active Azure ML download progress or null.
#[doc = experimental_type_docs!()]
pub type AzureMlStatusResult = Option<AzureMlDownloadStatus>;

/// SHA-256 digest encoded as exactly 64 lowercase hexadecimal characters.
#[doc = experimental_type_docs!()]
pub type CardDigestValue = String;

/// Bounded extensible wire-feature identifier. Known values are described by `CatalogCapability`; newer callers may send future identifiers so an older runtime can return a typed negotiation refusal instead of failing schema validation. Capability negotiation establishes contract understanding, while each operation's result separately reports runtime availability.
#[doc = experimental_type_docs!()]
pub type CatalogCapabilityId = String;

/// Canonical catalogue resource identity. The runtime rewrites accepted urn:ai and urn:air identifiers to urn:air, lowercases the authority, and preserves the remaining resource components.
#[doc = experimental_type_docs!()]
pub type CatalogResourceIdentity = String;

/// Bounded source-declared resource version, preserved exactly after validation and never inferred.
#[doc = experimental_type_docs!()]
pub type CatalogResourceVersion = String;

/// Session account selection, or null.
#[doc = experimental_type_docs!()]
pub type ConnectorSessionAccountResult = Option<ConnectorSessionAccount>;

/// Validated admission credential, or null when the application rejects it.
#[doc = experimental_type_docs!()]
pub type HostAuthenticateResult = Option<HostAuthenticationResult>;

/// Null by default, or the outcome of an explicit publication or conditional clear.
#[doc = experimental_type_docs!()]
pub(crate) type HostSetForegroundSessionResult = Option<HostForegroundSessionUpdate>;

/// HTTP headers as a map from lowercased header name to a list of values. Multi-valued headers (e.g. Set-Cookie) preserve all values.
#[doc = experimental_type_docs!()]
pub type LlmInferenceHeaders = HashMap<String, Vec<String>>;

/// Configured subagent settings, or null when absent
#[doc = experimental_type_docs!()]
pub type SubagentSettings = Option<SubagentSettingsConfig>;

/// The form values submitted by the user (present when action is 'accept')
#[doc = experimental_type_docs!()]
pub type UIElicitationResponseContent = HashMap<String, serde_json::Value>;

/// Authentication outcome for each protected resource.
#[doc = experimental_type_docs!()]
pub type AhpConnectionsAuthenticateResult = Vec<AhpConnectionResourceAuthResult>;

/// Whether each matching unconsumed handle was removed, in request order.
#[doc = experimental_type_docs!()]
pub(crate) type CatalogReleaseHandlesResult = Vec<bool>;

/// Indicates whether the command was accepted into the local execution queue.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EnqueueCommandResult {
    AcceptedEnqueueCommandResult(AcceptedEnqueueCommandResult),
    UnsupportedEnqueueCommandResult(UnsupportedEnqueueCommandResult),
}

closed_enum! {
    /// The transaction step requested from the embedding host.
    pub enum AcpTelemetryAction {
        /// Reserves the managed telemetry policy and captures the account before session admission.
        Prepare => "prepare",
        /// Binds the captured account credentials to the admitted session.
        Apply => "apply",
        /// Commits the telemetry reservation after successful session admission.
        Commit => "commit",
        /// Releases the telemetry reservation after failed or canceled session admission.
        Rollback => "rollback",
    }

    /// What initiated this compaction request, recorded as the `trigger` on the persisted `session.compaction_start` / `session.compaction_complete` events. When absent, the compaction is persisted without trigger attribution (initiator unknown).
    pub enum HistoryCompactRequestTrigger {
        /// User-requested compaction, e.g. the /compact command or a direct history.compact call.
        Manual => "manual",
        /// Compaction requested while switching to a model with a smaller context window.
        ModelSwitch => "model_switch",
    }

    /// Transport the runtime would otherwise use for this request. `http` (the default when absent) covers plain HTTP and SSE responses; `websocket` indicates a full-duplex message channel where each body chunk maps to one WebSocket message and the `binary` flag distinguishes text from binary frames. The SDK consumer uses this to decide whether to service the request with an HTTP client or a WebSocket client. It is the one piece of request metadata the consumer cannot reliably infer from the URL or headers alone.
    pub enum LlmInferenceHttpRequestStartTransport {
        /// Plain HTTP or SSE response. Each body chunk is an opaque byte range; the response is a status line, headers, and a (possibly streamed) body.
        Http => "http",
        /// Full-duplex WebSocket channel. Each body chunk maps to exactly one WebSocket message and the `binary` flag distinguishes text from binary frames; request and response chunks flow concurrently.
        Websocket => "websocket",
    }

    /// Information, warning, or error.
    pub enum LocalModelTimelineMessageType {
        /// Inform the user about progress or completion.
        Info => "info",
        /// Report a condition that requires attention.
        Warning => "warning",
        /// Report a failed operation.
        Error => "error",
    }

    /// Host notification or model-list refresh.
    pub enum LocalModelsEventType {
        /// Display a model-management message.
        Notify => "notify",
        /// Refresh the host's available model list.
        Refresh => "refresh",
    }

    /// Download, update, or repair intent.
    pub enum LocalModelsSetupRequestIntent {
        /// Acquire and register an available model.
        Download => "download",
        /// Acquire the latest version of an installed model.
        Update => "update",
        /// Restore registration for an existing installation without downloading a missing model.
        Repair => "repair",
    }
}

experimental_wire! { closed_enum;
    /// Which tier this directory belongs to
    pub enum AgentDiscoveryPathScope {
        /// The user's personal agent configuration directory.
        User => "user",
        /// A project's repository agent directory.
        Project => "project",
    }

    /// The owner directory for an authored agent.
    pub enum AgentFileLocation {
        /// The project's .github/agents directory.
        Project => "project",
        /// The user's configuration agents directory.
        User => "user",
    }

    /// Kind of attention required when status === "attention". Meaningful only when status === "attention".
    pub enum AgentRegistryLiveTargetEntryAttentionKind {
        /// Session is blocked on an unrecoverable error
        Error => "error",
        /// Session is waiting for a tool-permission decision
        Permission => "permission",
        /// Session is waiting for the user to approve or reject a plan
        ExitPlan => "exit_plan",
        /// Session is waiting on an elicitation prompt
        Elicitation => "elicitation",
        /// Session is waiting for free-form user input
        UserInput => "user_input",
    }

    /// Process kind tag for the registry entry
    pub enum AgentRegistryLiveTargetEntryKind {
        /// Interactive Copilot CLI exposing a UI server (legacy/normal CLI process)
        UiServer => "ui-server",
        /// Headless `--server --managed-server` child spawned by a controller
        ManagedServer => "managed-server",
    }

    /// How the most recent turn ended (clean vs aborted). Lets the renderer distinguish done from done_cancelled.
    pub enum AgentRegistryLiveTargetEntryLastTerminalEvent {
        /// Last turn ended cleanly (model returned a final assistant message)
        TurnEnd => "turn_end",
        /// Last turn was aborted (e.g. user interrupted)
        Abort => "abort",
    }

    /// Coarse lifecycle status of the foreground session
    pub enum AgentRegistryLiveTargetEntryStatus {
        /// Session is actively processing a turn
        Working => "working",
        /// Session is idle, waiting for input
        Waiting => "waiting",
        /// Last turn completed successfully
        Done => "done",
        /// Session needs user attention (see attentionKind for the specific reason)
        Attention => "attention",
    }

    /// Categorized reason no canonical process log could be opened
    pub enum AgentRegistryLogCaptureOpenErrorReason {
        /// Filesystem permission denied opening the log file
        Permission => "permission",
        /// No space left on device
        DiskFull => "disk_full",
        /// Other / uncategorized open failure
        Other => "other",
    }

    /// Permission posture for the new session. 'yolo' requires the controller-local session to currently be in allow-all mode.
    pub enum AgentRegistrySpawnPermissionMode {
        /// Standard permission posture (prompts for each request)
        Default => "default",
        /// Full allow-all (requires the controller-local session to currently be in allow-all mode)
        Yolo => "yolo",
    }

    /// Which parameter field was invalid. Omitted when the rejection is not field-specific.
    pub enum AgentRegistrySpawnValidationErrorField {
        /// The cwd parameter
        Cwd => "cwd",
        /// The session name parameter
        Name => "name",
        /// The agentName parameter
        AgentName => "agentName",
        /// The model parameter
        Model => "model",
        /// The permissionMode parameter
        PermissionMode => "permissionMode",
    }

    /// Categorized reason for the rejection. Low-cardinality enum so telemetry can aggregate by reason without leaking raw paths or agent/model names.
    pub enum AgentRegistrySpawnValidationErrorReason {
        /// Provided cwd does not exist on disk
        CwdNotFound => "cwd-not-found",
        /// Provided cwd exists but is not a directory
        CwdNotDirectory => "cwd-not-directory",
        /// Session name failed validateSessionName
        InvalidName => "invalid-name",
        /// Requested agent name was not found in builtin or custom agents
        UnknownAgent => "unknown-agent",
        /// Requested model is not available to this session
        UnknownModel => "unknown-model",
        /// Caller asked for permissionMode='yolo' but the controller is not currently in allow-all mode
        YoloNotAllowed => "yolo-not-allowed",
    }

    /// A tool group that an agent file can enable.
    pub enum AgentToolCategoryId {
        /// Shell execution.
        Shell => "shell",
        /// File reads and searches.
        Read => "read",
        /// File edits.
        Edit => "edit",
        /// Subagent tasks.
        Subagents => "subagents",
        /// Skill execution.
        Skills => "skills",
        /// Web searches and requests.
        Web => "web",
        /// Questions for the user.
        AskUser => "ask-user",
    }

    /// Reason an agent name cannot be used for spawn.
    pub enum SpawnAgentNameValidationReason {
        /// The name matches no supplied custom agent or builtin.
        UnknownAgent => "unknown-agent",
    }

    /// Reason a working directory cannot be used for spawn.
    pub enum SpawnCwdValidationReason {
        /// The runtime could not stat the path, including permission errors.
        CwdNotFound => "cwd-not-found",
        /// Stat succeeded, but the path is not a directory.
        CwdNotDirectory => "cwd-not-directory",
    }

    /// Type of GitHub reference
    pub enum AttachmentGitHubReferenceType {
        /// GitHub issue reference.
        Issue => "issue",
        /// GitHub pull request reference.
        Pr => "pr",
        /// GitHub discussion reference.
        Discussion => "discussion",
    }

    /// How catalog discovery handles a recent sign-in failure.
    pub enum AzureMlCatalogRetryMode {
        /// Reuse a recent failure for automatic background discovery.
        Background => "background",
        /// Retry sign-in after an explicit refresh.
        Explicit => "explicit",
    }

    /// Registry that owns an Azure ML model version.
    pub enum AzureMlRegistry {
        /// Public Azure ML model registry.
        Azureml => "azureml",
        /// Microsoft staff development registry.
        AzuremlDev => "azureml-dev",
    }

    /// Result category of a managed provider configuration change.
    pub enum AzureMlRegistrationKind {
        /// The requested managed rows now exist or are removed.
        Written => "written",
        /// The document is malformed and remains unchanged.
        Skipped => "skipped",
        /// A read, transaction, or write failed.
        Failed => "failed",
    }

    /// A managed registration change that leaves unrelated provider rows unchanged.
    pub enum AzureMlRegistrationOperation {
        /// Replace the managed rows and return their prior contents.
        Upsert => "upsert",
        /// Remove this model and remove its provider only when unreferenced.
        Remove => "remove",
        /// Restore the prior managed rows without changing unrelated entries.
        Restore => "restore",
    }

    /// Embedded package identity.
    pub(crate) enum CafeMetricsEmbeddedPackageIdentity {
        /// Development package.
        Dev => "dev",
        /// Release package.
        Release => "release",
    }

    /// Initial requested CLI launch intent, not the eventual selection.
    pub(crate) enum CafeMetricsLaunchScenario {
        /// Intentional new session.
        Fresh => "fresh",
        /// Explicit resume or continue.
        Resume => "resume",
        /// Undecided startup selection.
        Picker => "picker",
        /// Explicit remote entry.
        Remote => "remote",
        /// Restart manifest.
        Restart => "restart",
        /// Intent unavailable.
        UnknownValue => "unknown",
    }

    /// Terminal resume outcome.
    pub(crate) enum CafeMetricsResumeOutcome {
        /// Resumed.
        Success => "success",
        /// Recovered and resumed.
        Recovered => "recovered",
        /// Resume failed.
        Failed => "failed",
        /// No session found.
        NotFound => "not_found",
    }

    /// Bounded resume reason, without error text.
    pub(crate) enum CafeMetricsResumeReason {
        /// No detail.
        None => "none",
        /// Recovered event log.
        LogRecovered => "log_recovered",
        /// Corrupt event log.
        LogCorrupt => "log_corrupt",
        /// Legacy format.
        LegacyFormat => "legacy_format",
        /// Recovery I/O failed.
        RecoveryIo => "recovery_io",
        /// Hydration failed.
        Hydration => "hydration",
        /// Construction failed.
        Construction => "construction",
        /// Queue restore failed.
        Queue => "queue",
        /// Session not found.
        NotFound => "not_found",
    }

    /// Last resume phase.
    pub(crate) enum CafeMetricsResumeStage {
        /// Read the event log.
        EventLog => "event_log",
        /// Construct the session.
        Construction => "construction",
        /// Restore the queue.
        QueueRestore => "queue_restore",
        /// Resume complete.
        Complete => "complete",
    }

    /// Reason startup was refused.
    pub(crate) enum CafeMetricsStartRefusal {
        /// The process is offline.
        Offline => "offline",
        /// Unsupported platform.
        UnsupportedPlatform => "unsupportedPlatform",
        /// The process already started CAFE.
        AlreadyStarted => "alreadyStarted",
    }

    /// Explicit Agent Plugin compatibility declared by exact catalog tags. Clients must not infer these values from display text or other metadata.
    pub enum CatalogAgentPluginCompatibilityTag {
        /// The plugin contributes at least one GitHub Copilot Canvas.
        Canvas => "canvas",
        /// The plugin depends on Canvas for its intended functionality.
        CanvasOnly => "canvas-only",
        /// The plugin targets GitHub Copilot.
        GitHubCopilot => "github-copilot",
    }

    /// Typed installability state for an Agent Plugin candidate
    pub enum CatalogAgentPluginInstallability {
        /// The candidate carries complete, verified install data and the selected session may install it. Its install plan is present.
        Installable => "installable",
        /// The catalogue supplied no complete, verified install data, so no install target is offered.
        InstallDataUnavailable => "install-data-unavailable",
        /// Plugin installation is understood but disabled for the selected session.
        FeatureDisabled => "feature-disabled",
        /// Reserved for plugin formats this runtime cannot install. Every format surfaced today installs through a marketplace.
        NotInstallableKind => "not-installable-kind",
    }

    /// A kind of component an Agent Plugin contributes
    pub enum CatalogAgentPluginComponent {
        /// Custom agents.
        Agent => "agent",
        /// Slash commands.
        Command => "command",
        /// Skills.
        Skill => "skill",
        /// Hooks.
        Hook => "hook",
        /// Bundled MCP servers.
        McpServer => "mcp-server",
        /// Bundled LSP servers.
        LspServer => "lsp-server",
        /// Extensions.
        Extension => "extension",
        /// Canvases.
        Canvas => "canvas",
    }

    /// Discriminator for a materialisation install source
    pub enum CatalogAgentPluginMaterializationSourceKind {
        /// Install from Agent Finder's verified materialisation.
        Materialization => "materialization",
    }

    /// Discriminator for a marketplace install source
    pub enum CatalogAgentPluginMarketplaceSourceKind {
        /// Install from a plugin marketplace.
        Marketplace => "marketplace",
    }

    /// Discriminator for a repository install source
    pub enum CatalogAgentPluginRepositorySourceKind {
        /// Install directly from a GitHub repository.
        Repository => "repository",
    }

    /// Discriminator for an Agent Plugin candidate
    pub enum CatalogAgentPluginCandidateKind {
        /// An Agent Plugin.
        Plugin => "plugin",
    }

    /// Media type naming the plugin format of an Agent Plugin candidate. Values other than `application/vnd.github.copilot-plugin` appear only when the caller requires the agent-plugin-formats capability.
    pub enum CatalogAgentPluginMediaType {
        /// A GitHub Copilot Agent Plugin descriptor.
        ApplicationVndGitHubCopilotPlugin => "application/vnd.github.copilot-plugin",
        /// A Claude plugin descriptor (`.claude-plugin/plugin.json` layout).
        ApplicationVndAnthropicClaudePluginJson => "application/vnd.anthropic.claude-plugin+json",
        /// A portable Agent Plugin descriptor.
        ApplicationAgentPluginJson => "application/agent-plugin+json",
    }

    /// Typed installability state for an AI skill candidate
    pub enum CatalogAiSkillInstallability {
        /// This AI skill candidate carries verified materialisation metadata and the selected session may plan installation.
        Installable => "installable",
        /// Skill installation is understood but disabled for the selected session.
        FeatureDisabled => "feature-disabled",
        /// The candidate lacks verified materialisation metadata required for installation.
        MaterialisationUnavailable => "materialisation-unavailable",
        /// Policy refuses Skill installation for the selected session or authority.
        PolicyForbids => "policy-forbids",
        /// Compatibility value for discovery-only callers that did not negotiate Skill installation.
        NotInstallableKind => "not-installable-kind",
    }

    /// Discriminator for an AI skill candidate
    pub enum CatalogAiSkillCandidateKind {
        /// An AI skill.
        AiSkill => "ai-skill",
    }

    /// Canonical AI skill media type
    pub enum CatalogAiSkillMediaType {
        /// An AI skill card.
        ApplicationAiSkill => "application/ai-skill",
    }

    /// Whether an MCP server candidate can be planned for installation
    pub enum CatalogMcpServerInstallability {
        /// An install plan can be computed for this MCP server candidate.
        Installable => "installable",
        /// Policy forbids installing this MCP server candidate.
        NotInstallablePolicy => "not-installable-policy",
    }

    /// Discriminator for an MCP server candidate
    pub enum CatalogMcpServerCandidateKind {
        /// An MCP server.
        McpServer => "mcp-server",
    }

    /// What kind of resource a catalog candidate describes
    pub enum CatalogCandidateKind {
        /// An MCP server, which can be planned for installation.
        McpServer => "mcp-server",
        /// An AI skill, which is discoverable but not installable through this surface.
        AiSkill => "ai-skill",
        /// An inert Agent Plugin candidate, available only when explicitly requested.
        Plugin => "plugin",
    }

    /// Discriminator for an available feed entry
    pub enum CatalogFeedAvailableStatus {
        /// The entry's resource resolves and can be presented.
        Available => "available",
    }

    /// Discriminator for a feed entry filtered by trust tier
    pub enum CatalogFeedFilteredStatus {
        /// The entry's resource is not in a requested trust tier.
        Filtered => "filtered",
    }

    /// Why a feed entry cannot be presented
    pub enum CatalogFeedUnavailableReason {
        /// The identifier no longer resolves to a resource.
        NotFound => "not-found",
        /// The resource is of a kind this caller did not negotiate or this runtime does not support.
        UnsupportedKind => "unsupported-kind",
        /// The resource failed the same validation catalog.search applies, or repeats an earlier entry.
        InvalidResource => "invalid-resource",
    }

    /// Discriminator for an unavailable feed entry
    pub enum CatalogFeedUnavailableStatus {
        /// The entry's resource cannot be presented.
        Unavailable => "unavailable",
    }

    /// Service-computed trust tier currently emitted by Agent Finder. It is independent of search score, popularity, and client-side ranking.
    pub enum CatalogTrustTier {
        /// Tier one as assigned by the catalogue authority.
        T1 => "T1",
        /// Tier two as assigned by the catalogue authority.
        T2 => "T2",
    }

    /// Bounded refusal categories for planning from a materialisation reference.
    pub enum CatalogReferenceInstallationFailureReason {
        /// The selected session does not have the installation feature flag for the referenced kind enabled.
        FeatureDisabled => "feature-disabled",
        /// The request is unsupported or malformed.
        InvalidRequest => "invalid-request",
        /// The bounded operation limit was reached.
        OperationLimit => "operation-limit",
        /// Installation storage or admission is busy.
        Busy => "busy",
        /// The original host cannot receive human confirmation.
        ConfirmationUnavailable => "confirmation-unavailable",
        /// Existing authenticated session and host authority is unavailable.
        PolicyContextUnavailable => "policy-context-unavailable",
        /// Managed policy forbids installing this resource.
        PolicyBlocked => "policy-blocked",
        /// The materialisation reference is malformed or uses an unsupported schema version.
        InvalidReference => "invalid-reference",
        /// The materialisation descriptor could not be retrieved safely.
        DescriptorUnavailable => "descriptor-unavailable",
        /// Agent Finder has no materialisation for the referenced resource revision (HTTP 404).
        DescriptorNotFound => "descriptor-not-found",
        /// Agent Finder withdrew the referenced resource revision (HTTP 410).
        DescriptorWithdrawn => "descriptor-withdrawn",
        /// The materialisation descriptor failed validation.
        DescriptorInvalid => "descriptor-invalid",
        /// The retrieved descriptor does not match the referenced descriptor or bundle digest.
        DigestMismatch => "digest-mismatch",
        /// The referenced resource is a kind this runtime cannot install, or one whose installation capability the caller did not require.
        UnsupportedResource => "unsupported-resource",
        /// The resource's entrypoint could not be retrieved or verified.
        EntrypointUnavailable => "entrypoint-unavailable",
        /// GitHub rate limited retrieval from the pinned public source. Retry after retryAfterSeconds when present.
        SourceRateLimited => "source-rate-limited",
        /// No GitHub sign-in or credential is available, so the caller must sign in.
        NoCredential => "no-credential",
        /// Agent Finder refused the GitHub credential (HTTP 401, or a 403 without rate-limit evidence); the caller must sign in again.
        CredentialRejected => "credential-rejected",
        /// The Skill entrypoint is not a valid Skill.
        InvalidSkill => "invalid-skill",
        /// The plugin manifest is not a valid plugin manifest, or the bundle has another manifest that would take precedence over the reviewed one.
        InvalidPlugin => "invalid-plugin",
        /// The MCP server entrypoint is not a valid MCP server description. Reported only to callers that require catalog-reference-mcp-installation.
        InvalidMcpServer => "invalid-mcp-server",
        /// The MCP server offers no remote choice this runtime can install, such as one that only advertises a local, package or stdio transport. Reported only to callers that require catalog-reference-mcp-installation.
        UnsupportedChoice => "unsupported-choice",
        /// MCP install choices could not be enumerated, so nothing was planned. Reported only to callers that require catalog-reference-mcp-installation.
        PlanningUnavailable => "planning-unavailable",
        /// The entrypoint exceeds the bounded complete review size.
        ReviewTooLarge => "review-too-large",
        /// A resource with the same identity or install location already exists.
        AlreadyInstalled => "already-installed",
        /// A storage operation failed; nothing was installed.
        WriteFailed => "write-failed",
    }

    /// Kind of unconsumed catalog handle to discard.
    pub(crate) enum CatalogReleasableHandleKind {
        /// A search candidate handle.
        Candidate => "candidate",
        /// An installation plan handle.
        Plan => "plan",
    }

    /// Terminal outcome declared for a retained catalog selection group
    pub enum CatalogSelectionDecision {
        /// Choose the candidate named by selectionRef.
        Selected => "selected",
        /// Explicitly decline every candidate in the search.
        Declined => "declined",
        /// Cancel the selection interaction without choosing a candidate.
        Cancelled => "cancelled",
        /// Declare that the host's live interaction deadline elapsed while the reference remained valid.
        TimedOut => "timed-out",
    }

    /// Authority-computed exposure eligibility, kept separate from tier. The current tier-only Agent Finder response maps to `unknown`, never to a locally inferred eligibility.
    pub enum CatalogTrustEligibility {
        /// Eligible for default catalogue exposure.
        Default => "default",
        /// Eligible only when expanded or community results are requested.
        Expanded => "expanded",
        /// Not eligible for normal catalogue exposure.
        Hidden => "hidden",
        /// The authority did not supply an eligibility decision.
        UnknownValue => "unknown",
    }

    /// Bounded authority that supplied a catalogue trust observation
    pub enum CatalogTrustSource {
        /// GitHub Agent Finder supplied the trust field on its search result.
        AgentFinder => "agent-finder",
    }

    /// Schema version of the catalogue trust snapshot envelope
    pub enum CatalogTrustSnapshotSchemaVersion {
        /// Initial envelope carrying one bounded service tier or one explicit unavailable state.
        V1 => "v1",
    }

    /// The authority omitted trust metadata.
    pub enum CatalogTrustSnapshotAbsentStatus {
        /// The authority omitted trust metadata.
        Absent => "absent",
    }

    /// A recognised T1 or T2 service tier was observed.
    pub enum CatalogTrustSnapshotCurrentStatus {
        /// A recognised T1 or T2 service tier was observed.
        Current => "current",
    }

    /// The authority explicitly reported a downgraded assessment.
    pub enum CatalogTrustSnapshotDowngradedStatus {
        /// The authority explicitly reported a downgraded assessment.
        Downgraded => "downgraded",
    }

    /// The trust field was empty, unbounded, or had the wrong JSON type.
    pub enum CatalogTrustSnapshotMalformedStatus {
        /// The trust field was empty, unbounded, or had the wrong JSON type.
        Malformed => "malformed",
    }

    /// The authority explicitly revoked its assessment.
    pub enum CatalogTrustSnapshotRevokedStatus {
        /// The authority explicitly revoked its assessment.
        Revoked => "revoked",
    }

    /// The authority explicitly marked its assessment stale.
    pub enum CatalogTrustSnapshotStaleStatus {
        /// The authority explicitly marked its assessment stale.
        Stale => "stale",
    }

    /// The authority supplied a bounded trust value this runtime does not understand.
    pub enum CatalogTrustSnapshotUnsupportedStatus {
        /// The authority supplied a bounded trust value this runtime does not understand.
        Unsupported => "unsupported",
    }

    /// Whether a pending slash-command invocation effect was applied or cancelled by the host.
    pub enum CommandsInvocationEffectOutcome {
        /// The host applied the pending invocation effect.
        Applied => "applied",
        /// The host cancelled the pending invocation effect, so any provisional state must be reverted.
        Cancelled => "cancelled",
    }

    pub enum CommandsInvocationOrigin {
        Settings => "settings",
    }

    /// Runtime state a host waits for while it executes a queued command.
    pub enum QueuedCommandWaitRequirement {
        /// The host waits for managed policy to be published for the session's current account.
        ManagedPolicyPublished => "managed-policy-published",
    }

    /// Availability.
    pub enum ConnectorDiscoveryAvailability {
        /// Enabled.
        Enabled => "enabled",
        /// Disabled.
        Disabled => "disabled",
        /// Unavailable.
        Unavailable => "unavailable",
    }

    /// Closed set of public task kinds a connection can negotiate.
    pub enum TaskKind {
        /// Runtime-owned background agent task.
        Agent => "agent",
        /// Runtime-owned shell task.
        Shell => "shell",
        /// Client-owned externally executed task.
        Client => "client",
    }

    /// Controls how MCP tool result content is filtered: none leaves content unchanged, markdown sanitizes HTML while preserving Markdown-friendly output, and hidden_characters removes characters that can hide directives.
    pub enum ContentFilterMode {
        /// Leave MCP tool result content unchanged.
        None => "none",
        /// Sanitize HTML while preserving Markdown-friendly output.
        Markdown => "markdown",
        /// Remove characters that can hide directives.
        HiddenCharacters => "hidden_characters",
    }

    /// Stable credential-context failure categories, independent of the credential provider.
    pub enum CredentialContextErrorCode {
        /// The current owner has no usable credential.
        CredentialUnavailable => "credential_unavailable",
        /// The context, owner, or lease is no longer current.
        CredentialRevoked => "credential_revoked",
        /// The caller, destination, or requested credential use is not authorized.
        CredentialDenied => "credential_denied",
        /// The original owner failed to resolve a credential. This is not credential absence.
        CredentialResolutionFailed => "credential_resolution_failed",
    }

    /// Kind of caller-provided debug log entry.
    pub enum DebugCollectLogsEntryKind {
        /// Include a single server-local file.
        File => "file",
        /// Include files from a server-local directory recursively.
        Directory => "directory",
    }

    /// How a collected debug entry should be redacted before being staged.
    pub enum DebugCollectLogsRedaction {
        /// Redact the file as plain UTF-8 log text.
        PlainText => "plain-text",
        /// Redact each non-empty line as a session event JSON object, falling back to plain-text redaction for malformed lines.
        EventsJsonl => "events-jsonl",
        /// No redaction is applied. The caller must ensure any necessary redaction is performed before this call.
        None => "none",
    }

    /// Hook event name. Discovery emits the file-configurable subset; SDK callbacks additionally support callback-only events.
    pub enum HookType {
        /// Runs before a tool is invoked.
        PreToolUse => "preToolUse",
        /// Runs before an MCP tool is invoked.
        PreMcpToolCall => "preMcpToolCall",
        /// Runs after a tool completes successfully.
        PostToolUse => "postToolUse",
        /// Runs after a tool fails.
        PostToolUseFailure => "postToolUseFailure",
        /// Runs after the user submits a prompt.
        UserPromptSubmitted => "userPromptSubmitted",
        /// Runs after the runtime transforms the submitted prompt for the model, before it is added to session history.
        UserPromptTransformed => "userPromptTransformed",
        /// Runs when a session starts.
        SessionStart => "sessionStart",
        /// Runs when a session ends.
        SessionEnd => "sessionEnd",
        /// Runs when the agent encounters an error.
        ErrorOccurred => "errorOccurred",
        /// Runs when the agent stops.
        AgentStop => "agentStop",
        /// Runs when a subagent starts.
        SubagentStart => "subagentStart",
        /// Runs when a subagent stops.
        SubagentStop => "subagentStop",
        /// Runs before conversation context is compacted.
        PreCompact => "preCompact",
        /// Runs when the agent requests permission.
        PermissionRequest => "permissionRequest",
        /// Runs when the agent emits a notification.
        Notification => "notification",
    }

    /// Configuration tier that contributed a discovered hook action.
    pub enum HookOrigin {
        /// Hook loaded from user settings or the user's hook directory.
        User => "user",
        /// Hook loaded from repository settings or the repository hook directory.
        Repository => "repository",
        /// Hook provided by an enabled installed or explicit plugin. Projectless rows omit projectPath and do not expand a project directory.
        Plugin => "plugin",
        /// Hook enforced by centrally managed policy.
        Policy => "policy",
    }

    /// Interaction policy for host-owned Microsoft Entra acquisition.
    pub enum EntraTokenAcquireReason {
        /// Establish an identity; interaction is permitted if necessary.
        SignIn => "signIn",
        /// Renew the pinned identity silently; never select another account or prompt.
        Renewal => "renewal",
        /// Explicitly show account selection rather than satisfying identity selection from cache.
        ForceInteractive => "forceInteractive",
    }

    /// GitHub Mission Control compute kind.
    pub enum EnvironmentKind {
        /// A user-managed environment on a local machine.
        UserLocal => "user-local",
        /// A user-managed environment in a GitHub Codespace.
        UserCodespace => "user-codespace",
        /// A GitHub-managed environment backed by GitHub Actions.
        ManagedActions => "managed-actions",
        /// A GitHub-managed sandbox environment.
        ManagedSandbox => "managed-sandbox",
        /// A GitHub-managed cloud coding agent environment.
        ManagedCca => "managed-cca",
    }

    /// Agent-scope filter: 'primary' returns only main-agent events plus events whose type starts with 'subagent.' (matching the typed-subscription default behavior); 'all' returns events from all agents (matching wildcard-subscription behavior). Default is 'all' to preserve wildcard semantics for catch-up callers.
    pub enum EventsAgentScope {
        /// Return main-agent events and typed subagent lifecycle events.
        Primary => "primary",
        /// Return events from all agents.
        All => "all",
    }

    /// Original linked history or the self-contained active replay head.
    pub enum EventsReadView {
        /// Original events across linked journals, excluding checkpoint copies.
        History => "history",
        /// The active replay head, including checkpoint state, without predecessor journals.
        Replay => "replay",
    }

    /// Theme variant this icon is intended for
    pub enum ExternalToolTextResultForLlmContentResourceLinkIconTheme {
        /// Icon intended for light themes.
        Light => "light",
        /// Icon intended for dark themes.
        Dark => "dark",
    }

    /// Final acceptance-only upload outcome.
    pub(crate) enum FeedbackUploadStatus {
        /// Accepted for processing, not necessarily processed.
        Accepted => "accepted",
        /// Failed, possibly after partial transmission.
        Failed => "failed",
        /// Canceled locally, not proof of remote erasure.
        Canceled => "canceled",
    }

    /// Current phase of the archive upload.
    pub(crate) enum FeedbackUploadPhase {
        /// Waiting to start.
        Created => "created",
        /// Opening and hashing the saved archive.
        Packaging => "packaging",
        /// Creating the remote job.
        CreatingJob => "creating_job",
        /// Sending archive parts.
        StagingBlocks => "staging_blocks",
        /// Requesting service acceptance.
        CompletingJob => "completing_job",
        /// Stopping upload work.
        Canceling => "canceling",
        /// Accepted for processing.
        Accepted => "accepted",
        /// Upload failed.
        Failed => "failed",
        /// Upload canceled locally.
        Canceled => "canceled",
    }

    /// Identifies a local filesystem failure, not a network failure or retry decision.
    pub enum FetchFileErrorKind {
        FileSystem => "fileSystem",
    }

    /// The filesystem operation that failed while producing or cleaning up a response file.
    pub enum FetchFileOperation {
        /// Create the destination file without overwriting an existing path.
        Create => "create",
        /// Write decoded response bytes.
        Write => "write",
        /// Flush, synchronize, and close the completed file.
        Flush => "flush",
        /// Remove the incomplete response file.
        Remove => "remove",
    }

    /// HTTP redirect policy.
    pub enum FetchRedirect {
        /// Follow redirects, up to the transport's limit of 20.
        Follow => "follow",
        /// Follow only redirects within the original origin.
        SameOrigin => "sameOrigin",
        /// Return the redirect response without following it.
        Manual => "manual",
        /// Reject redirect responses.
        Error => "error",
    }

    /// How fetch.send delivers the HTTP response.
    pub enum FetchResponseMode {
        /// Return headers immediately. Read body chunks with fetch.read or cancel without reading.
        Stream => "stream",
        /// Return the complete UTF-8 response text.
        Text => "text",
        /// Write the response directly to a new caller-owned file on the runtime host.
        File => "file",
    }

    /// Shared HTTP engine failure categories. HTTP response statuses are not errors in this enumeration.
    pub enum FetchTransportErrorKind {
        /// An HTTP client request or response-body failure.
        Request => "request",
        /// The request deadline expired.
        Timeout => "timeout",
        /// A proxy tunnel failed.
        Tunnel => "tunnel",
        /// Proxy authentication failed.
        ProxyAuthentication => "proxy_authentication",
        /// A request or transport configuration is invalid.
        RequestConfiguration => "request_configuration",
        /// The response exceeded the caller's body limit.
        ResponseBodyLimit => "response_body_limit",
        /// The redirect policy or transport rejected a redirect.
        Redirect => "redirect",
        /// The request was canceled.
        Canceled => "canceled",
        /// The response stream is closed.
        StreamClosed => "stream_closed",
    }

    /// Scope of a rewind operation.
    pub enum HistoryRewindMode {
        /// Discard conversation events while leaving files unchanged.
        Conversation => "conversation",
        /// Discard conversation events and restore captured files changed by those turns.
        ConversationAndFiles => "conversation-and-files",
    }

    /// Private transition in an admitted host's credential lifecycle.
    pub enum HostCredentialLifecycleAction {
        /// Start a credential transaction for session creation or resume.
        Begin => "begin",
        /// Bind the transaction's registration to its session.
        Bind => "bind",
        /// Adopt the session's current registration.
        Adopt => "adopt",
        /// Restore a displaced registration after a failed transaction.
        Restore => "restore",
        /// Discard an unaccepted credential transaction.
        Discard => "discard",
        /// Accept the transaction and retain its session registration.
        Accept => "accept",
        /// Read the transaction's resolved auth information.
        Auth => "auth",
        /// Read a session's current credential registration.
        Session => "session",
        /// Release a session's credential registration.
        Release => "release",
        /// Restore a session's previous credential registration.
        RestoreSession => "restoreSession",
    }

    /// The cached host error-reporting policy. Pending means startup policy has not resolved. This does not describe network delivery.
    pub enum HostErrorReportingStatus {
        /// Startup policy resolution is incomplete.
        Pending => "pending",
        /// The host policy permits error reports.
        Enabled => "enabled",
        /// The host policy blocks error reports.
        Disabled => "disabled",
    }

    pub enum HostExitReason {
        /// The owner requested disposal.
        Disposed => "disposed",
        /// The hosting task or its SDK transport exited; this does not mean the runtime process exited.
        Exited => "exited",
        /// The owning SDK connection disconnected.
        OwnerDisconnected => "ownerDisconnected",
        /// The runtime is shutting down.
        RuntimeShutdown => "runtimeShutdown",
    }

    /// Non-prompting host-policy decision. Defer preserves the runtime's existing judge and permission-handler path.
    pub enum HostPolicyPreCheckDecision {
        /// Host policy settles the request as approved without prompting.
        Approve => "approve",
        /// The runtime continues through its existing judge and permission-handler path.
        Defer => "defer",
    }

    /// Byte transport for a runtime-owned protocol server.
    pub enum HostTransportKind {
        /// Bind a TCP listener; zero or omitted port selects an available port.
        Tcp => "tcp",
        /// Own the runtime process's standard input and output. Incomplete output prevents reuse until the process restarts.
        Stdio => "stdio",
    }

    /// Protocol served by a runtime-owned transport.
    pub enum HostTransportProtocol {
        /// Serve the SDK JSON-RPC protocol on the existing runtime engine.
        JsonRpc => "json-rpc",
        /// Serve Agent Client Protocol on the existing runtime engine.
        Acp => "acp",
    }

    /// Whether the target is a single file or a directory of instruction files
    pub enum InstructionDiscoveryPathKind {
        /// The target is a single instruction file.
        File => "file",
        /// The target is a directory that holds instruction files.
        Directory => "directory",
    }

    /// Which tier this target belongs to
    pub enum InstructionDiscoveryPathLocation {
        /// Instructions live in user-level configuration.
        User => "user",
        /// Instructions live in repository-level configuration.
        Repository => "repository",
        /// Instructions live under the current working directory.
        WorkingDirectory => "working-directory",
        /// Instructions live in plugin-provided configuration.
        Plugin => "plugin",
    }

    /// Active acquisition or removal stage.
    pub enum LocalModelOperation {
        /// Install the inference engine.
        Installing => "installing",
        /// Resolve the model and inspect existing files.
        Probing => "probing",
        /// Transfer the model files.
        Downloading => "downloading",
        /// Save or activate the model registration.
        Registering => "registering",
        /// Remove registration and files.
        Deleting => "deleting",
    }

    /// Log severity level. Determines how the message is displayed in the timeline. Defaults to "info".
    pub enum SessionLogLevel {
        /// Informational message.
        Info => "info",
        /// Warning message that may require attention.
        Warning => "warning",
        /// Error message describing a failure.
        Error => "error",
    }

    /// Structured MCP elicitation mode.
    pub enum McpElicitationFormMode {
        Form => "form",
    }

    /// Conflict handling for a semantic memory import.
    pub enum SemanticMemoryConflictPolicy {
        /// Skip duplicate or conflicting memories.
        Skip => "skip",
        /// Report duplicate or conflicting memories as failures.
        Error => "error",
    }

    /// Outcome for one validated semantic memory record.
    pub enum SemanticMemoryImportItemStatus {
        /// The dry run accepted the record without submission.
        Validated => "validated",
        /// The memory service accepted the record.
        Imported => "imported",
        /// The selected conflict policy skipped the record.
        Skipped => "skipped",
        /// Validation or submission failed for this record.
        Failed => "failed",
    }

    /// Selects which traffic a client's network callbacks serve.
    pub enum NetworkScope {
        /// Serve only requests made for this connection and its sessions.
        Connection => "connection",
        /// Also serve the runtime's shared background traffic. Only one connection at a time may claim this scope.
        Runtime => "runtime",
    }

    /// What the user did with a Next Action Prediction suggestion.
    pub enum NextActionInteractionAction {
        /// The client showed it.
        Shown => "shown",
        /// The user copied it into their input; this does not claim it was sent.
        Accepted => "accepted",
        /// The user dismissed it.
        Dismissed => "dismissed",
        /// The user sent or answered with it. Supply exactly one ordinary messageId or requestId; actual text is recovered from authoritative history, including for a recently ended suggestion.
        Applied => "applied",
    }

    pub enum ProtocolAppendMode {
        Append => "append",
    }

    pub enum ProtocolCustomizeMode {
        Customize => "customize",
    }

    pub enum ProtocolReplaceMode {
        Replace => "replace",
    }

    pub enum ProtocolStaticSectionAction {
        /// Replace the section content.
        Replace => "replace",
        /// Remove the section content.
        Remove => "remove",
        /// Append content to the section.
        Append => "append",
        /// Prepend content to the section.
        Prepend => "prepend",
    }

    /// Type of GitHub reference
    pub enum PushAttachmentGitHubReferenceType {
        /// GitHub issue reference.
        Issue => "issue",
        /// GitHub pull request reference.
        Pr => "pr",
        /// GitHub discussion reference.
        Discussion => "discussion",
    }

    /// How to deliver the message. `enqueue` (default) appends to the message queue. `immediate` interjects during an in-progress turn.
    pub enum SendMode {
        /// Append the message to the normal session queue.
        Enqueue => "enqueue",
        /// Interject the message during the in-progress turn.
        Immediate => "immediate",
    }

    /// Which repository settings file to edit.
    pub(crate) enum RepoSettingsEditScope {
        /// The shared repository settings file.
        Repo => "repo",
        /// The local repository settings file.
        Local => "local",
    }

    /// A session-scoped sandbox transition applied while handling a slash command
    pub enum SandboxSessionChange {
        /// The sandbox is off for the rest of this session; nothing was persisted and a new session starts from saved and managed policy.
        Disabled => "disabled",
        /// The sandbox is enabled for this session; nothing was persisted.
        Restored => "restored",
    }

    /// Representation of content submitted to the runtime redaction filter.
    pub enum SecretFilterFormat {
        /// Redacts plain text.
        Text => "text",
        /// Redacts decoded JSON values. Malformed JSON uses plain-text redaction.
        Json => "json",
    }

    /// How long a message in a `session.sendMessages` batch stays in the conversation.
    pub enum SendMessageLifetime {
        /// Stays in the conversation history for later turns. This is the default when no lifetime is supplied.
        Session => "session",
        /// Applies only to the agent turn the batch starts and is never persisted.
        Turn => "turn",
    }

    /// Where a host instruction is placed relative to the conversation before its batch.
    pub enum SendMessagePosition {
        /// Before the existing conversation, after the runtime system prefix. Requires turn lifetime.
        Start => "start",
        /// In the appended portion, in submitted batch order.
        End => "end",
    }

    /// Model-facing role of a message in a `session.sendMessages` batch.
    pub enum SendMessageRole {
        /// Ordinary user prompt. This is the default when no role is supplied.
        User => "user",
        /// System instruction supplied by the owning host.
        System => "system",
        /// Developer instruction supplied by the owning host.
        Developer => "developer",
    }

    /// Signal to send (default: SIGTERM)
    pub enum ShellKillSignal {
        /// Request graceful process termination.
        SIGTERM => "SIGTERM",
        /// Forcefully terminate the process.
        SIGKILL => "SIGKILL",
        /// Send an interrupt signal to the process.
        SIGINT => "SIGINT",
    }

    /// User's choice for auto-mode switching: yes (allow this turn), yes_always (allow + persist as setting), or no (decline).
    pub enum UIAutoModeSwitchResponse {
        /// Allow the automatic mode switch for this turn.
        Yes => "yes",
        /// Allow this mode switch and persist the preference.
        YesAlways => "yes_always",
        /// Decline the automatic mode switch.
        No => "no",
    }

    /// Numeric type accepted by the field.
    pub enum UIElicitationSchemaPropertyNumberType {
        /// Any JSON number.
        Number => "number",
        /// Integer JSON number.
        Integer => "integer",
    }

    /// Optional format hint that constrains the accepted input.
    pub enum UIElicitationSchemaPropertyStringFormat {
        /// Email address string format.
        Email => "email",
        /// URI string format.
        Uri => "uri",
        /// Calendar date string format.
        Date => "date",
        /// Date-time string format.
        DateTime => "date-time",
    }

    /// User action selected for an exhausted session limit.
    pub enum UISessionLimitsExhaustedResponseAction {
        /// Increase the current max by an exact AI Credits amount.
        Add => "add",
        /// Set a new absolute max AI Credits value.
        Set => "set",
        /// Remove the current session limit.
        Unset => "unset",
        /// Leave the limit unchanged and cancel the blocked model request.
        Cancel => "cancel",
    }
}

constant_enum! {
    /// Agent metadata generation outcome.
    pub(crate) enum AgentMetadataGenerationResultSuccessKind { Success => "success" }

    /// Agent metadata generation outcome.
    pub(crate) enum AgentMetadataGenerationResultErrorKind { Error => "error" }

    /// Discriminator: child_process.spawn itself failed
    pub enum AgentRegistrySpawnErrorKind { SpawnError => "spawn-error" }

    /// Discriminator: spawn succeeded but child never registered
    pub enum AgentRegistrySpawnRegistryTimeoutKind { RegistryTimeout => "registry-timeout" }

    /// Discriminator: managed-server child spawned successfully
    pub enum AgentRegistrySpawnSpawnedKind { Spawned => "spawned" }

    /// Discriminator: synchronous pre-validation rejected the request
    pub enum AgentRegistrySpawnValidationErrorKind { ValidationError => "validation-error" }

    /// Agent file creation outcome.
    pub enum AgentsCreateFileResultSuccessKind { Success => "success" }

    /// Agent file creation outcome.
    pub enum AgentsCreateFileResultErrorKind { Error => "error" }

    /// Agent Markdown validation outcome.
    pub(crate) enum AgentsParseMarkdownResultSuccessKind { Success => "success" }

    /// Agent Markdown validation outcome.
    pub(crate) enum AgentsParseMarkdownResultErrorKind { Error => "error" }

    /// Outgoing AHP transport discriminator.
    pub enum AhpConnectionTransportDirectKind { Direct => "direct" }

    /// Outgoing AHP transport discriminator.
    pub enum AhpConnectionTransportMissionControlKind { MissionControl => "missionControl" }

    /// Outgoing AHP event discriminator.
    pub enum AhpConnectionEventStateKind { State => "state" }

    /// Outgoing AHP event discriminator.
    pub enum AhpConnectionEventProjectedKind { Projected => "projected" }

    /// Attachment type discriminator
    pub enum AttachmentBlobType { Blob => "blob" }

    /// Attachment type discriminator
    pub enum AttachmentDirectoryType { Directory => "directory" }

    /// Attachment type discriminator
    pub enum AttachmentExtensionContextType { ExtensionContext => "extension_context" }

    /// Attachment type discriminator
    pub enum AttachmentFileType { File => "file" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubActionsJobType { GitHubActionsJob => "github_actions_job" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubCommitType { GitHubCommit => "github_commit" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubFileType { GitHubFile => "github_file" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubFileDiffType { GitHubFileDiff => "github_file_diff" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubReleaseType { GitHubRelease => "github_release" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubRepositoryType { GitHubRepository => "github_repository" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubSnippetType { GitHubSnippet => "github_snippet" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubTreeComparisonType { GitHubTreeComparison => "github_tree_comparison" }

    /// Attachment type discriminator
    pub enum AttachmentGitHubUrlType { GitHubUrl => "github_url" }

    /// Attachment type discriminator
    pub enum AttachmentSelectionType { Selection => "selection" }

    /// Attachment type discriminator.
    pub enum AttachmentSessionReferenceType { SessionReference => "session_reference" }

    pub enum CafeMetricsResolveAdmissionRequestSuccessKind { Success => "success" }

    pub enum CafeMetricsResolveAdmissionRequestFailedKind { Failed => "failed" }

    pub enum CafeMetricsResolveAdmissionResultAppliedKind { Applied => "applied" }

    pub enum CafeMetricsResolveAdmissionResultNotStartedKind { NotStarted => "not-started" }

    pub enum CafeMetricsResolveAdmissionResultAlreadyResolvedKind { AlreadyResolved => "already-resolved" }

    pub enum CafeMetricsResolveAdmissionResultShutdownKind { Shutdown => "shutdown" }

    /// Discriminator: the card is URL-backed, and carries no embedded data
    pub enum CatalogCandidateSourceUrlKind { Url => "url" }

    /// Discriminator: the card is embedded, and carries no URL
    pub enum CatalogCandidateSourceEmbeddedKind { Embedded => "embedded" }

    /// Discriminator: the feed was retrieved
    pub enum CatalogGetGeneratedFeedSucceededKind { Succeeded => "succeeded" }

    /// Discriminator: the feed was retrieved
    pub enum CatalogGetSavedFeedSucceededKind { Succeeded => "succeeded" }

    /// Reference planning outcome discriminator naming the planned kind.
    pub enum CatalogReferenceInstallationOutcomeSkillInstallPlannedKind { SkillInstallPlanned => "skill-install-planned" }

    /// Reference planning outcome discriminator naming the planned kind.
    pub enum CatalogReferenceInstallationOutcomePluginInstallPlannedKind { PluginInstallPlanned => "plugin-install-planned" }

    /// Reference planning outcome discriminator naming the planned kind.
    pub enum CatalogReferenceInstallationOutcomeMcpInstallPlannedKind { McpInstallPlanned => "mcp-install-planned" }

    /// Reference planning outcome discriminator naming the planned kind.
    pub enum CatalogReferenceInstallationOutcomeRefusedKind { Refused => "refused" }

    /// Discriminator: handled planning outcome.
    pub enum CatalogReferenceInstallationResultOutcomeKind { Outcome => "outcome" }

    /// Discriminator: the search completed
    pub enum CatalogSearchSucceededKind { Succeeded => "succeeded" }

    /// Discriminator: an unsupported candidate kind was requested
    pub enum CatalogUnsupportedKindErrorKind { UnsupportedKind => "unsupported-kind" }

    /// Discriminator: selection was cancelled
    pub enum CatalogSelectionCancelledKind { Cancelled => "cancelled" }

    /// Discriminator: the candidates were declined
    pub enum CatalogSelectionDeclinedKind { Declined => "declined" }

    /// Discriminator for this typed selection rejection
    pub enum CatalogSelectionForeignKind { Foreign => "foreign" }

    /// Discriminator for this typed selection rejection
    pub enum CatalogSelectionInvalidKind { Invalid => "invalid" }

    /// Discriminator for this typed selection rejection
    pub enum CatalogSelectionReplayedKind { Replayed => "replayed" }

    /// Discriminator: one candidate was selected
    pub enum CatalogSelectionSelectedKind { Selected => "selected" }

    /// Discriminator: the host's live interaction timed out
    pub enum CatalogSelectionTimedOutKind { TimedOut => "timed-out" }

    /// Discriminator for this typed selection rejection
    pub enum CatalogSelectionStaleKind { Stale => "stale" }

    /// Discriminator for this typed selection rejection
    pub enum CatalogSelectionWrongKindKind { WrongKind => "wrong-kind" }

    /// The service is connected and the session MCP graph was reconciled.
    pub enum ConnectorConnectResultConnectedKind { Connected => "connected" }

    /// Host-owned consent is required before bounded continuation can complete.
    pub enum ConnectorConnectResultConsentRequiredKind { ConsentRequired => "consent_required" }

    /// The service is still completing the connection without a consent URL.
    pub enum ConnectorConnectResultPendingKind { Pending => "pending" }

    /// Destination variant discriminator.
    pub enum DebugCollectLogsDestinationArchiveKind { Archive => "archive" }

    /// Destination variant discriminator.
    pub enum DebugCollectLogsDestinationDirectoryKind { Directory => "directory" }

    /// Answered question kind discriminator.
    pub enum DecisionAnswerBooleanKind { Boolean => "boolean" }

    /// Answered question kind discriminator.
    pub enum DecisionAnswerChoiceKind { Choice => "choice" }

    /// Answered question kind discriminator.
    pub enum DecisionAnswerScoreKind { Score => "score" }

    /// Answered question kind discriminator.
    pub enum DecisionAnswerRefusedKind { Refused => "refused" }

    /// Context format discriminator.
    pub enum DecisionContextTextKind { Text => "text" }

    /// Context format discriminator.
    pub enum DecisionContextJsonKind { Json => "json" }

    /// Question kind discriminator.
    pub enum DecisionQuestionBooleanKind { Boolean => "boolean" }

    /// Question kind discriminator.
    pub enum DecisionQuestionChoiceKind { Choice => "choice" }

    /// Question kind discriminator.
    pub enum DecisionQuestionScoreKind { Score => "score" }

    /// Controller delegate result or error classification.
    pub enum EmbedderAgentRegistrySpawnResultResultKind { Result => "result" }

    /// Controller delegate result or error classification.
    pub enum EmbedderAgentRegistrySpawnResultResponseKind { Response => "response" }

    /// Controller delegate result or error classification.
    pub enum EmbedderAgentRegistrySpawnResultMessageKind { Message => "message" }

    /// Controller delegate result or error classification.
    pub enum EmbedderAgentRegistrySpawnResultUnexpectedKind { Unexpected => "unexpected" }

    /// Entra identity or resource-token acquisition discriminator.
    pub enum EntraTokenAcquireRequestIdentityKind { Identity => "identity" }

    /// Entra identity or resource-token acquisition discriminator.
    pub enum EntraTokenAcquireRequestTokenKind { Token => "token" }

    /// Entra acquisition response variant discriminator.
    pub enum EntraTokenAcquireResultIdentityKind { Identity => "identity" }

    /// Entra acquisition response variant discriminator.
    pub enum EntraTokenAcquireResultTokenKind { Token => "token" }

    /// Entra acquisition response variant discriminator.
    pub enum EntraTokenAcquireResultUnavailableKind { Unavailable => "unavailable" }

    /// Entra acquisition response variant discriminator.
    pub enum EntraTokenAcquireResultCancelledKind { Cancelled => "cancelled" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentAudioType { Audio => "audio" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentImageType { Image => "image" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentResourceType { Resource => "resource" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentResourceLinkType { ResourceLink => "resource_link" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentShellExitType { ShellExit => "shell_exit" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentTerminalType { Terminal => "terminal" }

    /// Content block type discriminator
    pub enum ExternalToolTextResultForLlmContentTextType { Text => "text" }

    /// Discriminator for successful pure validation, not launch authorization.
    pub enum HostAgentRegistrySpawnPreparedKind { Prepared => "prepared" }

    /// Rendered cleanup error or a native error from failed rendering.
    pub(crate) enum HostSessionCleanupErrorRenderedKind { Rendered => "rendered" }

    /// Rendered cleanup error or a native error from failed rendering.
    pub(crate) enum HostSessionCleanupErrorRenderingFailureKind { RenderingFailure => "renderingFailure" }

    /// A callback failed at the Node native boundary.
    pub(crate) enum HostSessionCleanupRenderingFailureKind { Napi => "napi" }

    /// Constant value. Always "github".
    pub enum InstalledPluginSourceGitHubSource { GitHub => "github" }

    /// Constant value. Always "local".
    pub enum InstalledPluginSourceLocalSource { Local => "local" }

    /// Constant value. Always "url".
    pub enum InstalledPluginSourceUrlSource { Url => "url" }

    /// Local disk requirement evaluation.
    pub enum LocalModelDiskRequirementUnknownKind { Unknown => "unknown" }

    /// Local disk requirement evaluation.
    pub enum LocalModelDiskRequirementOkKind { Ok => "ok" }

    /// Local disk requirement evaluation.
    pub enum LocalModelDiskRequirementInsufficientKind { Insufficient => "insufficient" }

    /// Graphics memory requirement evaluation.
    pub enum LocalModelGpuRequirementUnknownKind { Unknown => "unknown" }

    /// Graphics memory requirement evaluation.
    pub enum LocalModelGpuRequirementUnspecifiedKind { Unspecified => "unspecified" }

    /// Graphics memory requirement evaluation.
    pub enum LocalModelGpuRequirementOkKind { Ok => "ok" }

    /// Graphics memory requirement evaluation.
    pub enum LocalModelGpuRequirementInsufficientKind { Insufficient => "insufficient" }

    /// Effective local installation or transfer state.
    pub enum LocalModelStatusNotDownloadedKind { NotDownloaded => "not-downloaded" }

    /// Effective local installation or transfer state.
    pub enum LocalModelStatusDownloadedKind { Downloaded => "downloaded" }

    /// Effective local installation or transfer state.
    pub enum LocalModelStatusDownloadingKind { Downloading => "downloading" }

    /// Attachment type discriminator
    pub enum PushAttachmentBlobType { Blob => "blob" }

    /// Attachment type discriminator
    pub enum PushAttachmentDirectoryType { Directory => "directory" }

    /// Attachment type discriminator
    pub enum PushAttachmentFileType { File => "file" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubActionsJobType { GitHubActionsJob => "github_actions_job" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubCommitType { GitHubCommit => "github_commit" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubFileType { GitHubFile => "github_file" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubFileDiffType { GitHubFileDiff => "github_file_diff" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubReleaseType { GitHubRelease => "github_release" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubRepositoryType { GitHubRepository => "github_repository" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubSnippetType { GitHubSnippet => "github_snippet" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubTreeComparisonType { GitHubTreeComparison => "github_tree_comparison" }

    /// Attachment type discriminator
    pub enum PushAttachmentGitHubUrlType { GitHubUrl => "github_url" }

    /// Attachment type discriminator
    pub enum PushAttachmentSelectionType { Selection => "selection" }

    /// Output format discriminator. Currently only json_schema is supported.
    pub enum ResponseFormatType { JsonSchema => "json_schema" }

    /// Output format discriminator. Currently only json_schema is supported.
    pub enum SendMessagesRequestResponseFormatType { JsonSchema => "json_schema" }

    /// Output format discriminator. Currently only json_schema is supported.
    pub enum SendRequestResponseFormatType { JsonSchema => "json_schema" }

    /// Discriminator for an add-timeline-entry result.
    pub enum SlashCommandAddTimelineEntryResultKind { AddTimelineEntry => "add-timeline-entry" }

    /// Agent prompt result discriminator
    pub enum SlashCommandAgentPromptResultKind { AgentPrompt => "agent-prompt" }

    /// Completed result discriminator
    pub enum SlashCommandCompletedResultKind { Completed => "completed" }

    /// Text result discriminator
    pub enum SlashCommandTextResultKind { Text => "text" }

    /// Select subcommand result discriminator
    pub enum SlashCommandSelectSubcommandResultKind { SelectSubcommand => "select-subcommand" }

    /// Discriminator for a model-picker dialog.
    pub enum SlashCommandModelPickerDialogKind { ModelPicker => "model-picker" }

    /// Discriminator for a show-dialog result.
    pub enum SlashCommandShowDialogResultKind { ShowDialog => "show-dialog" }

    /// Discriminator for a set-model result.
    pub enum SlashCommandSetModelResultKind { SetModel => "set-model" }

    /// Discriminator for a set-plan-model result.
    pub enum SlashCommandSetPlanModelResultKind { SetPlanModel => "set-plan-model" }

    /// Type discriminator. Always "array".
    pub enum UIElicitationArrayAnyOfFieldType { Array => "array" }

    /// Type discriminator. Always "string".
    pub enum UIElicitationArrayEnumFieldItemsType { String => "string" }

    /// Type discriminator. Always "array".
    pub enum UIElicitationArrayEnumFieldType { Array => "array" }

    /// Schema type indicator (always 'object')
    pub enum UIElicitationSchemaType { Object => "object" }

    /// Type discriminator. Always "boolean".
    pub enum UIElicitationSchemaPropertyBooleanType { Boolean => "boolean" }

    /// Type discriminator. Always "string".
    pub enum UIElicitationSchemaPropertyStringType { String => "string" }

    /// Type discriminator. Always "string".
    pub enum UIElicitationStringEnumFieldType { String => "string" }

    /// Type discriminator. Always "string".
    pub enum UIElicitationStringOneOfFieldType { String => "string" }
}

/// The validated metadata or the existing model-generation error.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum AgentMetadataGenerationResult {
    Success(AgentMetadataGenerationResultSuccess),
    Error(AgentMetadataGenerationResultError),
}

/// Outcome of an agentRegistry.spawn call.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentRegistrySpawnResult {
    Spawned(AgentRegistrySpawnSpawned),
    SpawnError(AgentRegistrySpawnError),
    RegistryTimeout(AgentRegistrySpawnRegistryTimeout),
    ValidationError(AgentRegistrySpawnValidationError),
}

/// The outcome of agent file creation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentsCreateFileResult {
    Success(AgentsCreateFileResultSuccess),
    Error(AgentsCreateFileResultError),
}

/// The parser outcome, including warnings or an accumulated validation error.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum AgentsParseMarkdownResult {
    Success(AgentsParseMarkdownResultSuccess),
    Error(AgentsParseMarkdownResultError),
}

/// Transport selected for an outgoing connection.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AhpConnectionTransport {
    Direct(AhpConnectionTransportDirect),
    MissionControl(AhpConnectionTransportMissionControl),
}

/// An event from the runtime-owned protocol engine.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AhpConnectionEvent {
    State(AhpConnectionEventState),
    Projected(AhpConnectionEventProjected),
}

/// Immutable release lookup result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum CafeMetricsResolveAdmissionRequest {
    Success(CafeMetricsResolveAdmissionRequestSuccess),
    Failed(CafeMetricsResolveAdmissionRequestFailed),
}

/// Admission result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum CafeMetricsResolveAdmissionResult {
    Applied(CafeMetricsResolveAdmissionResultApplied),
    NotStarted(CafeMetricsResolveAdmissionResultNotStarted),
    AlreadyResolved(CafeMetricsResolveAdmissionResultAlreadyResolved),
    Shutdown(CafeMetricsResolveAdmissionResultShutdown),
}

/// One place an Agent Plugin can install from: Agent Finder's materialisation, a marketplace, or a GitHub repository. Each variant carries only its own fields.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogAgentPluginInstallSource {
    Materialization(CatalogAgentPluginMaterializationSource),
    Marketplace(CatalogAgentPluginMarketplaceSource),
    Repository(CatalogAgentPluginRepositorySource),
}

/// Where a candidate's card came from. Exactly one of a URL or embedded data: the union has no variant carrying both, and no variant carrying neither, so the rule holds structurally rather than by validation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogCandidateSource {
    Url(CatalogCandidateSourceUrl),
    Embedded(CatalogCandidateSourceEmbedded),
}

/// One inert catalog result, represented as an MCP server, discovery-only AI skill, or opt-in Agent Plugin variant so kind, media type, provenance, and available operations cannot contradict each other.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogCandidate {
    McpServer(CatalogMcpServerCandidate),
    AiSkill(CatalogAiSkillCandidate),
    Plugin(CatalogAgentPluginCandidate),
}

/// One feed entry, in its feed position. Only available entries carry a candidate.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogFeedEntry {
    Available(CatalogFeedAvailableEntry),
    Unavailable(CatalogFeedUnavailableEntry),
    Filtered(CatalogFeedFilteredEntry),
}

/// Planning outcome for a materialisation reference. A plan names its kind, so the caller applies it with that kind's apply method.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogReferenceInstallationOutcome {
    SkillInstallPlanned(CatalogReferenceInstallationOutcomeSkillInstallPlanned),
    PluginInstallPlanned(CatalogReferenceInstallationOutcomePluginInstallPlanned),
    McpInstallPlanned(CatalogReferenceInstallationOutcomeMcpInstallPlanned),
    Refused(CatalogReferenceInstallationOutcomeRefused),
}

/// Planning result for a materialisation reference with the honoured contract, or a typed refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogReferenceInstallationResult {
    Outcome(CatalogReferenceInstallationResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    NetworkFailure(CatalogNetworkFailureError),
}

/// Outcome of catalog.getGeneratedFeed: the feed with its entries, or one typed refusal. An entry that cannot be presented never fails the feed.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogResourceGeneratedFeedResult {
    Succeeded(CatalogGetGeneratedFeedSucceeded),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    AuthenticationRequired(CatalogAuthenticationRequiredError),
    PolicyRejected(CatalogPolicyRejectedError),
    NetworkFailure(CatalogNetworkFailureError),
    UnsafeRetrieval(CatalogUnsafeRetrievalError),
    MalformedCard(CatalogMalformedCardError),
    Unavailable(CatalogUnavailableError),
}

/// Outcome of catalog.getSavedFeed: the feed with its entries, or one typed refusal. An entry that cannot be presented never fails the feed.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogResourceSavedFeedResult {
    Succeeded(CatalogGetSavedFeedSucceeded),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    AuthenticationRequired(CatalogAuthenticationRequiredError),
    PolicyRejected(CatalogPolicyRejectedError),
    NetworkFailure(CatalogNetworkFailureError),
    UnsafeRetrieval(CatalogUnsafeRetrievalError),
    MalformedCard(CatalogMalformedCardError),
    Unavailable(CatalogUnavailableError),
}

/// Outcome of catalog.search or catalog.recommend: either bounded inert candidates, or one typed refusal. Never a partial success.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogSearchResult {
    Succeeded(CatalogSearchSucceeded),
    NegotiationRefused(CatalogNegotiationRefusedError),
    UnsupportedKind(CatalogUnsupportedKindError),
    InvalidRequest(CatalogInvalidRequestError),
    AuthenticationRequired(CatalogAuthenticationRequiredError),
    PolicyRejected(CatalogPolicyRejectedError),
    NetworkFailure(CatalogNetworkFailureError),
    UnsafeRetrieval(CatalogUnsafeRetrievalError),
    MalformedCard(CatalogMalformedCardError),
    ContractViolation(CatalogContractViolationError),
    Unavailable(CatalogUnavailableError),
}

/// Typed outcome of catalog.select. Only the selected host result carries a fresh candidate handle; the model-facing projection removes both that handle and searchId.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogSelectionResult {
    Selected(CatalogSelectionSelected),
    Declined(CatalogSelectionDeclined),
    Cancelled(CatalogSelectionCancelled),
    TimedOut(CatalogSelectionTimedOut),
    Invalid(CatalogSelectionInvalid),
    Stale(CatalogSelectionStale),
    Replayed(CatalogSelectionReplayed),
    Foreign(CatalogSelectionForeign),
    WrongKind(CatalogSelectionWrongKind),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    Unavailable(CatalogUnavailableError),
}

/// Typed result of initiating or continuing a Connector connection.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConnectorConnectResult {
    Connected(ConnectorConnectResultConnected),
    ConsentRequired(ConnectorConnectResultConsentRequired),
    Pending(ConnectorConnectResultPending),
}

/// Result of reloading a customization component.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum CustomizationReloadStatus {
    /// The component was refreshed successfully.
    Reloaded,
    /// The component was not configured, loaded, or eligible for refresh.
    Skipped,
    /// The component could not be refreshed; other components may still reload.
    Failed,
    /// Unknown variant for forward compatibility.
    Unknown(String),
}

impl Default for CustomizationReloadStatus {
    fn default() -> Self {
        Self::Unknown("unknown".to_owned())
    }
}

impl From<String> for CustomizationReloadStatus {
    fn from(value: String) -> Self {
        match value.as_str() {
            "reloaded" => Self::Reloaded,
            "skipped" => Self::Skipped,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        }
    }
}

impl From<CustomizationReloadStatus> for String {
    fn from(value: CustomizationReloadStatus) -> Self {
        match value {
            CustomizationReloadStatus::Reloaded => "reloaded".to_owned(),
            CustomizationReloadStatus::Skipped => "skipped".to_owned(),
            CustomizationReloadStatus::Failed => "failed".to_owned(),
            CustomizationReloadStatus::Unknown(value) => value,
        }
    }
}

/// Component of session customization discovery.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum CustomizationReloadSubsystem {
    /// Repository metadata and working-directory context.
    RepositoryContext,
    /// Session instructions and their cached dynamic context.
    Instructions,
    /// Discovered plugin configuration.
    Plugins,
    /// Configured session and plugin hooks.
    Hooks,
    /// Discovered skills.
    Skills,
    /// Discovered custom agents.
    Agents,
    /// Loaded MCP server configuration.
    Mcp,
    /// Configured session extensions.
    Extensions,
    /// Unknown variant for forward compatibility.
    Unknown(String),
}

impl Default for CustomizationReloadSubsystem {
    fn default() -> Self {
        Self::Unknown("unknown".to_owned())
    }
}

impl From<String> for CustomizationReloadSubsystem {
    fn from(value: String) -> Self {
        match value.as_str() {
            "repositoryContext" => Self::RepositoryContext,
            "instructions" => Self::Instructions,
            "plugins" => Self::Plugins,
            "hooks" => Self::Hooks,
            "skills" => Self::Skills,
            "agents" => Self::Agents,
            "mcp" => Self::Mcp,
            "extensions" => Self::Extensions,
            _ => Self::Unknown(value),
        }
    }
}

impl From<CustomizationReloadSubsystem> for String {
    fn from(value: CustomizationReloadSubsystem) -> Self {
        match value {
            CustomizationReloadSubsystem::RepositoryContext => "repositoryContext".to_owned(),
            CustomizationReloadSubsystem::Instructions => "instructions".to_owned(),
            CustomizationReloadSubsystem::Plugins => "plugins".to_owned(),
            CustomizationReloadSubsystem::Hooks => "hooks".to_owned(),
            CustomizationReloadSubsystem::Skills => "skills".to_owned(),
            CustomizationReloadSubsystem::Agents => "agents".to_owned(),
            CustomizationReloadSubsystem::Mcp => "mcp".to_owned(),
            CustomizationReloadSubsystem::Extensions => "extensions".to_owned(),
            CustomizationReloadSubsystem::Unknown(value) => value,
        }
    }
}

/// Destination for the session debug bundle.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DebugCollectLogsDestination {
    Archive(DebugCollectLogsDestinationArchive),
    Directory(DebugCollectLogsDestinationDirectory),
}

/// The answer to one question. Probabilities are normalized the same way for every backend.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DecisionAnswer {
    Boolean(DecisionAnswerBoolean),
    Choice(DecisionAnswerChoice),
    Score(DecisionAnswerScore),
    Refused(DecisionAnswerRefused),
}

/// Context shared by every question in a request.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DecisionContext {
    Text(DecisionContextText),
    Json(DecisionContextJson),
}

/// Why a decisions request failed.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum DecisionErrorKind {
    /// The decisions feature is disabled for this runtime.
    NotEnabled,
    /// No usable decision model: unknown id, not entitled, or rejected by the backend.
    NoModel,
    /// No account, or the backend rejected its credential.
    Unauthenticated,
    /// The request is malformed or breaks a limit other than size.
    InvalidRequest,
    /// The request is over a size limit.
    TooLarge,
    /// The backend answered with something that breaks the answer rules.
    UpstreamProtocol,
    /// The backend is rate limiting this account.
    RateLimited,
    /// The deadline passed.
    Timeout,
    /// The backend could not be reached or failed.
    Unavailable,
    /// Too many decisions requests are already running or waiting on this connection.
    Overloaded,
    /// Unknown variant for forward compatibility.
    #[default]
    Unknown,
    /// Provider-advertised identifier, retained verbatim.
    Custom(String),
}
impl DecisionErrorKind {
    /// Returns the wire value without losing unknown values.
    pub fn as_str(&self) -> &str {
        match self {
            Self::NotEnabled => "notEnabled",
            Self::NoModel => "noModel",
            Self::Unauthenticated => "unauthenticated",
            Self::InvalidRequest => "invalidRequest",
            Self::TooLarge => "tooLarge",
            Self::UpstreamProtocol => "upstreamProtocol",
            Self::RateLimited => "rateLimited",
            Self::Timeout => "timeout",
            Self::Unavailable => "unavailable",
            Self::Overloaded => "overloaded",
            Self::Unknown => "Unknown",
            Self::Custom(value) => value,
        }
    }
}
impl Serialize for DecisionErrorKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecisionErrorKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "notEnabled" => Self::NotEnabled,
            "noModel" => Self::NoModel,
            "unauthenticated" => Self::Unauthenticated,
            "invalidRequest" => Self::InvalidRequest,
            "tooLarge" => Self::TooLarge,
            "upstreamProtocol" => Self::UpstreamProtocol,
            "rateLimited" => Self::RateLimited,
            "timeout" => Self::Timeout,
            "unavailable" => Self::Unavailable,
            "overloaded" => Self::Overloaded,
            _ => Self::Custom(value),
        })
    }
}

/// One question for the decision model to answer about the context.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DecisionQuestion {
    Boolean(DecisionQuestionBoolean),
    Choice(DecisionQuestionChoice),
    Score(DecisionQuestionScore),
}

/// Reply from the original controller's process-launch delegate.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmbedderAgentRegistrySpawnResult {
    Result(EmbedderAgentRegistrySpawnResultResult),
    Response(EmbedderAgentRegistrySpawnResultResponse),
    Message(EmbedderAgentRegistrySpawnResultMessage),
    Unexpected(EmbedderAgentRegistrySpawnResultUnexpected),
}

/// Requests a host-selected Entra identity or a resource token for that exact identity. Host account ids are opaque and distinct from runtime account-selection ids.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EntraTokenAcquireRequest {
    Identity(EntraTokenAcquireRequestIdentity),
    Token(EntraTokenAcquireRequestToken),
}

/// Host response to Entra acquisition. Unavailable, cancellation and errors are terminal: the runtime must not substitute another account or sign-in transport.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EntraTokenAcquireResult {
    Identity(EntraTokenAcquireResultIdentity),
    Token(EntraTokenAcquireResultToken),
    Unavailable(EntraTokenAcquireResultUnavailable),
    Cancelled(EntraTokenAcquireResultCancelled),
}

/// HTTP response metadata and the selected body representation. HTTP error statuses remain successful transport outcomes.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FetchSendResult {
    Stream(FetchSendResultStream),
    Text(FetchSendResultText),
    File(FetchSendResultFile),
}

/// Pure preparation outcome before the runtime admits a launch commit.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HostAgentRegistryPrepareSpawnResult {
    Prepared(HostAgentRegistrySpawnPrepared),
    ValidationError(AgentRegistrySpawnValidationError),
}

/// A rendered application shutdown error.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum HostSessionCleanupError {
    Rendered(HostSessionCleanupErrorRendered),
    RenderingFailure(HostSessionCleanupErrorRenderingFailure),
}

/// Local disk requirement evaluation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalModelDiskRequirement {
    Unknown(LocalModelDiskRequirementUnknown),
    Ok(LocalModelDiskRequirementOk),
    Insufficient(LocalModelDiskRequirementInsufficient),
}

/// Graphics memory requirement evaluation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalModelGpuRequirement {
    Unknown(LocalModelGpuRequirementUnknown),
    Unspecified(LocalModelGpuRequirementUnspecified),
    Ok(LocalModelGpuRequirementOk),
    Insufficient(LocalModelGpuRequirementInsufficient),
}

/// Effective file or download state.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalModelStatus {
    NotDownloaded(LocalModelStatusNotDownloaded),
    Downloaded(LocalModelStatusDownloaded),
    Downloading(LocalModelStatusDownloading),
}

/// Result of invoking the slash command (text output, prompt to send to the agent, completion, or subcommand selection).
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SlashCommandInvocationResult {
    Text(SlashCommandTextResult),
    AgentPrompt(SlashCommandAgentPromptResult),
    Completed(SlashCommandCompletedResult),
    SelectSubcommand(SlashCommandSelectSubcommandResult),
    AddTimelineEntry(SlashCommandAddTimelineEntryResult),
    ShowDialog(SlashCommandShowDialogResult),
    SetModel(SlashCommandSetModelResult),
    SetPlanModel(SlashCommandSetPlanModelResult),
}

shared_wire_struct! {
    /// Canonical locations where custom agents can be created so the runtime will recognize them.
    #[doc = experimental_type_docs!()]
    pub struct AgentDiscoveryPathList,
    pub struct AgentsGetDiscoveryPathsResult {
        /// Canonical agent create/discovery directories, in priority order
        "paths" => pub paths: Vec<AgentDiscoveryPath>,
    }

    /// A session created at the remote source and its refreshed connection snapshot.
    #[doc = experimental_type_docs!()]
    pub struct AhpConnectionCreateSessionResult,
    pub struct AhpConnectionsCreateSessionResult {
        /// Connection state after the source refreshed its catalog.
        "stateJson" => pub state_json: String,
        /// Remote AHP session URI.
        "uri" => pub uri: String,
    }

    /// Identifies a diagnostic log owned by the originating SDK connection.
    #[doc = experimental_type_docs!()]
    pub struct AhpConnectionLogRequest,
    pub struct AhpConnectionLogsOpenResult {
        /// Opaque identifier returned by ahp.connectionLogs.open.
        "logId" => pub log_id: String,
    }

    /// Events admitted for this connection, in protocol order.
    #[doc = experimental_type_docs!()]
    pub struct AhpConnectionReadEventsResult,
    pub struct AhpConnectionsReadEventsResult {
        /// The next queued events. Empty only after disposal.
        "events" => pub events: Vec<AhpConnectionEvent>,
    }

    /// The selected source catalog row.
    #[doc = experimental_type_docs!()]
    pub struct AhpConnectionSelectSessionResult,
    pub struct AhpConnectionsSelectSessionResult {
        /// Serialized AHP session summary, or null when no row matches.
        "summaryJson" => pub summary_json: Option<String>,
    }

    /// The connection's current protocol snapshot and negotiated client identity.
    #[doc = experimental_type_docs!()]
    pub struct AhpConnectionStateResult,
    pub struct AhpConnectionsCreateResult,
    pub struct AhpConnectionsConnectResult,
    pub struct AhpConnectionsReconnectResult,
    pub struct AhpConnectionsRefreshResult {
        /// Effective client identity, including any Mission Control assignment.
        "clientId" => pub client_id: String,
        /// Opaque connection identifier scoped to the originating SDK connection.
        "connectionId" => pub connection_id: String,
        /// Serialized AHP relay state, including its monotonic revision.
        "stateJson" => pub state_json: String,
    }

    /// A registered runtime session and its independent attachment lease.
    /// Read session.remote.readProjection before using host state.
    /// The first read waits for subscription readiness and reports initialization errors.
    /// Release the lease if initialization fails.
    #[doc = experimental_type_docs!()]
    pub struct AhpSessionAttachResult,
    pub struct AhpConnectionsAttachSessionResult {
        /// Lease for independent facade teardown on this SDK connection.
        "attachmentId" => pub attachment_id: String,
        /// Host metadata used for the SDK attachment.
        "metadata" => pub metadata: AhpSessionMetadata,
        /// Runtime identity, distinct from the host's AHP URI.
        "sessionId" => pub session_id: SessionId,
    }

    /// Optional line range to scope the attachment to a specific section of the file
    #[doc = experimental_type_docs!()]
    pub struct AttachmentFileLineRange,
    pub struct PushAttachmentFileLineRange {
        /// End line number (1-based, inclusive)
        "end" => pub end: i64,
        /// Start line number (1-based)
        "start" => pub start: i64,
    }

    /// End position of the selection
    #[doc = experimental_type_docs!()]
    pub struct AttachmentSelectionDetailsEnd,
    pub struct PushAttachmentSelectionDetailsEnd {
        /// End character offset within the line (0-based)
        "character" => pub character: i64,
        /// End line number (0-based)
        "line" => pub line: i64,
    }

    /// Start position of the selection
    #[doc = experimental_type_docs!()]
    pub struct AttachmentSelectionDetailsStart,
    pub struct PushAttachmentSelectionDetailsStart {
        /// Start character offset within the line (0-based)
        "character" => pub character: i64,
        /// Start line number (0-based)
        "line" => pub line: i64,
    }

    /// Eligible Azure ML model version and its provider metadata.
    #[doc = experimental_type_docs!()]
    pub struct AzureMlModel,
    pub struct AzureMlLatestResult {
        /// Provider metadata retained for registration.
        "metadata" => pub metadata: serde_json::Value,
        /// Stable model-family name.
        "name" => pub name: String,
        /// Validated Windows ML requirements.
        "profile" => pub profile: AzureMlProfile,
        /// Registry that owns this model version.
        "registry" => pub registry: AzureMlRegistry,
        /// Exact published model version.
        "version" => pub version: String,
    }

    /// Opaque handle to a connection-owned family mutation interval.
    #[doc = experimental_type_docs!()]
    pub struct AzureMlFamilyLeaseResult,
    pub struct AzureMlAcquireFamilyResult {
        /// Server-generated handle, valid only on the originating SDK connection.
        "leaseId" => pub lease_id: String,
    }

    /// The HTTP outcome of reading a cloud task, rather than the task alone. A 404 arrives here as a non-ok result with `statusCode` 404, not as an error, so a caller can tell an absent task apart from a failed call.
    #[doc = experimental_type_docs!()]
    pub(crate) struct CloudTasksGetResult,
    pub(crate) struct CloudTasksGetSessionResult {
        /// Categorised failure kind, when the call failed.
        "errorKind" if is_none => pub error_kind: Option<String>,
        /// Human-readable failure explanation, when the call failed.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// The error body the API returned, preserved verbatim so a host can surface the service's own message.
        "errorPayloadJson" if is_none => pub error_payload_json: Option<String>,
        /// Whether the API returned the task successfully.
        "ok" => pub ok: bool,
        /// The task record, as returned by the API. Present only when `ok` is true; a caller parses it itself because the runtime does not narrow the API's own shape.
        "payloadJson" if is_none => pub payload_json: Option<String>,
        /// HTTP status code of the response, when one was received.
        "statusCode" if is_none => pub status_code: Option<i32>,
    }

    /// The sharing status a cloud task carries after the call. Read `credentialResolved` first: when it is false no request was attempted at all, which is a different outcome from a request the service declined.
    #[doc = experimental_type_docs!()]
    pub(crate) struct CloudTasksSharingStatusResult,
    pub(crate) struct CloudTasksGetSharingStatusResult,
    pub(crate) struct CloudTasksSetSharingStatusResult {
        /// Whether a credential could be resolved for the supplied `authInfo` at all. When false no request was attempted and every other field is absent, which a caller must not report as a transport failure: the account simply has no usable credential.
        "credentialResolved" => pub credential_resolved: bool,
        /// Whether the service returned the task successfully. Meaningful only when `credentialResolved` is true.
        "ok" => pub ok: bool,
        /// The task's sharing status, as the service reported it. Absent when the call did not succeed, and also when the service returned a task that carries no sharing status at all. It is a free-form string rather than a closed set because the service owns these values; a caller that only understands some of them should treat an unrecognized one as unknown rather than as an error.
        "sharingStatus" if is_none => pub sharing_status: Option<String>,
    }

    /// Slash commands available in the session, after applying any include/exclude filters.
    #[doc = experimental_type_docs!()]
    pub struct CommandList,
    pub struct CommandsListResult {
        /// Commands available in this session
        "commands" => pub commands: Vec<SlashCommandInfo>,
    }

    /// Eligible accounts.
    #[doc = experimental_type_docs!()]
    pub struct ConnectorDiscoveryAccountList,
    pub struct ConnectorsGetAccountsResult {
        /// Eligible accounts.
        "accounts" => pub accounts: Vec<ConnectorDiscoveryAccount>,
        /// Availability.
        "availability" => pub availability: ConnectorDiscoveryAvailability,
    }

    /// Feature availability.
    #[doc = experimental_type_docs!()]
    pub struct ConnectorDiscoveryCapabilities,
    pub struct ConnectorsGetCapabilitiesResult {
        /// API version.
        "apiVersion" => pub api_version: i64,
        /// Availability.
        "availability" => pub availability: ConnectorDiscoveryAvailability,
        /// Whether results are cached.
        "conditionalCache" => pub conditional_cache: bool,
        /// Whether accounts are selected by opaque ID.
        "opaqueAccountSelection" => pub opaque_account_selection: bool,
    }

    /// Entries for the selected account.
    #[doc = experimental_type_docs!()]
    pub struct ConnectorDiscoveryCatalogResult,
    pub struct ConnectorsListResult,
    pub struct ConnectorsRefreshResult {
        /// Opaque account ID.
        "accountId" => pub account_id: String,
        /// Entries.
        "connectors" => pub connectors: Vec<ConnectorDiscoveryCatalogEntry>,
        /// Refresh time in Unix epoch milliseconds.
        "refreshedAtMs" => pub refreshed_at_ms: i64,
        /// Revision.
        "revision" => pub revision: i64,
    }

    /// Feedback upload destination resolved from the connection's credential environment. Exactly one field is present.
    #[doc = experimental_type_docs!()]
    pub(crate) struct FeedbackUploadConfigurationResult,
    pub(crate) struct FeedbackUploadGetConfigurationResult {
        /// Validated feedback upload service origin.
        "apiUrl" if is_none => pub api_url: Option<String>,
        /// Fixed safe text that explains why the configured destination is invalid.
        "errorMessage" if is_none => pub error_message: Option<String>,
    }

    /// Connection-owned upload state. A launch-bound upload is retained until host shutdown; an account upload until its connection closes.
    #[doc = experimental_type_docs!()]
    pub(crate) struct FeedbackUploadSnapshot,
    pub(crate) struct FeedbackUploadStartResult,
    pub(crate) struct FeedbackUploadStartForAccountResult,
    pub(crate) struct FeedbackUploadReadResult {
        /// Opaque identifier scoped to the owning connection.
        "operationId" => pub operation_id: String,
        /// Present exactly when the operation is terminal.
        #[doc(hidden)]
        "outcome" if is_none => pub(crate) outcome: Option<FeedbackUploadOutcome>,
        /// Current local upload progress.
        #[doc(hidden)]
        "progress" => pub(crate) progress: FeedbackUploadProgress,
        /// Monotonically increasing revision of the local snapshot.
        "revision" => pub revision: i64,
    }

    /// Read-only state health for hosts that report recovery problems or first-launch status.
    #[doc = experimental_type_docs!()]
    pub struct GlobalStateDiagnosticsResult,
    pub struct GlobalStateGetDiagnosticsResult {
        /// Whether the normalized state contains any keys, including keys excluded from SDK reads.
        "hasState" => pub has_state: bool,
        /// State file that JSONC recovery cannot read as an object; absent for missing or readable files.
        "unreadablePath" if is_none => pub unreadable_path: Option<String>,
    }

    /// The host's machine-wide state. Every field is optional because a fresh install has recorded nothing yet, so a reader must treat an absent field as `not yet`, never as a negative answer. Stored credentials are deliberately absent from this shape.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GlobalStateLoadResult,
    pub(crate) struct GlobalStateLoadForConfigDirResult {
        /// Whether the app tip has been shown.
        "appTipShown" if is_none => pub app_tip_shown: Option<bool>,
        /// Terminals the user has already been asked to set up, so the host does not ask twice.
        "askedSetupTerminals" if is_none => pub asked_setup_terminals: Option<Vec<String>>,
        /// When the Auto-feedback hint was last shown, as an ISO 8601 timestamp. It enforces the once-per-day cap for non-staff users across restarts.
        "autoFeedbackLastPromptedAt" if is_none => pub auto_feedback_last_prompted_at: Option<String>,
        /// When the bad-session feedback nudge was last shown, as an ISO 8601 timestamp. It enforces the nudge's roughly monthly cap (weekly for staff) across restarts.
        "feedbackNudgeLastShownAt" if is_none => pub feedback_nudge_last_shown_at: Option<String>,
        /// When the host first ran on this machine.
        "firstLaunchAt" if is_none => pub first_launch_at: Option<String>,
        /// Plugins installed on this machine.
        "installedPlugins" if is_none => pub installed_plugins: Option<Vec<InstalledPlugin>>,
        /// Account used for the most recent sign-in.
        #[doc(hidden)]
        "lastLoggedInUser" if is_none => pub(crate) last_logged_in_user: Option<LoggedInUser>,
        /// Every account the host has signed in to on this machine.
        #[doc(hidden)]
        "loggedInUsers" if is_none => pub(crate) logged_in_users: Option<Vec<LoggedInUser>>,
        /// Whether the one-off cleanup of stored reasoning summaries has run.
        "reasoningSummariesCleanupDone" if is_none => pub reasoning_summaries_cleanup_done: Option<bool>,
        /// Models the user selected recently, most recent first.
        "recentModelIds" if is_none => pub recent_model_ids: Option<Vec<String>>,
        /// Whether the user declined to trust the sandbox credential proxy CA.
        "sandboxCredentialProxyCaDeclined" if is_none => pub sandbox_credential_proxy_ca_declined: Option<bool>,
        /// Whether the sandbox onboarding has been shown.
        "sandboxOnboardingShown" if is_none => pub sandbox_onboarding_shown: Option<bool>,
        /// Whether the user is a GitHub or Microsoft staff member, which unlocks internal-only behavior.
        "staff" if is_none => pub staff: Option<bool>,
        /// Whether the user was recognized as GitHub staff.
        "staffGithub" if is_none => pub staff_github: Option<bool>,
        /// When the staff-only log level migration last ran.
        "staffLogLevelMigrationAt" if is_none => pub staff_log_level_migration_at: Option<String>,
        /// Whether the user was recognized as Microsoft staff.
        "staffMicrosoft" if is_none => pub staff_microsoft: Option<bool>,
        /// When the staff-only model reset last ran.
        "staffModelResetAt" if is_none => pub staff_model_reset_at: Option<String>,
        /// When the staff-only update channel migration last ran.
        "staffUpdateChannelMigrationAt" if is_none => pub staff_update_channel_migration_at: Option<String>,
        /// Folders where the user declined the init prompt, so it stays hidden there.
        "suppressInitFolders" if is_none => pub suppress_init_folders: Option<Vec<String>>,
        /// Folders the user has marked as trusted.
        "trustedFolders" if is_none => pub trusted_folders: Option<Vec<String>>,
    }

    /// Stable compute identity stored atomically in the canonical settings document.
    #[doc = experimental_type_docs!()]
    pub struct HostComputeIdentityResult,
    pub struct HostGetOrCreateComputeIdResult {
        /// Existing or newly allocated UUID; malformed existing identities are never replaced.
        "computeId" => pub compute_id: String,
    }

    /// Normalized listener settings delivered only to the supervised hosting participant.
    #[doc = experimental_type_docs!()]
    pub struct HostConfiguration,
    pub struct HostGetConfigurationResult {
        /// Initial remote creation policy, independent of application session factories. Defaults to denied when omitted.
        "allowCreatingNewSessions" if is_none => pub allow_creating_new_sessions: Option<bool>,
        /// Explicit host-wide admission policy. Always supplied by the runtime after validating host.start.
        "authentication" if is_none => pub authentication: Option<serde_json::Value>,
        /// Requested GitHub Mission Control registration.
        "githubEnvironment" if is_none => pub github_environment: Option<HostGitHubEnvironmentOptions>,
        /// Normalized local listener settings, absent for relay-only hosts.
        "localServer" if is_none => pub local_server: Option<HostLocalServerConfiguration>,
        /// Whether app-owned durable sessions are resumed by the owning application.
        "resumeFactory" => pub resume_factory: bool,
        /// Whether session materialization is delegated to the owning application.
        "sessionFactory" => pub session_factory: bool,
    }

    /// Projection of the authoritative runtime credential transaction.
    #[doc = experimental_type_docs!()]
    pub struct HostCredentialLifecycleResult,
    pub struct HostCredentialsResult {
        /// Pinned identity resolved through the original credential owner.
        "authInfo" if is_none => pub auth_info: Option<serde_json::Value>,
        /// Whether the runtime transaction bound its registration.
        "committed" if is_none => pub committed: Option<bool>,
        /// Current registration when one exists.
        "registrationId" if is_none => pub registration_id: Option<String>,
        /// Whether rollback restored the displaced mapping.
        "restored" if is_none => pub restored: Option<bool>,
        /// Whether resume retains the session's existing registration.
        "reusingSessionRegistration" if is_none => pub reusing_session_registration: Option<bool>,
        /// Opaque runtime transaction capability.
        "transactionId" if is_none => pub transaction_id: Option<String>,
    }

    /// Private credentials delivered only to a runtime-owned Mission Control hosting participant.
    #[doc = experimental_type_docs!()]
    pub struct HostEnvironmentCredentials,
    pub struct HostGetEnvironmentCredentialsResult,
    pub struct HostGetAuthenticationCredentialsResult {
        /// GitHub API base URL for the authenticated service.
        "githubApiUrl" => pub github_api_url: String,
        /// Hostname of the authenticated GitHub service.
        "githubHost" => pub github_host: String,
        /// Mission Control API origin for environment registration and management.
        "missionControlUrl" => pub mission_control_url: String,
        /// Current bearer token for the authenticated GitHub identity.
        "token" => pub token: String,
    }

    /// The resident session the application has materialized on its own connection.
    #[doc = experimental_type_docs!()]
    pub struct HostSessionCreateResult,
    pub struct HostCreateSessionResult {
        /// Runtime session UUID materialized on the application's SDK connection.
        "sessionId" => pub session_id: SessionId,
    }

    /// A transport that is ready to accept requests on the existing runtime engine.
    #[doc = experimental_type_docs!()]
    pub struct HostTransportStartResult,
    pub struct HostTransportsStartResult {
        /// Actual TCP socket address. Absent for standard streams.
        "address" if is_none => pub address: Option<String>,
        /// Runtime-generated identity, scoped to the owning SDK connection.
        "transportId" => pub transport_id: String,
    }

    /// Canonical files and directories where custom instructions can be created so the runtime will recognize them.
    #[doc = experimental_type_docs!()]
    pub struct InstructionDiscoveryPathList,
    pub struct InstructionsGetDiscoveryPathsResult {
        /// Canonical instruction create/discovery files and directories, in priority order
        "paths" => pub paths: Vec<InstructionDiscoveryPath>,
    }

    /// The prompt the init command runs.
    #[doc = experimental_type_docs!()]
    pub(crate) struct InstructionsInitPromptResult,
    pub(crate) struct InstructionsGetInitPromptResult {
        /// Prompt text authoring repository instructions.
        "prompt" => pub prompt: String,
    }

    /// Runtime catalog entry, including installation and inference metadata.
    #[doc = experimental_type_docs!()]
    pub struct LocalModelDescriptor,
    pub struct LocalModelsPrepareResult {
        /// Published download size, when known.
        "approximateBytes" if is_none => pub approximate_bytes: Option<f64>,
        /// Recommended graphics memory, when published.
        "approximateVramBytes" if is_none => pub approximate_vram_bytes: Option<f64>,
        /// Automatic registration metadata, when applicable.
        "autoLocal" if is_none => pub auto_local: Option<LocalModelAutoRegistration>,
        /// Exact registry asset identity.
        "azureMl" => pub azure_ml: LocalModelAzureMlIdentity,
        /// Model display name.
        "displayName" => pub display_name: String,
        /// Default primary filename.
        "fileName" => pub file_name: String,
        /// Catalog identifier, distinct from the inference selection identifier.
        "id" => pub id: String,
        /// Published license name.
        "license" => pub license: String,
        /// Catalog lifecycle category.
        "lifecycle" if is_none => pub lifecycle: Option<String>,
        /// Published token limits.
        "limits" => pub limits: LocalModelLimits,
        /// Registry metadata, preserved without mutation.
        "metadata" => pub metadata: serde_json::Value,
        /// Published peak installation size, when known.
        "peakDiskBytes" if is_none => pub peak_disk_bytes: Option<f64>,
        /// Model publisher display name.
        "provider" => pub provider: String,
        /// Stable BYOK provider name.
        "providerName" => pub provider_name: String,
        /// Inference runtime name.
        "runtime" => pub runtime: String,
        /// Whether acquisition installs the inference runtime.
        "runtimeProvisioned" if is_none => pub runtime_provisioned: Option<bool>,
        /// Provider-qualified selection identifier.
        "selectionId" if is_none => pub selection_id: Option<String>,
        /// Published inference options, preserved without mutation.
        "serveOptions" => pub serve_options: serde_json::Value,
        /// Source and display order.
        "source" => pub source: LocalModelSource,
        /// Registry display label.
        "sourceLabel" => pub source_label: String,
        /// Whether the model supports tool calls.
        "supportsToolCalls" => pub supports_tool_calls: bool,
    }

    /// Snapshot and transient notifications for one connection-owned manager.
    #[doc = experimental_type_docs!()]
    pub struct LocalModelsSnapshot,
    pub struct LocalModelsConfigureResult,
    pub struct LocalModelsInspectResult,
    pub struct LocalModelsWatchResult {
        /// Transient host notifications since the acknowledged revision.
        "events" => pub events: Vec<LocalModelsEvent>,
        /// Revision to acknowledge in the next watch call.
        "revision" => pub revision: i64,
        /// Current catalog, machine state, active operations, progress, and notices.
        "state" => pub state: LocalModelsView,
    }

    /// Runtime-owned configuration inventory and configuration diagnostics.
    #[doc = experimental_type_docs!()]
    pub struct LspConfigurationSnapshot,
    pub struct LspListResult {
        /// Effective servers in merge order.
        "configs" => pub configs: Vec<LspServerSummary>,
        /// Effective plugin entries.
        "pluginServers" => pub plugin_servers: Vec<LspServerSummary>,
        /// Plugin configuration diagnostics.
        "pluginWarnings" => pub plugin_warnings: Vec<String>,
        /// Nearest project configuration file path.
        "projectConfigPath" if is_none => pub project_config_path: Option<String>,
        /// Failure to inspect project configuration.
        "projectInspectionError" if is_none => pub project_inspection_error: Option<String>,
        /// Project files rejected by the loader.
        "projectProblems" => pub project_problems: Vec<LspConfigurationProblem>,
        /// Project entries, including disabled entries absent from the effective set.
        "projectServers" => pub project_servers: Vec<LspServerSummary>,
        /// User configuration read or validation failure.
        "userConfigError" if is_none => pub user_config_error: Option<String>,
        /// User configuration file path.
        "userConfigPath" => pub user_config_path: String,
        /// Identifiers disabled through the user toggle list.
        "userDisabledServers" => pub user_disabled_servers: Vec<String>,
        /// User entries, including entries disabled by project configuration.
        "userServers" => pub user_servers: Vec<LspServerSummary>,
        /// Configuration loader diagnostics.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Result of a semantic memory import.
    #[doc = experimental_type_docs!()]
    pub struct MemoryImportResult,
    pub struct MemoriesImportResult {
        /// Stable batch result code.
        "code" => pub code: String,
        /// Input validation diagnostics.
        "diagnostics" => pub diagnostics: Vec<ImportDiagnostic>,
        /// Whether validation ran without submission.
        "dryRun" => pub dry_run: bool,
        /// Batch outcome counts.
        "imported" => pub imported: MemoryImportCounts,
        /// Description of the batch outcome.
        "message" => pub message: String,
        /// Whether every record succeeded or was skipped.
        "ok" => pub ok: bool,
        /// Individual outcomes in input order.
        "records" => pub records: Vec<MemoryImportItemResult>,
    }

    /// Content after runtime-owned redaction.
    #[doc = experimental_type_docs!()]
    pub struct SecretsFilterResult,
    pub struct SecretsFilterForHostResult {
        /// Whether the returned content differs from the submitted text.
        "changed" => pub changed: bool,
        /// Redacted content. JSON mode preserves the runtime's JSON serialization behavior.
        "value" => pub value: String,
    }

    /// Outcome of an atomic user or repository settings edit.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SettingsEditResult,
    pub(crate) struct RepoSettingsEditResult {
        /// Changed, unchanged or invalid existing file. Rejected input, validation failures and I/O errors remain RPC errors.
        #[doc(hidden)]
        "status" => pub(crate) status: SettingsEditStatus,
    }

    /// Instruction sources discovered across user, repository, and plugin sources.
    #[doc = experimental_type_docs!()]
    pub struct InstructionsDiscoverResult,
    pub struct InstructionsDiscoverRepoSourcesResult {
        /// All discovered instruction sources
        "sources" => pub sources: Vec<InstructionSource>,
    }
}
