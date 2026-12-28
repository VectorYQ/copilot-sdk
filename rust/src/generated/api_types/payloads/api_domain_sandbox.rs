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
    /// The stored sandbox settings to resolve against the defaults.
    pub struct SandboxApplyDefaultsRequest {
        /// The sandbox settings as stored in the settings file. An empty object resolves to the defaults alone.
        "stored" => pub stored: serde_json::Value,
    }

    /// Verbatim authored path lists for one OS branch under userPolicy.filesystem.platforms.
    pub struct SandboxAuthoredFilesystemPlatform {
        /// Authored denied paths for this OS branch, if the key is present.
        "deniedPaths" if is_none => pub denied_paths: Option<Vec<String>>,
        /// Authored enumerate-only paths for this OS branch, if the key is present.
        "enumeratePaths" if is_none => pub enumerate_paths: Option<Vec<String>>,
        /// Authored read-only paths for this OS branch, if the key is present.
        "readonlyPaths" if is_none => pub readonly_paths: Option<Vec<String>>,
        /// Authored read/write paths for this OS branch, if the key is present.
        "readwritePaths" if is_none => pub readwrite_paths: Option<Vec<String>>,
    }

    /// Verbatim authored OS branches under userPolicy.filesystem.platforms.
    pub struct SandboxAuthoredFilesystemPlatforms {
        /// Authored Linux filesystem path overrides, if present.
        "linux" if is_none => pub linux: Option<SandboxAuthoredFilesystemPlatform>,
        /// Authored macOS filesystem path overrides, if present.
        "macos" if is_none => pub macos: Option<SandboxAuthoredFilesystemPlatform>,
        /// Authored Windows filesystem path overrides, if present.
        "windows" if is_none => pub windows: Option<SandboxAuthoredFilesystemPlatform>,
    }

    /// Verbatim authored userPolicy.filesystem projection preserving missing keys vs explicit empty arrays.
    pub struct SandboxAuthoredFilesystem {
        /// Authored shared denied paths, if the key is present.
        "deniedPaths" if is_none => pub denied_paths: Option<Vec<String>>,
        /// Authored shared enumerate-only paths, if the key is present.
        "enumeratePaths" if is_none => pub enumerate_paths: Option<Vec<String>>,
        /// Authored per-OS filesystem overrides under userPolicy.filesystem.platforms, if present.
        "platforms" if is_none => pub platforms: Option<SandboxAuthoredFilesystemPlatforms>,
        /// Authored shared read-only paths, if the key is present.
        "readonlyPaths" if is_none => pub readonly_paths: Option<Vec<String>>,
        /// Authored shared read/write paths, if the key is present.
        "readwritePaths" if is_none => pub readwrite_paths: Option<Vec<String>>,
    }

    /// Sandbox configurations to compare under runtime identity rules.
    pub(crate) struct SandboxConfigsEqualParams {
        /// Previous configuration. Absent means no sandbox.
        "a" if is_none => pub a: Option<serde_json::Value>,
        /// New configuration. Absent means no sandbox.
        "b" if is_none => pub b: Option<serde_json::Value>,
    }

    /// The result of atomically consuming the user's first-enable sandbox marker.
    pub struct SandboxConsumeOnboardingResult {
        /// True only when this call first records that the user saw sandbox onboarding. False when a previous call or sandbox enable command already recorded the marker.
        "firstEnable" => pub first_enable: bool,
    }

    /// Possible unconfigured secrets in the sandbox shell environment, sorted by variable name, with no secret values.
    pub struct SandboxCredentialSuggestionsResult {
        /// Candidates for user review. Empty when sandboxing is disabled or no unconfigured candidates are present.
        "suggestions" => pub suggestions: Vec<SandboxCredentialSuggestion>,
    }

    /// Request to disable sandboxing for the current session while resolving an active sandbox-bypass permission prompt.
    pub struct SandboxDisableForSessionRequest {
        /// Optional attribution for the permission decision. A claim that a person decided (`source` `human_response`) counts only from the session's authenticated owning connection or the in-process host.
        "decisionContext" if is_none => pub decision_context: Option<PermissionDecisionContext>,
        /// Identifier of the exact pending sandbox-bypass permission request that authorized the session opt-out.
        "requestId" => pub request_id: RequestId,
    }

    /// Result of attempting to disable sandboxing for the current session.
    pub struct SandboxDisableForSessionResult {
        /// The authoritative sandbox enabled state after the operation.
        "enabled" => pub enabled: bool,
        /// Whether this call resolved the pending request and applied the session opt-out.
        "success" => pub success: bool,
    }

    /// A sandbox config and the per-feature routing flag to resolve it for.
    pub(crate) struct SandboxEffectiveForOptionalParams {
        /// The routing flag naming the feature being launched, such as `sandboxMcpServers` or `sandboxLspServers`.
        "routingFlag" => pub routing_flag: String,
        /// The session's resolved `sandbox` slice. Omitted when the host has none, which yields a disabled sandbox rather than an error.
        "sandbox" if is_none => pub sandbox: Option<serde_json::Value>,
    }

    /// One slash command, as typed, to test against the enforcement-block allowlist.
    pub(crate) struct SandboxEnforcementCommandAllowedParams {
        /// The command's arguments, in order. Pass an empty array for a bare command: several entries in the allowlist admit the bare form and refuse every argument.
        "args" => pub args: Vec<String>,
        /// The command name as the user typed it, with or without its leading slash.
        "commandName" => pub command_name: String,
    }

    /// Managed sandbox enforcement state for a session.
    pub struct SandboxEnforcementStatus {
        /// Whether an enforcement failure has permanently blocked the session.
        "blocked" => pub blocked: bool,
        /// The first sandbox enforcement failure that blocked the session.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the effective managed policy requires an available sandbox backend.
        "required" => pub required: bool,
    }

    /// One file-picker suggestion offered up for the sandbox filesystem check.
    pub(crate) struct SandboxPickerCandidate {
        /// Whether the suggestion is a directory. A directory the policy does not itself allow may still be needed as a waypoint to an allowed subtree.
        "isDirectory" => pub is_directory: bool,
        /// Absolute path the suggestion would attach.
        "path" => pub path: String,
    }

    /// A batch of file-picker candidates to check against a prepared policy.
    pub(crate) struct SandboxFilterPickerCandidatesParams {
        /// The candidates to check, in the order the answers are returned.
        #[doc(hidden)]
        "candidates" => pub(crate) candidates: Vec<SandboxPickerCandidate>,
        /// The session's working directory, matching the one the policy was prepared from.
        "cwd" => pub cwd: String,
        /// The policy returned by `sandbox.preparePickerPolicy`. Omitted keeps every candidate.
        "sandbox" if is_none => pub sandbox: Option<serde_json::Value>,
    }

    /// Per-candidate allow decisions, positionally aligned with the request.
    pub(crate) struct SandboxFilterPickerCandidatesResult {
        /// One decision per candidate, in the same order. Always the same length as the request's `candidates`.
        "allowed" => pub allowed: Vec<bool>,
    }

    /// The fixed command that makes one manual host change. The runtime builds it only from its own table.
    pub struct SandboxFixCommand {
        /// Program and arguments to run without a surrounding shell, in an interactive terminal. Starts with `sudo` unless the runtime runs as root, so any password prompt appears in that terminal.
        "argv" => pub argv: Vec<String>,
        /// True when the change weakens a security setting for every program on the machine, such as allowing unprivileged user namespaces. Ask for consent to it separately, and never run it as part of a package install.
        "lowersSecurity" => pub lowers_security: bool,
    }

    /// Remote MCP endpoint and the host's existing proxy secret directory.
    pub struct SandboxGetRemoteMcpEgressRequest {
        /// Existing proxy secret directory on the runtime host.
        "secretConfigDir" if is_none => pub secret_config_dir: Option<String>,
        /// Target endpoint for the session network policy decision.
        "url" if is_none => pub url: Option<String>,
    }

    /// Session-owned remote MCP egress decision. A denial forbids connection.
    pub struct SandboxGetRemoteMcpEgressResult {
        /// Reason a connection is forbidden; absent when allowed.
        "deniedReason" if is_none => pub denied_reason: Option<String>,
        /// Authorized proxy URL; absent for a direct connection or a denial.
        "proxyUrl" if is_none => pub proxy_url: Option<String>,
    }

    /// Request to accept the sandbox path grant offered on an active sandbox escalation permission prompt.
    pub struct SandboxGrantPathForRequestRequest {
        /// Optional attribution for the permission decision. A claim that a person decided (`source` `human_response`) counts only from the session's authenticated owning connection or the in-process host.
        "decisionContext" if is_none => pub decision_context: Option<PermissionDecisionContext>,
        /// Identifier of the exact pending sandbox escalation permission request whose sandboxPathGrant to accept.
        "requestId" => pub request_id: RequestId,
    }

    /// Result of accepting a sandbox path grant.
    pub struct SandboxGrantPathForRequestResult {
        /// Whether this call resolved the pending request and added the path to the session's sandbox policy.
        "success" => pub success: bool,
    }

    /// Whether this host can run one sandbox policy feature. A session whose effective policy uses an unsupported feature fails each sandboxed command with `reason`, except `filesystem_enumeration`, whose absence degrades sandboxed PowerShell instead of failing it.
    pub struct SandboxHostCapability {
        /// The policy feature, as an extensible string: ignore names you do not recognize. Known values: `network` (sandboxed commands can reach the network; on Linux this needs the tooling for Bubblewrap's private network namespace, such as slirp4netns), `network_filtering` (host rules and the sandbox proxy; on Linux this needs the same tooling as `network`; on Windows it needs Process Security Environment 1.1 host-loopback support or MXC's PSEC 1.0-only proxy-loopback compatibility capability, and a policy that uses it must also set `network.allowLocalNetwork`; compatibility applies only to an explicit identity-less runtime proxy, not general host-loopback access, and other policy restrictions still apply), `denied_paths` (native enforcement of `filesystem.deniedPaths`), `shell` (shell commands inside the sandbox), and `filesystem_enumeration` (enumerate-only filesystem grants: PowerShell's drive roots and `filesystem.enumeratePaths`; on Windows this needs Process Security Environment 1.1 filesystem enumeration support, and without it sandboxed PowerShell still runs but cannot resolve its current location, and `filesystem.enumeratePaths` entries are ignored; other platforms always report it).
        "name" => pub name: String,
        /// Human-readable reason and remedy when the feature is unsupported, such as a package to install or an OS update. Present only when `supported` is false.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether this host can run the feature.
        "supported" => pub supported: bool,
    }

    /// The fixed command that installs every requirement whose fix is `install`. The runtime builds it only from its own package table.
    pub struct SandboxInstallPlan {
        /// Program and arguments to run without a surrounding shell, in an interactive terminal. Starts with `sudo` unless the runtime runs as root, so any password prompt appears in that terminal; the package manager itself runs non-interactively.
        "argv" => pub argv: Vec<String>,
        /// The host's package manager: `apt`, `dnf`, `yum`, `zypper` or `pacman`.
        "packageManager" => pub package_manager: String,
        /// Packages the command installs.
        "packages" => pub packages: Vec<String>,
    }

    /// Existing result of the sandbox operation on its original transport owner.
    pub(crate) struct SandboxInvokeOwnedResult {
        /// Operation-specific result, including null for operations without a value.
        "value" => pub value: serde_json::Value,
    }

    /// Effective sandbox and managed policy used for the learning-mode probe.
    pub(crate) struct SandboxLearningModeStartParams {
        /// Effective sandbox configuration.
        "config" => pub config: serde_json::Value,
        /// Authoritative managed sandbox floor.
        "managedSandbox" if is_none => pub managed_sandbox: Option<serde_json::Value>,
    }

    /// One sandbox value to normalize before saving it.
    pub(crate) struct SandboxNormalizeInputParams {
        /// Runtime rule to apply.
        "kind" => pub kind: SandboxInputKind,
        /// User-entered value.
        "value" => pub value: String,
    }

    /// Normalized value, absent when the runtime rejects a proxy URL.
    pub(crate) struct SandboxNormalizeInputResult {
        /// Accepted value. Invalid host patterns produce a request error.
        "value" if is_none => pub value: Option<String>,
    }

    /// The path a user is about to grant.
    pub(crate) struct SandboxPathGrantWarningParams {
        /// Whether the grant is read-only. Omitted means read/write, which gets the stricter advice.
        "readOnly" if is_none => pub read_only: Option<bool>,
        /// The grant as it will reach the sandbox: unquoted, anchored to the session's working directory and normalized. A relative path can give a false negative.
        "resolvedPath" => pub resolved_path: String,
    }

    /// Sparse entry-level add/remove delta for one authored sandbox filesystem path list.
    pub struct SandboxPathListEdit {
        /// Literal path entries to append to the target list.
        "add" if is_none => pub add: Option<Vec<String>>,
        /// Authored filesystem branch (`common`, `windows`, `linux`, or `macos`) to edit.
        "branch" => pub branch: SandboxPathBranch,
        /// Filesystem path list key to edit within the target branch.
        "list" => pub list: SandboxPathListKey,
        /// Literal path entries to remove from the target list.
        "remove" if is_none => pub remove: Option<Vec<String>>,
    }

    /// Policy values a host needs to describe the effective sandbox.
    pub(crate) struct SandboxPolicyPresentationParams {
        /// Whether managed policy allows an individual command bypass.
        "allowBypass" if is_none => pub allow_bypass: Option<bool>,
        /// Effective sandbox configuration, after managed composition.
        "config" => pub config: serde_json::Value,
        /// Whether unresolved policy enabled the fail-closed sandbox floor.
        "enabledByUndeterminedPolicy" if is_none => pub enabled_by_undetermined_policy: Option<bool>,
        /// Whether managed policy requires the sandbox.
        "managedRequiresSandbox" if is_none => pub managed_requires_sandbox: Option<bool>,
        /// Whether the managed policy remains unresolved.
        "policyUndetermined" if is_none => pub policy_undetermined: Option<bool>,
        /// Explicit sandbox flag, before feature gating.
        "sandboxFlag" if is_none => pub sandbox_flag: Option<bool>,
        /// Saved user preference before the managed floor applies.
        "userSandboxEnabled" if is_none => pub user_sandbox_enabled: Option<bool>,
    }

    /// The working directory and sandbox settings to build a file-picker policy from.
    pub(crate) struct SandboxPreparePickerPolicyParams {
        /// The session's working directory. Git discovery and grant canonicalization are resolved against it.
        "cwd" => pub cwd: String,
        /// The session's resolved `sandbox` slice. Omitted, or disabled, yields no policy and every candidate is kept.
        "sandbox" if is_none => pub sandbox: Option<serde_json::Value>,
    }

    /// The prepared file-picker policy, or none when the sandbox is disabled.
    pub(crate) struct SandboxPreparePickerPolicyResult {
        /// The prepared policy to pass back to `sandbox.filterPickerCandidates`. Absent when the sandbox is disabled or absent, in which case filtering keeps every candidate.
        "sandboxJson" if is_none => pub sandbox_json: Option<serde_json::Value>,
    }

    /// Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings.
    pub struct SandboxProxyCaProfileRequest {
        /// Copilot configuration directory that owns the certificate authority and saved credential hosts. Omit it to use the runtime's default Copilot home.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// The sandbox configuration that the host gives its sessions. The runtime reads the credential hosts from `auth` and `credentials`; it ignores `enabled` and the other fields.
        "sandboxConfig" if is_none => pub sandbox_config: Option<SandboxConfig>,
    }

    /// Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings.
    pub struct SandboxProxyCaRequest {
        /// The sandbox configuration that the host gives its sessions. The runtime reads the credential hosts from `auth` and `credentials`; it ignores `enabled` and the other fields.
        "sandboxConfig" if is_none => pub sandbox_config: Option<SandboxConfig>,
    }

    /// A certificate file and the credential hosts permitted by the caller for OS trust.
    pub struct SandboxProxyCaTrustCertificateRequest {
        /// Additional permitted credential hosts. The runtime always includes the selected profile's saved credential hosts and validates the certificate constraints before it changes OS trust.
        "allowHosts" => pub allow_hosts: Vec<String>,
        /// Public certificate file to validate and trust. Omit it to trust the certificate stored in the selected Copilot home.
        "certificateFile" if is_none => pub certificate_file: Option<String>,
        /// Copilot configuration directory whose saved credential hosts authorize trust. Omit it to use the default Copilot home.
        "configDir" if is_none => pub config_dir: Option<String>,
    }

    /// The stored sandbox proxy password, if one is present.
    pub struct SandboxProxySecretGetResult {
        /// The stored password. Absent when no entry exists in either the keychain or the on-disk fallback store.
        "value" if is_none => pub value: Option<String>,
    }

    /// The sandbox proxy password to store.
    pub struct SandboxProxySecretSaveRequest {
        /// The password to store for the sandbox proxy.
        "value" => pub value: String,
    }

    /// Where the sandbox proxy password was stored.
    pub struct SandboxProxySecretSaveResult {
        /// Whether the OS keychain accepted the value. False means it was written to the on-disk fallback store instead, which is still readable by `sandbox.proxySecret.get`.
        "storedInKeychain" => pub stored_in_keychain: bool,
    }

    /// One host dependency of the command sandbox.
    pub struct SandboxRequirement {
        /// What the host has, such as an installed version. Absent when missing or unknown.
        "actual" if is_none => pub actual: Option<String>,
        /// What is wrong and, for a manual fix, what to change.
        "detail" if is_none => pub detail: Option<String>,
        /// What the sandbox needs, such as `≥ 0.5.0` or `read/write`.
        "expected" if is_none => pub expected: Option<String>,
        /// How to fix it when it is not met.
        "fix" => pub fix: SandboxRequirementFix,
        /// Command that makes the manual change `detail` describes, such as loading a kernel module or setting a sysctl. Present only when `fix` is `manual`, the runtime knows the command, and this user can become root on the kernel it changes; never in a container.
        "fixCommand" if is_none => pub fix_command: Option<SandboxFixCommand>,
        /// Stable identifier. Known values: `bubblewrap`, `slirp4netns`, `util_linux`, `iproute2`, `iptables`, `iptables_backend`, `nf_conntrack`, `dev_net_tun`, `namespaces` and `shell_tools`. Later runtimes can add identifiers.
        "id" => pub id: String,
        /// The kind of dependency.
        "kind" => pub kind: SandboxRequirementKind,
        /// Human-readable name.
        "label" => pub label: String,
        /// Package that provides it on this host's package manager, when known.
        "package" if is_none => pub package: Option<String>,
        /// Whether the requirement is met.
        "status" => pub status: SandboxRequirementStatus,
    }

    /// One step of sandbox verification.
    pub struct SandboxVerificationCheck {
        /// Why the check failed. Present only when `passed` is false.
        "detail" if is_none => pub detail: Option<String>,
        /// Known values, in order: `bwrap` (a Bubblewrap sandbox starts), `sandboxFilesystem` (a sandbox writes a read/write path and is refused a read-only and a denied one), `sandboxNetwork` (a sandbox with a private network starts and, when the host reaches the probe URL without a proxy, reaches it too) and `network` (the host reaches the probe URL without the sandbox; reported only when curl is installed, and informational). Later runtimes can add identifiers.
        "id" => pub id: String,
        /// Whether the check succeeded.
        "passed" => pub passed: bool,
    }

    /// Saved preference to adopt after clearing this session's temporary choices.
    pub struct SandboxResetSessionChoicesRequest {
        /// Host preference before the runtime applies the managed floor.
        "config" => pub config: serde_json::Value,
        /// Origin of the saved preference; this field grants no bypass authority.
        "configSource" => pub config_source: SandboxConfigSource,
    }

    /// The user's sandbox settings and the managed sandbox floor to raise them to.
    pub(crate) struct SandboxResolveFlooredConfigParams {
        /// The effective managed `sandbox` slice acting as a floor. Omitted when no administrator policy applies, in which case the user's own settings stand unchanged.
        "managedSandbox" if is_none => pub managed_sandbox: Option<serde_json::Value>,
        /// The user's own `sandbox` settings slice. Omitted when the user has configured none, which still yields the managed floor rather than a disabled sandbox.
        "userSandbox" if is_none => pub user_sandbox: Option<serde_json::Value>,
    }

    /// The user's sandbox settings raised to the managed floor.
    pub struct SandboxResolveFlooredConfigResult {
        /// The floored sandbox config, normalized through the declared sandbox shape so only declared fields in a fixed order are present.
        "sandboxJson" => pub sandbox_json: serde_json::Value,
    }

    /// Effective session policy and runtime-owned session choices.
    pub struct SandboxSessionState {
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

    /// The host context to read sandbox settings from.
    pub struct SandboxSettingsLoadRequest {
        /// The configuration directory, home directory, and environment used to resolve settings.json.
        "context" => pub context: UserSettingsHostContext,
        /// Reject a settings warning instead of returning recovered settings, for a caller about to edit the document.
        "rejectWarnings" if is_none => pub reject_warnings: Option<bool>,
    }

    /// The resolved sandbox settings and the user's sparse stored override.
    pub struct SandboxSettingsLoadResult {
        /// Verbatim authored userPolicy.filesystem projection preserving absent keys and explicit empty arrays.
        "authoredFilesystem" if is_none => pub authored_filesystem: Option<SandboxAuthoredFilesystem>,
        /// Runtime execution OS target when supported, omitted when unknown.
        "executionTarget" if is_none => pub execution_target: Option<SandboxExecutionTarget>,
        /// Sandbox settings with all runtime defaults applied.
        "resolved" => pub resolved: serde_json::Value,
        /// The resolved path to the user's settings.json file.
        "settingsPath" => pub settings_path: String,
        /// The stored sandbox object, or an empty object when the user has no override.
        "stored" => pub stored: serde_json::Value,
    }

    /// A literal sandbox path grant to save in the user's settings.
    pub struct SandboxSettingsPersistPathGrantRequest {
        /// The configuration directory, home directory, and environment used to resolve settings.json.
        "context" => pub context: UserSettingsHostContext,
        /// The path grant to persist, including read-only entries to remove by their exact stored spelling.
        "grant" => pub grant: PermissionSandboxPathGrant,
    }

    /// A sandbox settings patch and the host context that selects its settings file.
    pub struct SandboxSettingsUpdateRequest {
        /// The configuration directory, home directory, and environment used to resolve settings.json.
        "context" => pub context: UserSettingsHostContext,
        /// Optional sparse entry-level deltas for authored filesystem path lists.
        "filesystemEdits" if is_none => pub filesystem_edits: Option<Vec<SandboxPathListEdit>>,
        /// Sandbox settings changes. Filesystem, network, and seatbelt fields merge into userPolicy; other supported fields merge at the sandbox root.
        "patch" => pub patch: serde_json::Value,
        /// Optional local session ID used to validate newly introduced Windows Enumerate overlaps against the session's effective policy before saving.
        "validationSessionId" if is_none => pub validation_session_id: Option<String>,
    }

    /// The managed sandbox policy in force, which selects which remedy the notice offers.
    pub(crate) struct SandboxUnsupportedStartupNoticeParams {
        /// True when the sandbox stayed on only because the managed policy could not be determined. Distinguishes a policy that positively enforces the sandbox from one that merely failed to resolve, which is the difference between telling the user to contact an administrator and telling them to wait. Defaults to false.
        "enabledByUndeterminedPolicy" if is_none => pub enabled_by_undetermined_policy: Option<bool>,
        /// The managed `sandbox` slice, when a policy supplies one. The notice treats the sandbox as enforced only when this both enables it and sets `failIfUnavailable`, because a managed sandbox that tolerates being unavailable still leaves the user able to turn it off.
        "managedSandbox" if is_none => pub managed_sandbox: Option<serde_json::Value>,
    }
}

/// Request for an admitted host to use its original remote sandbox owner.
#[doc = experimental_type_docs!()]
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

/// Extensible [`SandboxResetSessionChoicesRequest`], including inputs added after it was published.
///
/// Required inputs are [`SandboxResetSessionChoicesOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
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

wire_struct! {
    /// Effective session policy and runtime-owned session choices.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SandboxSessionState` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct SandboxSessionStateDetails {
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
}

/// Extensible identifier of a sandbox policy feature whose availability varies between hosts. A plain string, so an older client decodes a name added by a newer runtime; ignore names you do not recognize. Known values: `network` — sandboxed commands can reach the network (`network.allowOutbound`, on by default); on Linux this needs the tooling for Bubblewrap's private network namespace, such as slirp4netns. `network_filtering` — host rules and the sandbox proxy (`network.allowedHosts`, `network.blockedHosts`, `network.proxy`); on Linux this needs the same tooling as `network`; on Windows it needs Process Security Environment 1.1 host-loopback support or MXC's PSEC 1.0-only proxy-loopback compatibility capability, and a policy that uses it must also set `network.allowLocalNetwork`, because Windows reaches the local proxy only together with private-network access. Compatibility applies only to an explicit identity-less runtime proxy, not general host-loopback access, and other policy restrictions still apply. `denied_paths` — native enforcement of `filesystem.deniedPaths`; on Windows this needs a version whose sandbox contract reports denied-path support. `shell` — shell commands inside the sandbox: bash on macOS and Linux, PowerShell on Windows. `filesystem_enumeration` — enumerate-only filesystem grants, which PowerShell's drive roots and `filesystem.enumeratePaths` use on Windows; this needs a version with Process Security Environment 1.1 filesystem enumeration support. Without it, sandboxed PowerShell still runs, but `Get-Location` may report the drive root, `Set-Location` may fail, and relative paths may resolve against the drive root; the session also receives a `session.warning` with `warningType` `sandbox`. `filesystem.enumeratePaths` entries are ignored. Other platforms always report it.
#[doc = experimental_type_docs!()]
pub type SandboxHostCapabilityName = String;

/// True when the untrusted stale certificate authority was replaced.
#[doc = experimental_type_docs!()]
pub type SandboxProxyCaRotateIfUntrustedResult = bool;

/// True when the ordinary installation offer was declined.
#[doc = experimental_type_docs!()]
pub type SandboxProxyCaGetDeclinedResult = bool;

/// True when this process can offer installing the sandbox credential-proxy certificate authority into OS trust.
#[doc = experimental_type_docs!()]
pub type SandboxProxyCaCheckInstallationSupportResult = bool;

/// True when the sandbox configuration uses the credential proxy and can need certificate-authority setup.
#[doc = experimental_type_docs!()]
pub type SandboxProxyCaCheckRelevanceResult = bool;

/// The effective sandbox settings, with every unset value resolved to its default.
#[doc = experimental_type_docs!()]
pub type SandboxSettingsApplyDefaultsResult = HashMap<String, serde_json::Value>;

/// The settings file selected by the supplied configuration directory, home directory, and environment.
#[doc = experimental_type_docs!()]
pub type SandboxSettingsGetPathResult = String;

/// The runtime-local temporary directory allowed by the default sandbox grants, with Node-style trailing-separator trimming.
#[doc = experimental_type_docs!()]
pub type SandboxGetTemporaryDirectoryResult = String;

/// Whether both configurations describe the same effective sandbox.
#[doc = experimental_type_docs!()]
pub type SandboxConfigsEqualResult = bool;

/// True when an OS-level sandbox can run on this host.
#[doc = experimental_type_docs!()]
pub type SandboxCheckPlatformSupportResult = bool;

/// True when the sandbox on this host can reach host loopback directly.
#[doc = experimental_type_docs!()]
pub type SandboxCheckWindowsHostLoopbackSupportResult = bool;

/// The user-facing refusal, including the platform remedy and the documentation link.
#[doc = experimental_type_docs!()]
pub type SandboxGetUnsupportedMessageResult = String;

/// The user-facing notice that a saved sandbox setting is inert for this session.
#[doc = experimental_type_docs!()]
pub type SandboxGetUnsupportedSettingDisabledNoticeResult = String;

/// True when the command stays available while enforcement is blocked.
#[doc = experimental_type_docs!()]
pub type SandboxCheckEnforcementCommandResult = bool;

experimental_wire! { closed_enum;
    /// Runtime OS target used to resolve sandbox platform filesystem overrides.
    pub enum SandboxExecutionTarget {
        /// Windows sandbox execution target.
        Windows => "windows",
        /// Linux sandbox execution target.
        Linux => "linux",
        /// macOS sandbox execution target.
        Macos => "macos",
    }

    /// Normalization rule for a sandbox setting.
    pub enum SandboxInputKind {
        /// Normalizes a credential host pattern.
        HostPattern => "hostPattern",
        /// Normalizes a proxy URL for sandbox settings.
        ProxyUrl => "proxyUrl",
        /// Normalizes a proxy URL for host proxy resolution.
        ProxyResolutionUrl => "proxyResolutionUrl",
    }

    /// Authored filesystem branch targeted by a sparse sandbox path edit.
    pub enum SandboxPathBranch {
        /// Shared top-level userPolicy.filesystem path lists.
        Common => "common",
        /// Windows-specific overrides under userPolicy.filesystem.platforms.windows.
        Windows => "windows",
        /// Linux-specific overrides under userPolicy.filesystem.platforms.linux.
        Linux => "linux",
        /// macOS-specific overrides under userPolicy.filesystem.platforms.macos.
        Macos => "macos",
    }

    /// Filesystem path list targeted by a sparse sandbox path edit.
    pub enum SandboxPathListKey {
        /// Paths with read and write access.
        ReadwritePaths => "readwritePaths",
        /// Paths with read-only access.
        ReadonlyPaths => "readonlyPaths",
        /// Paths explicitly denied access.
        DeniedPaths => "deniedPaths",
        /// Windows-only directories that can be listed without accessing contents.
        EnumeratePaths => "enumeratePaths",
    }

    /// State of the persistent certificate authority of the sandbox credential proxy.
    pub enum SandboxProxyCaState {
        /// This platform has no supported OS trust store. The proxy uses a per-process certificate bundle.
        Unsupported => "unsupported",
        /// OS trust does not include the certificate authority, or none is stored.
        NotInstalled => "notInstalled",
        /// OS trust includes the stored certificate authority.
        Installed => "installed",
        /// The runtime could not read the certificate authority or the OS trust store.
        Error => "error",
    }

    /// How an unmet sandbox requirement can be fixed.
    pub enum SandboxRequirementFix {
        /// The report's `install` command installs or upgrades it.
        Install => "install",
        /// The user must change the host, such as a kernel module, security policy or device permission. The runtime never makes these changes; `fixCommand`, when present, is the command that does.
        Manual => "manual",
        /// Nothing to fix.
        None => "none",
    }

    /// The kind of host dependency a sandbox requirement describes.
    pub enum SandboxRequirementKind {
        /// A program from a package.
        Package => "package",
        /// A program that must be at least a minimum version.
        Version => "version",
        /// A kernel or security feature.
        Capability => "capability",
        /// A device node.
        Device => "device",
    }

    /// Whether a sandbox requirement is met.
    pub enum SandboxRequirementStatus {
        /// The requirement is met.
        Ok => "ok",
        /// The program, module or device is not present.
        Missing => "missing",
        /// The program is older than `expected`.
        Outdated => "outdated",
        /// Present, but host configuration prevents the sandbox from using it.
        Blocked => "blocked",
        /// The runtime could not check it.
        UnknownValue => "unknown",
    }
}

shared_wire_struct! {
    /// The documentation URL a host cites when it declines or downgrades a sandbox setting.
    #[doc = experimental_type_docs!()]
    pub struct SandboxDocsUrlResult,
    pub struct SandboxGetDocsUrlResult {
        /// Documentation URL describing the sandbox and the settings that control it.
        "url" => pub url: String,
    }

    /// The sandbox a named feature actually launches under.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SandboxEffectiveForOptionalResult,
    pub(crate) struct SandboxResolveForOptionalResult {
        /// The effective sandbox config for the requested feature, or a disabled sandbox when the feature is routed out of it.
        "sandboxJson" => pub sandbox_json: serde_json::Value,
    }

    /// Whether the host running this runtime can run the command sandbox. The runtime checks `supported` once per process. A capability answer can change while the process runs, for example after the user installs a missing package.
    #[doc = experimental_type_docs!()]
    pub struct SandboxHostSupport,
    pub struct SandboxGetHostSupportResult {
        /// Sandbox policy features whose availability varies between hosts that can run the backend. Empty when `supported` is false, because no feature can run without a backend. Later runtimes can add entries; ignore an entry whose `name` you do not recognize.
        "capabilities" => pub capabilities: Vec<SandboxHostCapability>,
        /// Human-readable reason the sandbox cannot run on this host. Present only when `supported` is false.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether a process-containment backend is usable on this host: Seatbelt on macOS, Bubblewrap on Linux, or ProcessContainer on Windows.
        "supported" => pub supported: bool,
    }

    /// How shell commands start under the managed learning policy.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SandboxLearningModeStartResult,
    pub(crate) struct SandboxGetLearningModeStartResult {
        /// Explanation when the host cannot apply the managed learning policy.
        "notice" if is_none => pub notice: Option<String>,
        /// Whether the host can allow and record denials.
        "relaxed" => pub relaxed: bool,
    }

    /// Advice for a path grant, when it needs any.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SandboxPathGrantWarningResult,
    pub(crate) struct SandboxGetPathGrantWarningResult {
        /// The user-facing warning. Absent when the grant needs none, so a host can call unconditionally and show only what it gets.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Authoritative policy labels and opt-out capability for a host.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SandboxPolicyPresentationResult,
    pub(crate) struct SandboxGetPolicyPresentationResult {
        /// Notice used when the user declines an advisory managed floor.
        "advisoryFloorDeclinedNotice" => pub advisory_floor_declined_notice: String,
        /// Whether the effective policy permits a session opt-out.
        "allowsOptOut" => pub allows_opt_out: bool,
        /// Notice when managed policy overrides an explicit flag.
        "flagOverriddenByPolicyNotice" if is_none => pub flag_overridden_by_policy_notice: Option<String>,
        /// Notice when managed policy enables the sandbox.
        "managedFloorNotice" if is_none => pub managed_floor_notice: Option<String>,
    }

    /// Result of creating the persistent certificate authority of the sandbox credential proxy.
    #[doc = experimental_type_docs!()]
    pub struct SandboxProxyCaCreateResult,
    pub struct SandboxProxyCaCreateForConfigDirResult {
        /// Absolute path of the public certificate of the certificate authority, in PEM format.
        "certificatePath" => pub certificate_path: String,
    }

    /// Status of the persistent certificate authority of the sandbox credential proxy.
    #[doc = experimental_type_docs!()]
    pub struct SandboxProxyCaStatus,
    pub struct SandboxProxyCaRemoveForConfigDirResult,
    pub struct SandboxProxyCaGetStatusResult,
    pub struct SandboxProxyCaRotateResult,
    pub struct SandboxProxyCaTrustResult,
    pub struct SandboxProxyCaGetStatusForConfigDirResult,
    pub struct SandboxProxyCaRotateForConfigDirResult,
    pub struct SandboxProxyCaTrustForConfigDirResult,
    pub struct SandboxProxyCaTrustCertificateResult,
    pub struct SandboxProxyCaRemoveResult {
        /// Whether this process can add the certificate authority to OS trust without credentials from a different user. False where OS trust is unsupported, and on Windows when the process cannot elevate itself to write the machine trust store. When false, do not offer to set up the certificate authority.
        "canInstall" => pub can_install: bool,
        /// Human-readable reason for the state. On `installed` or `notInstalled`, present only when the certificate authority must be rotated, and then says why.
        "detail" if is_none => pub detail: Option<String>,
        /// The state of the certificate authority.
        "state" => pub state: SandboxProxyCaState,
    }

    /// Where this runtime keeps the sandbox proxy password.
    #[doc = experimental_type_docs!()]
    pub struct SandboxProxySecretLocation,
    pub struct SandboxProxySecretGetLocationResult {
        /// Absolute path of the credential store holding the sandbox proxy password. The proxy password belongs to no MCP server, so it is kept in its own directory rather than in the MCP secret store.
        "configDir" => pub config_dir: String,
        /// Identifier of the proxy password entry within that store. Derived from the configuration directory, so two Copilot homes on one machine never share an entry. Use it to recognize a `${secret:…}` reference in stored settings as this runtime's own proxy password.
        "secretId" => pub secret_id: String,
    }

    /// Every host dependency of the command sandbox and how to install the missing ones. Only Linux has installable dependencies; other platforms report no requirements.
    #[doc = experimental_type_docs!()]
    pub struct SandboxRequirementsReport,
    pub struct SandboxCheckRequirementsResult {
        /// Why the sandbox cannot run on this host whatever is installed, such as Alpine Linux, or on other platforms the host's unsupported reason.
        "blockedReason" if is_none => pub blocked_reason: Option<String>,
        /// Command that installs the requirements whose fix is `install`. Absent when nothing can be installed.
        "install" if is_none => pub install: Option<SandboxInstallPlan>,
        /// Each requirement, in display order. Empty when `blockedReason` is set and on platforms other than Linux.
        "requirements" => pub requirements: Vec<SandboxRequirement>,
    }

    /// Result of running the sandbox for real to check that its host dependencies work.
    #[doc = experimental_type_docs!()]
    pub struct SandboxRequirementsVerification,
    pub struct SandboxVerifyRequirementsResult {
        /// The checks that ran, in order. Empty on platforms other than Linux, where `passed` reports host support.
        "checks" => pub checks: Vec<SandboxVerificationCheck>,
        /// Whether every check except `network` passed. Whether the host is online says nothing about the sandbox, so `network` never decides readiness.
        "passed" => pub passed: bool,
        /// True when every check passed but this runtime process still reports the sandbox as unsupported, because it probed the host before the fix. Restart the process so sessions can use the sandbox and the unsupported warning stops. A network capability the process refused is re-checked in place and never requires a restart.
        "restartRequired" => pub restart_required: bool,
    }

    /// The startup warning, absent when the machine can run a sandbox.
    #[doc = experimental_type_docs!()]
    pub(crate) struct SandboxUnsupportedStartupNoticeResult,
    pub(crate) struct SandboxGetUnsupportedStartupNoticeResult {
        /// The user-facing warning, carrying the platform remedy and the recovery the policy in force actually allows. Absent when this machine supports a sandbox, so a host can call unconditionally and print only what it gets.
        "notice" if is_none => pub notice: Option<String>,
    }
}
