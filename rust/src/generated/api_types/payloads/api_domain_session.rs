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
    /// An interactive account whose model provider owns its credentials. It carries no GitHub credential.
    pub struct AccountAuthInfo {
        /// Host coordinate owned by the account's model provider.
        "host" => pub host: String,
        /// Login identifying the provider-owned account.
        "login" => pub login: String,
        /// Provider-owned account authentication.
        "type" => pub r#type: AccountAuthInfoType,
    }

    /// Authentication-info input variant for API-key authentication to a non-GitHub LLM provider, carrying the secret `apiKey` and host.
    pub struct ApiKeyAuthInfo {
        /// The API key. Treat as a secret.
        "apiKey" => pub api_key: String,
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host.
        "host" => pub host: String,
        /// API-key authentication for non-GitHub LLM providers (e.g. when running BYOM-style).
        "type" => pub r#type: ApiKeyAuthInfoType,
    }

    /// Bounded, lifecycle-fenced host authority rendered to the Assisted Permissions judge. Source-specific meaning and scope remain opaque data interpreted by the judge. The source must match the enclosing update source. At most 8 statements of up to 1,024 characters each (4,096 total), and at most 8 user messages of 16,384 characters in total; a grant needs at least one statement or user message. Scope follows the assisted-approval context JSON bounds. A session holds at most 8 active sources and 32 KiB of rendered grants, not counting user messages, and at most one active source may quote user messages.
    pub struct AuthenticatedAuthorityGrant {
        /// RFC 3339 expiry timestamp.
        "expiresAt" => pub expires_at: String,
        /// Stable host-issued identifier for this authority.
        "grantId" => pub grant_id: String,
        /// Structured scope facts constraining the authority statements. Must be an empty object when `statements` is empty.
        "scope" => pub scope: serde_json::Value,
        /// Stable identifier for the trusted authority source; must match the update source.
        "source" => pub source: String,
        /// Bounded human-readable authority statements rendered to the judge. May be an empty array, never null, only when `userMessages` is not empty; a grant without statements adds no grant record to the judge's system prompt, so its `scope` must then be an empty object.
        "statements" => pub statements: Vec<String>,
        /// The user's own messages in another session, verbatim and oldest first, that the host authenticates as the user's, such as what the user wrote to the session that delegated work to this one. The judge transcript shows each as one of the user's own messages, written in another session, before this session's own user messages. Never include text an agent, tool, or file wrote. Only one active source may quote user messages, because quotes from different sources have no order, and only while the session has no human messages of its own, which could be older or newer than the quotes; human messages the session receives later render after the quotes. Omit when the grant quotes no user messages.
        "userMessages" if is_none => pub user_messages: Option<Vec<String>>,
    }

    /// Replaces or revokes one source's revocable session-scoped authority from the owning host. A non-null grant replaces only the named source; null revokes only the named source. The revision always advances the session-global fence.
    pub struct AuthenticatedAuthorityUpdate {
        /// Replacement authority, or null to revoke the named source.
        "grant" => pub grant: Option<AuthenticatedAuthorityGrant>,
        /// Monotonically increasing host-issued revision, from 1 to 2^53 - 1 so every SDK represents it exactly.
        "revision" => pub revision: i64,
        /// Stable source whose independent authority slot is being updated.
        "source" => pub source: String,
    }

    /// Authentication-info input variant for GitHub-internal HMAC auth, carrying the public GitHub host and HMAC secret.
    pub struct HMACAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// HMAC secret used to sign requests.
        "hmac" => pub hmac: String,
        /// Authentication host. HMAC auth always targets the public GitHub host.
        "host" => pub host: HMACAuthInfoHost,
        /// HMAC-based authentication used by GitHub-internal services.
        "type" => pub r#type: HMACAuthInfoType,
    }

    /// Authentication-info input variant for a token sourced from an environment variable, with host, optional login, token, and env var name.
    pub struct EnvAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Name of the environment variable the token was sourced from.
        "envVar" => pub env_var: String,
        /// Authentication host (e.g. https://github.com or a GHES host).
        "host" => pub host: String,
        /// User login associated with the token. Undefined for server-to-server tokens (those starting with `ghs_`).
        "login" if is_none => pub login: Option<String>,
        /// The token value itself. Treat as a secret.
        "token" => pub token: String,
        /// Personal access token (PAT) or server-to-server token sourced from an environment variable.
        "type" => pub r#type: EnvAuthInfoType,
    }

    /// Authentication-info input variant for SDK-configured token authentication, carrying host and the secret token value.
    pub struct TokenAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host.
        "host" => pub host: String,
        /// Opaque native GitHub credential registration backing this token identity, when applicable.
        "registrationId" if is_none => pub registration_id: Option<String>,
        /// The token value itself. Treat as a secret.
        "token" => pub token: String,
        /// SDK-side token authentication; the host configured the token directly via the SDK.
        "type" => pub r#type: TokenAuthInfoType,
    }

    /// Authentication-info variant backed by an SDK GitHub token callback. It carries routing metadata but never a plaintext token.
    pub struct TokenProviderAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host.
        "host" => pub host: String,
        /// Opaque SDK callback registration identifier.
        "registrationId" => pub registration_id: String,
        /// SDK callback-backed GitHub token authentication.
        "type" => pub r#type: TokenProviderAuthInfoType,
    }

    /// Authentication-info variant for direct Copilot API token auth sourced from environment variables, with public GitHub host.
    pub struct CopilotApiTokenAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host (always the public GitHub host).
        "host" => pub host: CopilotApiTokenAuthInfoHost,
        /// Direct Copilot API authentication via the `GITHUB_COPILOT_API_TOKEN` + `COPILOT_API_URL` environment-variable pair. The token itself is read from the environment by the runtime, not carried in this struct.
        "type" => pub r#type: CopilotApiTokenAuthInfoType,
    }

    /// Authentication-info variant for OAuth user auth, with host and login; the token remains in the runtime secret store.
    pub struct UserAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host.
        "host" => pub host: String,
        /// OAuth user login.
        "login" => pub login: String,
        /// OAuth user authentication. The token itself is held in the runtime's secret token store (keyed by host+login) and is NOT carried in this struct.
        "type" => pub r#type: UserAuthInfoType,
    }

    /// Authentication-info input variant for GitHub CLI credentials, carrying host, login, and the `gh auth token` value.
    pub struct GhCliAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host.
        "host" => pub host: String,
        /// User login as reported by `gh auth status`.
        "login" => pub login: String,
        /// The token returned by `gh auth token`. Treat as a secret.
        "token" => pub token: String,
        /// Authentication via the `gh` CLI's saved credentials.
        "type" => pub r#type: GhCliAuthInfoType,
    }

    /// Lifetime, turn, steering, and use-cap caveats enforced natively by the runtime.
    pub struct GrantCaveats {
        /// Required RFC 3339 expiry timestamp strictly in the future and at most 24 hours from configure time.
        "expiresAt" => pub expires_at: String,
        /// When true (unconditionally enforced for `allow`; defaults to false when omitted for `attest`), invalidates the grant on any pending, in-flight, or admitted user steering or newer root human message after mint/turn-latch.
        "invalidateOnSteering" if is_none => pub invalidate_on_steering: Option<bool>,
        /// Optional in-memory atomic maximum number of uses (`>= 1`). Slots are reserved at permission check, committed at pre-dispatch receipt redemption for `allow` grants or at permission settlement for `attest` grants (subsequent pre-dispatch failure or cancellation does not refund an `attest` use), and released on denial or pre-settlement abort.
        "maxUses" if is_none => pub max_uses: Option<i64>,
        /// Optional client turn identifier (`clientTurnId`) binding this grant to a single turn; enters a pending-turn state when configured before `session.send` and expires on turn exit.
        "turnId" if is_none => pub turn_id: Option<String>,
    }

    /// Settles closed-world, host-owned `tool_args` (exact key-set) calls without calling the judge, behind mandatory empty custom-instruction, steering/later-human, and runtime hard-check floors.
    pub struct GrantEffectAllow {
        /// Authority grant effect kind discriminator.
        "kind" => pub kind: GrantEffectAllowKind,
    }

    /// Injects a verified structured factual claim into the volatile tail of the Assisted Permissions judge prompt only when the call matches. At most 4 matching `attest` grants are included per call, selected deterministically in ascending `grantId` order.
    pub struct GrantEffectAttest {
        /// Concise single-line factual label describing the user's UI action (1..=160 characters, no control characters; data-only metadata, never policy directives).
        "actionLabel" => pub action_label: String,
        /// Authority grant effect kind discriminator.
        "kind" => pub kind: GrantEffectAttestKind,
        /// Closed classification of how the user established this host-observed context.
        "origin" => pub origin: AttestationOrigin,
        /// Optional flat data-only key/value scope metadata (at most 32 entries, nonempty trimmed keys of 1..=64 characters, at most 1 KiB serialized, no control characters; never untrusted external text).
        "scopeData" if is_none => pub scope_data: Option<HashMap<String, String>>,
    }

    /// Exact UTF-8 string match.
    pub struct ExactArgValueString {
        /// Exact scalar argument value type discriminator.
        "kind" => pub kind: ExactArgValueStringKind,
        /// Expected string argument value.
        "value" => pub value: String,
    }

    /// Exact boolean match.
    pub struct ExactArgValueBool {
        /// Exact scalar argument value type discriminator.
        "kind" => pub kind: ExactArgValueBoolKind,
        /// Expected boolean argument value.
        "value" => pub value: bool,
    }

    /// Exact safe integer match in `[-(2^53 - 1), 2^53 - 1]`. Rejects floats and out-of-range integers.
    pub struct ExactArgValueInteger {
        /// Exact scalar argument value type discriminator.
        "kind" => pub kind: ExactArgValueIntegerKind,
        /// Expected integer argument value within JavaScript's exact safe-integer range `[-(2^53 - 1), 2^53 - 1]`.
        "value" => pub value: i64,
    }

    /// Matches a custom tool by exact tool name and optional exact scalar arguments. For `allow`, `exactArgs` is required with exact key-set equality.
    pub struct GrantMatcherToolArgs {
        /// Exact typed scalar argument matches. Required with exact key-set equality for `allow`; optional subset match for `attest`.
        "exactArgs" if is_none => pub exact_args: Option<HashMap<String, ExactArgValue>>,
        /// Authority grant matcher kind discriminator.
        "kind" => pub kind: GrantMatcherToolArgsKind,
        /// Exact custom tool name to match.
        "toolName" => pub tool_name: String,
    }

    /// Matches any host-owned custom tool whose bound target resolved to the session's bound target (`none` or `same`). Strictly `attest`-only.
    pub struct GrantMatcherBoundTarget {
        /// Authority grant matcher kind discriminator.
        "kind" => pub kind: GrantMatcherBoundTargetKind,
        /// Host-bound session target kind that the call must act on.
        "targetKind" => pub target_kind: ProtocolExternalToolBoundTarget,
        /// Optional allowlist of custom tool names to narrow this matcher; omit to cover all bound tools of `targetKind`.
        "toolNames" if is_none => pub tool_names: Option<Vec<String>>,
    }

    /// Matches an `invoke_canvas_action` call on a live, ready canvas instance. Strictly `attest`-only.
    pub struct GrantMatcherResourceHandle {
        /// Optional allowlist of declared canvas action names; omit to cover all declared actions on the instance.
        "actions" if is_none => pub actions: Option<Vec<String>>,
        /// Live open canvas instance identifier (`instanceId`).
        "instanceId" => pub instance_id: String,
        /// Authority grant matcher kind discriminator.
        "kind" => pub kind: GrantMatcherResourceHandleKind,
        /// Owning canvas provider identifier (`extensionId`).
        "providerId" => pub provider_id: String,
        /// Provider-local canvas identifier (`canvasId`).
        "resourceId" => pub resource_id: String,
    }

    /// Matches an `open_canvas` call targeting a currently registered, non-`connection:*`
    /// canvas declared by `providerId` whose canvas ID is in `canvasIds`. Strictly `attest`-only;
    /// never attests arbitrary `input` payloads or agent-chosen `instanceId` values.
    pub struct GrantMatcherOpenCanvas {
        /// One to sixteen unique provider-local canvas identifiers (`canvasId`) covered for `open_canvas` under `providerId`.
        "canvasIds" => pub canvas_ids: Vec<String>,
        /// Authority grant matcher kind discriminator.
        "kind" => pub kind: GrantMatcherOpenCanvasKind,
        /// Owning canvas provider identifier (`extensionId`). Must not use the reserved `connection:` prefix.
        "providerId" => pub provider_id: String,
    }

    /// Matches a shell command on the `commands` boundary when any command reported by the runtime's advisory shell analyzer invokes one of `programs`. Strictly `attest`-only; does not verify flags, arguments, targets, or chained commands.
    pub struct GrantMatcherShellPrograms {
        /// Authority grant matcher kind discriminator.
        "kind" => pub kind: GrantMatcherShellProgramsKind,
        /// One to sixteen unique ASCII program names (`1..=64` chars in `[A-Za-z0-9._-]`, for example `["git", "gh"]`), matched case-insensitively against advisory command basenames (optional `.exe` stripped).
        "programs" => pub programs: Vec<String>,
    }

    /// Full replacement snapshot for the session's ephemeral typed authority grants. An empty `grants` array clears all active grants.
    pub struct AuthorityGrantsUpdate {
        /// Full replacement list of active grants (at most 64 grants, at most 16 KiB serialized). Pass an empty array to clear all active grants.
        "grants" => pub grants: Vec<AuthorityGrant>,
        /// Strictly monotonically increasing host-issued revision, from 1 through 2^53 - 1 so every SDK represents it exactly.
        "revision" => pub revision: i64,
    }

    /// A repository, identified independently of the forge that hosts it.
    pub struct RepositoryTarget {
        /// The repository's name on its forge, such as `owner/repo` on GitHub or `org/project/repo` on Azure DevOps; at most 256 characters without control characters or empty path segments.
        "fullName" => pub full_name: String,
        /// Lowercase hostname of the forge, such as `github.com`, a GitHub Enterprise Server host, or `dev.azure.com`, without scheme, port, or path.
        "host" => pub host: String,
        /// The forge that hosts the repository.
        "provider" => pub provider: TargetProvider,
        /// Canonical HTTPS URL of the repository on `host`, without credentials, query, or fragment; at most 2,048 characters.
        "url" if is_none => pub url: Option<String>,
    }

    /// A pull request, identified independently of the forge that hosts it.
    pub struct PullRequestTarget {
        /// Pull request number, from 1 through 2^53 - 1 so every SDK represents it exactly.
        "number" => pub number: i64,
        /// The repository the pull request belongs to.
        "repository" => pub repository: RepositoryTarget,
        /// Canonical HTTPS URL of the pull request on `repository.host`, without credentials, query, or fragment; at most 2,048 characters.
        "url" if is_none => pub url: Option<String>,
    }

    /// The targets the owning host binds to the session, resolved from its own state.
    pub struct BoundTargets {
        /// The pull request a tool bound to `pullRequest` acts on. Omit when the session has none.
        "pullRequest" if is_none => pub pull_request: Option<PullRequestTarget>,
    }

    /// Replacement for the session's host-bound targets.
    pub struct BoundTargetsUpdate {
        /// The full set of targets the host binds to the session, replacing any earlier set, or null to clear them.
        "targets" => pub targets: Option<BoundTargets>,
    }

    /// Custom grammar input format accepted by a built-in tool.
    pub struct BuiltinToolFormat {
        /// Grammar definition accepted by the tool.
        "definition" => pub definition: String,
        /// Grammar syntax used by the format definition.
        "syntax" => pub syntax: String,
        /// Custom input-format discriminator.
        "type" => pub r#type: BuiltinToolFormatType,
    }

    /// JSON Schema object accepted by a built-in tool.
    pub struct BuiltinToolInputSchema {
        /// Root type of the tool input schema.
        "type" => pub r#type: BuiltinToolInputSchemaType,
    }

    /// Rust-owned metadata and input schema for a built-in tool.
    pub struct BuiltinToolDescriptor {
        /// Model-facing description of the tool's behavior.
        "description" => pub description: String,
        /// Optional custom input format used instead of a JSON Schema.
        "format" => pub format: Option<BuiltinToolFormat>,
        /// Whether the tool provides a specialized intention summary.
        "hasSummariseIntention" => pub has_summarise_intention: bool,
        /// JSON Schema for the tool input, or null when the tool uses a custom format.
        "inputSchema" => pub input_schema: Option<BuiltinToolInputSchema>,
        /// Optional supplemental usage instructions for the tool.
        "instructions" => pub instructions: Option<String>,
        /// Whether a successful call to the tool ends the current agent turn. With responseFormat, a successful call normally continues the turn with tools disabled to produce the structured response instead. A failed, denied or timed-out call leaves the turn running.
        "isTerminal" => pub is_terminal: bool,
        /// Stable name used to invoke the built-in tool.
        "name" => pub name: String,
        /// Policy describing which tool metadata may be recorded without obfuscation.
        "safeForTelemetry" => pub safe_for_telemetry: serde_json::Value,
        /// Optional human-readable title for the tool.
        "title" => pub title: Option<String>,
        /// Optional tool category discriminator.
        "type" => pub r#type: Option<String>,
    }

    /// Lightweight metadata for a currently initialized session tool
    pub struct CurrentToolMetadata {
        /// Whether the tool is loaded on demand via tool search
        "deferLoading" if is_none => pub defer_loading: Option<bool>,
        /// Tool description
        "description" => pub description: String,
        /// JSON Schema for tool input
        "input_schema" if is_none => pub input_schema: Option<HashMap<String, serde_json::Value>>,
        /// Explicitly configured MCP server display name.
        "mcpServerDisplayName" if is_none => pub mcp_server_display_name: Option<String>,
        /// Configured MCP server key for MCP-backed tools
        "mcpServerName" if is_none => pub mcp_server_name: Option<String>,
        /// Raw MCP tool name for MCP-backed tools
        "mcpToolName" if is_none => pub mcp_tool_name: Option<String>,
        /// Model-facing tool name
        "name" => pub name: String,
        /// Optional MCP/config namespaced tool name
        "namespacedName" if is_none => pub namespaced_name: Option<String>,
    }

    /// Replaces or clears quoted user messages from another session that the owning host authenticates as the user's own, verbatim and oldest first. At most 8 non-blank messages totaling at most 16,384 characters; an empty array clears active delegated user messages. The revision advances monotonically from 1 through 2^53 - 1.
    pub struct DelegatedUserMessagesUpdate {
        /// Verbatim user messages from a delegating session, oldest first (at most 8 non-blank messages, 16,384 characters total), or an empty array to clear active quotes. Never include text an agent, tool, or file wrote.
        "messages" => pub messages: Vec<String>,
        /// Monotonically increasing host-issued revision, from 1 to 2^53 - 1 so every SDK represents it exactly.
        "revision" => pub revision: i64,
    }

    /// Parameters for starting fleet orchestration: an optional user prompt combined with the fleet instructions, plus the send options forwarded to the resulting turn.
    pub struct FleetStartRequest {
        /// Optional attachments (files, directories, selections, blobs, GitHub references) to include with the fleet request
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// If false, this request will not trigger a Premium Request Unit charge. User requests default to billable.
        #[doc(hidden)]
        "billable" if is_none => pub(crate) billable: Option<bool>,
        /// Optional user prompt to combine with fleet instructions
        "prompt" if is_none => pub prompt: Option<String>,
        /// If true, await completion of the agentic loop for this fleet request before returning. Defaults to false.
        "wait" if is_none => pub wait: Option<bool>,
    }

    /// Startup-only configuration for the experimental runtime lifecycle diagnostic event stream.
    pub(crate) struct LifecycleDiagnosticsConfiguration {
        /// Retain lifecycle diagnostic events for session.diagnostics.lifecycle.read. Defaults to false.
        "expose" if is_none => pub expose: Option<bool>,
        /// Append lifecycle diagnostic events to diagnostics.jsonl in the session state directory. Defaults to false.
        "persist" if is_none => pub persist: Option<bool>,
    }

    /// Persisted local session metadata, including identifiers, timestamps, summary/name, client, context, detached state, and task ID.
    pub struct LocalSessionMetadataValue {
        /// Runtime client name that created this session
        "clientName" if is_none => pub client_name: Option<String>,
        /// Pre-resolved working-directory context for session startup.
        "context" if is_none => pub context: Option<SessionContext>,
        /// True for detached maintenance sessions that should be hidden from normal resume lists.
        "isDetached" if is_none => pub is_detached: Option<bool>,
        /// Always false for local sessions.
        "isRemote" => pub is_remote: bool,
        /// Runtime client name that most recently ran this session: the client that created it, or a client that resumed it and then ran it. Resuming a session only to observe it does not change this. Omitted when unknown, such as for sessions persisted before this field existed.
        "lastClientName" if is_none => pub last_client_name: Option<String>,
        /// GitHub task ID, when this local session is bound to one. Only present for local sessions exported to remote control.
        "mcTaskId" if is_none => pub mc_task_id: Option<String>,
        /// Last-modified time of the session's persisted state, as ISO 8601
        "modifiedTime" => pub modified_time: String,
        /// Optional human-friendly name set via /rename
        "name" if is_none => pub name: Option<String>,
        /// Stable session identifier
        "sessionId" => pub session_id: SessionId,
        /// Session creation time as an ISO 8601 timestamp
        "startTime" => pub start_time: String,
        /// Short summary of the session, when one has been derived
        "summary" if is_none => pub summary: Option<String>,
    }

    /// Non-secret host-managed HTTP MCP server configuration. The containing map key is the stable managed identity; credentials are supplied dynamically by the host.
    pub struct ManagedMcpServerConfig {
        /// Human-readable catalog display name.
        "displayName" => pub display_name: String,
        /// Maximum dynamic-header cache lifetime in milliseconds.
        "headersRefreshTtlMs" if is_none => pub headers_refresh_ttl_ms: Option<i64>,
        /// Timeout in milliseconds for tool discovery and tool calls.
        "timeout" if is_none => pub timeout: Option<i64>,
        /// Tools to include. Defaults to all tools when omitted.
        "tools" if is_none => pub tools: Option<Vec<String>>,
        /// Hosted MCP streamable HTTP endpoint.
        "url" => pub url: String,
    }

    /// Retry outcome for one plugin required by managed settings.
    pub struct ManagedPluginRetryEntry {
        /// Why the plugin was not prepared. Present when `status` is `failed` or `deferred`.
        "error" if is_none => pub error: Option<String>,
        /// Plugin spec in "plugin@marketplace" form.
        "spec" => pub spec: String,
        /// What the retry did for this plugin.
        "status" => pub status: ManagedPluginRetryStatus,
    }

    /// An opted-in local session, reported by its live owner.
    pub struct ManagedSessionInfo {
        /// Peer's current working directory.
        "cwd" => pub cwd: String,
        /// Peer's selected model, when known.
        "model" if is_none => pub model: Option<String>,
        /// Human-readable peer name.
        "name" => pub name: String,
        /// The session that created this root through session management, if any.
        "parentSessionId" if is_none => pub parent_session_id: Option<String>,
        /// Live peer's session identifier.
        "sessionId" => pub session_id: SessionId,
        /// Peer's local session-state directory containing events.jsonl, when known.
        "sessionStatePath" if is_none => pub session_state_path: Option<String>,
        /// Either idle or busy. A busy session may still accept messages.
        "state" => pub state: String,
    }

    /// Memory configuration for this session.
    pub struct MemoryConfiguration {
        /// Whether memory is enabled for the session.
        "enabled" => pub enabled: bool,
        /// Memory injection mode: system-prompt (default) includes memories in the system prompt; user-prompt includes them in user messages.
        #[doc = experimental_type_docs!()]
        "mode" if is_none => pub mode: Option<MemoryMode>,
    }

    /// A context-window choice with its runtime-resolved display label.
    pub struct ModelContextTierOption {
        /// Display label using only provider-published window sizes.
        "name" => pub name: String,
        /// Context-tier identifier accepted by model selection.
        "value" => pub value: String,
    }

    /// One model provider available to the session. Opaque id/label/kind plus a stable ordering; central code never branches on kind.
    pub struct ModelProviderDescriptor {
        /// Opaque, stable provider id, stamped onto every model this provider returns.
        "id" => pub id: String,
        /// The neutral provider kind.
        "kind" => pub kind: ModelProviderKind,
        /// Human-readable menu label, owned by the runtime so every consumer renders identical text.
        "label" => pub label: String,
        /// Stable ordering key for presenting providers in a deterministic sequence.
        "ordering" => pub ordering: i64,
    }

    /// Runtime model policy for a host's model, reasoning, and context selectors.
    pub struct ModelSelectionPolicyEntry {
        /// Selectable context tiers, omitted when the model has no tier control.
        "contextTiers" if is_none => pub context_tiers: Option<Vec<ModelContextTierOption>>,
        /// Registry-preferred context tier, or the default tier when none is preferred.
        "defaultContextTier" if is_none => pub default_context_tier: Option<String>,
        /// Runtime default reasoning effort, when available.
        "defaultReasoningEffort" if is_none => pub default_reasoning_effort: Option<String>,
        /// Catalog model identifier.
        "modelId" => pub model_id: String,
        /// Premium-request multiplier resolved against the complete catalog.
        "multiplier" => pub multiplier: f64,
        /// Whether this model requires user enablement.
        "needsEnablement" => pub needs_enablement: bool,
        /// Runtime model category, when the catalog supplies one.
        "pickerCategory" if is_none => pub picker_category: Option<String>,
        /// Runtime price category, when the catalog supplies one.
        "priceCategory" if is_none => pub price_category: Option<String>,
        /// Provider identity for provider-qualified model selections.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Reasoning efforts the model currently permits.
        "reasoningEfforts" => pub reasoning_efforts: Vec<String>,
    }

    /// Policy from cached and registered models without a network request.
    pub struct ModelSelectionPolicy {
        /// Policy entries in cached catalog order, followed by additional registered models.
        "models" => pub models: Vec<ModelSelectionPolicyEntry>,
        /// Whether this session has a loaded cache or registered catalog models.
        "ready" => pub ready: bool,
    }

    /// Source descriptor for a `session.options.update` content-exclusion rule, with source name and type.
    pub struct OptionsUpdateAdditionalContentExclusionPolicyRuleSource {
        /// Name of the policy source.
        "name" => pub name: String,
        /// Type of the policy source.
        "type" => pub r#type: String,
    }

    /// Single content-exclusion rule supplied to `session.options.update`, with paths, match conditions, and source.
    pub struct OptionsUpdateAdditionalContentExclusionPolicyRule {
        /// Conditions of which at least one must match.
        "ifAnyMatch" if is_none => pub if_any_match: Option<Vec<String>>,
        /// Conditions none of which may match.
        "ifNoneMatch" if is_none => pub if_none_match: Option<Vec<String>>,
        /// Path patterns covered by this rule.
        "paths" => pub paths: Vec<String>,
        /// Source descriptor for a `session.options.update` content-exclusion rule, with source name and type.
        "source" => pub source: OptionsUpdateAdditionalContentExclusionPolicyRuleSource,
    }

    /// Content-exclusion policy supplied to `session.options.update`, with rules, last-updated data, and scope.
    pub struct OptionsUpdateAdditionalContentExclusionPolicy {
        /// Opaque policy update timestamp supplied by the host.
        "last_updated_at" => pub last_updated_at: serde_json::Value,
        /// Content-exclusion rules to apply.
        "rules" => pub rules: Vec<OptionsUpdateAdditionalContentExclusionPolicyRule>,
        /// Allowed values for the `OptionsUpdateAdditionalContentExclusionPolicyScope` enumeration.
        "scope" => pub scope: OptionsUpdateAdditionalContentExclusionPolicyScope,
    }

    /// Permission-decision request variant to approve only the current permission request.
    pub struct PermissionDecisionApproveOnce {
        /// True only when a host surfaced this request to a user who approved it.
        "approvedInteractively" if is_none => pub approved_interactively: Option<bool>,
        /// Approve this single request only
        "kind" => pub kind: PermissionDecisionApproveOnceKind,
        /// Host-advertised confirmation option ID. The option must match the approval or denial.
        "selectedOptionId" if is_none => pub selected_option_id: Option<String>,
    }

    /// Session-scoped approval details for specific command identifiers.
    pub struct PermissionDecisionApproveForSessionApprovalCommands {
        /// Command identifiers covered by this approval.
        "commandIdentifiers" => pub command_identifiers: Vec<String>,
        /// Approval scoped to specific command identifiers.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalCommandsKind,
    }

    /// Session-scoped approval details for read-only filesystem operations.
    pub struct PermissionDecisionApproveForSessionApprovalRead {
        /// Approval covering read-only filesystem operations.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalReadKind,
    }

    /// Session-scoped approval details for filesystem write operations.
    pub struct PermissionDecisionApproveForSessionApprovalWrite {
        /// Approval covering filesystem write operations.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalWriteKind,
    }

    /// Session-scoped approval details for an MCP server tool, or all tools on the server when `toolName` is null.
    pub struct PermissionDecisionApproveForSessionApprovalMcp {
        /// Approval covering an MCP tool.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalMcpKind,
        /// MCP server name.
        "serverName" => pub server_name: String,
        /// MCP tool name, or null to cover every tool on the server.
        "toolName" => pub tool_name: Option<String>,
    }

    /// Session-scoped approval details for MCP sampling requests from a server.
    pub struct PermissionDecisionApproveForSessionApprovalMcpSampling {
        /// Approval covering MCP sampling requests for a server.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalMcpSamplingKind,
        /// MCP server name.
        "serverName" => pub server_name: String,
    }

    /// Session-scoped approval details for writes to long-term memory.
    pub struct PermissionDecisionApproveForSessionApprovalMemory {
        /// Approval covering writes to long-term memory.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalMemoryKind,
    }

    /// Session-scoped approval details for a custom tool, keyed by tool name.
    pub struct PermissionDecisionApproveForSessionApprovalCustomTool {
        /// Approval covering a custom tool.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalCustomToolKind,
        /// Custom tool name.
        "toolName" => pub tool_name: String,
    }

    /// Session-scoped approval details for extension-management operations, optionally narrowed by operation.
    pub struct PermissionDecisionApproveForSessionApprovalExtensionManagement {
        /// Approval covering extension lifecycle operations such as enable, disable, or reload.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalExtensionManagementKind,
        /// Optional operation identifier; when omitted, the approval covers all extension management operations.
        "operation" if is_none => pub operation: Option<String>,
    }

    /// Session-scoped workflow approval, optionally narrowed by approval key.
    pub struct PermissionDecisionApproveForSessionApprovalWorkflow {
        /// Optional workflow operation name or canonical approval key; when omitted, the approval covers all workflow operations.
        "approvalKey" if is_none => pub approval_key: Option<String>,
        /// Approval covering workflow operations.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalWorkflowKind,
    }

    /// Session-scoped approval to launch an extension.
    pub struct PermissionDecisionApproveForSessionApprovalExtensionLaunch {
        /// Source-qualified identity of the approved extension.
        "extensionName" => pub extension_name: String,
        /// Extension launch approval kind
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalExtensionLaunchKind,
    }

    /// Session-scoped approval details for an extension's access to sensitive environment variables, keyed by extension name and the exact set of variable names.
    pub struct PermissionDecisionApproveForSessionApprovalExtensionEnvAccess {
        /// Names of the sensitive environment variables this approval covers. Values are never persisted.
        "environmentVariables" => pub environment_variables: Vec<String>,
        /// Extension name.
        "extensionName" => pub extension_name: String,
        /// Approval covering an extension's request to read sensitive environment variables.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalExtensionEnvAccessKind,
    }

    /// Permission-decision request variant to approve for the rest of the session, with optional tool approval or URL domain.
    pub struct PermissionDecisionApproveForSession {
        /// Session-scoped approval to remember (tool prompts only; omitted for path/url prompts)
        "approval" if is_none => pub approval: Option<PermissionDecisionApproveForSessionApproval>,
        /// URL domain to approve for the rest of the session (URL prompts only)
        "domain" if is_none => pub domain: Option<String>,
        /// Approve and remember for the rest of the session
        "kind" => pub kind: PermissionDecisionApproveForSessionKind,
        /// Host-advertised confirmation option ID. The option must match the approval or denial.
        "selectedOptionId" if is_none => pub selected_option_id: Option<String>,
    }

    /// Approve file-tool read access to specific directories for this logical session, including continuation or resume.
    pub struct PermissionDecisionApproveReadOnlyForSession {
        /// Canonical directories covered by the read-only grant
        "directories" => pub directories: Vec<String>,
        /// Approve read-only file-tool directory access for this session
        "kind" => pub kind: PermissionDecisionApproveReadOnlyForSessionKind,
    }

    /// Location-scoped approval details for specific command identifiers.
    pub struct PermissionDecisionApproveForLocationApprovalCommands {
        /// Command identifiers covered by this approval.
        "commandIdentifiers" => pub command_identifiers: Vec<String>,
        /// Approval scoped to specific command identifiers.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalCommandsKind,
    }

    /// Location-scoped approval details for read-only filesystem operations.
    pub struct PermissionDecisionApproveForLocationApprovalRead {
        /// Approval covering read-only filesystem operations.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalReadKind,
    }

    /// Location-scoped approval details for filesystem write operations.
    pub struct PermissionDecisionApproveForLocationApprovalWrite {
        /// Approval covering filesystem write operations.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalWriteKind,
    }

    /// Location-scoped approval details for an MCP server tool, or all tools on the server when `toolName` is null.
    pub struct PermissionDecisionApproveForLocationApprovalMcp {
        /// Approval covering an MCP tool.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalMcpKind,
        /// MCP server name.
        "serverName" => pub server_name: String,
        /// MCP tool name, or null to cover every tool on the server.
        "toolName" => pub tool_name: Option<String>,
    }

    /// Location-scoped approval details for MCP sampling requests from a server.
    pub struct PermissionDecisionApproveForLocationApprovalMcpSampling {
        /// Approval covering MCP sampling requests for a server.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalMcpSamplingKind,
        /// MCP server name.
        "serverName" => pub server_name: String,
    }

    /// Location-scoped approval details for writes to long-term memory.
    pub struct PermissionDecisionApproveForLocationApprovalMemory {
        /// Approval covering writes to long-term memory.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalMemoryKind,
    }

    /// Location-scoped approval details for a custom tool, keyed by tool name.
    pub struct PermissionDecisionApproveForLocationApprovalCustomTool {
        /// Approval covering a custom tool.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalCustomToolKind,
        /// Custom tool name.
        "toolName" => pub tool_name: String,
    }

    /// Location-scoped approval details for extension-management operations, optionally narrowed by operation.
    pub struct PermissionDecisionApproveForLocationApprovalExtensionManagement {
        /// Approval covering extension lifecycle operations such as enable, disable, or reload.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalExtensionManagementKind,
        /// Optional operation identifier; when omitted, the approval covers all extension management operations.
        "operation" if is_none => pub operation: Option<String>,
    }

    /// Location-scoped workflow approval, optionally narrowed by approval key.
    pub struct PermissionDecisionApproveForLocationApprovalWorkflow {
        /// Optional workflow operation name or canonical approval key; when omitted, the approval covers all workflow operations.
        "approvalKey" if is_none => pub approval_key: Option<String>,
        /// Approval covering workflow operations.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalWorkflowKind,
    }

    /// Location-scoped approval to launch an extension.
    pub struct PermissionDecisionApproveForLocationApprovalExtensionLaunch {
        /// Source-qualified identity of the approved extension.
        "extensionName" => pub extension_name: String,
        /// Extension launch approval kind
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalExtensionLaunchKind,
    }

    /// Location-scoped approval details for an extension's access to sensitive environment variables, keyed by extension name and the exact set of variable names.
    pub struct PermissionDecisionApproveForLocationApprovalExtensionEnvAccess {
        /// Names of the sensitive environment variables this approval covers. Values are never persisted.
        "environmentVariables" => pub environment_variables: Vec<String>,
        /// Extension name.
        "extensionName" => pub extension_name: String,
        /// Approval covering an extension's request to read sensitive environment variables.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalExtensionEnvAccessKind,
    }

    /// Permission-decision request variant to permanently approve a URL domain across sessions.
    pub struct PermissionDecisionApprovePermanently {
        /// URL domain to approve permanently
        "domain" => pub domain: String,
        /// Approve and persist across sessions (URL prompts only)
        "kind" => pub kind: PermissionDecisionApprovePermanentlyKind,
    }

    /// Permission-decision request variant to reject a pending permission request, with optional feedback.
    pub struct PermissionDecisionReject {
        /// Optional feedback explaining the rejection
        "feedback" if is_none => pub feedback: Option<String>,
        /// Reject the request
        "kind" => pub kind: PermissionDecisionRejectKind,
    }

    /// Permission-decision variant indicating no user was available to confirm the request.
    pub struct PermissionDecisionUserNotAvailable {
        /// No user is available to confirm the request
        "kind" => pub kind: PermissionDecisionUserNotAvailableKind,
        /// Host-advertised confirmation option ID. The option must match the approval or denial.
        "selectedOptionId" if is_none => pub selected_option_id: Option<String>,
    }

    /// Permission-decision variant indicating the request was approved.
    pub struct PermissionDecisionApproved {
        /// The permission request was approved
        "kind" => pub kind: PermissionDecisionApprovedKind,
        /// Host-advertised confirmation option ID. The option must match the approval or denial.
        "selectedOptionId" if is_none => pub selected_option_id: Option<String>,
    }

    /// Permission-decision variant indicating the request was cancelled before use, with an optional reason.
    pub struct PermissionDecisionCancelled {
        /// The permission request was cancelled before a response was used
        "kind" => pub kind: PermissionDecisionCancelledKind,
        /// Optional explanation of why the request was cancelled
        "reason" if is_none => pub reason: Option<String>,
    }

    /// Permission-decision variant indicating explicit denial by permission rules, with the matching rules.
    pub struct PermissionDecisionDeniedByRules {
        /// Denied because approval rules explicitly blocked it
        "kind" => pub kind: PermissionDecisionDeniedByRulesKind,
        /// Rules that denied the request
        "rules" => pub rules: Vec<PermissionRule>,
    }

    /// Permission-decision variant indicating no approval rule matched and user confirmation was unavailable.
    pub struct PermissionDecisionDeniedNoApprovalRuleAndCouldNotRequestFromUser {
        /// Denied because no approval rule matched and user confirmation was unavailable
        "kind" => pub kind: PermissionDecisionDeniedNoApprovalRuleAndCouldNotRequestFromUserKind,
    }

    /// Permission-decision variant indicating the user denied an interactive prompt, with optional feedback and force-reject flag.
    pub struct PermissionDecisionDeniedInteractivelyByUser {
        /// Optional feedback from the user explaining the denial
        "feedback" if is_none => pub feedback: Option<String>,
        /// Whether to force-reject the current agent turn
        "forceReject" if is_none => pub force_reject: Option<bool>,
        /// Denied by the user during an interactive prompt
        "kind" => pub kind: PermissionDecisionDeniedInteractivelyByUserKind,
        /// Host-advertised confirmation option ID. The option must match the approval or denial.
        "selectedOptionId" if is_none => pub selected_option_id: Option<String>,
    }

    /// Permission-decision variant indicating denial by content-exclusion policy, with path and message.
    pub struct PermissionDecisionDeniedByContentExclusionPolicy {
        /// Denied by the organization's content exclusion policy
        "kind" => pub kind: PermissionDecisionDeniedByContentExclusionPolicyKind,
        /// Human-readable explanation of why the path was excluded
        "message" => pub message: String,
        /// File path that triggered the exclusion
        "path" => pub path: String,
    }

    /// Permission-decision variant indicating denial by a permission request hook, with optional message and interrupt flag.
    pub struct PermissionDecisionDeniedByPermissionRequestHook {
        /// Whether to interrupt the current agent turn
        "interrupt" if is_none => pub interrupt: Option<bool>,
        /// Denied by a permission request hook registered by an extension or plugin
        "kind" => pub kind: PermissionDecisionDeniedByPermissionRequestHookKind,
        /// Optional message from the hook explaining the denial
        "message" if is_none => pub message: Option<String>,
    }

    /// Location-persisted tool approval details for specific command identifiers.
    pub struct PermissionsLocationsAddToolApprovalDetailsCommands {
        /// Command identifiers covered by this approval.
        "commandIdentifiers" => pub command_identifiers: Vec<String>,
        /// Approval scoped to specific command identifiers.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsCommandsKind,
    }

    /// Location-persisted tool approval details for read-only filesystem operations.
    pub struct PermissionsLocationsAddToolApprovalDetailsRead {
        /// Approval covering read-only filesystem operations.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsReadKind,
    }

    /// Location-persisted tool approval details for filesystem write operations.
    pub struct PermissionsLocationsAddToolApprovalDetailsWrite {
        /// Approval covering filesystem write operations.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsWriteKind,
    }

    /// Location-persisted tool approval details for an MCP server tool, or all tools when `toolName` is null.
    pub struct PermissionsLocationsAddToolApprovalDetailsMcp {
        /// Approval covering an MCP tool.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsMcpKind,
        /// MCP server name.
        "serverName" => pub server_name: String,
        /// MCP tool name, or null to cover every tool on the server.
        "toolName" => pub tool_name: Option<String>,
    }

    /// Location-persisted tool approval details for MCP sampling requests from a server.
    pub struct PermissionsLocationsAddToolApprovalDetailsMcpSampling {
        /// Approval covering MCP sampling requests for a server.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsMcpSamplingKind,
        /// MCP server name.
        "serverName" => pub server_name: String,
    }

    /// Location-persisted tool approval details for writes to long-term memory.
    pub struct PermissionsLocationsAddToolApprovalDetailsMemory {
        /// Approval covering writes to long-term memory.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsMemoryKind,
    }

    /// Location-persisted tool approval details for a custom tool, keyed by tool name.
    pub struct PermissionsLocationsAddToolApprovalDetailsCustomTool {
        /// Approval covering a custom tool.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsCustomToolKind,
        /// Custom tool name.
        "toolName" => pub tool_name: String,
    }

    /// Location-persisted tool approval details for extension-management operations, optionally narrowed by operation.
    pub struct PermissionsLocationsAddToolApprovalDetailsExtensionManagement {
        /// Approval covering extension lifecycle operations such as enable, disable, or reload.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsExtensionManagementKind,
        /// Optional operation identifier; when omitted, the approval covers all extension management operations.
        "operation" if is_none => pub operation: Option<String>,
    }

    /// Location-persisted workflow approval, optionally narrowed by approval key.
    pub struct PermissionsLocationsAddToolApprovalDetailsWorkflow {
        /// Optional workflow operation name or canonical approval key; when omitted, the approval covers all workflow operations.
        "approvalKey" if is_none => pub approval_key: Option<String>,
        /// Approval covering workflow operations.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsWorkflowKind,
    }

    /// Location-persisted approval to launch an extension.
    pub struct PermissionsLocationsAddToolApprovalDetailsExtensionLaunch {
        /// Source-qualified identity of the approved extension.
        "extensionName" => pub extension_name: String,
        /// Extension launch approval kind
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsExtensionLaunchKind,
    }

    /// Location-persisted tool approval details for an extension's access to sensitive environment variables, keyed by extension name and the exact set of variable names.
    pub struct PermissionsLocationsAddToolApprovalDetailsExtensionEnvAccess {
        /// Names of the sensitive environment variables this approval covers. Values are never persisted.
        "environmentVariables" => pub environment_variables: Vec<String>,
        /// Extension name.
        "extensionName" => pub extension_name: String,
        /// Approval covering an extension's request to read sensitive environment variables.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsExtensionEnvAccessKind,
    }

    /// Working directory to load persisted location permissions for.
    pub struct PermissionLocationApplyParams {
        /// Working directory whose persisted location permissions should be applied
        "workingDirectory" => pub working_directory: String,
    }

    /// MCP server whose sampling requests to check against the approvals saved for the session's location.
    pub(crate) struct PermissionLocationCheckSamplingApprovalParams {
        /// Name of the MCP server that sent the sampling request
        "serverName" => pub server_name: String,
    }

    /// Working directory to resolve into a location-permissions key.
    pub struct PermissionLocationResolveParams {
        /// Working directory whose permission location should be resolved
        "workingDirectory" => pub working_directory: String,
    }

    /// Directory path to add to the session's allowed directories.
    pub struct PermissionPathsAddParams {
        /// Directory to add to the allow-list. The runtime resolves and validates the path before adding, then loads conventional `.github/skills/` and `.github/agents/` definitions under it when their subsystem gates are enabled. Adding the directory is therefore also a trust decision for configuration stored there.
        "path" => pub path: String,
    }

    /// Path to evaluate against the session's allowed directories.
    pub struct PermissionPathsAllowedCheckParams {
        /// Path to check against the session's allowed directories
        "path" => pub path: String,
    }

    /// If specified, replaces the session's path-permission policy. The runtime constructs the appropriate PathManager based on these inputs (rooted at the session's working directory). Omit to leave the current path policy unchanged.
    pub struct PermissionPathsConfig {
        /// Additional directories to allow tool access to (in addition to the session's working directory). Conventional `.github/skills/` and `.github/agents/` definitions under them also join the session catalogs when their subsystem gates are enabled, so supplying a directory is a trust decision for configuration stored there. When `unrestricted` is true, these are still pre-populated on the UnrestrictedPathManager so they remain visible via getDirectories() (e.g. for @-mention completion).
        "additionalDirectories" if is_none => pub additional_directories: Option<Vec<String>>,
        /// Whether to include the system temp directory in the allowed list (defaults to true). Ignored when `unrestricted` is true.
        "includeTempDirectory" if is_none => pub include_temp_directory: Option<bool>,
        /// If true, the runtime allows access to all paths without prompting. Equivalent to constructing an UnrestrictedPathManager.
        "unrestricted" if is_none => pub unrestricted: Option<bool>,
        /// Workspace root path (special-cased to be allowed even before the directory exists). Ignored when `unrestricted` is true.
        "workspacePath" if is_none => pub workspace_path: Option<String>,
    }

    /// Directory path to set as the session's new primary working directory.
    pub struct PermissionPathsUpdatePrimaryParams {
        /// Directory to set as the new primary working directory for the session's permission policy.
        "path" => pub path: String,
    }

    /// Path to evaluate against the session's workspace (primary) directory.
    pub struct PermissionPathsWorkspaceCheckParams {
        /// Path to check against the session workspace directory
        "path" => pub path: String,
    }

    /// A rendered prompt for one runtime-owned permission request.
    pub struct PermissionPendingPromptShownNotification {
        /// The pending permission request. The runtime uses its captured message and original notification owner.
        "requestId" => pub request_id: RequestId,
    }

    /// Notification payload describing the permission prompt that the client just rendered.
    pub struct PermissionPromptShownNotification {
        /// Human-readable description of the prompt the user is being asked to approve. Used by the runtime to fire the registered `permission_prompt` notification hook (e.g. terminal bell, desktop notification).
        "message" => pub message: String,
    }

    /// If specified, replaces the session's approved/denied permission rules. Omit to leave the current rules unchanged.
    pub struct PermissionRulesSet {
        /// Rules that auto-approve matching requests
        "approved" => pub approved: Vec<PermissionRule>,
        /// Rules that auto-deny matching requests
        "denied" => pub denied: Vec<PermissionRule>,
    }

    /// Original launch permissions, before runtime escalation.
    pub struct PermissionsAllowAllBaseline {
        /// Whether launch options permit all paths.
        "paths" => pub paths: bool,
        /// Whether launch options permit all tools.
        "tools" => pub tools: bool,
        /// Whether launch options permit all URLs.
        "urls" => pub urls: bool,
    }

    /// Source descriptor for a `session.permissions.configure` content-exclusion rule, with source name and type.
    pub struct PermissionsConfigureAdditionalContentExclusionPolicyRuleSource {
        /// Name of the policy source.
        "name" => pub name: String,
        /// Type of the policy source.
        "type" => pub r#type: String,
    }

    /// Single content-exclusion rule supplied to `session.permissions.configure`, with paths, match conditions, and source.
    pub struct PermissionsConfigureAdditionalContentExclusionPolicyRule {
        /// Conditions of which at least one must match.
        "ifAnyMatch" if is_none => pub if_any_match: Option<Vec<String>>,
        /// Conditions none of which may match.
        "ifNoneMatch" if is_none => pub if_none_match: Option<Vec<String>>,
        /// Path patterns covered by this rule.
        "paths" => pub paths: Vec<String>,
        /// Source descriptor for a `session.permissions.configure` content-exclusion rule, with source name and type.
        "source" => pub source: PermissionsConfigureAdditionalContentExclusionPolicyRuleSource,
    }

    /// Content-exclusion policy supplied to `session.permissions.configure`, with rules, last-updated data, and scope.
    pub struct PermissionsConfigureAdditionalContentExclusionPolicy {
        /// Opaque policy update timestamp supplied by the host.
        "last_updated_at" => pub last_updated_at: serde_json::Value,
        /// Content-exclusion rules to apply.
        "rules" => pub rules: Vec<PermissionsConfigureAdditionalContentExclusionPolicyRule>,
        /// Allowed values for the `PermissionsConfigureAdditionalContentExclusionPolicyScope` enumeration.
        "scope" => pub scope: PermissionsConfigureAdditionalContentExclusionPolicyScope,
    }

    /// One SDK-host source's bounded JSON value for future Assisted Permissions judge requests. Replaces only the named source; a null value clears that source.
    pub struct PermissionsConfigureAssistedApprovalContext {
        /// Stable host source identifier. It isolates this source from unrelated producers and may contain ASCII letters, digits, dots, underscores, and hyphens.
        "source" => pub source: String,
        /// Arbitrary bounded JSON context. A null value clears only this source. Runtime framing states that this value is not an instruction, policy decision, human authorization, or permission.
        "value" => pub value: serde_json::Value,
    }

    /// Owner-authenticated declaration for the non-prompting host-policy pre-check. The runtime accepts a decision only for the declared revision, which every SDK represents exactly.
    pub struct PermissionsConfigureHostPolicyPreCheck {
        /// Whether this connection declares the host-policy pre-check.
        "enabled" => pub enabled: bool,
        /// Host policy revision from 0 through 2^53 - 1.
        "policyRevision" => pub policy_revision: i64,
    }

    /// If specified, replaces the session's URL-permission policy. The runtime constructs a fresh DefaultUrlManager based on these inputs. Omit to leave the current URL policy unchanged.
    pub struct PermissionUrlsConfig {
        /// Initial list of allowed URL/domain patterns. Patterns may include path components. Ignored when `unrestricted` is true.
        "initialAllowed" if is_none => pub initial_allowed: Option<Vec<String>>,
        /// If true, the runtime allows access to all URLs without prompting. Initial allow-list is ignored when this is true.
        "unrestricted" if is_none => pub unrestricted: Option<bool>,
    }

    /// Patch of permission policy fields to apply (omit a field to leave it unchanged).
    pub struct PermissionsConfigureParams {
        /// If specified, replaces the host-supplied GitHub Content Exclusion policies on the session (combined with natively-discovered policies when evaluating tool/file access). Omit to leave the current policies unchanged.
        "additionalContentExclusionPolicies" if is_none => pub additional_content_exclusion_policies: Option<Vec<PermissionsConfigureAdditionalContentExclusionPolicy>>,
        /// If specified, sets whether path/URL read permission requests are auto-approved; also serves as the fallback for read-only shell commands unless approveReadOnlyShellPermissionRequests is set. Omit to leave the current value unchanged.
        "approveAllReadPermissionRequests" if is_none => pub approve_all_read_permission_requests: Option<bool>,
        /// If specified, sets whether tool permission requests are auto-approved without prompting. Omit to leave the current value unchanged.
        "approveAllToolPermissionRequests" if is_none => pub approve_all_tool_permission_requests: Option<bool>,
        /// If specified, sets whether read-only shell commands run without delegating to the permission handler in manual mode. Omit to leave unchanged (falls back to approveAllReadPermissionRequests when never explicitly set).
        "approveReadOnlyShellPermissionRequests" if is_none => pub approve_read_only_shell_permission_requests: Option<bool>,
        /// SDK-host advisory JSON for future Assisted Permissions judge requests. The value replaces only its named source; null clears that source. Omit to leave all sources unchanged. The runtime applies strict structural and size limits, renders the source in a runtime-controlled advisory frame, and never treats the value as instructions or authorization. Session-scoped only; hosts must reapply after resume.
        "assistedApprovalContext" if is_none => pub assisted_approval_context: Option<PermissionsConfigureAssistedApprovalContext>,
        /// User-authored instructions appended verbatim to the assisted-approval judge's system prompt. Applies to subsequent judge requests in this local session without changing permission mode, pre-judge gates, or the coding agent's prompt. Omit to leave unchanged; an empty or whitespace-only string clears the instructions. Hosts must reapply their configuration after resuming a session. Remote sessions are not supported.
        "assistedApprovalInstructions" if is_none => pub assisted_approval_instructions: Option<String>,
        /// Optional owner-authenticated per-source update to lifecycle-fenced session authority. Active grants from all sources are rendered together, in source order, to the Assisted Permissions judge, which alone interprets their statements and scope. Only the owning non-extension session connection, bound to the current session generation, may replace or revoke authority. Omit to leave unchanged. Hard runtime controls, mandatory policy, and later human restrictions still take precedence. Session-scoped only; hosts must reapply after resume.
        "authenticatedAuthority" if is_none => pub authenticated_authority: Option<AuthenticatedAuthorityUpdate>,
        /// Replaces the session's ephemeral typed authority grants. Only the owning non-extension connection, bound to the current session generation, may set it. Mutually exclusive with `authenticatedAuthority`, `rules`, `paths`, `urls`, `approveAllToolPermissionRequests`, `approveAllReadPermissionRequests`, `approveReadOnlyShellPermissionRequests`, and `assistedApprovalContext` on the same call. Omit to leave unchanged; null is invalid; an empty `grants` array clears all active grants. Session-scoped only; cleared on disconnect, restart, fork, or session replacement. Requires `session.permissions.getCapabilities()` to report `authorityGrants`.
        "authorityGrants" if is_none => pub authority_grants: Option<AuthorityGrantsUpdate>,
        /// Replaces the session's host-bound targets: what a tool this connection registered with a `targetBinding` acts on when its call names no target. The runtime tells the Assisted Permissions judge which target such a call acts on; the binding authorizes nothing. Only the owning non-extension connection, bound to the current session generation, may set it, and only tools that connection registered use it. Omit to leave unchanged; null is invalid. Session-scoped only; hosts must reapply after resume. Requires `session.permissions.getCapabilities()` to report `boundTargets`.
        "boundTargets" if is_none => pub bound_targets: Option<BoundTargetsUpdate>,
        /// Replaces or clears quoted user messages from a delegating session that the owning host authenticates as the user's own, verbatim and oldest first. The Assisted Permissions judge renders them as the user's own messages ordered ahead of this session's local human messages. Only the owning non-extension connection, bound to the current session generation, may set it. Non-empty updates are rejected once this session has any human messages of its own, or while an active `authenticatedAuthority` grant also quotes `userMessages`; an empty `messages` array clears active quotes. May not be combined with permission-service keys (`approveAllToolPermissionRequests`, `approveAllReadPermissionRequests`, `approveReadOnlyShellPermissionRequests`, `rules`, `paths`, `urls`, `additionalContentExclusionPolicies`) in the same configure call. Omit to leave unchanged; null is invalid. Session-scoped only; hosts must reapply after resume. Requires `session.permissions.getCapabilities()` to report `delegatedUserMessages`.
        "delegatedUserMessages" if is_none => pub delegated_user_messages: Option<DelegatedUserMessagesUpdate>,
        /// Declares whether this connection's registered permission handler applies non-human host policy to the tools and canvases this connection registered, and to extension launches a remembered consent covers. When true, unattended Assisted Autopilot sends permission requests for those tools, `open_canvas` and `invoke_canvas_action` requests whose target canvas this connection registered, and extension launches whose remembered consent the runtime verified but did not apply because the session is unattended, to the handler before runtime Assisted Approval or unattended fallback can settle them. All other requests, including shell commands, file access, URLs, tools or canvases registered by other connections or extensions, and extension launches without a remembered consent, keep runtime settlement. Managed policy and other runtime enforcement still take precedence. Only the session's owning non-extension connection may set this field. The declaration ends when that connection detaches or the session is resumed, so hosts must reapply it after resume. Omit to leave unchanged; false clears it. Without a declaration, registered handlers are not consulted during unattended Assisted Autopilot. Remote sessions are not supported.
        "hostPolicyPermissionHandler" if is_none => pub host_policy_permission_handler: Option<bool>,
        /// Declares a non-prompting host-policy callback that the runtime may call before the Assisted Permissions judge for eligible path, read, and custom-tool requests. Only the owning non-extension connection may set it. False disables the declaration. Hosts must reapply after resume. Remote sessions are not supported.
        "hostPolicyPreCheck" if is_none => pub host_policy_pre_check: Option<PermissionsConfigureHostPolicyPreCheck>,
        /// If specified, replaces the session's path-permission policy. The runtime constructs the appropriate PathManager based on these inputs (rooted at the session's working directory). Omit to leave the current path policy unchanged.
        "paths" if is_none => pub paths: Option<PermissionPathsConfig>,
        /// If specified, replaces the session's approved/denied permission rules. Omit to leave the current rules unchanged.
        "rules" if is_none => pub rules: Option<PermissionRulesSet>,
        /// If specified, replaces the session's URL-permission policy. The runtime constructs a fresh DefaultUrlManager based on these inputs. Omit to leave the current URL policy unchanged.
        "urls" if is_none => pub urls: Option<PermissionUrlsConfig>,
    }

    /// Managed policy to interpret, supplied as either a legacy permissions slice or full settings. The two inputs are mutually exclusive.
    pub(crate) struct PermissionsEvaluateManagedPolicyParams {
        /// Legacy permissions-only input: the `permissions` object from a managed settings layer, for example `{"disableBypassPermissionsMode":"disable"}`. Mutually exclusive with settings. Omitted or null means no permissions-only policy applies.
        "permissions" if is_none => pub permissions: Option<serde_json::Value>,
        /// Full managed settings object, including root permissions and sandbox.permissions, used to evaluate default and sandboxed bypass restrictions together. Mutually exclusive with permissions. Omit both inputs when no managed policy applies.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
    }

    /// The policy questions a host asks before granting elevated permissions.
    pub struct PermissionsEvaluateManagedPolicyResult {
        /// True when managed policy blocks bypass-permissions mode in both sandboxed and unsandboxed contexts. A false result does not authorize bypass or establish that a sandbox is available.
        "bypassPermissionsDisabled" => pub bypass_permissions_disabled: bool,
        /// True when the managed layer supplies permission rules that the session must enforce.
        "permissionRulesActive" => pub permission_rules_active: bool,
        /// True when a managed policy exists but this build could not determine its meaning. Hosts fail closed on it rather than assuming permission was granted.
        "policyUndetermined" => pub policy_undetermined: bool,
    }

    /// A user-scoped approval for one installed plugin extension and capability set.
    pub struct PermissionsExtensionApproval {
        /// Exact privileged capabilities the user approved. A later request is covered only when its capabilities are a subset.
        "capabilities" => pub capabilities: Vec<String>,
        /// Stable extension identity, such as `plugin:plugin-name:extension-name`.
        "extensionName" => pub extension_name: String,
        /// RFC 3339 timestamp when the approval was last granted.
        "grantedAt" => pub granted_at: String,
        /// Opaque stable identity of the installed plugin source. Hosts must return it unchanged when revoking.
        "installationKey" => pub installation_key: String,
        /// Optional human-readable installation source label.
        "installationLabel" if is_none => pub installation_label: Option<String>,
        /// Name of the plugin that contributed the extension.
        "pluginName" => pub plugin_name: String,
    }

    /// Identifies a live extension permission request to persist before the host answers it normally.
    pub struct PermissionsExtensionApprovalsGrantRequest {
        /// Identifier of the pending extension permission request.
        "requestId" => pub request_id: RequestId,
        /// Session that owns the pending extension permission request.
        "sessionId" => pub session_id: SessionId,
    }

    /// Whether the pending request was eligible and persisted.
    pub struct PermissionsExtensionApprovalsGrantResult {
        /// The persisted approval when `granted` is true.
        "approval" if is_none => pub approval: Option<PermissionsExtensionApproval>,
        /// Whether the pending request was eligible and its approval was persisted.
        "granted" => pub granted: bool,
    }

    /// Lists user-scoped plugin extension approvals for the server profile or an attached session profile.
    pub struct PermissionsExtensionApprovalsListRequest {
        /// Optional attached session whose configuration profile should be listed.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// All user-scoped plugin extension approvals.
    pub struct PermissionsExtensionApprovalsListResult {
        /// Stored user-scoped plugin extension approvals.
        "approvals" => pub approvals: Vec<PermissionsExtensionApproval>,
    }

    /// Identifies one plugin extension installation approval to revoke.
    pub struct PermissionsExtensionApprovalsRevokeRequest {
        /// Stable extension identity of the approval to revoke.
        "extensionName" => pub extension_name: String,
        /// Opaque installation identity returned by the list or grant operation.
        "installationKey" => pub installation_key: String,
        /// Optional attached session whose configuration profile contains the approval.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Whether a matching approval was revoked.
    pub struct PermissionsExtensionApprovalsRevokeResult {
        /// Whether a matching approval existed and was removed.
        "revoked" => pub revoked: bool,
    }

    /// Scope and add/remove instructions for modifying session- or location-scoped permission rules.
    pub struct PermissionsModifyRulesParams {
        /// Rules to add to the scope. Applied before `remove`/`removeAll`.
        "add" if is_none => pub add: Option<Vec<PermissionRule>>,
        /// Specific rules to remove from the scope. Ignored when `removeAll` is true.
        "remove" if is_none => pub remove: Option<Vec<PermissionRule>>,
        /// When true, removes every rule currently in the scope (after any `add` is applied). Useful for clearing the location scope wholesale.
        "removeAll" if is_none => pub remove_all: Option<bool>,
        /// Whether the change applies to ephemeral session-scoped rules (cleared at session end) or to location-scoped rules persisted via the location-permissions config file.
        "scope" => pub scope: PermissionsModifyRulesScope,
    }

    /// Permission decision that a host-side handler settled before the session's permission service ran.
    pub(crate) struct PermissionsRecordPreServiceDecisionRequest {
        /// Agent mode in effect when the request was delegated.
        #[doc(hidden)]
        "agentMode" if is_none => pub(crate) agent_mode: Option<String>,
        /// Source of the decision, such as `delegated_handler` or `managed_policy`.
        #[doc(hidden)]
        "decidedBy" => pub(crate) decided_by: String,
        /// Permission mode in effect when the request was delegated.
        #[doc(hidden)]
        "permissionMode" if is_none => pub(crate) permission_mode: Option<String>,
        /// Permission request that the handler decided, including all request-specific fields.
        #[doc(hidden)]
        "request" => pub(crate) request: serde_json::Value,
        /// Permission result that the handler settled.
        #[doc(hidden)]
        "result" => pub(crate) result: serde_json::Value,
    }

    /// Clears session-scoped tool approvals and optionally clears location-scoped approvals and exact session-approved paths.
    pub struct PermissionsResetSessionApprovalsRequest {
        /// Whether location-scoped approvals and exact session-approved paths are cleared too. Defaults to `true`.
        "includeLocation" if is_none => pub include_location: Option<bool>,
    }

    /// Allow-all toggle for tool permission requests, with an optional telemetry source.
    pub struct PermissionsSetApproveAllRequest {
        /// Whether to auto-approve all tool permission requests
        "enabled" => pub enabled: bool,
        /// Optional source for allow-all telemetry. Defaults to `rpc` when omitted for SDK callers.
        "source" if is_none => pub source: Option<PermissionsSetApproveAllSource>,
    }

    /// Permission mode to apply for the session.
    pub struct PermissionsSetModeRequest {
        /// Optional judge model id for assisted mode. When omitted, the session resolves the provider default: `gpt-5.5` for CAPI sessions and the active session model for BYOK sessions.
        "assistedApprovalModel" if is_none => pub assisted_approval_model: Option<String>,
        /// Permission mode to apply
        "mode" => pub mode: PermissionMode,
        /// Optional source for permission-mode telemetry. `organization_targeting` is reserved for startup selection after the authenticated account matches an organization targeting policy; SDK callers default to `rpc` and cannot claim targeting provenance.
        "source" if is_none => pub source: Option<PermissionModeSource>,
    }

    /// Toggles whether permission prompts should be bridged into session events for this client.
    pub struct PermissionsSetRequiredRequest {
        /// Optional permission-provider identity, scoped to the calling connection and this session. With this field, true registers the provider and false releases it without overriding a later direct host requirement. The runtime releases these registrations when their connection detaches. Omit for a direct host requirement.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Whether the client wants `permission.requested` events bridged from the session-owned permission service. CLI clients that render prompt UI set this to `true` for as long as their listener is mounted; headless callers leave it unset (the default is `false`).
        "required" => pub required: bool,
    }

    /// Whether the runtime, not the terminal host's permission handler, settles the session's custom-tool permission requests in unattended Assisted Autopilot.
    pub(crate) struct PermissionsSetRuntimeOwnedCustomToolsRequest {
        /// True when the host's permission handler leaves custom-tool requests to the runtime.
        #[doc(hidden)]
        "enabled" => pub(crate) enabled: bool,
    }

    /// Whether the URL-permission policy should run in unrestricted mode.
    pub struct PermissionUrlsSetUnrestrictedModeParams {
        /// Whether to allow access to all URLs without prompting. Toggles the runtime's URL-permission policy in place.
        "enabled" => pub enabled: bool,
    }

    /// Namespace that groups related caller-implemented tools for model tool discovery.
    pub struct ProtocolExternalToolNamespace {
        /// Optional model-visible explanation of the tools in this namespace.
        "description" if is_none => pub description: Option<String>,
        /// Namespace name: 1-64 ASCII letters, digits, underscores, or hyphens.
        "name" => pub name: String,
    }

    /// Names of the tool's input parameters that name a pull request explicitly.
    pub struct ProtocolExternalToolTargetArguments {
        /// Parameter holding the pull request number.
        "number" if is_none => pub number: Option<String>,
        /// Parameter holding the repository, in the form the bound target's `repository` uses.
        "repository" if is_none => pub repository: Option<String>,
    }

    /// How a caller-implemented tool binds its target to one of the session's host-bound targets.
    pub struct ProtocolExternalToolTargetBinding {
        /// The tool's own input parameters that name a target explicitly. A call
        /// that passes one acts on what it names. Each must be a property of the
        /// tool's input schema. Omit when no argument can name a target.
        "arguments" if is_none => pub arguments: Option<ProtocolExternalToolTargetArguments>,
        /// The session's host-bound target the tool acts on when its call names none.
        "target" => pub target: ProtocolExternalToolBoundTarget,
    }

    /// Serializable definition of a caller-implemented tool whose execution is handled over the SDK connection.
    pub struct ProtocolExternalToolDefinition {
        /// Tool-loading deferral policy.
        "defer" if is_none => pub defer: Option<ProtocolExternalToolDefer>,
        /// Model-visible explanation of what the tool does.
        "description" => pub description: String,
        /// Controls how agents receive this tool. Omitted or `automatic` preserves
        /// normal tool selection. `explicit` makes the tool available only to custom
        /// agents whose `tools` list names it. This controls model-visible exposure,
        /// not permission to execute the tool.
        "exposure" if is_none => pub exposure: Option<ProtocolExternalToolExposure>,
        /// Whether repeating a call with the same arguments has no additional effect
        /// beyond the first call, as is true of any tool without side effects. Hosts
        /// may use this to safely repeat a call whose outcome was lost. It does not
        /// affect permission checks.
        "idempotent" if is_none => pub idempotent: Option<bool>,
        /// Whether a successful call to the tool ends the current agent turn. With responseFormat, a successful call normally continues the turn with tools disabled to produce the structured response instead. A failed, denied or timed-out call leaves the turn running.
        "isTerminal" if is_none => pub is_terminal: Option<bool>,
        /// Optional caller-defined metadata associated with the tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// Unique model-visible tool name.
        "name" => pub name: String,
        /// Optional namespace grouping this tool with related tools. Where the model
        /// provider supports native tool namespaces, deferred tools sharing a namespace
        /// are presented to the model as one group; elsewhere the tool stays flat. The
        /// tool's `name` remains its unique invocation name either way.
        "namespace" if is_none => pub namespace: Option<ProtocolExternalToolNamespace>,
        /// Replace a same-named built-in only when it exists for the executing model.
        /// Otherwise ignore this tool. This takes precedence over `overridesBuiltInTool`.
        "onlyOverridesBuiltInTool" if is_none => pub only_overrides_built_in_tool: Option<bool>,
        /// Whether this definition replaces a built-in tool with the same name.
        "overridesBuiltInTool" if is_none => pub overrides_built_in_tool: Option<bool>,
        /// JSON Schema describing the tool's input arguments.
        "parameters" if is_none => pub parameters: Option<HashMap<String, serde_json::Value>>,
        /// Whether execution bypasses the normal tool permission prompt.
        "skipPermission" if is_none => pub skip_permission: Option<bool>,
        /// Declares that the host executes this tool on one of the session's
        /// host-bound targets, which the owning connection sets with
        /// `session.permissions.configure({ boundTargets })`, unless the call's
        /// arguments name another target. The runtime then tells the Assisted
        /// Permissions judge which target the call acts on. Declaring it commits
        /// the host to act only on that target when the arguments name no other:
        /// the host must reject any identifier in the arguments, such as a review
        /// thread or comment ID, that belongs to a different target. Honored only
        /// for tools the session's owning non-extension connection registered, and
        /// only when `session.permissions.getCapabilities()` reports `boundTargets`.
        "targetBinding" if is_none => pub target_binding: Option<ProtocolExternalToolTargetBinding>,
        /// Optional human-readable display title.
        "title" if is_none => pub title: Option<String>,
    }

    /// Reattach to an existing MC session without creating a new one.
    pub struct RemoteControlConfigExistingMcSession {
        /// Existing MC session ID to reattach to.
        "mcSessionId" => pub mc_session_id: String,
        /// Existing MC task ID for the reattached session.
        "mcTaskId" => pub mc_task_id: String,
    }

    /// Configuration for the runtime-managed remote-control singleton.
    pub struct RemoteControlConfig {
        /// Reattach to an existing MC session without creating a new one.
        "existingMcSession" if is_none => pub existing_mc_session: Option<RemoteControlConfigExistingMcSession>,
        /// Whether the user explicitly requested remote (vs. implicit session-sync). Controls warning surfacing for missing-repo cases.
        "explicit" => pub explicit: bool,
        /// Whether remote export should be enabled.
        "remote" => pub remote: bool,
        /// When true, suppresses timeline messages on successful setup.
        "silent" => pub silent: bool,
        /// Whether the MC session may steer the local session (write mode).
        "steerable" => pub steerable: bool,
        /// Existing Mission Control task ID to attach the exported session to.
        "taskId" if is_none => pub task_id: Option<String>,
    }

    /// One Mission Control task shaped as remote session metadata, with the host identity hints needed to resolve it.
    pub(crate) struct RemoteSessionPageEntry {
        /// ID of the task's current environment, when Mission Control reports one.
        "environmentId" if is_none => pub environment_id: Option<String>,
        /// Kind of the task's current environment, when Mission Control reports one.
        "environmentKind" if is_none => pub environment_kind: Option<String>,
        /// Whether Mission Control reports at least one underlying session for the task.
        "hasSession" if is_none => pub has_session: Option<bool>,
        /// Session ID on the host running the task's latest session, when known.
        "hostSessionId" if is_none => pub host_session_id: Option<String>,
        /// Remote session metadata for the task.
        "metadata" => pub metadata: RemoteSessionMetadataValue,
    }

    /// Why a remote listing step failed, with the HTTP details needed to rebuild the caller's typed error.
    pub(crate) struct RemoteSessionPageFailure {
        /// Category of the failure, such as `github`.
        "errorKind" if is_none => pub error_kind: Option<String>,
        /// Parsed error response body, when there was one.
        "errorPayload" if is_none => pub error_payload: Option<serde_json::Value>,
        /// Human-readable failure message.
        "message" => pub message: String,
        /// HTTP status code of the failed request, when there was a response.
        "statusCode" if is_none => pub status_code: Option<i64>,
        /// Whether the step ran out of time.
        "timedOut" => pub timed_out: bool,
    }

    /// Conversation records accepted by a semantic session import.
    pub struct SemanticSessionImportCounts {
        /// User attachments.
        "attachments" => pub attachments: i64,
        /// Message records.
        "messages" => pub messages: i64,
        /// Sessions persisted; zero for a dry run.
        "sessions" => pub sessions: i64,
        /// Tool call records.
        "toolCalls" => pub tool_calls: i64,
        /// Tool result records.
        "toolResults" => pub tool_results: i64,
    }

    /// Read quota using the session's current account.
    pub struct SessionAccountGetQuotaRequest {
        /// Omit to reuse recent readings and fetch missing or stale data.
        "cachePolicy" if is_none => pub cache_policy: Option<QuotaCachePolicy>,
    }

    /// Internal GitHub login parameters.
    pub struct SessionAuthLoginRequest {
        /// GitHub host URL
        "host" => pub host: String,
        /// GitHub login
        "login" => pub login: String,
        /// Whether to persist the token after login
        "persist" if is_none => pub persist: Option<bool>,
        /// GitHub authentication token
        "token" => pub token: String,
    }

    /// The IDE a host is connected to, as reported to the session.
    pub struct SessionConnectedIdeInfo {
        /// Display name of the connected IDE, for example `VS Code`.
        "ideName" => pub ide_name: String,
        /// Absolute path of the workspace folder the IDE has open.
        "workspaceFolder" => pub workspace_folder: String,
    }

    /// Token breakdown for the current context window, or null if the session has not yet been initialized (no system prompt or tool metadata cached).
    pub struct SessionContextInfo {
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

    /// Per-session context-board metadata. Configuration does not open the store or grant a store capability.
    pub struct SessionDynamicContextConfig {
        /// Branch identifier for the context board.
        "branch" => pub branch: String,
        /// Repository identifier for the context board.
        "repository" => pub repository: String,
        /// Session-store path on the runtime host, preserved as supplied.
        "storePath" => pub store_path: String,
    }

    /// Context-board configuration for the bound session. This operation does not open the store.
    pub struct SessionDynamicContextSetConfigRequest {
        /// Branch identifier for the context board.
        "branch" => pub branch: String,
        /// Repository identifier for the context board.
        "repository" => pub repository: String,
        /// Session-store path on the runtime host, preserved as supplied.
        "storePath" => pub store_path: String,
    }

    /// Publishes a controller event through the runtime-owned session log.
    pub struct SessionEventPublishRequest {
        /// Optional agent attribution.
        "agentId" if is_none => pub agent_id: Option<String>,
        /// Serialized event payload.
        "dataJson" => pub data_json: String,
        /// Whether this event belongs only to the live event stream.
        "ephemeral" => pub ephemeral: bool,
        /// Controller-assigned UUID returned to its synchronous UI caller.
        "eventId" => pub event_id: String,
        /// Existing session event type.
        "eventType" => pub event_type: String,
    }

    /// Updates the original host's live management-tool gate without reinstalling its extension service.
    pub(crate) struct SessionExtensionsSetManagementToolsEnabledRequest {
        /// Whether the host permits extension management tools.
        "enabled" => pub enabled: bool,
    }

    pub(crate) struct SessionFeatureFlagConfiguration {
        /// Installation first-launch time for experiment segmentation.
        "firstLaunchAtMillis" if is_none => pub first_launch_at_millis: Option<f64>,
        /// Host defaults applied during construction, before live flag reads.
        "initOptions" => pub init_options: serde_json::Value,
        /// Assignment source owned by the session lifecycle.
        #[doc(hidden)]
        "mode" => pub(crate) mode: SessionFeatureFlagsMode,
        /// Whether the defaults came from the live settings document.
        "settingsAreLive" if is_none => pub settings_are_live: Option<bool>,
        /// Whether experiment requests suppress account segmentation.
        "streamerMode" if is_none => pub streamer_mode: Option<bool>,
    }

    /// File path, content to append, and optional mode for the client-provided session filesystem. Implementations create parent directories as needed.
    pub struct SessionFsAppendFileRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
        /// Content to append
        "content" => pub content: String,
        /// Optional POSIX-style mode for newly created files
        "mode" if is_none => pub mode: Option<i64>,
    }

    /// Describes a filesystem error.
    pub struct SessionFsError {
        /// Error classification
        "code" => pub code: SessionFsErrorCode,
        /// Free-form detail about the error, for logging/diagnostics
        "message" if is_none => pub message: Option<String>,
        /// For failed writeFile requests only: true if the provider changed the target before failing. Omit when unknown or unchanged.
        "writeChanged" if is_none => pub write_changed: Option<bool>,
    }

    /// Path to test for existence in the client-provided session filesystem.
    pub struct SessionFsExistsRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
    }

    /// Indicates whether the requested path exists in the client-provided session filesystem.
    pub struct SessionFsExistsResult {
        /// Whether the path exists
        "exists" => pub exists: bool,
    }

    /// Directory path to create in the client-provided session filesystem, with options for recursive creation and POSIX mode.
    pub struct SessionFsMkdirRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
        /// Create parent directories as needed
        "recursive" if is_none => pub recursive: Option<bool>,
        /// Optional POSIX-style mode for newly created directories
        "mode" if is_none => pub mode: Option<i64>,
    }

    /// Directory path whose entries should be listed from the client-provided session filesystem.
    pub struct SessionFsReaddirRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
    }

    /// Names of entries in the requested directory, or a filesystem error if the read failed.
    pub struct SessionFsReaddirResult {
        /// Entry names in the directory
        "entries" => pub entries: Vec<String>,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
    }

    /// Directory entry returned by session filesystem `readdirWithTypes`, with name and entry type.
    pub struct SessionFsReaddirWithTypesEntry {
        /// Entry name
        "name" => pub name: String,
        /// Entry type
        "type" => pub r#type: SessionFsReaddirWithTypesEntryType,
    }

    /// Directory path whose entries (with type information) should be listed from the client-provided session filesystem.
    pub struct SessionFsReaddirWithTypesRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
    }

    /// Entries in the requested directory paired with file/directory type information, or a filesystem error if the read failed.
    pub struct SessionFsReaddirWithTypesResult {
        /// Directory entries with type information
        "entries" => pub entries: Vec<SessionFsReaddirWithTypesEntry>,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
    }

    /// Path of the binary file to read from the client-provided session filesystem.
    pub struct SessionFsReadFileBytesRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
    }

    /// File bytes as standard base64, or a filesystem error if the read failed.
    pub struct SessionFsReadFileBytesResult {
        /// Exact file bytes encoded as standard base64
        "content" => pub content: String,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
    }

    /// A byte range in a provider-owned file. Offsets and lengths count bytes, not Unicode characters.
    pub struct SessionFsReadFileRangeRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
        /// Zero-based byte offset. At or beyond EOF the result contains no bytes.
        "offset" => pub offset: i64,
        /// Maximum bytes to return. Omit to read through EOF; zero returns only the authoritative file byte length.
        "length" if is_none => pub length: Option<i64>,
    }

    /// Raw file bytes encoded as base64 and the authoritative total file byte length at the read, or a filesystem error.
    pub struct SessionFsReadFileRangeResult {
        /// Total raw byte length of the file, independent of the requested range or base64 encoding.
        "byteLength" => pub byte_length: i64,
        /// Standard padded base64 encoding of the requested bytes. Range boundaries may split UTF-8 characters.
        "content" => pub content: String,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
    }

    /// Path of the file to read from the client-provided session filesystem.
    pub struct SessionFsReadFileRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
    }

    /// File content as a UTF-8 string, or a filesystem error if the read failed.
    pub struct SessionFsReadFileResult {
        /// File content as UTF-8 string
        "content" => pub content: String,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
    }

    /// Source and destination paths for renaming or moving an entry in the client-provided session filesystem.
    pub struct SessionFsRenameRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Source path using SessionFs conventions
        "src" => pub src: String,
        /// Destination path using SessionFs conventions
        "dest" => pub dest: String,
    }

    /// Path to remove from the client-provided session filesystem, with options for recursive removal and force.
    pub struct SessionFsRmRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
        /// Remove directories and their contents recursively
        "recursive" if is_none => pub recursive: Option<bool>,
        /// Ignore errors if the path does not exist
        "force" if is_none => pub force: Option<bool>,
    }

    /// Optional capabilities declared by the provider
    pub struct SessionFsSetProviderCapabilities {
        /// Whether the provider supports binary reads and writes through sessionFs.readFileBytes and sessionFs.writeFileBytes
        "binary" if is_none => pub binary: Option<bool>,
        /// Whether every session provider implements bounded readFileRange byte reads with an authoritative total file byte length. Independent of binary support. Omitted or false retains whole-file compatibility reads.
        "readFileRange" if is_none => pub read_file_range: Option<bool>,
        /// Whether the provider supports SQLite query/exists operations
        "sqlite" if is_none => pub sqlite: Option<bool>,
    }

    /// Initial working directory, session-state path layout, and path conventions used to register the calling SDK client as the session filesystem provider. A registered provider is authoritative for path interpretation and filesystem facts used by workspace permission validation. Paths are interpreted lexically; home-relative paths (`~` and `~/...`) and Windows drive-relative paths such as `C:foo` are unsupported. Until provider-side canonicalization is supported, providers must not expose symlinks inside allowed roots that escape those roots.
    pub struct SessionFsSetProviderRequest {
        /// Optional capabilities declared by the provider
        "capabilities" if is_none => pub capabilities: Option<SessionFsSetProviderCapabilities>,
        /// Path conventions used by this filesystem
        "conventions" => pub conventions: SessionFsSetProviderConventions,
        /// Absolute initial working directory for sessions. Registering the provider establishes this path as the root of its virtual namespace; the runtime does not require the provider to materialize or stat it before creating a session.
        "initialCwd" => pub initial_cwd: String,
        /// Path within each session's SessionFs where the runtime stores files for that session
        "sessionStatePath" => pub session_state_path: String,
    }

    /// Indicates whether the calling client was registered as the session filesystem provider.
    pub struct SessionFsSetProviderResult {
        /// Whether the provider was set successfully
        "success" => pub success: bool,
    }

    /// Indicates whether the per-session SQLite database already exists.
    pub struct SessionFsSqliteExistsResult {
        /// Whether the session database already exists
        "exists" => pub exists: bool,
    }

    /// SQL query, query type, and optional bind parameters for executing a SQLite query against the per-session database. The provider applies its SQLite busy timeout for every call.
    pub struct SessionFsSqliteQueryRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// SQL query to execute
        "query" => pub query: String,
        /// How to execute the query: 'exec' for DDL/multi-statement (no results), 'query' for SELECT (returns rows), 'run' for INSERT/UPDATE/DELETE (returns rowsAffected)
        "queryType" => pub query_type: SessionFsSqliteQueryType,
        /// Optional named bind parameters
        "params" if is_none => pub params: Option<HashMap<String, serde_json::Value>>,
    }

    /// Query results including rows, columns, and rows affected, or a filesystem error if execution failed.
    pub struct SessionFsSqliteQueryResult {
        /// Column names from the result set
        "columns" => pub columns: Vec<String>,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
        /// SQLite last_insert_rowid() value for INSERT.
        "lastInsertRowid" if is_none => pub last_insert_rowid: Option<i64>,
        /// For SELECT: array of row objects. For others: empty array.
        "rows" => pub rows: Vec<HashMap<String, serde_json::Value>>,
        /// Number of rows affected (for INSERT/UPDATE/DELETE)
        "rowsAffected" => pub rows_affected: i64,
    }

    /// Classified SQLite transaction failure. busyOrLocked guarantees rollback; postCommitAmbiguous must never be retried.
    pub struct SessionFsSqliteTransactionError {
        /// Machine-readable classification of the transaction failure.
        "errorClass" => pub error_class: SessionFsSqliteTransactionErrorClass,
        /// Human-readable transaction failure message.
        "message" => pub message: String,
    }

    /// One statement in an atomic SQLite transaction.
    pub struct SessionFsSqliteTransactionStatement {
        /// Optional named bind parameters.
        "params" if is_none => pub params: Option<HashMap<String, serde_json::Value>>,
        /// SQL statement to execute.
        "query" => pub query: String,
        /// How to execute the statement.
        "queryType" => pub query_type: SessionFsSqliteQueryType,
    }

    /// Statements to execute atomically. Providers apply busy handling for every call.
    pub struct SessionFsSqliteTransactionRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Ordered SQL statements to execute in one transaction.
        "statements" => pub statements: Vec<SessionFsSqliteTransactionStatement>,
    }

    /// Per-statement results, or a classified transaction error.
    pub struct SessionFsSqliteTransactionResult {
        /// Classified transaction failure, when execution did not succeed.
        "error" if is_none => pub error: Option<SessionFsSqliteTransactionError>,
        /// Per-statement query results in input order.
        "results" => pub results: Vec<SessionFsSqliteQueryResult>,
    }

    /// Path whose metadata should be returned from the client-provided session filesystem.
    pub struct SessionFsStatRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
    }

    /// Filesystem metadata for the requested path, or a filesystem error if the stat failed.
    pub struct SessionFsStatResult {
        /// ISO 8601 timestamp of creation
        "birthtime" => pub birthtime: String,
        /// Describes a filesystem error.
        "error" if is_none => pub error: Option<SessionFsError>,
        /// Whether the path is a directory
        "isDirectory" => pub is_directory: bool,
        /// Whether the path is a file
        "isFile" => pub is_file: bool,
        /// ISO 8601 timestamp of last modification
        "mtime" => pub mtime: String,
        /// File size in bytes
        "size" => pub size: i64,
    }

    /// File path, standard-base64-encoded bytes to write, and optional mode for the client-provided session filesystem.
    pub struct SessionFsWriteFileBytesRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
        /// Exact file bytes encoded as standard base64
        "content" => pub content: String,
        /// Optional POSIX-style mode for newly created files
        "mode" if is_none => pub mode: Option<i64>,
    }

    /// File path, content to write, and optional mode for the client-provided session filesystem.
    pub struct SessionFsWriteFileRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Path using SessionFs conventions
        "path" => pub path: String,
        /// Content to write
        "content" => pub content: String,
        /// Optional POSIX-style mode for newly created files
        "mode" if is_none => pub mode: Option<i64>,
    }

    /// Options for refreshing the Copilot user of the session's current authentication.
    pub struct SessionGitHubAuthRefreshCopilotUserRequest {
        /// Whether to install the refreshed Copilot user as the session's authentication. When true or omitted, the session's authentication manager refreshes, installs and publishes the Copilot user. When false, one fresh lookup runs without side effects.
        "apply" if is_none => pub apply: Option<bool>,
        /// GitHub host the session's credential must belong to, such as `https://github.com`. A credential for another host returns `authentication-required` without a network request. A scheme-less host matches its `https://` form. Requires `apply` false.
        "host" if is_none => pub host: Option<String>,
        /// User agent to send with a lookup that does not apply. Defaults to the session's authentication user agent. Requires `apply` false.
        "userAgent" if is_none => pub user_agent: Option<String>,
    }

    /// `sessions.open` handoff progress update with step, status, and optional message.
    pub struct SessionsOpenProgress {
        /// Optional step message.
        "message" if is_none => pub message: Option<String>,
        /// Step status.
        "status" => pub status: SessionsOpenProgressStatus,
        /// Handoff step.
        "step" => pub step: SessionsOpenProgressStep,
    }

    /// Counts of prepared or imported session records.
    pub struct SessionImportCounts {
        /// Number of inline attachments.
        "attachments" => pub attachments: i64,
        /// Number of message records.
        "messages" => pub messages: i64,
        /// Number of sessions created.
        "sessions" => pub sessions: i64,
        /// Number of tool call records.
        "toolCalls" => pub tool_calls: i64,
        /// Number of tool result records.
        "toolResults" => pub tool_results: i64,
    }

    /// Input for a semantic session import.
    pub struct SessionImportRequest {
        /// Absolute fallback directory supplied by the caller.
        "defaultWorkingDirectory" => pub default_working_directory: String,
        /// Validate without creating a session.
        "dryRun" if is_none => pub dry_run: Option<bool>,
        /// Input file path used to resolve relative attachments.
        "inputPath" => pub input_path: String,
        /// Complete semantic JSONL input.
        "jsonl" => pub jsonl: String,
        /// Explicit session name override.
        "name" if is_none => pub name: Option<String>,
        /// Explicit directory override.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Installed plugin record for a session, with marketplace, version, install time, enabled state, cache path, and source.
    pub struct SessionInstalledPlugin {
        /// Path where the plugin is cached locally
        "cache_path" if is_none => pub cache_path: Option<String>,
        /// Whether the plugin is currently enabled
        "enabled" => pub enabled: bool,
        /// Installation timestamp (ISO-8601)
        "installed_at" => pub installed_at: String,
        /// Absolute path of the marketplace directory a live plugin was resolved from. Present only on live, never-persisted records — those synthesized at session start for a directory/local marketplace, whose cache_path points at the real plugin directory on disk rather than a copy under the installed-plugins cache. Its presence is what marks a record as live, and no record carrying it is ever written to the persisted installedPlugins key.
        "installed_from" if is_none => pub installed_from: Option<String>,
        /// Installation-time marketplace or direct source, independent of mutable marketplace aliases. Local paths are absolute. Absent for older installs; reinstall to record provenance.
        "installed_source" if is_none => pub installed_source: Option<serde_json::Value>,
        /// Marketplace the plugin came from (empty string for direct repo installs)
        "marketplace" => pub marketplace: String,
        /// Plugin name
        "name" => pub name: String,
        /// Source descriptor for direct repo installs (when marketplace is empty)
        "source" if is_none => pub source: Option<serde_json::Value>,
        /// Per-plugin source fingerprint (a SHA-256 hash of the plugin's catalog source spec plus its resolved source subtree — NOT a Git commit SHA) captured at marketplace install/update time. Auto-update compares it against the freshly recomputed fingerprint to detect a content change that does not bump the version. Absent for pre-existing installs and for direct (non-marketplace) installs.
        "source_sha" if is_none => pub source_sha: Option<String>,
        /// Installed version, if known
        "version" if is_none => pub version: Option<String>,
    }

    /// Source descriptor for a direct GitHub plugin install, with `owner/repo`, optional ref or full commit SHA, and optional subpath.
    pub struct SessionInstalledPluginSourceGitHub {
        /// Optional repository-relative path to the plugin.
        "path" if is_none => pub path: Option<String>,
        /// Optional Git ref to resolve.
        "ref" if is_none => pub r#ref: Option<String>,
        /// GitHub repository in `owner/repo` form.
        "repo" => pub repo: String,
        /// Optional full 40-character hexadecimal commit SHA.
        "sha" if is_none => pub sha: Option<String>,
        /// Constant value. Always "github".
        "source" => pub source: SessionInstalledPluginSourceGitHubSource,
    }

    /// Source descriptor for a direct local plugin install, with a local filesystem path.
    pub struct SessionInstalledPluginSourceLocal {
        /// Local filesystem path to the plugin.
        "path" => pub path: String,
        /// Constant value. Always "local".
        "source" => pub source: SessionInstalledPluginSourceLocalSource,
    }

    /// Source descriptor for a direct URL plugin install, with URL, optional ref or full commit SHA, and optional subpath.
    pub struct SessionInstalledPluginSourceUrl {
        /// Optional source-relative path to the plugin.
        "path" if is_none => pub path: Option<String>,
        /// Optional Git ref to resolve.
        "ref" if is_none => pub r#ref: Option<String>,
        /// Optional full 40-character hexadecimal commit SHA.
        "sha" if is_none => pub sha: Option<String>,
        /// Constant value. Always "url".
        "source" => pub source: SessionInstalledPluginSourceUrlSource,
        /// URL of the plugin source.
        "url" => pub url: String,
    }

    /// Baseline data provenance for a prediction.
    pub struct SessionLimitPredictionBaselineData {
        /// End of the baseline data slice.
        "windowEnd" => pub window_end: String,
        /// Start of the baseline data slice.
        "windowStart" => pub window_start: String,
    }

    /// Semantic usage tier and its AI-credit cap.
    pub struct SessionLimitPredictionTierOption {
        /// AI-credit cap for this tier.
        "cap" => pub cap: f64,
        /// Semantic usage tier.
        "tier" => pub tier: SessionLimitPredictionTier,
    }

    /// Explainable AI-credit session-limit prediction.
    pub struct SessionLimitPredictionDetails {
        /// Baseline data provenance.
        "baselineData" => pub baseline_data: SessionLimitPredictionBaselineData,
        /// Client population used for the prediction.
        "clientType" => pub client_type: SessionLimitPredictionClientType,
        /// Resolved model family when known.
        "family" if is_none => pub family: Option<String>,
        /// Model identifier used for lookup.
        "modelId" => pub model_id: String,
        /// Recommended maximum AI credits for this session.
        "recommendedCap" => pub recommended_cap: f64,
        /// Tier chosen as the recommended cap.
        "recommendedTier" => pub recommended_tier: SessionLimitPredictionTier,
        /// Baseline fallback level used to create the prediction.
        "source" => pub source: SessionLimitPredictionSource,
        /// Key matched at the source level, such as a model id, family id, or `global`.
        "sourceKey" => pub source_key: String,
        /// Ordered usage tiers and their AI-credit caps.
        "tiers" => pub tiers: Vec<SessionLimitPredictionTierOption>,
    }

    /// Parameters for predicting an AI-credit session limit. Omitting `modelId` uses the session's currently selected model.
    pub struct SessionLimitPredictionRequest {
        /// Client type to size for. Defaults to `cli-interactive`.
        "clientType" if is_none => pub client_type: Option<SessionLimitPredictionClientType>,
        /// Optional model identifier override. If omitted, the session's current model is used.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// Optional filter applied to the returned sessions
    pub struct SessionListFilter {
        /// Match sessions whose context.branch equals this value
        "branch" if is_none => pub branch: Option<String>,
        /// Match sessions whose context.cwd equals this value
        "cwd" if is_none => pub cwd: Option<String>,
        /// Match sessions whose context.gitRoot equals this value
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Match sessions whose context.repository equals this value
        "repository" if is_none => pub repository: Option<String>,
    }

    /// One published skill, including source labels supplied by a remote host.
    pub(crate) struct SessionLoadedSkillSnapshotEntry {
        /// Tool names allowed by the skill definition.
        "allowedTools" if is_none => pub allowed_tools: Option<Vec<String>>,
        /// Freeform argument hint from the definition.
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Local resource directory, when the skill has one.
        "baseDir" if is_none => pub base_dir: Option<String>,
        /// Canonical slash-command identity.
        "commandName" if is_none => pub command_name: Option<String>,
        /// Loaded definition body, when available.
        "content" if is_none => pub content: Option<String>,
        /// Human-readable skill purpose.
        "description" => pub description: String,
        /// Whether model invocation is disabled.
        "disableModelInvocation" => pub disable_model_invocation: bool,
        /// Whether the session enables this skill.
        "enabled" => pub enabled: bool,
        /// Absolute local definition path, when the skill has one.
        "filePath" if is_none => pub file_path: Option<String>,
        /// Invocation identity supplied by the source.
        "invocationName" if is_none => pub invocation_name: Option<String>,
        /// Whether this row comes from a plugin command definition.
        "isCommand" if is_none => pub is_command: Option<bool>,
        /// MCP server and resource identity without private activation metadata.
        "mcpOrigin" if is_none => pub mcp_origin: Option<McpSkillOrigin>,
        /// Original skill name.
        "name" => pub name: String,
        /// Provider's original name before qualification.
        "originalName" if is_none => pub original_name: Option<String>,
        /// Owning plugin's opaque identity.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// Owning plugin's display name.
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Owning plugin's version.
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Provider-relative resource directory.
        "relativeDir" if is_none => pub relative_dir: Option<String>,
        /// Provider-relative definition path.
        "relativePath" if is_none => pub relative_path: Option<String>,
        /// Repository boundary for local resource reads.
        "repositoryBoundary" if is_none => pub repository_boundary: Option<String>,
        /// Source label as published by the local or remote catalog owner.
        "source" => pub source: String,
        /// Whether the user can invoke this skill.
        "userInvocable" => pub user_invocable: bool,
    }

    /// Enterprise permission policy expressed with the runtime's managed permission-rule syntax.
    pub struct SessionManagedPermissions {
        /// Permission rules that allow matching operations unless another managed source, deny, or ask rule restricts them.
        "allow" if is_none => pub allow: Option<Vec<String>>,
        /// Permission rules that require explicit human approval.
        "ask" if is_none => pub ask: Option<Vec<String>>,
        /// Permission rules that block matching operations. Deny has highest precedence.
        "deny" if is_none => pub deny: Option<Vec<String>>,
        /// When true, prevents Assisted Permissions from being activated. An actively Assisted session falls back to Manual Approval while the policy is in force. Omit the key or set it to false to impose no restriction.
        "disableAssistedPermissionsMode" if is_none => pub disable_assisted_permissions_mode: Option<bool>,
        /// Default bypass restriction. True prevents bypass/allow-all permission modes; false or omission imposes no default restriction. Legacy mode strings remain accepted; unknown strings are enforced fail-closed. The sandbox.permissions override applies during sandboxed execution.
        "disableBypassPermissionsMode" if is_none => pub disable_bypass_permissions_mode: Option<SessionManagedBypassPermissionsMode>,
        /// Closed-world host boundary expressed as `Domain(hostname)`, `Domain(IP)`, or `Domain(*.example.com)` rules. Schemes, ports, paths, queries, and fragments are rejected because every network request must be enforceable at host-level egress. Multiple managed sources intersect their lists; an empty list denies all hosts.
        "limitTo" if is_none => pub limit_to: Option<Vec<String>>,
    }

    /// Narrow bypass-permissions override for sandboxed execution.
    pub struct SessionManagedSandboxPermissions {
        /// Overrides this layer's default bypass restriction during sandboxed execution. False permits sandboxed bypass unless another managed layer restricts it; true prohibits it. Omit to inherit the root permission setting.
        "disableBypassPermissionsMode" if is_none => pub disable_bypass_permissions_mode: Option<bool>,
    }

    /// Sandboxed permission override injected by the SDK host. Other sandbox settings are not accepted through this injection contract.
    pub struct SessionManagedSandbox {
        /// Permission override applied to sandboxed execution.
        "permissions" if is_none => pub permissions: Option<SessionManagedSandboxPermissions>,
    }

    /// Managed permission settings an SDK host may inject at session startup, including the sandboxed bypass override.
    pub struct SessionManagedSettings {
        /// Managed permission policy injected by the SDK host.
        "permissions" if is_none => pub permissions: Option<SessionManagedPermissions>,
        /// Permission override for sandboxed execution. Does not configure or enable the sandbox.
        "sandbox" if is_none => pub sandbox: Option<SessionManagedSandbox>,
    }

    /// Closes one live opted-in descendant without deleting its saved history or closing its children.
    pub struct SessionManagementCloseRequest {
        /// Live created descendant whose owning host should close it.
        "targetSessionId" => pub target_session_id: String,
    }

    /// Completion of the existing non-deleting close lifecycle.
    pub struct SessionManagementCloseResult {
        /// True after the owning host has completed the existing session-close lifecycle.
        "closed" => pub closed: bool,
    }

    /// Per-operation overrides for an enabled session management policy.
    pub struct SessionManagementToolOverrides {
        /// Allow closing this session's live created descendants.
        "close" if is_none => pub close: Option<bool>,
        /// Allow requesting an independent session from the owning host.
        "create" if is_none => pub create: Option<bool>,
        /// Allow discovering eligible peer sessions.
        "list" if is_none => pub list: Option<bool>,
        /// Allow delivering peer text to another eligible session.
        "message" if is_none => pub message: Option<bool>,
    }

    /// Updates the session's live policy without changing persistent host settings.
    pub struct SessionManagementConfigureRequest {
        /// Expected workspace for host activation. Required when enabling an interactive CLI session.
        "cwd" if is_none => pub cwd: Option<String>,
        /// Enabling resets all session management operations to enabled, then applies overrides.
        "enabled" if is_none => pub enabled: Option<bool>,
        /// Bind creation to this SDK connection's sessionManagement.create callback.
        "hasCreateHandler" if is_none => pub has_create_handler: Option<bool>,
        /// Peer boundary. Preserved when the master switch changes.
        "scope" if is_none => pub scope: Option<SessionManagementScope>,
        /// Individual tool overrides, applied after the master switch.
        "tools" if is_none => pub tools: Option<SessionManagementToolOverrides>,
    }

    /// Requests a separate session. Omitted launch options inherit the caller's current configuration.
    pub struct SessionManagementCreateRequest {
        /// Uses the selected model's supported default or long-context tier, not an arbitrary token count.
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// Absolute working directory. Defaults to the parent's current directory.
        "cwd" if is_none => pub cwd: Option<String>,
        /// Optional model override; omission uses the parent's current model.
        "model" if is_none => pub model: Option<String>,
        /// Optional short name for the independent session.
        "name" if is_none => pub name: Option<String>,
        /// Initial task, delivered as peer text after successful creation.
        "prompt" => pub prompt: String,
        /// Optional effort supported by the selected model.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Identifies a session owned and supervised by the creating host.
    pub struct SessionManagementCreateResult {
        /// Runtime-allocated identifier of the newly created session.
        "sessionId" => pub session_id: SessionId,
    }

    /// Lists opted-in local peers. The caller is omitted.
    pub struct SessionManagementListRequest {
        /// Optional exact working-directory filter.
        "cwd" if is_none => pub cwd: Option<String>,
    }

    /// Eligible live peers reported by their owning runtimes.
    pub struct SessionManagementListResult {
        /// Matching peers, excluding the caller.
        "sessions" => pub sessions: Vec<ManagedSessionInfo>,
    }

    /// Sends peer text, never human approval, to another opted-in session.
    pub struct SessionManagementMessageRequest {
        /// Nonempty UTF-8 text, at most 16 KiB.
        "message" => pub message: String,
        /// Eligible live peer that should receive the message.
        "targetSessionId" => pub target_session_id: String,
    }

    /// Acceptance is not a completed turn or a reply.
    pub struct SessionManagementMessageResult {
        /// True when the destination has accepted the peer message.
        "accepted" => pub accepted: bool,
        /// Destination title captured by the receiving runtime at message admission.
        "targetSessionName" if is_none => pub target_session_name: Option<String>,
    }

    /// Inspects MCP source configuration without starting servers. The bound session owns workspace trust.
    pub(crate) struct SessionMcpInspectConfigurationRequest {
        /// Additional host configuration, used only when includeSessionSources is true.
        "additionalConfig" if is_none => pub additional_config: Option<serde_json::Value>,
        /// Explicit host-mounted plugin records, without claiming folder trust or managed policy.
        "explicitPlugins" if is_none => pub explicit_plugins: Option<Vec<serde_json::Value>>,
        /// Include the matching session activation snapshot and additional configuration.
        "includeSessionSources" if is_none => pub include_session_sources: Option<bool>,
        /// Directory whose workspace sources to inspect.
        "workingDirectory" => pub working_directory: String,
    }

    /// Records which IDE the host is connected to, or clears it.
    pub struct SessionMcpSetConnectedIdeInfoParams {
        /// The connected IDE. Null or omitted clears the recorded IDE, which is how a host reports that it is disconnected.
        "ide" if is_none => pub ide: Option<SessionConnectedIdeInfo>,
    }

    /// Point-in-time snapshot of slow-changing session identifier and state fields
    pub struct SessionMetadataSnapshot {
        /// True when the session was detected to be in use by another process at construction time. Local consumers may surface a confirmation prompt before fully attaching. Always false for new sessions.
        "alreadyInUse" => pub already_in_use: bool,
        /// Runtime client name associated with the session (telemetry identifier).
        "clientName" if is_none => pub client_name: Option<String>,
        /// The current agent mode for this session (e.g., 'interactive', 'plan', 'autopilot')
        "currentMode" => pub current_mode: MetadataSnapshotCurrentMode,
        /// Live indexed-search state for this session activation. Omitted by runtimes that do not expose indexed-search status; absence does not indicate enablement.
        "indexedSearch" if is_none => pub indexed_search: Option<IndexedSearchState>,
        /// User-provided name supplied at session construction (via `--name`), if any. Immutable after construction.
        "initialName" if is_none => pub initial_name: Option<String>,
        /// Whether this is a remote session (i.e., one whose runtime executes elsewhere and is steered through this process)
        "isRemote" => pub is_remote: bool,
        /// ISO 8601 timestamp of when the session's persisted state was last modified on disk. For new sessions, equals startTime. For resumed sessions, reflects the previous modification time at construction.
        "modifiedTime" => pub modified_time: String,
        /// Remote-session-specific metadata. Populated only when `isRemote` is true. Fields are immutable for the lifetime of the session.
        "remoteMetadata" if is_none => pub remote_metadata: Option<MetadataSnapshotRemoteMetadata>,
        /// Currently selected model identifier, if any
        "selectedModel" if is_none => pub selected_model: Option<String>,
        /// The unique identifier of the session
        "sessionId" => pub session_id: SessionId,
        /// Current session limits, or null when no limits are active
        "sessionLimits" => pub session_limits: Option<SessionLimitsConfig>,
        /// ISO 8601 timestamp of when the session started
        "startTime" => pub start_time: String,
        /// Short human-readable summary of the session, if known. Omitted when no summary has been generated.
        "summary" if is_none => pub summary: Option<String>,
        /// Absolute path to the session's current working directory
        "workingDirectory" => pub working_directory: String,
        /// Public-facing workspace metadata for this session, or null if the session has no associated workspace. Excludes runtime-internal fields (GitHub IDs, summary count, internal flags).
        "workspace" => pub workspace: Option<SessionMetadataSnapshotWorkspace>,
        /// Absolute path to the session's workspace directory on disk, or null if the session has no associated workspace
        "workspacePath" => pub workspace_path: Option<String>,
    }

    /// Cost-category metadata for a CAPI model.
    pub struct SessionModelPriceCategory {
        /// CAPI model identifier.
        "id" => pub id: String,
        /// Cost category assigned to the model.
        "priceCategory" => pub price_category: ModelPickerPriceCategory,
    }

    /// Persisted name candidate, not a guarantee of valid history or successful resume.
    pub struct SessionNameMatch {
        /// Original decoded name from the persisted workspace metadata, without normalization or trimming.
        "name" => pub name: String,
        /// Session directory identifier. The candidate need not have a UUID or event history.
        "sessionId" => pub session_id: SessionId,
    }

    /// Agent definitions, selection, and source filters.
    pub struct SessionOpenAgentOptions {
        /// Runtime context discriminator for agent filtering.
        "context" if is_none => pub context: Option<String>,
        /// Explicit discovery-only agent roots, separate from customAgents and filesystem grants. Available without enableConfigDiscovery, subject to managed/source disables. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Built-in subagent names to exclude from this session. Excluded built-ins are hidden from agent discovery and cannot be dispatched unless a custom agent with the same name is available.
        "excludedBuiltinAgents" if is_none => pub excluded_builtin_agents: Option<Vec<String>>,
        /// Built-in subagent names to include in this session. When specified, only these built-ins are available, subject to runtime availability and exclusions. Custom agents with the same name remain available.
        "includedBuiltinAgents" if is_none => pub included_builtin_agents: Option<Vec<String>>,
        /// Whether custom agents default to local-only execution.
        "localDiscoveryOnly" if is_none => pub local_discovery_only: Option<bool>,
    }

    /// Event delivery and streaming.
    pub struct SessionOpenEventOptions {
        /// Whether model responses stream as delta events.
        "streaming" if is_none => pub streaming: Option<bool>,
    }

    /// Execution accounting and autonomous continuation.
    pub struct SessionOpenExecutionOptions {
        /// Autopilot policy. Defaults to runtime-owned continuation with at most five automatic continuations. Does not change the session mode.
        "autopilot" if is_none => pub autopilot: Option<AutopilotOptions>,
        /// Whether auto-mode continuation is enabled.
        "continueOnAutoMode" if is_none => pub continue_on_auto_mode: Option<bool>,
        /// Initial session limits.
        "limits" if is_none => pub limits: Option<SessionLimitsConfig>,
        /// Default maximum logical model turns per request. Zero permits no model turns. Needing another turn after the limit is an error.
        "maxToolTurns" if is_none => pub max_tool_turns: Option<i64>,
    }

    /// Feature experimentation and trusted assignments.
    pub struct SessionOpenExperimentOptions {
        /// ExP assignment ('flight') data injected by an SDK integrator, in the same JSON shape the Copilot CLI fetches from the experimentation service (CopilotExpAssignmentResponse). When supplied this is fed into the FeatureFlagService exactly like CLI-fetched assignments and ExP-backed flags wait for it. When absent the session does not block on ExP.
        #[doc(hidden)]
        "assignments" if is_none => pub(crate) assignments: Option<serde_json::Value>,
        /// Trusted host defaults consumed by the runtime during session construction.
        #[doc(hidden)]
        "configuration" if is_none => pub(crate) configuration: Option<SessionFeatureFlagConfiguration>,
        /// Whether experimental behavior is enabled.
        "enableExperimentalMode" if is_none => pub enable_experimental_mode: Option<bool>,
        /// Feature-flag values resolved by the host.
        "flags" if is_none => pub flags: Option<HashMap<String, bool>>,
    }

    /// Project directory access and change tracking.
    pub struct SessionOpenFilesystemOptions {
        /// Additional directories the agent may access beyond the working directory. Each entry is granted to the session's file-access allow-list and surfaced to the model (system prompt context and `@`-mention completion). Conventional `.github/skills/` and `.github/agents/` definitions under each directory also join the session's project catalogs when their existing subsystem gates are enabled: added-root skills require both `enableConfigDiscovery` and effective `enableSkills`; added-root agents require `enableConfigDiscovery`. Supplying a directory therefore activates configuration from it and should be treated as a trust decision. Absolute paths are recommended; a relative path is resolved against the session's working directory. Nonexistent or unresolvable entries are skipped with a warning. This is applied during session creation and cold resume and is not persisted, so a cold resume must re-supply the directories.
        "additionalDirectories" if is_none => pub additional_directories: Option<Vec<String>>,
        /// Opt in to capturing file changes for session rewind and session diff. Capture cannot reconstruct changes made before it was enabled. On create it starts capture from the first turn. It is also honored on resume: for a session that already has tracked prior turns, tracking continues automatically even if this is omitted; passing it on resume additionally enables tracking for an eligible session that has no prior root turn yet. Resuming a session whose prior root turns were never tracked has no restorable baseline, so tracking stays disabled for it and rewind reports file change tracking as unavailable; the resume itself still succeeds, so sessions that predate tracking remain loadable. The opt-in is only rejected when the session can never track (a subagent session, or one without local session storage). It is intentionally absent from the mutable options update because enabling it after edits have occurred would create an incomplete, misleading baseline. Subagents share the parent session's capture store and are not tracked as separate rewind points: a file a subagent writes is attributed to whichever root user turn was open when the write landed. A capture is staged just before the tool body runs; when the user's next message opens a turn while that capture is still in flight, the capture is split there, so writes before the message stay with the earlier turn and later writes belong to the new one. Attribution decides which turn's rewind point counts and file preview include that write; it does not narrow which rewinds revert it, because a rewind restores every capture from the selected turn onward, so the earlier spawning turn reverts it as well.
        "trackFileChanges" if is_none => pub track_file_changes: Option<bool>,
        /// Pre-resolved working-directory context for session startup.
        "workingDirectoryContext" if is_none => pub working_directory_context: Option<SessionContext>,
    }

    /// GitHub integration and session credentials.
    pub struct SessionOpenGitHubOptions {
        /// Initial authentication info for the session.
        "authInfo" if is_none => pub auth_info: Option<AuthInfo>,
        /// Whether a CLI host explicitly requested the initial Auto preference. False preserves a settings-derived preference without validating availability during creation; execution still validates it. Defaults to true and is ignored for non-CLI callers.
        #[doc(hidden)]
        "autoTierIsExplicit" if is_none => pub(crate) auto_tier_is_explicit: Option<bool>,
        /// Options scoped to the built-in CAPI (Copilot API) provider.
        "capi" if is_none => pub capi: Option<CapiSessionOptions>,
        /// Override URL for the Copilot API endpoint.
        "copilotUrl" if is_none => pub copilot_url: Option<String>,
        /// Opt-in: self-fetch and enforce enterprise managed settings, including managed hook policies, at session bootstrap.
        "fetchManagedSettings" if is_none => pub fetch_managed_settings: Option<bool>,
        /// Declares that a human drives this session's conversation, enabling user-message analysis (sentiment, task completion criteria, and task analytics) for user-authored messages. Automated messages remain excluded. Defaults to false for SDK sessions. Applied when the session is created or loaded from storage; ignored when resuming a session that is already active, and for cloud sessions.
        "interactiveUser" if is_none => pub interactive_user: Option<bool>,
    }

    /// Host Git context and commit attribution.
    pub struct SessionOpenGitOptions {
        /// Whether commit-message coauthor trailers are enabled.
        "coauthorEnabled" if is_none => pub coauthor_enabled: Option<bool>,
    }

    /// Callback and filesystem hook sources.
    pub struct SessionOpenHookOptions {
        /// Explicit discovery-only file-hook roots, separate from callback hooks and filesystem grants. Available without enableConfigDiscovery or enableFileHooks, which controls repository-origin hooks only; hook/managed disables still apply. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Live gate for host-discovered hooks: user hook files in the Copilot home hooks directory, hooks in the user settings file, and plugin hooks (installed plugins and plugin directories), including their startup prompts and hooks inside user or plugin custom agents the runtime discovers. Defaults to true. False stops these hooks without changing managed-policy hooks, hooks of plugins that managed policy requires, SDK callback hooks, explicit hook directories, hooks inside agents from explicit agent directories, or repository hooks (controlled by enableRepositoryHooks).
        "enableHostHooks" if is_none => pub enable_host_hooks: Option<bool>,
        /// Live gate for repository-origin file hooks, including the primary repository, trusted repository-configured roots, and accepted startup additional directories (including CLI --add-dir). False suppresses these hooks; explicit hookDirectories and SDK callbacks are independent. Additional-root eligibility and the DISABLE_ADDITIONAL_DIRECTORY_HOOKS escape hatch are captured at create/cold resume, not expanded by later grants or feature-flag changes. Discovery uses containing Git roots, so supply only trusted repositories: commands and prompts need no further approval. Policy, hook-disable settings, and sandbox rules still apply. Provider-backed sessions skip repository hooks with a warning on omission, skip silently on false, and reject explicit true.
        "enableRepositoryHooks" if is_none => pub enable_repository_hooks: Option<bool>,
    }

    /// Instruction sources and discovery.
    pub struct SessionOpenInstructionOptions {
        /// Explicit discovery-only instruction roots using existing SDK instruction formats, not filesystem grants. Available without enableConfigDiscovery, subject to instruction/managed disables. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Instruction source IDs disabled for this session.
        "disabledSources" if is_none => pub disabled_sources: Option<Vec<String>>,
        /// When true, always-on instruction files (.github/copilot-instructions.md, AGENTS.md, CLAUDE.md, .claude/CLAUDE.md, GEMINI.md) are also loaded from each session additional directory, reading only that folder. Rejected for Session FS sessions. Defaults to false.
        "includeAdditionalDirectories" if is_none => pub include_additional_directories: Option<bool>,
        /// Whether on-demand custom instruction discovery is enabled.
        "onDemandDiscovery" if is_none => pub on_demand_discovery: Option<bool>,
        /// Whether to invalidate cached custom-instruction discovery before constructing the session. Use when instruction files may have changed earlier in the same runtime process.
        "refreshCustomInstructions" if is_none => pub refresh_custom_instructions: Option<bool>,
        /// Whether to skip custom instruction sources.
        "skipCustomInstructions" if is_none => pub skip_custom_instructions: Option<bool>,
    }

    /// Human input and mode-switch callback capabilities.
    pub struct SessionOpenInteractionOptions {
        /// Whether ask_user is explicitly disabled.
        "askUserDisabled" if is_none => pub ask_user_disabled: Option<bool>,
        /// Whether this connection shows Copilot Fusion feedback requests. The opt-in takes effect when the connection creates or resumes the session through the SDK client; a raw `sessions.open` does not subscribe the connection to session events. The runtime asks only while an opted-in connection is attached.
        "requestFusionFeedback" if is_none => pub request_fusion_feedback: Option<bool>,
        /// Whether the host is an interactive UI.
        "runningInInteractiveMode" if is_none => pub running_in_interactive_mode: Option<bool>,
    }

    /// MCP servers, OAuth, and renderer capability.
    pub struct SessionOpenMcpOptions {
        /// Whether to include instructions from every MCP server in the system prompt instead of only allowlisted servers.
        "allowAllServerInstructions" if is_none => pub allow_all_server_instructions: Option<bool>,
        /// OAuth Client ID Metadata Document URL used by this host for MCP authorization.
        "authClientIdMetadataUrl" if is_none => pub auth_client_id_metadata_url: Option<String>,
        /// MCP server names disabled for this session. Disabled servers are not started or authenticated on create or cold resume.
        "disabledServers" if is_none => pub disabled_servers: Option<Vec<String>>,
        /// How MCP server environment values are interpreted.
        "envValueMode" if is_none => pub env_value_mode: Option<SessionOpenOptionsEnvValueMode>,
        /// Non-secret host-managed HTTP MCP servers keyed by stable managed identity. Managed provenance is runtime-established from this separate field and credentials are supplied through dynamic-header refresh.
        #[doc = experimental_type_docs!()]
        "managedServers" if is_none => pub managed_servers: Option<HashMap<String, ManagedMcpServerConfig>>,
    }

    /// Explicit plugin sources.
    pub struct SessionOpenPluginOptions {
        /// Installed plugins visible to the session.
        "installed" if is_none => pub installed: Option<Vec<InstalledPlugin>>,
    }

    /// Source descriptor for a `sessions.open` content-exclusion rule, with source name and type.
    pub struct SessionOpenOptionsAdditionalContentExclusionPolicyRuleSource {
        /// Name of the policy source.
        "name" => pub name: String,
        /// Type of the policy source.
        "type" => pub r#type: String,
    }

    /// Single content-exclusion rule supplied to `sessions.open` options, with paths, match conditions, and source.
    pub struct SessionOpenOptionsAdditionalContentExclusionPolicyRule {
        /// Conditions of which at least one must match.
        "ifAnyMatch" if is_none => pub if_any_match: Option<Vec<String>>,
        /// Conditions none of which may match.
        "ifNoneMatch" if is_none => pub if_none_match: Option<Vec<String>>,
        /// Path patterns covered by this rule.
        "paths" => pub paths: Vec<String>,
        /// Source descriptor for a `sessions.open` content-exclusion rule, with source name and type.
        "source" => pub source: SessionOpenOptionsAdditionalContentExclusionPolicyRuleSource,
    }

    /// Content-exclusion policy supplied to `sessions.open` options, with rules, last-updated data, and scope.
    pub struct SessionOpenOptionsAdditionalContentExclusionPolicy {
        /// Opaque policy update timestamp supplied by the host.
        "last_updated_at" => pub last_updated_at: serde_json::Value,
        /// Content-exclusion rules to apply.
        "rules" => pub rules: Vec<SessionOpenOptionsAdditionalContentExclusionPolicyRule>,
        /// Allowed values for the `SessionOpenOptionsAdditionalContentExclusionPolicyScope` enumeration.
        "scope" => pub scope: SessionOpenOptionsAdditionalContentExclusionPolicyScope,
    }

    /// Host-injected session policy.
    pub struct SessionOpenPolicyOptions {
        /// Additional content-exclusion policies to merge into the session policy set.
        #[doc = experimental_type_docs!()]
        "additionalContentExclusionPolicies" if is_none => pub additional_content_exclusion_policies: Option<Vec<SessionOpenOptionsAdditionalContentExclusionPolicy>>,
        /// Opt in to enforcing non-overridable managed model controls on session model, Auto-tier, reasoning-effort, and context-tier changes. Managed defaults still apply when omitted; this option only turns conflicting changes into errors.
        "enforceManagedModelDefaults" if is_none => pub enforce_managed_model_defaults: Option<bool>,
        /// Managed-setting paths this trusted SDK host enforces externally or does not support, excluded from fetched, device, and policy-helper policy for this session. Exact dotted paths exclude a setting and its descendants (for example sandbox or permissions.disableBypassPermissionsMode); wildcards and array indices are not supported. Host-injected managedSettings and policy availability checks are not excluded. Not persisted; re-supply on resume, where omission restores full enforcement. Requires enableManagedSettings to self-fetch policy.
        "excludedManagedSettings" if is_none => pub excluded_managed_settings: Option<Vec<String>>,
        /// Permissions-only enterprise policy injected by the SDK host at session create or resume. Composes restrictively with self-fetched and device policy and is not persisted.
        "managedSettings" if is_none => pub managed_settings: Option<SessionManagedSettings>,
    }

    /// Skill loading, sources, and provider capability.
    pub struct SessionOpenSkillOptions {
        /// Explicit discovery-only skill roots, not filesystem grants. Available without enableConfigDiscovery, subject to skill/managed disables. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Skill IDs disabled for this session.
        "disabledSkills" if is_none => pub disabled_skills: Option<Vec<String>>,
        /// Whether skill loading is enabled. When omitted, explicit SDK skill roots or an SDK skill provider enable skills independently of enableConfigDiscovery.
        "enabled" if is_none => pub enabled: Option<bool>,
        /// Whether the requesting SDK session has a skill provider. The provider remains ephemeral and is never persisted in session options or history. When enableSkills is false, it remains bound but dormant and receives no callbacks. Cloud, relay, handoff, and raw sessions.open flows reject it because they cannot safely pre-register the callback handler.
        #[doc = experimental_type_docs!()]
        #[doc(hidden)]
        "hasProvider" if is_none => pub(crate) has_provider: Option<bool>,
        /// Skill scan directories and descendants excluded from discovery. Supports `~`-relative paths.
        "ignoredLocations" if is_none => pub ignored_locations: Option<Vec<String>>,
        /// Built-in skill names to include in this session. When specified, only these runtime-bundled skills are available. Skills from other sources with the same name remain available.
        "includedBuiltinSkills" if is_none => pub included_builtin_skills: Option<Vec<String>>,
    }

    /// Context retention and session-state storage.
    pub struct SessionOpenStateOptions {
        /// Override directory for session event logs.
        "eventsLogDirectory" if is_none => pub events_log_directory: Option<String>,
        /// Whether subagent callback events should be forwarded into the session event log sink.
        "eventsLogIncludesSubagents" if is_none => pub events_log_includes_subagents: Option<bool>,
        /// Most images (user attachments and image tool results) the session keeps in memory and sends to the model. When a newer image would exceed the cap, the oldest images are dropped from memory and the model sees a short text note in their place. Applies while loading a resumed session too. The session journal on disk keeps the original images until journal rotation. Omitted means no cap.
        #[doc = experimental_type_docs!()]
        "maxImagesRetained" if is_none => pub max_images_retained: Option<i64>,
        /// Memory configuration for this session.
        "memory" if is_none => pub memory: Option<MemoryConfiguration>,
        /// Optional trajectory output file path.
        "trajectoryFile" if is_none => pub trajectory_file: Option<String>,
    }

    /// Tool declarations, exposure, and behavior.
    pub struct SessionOpenToolOptions {
        /// Allowlist of available tool names.
        "availableTools" if is_none => pub available_tools: Option<Vec<String>>,
        /// Denylist of tool names.
        "excludedTools" if is_none => pub excluded_tools: Option<Vec<String>>,
        /// Whether interactive shell sessions are logged.
        "logInteractiveShells" if is_none => pub log_interactive_shells: Option<bool>,
        /// Maximum decoded byte size of a single inline model-facing binary tool result persisted in session events (default 10 MB).
        "maxInlineBinaryBytes" if is_none => pub max_inline_binary_bytes: Option<i64>,
        /// Per-session settings for built-in shell tools.
        "shell" if is_none => pub shell: Option<ShellOptions>,
        /// PowerShell process flags applied to built-in and user-requested shell commands.
        "shellProcessFlags" if is_none => pub shell_process_flags: Option<Vec<String>>,
    }

    /// Parameters for creating a new local session.
    pub struct SessionsOpenCreate {
        /// Whether to emit session.start during creation. Defaults to true.
        "emitStart" if is_none => pub emit_start: Option<bool>,
        /// Create a new local session.
        "kind" => pub kind: SessionsOpenCreateKind,
        /// Session construction options.
        "options" if is_none => pub options: Option<SessionOpenOptions>,
    }

    /// Parameters for resuming a specific local session.
    pub struct SessionsOpenResume {
        /// Resume a specific local session by ID or prefix.
        "kind" => pub kind: SessionsOpenResumeKind,
        /// Session resume options.
        "options" if is_none => pub options: Option<SessionOpenOptions>,
        /// Whether to emit session.resume after loading. Defaults to true.
        "resume" if is_none => pub resume: Option<bool>,
        /// Session ID or unique prefix to resume.
        "sessionId" => pub session_id: SessionId,
        /// Suppress workspace.yaml metadata writeback when resuming from an incidental cwd.
        "suppressResumeWorkspaceMetadataWriteback" if is_none => pub suppress_resume_workspace_metadata_writeback: Option<bool>,
    }

    /// Parameters for resuming the most relevant local session.
    pub struct SessionsOpenResumeLast {
        /// Working-directory context used to choose the most relevant session.
        "context" if is_none => pub context: Option<SessionContext>,
        /// Resume the most relevant existing local session.
        "kind" => pub kind: SessionsOpenResumeLastKind,
        /// Session resume options.
        "options" if is_none => pub options: Option<SessionOpenOptions>,
        /// Suppress workspace.yaml metadata writeback when resuming from an incidental cwd.
        "suppressResumeWorkspaceMetadataWriteback" if is_none => pub suppress_resume_workspace_metadata_writeback: Option<bool>,
    }

    /// Parameters for attaching to an already-active session by ID.
    pub struct SessionsOpenAttach {
        /// Attach to an already-active in-process session by ID. Unlike `resume`, this does NOT re-load from disk; the session must already be loaded by an earlier `create`/`resume` call. Returns `status: 'not_found'` when no active session matches the id. Useful for in-process consumers that need a fresh API handle to a session opened elsewhere (e.g., a peer foreground-session switch).
        "kind" => pub kind: SessionsOpenAttachKind,
        /// Session ID to attach to.
        "sessionId" => pub session_id: SessionId,
    }

    /// Parameters for connecting to a live remote session.
    pub struct SessionsOpenRemote {
        /// Connect to a live remote session.
        "kind" => pub kind: SessionsOpenRemoteKind,
        /// Session options for the connection.
        "options" if is_none => pub options: Option<SessionOpenOptions>,
        /// Remote session identifier to connect to.
        "remoteSessionId" => pub remote_session_id: SessionId,
        /// Repository context for the remote session.
        "repository" if is_none => pub repository: Option<RemoteSessionRepository>,
    }

    /// Parameters for creating a new cloud session.
    pub struct SessionsOpenCloud {
        /// Create a new cloud (coding-agent) session.
        "kind" => pub kind: SessionsOpenCloudKind,
        /// In-process callback invoked when the cloud task is created, before connection. Internal because function references cannot cross the JSON-RPC boundary.
        #[doc(hidden)]
        "onTaskCreated" if is_none => pub(crate) on_task_created: Option<serde_json::Value>,
        /// Session options for cloud session creation.
        "options" if is_none => pub options: Option<SessionOpenOptions>,
        /// Optional owner (user or organization login) to associate with the cloud session when no repository is provided. Ignored when `repository` is set (the repo's owner takes precedence).
        "owner" if is_none => pub owner: Option<String>,
        /// Repository for the cloud session.
        "repository" if is_none => pub repository: Option<RemoteSessionRepository>,
    }

    /// Parameters for fetching a remote session and handing it off to a new local session.
    pub struct SessionsOpenHandoff {
        /// Correlates optional progress and confirmation callbacks on the requesting SDK connection.
        "callbackId" if is_none => pub callback_id: Option<String>,
        /// Fetch a remote session and hand it off to a new local session.
        "kind" => pub kind: SessionsOpenHandoffKind,
        /// Remote session metadata for the session to hand off (typically obtained from `sessions.list` with `source: "remote"`).
        "metadata" => pub metadata: RemoteSessionMetadataValue,
        /// Legacy in-process confirmation callback. SDK connections use callbackId and sessionHandoff.confirm requests instead; missing or declined confirmation refuses a repository mismatch.
        #[doc(hidden)]
        "onConfirm" if is_none => pub(crate) on_confirm: Option<serde_json::Value>,
        /// Legacy in-process progress callback. SDK connections use callbackId and sessionHandoff.progress notifications instead; function references cannot cross JSON-RPC.
        #[doc(hidden)]
        "onProgress" if is_none => pub(crate) on_progress: Option<serde_json::Value>,
        /// Session construction options for the new local session.
        "options" if is_none => pub options: Option<SessionOpenOptions>,
        /// Task type determines the handoff strategy (CCA fetches events; CLI prepares a transient session).
        "taskType" if is_none => pub task_type: Option<SessionsOpenHandoffTaskType>,
    }

    /// A typed request to the original host's retained persistence resources.
    pub(crate) struct SessionPersistenceBarrierRequest {
        /// Whether the original writer must persist an otherwise empty session.
        "force" => pub force: bool,
        /// Native flush failure, combined with retained callback failures at completion.
        "nativeFailure" if is_none => pub native_failure: Option<String>,
        /// Runtime-assigned identity for this flush, independent of concurrent flushes.
        "operationId" => pub operation_id: String,
        /// Resource barrier to await.
        #[doc(hidden)]
        "phase" => pub(crate) phase: SessionPersistenceBarrierPhase,
    }

    pub struct TeamPluginMarketplaceSource {
        /// Folder in the repository that holds the marketplace. Absent means the repository root.
        "path" if is_none => pub path: Option<String>,
        /// Branch or tag the marketplace is read from. Absent means the default branch.
        "ref" if is_none => pub r#ref: Option<String>,
        /// GitHub repository in owner/name form.
        "repo" => pub repo: String,
        /// Marketplace source discriminator. Currently only github is supported.
        "source" => pub source: TeamPluginMarketplaceSourceSource,
    }

    /// A Team marketplace fallback. Explicit marketplace configuration takes precedence.
    pub struct TeamPluginMarketplace {
        /// Validated GitHub repository source for the marketplace.
        "source" => pub source: TeamPluginMarketplaceSource,
    }

    /// Inspects extension directories contributed by a changed plugin under the selected session's activation and profile.
    pub(crate) struct SessionPluginInspectExtensionContributionsRequest {
        /// Plugin name or marketplace-qualified spec whose in-place change can require extension restarts.
        "changedPluginSpec" => pub changed_plugin_spec: String,
    }

    /// One available plugin, including inactive live plugins and trusted bundled provenance.
    pub struct SessionPluginInventoryEntry {
        /// Manifest description, with surrounding whitespace removed for installed and bundled entries.
        "description" if is_none => pub description: Option<String>,
        /// Current effective enablement, independent of presence on disk.
        "enabled" => pub enabled: bool,
        /// Identifies an explicit host mount rather than a persisted installation.
        "external" if is_none => pub external: Option<bool>,
        /// Marketplace directory for a live plugin that has no persisted copy.
        "installedFrom" if is_none => pub installed_from: Option<String>,
        /// Marketplace name, or an empty string for a direct or bundled plugin.
        "marketplace" => pub marketplace: String,
        /// Plugin name from its manifest or installation record.
        "name" => pub name: String,
        /// Resolved content directory; absent for live plugins whose content is unresolved.
        /// This path does not grant filesystem access.
        "rootPath" if is_none => pub root_path: Option<String>,
        /// Trusted runtime provenance; bundled plugins use builtin.
        "source" if is_none => pub source: Option<String>,
        /// Version reported by the manifest.
        "version" if is_none => pub version: Option<String>,
    }

    /// Plugin names (or specs) to disable in the session's authoritative working directory.
    pub struct SessionPluginsDisableRequest {
        /// Plugin names, "plugin@marketplace" specs, or opaque directSourceId values from inventory to disable. Use directSourceId to distinguish same-named direct installations. This persists user-level enablement, not a session-only override. Unknown targets and session-only plugin-directory mounts are ignored. Plugin-owned MCP servers are stopped in active sessions immediately; other plugin contributions remain available until each session reloads plugins.
        "names" => pub names: Vec<String>,
    }

    /// Plugin names (or specs) to enable in the session's authoritative working directory.
    pub struct SessionPluginsEnableRequest {
        /// Plugin names, "plugin@marketplace" specs, or opaque directSourceId values from inventory to enable. Use directSourceId to distinguish same-named direct installations. This persists user-level enablement, not a session-only override. Unknown targets and session-only plugin-directory mounts are ignored; active sessions must reload plugins to load newly enabled contributions.
        "names" => pub names: Vec<String>,
    }

    /// Plugin source resolved relative to the session's authoritative working directory.
    pub struct SessionPluginsInstallRequest {
        /// Plugin install spec. Accepts the same forms as the CLI: "plugin@marketplace" (marketplace install), "owner/repo" or "owner/repo:subpath" (GitHub direct), an http/https/ssh URL, or a local path. Direct (non-marketplace) installs are deprecated and will produce a deprecationWarning in the result.
        "source" => pub source: String,
    }

    /// Plugins required by the session's managed settings to install or update again.
    pub struct SessionPluginsRetryManagedRequest {
        /// "plugin@marketplace" specs to retry. Omit to retry every plugin the session's managed settings require.
        "plugins" if is_none => pub plugins: Option<Vec<String>>,
    }

    /// Per-plugin outcomes of retrying the plugins required by the session's managed settings.
    pub struct SessionPluginsRetryManagedResult {
        /// One entry per requested plugin, in request order. When no plugins were requested, one entry per plugin the managed settings require.
        "plugins" => pub plugins: Vec<ManagedPluginRetryEntry>,
    }

    /// Reads repository resource disables using the bound session's configuration and trust authority.
    pub(crate) struct SessionRepositoryDisabledNamesRequest {
        /// Resource disable list to inspect.
        "key" => pub key: RepositoryDisabledKey,
        /// Directory whose repository settings to inspect.
        "workingDirectory" => pub working_directory: String,
    }

    /// A content-addressed binary asset with its bytes.
    pub struct SessionsBinaryAsset {
        /// Content-addressed id of the asset (e.g. "sha256:...").
        "assetId" => pub asset_id: String,
        /// Decoded byte length of the asset.
        "byteLength" => pub byte_length: i64,
        /// Base64-encoded asset bytes.
        "data" => pub data: String,
        /// Human-readable description recorded with the asset.
        "description" if is_none => pub description: Option<String>,
        /// Metadata recorded with the asset by its producing tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// MIME type of the asset.
        "mimeType" => pub mime_type: String,
        /// Binary asset type discriminator: "image" for images and "resource" otherwise.
        "type" => pub r#type: SessionsBinaryAssetType,
    }

    /// Session IDs to close, deactivate, and delete from disk.
    pub struct SessionsBulkDeleteRequest {
        /// Session IDs to close, deactivate, and delete from disk
        "sessionIds" => pub session_ids: Vec<String>,
    }

    /// Session IDs to test for live in-use locks.
    pub struct SessionsCheckInUseRequest {
        /// Session IDs to test for live in-use locks
        "sessionIds" => pub session_ids: Vec<String>,
    }

    /// Session IDs from the input set that are currently in use by another process.
    pub struct SessionsCheckInUseResult {
        /// Session IDs from the input set that are currently held by another running process via an alive lock file
        "inUse" => pub in_use: Vec<String>,
    }

    /// Session ID to close.
    pub struct SessionsCloseRequest {
        /// Run deferred session-end hooks with their full configured timeout when the host stays alive.
        "detachSessionEndHooks" if is_none => pub detach_session_end_hooks: Option<bool>,
        /// Session ID to close
        "sessionId" => pub session_id: SessionId,
    }

    /// A working-directory context together with the client that produced it.
    pub struct SessionWorkingDirectoryContextWithClient {
        /// Merge-base commit SHA
        "baseCommit" if is_none => pub base_commit: Option<String>,
        /// Current git branch name
        "branch" if is_none => pub branch: Option<String>,
        /// Name of the client that created the session
        "clientName" if is_none => pub client_name: Option<String>,
        /// Current working directory path
        "cwd" => pub cwd: String,
        /// Root directory of the git repository
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Head commit of the current git branch
        "headCommit" if is_none => pub head_commit: Option<String>,
        /// Hosting platform type of the repository
        "hostType" if is_none => pub host_type: Option<String>,
        /// Repository identifier derived from the git remote URL
        "repository" if is_none => pub repository: Option<String>,
        /// Raw host string from the git remote URL
        "repositoryHost" if is_none => pub repository_host: Option<String>,
    }

    /// Identity, state location and starting context for a workspace record.
    pub struct SessionsCreateWorkspaceRequest {
        /// Starting working-directory context. The record keeps `cwd`, `gitRoot`, `repository`, `hostType`, `branch`, and `clientName`. Other fields, including `repositoryHost`, `headCommit`, and `baseCommit`, are ignored. `hostType` must be `github` or `ado`.
        "context" if is_none => pub context: Option<SessionWorkingDirectoryContextWithClient>,
        /// `windows` (any letter case) selects Windows path rules. Any other value selects POSIX path rules.
        "convention" => pub convention: String,
        /// User-supplied display name for the workspace
        "name" if is_none => pub name: Option<String>,
        /// Session ID the workspace record belongs to
        "sessionId" => pub session_id: SessionId,
        /// Directory the session's state is written under when no session filesystem provider is configured. Ignored when a provider is configured; the provider's session state path is used instead.
        "sessionStatePath" => pub session_state_path: String,
    }

    /// The workspace record that was written.
    pub struct SessionsCreateWorkspaceResult {
        /// The created workspace record, as JSON
        "workspaceJson" => pub workspace_json: String,
    }

    /// Session ID to delete from disk.
    pub struct SessionsDeleteRequest {
        /// Session ID to delete
        "sessionId" => pub session_id: SessionId,
        /// Internal resolved session directory path to delete
        "sessionPath" if is_none => pub session_path: Option<String>,
    }

    /// Acknowledges one admitted send to its original in-process SDK owner without completing the turn.
    pub struct SessionSendAdmissionRequest {
        /// Opaque invocation identifier registered by the original SDK owner.
        "admissionId" => pub admission_id: String,
        /// Canonical session that admitted the send.
        "sessionId" => pub session_id: SessionId,
    }

    /// Session metadata records to enrich with summary and context information.
    pub struct SessionsEnrichMetadataRequest {
        /// Session metadata records to enrich. Records that already have summary and context are returned unchanged.
        "sessions" => pub sessions: Vec<LocalSessionMetadataValue>,
    }

    /// Token authentication accepted by session.gitHubAuth.setCredentials.
    pub struct SettableTokenAuthInfo {
        /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Authentication host.
        "host" => pub host: String,
        /// The token value itself. Treat as a secret.
        "token" => pub token: String,
        /// SDK-side token authentication; the host configured the token directly via the SDK.
        "type" => pub r#type: SettableTokenAuthInfoType,
    }

    /// New auth credentials to install on the session. Omit to leave credentials unchanged.
    pub struct SessionSetCredentialsParams {
        /// The new auth credentials to install on the session. When omitted or `undefined`, the call is a no-op and the session's existing credentials are preserved. The runtime installs the supplied value immediately for outbound model/API requests. When the credential carries a raw token (`token`, `env`, or `gh-cli`) but no `copilotUser`, the runtime additionally re-resolves `copilotUser` server-side (best-effort, asynchronously, after the synchronous install) so plan/quota/billing metadata regains fidelity; on resolution failure the verbatim credential remains installed. It does NOT otherwise validate the credential. Several variants carry secret material; treat this method's params as containing secrets at rest and in transit.
        "credentials" if is_none => pub credentials: Option<SettableAuthInfo>,
    }

    /// Availability of built-in job tools surfaced to boundary consumers.
    pub struct SessionSettingsBuiltInToolAvailabilitySnapshot {
        /// Whether the create-pull-request tool is available.
        "createPullRequest" if is_none => pub create_pull_request: Option<bool>,
        /// Whether the report-progress tool is available.
        "reportProgress" if is_none => pub report_progress: Option<bool>,
    }

    /// Named Rust-owned settings predicate to evaluate for this session.
    pub struct SessionSettingsEvaluatePredicateRequest {
        /// Predicate name. The runtime owns the raw feature-flag names and composition logic.
        "name" => pub name: SessionSettingsPredicateName,
        /// Tool name for tool-scoped predicates such as trivial-change handling.
        "toolName" if is_none => pub tool_name: Option<String>,
    }

    /// Result of evaluating a Rust-owned settings predicate.
    pub struct SessionSettingsEvaluatePredicateResult {
        /// Whether the named settings predicate evaluated to enabled.
        "enabled" => pub enabled: bool,
    }

    /// Redacted job settings for a session. The job nonce is excluded.
    pub struct SessionSettingsJobSnapshot {
        /// Availability of job-specific built-in tools.
        "builtInToolAvailability" if is_none => pub built_in_tool_availability: Option<SessionSettingsBuiltInToolAvailabilitySnapshot>,
        /// GitHub Actions event type for the job.
        "eventType" if is_none => pub event_type: Option<String>,
        /// Whether this is the workflow's trigger job.
        "isTriggerJob" if is_none => pub is_trigger_job: Option<bool>,
    }

    /// Redacted model routing settings for a session.
    pub struct SessionSettingsModelSnapshot {
        /// Agent service callback URL for job and progress updates.
        "callbackUrl" if is_none => pub callback_url: Option<String>,
        /// Default reasoning effort for the selected model.
        "defaultReasoningEffort" if is_none => pub default_reasoning_effort: Option<String>,
        /// Agent job identifier for the session.
        "instanceId" if is_none => pub instance_id: Option<String>,
        /// Selected model identifier.
        "model" if is_none => pub model: Option<String>,
    }

    /// Online-evaluation settings safe to expose across the SDK boundary.
    pub struct SessionSettingsOnlineEvaluationSnapshot {
        /// Whether online evaluation is disabled.
        "disableOnlineEvaluation" if is_none => pub disable_online_evaluation: Option<bool>,
        /// Whether online-evaluation output-file generation is enabled.
        "enableOnlineEvaluationOutputFile" if is_none => pub enable_online_evaluation_output_file: Option<bool>,
    }

    pub struct SessionSettingsPatch {
        /// Explicit feature preferences. A null value removes that preference.
        "enabledFeatureFlags" if is_none => pub enabled_feature_flags: Option<HashMap<String, Option<bool>>>,
        /// Whether this session enables memory, without changing the saved preference.
        "memory" if is_none => pub memory: Option<bool>,
        /// Optional generation guard for a live configuration view.
        "serviceId" if is_none => pub service_id: Option<String>,
    }

    /// Redacted repository and GitHub host settings for a session.
    pub struct SessionSettingsRepoSnapshot {
        /// Checked-out repository branch.
        "branch" if is_none => pub branch: Option<String>,
        /// Checked-out commit SHA.
        "commit" if is_none => pub commit: Option<String>,
        /// GitHub server host name.
        "host" if is_none => pub host: Option<String>,
        /// Protocol used to access the GitHub host.
        "hostProtocol" if is_none => pub host_protocol: Option<String>,
        /// GitHub repository database ID.
        "id" if is_none => pub id: Option<f64>,
        /// Repository name.
        "name" if is_none => pub name: Option<String>,
        /// GitHub repository owner database ID.
        "ownerId" if is_none => pub owner_id: Option<f64>,
        /// Repository owner login.
        "ownerName" if is_none => pub owner_name: Option<String>,
        /// Number of commits in the pull request.
        "prCommitCount" if is_none => pub pr_commit_count: Option<f64>,
        /// Whether the repository is writable.
        "readWrite" if is_none => pub read_write: Option<bool>,
        /// GitHub secret-scanning service URL.
        "secretScanningUrl" if is_none => pub secret_scanning_url: Option<String>,
        /// GitHub server base URL.
        "serverUrl" if is_none => pub server_url: Option<String>,
    }

    /// Friendly name to find in the configured or explicitly selected session profile.
    pub struct SessionsFindByNameRequest {
        /// Configuration directory containing the session state. Omitted or empty to use the server's configured home. The lookup does not change the server's storage context.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Exact persisted name to match after ECMAScript whitespace trimming of the query, Unicode case folding, and canonical composition. Stored names are not trimmed. A blank query returns no matches without scanning.
        "name" => pub name: String,
    }

    /// All local persisted name candidates, including candidates without resumable history.
    pub struct SessionsFindByNameResult {
        /// Every match in directory enumeration order, without sorting, deduplication, or a limit. Order is not stable across calls.
        "matches" => pub matches: Vec<SessionNameMatch>,
    }

    /// UUID prefix to resolve to a unique session ID.
    pub struct SessionsFindByPrefixRequest {
        /// Configuration directory containing the session state. Omitted to use the server's configured home.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// UUID prefix (>=7 hex chars, <36 chars). Returns the unique session ID, or undefined when there is no match or the prefix matches multiple sessions.
        "prefix" => pub prefix: String,
    }

    /// GitHub task ID to look up.
    pub struct SessionsFindByTaskIDRequest {
        /// GitHub task ID to look up
        "taskId" => pub task_id: String,
    }

    /// Source session identifier to fork from, optional event-ID boundary, and optional friendly name for the new session.
    pub struct SessionsForkRequest {
        /// Optional friendly name to assign to the forked session.
        "name" if is_none => pub name: Option<String>,
        /// Source session ID to fork from
        "sessionId" => pub session_id: SessionId,
        /// Optional event ID boundary. When provided, the fork includes only events before this ID (exclusive). When omitted, all events are included.
        "toEventId" if is_none => pub to_event_id: Option<String>,
    }

    /// Identifier and optional friendly name assigned to the newly forked session.
    pub struct SessionsForkResult {
        /// Friendly name assigned to the forked session, if any.
        "name" if is_none => pub name: Option<String>,
        /// The new forked session's ID
        "sessionId" => pub session_id: SessionId,
    }

    /// Session ID whose board entry count should be returned.
    pub struct SessionsGetBoardEntryCountRequest {
        /// Session ID whose board entry count should be returned.
        "sessionId" => pub session_id: SessionId,
    }

    /// Dynamic-context board entry count, when available.
    pub struct SessionsGetBoardEntryCountResult {
        /// Board entry count, when available.
        "count" if is_none => pub count: Option<i64>,
    }

    /// Bounded batch request for client-owned metadata from persisted local sessions.
    pub struct SessionsGetClientMetadataRequest {
        /// Case-sensitive keys to project from each valid bag. Each key must be non-empty, at most 256 UTF-8 bytes, and outside the reserved `copilot/` and `github/` namespaces. Omit to return every entry.
        "keys" if is_none => pub keys: Option<Vec<String>>,
        /// Session IDs to inspect. Results preserve this order.
        "sessionIds" => pub session_ids: Vec<String>,
    }

    /// Session ID whose event-log file path to compute.
    pub struct SessionsGetEventFilePathRequest {
        /// Session ID whose event-log file path to compute
        "sessionId" => pub session_id: SessionId,
    }

    /// Absolute path to the session's events.jsonl file on disk.
    pub struct SessionsGetEventFilePathResult {
        /// Absolute path to the session's events.jsonl file
        "filePath" => pub file_path: String,
    }

    /// Optional working-directory context used to score session relevance.
    pub struct SessionsGetLastForContextRequest {
        /// Optional working-directory context used to score session relevance. When omitted the most-recently-modified session wins.
        "context" if is_none => pub context: Option<SessionContext>,
    }

    /// Most-relevant session ID for the supplied context, or omitted when no sessions exist.
    pub struct SessionsGetLastForContextResult {
        /// Most-relevant session ID for the supplied context, or omitted when no sessions exist
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Session ID whose persisted metadata should be read.
    pub struct SessionsGetMetadataRequest {
        /// When true, read only journal file metadata. Omit summary, workspace context, and detached status without reading journal contents. Defaults to false.
        "fileMetadataOnly" if is_none => pub file_metadata_only: Option<bool>,
        /// Session ID to inspect
        "sessionId" => pub session_id: SessionId,
    }

    /// Persisted local session metadata when the session exists.
    pub struct SessionsGetMetadataResult {
        /// Local session metadata, omitted when the session does not exist.
        "session" if is_none => pub session: Option<LocalSessionMetadataValue>,
    }

    /// Session ID to look up the persisted remote-steerable flag for.
    pub struct SessionsGetPersistedRemoteSteerableRequest {
        /// Session ID to look up the persisted remote-steerable flag for
        "sessionId" => pub session_id: SessionId,
    }

    /// The session's persisted remote-steerable flag, or omitted when no value has been persisted.
    pub struct SessionsGetPersistedRemoteSteerableResult {
        /// The session's persisted remote-steerable flag if recorded; omitted when no value has been persisted
        "remoteSteerable" if is_none => pub remote_steerable: Option<bool>,
    }

    /// Local session whose persisted event-log presence to check without opening or scanning it.
    pub struct SessionsHasEventsRequest {
        /// Identifier of the local session to check.
        "sessionId" => pub session_id: SessionId,
    }

    /// Whether the local session has a persisted event-log path, including an empty log.
    pub struct SessionsHasEventsResult {
        /// True when the session's event-log path exists.
        "exists" => pub exists: bool,
    }

    /// Semantic conversation input for local import or validation.
    pub struct SessionsImportSemanticRequest {
        /// Name of the embedding client.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Default working directory when the document supplies none.
        "defaultWorkingDirectory" => pub default_working_directory: String,
        /// Validate without authentication, network access, or writes.
        "dryRun" if is_none => pub dry_run: Option<bool>,
        /// Absolute input path used to resolve attachment references.
        "inputPath" => pub input_path: String,
        /// Semantic session JSONL, not native session events.
        "jsonl" => pub jsonl: String,
        /// Explicit session name override.
        "name" if is_none => pub name: Option<String>,
        /// Runtime settings overrides, with the original caller's configuration root.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
        /// Explicit working directory override.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Semantic session import outcome.
    pub struct SessionsImportSemanticResult {
        /// Stable operation code.
        "code" => pub code: String,
        /// Input or persistence diagnostics.
        "diagnostics" => pub diagnostics: Vec<SemanticImportDiagnostic>,
        /// Whether the call only validated input.
        "dryRun" => pub dry_run: bool,
        /// External session identifier from the document.
        "externalId" if is_none => pub external_id: Option<String>,
        /// Imported or validated record counts.
        "imported" => pub imported: SemanticSessionImportCounts,
        /// Human-readable operation result.
        "message" => pub message: String,
        /// Whether validation and persistence succeeded.
        "ok" => pub ok: bool,
        /// Runtime session identifier after persistence, or incomplete rollback.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// A complete skill row for session-owned inspection and catalog publication.
    pub(crate) struct SessionSkillInventoryEntry {
        /// Tool names allowed by the skill definition.
        "allowedTools" if is_none => pub allowed_tools: Option<Vec<String>>,
        /// Freeform argument hint from the definition.
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Local resource directory, when the skill has one.
        "baseDir" if is_none => pub base_dir: Option<String>,
        /// Canonical slash-command identity.
        "commandName" if is_none => pub command_name: Option<String>,
        /// Loaded definition body, when available.
        "content" if is_none => pub content: Option<String>,
        /// Human-readable skill purpose.
        "description" => pub description: String,
        /// Whether model invocation is disabled.
        "disableModelInvocation" => pub disable_model_invocation: bool,
        /// Whether the session enables this skill.
        "enabled" => pub enabled: bool,
        /// Absolute local definition path, when the skill has one.
        "filePath" if is_none => pub file_path: Option<String>,
        /// Invocation identity supplied by the source.
        "invocationName" if is_none => pub invocation_name: Option<String>,
        /// Whether this row comes from a plugin command definition.
        "isCommand" if is_none => pub is_command: Option<bool>,
        /// MCP server and resource identity without private activation metadata.
        "mcpOrigin" if is_none => pub mcp_origin: Option<McpSkillOrigin>,
        /// Original skill name.
        "name" => pub name: String,
        /// Provider's original name before qualification.
        "originalName" if is_none => pub original_name: Option<String>,
        /// Owning plugin's opaque identity.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// Owning plugin's display name.
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Owning plugin's version.
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Provider-relative resource directory.
        "relativeDir" if is_none => pub relative_dir: Option<String>,
        /// Provider-relative definition path.
        "relativePath" if is_none => pub relative_path: Option<String>,
        /// Repository boundary for local resource reads.
        "repositoryBoundary" if is_none => pub repository_boundary: Option<String>,
        /// Runtime-owned source classification.
        "source" => pub source: SkillSource,
        /// Whether the user can invoke this skill.
        "userInvocable" => pub user_invocable: bool,
    }

    /// Install a skill with the selected session's profile and working directory.
    pub(crate) struct SessionSkillResourceInstallRequest {
        /// Install into the preferred project directory instead of personal storage.
        "project" if is_none => pub project: Option<bool>,
        /// Local definition, directory, or HTTPS source.
        "source" => pub source: String,
    }

    /// Remove a skill with the selected session's full inventory and profile.
    pub(crate) struct SessionSkillResourceRemoveRequest {
        /// Skill name or registered directory.
        "target" => pub target: String,
    }

    /// Full inventory under the selected session's discovery and activation policy.
    pub(crate) struct SessionSkillsInspectInventoryResult {
        /// Effective disabled identities, including host and MCP aliases.
        "disabledSkills" => pub disabled_skills: Vec<String>,
        /// Source failures that make this inventory incomplete.
        "errors" => pub errors: Vec<String>,
        /// Full local and provider rows visible to this session.
        #[doc(hidden)]
        "skills" => pub(crate) skills: Vec<SessionSkillInventoryEntry>,
        /// Nonfatal loader warnings.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Cheap activity flags from one canonical local session.
    pub struct SessionsListActiveActivity {
        /// Whether a turn, queue processor, or other resume work is active.
        "hasActiveResumeWork" => pub has_active_resume_work: bool,
        /// Native identity of this session.
        "sessionId" => pub session_id: SessionId,
        /// Whether this session's agent turn is active, excluding its queue processor.
        "turnControllerActive" => pub turn_controller_active: bool,
    }

    /// Optional private projections of canonical live membership.
    pub struct SessionsListActiveRequest {
        /// Include cheap activity flags. Only the original runtime controller may request them.
        "includeActivity" if is_none => pub include_activity: Option<bool>,
    }

    /// Canonical live membership owned by this runtime engine.
    pub struct SessionsListActiveResult {
        /// Requested activity flags. Omitted by default; unreadable state fails the request.
        "activity" if is_none => pub activity: Option<Vec<SessionsListActiveActivity>>,
        /// Native identities of the engine's live sessions, including protocol-created sessions.
        "sessionIds" => pub session_ids: Vec<String>,
    }

    /// Lists persisted local sessions with optional filter and result limit pushdown.
    pub(crate) struct SessionsListLocalRequest {
        /// Exact working directory filter, compared after lexical path normalization (case-insensitively on Windows).
        "cwd" if is_none => pub cwd: Option<String>,
        /// Whether to include detached sessions. Defaults to `false` when omitted.
        "includeDetached" if is_none => pub include_detached: Option<bool>,
        /// Maximum number of matching local sessions to return, ordered newest modified time first with ascending session ID tie-breaking.
        "limit" if is_none => pub limit: Option<i64>,
        /// Repository filter (`owner/repo`), matched ASCII case-insensitively.
        "repository" if is_none => pub repository: Option<String>,
    }

    /// Limit for non-empty local session IDs.
    pub struct SessionsListNonEmptySessionIdsRequest {
        /// Maximum number of session IDs to return.
        "limit" if is_none => pub limit: Option<i64>,
    }

    /// Recent local session IDs that contain user-visible history.
    pub struct SessionsListNonEmptySessionIdsResult {
        /// Session IDs ordered newest-first.
        "sessionIds" => pub session_ids: Vec<String>,
    }

    /// Requests the next step of a Mission Control task listing that follows `Link: rel="next"` pagination.
    pub(crate) struct SessionsListRemotePageRequest {
        /// Opaque continuation from the previous step's result. Omit to start a listing. Continuations are only valid in the runtime process that returned them.
        "continuation" if is_none => pub continuation: Option<String>,
        /// Integration identifier to send to Mission Control, so the listing is attributed to the calling client. Defaults to the runtime's integration identifier.
        "integrationId" if is_none => pub integration_id: Option<String>,
        /// Most raw Mission Control records this step may accept, before deduplication or filtering. Pass the listing's remaining record budget: when a step has to drop records from a page to fit, it ends the listing and returns no continuation, because resuming would skip them.
        "maxRecords" => pub max_records: i32,
        /// Signed-in account to list tasks for, as an account selection identifier. When set, the step fails rather than falling back to another account if this one is no longer signed in. Defaults to the runtime's current account.
        "selectionId" if is_none => pub selection_id: Option<String>,
    }

    /// One step of a Mission Control task listing: up to one active page and one archived page.
    pub(crate) struct SessionsListRemotePageResult {
        /// Continuation for the next step. Omitted when the listing is complete or the step failed.
        "continuation" if is_none => pub continuation: Option<String>,
        /// Set when the step failed; `sessions` is then empty.
        #[doc(hidden)]
        "failure" if is_none => pub(crate) failure: Option<RemoteSessionPageFailure>,
        /// Raw Mission Control records accepted this step, before deduplication or filtering.
        "recordCount" => pub record_count: i64,
        /// Milliseconds Mission Control asked callers to wait before listing again, from a `Retry-After` response header.
        "retryAfterMs" if is_none => pub retry_after_ms: Option<i64>,
        /// Remote sessions from this step. Tasks can repeat across steps; callers deduplicate by session ID.
        #[doc(hidden)]
        "sessions" => pub(crate) sessions: Vec<RemoteSessionPageEntry>,
    }

    /// Optional source filter, metadata-load limit, and context filter applied to the returned sessions.
    pub struct SessionsListRequest {
        /// Optional filter applied to the returned sessions
        "filter" if is_none => pub filter: Option<SessionListFilter>,
        /// When true, include detached maintenance sessions. Defaults to false for user-facing session lists.
        "includeDetached" if is_none => pub include_detached: Option<bool>,
        /// When provided, only the first N local sessions (sorted by modification time, newest first) load full metadata; remaining sessions return basic info only. Use 0 to return only basic info for every local session. Has no effect on remote entries (which always carry their full shape).
        "metadataLimit" if is_none => pub metadata_limit: Option<i64>,
        /// Which session sources to include. Defaults to `local` for backward compatibility.
        "source" if is_none => pub source: Option<SessionSource>,
        /// Only meaningful when `source` includes remote. When true, propagates errors from the remote service instead of silently returning an empty remote list. Defaults to false.
        "throwOnError" if is_none => pub throw_on_error: Option<bool>,
    }

    /// Active session ID whose deferred repo-level hooks should be loaded.
    pub struct SessionsLoadDeferredRepoHooksRequest {
        /// Active session ID whose deferred repo-level hooks should be loaded
        "sessionId" => pub session_id: SessionId,
    }

    /// Where the session's state lives, as a root directory and the session ID under it.
    pub struct SessionsLoadWorkspaceRequest {
        /// Session ID naming the state directory under the sessions home. Rejected when it is absolute or contains a parent component, so it cannot escape the sessions home.
        "sessionId" => pub session_id: SessionId,
        /// Root directory every session's state directory sits under
        "sessionsHome" => pub sessions_home: String,
    }

    /// The workspace record on disk, omitted when the session has none.
    pub struct SessionsLoadWorkspaceResult {
        /// The workspace record, as JSON. Omitted when the record does not exist.
        "workspaceJson" if is_none => pub workspace_json: Option<String>,
    }

    /// Age threshold and optional flags controlling which old sessions are pruned (or simulated when dryRun is true).
    pub struct SessionsPruneOldRequest {
        /// When true, only report what would be deleted without performing any deletion
        "dryRun" if is_none => pub dry_run: Option<bool>,
        /// Session IDs that should never be considered for pruning
        "excludeSessionIds" if is_none => pub exclude_session_ids: Option<Vec<String>>,
        /// When true, named sessions (set via /rename) are also eligible for pruning
        "includeNamed" if is_none => pub include_named: Option<bool>,
        /// Delete sessions whose modifiedTime is at least this many days old
        "olderThanDays" => pub older_than_days: i64,
    }

    /// Session and content-addressed id of a binary asset to read from its persisted history.
    pub struct SessionsReadBinaryAssetRequest {
        /// Asset id exactly as a reference returned by a history read with binaryReferences 'keep' carries it: 'sha256:' followed by 64 lowercase hexadecimal digits, prefixed by 'image-edit:' for the preview of an image attached for editing.
        "assetId" => pub asset_id: String,
        /// Session ID whose history holds the asset.
        "sessionId" => pub session_id: SessionId,
    }

    /// The requested binary asset, when the session's history holds a usable copy of it.
    pub struct SessionsReadBinaryAssetResult {
        /// The asset, omitted when the session's history, including archived predecessor journals that still exist, holds no usable record with this id.
        "asset" if is_none => pub asset: Option<SessionsBinaryAsset>,
    }

    /// Pagination options for reading an inactive or active local session's persisted event journal.
    pub struct SessionsReadPersistedEventsRequest {
        /// Opaque, process-local, single-use cursor returned by the previous persisted-event read. Omit on the first call and issue continuations sequentially; reusing the same cursor returns an expired terminal page.
        "cursor" if is_none => pub cursor: Option<String>,
        /// Direction to page through persisted history. Forward starts at the beginning; backward starts with the newest events. Events in each page remain chronological. This selects the initial read only; a continuation always uses the direction bound into its cursor.
        "direction" if is_none => pub direction: Option<EventsReadDirection>,
        /// Maximum number of independently returnable events in this batch (1–1000, default 200). A recorded built-in ask_user response, its direct durable session.binary_asset children, and intervening ancestry-transparent receipts stay in one chronological reconstruction unit, so this count and the soft 1 MiB serialized event-array budget may be exceeded when that unit is the page's first item. Other pages may contain fewer events to preserve the unit or stay within the byte budget; one other oversized event is returned alone to guarantee progress.
        "max" if is_none => pub max: Option<i64>,
        /// Session ID whose persisted event journal should be read.
        "sessionId" => pub session_id: SessionId,
    }

    /// Session ID whose in-use lock should be released.
    pub struct SessionsReleaseLockRequest {
        /// Session ID whose in-use lock should be released
        "sessionId" => pub session_id: SessionId,
    }

    /// Active session ID and an optional flag for deferring repo-level hooks until folder trust.
    pub struct SessionsReloadPluginHooksRequest {
        /// When true, skip repo-level hooks. Use before folder trust is confirmed; loadDeferredRepoHooks loads them post-trust.
        "deferRepoHooks" if is_none => pub defer_repo_hooks: Option<bool>,
        /// Active session ID to reload hooks for
        "sessionId" => pub session_id: SessionId,
    }

    /// Caller-supplied session ID to reserve for a new local session.
    pub(crate) struct SessionsReserveNewRequest {
        /// Session ID to reserve
        "sessionId" => pub session_id: SessionId,
    }

    /// Outcome of reserving a caller-supplied session ID.
    pub(crate) struct SessionsReserveNewResult {
        /// True when this process now holds the in-use lock for the unused session ID. False when the ID already has persisted history or a live owner.
        "reserved" => pub reserved: bool,
    }

    /// Session ID whose pending events should be flushed to disk.
    pub struct SessionsSaveRequest {
        /// Session ID whose pending events should be flushed to disk
        "sessionId" => pub session_id: SessionId,
    }

    /// Manager-wide additional plugins to register; replaces any previously-configured set.
    pub struct SessionsSetAdditionalPluginsRequest {
        /// Manager-wide additional plugins to register. Replaces any previously-configured set. Pass an empty array to clear.
        "plugins" => pub plugins: Vec<InstalledPlugin>,
    }

    /// Patch for the singleton's steering state.
    pub struct SessionsSetRemoteControlSteeringRequest {
        /// Target steering state. Today only `true` is actionable on the underlying exporter; `false` is reserved for future use.
        "enabled" => pub enabled: bool,
    }

    /// Parameters for attaching the remote-control singleton to a session.
    pub struct SessionsStartRemoteControlRequest {
        /// Configuration for the runtime-managed remote-control singleton.
        "config" => pub config: RemoteControlConfig,
        /// Local session id to attach remote control to.
        "sessionId" => pub session_id: SessionId,
    }

    /// Parameters for stopping the remote-control singleton.
    pub struct SessionsStopRemoteControlRequest {
        /// When provided, the stop is rejected unless the singleton currently points at this session id (compare-and-swap semantics).
        "expectedSessionId" if is_none => pub expected_session_id: Option<String>,
        /// When true, the singleton is unconditionally torn down regardless of `expectedSessionId`. Use during shutdown or explicit `/remote off`.
        "force" if is_none => pub force: Option<bool>,
    }

    /// Parameters for atomically rebinding the remote-control singleton.
    pub struct SessionsTransferRemoteControlRequest {
        /// When provided, the transfer is rejected unless the singleton currently points at this session id (compare-and-swap semantics to avoid clobbering newer state).
        "expectedFromSessionId" if is_none => pub expected_from_session_id: Option<String>,
        /// Local session id to point remote control at.
        "toSessionId" => pub to_session_id: String,
    }

    /// Where the session's state lives, plus workspace-schema fields to merge into its workspace record. Stored keys outside the schema are not preserved, and a stored `fork_count` is never replaced.
    pub struct SessionsUpdateWorkspaceFieldsRequest {
        /// Workspace-schema fields to merge into the record, as a JSON object. Fields the object omits keep their stored values, except stored keys outside the schema are not preserved and a stored `fork_count` is never replaced.
        "fieldsJson" => pub fields_json: String,
        /// Session ID naming the state directory under the sessions home. Rejected when it is absolute or contains a parent component, so it cannot escape the sessions home.
        "sessionId" => pub session_id: SessionId,
        /// Root directory every session's state directory sits under
        "sessionsHome" => pub sessions_home: String,
    }

    /// Options for suspending a session.
    pub struct SessionSuspendRequest {
        /// When true, pending permission requests stay pending instead of being recorded as cancelled, so a later resume can surface them again. Defaults to false.
        "preservePendingPermissions" if is_none => pub preserve_pending_permissions: Option<bool>,
    }

    /// A friendly name to validate before a session mutation.
    pub struct SessionsValidateNameRequest {
        /// Original name, without whitespace normalization.
        "name" => pub name: String,
    }

    /// The shared session-name policy decision.
    pub struct SessionsValidateNameResult {
        /// Validation error; absent when the name is valid.
        "error" if is_none => pub error: Option<String>,
    }

    /// Agent definitions, selection, and source filters.
    pub struct SessionUpdateAgentOptions {
        /// Runtime context discriminator (e.g., `cli`, `actions`).
        "context" if is_none => pub context: Option<String>,
        /// Explicit discovery-only agent roots, separate from customAgents and filesystem grants. Available without enableConfigDiscovery, subject to managed/source disables. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Built-in subagent names to exclude from this session. Excluded built-ins are hidden from agent discovery and cannot be dispatched unless a custom agent with the same name is available.
        "excludedBuiltinAgents" if is_none => pub excluded_builtin_agents: Option<Vec<String>>,
        /// Built-in subagent names to include in this session. When specified, only these built-ins are available, subject to runtime availability and exclusions. Custom agents with the same name remain available. Set to null to remove the allowlist restriction.
        "includedBuiltinAgents" if is_none => pub included_builtin_agents: Option<Vec<String>>,
        /// Whether to default custom agents to local-only execution.
        "localDiscoveryOnly" if is_none => pub local_discovery_only: Option<bool>,
        /// When true, the selected custom agent's prompt is not injected into the user message (skill context is still injected). Used by automation triggers where the agent prompt is already in the problem statement.
        "suppressCustomAgentPrompt" if is_none => pub suppress_custom_agent_prompt: Option<bool>,
    }

    /// Event delivery and streaming.
    pub struct SessionUpdateEventOptions {
        /// Whether to stream model responses.
        "streaming" if is_none => pub streaming: Option<bool>,
    }

    /// Execution accounting and autonomous continuation.
    pub struct SessionUpdateExecutionOptions {
        /// Patch the Autopilot policy. Omitted fields retain their current values; an empty object makes no changes. Does not change the session mode.
        "autopilot" if is_none => pub autopilot: Option<AutopilotOptions>,
        /// Whether to allow auto-mode continuation across turns.
        "continueOnAutoMode" if is_none => pub continue_on_auto_mode: Option<bool>,
        /// Optional session limits. Pass null to clear the session limits.
        "limits" if is_none => pub limits: Option<SessionLimitsConfig>,
        /// Patches the Next Action Prediction policy; the last update wins across clients.
        #[doc = experimental_type_docs!()]
        "nextActionPrediction" if is_none => pub next_action_prediction: Option<NextActionPredictionOptions>,
    }

    /// Feature experimentation and trusted assignments.
    pub struct SessionUpdateExperimentOptions {
        /// Whether experimental capabilities are enabled.
        "enableExperimentalMode" if is_none => pub enable_experimental_mode: Option<bool>,
        /// Map of feature-flag IDs to their boolean enabled state.
        "flags" if is_none => pub flags: Option<HashMap<String, bool>>,
    }

    /// GitHub integration and session credentials.
    pub struct SessionUpdateGitHubOptions {
        /// Options scoped to the built-in CAPI (Copilot API) provider.
        "capi" if is_none => pub capi: Option<CapiSessionOptions>,
        /// Override URL for the Copilot API endpoint.
        "copilotUrl" if is_none => pub copilot_url: Option<String>,
    }

    /// Host Git context and commit attribution.
    pub struct SessionUpdateGitOptions {
        /// Whether to include the `Co-authored-by` trailer in commit messages.
        "coauthorEnabled" if is_none => pub coauthor_enabled: Option<bool>,
        /// Whether to enable host git operations (context resolution, child repo scanning, git info in system prompt).
        "enableHostGitOperations" if is_none => pub enable_host_git_operations: Option<bool>,
    }

    /// Callback and filesystem hook sources.
    pub struct SessionUpdateHookOptions {
        /// Explicit discovery-only file-hook roots, separate from callback hooks and filesystem grants. Available without enableConfigDiscovery or enableFileHooks, which controls repository-origin hooks only; hook/managed disables still apply. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Whether to run host-discovered user and plugin hooks. False stops them at the next hook event; true reloads them from disk without replaying sessionStart hooks or startup prompts. Does not control managed-policy hooks, hooks of plugins that managed policy requires, SDK callback hooks, explicit hook directories, or repository hooks.
        "enableHostHooks" if is_none => pub enable_host_hooks: Option<bool>,
        /// Whether to enable repository-origin file hooks from `.github/hooks/` and trusted repository-configured roots. Does not control explicit hookDirectories or SDK callback hooks.
        "enableRepositoryHooks" if is_none => pub enable_repository_hooks: Option<bool>,
    }

    /// Instruction sources and discovery.
    pub struct SessionUpdateInstructionOptions {
        /// Explicit discovery-only instruction roots using existing SDK instruction formats, not filesystem grants. Available without enableConfigDiscovery, subject to instruction/managed disables. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Instruction source IDs to exclude from the system prompt.
        "disabledSources" if is_none => pub disabled_sources: Option<Vec<String>>,
        /// When true, always-on instruction files (.github/copilot-instructions.md, AGENTS.md, CLAUDE.md, .claude/CLAUDE.md, GEMINI.md) are also loaded from each session additional directory, reading only that folder. Rejected for Session FS sessions. Defaults to false.
        "includeAdditionalDirectories" if is_none => pub include_additional_directories: Option<bool>,
        /// Whether to discover custom instructions on demand after successful file views (AGENTS.md / CLAUDE.md / .github/copilot-instructions.md surfacing). Combined with `skipCustomInstructions`.
        "onDemandDiscovery" if is_none => pub on_demand_discovery: Option<bool>,
        /// Organization-level custom instructions to inject into the system prompt.
        "organizationText" if is_none => pub organization_text: Option<String>,
        /// Whether to skip loading custom instruction sources.
        "skipCustomInstructions" if is_none => pub skip_custom_instructions: Option<bool>,
    }

    /// Human input and mode-switch callback capabilities.
    pub struct SessionUpdateInteractionOptions {
        /// Whether to disable the `ask_user` tool (encourages autonomous behavior).
        "askUserDisabled" if is_none => pub ask_user_disabled: Option<bool>,
        /// Whether the session is running in an interactive UI.
        "runningInInteractiveMode" if is_none => pub running_in_interactive_mode: Option<bool>,
    }

    /// MCP servers, OAuth, and renderer capability.
    pub struct SessionUpdateMcpOptions {
        /// Whether to include instructions from every MCP server in the system prompt instead of only allowlisted servers.
        "allowAllServerInstructions" if is_none => pub allow_all_server_instructions: Option<bool>,
        /// How env values are passed to MCP servers (`direct` inlines literal values; `indirect` resolves at launch).
        "envValueMode" if is_none => pub env_value_mode: Option<OptionsUpdateEnvValueMode>,
    }

    /// Explicit plugin sources.
    pub struct SessionUpdatePluginOptions {
        /// Full set of installed plugins for the session. Replaces the existing list; the runtime invalidates the skills cache only when the list materially changes.
        "installed" if is_none => pub installed: Option<Vec<SessionInstalledPlugin>>,
    }

    /// Host-injected session policy.
    pub struct SessionUpdatePolicyOptions {
        /// Additional content-exclusion policies to merge into the session's policy set.
        #[doc = experimental_type_docs!()]
        "additionalContentExclusionPolicies" if is_none => pub additional_content_exclusion_policies: Option<Vec<OptionsUpdateAdditionalContentExclusionPolicy>>,
        /// Managed-setting paths this trusted SDK host enforces externally or does not support. Omitted values retain current exclusions; an empty list restores full enforcement. Exact dotted paths include descendants; wildcards and array indices are not supported. Applies to fetched, device, and policy-helper settings, not host-injected managedSettings or policy availability checks. Exclusions are not persisted; supply them again on resume.
        "excludedManagedSettings" if is_none => pub excluded_managed_settings: Option<Vec<String>>,
    }

    /// Skill loading, sources, and provider capability.
    pub struct SessionUpdateSkillOptions {
        /// Explicit discovery-only skill roots, not filesystem grants. Available without enableConfigDiscovery, subject to skill/managed disables. Relative SDK paths resolve once when supplied against the request's effective workingDirectory; retained roots do not move on cwd changes. Null and omission are equivalent; [] clears only the explicit SDK contribution.
        "directories" if is_none => pub directories: Option<Vec<String>>,
        /// Skill IDs that should be excluded from this session.
        "disabledSkills" if is_none => pub disabled_skills: Option<Vec<String>>,
        /// Whether skill loading is enabled. Explicit false disables every source, including explicit SDK roots and a bound SDK provider; changing the value invalidates the loaded skill snapshot. When omitted, creation falls back to enableConfigDiscovery unless explicit SDK skill roots or an SDK skill provider are supplied.
        "enabled" if is_none => pub enabled: Option<bool>,
        /// Skill scan directories and descendants excluded from discovery. Supports `~`-relative paths.
        "ignoredLocations" if is_none => pub ignored_locations: Option<Vec<String>>,
        /// Built-in skill names to include in this session. When specified, only these runtime-bundled skills are available. Skills from other sources with the same name remain available. Set to null to remove the allowlist restriction.
        "includedBuiltinSkills" if is_none => pub included_builtin_skills: Option<Vec<String>>,
    }

    /// Context retention and session-state storage.
    pub struct SessionUpdateStateOptions {
        /// Whether to enable cross-session store writes and reads.
        "enableCrossSessionStore" if is_none => pub enable_cross_session_store: Option<bool>,
        /// Override directory for the session-events log. When unset, the runtime's default events log directory is used.
        "eventsLogDirectory" if is_none => pub events_log_directory: Option<String>,
        /// Whether subagent callback events should be forwarded into the session event log sink.
        "eventsLogIncludesSubagents" if is_none => pub events_log_includes_subagents: Option<bool>,
        /// Most images (user attachments and image tool results) the session keeps in memory and sends to the model. Lowering it drops the oldest images when the next image arrives. Omitted values preserve the current setting.
        #[doc = experimental_type_docs!()]
        "maxImagesRetained" if is_none => pub max_images_retained: Option<i64>,
        /// Whether to skip embedding retrieval pipeline initialization and execution.
        "skipEmbeddingRetrieval" if is_none => pub skip_embedding_retrieval: Option<bool>,
        /// Optional path for trajectory output.
        "trajectoryFile" if is_none => pub trajectory_file: Option<String>,
    }

    /// Tool declarations, exposure, and behavior.
    pub struct SessionUpdateToolOptions {
        /// Allowlist of tool names available to this session.
        "availableTools" if is_none => pub available_tools: Option<Vec<String>>,
        /// Denylist of tool names for this session.
        "excludedTools" if is_none => pub excluded_tools: Option<Vec<String>>,
        /// Controls how availableTools (allowlist) and excludedTools (denylist) combine when both are set. Omitted updates preserve the current setting; new sessions default to excluded.
        "filterPrecedence" if is_none => pub filter_precedence: Option<OptionsUpdateToolFilterPrecedence>,
        /// Enable or disable the native image tool for this session without changing the conversation model.
        /// Omitted values preserve the current setting. Re-supply consent on cold resume.
        "imageGeneration" if is_none => pub image_generation: Option<ProtocolImageGenerationOptions>,
        /// Whether interactive shell sessions are logged.
        "logInteractiveShells" if is_none => pub log_interactive_shells: Option<bool>,
        /// Whether to expose the `manage_schedule` tool to the agent. The runtime always owns the per-session schedule registry; this flag only controls tool exposure (typically gated to staff users).
        "manageScheduleEnabled" if is_none => pub manage_schedule_enabled: Option<bool>,
        /// Maximum decoded byte size of a single model-facing binary tool result (e.g. an image) persisted inline in session events and re-presented to the model on later turns / resume. Larger results are persisted as a metadata-only marker and shown to the model as a short text note. Defaults to 10 MB.
        "maxInlineBinaryBytes" if is_none => pub max_inline_binary_bytes: Option<i64>,
        /// Opt in to programmatic tool calling, which exposes the `run_program` tool so the model can
        /// call tools from a short program. Omitted values preserve the current setting. Re-supply on
        /// cold resume.
        "programmaticToolCalling" if is_none => pub programmatic_tool_calling: Option<ProtocolProgrammaticToolCallingOptions>,
        /// Per-session settings for built-in shell tools.
        "shell" if is_none => pub shell: Option<ShellOptions>,
        /// PowerShell process flags applied to built-in and user-requested shell commands.
        "shellProcessFlags" if is_none => pub shell_process_flags: Option<Vec<String>>,
    }

    /// Patch of mutable session options to apply to the running session.
    pub struct SessionUpdateOptionsParams {
        /// Agent definitions, selection, and source filters.
        "agents" if is_none => pub agents: Option<SessionUpdateAgentOptions>,
        /// Identifier of the client driving the session.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Whether ambient configuration discovery is enabled. Changing this option reconciles repository plugin contributions; omission leaves the current value unchanged.
        "enableConfigDiscovery" if is_none => pub enable_config_discovery: Option<bool>,
        /// Event delivery and streaming.
        "events" if is_none => pub events: Option<SessionUpdateEventOptions>,
        /// Execution accounting and autonomous continuation.
        "execution" if is_none => pub execution: Option<SessionUpdateExecutionOptions>,
        /// Feature experimentation and trusted assignments.
        "experiments" if is_none => pub experiments: Option<SessionUpdateExperimentOptions>,
        /// Host Git context and commit attribution.
        "git" if is_none => pub git: Option<SessionUpdateGitOptions>,
        /// GitHub integration and session credentials.
        "github" if is_none => pub github: Option<SessionUpdateGitHubOptions>,
        /// Callback and filesystem hook sources.
        "hooks" if is_none => pub hooks: Option<SessionUpdateHookOptions>,
        /// Model tuning and provider catalog.
        "inference" if is_none => pub inference: Option<SessionUpdateInferenceOptions>,
        /// Instruction sources and discovery.
        "instructions" if is_none => pub instructions: Option<SessionUpdateInstructionOptions>,
        /// Stable integration identifier used for analytics and rate-limit attribution.
        "integrationId" if is_none => pub integration_id: Option<String>,
        /// Human input and mode-switch callback capabilities.
        "interaction" if is_none => pub interaction: Option<SessionUpdateInteractionOptions>,
        /// Identifier sent to LSP-style integrations.
        "lspClientName" if is_none => pub lsp_client_name: Option<String>,
        /// MCP servers, OAuth, and renderer capability.
        "mcp" if is_none => pub mcp: Option<SessionUpdateMcpOptions>,
        /// The model ID to use for assistant turns.
        "model" if is_none => pub model: Option<String>,
        /// Permission decisions and sandboxing.
        "permissions" if is_none => pub permissions: Option<SessionUpdatePermissionOptions>,
        /// Explicit plugin sources.
        "plugins" if is_none => pub plugins: Option<SessionUpdatePluginOptions>,
        /// Host-injected session policy.
        "policy" if is_none => pub policy: Option<SessionUpdatePolicyOptions>,
        /// Replaces the session's capability set with the given list. Use to enable or disable capabilities mid-session (e.g., remove `memory` for reproducible scripted runs). Omit the field to leave the existing capability set unchanged.
        "sessionCapabilities" if is_none => pub session_capabilities: Option<Vec<SessionCapability>>,
        /// Session-only user preferences. Omitted preferences keep their current values.
        "settings" if is_none => pub settings: Option<SessionSettingsPatch>,
        /// Skill loading, sources, and provider capability.
        "skills" if is_none => pub skills: Option<SessionUpdateSkillOptions>,
        /// Context retention and session-state storage.
        "state" if is_none => pub state: Option<SessionUpdateStateOptions>,
        /// Tool declarations, exposure, and behavior.
        "tools" if is_none => pub tools: Option<SessionUpdateToolOptions>,
        /// Absolute working-directory path for shell tools.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Tracked background agent task metadata, including IDs, status, timing, agent type, prompt, model, result, and latest response.
    pub struct TaskAgentInfo {
        /// ISO 8601 timestamp when the current active period began
        "activeStartedAt" if is_none => pub active_started_at: Option<String>,
        /// Accumulated active execution time in milliseconds
        "activeTimeMs" if is_none => pub active_time_ms: Option<i64>,
        /// Type of agent running this task
        "agentType" => pub agent_type: String,
        /// Whether the task is currently in the original sync wait and can be moved to background mode. False once it is already backgrounded, idle, finished, or no longer has a promotable sync waiter.
        "canPromoteToBackground" if is_none => pub can_promote_to_background: Option<bool>,
        /// ISO 8601 timestamp when the task finished
        "completedAt" if is_none => pub completed_at: Option<String>,
        /// Short description of the task
        "description" => pub description: String,
        /// Friendly, non-unique name intended for display
        "displayName" if is_none => pub display_name: Option<String>,
        /// Error message when the task failed
        "error" if is_none => pub error: Option<String>,
        /// Whether task execution is synchronously awaited or managed in the background
        "executionMode" if is_none => pub execution_mode: Option<TaskExecutionMode>,
        /// Unique task identifier
        "id" => pub id: String,
        /// ISO 8601 timestamp when the agent entered idle state
        "idleSince" if is_none => pub idle_since: Option<String>,
        /// Most recent response text from the agent
        "latestResponse" if is_none => pub latest_response: Option<String>,
        /// Requested model override for the task when specified
        "model" if is_none => pub model: Option<String>,
        /// Most recent prompt delivered to the agent. Updated whenever the agent receives a follow-up message.
        "prompt" => pub prompt: String,
        /// Runtime model resolved for the task when available
        "resolvedModel" if is_none => pub resolved_model: Option<String>,
        /// Result text from the task when available
        "result" if is_none => pub result: Option<String>,
        /// ISO 8601 timestamp when the task was started
        "startedAt" => pub started_at: String,
        /// Current lifecycle status of the task
        "status" => pub status: TaskStatus,
        /// Tool call ID associated with this agent task
        "toolCallId" => pub tool_call_id: String,
        /// Task kind
        "type" => pub r#type: TaskAgentInfoType,
    }

    /// Timestamped display line for task progress output or recent agent activity.
    pub struct TaskProgressLine {
        /// Display message, e.g., "▸ bash", "✓ edit src/foo.ts"
        "message" => pub message: String,
        /// ISO 8601 timestamp when this event occurred
        "timestamp" => pub timestamp: String,
    }

    /// Progress snapshot for an agent task, with recent activity lines and optional latest intent.
    pub struct TaskAgentProgress {
        /// The most recent intent reported by the agent
        "latestIntent" if is_none => pub latest_intent: Option<String>,
        /// Recent tool execution events converted to display lines
        "recentActivity" => pub recent_activity: Vec<TaskProgressLine>,
        /// Progress kind
        "type" => pub r#type: TaskAgentProgressType,
    }

    /// Request-local judge override. Credentials, endpoint, and integration remain owned by the server connection.
    pub struct TaskAnalyticsJudge {
        /// Exact CAPI judge model ID. Never silently substituted.
        "model" => pub model: String,
        /// Reasoning effort override: none, minimal, low, medium, high, or xhigh. Must be supported by the selected model. Omit to keep each classifier's production effort.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Local archive checks; validates supported structure, not the truth or provenance of archived evidence.
    pub struct TaskAnalyticsTrajectoryValidation {
        /// Actionable validation errors. Does not include transcript content or raw parser errors.
        "errors" => pub errors: Vec<String>,
        /// Compact JSON input size in UTF-8 bytes.
        "inputBytes" => pub input_bytes: i64,
        /// Whether the archive and execution options passed local checks.
        "valid" => pub valid: bool,
    }

    /// Categorical retrospective measurements of the supplied trajectory, not verification that its claims are true. Model-derived classifications can be inaccurate or manipulated by adversarial content. Treat them as untrusted measurements; independently validate results used for consequential decisions and never use them as authorization or security decisions.
    pub struct TaskAnalyticsClassifyTrajectoryResult {
        /// Terminal classifier outcomes. Declined, failed, and abandoned outcomes are retained. No restricted rationale, raw judge output, or transcript text is returned.
        "classifications" => pub classifications: Vec<TaskAnalyticsTrajectoryClassification>,
        /// Fresh interaction ID for this analysis attempt, never an archived interaction ID. Reused outcomes retain their original per-row interaction ID.
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// SHA-256 identity of the input archive and archive-adapter revision. Required when passing this result back for an exact retry; not an authentication or provenance guarantee.
        "trajectoryFingerprint" if is_none => pub trajectory_fingerprint: Option<String>,
        /// Local validation results. No inference runs when valid is false or validateOnly was requested.
        "validation" if is_none => pub validation: Option<TaskAnalyticsTrajectoryValidation>,
    }

    /// Retrospectively classify a recorded Copilot or ATIF trajectory without a conversation session. Explicitly requests model processing through the connection's GitHub CAPI credentials, independently of background telemetry consent, not through BYOK endpoints. Callers must be authorized to send the supplied content for analysis. Does not execute archived tools, append conversation history, or emit classification telemetry.
    pub struct TaskAnalyticsClassifyTrajectoryRequest {
        /// Classifier names to run. Omit for all eight classifiers. An empty list runs none. Turn splitting is also returned when needed to build task/session units or identify task-opening turns.
        "classifiers" if is_none => pub classifiers: Option<Vec<String>>,
        /// Canonical Copilot session event objects or ATIF step objects, in source order, starting at the beginning of the recorded conversation. An ATIF document containing steps can be passed as a single array element. Include source identifiers when present. Durable Copilot logs are accepted; abort events retain interruptions, and EOF closes an unfinished turn without claiming successful completion. Non-analytics event types are ignored. Treat the archive as untrusted input: this API does not authenticate its origin, roles, completion claims, or content. Callers must validate provenance and preserve event structure, ordering, and role/source metadata. Remove or redact secrets and personal data that must not be sent to GitHub CAPI before calling; automatic redaction and prompt-injection sanitization are not provided. Retained text is bounded, not made trustworthy. Adversarial instructions can bias model judgments just as in live conversations; stripping instruction-like text is not required and can change the evidence being measured.
        "events" => pub events: Vec<serde_json::Value>,
        /// Explicit judge configuration for this analysis. Omit to use each classifier's production model policy and reasoning effort. The exact model must be offered by the authenticated catalog, allowed by server policy, and compatible with the classifier; an unusable override fails the affected classification rather than falling back. Choosing a billed model explicitly authorizes its inference costs. Successful rows reused from previousResult keep their original judge configuration.
        "judge" if is_none => pub judge: Option<TaskAnalyticsJudge>,
        /// Maximum concurrent classifier calls in this analysis across all lanes, including segmentation and session classifiers. Defaults to 4; must be positive. Multiple simultaneous analyses each have their own limit. Trajectory concurrency is not inference-request concurrency.
        "maxConcurrentRequests" if is_none => pub max_concurrent_requests: Option<i64>,
        /// Previous result for the identical archive and classifier versions. Reuses all original task boundaries, including unresolved ones, and preserves successful and declined outcomes. Only failed/abandoned non-segmenting outcomes in the selected classifiers are retried. Start a fresh analysis to change segmentation. Rejects mismatched fingerprints or versions before inference.
        "previousResult" if is_none => pub previous_result: Option<TaskAnalyticsClassifyTrajectoryResult>,
        /// Validate input locally without authentication, model discovery, or inference. Returns validation diagnostics and no classifications. Invalid input never starts paid inference, even when this option is omitted.
        "validateOnly" if is_none => pub validate_only: Option<bool>,
    }

    /// Public owner attribution for a client-owned task. Identifiers are opaque and never authorize requests.
    pub struct TaskClientOwner {
        /// ISO 8601 timestamp when the bound join disconnected
        "disconnectedAt" if is_none => pub disconnected_at: Option<String>,
        /// Display-only owner name
        "displayName" if is_none => pub display_name: Option<String>,
        /// Opaque identity of the currently or most recently bound session join
        "joinId" => pub join_id: String,
        /// Class of the task owner
        "kind" => pub kind: TaskClientOwnerKind,
        /// Opaque session-scoped participant identity
        "participantId" => pub participant_id: String,
        /// Whether this task's bound join is currently connected
        "presence" => pub presence: TaskClientOwnerPresence,
        /// Display-only owner source
        "source" if is_none => pub source: Option<String>,
    }

    pub struct TaskCompletionDecision {
        /// Objective eligibility token captured when the decision was evaluated.
        "completionEligibilityToken" if is_none => pub completion_eligibility_token: Option<i64>,
        /// Whether completion was accepted after the reviewer-rejection budget was exhausted.
        "completionRejectionBudgetExhausted" if is_none => pub completion_rejection_budget_exhausted: Option<bool>,
        /// Active autopilot objective evaluated by the completion reviewer.
        "objectiveId" if is_none => pub objective_id: Option<i64>,
        /// Semantic result of evaluating the task completion request.
        "outcome" => pub outcome: TaskCompletionOutcome,
        /// Rationale for the completion decision, when one is available.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the rationale was derived from completion-reviewer output.
        "reviewerDerived" if is_none => pub reviewer_derived: Option<bool>,
        /// Information-flow metadata captured from the completion reviewer.
        "reviewerResultMeta" if is_none => pub reviewer_result_meta: Option<serde_json::Value>,
    }

    /// Identifier of the background task to cancel.
    pub struct TasksCancelRequest {
        /// Task identifier
        "id" => pub id: String,
    }

    /// Identifier of the background task to fetch progress for.
    pub struct TasksGetProgressRequest {
        /// Task identifier (agent ID or shell ID)
        "id" => pub id: String,
    }

    /// Tracked shell task metadata, including ID, command, status, timing, attachment/execution mode, log path, and PID.
    pub struct TaskShellInfo {
        /// Whether the shell runs inside a managed PTY session or as an independent background process
        "attachmentMode" => pub attachment_mode: TaskShellInfoAttachmentMode,
        /// Whether this shell task can be promoted to background mode
        "canPromoteToBackground" if is_none => pub can_promote_to_background: Option<bool>,
        /// Command being executed
        "command" => pub command: String,
        /// ISO 8601 timestamp when the task finished
        "completedAt" if is_none => pub completed_at: Option<String>,
        /// Short description of the task
        "description" => pub description: String,
        /// Whether task execution is synchronously awaited or managed in the background
        "executionMode" if is_none => pub execution_mode: Option<TaskExecutionMode>,
        /// Unique task identifier
        "id" => pub id: String,
        /// Path to the detached shell log, when available
        "logPath" if is_none => pub log_path: Option<String>,
        /// Process ID when available
        "pid" if is_none => pub pid: Option<i64>,
        /// ISO 8601 timestamp when the task was started
        "startedAt" => pub started_at: String,
        /// Current lifecycle status of the task
        "status" => pub status: TaskStatus,
        /// Task kind
        "type" => pub r#type: TaskShellInfoType,
    }

    /// How a shell task ended, reported with the read that reaches the end of its output.
    pub struct TaskShellOutputExit {
        /// Process exit code, when the runtime recorded one. Absent when the shell was stopped before reporting an exit code.
        "exitCode" if is_none => pub exit_code: Option<i64>,
        /// Final lifecycle status of the shell task: completed, failed, or cancelled
        "status" => pub status: TaskStatus,
    }

    /// Progress snapshot for a shell task, with recent stdout/stderr output and optional process ID.
    pub struct TaskShellProgress {
        /// Process ID when available
        "pid" if is_none => pub pid: Option<i64>,
        /// Recent stdout/stderr lines from the running shell command
        "recentOutput" => pub recent_output: String,
        /// Progress kind
        "type" => pub r#type: TaskShellProgressType,
    }

    /// Identifier of the task to promote to background mode.
    pub struct TasksPromoteToBackgroundRequest {
        /// Task identifier
        "id" => pub id: String,
    }

    /// Detached shell task to read output from, with an optional cursor and long-poll wait. waitMs defaults to zero (maximum 30000).
    pub struct TasksReadOutputRequest {
        /// Opaque cursor returned by an earlier read of the same task. Omit to read from the beginning of the shell's output. If the output no longer reaches the cursor, for example because its log was removed, the request fails; read again without a cursor.
        "cursor" if is_none => pub cursor: Option<String>,
        /// Identifier of a detached shell task, as returned by tasks.list
        "id" => pub id: String,
        /// Milliseconds to wait for new output, or for the shell to finish, when the cursor is already at the end of the available output. 0 (default) returns immediately. Capped at 30000ms.
        "waitMs" if is_none => pub wait_ms: Option<i32>,
    }

    /// Identifier of the completed or cancelled task to remove from tracking.
    pub struct TasksRemoveRequest {
        /// Task identifier
        "id" => pub id: String,
    }

    /// Identifier of the target agent task, message content, and optional sender agent ID.
    pub struct TasksSendMessageRequest {
        /// Agent ID of the sender, if sent on behalf of another agent
        "fromAgentId" if is_none => pub from_agent_id: Option<String>,
        /// Agent task identifier
        "id" => pub id: String,
        /// Message content to send to the agent
        "message" => pub message: String,
    }

    /// Agent type, prompt, name, and optional description and model override for the new task.
    pub struct TasksStartAgentRequest {
        /// Type of agent to start (e.g., 'explore', 'task', 'general-purpose')
        "agentType" => pub agent_type: String,
        /// Short description of the task
        "description" if is_none => pub description: Option<String>,
        /// Optional model override
        "model" if is_none => pub model: Option<String>,
        /// Friendly, non-unique name used when displaying the agent
        "name" => pub name: String,
        /// Task prompt for the agent
        "prompt" => pub prompt: String,
    }

    /// Built-in tool metadata with identifier, optional namespaced name, description, input-parameter schema, and usage instructions.
    pub struct Tool {
        /// Description of what the tool does
        "description" => pub description: String,
        /// Optional instructions for how to use this tool effectively
        "instructions" if is_none => pub instructions: Option<String>,
        /// Tool identifier (e.g., "bash", "grep", "str_replace_editor")
        "name" => pub name: String,
        /// Optional namespaced name for declarative filtering (e.g., "playwright/navigate" for MCP tools)
        "namespacedName" if is_none => pub namespaced_name: Option<String>,
        /// JSON Schema for the tool's input parameters
        "parameters" if is_none => pub parameters: Option<HashMap<String, serde_json::Value>>,
        /// Telemetry-safety policy for the tool name and input names, not input values. Treat omitted metadata as unsafe.
        #[doc = experimental_type_docs!()]
        "safeForTelemetry" if is_none => pub safe_for_telemetry: Option<serde_json::Value>,
    }

    /// A message injected by a tool result.
    pub struct ToolResultNewMessage {
        /// Message content to inject after the tool result.
        "content" => pub content: String,
        /// Source attributed to the injected message.
        "source" => pub source: String,
    }

    /// A tool name and arguments to execute through the session's native invocation pipeline.
    pub struct ToolsExecuteRequest {
        /// Arguments supplied to the tool.
        "arguments" => pub arguments: serde_json::Value,
        /// Name of the currently offered tool to execute.
        "name" => pub name: String,
        /// Optional identifier used to correlate this invocation with its tool call.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Shell-specific names and description lines used to materialize built-in shell tool descriptors.
    pub struct ToolsShellDescriptorConfig {
        /// Additional model-facing shell description lines.
        "descriptionLines" => pub description_lines: Vec<String>,
        /// Human-readable shell name.
        "displayName" => pub display_name: String,
        /// Tool name used to list active shells.
        "listShellsToolName" => pub list_shells_tool_name: String,
        /// Tool name used to read shell output.
        "readShellToolName" => pub read_shell_tool_name: String,
        /// Tool name used to start shell commands.
        "shellToolName" => pub shell_tool_name: String,
        /// Stable shell type identifier.
        "shellType" => pub shell_type: String,
        /// Tool name used to stop shell commands.
        "stopShellToolName" => pub stop_shell_tool_name: String,
    }

    /// Options controlling how Rust-owned built-in tool descriptors are materialized.
    pub struct ToolsGetBuiltinDescriptorsRequest {
        /// Whether background task completion notifications are enabled.
        "backgroundTaskNotificationsEnabled" if is_none => pub background_task_notifications_enabled: Option<bool>,
        /// Whether tool descriptors should include authoring metadata.
        "includeAuthor" if is_none => pub include_author: Option<bool>,
        /// Whether descriptors should favor fewer user-intervention prompts.
        "reduceUserIntervention" if is_none => pub reduce_user_intervention: Option<bool>,
        /// Shell-specific names and description lines for shell tools.
        "shellConfig" if is_none => pub shell_config: Option<ToolsShellDescriptorConfig>,
        /// Whether the configured shell supports PowerShell 7 syntax.
        "shellSupportsPowerShell7Syntax" if is_none => pub shell_supports_power_shell7_syntax: Option<bool>,
        /// Default shell timeout in milliseconds.
        "shellTimeoutMs" if is_none => pub shell_timeout_ms: Option<f64>,
        /// Whether semantic skill lookup is available.
        "skillEmbeddingEnabled" if is_none => pub skill_embedding_enabled: Option<bool>,
    }

    /// Optional model identifier whose tool overrides should be applied to the listing.
    pub struct ToolsListRequest {
        /// Optional model ID — when provided, the returned tool list reflects model-specific overrides
        "model" if is_none => pub model: Option<String>,
    }

    /// Pending external tool call request ID and a progress message for its running tool call.
    pub struct ToolsReportProgressRequest {
        /// Progress message, emitted verbatim as the tool.execution_progress progressMessage
        "message" => pub message: String,
        /// Request ID of the pending tool call
        "requestId" => pub request_id: RequestId,
    }

    /// Complete externally implemented tool list for the calling connection. An empty list removes every tool previously supplied by that connection.
    pub struct ToolsSetRequest {
        /// Complete replacement list for the calling connection.
        "tools" => pub tools: Vec<ProtocolExternalToolDefinition>,
    }

    /// Task-completion tool arguments and final result used to build a label-safe session event payload.
    pub struct ToolsTaskCompleteEventDataRequest {
        /// Final expanded result returned by the task_complete tool.
        "finalResult" => pub final_result: ToolResultExpanded,
        /// Arguments supplied to the completed task_complete tool call.
        "toolArgs" => pub tool_args: serde_json::Value,
    }

    /// Remote session connection result.
    pub struct SessionsConnectResult {
        /// Metadata for a connected remote session.
        "metadata" => pub metadata: ConnectedRemoteSessionMetadata,
        /// SDK session ID for the connected remote session.
        "sessionId" => pub session_id: SessionId,
    }

    /// Outcome of a transferRemoteControl call.
    pub struct SessionsTransferRemoteControlResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
        /// Whether the rebinding actually happened.
        "transferred" => pub transferred: bool,
    }

    /// Outcome of a stopRemoteControl call.
    pub struct SessionsStopRemoteControlResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
        /// Whether the singleton was actually torn down by this call.
        "stopped" => pub stopped: bool,
    }

    /// Stored before-generation capture, or null when no capture exists.
    pub struct SessionsForgeProposalsWorkspaceBeforeResult {
        /// Original path-to-content mapping; an empty map remains distinct from no capture.
        "contents" => pub contents: Option<HashMap<String, String>>,
    }

    /// Existing ready proposal or completed generation; null for an ineligible automatic generation.
    pub struct SessionsForgeProposalsReconcileResult {
        /// Canonical proposal selected or completed by reconciliation.
        "proposal" => pub proposal: Option<ForgeProposalRecord>,
    }

    /// Number of generations that the canonical store marked failed.
    pub struct SessionsForgeProposalsFailStaleResult {
        /// Number of changed proposal rows.
        "count" => pub count: i64,
    }

    /// Exact binary before-generation capture of one proposal.
    pub(crate) struct SessionsForgeProposalsBinaryBeforeResult {
        /// Path-to-base64 capture. Absent when the proposal has no exact capture; an empty map still
        /// marks an exact capture.
        "contents" if is_none => pub contents: Option<HashMap<String, String>>,
    }

    /// Canonical Forge proposals in one scope.
    pub(crate) struct SessionsForgeProposalsListResult {
        /// Matching proposals, most recently updated first.
        "proposals" => pub proposals: Vec<ForgeProposalRecord>,
    }

    /// Generating proposal created by the runtime.
    pub(crate) struct SessionsForgeProposalsBeginResult {
        /// New proposal in the generating state, with its runtime-assigned identifier.
        "proposal" => pub proposal: ForgeProposalRecord,
    }

    /// Whether the canonical store changed the proposal.
    pub(crate) struct SessionsForgeProposalsTransitionResult {
        /// False when the proposal does not exist or its status was not expected.
        "transitioned" => pub transitioned: bool,
    }

    /// Which stored location permissions were dropped because their directory is gone.
    pub(crate) struct PermissionsLocationsCleanupOrphanedResult {
        /// Location keys whose grants were removed. Empty when every stored location still exists.
        "removedLocationKeys" => pub removed_location_keys: Vec<String>,
    }

    /// Canonical extension policy and readiness for an existing local session.
    pub(crate) struct SessionExtensionsGetHostStateResult {
        /// Configuration directory from the canonical session settings, when set.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Extension configuration, session negotiation, or initial extension startup remains active.
        "initialStartupPending" => pub initial_startup_pending: bool,
        /// Retained extension outcome when the original application supplies readiness.
        "reconciliation" if is_none => pub reconciliation: Option<ExtensionsHostReconciliation>,
        /// An SDK create or resume explicitly disabled extensions for this session.
        "userOptedOut" => pub user_opted_out: bool,
    }

    /// Runtime support and session-context standalone executable extension policy.
    pub struct SessionExtensionsGetPolicyResult {
        /// Executable entries discovered from this session's runtime-verified eligible plugins. Under plugin_only, independently launched targets must match these entry paths; an external package, a caller-supplied plugin label, or a synthetic transport bootstrap does not establish eligibility. Empty while pending or when no extension controller is configured.
        "eligiblePluginEntries" => pub eligible_plugin_entries: Vec<EligiblePluginExtensionEntry>,
        /// Extension policy enforcement contract version. Version 1 includes standalone discovery, launch admission, and live-policy revocation.
        "enforcementVersion" => pub enforcement_version: i64,
        /// Source categories permitted by the effective managed extension policy. This report does not include user enablement, session source selection, plugin activation, discovered entries, or launch approval. Null means managed policy is unresolved. Omission means the runtime does not support this report.
        "managedAllowedSources" if is_none => pub managed_allowed_sources: Option<Vec<ManagedExtensionSource>>,
        /// Whether standalone extensions are allowed, prohibited by plugin-only policy, or pending unresolved managed policy.
        "standalone" => pub standalone: StandaloneExtensionAdmission,
    }

    /// Plugins installed for the session, with their enabled state and version metadata.
    pub struct SessionPluginsListResult {
        /// Installed plugins
        "plugins" => pub plugins: Vec<Plugin>,
    }

    /// Result of installing a plugin.
    pub struct SessionPluginsInstallResult {
        /// Set when the install path is deprecated (e.g. direct repo / URL / local installs). Callers should surface this to end users.
        "deprecationWarning" if is_none => pub deprecation_warning: Option<String>,
        /// The newly installed plugin's metadata
        "plugin" => pub plugin: InstalledPluginInfo,
        /// Optional post-install message provided by the plugin (e.g. setup instructions)
        "postInstallMessage" if is_none => pub post_install_message: Option<String>,
        /// Number of skills discovered and installed from the plugin
        "skillsInstalled" => pub skills_installed: i64,
        /// Where the completed plugin tree was staged before atomic promotion
        "stagingMode" if is_none => pub staging_mode: Option<PluginInstallStagingMode>,
        /// Warnings raised while reading the plugin's manifest: a field the manifest's schema does not define, which the loader ignores, or the reason the loader rejects the whole manifest. Callers should surface these to end users: a plugin whose skills sit behind an ignored field, or whose manifest is rejected, otherwise installs, lists, and contributes nothing, with no signal to its author. Absent when the manifest raised none.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// Result of updating a single plugin.
    pub struct SessionPluginsUpdateResult {
        /// Whether the plugin's installed content or persisted metadata actually changed. Absent on older runtimes.
        "changed" if is_none => pub changed: Option<bool>,
        /// Version after the update, when reported by the plugin manifest
        "newVersion" if is_none => pub new_version: Option<String>,
        /// Version that was previously installed, when available
        "previousVersion" if is_none => pub previous_version: Option<String>,
        /// Number of skills discovered and installed after the update
        "skillsInstalled" => pub skills_installed: i64,
        /// Warnings from the updated plugin's manifest, including ignored fields or the reason the loader rejects the plugin. Callers should surface these to end users. Absent when the manifest raised none.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// All registered marketplaces, including built-in defaults.
    pub struct SessionPluginsMarketplacesListResult {
        /// Registered marketplaces
        "marketplaces" => pub marketplaces: Vec<MarketplaceInfo>,
    }

    /// Result of registering a new marketplace.
    pub struct SessionPluginsMarketplacesAddResult {
        /// Final name of the marketplace as resolved from its manifest
        "name" => pub name: String,
    }

    /// Outcome of the remove attempt, including dependent-plugin info when applicable.
    pub struct SessionPluginsMarketplacesRemoveResult {
        /// Names of installed plugins that prevented removal. Populated only when `removed=false`.
        "dependentPlugins" if is_none => pub dependent_plugins: Option<Vec<String>>,
        /// True when the marketplace was actually removed. False when removal was skipped because the marketplace has dependent plugins and `force` was not set.
        "removed" => pub removed: bool,
    }

    /// Plugins advertised by the marketplace.
    pub struct SessionPluginsMarketplacesBrowseResult {
        /// Plugins advertised by the marketplace
        "plugins" => pub plugins: Vec<MarketplacePluginInfo>,
    }

    /// Result of refreshing one or more marketplace catalogs.
    pub struct SessionPluginsMarketplacesRefreshResult {
        /// Per-marketplace refresh results in deterministic order.
        "results" => pub results: Vec<MarketplaceRefreshEntry>,
    }

    /// Matching plugins across configured marketplaces, with partial failures.
    pub struct SessionPluginsMarketplacesSearchResult {
        /// Catalog or installation-inventory failures that did not prevent other results.
        "errors" => pub errors: Vec<PluginMarketplaceSearchError>,
        /// Matching catalog entries in configured marketplace order.
        "plugins" => pub plugins: Vec<PluginMarketplaceSearchEntry>,
    }

    /// Canonical activation after workspace consent and plugin policy reconciliation.
    pub struct SessionPluginsResolveActivationResult {
        /// Current activation, or null before activation resolves.
        "snapshot" if is_none => pub snapshot: Option<UIPluginActivationSnapshot>,
        /// Whether the runtime trusts the workspace.
        "trusted" => pub trusted: bool,
        /// Current working directory of the session.
        "workingDirectory" => pub working_directory: String,
        /// Authoritative workspace root, when known.
        "workspaceRoot" if is_none => pub workspace_root: Option<String>,
    }

    /// Input for utility-model session name generation.
    pub(crate) struct SessionNameGenerateParams {
        /// Conversation text from which to derive a name.
        "userMessage" => pub user_message: String,
        /// Whether a user explicitly requested the name. Defaults to false.
        "manual" if is_none => pub manual: Option<bool>,
    }

    /// The session's friendly name, or null when not yet set.
    pub struct SessionNameGetResult {
        /// The session name (user-set or auto-generated), or null if not yet set
        "name" => pub name: Option<String>,
    }

    /// Indicates whether the auto-generated summary was applied as the session's name.
    pub struct SessionNameSetAutoResult {
        /// Whether the auto-generated summary was persisted. False if the session already has a user-set name, the summary normalized to empty, the normalized summary already is the session's name, or the session does not have a workspace.
        "applied" => pub applied: bool,
    }

    /// Input for utility-model prompt refinement without a conversation turn.
    pub(crate) struct SessionModelRefinePromptParams {
        /// Draft text to refine. The runtime does not add it to conversation history.
        "text" => pub text: String,
        /// Original authenticated local attachment, when the in-process CLI refines an attached draft.
        "attachId" if is_none => pub attach_id: Option<i64>,
    }

    /// Conversation and changes for a utility-model branch slug.
    pub(crate) struct SessionModelGenerateBranchSlugParams {
        /// Conversation messages in their original order.
        "conversation" => pub conversation: Vec<String>,
        /// Summary of the changes the branch will contain.
        "changeSummary" => pub change_summary: String,
        /// Original task, when available.
        "taskPrompt" if is_none => pub task_prompt: Option<String>,
        /// Prefix for the established derived-name fallback.
        "fallbackPrefix" => pub fallback_prefix: String,
    }

    /// A generated or derived branch slug.
    pub(crate) struct SessionModelGenerateBranchSlugResult {
        /// Branch slug under the runtime's existing fallback policy.
        "slug" => pub slug: String,
    }

    /// Complete wire parameters for a session current model request.
    pub(crate) struct SessionModelGetCurrentWireParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Reapplies managed model defaults before the read when true or omitted.
        /// Pass false to read the stored selection without changing the session.
        #[doc(hidden)]
        "applyManagedDefaults" if is_none => pub(crate) apply_managed_defaults: Option<bool>,
    }

    /// The session's authoritative model snapshot. Auto preference fields are configuration for the virtual `auto` model and do not change the selected model identifier. The context tier is restored from the session journal on resume.
    pub struct SessionModelGetCurrentResult {
        /// Auto preference currently claimed by an in-progress activation. Null means the activation is returning to provider-default routing.
        "activatingAutoTier" if is_none => pub activating_auto_tier: Option<AutoTier>,
        /// Auto preference currently committed for the session. This can remain available while another model is selected so a later switch to `auto` can reuse it.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// Context tier for models that support multiple context-window sizes.
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// Copilot Fusion tier that the committed autoTier serves, resolved from the session's Auto tier metadata. An open string: known values include `standard`, `high`, and `max`; other provider-defined values may appear. Omitted when autoTier is unset, is not a Fusion tier, or Auto metadata has not been discovered (for example after cold resume, before session.model.list). This snapshot reports only the committed Fusion tier; resolve pendingAutoTier and activatingAutoTier against auto.tiers[].fusionTier from session.model.list.
        "fusionTier" if is_none => pub fusion_tier: Option<String>,
        /// Currently active model identifier
        "modelId" if is_none => pub model_id: Option<String>,
        /// Latest unclaimed Auto preference waiting for a future user turn. Null means the pending request is returning to provider-default routing.
        "pendingAutoTier" if is_none => pub pending_auto_tier: Option<AutoTier>,
        /// Captured base model to restore when leaving plan mode. Omitted outside plan mode or when no plan override has captured a base model. Persistent agent model requirements apply to this model rather than the temporary plan model.
        "planBaseModelId" if is_none => pub plan_base_model_id: Option<String>,
        /// Provider of planBaseModelId, when that saved selection is provider-qualified.
        "planBaseProviderId" if is_none => pub plan_base_provider_id: Option<String>,
        /// Provider selected for this model. Together with modelId, identifies a catalog entry even when providers serve the same model. Omitted for unattributed legacy selections.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Reasoning effort level currently applied to the active model, when one is set. Reads `Session.getReasoningEffort()` synchronously after `getSelectedModel()` resolves so the two values are reported as a snapshot.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Service tier preference recorded on the session. Omitted when no preference was set. This is the preference, not the tier of any particular request: a request uses the standard tier when its resolved model does not advertise the preferred tier.
        #[doc = experimental_type_docs!()]
        "serviceTier" if is_none => pub service_tier: Option<ServiceTierOptions>,
    }

    /// Host inputs for resolving the default model without retaining an agent's selection.
    pub struct SessionModelResolveDefaultParams {
        /// Original local attachment, supplied only by the trusted CLI bridge.
        "attachId" if is_none => pub attach_id: Option<i64>,
        /// Settings paths and host environment, read afresh for this request.
        "settingsContext" => pub settings_context: ModelPickerSettingsContext,
        /// Explicit command-line selection, when present.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// The caller's exact catalog snapshot, in its original order.
        /// An unavailable catalog must be an empty array, not a cached session catalog.
        "models" => pub models: Vec<ModelDefaultResolutionCatalogEntry>,
        /// Staff status captured by the host. Missing status means false.
        "isStaff" if is_none => pub is_staff: Option<bool>,
        /// Whether the session currently permits Auto as a fallback.
        "autoAvailable" => pub auto_available: bool,
        /// The host's current GPT-default experiment evaluation.
        "gptDefaultEnabled" => pub gpt_default_enabled: bool,
    }

    /// Default selection facts. Resolution does not change the session or persisted settings.
    pub struct SessionModelResolveDefaultResult {
        /// Resolved model, omitted when no supported default exists.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Provider identity attached to the resolved saved selection.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Reasoning effort to restore. Null explicitly clears an agent override.
        "reasoningEffort" => pub reasoning_effort: Option<String>,
        /// Resolver source annotation, distinct from a later model-switch source.
        "source" => pub source: String,
        /// Nonfatal selection warning. The runtime also logs resolver diagnostics.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Selection facts without mutating the session.
    pub struct SessionModelResolveSelectionResult {
        /// Resolved model ID, if available.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Resolved provider ID, if available.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Source of the selected model.
        "source" => pub source: String,
    }

    /// A cached startup model snapshot and an optional one-time enablement prompt. This check never resolves credentials or fetches a catalog.
    pub struct SessionModelStartupAdmissionResult {
        /// Whether the session has a resolved catalog, including a catalog-free provider.
        "catalogReady" => pub catalog_ready: bool,
        /// Whether this call consumed the session's startup enablement claim.
        "claimedEnablement" => pub claimed_enablement: bool,
        /// The selected model to enable, only for the first successful prompt claim.
        "modelToEnable" if is_none => pub model_to_enable: Option<String>,
        /// Whether the cached selected model currently requires enablement.
        "requiresEnablement" => pub requires_enablement: bool,
        /// The selected model, when the session has one.
        "selectedModel" if is_none => pub selected_model: Option<String>,
    }

    /// A serialized provider error from a failed model-catalog request.
    pub struct SessionModelDescribeLoadErrorParams {
        /// Provider error JSON, when the catalog supplied structured error details.
        "wireErrorJson" if is_none => pub wire_error_json: Option<String>,
    }

    /// Model-catalog failure facts without host-specific presentation text.
    pub struct SessionModelDescribeLoadErrorResult {
        /// Classified authorization failure for an HTTP 403 response, when recognized.
        "authorization" if is_none => pub authorization: Option<ModelLoadAuthorizationError>,
        /// Request identifier extracted from the provider error.
        "requestId" if is_none => pub request_id: Option<RequestId>,
        /// Service request identifier extracted from the provider error.
        "serviceRequestId" if is_none => pub service_request_id: Option<String>,
        /// Copilot settings URL for the session's account when a policy refusal needs remediation.
        "settingsUrl" if is_none => pub settings_url: Option<String>,
        /// HTTP status reported by the provider, if available.
        "status" if is_none => pub status: Option<i64>,
    }

    pub(crate) struct SessionModelClearStartupSeedParams {
        "expectedModel" => pub expected_model: String,
        /// Provider captured with the startup seed; omission matches only an unqualified seed.
        "expectedProviderId" if is_none => pub expected_provider_id: Option<String>,
        /// Session-scoped default-model assignment. When present, the runtime first installs the
        /// session's standard model inputs (`expectedModel` as the saved settings model, plus
        /// `configProviderId`, `isStaff` and `gptDefaultModelEnabled`) and then clears the seed, so the
        /// clear never resolves against empty inputs. The install happens even when the seed is kept.
        "sessionModelOverride" if is_none => pub session_model_override: Option<String>,
        /// Saved settings provider installed with `sessionModelOverride`; ignored without it.
        "configProviderId" if is_none => pub config_provider_id: Option<String>,
        /// Staff flag installed with `sessionModelOverride`; omission means false.
        "isStaff" if is_none => pub is_staff: Option<bool>,
        /// GPT default-model experiment flag installed with `sessionModelOverride`; omission means false.
        "gptDefaultModelEnabled" if is_none => pub gpt_default_model_enabled: Option<bool>,
    }

    pub(crate) struct SessionModelClearStartupSeedResult {
        "cleared" => pub cleared: bool,
    }

    pub(crate) struct SessionModelApplyRequestedSessionLimitsParams {
        /// AI-credit limit the host requested for this resume.
        "maxAiCredits" => pub max_ai_credits: f64,
    }

    pub(crate) struct SessionModelApplyRequestedSessionLimitsResult {
        /// Why the session keeps its recorded limit. Absent when the requested limit is the session's limit.
        "rejection" if is_none => pub rejection: Option<String>,
    }

    /// The applied host allowlist and effective session model policy after intersection.
    pub struct SessionModelSetAllowedModelsResult {
        /// Normalized host allowlist. Omitted when the host restriction was cleared, or when a relay client does not return the host policy.
        "allowedModels" if is_none => pub allowed_models: Option<Vec<String>>,
        /// Effective exact IDs or repository policy patterns after applying the host restriction. Omitted by relay clients that do not return the host policy.
        "effectiveAllowedModels" if is_none => pub effective_allowed_models: Option<Vec<String>>,
        /// Effective deterministic fallback model, when the policy defines one.
        "fallbackModel" if is_none => pub fallback_model: Option<String>,
        /// Selected session model after reconciling a now-disallowed concrete selection.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// Update the session's reasoning effort without changing the selected model. Use `switchTo` instead when you also need to change the model. The runtime applies the effort to the next new model request, including tool continuations, without changing retries of an already-started request.
    pub struct SessionModelSetReasoningEffortResult {
        /// Reasoning effort level recorded on the session after the update
        "reasoningEffort" => pub reasoning_effort: String,
    }

    /// Complete wire parameters for a session model selection policy request.
    pub(crate) struct SessionModelGetSelectionPolicyWireParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Evaluate this snapshot instead of the session's cached and registered models.
        /// The session's model-family override is not applied. The result is ready and has one entry
        /// for the requested ID, even when the catalog lacks it; that entry does not establish model availability.
        #[doc(hidden)]
        "snapshot" if is_none => pub(crate) snapshot: Option<ModelSelectionSnapshot>,
    }

    /// Exclusions applied to a cache-only selection catalog read.
    pub(crate) struct SessionModelGetSelectionCatalogParams {
        /// Selection exclusions after the cached/registered merge. Bare IDs match all providers.
        /// JSON [providerId, modelId] keys match one provider; null matches no provider.
        "excludedModelIds" if is_none => pub excluded_model_ids: Option<Vec<String>>,
        /// Azure registry names excluded from each raw source before the cached/registered merge.
        /// The predicate applies on every read, including newly cached or registered sources.
        "excludedAzureRegistries" if is_none => pub excluded_azure_registries: Option<Vec<String>>,
        /// Model kinds excluded after merge: fusion and routing. Other values have no effect.
        "excludedModelKinds" if is_none => pub excluded_model_kinds: Option<Vec<String>>,
        /// Excludes Fusion identities offered as enabled, visible tiers by dynamic Auto metadata.
        "excludeAutoTierModels" if is_none => pub exclude_auto_tier_models: Option<bool>,
    }

    /// Immutable catalog and runtime selection facts, without discovery or Auto resolution.
    pub(crate) struct SessionModelGetSelectionCatalogResult {
        /// Whether Auto is available under the current cached account and catalog facts.
        "autoAvailable" => pub auto_available: bool,
        /// Live resolved discount, or catalog hint only before live billing resolves.
        "autoDiscountPercent" if is_none => pub auto_discount_percent: Option<f64>,
        /// Cached service Auto tiers, when discovery supplied them.
        "autoTierMetadata" if is_none => pub auto_tier_metadata: Option<AutoTierMetadata>,
        /// Available standard model indices into models, in runtime preference order.
        "available" => pub available: Vec<i64>,
        /// Authenticated billing identity, unknown for offline or provider-only sessions.
        #[doc(hidden)]
        "billingIdentity" => pub(crate) billing_identity: ModelSelectionBillingIdentity,
        /// Whether this account can upgrade its subscription.
        "canUpgradePlan" => pub can_upgrade_plan: bool,
        /// Available custom model indices into models.
        "customModels" => pub custom_models: Vec<i64>,
        /// Runtime catalog default identity, independent of the current selection.
        "defaultModelId" if is_none => pub default_model_id: Option<String>,
        /// Whether the runtime permits dynamic Auto tiers.
        "dynamicAutoTiers" => pub dynamic_auto_tiers: bool,
        /// Invalid custom model indices into models.
        "invalidCustomModels" => pub invalid_custom_models: Vec<i64>,
        /// Managed model identity after catalog alias resolution.
        "managedModelId" if is_none => pub managed_model_id: Option<String>,
        /// All cached source candidates followed by registered candidates, in stable source order.
        /// Membership identifies merge survivors before selection policy; category indices identify admitted entries.
        #[doc(hidden)]
        "models" => pub(crate) models: Vec<ModelSelectionCatalogEntry>,
        /// Normalized account plan tier.
        "planTier" => pub plan_tier: String,
        /// Models that require enablement or administrator policy changes.
        #[doc(hidden)]
        "policyBlocked" => pub(crate) policy_blocked: Vec<ModelSelectionCatalogUnavailable>,
        /// Whether discovery loaded a cache or a provider registered catalog models.
        "ready" => pub ready: bool,
        /// Account settings URL, without credentials.
        "settingsLink" if is_none => pub settings_link: Option<String>,
        /// Models unavailable under the current subscription.
        #[doc(hidden)]
        "subscriptionUnavailable" => pub(crate) subscription_unavailable: Vec<ModelSelectionCatalogUnavailable>,
        /// Whether the account uses token billing.
        "tokenBasedBilling" => pub token_based_billing: bool,
    }

    /// Startup inputs that an interactive host applies once to its own session.
    pub(crate) struct SessionModelInitializeSelectionParams {
        /// Model requested on the command line or restored by the host.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Reasoning effort requested on the command line.
        "cliReasoningEffort" if is_none => pub cli_reasoning_effort: Option<String>,
        /// Context tier requested on the command line.
        "cliContextTier" if is_none => pub cli_context_tier: Option<String>,
        /// Reasoning effort from host settings, used when the session has none.
        "fallbackReasoningEffort" if is_none => pub fallback_reasoning_effort: Option<String>,
        /// Context tier from host settings, used when the session has none.
        "fallbackContextTier" if is_none => pub fallback_context_tier: Option<String>,
        /// Whether the signed-in user has staff access.
        "stateStaff" if is_none => pub state_staff: Option<bool>,
        /// Masks model names that the catalog marks as hidden in streamer mode.
        "streamerMode" if is_none => pub streamer_mode: Option<bool>,
    }

    /// The service tier preference recorded on the session. The runtime applies it from the next model request, including tool continuations and retries in the current turn.
    pub struct SessionModelSetServiceTierResult {
        /// Service tier preference recorded on the session after the update.
        "serviceTier" => pub service_tier: ServiceTierOptions,
    }

    /// The provider's initial reasoning effort, when applicable.
    pub(crate) struct SessionModelGetProviderReasoningDefaultResult {
        /// The effort to apply, omitted when no provider default applies.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Reasoning-summaries presentation policy for the session's current model.
    pub struct SessionModelGetReasoningSummariesResult {
        /// Whether the supplied `persistedShowReasoning` setting only restates the model default. This reports a redundancy, not a standing instruction to delete the setting: it stays true for as long as the setting and the model default agree, including for a user who later chose that value deliberately. It exists for a one-time migration of a legacy setting written before the model default made it redundant, so a host that acts on it owns the cleanup and must gate it behind its own persisted `done` marker, delete only a setting whose value still matches the one it read, and never repeat the deletion on a later launch. Under an off-by-default reasoning-summaries experiment an explicit `showReasoning: true` opt-in also reads as redundant on a summary-producing model, so an ungated host would keep deleting that opt-in and hide summaries again on every launch.
        "clearRedundantSetting" => pub clear_redundant_setting: bool,
        /// Whether the session's reasoning-summaries experiment assignment has settled or its wait has expired. While false, this read does not wait for a pending assignment and reports the experiment-derived fields conservatively. `showHiddenHint` is false, and `visibility` falls back to `persistedShowReasoning` or is omitted when none was supplied. True can report a fallback after the wait expires; a late assignment can change the policy on a subsequent read.
        "experimentSettled" => pub experiment_settled: bool,
        /// Whether the selected model shows reasoning summaries by default.
        "modelDefaultShowsSummaries" => pub model_default_shows_summaries: bool,
        /// False until the session has a model catalog and a selected model. This read never resolves the catalog itself, and the runtime emits no readiness notification, so repeating this call alone leaves `ready` false indefinitely on a session that has neither listed models nor run a turn. `session.model.list` is the prerequisite and the signal: it resolves and caches the catalog for the session, so a successful return means the next read is ready. The exception is a session that resolves models without a Copilot catalog, that is a BYOK registry or an alternate provider: `session.model.list` returns an empty list without caching a catalog, so `ready` stays false and this policy is unavailable there. While false, every model-policy field is false and `visibility` is omitted; `experimentSettled` is independent of readiness and still reports the assignment state.
        "ready" => pub ready: bool,
        /// Whether turns on this session produce reasoning summaries, honouring an explicit session reasoning-summary override.
        "sessionShowsSummaries" => pub session_shows_summaries: bool,
        /// Whether to show the hint that reasoning summaries are hidden. Always false while `experimentSettled` is false.
        "showHiddenHint" => pub show_hidden_hint: bool,
        /// Whether the selected model emits reasoning headers.
        "showReasoningHeaders" => pub show_reasoning_headers: bool,
        /// Default reasoning visibility, and only meaningful once `ready` is true: false when the session produces no summaries, else the persisted setting, else the experiment's default. While `ready` is true it is omitted only when all three are unavailable, that is when the session produces summaries, no `persistedShowReasoning` was supplied, and `experimentSettled` is false. While `ready` is false there is no model policy to report and this field is always omitted, so an absent value alone does not imply a pending experiment.
        "visibility" if is_none => pub visibility: Option<bool>,
    }

    /// Outcome of the one-time reasoning-summaries settings cleanup.
    pub(crate) struct SessionModelInitializeReasoningSummariesResult {
        /// Whether this call deleted the redundant `showReasoning` setting from the settings document.
        "configCleared" => pub config_cleared: bool,
        /// False until the session has a model catalog and a selected model. While false, the runtime changes no file.
        "ready" => pub ready: bool,
    }

    /// Client-version deprecation warnings for the session's selected model, returned at most once for each session.
    pub(crate) struct SessionModelClaimStartupDeprecationWarningsResult {
        /// Warning messages to show, in catalog order. Empty until the session has a model catalog and a selected model, and empty after an earlier call returned them.
        "warnings" => pub warnings: Vec<String>,
    }

    /// The complementary-family critic model for the session's selected model.
    pub(crate) struct SessionModelGetComplementaryCriticResult {
        /// The critic model ID. Omitted when the session has no cached model catalog, when the
        /// catalog has no supported price category for the selected model, or when the
        /// complementary critic is not in the catalog.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// Options for the client's session-authenticated description catalog.
    pub struct SessionModelDescribeClientCatalogParams {
        /// Bypass the existing catalog cache. The default is false.
        "skipCache" if is_none => pub skip_cache: Option<bool>,
    }

    /// Raw CAPI model descriptions for client-side catalog enrichment.
    /// Unlike `models.list` and `session.model.list`, this result does not normalize model fields.
    pub struct SessionModelDescribeClientCatalogResult {
        /// Complete model descriptions with their original CAPI field names.
        /// These include `billing.token_prices`, `capabilities.supports.tool_calls`, and snake_case token limits.
        "models" => pub models: Vec<serde_json::Value>,
    }

    /// A new model-list watch.
    pub(crate) struct SessionModelListWatchOpenResult {
        /// Identifier for later `session.model.listWatch.*` calls from this connection.
        "watchId" => pub watch_id: String,
    }

    /// Provider and model inputs that select the catalog a watch lists.
    pub(crate) struct SessionModelListWatchUpdateContextParams {
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
        /// Provider configuration context. The runtime rejects an unresolvable context.
        "providerContextId" if is_none => pub provider_context_id: Option<String>,
        /// Model named on the command line, used to describe a provider model.
        "cliModel" if is_none => pub cli_model: Option<String>,
    }

    /// Options for one model-list refresh.
    pub(crate) struct SessionModelListWatchRefreshParams {
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
        /// Bypass the session's model-list cache.
        "skipCache" => pub skip_cache: bool,
        /// Opaque account selection that must own the catalog. The runtime waits for that
        /// account's credentials and retries a catalog that belongs to another account.
        "expectedSelectionId" if is_none => pub expected_selection_id: Option<String>,
        /// Keep the last successful catalog when this refresh fails. The default is false.
        "preserveExistingOnFailure" if is_none => pub preserve_existing_on_failure: Option<bool>,
    }

    /// The generation that a refresh started and the outcome it committed.
    pub(crate) struct SessionModelListWatchRefreshResult {
        /// Decimal watch generation. A larger generation supersedes a smaller one.
        "generation" => pub generation: String,
        /// Committed outcome. Omitted when a newer refresh superseded this one or the runtime
        /// ignored a catalog for another account.
        #[doc(hidden)]
        "outcome" if is_none => pub(crate) outcome: Option<ModelListWatchOutcome>,
    }

    /// The next published model-list outcome.
    pub(crate) struct SessionModelListWatchNextOutcomeResult {
        /// Next publication. Omitted when the watch closed.
        #[doc(hidden)]
        "publication" if is_none => pub(crate) publication: Option<ModelListWatchPublication>,
    }

    /// Whether a Copilot Free activation started.
    pub(crate) struct SessionModelListWatchStartCopilotFreeActivationResult {
        /// False when an activation for this watch is already running.
        "started" => pub started: bool,
    }

    /// The next Copilot Free activation status.
    pub(crate) struct SessionModelListWatchNextActivationStatusResult {
        /// Next status. Omitted when the watch closed.
        #[doc(hidden)]
        "status" if is_none => pub(crate) status: Option<ModelListWatchActivationStatus>,
    }

    /// A model whose organization policy the user asks to enable.
    pub(crate) struct SessionModelEnablePolicyParams {
        /// Catalog model identifier.
        "modelId" => pub model_id: String,
    }

    /// The result of a model policy enablement.
    pub(crate) struct SessionModelEnablePolicyResult {
        /// Whether the user can enable the policy, when the service reported it.
        "canBeEnabled" if is_none => pub can_be_enabled: Option<bool>,
        /// Failure message. Present on error.
        "error" if is_none => pub error: Option<String>,
        /// Result kind.
        #[doc(hidden)]
        "type" => pub(crate) r#type: ModelEnablePolicyResultType,
    }

    /// Object envelope for one trusted live-client transport operation.
    pub struct SessionMcpExternalClientExchangeParams {
        /// The operation and its serializable arguments.
        "request" => pub request: serde_json::Value,
    }

    /// Operation-specific reply or a complete live-client callback frame.
    pub struct SessionMcpExternalClientExchangeResult {
        /// Operation-specific reply or callback frame. A null next value closes the channel.
        /// Memory opens return bridgeId, completion returns registered, and next returns
        /// {"kind":"memory","frameJson":"..."} for each complete client-to-server packet.
        "value" => pub value: serde_json::Value,
    }

    /// Live IDE state. This state never restores a connection from session history.
    pub struct SessionMcpIdeStateResult {
        /// Currently available IDE, absent during an outage.
        "connectedIde" if is_none => pub connected_ide: Option<IdeConnectedInfo>,
        /// IDE whose tool definitions remain registered, including during an outage.
        "retainedIde" if is_none => pub retained_ide: Option<IdeConnectedInfo>,
        /// Latest observed selection, absent after disconnect.
        "selection" if is_none => pub selection: Option<IdeSelection>,
    }

    /// Invokes a tool on a session MCP server through the server's permission policy.
    pub struct SessionMcpCallToolParams {
        /// Registered MCP server name.
        "serverName" => pub server_name: String,
        /// Unprefixed MCP tool name.
        "toolName" => pub tool_name: String,
        /// MCP tool arguments.
        "arguments" => pub arguments: serde_json::Value,
    }

    /// MCP servers configured for the session, with their connection status and host-level state.
    pub struct SessionMcpListResult {
        /// Host-level state, omitted when no MCP host is initialized.
        "host" if is_none => pub host: Option<McpHostState>,
        /// Configured MCP servers
        "servers" => pub servers: Vec<McpServer>,
    }

    /// Effective MCP configuration with optional live observations from matching already materialized servers.
    pub struct SessionMcpListConfiguredResult {
        /// Effective configured MCP servers.
        "servers" => pub servers: Vec<McpConfiguredServer>,
    }

    /// Tools exposed by the connected MCP server. Throws when the server is not connected.
    pub struct SessionMcpListToolsResult {
        /// Tools exposed by the server.
        "tools" => pub tools: Vec<McpTools>,
    }

    /// Result of moving in-flight MCP loading to the background.
    pub struct SessionMcpMoveLoadingToBackgroundResult {
        /// Whether an in-flight MCP load was moved to the background, releasing turns that were waiting on it. False when no MCP load was in flight or the waiting turns had already been released.
        "movedToBackground" => pub moved_to_background: bool,
    }

    /// MCP server startup filtering result.
    pub struct SessionMcpReloadWithConfigResult {
        /// Non-default servers allowed by policy
        "allowedServers" if is_none => pub allowed_servers: Option<Vec<McpAllowedServer>>,
        /// Servers whose connection attempt failed.
        "failedServers" if is_none => pub failed_servers: Option<Vec<McpFailedServer>>,
        /// Servers filtered out before startup
        "filteredServers" => pub filtered_servers: Vec<McpFilteredServer>,
    }

    /// The session's host-provided MCP configuration and its reload revision.
    pub(crate) struct SessionMcpGetConfigStateResult {
        /// Whether a host-driven MCP load has completed for this session.
        "ensured" => pub ensured: bool,
        /// The built-in GitHub MCP tool configuration, when one is set.
        "githubMcpToolConfig" if is_none => pub github_mcp_tool_config: Option<serde_json::Value>,
        /// Whether the user widened the built-in GitHub MCP tool surface.
        "githubMcpUserOverride" => pub github_mcp_user_override: bool,
        /// The host-provided MCP server map, when one is set.
        "mcpServers" if is_none => pub mcp_servers: Option<serde_json::Value>,
        /// Whether this session owns its MCP host rather than borrowing a parent host.
        "ownsHost" => pub owns_host: bool,
        /// Opaque reload revision. With `awaitReload`, the revision of the admitted configuration. Without it, a readiness token that also changes while managed MCP policy input is pending.
        "reloadRevision" => pub reload_revision: String,
    }

    /// Outcome of an MCP sampling execution: success result, failure error, or cancellation.
    pub struct SessionMcpExecuteSamplingResult {
        /// Outcome of the sampling inference. 'success' produced a response; 'failure' encountered an error (including agent-side rejection by content filter or criteria); 'cancelled' the caller cancelled this execution via cancelSamplingExecution.
        "action" => pub action: McpSamplingExecutionAction,
        /// Error description, present when action='failure'.
        "error" if is_none => pub error: Option<String>,
        /// MCP CreateMessageResult payload (with optional 'tools' extension), present when action='success'. Treated as opaque at the schema layer; consumers should construct/consume it per the MCP CreateMessageResult shape.
        "result" if is_none => pub result: Option<McpExecuteSamplingResult>,
    }

    /// Indicates whether an in-flight sampling execution with the given requestId was found and cancelled.
    pub struct SessionMcpCancelSamplingExecutionResult {
        /// True if an in-flight execution with the given requestId was found and signalled to cancel. False when no such execution is in flight (already completed, never started, or cancelled by another caller).
        "cancelled" => pub cancelled: bool,
    }

    /// Env-value mode recorded on the session after the update.
    pub struct SessionMcpSetEnvValueModeResult {
        /// Mode recorded on the session after the update
        "mode" => pub mode: McpSetEnvValueModeDetails,
    }

    /// Indicates whether the auto-managed `github` MCP server was removed (false when nothing to remove).
    pub struct SessionMcpRemoveGitHubResult {
        /// True when the auto-managed `github` MCP server was removed; false when no removal happened (e.g. user has explicitly configured a `github` server, or the server was not registered).
        "removed" => pub removed: bool,
    }

    /// Result of configuring GitHub MCP.
    pub struct SessionMcpConfigureGitHubResult {
        /// Whether GitHub MCP configuration changed.
        "changed" => pub changed: bool,
    }

    /// Plugin identity for a scoped MCP server stop.
    pub struct SessionMcpStopPluginServersParams {
        /// Name of the plugin whose owned MCP servers must stop.
        "pluginName" => pub plugin_name: String,
    }

    /// Whether the named MCP server is running.
    pub struct SessionMcpIsServerRunningResult {
        /// True if the server has an active client and transport.
        "running" => pub running: bool,
    }

    /// Per-server MCP tool definition token costs.
    pub struct SessionMcpGetToolTokenBreakdownResult {
        /// One entry per MCP server with tools in the session's current tool set, in tool order. Empty both when the session has not computed its tool set yet and when the computed tool set contains no MCP tools; the two cases are not distinguished.
        "servers" => pub servers: Vec<McpServerToolTokenBreakdown>,
    }

    /// Effect-free preparation bound to the existing local session, requester and installation, with frozen options.
    pub struct SessionMcpOauthPrepareLoginParams {
        /// Name recorded by the authoritative owned installation receipt.
        "serverName" => pub server_name: String,
        /// Exact installation identity from owned inventory, never a server-name alias.
        "expectedInstallationId" => pub expected_installation_id: String,
        /// Request a new authorisation rather than accepting a usable cached grant.
        "forceReauth" if is_none => pub force_reauth: Option<bool>,
        /// Display name used by the incumbent OAuth client-registration flow.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Text shown on the loopback callback page after successful authorisation.
        "callbackSuccessMessage" if is_none => pub callback_success_message: Option<String>,
    }

    /// An inert runtime-issued login handle. Preparation alone performs no activation or OAuth work.
    pub struct SessionMcpOauthPrepareLoginResult {
        /// Original expiry, not extended by consumption, retries or cancellation.
        "expiresAt" => pub expires_at: String,
        /// Retain with the original requester and use for one login or cancellation.
        "loginId" => pub login_id: String,
    }

    /// Token projection for the existing host-delegated provider.
    pub(crate) struct SessionMcpOauthAuthenticateResult {
        /// Access token from the runtime-owned store.
        "accessToken" => pub access_token: String,
        /// Remaining lifetime in seconds when the issuer supplied an expiry.
        "expiresIn" if is_none => pub expires_in: Option<i64>,
        /// Token scheme. Defaults to Bearer.
        "tokenType" => pub token_type: String,
    }

    /// Persist a confidential client's static secret without exposing token-store CRUD.
    pub(crate) struct SessionMcpOauthSaveStaticClientSecretParams {
        /// Runtime OAuth credential key.
        "storeKey" => pub store_key: String,
        /// Preserve hostless credential and account selection.
        "sessionless" if is_none => pub sessionless: Option<bool>,
        /// Secret to persist in the selected credential owner.
        "secret" => pub secret: String,
        /// Credential owner. Omission uses the authoritative session store.
        "store" if is_none => pub store: Option<McpOauthFlowStore>,
    }

    /// Dispose an explicit host store without altering the session authorizer's owner.
    pub(crate) struct SessionMcpOauthDisposeStoreParams {
        /// Host-selected identity of the explicit store.
        "storeId" => pub store_id: String,
    }

    /// Tokenless initialize handshake for a possibly unsaved remote MCP server.
    pub(crate) struct SessionMcpOauthTestConnectionParams {
        /// Remote endpoint to initialize without an OAuth token.
        "url" => pub url: String,
        /// Transport. Omission selects Streamable HTTP.
        "type" if is_none => pub r#type: Option<McpOauthTestConnectionTransport>,
        /// Headers sent during the handshake.
        "headers" if is_none => pub headers: Option<HashMap<String, String>>,
        /// Proxy fallback when no session egress entry exists.
        "sandboxProxy" if is_none => pub sandbox_proxy: Option<String>,
    }

    /// Derive a credential key through the selected account and store owner.
    pub(crate) struct SessionMcpOauthStoreKeyParams {
        /// MCP endpoint whose credentials the key identifies.
        "serverUrl" => pub server_url: String,
        /// Static OAuth client identity, when configured.
        "clientId" if is_none => pub client_id: Option<String>,
        /// Metadata document identity when no static client is configured.
        "clientIdMetadataUrl" if is_none => pub client_id_metadata_url: Option<String>,
        /// Credential owner. Omission uses the authoritative session store.
        "store" if is_none => pub store: Option<McpOauthFlowStore>,
        /// Preserve hostless credential and account selection.
        "sessionless" if is_none => pub sessionless: Option<bool>,
    }

    /// OAuth authorization URL the caller should open, or empty when cached tokens already authenticated the server.
    pub struct SessionMcpOauthLoginResult {
        /// Opaque authorization identifier returned only for a host-managed redirect URI. The runtime also sends it as the OAuth state value, so the callback endpoint can read state and pass it with the full callback URL to session.mcp.oauth.complete.
        "authorizationId" if is_none => pub authorization_id: Option<String>,
        /// URL the caller should open in a browser to complete OAuth. Omitted when cached tokens were still valid and no browser interaction was needed — the server is already reconnected in that case. For the default loopback flow, the runtime starts its listener before returning. With redirectUri, the host receives the callback and completes it through session.mcp.oauth.complete. The runtime continues the flow in the background and signals completion via session.mcp_server_status_changed.
        "authorizationUrl" if is_none => pub authorization_url: Option<String>,
        /// Runtime-issued owned flow identity; never a server name or installation operation ID.
        "loginId" if is_none => pub login_id: Option<String>,
        /// Explicit outcome for owned sign-in. Manual callers retain their legacy response shape.
        "status" if is_none => pub status: Option<McpOwnedOauthLoginStatus>,
    }

    /// Targets only the original prepared/applying owned login on this exact session requester.
    pub struct SessionMcpOauthCancelLoginParams {
        /// The same authoritative installation identity supplied during preparation.
        "expectedInstallationId" => pub expected_installation_id: String,
        /// Runtime-issued login handle known before the effectful login request begins.
        "loginId" => pub login_id: String,
    }

    /// Honest terminal cancellation result; persistence or recovery failures remain RPC errors.
    pub struct SessionMcpOauthCancelLoginResult {
        /// True after cancellation settles, false when the original login already connected successfully.
        "cancelled" => pub cancelled: bool,
    }

    /// Indicates whether the pending MCP headers refresh response was accepted.
    pub struct SessionMcpHeadersHandlePendingHeadersRefreshRequestResult {
        /// Whether the response was accepted. False if the request was unknown, timed out, or already resolved.
        "success" => pub success: bool,
    }

    /// Resource contents returned by the MCP server.
    pub struct SessionMcpAppsReadResourceResult {
        /// Resource contents returned by the server
        "contents" => pub contents: Vec<McpAppsResourceContent>,
    }

    /// App-callable tools from the named MCP server.
    pub struct SessionMcpAppsListToolsResult {
        /// App-callable tools from the server
        "tools" => pub tools: Vec<HashMap<String, serde_json::Value>>,
    }

    /// Current host context advertised to MCP App guests.
    pub struct SessionMcpAppsGetHostContextResult {
        /// Current host context
        "context" => pub context: McpAppsHostContextDetails,
    }

    /// Diagnostic snapshot of MCP Apps wiring for the named server.
    pub struct SessionMcpAppsDiagnoseResult {
        /// Capability negotiation snapshot
        "capability" => pub capability: McpAppsDiagnoseCapability,
        /// What the server returned for this session
        "server" => pub server: McpAppsDiagnoseServer,
    }

    /// Resource contents returned by the MCP server.
    pub struct SessionMcpResourcesReadResult {
        /// Resource contents returned by the server
        "contents" => pub contents: Vec<McpResourceContent>,
    }

    /// One page of resources advertised by the named MCP server.
    pub struct SessionMcpResourcesListResult {
        /// Opaque cursor for the next page, if the server has more resources
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Resources advertised by the server (proxied MCP `resources/list`)
        "resources" => pub resources: Vec<McpResource>,
    }

    /// One page of resource templates advertised by the named MCP server.
    pub struct SessionMcpResourcesListTemplatesResult {
        /// Opaque cursor for the next page, if the server has more resource templates
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Resource templates advertised by the server (proxied MCP `resources/templates/list`)
        "resourceTemplates" => pub resource_templates: Vec<McpResourceTemplate>,
    }

    /// One page of prompts advertised by the named MCP server.
    pub struct SessionMcpPromptsListResult {
        /// MCP result metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard result fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Opaque cursor for the next page, if the server has more prompts
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Prompts advertised by the server
        "prompts" => pub prompts: Vec<McpPrompt>,
    }

    /// Prompt messages returned by the MCP server without sending them to the model.
    pub struct SessionMcpPromptsGetResult {
        /// MCP result metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard result fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Description of the prompt
        "description" if is_none => pub description: Option<String>,
        /// Ordered prompt messages
        "messages" => pub messages: Vec<McpPromptMessage>,
    }

    /// The composed MCP configuration and all omitted-source diagnostics.
    pub(crate) struct SessionMcpInspectConfigurationResult {
        /// The complete merged configuration, including source provenance.
        "config" => pub config: serde_json::Value,
        /// Registry servers disabled because their MSIX container is unavailable.
        "odrMsixDisabledServerNames" => pub odr_msix_disabled_server_names: Vec<String>,
        /// Server names discovered through the on-device registry.
        "odrServerNames" => pub odr_server_names: Vec<String>,
        /// Plugin MCP config files or server entries omitted as invalid, as the loader's messages; absent when none.
        "pluginConfigErrors" if is_none => pub plugin_config_errors: Option<Vec<String>>,
        /// Invalid user entries omitted while valid siblings remained.
        #[doc(hidden)]
        "userConfigErrors" => pub(crate) user_config_errors: Vec<McpConfigSourceDiagnostic>,
        /// Workspace files or entries that did not load.
        #[doc(hidden)]
        "workspaceErrors" => pub(crate) workspace_errors: Vec<McpConfigSourceDiagnostic>,
    }

    /// Publishes a controller event through the runtime-owned session log.
    pub struct SessionEventLogPublishParams {
        /// Controller-assigned UUID returned to its synchronous UI caller.
        "eventId" => pub event_id: String,
        /// Existing session event type.
        "eventType" => pub event_type: String,
        /// Serialized event payload.
        "dataJson" => pub data_json: String,
        /// Whether this event belongs only to the live event stream.
        "ephemeral" => pub ephemeral: bool,
        /// Optional agent attribution.
        "agentId" if is_none => pub agent_id: Option<String>,
    }

    /// Snapshot of the current tail cursor without returning any events. Use this when a consumer wants to subscribe to live events going forward without first paginating through the entire persisted history (which would happen if `read` were called without a cursor on a long-lived session).
    pub struct SessionEventLogTailResult {
        /// Opaque cursor pointing at the current tail of the session's persisted-events history. Pass back to `read` to receive only events that arrive AFTER this snapshot. When the session has no events, this returns the same sentinel as an unset cursor (i.e. equivalent to omitting the cursor on a first read).
        "cursor" => pub cursor: String,
    }

    /// Opaque handle representing an event-type interest registration.
    pub struct SessionEventLogRegisterInterestResult {
        /// Opaque handle for this registration. Pass to releaseInterest to release. Each call to registerInterest produces a fresh handle, even when the same eventType is registered multiple times.
        "handle" => pub handle: String,
    }

    /// Request for one phase of replacing an attached session's transport subscription.
    pub struct SessionRemoteReattachParams {
        /// Release or restore operation for the caller's attachment lease.
        "phase" => pub phase: serde_json::Value,
    }

    /// Runtime generation that fences the two subscription replacement phases.
    pub struct SessionRemoteReattachResult {
        /// Generation released or restored by this operation.
        "generation" => pub generation: i64,
    }

    /// Reads the host-owned collaboration and pending-request projection.
    pub struct SessionRemoteReadProjectionParams {
        /// Last observed revision. An unchanged projection waits for an update.
        "afterRevision" if is_none => pub after_revision: Option<i64>,
    }

    /// A read-only host projection for clients with synchronous render paths.
    pub struct SessionRemoteReadProjectionResult {
        /// Whether this attachment has closed.
        "closed" => pub closed: bool,
        /// Monotonic revision within this attachment.
        "revision" => pub revision: i64,
        /// Serialized collaboration, approval, and pending-request snapshot.
        "snapshotJson" => pub snapshot_json: String,
    }

    /// One trusted CLI host's message and its invocation-local admission identity.
    pub(crate) struct SessionRemoteSendWithAdmissionParams {
        /// Opaque identity registered by the originating client before this request.
        "admissionId" => pub admission_id: String,
        /// Serialized canonical SendRequest, including clientTurnId and all supplied message options.
        /// The runtime validates these options and owns their preparation and routing.
        "requestJson" => pub request_json: String,
    }

    /// Publishes this client's collaboration state through the AHP host.
    pub struct SessionRemotePublishStateParams {
        /// Latest composer text, when the composer changes.
        "draftText" if is_none => pub draft_text: Option<String>,
        /// Serialized peer view, when the visible surfaces change.
        "viewJson" if is_none => pub view_json: Option<String>,
    }

    /// Reports whether this call created the attachment. An existing attachment remains unchanged.
    pub(crate) struct SessionRemoteAttachMissionControlResult {
        /// True when this call starts polling; false when the session already has an attachment.
        "started" => pub started: bool,
    }

    /// Reports cloud host readiness and the existing startup error when the host did not start. The caller retains cleanup ownership.
    pub(crate) struct SessionRemoteWaitForStartResult {
        /// Startup error when started is false; absent on success.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// True only after the attached cloud task publishes session.start.
        "started" => pub started: bool,
    }

    /// The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists.
    pub struct SessionRemoteGetFrontendUrlResult {
        /// Registered task URL, including its configured frontend origin, or null without an attachment.
        "frontendUrl" => pub frontend_url: Option<String>,
    }

    /// GitHub URL and remote export and steering state, with an optional warning when cloud session storage policy refuses export.
    pub struct SessionRemoteEnableResult {
        /// Whether remote steering is enabled
        "remoteSteerable" => pub remote_steerable: bool,
        /// Whether this request accepted or retained remote export. False when export is disabled or refused; initialization may still be pending when true.
        "started" if is_none => pub started: Option<bool>,
        /// GitHub frontend URL for this session
        "url" if is_none => pub url: Option<String>,
        /// Warning explaining why cloud session storage policy prevented export. Absent when no policy warning applies.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Normalized model-provider adapter definitions available to the session, not discovered instances.
    pub struct SessionProvidersGetCatalogResult {
        /// Available provider adapters ordered by adapterId.
        "providers" => pub providers: Vec<ModelProviderAdapterDescriptor>,
    }

    /// Provider instances found by a discovery operation.
    pub struct SessionProvidersDiscoverResult {
        /// Discovered provider instances. Empty when passive default discovery finds no reachable provider.
        "instances" => pub instances: Vec<ModelProviderInstance>,
        /// Typed operation outcome. Passive discovery can return `absent` with an empty instance list.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
    }

    /// Current health information for a provider instance.
    pub struct SessionProvidersGetStatusResult {
        /// Normalized provider instance.
        "instance" => pub instance: ModelProviderInstance,
        /// Typed operation outcome.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
        /// Open provider status value, such as `healthy`, `unreachable`, or `notInstalled`.
        "status" => pub status: String,
        /// Provider-reported version.
        "version" if is_none => pub version: Option<String>,
    }

    /// Models offered for agent conversations by one provider instance. Adapters exclude known-incompatible models, but retain candidates with unknown capabilities. Listing does not guarantee compatibility.
    pub struct SessionProvidersModelsListResult {
        /// Provider-native models in provider order.
        "models" => pub models: Vec<DiscoveredModel>,
        /// Typed operation outcome.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
    }

    /// Selection IDs from the session's completed provider catalog discovery.
    pub struct SessionProvidersModelsListDiscoveredResult {
        /// Discovered provider selection IDs in registry insertion order. Excludes explicitly configured model rows. Empty when discovery has registered no models.
        "selectionIds" => pub selection_ids: Vec<String>,
    }

    /// Provider configuration prepared from a discovered model. Preparing a plan changes nothing: it neither registers the model with the session nor writes durable configuration. To apply it, pass `provider` and `model` to `session.provider.add`, omitting whichever the dispositions report as already configured.
    pub struct SessionProvidersModelsPrepareConfigurationResult {
        /// Model definition prepared from the discovered model. Capability fields the provider did not report stay omitted rather than being asserted false.
        "model" => pub model: ProviderModelConfig,
        /// Whether `model` still needs to be registered. When `alreadyConfigured`, `selectionId` is already registered and the caller can select it without adding anything.
        "modelDisposition" => pub model_disposition: ModelProviderConfigurationDisposition,
        /// Provider connection prepared from the instance's inference metadata. Carries no credential; supply one if the endpoint requires it.
        "provider" => pub provider: NamedProviderConfig,
        /// Whether `provider` still needs to be registered. When `alreadyConfigured`, a provider with the same endpoint is already registered and `provider` restates it under its existing name; omit it when applying the plan.
        "providerDisposition" => pub provider_disposition: ModelProviderConfigurationDisposition,
        /// Provider-qualified selection id (`provider/id`) to pass to `switchTo` once the plan is applied.
        "selectionId" => pub selection_id: String,
        /// Non-fatal warnings carried over from the discovered model, such as capabilities the provider did not report.
        "warnings" => pub warnings: Vec<ModelProviderWarning>,
    }

    /// Reads current cached availability without fetching a remote model catalog.
    pub struct SessionProvidersModelsDiagnoseParams {
        /// Provider-qualified model selection identifier.
        "selectionId" => pub selection_id: String,
        /// Optional provider identity used to disambiguate a selection.
        "providerId" if is_none => pub provider_id: Option<String>,
    }

    /// Action-boundary availability of a registered provider model.
    pub struct SessionProvidersModelsDiagnoseResult {
        /// True for a selectable model, false for a blocked model, absent for a missing row.
        "available" if is_none => pub available: Option<bool>,
    }

    /// Internal request-correlated completion of one submitted message.
    pub struct SessionSendAndWaitResult {
        /// Whether the request was aborted or removed before completing normally.
        "aborted" => pub aborted: bool,
        /// Existing event at the completion boundary. SDK helpers drain its synchronous subscriber delivery before returning. Absent for quiet queue removal.
        "completionEventId" if is_none => pub completion_event_id: Option<String>,
        /// Identifier assigned to the submitted user message.
        "messageId" => pub message_id: String,
        /// The exact existing root assistant event owned by this request. Absent when the request completed without an assistant response.
        "response" if is_none => pub response: Option<SessionEvent>,
    }

    /// Result of sending an ordered batch of messages
    pub struct SessionSendMessagesResult {
        /// Unique identifiers assigned to the messages, one per provided message in order. For a batch that starts a run, assistant messages use the last user message's ID as originatingMessageId throughout that run, including tool iterations and stop-hook corrections. Immediate steering does not replace the active run's origin. Empty when no messages were provided; that run has no originatingMessageId.
        "messageIds" => pub message_ids: Vec<String>,
    }

    /// Saved preference to adopt after clearing this session's temporary choices.
    pub struct SessionSandboxResetSessionChoicesParams {
        /// Host preference before the runtime applies the managed floor.
        "config" => pub config: serde_json::Value,
        /// Origin of the saved preference; this field grants no bypass authority.
        "configSource" => pub config_source: SandboxConfigSource,
    }

    /// Existing result of the sandbox operation on its original transport owner.
    pub(crate) struct SessionSandboxInvokeOwnedResult {
        /// Operation-specific result, including null for operations without a value.
        "value" => pub value: serde_json::Value,
    }

    /// Possible unconfigured secrets in the sandbox shell environment, sorted by variable name, with no secret values.
    pub struct SessionSandboxGetCredentialSuggestionsResult {
        /// Candidates for user review. Empty when sandboxing is disabled or no unconfigured candidates are present.
        "suggestions" => pub suggestions: Vec<SandboxCredentialSuggestion>,
    }

    /// Result of attempting to disable sandboxing for the current session.
    pub struct SessionSandboxDisableForSessionResult {
        /// The authoritative sandbox enabled state after the operation.
        "enabled" => pub enabled: bool,
        /// Whether this call resolved the pending request and applied the session opt-out.
        "success" => pub success: bool,
    }

    /// Remote MCP endpoint and the host's existing proxy secret directory.
    pub struct SessionSandboxGetRemoteMcpEgressParams {
        /// Existing proxy secret directory on the runtime host.
        "secretConfigDir" if is_none => pub secret_config_dir: Option<String>,
        /// Target endpoint for the session network policy decision.
        "url" if is_none => pub url: Option<String>,
    }

    /// Session-owned remote MCP egress decision. A denial forbids connection.
    pub struct SessionSandboxGetRemoteMcpEgressResult {
        /// Reason a connection is forbidden; absent when allowed.
        "deniedReason" if is_none => pub denied_reason: Option<String>,
        /// Authorized proxy URL; absent for a direct connection or a denial.
        "proxyUrl" if is_none => pub proxy_url: Option<String>,
    }

    /// Result of aborting the current turn
    pub struct SessionAbortResult {
        /// Error message if the abort failed
        "error" if is_none => pub error: Option<String>,
        /// Whether the abort completed successfully
        "success" => pub success: bool,
    }

    /// Result of escalating a session turn to a stronger model or Fusion plan (Escalate & Fix).
    pub struct SessionEscalateResult {
        /// Model ID that was active before escalation.
        "fromModel" => pub from_model: String,
        /// Message ID of the newly dispatched escalated turn.
        "messageId" if is_none => pub message_id: Option<String>,
        /// Validated model or Fusion workflow plan that escalation switched to.
        "target" => pub target: EscalationTarget,
    }

    /// Result of interrupting the main agent turn.
    pub struct SessionInterruptMainTurnResult {
        /// Whether an in-flight main agent turn was interrupted. False when the main loop was not processing.
        "interrupted" => pub interrupted: bool,
    }

    /// Result of collecting a session debug bundle.
    pub struct SessionDebugCollectLogsResult {
        /// Files included in the bundle.
        "entries" => pub entries: Vec<DebugCollectLogsCollectedEntry>,
        /// Destination kind that was written.
        "kind" => pub kind: DebugCollectLogsResultKind,
        /// Actual archive path or staging directory path written. This may differ from the requested path when no-overwrite suffixing or fallback-to-temp-directory was needed.
        "path" => pub path: String,
        /// Optional files or directories that could not be included.
        "skippedEntries" if is_none => pub skipped_entries: Option<Vec<DebugCollectLogsSkippedEntry>>,
    }

    /// Declared canvases available in this session.
    pub struct SessionCanvasListResult {
        /// Declared canvases available in this session
        "canvases" => pub canvases: Vec<DiscoveredCanvas>,
    }

    /// Live open-canvas snapshot.
    pub struct SessionCanvasListOpenResult {
        /// Currently open canvas instances
        "openCanvases" => pub open_canvases: Vec<OpenCanvasInstance>,
    }

    /// Open canvas instance snapshot.
    pub struct SessionCanvasOpenResult {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Owning extension display name, when available
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Host-local PNG path for the canvas icon, when supplied
        "icon" if is_none => pub icon: Option<String>,
        /// Input supplied when the instance was opened
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Stable caller-supplied canvas instance identifier
        "instanceId" => pub instance_id: String,
        /// Provider-supplied status text
        "status" if is_none => pub status: Option<String>,
        /// Rendered title
        "title" if is_none => pub title: Option<String>,
        /// URL for web-rendered canvases
        "url" if is_none => pub url: Option<String>,
    }

    /// Canvas action invocation result.
    pub struct SessionCanvasActionInvokeResult {
        /// Provider-supplied action result
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// A page of workflow runs in durable creation order.
    pub struct SessionWorkflowListRunsResult {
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

    /// Full workflow run observability detail.
    pub struct SessionWorkflowGetRunDetailResult {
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

    /// A bidirectional page of workflow progress.
    pub struct SessionWorkflowGetRunProgressResult {
        /// Whether progress records newer than this page exist.
        "hasMoreNewer" => pub has_more_newer: bool,
        /// Whether progress records older than this page exist.
        "hasMoreOlder" => pub has_more_older: bool,
        /// Newest sequence number in this page, or null when empty.
        "newestSeq" => pub newest_seq: Option<i64>,
        /// Oldest sequence number in this page, or null when empty.
        "oldestSeq" => pub oldest_seq: Option<i64>,
        /// Progress records in sequence order.
        "records" => pub records: Vec<WorkflowProgressLine>,
        /// Run revision reflected by this page.
        "revision" => pub revision: i64,
    }

    pub struct SessionWorkflowPauseAtCheckpointResult {
        /// Whether this execution attempt must pause or may continue.
        "action" => pub action: WorkflowPauseCheckpointAction,
    }

    /// Result of one workflow-scoped subagent call.
    pub struct SessionWorkflowAgentResult {
        /// Agent result, omitted when the agent produced no result.
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Result of reading a workflow journal entry.
    pub struct SessionWorkflowJournalGetResult {
        /// Whether the journal contained the requested key.
        "hit" => pub hit: bool,
        /// Cached JSON result. The hit field distinguishes a cached JSON null from a miss.
        "resultJson" if is_none => pub result_json: Option<serde_json::Value>,
    }

    /// Optional evaluations and readiness barriers for one feature snapshot.
    pub struct SessionFeatureFlagsReadParams {
        /// Wait for the current assignment. Omission does not wait.
        "waitForExpResponse" if is_none => pub wait_for_exp_response: Option<bool>,
        /// Feature names evaluated with their canonical experiment mappings.
        "flags" if is_none => pub flags: Option<Vec<String>>,
        /// Explicit experiment/static queries, in result order.
        "overrides" if is_none => pub overrides: Option<Vec<FeatureFlagExpOverrideQuery>>,
        /// Wait for a different revision or service disposal using the existing change notification.
        "afterRevision" if is_none => pub after_revision: Option<i64>,
        /// Return only the redacted UI projection, without assignment data or requested evaluations.
        "displayOnly" if is_none => pub display_only: Option<bool>,
        /// Original display generation; a replaced service returns an unavailable projection.
        "serviceId" if is_none => pub service_id: Option<String>,
    }

    /// One authoritative snapshot and the requested evaluations.
    pub struct SessionFeatureFlagsReadResult {
        /// Redacted runtime decisions for UI presentation, present only for an available display read.
        "displayState" if is_none => pub display_state: Option<serde_json::Value>,
        /// Requested feature values. Unknown or unset values are absent.
        "flags" => pub flags: HashMap<String, bool>,
        /// Explicit override results; null means neither source supplies a boolean.
        "overrides" => pub overrides: Vec<Option<bool>>,
        /// The state used by these evaluations.
        "snapshot" => pub snapshot: FeatureFlagServiceSnapshot,
    }

    /// Changes apply in field order: config, preference, assignments, secondary context.
    pub struct SessionFeatureFlagsUpdateParams {
        /// Patch the retained configuration.
        "configPatch" if is_none => pub config_patch: Option<FeatureFlagConfigPatch>,
        /// Apply or remove one preference.
        "enabledOverride" if is_none => pub enabled_override: Option<FeatureFlagEnabledOverride>,
        /// Replace or clear delivered assignments.
        "assignments" if is_none => pub assignments: Option<FeatureFlagAssignmentsUpdate>,
        /// Retain a nonempty secondary context using the original whitespace rules.
        "secondaryAssignmentContext" if is_none => pub secondary_assignment_context: Option<String>,
    }

    /// Outcome of a session mode change, including any model switch it triggered and follow-up the host must perform.
    pub struct SessionModeSetResult {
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

    /// Existence, contents, and resolved path of the session plan file.
    pub struct SessionPlanReadResult {
        /// The content of the plan file, or null if it does not exist
        "content" => pub content: Option<String>,
        /// Whether the plan file exists in the workspace
        "exists" => pub exists: bool,
        /// Absolute file path of the plan file, or null if workspace is not enabled
        "path" => pub path: Option<String>,
    }

    /// Todo rows read from the session SQL database. Empty when no session database is available.
    pub struct SessionPlanReadSqlTodosResult {
        /// Rows from the session SQL todos table, ordered by creation time with insertion order used to break ties when available and id used for WITHOUT ROWID tables.
        "rows" => pub rows: Vec<PlanSqlTodosRow>,
    }

    /// Todo rows + dependency edges read from the session SQL database.
    pub struct SessionPlanReadSqlTodosWithDependenciesResult {
        /// Edges from the session SQL todo_deps table. Empty when no database, no todo_deps table, or the SELECT failed. Read independently from `rows`, so a broken todo_deps table does not affect the rows result and vice versa.
        "dependencies" => pub dependencies: Vec<PlanSqlTodoDependency>,
        /// Rows from the session SQL todos table, ordered by creation time with insertion order used to break ties when available and id used for WITHOUT ROWID tables. Empty when no database, no todos table, or the SELECT failed.
        "rows" => pub rows: Vec<PlanSqlTodosRow>,
    }

    /// Current workspace metadata for the session, including its absolute filesystem path when available.
    pub struct SessionWorkspacesGetWorkspaceResult {
        /// Absolute filesystem path to the workspace directory. Omitted when the session has no workspace (e.g. remote sessions).
        "path" if is_none => pub path: Option<String>,
        /// Current workspace metadata, or null if not available
        "workspace" => pub workspace: Option<SessionWorkspacesGetWorkspaceResultWorkspace>,
    }

    /// Current workspace metadata for the session, including its absolute filesystem path when available.
    pub struct SessionWorkspacesUpdateMetadataResult {
        /// Absolute filesystem path to the workspace directory. Omitted when the session has no workspace (e.g. remote sessions).
        "path" if is_none => pub path: Option<String>,
        /// Current workspace metadata, or null if not available
        "workspace" => pub workspace: Option<SessionWorkspacesUpdateMetadataResultWorkspace>,
    }

    /// Current workspace metadata for the session, including its absolute filesystem path when available.
    pub struct SessionWorkspacesEnsureResult {
        /// Absolute filesystem path to the workspace directory. Omitted when the session has no workspace (e.g. remote sessions).
        "path" if is_none => pub path: Option<String>,
        /// Current workspace metadata, or null if not available
        "workspace" => pub workspace: Option<SessionWorkspacesEnsureResultWorkspace>,
    }

    /// Relative paths of files stored in the session workspace files directory.
    pub struct SessionWorkspacesListFilesResult {
        /// Slash-separated relative file paths in the workspace files directory
        "files" => pub files: Vec<String>,
    }

    /// Contents of the requested workspace file as a UTF-8 string.
    pub struct SessionWorkspacesReadFileResult {
        /// File content as a UTF-8 string
        "content" => pub content: String,
    }

    /// Filesystem metadata for a path in the session workspace files directory.
    pub struct SessionWorkspacesStatFileResult {
        /// Creation time in Unix epoch milliseconds
        "birthtimeMs" => pub birthtime_ms: f64,
        /// Whether the path identifies a directory
        "isDirectory" => pub is_directory: bool,
        /// Whether the path identifies a regular file
        "isFile" => pub is_file: bool,
        /// Last modification time in Unix epoch milliseconds
        "mtimeMs" => pub mtime_ms: f64,
        /// Size in bytes
        "size" => pub size: f64,
    }

    /// Workspace checkpoints in chronological order; empty when the workspace is not enabled.
    pub struct SessionWorkspacesListCheckpointsResult {
        /// Workspace checkpoints in chronological order. Empty when workspace is not enabled.
        "checkpoints" => pub checkpoints: Vec<WorkspacesCheckpoints>,
    }

    /// Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing.
    pub struct SessionWorkspacesReadCheckpointResult {
        /// Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing
        "content" => pub content: Option<String>,
    }

    /// Persisted summary metadata and refreshed workspace metadata.
    pub struct SessionWorkspacesAddSummaryResult {
        /// Metadata for the persisted summary.
        "summary" if is_none => pub summary: Option<serde_json::Value>,
        /// Refreshed metadata for the containing workspace.
        "workspace" if is_none => pub workspace: Option<serde_json::Value>,
    }

    /// Current workspace metadata for the session, including its absolute filesystem path when available.
    pub struct SessionWorkspacesTruncateSummariesResult {
        /// Absolute filesystem path to the workspace directory. Omitted when the session has no workspace (e.g. remote sessions).
        "path" if is_none => pub path: Option<String>,
        /// Current workspace metadata, or null if not available
        "workspace" => pub workspace: Option<SessionWorkspacesTruncateSummariesResultWorkspace>,
    }

    /// Autopilot objective file content, or null when missing.
    pub struct SessionWorkspacesReadAutopilotObjectiveResult {
        /// Autopilot objective file content, or null when missing.
        "content" => pub content: Option<String>,
    }

    /// Result of writing the autopilot objective file.
    pub struct SessionWorkspacesWriteAutopilotObjectiveResult {
        /// Filesystem operation performed.
        "operation" => pub operation: String,
    }

    /// Result of deleting the autopilot objective file.
    pub struct SessionWorkspacesDeleteAutopilotObjectiveResult {
        /// True when a file was deleted.
        "deleted" => pub deleted: bool,
    }

    /// Whether the autopilot objective file exists.
    pub struct SessionWorkspacesAutopilotObjectiveExistsResult {
        /// True when the objective file exists.
        "exists" => pub exists: bool,
    }

    /// Descriptor for the saved paste file, or null when the workspace is unavailable.
    pub struct SessionWorkspacesSaveLargePasteResult {
        /// Saved-paste descriptor, or null when the workspace is unavailable (e.g. CCA runtime, non-infinite sessions, remote sessions)
        "saved" => pub saved: Option<SessionWorkspacesSaveLargePasteResultSaved>,
    }

    /// Workspace diff result for the requested mode.
    pub struct SessionWorkspacesDiffResult {
        /// Default branch used for a branch diff, when branch mode was requested.
        "baseBranch" if is_none => pub base_branch: Option<String>,
        /// Changed files and their unified diffs.
        "changes" => pub changes: Vec<WorkspaceDiffFileChange>,
        /// Whether the requested diff fell back to unstaged changes, either because branch diff failed or session diff was unavailable.
        "isFallback" => pub is_fallback: bool,
        /// Effective mode used for the returned changes.
        "mode" => pub mode: WorkspaceDiffMode,
        /// Diff mode requested by the client.
        "requestedMode" => pub requested_mode: WorkspaceDiffMode,
        /// Why the session diff could not be produced, when applicable. Set only when `session` mode was requested and `isFallback` is true, so a client can tell the permanent `file-change-tracking-disabled` apart from the transient `session-busy`, which the same request answers once the session settles. Never set for `unstaged` or `branch` mode, and never `unsupported-remote-session`: a remote session's captures live on its own host, so a `session`-mode diff is rejected for one rather than answered with a controller-side fallback.
        "unavailableReason" if is_none => pub unavailable_reason: Option<HistoryRewindUnavailableReason>,
    }

    /// Canonical runtime state for the session's current autopilot objective.
    pub struct SessionAutopilotObjectiveGetStateResult {
        /// Current objective state, or `null` when the session has no objective.
        "state" => pub state: Option<AutopilotObjectiveState>,
    }

    /// Result of applying the ordinary session-idle Autopilot continuation decision.
    pub struct SessionAutopilotEvaluateIdleContinuationResult {
        /// Applied continuation outcome.
        "outcome" => pub outcome: AutopilotEvaluateIdleContinuationOutcome,
    }

    /// Characters that, when typed in the composer, should trigger a `completions.request`. Empty when the session has no host-driven completions (e.g. local sessions, or a relay host that does not advertise `completionTriggerCharacters`).
    pub struct SessionCompletionsGetTriggerCharactersResult {
        /// Trigger characters advertised by the host (e.g. `["@", "#"]`). Empty disables host-driven completions for the session.
        "triggerCharacters" => pub trigger_characters: Vec<String>,
    }

    /// Host-driven completion items for the current composer input. Empty when the host returns no items or does not support completions.
    pub struct SessionCompletionsRequestResult {
        /// Completion items in host-ranked order.
        "items" => pub items: Vec<SessionCompletionItem>,
    }

    /// Instruction sources loaded for the session, in merge order.
    pub struct SessionInstructionsGetSourcesResult {
        /// Instruction sources for the session
        "sources" => pub sources: Vec<InstructionSource>,
    }

    /// Current enterprise restrictions on session customizations. Malformed managed policy fails closed. MCP also remains restricted while its policy is pending; other surfaces reflect resolved policy.
    pub(crate) struct SessionCustomizationsGetPolicyResult {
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

    /// Agents available to the session.
    pub struct SessionAgentListResult {
        /// Available agents
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// Already loaded and selected custom-agent definitions without discovery, plugin admission, or events.
    pub(crate) struct SessionAgentGetAvailableSnapshotResult {
        /// Available custom-agent definitions in session order, after the agents lockdown filter. Each record keeps the runtime-owned definition fields, including `hasPromptCallback` and `hasBuildSystemPrompt` markers for host-registered callbacks.
        "agents" => pub agents: Vec<serde_json::Value>,
        /// Selected custom-agent definition record as the session stores it, with the same callback markers. Omitted when no custom agent is selected, or when the agents lockdown blocks the selected agent.
        "selectedAgent" if is_none => pub selected_agent: Option<serde_json::Value>,
    }

    /// The authored prompt of a remote custom agent.
    pub struct SessionAgentFetchRemotePromptResult {
        /// Authored prompt text. Omitted when the service does not find the agent.
        "prompt" if is_none => pub prompt: Option<String>,
    }

    /// The currently selected custom agent, or null when using the default agent.
    pub struct SessionAgentGetCurrentResult {
        /// Currently selected custom agent, or null if using the default agent
        "agent" => pub agent: Option<AgentInfo>,
    }

    /// The newly selected custom agent.
    pub struct SessionAgentSelectResult {
        /// The newly selected custom agent
        "agent" => pub agent: AgentInfo,
    }

    /// Custom agents available to the session after reloading definitions from disk.
    pub struct SessionAgentReloadResult {
        /// Reloaded custom agents
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// A metadata attempt owned by the accepting connection and session incarnation.
    pub(crate) struct SessionAgentStartMetadataGenerationResult {
        /// The runtime-generated attempt identifier.
        "generationId" => pub generation_id: String,
    }

    /// Skills available to the session, with their enabled state.
    pub struct SessionSkillsListResult {
        /// Available skills
        "skills" => pub skills: Vec<Skill>,
    }

    /// Local definitions and diagnostics from an admitted runtime session.
    pub struct SessionSkillsGetDefinitionsResult {
        /// Working directory used for relative diagnostic paths.
        "displayCwd" => pub display_cwd: String,
        /// Diagnostics for definitions that could not load.
        "errors" => pub errors: Vec<String>,
        /// Definitions in canonical precedence order, including disabled local skills.
        "skills" => pub skills: Vec<LocalSkillDefinition>,
        /// Nonfatal diagnostics for loaded definitions.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Skills invoked during this session, ordered by invocation time (most recent last).
    pub struct SessionSkillsGetInvokedResult {
        /// Skills invoked during this session, ordered by invocation time (most recent last)
        "skills" => pub skills: Vec<SkillsInvokedSkill>,
    }

    /// The persisted result of a skill source installation.
    pub struct SessionSkillsResourcesInstallResult {
        /// Source classification.
        "kind" => pub kind: SkillResourceInstallKind,
        /// Skill name, absent for a registered directory.
        "name" if is_none => pub name: Option<String>,
        /// Installed definition path or registered directory.
        "path" => pub path: String,
        /// Destination scope, absent for a registered directory.
        "scope" if is_none => pub scope: Option<SkillResourceInstallScope>,
    }

    /// The completed skill removal, with conservative disabled-state cleanup.
    pub struct SessionSkillsResourcesRemoveResult {
        /// Removed storage tier.
        "kind" => pub kind: SkillResourceRemoveKind,
        /// Removed skill name, absent for a registered directory.
        "name" if is_none => pub name: Option<String>,
        /// Removed definition path or unregistered directory.
        "path" => pub path: String,
    }

    /// Per-source session diagnostics configuration.
    pub struct SessionDiagnosticsConfigureResult {
        /// Diagnostic thresholds keyed by supported source.
        "sources" => pub sources: DiagnosticSourcesConfiguration,
    }

    /// One cursor-addressed page of retained session diagnostics.
    pub struct SessionDiagnosticsReadResult {
        /// Opaque cursor for the next independent read.
        "cursor" => pub cursor: String,
        /// Whether the requested cursor remained within the retained buffer window.
        "cursorStatus" => pub cursor_status: DiagnosticCursorStatus,
        /// Number of records lost before this page when known. Omitted when a buffer generation change makes the count unknowable.
        "droppedCount" if is_none => pub dropped_count: Option<i64>,
        /// Retained records beginning at the requested cursor.
        "entries" => pub entries: Vec<SessionDiagnosticsReadResultEntriesItem>,
        /// Whether additional retained records follow this page.
        "hasMore" => pub has_more: bool,
    }

    /// One cursor-addressed page of retained experimental runtime lifecycle diagnostic events.
    pub(crate) struct SessionDiagnosticsLifecycleReadResult {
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

    /// Feature detection and hard polling limits for the EXPERIMENTAL session connector API.
    pub struct SessionConnectorsGetCapabilitiesResult {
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

    /// Authoritative result after disconnect and MCP reconciliation.
    pub struct SessionConnectorsDisconnectResult {
        /// Whether the service accepted the idempotent disconnect.
        "disconnected" => pub disconnected: bool,
        /// Fresh authoritative session state after removing Connector-owned MCP servers.
        "status" => pub status: ConnectorStatus,
    }

    /// A started GitHub CLI scope expansion.
    pub struct SessionConnectorsGitHubCliAuthorizationBeginResult {
        /// Opaque flow ID, owned by the session and the connection that started it.
        "flowId" => pub flow_id: String,
    }

    /// Transient GitHub CLI instructions.
    pub struct SessionConnectorsGitHubCliAuthorizationReadOutputResult {
        /// Output gh has written so far. It can contain a one-time code; do not persist or log it.
        "output" => pub output: String,
    }

    /// One resolved credential owner's selection and credential-free identity.
    pub struct SessionConnectorsGitHubCliAuthorizationCompleteResult {
        /// Public identity from the same resolved account. Contains no credential.
        "authInfo" => pub auth_info: AuthIdentity,
        /// Opaque credential-source identity, independent of Copilot user metadata.
        "selectionId" => pub selection_id: String,
    }

    /// A snapshot of the provider endpoint the session is currently configured to talk to.
    pub struct SessionProviderGetEndpointResult {
        /// A credential the caller should use with this endpoint. Omitted only when the endpoint accepts unauthenticated requests.
        "apiKey" if is_none => pub api_key: Option<String>,
        /// Base URL to pass to the LLM client library.
        "baseUrl" => pub base_url: String,
        /// HTTP headers the caller must include on every outbound request.
        "headers" => pub headers: HashMap<String, String>,
        /// Short-lived, rotating credential the caller must send on every request, in addition to `apiKey` if one is present. Omitted when the endpoint does not require one.
        "sessionToken" if is_none => pub session_token: Option<ProviderSessionToken>,
        /// Transport to be used for provider requests.
        "transport" if is_none => pub transport: Option<ProviderEndpointTransport>,
        /// Provider family. Matches the `type` field of a BYOK provider config.
        "type" => pub r#type: ProviderEndpointType,
        /// Wire API to be used, when required for the provider type.
        "wireApi" if is_none => pub wire_api: Option<ProviderEndpointWireApi>,
    }

    /// The selectable model entries synthesized for the models added by this call.
    pub struct SessionProviderAddResult {
        /// Synthesized selectable model entries for the newly added BYOK models, each under its provider-qualified selection id (`provider/id`). Empty when only providers were added.
        "models" => pub models: Vec<serde_json::Value>,
    }

    /// Request to update one provider's connection settings in a single session.
    pub struct SessionProviderUpdateProviderParams {
        /// Replacement provider settings. Credentials and custom headers are not accepted in this session update.
        "provider" => pub provider: SavedProviderConfigurationProviderInput,
    }

    /// Request to update one provider-local model in a single session.
    pub struct SessionProviderUpdateModelParams {
        /// Replacement model definition. Its provider and id identify the session row to replace.
        "model" => pub model: ProviderModelConfig,
    }

    /// The selectable model entries and selection ids synthesized for the synchronized BYOK models.
    pub struct SessionProviderSyncResult {
        /// True when synchronization withdrew the selected host-managed model, leaving the session with no explicit selection, so ordinary model resolution picks the session default. Synchronization never promotes a surviving host model in its place: publishing a model offers it, and the choice of which model to use stays with the user.
        "modelDeselected" if is_none => pub model_deselected: Option<bool>,
        /// Synthesized selectable model entries for the synchronized BYOK models.
        "models" => pub models: Vec<serde_json::Value>,
        /// Provider-qualified model selection ids present after synchronization.
        "selectionIds" => pub selection_ids: Vec<String>,
    }

    /// What the withdrawal actually removed from the registry.
    pub struct SessionProviderWithdrawResult {
        /// True when withdrawal removed the selected host-managed model, leaving the session with no explicit selection, so ordinary model resolution picks the session default. Withdrawal never promotes a surviving model in its place: the choice of which model to use stays with the user.
        "modelDeselected" if is_none => pub model_deselected: Option<bool>,
        /// Providers removed because one of the withdrawn models was the last entry referencing them. The default provider and providers that merely have no models are not removed.
        "providersRemoved" => pub providers_removed: Vec<String>,
        /// Selection ids that were registered and are now withdrawn. Excludes requested ids that were not present.
        "withdrawn" => pub withdrawn: Vec<String>,
    }

    /// Transient controls owned by the original embedding host.
    pub struct SessionHostUpdateControlsParams {
        /// Whether the original host currently shows this session's shell password prompts.
        "shellAuthenticationPromptsShown" if is_none => pub shell_authentication_prompts_shown: Option<bool>,
        /// Whether the original host supplies the plan-approval callback.
        "exitPlanModeCallbackEnabled" if is_none => pub exit_plan_mode_callback_enabled: Option<bool>,
        /// Whether managed-policy reconciliation pauses queued prompt processing.
        "managedPolicyQueueDrainPaused" if is_none => pub managed_policy_queue_drain_paused: Option<bool>,
    }

    /// Queue scheduling work released by a host control update.
    pub struct SessionHostUpdateControlsResult {
        /// Whether the update released queued work for processing.
        "scheduleProcessQueue" => pub schedule_process_queue: bool,
    }

    /// Callback file sinks currently stored for the session.
    pub(crate) struct SessionHostGetCallbackFileSinksResult {
        /// Session events log directory override, when one is set.
        "eventsLogDirectory" if is_none => pub events_log_directory: Option<String>,
        /// Trajectory output file, when one is set.
        "trajectoryFile" if is_none => pub trajectory_file: Option<String>,
    }

    /// Runtime-owned configuration inventory and configuration diagnostics.
    pub struct SessionLspListResult {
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

    /// The servers retained by the session after warmup.
    pub struct SessionLspStartResult {
        /// Individual server startup failures.
        "errors" => pub errors: Vec<LspWarmupError>,
        /// Successfully acquired server identifiers.
        "servers" => pub servers: Vec<String>,
    }

    /// A server selected for a startup probe.
    pub struct SessionLspDiagnoseParams {
        /// Configured server identifier.
        "serverId" => pub server_id: String,
    }

    /// Result of a language-server startup probe.
    pub struct SessionLspDiagnoseResult {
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
    pub struct SessionLspSetParams {
        /// Configured server identifier.
        "serverId" => pub server_id: String,
        /// True to remove the user-level disable override.
        "enabled" => pub enabled: bool,
    }

    /// Indicates whether the external tool call result was handled successfully.
    pub struct SessionToolsHandlePendingToolCallResult {
        /// Whether the tool call result was handled successfully
        "success" => pub success: bool,
    }

    /// External tool calls still waiting for a result.
    pub struct SessionToolsListPendingRequestsResult {
        /// External tool calls of the session and its sub-agents that session.tools.handlePendingToolCall would still accept, in the order they were requested. Includes calls that were pending when the session was last suspended and resumed with pending work continued, so a host that did not observe the original external_tool.requested event can answer them.
        "items" => pub items: Vec<PendingExternalToolRequest>,
    }

    /// One memory to import through the session's cloud memory service.
    pub struct SessionMemoryImportRecordParams {
        /// Memory scope. Repository scope uses the session's resolved repository.
        "scope" => pub scope: MemoryImportScope,
        /// Short description of the memory's subject.
        "subject" => pub subject: String,
        /// Fact to preserve.
        "fact" => pub fact: String,
        /// Reason to preserve the fact.
        "reason" => pub reason: String,
        /// Sources that support the fact.
        "citations" => pub citations: String,
    }

    /// Result from the session's cloud memory service, without a local fallback.
    pub struct SessionMemoryImportRecordResult {
        /// Machine-readable result code.
        "code" => pub code: String,
        /// Result description from the service or runtime.
        "message" => pub message: String,
        /// Whether the service stored the memory.
        "ok" => pub ok: bool,
        /// Import outcome, including conflicts and policy refusals.
        "status" => pub status: MemoryImportStatus,
    }

    /// Which of the session's repository indexes to request.
    pub struct SessionIndexRequestParams {
        /// The index to request.
        "index" => pub index: IndexKind,
    }

    /// Result of asking for the session's repository to be indexed. Describes the
    /// repository as a whole.
    pub struct SessionIndexRequestResult {
        /// What came of the request.
        "outcome" => pub outcome: IndexRequestOutcome,
        /// The repository as `owner/name`, absent when the session has none the index covers.
        "repository" if is_none => pub repository: Option<String>,
    }

    /// Slash commands available in the session, after applying any include/exclude filters.
    pub struct SessionCommandsListResult {
        /// Commands available in this session
        "commands" => pub commands: Vec<SlashCommandInfo>,
    }

    /// Whether finalizing the invocation effect succeeded, and the failure reason when it did not.
    pub struct SessionCommandsFinalizeInvocationEffectResult {
        /// Failure reason when the invocation effect could not be finalized.
        "error" if is_none => pub error: Option<String>,
        /// Whether the pending invocation effect was finalized successfully.
        "success" => pub success: bool,
    }

    /// Indicates whether the pending client-handled command was completed successfully.
    pub struct SessionCommandsHandlePendingCommandResult {
        /// Whether the command was handled successfully
        "success" => pub success: bool,
    }

    /// Error message produced while executing the command, if any.
    pub struct SessionCommandsExecuteResult {
        /// Error message produced while executing the command, if any. Omitted when the handler succeeded.
        "error" if is_none => pub error: Option<String>,
    }

    /// Indicates whether the queued-command response was matched to a pending request.
    pub struct SessionCommandsRespondToQueuedCommandResult {
        /// Whether a pending queued command with the given request ID was found and resolved. False when the request was already resolved, cancelled, or unknown.
        "success" => pub success: bool,
    }

    /// Whether the runtime recorded the queued-command wait.
    pub struct SessionCommandsReportQueuedCommandWaitResult {
        /// False when the queued command is no longer pending or the awaited state is not observed.
        "recorded" => pub recorded: bool,
    }

    /// This runtime's current session capabilities, in the `SessionCapabilities` shape.
    pub(crate) struct SessionCapabilitiesGetLocalResult {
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

    /// Current transient prompts and native service state for an attached conversation view.
    pub struct SessionUiSnapshotResult {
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

    /// Completed transient query. Ordered chunks and the terminal outcome are also delivered through `ui.ephemeral_query` session events while it runs.
    pub struct SessionUiEphemeralQueryResult {
        /// Answer returned by the model
        "answer" => pub answer: String,
    }

    /// The elicitation response (accept with form values, decline, or cancel)
    pub struct SessionUiElicitationResult {
        /// MCP response metadata.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// The user's response: accept (submitted), decline (rejected), or cancel (dismissed)
        "action" => pub action: UIElicitationResponseAction,
        /// The form values submitted by the user (present when action is 'accept')
        "content" if is_none => pub content: Option<HashMap<String, serde_json::Value>>,
    }

    /// Rate one live Fusion feedback request. Invalid, unknown, and duplicate submissions return RPC errors.
    pub struct SessionUiHandlePendingFusionFeedbackParams {
        /// Runtime-owned identity from the session's live feedback request.
        "requestId" => pub request_id: RequestId,
        /// Positive or negative rating; ignoring the invitation is not a response.
        "response" => pub response: FusionFeedbackResponse,
        /// Optional nonempty written detail, accepted only with a negative rating.
        "detail" if is_none => pub detail: Option<String>,
    }

    /// Add written detail once to an already accepted negative Fusion rating.
    pub struct SessionUiSubmitFusionFeedbackDetailParams {
        /// Runtime-owned identity of the negatively rated request in this session.
        "requestId" => pub request_id: RequestId,
        /// Nonempty user-authored detail, accepted only once.
        "detail" => pub detail: String,
    }

    /// Registers an in-process Auto-switch responder and suppresses server-bridge dispatch to avoid competing responders for the same requestId. When requested, also enrolls the responder for active-request Auto recovery and acknowledges support. Attach the actual listener separately through standard event subscriptions before starting a turn, and release the handle when the responder is removed.
    pub struct SessionUiRegisterDirectAutoModeSwitchHandlerResult {
        /// Positive acknowledgment of recovery-aware enrollment. Absence on an older runtime means recovery is unsupported.
        "autoModeRecovery" if is_none => pub auto_mode_recovery: Option<bool>,
        /// Opaque handle representing the registration. Pass this same handle to `unregisterDirectAutoModeSwitchHandler` when the in-process handler is no longer active. Multiple registrations are reference-counted; the server bridge will only dispatch auto-mode-switch requests when no handles are active.
        "handle" => pub handle: String,
    }

    /// Indicates whether the handle was active and the registration count was decremented.
    pub struct SessionUiUnregisterDirectAutoModeSwitchHandlerResult {
        /// True if the handle was active and decremented the counter; false if the handle was unknown.
        "unregistered" => pub unregistered: bool,
    }

    /// List of pending permission requests reconstructed from event history.
    pub struct SessionPermissionsPendingRequestsResult {
        /// Pending permission prompts reconstructed from the session's event history. Equivalent to the set of `permission.requested` events that have not yet been followed by a matching `permission.completed` event. Used by clients (e.g. the CLI) to hydrate UI for prompts that were emitted before the client attached to the session.
        "items" => pub items: Vec<PendingPermissionRequest>,
    }

    /// Permission decision that a host-side handler settled before the session's permission service ran.
    pub(crate) struct SessionPermissionsRecordPreServiceDecisionParams {
        /// Permission request that the handler decided, including all request-specific fields.
        #[doc(hidden)]
        "request" => pub(crate) request: serde_json::Value,
        /// Permission result that the handler settled.
        #[doc(hidden)]
        "result" => pub(crate) result: serde_json::Value,
        /// Source of the decision, such as `delegated_handler` or `managed_policy`.
        #[doc(hidden)]
        "decidedBy" => pub(crate) decided_by: String,
        /// Permission mode in effect when the request was delegated.
        #[doc(hidden)]
        "permissionMode" if is_none => pub(crate) permission_mode: Option<String>,
        /// Agent mode in effect when the request was delegated.
        #[doc(hidden)]
        "agentMode" if is_none => pub(crate) agent_mode: Option<String>,
    }

    /// The advisory repository disable list. A read failure returns no names and a diagnostic, rather than blocking a listing or mutation.
    pub struct SessionPermissionsRepositoryDisabledNamesResult {
        /// Repository-owned names, excluding the user contribution.
        "names" => pub names: Vec<String>,
        /// Debug diagnostic for a repository that could not be inspected.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Working directory context options. Git access follows the original session host's authority.
    pub struct SessionMetadataGetWorkingDirectoryContextParams {
        /// Requested working directory, echoed without normalization.
        "cwd" => pub cwd: String,
        /// Resolve the default branch when true; defaults to false.
        "includeDefaultBranch" if is_none => pub include_default_branch: Option<bool>,
    }

    /// Session host's working directory and optional repository context.
    pub struct SessionMetadataGetWorkingDirectoryContextResult {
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

    /// Point-in-time snapshot of slow-changing session identifier and state fields
    pub struct SessionMetadataSnapshotResult {
        /// True when the session was detected to be in use by another process at construction time. Local consumers may surface a confirmation prompt before fully attaching. Always false for new sessions.
        "alreadyInUse" => pub already_in_use: bool,
        /// Runtime client name associated with the session (telemetry identifier).
        "clientName" if is_none => pub client_name: Option<String>,
        /// The current agent mode for this session (e.g., 'interactive', 'plan', 'autopilot')
        "currentMode" => pub current_mode: MetadataSnapshotCurrentMode,
        /// Live indexed-search state for this session activation. Omitted by runtimes that do not expose indexed-search status; absence does not indicate enablement.
        "indexedSearch" if is_none => pub indexed_search: Option<IndexedSearchState>,
        /// User-provided name supplied at session construction (via `--name`), if any. Immutable after construction.
        "initialName" if is_none => pub initial_name: Option<String>,
        /// Whether this is a remote session (i.e., one whose runtime executes elsewhere and is steered through this process)
        "isRemote" => pub is_remote: bool,
        /// ISO 8601 timestamp of when the session's persisted state was last modified on disk. For new sessions, equals startTime. For resumed sessions, reflects the previous modification time at construction.
        "modifiedTime" => pub modified_time: String,
        /// Remote-session-specific metadata. Populated only when `isRemote` is true. Fields are immutable for the lifetime of the session.
        "remoteMetadata" if is_none => pub remote_metadata: Option<MetadataSnapshotRemoteMetadata>,
        /// Currently selected model identifier, if any
        "selectedModel" if is_none => pub selected_model: Option<String>,
        /// The unique identifier of the session
        "sessionId" => pub session_id: SessionId,
        /// Current session limits, or null when no limits are active
        "sessionLimits" => pub session_limits: Option<SessionLimitsConfig>,
        /// ISO 8601 timestamp of when the session started
        "startTime" => pub start_time: String,
        /// Short human-readable summary of the session, if known. Omitted when no summary has been generated.
        "summary" if is_none => pub summary: Option<String>,
        /// Absolute path to the session's current working directory
        "workingDirectory" => pub working_directory: String,
        /// Public-facing workspace metadata for this session, or null if the session has no associated workspace. Excludes runtime-internal fields (GitHub IDs, summary count, internal flags).
        "workspace" => pub workspace: Option<SessionMetadataSnapshotResultWorkspace>,
        /// Absolute path to the session's workspace directory on disk, or null if the session has no associated workspace
        "workspacePath" => pub workspace_path: Option<String>,
    }

    /// Indicates whether the local session is currently processing a turn or background continuation.
    pub struct SessionMetadataIsProcessingResult {
        /// Whether the session is currently processing user/agent messages. False for non-local sessions (which don't run a local agentic loop). Reflects an in-flight turn or background continuation.
        "processing" => pub processing: bool,
    }

    /// Identifying metadata held by the live session, read without workspace I/O or execution-directory restoration.
    pub(crate) struct SessionMetadataGetLiveMetadataResult {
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

    /// Token breakdown for the session's current context window, or null if uninitialized.
    pub struct SessionMetadataContextInfoResult {
        /// Token breakdown for the current context window, or null if the session has not yet been initialized (no system prompt or tool metadata cached).
        "contextInfo" => pub context_info: Option<SessionMetadataContextInfoResultContextInfo>,
    }

    /// Per-source attribution breakdown for the session's current context window, or null if uninitialized.
    pub struct SessionMetadataGetContextAttributionResult {
        /// Per-source context-window attribution, or null if the session has not yet been initialized (no system prompt or tool metadata cached).
        "contextAttribution" => pub context_attribution: Option<SessionMetadataGetContextAttributionResultContextAttribution>,
    }

    /// The heaviest individual messages in the session's context window, most-expensive first.
    pub struct SessionMetadataGetContextHeaviestMessagesResult {
        /// Heaviest messages, most-expensive first.
        "messages" => pub messages: Vec<ContextHeaviestMessage>,
        /// Total token count of the current context window, so callers can compute each message's share without a second call.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Update the session's working directory. Used by the host when the user explicitly changes cwd (e.g., the `/cd` slash command). The host is responsible for any related side-effects (file index, etc.); it does NOT change the process working directory (a session's cwd is per-session, not process-global). For local sessions the runtime validates the target first (an absolute path that exists on disk) and re-bases the permission primary directory; a rejected validation fails the call before anything is mutated, persisted, or emitted. Location-scoped permission rules are then re-keyed to the new directory (best-effort). Remote sessions only record the path.
    pub struct SessionMetadataSetWorkingDirectoryResult {
        /// Working directory after the update
        "workingDirectory" => pub working_directory: String,
    }

    /// Re-tokenize the session's existing messages against `modelId` and return the token totals. Useful for hosts that want an initial estimate of context usage on session resume, before the next agent turn fires `session.usage_info` events. Returns zeros for an empty session.
    pub struct SessionMetadataRecomputeContextTokensResult {
        /// Tokens contributed by user/assistant/tool messages (excludes system/developer prompts).
        "messagesTokenCount" => pub messages_token_count: i64,
        /// Tokens contributed by system/developer prompt snapshots.
        "systemTokenCount" => pub system_token_count: i64,
        /// Sum of tokens across chat-context and system-context messages currently held by the session.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Identifier of the session event that was emitted for the log message.
    pub struct SessionLogResult {
        /// The unique identifier of the emitted session event
        "eventId" => pub event_id: String,
    }

    /// Batch content-exclusion result. Callers must fail closed when policy evaluation is unavailable.
    pub struct SessionContentExclusionCheckPathsResult {
        /// Whether the session's policy service was available for the complete batch. When false, checks is empty and callers must treat every requested path as excluded.
        "available" => pub available: bool,
        /// Per-path decisions in request order. Empty when available is false.
        "checks" => pub checks: Vec<ContentExclusionPathCheck>,
    }

    /// Identifier of the spawned shell process, usable with shell.kill while the process is running.
    pub struct SessionShellExecResult {
        /// Identifier usable with shell.kill while the process is running
        "processId" => pub process_id: String,
    }

    /// Indicates whether the signal was delivered; false if the process was unknown or already exited.
    pub struct SessionShellKillResult {
        /// Whether the signal was sent successfully
        "killed" => pub killed: bool,
    }

    /// Result of a user-requested shell command.
    pub struct SessionShellExecuteUserRequestedResult {
        /// Error output when the execution failed
        "error" if is_none => pub error: Option<String>,
        /// Process exit code, when available
        "exitCode" if is_none => pub exit_code: Option<i64>,
        /// Captured command output
        "output" => pub output: String,
        /// Whether the command completed successfully
        "success" => pub success: bool,
        /// Tool call id emitted for the shell execution
        "toolCallId" => pub tool_call_id: String,
    }

    /// Cancellation result for a user-requested shell command.
    pub struct SessionShellCancelUserRequestedResult {
        /// Whether an in-flight execution was found and signalled to cancel
        "cancelled" => pub cancelled: bool,
    }

    /// Conversation history to append through the session's canonical event writer.
    pub struct SessionHistoryImportConversationParams {
        /// Conversation records in their original order. The runtime generates event IDs and timestamps.
        "events" => pub events: Vec<HistoryImportConversationEvent>,
    }

    /// Compaction outcome with the number of tokens and messages removed, summary text, and the resulting context window breakdown.
    pub struct SessionHistoryCompactResult {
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

    /// Number of events that were removed by the truncation.
    pub struct SessionHistoryTruncateResult {
        /// Failure detail when checkpointCleanupFailed is true.
        "checkpointCleanupError" if is_none => pub checkpoint_cleanup_error: Option<String>,
        /// True when conversation truncation succeeded but post-truncation workspace checkpoint cleanup failed. History is already truncated; callers may still prune snapshots but should report a checkpoint-cleanup rather than a truncation failure.
        "checkpointCleanupFailed" if is_none => pub checkpoint_cleanup_failed: Option<bool>,
        /// Number of events that were removed
        "eventsRemoved" => pub events_removed: i64,
    }

    /// Rewind points and file-change-tracking availability for the session.
    pub struct SessionHistoryListRewindPointsResult {
        /// Whether this session captured file changes from its first turn.
        "fileChangeTrackingEnabled" => pub file_change_tracking_enabled: bool,
        /// Root user turns in chronological order. Empty when `unavailableReason` is set.
        "points" => pub points: Vec<HistoryRewindPoint>,
        /// Why the listed points could not be produced, when applicable; the points list is empty whenever it is set. `unsupported-remote-session` is permanent for the session and comes with `fileChangeTrackingEnabled: false`. `session-busy` is transient and only ever reported by a session that *is* tracking (`fileChangeTrackingEnabled: true`), because the file-change captures cannot be read while work that may still mutate them is in flight; the same request succeeds once the session settles, so a client that wants points should retry rather than treat it as a failure. It is never `file-change-tracking-disabled`: an untracked local session still lists conversation-only points and reports that through `fileChangeTrackingEnabled: false`.
        "unavailableReason" if is_none => pub unavailable_reason: Option<HistoryRewindUnavailableReason>,
    }

    /// Whether the session's local state directory holds durable evidence of earlier file-change tracking.
    pub(crate) struct SessionHistoryWasFileChangeTrackingActiveResult {
        /// True when file-change tracking was active in an earlier run of this session, so a resume can continue tracking without a capture gap.
        #[doc(hidden)]
        "active" => pub(crate) active: bool,
    }

    /// The session's chat history with deferred shell output hydrated.
    pub(crate) struct SessionHistoryGetChatMessagesResult {
        /// Chat completion messages in conversation order, without runtime-private fields.
        #[doc(hidden)]
        "messages" => pub(crate) messages: Vec<serde_json::Value>,
    }

    /// Files and aggregate changes for a prospective rewind.
    pub struct SessionHistoryPreviewRewindResult {
        /// Whether file restore is available for this session. This is authoritative: switch on it and read `reason` only when it is false.
        "available" => pub available: bool,
        /// Number of unique files in the preview.
        "fileCount" => pub file_count: i64,
        /// Files ordered by path.
        "files" => pub files: Vec<HistoryRewindFilePreview>,
        /// Why file restore is unavailable, when applicable. Populated only when `available` is false and never set when `available` is true.
        "reason" if is_none => pub reason: Option<HistoryRewindUnavailableReason>,
    }

    /// Structured outcome of a rewind request.
    pub struct SessionHistoryRewindResult {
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

    /// Indicates whether an in-progress background compaction was cancelled.
    pub struct SessionHistoryCancelBackgroundCompactionResult {
        /// Whether an in-progress background compaction was cancelled. False when no compaction was running, when the session is remote, or when the underlying processor was unavailable.
        "cancelled" => pub cancelled: bool,
    }

    /// Indicates whether an in-progress manual compaction was aborted.
    pub struct SessionHistoryAbortManualCompactionResult {
        /// Whether an in-progress manual compaction was aborted. False when no manual compaction was running, when its abort controller was already aborted, or when the session is remote.
        "aborted" => pub aborted: bool,
    }

    /// Markdown summary of the conversation context (empty when not available).
    pub struct SessionHistorySummarizeForHandoffResult {
        /// Markdown summary of the conversation context produced by an LLM. Empty string when there are no messages or when the session does not support local summarization.
        "summary" => pub summary: String,
    }

    /// What a successful clear removed. A clear that could not be applied rejects instead of reporting a count.
    pub struct SessionHistoryClearContextResult {
        /// Number of non-system, non-developer messages that were removed from the conversation. Zero only when the window already held no conversation.
        "messagesCleared" => pub messages_cleared: i64,
    }

    /// Snapshot of the session's pending queued items and immediate-steering messages.
    pub struct SessionQueuePendingItemsResult {
        /// How many leading entries of `steeringMessages` have already been folded into the running turn (and so have an emitted `user.message`), as opposed to still waiting for one. Absent for hosts that do not distinguish the two.
        "inFlightSteeringCount" if is_none => pub in_flight_steering_count: Option<i64>,
        /// Pending queued items in submission order. Includes user messages, queued slash commands, and queued model changes; omits internal system items.
        "items" => pub items: Vec<QueuePendingItems>,
        /// Display text for messages currently in the immediate steering queue (interjections sent during a running turn).
        "steeringMessages" => pub steering_messages: Vec<String>,
        /// ID of the running turn's user message while the model has not answered it, so `withdrawMessage` can still take it back once nothing sent after it is pending. A message leaves `items` when its turn starts, before its `user.message` is recorded; this tells that message apart from one that was removed. Absent when no turn prompt can be taken back.
        "withdrawableTurnMessageId" if is_none => pub withdrawable_turn_message_id: Option<String>,
    }

    /// Internal snapshot of native queue state for local session orchestration.
    pub struct SessionQueueSnapshotResult {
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

    /// Result of moving a queued item.
    pub struct SessionQueueMoveItemResult {
        /// True when the item changed position; false when it was already at the requested position.
        "changed" => pub changed: bool,
    }

    /// Result of inserting a queued message.
    pub struct SessionQueueInsertAtResult {
        /// Fresh stable opaque id assigned to the inserted item.
        "id" => pub id: String,
    }

    /// Result of removing a queued item.
    pub struct SessionQueueRemoveAtResult {
        /// True when the addressed item was removed.
        "removed" => pub removed: bool,
    }

    /// Result of withdrawing a user message.
    pub struct SessionQueueWithdrawMessageResult {
        /// True when the running turn was interrupted to withdraw the message. With removed false, the turn was interrupted but its events could not be removed, for example because the model answered first, so the message stays in the interrupted turn.
        "interrupted" => pub interrupted: bool,
        /// True when the message left the queue or, for a running turn, history.
        "removed" => pub removed: bool,
    }

    /// Result of duplicating a queued item.
    pub struct SessionQueueDuplicateAtResult {
        /// Fresh stable opaque id assigned to the duplicate.
        "id" => pub id: String,
    }

    /// Result of trying to steer a queued message into a live turn.
    pub struct SessionQueueSendNowResult {
        /// True when the item was accepted into the steering lane; false when no main turn was live.
        "steered" => pub steered: bool,
    }

    /// Whether the native queue has pending work.
    pub struct SessionQueueHasPendingResult {
        /// True when queued or immediate native work is pending.
        "hasPending" => pub has_pending: bool,
    }

    /// Whether a deferred-idle drain should run.
    pub struct SessionQueueBeginDeferredIdleDrainResult {
        /// True when the host should run finishDeferredIdleDrain asynchronously.
        "shouldDrain" => pub should_drain: bool,
    }

    /// Action selected by the native deferred-idle drain.
    pub struct SessionQueueFinishDeferredIdleDrainResult {
        /// Whether the deferred idle was caused by an aborted foreground turn.
        "aborted" => pub aborted: bool,
        /// One of none, processQueue, or emitSessionIdle.
        "action" => pub action: String,
    }

    /// Result of enqueueing the resume-pending wake item.
    pub struct SessionQueueEnqueueResumePendingResult {
        /// True when a wake item was newly queued.
        "queued" => pub queued: bool,
    }

    /// Internal absolute code-change totals reported by the owning host.
    pub(crate) struct SessionUsageSetCodeChangesParams {
        /// Absolute added-line total, replacing the previous reading.
        "linesAdded" => pub lines_added: f64,
        /// Absolute removed-line total, replacing the previous reading.
        "linesRemoved" => pub lines_removed: f64,
        /// Absolute changed-file count; omission preserves the previous count.
        "filesCount" if is_none => pub files_count: Option<f64>,
    }

    /// What came of a `suggest` request: a suggestion's `id`, or why there is none. The suggestion is also in `next_action_prediction.changed`.
    pub struct SessionNextActionPredictionSuggestResult {
        /// Why there is no suggestion, set exactly when `suggestionId` is absent: `disabled` (suggestions are off), `ineligible` (none can be made now), `declined` (the prediction offered nothing that still fits), `failed` or `cancelled` (newer context replaced it).
        "reason" if is_none => pub reason: Option<String>,
        /// The suggestion's `id`: the open suggestion that already fits, or the one a prediction made. Absent exactly when `reason` is set.
        "suggestionId" if is_none => pub suggestion_id: Option<String>,
    }

    /// Current sharing status and shareable GitHub URL for a session.
    pub struct SessionVisibilityGetResult {
        /// Shareable GitHub URL for the session. Present when the session is synced and the URL can be resolved.
        "shareUrl" if is_none => pub share_url: Option<String>,
        /// Current sharing status. Absent when the session is not synced or the status could not be retrieved (e.g. the user is not authenticated).
        "status" if is_none => pub status: Option<SessionVisibilityStatus>,
        /// Whether the session has been synced to Mission Control (i.e. has a GitHub task). When false, the session cannot be shared and `status`/`shareUrl` are absent.
        "synced" => pub synced: bool,
    }

    /// Effective sharing status and shareable GitHub URL after updating session visibility.
    pub struct SessionVisibilitySetResult {
        /// Shareable GitHub URL for the session. Present when the session is synced and the URL can be resolved.
        "shareUrl" if is_none => pub share_url: Option<String>,
        /// Effective sharing status after the update. May differ from the requested status for task types that are already visible to repository readers by default. Absent when the update could not be applied (e.g. the session is not synced or the user is not authenticated).
        "status" if is_none => pub status: Option<SessionVisibilityStatus>,
        /// Whether the session has been synced to Mission Control (i.e. has a GitHub task). When false, the visibility change could not be applied and `status`/`shareUrl` are absent.
        "synced" => pub synced: bool,
    }

    /// Snapshot of the currently active recurring prompts for this session.
    pub struct SessionScheduleListResult {
        /// Active scheduled prompts, ordered by id.
        "entries" => pub entries: Vec<ScheduleEntry>,
    }

    /// Whether the session currently has an active self-paced schedule.
    pub struct SessionScheduleHasSelfPacedResult {
        /// True when at least one active schedule is self-paced.
        "hasSelfPaced" => pub has_self_paced: bool,
    }

    /// Remove a scheduled prompt by id. The result entry is omitted if the id was unknown.
    pub struct SessionScheduleStopResult {
        /// The removed entry, or omitted if no entry matched.
        "entry" if is_none => pub entry: Option<ScheduleEntry>,
    }

    /// Result of stopping the session's runtime-owned pull request automation controller.
    pub struct SessionPrAutoStopResult {
        /// Controller status after stop.
        "status" => pub status: PrAutoStatusResult,
        /// Whether an active controller was running and stopped by this call.
        "stopped" => pub stopped: bool,
    }

    /// Result of an original-host IDE operation.
    pub struct SessionMcpSourceIdeClientResult {
        /// Whether this operation changed or addressed the current registration.
        "applied" => pub applied: bool,
        /// Opaque token returned only after successful registration.
        "token" if is_none => pub token: Option<String>,
    }

    /// Stored Markdown reports, newest first, from the selected session.
    pub struct SessionResearchListReportsResult {
        /// Reports sorted by descending modification time with stable ties.
        "reports" => pub reports: Vec<ResearchStoredReport>,
    }

    /// The URL returned by GitHub after it creates the secret gist.
    pub(crate) struct SessionGitHubCreateSecretGistResult {
        /// The URL of the new secret gist.
        "url" => pub url: String,
    }
}

/// One typed, caveated, ephemeral authority grant minted out-of-band by the session's owning host.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityGrant {
    /// Lifetime, turn, steering, and use-cap caveats enforced natively by the runtime.
    pub caveats: GrantCaveats,
    /// Whether matching calls skip the judge (`allow`, closed-world host-owned actions only) or supply a verified factual claim to the judge (`attest`).
    pub effect: GrantEffect,
    /// Unique host-issued identifier for this grant within the set (1..=128 ASCII characters matching `[A-Za-z0-9._:-]`).
    pub grant_id: String,
    /// Structured lookup predicate selecting which tool calls this grant covers.
    pub matcher: GrantMatcher,
}

/// Permission-decision request variant to approve and persist a permission for a project location, with approval details and location key.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionDecisionApproveForLocation {
    /// Approval to persist for this location
    pub approval: PermissionDecisionApproveForLocationApproval,
    /// Approve and persist for this project location
    pub kind: PermissionDecisionApproveForLocationKind,
    /// Location key (git root or cwd) to persist the approval to
    pub location_key: String,
}

/// Permission-decision variant indicating approval was remembered for the session, with approval details.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionDecisionApprovedForSession {
    /// The approval to add as a session-scoped rule
    pub approval: UserToolSessionApproval,
    /// Approved and remembered for the rest of the session
    pub kind: PermissionDecisionApprovedForSessionKind,
}

/// Permission-decision variant indicating approval was persisted for a project location, with approval details and location key.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionDecisionApprovedForLocation {
    /// The approval to persist for this location
    pub approval: UserToolSessionApproval,
    /// Approved and persisted for this project location
    pub kind: PermissionDecisionApprovedForLocationKind,
    /// The location key (git root or cwd) to persist the approval to
    pub location_key: String,
}

wire_struct! {
    /// Legacy durable location approval for an extension.
    pub(crate) struct PermissionDecisionApproveForLocationApprovalExtensionPermissionAccess {
        /// Extension name.
        "extensionName" => pub extension_name: String,
        /// Approval covering an extension's request to access a permission-gated capability.
        "kind" => pub kind: PermissionDecisionApproveForLocationApprovalExtensionPermissionAccessKind,
    }

    /// Legacy durable session approval for an extension.
    pub(crate) struct PermissionDecisionApproveForSessionApprovalExtensionPermissionAccess {
        /// Extension name.
        "extensionName" => pub extension_name: String,
        /// Approval covering an extension's request to access a permission-gated capability.
        "kind" => pub kind: PermissionDecisionApproveForSessionApprovalExtensionPermissionAccessKind,
    }

    /// The policy questions a host asks before granting elevated permissions.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `PermissionsEvaluateManagedPolicyResult` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct PermissionsEvaluateManagedPolicyResultDetails {
        /// True when managed policy forbids assisted permissions mode, so hosts must not start or switch to it. Omitted by runtimes that predate the field.
        "assistedPermissionsDisabled" if is_none => pub assisted_permissions_disabled: Option<bool>,
        /// True when managed policy blocks bypass-permissions mode in both sandboxed and unsandboxed contexts. A false result does not authorize bypass or establish that a sandbox is available.
        "bypassPermissionsDisabled" => pub bypass_permissions_disabled: bool,
        /// True when the managed layer supplies permission rules that the session must enforce.
        "permissionRulesActive" => pub permission_rules_active: bool,
        /// True when a managed policy exists but this build could not determine its meaning. Hosts fail closed on it rather than assuming permission was granted.
        "policyUndetermined" => pub policy_undetermined: bool,
    }

    /// Legacy durable location approval for an extension.
    pub(crate) struct PermissionsLocationsAddToolApprovalDetailsExtensionPermissionAccess {
        /// Extension name.
        "extensionName" => pub extension_name: String,
        /// Approval covering an extension's request to access a permission-gated capability.
        "kind" => pub kind: PermissionsLocationsAddToolApprovalDetailsExtensionPermissionAccessKind,
    }

    /// Authentication status and account metadata for the session.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SessionAuthStatus` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct SessionAuthStatusDetails {
        /// Authentication type
        "authType" if is_none => pub auth_type: Option<AuthInfoType>,
        /// Copilot plan tier (e.g., individual_pro, business)
        "copilotPlan" if is_none => pub copilot_plan: Option<String>,
        /// Credential-free Copilot user metadata for this authentication, if known.
        "copilotUser" if is_none => pub copilot_user: Option<serde_json::Value>,
        /// Whether the session can resolve a GitHub token. Returned by session.gitHubAuth.getStatus without exposing the credential.
        "hasGitHubToken" if is_none => pub has_git_hub_token: Option<bool>,
        /// Authentication host URL
        "host" if is_none => pub host: Option<String>,
        /// Whether the session has resolved authentication
        "isAuthenticated" => pub is_authenticated: bool,
        /// Authenticated login/username, if available
        "login" if is_none => pub login: Option<String>,
        /// Human-readable authentication status description
        "statusMessage" if is_none => pub status_message: Option<String>,
    }

    /// The refresh succeeded for the session's current authentication.
    pub struct SessionGitHubAuthRefreshCopilotUserResultRefreshed {
        /// Credential-free identity with the fetched Copilot user metadata.
        "authInfo" => pub auth_info: AuthIdentity,
        /// Copilot user lookup outcome.
        "status" => pub status: SessionGitHubAuthRefreshCopilotUserResultRefreshedStatus,
    }

    /// The session has no usable GitHub credential for the requested host, or GitHub rejected the credential.
    pub struct SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired {
        /// Copilot user lookup outcome.
        "status" => pub status: SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequiredStatus,
    }

    /// The refresh failed, timed out, ran offline, or the session's account selection changed during it.
    pub struct SessionGitHubAuthRefreshCopilotUserResultUnavailable {
        /// Copilot user lookup outcome.
        "status" => pub status: SessionGitHubAuthRefreshCopilotUserResultUnavailableStatus,
    }

    /// Requests confirmation before a handoff uses a different local repository.
    pub struct SessionHandoffConfirmationRequest {
        /// The callback ID supplied by the handoff requester.
        "callbackId" => pub callback_id: String,
        /// The owner/name of the local repository.
        "localRepo" => pub local_repo: String,
        /// The owner/name recorded by the remote session.
        "remoteRepo" => pub remote_repo: String,
    }

    /// A decision for the handoff's repository mismatch.
    pub struct SessionHandoffConfirmationResponse {
        /// Whether the requester permits the handoff to use the local repository.
        "confirmed" => pub confirmed: bool,
    }

    /// Progress for one remote handoff requested through `sessions.open`.
    pub struct SessionHandoffProgressNotification {
        /// The callback ID supplied by the handoff requester.
        "callbackId" => pub callback_id: String,
        /// The runtime-owned handoff step and its current status.
        "update" => pub update: SessionsOpenProgress,
    }

    pub struct SessionLimitPredictionResultAvailable {
        /// Prediction result variant discriminator.
        "kind" => pub kind: SessionLimitPredictionResultAvailableKind,
        /// Predicted session limit details.
        "prediction" => pub prediction: SessionLimitPredictionDetails,
    }

    pub struct SessionLimitPredictionResultUnavailable {
        /// Prediction result variant discriminator.
        "kind" => pub kind: SessionLimitPredictionResultUnavailableKind,
        /// Reason no prediction is available.
        "reason" => pub reason: SessionLimitPredictionUnavailableReason,
    }

    /// Publishes nonterminal progress for a running or idle client task.
    pub struct TaskClientUpdateProgress {
        /// Client task update variant discriminator.
        "kind" => pub kind: TaskClientUpdateProgressKind,
        /// Optional progress message appended to recent activity when nonempty
        "message" if is_none => pub message: Option<String>,
        /// Optional completion percentage; null clears the current percentage
        "percentage" if is_none => pub percentage: Option<f64>,
        /// Optional progress phase; null clears the current phase
        "phase" if is_none => pub phase: Option<String>,
        /// Optional active status transition
        "status" if is_none => pub status: Option<TaskClientActiveStatus>,
    }

    /// Reports successful terminal completion.
    pub struct TaskClientUpdateCompleted {
        /// Client task update variant discriminator.
        "kind" => pub kind: TaskClientUpdateCompletedKind,
        /// Optional final progress message
        "message" if is_none => pub message: Option<String>,
        /// Optional opaque successful terminal result
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Reports terminal failure.
    pub struct TaskClientUpdateFailed {
        /// Optional owner-supplied terminal failure code
        "code" if is_none => pub code: Option<String>,
        /// Human-readable terminal failure message
        "error" => pub error: String,
        /// Client task update variant discriminator.
        "kind" => pub kind: TaskClientUpdateFailedKind,
        /// Optional final progress message
        "message" if is_none => pub message: Option<String>,
    }

    /// Reports terminal cancellation after external work stopped.
    pub struct TaskClientUpdateCancelled {
        /// Client task update variant discriminator.
        "kind" => pub kind: TaskClientUpdateCancelledKind,
        /// Optional final progress message
        "message" if is_none => pub message: Option<String>,
        /// Optional human-readable cancellation reason
        "reason" if is_none => pub reason: Option<String>,
    }

    /// Effective session policy and runtime-owned session choices.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SessionSandboxGetStateResult` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct SessionSandboxGetStateResultDetails {
        /// Whether queued sandbox bypass requests may use this session opt-out.
        "autoApproveBypass" => pub auto_approve_bypass: bool,
        /// Revision of explicit session choices, unchanged by policy refreshes.
        "choiceRevision" if is_none => pub choice_revision: Option<i64>,
        /// Effective sandbox configuration after managed composition.
        "config" => pub config: serde_json::Value,
        /// Exact runtime attribution of the effective sandbox choice.
        "configSource" => pub config_source: String,
        /// Whether this session holds an authorized or local session opt-out.
        "disabledForSession" => pub disabled_for_session: bool,
        /// Runtime incarnation of the live session.
        "incarnation" => pub incarnation: i64,
        /// Monotonic revision of this live session's sandbox projection.
        "revision" => pub revision: i64,
        /// Explicit session enable choice, when one exists.
        "sessionOverride" => pub session_override: Option<bool>,
    }

    /// Effective session policy and runtime-owned session choices.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SessionSandboxResetSessionChoicesResult` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct SessionSandboxResetSessionChoicesResultDetails {
        /// Whether queued sandbox bypass requests may use this session opt-out.
        "autoApproveBypass" => pub auto_approve_bypass: bool,
        /// Revision of explicit session choices, unchanged by policy refreshes.
        "choiceRevision" if is_none => pub choice_revision: Option<i64>,
        /// Effective sandbox configuration after managed composition.
        "config" => pub config: serde_json::Value,
        /// Exact runtime attribution of the effective sandbox choice.
        "configSource" => pub config_source: String,
        /// Whether this session holds an authorized or local session opt-out.
        "disabledForSession" => pub disabled_for_session: bool,
        /// Runtime incarnation of the live session.
        "incarnation" => pub incarnation: i64,
        /// Monotonic revision of this live session's sandbox projection.
        "revision" => pub revision: i64,
        /// Explicit session enable choice, when one exists.
        "sessionOverride" => pub session_override: Option<bool>,
    }

    pub struct SessionWorkspacesSaveLargePasteResultSaved {
        /// Filename within the workspace files directory
        "filename" => pub filename: String,
        /// Absolute filesystem path to the saved paste file
        "filePath" => pub file_path: String,
        /// Size of the saved file in bytes
        "sizeBytes" => pub size_bytes: i64,
    }

    pub struct SessionDiagnosticsReadResultEntriesItem {
        /// Agent identifier for a subagent host. Omitted for the root agent.
        "agentId" if is_none => pub agent_id: Option<String>,
        /// Typed MCP diagnostic detail.
        "details" => pub details: McpDiagnosticDetails,
        /// Severity of this emitted diagnostic record.
        "level" => pub level: DiagnosticSeverity,
        /// Human-readable diagnostic summary.
        "message" => pub message: String,
        /// Original byte count when a known-size message or data value was truncated.
        "originalBytes" if is_none => pub original_bytes: Option<i64>,
        /// Diagnostic source identifying the typed details payload.
        "source" => pub source: SessionDiagnosticsReadResultEntriesItemSource,
        /// UTC RFC 3339 timestamp captured at the diagnostic source.
        "timestamp" => pub timestamp: String,
        /// Whether message or data was truncated to the record-size bound.
        "truncated" if is_none => pub truncated: Option<bool>,
    }

    /// Point-in-time snapshot of slow-changing session identifier and state fields
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SessionMetadataSnapshotResult` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct SessionMetadataSnapshotResultDetails {
        /// True when the session was detected to be in use by another process at construction time. Local consumers may surface a confirmation prompt before fully attaching. Always false for new sessions.
        "alreadyInUse" => pub already_in_use: bool,
        /// True while the host that created this session authoritatively trusts its workspace root (for example, `--trust-folder` or SDK `trustWorkingDirectory`), independent of the persisted trusted-folder list. Working-directory changes outside that root revoke it. Omitted by runtimes that do not report it.
        "authoritativeWorkspaceTrust" if is_none => pub authoritative_workspace_trust: Option<bool>,
        /// Runtime client name associated with the session (telemetry identifier).
        "clientName" if is_none => pub client_name: Option<String>,
        /// The current agent mode for this session (e.g., 'interactive', 'plan', 'autopilot')
        "currentMode" => pub current_mode: MetadataSnapshotCurrentMode,
        /// Whether this session discovers repository and workspace configuration (instructions, agents, skills, hooks, MCP servers) from its working directory. Omitted by runtimes that do not report it.
        "enableConfigDiscovery" if is_none => pub enable_config_discovery: Option<bool>,
        /// Directory used by tool execution. May differ from workingDirectory after an execution-only move, without changing project configuration discovery. Omitted by older runtimes.
        "executionWorkingDirectory" if is_none => pub execution_working_directory: Option<String>,
        /// Live indexed-search state for this session activation. Omitted by runtimes that do not expose indexed-search status; absence does not indicate enablement.
        "indexedSearch" if is_none => pub indexed_search: Option<IndexedSearchState>,
        /// User-provided name supplied at session construction (via `--name`), if any. Immutable after construction.
        "initialName" if is_none => pub initial_name: Option<String>,
        /// Whether this is a remote session (i.e., one whose runtime executes elsewhere and is steered through this process)
        "isRemote" => pub is_remote: bool,
        /// Whether policy allows third-party MCP servers for this session. Omitted when the session has no MCP host, or by runtimes that do not report it.
        "mcp3pEnabled" if is_none => pub mcp3p_enabled: Option<bool>,
        /// ISO 8601 timestamp of when the session's persisted state was last modified on disk. For new sessions, equals startTime. For resumed sessions, reflects the previous modification time at construction.
        "modifiedTime" => pub modified_time: String,
        /// Remote-session-specific metadata. Populated only when `isRemote` is true. Fields are immutable for the lifetime of the session.
        "remoteMetadata" if is_none => pub remote_metadata: Option<MetadataSnapshotRemoteMetadata>,
        /// Opaque ID for the live runtime generation. Attachments to the same generation share this ID. Replacement changes it. Older runtimes can omit it.
        "runtimeInstanceId" if is_none => pub runtime_instance_id: Option<String>,
        /// Currently selected model identifier, if any
        "selectedModel" if is_none => pub selected_model: Option<String>,
        /// The unique identifier of the session
        "sessionId" => pub session_id: SessionId,
        /// Current session limits, or null when no limits are active
        "sessionLimits" => pub session_limits: Option<SessionLimitsConfig>,
        /// ISO 8601 timestamp of when the session started
        "startTime" => pub start_time: String,
        /// Short human-readable summary of the session, if known. Omitted when no summary has been generated.
        "summary" if is_none => pub summary: Option<String>,
        /// Absolute path to the session's current working directory
        "workingDirectory" => pub working_directory: String,
        /// Public-facing workspace metadata for this session, or null if the session has no associated workspace. Excludes runtime-internal fields (GitHub IDs, summary count, internal flags).
        "workspace" => pub workspace: Option<SessionMetadataSnapshotResultDetailsWorkspace>,
        /// Absolute path to the session's workspace directory on disk, or null if the session has no associated workspace
        "workspacePath" => pub workspace_path: Option<String>,
    }

    /// Token-usage breakdown for the session's current context window
    pub struct SessionMetadataContextInfoResultContextInfo {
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
}

/// Pending permission request ID and the decision to apply (approve/reject and scope).
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionDecisionRequest {
    /// Who decided and how. When it says a person decided (`source` `human_response`), the runtime records the decision as the person's (`permission.completed.decisionSource`), but only from the session's authenticated owning connection or the in-process host; a decision from any other caller applies without that authority. Omit it for an unattributed decision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_context: Option<PermissionDecisionContext>,
    /// Request ID of the pending permission request
    pub request_id: RequestId,
    /// The client's response to the pending permission prompt
    pub result: PermissionDecision,
}

/// Location-scoped tool approval to persist.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionLocationAddToolApprovalParams {
    /// Tool approval to persist and apply
    pub approval: PermissionsLocationsAddToolApprovalDetails,
    /// Location key (git root or cwd) to persist the approval to
    pub location_key: String,
}

/// No parameters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsClearResumeEscalationRequest {}

/// No parameters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsGetModeRequest {}

/// No parameters; returns the session's recursive directory grants and exact session-approved paths.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsPathsListRequest {}

/// No parameters; returns currently-pending permission requests for the session.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsPendingRequestsRequest {}

/// Parameters identifying a GitHub authentication to log out.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionAuthLogoutUserRequest {
    /// Authentication information to log out
    pub auth_info: AuthInfo,
}

/// Parameters for switching the session's active authentication.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionAuthSwitchRequest {
    /// Authentication information to activate
    pub auth_info: AuthInfo,
    /// Optional token paired with the authentication information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Per-source context-window attribution, or null if the session has not yet been initialized (no system prompt or tool metadata cached).
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionContextAttribution {
    /// Output reservation overlapping the displayed prompt allowance plus the tokens past the effective input budget's buffer-exhaustion blocking threshold. Mirrors `SessionContextInfo.bufferTokens`.
    pub buffer_tokens: i64,
    /// The six normalized `/context` header buckets, computed from the same tokenization as `entries` so the two never disagree. Convenience rollups: `freeSpace` and `buffer` describe window capacity rather than occupied context, so the values do not sum to `totalTokens`.
    pub categories: SessionContextAttributionCategories,
    /// Successful compaction history for the session.
    pub compactions: SessionContextAttributionCompactions,
    /// Token count at which background compaction starts. Mirrors `SessionContextInfo.compactionThreshold`.
    pub compaction_threshold: i64,
    /// Flat list of per-source attribution entries. Group by `kind` and render unrecognized kinds generically. Nesting and rollups are expressed via `parentId`.
    pub entries: Vec<SessionContextAttributionEntriesItem>,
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

/// Host launch resources and lifecycle options for the original session's extension service.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionExtensionsConfigureHostRequest {
    /// Directory that contains the host's CLI distribution.
    pub cli_dist_dir: String,
    /// Explicit disabled IDs. When absent, the runtime reads the selected profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled_ids: Option<Vec<String>>,
    /// Existing extension host engine. The original session authority must own its session generation.
    pub host_server_id: i64,
    /// Opaque token for the original host's eligibility check after native discovery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_validation_token: Option<String>,
    /// Explicit source filters. When absent, the runtime uses all allowed sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_sources: Option<Vec<String>>,
    /// Existing initial startup token, when configuration belongs to startup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_startup_token: Option<String>,
    /// Executable that launches extension processes.
    pub launcher_program: String,
    /// Whether this configuration permits extension processes to launch.
    pub launch_processes: bool,
    /// Host gate for extension management tools.
    pub management_tools_enabled: bool,
    /// Host-mounted plugins outside the persisted installation records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mounted_plugins: Option<Vec<serde_json::Value>>,
    /// Whether compatible unchanged processes remain active.
    pub retain_processes_if_unchanged: bool,
    /// Path to the host's extension SDK.
    pub sdk_path: String,
    /// Working directory captured by the host for this configuration.
    pub working_directory: String,
}

/// Extensible [`SessionImportRequest`], including inputs added after it was published.
///
/// Required inputs are [`SessionImportOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionImportOptions {
    #[serde(flatten)]
    legacy: SessionImportRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_name: Option<String>,
}

impl SessionImportOptions {
    /// Creates options with the required inputs.
    pub fn new(
        jsonl: impl Into<String>,
        input_path: impl Into<String>,
        default_working_directory: impl Into<String>,
    ) -> Self {
        Self {
            legacy: SessionImportRequest {
                jsonl: jsonl.into(),
                input_path: input_path.into(),
                default_working_directory: default_working_directory.into(),
                working_directory: None,
                name: None,
                dry_run: None,
            },
            client_kind: None,
            client_name: None,
        }
    }

    /// Explicit directory override.
    pub fn working_directory(mut self, value: impl Into<String>) -> Self {
        self.legacy.working_directory = Some(value.into());
        self
    }

    /// Explicit session name override.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.legacy.name = Some(value.into());
        self
    }

    /// Validate without creating a session.
    pub fn dry_run(mut self, value: bool) -> Self {
        self.legacy.dry_run = Some(value);
        self
    }

    /// Structured client kind used by runtime behavior gates.
    pub fn client_kind(mut self, value: impl Into<String>) -> Self {
        self.client_kind = Some(value.into());
        self
    }

    /// Identifier of the application that owns the imported session.
    pub fn client_name(mut self, value: impl Into<String>) -> Self {
        self.client_name = Some(value.into());
        self
    }
}

/// Host callback. The host owns workspace records, UI, approval routing and cleanup.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionManagementCreateHostRequest {
    /// Target session identifier
    pub session_id: SessionId,
    /// The originating session; the host must not escalate its permissions.
    pub parent_session_id: String,
    /// Runtime-allocated identity. The host must create a fresh session with this exact ID.
    pub new_session_id: String,
    /// The new session must use this workspace and configuration directory.
    pub cwd: String,
    /// Parent's resolved configuration directory, which the host must preserve.
    pub config_dir: String,
    /// Must not be broadened by the creating host.
    pub permission_mode: PermissionMode,
    /// Effective model to apply when creating the child.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Provider owning the effective model, when specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    /// Effective reasoning effort, when specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Effective model-supported context tier, when specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_tier: Option<ContextTier>,
    /// The host must preserve the parent's current model restrictions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_models: Option<Vec<String>>,
    /// Optional short name supplied for the independent session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Model tuning and provider catalog.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOpenInferenceOptions {
    /// Whether the model may request multiple tool calls per response. Defaults to true. False sends a provider hint, not an execution guarantee: all returned calls are still handled and handlers may run concurrently. Re-supply on cold resume.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_multiple_tool_calls: Option<bool>,
    /// Initial model capability overrides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ModelCapabilitiesOverride>,
    /// Connection used for unqualified BYOK selections. Requires effective
    /// `github.capi.enabled: false`. Omission on resume preserves the policy;
    /// explicit null clears it. Does not select an initial model.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "SessionOpenInferenceOptions::deserialize_default_provider"
    )]
    pub default_provider: Option<Option<String>>,
    /// Experimental: enable native model citations for supported Anthropic and OpenAI models, normalized onto the `assistant.message` event. Off by default; may change or be removed while the citations surface is experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_citations: Option<bool>,
    /// BYOK model definitions added to the selectable model list, each referencing a provider name.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<ProviderModelConfig>>,
    /// Named BYOK connections. Built-in Copilot availability is independently controlled by github.capi.enabled.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub providers: Option<Vec<NamedProviderConfig>>,
    /// Initial reasoning effort level. CAPI values are model-defined and validated against the selected model; BYOK providers may define additional values. When omitted, no effort override is applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Initial reasoning summary mode for supported model clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_summary: Option<SessionOpenOptionsReasoningSummary>,
    /// Initial output verbosity level for supported models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<Verbosity>,
}

impl SessionOpenInferenceOptions {
    fn deserialize_default_provider<'de, D>(
        deserializer: D,
    ) -> Result<Option<Option<String>>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer).map(Some)
    }
}

/// Session construction options.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOpenOptions {
    /// Agent definitions, selection, and source filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents: Option<SessionOpenAgentOptions>,
    /// Structured client kind used for runtime behavior gates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_kind: Option<String>,
    /// Identifier of the client driving the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Override Copilot configuration directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_directory: Option<String>,
    /// Parent engagement ID for detached child telemetry rollup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detached_from_spawning_parent_engagement_id: Option<String>,
    /// Parent session ID for detached child telemetry rollup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detached_from_spawning_parent_session_id: Option<String>,
    /// Enables runtime discovery of supported configuration. Explicitly supplied
    /// configuration takes precedence; explicit feature roots remain independent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_config_discovery: Option<bool>,
    /// Event delivery and streaming.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<SessionOpenEventOptions>,
    /// Execution accounting and autonomous continuation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution: Option<SessionOpenExecutionOptions>,
    /// Feature experimentation and trusted assignments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experiments: Option<SessionOpenExperimentOptions>,
    /// Project directory access and change tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filesystem: Option<SessionOpenFilesystemOptions>,
    /// Host Git context and commit attribution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git: Option<SessionOpenGitOptions>,
    /// GitHub integration and session credentials.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github: Option<SessionOpenGitHubOptions>,
    /// Callback and filesystem hook sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hooks: Option<SessionOpenHookOptions>,
    /// Model tuning and provider catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inference: Option<SessionOpenInferenceOptions>,
    /// Instruction sources and discovery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<SessionOpenInstructionOptions>,
    /// Stable integration identifier for analytics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<String>,
    /// Human input and mode-switch callback capabilities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction: Option<SessionOpenInteractionOptions>,
    /// Startup-only experimental runtime lifecycle diagnostics configuration.
    #[doc = experimental_type_docs!()]
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) lifecycle_diagnostics: Option<LifecycleDiagnosticsConfiguration>,
    /// Identifier sent to LSP-style integrations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lsp_client_name: Option<String>,
    /// MCP servers, OAuth, and renderer capability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp: Option<SessionOpenMcpOptions>,
    /// Initial model identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Optional human-friendly session name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Permission decisions and sandboxing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<SessionOpenPermissionOptions>,
    /// Explicit plugin sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugins: Option<SessionOpenPluginOptions>,
    /// Host-injected session policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<SessionOpenPolicyOptions>,
    /// Telemetry-only remote-defaulted flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_defaulted_on: Option<bool>,
    /// Telemetry-only remote exporting flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_exporting: Option<bool>,
    /// Whether this session supports remote steering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_steerable: Option<bool>,
    /// Capabilities enabled for this session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_capabilities: Option<Vec<SessionCapability>>,
    /// Optional stable session identifier to use for a new session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<SessionId>,
    /// Controls local session end hooks: `interactive` defers them to shutdown; `per-turn` runs them after each completed turn.
    /// Omission or null selects `per-turn` on this raw API. The SDK helper defaults do not apply.
    /// Applied at creation and cold resume; ignored for resident and cloud sessions.
    /// Not persisted; supply it again on cold resume.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_lifecycle_mode: Option<SessionLifecycleMode>,
    /// Skill loading, sources, and provider capability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skills: Option<SessionOpenSkillOptions>,
    /// Context retention and session-state storage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<SessionOpenStateOptions>,
    /// Tool declarations, exposure, and behavior.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<SessionOpenToolOptions>,
    /// Working directory to anchor the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working_directory: Option<String>,
}

/// Acknowledges completion of one original-host persistence barrier.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionPersistenceBarrierResult {}

/// Closes a session: emits shutdown, flushes pending events to disk, releases the in-use lock, disposes the active session. Idempotent: succeeds even if the session is not currently active.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsCloseResult {}

/// Redacted validation and memory-tool settings for a session.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSettingsValidationSnapshot {
    /// Whether advisory validation is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advisory_enabled: Option<bool>,
    /// Whether CodeQL validation is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codeql_enabled: Option<bool>,
    /// Whether code-review validation is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_review_enabled: Option<bool>,
    /// Model used for code-review validation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_review_model: Option<String>,
    /// Dependabot validation timeout budget in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependabot_timeout: Option<f64>,
    /// Whether the memory-store tool is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_store_enabled: Option<bool>,
    /// Whether the memory-vote tool is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_vote_enabled: Option<bool>,
    /// Whether secret-scanning validation is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_scanning_enabled: Option<bool>,
    /// General validation timeout budget in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<f64>,
}

/// Extensible [`SessionsImportSemanticRequest`], including inputs added after it was published.
///
/// Required inputs are [`SessionsImportSemanticOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsImportSemanticOptions {
    #[serde(flatten)]
    legacy: SessionsImportSemanticRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_kind: Option<String>,
}

impl SessionsImportSemanticOptions {
    /// Creates options with the required inputs.
    pub fn new(
        jsonl: impl Into<String>,
        input_path: impl Into<String>,
        default_working_directory: impl Into<String>,
    ) -> Self {
        Self {
            legacy: SessionsImportSemanticRequest {
                jsonl: jsonl.into(),
                input_path: input_path.into(),
                default_working_directory: default_working_directory.into(),
                settings: None,
                dry_run: None,
                working_directory: None,
                name: None,
                client_name: None,
            },
            client_kind: None,
        }
    }

    /// Runtime settings overrides, with the original caller's configuration root.
    pub fn settings(mut self, value: serde_json::Value) -> Self {
        self.legacy.settings = Some(value);
        self
    }

    /// Validate without authentication, network access, or writes.
    pub fn dry_run(mut self, value: bool) -> Self {
        self.legacy.dry_run = Some(value);
        self
    }

    /// Explicit working directory override.
    pub fn working_directory(mut self, value: impl Into<String>) -> Self {
        self.legacy.working_directory = Some(value.into());
        self
    }

    /// Explicit session name override.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.legacy.name = Some(value.into());
        self
    }

    /// Name of the embedding client.
    pub fn client_name(mut self, value: impl Into<String>) -> Self {
        self.legacy.client_name = Some(value.into());
        self
    }

    /// Structured client kind used by runtime behavior gates.
    pub fn client_kind(mut self, value: impl Into<String>) -> Self {
        self.client_kind = Some(value.into());
        self
    }
}

/// Extensible [`SessionsReadPersistedEventsRequest`], including inputs added after it was published.
///
/// Required inputs are [`SessionsReadPersistedEventsOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsReadPersistedEventsOptions {
    #[serde(flatten)]
    legacy: SessionsReadPersistedEventsRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    binary_references: Option<EventsBinaryReferences>,
}

impl SessionsReadPersistedEventsOptions {
    /// Creates options with the required inputs.
    pub fn new(session_id: SessionId) -> Self {
        Self {
            legacy: SessionsReadPersistedEventsRequest {
                session_id,
                cursor: None,
                max: None,
                direction: None,
            },
            binary_references: None,
        }
    }

    /// Opaque, process-local, single-use cursor returned by the previous persisted-event read. Omit on the first call and issue continuations sequentially; reusing the same cursor returns an expired terminal page.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.legacy.cursor = Some(value.into());
        self
    }

    /// Maximum number of independently returnable events in this batch (1–1000, default 200). A recorded built-in ask_user response, its direct durable session.binary_asset children, and intervening ancestry-transparent receipts stay in one chronological reconstruction unit, so this count and the soft 1 MiB serialized event-array budget may be exceeded when that unit is the page's first item. Other pages may contain fewer events to preserve the unit or stay within the byte budget; one other oversized event is returned alone to guarantee progress.
    pub fn max(mut self, value: i64) -> Self {
        self.legacy.max = Some(value);
        self
    }

    /// Direction to page through persisted history. Forward starts at the beginning; backward starts with the newest events. Events in each page remain chronological. This selects the initial read only; a continuation always uses the direction bound into its cursor.
    pub fn direction(mut self, value: EventsReadDirection) -> Self {
        self.legacy.direction = Some(value);
        self
    }

    /// How to present binary data that events reference by assetId. 'resolve' (default) inlines each reference's base64 data. 'keep' returns binaryResultsForLlm entries and user.message blob attachments as references with assetId, mimeType and byteLength but no data, without loading the asset bytes; read each asset's bytes with sessions.readBinaryAsset. With 'keep', a recorded built-in ask_user response is returned without its session.binary_asset children: its images remain referenced by the tool.execution_complete that follows it. Each page applies the value passed with it, including continuations.
    pub fn binary_references(mut self, value: EventsBinaryReferences) -> Self {
        self.binary_references = Some(value);
        self
    }
}

/// Release the in-use lock held by this process for the given session. No-op when this process does not currently hold a lock for the session.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsReleaseLockResult {}

/// Extensible [`SessionsReloadPluginHooksRequest`], including inputs added after it was published.
///
/// Required inputs are [`SessionsReloadPluginHooksOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsReloadPluginHooksOptions {
    #[serde(flatten)]
    legacy: SessionsReloadPluginHooksRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    required_managed_plugin_specs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    strict_managed_policy: Option<bool>,
}

impl SessionsReloadPluginHooksOptions {
    /// Creates options with the required inputs.
    pub fn new(session_id: SessionId) -> Self {
        Self {
            legacy: SessionsReloadPluginHooksRequest {
                session_id,
                defer_repo_hooks: None,
            },
            required_managed_plugin_specs: None,
            strict_managed_policy: None,
        }
    }

    /// When true, skip repo-level hooks. Use before folder trust is confirmed; loadDeferredRepoHooks loads them post-trust.
    pub fn defer_repo_hooks(mut self, value: bool) -> Self {
        self.legacy.defer_repo_hooks = Some(value);
        self
    }

    /// Managed plugin specifications whose hooks must load before queue release.
    pub fn required_managed_plugin_specs(mut self, value: Vec<String>) -> Self {
        self.required_managed_plugin_specs = Some(value);
        self
    }

    /// Whether hook reload failures must retain the managed-policy queue pause.
    pub fn strict_managed_policy(mut self, value: bool) -> Self {
        self.strict_managed_policy = Some(value);
        self
    }
}

/// Reload all hooks (user, plugin, optionally repo) and apply them to the active session. Call after installing or removing plugins so their hooks take effect immediately. No-op when no active session matches the given sessionId.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsReloadPluginHooksResult {}

/// Extensible [`SessionsSaveRequest`], including inputs added after it was published.
///
/// Required inputs are [`SessionsSaveOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsSaveOptions {
    #[serde(flatten)]
    legacy: SessionsSaveRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    force: Option<bool>,
}

impl SessionsSaveOptions {
    /// Creates options with the required inputs.
    pub fn new(session_id: SessionId) -> Self {
        Self {
            legacy: SessionsSaveRequest { session_id },
            force: None,
        }
    }

    /// Persist an unnamed session even before its first prompt. Omitted or null defaults to false.
    pub fn force(mut self, value: bool) -> Self {
        self.force = Some(value);
        self
    }
}

/// Flush a session's pending events to disk. No-op when no writer exists for the session (e.g., already closed).
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsSaveResult {}

/// Replace the manager-wide additional plugins. New session creations and subsequent hook reloads see the new set; already-running sessions keep their existing hook installation until the next reload.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsSetAdditionalPluginsResult {}

/// The merge completed. The record carries the supplied workspace-schema fields, but a stored `fork_count` stays.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsUpdateWorkspaceFieldsResult {}

/// Model tuning and provider catalog.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUpdateInferenceOptions {
    /// Per-property model capability overrides for the selected model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ModelCapabilitiesOverride>,
    /// Context tier for models with tiered pricing. The session uses this to derive effective `modelCapabilitiesOverrides` so compaction, truncation, token display, and request limits honor the selected tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_tier: Option<OptionsUpdateContextTier>,
    /// Connection used for unqualified selections. Omission preserves routing;
    /// null clears it. Requires effective CAPI disablement.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "SessionUpdateInferenceOptions::deserialize_default_provider"
    )]
    pub default_provider: Option<Option<String>>,
    /// Whether to surface reasoning-summary events from the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_reasoning_summaries: Option<bool>,
    /// Reasoning effort for the selected model. CAPI values are model-defined and validated against the selected model; BYOK providers may define additional values. When omitted, no effort override is applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Reasoning summary mode for supported model clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_summary: Option<OptionsUpdateReasoningSummary>,
    /// Service tier preference for model requests. Pass `{ tier: "default" }` to turn flex processing off.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<ServiceTierOptions>,
    /// Output verbosity level for supported models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<Verbosity>,
}

impl SessionUpdateInferenceOptions {
    fn deserialize_default_provider<'de, D>(
        deserializer: D,
    ) -> Result<Option<Option<String>>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer).map(Some)
    }
}

/// One terminal classification of a worker-local unit, including categorical output and actual judge configuration when available.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskAnalyticsTrajectoryClassification {
    /// Source event opening this unit, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_event_id: Option<String>,
    /// Cached input tokens, when reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_input_tokens: Option<f64>,
    /// Registered classifier name.
    pub classifier: String,
    /// Classifier prompt/schema fingerprint; not a complete runtime/configuration identity.
    pub classifier_version: i64,
    /// Why the unit closed; EOF is not reported as a successful completed turn.
    pub close_reason: String,
    /// Stable failure/decline kind, never a raw error or judge response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<String>,
    /// First member-turn ordinal for task/session units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_member_ordinal: Option<i64>,
    /// HTTP failure status from inference, when available. Not inferred from message text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<i64>,
    /// Consumed input tokens, when reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<f64>,
    /// Interaction ID used for this row's judge call. New attempts never reuse archived IDs; preserved outcomes keep their original value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_id: Option<String>,
    /// Unrestricted categorical labels, empty when classification did not succeed.
    pub labels: HashMap<String, String>,
    /// Last member-turn ordinal for task/session units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_member_ordinal: Option<i64>,
    /// Unrestricted numerical verdict measurements, such as confidence.
    pub metrics: HashMap<String, f64>,
    /// Resolved judge model when available, including failed inference calls; absent when model resolution did not complete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Why the canonical classifier model policy selected this judge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_selection_reason: Option<String>,
    /// One-based unit ordinal within its scope and this analysis request.
    pub ordinal: i64,
    /// Consumed output tokens, when reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<f64>,
    /// Actual judge reasoning effort, when reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Whether a failed inference may be retried. Absent for failures without an HTTP response. Does not initiate an automatic retry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
    /// Server-requested minimum delay in seconds before retry, including multi-hour delays. Absent for missing or malformed Retry-After headers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<f64>,
    /// Unit scope: prompt, turn, task, or session.
    pub scope: String,
    /// Terminal status: success, declined, abandoned, or failed.
    pub status: String,
    /// Revision of this classifier's closed vocabulary, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxonomy_version: Option<i64>,
    /// Whether retention caps truncated the unit's text.
    pub text_truncated: bool,
    /// Analysis-local unit identity. Session snapshots can share an identity.
    pub unit_id: String,
    /// Number of unit boundaries inferred without a successful segmentation judgment.
    pub unresolved_boundaries: i64,
}

/// Tracked client-owned task metadata.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskClientInfo {
    /// ISO 8601 timestamp when the current active segment started
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_started_at: Option<String>,
    /// Accumulated active execution time in milliseconds
    pub active_time_ms: i64,
    /// Whether the currently bound owner can receive a cancellation request
    pub can_cancel: bool,
    /// Human-readable reason for terminal cancellation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation_reason: Option<String>,
    /// Owner-scoped registration and reclaim key
    pub client_task_id: String,
    /// ISO 8601 timestamp when the task reached a terminal status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Task description
    pub description: String,
    /// Optional task display name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Human-readable terminal failure message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Optional owner-supplied terminal failure code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// Execution mode, which is always background for client-owned tasks
    pub execution_mode: TaskClientExecutionMode,
    /// Canonical runtime-generated task identifier
    pub id: String,
    /// ISO 8601 timestamp when the connected owner entered idle status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_since: Option<String>,
    /// ISO 8601 timestamp of the most recent orphan transition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orphaned_at: Option<String>,
    /// Public attribution and presence for the task owner
    pub owner: TaskClientOwner,
    /// ISO 8601 timestamp of the most recent successful reclaim
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reclaimed_at: Option<String>,
    /// Opaque successful terminal result supplied by the task owner
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    /// Sequence number of the latest accepted owner update
    pub sequence: i64,
    /// ISO 8601 timestamp when the task started
    pub started_at: String,
    /// Client task lifecycle status
    pub status: TaskClientStatus,
    /// Task kind
    #[serde(deserialize_with = "TaskClientInfo::deserialize_type")]
    pub r#type: TaskClientType,
    /// ISO 8601 timestamp of the latest accepted lifecycle change
    pub updated_at: String,
}

impl TaskClientInfo {
    fn deserialize_type<'de, D>(deserializer: D) -> Result<TaskClientType, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "client" {
            return Err(serde::de::Error::unknown_variant(&value, &["client"]));
        }
        <TaskClientType>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(value))
    }
}

/// Generic progress for a client-owned task.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskClientProgress {
    /// Most recent nonempty progress message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message: Option<String>,
    /// Current completion percentage from zero through one hundred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
    /// Current owner-defined progress phase
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    /// Recent server-timestamped progress messages
    pub recent_activity: Vec<TaskProgressLine>,
    /// Sequence number of the latest accepted owner update
    pub sequence: i64,
    /// Current client task lifecycle status
    pub status: TaskClientStatus,
    /// Progress kind
    #[serde(deserialize_with = "TaskClientProgress::deserialize_type")]
    pub r#type: TaskClientType,
    /// ISO 8601 timestamp of the latest accepted lifecycle change
    pub updated_at: String,
}

impl TaskClientProgress {
    fn deserialize_type<'de, D>(deserializer: D) -> Result<TaskClientType, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "client" {
            return Err(serde::de::Error::unknown_variant(&value, &["client"]));
        }
        <TaskClientType>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(value))
    }
}

/// Refresh metadata for any detached background shells the runtime knows about. Use after a long pause to pick up exit/output state for shells running outside the agent loop.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TasksRefreshResult {}

/// Registers or reclaims a client-owned task.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TasksRegisterRequest {
    /// Whether the owner supports runtime cancellation requests
    pub cancellable: bool,
    /// Owner-scoped idempotency key used for registration and reclaim
    pub client_task_id: String,
    /// Human-readable description of the external work
    pub description: String,
    /// Optional short display name for the external work
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Expected current sequence for idempotent registration or orphan reclaim
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_sequence: Option<i64>,
    /// Task kind
    #[serde(deserialize_with = "TasksRegisterRequest::deserialize_type")]
    pub r#type: TaskClientType,
}

impl TasksRegisterRequest {
    fn deserialize_type<'de, D>(deserializer: D) -> Result<TaskClientType, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "client" {
            return Err(serde::de::Error::unknown_variant(&value, &["client"]));
        }
        <TaskClientType>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(value))
    }
}

/// Updates a client-owned task.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TasksUpdateRequest {
    /// Canonical runtime-generated task identifier
    pub id: String,
    /// Owner update sequence to apply
    pub sequence: i64,
    /// Progress or terminal update payload
    pub update: TaskClientUpdate,
}

/// Wait until all in-flight background tasks (agents + shells) and any follow-up turns scheduled by their completions have settled. Returns when the runtime is fully drained or after an internal timeout (default 10 minutes; configurable via COPILOT_TASK_WAIT_TIMEOUT_SECONDS).
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TasksWaitForPendingResult {}

/// Expanded canonical result returned by a session tool.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResultExpanded {
    /// Base64-encoded binary results returned to the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_results_for_llm: Option<Vec<ExternalToolTextResultForLlmBinaryResultsForLlm>>,
    /// Sources returned by the tool that the model may cite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citable_sources: Option<Vec<serde_json::Value>>,
    /// Structured content blocks returned to the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contents: Option<Vec<serde_json::Value>>,
    /// Error message for an unsuccessful execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Metadata propagated with the tool result, including information-flow labels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_meta: Option<HashMap<String, serde_json::Value>>,
    /// Messages to inject after the tool result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_messages: Option<Vec<ToolResultNewMessage>>,
    /// Whether post-tool-use failure hooks have already processed this result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_tool_use_failure_hooks_processed: Option<bool>,
    /// Execution outcome classification.
    pub result_type: ToolResultType,
    /// Sensitivity label of the result content, shown to the user and never sent to the model.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensitivity_label: Option<SensitivityLabel>,
    /// Detailed log content available for session display.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_log: Option<String>,
    /// Skill invocation metadata produced by the tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill_invocation: Option<serde_json::Value>,
    /// Whether large-output post-processing should be skipped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_large_output_processing: Option<bool>,
    /// Structured result content in addition to the model-facing text.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, deserialize_with = "crate::jsonrpc::present_json_field")]
    pub structured_content: Option<serde_json::Value>,
    /// Completion-review decision produced by the task-completion tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_completion_decision: Option<TaskCompletionDecision>,
    /// Text result returned to the model.
    pub text_result_for_llm: String,
    /// Deferred tool names made available by this result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_references: Option<Vec<String>>,
    /// Tool-specific telemetry payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_telemetry: Option<serde_json::Value>,
    /// Optional UI resource produced by the tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_resource: Option<serde_json::Value>,
}

/// Resolve, build, and validate the runtime tool list for this session. Subagent sessions and consumer flows that need an initialized tool set before `send` invoke this. Default base-class implementation is a no-op for sessions that don't support tool validation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsInitializeAndValidateResult {}

/// No parameters; returns the external tool calls of the session and its sub-agents that are still waiting for a result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsListPendingRequestsRequest {}

/// Empty result after replacing the calling connection's externally implemented tools.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsSetResult {}

/// Empty result after applying subagent settings
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsUpdateSubagentSettingsResult {}

/// Captured host inputs for resolving a session's selected model.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionModelResolveSelectionParams {
    /// Explicit command-line selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_model: Option<String>,
    /// The captured catalog, or absent when no catalog was loaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<ModelResolveSelectionCatalogEntry>>,
    /// The calling host's provider context identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_context_id: Option<String>,
    /// The calling host's staff status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_staff: Option<bool>,
    /// Whether Auto is available.
    pub auto_available: bool,
    /// The model selection captured before resolution.
    pub current: ModelResolveSelectionCurrent,
    /// The effective user settings snapshot.
    pub settings: ModelResolveSelectionSettings,
    /// Whether the GPT default experiment is enabled.
    pub gpt_default_enabled: bool,
    /// The session model experiment assignment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_model_override: Option<String>,
    /// Provider model IDs in discovery order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_discovered_model_ids: Option<Vec<String>>,
    /// Composed startup mode for a fresh session with a managed model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_model_default_mode: Option<String>,
    /// The calling host's model environment snapshot.
    pub environment: ModelResolveSelectionEnvironment,
}

/// Acknowledges completion of the scoped plugin MCP server stop.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMcpStopPluginServersResult {}

/// Full host-driven authentication for an arbitrary, possibly unsaved, MCP URL.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionMcpOauthAuthenticateParams {
    /// Correlation identity reserved through prepareFlow.
    pub flow_id: String,
    /// MCP endpoint, without a requirement for saved configuration.
    pub server_url: String,
    /// Use environment session claims for a hostless compatibility call, while retaining this requester's egress authority.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sessionless: Option<bool>,
    /// Credential owner. Omission uses the authoritative session store.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<McpOauthFlowStore>,
    /// Proxy fallback when the session has not published an egress entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_proxy: Option<String>,
    /// Static OAuth client settings for this attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_client_config: Option<McpOauthFlowStaticClientConfig>,
    /// Space-delimited OAuth scopes configured for the server, used when the server challenge omits scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configured_scope: Option<String>,
    /// Bypass cached grants for explicit account selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_reauth: Option<bool>,
    /// Fail with browser_required when silent authentication cannot complete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browserless: Option<bool>,
    /// Start device authorization instead of a browser flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_device_code: Option<bool>,
    /// Let the host present the authorization URL without a runtime browser launch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_browser_open: Option<bool>,
    /// Authorization timeout in milliseconds. Defaults to five minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_timeout_ms: Option<i64>,
    /// Override the device authorization poll interval in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_code_poll_interval_ms: Option<i64>,
    /// Delay before the runtime offers device authorization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_code_offer_timeout_ms: Option<i64>,
    /// Display name for new dynamic client registrations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Client metadata document URL. Omission uses the session identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id_metadata_url: Option<String>,
    /// Text displayed after a successful loopback callback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_success_message: Option<String>,
    /// Fixed callback port. A busy port fails without fallback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_port: Option<i64>,
    /// Custom callback path for the OAuth loopback redirect URI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_path: Option<String>,
    /// Reject the cached access token but permit a refresh grant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_cached_access_token: Option<bool>,
    /// Preserve previously granted scopes during additional consent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_existing_token_scopes: Option<bool>,
    /// Preserve replacement policy when another pending flow owns consent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preserve_pending_flow_replacement_flags: Option<bool>,
    /// Challenge captured by the host, including an empty challenge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub www_authenticate_params: Option<McpOauthWWWAuthenticateParams>,
    /// Raw protected-resource metadata already fetched by the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_metadata: Option<String>,
    /// Configured MCP server name, shown in the account broker's sign-in window title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
}

/// Persist a steerability change as a `session.remote_steerable_changed` event. Used by the host (CLI / SDK consumer) when it has just finished enabling or disabling steering on a remote exporter that the runtime does not directly own.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRemoteNotifySteerableChangedResult {}

/// Extensible [`SessionSandboxResetSessionChoicesParams`], including inputs added after it was published.
///
/// Required inputs are [`SessionSandboxResetSessionChoicesOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSandboxResetSessionChoicesOptions {
    #[serde(flatten)]
    legacy: SessionSandboxResetSessionChoicesParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_choice: Option<SandboxSessionChoice>,
}

impl SessionSandboxResetSessionChoicesOptions {
    /// Creates options with the required inputs.
    pub fn new(config: serde_json::Value, config_source: SandboxConfigSource) -> Self {
        Self {
            legacy: SessionSandboxResetSessionChoicesParams {
                config,
                config_source,
            },
            expected_choice: None,
        }
    }

    /// Reset only while this owner and explicit choice still match. A mismatch leaves the session unchanged.
    pub fn expected_choice(mut self, value: SandboxSessionChoice) -> Self {
        self.expected_choice = Some(value);
        self
    }
}

/// Request for an admitted host to use its original remote sandbox owner.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionSandboxInvokeOwnedParams {
    /// Transport selector; runtime authority and bindings still govern access.
    pub owner: SandboxTransportOwner,
    /// Typed operation and its existing request parameters.
    pub operation: serde_json::Value,
}

/// Acknowledgement that a workflow request was accepted.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionWorkflowLogResult {}

/// Acknowledgement that a workflow request was accepted.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionWorkflowJournalPutResult {}

/// Evaluation inputs for the bound session's feature service, not authentication claims.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFeatureFlagsConfigureParams {
    /// Static staff availability; this does not establish staff authentication.
    pub is_staff: bool,
    /// GitHub staff population, when the host recorded split populations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_staff_github: Option<bool>,
    /// Microsoft staff population, when the host recorded split populations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_staff_microsoft: Option<bool>,
    /// Whether experimental features are enabled.
    pub is_experimental: bool,
    /// Static team availability; this does not select the authenticated account.
    pub is_team: bool,
    /// The retained user-settings snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
    /// Explicit static overrides, after environment and user settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flag_overrides: Option<HashMap<String, bool>>,
    /// Constructor scalar seed; omission retains the existing constructor snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_session_flags: Option<HashMap<String, bool>>,
    /// Explicit experiment overrides, after delivered assignments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp_flag_overrides: Option<HashMap<String, serde_json::Value>>,
    /// Host environment snapshot; omit to use the live process environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<HashMap<String, String>>,
    /// Install the existing online assignment source unless assignments are explicit.
    pub online: bool,
    /// Explicit assignment replacement or clear; omission retains current assignments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignments: Option<FeatureFlagAssignmentsUpdate>,
    /// Whether online segmentation withholds audience populations.
    pub streamer_mode: bool,
    /// Installation first-launch time in Unix milliseconds, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_launch_at_millis: Option<f64>,
}

/// Refresh metadata for any detached background shells the runtime knows about. Use after a long pause to pick up exit/output state for shells running outside the agent loop.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTasksRefreshResult {}

/// Wait until all in-flight background tasks (agents + shells) and any follow-up turns scheduled by their completions have settled. Returns when the runtime is fully drained or after an internal timeout (default 10 minutes; configurable via COPILOT_TASK_WAIT_TIMEOUT_SECONDS).
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTasksWaitForPendingResult {}

/// Resolve, build, and validate the runtime tool list for this session. Subagent sessions and consumer flows that need an initialized tool set before `send` invoke this. Default base-class implementation is a no-op for sessions that don't support tool validation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionToolsInitializeAndValidateResult {}

/// Empty result after replacing the calling connection's externally implemented tools.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionToolsSetResult {}

/// Empty result after applying subagent settings
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionToolsUpdateSubagentSettingsResult {}

/// Per-source token attribution snapshot for the current context window. The heaviest individual messages are available separately via `metadata.getContextHeaviestMessages`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMetadataGetContextAttributionResultContextAttribution {
    /// Output reservation overlapping the displayed prompt allowance plus the tokens past the effective input budget's buffer-exhaustion blocking threshold. Mirrors `SessionContextInfo.bufferTokens`.
    pub buffer_tokens: i64,
    /// The six normalized `/context` header buckets, computed from the same tokenization as `entries` so the two never disagree. Convenience rollups: `freeSpace` and `buffer` describe window capacity rather than occupied context, so the values do not sum to `totalTokens`.
    pub categories: SessionMetadataGetContextAttributionResultContextAttributionCategories,
    /// Successful compaction history for the session.
    pub compactions: SessionMetadataGetContextAttributionResultContextAttributionCompactions,
    /// Token count at which background compaction starts. Mirrors `SessionContextInfo.compactionThreshold`.
    pub compaction_threshold: i64,
    /// Flat list of per-source attribution entries. Group by `kind` and render unrecognized kinds generically. Nesting and rollups are expressed via `parentId`.
    pub entries: Vec<SessionMetadataGetContextAttributionResultContextAttributionEntriesItem>,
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
pub struct SessionMetadataRecordContextChangeResult {}

/// Original-host request for a session-owned IDE bridge.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionMcpSourceIdeClientParams {
    /// The operation to apply to the original host's IDE bridge.
    pub operation: McpIdeClientOperation,
}

/// Current authentication information, or null when no authentication is active.
#[doc = experimental_type_docs!()]
pub type SessionAuthInfoResult = Option<AuthIdentity>;

/// The resolved credential-owner state, or null when no account is available.
#[doc = experimental_type_docs!()]
pub type SessionAuthStateResult = Option<SessionAuthState>;

/// Ordered client metadata outcomes for the requested local sessions.
#[doc = experimental_type_docs!()]
pub type SessionsGetClientMetadataResult = Vec<serde_json::Value>;

#[doc = experimental_type_docs!()]
pub type SessionExtensionsSetManagementToolsEnabledResult = bool;

/// Whether Auto is available in the model picker.
#[doc = experimental_type_docs!()]
pub(crate) type SessionModelIsAutoAvailableForPickerResult = bool;

/// Policy from cached and registered models without a network request.
#[doc = experimental_type_docs!()]
pub type SessionModelGetSelectionPolicyResult = ModelSelectionPolicy;

/// Directory supplied by a host for a repository policy read.
#[doc = experimental_type_docs!()]
pub(crate) type SessionModelGetRepositoryPolicyParams = ModelGetRepositoryPolicyRequest;

/// Repository policy and the runtime's process-wide missing-directory notice.
#[doc = experimental_type_docs!()]
pub(crate) type SessionModelGetRepositoryPolicyResult = ModelGetRepositoryPolicyResult;

/// A standard MCP tool result, or null when the IDE is disconnected.
#[doc = experimental_type_docs!()]
pub type SessionMcpCallToolResult = Option<McpToolResult>;

/// Whether the credential operation succeeded.
#[doc = experimental_type_docs!()]
pub type SessionMcpOauthHasValidTokensResult = bool;

/// Whether the credential operation succeeded.
#[doc = experimental_type_docs!()]
pub type SessionMcpOauthTryRefreshTokensResult = bool;

/// The selected owner's OAuth credential key.
#[doc = experimental_type_docs!()]
pub type SessionMcpOauthStoreKeyResult = String;

/// Standard MCP CallToolResult
#[doc = experimental_type_docs!()]
pub type SessionMcpAppsCallToolResult = HashMap<String, serde_json::Value>;

/// Whether the session permits third-party MCP servers.
#[doc = experimental_type_docs!()]
pub type SessionMcpGetThirdPartyPolicyResult = bool;

/// The number of running background agents (task-registry agents) that were cancelled.
#[doc = experimental_type_docs!()]
pub type SessionCancelAllBackgroundAgentsResult = i64;

/// Current authentication information, or null when no authentication is active.
#[doc = experimental_type_docs!()]
pub(crate) type SessionGitHubAuthGetCurrentAuthInfoResult = Option<AuthIdentity>;

/// Current authentication information, or null when no authentication is active.
#[doc = experimental_type_docs!()]
pub(crate) type SessionGitHubAuthResolveCurrentAuthInfoResult = Option<AuthIdentity>;

/// The resolved credential-owner state, or null when no account is available.
#[doc = experimental_type_docs!()]
pub(crate) type SessionGitHubAuthResolveCurrentStateResult = Option<SessionAuthState>;

/// The resolved credential-owner state, or null when no account is available.
#[doc = experimental_type_docs!()]
pub(crate) type SessionGitHubAuthApplyCurrentStateResult = Option<SessionAuthState>;

/// Authentication accounts available to the internal session host.
#[doc = experimental_type_docs!()]
pub type SessionGitHubAuthGetAllAuthAvailableResult = Vec<SessionAuthStatus>;

/// Whether the requested authentication was logged out.
#[doc = experimental_type_docs!()]
pub type SessionGitHubAuthLogoutUserResult = bool;

/// Whether this call claimed the staff-mode activation notice.
#[doc = experimental_type_docs!()]
pub type SessionGitHubAuthWaitForStaffModeActivationResult = bool;

/// The selected account, or null when none is active.
#[doc = experimental_type_docs!()]
pub type SessionAccountGetActiveResult = Option<Account>;

/// Validation errors from the most recent authentication attempt.
#[doc = experimental_type_docs!()]
pub type SessionAccountLastErrorsResult = Vec<AuthValidationError>;

/// Session account selection, or null.
#[doc = experimental_type_docs!()]
pub type SessionConnectorsGetAccountResult = Option<ConnectorSessionAccount>;

/// The resolved credential-owner state, or null when no account is available.
#[doc = experimental_type_docs!()]
pub(crate) type SessionConnectorsGitHubCliAuthorizationAbandonResult = Option<SessionAuthState>;

/// Current retained policy event payload, or null before policy resolution.
#[doc = experimental_type_docs!()]
pub type SessionManagedSettingsGetCurrentSnapshotResult = Option<ManagedSettingsResolvedData>;

/// True when the session's current managed policy requires review.
#[doc = experimental_type_docs!()]
pub type SessionPermissionsManagedReviewRequiredResult = bool;

/// Whether permission prompts must produce session events.
#[doc = experimental_type_docs!()]
pub type SessionPermissionsGetRequiredResult = bool;

/// A rendered prompt for one runtime-owned permission request.
#[doc = experimental_type_docs!()]
pub type SessionPermissionsNotifyPendingPromptShownParams =
    PermissionPendingPromptShownNotification;

/// Indicates whether the operation succeeded.
#[doc = experimental_type_docs!()]
pub type SessionPermissionsNotifyPendingPromptShownResult = PermissionsNotifyPromptShownResult;

/// True when an approval saved for the session's location approves sampling from the server.
#[doc = experimental_type_docs!()]
pub type SessionPermissionsLocationsCheckSamplingApprovalResult = bool;

/// Client-owned, case-sensitive string metadata persisted with a local session. Clients should namespace keys by owner. Keys must be non-empty and at most 256 UTF-8 bytes; keys under `copilot/` and `github/` are reserved. Values may contain at most 16 KiB of UTF-8 data. A bag may contain at most 128 entries and its serialized sidecar may contain at most 64 KiB. The runtime stores but never interprets these values.
#[doc = experimental_type_docs!()]
pub type SessionMetadataGetClientMetadataResult = HashMap<String, String>;

/// Client-owned, case-sensitive string metadata persisted with a local session. Clients should namespace keys by owner. Keys must be non-empty and at most 256 UTF-8 bytes; keys under `copilot/` and `github/` are reserved. Values may contain at most 16 KiB of UTF-8 data. A bag may contain at most 128 entries and its serialized sidecar may contain at most 64 KiB. The runtime stores but never interprets these values.
#[doc = experimental_type_docs!()]
pub type SessionMetadataUpdateClientMetadataResult = HashMap<String, String>;

/// Describes a filesystem error.
#[doc = experimental_type_docs!()]
pub type SessionFsWriteFileResult = Option<SessionFsError>;

/// Describes a filesystem error.
#[doc = experimental_type_docs!()]
pub type SessionFsWriteFileBytesResult = Option<SessionFsError>;

/// Describes a filesystem error.
#[doc = experimental_type_docs!()]
pub type SessionFsAppendFileResult = Option<SessionFsError>;

/// Describes a filesystem error.
#[doc = experimental_type_docs!()]
pub type SessionFsMkdirResult = Option<SessionFsError>;

/// Describes a filesystem error.
#[doc = experimental_type_docs!()]
pub type SessionFsRmResult = Option<SessionFsError>;

/// Describes a filesystem error.
#[doc = experimental_type_docs!()]
pub type SessionFsRenameResult = Option<SessionFsError>;

constant_enum! {
    /// Provider-owned account authentication.
    pub enum AccountAuthInfoType { Account => "account" }

    /// API-key authentication for non-GitHub LLM providers (e.g. when running BYOM-style).
    pub enum ApiKeyAuthInfoType { ApiKey => "api-key" }

    /// Authentication host. HMAC auth always targets the public GitHub host.
    pub enum HMACAuthInfoHost { HttpsGitHubCom => "https://github.com" }

    /// HMAC-based authentication used by GitHub-internal services.
    pub enum HMACAuthInfoType { Hmac => "hmac" }

    /// Personal access token (PAT) or server-to-server token sourced from an environment variable.
    pub enum EnvAuthInfoType { Env => "env" }

    /// SDK-side token authentication; the host configured the token directly via the SDK.
    pub enum TokenAuthInfoType { Token => "token" }

    /// SDK callback-backed GitHub token authentication.
    pub enum TokenProviderAuthInfoType { TokenProvider => "token-provider" }

    /// Authentication host (always the public GitHub host).
    pub enum CopilotApiTokenAuthInfoHost { HttpsGitHubCom => "https://github.com" }

    /// Direct Copilot API authentication via the `GITHUB_COPILOT_API_TOKEN` + `COPILOT_API_URL` environment-variable pair. The token itself is read from the environment by the runtime, not carried in this struct.
    pub enum CopilotApiTokenAuthInfoType { CopilotApiToken => "copilot-api-token" }

    /// OAuth user authentication. The token itself is held in the runtime's secret token store (keyed by host+login) and is NOT carried in this struct.
    pub enum UserAuthInfoType { User => "user" }

    /// Authentication via the `gh` CLI's saved credentials.
    pub enum GhCliAuthInfoType { GhCli => "gh-cli" }

    /// Authority grant effect kind discriminator.
    pub enum GrantEffectAllowKind { Allow => "allow" }

    /// Authority grant effect kind discriminator.
    pub enum GrantEffectAttestKind { Attest => "attest" }

    /// Exact scalar argument value type discriminator.
    pub enum ExactArgValueStringKind { String => "string" }

    /// Exact scalar argument value type discriminator.
    pub enum ExactArgValueBoolKind { Bool => "bool" }

    /// Exact scalar argument value type discriminator.
    pub enum ExactArgValueIntegerKind { Integer => "integer" }

    /// Authority grant matcher kind discriminator.
    pub enum GrantMatcherToolArgsKind { ToolArgs => "tool_args" }

    /// Authority grant matcher kind discriminator.
    pub enum GrantMatcherBoundTargetKind { BoundTarget => "bound_target" }

    /// Authority grant matcher kind discriminator.
    pub enum GrantMatcherResourceHandleKind { ResourceHandle => "resource_handle" }

    /// Authority grant matcher kind discriminator.
    pub enum GrantMatcherOpenCanvasKind { OpenCanvas => "open_canvas" }

    /// Authority grant matcher kind discriminator.
    pub enum GrantMatcherShellProgramsKind { ShellPrograms => "shell_programs" }

    /// Approve this single request only
    pub enum PermissionDecisionApproveOnceKind { ApproveOnce => "approve-once" }

    /// Approval scoped to specific command identifiers.
    pub enum PermissionDecisionApproveForSessionApprovalCommandsKind { Commands => "commands" }

    /// Approval covering read-only filesystem operations.
    pub enum PermissionDecisionApproveForSessionApprovalReadKind { Read => "read" }

    /// Approval covering filesystem write operations.
    pub enum PermissionDecisionApproveForSessionApprovalWriteKind { Write => "write" }

    /// Approval covering an MCP tool.
    pub enum PermissionDecisionApproveForSessionApprovalMcpKind { Mcp => "mcp" }

    /// Approval covering MCP sampling requests for a server.
    pub enum PermissionDecisionApproveForSessionApprovalMcpSamplingKind { McpSampling => "mcp-sampling" }

    /// Approval covering writes to long-term memory.
    pub enum PermissionDecisionApproveForSessionApprovalMemoryKind { Memory => "memory" }

    /// Approval covering a custom tool.
    pub enum PermissionDecisionApproveForSessionApprovalCustomToolKind { CustomTool => "custom-tool" }

    /// Approval covering extension lifecycle operations such as enable, disable, or reload.
    pub enum PermissionDecisionApproveForSessionApprovalExtensionManagementKind { ExtensionManagement => "extension-management" }

    /// Approval covering workflow operations.
    pub enum PermissionDecisionApproveForSessionApprovalWorkflowKind { Workflow => "workflow" }

    /// Extension launch approval kind
    pub enum PermissionDecisionApproveForSessionApprovalExtensionLaunchKind { ExtensionLaunch => "extension-launch" }

    /// Approval covering an extension's request to read sensitive environment variables.
    pub enum PermissionDecisionApproveForSessionApprovalExtensionEnvAccessKind { ExtensionEnvAccess => "extension-env-access" }

    /// Approve and remember for the rest of the session
    pub enum PermissionDecisionApproveForSessionKind { ApproveForSession => "approve-for-session" }

    /// Approve read-only file-tool directory access for this session
    pub enum PermissionDecisionApproveReadOnlyForSessionKind { ApproveReadOnlyForSession => "approve-read-only-for-session" }

    /// Approval scoped to specific command identifiers.
    pub enum PermissionDecisionApproveForLocationApprovalCommandsKind { Commands => "commands" }

    /// Approval covering read-only filesystem operations.
    pub enum PermissionDecisionApproveForLocationApprovalReadKind { Read => "read" }

    /// Approval covering filesystem write operations.
    pub enum PermissionDecisionApproveForLocationApprovalWriteKind { Write => "write" }

    /// Approval covering an MCP tool.
    pub enum PermissionDecisionApproveForLocationApprovalMcpKind { Mcp => "mcp" }

    /// Approval covering MCP sampling requests for a server.
    pub enum PermissionDecisionApproveForLocationApprovalMcpSamplingKind { McpSampling => "mcp-sampling" }

    /// Approval covering writes to long-term memory.
    pub enum PermissionDecisionApproveForLocationApprovalMemoryKind { Memory => "memory" }

    /// Approval covering a custom tool.
    pub enum PermissionDecisionApproveForLocationApprovalCustomToolKind { CustomTool => "custom-tool" }

    /// Approval covering extension lifecycle operations such as enable, disable, or reload.
    pub enum PermissionDecisionApproveForLocationApprovalExtensionManagementKind { ExtensionManagement => "extension-management" }

    /// Approval covering workflow operations.
    pub enum PermissionDecisionApproveForLocationApprovalWorkflowKind { Workflow => "workflow" }

    /// Extension launch approval kind
    pub enum PermissionDecisionApproveForLocationApprovalExtensionLaunchKind { ExtensionLaunch => "extension-launch" }

    /// Approval covering an extension's request to read sensitive environment variables.
    pub enum PermissionDecisionApproveForLocationApprovalExtensionEnvAccessKind { ExtensionEnvAccess => "extension-env-access" }

    /// Approve and persist for this project location
    pub enum PermissionDecisionApproveForLocationKind { ApproveForLocation => "approve-for-location" }

    /// Approve and persist across sessions (URL prompts only)
    pub enum PermissionDecisionApprovePermanentlyKind { ApprovePermanently => "approve-permanently" }

    /// Reject the request
    pub enum PermissionDecisionRejectKind { Reject => "reject" }

    /// No user is available to confirm the request
    pub enum PermissionDecisionUserNotAvailableKind { UserNotAvailable => "user-not-available" }

    /// The permission request was approved
    pub enum PermissionDecisionApprovedKind { Approved => "approved" }

    /// Approved and remembered for the rest of the session
    pub enum PermissionDecisionApprovedForSessionKind { ApprovedForSession => "approved-for-session" }

    /// Approved and persisted for this project location
    pub enum PermissionDecisionApprovedForLocationKind { ApprovedForLocation => "approved-for-location" }

    /// The permission request was cancelled before a response was used
    pub enum PermissionDecisionCancelledKind { Cancelled => "cancelled" }

    /// Denied because approval rules explicitly blocked it
    pub enum PermissionDecisionDeniedByRulesKind { DeniedByRules => "denied-by-rules" }

    /// Denied because no approval rule matched and user confirmation was unavailable
    pub enum PermissionDecisionDeniedNoApprovalRuleAndCouldNotRequestFromUserKind { DeniedNoApprovalRuleAndCouldNotRequestFromUser => "denied-no-approval-rule-and-could-not-request-from-user" }

    /// Denied by the user during an interactive prompt
    pub enum PermissionDecisionDeniedInteractivelyByUserKind { DeniedInteractivelyByUser => "denied-interactively-by-user" }

    /// Denied by the organization's content exclusion policy
    pub enum PermissionDecisionDeniedByContentExclusionPolicyKind { DeniedByContentExclusionPolicy => "denied-by-content-exclusion-policy" }

    /// Denied by a permission request hook registered by an extension or plugin
    pub enum PermissionDecisionDeniedByPermissionRequestHookKind { DeniedByPermissionRequestHook => "denied-by-permission-request-hook" }

    /// Approval covering an extension's request to access a permission-gated capability.
    pub(crate) enum PermissionDecisionApproveForLocationApprovalExtensionPermissionAccessKind { ExtensionPermissionAccess => "extension-permission-access" }

    /// Approval covering an extension's request to access a permission-gated capability.
    pub(crate) enum PermissionDecisionApproveForSessionApprovalExtensionPermissionAccessKind { ExtensionPermissionAccess => "extension-permission-access" }

    /// Approval scoped to specific command identifiers.
    pub enum PermissionsLocationsAddToolApprovalDetailsCommandsKind { Commands => "commands" }

    /// Approval covering read-only filesystem operations.
    pub enum PermissionsLocationsAddToolApprovalDetailsReadKind { Read => "read" }

    /// Approval covering filesystem write operations.
    pub enum PermissionsLocationsAddToolApprovalDetailsWriteKind { Write => "write" }

    /// Approval covering an MCP tool.
    pub enum PermissionsLocationsAddToolApprovalDetailsMcpKind { Mcp => "mcp" }

    /// Approval covering MCP sampling requests for a server.
    pub enum PermissionsLocationsAddToolApprovalDetailsMcpSamplingKind { McpSampling => "mcp-sampling" }

    /// Approval covering writes to long-term memory.
    pub enum PermissionsLocationsAddToolApprovalDetailsMemoryKind { Memory => "memory" }

    /// Approval covering a custom tool.
    pub enum PermissionsLocationsAddToolApprovalDetailsCustomToolKind { CustomTool => "custom-tool" }

    /// Approval covering extension lifecycle operations such as enable, disable, or reload.
    pub enum PermissionsLocationsAddToolApprovalDetailsExtensionManagementKind { ExtensionManagement => "extension-management" }

    /// Approval covering workflow operations.
    pub enum PermissionsLocationsAddToolApprovalDetailsWorkflowKind { Workflow => "workflow" }

    /// Extension launch approval kind
    pub enum PermissionsLocationsAddToolApprovalDetailsExtensionLaunchKind { ExtensionLaunch => "extension-launch" }

    /// Approval covering an extension's request to read sensitive environment variables.
    pub enum PermissionsLocationsAddToolApprovalDetailsExtensionEnvAccessKind { ExtensionEnvAccess => "extension-env-access" }

    /// Approval covering an extension's request to access a permission-gated capability.
    pub(crate) enum PermissionsLocationsAddToolApprovalDetailsExtensionPermissionAccessKind { ExtensionPermissionAccess => "extension-permission-access" }

    /// Copilot user lookup outcome.
    pub enum SessionGitHubAuthRefreshCopilotUserResultRefreshedStatus { Refreshed => "refreshed" }

    /// Copilot user lookup outcome.
    pub enum SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequiredStatus { AuthenticationRequired => "authentication-required" }

    /// Copilot user lookup outcome.
    pub enum SessionGitHubAuthRefreshCopilotUserResultUnavailableStatus { Unavailable => "unavailable" }

    /// Constant value. Always "github".
    pub enum SessionInstalledPluginSourceGitHubSource { GitHub => "github" }

    /// Constant value. Always "local".
    pub enum SessionInstalledPluginSourceLocalSource { Local => "local" }

    /// Constant value. Always "url".
    pub enum SessionInstalledPluginSourceUrlSource { Url => "url" }

    /// Prediction result variant discriminator.
    pub enum SessionLimitPredictionResultAvailableKind { Available => "available" }

    /// Prediction result variant discriminator.
    pub enum SessionLimitPredictionResultUnavailableKind { Unavailable => "unavailable" }

    /// Create a new local session.
    pub enum SessionsOpenCreateKind { Create => "create" }

    /// Resume a specific local session by ID or prefix.
    pub enum SessionsOpenResumeKind { Resume => "resume" }

    /// Resume the most relevant existing local session.
    pub enum SessionsOpenResumeLastKind { ResumeLast => "resumeLast" }

    /// Attach to an already-active in-process session by ID. Unlike `resume`, this does NOT re-load from disk; the session must already be loaded by an earlier `create`/`resume` call. Returns `status: 'not_found'` when no active session matches the id. Useful for in-process consumers that need a fresh API handle to a session opened elsewhere (e.g., a peer foreground-session switch).
    pub enum SessionsOpenAttachKind { Attach => "attach" }

    /// Connect to a live remote session.
    pub enum SessionsOpenRemoteKind { Remote => "remote" }

    /// Create a new cloud (coding-agent) session.
    pub enum SessionsOpenCloudKind { Cloud => "cloud" }

    /// Fetch a remote session and hand it off to a new local session.
    pub enum SessionsOpenHandoffKind { Handoff => "handoff" }

    /// Marketplace source discriminator. Currently only github is supported.
    pub enum TeamPluginMarketplaceSourceSource { GitHub => "github" }

    /// SDK-side token authentication; the host configured the token directly via the SDK.
    pub enum SettableTokenAuthInfoType { Token => "token" }

    /// Task kind
    pub enum TaskAgentInfoType { Agent => "agent" }

    /// Progress kind
    pub enum TaskAgentProgressType { Agent => "agent" }

    /// Client task update variant discriminator.
    pub enum TaskClientUpdateProgressKind { Progress => "progress" }

    /// Client task update variant discriminator.
    pub enum TaskClientUpdateCompletedKind { Completed => "completed" }

    /// Client task update variant discriminator.
    pub enum TaskClientUpdateFailedKind { Failed => "failed" }

    /// Client task update variant discriminator.
    pub enum TaskClientUpdateCancelledKind { Cancelled => "cancelled" }

    /// Task kind
    pub enum TaskShellInfoType { Shell => "shell" }

    /// Progress kind
    pub enum TaskShellProgressType { Shell => "shell" }

    /// Diagnostic source identifying the typed details payload.
    pub enum SessionDiagnosticsReadResultEntriesItemSource { Mcp => "mcp" }
}

experimental_wire! { closed_enum;
    /// How the user established the host-observed action attested by an authority grant.
    pub enum AttestationOrigin {
        /// The user explicitly triggered a specific host UI action such as a picker confirmation or button click.
        ExplicitUserUiAction => "explicit_user_ui_action",
        /// The user enabled a host-managed workflow such as an automated pull-request merge loop.
        UserEnabledWorkflow => "user_enabled_workflow",
        /// The user has an active host or extension companion panel open in the session.
        OpenHostPanel => "open_host_panel",
    }

    /// A kind of host-bound session target a tool can act on.
    pub enum ProtocolExternalToolBoundTarget {
        /// The pull request the session's host binds to the session (`boundTargets.pullRequest`).
        PullRequest => "pullRequest",
    }

    /// The forge that hosts a target.
    pub enum TargetProvider {
        /// GitHub, including GitHub Enterprise Server and GitHub Enterprise Cloud with data residency.
        GitHub => "github",
        /// Azure DevOps.
        AzureDevops => "azure_devops",
        /// Another forge.
        Other => "other",
    }

    /// Custom input-format kind.
    pub enum BuiltinToolFormatType {
        /// The tool input is parsed with the supplied grammar.
        Grammar => "grammar",
    }

    /// Root JSON Schema type for a built-in tool input.
    pub enum BuiltinToolInputSchemaType {
        /// The tool accepts a JSON object.
        Object => "object",
    }

    /// What retrying did for one plugin required by managed settings.
    pub enum ManagedPluginRetryStatus {
        /// The plugin was missing and is now installed.
        Installed => "installed",
        /// An update was available and is now installed.
        Updated => "updated",
        /// The plugin was already installed and current, so nothing was done.
        AlreadyPresent => "already_present",
        /// Checking, installing, or updating the plugin failed. See `error`.
        Failed => "failed",
        /// The plugin was not prepared because another session was changing plugins or the managed settings changed during the retry. It is prepared again before a later message.
        Deferred => "deferred",
        /// The session's managed settings do not require this plugin, so nothing was done.
        NotRequired => "not_required",
    }

    /// Memory injection mode. Defaults to system-prompt.
    pub enum MemoryMode {
        /// Include memories in the system prompt (default).
        SystemPrompt => "system-prompt",
        /// Include memories in user messages.
        UserPrompt => "user-prompt",
    }

    /// Allowed values for the `OptionsUpdateAdditionalContentExclusionPolicyScope` enumeration.
    pub enum OptionsUpdateAdditionalContentExclusionPolicyScope {
        /// The content exclusion policy applies to the current repository.
        Repo => "repo",
        /// The content exclusion policy applies across all repositories.
        All => "all",
    }

    /// Context tier for models with tiered pricing. The session uses this to derive effective `modelCapabilitiesOverrides` so compaction, truncation, token display, and request limits honor the selected tier.
    pub enum OptionsUpdateContextTier {
        /// Use the model's default context tier and its standard token limits / pricing.
        Default => "default",
        /// Use the model's long-context tier (when available) so larger inputs are accepted and tier-specific pricing applies.
        LongContext => "long_context",
    }

    /// How env values are passed to MCP servers (`direct` inlines literal values; `indirect` resolves at launch).
    pub enum OptionsUpdateEnvValueMode {
        /// Pass MCP server environment values as literal strings.
        Direct => "direct",
        /// Resolve MCP server environment values from host-side references.
        Indirect => "indirect",
    }

    /// Reasoning summary mode for supported model clients.
    pub enum OptionsUpdateReasoningSummary {
        /// Do not request reasoning summaries from the model.
        None => "none",
        /// Request a concise summary of model reasoning.
        Concise => "concise",
        /// Request a detailed summary of model reasoning.
        Detailed => "detailed",
    }

    /// Whether the location is a git repo or directory
    pub enum PermissionLocationType {
        /// The permission location is persisted at the git repository root.
        Repo => "repo",
        /// The permission location is persisted at the working directory.
        Dir => "dir",
    }

    /// Optional source for permission-mode telemetry. `organization_targeting` is reserved for startup selection after the authenticated account matches an organization targeting policy; SDK callers default to `rpc` and cannot claim targeting provenance.
    pub enum PermissionModeSource {
        /// The mode was set from a CLI command-line flag.
        CliFlag => "cli_flag",
        /// The mode was set by a slash command.
        SlashCommand => "slash_command",
        /// The mode was set by confirming autopilot behavior.
        AutopilotConfirmation => "autopilot_confirmation",
        /// The mode was set at startup by the `defaultPermissionMode` user setting.
        UserSetting => "user_setting",
        /// The mode was set at startup because the authenticated account matched an organization targeting policy.
        OrganizationTargeting => "organization_targeting",
        /// The mode was set through an RPC caller.
        Rpc => "rpc",
    }

    /// Allowed values for the `PermissionsConfigureAdditionalContentExclusionPolicyScope` enumeration.
    pub enum PermissionsConfigureAdditionalContentExclusionPolicyScope {
        /// The content exclusion policy applies to the current repository.
        Repo => "repo",
        /// The content exclusion policy applies across all repositories.
        All => "all",
    }

    /// Whether the change applies to ephemeral session-scoped rules (cleared at session end) or to location-scoped rules persisted via the location-permissions config file.
    pub enum PermissionsModifyRulesScope {
        /// Apply the rule change only to this session.
        Session => "session",
        /// Persist the rule change for this project location.
        Location => "location",
    }

    /// Optional source for allow-all telemetry. Defaults to `rpc` when omitted for SDK callers.
    pub enum PermissionsSetApproveAllSource {
        /// Allow-all was enabled from a CLI command-line flag.
        CliFlag => "cli_flag",
        /// Allow-all was enabled by a slash command.
        SlashCommand => "slash_command",
        /// Allow-all was enabled by confirming autopilot behavior.
        AutopilotConfirmation => "autopilot_confirmation",
        /// Allow-all was enabled at startup by the `defaultPermissionMode` user setting.
        UserSetting => "user_setting",
        /// Allow-all was enabled through an RPC caller.
        Rpc => "rpc",
    }

    /// Controls whether the runtime may defer loading an external tool definition.
    pub enum ProtocolExternalToolDefer {
        /// The runtime may defer the tool according to its tool-loading policy.
        Auto => "auto",
        /// The runtime must include the tool without deferring it.
        Never => "never",
    }

    /// Controls how agents receive an external tool definition. This is a visibility policy, not an execution permission.
    pub enum ProtocolExternalToolExposure {
        /// Use normal tool selection: the default agent receives the tool, unrestricted custom agents inherit it, and custom agents with tool lists receive it only when listed.
        Automatic => "automatic",
        /// Expose the tool only to custom agents whose tools list explicitly names it.
        Explicit => "explicit",
    }

    /// Session capability enabled for this session
    pub enum SessionCapability {
        /// TUI-specific prompt hints such as keyboard shortcuts.
        TuiHints => "tui-hints",
        /// Plan-mode handling and instructions.
        PlanMode => "plan-mode",
        /// Memory tool and memories prompt section.
        Memory => "memory",
        /// Copilot CLI documentation tool and prompt section.
        CliDocumentation => "cli-documentation",
        /// Interactive ask_user tool support.
        AskUser => "ask-user",
        /// Interactive CLI identity and behavior.
        InteractiveMode => "interactive-mode",
        /// Automatic hidden system notifications.
        SystemNotifications => "system-notifications",
        /// SDK elicitation support.
        Elicitation => "elicitation",
        /// Cross-session history tools and session-store SQL prompt/tool metadata.
        SessionStore => "session-store",
        /// MCP Apps UI passthrough.
        McpApps => "mcp-apps",
        /// Host-provided canvas rendering support.
        CanvasRenderer => "canvas-renderer",
    }

    pub(crate) enum SessionFeatureFlagsMode {
        /// Creates static local flags without an online assignment source.
        Local => "local",
        /// Retains the CLI assignment source and its refresh lifecycle.
        Cli => "cli",
    }

    /// Error classification
    pub enum SessionFsErrorCode {
        /// The requested path does not exist.
        ENOENT => "ENOENT",
        /// The filesystem operation failed for an unspecified reason.
        UNKNOWN => "UNKNOWN",
    }

    /// Entry type
    pub enum SessionFsReaddirWithTypesEntryType {
        /// The entry is a file.
        File => "file",
        /// The entry is a directory.
        Directory => "directory",
    }

    /// Path conventions used by this filesystem
    pub enum SessionFsSetProviderConventions {
        /// Paths use Windows path conventions.
        Windows => "windows",
        /// Paths use POSIX path conventions.
        Posix => "posix",
    }

    /// How to execute the query: 'exec' for DDL/multi-statement (no results), 'query' for SELECT (returns rows), 'run' for INSERT/UPDATE/DELETE (returns rowsAffected)
    pub enum SessionFsSqliteQueryType {
        /// Execute DDL or multi-statement SQL without returning rows.
        Exec => "exec",
        /// Execute a SELECT-style query and return rows.
        Query => "query",
        /// Execute INSERT, UPDATE, or DELETE SQL and return affected-row metadata.
        Run => "run",
    }

    /// SQLite transaction failure classification.
    pub enum SessionFsSqliteTransactionErrorClass {
        /// SQLite reported BUSY or LOCKED before commit; the transaction was rolled back and may be retried.
        BusyOrLocked => "busyOrLocked",
        /// The statement, database, or provider failed definitively and must not be retried automatically.
        Fatal => "fatal",
        /// The transport failed after the provider may have committed; retrying could duplicate effects.
        PostCommitAmbiguous => "postCommitAmbiguous",
    }

    /// Step status.
    pub enum SessionsOpenProgressStatus {
        /// The step has started and has not yet finished.
        InProgress => "in-progress",
        /// The step has completed successfully.
        Complete => "complete",
    }

    /// Handoff step.
    pub enum SessionsOpenProgressStep {
        /// Loading the source session's events from the remote service.
        LoadSession => "load-session",
        /// Validating that the local repository matches the remote session's repository.
        ValidateRepo => "validate-repo",
        /// Checking the local working tree for uncommitted changes, which stay in place and are carried onto the checked-out branch.
        CheckChanges => "check-changes",
        /// Checking out the branch associated with the remote session in the local working tree.
        CheckoutBranch => "checkout-branch",
        /// Creating the new local session and seeding it with the source session's events.
        CreateSession => "create-session",
        /// Persisting the newly-created local session to disk.
        SaveSession => "save-session",
    }

    /// Client population used for the prediction baseline.
    pub enum SessionLimitPredictionClientType {
        /// Interactive CLI sessions where a user can accept, edit, or top up the limit.
        CliInteractive => "cli-interactive",
        /// Prompt/non-interactive CLI sessions where the initial limit must cover more of the run.
        CliPrompt => "cli-prompt",
    }

    /// Semantic usage tier used for a recommended cap or additional headroom.
    pub enum SessionLimitPredictionTier {
        /// Recommended starting tier.
        Recommended => "recommended",
        /// Additional headroom for longer-running sessions.
        AdditionalHeadroom => "additional_headroom",
        /// Generous headroom for unusually high usage.
        GenerousHeadroom => "generous_headroom",
        /// Maximum available headroom tier.
        MaximumHeadroom => "maximum_headroom",
    }

    /// Baseline fallback level used to create the prediction.
    pub enum SessionLimitPredictionSource {
        /// The prediction used the exact resolved model's baseline cell.
        Model => "model",
        /// The exact model was unavailable, so the prediction used the model family's baseline cell.
        Family => "family",
        /// No model or family cell was available, so the prediction used the global client-type baseline cell.
        Global => "global",
    }

    /// Reason a prediction could not be computed.
    pub enum SessionLimitPredictionUnavailableReason {
        /// The current model is auto and has not resolved to a concrete model yet.
        AutoUnresolved => "auto_unresolved",
        /// No model was provided and the session does not currently have a selected model.
        NoModel => "no_model",
    }

    /// Peer boundary evaluated in the process hosting the native session.
    pub enum SessionManagementScope {
        /// Eligible local peers sharing the resolved configuration directory.
        All => "all",
        /// Only peers hosted in this native runtime process.
        InProcess => "in-process",
    }

    /// Initial reasoning summary mode for supported model clients.
    pub enum SessionOpenOptionsReasoningSummary {
        /// Do not request reasoning summaries from the model.
        None => "none",
        /// Request a concise summary of model reasoning.
        Concise => "concise",
        /// Request a detailed summary of model reasoning.
        Detailed => "detailed",
    }

    /// How MCP server environment values are interpreted.
    pub enum SessionOpenOptionsEnvValueMode {
        /// Pass MCP server environment values as literal strings.
        Direct => "direct",
        /// Resolve MCP server environment values from host-side references.
        Indirect => "indirect",
    }

    /// Allowed values for the `SessionOpenOptionsAdditionalContentExclusionPolicyScope` enumeration.
    pub enum SessionOpenOptionsAdditionalContentExclusionPolicyScope {
        /// The content exclusion policy applies to the current repository.
        Repo => "repo",
        /// The content exclusion policy applies across all repositories.
        All => "all",
    }

    /// Task type determines the handoff strategy (CCA fetches events; CLI prepares a transient session).
    pub enum SessionsOpenHandoffTaskType {
        /// GitHub Copilot coding agent task.
        Cca => "cca",
        /// CLI remote task.
        Cli => "cli",
    }

    /// Outcome of the open request.
    pub enum SessionsOpenStatus {
        /// A new session was created.
        Created => "created",
        /// An existing session was loaded or reattached.
        Resumed => "resumed",
        /// No matching persisted session was found.
        NotFound => "not_found",
        /// Connected to an existing remote session.
        Connected => "connected",
        /// Remote session was handed off to a new local session.
        HandedOff => "handed_off",
    }

    /// Binary asset type discriminator.
    pub enum SessionsBinaryAssetType {
        /// An image.
        Image => "image",
        /// Other binary data.
        Resource => "resource",
    }

    /// Rust-owned settings predicates exposed across the SDK boundary. Raw feature-flag names are intentionally not part of the contract.
    pub enum SessionSettingsPredicateName {
        /// Whether GitHub IQ is available for the session's current account and repository.
        GitHubIqEnabled => "githubIqEnabled",
        /// Whether the security-tools feature flag enables security tool wiring.
        SecurityToolsEnabled => "securityToolsEnabled",
        /// Whether third-party security tools should receive the security prompt.
        ThirdPartySecurityPromptEnabled => "thirdPartySecurityPromptEnabled",
        /// Whether validation may run in parallel.
        ParallelValidationEnabled => "parallelValidationEnabled",
        /// Whether runtime timing telemetry is enabled.
        RuntimeTimingTelemetryEnabled => "runtimeTimingTelemetryEnabled",
        /// Whether the co-author hook is enabled.
        CoAuthorHookEnabled => "coAuthorHookEnabled",
        /// Whether Chronicle integration is enabled.
        ChronicleEnabled => "chronicleEnabled",
        /// Whether content-exclusion policy may self-fetch data.
        ContentExclusionSelfFetchEnabled => "contentExclusionSelfFetchEnabled",
        /// Whether Claude Opus token-limit caps should be applied.
        CapClaudeOpusTokenLimitsEnabled => "capClaudeOpusTokenLimitsEnabled",
        /// Whether code-review behavior is enabled.
        CodeReviewFeatureEnabled => "codeReviewFeatureEnabled",
        /// Whether CCA should use the TypeScript autofind behavior.
        CcaUseTsAutofindEnabled => "ccaUseTsAutofindEnabled",
        /// Whether the dependency checker is enabled.
        DependencyCheckerEnabled => "dependencyCheckerEnabled",
        /// Whether the Dependabot checker is enabled.
        DependabotCheckerEnabled => "dependabotCheckerEnabled",
        /// Whether the CodeQL checker is enabled.
        CodeqlCheckerEnabled => "codeqlCheckerEnabled",
        /// Whether trivial-change handling is enabled.
        TrivialChangeEnabled => "trivialChangeEnabled",
        /// Whether trivial-change skip behavior is enabled.
        TrivialChangeSkipEnabled => "trivialChangeSkipEnabled",
        /// Whether trivial-change handling is enabled for code review.
        TrivialChangeEnabledForCodeReview => "trivialChangeEnabledForCodeReview",
        /// Whether trivial-change skip behavior is enabled for code review.
        TrivialChangeSkipEnabledForCodeReview => "trivialChangeSkipEnabledForCodeReview",
        /// Whether trivial-change handling is enabled for a specific tool.
        TrivialChangeEnabledForTool => "trivialChangeEnabledForTool",
        /// Whether trivial-change skip behavior is enabled for a specific tool.
        TrivialChangeSkipEnabledForTool => "trivialChangeSkipEnabledForTool",
    }

    /// Which session sources to include. Defaults to `local` for backward compatibility.
    pub enum SessionSource {
        /// Return only local sessions.
        Local => "local",
        /// Return only remote sessions.
        Remote => "remote",
        /// Return both local and remote sessions.
        All => "all",
    }

    /// Whether task execution is synchronously awaited or managed in the background
    pub enum TaskExecutionMode {
        /// The task was started with synchronous waiting.
        Sync => "sync",
        /// The task is managed in the background.
        Background => "background",
    }

    /// Current lifecycle status of the task
    pub enum TaskStatus {
        /// The task is actively executing.
        Running => "running",
        /// The task is waiting for additional input.
        Idle => "idle",
        /// The task finished successfully.
        Completed => "completed",
        /// The task finished with an error.
        Failed => "failed",
        /// The task was cancelled before completion.
        Cancelled => "cancelled",
    }

    /// Active status a client owner may publish with a progress update.
    pub enum TaskClientActiveStatus {
        /// The external owner is actively working.
        Running => "running",
        /// The external owner is connected but waiting.
        Idle => "idle",
    }

    /// Client-owned tasks always execute outside the runtime in background mode.
    pub enum TaskClientExecutionMode {
        Background => "background",
    }

    /// Connection class owning a client task.
    pub enum TaskClientOwnerKind {
        /// A discovered extension connection owns the task.
        Extension => "extension",
        /// A generic SDK connection owns the task.
        Sdk => "sdk",
    }

    /// Presence of the task's bound join.
    pub enum TaskClientOwnerPresence {
        /// The bound session join is connected.
        Connected => "connected",
        /// The bound session join is disconnected.
        Disconnected => "disconnected",
    }

    /// Lifecycle status of a client-owned task.
    pub enum TaskClientStatus {
        /// The external owner is actively working.
        Running => "running",
        /// The external owner is connected but waiting.
        Idle => "idle",
        /// The owner reported successful completion.
        Completed => "completed",
        /// The owner reported failure.
        Failed => "failed",
        /// The owner reported or confirmed cancellation.
        Cancelled => "cancelled",
        /// The bound owner join disappeared; external executor state is unknown.
        Orphaned => "orphaned",
    }

    /// Discriminator for a client-owned task.
    pub enum TaskClientType {
        Client => "client",
    }

    /// Whether the shell runs inside a managed PTY session or as an independent background process
    pub enum TaskShellInfoAttachmentMode {
        /// The shell runs in a managed PTY session.
        Attached => "attached",
        /// The shell runs as an independent background process.
        Detached => "detached",
    }

    /// Execution outcome classification.
    pub enum ToolResultType {
        /// The tool completed successfully.
        Success => "success",
        /// The tool failed.
        Failure => "failure",
        /// The tool exceeded its execution timeout.
        Timeout => "timeout",
        /// The tool request was rejected before execution.
        Rejected => "rejected",
        /// Permission policy denied the tool request.
        Denied => "denied",
    }
}

/// Authentication credentials accepted only at native protocol ingress. Runtime outputs use credential-free `AuthIdentity` metadata.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AuthInfo {
    Hmac(HMACAuthInfo),
    Env(EnvAuthInfo),
    Token(TokenAuthInfo),
    TokenProvider(TokenProviderAuthInfo),
    CopilotApiToken(CopilotApiTokenAuthInfo),
    User(UserAuthInfo),
    Account(AccountAuthInfo),
    GhCli(GhCliAuthInfo),
    ApiKey(ApiKeyAuthInfo),
}

/// Effect applied when an authority grant matches a tool call and all caveats hold.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GrantEffect {
    Allow(GrantEffectAllow),
    Attest(GrantEffectAttest),
}

/// Exact typed scalar argument value for `GrantMatcher` tool-argument matching.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExactArgValue {
    String(ExactArgValueString),
    Bool(ExactArgValueBool),
    Integer(ExactArgValueInteger),
}

/// Structured lookup predicate selecting which tool calls an authority grant covers.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GrantMatcher {
    ToolArgs(GrantMatcherToolArgs),
    BoundTarget(GrantMatcherBoundTarget),
    ResourceHandle(GrantMatcherResourceHandle),
    OpenCanvas(GrantMatcherOpenCanvas),
    ShellPrograms(GrantMatcherShellPrograms),
}

/// Session-scoped approval to remember (tool prompts only; omitted for path/url prompts)
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionDecisionApproveForSessionApproval {
    Commands(PermissionDecisionApproveForSessionApprovalCommands),
    Read(PermissionDecisionApproveForSessionApprovalRead),
    Write(PermissionDecisionApproveForSessionApprovalWrite),
    Mcp(PermissionDecisionApproveForSessionApprovalMcp),
    McpSampling(PermissionDecisionApproveForSessionApprovalMcpSampling),
    Memory(PermissionDecisionApproveForSessionApprovalMemory),
    CustomTool(PermissionDecisionApproveForSessionApprovalCustomTool),
    ExtensionManagement(PermissionDecisionApproveForSessionApprovalExtensionManagement),
    Workflow(PermissionDecisionApproveForSessionApprovalWorkflow),
    ExtensionLaunch(PermissionDecisionApproveForSessionApprovalExtensionLaunch),
    ExtensionEnvAccess(PermissionDecisionApproveForSessionApprovalExtensionEnvAccess),
}

/// Approval to persist for this location
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionDecisionApproveForLocationApproval {
    Commands(PermissionDecisionApproveForLocationApprovalCommands),
    Read(PermissionDecisionApproveForLocationApprovalRead),
    Write(PermissionDecisionApproveForLocationApprovalWrite),
    Mcp(PermissionDecisionApproveForLocationApprovalMcp),
    McpSampling(PermissionDecisionApproveForLocationApprovalMcpSampling),
    Memory(PermissionDecisionApproveForLocationApprovalMemory),
    CustomTool(PermissionDecisionApproveForLocationApprovalCustomTool),
    ExtensionManagement(PermissionDecisionApproveForLocationApprovalExtensionManagement),
    Workflow(PermissionDecisionApproveForLocationApprovalWorkflow),
    ExtensionLaunch(PermissionDecisionApproveForLocationApprovalExtensionLaunch),
    ExtensionEnvAccess(PermissionDecisionApproveForLocationApprovalExtensionEnvAccess),
}

/// The client's response to the pending permission prompt
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionDecision {
    ApproveOnce(PermissionDecisionApproveOnce),
    ApproveForSession(PermissionDecisionApproveForSession),
    ApproveReadOnlyForSession(PermissionDecisionApproveReadOnlyForSession),
    ApproveForLocation(PermissionDecisionApproveForLocation),
    ApprovePermanently(PermissionDecisionApprovePermanently),
    Reject(PermissionDecisionReject),
    UserNotAvailable(PermissionDecisionUserNotAvailable),
    Approved(PermissionDecisionApproved),
    ApprovedForSession(PermissionDecisionApprovedForSession),
    ApprovedForLocation(PermissionDecisionApprovedForLocation),
    Cancelled(PermissionDecisionCancelled),
    DeniedByRules(PermissionDecisionDeniedByRules),
    DeniedNoApprovalRuleAndCouldNotRequestFromUser(
        PermissionDecisionDeniedNoApprovalRuleAndCouldNotRequestFromUser,
    ),
    DeniedInteractivelyByUser(PermissionDecisionDeniedInteractivelyByUser),
    DeniedByContentExclusionPolicy(PermissionDecisionDeniedByContentExclusionPolicy),
    DeniedByPermissionRequestHook(PermissionDecisionDeniedByPermissionRequestHook),
}

/// Tool approval to persist and apply
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionsLocationsAddToolApprovalDetails {
    Commands(PermissionsLocationsAddToolApprovalDetailsCommands),
    Read(PermissionsLocationsAddToolApprovalDetailsRead),
    Write(PermissionsLocationsAddToolApprovalDetailsWrite),
    Mcp(PermissionsLocationsAddToolApprovalDetailsMcp),
    McpSampling(PermissionsLocationsAddToolApprovalDetailsMcpSampling),
    Memory(PermissionsLocationsAddToolApprovalDetailsMemory),
    CustomTool(PermissionsLocationsAddToolApprovalDetailsCustomTool),
    ExtensionManagement(PermissionsLocationsAddToolApprovalDetailsExtensionManagement),
    Workflow(PermissionsLocationsAddToolApprovalDetailsWorkflow),
    ExtensionLaunch(PermissionsLocationsAddToolApprovalDetailsExtensionLaunch),
    ExtensionEnvAccess(PermissionsLocationsAddToolApprovalDetailsExtensionEnvAccess),
}

/// Outcome of refreshing the Copilot user of the session's current authentication.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SessionGitHubAuthRefreshCopilotUserResult {
    Refreshed(SessionGitHubAuthRefreshCopilotUserResultRefreshed),
    AuthenticationRequired(SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired),
    Unavailable(SessionGitHubAuthRefreshCopilotUserResultUnavailable),
}

/// Prediction result. Available results include prediction details; unavailable results include an explicit reason.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SessionLimitPredictionResult {
    Available(SessionLimitPredictionResultAvailable),
    Unavailable(SessionLimitPredictionResultUnavailable),
}

/// Boolean bypass restriction, or a legacy mode string. True prevents bypass by default; false imposes no default restriction. Legacy strings remain accepted, including unknown strings that the runtime enforces fail-closed.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SessionManagedBypassPermissionsMode {
    Bool(bool),
    String(String),
}

/// Open a session by creating, resuming, attaching, connecting to a remote, or handing off.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SessionOpenParams {
    Create(SessionsOpenCreate),
    Resume(SessionsOpenResume),
    ResumeLast(SessionsOpenResumeLast),
    Attach(SessionsOpenAttach),
    Remote(SessionsOpenRemote),
    Cloud(SessionsOpenCloud),
    Handoff(SessionsOpenHandoff),
}

/// Authentication credentials accepted by session.gitHubAuth.setCredentials. Session-owned token-provider identities cannot be installed through this method.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettableAuthInfo {
    Hmac(HMACAuthInfo),
    Env(EnvAuthInfo),
    Token(SettableTokenAuthInfo),
    CopilotApiToken(CopilotApiTokenAuthInfo),
    User(UserAuthInfo),
    Account(AccountAuthInfo),
    GhCli(GhCliAuthInfo),
    ApiKey(ApiKeyAuthInfo),
}

/// Progress or terminal update for a client-owned task.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TaskClientUpdate {
    Progress(TaskClientUpdateProgress),
    Completed(TaskClientUpdateCompleted),
    Failed(TaskClientUpdateFailed),
    Cancelled(TaskClientUpdateCancelled),
}

/// Canonical result returned by a session tool.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolResult {
    String(String),
    ToolResultExpanded(ToolResultExpanded),
}

shared_wire_struct! {
    /// The runtime-owned prompt for a context-board consolidation agent.
    #[doc = experimental_type_docs!()]
    pub struct ContextBoardConsolidationPromptResult,
    pub struct ContextBoardGetConsolidationPromptResult {
        /// Instructions for the rem-agent to consolidate the session context board.
        "prompt" => pub prompt: String,
    }

    /// Extensions discovered for the session, with their current status.
    #[doc = experimental_type_docs!()]
    pub struct ExtensionList,
    pub struct SessionExtensionsListResult,
    pub struct SessionExtensionsSetDisabledResult,
    pub struct SessionExtensionsReconcileResult {
        /// Whether the runtime installed an extension service, including an empty catalog.
        "configured" if is_none => pub configured: Option<bool>,
        /// Whether the latest explicit create or resume choice disabled extensions.
        "explicitOptOut" if is_none => pub explicit_opt_out: Option<bool>,
        /// Discovered extensions and their current status
        "extensions" => pub extensions: Vec<Extension>,
    }

    /// Indicates whether fleet mode was successfully activated.
    #[doc = experimental_type_docs!()]
    pub struct FleetStartResult,
    pub struct SessionFleetStartResult {
        /// Whether fleet mode was successfully activated
        "started" => pub started: bool,
    }

    /// Summary of persisted location permissions applied to the session.
    #[doc = experimental_type_docs!()]
    pub struct PermissionLocationApplyResult,
    pub struct SessionPermissionsLocationsApplyResult {
        /// Number of persisted allowed directories added to the live path manager
        "appliedDirectoryCount" => pub applied_directory_count: i64,
        /// Number of location-scoped rules added to the live permission service
        "appliedRuleCount" => pub applied_rule_count: i64,
        /// Location-scoped rules applied to the live permission service
        "appliedRules" => pub applied_rules: Vec<PermissionRule>,
        /// Whether a different location was applied since the previous apply call
        "changed" => pub changed: bool,
        /// Location key used in the location-permissions store
        "locationKey" => pub location_key: String,
        /// Whether the location is a git repo or directory
        "locationType" => pub location_type: PermissionLocationType,
    }

    /// Resolved location-permissions key and type.
    #[doc = experimental_type_docs!()]
    pub struct PermissionLocationResolveResult,
    pub struct SessionPermissionsLocationsResolveResult {
        /// Location key used in the location-permissions store
        "locationKey" => pub location_key: String,
        /// Whether the location is a git repo or directory
        "locationType" => pub location_type: PermissionLocationType,
    }

    /// Indicates whether the supplied path is within the session's allowed directories.
    #[doc = experimental_type_docs!()]
    pub struct PermissionPathsAllowedCheckResult,
    pub struct SessionPermissionsPathsIsPathWithinAllowedDirectoriesResult {
        /// Whether the path is within the session's allowed directories
        "allowed" => pub allowed: bool,
    }

    /// Snapshot of the session's recursive directory grants, exact session-approved paths, and primary working directory.
    #[doc = experimental_type_docs!()]
    pub struct PermissionPathsList,
    pub struct SessionPermissionsPathsListResult {
        /// All directories currently allowed for tool access on this session.
        "directories" => pub directories: Vec<String>,
        /// The primary working directory for this session.
        "primary" => pub primary: String,
        /// Exact paths approved for this session without recursively allowing their descendants.
        "sessionApprovedPaths" if is_none => pub session_approved_paths: Option<Vec<String>>,
    }

    /// Indicates whether the supplied path is within the session's workspace directory.
    #[doc = experimental_type_docs!()]
    pub struct PermissionPathsWorkspaceCheckResult,
    pub struct SessionPermissionsPathsIsPathWithinWorkspaceResult {
        /// Whether the path is within the session workspace directory
        "allowed" => pub allowed: bool,
    }

    /// Indicates whether the permission decision was applied; false when the request was already resolved.
    #[doc = experimental_type_docs!()]
    pub struct PermissionRequestResult,
    pub struct SessionPermissionsHandlePendingPermissionRequestResult {
        /// Whether the permission request was handled successfully
        "success" => pub success: bool,
    }

    /// The session's model-facing additional directory ledger, separate from its tool-access grants.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsAdditionalDirectoriesListResult,
    pub struct SessionPermissionsAdditionalDirectoriesListResult {
        /// Additional directories included in the session's model context.
        "directories" => pub directories: Vec<String>,
    }

    /// Available permission modes, derived from current session policy.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsCapabilities,
    pub struct SessionPermissionsGetCapabilitiesResult {
        /// Whether LLM-assisted approval is enabled for this session.
        "assistedApproval" => pub assisted_approval: bool,
        /// Whether this local session accepts typed `authorityGrants` in
        /// `session.permissions.configure`.
        "authorityGrants" if is_none => pub authority_grants: Option<bool>,
        /// Whether this local session's `authorityGrants` accepts the `attest`-only
        /// `open_canvas` grant matcher.
        "authorityGrantsOpenCanvas" if is_none => pub authority_grants_open_canvas: Option<bool>,
        /// Whether this local session accepts `boundTargets` in
        /// `session.permissions.configure` and honors tool `targetBinding`
        /// declarations.
        "boundTargets" if is_none => pub bound_targets: Option<bool>,
        /// Whether managed policy currently permits unconditional approval.
        /// Stays true while managed policy is still resolving.
        "bypassPermissions" => pub bypass_permissions: bool,
        /// Whether this local session accepts `delegatedUserMessages` in
        /// `session.permissions.configure`.
        "delegatedUserMessages" if is_none => pub delegated_user_messages: Option<bool>,
        /// Whether this local session supports the owner-authenticated
        /// `hostPolicy.preCheck` capability.
        "hostPolicyPreCheck" if is_none => pub host_policy_pre_check: Option<bool>,
    }

    /// MCP server whose standing sampling approval should be checked.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsCheckSamplingApprovalRequest,
    pub struct SessionPermissionsCheckSamplingApprovalParams {
        /// Name of the MCP server requesting sampling.
        "serverName" => pub server_name: String,
    }

    /// Standing sampling approval under the session's current permission policy.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsCheckSamplingApprovalResult,
    pub struct SessionPermissionsCheckSamplingApprovalResult {
        /// Whether sampling is preapproved by effective blanket approval or an explicit server or wildcard sampling rule.
        "approved" => pub approved: bool,
    }

    /// Indicates whether the operation succeeded.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsClearResumeEscalationResult,
    pub struct PermissionsConfigureResult,
    pub struct PermissionsFolderTrustAddTrustedResult,
    pub struct PermissionsLocationsAddToolApprovalResult,
    pub struct PermissionsModifyRulesResult,
    pub struct PermissionsNotifyPromptShownResult,
    pub struct PermissionsPathsUpdatePrimaryResult,
    pub struct PermissionsResetSessionApprovalsResult,
    pub struct PermissionsSetApproveAllResult,
    pub struct PermissionsSetRequiredResult,
    pub struct PermissionsUrlsSetUnrestrictedModeResult,
    pub struct SessionEventLogReleaseInterestResult,
    pub struct SessionPermissionsConfigureResult,
    pub struct SessionPermissionsSetApproveAllResult,
    pub struct SessionPermissionsModifyRulesResult,
    pub struct SessionPermissionsSetRequiredResult,
    pub struct SessionPermissionsResetSessionApprovalsResult,
    pub struct SessionPermissionsClearResumeEscalationResult,
    pub struct SessionPermissionsNotifyPromptShownResult,
    pub struct SessionPermissionsPathsUpdatePrimaryResult,
    pub struct SessionPermissionsLocationsAddToolApprovalResult,
    pub struct SessionPermissionsFolderTrustAddSessionTrustedResult,
    pub struct SessionPermissionsFolderTrustAddTrustedResult,
    pub struct SessionPermissionsUrlsSetUnrestrictedModeResult {
        /// Whether the operation succeeded
        "success" => pub success: bool,
    }

    /// Approved permission request to re-check against the session's current managed rules.
    #[doc = experimental_type_docs!()]
    pub(crate) struct PermissionsEvaluateManagedDenialRequest,
    pub(crate) struct SessionPermissionsEvaluateManagedDenialParams {
        /// Original permission request, including all request-specific fields.
        #[doc(hidden)]
        "request" => pub(crate) request: serde_json::Value,
    }

    /// Managed-rule verdict for an approved permission request.
    #[doc = experimental_type_docs!()]
    pub(crate) struct PermissionsEvaluateManagedDenialResult,
    pub(crate) struct SessionPermissionsEvaluateManagedDenialResult {
        /// Denial that replaces the approval; absent when managed rules allow the request.
        #[doc(hidden)]
        "denial" if is_none => pub(crate) denial: Option<PermissionDecision>,
    }

    /// Effective permission escalation and the original launch baseline.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsGetAllowAllResult,
    pub struct SessionPermissionsGetAllowAllResult {
        /// Whether allow-all permissions are currently effective.
        "active" => pub active: bool,
        /// Whether the session's permission service currently approves all tool requests after managed-policy restrictions.
        "approveAllTools" if is_none => pub approve_all_tools: Option<bool>,
        /// Whether automatic permission approval is active.
        "autoApproval" => pub auto_approval: bool,
        /// Original launch permissions, unchanged by runtime escalation.
        "baseline" => pub baseline: PermissionsAllowAllBaseline,
        /// Whether an invocation changed the launch permission posture.
        "runtimeOverride" => pub runtime_override: bool,
        /// Whether automatic permission approval is stored before the managed-policy cap.
        "storedAutoApproval" => pub stored_auto_approval: bool,
    }

    /// Current permission mode.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsGetModeResult,
    pub struct SessionPermissionsGetModeResult {
        /// Current permission mode
        "mode" => pub mode: PermissionMode,
    }

    /// Permission request to evaluate against the session's current managed policy.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsManagedReviewRequiredRequest,
    pub struct SessionPermissionsManagedReviewRequiredParams {
        /// Original permission request, including all request-specific fields.
        "request" => pub request: serde_json::Value,
    }

    /// Indicates whether the operation succeeded.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsPathsAddResult,
    pub struct SessionPermissionsPathsAddResult {
        /// Request-local resolved directory accepted by the permission mutation, before catalog refresh.
        "directoryGranted" if is_none => pub directory_granted: Option<String>,
        /// Whether the operation succeeded
        "success" => pub success: bool,
    }

    /// Indicates whether the requested permission mode was applied and reports the authoritative post-mutation mode.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsSetModeResult,
    pub struct SessionPermissionsSetModeResult {
        /// Authoritative permission mode after the mutation
        "mode" => pub mode: PermissionMode,
        /// Why the requested mode was refused, when known. Currently `managed_policy`; absent when the cause is unknown or the operation succeeded.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the operation succeeded
        "success" => pub success: bool,
    }

    /// Current activity flags for the session.
    #[doc = experimental_type_docs!()]
    pub struct SessionActivity,
    pub struct SessionMetadataActivityResult {
        /// Whether an in-flight operation can currently be aborted.
        "abortable" => pub abortable: bool,
        /// Whether the session currently has active work, including running turns or tasks.
        "hasActiveWork" => pub has_active_work: bool,
        /// Compute demand for idle detection, separate from cancellability. Absent on older runtimes; callers must fall back to hasActiveWork or abortable. Idle-safe human waits require durable prompt suspension and restoration.
        "needsCompute" if is_none => pub needs_compute: Option<bool>,
    }

    /// An account selection to apply to the session's credentials.
    #[doc = experimental_type_docs!()]
    pub struct SessionAuthApplySelectionRequest,
    pub struct SessionGitHubAuthApplySelectionParams {
        /// Opaque credential-source identity from `account.getAllUsers` or a resolved auth state.
        "selectionId" => pub selection_id: String,
        /// Session whose credential manager resolves the selection, usually the session that reported it.
        "sourceSessionId" => pub source_session_id: String,
    }

    /// Whether the session accepted the selected account.
    #[doc = experimental_type_docs!()]
    pub struct SessionAuthApplySelectionResult,
    pub struct SessionGitHubAuthApplySelectionResult {
        /// False when the session did not accept the credential, for example because it is no longer registered.
        "applied" => pub applied: bool,
    }

    /// Options for resolving the session credential owner's current identity without applying credentials.
    #[doc = experimental_type_docs!()]
    pub struct SessionAuthStateRequest,
    pub struct SessionGitHubAuthResolveCurrentStateParams {
        /// Bounds the lookup in milliseconds. Omission or null means no deadline.
        "timeoutMs" if is_none => pub timeout_ms: Option<i64>,
    }

    /// Authentication status and account metadata for the session.
    #[doc = experimental_type_docs!()]
    pub struct SessionAuthStatus,
    pub struct SessionGitHubAuthGetStatusResult {
        /// Authentication type
        "authType" if is_none => pub auth_type: Option<AuthInfoType>,
        /// Copilot plan tier (e.g., individual_pro, business)
        "copilotPlan" if is_none => pub copilot_plan: Option<String>,
        /// Whether the session can resolve a GitHub token. Returned by session.gitHubAuth.getStatus without exposing the credential.
        "hasGitHubToken" if is_none => pub has_git_hub_token: Option<bool>,
        /// Authentication host URL
        "host" if is_none => pub host: Option<String>,
        /// Whether the session has resolved authentication
        "isAuthenticated" => pub is_authenticated: bool,
        /// Authenticated login/username, if available
        "login" if is_none => pub login: Option<String>,
        /// Human-readable authentication status description
        "statusMessage" if is_none => pub status_message: Option<String>,
    }

    /// Map of sessionId -> bytes freed by removing the session's workspace directory.
    #[doc = experimental_type_docs!()]
    pub struct SessionBulkDeleteResult,
    pub struct SessionsBulkDeleteResult {
        /// Map of sessionId -> bytes freed by removing the session's workspace directory. Sessions whose deletion failed are omitted from this map (failures are logged on the server but not surfaced per-id; check the map for absent IDs to detect them).
        "freedBytes" => pub freed_bytes: HashMap<String, i64>,
    }

    /// The six normalized `/context` header buckets, computed from the same tokenization as `entries` so the two never disagree. Convenience rollups: `freeSpace` and `buffer` describe window capacity rather than occupied context, so the values do not sum to `totalTokens`.
    pub struct SessionContextAttributionCategories,
    pub struct SessionMetadataGetContextAttributionResultContextAttributionCategories {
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
    pub struct SessionContextAttributionCompactions,
    pub struct SessionMetadataGetContextAttributionResultContextAttributionCompactions {
        /// Number of successful compactions in this session.
        "count" => pub count: i64,
    }

    pub struct SessionContextAttributionEntriesItem,
    pub struct SessionMetadataGetContextAttributionResultContextAttributionEntriesItem {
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

    /// Current context-board metadata, with an explicit null when absent or incomplete.
    #[doc = experimental_type_docs!()]
    pub struct SessionDynamicContextGetConfigResponse,
    pub struct SessionDynamicContextGetConfigResult {
        /// Configuration metadata, or null when any stored field is absent or empty.
        "config" => pub config: Option<SessionDynamicContextConfig>,
    }

    /// The enriched metadata records, with summary and context fields backfilled where available. Sessions confirmed empty and unnamed are omitted.
    #[doc = experimental_type_docs!()]
    pub struct SessionEnrichMetadataResult,
    pub struct SessionsEnrichMetadataResult {
        /// Enriched records, with summary and context backfilled. Sessions confirmed empty and unnamed may be omitted.
        "sessions" => pub sessions: Vec<LocalSessionMetadataValue>,
    }

    /// Runtime acceptance of a controller event.
    #[doc = experimental_type_docs!()]
    pub struct SessionEventPublishResult,
    pub struct SessionEventLogPublishResult {
        /// The accepted event's identity.
        "eventId" => pub event_id: String,
    }

    /// Distinguishes an absent extension service from an installed service with an empty inventory.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionExtensionsInspectServiceResult,
    pub(crate) struct SessionExtensionsConfigureHostResult {
        /// Whether the original session has an attached extension service.
        "configured" => pub configured: bool,
        /// Current discovered extensions and their status.
        "inventory" => pub inventory: ExtensionList,
    }

    /// Result of a semantic session import.
    #[doc = experimental_type_docs!()]
    pub struct SessionImportResult,
    pub struct SessionsImportResult {
        /// Stable operation result code.
        "code" => pub code: String,
        /// Input validation diagnostics.
        "diagnostics" => pub diagnostics: Vec<ImportDiagnostic>,
        /// Whether validation ran without persistence.
        "dryRun" => pub dry_run: bool,
        /// External session identifier.
        "externalId" if is_none => pub external_id: Option<String>,
        /// Prepared or imported record counts.
        "imported" => pub imported: SessionImportCounts,
        /// Description of the operation result.
        "message" => pub message: String,
        /// Whether the operation succeeded.
        "ok" => pub ok: bool,
        /// Created native session identifier.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Sessions matching the filter, ordered most-recently-modified first.
    #[doc = experimental_type_docs!()]
    pub struct SessionList,
    pub struct SessionsListResult,
    pub struct SessionsListLocalResult {
        /// Sessions ordered most-recently-modified first. Discriminated by `isRemote`.
        "sessions" => pub sessions: Vec<serde_json::Value>,
    }

    /// Queued repo-level startup prompts and the total hook command count after loading.
    #[doc = experimental_type_docs!()]
    pub struct SessionLoadDeferredRepoHooksResult,
    pub struct SessionsLoadDeferredRepoHooksResult {
        /// Total hook command count (user + plugin + repo) loaded for the session by this call. Captured atomically with startupPrompts so callers don't need to read a separate counter.
        "hookCount" => pub hook_count: i64,
        /// Workspace directory captured by the native hook load that produced this result, not the directory current when the response is consumed. Present after a completed load and required for nonempty startupPrompts.
        "sourceWorkspace" if is_none => pub source_workspace: Option<String>,
        /// Repo-level startup prompts queued from repo hook configs. Empty on resume, when no repo configs were pending, or when disableAllHooks is set.
        "startupPrompts" => pub startup_prompts: Vec<String>,
    }

    /// Opt-in policy for local session management.
    #[doc = experimental_type_docs!()]
    pub struct SessionManagementPolicy,
    pub struct SessionManagementConfigureResult {
        /// Allow closing sessions created by this session or its descendants. On by default.
        "close" => pub close: bool,
        /// Allow requesting a new session from the owning host.
        "create" => pub create: bool,
        /// Master switch. Off by default.
        "enabled" => pub enabled: bool,
        /// Allow listing opted-in sessions in this configuration directory.
        "list" => pub list: bool,
        /// Allow sending a peer message to another opted-in session.
        "message" => pub message: bool,
        /// Discovery and direct access boundary. Defaults to all eligible local peers.
        "scope" => pub scope: SessionManagementScope,
    }

    /// Public-facing projection of workspace metadata for SDK / TUI consumers
    pub struct SessionMetadataSnapshotWorkspace,
    pub struct SessionMetadataSnapshotResultWorkspace,
    pub struct SessionMetadataSnapshotResultDetailsWorkspace {
        /// Branch checked out at session start, if any
        "branch" if is_none => pub branch: Option<String>,
        /// ISO 8601 timestamp when the workspace was created
        "created_at" if is_none => pub created_at: Option<String>,
        /// Current working directory at session start
        "cwd" if is_none => pub cwd: Option<String>,
        /// Resolved git root for cwd, if any
        "git_root" if is_none => pub git_root: Option<String>,
        /// Repository host type, if known
        "host_type" if is_none => pub host_type: Option<WorkspaceSummaryHostType>,
        /// Workspace identifier (1:1 with sessionId)
        "id" => pub id: String,
        /// Display name for the session, if set
        "name" if is_none => pub name: Option<String>,
        /// Repository identifier in 'owner/repo' or 'org/project/repo' format, if any
        "repository" if is_none => pub repository: Option<String>,
        /// ISO 8601 timestamp when the workspace was last updated
        "updated_at" if is_none => pub updated_at: Option<String>,
        /// Whether the display name was explicitly set by the user
        "user_named" if is_none => pub user_named: Option<bool>,
    }

    /// The list of models available to this session.
    #[doc = experimental_type_docs!()]
    pub struct SessionModelList,
    pub struct SessionModelListResult {
        /// Ordered Auto routing preferences discovered for this session's account.
        "auto" if is_none => pub auto: Option<AutoTierMetadata>,
        /// Available models, ordered with the most preferred default first. Includes both Copilot (CAPI) models and any registry BYOK models; a BYOK model appears under its provider-qualified selection id (`provider/id`).
        "list" => pub list: Vec<serde_json::Value>,
        /// Cost categories for the full CAPI catalog, including picker-disabled models that Auto may select. Metadata only; entries absent from `list` are not manually selectable.
        "modelPriceCategories" if is_none => pub model_price_categories: Option<Vec<SessionModelPriceCategory>>,
        /// The model providers available to this session, in ordering order, resolved from the account roster; empty when no provider is entitled (logged out / seatless). Each model in `list` carries its own provider reference; this roster gives the deterministic provider sequence and lets a consumer group by provider without deriving ordering from the model list. Central code never branches on a provider kind.
        "providers" if is_none => pub providers: Option<Vec<ModelProviderDescriptor>>,
        /// Per-quota snapshots returned alongside the model list, keyed by quota type.
        "quotaSnapshots" if is_none => pub quota_snapshots: Option<HashMap<String, serde_json::Value>>,
    }

    /// Permission decisions and sandboxing.
    #[doc = experimental_type_docs!()]
    pub struct SessionOpenPermissionOptions,
    pub struct SessionUpdatePermissionOptions {
        /// Resolved sandbox configuration.
        "sandbox" if is_none => pub sandbox: Option<SandboxConfig>,
        /// Origin of the sandbox choice. Settings-derived origins (never_configured, user_enabled, user_disabled, repository_policy) let managed policy floor a host preference; explicit below-floor changes remain policy conflicts unless a session opt-out is authorized. Also used for telemetry provenance.
        #[doc = experimental_type_docs!()]
        "sandboxSource" if is_none => pub sandbox_source: Option<SandboxConfigSource>,
    }

    /// Result of opening a session.
    #[doc = experimental_type_docs!()]
    pub struct SessionOpenResult,
    pub struct SessionsOpenResult {
        /// Remote session metadata, present when status is `connected`.
        "metadata" if is_none => pub metadata: Option<RemoteSessionMetadataValue>,
        /// Native construction plan for an embedding host's facade. Present only when a transport-issued host construction capability creates the session.
        #[doc(hidden)]
        "nativeConstructionPlan" if is_none => pub(crate) native_construction_plan: Option<serde_json::Value>,
        /// Handoff progress steps, present when status is `handed_off`.
        "progress" if is_none => pub progress: Option<Vec<SessionsOpenProgress>>,
        /// Remote session ID, present when status is `connected`.
        "remoteSessionId" if is_none => pub remote_session_id: Option<SessionId>,
        /// In-process SessionClientApi handle for the opened session, returned to CLI callers as a transitional shortcut. Marked internal so the public SDK surface does not expose it; SDK consumers should construct per-session clients from `sessionId` instead.
        #[doc(hidden)]
        "sessionApi" if is_none => pub(crate) session_api: Option<serde_json::Value>,
        /// Opened session ID. Omitted when status is `not_found`.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Startup prompts from local hook configs after creation or handoff. Resumed sessions return an empty array.
        "startupPrompts" if is_none => pub startup_prompts: Option<Vec<String>>,
        /// Outcome of the open request.
        "status" => pub status: SessionsOpenStatus,
    }

    /// Flushes durable session state through its original runtime and client owners.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionPersistenceFlushRequest,
    pub(crate) struct SessionPersistenceFlushParams {
        /// Persist an otherwise empty session when true. Defaults to false.
        "force" if is_none => pub force: Option<bool>,
    }

    /// Soft plugin defaults for this session, without persistent user preferences or hard policy.
    #[doc = experimental_type_docs!()]
    pub struct SessionPluginDefaults,
    pub struct SessionPluginsGetDefaultsResult {
        /// Plugin specs mapped to soft enablement defaults. Managed defaultEnabled assignments override Team defaults for the same spec.
        "defaultEnabledPlugins" => pub default_enabled_plugins: HashMap<String, bool>,
        /// Team marketplace definitions available only as best-effort installation fallbacks.
        "extraKnownMarketplaces" => pub extra_known_marketplaces: HashMap<String, TeamPluginMarketplace>,
        /// Opaque revision of the defaults, assignment reasons, and Team marketplaces.
        "generation" => pub generation: String,
        /// Team-only defaults for hosts that retain activation inputs. Managed assignments are read live by the runtime resolver and must not be retained as Team defaults.
        "teamDefaultEnabledPlugins" => pub team_default_enabled_plugins: HashMap<String, bool>,
    }

    /// Whether a changed active plugin contributes extension directories, including empty directories.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionPluginInspectExtensionContributionsResult,
    pub(crate) struct SessionPluginsInspectExtensionContributionsResult {
        /// True when directories exist or the session has no authoritative activation snapshot.
        "shipsExtensions" => pub ships_extensions: bool,
        /// Canonical extension discovery diagnostics, in resolver order.
        #[doc(hidden)]
        "warnings" => pub(crate) warnings: Vec<PluginPolicyDiagnostic>,
    }

    /// Available plugin inventory under the selected session's settings, policy, source roots, and trusted bundle registration.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionPluginInventoryResult,
    pub(crate) struct SessionPluginsInspectInventoryResult {
        /// Registered bundles before shadowing, for availability and trust checks.
        "builtinPlugins" => pub builtin_plugins: Vec<SessionPluginInventoryEntry>,
        /// Installed, live, and explicit plugins, including disabled entries.
        "plugins" => pub plugins: Vec<SessionPluginInventoryEntry>,
    }

    /// Outcome of the prune operation: deleted IDs, dry-run candidates, skipped IDs, total bytes freed, and the dry-run flag.
    #[doc = experimental_type_docs!()]
    pub struct SessionPruneResult,
    pub struct SessionsPruneOldResult {
        /// Session IDs that would be deleted in dry-run mode (always empty otherwise)
        "candidates" => pub candidates: Vec<String>,
        /// Session IDs that were deleted (always empty in dry-run mode)
        "deleted" => pub deleted: Vec<String>,
        /// True when no deletions were actually performed
        "dryRun" => pub dry_run: bool,
        /// Total bytes freed (actual when not dry-run, projected when dry-run)
        "freedBytes" => pub freed_bytes: i64,
        /// Session IDs that were skipped (e.g., named sessions)
        "skipped" => pub skipped: Vec<String>,
    }

    /// Indicates whether the credential update succeeded.
    #[doc = experimental_type_docs!()]
    pub struct SessionSetCredentialsResult,
    pub struct SessionGitHubAuthSetCredentialsResult {
        /// Whether the session ended up with a populated `copilotUser` for the installed credentials. `true` when the supplied credential already carried `copilotUser` or it was successfully re-resolved server-side. `false` when the credential is installed without `copilotUser` — either re-resolution failed, or the variant cannot be re-resolved from the credential alone (only the raw-token variants `token`, `env`, and `gh-cli` can). In both `false` cases the token swap still applied, but plan/quota/billing metadata is degraded. Present whenever a credential was supplied; omitted only when no credential was supplied (no-op call).
        "copilotUserResolved" if is_none => pub copilot_user_resolved: Option<bool>,
        /// Whether the operation succeeded
        "success" => pub success: bool,
    }

    /// Redacted, serializable view of session runtime settings for SDK boundary consumers. Secrets and raw feature flags are intentionally excluded.
    #[doc = experimental_type_docs!()]
    pub struct SessionSettingsSnapshot,
    pub struct SessionSettingsSnapshotResult {
        /// Name of the SDK client that created the session.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Copilot API endpoint URL the session is pinned to, when one is set. Userinfo, query and fragment are removed because they can carry secrets.
        #[doc(hidden)]
        "copilotUrl" if is_none => pub(crate) copilot_url: Option<String>,
        /// Whether the session's events log also records events from its subagents.
        #[doc(hidden)]
        "eventsLogIncludesSubagents" if is_none => pub(crate) events_log_includes_subagents: Option<bool>,
        /// Redacted job settings.
        "job" => pub job: SessionSettingsJobSnapshot,
        /// Redacted model routing settings.
        "model" => pub model: SessionSettingsModelSnapshot,
        /// Online-evaluation settings safe for SDK consumers.
        "onlineEvaluation" => pub online_evaluation: SessionSettingsOnlineEvaluationSnapshot,
        /// Redacted repository and host settings.
        "repo" => pub repo: SessionSettingsRepoSnapshot,
        /// Session start time as Unix epoch milliseconds.
        "startTimeMs" if is_none => pub start_time_ms: Option<f64>,
        /// Session timeout in milliseconds.
        "timeoutMs" if is_none => pub timeout_ms: Option<f64>,
        /// Redacted validation and memory-tool settings.
        "validation" => pub validation: SessionSettingsValidationSnapshot,
        /// Agent runtime version selector copied from the session settings, such as `latest` or a runtime release identifier.
        "version" if is_none => pub version: Option<String>,
    }

    /// Session ID matching the prefix, omitted when no unique match exists.
    #[doc = experimental_type_docs!()]
    pub struct SessionsFindByPrefixResult,
    pub struct SessionsResolvePersistedPrefixResult {
        /// Omitted when no unique session matches the prefix (no match or ambiguous)
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// ID of the local session bound to the given GitHub task, or omitted when none.
    #[doc = experimental_type_docs!()]
    pub struct SessionsFindByTaskIDResult,
    pub struct SessionsFindByTaskIdResult {
        /// Omitted when no local session is bound to that GitHub task
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Map of sessionId -> on-disk size in bytes for each session's workspace directory.
    #[doc = experimental_type_docs!()]
    pub struct SessionSizes,
    pub struct SessionsGetSizesResult {
        /// Map of sessionId -> on-disk size in bytes for the session's workspace directory
        "sizes" => pub sizes: HashMap<String, i64>,
    }

    /// Already published skill records without discovery or catalog refresh.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionSkillsLoadedSnapshotResult,
    pub(crate) struct SessionSkillsGetLoadedSnapshotResult {
        /// Visible local and provider records in their current catalog order, including disabled skills.
        #[doc(hidden)]
        "skills" => pub(crate) skills: Vec<SessionLoadedSkillSnapshotEntry>,
    }

    /// Telemetry engagement ID for the session, when available.
    #[doc = experimental_type_docs!()]
    pub struct SessionTelemetryEngagement,
    pub struct SessionTelemetryGetEngagementIdResult {
        /// Current telemetry engagement ID, when available.
        "engagementId" if is_none => pub engagement_id: Option<String>,
    }

    /// Indicates whether the session options patch was applied successfully.
    #[doc = experimental_type_docs!()]
    pub struct SessionUpdateOptionsResult,
    pub struct SessionOptionsUpdateResult {
        /// Number of hooks loaded from installed plugins, returned when installedPlugins is updated
        "pluginHookCount" if is_none => pub plugin_hook_count: Option<i64>,
        /// Whether the operation succeeded
        "success" => pub success: bool,
    }

    /// Releases one view retention acquired by this connection for this session generation.
    #[doc = experimental_type_docs!()]
    pub struct SessionViewReleaseRequest,
    pub struct SessionReleaseViewParams {
        /// The token returned by session.retainView on the original connection.
        "retentionId" => pub retention_id: i64,
    }

    /// Whether this request released its original view retention.
    #[doc = experimental_type_docs!()]
    pub struct SessionViewReleaseResult,
    pub struct SessionReleaseViewResult {
        /// False for an unknown token, another owner, or a superseded session generation.
        "released" => pub released: bool,
    }

    /// One connection-owned view retention for the current session generation.
    #[doc = experimental_type_docs!()]
    pub struct SessionViewRetainResult,
    pub struct SessionRetainViewResult {
        /// Opaque retention token owned by this connection and session generation.
        "retentionId" => pub retention_id: i64,
    }

    /// Task completion notification with summary from the agent
    #[doc = experimental_type_docs!()]
    pub struct TaskCompleteData,
    pub struct SessionToolsTaskCompleteEventDataResult {
        /// Permission-protected actions that remained blocked for this genuine-user-message epoch. Present on successful completion when the objective was completed without them and on blocked completion when one or more were required.
        "blockedActions" if is_none => pub blocked_actions: Option<Vec<BlockedPermissionAction>>,
        /// Structured blocker details when outcome is blocked
        "blocker" if is_none => pub blocker: Option<TaskBlocker>,
        /// Active autopilot objective ID evaluated by the completion reviewer
        "objectiveId" if is_none => pub objective_id: Option<i64>,
        /// Semantic completion decision. Absent on legacy events and invalid tool calls
        "outcome" if is_none => pub outcome: Option<TaskCompletionOutcome>,
        /// Label-safe runtime rationale for the completion decision (e.g. a cancellation or pause/resume downgrade), when one applies. Reviewer-authored rationale is intentionally omitted here because this event has no IFC label channel; the reviewer's findings remain available through its own labeled sub-agent events
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the task was accepted as complete. False when validation failed or completion was rejected or blocked by the reviewer
        "success" if is_none => pub success: Option<bool>,
        /// Summary of the completed task, provided by the agent
        "summary" if is_none => pub summary: Option<String>,
    }

    /// Background tasks currently tracked by the session.
    #[doc = experimental_type_docs!()]
    pub struct TaskList,
    pub struct SessionTasksListResult {
        /// Currently tracked tasks
        "tasks" => pub tasks: Vec<serde_json::Value>,
    }

    /// Indicates whether the background task was successfully cancelled.
    #[doc = experimental_type_docs!()]
    pub struct TasksCancelResult,
    pub struct SessionTasksCancelResult {
        /// Whether the task was successfully cancelled
        "cancelled" => pub cancelled: bool,
    }

    /// The first sync-waiting task that can currently be promoted to background mode.
    #[doc = experimental_type_docs!()]
    pub struct TasksGetCurrentPromotableResult,
    pub struct SessionTasksGetCurrentPromotableResult {
        /// The first sync-waiting task (agent first, then shell) that can currently be promoted to background mode. Omitted if no such task exists. The returned task is guaranteed to have executionMode='sync' and canPromoteToBackground=true at the time of the call.
        "task" if is_none => pub task: Option<serde_json::Value>,
    }

    /// Progress information for the task, or null when no task with that ID is tracked.
    #[doc = experimental_type_docs!()]
    pub struct TasksGetProgressResult,
    pub struct SessionTasksGetProgressResult {
        /// Progress information for the task, discriminated by type. Returns null when no task with this ID is currently tracked.
        "progress" => pub progress: serde_json::Value,
    }

    /// The promoted task as it now exists in background mode, omitted if no promotable task was waiting.
    #[doc = experimental_type_docs!()]
    pub struct TasksPromoteCurrentToBackgroundResult,
    pub struct SessionTasksPromoteCurrentToBackgroundResult {
        /// The promoted task as it now exists in background mode, omitted if no promotable task was waiting. Atomic operation: avoids the race window of getCurrentPromotable + promoteToBackground.
        "task" if is_none => pub task: Option<serde_json::Value>,
    }

    /// Indicates whether the task was successfully promoted to background mode.
    #[doc = experimental_type_docs!()]
    pub struct TasksPromoteToBackgroundResult,
    pub struct SessionTasksPromoteToBackgroundResult {
        /// Whether the task was successfully promoted to background mode
        "promoted" => pub promoted: bool,
    }

    /// Output a detached shell task wrote after the request cursor, with the cursor for the next read.
    #[doc = experimental_type_docs!()]
    pub struct TasksReadOutputResult,
    pub struct SessionTasksReadOutputResult {
        /// Opaque cursor to pass to the next read of this task. Always present, even when no output was returned.
        "cursor" => pub cursor: String,
        /// Present once the shell has finished and this read reaches the end of its output. Later reads with the returned cursor return no new text and the same exit details.
        "exit" if is_none => pub exit: Option<TaskShellOutputExit>,
        /// Output after the request cursor, decoded as UTF-8 and redacted. At most 64 KiB per read, so a large backlog takes several reads; the text never splits a character, and text that stops before the end of the output ends at a line break when it contains one. Empty when no new output is available. Detached shells write stdout and stderr to one output, so the text does not separate them.
        "text" => pub text: String,
    }

    /// Result of registering or reclaiming a client-owned task.
    #[doc = experimental_type_docs!()]
    pub struct TasksRegisterResult,
    pub struct SessionTasksRegisterResult {
        /// True only when this invocation created a new task
        "created" => pub created: bool,
        /// True only when this invocation reclaimed an orphaned task
        "reclaimed" => pub reclaimed: bool,
        /// Authoritative registered or reclaimed task
        "task" => pub task: TaskClientInfo,
    }

    /// Indicates whether the task was removed. False when the task does not exist or is still running/idle.
    #[doc = experimental_type_docs!()]
    pub struct TasksRemoveResult,
    pub struct SessionTasksRemoveResult {
        /// Whether the task was removed. Returns false if the task does not exist or is still running/idle (cancel it first).
        "removed" => pub removed: bool,
    }

    /// Indicates whether the message was delivered, with an error message when delivery failed.
    #[doc = experimental_type_docs!()]
    pub struct TasksSendMessageResult,
    pub struct SessionTasksSendMessageResult {
        /// Error message if delivery failed
        "error" if is_none => pub error: Option<String>,
        /// Whether the message was successfully delivered or steered
        "sent" => pub sent: bool,
    }

    /// Identifier assigned to the newly started background agent task.
    #[doc = experimental_type_docs!()]
    pub struct TasksStartAgentResult,
    pub struct SessionTasksStartAgentResult {
        /// Generated agent ID for the background task
        "agentId" => pub agent_id: String,
    }

    /// Result of publishing a client-owned task update.
    #[doc = experimental_type_docs!()]
    pub struct TasksUpdateResult,
    pub struct SessionTasksUpdateResult {
        /// Whether this invocation changed task state
        "applied" => pub applied: bool,
        /// Whether this invocation repeated the latest accepted update
        "duplicate" => pub duplicate: bool,
        /// Authoritative task after processing the update
        "task" => pub task: TaskClientInfo,
    }

    /// Built-in tools available for the requested model, with their parameters and instructions.
    #[doc = experimental_type_docs!()]
    pub struct ToolList,
    pub struct ToolsListResult {
        /// List of available built-in tools with metadata
        "tools" => pub tools: Vec<Tool>,
    }

    /// Rust-owned built-in tool descriptors for the session.
    #[doc = experimental_type_docs!()]
    pub struct ToolsGetBuiltinDescriptorsResult,
    pub struct SessionToolsGetBuiltinDescriptorsResult {
        /// Built-in tool descriptors materialized for the session.
        "tools" => pub tools: Vec<BuiltinToolDescriptor>,
    }

    /// Current lightweight tool metadata snapshot for the session.
    #[doc = experimental_type_docs!()]
    pub struct ToolsGetCurrentMetadataResult,
    pub struct SessionToolsGetCurrentMetadataResult {
        /// Current tool metadata, or null when tools have not been initialized yet
        "tools" => pub tools: Option<Vec<CurrentToolMetadata>>,
    }

    /// Current configured subagent settings for the session, before resolving defaults or inheritance.
    #[doc = experimental_type_docs!()]
    pub struct ToolsGetSubagentSettingsResult,
    pub struct SessionToolsGetSubagentSettingsResult {
        /// Live subagent settings override, or current persisted settings when no override is active; null when no settings block exists
        "subagents" => pub subagents: Option<SubagentSettingsConfig>,
    }

    /// Batch of session events returned by a read, with cursor and continuation metadata.
    #[doc = experimental_type_docs!()]
    pub struct SessionsReadPersistedEventsResult,
    pub struct SessionEventLogReadResult {
        /// Opaque cursor for the next read. Pass back unchanged in the next read.cursor to continue from where this read left off. Always present, even when no events were returned. For a backward read this cursor pages toward OLDER events; keep passing `direction: backward` with it (the cursor is also self-describing, so backward paging continues correctly).
        "cursor" => pub cursor: String,
        /// Cursor status: 'ok' means the cursor was applied successfully. For session.eventLog.read, 'expired' means the cursor referred to an event that no longer exists in active history and the read fell back to a boundary of the remaining history: the beginning for a forward read or the newest window for a backward read. That fallback may overlap already rendered events, so active-session consumers should reset, rebase, or deduplicate before continuing. sessions.readPersistedEvents has stricter snapshot semantics: 'expired' returns an empty terminal page and never switches to a replacement journal generation. Other persisted-read I/O failures are RPC errors with diagnostics, not cursor expiry.
        "cursorStatus" => pub cursor_status: EventsCursorStatus,
        /// Session events for this batch, merged into a single stream in creation order: durable (persisted) events and ephemeral events interleave exactly as they were emitted. Set `includeEphemeral: false` to receive only durable events. Ephemeral events are never replayable once pruned from the in-memory ring, so a consumer that needs them should keep reading with a non-zero `waitMs`. For a backward (tail-first) read, the returned window contains persisted events only, still in chronological (oldest-to-newest) append order.
        "events" => pub events: Vec<SessionEvent>,
        /// True when more events are available in the read's direction. For a backward read, true means older persisted events remain before the returned window. A persisted-event page may contain fewer than `max` events because of its byte budget while still reporting hasMore true; continue according to this flag rather than the event count.
        "hasMore" => pub has_more: bool,
    }

    /// Wrapper for the singleton's current status.
    #[doc = experimental_type_docs!()]
    pub struct SessionsStartRemoteControlResult,
    pub struct SessionsSetRemoteControlSteeringResult,
    pub struct SessionsGetRemoteControlStatusResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
    }

    /// Folder trust check result.
    #[doc = experimental_type_docs!()]
    pub struct PermissionsFolderTrustCheckTrustResult,
    pub struct SessionPermissionsFolderTrustIsTrustedResult {
        /// Whether the folder is trusted
        "trusted" => pub trusted: bool,
    }

    /// Identifies the target session.
    #[doc = experimental_type_docs!()]
    pub struct SessionExtensionsInspectServiceParams,
    pub struct SessionExtensionsGetPolicyParams,
    pub struct SessionExtensionsListParams,
    pub struct SessionExtensionsReloadParams,
    pub struct SessionExtensionsReconcileParams,
    pub struct SessionPluginsListParams,
    pub struct SessionPluginsMarketplacesListParams,
    pub struct SessionPluginsGetDefaultsParams,
    pub struct SessionPluginsResolveActivationParams,
    pub struct SessionPluginsInspectInventoryParams,
    pub struct SessionNameGetParams,
    pub struct SessionModelGetCurrentParams,
    pub struct SessionModelGetSelectionPolicyParams,
    pub struct SessionModelClaimStartupDeprecationWarningsParams,
    pub struct SessionModelGetComplementaryCriticParams,
    pub struct SessionMcpIdeStateParams,
    pub struct SessionMcpListParams,
    pub struct SessionMcpListConfiguredParams,
    pub struct SessionMcpReloadParams,
    pub struct SessionMcpMoveLoadingToBackgroundParams,
    pub struct SessionMcpRemoveGitHubParams,
    pub struct SessionMcpGetToolTokenBreakdownParams,
    pub struct SessionMcpAppsGetHostContextParams,
    pub struct SessionMcpGetThirdPartyPolicyParams,
    pub struct SessionEventLogTailParams,
    pub struct SessionEventLogEvictParams,
    pub struct SessionRemoteDisableParams,
    pub struct SessionProvidersGetCatalogParams,
    pub struct SessionProvidersModelsListDiscoveredParams,
    pub struct SessionRetainViewParams,
    pub struct SessionSandboxGetEnforcementStatusParams,
    pub struct SessionSandboxGetCachedEnforcementStatusParams,
    pub struct SessionSandboxGetStateParams,
    pub struct SessionSandboxRegisterProxySecretsParams,
    pub struct SessionSandboxGetCredentialSuggestionsParams,
    pub struct SessionSandboxEnsureEnforcementAvailableParams,
    pub struct SessionCancelAllBackgroundAgentsParams,
    pub struct SessionGitHubAuthGetStatusParams,
    pub struct SessionGitHubAuthGetCurrentAuthInfoParams,
    pub struct SessionGitHubAuthResolveCurrentAuthInfoParams,
    pub struct SessionGitHubAuthApplyCurrentStateParams,
    pub struct SessionGitHubAuthClearCredentialsParams,
    pub struct SessionGitHubAuthGetAllAuthAvailableParams,
    pub struct SessionGitHubAuthWaitForStaffModeActivationParams,
    pub struct SessionAccountGetActiveParams,
    pub struct SessionAccountLastErrorsParams,
    pub struct SessionAccountLogoutParams,
    pub struct SessionCanvasListParams,
    pub struct SessionCanvasListOpenParams,
    pub struct SessionDynamicContextGetConfigParams,
    pub struct SessionModeGetParams,
    pub struct SessionPlanReadParams,
    pub struct SessionPlanDeleteParams,
    pub struct SessionPlanReadSqlTodosParams,
    pub struct SessionPlanReadSqlTodosWithDependenciesParams,
    pub struct SessionWorkspacesGetWorkspaceParams,
    pub struct SessionWorkspacesListFilesParams,
    pub struct SessionWorkspacesListCheckpointsParams,
    pub struct SessionWorkspacesReadAutopilotObjectiveParams,
    pub struct SessionWorkspacesDeleteAutopilotObjectiveParams,
    pub struct SessionWorkspacesAutopilotObjectiveExistsParams,
    pub struct SessionAutopilotObjectiveGetStateParams,
    pub struct SessionAutopilotEvaluateIdleContinuationParams,
    pub struct SessionCompletionsGetTriggerCharactersParams,
    pub struct SessionInstructionsGetSourcesParams,
    pub struct SessionInstructionsReloadParams,
    pub struct SessionCustomizationsReloadParams,
    pub struct SessionAgentGetCurrentParams,
    pub struct SessionAgentDeselectParams,
    pub struct SessionAgentReloadParams,
    pub struct SessionTasksListParams,
    pub struct SessionTasksRefreshParams,
    pub struct SessionTasksWaitForPendingParams,
    pub struct SessionTasksGetCurrentPromotableParams,
    pub struct SessionTasksPromoteCurrentToBackgroundParams,
    pub struct SessionSkillsListParams,
    pub struct SessionSkillsGetDefinitionsParams,
    pub struct SessionSkillsGetInvokedParams,
    pub struct SessionSkillsReloadParams,
    pub struct SessionSkillsGetDiagnosticsParams,
    pub struct SessionSkillsEnsureLoadedParams,
    pub struct SessionSkillsGetLoadedSnapshotParams,
    pub struct SessionSkillsInspectInventoryParams,
    pub struct SessionConnectorsGetCapabilitiesParams,
    pub struct SessionConnectorsGetAccountParams,
    pub struct SessionConnectorsGetStatusParams,
    pub struct SessionConnectorsWithdrawProjectionParams,
    pub struct SessionManagedSettingsGetCurrentSnapshotParams,
    pub struct SessionManagedSettingsEmitResolvedSnapshotParams,
    pub struct SessionManagedSettingsAwaitAppliedParams,
    pub struct SessionManagedSettingsAwaitPublishedParams,
    pub struct SessionManagedSettingsGetParams,
    pub struct SessionManagedSettingsRefreshParams,
    pub struct SessionManagedSettingsRecheckPolicyHelperParams,
    pub struct SessionProviderGetStatusParams,
    pub struct SessionProviderGetSelectedModelUsageStatusParams,
    pub struct SessionHostGetCallbackFileSinksParams,
    pub struct SessionHostWatchCloseParams,
    pub struct SessionLspStopParams,
    pub struct SessionToolsInitializeAndValidateParams,
    pub struct SessionToolsGetCurrentMetadataParams,
    pub struct SessionToolsGetSubagentSettingsParams,
    pub struct SessionTaskAnalyticsFlushBeforeExitParams,
    pub struct SessionTelemetryGetEngagementIdParams,
    pub struct SessionTelemetryReloadParams,
    pub struct SessionUiSnapshotParams,
    pub struct SessionPermissionsGetCapabilitiesParams,
    pub struct SessionPermissionsGetAllowAllParams,
    pub struct SessionPermissionsGetRequiredParams,
    pub struct SessionPermissionsAdditionalDirectoriesListParams,
    pub struct SessionMetadataSnapshotParams,
    pub struct SessionMetadataGetClientMetadataParams,
    pub struct SessionMetadataIsProcessingParams,
    pub struct SessionMetadataGetLiveMetadataParams,
    pub struct SessionMetadataActivityParams,
    pub struct SessionMetadataGetContextAttributionParams,
    pub struct SessionSettingsSnapshotParams,
    pub struct SessionHistoryListRewindPointsParams,
    pub struct SessionHistoryWasFileChangeTrackingActiveParams,
    pub struct SessionHistoryEnableFileChangeTrackingParams,
    pub struct SessionHistoryDisableFileChangeTrackingParams,
    pub struct SessionHistoryCancelBackgroundCompactionParams,
    pub struct SessionHistoryAbortManualCompactionParams,
    pub struct SessionHistorySummarizeForHandoffParams,
    pub struct SessionQueuePendingItemsParams,
    pub struct SessionQueueSnapshotParams,
    pub struct SessionQueueHasPendingParams,
    pub struct SessionQueueRemoveMostRecentParams,
    pub struct SessionQueueClearParams,
    pub struct SessionQueueEnqueueResumePendingParams,
    pub struct SessionQueueProcessParams,
    pub struct SessionUsageGetMetricsParams,
    pub struct SessionNextActionPredictionSuggestParams,
    pub struct SessionVisibilityGetParams,
    pub struct SessionScheduleListParams,
    pub struct SessionScheduleHydrateParams,
    pub struct SessionScheduleHasSelfPacedParams,
    pub struct SessionPrAutoStatusParams,
    pub struct SessionCafeMetricsAttachParams,
    pub struct SessionCafeMetricsDetachParams,
    pub struct SessionResearchListReportsParams,
    pub struct SessionFsSqliteExistsParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
    }

    /// Identifies the target session.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionExtensionsGetHostStateParams,
    pub(crate) struct SessionExtensionsShutdownParams,
    pub(crate) struct SessionModelIsAutoAvailableForPickerParams,
    pub(crate) struct SessionModelListWatchOpenParams,
    pub(crate) struct SessionCustomizationsGetPolicyParams,
    pub(crate) struct SessionAgentGetAvailableSnapshotParams,
    pub(crate) struct SessionCapabilitiesGetLocalParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
    }

    /// Update availability without installation or checkout mutation. An error means availability is unknown.
    #[doc = experimental_type_docs!()]
    pub struct SessionPluginsMarketplacesCheckUpdateResult,
    pub struct SessionPluginsCheckUpdateResult {
        /// Explanation when availability cannot be established.
        "error" if is_none => pub error: Option<String>,
        /// Installed plugin version, when known.
        "installedVersion" if is_none => pub installed_version: Option<String>,
        /// Cached catalog version, when known.
        "latestVersion" if is_none => pub latest_version: Option<String>,
        /// True when a marketplace has no cached checkout yet.
        "notFetched" if is_none => pub not_fetched: Option<bool>,
        /// True only when the probe establishes an available update.
        "updateAvailable" => pub update_available: bool,
    }

    /// Utility generation outcome under the session's model and credential policy.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionNameGenerateResult,
    pub(crate) struct SessionModelRefinePromptResult {
        /// Whether generation produced a value.
        #[doc(hidden)]
        "kind" => pub(crate) kind: UtilityPromptResultKind,
        /// User-facing explanation, when the requested operation needs one.
        "message" if is_none => pub message: Option<String>,
        /// Generated value, or absent when the utility model is unavailable.
        "value" if is_none => pub value: Option<String>,
    }

    /// The model identifier active on the session after the switch.
    #[doc = experimental_type_docs!()]
    pub struct SessionModelSwitchToResult,
    pub struct SessionModelApplyStartupOverlayResult {
        /// Compaction confirmation projection when status is confirmation_required
        "confirmation" if is_none => pub confirmation: Option<ModelSwitchConfirmation>,
        /// True when the switch was deferred (enqueued as a cancellable `/model` command) because a turn was active or another model change was already queued, rather than applied immediately. When true, the session's live model is unchanged until the queued change drains.
        "deferred" if is_none => pub deferred: Option<bool>,
        /// Deprecation warnings associated with the selected model or options.
        "deprecationWarnings" if is_none => pub deprecation_warnings: Option<Vec<String>>,
        /// User-facing outcome message for the model switch.
        "message" if is_none => pub message: Option<String>,
        /// Currently active model identifier after the switch
        "modelId" if is_none => pub model_id: Option<String>,
        /// Authoritative model and Auto preference state after an immediate switch. For deferred switches this remains the current state until the queued change drains.
        "modelState" if is_none => pub model_state: Option<CurrentModel>,
        /// Persistence failure encountered after applying the model switch.
        "persistenceError" if is_none => pub persistence_error: Option<String>,
        /// Stable queue item identifier when this request was enqueued. Remains present if the item drains before the response is returned.
        "queueId" if is_none => pub queue_id: Option<String>,
        /// Lifecycle result for the requested switch
        "status" if is_none => pub status: Option<String>,
        /// User-facing warning produced while applying the model switch.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Immediate acknowledgement and Auto preference snapshot after a switch request. This result never implies that a pending preference committed.
    #[doc = experimental_type_docs!()]
    pub struct SessionModelSwitchAutoTierResult,
    pub struct SessionModelSwitchFusionTierResult {
        /// Auto preference currently claimed by an in-progress activation. Null means the activation is returning to provider-default routing.
        "activatingAutoTier" if is_none => pub activating_auto_tier: Option<AutoTier>,
        /// Auto preference currently committed for the session.
        "effectiveAutoTier" if is_none => pub effective_auto_tier: Option<AutoTier>,
        /// Copilot Fusion tier that effectiveAutoTier serves, resolved from the session's Auto tier metadata. An open string: known values include `standard`, `high`, and `max`; other provider-defined values may appear. Omitted when no Auto preference is committed, it is not a Fusion tier, or Auto metadata has not been discovered (for example after cold resume, before session.model.list). Fusion fields cover only effective and pending preferences; resolve activatingAutoTier and supersededAutoTier against auto.tiers[].fusionTier from session.model.list.
        "effectiveFusionTier" if is_none => pub effective_fusion_tier: Option<String>,
        /// Latest unclaimed Auto preference waiting for a future user turn.
        "pendingAutoTier" if is_none => pub pending_auto_tier: Option<AutoTier>,
        /// Copilot Fusion tier that pendingAutoTier serves, resolved from the session's Auto tier metadata. An open string: known values include `standard`, `high`, and `max`; other provider-defined values may appear. Omitted when no preference is pending, it is not a Fusion tier, or Auto metadata has not been discovered (for example after cold resume, before session.model.list).
        "pendingFusionTier" if is_none => pub pending_fusion_tier: Option<String>,
        /// Immediate request status. `pending` means accepted but not committed.
        "status" => pub status: ModelSwitchAutoTierStatus,
        /// Earlier unclaimed preference replaced by this request. This can be present with either status, including when selecting the effective preference cancels pending work.
        "supersededAutoTier" if is_none => pub superseded_auto_tier: Option<AutoTier>,
    }

    /// The session's model selection and the display facts derived from it.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionModelGetStatusResult,
    pub(crate) struct SessionModelInitializeSelectionResult {
        /// Whether the account can select Auto.
        "autoModeAvailable" => pub auto_mode_available: bool,
        /// Fingerprint of the billing account, stable across token refreshes.
        "autoModeBillingAuthIdentity" if is_none => pub auto_mode_billing_auth_identity: Option<String>,
        /// Whether the Auto billing lookup failed.
        "autoModeDiscountLookupFailed" => pub auto_mode_discount_lookup_failed: bool,
        /// Rounded Auto discount percent from live billing.
        "autoModeDiscountPercent" if is_none => pub auto_mode_discount_percent: Option<f64>,
        /// Unrounded fractional Auto discount from live billing, never a catalog fallback.
        "autoModeDiscountRate" if is_none => pub auto_mode_discount_rate: Option<f64>,
        /// Whether live Auto billing resolved for the current account, also without a discount.
        "autoModeDiscountResolved" => pub auto_mode_discount_resolved: bool,
        /// Model that Auto routed to.
        "autoModeResolvedModel" if is_none => pub auto_mode_resolved_model: Option<String>,
        /// Committed Auto tier. Omitted for provider-default routing.
        "autoTier" if is_none => pub auto_tier: Option<String>,
        /// Context tier of the selection.
        "contextTier" if is_none => pub context_tier: Option<String>,
        /// One-time warning when the requested model was replaced.
        "fallbackMessage" if is_none => pub fallback_message: Option<String>,
        /// One-time warning when the requested reasoning effort was rejected.
        "invalidReasoningEffortMessage" if is_none => pub invalid_reasoning_effort_message: Option<String>,
        /// Whether the selected model is Auto.
        "isAuto" => pub is_auto: bool,
        /// Error text when a configured provider offers no supported model.
        "missingModelMessage" if is_none => pub missing_model_message: Option<String>,
        /// Model label for a status line, empty when no model is selected.
        "modelDisplay" => pub model_display: String,
        /// Requested Auto tier that a later turn commits.
        "pendingAutoTier" if is_none => pub pending_auto_tier: Option<String>,
        /// False while the session's model catalog is not loaded yet.
        "ready" => pub ready: bool,
        /// Reasoning effort of the selection.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Selected model identifier.
        "selectedModel" if is_none => pub selected_model: Option<String>,
        /// Provider of the selected model.
        "selectedProviderId" if is_none => pub selected_provider_id: Option<String>,
    }

    /// A model-list watch that the calling connection opened on the session.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionModelListWatchNextOutcomeParams,
    pub(crate) struct SessionModelListWatchStartCopilotFreeActivationParams,
    pub(crate) struct SessionModelListWatchNextActivationStatusParams,
    pub(crate) struct SessionModelListWatchCloseParams {
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
    }

    /// Indicates whether the pending MCP OAuth response was accepted.
    #[doc = experimental_type_docs!()]
    pub struct SessionMcpOauthHandlePendingRequestResult,
    pub struct SessionMcpOauthRespondResult {
        /// Whether the response was accepted. False if the request was unknown, timed out, or already resolved.
        "success" => pub success: bool,
    }

    /// Correlation identity reserved before an effectful authentication request.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionMcpOauthPrepareFlowParams,
    pub(crate) struct SessionMcpOauthCancelFlowParams {
        /// Host-chosen identity, unique within this session requester.
        "flowId" => pub flow_id: String,
    }

    /// A narrow token-validity query against the chosen credential owner.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SessionMcpOauthHasValidTokensParams,
    pub(crate) struct SessionMcpOauthTryRefreshTokensParams {
        /// Runtime OAuth credential key.
        "storeKey" => pub store_key: String,
        /// Preserve hostless credential and account selection.
        "sessionless" if is_none => pub sessionless: Option<bool>,
        /// Credential owner. Omission uses the authoritative session store.
        "store" if is_none => pub store: Option<McpOauthFlowStore>,
        /// Static client identity required for refresh, when configured.
        "staticClientConfig" if is_none => pub static_client_config: Option<McpOauthFlowStaticClientConfig>,
    }

    /// Result of sending a user message
    #[doc = experimental_type_docs!()]
    pub struct SessionRemoteSendWithAdmissionResult,
    pub struct SessionSendResult {
        /// Unique identifier assigned to the message
        "messageId" => pub message_id: String,
    }

    /// Managed sandbox enforcement state for a session.
    #[doc = experimental_type_docs!()]
    pub struct SessionSandboxGetEnforcementStatusResult,
    pub struct SessionSandboxGetCachedEnforcementStatusResult {
        /// Whether an enforcement failure has permanently blocked the session.
        "blocked" => pub blocked: bool,
        /// The first sandbox enforcement failure that blocked the session.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the effective managed policy requires an available sandbox backend.
        "required" => pub required: bool,
    }

    /// Effective session policy and runtime-owned session choices.
    #[doc = experimental_type_docs!()]
    pub struct SessionSandboxGetStateResult,
    pub struct SessionSandboxResetSessionChoicesResult {
        /// Whether queued sandbox bypass requests may use this session opt-out.
        "autoApproveBypass" => pub auto_approve_bypass: bool,
        /// Effective sandbox configuration after managed composition.
        "config" => pub config: serde_json::Value,
        /// Exact runtime attribution of the effective sandbox choice.
        "configSource" => pub config_source: String,
        /// Whether this session holds an authorized or local session opt-out.
        "disabledForSession" => pub disabled_for_session: bool,
        /// Runtime incarnation of the live session.
        "incarnation" => pub incarnation: i64,
        /// Monotonic revision of this live session's sandbox projection.
        "revision" => pub revision: i64,
        /// Explicit session enable choice, when one exists.
        "sessionOverride" => pub session_override: Option<bool>,
    }

    /// Result of accepting a sandbox path grant.
    #[doc = experimental_type_docs!()]
    pub struct SessionSandboxGrantPathForRequestResult,
    pub struct SessionSandboxGrantPathWithoutRerunForRequestResult {
        /// Whether this call resolved the pending request and added the path to the session's sandbox policy.
        "success" => pub success: bool,
    }

    /// Complete current or terminal workflow run envelope.
    #[doc = experimental_type_docs!()]
    pub struct SessionWorkflowRunResult,
    pub struct SessionWorkflowRunFromToolResult,
    pub struct SessionWorkflowGetRunResult,
    pub struct SessionWorkflowCancelResult,
    pub struct SessionWorkflowPauseResult {
        /// One-based execution attempt represented by this envelope. Absent before the first attempt starts or when returned by an older runtime.
        "attempt" if is_none => pub attempt: Option<i64>,
        /// Error message for an errored run.
        "error" if is_none => pub error: Option<String>,
        /// Machine-readable failure details for a halted or errored run.
        "failure" if is_none => pub failure: Option<serde_json::Value>,
        /// Structured pause initiator metadata for a paused attempt.
        "pauseInfo" if is_none => pub pause_info: Option<serde_json::Value>,
        /// Reason for a halted or cancelled run.
        "reason" if is_none => pub reason: Option<String>,
        /// Completed workflow result.
        "result" if is_none => pub result: Option<serde_json::Value>,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
        /// Partial journal and progress snapshot for a halted, cancelled, or errored run.
        "snapshot" if is_none => pub snapshot: Option<serde_json::Value>,
        /// Current or terminal workflow run status.
        "status" => pub status: WorkflowRunStatus,
    }

    /// Resolved persisted workflow identity and resumed run envelope.
    #[doc = experimental_type_docs!()]
    pub struct SessionWorkflowResumeResult,
    pub struct SessionWorkflowResumeFromToolResult {
        /// Terminal resumed run envelope.
        "run" => pub run: WorkflowRunResult,
        /// Persisted workflow name resolved for the resumed run.
        "workflowName" => pub workflow_name: String,
    }

    /// Current service state, without configuration documents or credentials.
    #[doc = experimental_type_docs!()]
    pub struct SessionFeatureFlagsConfigureResult,
    pub struct SessionFeatureFlagsUpdateResult {
        /// Whether the service remains active.
        "active" => pub active: bool,
        /// Latest nonempty assignment context.
        "assignmentContext" if is_none => pub assignment_context: Option<String>,
        /// Organization targeting derived from the authenticated account.
        "autoApprovalTargeted" => pub auto_approval_targeted: bool,
        /// Validated instruction-retrieval arm, when present.
        "dynamicInstructionsRetrievalArm" if is_none => pub dynamic_instructions_retrieval_arm: Option<String>,
        /// Effective experiment values.
        "expFlags" => pub exp_flags: HashMap<String, serde_json::Value>,
        /// Whether the current audience assignment has resolved.
        "expResponseResolved" => pub exp_response_resolved: bool,
        /// Static flags after availability, environment, settings, and explicit overrides.
        "flags" => pub flags: HashMap<String, bool>,
        /// Original runtime interpretation of the GPT default-model treatment.
        "gptDefaultModelEnabled" => pub gpt_default_model_enabled: bool,
        /// Original runtime interpretation of the reasoning-summary treatment.
        "reasoningSummariesArm" => pub reasoning_summaries_arm: FeatureFlagReasoningSummariesArm,
        /// Original assignment document, including its optional fields.
        "response" => pub response: serde_json::Value,
        /// Service revision, with unsigned 32-bit wraparound.
        "revision" => pub revision: i64,
        /// Latest nonempty secondary assignment context.
        "secondaryAssignmentContext" if is_none => pub secondary_assignment_context: Option<String>,
        /// Decimal instance identity, without integer precision loss.
        "serviceId" => pub service_id: String,
    }

    pub struct SessionWorkspacesGetWorkspaceResultWorkspace,
    pub struct SessionWorkspacesUpdateMetadataResultWorkspace,
    pub struct SessionWorkspacesEnsureResultWorkspace,
    pub struct SessionWorkspacesTruncateSummariesResultWorkspace {
        /// Current Git branch.
        "branch" if is_none => pub branch: Option<String>,
        /// Whether the per-session Chronicle upgrade prompt was dismissed for the workspace.
        "chronicle_sync_dismissed" if is_none => pub chronicle_sync_dismissed: Option<bool>,
        /// Name of the client that created the workspace.
        "client_name" if is_none => pub client_name: Option<String>,
        /// Timestamp when the workspace was created.
        "created_at" if is_none => pub created_at: Option<String>,
        /// Current working directory associated with the workspace.
        "cwd" if is_none => pub cwd: Option<String>,
        /// Git repository root associated with the workspace.
        "git_root" if is_none => pub git_root: Option<String>,
        /// Allowed values for the `WorkspacesWorkspaceDetailsHostType` enumeration.
        "host_type" if is_none => pub host_type: Option<WorkspacesWorkspaceDetailsHostType>,
        /// Stable workspace identifier.
        "id" => pub id: String,
        /// Most recent Mission Control event identifier observed for the workspace.
        "mc_last_event_id" if is_none => pub mc_last_event_id: Option<String>,
        /// Mission Control session identifier associated with the workspace.
        "mc_session_id" if is_none => pub mc_session_id: Option<String>,
        /// Mission Control task identifier associated with the workspace.
        "mc_task_id" if is_none => pub mc_task_id: Option<String>,
        /// Workspace display name.
        "name" if is_none => pub name: Option<String>,
        /// Whether the workspace session can be steered remotely.
        "remote_steerable" if is_none => pub remote_steerable: Option<bool>,
        /// Repository identifier associated with the workspace.
        "repository" if is_none => pub repository: Option<String>,
        /// Number of persisted summaries in the workspace.
        "summary_count" if is_none => pub summary_count: Option<i64>,
        /// Timestamp when the workspace was last updated.
        "updated_at" if is_none => pub updated_at: Option<String>,
        /// Whether the workspace name was explicitly chosen by the user.
        "user_named" if is_none => pub user_named: Option<bool>,
    }

    /// Diagnostics from reloading skill definitions, with warnings and errors as separate lists.
    #[doc = experimental_type_docs!()]
    pub struct SessionSkillsReloadResult,
    pub struct SessionSkillsGetDiagnosticsResult {
        /// Errors emitted while loading skills (e.g. skills that failed to load entirely)
        "errors" => pub errors: Vec<String>,
        /// Warnings emitted while loading skills (e.g. skills that loaded but had issues)
        "warnings" => pub warnings: Vec<String>,
    }

    /// Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included.
    #[doc = experimental_type_docs!()]
    pub struct SessionConnectorsGetStatusResult,
    pub struct SessionConnectorsReconcileResult,
    pub struct SessionConnectorsReconcileForStartupResult,
    pub struct SessionConnectorsWithdrawProjectionResult {
        /// Opaque account selection pinned to this session, when one has been selected.
        "accountId" if is_none => pub account_id: Option<String>,
        /// Connector API contract version.
        "apiVersion" => pub api_version: i64,
        /// Exact selected account and stable scope requiring an authorization update, when proven by the Connector service.
        "authorizationRequirement" if is_none => pub authorization_requirement: Option<ConnectorAuthorizationRequirement>,
        /// Current feature and session availability.
        "availability" => pub availability: ConnectorAvailability,
        /// Latest validated catalog snapshot, when available.
        "catalog" if is_none => pub catalog: Option<ConnectorCatalogResult>,
        /// Exact selected account that must choose which account pays for Copilot, when proven by the Connector service. All Connector calls are blocked until the payer is chosen.
        "payerSelectionRequirement" if is_none => pub payer_selection_requirement: Option<ConnectorPayerSelectionRequirement>,
        /// Number of active opaque connection continuations.
        "pendingConnections" => pub pending_connections: i64,
        /// Live MCP status for every Connector-owned runtime server.
        "runtimeServers" => pub runtime_servers: Vec<ConnectorRuntimeStatus>,
        /// Exact selected account requiring single sign-on (SSO) authorization, when proven by the Connector service. All Connector calls are blocked until the credential is authorized or replaced.
        "ssoRequirement" if is_none => pub sso_requirement: Option<ConnectorSsoRequirement>,
    }

    /// Validated Connector catalog snapshot cached by the session.
    #[doc = experimental_type_docs!()]
    pub struct SessionConnectorsListResult,
    pub struct SessionConnectorsRefreshResult {
        /// Validated catalog entries in service order.
        "connectors" => pub connectors: Vec<ConnectorCatalogEntry>,
        /// Unix epoch milliseconds when this snapshot was accepted.
        "refreshedAtMs" => pub refreshed_at_ms: i64,
        /// Monotonically increasing session-local catalog revision.
        "revision" => pub revision: i64,
    }

    /// Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes.
    #[doc = experimental_type_docs!()]
    pub struct SessionManagedSettingsGetResult,
    pub struct SessionManagedSettingsRefreshResult {
        /// Whether an explicit enterprise policy restriction disables bypass-permissions ("yolo") mode for this session. Deny-wins across layers; an unresolved policy does not force this on by itself.
        "bypassPermissionsDisabled" => pub bypass_permissions_disabled: bool,
        /// Whether a session-local permissions layer injected by the SDK host was present
        "clientManaged" if is_none => pub client_managed: Option<bool>,
        /// Whether an actual device MDM/plist/registry/file managed-settings layer was present
        "deviceManaged" => pub device_managed: bool,
        /// Whether managed policy could not be determined (e.g. a failed server fetch) and unresolved-policy safeguards remain active. This does not by itself disable bypass-permissions; `bypassPermissionsDisabled` reports only an explicit policy restriction.
        "failClosed" => pub fail_closed: bool,
        /// The setting keys under enterprise management in the effective managed settings (e.g. `model`, `enabledPlugins`, `permissions`). Empty when no managed settings are in force.
        "managedKeys" => pub managed_keys: Vec<String>,
        /// Whether at least two managed sources supplied permission allowlists, so enforcement intersects them and the flattened settings payload omits `permissions.allow`.
        "permissionsAllowIntersected" if is_none => pub permissions_allow_intersected: Option<bool>,
        /// Reusable retained managed permission policy for managedSettings.permissions.evaluate, including source composition and session-local injection. Provided by live session snapshots; absent in older events. Refresh the context when managed policy changes.
        "permissionsContext" if is_none => pub permissions_context: Option<ManagedPermissionsContext>,
        /// Explicit Policy Helper structured-failure and recheck capabilities supported by this runtime.
        "policyHelperCapabilities" if is_none => pub policy_helper_capabilities: Option<PolicyHelperCapabilities>,
        /// User-facing warnings the Policy Helper reported with the helper-derived policy in this snapshot. Read only when policyHelperCapabilities.diagnostics is true. Diagnostics never change which managed settings apply.
        "policyHelperDiagnostics" if is_none => pub policy_helper_diagnostics: Option<Vec<PolicyHelperDiagnostic>>,
        /// The latest unresolved Policy Helper failure for this exact policy context. It remains present across retained-policy refresh failures and clears only after fresh success or authoritative removal.
        "policyHelperFailure" if is_none => pub policy_helper_failure: Option<PolicyHelperFailure>,
        /// Whether the policy-helper managed-settings layer was present. The policy helper is the weakest channel: it fills keys no enterprise source set and can never replace one.
        "policyHelperManaged" if is_none => pub policy_helper_managed: Option<bool>,
        /// Whether the effective sandbox policy forces the sandbox on *only* because managed policy could not be determined, rather than because the policy requires it. Lets clients tell a user whose `--no-sandbox` was overridden that the sandbox stayed on as a fail-closed fallback, instead of attributing it to an administrator who set no such policy.
        "sandboxEnabledByUndeterminedPolicy" if is_none => pub sandbox_enabled_by_undetermined_policy: Option<bool>,
        /// Whether the server (account/org) managed-settings layer was present
        "serverManaged" => pub server_managed: bool,
        /// The effective (resolved) managed settings values, so clients can render exactly what is enforced. Absent when no managed policy is in force.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
        /// Channel summary: `server`, `device`, `client`, or `policyHelper` when exactly one channel contributed; `mixed` when multiple channels contributed; otherwise `none`. Consult the per-channel booleans for exact provenance.
        "source" => pub source: ManagedSettingsResolvedSource,
    }

    /// Credential-free provider configuration status for the selected model.
    #[doc = experimental_type_docs!()]
    pub struct SessionProviderGetStatusResult,
    pub struct SessionProviderGetSelectedModelUsageStatusResult {
        /// Whether the selected model uses a custom provider instead of requiring GitHub authentication.
        "hasCustomProvider" => pub has_custom_provider: bool,
    }

    /// Indicates whether the elicitation response was accepted; false if it was already resolved by another client.
    #[doc = experimental_type_docs!()]
    pub struct SessionUiHandlePendingElicitationResult,
    pub struct SessionUiHandleHumanAskUserResult {
        /// Whether the response was accepted. False if the request was already resolved by another client.
        "success" => pub success: bool,
    }

    /// Indicates whether the pending UI request was resolved by this call.
    #[doc = experimental_type_docs!()]
    pub struct SessionUiHandlePendingUserInputResult,
    pub struct SessionUiHandleHumanUserInputResult,
    pub struct SessionUiHandlePendingSamplingResult,
    pub struct SessionUiHandlePendingAutoModeSwitchResult,
    pub struct SessionUiHandlePendingSessionLimitsExhaustedResult,
    pub struct SessionUiHandlePendingExitPlanModeResult,
    pub struct SessionUiHandleHumanExitPlanModeResult {
        /// True if the request was still pending and was resolved by this call. False if the request ID was unknown, already resolved by another client (e.g. GitHub), expired, or otherwise no longer pending.
        "success" => pub success: bool,
    }

    /// Result of editing a queued message.
    #[doc = experimental_type_docs!()]
    pub struct SessionQueueUpdateTextResult,
    pub struct SessionQueueAppendSteeringResult {
        /// True when the stored text changed.
        "updated" => pub updated: bool,
    }

    /// Indicates whether a user-facing pending item was removed.
    #[doc = experimental_type_docs!()]
    pub struct SessionQueueRemoveMostRecentResult,
    pub struct SessionQueueConsumeSystemNotificationsResult {
        /// True if a user-facing pending item was removed (LIFO across both queues); false when no removable items remained.
        "removed" => pub removed: bool,
    }

    /// Result of registering or re-arming a scheduled prompt.
    #[doc = experimental_type_docs!()]
    pub struct SessionScheduleAddResult,
    pub struct SessionScheduleAddCronResult,
    pub struct SessionScheduleAddAtResult,
    pub struct SessionScheduleAddSelfPacedResult,
    pub struct SessionScheduleRearmSelfPacedResult {
        /// The registered or updated schedule entry.
        "entry" if is_none => pub entry: Option<ScheduleEntry>,
        /// User-facing validation error, when registration failed.
        "error" if is_none => pub error: Option<String>,
    }

    /// Current status of the session's runtime-owned pull request automation controller.
    #[doc = experimental_type_docs!()]
    pub struct SessionPrAutoStartResult,
    pub struct SessionPrAutoStatusResult {
        /// Whether a pull request automation controller is currently active.
        "active" => pub active: bool,
        /// Reason the controller is blocked, when state is blocked.
        "blockedReason" if is_none => pub blocked_reason: Option<String>,
        /// Target goal for the watched pull request, when configured.
        "goal" if is_none => pub goal: Option<PrAutoGoal>,
        /// Most recently observed pull request head commit SHA.
        "headSha" if is_none => pub head_sha: Option<String>,
        /// Configured user prompt or extra instructions for the active controller, when provided.
        "instructions" if is_none => pub instructions: Option<String>,
        /// Pull request number, when configured.
        "number" if is_none => pub number: Option<i64>,
        /// Repository owner for the watched pull request, when configured.
        "owner" if is_none => pub owner: Option<String>,
        /// Repository name for the watched pull request, when configured.
        "repo" if is_none => pub repo: Option<String>,
        /// Current lifecycle state of the controller.
        "state" => pub state: PrAutoState,
        /// Concise human-readable status summary.
        "summary" if is_none => pub summary: Option<String>,
        /// Current wake transport mode.
        "transportMode" if is_none => pub transport_mode: Option<PrAutoTransportMode>,
    }
}
