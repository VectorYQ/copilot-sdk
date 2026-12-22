//! Auto-generated from api.schema.json — do not edit manually.

#![allow(clippy::large_enum_variant)]
#![allow(deprecated)]
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(rustdoc::invalid_html_tags)]

use std::collections::HashMap;

pub(crate) use lifecycle_diagnostics::LifecycleDiagnosticEvent;
use serde::{Deserialize, Serialize};
pub use session_events::{
    AbortReason, AgentModelPolicy, AssistedApprovalAssessment, AutoTier, BlockedPermissionAction,
    ContextTier, EscalationTarget, FusionFeedbackResponse, IdeConnectedInfo, IdeSelection,
    IndexedSearchState, ManagedPermissionsContext, ManagedSettingsResolvedSource,
    McpOauthHttpResponse, McpOauthWWWAuthenticateParams, McpServerMetadata, McpServerSource,
    McpServerStatus, McpSkillOrigin, ModelChangeSource, ModelProviderKind, ModelProviderRef,
    OmittedBinaryOmittedReason, PermissionApprovalPolicy, PermissionDecisionSource, PermissionMode,
    PermissionPromptRequest, PermissionRule, PermissionSandboxPathGrant, PolicyHelperCapabilities,
    PolicyHelperDiagnostic, PolicyHelperFailure, ProviderQuotaState, ReasoningSummary,
    RemediationAction, SensitivityLabel, ServiceTierOptions, SessionLimitsConfig, SessionMode,
    ShutdownType, SkillSource, TaskBlocker, TaskCompletionOutcome, UsageGetMetricsResult,
    UserInputImageAttachment, UserToolSessionApproval, Verbosity,
};

use super::api_domain_shared::*;
use crate::generated::{lifecycle_diagnostics, session_events};
use crate::types::{RequestId, SessionEvent, SessionId};

/// The stored sandbox settings to resolve against the defaults.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxApplyDefaultsRequest {
    /// The sandbox settings as stored in the settings file. An empty object resolves to the defaults alone.
    pub stored: serde_json::Value,
}
crate::record_serde::wire_record!(SandboxApplyDefaultsRequest { stored: "stored" });

/// Verbatim authored path lists for one OS branch under userPolicy.filesystem.platforms.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxAuthoredFilesystemPlatform {
    /// Authored denied paths for this OS branch, if the key is present.
    pub denied_paths: Option<Vec<String>>,
    /// Authored enumerate-only paths for this OS branch, if the key is present.
    pub enumerate_paths: Option<Vec<String>>,
    /// Authored read-only paths for this OS branch, if the key is present.
    pub readonly_paths: Option<Vec<String>>,
    /// Authored read/write paths for this OS branch, if the key is present.
    pub readwrite_paths: Option<Vec<String>>,
}
crate::record_serde::wire_record!(SandboxAuthoredFilesystemPlatform { denied_paths: "deniedPaths" if is_none, enumerate_paths: "enumeratePaths" if is_none, readonly_paths: "readonlyPaths" if is_none, readwrite_paths: "readwritePaths" if is_none });

/// Verbatim authored OS branches under userPolicy.filesystem.platforms.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxAuthoredFilesystemPlatforms {
    /// Authored Linux filesystem path overrides, if present.
    pub linux: Option<SandboxAuthoredFilesystemPlatform>,
    /// Authored macOS filesystem path overrides, if present.
    pub macos: Option<SandboxAuthoredFilesystemPlatform>,
    /// Authored Windows filesystem path overrides, if present.
    pub windows: Option<SandboxAuthoredFilesystemPlatform>,
}
crate::record_serde::wire_record!(SandboxAuthoredFilesystemPlatforms { linux: "linux" if is_none, macos: "macos" if is_none, windows: "windows" if is_none });

/// Verbatim authored userPolicy.filesystem projection preserving missing keys vs explicit empty arrays.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxAuthoredFilesystem {
    /// Authored shared denied paths, if the key is present.
    pub denied_paths: Option<Vec<String>>,
    /// Authored shared enumerate-only paths, if the key is present.
    pub enumerate_paths: Option<Vec<String>>,
    /// Authored per-OS filesystem overrides under userPolicy.filesystem.platforms, if present.
    pub platforms: Option<SandboxAuthoredFilesystemPlatforms>,
    /// Authored shared read-only paths, if the key is present.
    pub readonly_paths: Option<Vec<String>>,
    /// Authored shared read/write paths, if the key is present.
    pub readwrite_paths: Option<Vec<String>>,
}
crate::record_serde::wire_record!(SandboxAuthoredFilesystem { denied_paths: "deniedPaths" if is_none, enumerate_paths: "enumeratePaths" if is_none, platforms: "platforms" if is_none, readonly_paths: "readonlyPaths" if is_none, readwrite_paths: "readwritePaths" if is_none });

/// Sandbox configurations to compare under runtime identity rules.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxConfigsEqualParams {
    /// Previous configuration. Absent means no sandbox.
    pub a: Option<serde_json::Value>,
    /// New configuration. Absent means no sandbox.
    pub b: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxConfigsEqualParams { a: "a" if is_none, b: "b" if is_none });

/// The result of atomically consuming the user's first-enable sandbox marker.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxConsumeOnboardingResult {
    /// True only when this call first records that the user saw sandbox onboarding. False when a previous call or sandbox enable command already recorded the marker.
    pub first_enable: bool,
}
crate::record_serde::wire_record!(SandboxConsumeOnboardingResult {
    first_enable: "firstEnable"
});

/// Possible unconfigured secrets in the sandbox shell environment, sorted by variable name, with no secret values.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxCredentialSuggestionsResult {
    /// Candidates for user review. Empty when sandboxing is disabled or no unconfigured candidates are present.
    pub suggestions: Vec<SandboxCredentialSuggestion>,
}
crate::record_serde::wire_record!(SandboxCredentialSuggestionsResult {
    suggestions: "suggestions"
});

/// Request to disable sandboxing for the current session while resolving an active sandbox-bypass permission prompt.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxDisableForSessionRequest {
    /// Optional attribution for the permission decision. A claim that a person decided (`source` `human_response`) counts only from the session's authenticated owning connection or the in-process host.
    pub decision_context: Option<PermissionDecisionContext>,
    /// Identifier of the exact pending sandbox-bypass permission request that authorized the session opt-out.
    pub request_id: RequestId,
}
crate::record_serde::wire_record!(SandboxDisableForSessionRequest { decision_context: "decisionContext" if is_none, request_id: "requestId" });

/// Result of attempting to disable sandboxing for the current session.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxDisableForSessionResult {
    /// The authoritative sandbox enabled state after the operation.
    pub enabled: bool,
    /// Whether this call resolved the pending request and applied the session opt-out.
    pub success: bool,
}
crate::record_serde::wire_record!(SandboxDisableForSessionResult {
    enabled: "enabled",
    success: "success"
});

/// The documentation URL a host cites when it declines or downgrades a sandbox setting.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxDocsUrlResult {
    /// Documentation URL describing the sandbox and the settings that control it.
    pub url: String,
}
crate::record_serde::wire_record!(SandboxDocsUrlResult { url: "url" });

/// A sandbox config and the per-feature routing flag to resolve it for.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxEffectiveForOptionalParams {
    /// The routing flag naming the feature being launched, such as `sandboxMcpServers` or `sandboxLspServers`.
    pub routing_flag: String,
    /// The session's resolved `sandbox` slice. Omitted when the host has none, which yields a disabled sandbox rather than an error.
    pub sandbox: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxEffectiveForOptionalParams { routing_flag: "routingFlag", sandbox: "sandbox" if is_none });

/// The sandbox a named feature actually launches under.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxEffectiveForOptionalResult {
    /// The effective sandbox config for the requested feature, or a disabled sandbox when the feature is routed out of it.
    pub sandbox_json: serde_json::Value,
}
crate::record_serde::wire_record!(SandboxEffectiveForOptionalResult {
    sandbox_json: "sandboxJson"
});

/// One slash command, as typed, to test against the enforcement-block allowlist.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxEnforcementCommandAllowedParams {
    /// The command's arguments, in order. Pass an empty array for a bare command: several entries in the allowlist admit the bare form and refuse every argument.
    pub args: Vec<String>,
    /// The command name as the user typed it, with or without its leading slash.
    pub command_name: String,
}
crate::record_serde::wire_record!(SandboxEnforcementCommandAllowedParams {
    args: "args",
    command_name: "commandName"
});

/// Managed sandbox enforcement state for a session.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxEnforcementStatus {
    /// Whether an enforcement failure has permanently blocked the session.
    pub blocked: bool,
    /// The first sandbox enforcement failure that blocked the session.
    pub reason: Option<String>,
    /// Whether the effective managed policy requires an available sandbox backend.
    pub required: bool,
}
crate::record_serde::wire_record!(SandboxEnforcementStatus { blocked: "blocked", reason: "reason" if is_none, required: "required" });

/// One file-picker suggestion offered up for the sandbox filesystem check.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPickerCandidate {
    /// Whether the suggestion is a directory. A directory the policy does not itself allow may still be needed as a waypoint to an allowed subtree.
    pub is_directory: bool,
    /// Absolute path the suggestion would attach.
    pub path: String,
}
crate::record_serde::wire_record!(SandboxPickerCandidate {
    is_directory: "isDirectory",
    path: "path"
});

/// A batch of file-picker candidates to check against a prepared policy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxFilterPickerCandidatesParams {
    /// The candidates to check, in the order the answers are returned.
    #[doc(hidden)]
    pub(crate) candidates: Vec<SandboxPickerCandidate>,
    /// The session's working directory, matching the one the policy was prepared from.
    pub cwd: String,
    /// The policy returned by `sandbox.preparePickerPolicy`. Omitted keeps every candidate.
    pub sandbox: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxFilterPickerCandidatesParams { candidates: "candidates", cwd: "cwd", sandbox: "sandbox" if is_none });

/// Per-candidate allow decisions, positionally aligned with the request.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxFilterPickerCandidatesResult {
    /// One decision per candidate, in the same order. Always the same length as the request's `candidates`.
    pub allowed: Vec<bool>,
}
crate::record_serde::wire_record!(SandboxFilterPickerCandidatesResult { allowed: "allowed" });

/// The fixed command that makes one manual host change. The runtime builds it only from its own table.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxFixCommand {
    /// Program and arguments to run without a surrounding shell, in an interactive terminal. Starts with `sudo` unless the runtime runs as root, so any password prompt appears in that terminal.
    pub argv: Vec<String>,
    /// True when the change weakens a security setting for every program on the machine, such as allowing unprivileged user namespaces. Ask for consent to it separately, and never run it as part of a package install.
    pub lowers_security: bool,
}
crate::record_serde::wire_record!(SandboxFixCommand {
    argv: "argv",
    lowers_security: "lowersSecurity"
});

/// Remote MCP endpoint and the host's existing proxy secret directory.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxGetRemoteMcpEgressRequest {
    /// Existing proxy secret directory on the runtime host.
    pub secret_config_dir: Option<String>,
    /// Target endpoint for the session network policy decision.
    pub url: Option<String>,
}
crate::record_serde::wire_record!(SandboxGetRemoteMcpEgressRequest { secret_config_dir: "secretConfigDir" if is_none, url: "url" if is_none });

/// Session-owned remote MCP egress decision. A denial forbids connection.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxGetRemoteMcpEgressResult {
    /// Reason a connection is forbidden; absent when allowed.
    pub denied_reason: Option<String>,
    /// Authorized proxy URL; absent for a direct connection or a denial.
    pub proxy_url: Option<String>,
}
crate::record_serde::wire_record!(SandboxGetRemoteMcpEgressResult { denied_reason: "deniedReason" if is_none, proxy_url: "proxyUrl" if is_none });

/// Request to accept the sandbox path grant offered on an active sandbox escalation permission prompt.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxGrantPathForRequestRequest {
    /// Optional attribution for the permission decision. A claim that a person decided (`source` `human_response`) counts only from the session's authenticated owning connection or the in-process host.
    pub decision_context: Option<PermissionDecisionContext>,
    /// Identifier of the exact pending sandbox escalation permission request whose sandboxPathGrant to accept.
    pub request_id: RequestId,
}
crate::record_serde::wire_record!(SandboxGrantPathForRequestRequest { decision_context: "decisionContext" if is_none, request_id: "requestId" });

/// Result of accepting a sandbox path grant.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxGrantPathForRequestResult {
    /// Whether this call resolved the pending request and added the path to the session's sandbox policy.
    pub success: bool,
}
crate::record_serde::wire_record!(SandboxGrantPathForRequestResult { success: "success" });

/// Whether this host can run one sandbox policy feature. A session whose effective policy uses an unsupported feature fails each sandboxed command with `reason`, except `filesystem_enumeration`, whose absence degrades sandboxed PowerShell instead of failing it.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxHostCapability {
    /// The policy feature, as an extensible string: ignore names you do not recognize. Known values: `network` (sandboxed commands can reach the network; on Linux this needs the tooling for Bubblewrap's private network namespace, such as slirp4netns), `network_filtering` (host rules and the sandbox proxy; on Linux this needs the same tooling as `network`; on Windows it needs Process Security Environment 1.1 host-loopback support or MXC's PSEC 1.0-only proxy-loopback compatibility capability, and a policy that uses it must also set `network.allowLocalNetwork`; compatibility applies only to an explicit identity-less runtime proxy, not general host-loopback access, and other policy restrictions still apply), `denied_paths` (native enforcement of `filesystem.deniedPaths`), `shell` (shell commands inside the sandbox), and `filesystem_enumeration` (enumerate-only filesystem grants: PowerShell's drive roots and `filesystem.enumeratePaths`; on Windows this needs Process Security Environment 1.1 filesystem enumeration support, and without it sandboxed PowerShell still runs but cannot resolve its current location, and `filesystem.enumeratePaths` entries are ignored; other platforms always report it).
    pub name: String,
    /// Human-readable reason and remedy when the feature is unsupported, such as a package to install or an OS update. Present only when `supported` is false.
    pub reason: Option<String>,
    /// Whether this host can run the feature.
    pub supported: bool,
}
crate::record_serde::wire_record!(SandboxHostCapability { name: "name", reason: "reason" if is_none, supported: "supported" });

/// Whether the host running this runtime can run the command sandbox. The runtime checks `supported` once per process. A capability answer can change while the process runs, for example after the user installs a missing package.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxHostSupport {
    /// Sandbox policy features whose availability varies between hosts that can run the backend. Empty when `supported` is false, because no feature can run without a backend. Later runtimes can add entries; ignore an entry whose `name` you do not recognize.
    pub capabilities: Vec<SandboxHostCapability>,
    /// Human-readable reason the sandbox cannot run on this host. Present only when `supported` is false.
    pub reason: Option<String>,
    /// Whether a process-containment backend is usable on this host: Seatbelt on macOS, Bubblewrap on Linux, or ProcessContainer on Windows.
    pub supported: bool,
}
crate::record_serde::wire_record!(SandboxHostSupport { capabilities: "capabilities", reason: "reason" if is_none, supported: "supported" });

/// The fixed command that installs every requirement whose fix is `install`. The runtime builds it only from its own package table.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxInstallPlan {
    /// Program and arguments to run without a surrounding shell, in an interactive terminal. Starts with `sudo` unless the runtime runs as root, so any password prompt appears in that terminal; the package manager itself runs non-interactively.
    pub argv: Vec<String>,
    /// The host's package manager: `apt`, `dnf`, `yum`, `zypper` or `pacman`.
    pub package_manager: String,
    /// Packages the command installs.
    pub packages: Vec<String>,
}
crate::record_serde::wire_record!(SandboxInstallPlan {
    argv: "argv",
    package_manager: "packageManager",
    packages: "packages"
});

/// Request for an admitted host to use its original remote sandbox owner.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SandboxInvokeOwnedRequest {
    /// Typed operation and its existing request parameters.
    #[doc(hidden)]
    pub(crate) operation: serde_json::Value,
    /// Transport selector; runtime authority and bindings still govern access.
    #[doc(hidden)]
    pub(crate) owner: SandboxTransportOwner,
}

/// Existing result of the sandbox operation on its original transport owner.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxInvokeOwnedResult {
    /// Operation-specific result, including null for operations without a value.
    pub value: serde_json::Value,
}
crate::record_serde::wire_record!(SandboxInvokeOwnedResult { value: "value" });

/// Effective sandbox and managed policy used for the learning-mode probe.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxLearningModeStartParams {
    /// Effective sandbox configuration.
    pub config: serde_json::Value,
    /// Authoritative managed sandbox floor.
    pub managed_sandbox: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxLearningModeStartParams { config: "config", managed_sandbox: "managedSandbox" if is_none });

/// How shell commands start under the managed learning policy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxLearningModeStartResult {
    /// Explanation when the host cannot apply the managed learning policy.
    pub notice: Option<String>,
    /// Whether the host can allow and record denials.
    pub relaxed: bool,
}
crate::record_serde::wire_record!(SandboxLearningModeStartResult { notice: "notice" if is_none, relaxed: "relaxed" });

/// One sandbox value to normalize before saving it.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxNormalizeInputParams {
    /// Runtime rule to apply.
    pub kind: SandboxInputKind,
    /// User-entered value.
    pub value: String,
}
crate::record_serde::wire_record!(SandboxNormalizeInputParams {
    kind: "kind",
    value: "value"
});

/// Normalized value, absent when the runtime rejects a proxy URL.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxNormalizeInputResult {
    /// Accepted value. Invalid host patterns produce a request error.
    pub value: Option<String>,
}
crate::record_serde::wire_record!(SandboxNormalizeInputResult { value: "value" if is_none });

/// The path a user is about to grant.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPathGrantWarningParams {
    /// Whether the grant is read-only. Omitted means read/write, which gets the stricter advice.
    pub read_only: Option<bool>,
    /// The grant as it will reach the sandbox: unquoted, anchored to the session's working directory and normalized. A relative path can give a false negative.
    pub resolved_path: String,
}
crate::record_serde::wire_record!(SandboxPathGrantWarningParams { read_only: "readOnly" if is_none, resolved_path: "resolvedPath" });

/// Advice for a path grant, when it needs any.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPathGrantWarningResult {
    /// The user-facing warning. Absent when the grant needs none, so a host can call unconditionally and show only what it gets.
    pub warning: Option<String>,
}
crate::record_serde::wire_record!(SandboxPathGrantWarningResult { warning: "warning" if is_none });

/// Sparse entry-level add/remove delta for one authored sandbox filesystem path list.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxPathListEdit {
    /// Literal path entries to append to the target list.
    pub add: Option<Vec<String>>,
    /// Authored filesystem branch (`common`, `windows`, `linux`, or `macos`) to edit.
    pub branch: SandboxPathBranch,
    /// Filesystem path list key to edit within the target branch.
    pub list: SandboxPathListKey,
    /// Literal path entries to remove from the target list.
    pub remove: Option<Vec<String>>,
}
crate::record_serde::wire_record!(SandboxPathListEdit { add: "add" if is_none, branch: "branch", list: "list", remove: "remove" if is_none });

/// Policy values a host needs to describe the effective sandbox.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPolicyPresentationParams {
    /// Whether managed policy allows an individual command bypass.
    pub allow_bypass: Option<bool>,
    /// Effective sandbox configuration, after managed composition.
    pub config: serde_json::Value,
    /// Whether unresolved policy enabled the fail-closed sandbox floor.
    pub enabled_by_undetermined_policy: Option<bool>,
    /// Whether managed policy requires the sandbox.
    pub managed_requires_sandbox: Option<bool>,
    /// Whether the managed policy remains unresolved.
    pub policy_undetermined: Option<bool>,
    /// Explicit sandbox flag, before feature gating.
    pub sandbox_flag: Option<bool>,
    /// Saved user preference before the managed floor applies.
    pub user_sandbox_enabled: Option<bool>,
}
crate::record_serde::wire_record!(SandboxPolicyPresentationParams { allow_bypass: "allowBypass" if is_none, config: "config", enabled_by_undetermined_policy: "enabledByUndeterminedPolicy" if is_none, managed_requires_sandbox: "managedRequiresSandbox" if is_none, policy_undetermined: "policyUndetermined" if is_none, sandbox_flag: "sandboxFlag" if is_none, user_sandbox_enabled: "userSandboxEnabled" if is_none });

/// Authoritative policy labels and opt-out capability for a host.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPolicyPresentationResult {
    /// Notice used when the user declines an advisory managed floor.
    pub advisory_floor_declined_notice: String,
    /// Whether the effective policy permits a session opt-out.
    pub allows_opt_out: bool,
    /// Notice when managed policy overrides an explicit flag.
    pub flag_overridden_by_policy_notice: Option<String>,
    /// Notice when managed policy enables the sandbox.
    pub managed_floor_notice: Option<String>,
}
crate::record_serde::wire_record!(SandboxPolicyPresentationResult { advisory_floor_declined_notice: "advisoryFloorDeclinedNotice", allows_opt_out: "allowsOptOut", flag_overridden_by_policy_notice: "flagOverriddenByPolicyNotice" if is_none, managed_floor_notice: "managedFloorNotice" if is_none });

/// The working directory and sandbox settings to build a file-picker policy from.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPreparePickerPolicyParams {
    /// The session's working directory. Git discovery and grant canonicalization are resolved against it.
    pub cwd: String,
    /// The session's resolved `sandbox` slice. Omitted, or disabled, yields no policy and every candidate is kept.
    pub sandbox: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxPreparePickerPolicyParams { cwd: "cwd", sandbox: "sandbox" if is_none });

/// The prepared file-picker policy, or none when the sandbox is disabled.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxPreparePickerPolicyResult {
    /// The prepared policy to pass back to `sandbox.filterPickerCandidates`. Absent when the sandbox is disabled or absent, in which case filtering keeps every candidate.
    pub sandbox_json: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxPreparePickerPolicyResult { sandbox_json: "sandboxJson" if is_none });

/// Result of creating the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaCreateResult {
    /// Absolute path of the public certificate of the certificate authority, in PEM format.
    pub certificate_path: String,
}
crate::record_serde::wire_record!(SandboxProxyCaCreateResult {
    certificate_path: "certificatePath"
});

/// Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaProfileRequest {
    /// Copilot configuration directory that owns the certificate authority and saved credential hosts. Omit it to use the runtime's default Copilot home.
    pub config_dir: Option<String>,
    /// The sandbox configuration that the host gives its sessions. The runtime reads the credential hosts from `auth` and `credentials`; it ignores `enabled` and the other fields.
    pub sandbox_config: Option<SandboxConfig>,
}
crate::record_serde::wire_record!(SandboxProxyCaProfileRequest { config_dir: "configDir" if is_none, sandbox_config: "sandboxConfig" if is_none });

/// Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaRequest {
    /// The sandbox configuration that the host gives its sessions. The runtime reads the credential hosts from `auth` and `credentials`; it ignores `enabled` and the other fields.
    pub sandbox_config: Option<SandboxConfig>,
}
crate::record_serde::wire_record!(SandboxProxyCaRequest { sandbox_config: "sandboxConfig" if is_none });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaStatus {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaStatus { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// A certificate file and the credential hosts permitted by the caller for OS trust.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaTrustCertificateRequest {
    /// Additional permitted credential hosts. The runtime always includes the selected profile's saved credential hosts and validates the certificate constraints before it changes OS trust.
    pub allow_hosts: Vec<String>,
    /// Public certificate file to validate and trust. Omit it to trust the certificate stored in the selected Copilot home.
    pub certificate_file: Option<String>,
    /// Copilot configuration directory whose saved credential hosts authorize trust. Omit it to use the default Copilot home.
    pub config_dir: Option<String>,
}
crate::record_serde::wire_record!(SandboxProxyCaTrustCertificateRequest { allow_hosts: "allowHosts", certificate_file: "certificateFile" if is_none, config_dir: "configDir" if is_none });

/// The stored sandbox proxy password, if one is present.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxySecretGetResult {
    /// The stored password. Absent when no entry exists in either the keychain or the on-disk fallback store.
    pub value: Option<String>,
}
crate::record_serde::wire_record!(SandboxProxySecretGetResult { value: "value" if is_none });

/// Where this runtime keeps the sandbox proxy password.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxySecretLocation {
    /// Absolute path of the credential store holding the sandbox proxy password. The proxy password belongs to no MCP server, so it is kept in its own directory rather than in the MCP secret store.
    pub config_dir: String,
    /// Identifier of the proxy password entry within that store. Derived from the configuration directory, so two Copilot homes on one machine never share an entry. Use it to recognize a `${secret:…}` reference in stored settings as this runtime's own proxy password.
    pub secret_id: String,
}
crate::record_serde::wire_record!(SandboxProxySecretLocation {
    config_dir: "configDir",
    secret_id: "secretId"
});

/// The sandbox proxy password to store.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxySecretSaveRequest {
    /// The password to store for the sandbox proxy.
    pub value: String,
}
crate::record_serde::wire_record!(SandboxProxySecretSaveRequest { value: "value" });

/// Where the sandbox proxy password was stored.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxySecretSaveResult {
    /// Whether the OS keychain accepted the value. False means it was written to the on-disk fallback store instead, which is still readable by `sandbox.proxySecret.get`.
    pub stored_in_keychain: bool,
}
crate::record_serde::wire_record!(SandboxProxySecretSaveResult {
    stored_in_keychain: "storedInKeychain"
});

/// One host dependency of the command sandbox.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxRequirement {
    /// What the host has, such as an installed version. Absent when missing or unknown.
    pub actual: Option<String>,
    /// What is wrong and, for a manual fix, what to change.
    pub detail: Option<String>,
    /// What the sandbox needs, such as `≥ 0.5.0` or `read/write`.
    pub expected: Option<String>,
    /// How to fix it when it is not met.
    pub fix: SandboxRequirementFix,
    /// Command that makes the manual change `detail` describes, such as loading a kernel module or setting a sysctl. Present only when `fix` is `manual`, the runtime knows the command, and this user can become root on the kernel it changes; never in a container.
    pub fix_command: Option<SandboxFixCommand>,
    /// Stable identifier. Known values: `bubblewrap`, `slirp4netns`, `util_linux`, `iproute2`, `iptables`, `iptables_backend`, `nf_conntrack`, `dev_net_tun`, `namespaces` and `shell_tools`. Later runtimes can add identifiers.
    pub id: String,
    /// The kind of dependency.
    pub kind: SandboxRequirementKind,
    /// Human-readable name.
    pub label: String,
    /// Package that provides it on this host's package manager, when known.
    pub package: Option<String>,
    /// Whether the requirement is met.
    pub status: SandboxRequirementStatus,
}
crate::record_serde::wire_record!(SandboxRequirement { actual: "actual" if is_none, detail: "detail" if is_none, expected: "expected" if is_none, fix: "fix", fix_command: "fixCommand" if is_none, id: "id", kind: "kind", label: "label", package: "package" if is_none, status: "status" });

/// Every host dependency of the command sandbox and how to install the missing ones. Only Linux has installable dependencies; other platforms report no requirements.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxRequirementsReport {
    /// Why the sandbox cannot run on this host whatever is installed, such as Alpine Linux, or on other platforms the host's unsupported reason.
    pub blocked_reason: Option<String>,
    /// Command that installs the requirements whose fix is `install`. Absent when nothing can be installed.
    pub install: Option<SandboxInstallPlan>,
    /// Each requirement, in display order. Empty when `blockedReason` is set and on platforms other than Linux.
    pub requirements: Vec<SandboxRequirement>,
}
crate::record_serde::wire_record!(SandboxRequirementsReport { blocked_reason: "blockedReason" if is_none, install: "install" if is_none, requirements: "requirements" });

/// One step of sandbox verification.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxVerificationCheck {
    /// Why the check failed. Present only when `passed` is false.
    pub detail: Option<String>,
    /// Known values, in order: `bwrap` (a Bubblewrap sandbox starts), `sandboxFilesystem` (a sandbox writes a read/write path and is refused a read-only and a denied one), `sandboxNetwork` (a sandbox with a private network starts and, when the host reaches the probe URL without a proxy, reaches it too) and `network` (the host reaches the probe URL without the sandbox; reported only when curl is installed, and informational). Later runtimes can add identifiers.
    pub id: String,
    /// Whether the check succeeded.
    pub passed: bool,
}
crate::record_serde::wire_record!(SandboxVerificationCheck { detail: "detail" if is_none, id: "id", passed: "passed" });

/// Result of running the sandbox for real to check that its host dependencies work.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxRequirementsVerification {
    /// The checks that ran, in order. Empty on platforms other than Linux, where `passed` reports host support.
    pub checks: Vec<SandboxVerificationCheck>,
    /// Whether every check except `network` passed. Whether the host is online says nothing about the sandbox, so `network` never decides readiness.
    pub passed: bool,
    /// True when every check passed but this runtime process still reports the sandbox as unsupported, because it probed the host before the fix. Restart the process so sessions can use the sandbox and the unsupported warning stops. A network capability the process refused is re-checked in place and never requires a restart.
    pub restart_required: bool,
}
crate::record_serde::wire_record!(SandboxRequirementsVerification {
    checks: "checks",
    passed: "passed",
    restart_required: "restartRequired"
});

/// Saved preference to adopt after clearing this session's temporary choices.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxResetSessionChoicesRequest {
    /// Host preference before the runtime applies the managed floor.
    pub config: serde_json::Value,
    /// Origin of the saved preference; this field grants no bypass authority.
    pub config_source: SandboxConfigSource,
}
crate::record_serde::wire_record!(SandboxResetSessionChoicesRequest {
    config: "config",
    config_source: "configSource"
});

/// Extensible [`SandboxResetSessionChoicesRequest`], including inputs added after it was published.
///
/// Required inputs are [`SandboxResetSessionChoicesOptions::new`] arguments; optional inputs have fluent setters.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxResetSessionChoicesOptions {
    #[serde(flatten)]
    legacy: SandboxResetSessionChoicesRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_choice: Option<SandboxSessionChoice>,
}

impl SandboxResetSessionChoicesOptions {
    /// Creates options with the required inputs.
    pub fn new(config: serde_json::Value, config_source: SandboxConfigSource) -> Self {
        Self {
            legacy: SandboxResetSessionChoicesRequest {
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

/// The user's sandbox settings and the managed sandbox floor to raise them to.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxResolveFlooredConfigParams {
    /// The effective managed `sandbox` slice acting as a floor. Omitted when no administrator policy applies, in which case the user's own settings stand unchanged.
    pub managed_sandbox: Option<serde_json::Value>,
    /// The user's own `sandbox` settings slice. Omitted when the user has configured none, which still yields the managed floor rather than a disabled sandbox.
    pub user_sandbox: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxResolveFlooredConfigParams { managed_sandbox: "managedSandbox" if is_none, user_sandbox: "userSandbox" if is_none });

/// The user's sandbox settings raised to the managed floor.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxResolveFlooredConfigResult {
    /// The floored sandbox config, normalized through the declared sandbox shape so only declared fields in a fixed order are present.
    pub sandbox_json: serde_json::Value,
}
crate::record_serde::wire_record!(SandboxResolveFlooredConfigResult {
    sandbox_json: "sandboxJson"
});

/// Effective session policy and runtime-owned session choices.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxSessionState {
    /// Whether queued sandbox bypass requests may use this session opt-out.
    pub auto_approve_bypass: bool,
    /// Effective sandbox configuration after managed composition.
    pub config: serde_json::Value,
    /// Exact runtime attribution of the effective sandbox choice.
    pub config_source: String,
    /// Whether this session holds an authorized or local session opt-out.
    pub disabled_for_session: bool,
    /// Runtime incarnation of the live session.
    pub incarnation: i64,
    /// Monotonic revision of this live session's sandbox projection.
    pub revision: i64,
    /// Explicit session enable choice, when one exists.
    pub session_override: Option<bool>,
}
crate::record_serde::wire_record!(SandboxSessionState {
    auto_approve_bypass: "autoApproveBypass",
    config: "config",
    config_source: "configSource",
    disabled_for_session: "disabledForSession",
    incarnation: "incarnation",
    revision: "revision",
    session_override: "sessionOverride"
});

/// Effective session policy and runtime-owned session choices.
///
/// Expanded projection for the existing `Client::call` API. It includes fields added after `SandboxSessionState` was published.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct SandboxSessionStateDetails {
    /// Whether queued sandbox bypass requests may use this session opt-out.
    pub auto_approve_bypass: bool,
    /// Revision of explicit session choices, unchanged by policy refreshes.
    pub choice_revision: Option<i64>,
    /// Effective sandbox configuration after managed composition.
    pub config: serde_json::Value,
    /// Exact runtime attribution of the effective sandbox choice.
    pub config_source: String,
    /// Whether this session holds an authorized or local session opt-out.
    pub disabled_for_session: bool,
    /// Runtime incarnation of the live session.
    pub incarnation: i64,
    /// Monotonic revision of this live session's sandbox projection.
    pub revision: i64,
    /// Explicit session enable choice, when one exists.
    pub session_override: Option<bool>,
}
crate::record_serde::wire_record!(SandboxSessionStateDetails { auto_approve_bypass: "autoApproveBypass", choice_revision: "choiceRevision" if is_none, config: "config", config_source: "configSource", disabled_for_session: "disabledForSession", incarnation: "incarnation", revision: "revision", session_override: "sessionOverride" });

/// The host context to read sandbox settings from.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxSettingsLoadRequest {
    /// The configuration directory, home directory, and environment used to resolve settings.json.
    pub context: UserSettingsHostContext,
    /// Reject a settings warning instead of returning recovered settings, for a caller about to edit the document.
    pub reject_warnings: Option<bool>,
}
crate::record_serde::wire_record!(SandboxSettingsLoadRequest { context: "context", reject_warnings: "rejectWarnings" if is_none });

/// The resolved sandbox settings and the user's sparse stored override.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxSettingsLoadResult {
    /// Verbatim authored userPolicy.filesystem projection preserving absent keys and explicit empty arrays.
    pub authored_filesystem: Option<SandboxAuthoredFilesystem>,
    /// Runtime execution OS target when supported, omitted when unknown.
    pub execution_target: Option<SandboxExecutionTarget>,
    /// Sandbox settings with all runtime defaults applied.
    pub resolved: serde_json::Value,
    /// The resolved path to the user's settings.json file.
    pub settings_path: String,
    /// The stored sandbox object, or an empty object when the user has no override.
    pub stored: serde_json::Value,
}
crate::record_serde::wire_record!(SandboxSettingsLoadResult { authored_filesystem: "authoredFilesystem" if is_none, execution_target: "executionTarget" if is_none, resolved: "resolved", settings_path: "settingsPath", stored: "stored" });

/// A literal sandbox path grant to save in the user's settings.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxSettingsPersistPathGrantRequest {
    /// The configuration directory, home directory, and environment used to resolve settings.json.
    pub context: UserSettingsHostContext,
    /// The path grant to persist, including read-only entries to remove by their exact stored spelling.
    pub grant: PermissionSandboxPathGrant,
}
crate::record_serde::wire_record!(SandboxSettingsPersistPathGrantRequest {
    context: "context",
    grant: "grant"
});

/// A sandbox settings patch and the host context that selects its settings file.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxSettingsUpdateRequest {
    /// The configuration directory, home directory, and environment used to resolve settings.json.
    pub context: UserSettingsHostContext,
    /// Optional sparse entry-level deltas for authored filesystem path lists.
    pub filesystem_edits: Option<Vec<SandboxPathListEdit>>,
    /// Sandbox settings changes. Filesystem, network, and seatbelt fields merge into userPolicy; other supported fields merge at the sandbox root.
    pub patch: serde_json::Value,
    /// Optional local session ID used to validate newly introduced Windows Enumerate overlaps against the session's effective policy before saving.
    pub validation_session_id: Option<String>,
}
crate::record_serde::wire_record!(SandboxSettingsUpdateRequest { context: "context", filesystem_edits: "filesystemEdits" if is_none, patch: "patch", validation_session_id: "validationSessionId" if is_none });

/// The managed sandbox policy in force, which selects which remedy the notice offers.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxUnsupportedStartupNoticeParams {
    /// True when the sandbox stayed on only because the managed policy could not be determined. Distinguishes a policy that positively enforces the sandbox from one that merely failed to resolve, which is the difference between telling the user to contact an administrator and telling them to wait. Defaults to false.
    pub enabled_by_undetermined_policy: Option<bool>,
    /// The managed `sandbox` slice, when a policy supplies one. The notice treats the sandbox as enforced only when this both enables it and sets `failIfUnavailable`, because a managed sandbox that tolerates being unavailable still leaves the user able to turn it off.
    pub managed_sandbox: Option<serde_json::Value>,
}
crate::record_serde::wire_record!(SandboxUnsupportedStartupNoticeParams { enabled_by_undetermined_policy: "enabledByUndeterminedPolicy" if is_none, managed_sandbox: "managedSandbox" if is_none });

/// The startup warning, absent when the machine can run a sandbox.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxUnsupportedStartupNoticeResult {
    /// The user-facing warning, carrying the platform remedy and the recovery the policy in force actually allows. Absent when this machine supports a sandbox, so a host can call unconditionally and print only what it gets.
    pub notice: Option<String>,
}
crate::record_serde::wire_record!(SandboxUnsupportedStartupNoticeResult { notice: "notice" if is_none });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaRemoveForConfigDirResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaRemoveForConfigDirResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaGetStatusResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaGetStatusResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaRotateResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaRotateResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaTrustResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaTrustResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaGetStatusForConfigDirResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaGetStatusForConfigDirResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Result of creating the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaCreateForConfigDirResult {
    /// Absolute path of the public certificate of the certificate authority, in PEM format.
    pub certificate_path: String,
}
crate::record_serde::wire_record!(SandboxProxyCaCreateForConfigDirResult {
    certificate_path: "certificatePath"
});

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaRotateForConfigDirResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaRotateForConfigDirResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaTrustForConfigDirResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaTrustForConfigDirResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaTrustCertificateResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaTrustCertificateResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Status of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxyCaRemoveResult {
    /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
    pub can_install: bool,
    /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
    pub detail: Option<String>,
    /// The state of the certificate authority.
    pub state: SandboxProxyCaState,
}
crate::record_serde::wire_record!(SandboxProxyCaRemoveResult { can_install: "canInstall", detail: "detail" if is_none, state: "state" });

/// Where this runtime keeps the sandbox proxy password.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxProxySecretGetLocationResult {
    /// Absolute path of the credential store holding the sandbox proxy password. The proxy password belongs to no MCP server, so it is kept in its own directory rather than in the MCP secret store.
    pub config_dir: String,
    /// Identifier of the proxy password entry within that store. Derived from the configuration directory, so two Copilot homes on one machine never share an entry. Use it to recognize a `${secret:…}` reference in stored settings as this runtime's own proxy password.
    pub secret_id: String,
}
crate::record_serde::wire_record!(SandboxProxySecretGetLocationResult {
    config_dir: "configDir",
    secret_id: "secretId"
});

/// Authoritative policy labels and opt-out capability for a host.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxGetPolicyPresentationResult {
    /// Notice used when the user declines an advisory managed floor.
    pub advisory_floor_declined_notice: String,
    /// Whether the effective policy permits a session opt-out.
    pub allows_opt_out: bool,
    /// Notice when managed policy overrides an explicit flag.
    pub flag_overridden_by_policy_notice: Option<String>,
    /// Notice when managed policy enables the sandbox.
    pub managed_floor_notice: Option<String>,
}
crate::record_serde::wire_record!(SandboxGetPolicyPresentationResult { advisory_floor_declined_notice: "advisoryFloorDeclinedNotice", allows_opt_out: "allowsOptOut", flag_overridden_by_policy_notice: "flagOverriddenByPolicyNotice" if is_none, managed_floor_notice: "managedFloorNotice" if is_none });

/// How shell commands start under the managed learning policy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxGetLearningModeStartResult {
    /// Explanation when the host cannot apply the managed learning policy.
    pub notice: Option<String>,
    /// Whether the host can allow and record denials.
    pub relaxed: bool,
}
crate::record_serde::wire_record!(SandboxGetLearningModeStartResult { notice: "notice" if is_none, relaxed: "relaxed" });

/// The sandbox a named feature actually launches under.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxResolveForOptionalResult {
    /// The effective sandbox config for the requested feature, or a disabled sandbox when the feature is routed out of it.
    pub sandbox_json: serde_json::Value,
}
crate::record_serde::wire_record!(SandboxResolveForOptionalResult {
    sandbox_json: "sandboxJson"
});

/// The startup warning, absent when the machine can run a sandbox.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxGetUnsupportedStartupNoticeResult {
    /// The user-facing warning, carrying the platform remedy and the recovery the policy in force actually allows. Absent when this machine supports a sandbox, so a host can call unconditionally and print only what it gets.
    pub notice: Option<String>,
}
crate::record_serde::wire_record!(SandboxGetUnsupportedStartupNoticeResult { notice: "notice" if is_none });

/// Advice for a path grant, when it needs any.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub(crate) struct SandboxGetPathGrantWarningResult {
    /// The user-facing warning. Absent when the grant needs none, so a host can call unconditionally and show only what it gets.
    pub warning: Option<String>,
}
crate::record_serde::wire_record!(SandboxGetPathGrantWarningResult { warning: "warning" if is_none });

/// The documentation URL a host cites when it declines or downgrades a sandbox setting.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxGetDocsUrlResult {
    /// Documentation URL describing the sandbox and the settings that control it.
    pub url: String,
}
crate::record_serde::wire_record!(SandboxGetDocsUrlResult { url: "url" });

/// Whether the host running this runtime can run the command sandbox. The runtime checks `supported` once per process. A capability answer can change while the process runs, for example after the user installs a missing package.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxGetHostSupportResult {
    /// Sandbox policy features whose availability varies between hosts that can run the backend. Empty when `supported` is false, because no feature can run without a backend. Later runtimes can add entries; ignore an entry whose `name` you do not recognize.
    pub capabilities: Vec<SandboxHostCapability>,
    /// Human-readable reason the sandbox cannot run on this host. Present only when `supported` is false.
    pub reason: Option<String>,
    /// Whether a process-containment backend is usable on this host: Seatbelt on macOS, Bubblewrap on Linux, or ProcessContainer on Windows.
    pub supported: bool,
}
crate::record_serde::wire_record!(SandboxGetHostSupportResult { capabilities: "capabilities", reason: "reason" if is_none, supported: "supported" });

/// Every host dependency of the command sandbox and how to install the missing ones. Only Linux has installable dependencies; other platforms report no requirements.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxCheckRequirementsResult {
    /// Why the sandbox cannot run on this host whatever is installed, such as Alpine Linux, or on other platforms the host's unsupported reason.
    pub blocked_reason: Option<String>,
    /// Command that installs the requirements whose fix is `install`. Absent when nothing can be installed.
    pub install: Option<SandboxInstallPlan>,
    /// Each requirement, in display order. Empty when `blockedReason` is set and on platforms other than Linux.
    pub requirements: Vec<SandboxRequirement>,
}
crate::record_serde::wire_record!(SandboxCheckRequirementsResult { blocked_reason: "blockedReason" if is_none, install: "install" if is_none, requirements: "requirements" });

/// Result of running the sandbox for real to check that its host dependencies work.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default)]
pub struct SandboxVerifyRequirementsResult {
    /// The checks that ran, in order. Empty on platforms other than Linux, where `passed` reports host support.
    pub checks: Vec<SandboxVerificationCheck>,
    /// Whether every check except `network` passed. Whether the host is online says nothing about the sandbox, so `network` never decides readiness.
    pub passed: bool,
    /// True when every check passed but this runtime process still reports the sandbox as unsupported, because it probed the host before the fix. Restart the process so sessions can use the sandbox and the unsupported warning stops. A network capability the process refused is re-checked in place and never requires a restart.
    pub restart_required: bool,
}
crate::record_serde::wire_record!(SandboxVerifyRequirementsResult {
    checks: "checks",
    passed: "passed",
    restart_required: "restartRequired"
});

/// Extensible identifier of a sandbox policy feature whose availability varies between hosts. A plain string, so an older client decodes a name added by a newer runtime; ignore names you do not recognize. Known values: `network` — sandboxed commands can reach the network (`network.allowOutbound`, on by default); on Linux this needs the tooling for Bubblewrap's private network namespace, such as slirp4netns. `network_filtering` — host rules and the sandbox proxy (`network.allowedHosts`, `network.blockedHosts`, `network.proxy`); on Linux this needs the same tooling as `network`; on Windows it needs Process Security Environment 1.1 host-loopback support or MXC's PSEC 1.0-only proxy-loopback compatibility capability, and a policy that uses it must also set `network.allowLocalNetwork`, because Windows reaches the local proxy only together with private-network access. Compatibility applies only to an explicit identity-less runtime proxy, not general host-loopback access, and other policy restrictions still apply. `denied_paths` — native enforcement of `filesystem.deniedPaths`; on Windows this needs a version whose sandbox contract reports denied-path support. `shell` — shell commands inside the sandbox: bash on macOS and Linux, PowerShell on Windows. `filesystem_enumeration` — enumerate-only filesystem grants, which PowerShell's drive roots and `filesystem.enumeratePaths` use on Windows; this needs a version with Process Security Environment 1.1 filesystem enumeration support. Without it, sandboxed PowerShell still runs, but `Get-Location` may report the drive root, `Set-Location` may fail, and relative paths may resolve against the drive root; the session also receives a `session.warning` with `warningType` `sandbox`. `filesystem.enumeratePaths` entries are ignored. Other platforms always report it.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxHostCapabilityName = String;

/// True when the untrusted stale certificate authority was replaced.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxProxyCaRotateIfUntrustedResult = bool;

/// True when the ordinary installation offer was declined.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxProxyCaGetDeclinedResult = bool;

/// True when this process can offer installing the sandbox credential-proxy certificate authority into OS trust.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxProxyCaCheckInstallationSupportResult = bool;

/// True when the sandbox configuration uses the credential proxy and can need certificate-authority setup.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxProxyCaCheckRelevanceResult = bool;

/// The effective sandbox settings, with every unset value resolved to its default.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxSettingsApplyDefaultsResult = HashMap<String, serde_json::Value>;

/// The settings file selected by the supplied configuration directory, home directory, and environment.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxSettingsGetPathResult = String;

/// The runtime-local temporary directory allowed by the default sandbox grants, with Node-style trailing-separator trimming.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxGetTemporaryDirectoryResult = String;

/// Whether both configurations describe the same effective sandbox.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxConfigsEqualResult = bool;

/// True when an OS-level sandbox can run on this host.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxCheckPlatformSupportResult = bool;

/// True when the sandbox on this host can reach host loopback directly.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxCheckWindowsHostLoopbackSupportResult = bool;

/// The user-facing refusal, including the platform remedy and the documentation link.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxGetUnsupportedMessageResult = String;

/// The user-facing notice that a saved sandbox setting is inert for this session.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxGetUnsupportedSettingDisabledNoticeResult = String;

/// True when the command stays available while enforcement is blocked.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
pub type SandboxCheckEnforcementCommandResult = bool;

/// Runtime OS target used to resolve sandbox platform filesystem overrides.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxExecutionTarget {
    /// Windows sandbox execution target.
    #[serde(rename = "windows")]
    Windows,
    /// Linux sandbox execution target.
    #[serde(rename = "linux")]
    Linux,
    /// macOS sandbox execution target.
    #[serde(rename = "macos")]
    Macos,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxExecutionTarget,
    "windows" => Windows,
    "linux" => Linux,
    "macos" => Macos,
}

/// Normalization rule for a sandbox setting.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxInputKind {
    /// Normalizes a credential host pattern.
    #[serde(rename = "hostPattern")]
    HostPattern,
    /// Normalizes a proxy URL for sandbox settings.
    #[serde(rename = "proxyUrl")]
    ProxyUrl,
    /// Normalizes a proxy URL for host proxy resolution.
    #[serde(rename = "proxyResolutionUrl")]
    ProxyResolutionUrl,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxInputKind,
    "hostPattern" => HostPattern,
    "proxyUrl" => ProxyUrl,
    "proxyResolutionUrl" => ProxyResolutionUrl,
}

/// Authored filesystem branch targeted by a sparse sandbox path edit.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxPathBranch {
    /// Shared top-level userPolicy.filesystem path lists.
    #[serde(rename = "common")]
    Common,
    /// Windows-specific overrides under userPolicy.filesystem.platforms.windows.
    #[serde(rename = "windows")]
    Windows,
    /// Linux-specific overrides under userPolicy.filesystem.platforms.linux.
    #[serde(rename = "linux")]
    Linux,
    /// macOS-specific overrides under userPolicy.filesystem.platforms.macos.
    #[serde(rename = "macos")]
    Macos,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxPathBranch,
    "common" => Common,
    "windows" => Windows,
    "linux" => Linux,
    "macos" => Macos,
}

/// Filesystem path list targeted by a sparse sandbox path edit.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxPathListKey {
    /// Paths with read and write access.
    #[serde(rename = "readwritePaths")]
    ReadwritePaths,
    /// Paths with read-only access.
    #[serde(rename = "readonlyPaths")]
    ReadonlyPaths,
    /// Paths explicitly denied access.
    #[serde(rename = "deniedPaths")]
    DeniedPaths,
    /// Windows-only directories that can be listed without accessing contents.
    #[serde(rename = "enumeratePaths")]
    EnumeratePaths,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxPathListKey,
    "readwritePaths" => ReadwritePaths,
    "readonlyPaths" => ReadonlyPaths,
    "deniedPaths" => DeniedPaths,
    "enumeratePaths" => EnumeratePaths,
}

/// State of the persistent certificate authority of the sandbox credential proxy.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxProxyCaState {
    /// This platform has no supported OS trust store. The proxy uses a per-process certificate bundle.
    #[serde(rename = "unsupported")]
    Unsupported,
    /// OS trust does not include the certificate authority, or none is stored.
    #[serde(rename = "notInstalled")]
    NotInstalled,
    /// OS trust includes the stored certificate authority.
    #[serde(rename = "installed")]
    Installed,
    /// The runtime could not read the certificate authority or the OS trust store.
    #[serde(rename = "error")]
    Error,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxProxyCaState,
    "unsupported" => Unsupported,
    "notInstalled" => NotInstalled,
    "installed" => Installed,
    "error" => Error,
}

/// How an unmet sandbox requirement can be fixed.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxRequirementFix {
    /// The report's `install` command installs or upgrades it.
    #[serde(rename = "install")]
    Install,
    /// The user must change the host, such as a kernel module, security policy or device permission. The runtime never makes these changes; `fixCommand`, when present, is the command that does.
    #[serde(rename = "manual")]
    Manual,
    /// Nothing to fix.
    #[serde(rename = "none")]
    None,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxRequirementFix,
    "install" => Install,
    "manual" => Manual,
    "none" => None,
}

/// The kind of host dependency a sandbox requirement describes.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxRequirementKind {
    /// A program from a package.
    #[serde(rename = "package")]
    Package,
    /// A program that must be at least a minimum version.
    #[serde(rename = "version")]
    Version,
    /// A kernel or security feature.
    #[serde(rename = "capability")]
    Capability,
    /// A device node.
    #[serde(rename = "device")]
    Device,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxRequirementKind,
    "package" => Package,
    "version" => Version,
    "capability" => Capability,
    "device" => Device,
}

/// Whether a sandbox requirement is met.
///
/// <div class="warning">
///
/// **Experimental.** This type is part of an experimental wire-protocol surface
/// and may change or be removed in future SDK or CLI releases.
///
/// </div>
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum SandboxRequirementStatus {
    /// The requirement is met.
    #[serde(rename = "ok")]
    Ok,
    /// The program, module or device is not present.
    #[serde(rename = "missing")]
    Missing,
    /// The program is older than `expected`.
    #[serde(rename = "outdated")]
    Outdated,
    /// Present, but host configuration prevents the sandbox from using it.
    #[serde(rename = "blocked")]
    Blocked,
    /// The runtime could not check it.
    #[serde(rename = "unknown")]
    UnknownValue,
    /// Unknown variant for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}
crate::enum_serde::wire_enum! {
    SandboxRequirementStatus,
    "ok" => Ok,
    "missing" => Missing,
    "outdated" => Outdated,
    "blocked" => Blocked,
    "unknown" => UnknownValue,
}
