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
    /// Authenticated account entry returned by `account.getAllUsers`.
    pub struct AccountAllUsers {
        /// Credential-free authentication identity for this user
        "authInfo" => pub auth_info: AuthIdentity,
        /// Opaque identifier accepted by account and model selection APIs
        "selectionId" if is_none => pub selection_id: Option<String>,
        /// Associated token, if available
        "token" if is_none => pub token: Option<String>,
    }

    /// The runtime's new credential-free authentication state after its signed-in account changed.
    pub(crate) struct AccountAuthChangedNotification {
        /// New authentication information. Absent when no account is signed in.
        "authInfo" if is_none => pub auth_info: Option<AuthIdentity>,
        /// Opaque credential selector for the signed-in account, as returned by `account.getAllUsers`. Absent when no account is signed in.
        "selectionId" if is_none => pub selection_id: Option<String>,
    }

    /// Advance a flow, with a plaintext decision only when requested.
    pub struct AccountAuthenticateAdvanceRequest {
        /// Explicit decision after a plaintext-consent-required result.
        "allowPlaintext" if is_none => pub allow_plaintext: Option<bool>,
        /// Identifier returned by account.authenticate.begin.
        "flowId" => pub flow_id: String,
    }

    /// Open the GitHub authorization URL.
    pub struct AccountAuthenticateStepOpenUrl {
        /// Authentication step variant discriminator.
        "kind" => pub kind: AccountAuthenticateStepOpenUrlKind,
        /// URL to open in a browser.
        "url" => pub url: String,
    }

    /// Show the authorization code and verification URL.
    pub struct AccountAuthenticateStepDeviceCode {
        /// Time until the code expires, in seconds.
        "expiresIn" => pub expires_in: i64,
        /// Minimum polling interval, in seconds.
        "interval" => pub interval: i64,
        /// Authentication step variant discriminator.
        "kind" => pub kind: AccountAuthenticateStepDeviceCodeKind,
        /// Short code the user enters in their browser.
        "userCode" => pub user_code: String,
        /// Verification URL for the code.
        "verificationUri" => pub verification_uri: String,
    }

    /// Secure storage is unavailable; ask before saving plaintext.
    pub struct AccountAuthenticateStepPlaintextConsentRequired {
        /// Authentication step variant discriminator.
        "kind" => pub kind: AccountAuthenticateStepPlaintextConsentRequiredKind,
    }

    /// The account was saved but was not activated.
    pub struct AccountAuthenticateStepCompleted {
        /// Credential-free metadata for the saved account.
        "account" => pub account: Account,
        /// Authentication step variant discriminator.
        "kind" => pub kind: AccountAuthenticateStepCompletedKind,
    }

    /// Authentication ended without completing.
    pub struct AccountAuthenticateStepFailed {
        /// Authentication step variant discriminator.
        "kind" => pub kind: AccountAuthenticateStepFailedKind,
        /// Human-readable explanation.
        "message" => pub message: String,
        /// Machine-readable failure reason.
        "reason" => pub reason: AccountAuthenticateFailure,
    }

    /// Selects the credential an account read uses.
    pub(crate) struct AccountCredentialSessionRequest {
        /// A session this connection owns. Its account supplies the credential. Omission selects the connection's account.
        #[doc(hidden)]
        "sessionId" if is_none => pub(crate) session_id: Option<SessionId>,
    }

    /// The authentication identity whose shared wording should be rendered.
    pub(crate) struct AccountDescribeAuthInfoRequest {
        /// Identity to describe.
        "identity" => pub identity: AuthIdentity,
    }

    /// The wording the runtime uses for an authentication identity.
    pub(crate) struct AccountDescribeAuthInfoResult {
        /// One-line description of the identity, suitable after a verb such as "Switched to".
        "description" => pub description: String,
        /// Sign-in banner announcing the authenticated user.
        "message" => pub message: String,
    }

    /// Current authentication state
    pub struct AccountGetCurrentAuthResult {
        /// Authentication errors from the last auth attempt, if any
        "authErrors" if is_none => pub auth_errors: Option<Vec<String>>,
        /// Current authentication information, if authenticated
        "authInfo" if is_none => pub auth_info: Option<AuthIdentity>,
    }

    /// The authentication identity whose gist support should be reported.
    pub(crate) struct AccountGetGistSupportRequest {
        /// Identity to evaluate.
        "identity" => pub identity: AuthIdentity,
    }

    /// Whether the identity can create gists, and why not when it cannot.
    pub(crate) struct AccountGetGistSupportResult {
        /// Machine-readable reason category when unsupported.
        "kind" if is_none => pub kind: Option<String>,
        /// Human-readable explanation to show where the gist action would have been.
        "reason" if is_none => pub reason: Option<String>,
        /// True when the identity can create gists.
        "supported" => pub supported: bool,
    }

    /// Configured names of the GitHub host to resolve.
    pub(crate) struct AccountGetHostUrlRequest {
        /// Host from the Copilot-specific setting, which wins when both are set. A bare hostname is normalized to `https://`.
        "copilotGhHost" if is_none => pub copilot_gh_host: Option<String>,
        /// Host from the general GitHub CLI setting, used when the Copilot-specific one is absent.
        "ghHost" if is_none => pub gh_host: Option<String>,
    }

    /// Absolute base URL of the GitHub host.
    pub(crate) struct AccountGetHostUrlResult {
        /// Absolute base URL, for example `https://github.com`.
        "url" => pub url: String,
    }

    /// Select a saved account or supply a GitHub token. Omit both for the connection's default account.
    pub struct AccountGetQuotaRequest {
        /// Explicit GitHub token. Do not combine with accountId.
        "gitHubToken" if is_none => pub git_hub_token: Option<String>,
    }

    /// Quota usage snapshot for a Copilot quota type, including entitlement, used requests, overage, reset date, and remaining percentage.
    pub struct AccountQuotaSnapshot {
        /// Number of requests included in the entitlement, or -1 for unlimited entitlements
        "entitlementRequests" => pub entitlement_requests: i64,
        /// Whether the user has an unlimited usage entitlement
        "isUnlimitedEntitlement" => pub is_unlimited_entitlement: bool,
        /// Number of additional usage requests made this period
        "overage" => pub overage: f64,
        /// Whether additional usage is allowed when quota is exhausted
        "overageAllowedWithExhaustedQuota" => pub overage_allowed_with_exhausted_quota: bool,
        /// Percentage of entitlement remaining
        "remainingPercentage" => pub remaining_percentage: f64,
        /// Date when the quota resets (ISO 8601 string)
        "resetDate" if is_none => pub reset_date: Option<String>,
        /// Whether usage is still permitted after quota exhaustion
        "usageAllowedWithExhaustedQuota" => pub usage_allowed_with_exhausted_quota: bool,
        /// Number of requests used so far this period
        "usedRequests" => pub used_requests: i64,
    }

    /// Quota for the current or selected account.
    pub struct AccountGetQuotaResult {
        /// Provider-specific information, omitted when no readings are available.
        "details" if is_none => pub details: Option<QuotaDetails>,
        /// Known allowances. An empty list does not imply exhaustion.
        "meters" => pub meters: Vec<QuotaMeter>,
        /// Deprecated: use meters for allowances or details.snapshots for GitHub Copilot budgets. This map contains only monthly Copilot snapshots.
        #[doc(hidden)]
        #[deprecated(note = "use meters for allowances or details.snapshots for GitHub Copilot budgets. This map contains only monthly Copilot snapshots.")]
        "quotaSnapshots" => pub quota_snapshots: HashMap<String, AccountQuotaSnapshot>,
    }

    /// The environment variable supplying a classic personal access token, when one is set.
    pub(crate) struct AccountGetTokenEnvVarResult {
        /// Variable name, for example `GH_TOKEN`. Absent when no classic token is present in the environment.
        "name" if is_none => pub name: Option<String>,
    }

    /// A path to resolve against the selected GitHub host.
    pub(crate) struct AccountGetWebUrlRequest {
        /// Identity whose host the path resolves against. Omit identity to use the public github.com host.
        "identity" if is_none => pub identity: Option<AuthIdentity>,
        /// Host-relative path, without a leading slash, for example `settings/copilot/features`.
        "path" => pub path: String,
    }

    /// An absolute URL on the selected GitHub host.
    pub(crate) struct AccountGetWebUrlResult {
        /// Absolute URL for the requested path.
        "url" => pub url: String,
    }

    /// The immutable configuration for one pre-session authentication owner.
    pub(crate) struct ProcessLoginContext {
        /// The original configuration directory. Omission preserves the default root.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// The host environment snapshot used throughout credential resolution.
        "environment" => pub environment: HashMap<String, String>,
    }

    /// The host facts used for the post-login organization policy evaluation.
    pub(crate) struct ProcessLoginPolicyContext {
        /// The current host environment, including policy provenance restrictions.
        "environment" => pub environment: HashMap<String, String>,
        /// The original user's home directory.
        "homeDirectory" => pub home_directory: String,
        /// The original host platform, such as win32, darwin, or linux.
        "platform" => pub platform: String,
        /// The original host's Node.js version for the existing policy user agent.
        "processVersion" => pub process_version: String,
    }

    /// An account offered by the original login persistence operation.
    pub(crate) struct ProcessLoginAccount {
        /// The account host.
        "host" => pub host: String,
        /// The account provider kind.
        "kind" => pub kind: String,
        /// The account login.
        "login" => pub login: String,
        /// The opaque account selector.
        "selectionId" => pub selection_id: String,
    }

    /// The original login persistence result, without credentials.
    pub(crate) struct ProcessLoginPersistence {
        /// The offered accounts, when account selection is required.
        #[doc(hidden)]
        "accounts" if is_none => pub(crate) accounts: Option<Vec<ProcessLoginAccount>>,
        /// The runtime's original user description, when host and login are available.
        "description" if is_none => pub description: Option<String>,
        /// The authenticated host, when available.
        "host" if is_none => pub host: Option<String>,
        /// The authenticated login, when available.
        "login" if is_none => pub login: Option<String>,
        /// The original completed, needs-plaintext-consent, needs-account-selection, or declined status.
        "status" => pub status: String,
    }

    /// Credentials to validate and store. Omit login to resolve the authenticated user from the token.
    pub struct AccountLoginRequest {
        /// GitHub host URL
        "host" => pub host: String,
        /// User login/username. When omitted, the runtime validates the token and resolves the login from GitHub.
        "login" if is_none => pub login: Option<String>,
        /// GitHub authentication token
        "token" => pub token: String,
    }

    /// Result of a successful login; throws on failure
    pub struct AccountLoginResult {
        /// Whether the credential was persisted to a secure store (system keychain, or the config file when plaintext storage is enabled). False when no secure store was available and the token was not saved, so the consumer can decide how to proceed.
        "storedInVault" => pub stored_in_vault: bool,
    }

    /// User to log out. Do not combine accountId with selectionId or authInfo. When both legacy fields are present, selectionId takes precedence.
    pub struct AccountLogoutRequest {
        /// Authentication identity accepted for compatibility with existing SDK clients
        "authInfo" if is_none => pub auth_info: Option<AuthIdentity>,
        /// Opaque credential selector returned by `account.getAllUsers`
        "selectionId" if is_none => pub selection_id: Option<String>,
    }

    /// Select a signed-in account for this session.
    pub struct AccountSetActiveRequest {
        /// Opaque account identifier from account.list. The runtime resolves the credential and checks its eligibility for this session.
        "accountId" => pub account_id: String,
    }

    /// The authentication identity to enroll in Copilot Free.
    pub(crate) struct AccountSubscribeCopilotFreeRequest {
        /// Identity to enroll, in the shape `session.gitHubAuth.getCurrentAuthInfo` returns. The runtime resolves the credential for it, so no credential is sent.
        "identity" => pub identity: AuthIdentity,
    }

    /// What came of a Copilot Free enrollment attempt.
    pub(crate) struct AccountSubscribeCopilotFreeResult {
        /// `subscribed` when GitHub answered, and `status` then carries its answer. `no-token` when no credential could be resolved for the identity, which is the caller's cue to ask the user to sign in again rather than to report a failure. `failed` when the attempt itself errored, and `message` then explains it.
        "kind" => pub kind: String,
        /// Explanation to show the user. Present on `failed`, and optionally alongside a `subscribed` status.
        "message" if is_none => pub message: Option<String>,
        /// GitHub's enrollment status when `kind` is `subscribed`, for example `subscribed` or `already_subscribed`. Absent otherwise.
        "status" if is_none => pub status: Option<String>,
    }

    /// Advances a browser reauthorization flow. A plaintext decision is accepted only after the runtime requests consent.
    pub(crate) struct AccountWebReauthorizeAdvanceRequest {
        /// Explicit storage decision after a needs-plaintext-consent result.
        "allowPlaintext" if is_none => pub allow_plaintext: Option<bool>,
        /// Identifier returned by webReauthorize.begin.
        "flowId" => pub flow_id: String,
    }

    /// The saved GitHub.com OAuth account to reauthorize through this connection's original account owner.
    pub(crate) struct AccountWebReauthorizeBeginRequest {
        /// Opaque credential selector returned by account.getAllUsers.
        "selectionId" => pub selection_id: String,
    }

    /// An opaque browser reauthorization identifier owned by this connection.
    pub(crate) struct AccountWebReauthorizeRequest {
        /// Identifier returned by webReauthorize.begin.
        "flowId" => pub flow_id: String,
    }

    /// A credential-free account choice after sign-in.
    pub struct AuthLoginAccount {
        /// Opaque identifier supplied to the next login step to select this account.
        "accountId" => pub account_id: String,
        /// Host coordinate owned by the selected account's provider.
        "host" => pub host: String,
        /// Provider kind that owns this account choice.
        "kind" => pub kind: AccountKind,
        /// Human-readable login for the account choice.
        "login" => pub login: String,
    }

    pub struct AuthLoginStepOpenUrl {
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepOpenUrlKind,
        /// Authorize URL the consumer should open in a browser (consumer-driven browser-open).
        "url" => pub url: String,
    }

    pub struct AuthLoginStepInputRequired {
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepInputRequiredKind,
        /// Prompt for the value the provider needs; the consumer supplies it as advance input (e.g. a GitHub Enterprise Cloud host, *.ghe.com).
        "prompt" => pub prompt: String,
    }

    pub struct AuthLoginStepAwaiting {
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepAwaitingKind,
    }

    pub struct AuthLoginStepNeedsInteraction {
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepNeedsInteractionKind,
    }

    /// Result of an interactive login flow. Pending consent or account selection is not terminal.
    pub struct AuthLoginResultDto {
        /// Available accounts when sign-in is awaiting account selection, ordered with Microsoft 365 first.
        "accounts" if is_none => pub accounts: Option<Vec<AuthLoginAccount>>,
        /// Host that was signed in, when completed.
        "host" if is_none => pub host: Option<String>,
        /// Login that was signed in, when completed.
        "login" if is_none => pub login: Option<String>,
        /// Current disposition of the login, including pending user decisions.
        "status" => pub status: AuthLoginResultStatus,
    }

    pub struct AuthLoginStepCompleted {
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepCompletedKind,
        /// Login result. When status is needs-plaintext-consent or needs-account-selection, advance with the user's decision to continue.
        "result" => pub result: AuthLoginResultDto,
    }

    pub struct AuthLoginStepError {
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepErrorKind,
        /// Human-readable failure message.
        "message" => pub message: String,
    }

    pub struct AuthLoginStepDeviceCode {
        /// Seconds until the one-time code expires, measured from when this step was produced. Consumers can show a countdown or pick their own timeout instead of blocking until the provider rejects the code.
        "expiresIn" => pub expires_in: i64,
        /// Minimum seconds between authorization polls required by the provider. The runtime performs the polling itself for the duration of the single `advance` call, so this is informational (for example to drive a progress indicator); repeating `advance` is rejected as already advancing.
        "interval" => pub interval: i64,
        /// Login flow step variant discriminator.
        "kind" => pub kind: AuthLoginStepDeviceCodeKind,
        /// One-time code the user enters at the verification URI.
        "userCode" => pub user_code: String,
        /// Page where the user enters the one-time code (consumer-driven browser-open).
        "verificationUri" => pub verification_uri: String,
    }

    /// An authentication provider offered for interactive login.
    pub struct AuthProviderDescriptor {
        /// Whether this transport currently supports signing in with this provider.
        "available" => pub available: bool,
        /// The authentication provider kind.
        "kind" => pub kind: LoginProviderKind,
        /// Human-readable menu label, owned by the runtime so every consumer renders identical text.
        "label" => pub label: String,
    }

    /// Runtime-to-owner cancellation request for a client-owned task.
    pub struct ClientTaskCancelRequest {
        /// Opaque identifier shared by coalesced cancellation callers
        "cancellationId" => pub cancellation_id: String,
        /// Owner-scoped task key included for correlation
        "clientTaskId" => pub client_task_id: String,
        /// Canonical runtime-generated task identifier
        "id" => pub id: String,
        /// Reason the runtime requests cancellation
        "reason" => pub reason: ClientTaskCancelReason,
        /// Session that owns the client task
        "sessionId" => pub session_id: SessionId,
    }

    /// Whether the client authoritatively confirmed its external work stopped.
    pub struct ClientTaskCancelResult {
        /// True only when the owner confirms that external work stopped before responding
        "cancelled" => pub cancelled: bool,
    }

    /// One retained session-scoped diagnostic record. Potentially content-bearing diagnostic data is opt-in and must not be exported automatically as telemetry.
    pub struct DiagnosticEntry {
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
        "source" => pub source: DiagnosticEntrySource,
        /// UTC RFC 3339 timestamp captured at the diagnostic source.
        "timestamp" => pub timestamp: String,
        /// Whether message or data was truncated to the record-size bound.
        "truncated" if is_none => pub truncated: Option<bool>,
    }

    /// Per-source session diagnostics configuration.
    pub struct DiagnosticsConfiguration {
        /// Diagnostic thresholds keyed by supported source.
        "sources" => pub sources: DiagnosticSourcesConfiguration,
    }

    /// Patch session diagnostic thresholds for explicitly supplied sources.
    pub struct DiagnosticsConfigureRequest {
        /// Sources to configure. At least one supported source must be supplied.
        "sources" => pub sources: DiagnosticSourcesConfiguration,
    }

    /// Cursor-based request for session diagnostics. The default limit is 100 (maximum 500); the default waitMs is zero (maximum 30000).
    pub struct DiagnosticsReadRequest {
        /// Opaque cursor returned by an earlier read. Omit to start at the oldest retained record.
        "cursor" if is_none => pub cursor: Option<String>,
        /// Maximum number of records to return, from 1 through 500. Omit for 100.
        "max" if is_none => pub max: Option<i64>,
        /// Nonempty selection of sources to read. Each source may be listed once.
        "sources" => pub sources: Vec<DiagnosticSource>,
        /// Maximum time in milliseconds to wait for a new record, from 0 through 30000.
        "waitMs" if is_none => pub wait_ms: Option<i32>,
    }

    /// One cursor-addressed page of retained session diagnostics.
    pub struct DiagnosticsReadResult {
        /// Opaque cursor for the next independent read.
        "cursor" => pub cursor: String,
        /// Whether the requested cursor remained within the retained buffer window.
        "cursorStatus" => pub cursor_status: DiagnosticCursorStatus,
        /// Number of records lost before this page when known. Omitted when a buffer generation change makes the count unknowable.
        "droppedCount" if is_none => pub dropped_count: Option<i64>,
        /// Retained records beginning at the requested cursor.
        "entries" => pub entries: Vec<DiagnosticsReadResultEntriesItem>,
        /// Whether additional retained records follow this page.
        "hasMore" => pub has_more: bool,
    }

    /// The AHP companion log of an owned process log.
    pub(crate) struct FileLogAhpPathResult {
        /// The companion file, once its writer has created it. Absent before then and after close.
        "path" if is_none => pub path: Option<String>,
    }

    /// Opens the exact output target granted by the native host, never a request-selected path.
    pub struct FileLogOpenRequest {
        /// Additional environment variable names that enable debug output when set to true or 1.
        "debugEnvironmentVariables" if is_none => pub debug_environment_variables: Option<Vec<String>>,
        /// Explicit verbosity. If absent, the runtime applies its debug environment and default level.
        "level" if is_none => pub level: Option<FileLogLevel>,
        /// Additional secrets registered with the shared process filter before any log write.
        "secretValues" if is_none => pub secret_values: Option<Vec<String>>,
    }

    /// Identifies a file logger owned by the originating SDK connection generation.
    pub struct FileLogResource {
        /// Opaque identifier returned by logging.file.open.
        "logId" => pub log_id: String,
    }

    /// Appends a redacted record to an owned file logger.
    pub struct FileLogWriteRequest {
        /// Optional verbosity, with the runtime's existing group-level semantics.
        "groupLevel" if is_none => pub group_level: Option<FileLogLevel>,
        /// Opaque connection-owned logger identifier.
        "logId" => pub log_id: String,
        /// Text to redact and append. Use an empty string for endGroup.
        "message" => pub message: String,
        /// Operation whose level and category the runtime applies.
        "operation" => pub operation: FileLogOperation,
    }

    /// A branch in a local repository.
    pub struct GitBranchRequest {
        /// Branch name to check.
        "branch" => pub branch: String,
        /// Absolute repository root.
        "gitRoot" => pub git_root: String,
    }

    /// Counts of index, checkout, and untracked changes.
    pub struct GitChangeCountsResult {
        /// Whether any status entries exist.
        "hasChanges" => pub has_changes: bool,
        /// Number of index changes.
        "staged" => pub staged: i64,
        /// Number of tracked checkout changes.
        "unstaged" => pub unstaged: i64,
        /// Number of untracked entries.
        "untracked" => pub untracked: i64,
    }

    /// Stage and commit all changes in a checkout.
    pub struct GitCommitAllRequest {
        /// Absolute checkout directory.
        "cwd" => pub cwd: String,
        /// Commit message, passed as one Git argument.
        "message" => pub message: String,
    }

    /// The created commit.
    pub struct GitCommitAllResult {
        /// Short commit hash.
        "commitHash" => pub commit_hash: String,
        /// Commit message.
        "commitMessage" => pub commit_message: String,
    }

    /// Directory context with optional expensive branch and base probes.
    pub struct GitContextRequest {
        /// Absolute working-tree directory.
        "cwd" => pub cwd: String,
        /// Include merge-base probes. Defaults to true; false supports fast startup.
        "includeBaseCommit" if is_none => pub include_base_commit: Option<bool>,
        /// Include the default branch. Defaults to false.
        "includeDefaultBranch" if is_none => pub include_default_branch: Option<bool>,
    }

    /// Create a branch at HEAD and push it with upstream tracking.
    pub struct GitCreateAndPushBranchRequest {
        /// New branch name.
        "branch" => pub branch: String,
        /// Absolute checkout directory.
        "cwd" => pub cwd: String,
        /// Remote name. Omission selects origin.
        "remote" if is_none => pub remote: Option<String>,
    }

    /// The remote the checked-out branch tracks.
    pub(crate) struct GitCurrentBranchRemoteResult {
        /// Name of the tracked remote. Reports `origin` whenever the working tree has no tracking configuration to read, including on a detached HEAD, so this is never null and never empty.
        "remote" => pub remote: String,
    }

    /// Working-tree path a git query applies to.
    pub(crate) struct GitCwdRequest {
        /// Absolute path to a directory inside the git working tree to query.
        "cwd" => pub cwd: String,
    }

    /// Repository and optional remote whose default branch to resolve.
    pub struct GitDefaultBranchRequest {
        /// Absolute working-tree directory.
        "cwd" => pub cwd: String,
        /// Remote name. Omission selects the helper's normal remote.
        "remote" if is_none => pub remote: Option<String>,
    }

    /// Directory or already-discovered root whose remotes to classify.
    pub struct GitDetectRemoteHostsRequest {
        /// Absolute directory, or the discovered root when fromRoot is true.
        "cwd" => pub cwd: String,
        /// Whether prior discovery found a root. False returns no known hosts.
        "found" if is_none => pub found: Option<bool>,
        /// Skip root discovery. Defaults to false.
        "fromRoot" if is_none => pub from_root: Option<bool>,
    }

    /// Working-tree changes to collect.
    pub struct GitDiffChangesRequest {
        /// Absolute working-tree directory.
        "cwd" => pub cwd: String,
        /// Omit whitespace-only changes. Defaults to false.
        "ignoreWhitespace" if is_none => pub ignore_whitespace: Option<bool>,
    }

    /// One changed file and its bounded diff.
    pub struct GitDiffFileChange {
        /// Change kind: added, modified, deleted, or renamed.
        "changeType" => pub change_type: GitDiffChangeType,
        /// Unified diff.
        "diff" => pub diff: String,
        /// Whether the diff exceeds its size budget.
        "isTruncated" if is_none => pub is_truncated: Option<bool>,
        /// Previous path for a rename.
        "oldPath" if is_none => pub old_path: Option<String>,
        /// Repository-relative file path.
        "path" => pub path: String,
    }

    /// Changed files in a checkout.
    pub struct GitDiffChangesResult {
        /// Changes in repository order.
        "changes" => pub changes: Vec<GitDiffFileChange>,
    }

    /// Parameters for an unstaged repository diff without a live model session.
    pub struct GitDiffRequest {
        /// Absolute working directory. Changes cover its entire Git working tree.
        "cwd" => pub cwd: String,
        /// Ignore whitespace-only changes. Defaults to false.
        "ignoreWhitespace" if is_none => pub ignore_whitespace: Option<bool>,
    }

    /// The directory and root-resolution policy for repository discovery.
    pub struct GitFindRootRequest {
        /// Absolute directory from which to discover the repository.
        "cwd" => pub cwd: String,
        /// Resolve a linked worktree to its main repository. Defaults to false.
        "resolveWorktrees" if is_none => pub resolve_worktrees: Option<bool>,
    }

    /// One check reported against a pull request's head commit.
    pub(crate) struct GitHubPullRequestCheck {
        /// Name the check reports itself under.
        "name" => pub name: String,
        /// Rolled-up state of the check.
        #[doc(hidden)]
        "status" => pub(crate) status: GitHubPullRequestCheckStatus,
    }

    /// The pull request a branch is open against, with the review state a caller needs to summarize it without a second request.
    pub(crate) struct GitHubBranchPullRequest {
        /// Lines added across the pull request.
        "additions" => pub additions: i64,
        /// Pull request description body. Empty when the pull request has none.
        "body" => pub body: String,
        /// Number of files the pull request changes.
        "changedFiles" => pub changed_files: i64,
        /// Checks reported against the pull request's head commit.
        #[doc(hidden)]
        "checks" => pub(crate) checks: Vec<GitHubPullRequestCheck>,
        /// Number of comments on the pull request.
        "comments" => pub comments: i64,
        /// Lines deleted across the pull request.
        "deletions" => pub deletions: i64,
        /// Head branch name the pull request was opened from.
        "headRefName" => pub head_ref_name: String,
        /// Whether the pull request is a draft.
        "isDraft" => pub is_draft: bool,
        /// Label names applied to the pull request.
        "labels" => pub labels: Vec<String>,
        /// Pull request number within its repository.
        "number" => pub number: i64,
        /// Owner login of the repository the pull request was opened against.
        "owner" => pub owner: String,
        /// Name of the repository the pull request was opened against.
        "repo" => pub repo: String,
        /// Logins of the requested reviewers.
        "reviewers" => pub reviewers: Vec<String>,
        /// Pull request state as GitHub reports it, such as `OPEN`, `CLOSED` or `MERGED`.
        "state" => pub state: String,
        /// Pull request title.
        "title" => pub title: String,
        /// Web URL of the pull request.
        "url" => pub url: String,
    }

    /// Owner and name of a GitHub repository. Deliberately distinct from `GitHubRepositoryIdentity`, which also carries a host: a by-id lookup takes the host as an input and the API's answer reports none, so there is no host here to report faithfully.
    pub(crate) struct GitHubRepositoryOwnerName {
        /// Repository name, without the owner prefix or the `.git` suffix.
        "name" => pub name: String,
        /// Repository owner login (user or organization).
        "owner" => pub owner: String,
    }

    /// Selects the pull request a branch is open against, and the credential to look it up under. The branch is searched across every repository in `baseRepositories`, which lets a fork's branch find the pull request it opened against upstream.
    pub(crate) struct GitHubBranchPullRequestLookupRequest {
        /// The credential the lookup runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token and a GitHub host from it. Required: the search answers per-account, so a pull request invisible to this credential is reported as absent rather than refused.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Repositories to search for the pull request, in preference order. A fork supplies both its own repository and its upstream, because the branch may have opened the pull request against either.
        #[doc(hidden)]
        "baseRepositories" => pub(crate) base_repositories: Vec<GitHubRepositoryOwnerName>,
        /// Head branch name to find the pull request for, without a `refs/heads/` prefix.
        "branch" => pub branch: String,
        /// Login that must own the pull request's head branch. A branch name alone is ambiguous across forks, so a candidate whose head is owned by anyone else is discarded.
        "headOwner" => pub head_owner: String,
        /// Whether a closed or merged pull request counts as a match. False considers only open ones, so a caller acting on the branch's current pull request does not resurface a merged one.
        "includeClosed" => pub include_closed: bool,
    }

    /// The text content of one secret gist file.
    pub(crate) struct GitHubSecretGistFile {
        /// The complete text content of the file.
        "content" => pub content: String,
    }

    /// Creates a secret gist through the bound session's original credential owner.
    pub(crate) struct GitHubCreateSecretGistRequest {
        /// The description that GitHub stores with the gist.
        "description" => pub description: String,
        /// File names mapped to their text content.
        #[doc(hidden)]
        "files" => pub(crate) files: HashMap<String, GitHubSecretGistFile>,
        /// The purpose that selects account restrictions and error messages.
        #[doc(hidden)]
        "useCase" => pub(crate) use_case: GitHubSecretGistUseCase,
    }

    /// The URL returned by GitHub after it creates the secret gist.
    pub(crate) struct GitHubCreateSecretGistResult {
        /// The URL of the new secret gist.
        "url" => pub url: String,
    }

    /// Whether cancellation reached a registered GitHub request.
    pub(crate) struct GitHubFetchCancelResult {
        /// True when cancellation reached a registered request.
        "canceled" => pub canceled: bool,
    }

    /// One HTTP header in an ordered list.
    pub(crate) struct GitHubFetchHeader {
        /// HTTP header name. The list preserves order and repeated names.
        "name" => pub name: String,
        /// HTTP header value.
        "value" => pub value: String,
    }

    /// A user-facing HTTP failure formatted in the runtime.
    pub(crate) struct GitHubFetchHttpError {
        /// Complete user-facing error text.
        "message" => pub message: String,
        /// Parsed response body serialized as JSON, when available.
        "responseBodyJson" if is_none => pub response_body_json: Option<String>,
    }

    /// Arguments for a named authenticated operation.
    pub(crate) struct GitHubFetchOperationRequest {
        /// JSON request body, preserved as supplied.
        "bodyJson" if is_none => pub body_json: Option<String>,
        /// The operation to execute.
        #[doc(hidden)]
        "operation" => pub(crate) operation: GitHubFetchOperation,
        /// Named operation arguments, such as owner, repo, or jobId.
        "params" => pub params: HashMap<String, String>,
        /// A fresh request id.
        "requestId" => pub request_id: i64,
        /// Session whose auth manager to use. Omission selects the process manager.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// A pre-resolved address for a GitHub request.
    pub struct GitHubFetchPinnedAddress {
        /// Address the network transport must use.
        "address" => pub address: String,
    }

    /// Proxy environment for one authenticated GitHub request.
    pub struct GitHubFetchProxyEnvironment {
        /// Proxy for HTTP requests.
        "httpProxy" if is_none => pub http_proxy: Option<String>,
        /// Proxy for HTTPS requests.
        "httpsProxy" if is_none => pub https_proxy: Option<String>,
        /// Hosts that bypass the proxy.
        "noProxy" if is_none => pub no_proxy: Option<String>,
    }

    /// Optional overrides for the runtime retry policy.
    pub(crate) struct GitHubFetchRetryConfig {
        /// Delay multiplier; the runtime default is two.
        "backoffFactor" if is_none => pub backoff_factor: Option<f64>,
        /// Initial retry delay; the runtime default is five seconds.
        "defaultRetryDelaySeconds" if is_none => pub default_retry_delay_seconds: Option<f64>,
        /// Whether repeated failures open the runtime circuit breaker. Defaults to true.
        "enableCircuitBreaker" if is_none => pub enable_circuit_breaker: Option<bool>,
        /// Maximum retries; the runtime default is five.
        "maxRetries" if is_none => pub max_retries: Option<i64>,
    }

    /// A GitHub API request without caller-supplied auth identity or credential fields.
    pub(crate) struct GitHubFetchRequest {
        /// Whether the request permits loopback addresses. Defaults to true.
        "allowLocalhost" if is_none => pub allow_localhost: Option<bool>,
        /// API label used in runtime diagnostics.
        "apiName" => pub api_name: String,
        /// Request bytes encoded as base64. Absent for a request without a body.
        "bodyBase64" if is_none => pub body_base64: Option<String>,
        /// Maximum response body size in bytes.
        "bodyLimitBytes" if is_none => pub body_limit_bytes: Option<i64>,
        /// Whether the request bypasses idle connections.
        "disableConnectionReuse" if is_none => pub disable_connection_reuse: Option<bool>,
        /// Caller-supplied HTTP headers.
        #[doc(hidden)]
        "headers" => pub(crate) headers: Vec<GitHubFetchHeader>,
        /// HTTP method.
        "method" => pub method: String,
        /// Addresses to pin for this request, without another DNS lookup.
        "pinnedAddresses" if is_none => pub pinned_addresses: Option<Vec<GitHubFetchPinnedAddress>>,
        /// Explicit proxy environment. Omission uses the process environment.
        "proxyEnv" if is_none => pub proxy_env: Option<GitHubFetchProxyEnvironment>,
        /// Whether the proxy uses Negotiate authentication.
        "proxyNegotiateAuth" if is_none => pub proxy_negotiate_auth: Option<bool>,
        /// Optional service principal for proxy Negotiate authentication.
        "proxyNegotiateSpn" if is_none => pub proxy_negotiate_spn: Option<String>,
        /// Response read timeout in milliseconds. Defaults to 700000.
        "readTimeoutMs" if is_none => pub read_timeout_ms: Option<i64>,
        /// Redirect behavior. Defaults to following redirects.
        "redirect" if is_none => pub redirect: Option<String>,
        /// A fresh request id.
        "requestId" => pub request_id: i64,
        /// Optional retry overrides.
        #[doc(hidden)]
        "retryOptions" if is_none => pub(crate) retry_options: Option<GitHubFetchRetryConfig>,
        /// Session whose auth manager to use. Omission selects the process manager.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Total request timeout in milliseconds.
        "timeoutMs" if is_none => pub timeout_ms: Option<i64>,
        /// Absolute URL on the resolved GitHub API origin.
        "url" => pub url: String,
    }

    /// A GitHub login the authenticated user may act as: their own account, or an organization they belong to.
    pub(crate) struct GitHubOwnerOption {
        /// The owner's GitHub login.
        "login" => pub login: String,
        /// Which kind of owner this is. The authenticated user's own account is always reported as `user`.
        "type" => pub r#type: String,
    }

    /// The owner listing to abandon.
    pub(crate) struct GitHubOwnersCancelRequest {
        /// Request id the listing was started with.
        "requestId" => pub request_id: i64,
    }

    /// Whether the id named a running owner listing.
    pub(crate) struct GitHubOwnersCancelResult {
        /// True when a listing with the id was running and the cancel stopped it. False when the id was never registered, was registered but unused, was released after being abandoned, or its listing had ended. An unused id is released and cannot start a later listing.
        "canceled" => pub canceled: bool,
    }

    /// Credential to list owners under, and the request id that makes the listing cancellable.
    pub(crate) struct GitHubOwnersListRequest {
        /// The credential the listing runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token and a GitHub host from it. No credential travels: this selects one the runtime already holds.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Request id from `gitHubOwners.nextRequestId`. An id that was never registered, canceled before use, released after being abandoned, or already used is refused rather than silently running uncancellable.
        "requestId" => pub request_id: i64,
    }

    /// Outcome of an owner listing. Exactly one of `owners` and `message` is present, except that `throwError` reports a failure the caller is expected to raise rather than render.
    pub(crate) struct GitHubOwnersListResult {
        /// Why no owners could be listed, phrased for a user. Present when the listing failed in a way the caller should render rather than raise.
        "message" if is_none => pub message: Option<String>,
        /// The owners, on success: the authenticated user first, then the organizations they belong to.
        #[doc(hidden)]
        "owners" if is_none => pub(crate) owners: Option<Vec<GitHubOwnerOption>>,
        /// A malformed request or an unreadable credential, which the caller raises instead of rendering. Kept a field rather than a dispatch error so it stays distinct from `message`, which the caller renders.
        "throwError" if is_none => pub throw_error: Option<String>,
        /// A line the caller should log. Present only alongside `message`, and only for failures worth recording.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// An unused release allocation that this caller will never dispatch. This is separate from cancellation before a request arrives.
    pub(crate) struct GitHubReleaseAbandonRequestParams {
        /// The unused request id owned by this connection.
        "requestId" => pub request_id: i64,
    }

    /// Whether the runtime retired an unused allocation without affecting active work.
    pub(crate) struct GitHubReleaseAbandonRequestResult {
        /// True only when this connection owned an unclaimed allocation with no active guard. False for active, foreign, unknown or previously retired ids. A successful abandonment prevents any later use of that id.
        "abandoned" => pub abandoned: bool,
    }

    /// The release lookup or asset download to abandon.
    pub(crate) struct GitHubReleaseCancelRequest {
        /// Request id the lookup or download was started with.
        "requestId" => pub request_id: i64,
    }

    /// Whether the cancel reached live work.
    pub(crate) struct GitHubReleaseCancelResult {
        /// True when the cancel reached a registered lookup or download; that call's own result still says how it ended. False when the id names none, which is the normal answer for work that already finished.
        "canceled" => pub canceled: bool,
    }

    /// Which release asset to download, the credential to download it under, and the request id that makes the download cancellable.
    pub(crate) struct GitHubReleaseDownloadAssetRequest {
        /// The asset's `browser_download_url` from the release JSON: an HTTPS release download URL of a repository that `gitHubRelease.lookup` serves.
        "assetUrl" => pub asset_url: String,
        /// The credential the download runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token from it. No credential travels: this selects one the runtime already holds. Omitted when the caller has no credential, which still succeeds against the public release repository at a lower rate limit.
        "authInfo" if is_none => pub auth_info: Option<serde_json::Value>,
        /// True runs the download under this connection's selected account, as `gitHubRelease.getSnapshot` does, instead of authInfo. It excludes authInfo and snapshotRequestId. If the account cannot be captured, for example after a rejected login or revocation, the download continues anonymously. Omission preserves ordinary downloads.
        "connectionAccount" if is_none => pub connection_account: Option<bool>,
        /// Expected SHA-256 of the asset: 64 hex digits in either case, or the release asset's `digest` value as is (`sha256:` and the hex digits). When given and the downloaded bytes differ, the file is removed and the result is `digest-mismatch`.
        "expectedSha256" if is_none => pub expected_sha256: Option<String>,
        /// Request id from `gitHubRelease.allocateRequestId`. An id that was never registered, or one already used, is refused rather than silently running uncancellable.
        "requestId" => pub request_id: i64,
        /// Snapshot request id from this connection. The download retains that snapshot's original credential source instead of authInfo. Missing, foreign, canceled, or revoked references fail without fallback. Omission preserves ordinary downloads. The download still uses its own requestId for progress and cancellation.
        "snapshotRequestId" if is_none => pub snapshot_request_id: Option<i64>,
    }

    /// Outcome of an asset download. Each field is present only for the kinds its description names.
    pub(crate) struct GitHubReleaseDownloadAssetResult {
        /// How the download ended.
        #[doc(hidden)]
        "kind" => pub(crate) kind: GitHubReleaseDownloadKind,
        /// Why the download produced no file, phrased for a user, for `digest-mismatch` and `failed`.
        "message" if is_none => pub message: Option<String>,
        /// Absolute path of the downloaded file, for `downloaded`. The file is alone in a fresh directory that the caller deletes once it has used the file.
        "path" if is_none => pub path: Option<String>,
        /// SHA-256 of the downloaded bytes as lowercase hex, for `downloaded` and `digest-mismatch`.
        "sha256" if is_none => pub sha256: Option<String>,
        /// Size of the downloaded file in bytes, for `downloaded`.
        "sizeBytes" if is_none => pub size_bytes: Option<i64>,
        /// HTTP status of the final response, for `http-error`.
        "status" if is_none => pub status: Option<i64>,
        /// HTTP status text of the final response, for `http-error`.
        "statusText" if is_none => pub status_text: Option<String>,
    }

    /// The download whose progress to report.
    pub(crate) struct GitHubReleaseDownloadProgressRequest {
        /// Request id the download was started with.
        "requestId" => pub request_id: i64,
    }

    /// Which release to look up, the credential to look it up under, and the request id that makes the lookup cancellable.
    pub(crate) struct GitHubReleaseLookupRequest {
        /// The credential the lookup runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token and a GitHub host from it. No credential travels: this selects one the runtime already holds. Omitted when the caller has no credential, which still succeeds against the public release repository at a lower rate limit.
        "authInfo" if is_none => pub auth_info: Option<serde_json::Value>,
        /// True runs the lookup under this connection's selected account, as `gitHubRelease.getSnapshot` does, instead of authInfo. It excludes authInfo. If the account cannot be captured, for example after a rejected login or revocation, the lookup uses the standard environment token, else no credential. Omission preserves ordinary lookups.
        "connectionAccount" if is_none => pub connection_account: Option<bool>,
        /// Which release to look up.
        #[doc(hidden)]
        "query" => pub(crate) query: GitHubReleaseQuery,
        /// Request id from `gitHubRelease.allocateRequestId`. An id that was never registered, or one already used, is refused rather than silently running uncancellable.
        "requestId" => pub request_id: i64,
        /// The tag to look up. Required by the `tag` query and ignored by the others.
        "value" if is_none => pub value: Option<String>,
    }

    /// Outcome of a release lookup. `releaseJson` is present only for `found`, and `message` only for the kinds that carry an explanation.
    pub(crate) struct GitHubReleaseLookupResult {
        /// How the lookup ended.
        #[doc(hidden)]
        "kind" => pub(crate) kind: GitHubReleaseLookupKind,
        /// Why the lookup produced no release, phrased for a user.
        "message" if is_none => pub message: Option<String>,
        /// The release as GitHub's own JSON, verbatim. Carried as text rather than a modelled type so the contract does not have to track every field of GitHub's release payload, and so a caller reads the same shape the REST API documents.
        "releaseJson" if is_none => pub release_json: Option<String>,
    }

    /// An asset in the release snapshot. GitHub field names remain unchanged.
    pub(crate) struct GitHubReleaseSnapshotAsset {
        /// The published download URL.
        "browser_download_url" => pub browser_download_url: String,
        /// The published asset filename.
        "name" => pub name: String,
    }

    /// Release facts needed for update selection and admission. GitHub field names remain unchanged.
    pub(crate) struct GitHubReleaseSnapshotEntry {
        /// The published release assets.
        #[doc(hidden)]
        "assets" => pub(crate) assets: Vec<GitHubReleaseSnapshotAsset>,
        /// Whether GitHub marks this release as a draft.
        "draft" => pub draft: bool,
        /// Whether GitHub marks this release as a prerelease.
        "prerelease" => pub prerelease: bool,
        /// The release tag.
        "tag_name" => pub tag_name: String,
    }

    /// Immutable options for one connection-owned release snapshot.
    pub(crate) struct GitHubReleaseSnapshotRequest {
        /// The version embedded in the caller's build.
        "buildVersion" => pub build_version: String,
        /// Optional runtime version override. Invalid or noncanonical values do not replace buildVersion.
        "cliVersionOverride" if is_none => pub cli_version_override: Option<String>,
        /// The embedded package identity. Omission uses the existing development-version fallback rule.
        #[doc(hidden)]
        "packageIdentity" if is_none => pub(crate) package_identity: Option<GitHubReleasePackageIdentity>,
        /// An unused id from gitHubRelease.allocateRequestId. Reuse the same id and options to read the same snapshot.
        "requestId" => pub request_id: i64,
        /// The release channel used for update selection.
        #[doc(hidden)]
        "updateChannel" => pub(crate) update_channel: GitHubReleaseUpdateChannel,
    }

    /// The release lookup succeeded.
    pub(crate) struct GitHubReleaseSnapshotResultSuccess {
        /// The newest release in the selected update channel, when one exists.
        #[doc(hidden)]
        "automaticUpdateCandidate" if is_none => pub(crate) automatic_update_candidate: Option<GitHubReleaseSnapshotEntry>,
        /// Whether the running release is eligible for release admission.
        "eligible" => pub eligible: bool,
        /// Up to three stable releases, newest first.
        #[doc(hidden)]
        "latestStableReleases" => pub(crate) latest_stable_releases: Vec<GitHubReleaseSnapshotEntry>,
        /// The original lookup duration in milliseconds.
        "lookupDurationMs" => pub lookup_duration_ms: f64,
        "outcome" => pub outcome: GitHubReleaseSnapshotResultSuccessOutcome,
        /// Prereleases newer than the newest stable release, newest first.
        #[doc(hidden)]
        "prereleasesNewerThanLatestStable" => pub(crate) prereleases_newer_than_latest_stable: Vec<GitHubReleaseSnapshotEntry>,
        /// The effective running version after the existing override rules.
        "runningVersion" => pub running_version: String,
        /// The original update channel.
        #[doc(hidden)]
        "updateChannel" => pub(crate) update_channel: GitHubReleaseUpdateChannel,
    }

    /// The release lookup failed.
    pub(crate) struct GitHubReleaseSnapshotResultFailed {
        /// The original user-facing lookup failure.
        "error" => pub error: String,
        /// The original lookup duration in milliseconds.
        "lookupDurationMs" => pub lookup_duration_ms: f64,
        "outcome" => pub outcome: GitHubReleaseSnapshotResultFailedOutcome,
        /// The original update channel.
        #[doc(hidden)]
        "updateChannel" => pub(crate) update_channel: GitHubReleaseUpdateChannel,
    }

    /// Working-tree path whose owning GitHub repository should be resolved.
    pub(crate) struct GitHubRepositoryAtPathRequest {
        /// Absolute path to a directory inside the git working tree to resolve.
        "path" => pub path: String,
    }

    /// Owner, name, and host of a GitHub repository, as resolved from a git remote URL.
    pub struct GitHubRepositoryIdentity {
        /// Host the remote points at, for example `github.com` or a GitHub Enterprise hostname.
        "host" => pub host: String,
        /// Repository name, without the owner prefix or the `.git` suffix.
        "name" => pub name: String,
        /// Repository owner login (user or organization).
        "owner" => pub owner: String,
    }

    /// The GitHub repository that owns the requested path, when the selected remote (`origin`, else the first) is on a GitHub host.
    pub(crate) struct GitHubRepositoryAtPathResult {
        /// Resolved repository identity, or null when the selected remote resolves to no GitHub host.
        "repository" if is_none => pub repository: Option<GitHubRepositoryIdentity>,
    }

    /// Selects a GitHub repository by its numeric repository id, and the credential to look it up under.
    pub(crate) struct GitHubRepositoryByIdRequest {
        /// Selects which stored credential to resolve when the host holds more than one. Omit it to resolve the default for the supplied `authInfo`.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// The credential the lookup runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token and a GitHub host from it. Required: the endpoint answers per-account, so a repository invisible to this credential is reported as absent rather than refused.
        "authInfo" => pub auth_info: serde_json::Value,
        /// GitHub's own numeric identifier for the repository, as carried by API payloads that reference a repository by id rather than by owner and name.
        "repositoryId" => pub repository_id: i64,
    }

    /// Client environment metadata describing the process that produced a telemetry event.
    pub struct GitHubTelemetryClientInfo {
        /// Copilot CLI version string.
        "cli_version" => pub cli_version: String,
        /// Name of the client application.
        "client_name" if is_none => pub client_name: Option<String>,
        /// Type of client.
        "client_type" if is_none => pub client_type: Option<String>,
        /// Copilot subscription plan, when known.
        "copilot_plan" if is_none => pub copilot_plan: Option<String>,
        /// Number of logical CPU cores on the host.
        "cpu_count" if is_none => pub cpu_count: Option<i64>,
        /// Distinct CPU model names for the host, comma-separated.
        "cpu_model" if is_none => pub cpu_model: Option<String>,
        /// Stable machine identifier for the device.
        "dev_device_id" if is_none => pub dev_device_id: Option<String>,
        /// Whether the user is a GitHub/Microsoft staff member.
        "is_staff" if is_none => pub is_staff: Option<bool>,
        /// Node.js runtime version string.
        "node_version" => pub node_version: String,
        /// Operating system architecture (e.g. arm64, x64).
        "os_arch" => pub os_arch: String,
        /// Operating system platform (e.g. darwin, linux, win32).
        "os_platform" => pub os_platform: String,
        /// Operating system version string.
        "os_version" => pub os_version: String,
    }

    /// A single telemetry event in the runtime's native GitHub-shaped telemetry format, forwarded verbatim to opted-in hosts. The `restricted` flag on the enclosing GitHubTelemetryNotification distinguishes standard from restricted events; the payload shape is identical for both.
    pub struct GitHubTelemetryEvent {
        /// Client environment metadata.
        "client" if is_none => pub client: Option<GitHubTelemetryClientInfo>,
        /// Copilot tracking ID for user-level attribution.
        "copilot_tracking_id" if is_none => pub copilot_tracking_id: Option<String>,
        /// Timestamp when the event was created (ISO 8601 format).
        "created_at" if is_none => pub created_at: Option<String>,
        /// Experiment assignment context.
        "exp_assignment_context" if is_none => pub exp_assignment_context: Option<String>,
        /// Feature flags enabled for this session, as a map from flag to value.
        "features" if is_none => pub features: Option<HashMap<String, String>>,
        /// Event type/kind (e.g. get_completion_with_tools_turn, tool_call_executed).
        "kind" => pub kind: String,
        /// Numeric metrics as a map from key to value.
        "metrics" => pub metrics: HashMap<String, f64>,
        /// Reference to the model call that produced this event.
        "model_call_id" if is_none => pub model_call_id: Option<String>,
        /// String-valued properties as a map from key to value.
        "properties" => pub properties: HashMap<String, String>,
        /// Session identifier the event belongs to.
        "session_id" if is_none => pub session_id: Option<String>,
    }

    /// Payload for a `gitHubTelemetry.event` notification: a single GitHub telemetry event the runtime forwards to a host connection that opted into telemetry forwarding during the `server.connect` handshake.
    pub struct GitHubTelemetryNotification {
        /// The telemetry event, in the runtime's native GitHub-shaped telemetry format.
        "event" => pub event: GitHubTelemetryEvent,
        /// Whether this is a restricted telemetry event (cli.restricted_telemetry). Hosts must route restricted events to first-party Microsoft stores only.
        "restricted" => pub restricted: bool,
        /// Session the telemetry event belongs to, when it is session-scoped. Omitted for sessionless events (for example, `server.sendTelemetry` calls with no session id), which are still forwarded to opted-in connections.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Asks the SDK client to acquire a GitHub access token from an opaque callback registration.
    pub struct GitHubTokenAcquireRequest {
        /// Effective GitHub host for which the callback must return a token.
        "host" => pub host: String,
        /// Why the runtime is requesting a GitHub credential.
        "reason" => pub reason: GitHubTokenAcquireReason,
        /// Opaque identifier generated by the SDK for this callback registration.
        "registrationId" => pub registration_id: String,
        /// Session receiving the token. Absent only before a cloud session has been assigned its id.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Carry persisted trust from a repository root to a new worktree, without granting trust from a narrower subdirectory.
    pub struct GitInheritTrustRequest {
        /// Host configuration directory. Omission uses the normal configuration root.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Destination worktree directory.
        "destination" => pub destination: String,
        /// Source checkout directory; resolved to the main repository root before the trust check.
        "source" => pub source: String,
    }

    /// A worktree with restored local changes.
    pub struct GitMovedWorktree {
        /// Actual branch name.
        "branch" => pub branch: String,
        /// Untracked nested repositories that remain in the source checkout.
        "leftBehindRepositories" => pub left_behind_repositories: Vec<String>,
        /// Submodules whose local changes remain in the source checkout.
        "leftBehindSubmodules" => pub left_behind_submodules: Vec<String>,
        /// Whether changes moved.
        "movedChanges" => pub moved_changes: bool,
        /// Destination directory.
        "path" => pub path: String,
    }

    /// A worktree to receive checkout changes from the current HEAD.
    pub struct GitMoveWorktreeRequest {
        /// Permit a numeric suffix on branch collisions.
        "allowSuffix" => pub allow_suffix: bool,
        /// Requested branch name.
        "branch" => pub branch: String,
        /// Absolute repository root.
        "gitRoot" => pub git_root: String,
        /// Worktree path template. Omission uses the normal sibling layout.
        "pathTemplate" if is_none => pub path_template: Option<String>,
    }

    /// A named worktree to create, reuse, or check for collisions.
    pub struct GitNamedWorktreeRequest {
        /// Base ref. Omission resolves the default branch with a HEAD fallback.
        "baseRef" if is_none => pub base_ref: Option<String>,
        /// Absolute repository root.
        "gitRoot" => pub git_root: String,
        /// Worktree branch name.
        "name" => pub name: String,
        /// Worktree path template.
        "pathTemplate" if is_none => pub path_template: Option<String>,
    }

    /// Read a file from the HEAD tree, without changing the checkout.
    pub struct GitReadHeadFileRequest {
        /// Absolute checkout directory.
        "cwd" => pub cwd: String,
        /// Repository-relative file path.
        "path" => pub path: String,
    }

    /// A GitHub repository one of a working tree's remotes points at.
    pub(crate) struct GitRemoteRepository {
        /// GitHub host serving the repository, which is not `github.com` for a GitHub Enterprise remote.
        "host" => pub host: String,
        /// Repository name, without the owner.
        "name" => pub name: String,
        /// Account or organization owning the repository.
        "owner" => pub owner: String,
        /// Name of the first remote that produced this distinct repository entry, such as `origin` or `upstream`.
        "remoteName" => pub remote_name: String,
    }

    /// The remote names configured in a checkout.
    pub struct GitRemotesResult {
        /// Remote names in Git's order.
        "remotes" => pub remotes: Vec<String>,
    }

    /// Repository identity and forge host.
    pub struct GitRepoIdentifierInfo {
        /// Forge host.
        "host" => pub host: String,
        /// Forge type: github or ado.
        "hostType" => pub host_type: SessionWorkingDirectoryContextHostType,
        /// Repository identifier.
        "identifier" => pub identifier: String,
    }

    /// Git working tree whose GitHub remotes should be listed.
    pub(crate) struct GitReposFromRemotesRequest {
        /// Absolute path to the root of the git working tree.
        "gitRoot" => pub git_root: String,
    }

    /// The GitHub repositories a working tree's remotes point at.
    pub(crate) struct GitReposFromRemotesResult {
        /// One entry per distinct GitHub repository, in the order git reports the first remote for each repository. Empty when no remote points at a GitHub host, which a caller should read as `not connected to GitHub`. Failing to read the remotes is an error, not an empty list.
        #[doc(hidden)]
        "repositories" => pub(crate) repositories: Vec<GitRemoteRepository>,
    }

    /// A worktree for an issue or pull request.
    pub struct GitResourceWorktreeRequest {
        /// Absolute repository root.
        "gitRoot" => pub git_root: String,
        /// Issue or pull request number.
        "number" => pub number: i64,
        /// Worktree path template.
        "pathTemplate" if is_none => pub path_template: Option<String>,
        /// Remote to fetch. Omission uses the normal remote.
        "remote" if is_none => pub remote: Option<String>,
        /// Resource title used in the branch name.
        "title" => pub title: String,
    }

    /// Working-tree status and explicit failure policy.
    pub struct GitWorkingTreeStatusRequest {
        /// Absolute working-tree directory.
        "cwd" => pub cwd: String,
        /// Return a clean status on failure. Defaults to false, which propagates errors.
        "fallbackToClean" if is_none => pub fallback_to_clean: Option<bool>,
    }

    /// A worktree to create from a selected base.
    pub struct GitWorktreeRequest {
        /// Permit a numeric suffix on branch collisions.
        "allowSuffix" => pub allow_suffix: bool,
        /// Base ref. Omission resolves the default branch, with a HEAD fallback.
        "baseRef" if is_none => pub base_ref: Option<String>,
        /// Requested branch name.
        "branch" => pub branch: String,
        /// Absolute repository root.
        "gitRoot" => pub git_root: String,
        /// Worktree path template. Omission uses the normal sibling layout.
        "pathTemplate" if is_none => pub path_template: Option<String>,
    }

    /// Checkout changes to summarize.
    pub struct GitWorktreeSummaryRequest {
        /// Absolute repository root.
        "gitRoot" => pub git_root: String,
        /// Maximum number of files to include.
        "maxFiles" => pub max_files: i64,
    }

    /// Attaches Mission Control polling and steering to this locally retained remote-session facade. Credentials remain with the runtime owner and resolve for each request.
    pub(crate) struct RemoteAttachMissionControlRequest {
        /// Registered credential owner, when the host uses one.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// Identity whose credential and endpoints the runtime resolves.
        "authInfo" => pub auth_info: AuthIdentity,
        /// Explicit Mission Control endpoint; omission derives it from the identity.
        "baseUrl" if is_none => pub base_url: Option<String>,
        /// Explicit frontend origin; omission derives it from the identity.
        "frontendBaseUrl" if is_none => pub frontend_base_url: Option<String>,
        /// Integration identifier sent to Mission Control.
        "integrationId" => pub integration_id: String,
        /// Previously observed events, including events excluded from replay.
        "observedEventsJson" => pub observed_events_json: String,
        /// Poll interval in milliseconds; omission uses the runtime default.
        "pollIntervalMs" if is_none => pub poll_interval_ms: Option<i64>,
        /// Public facade identifier used for the host's frontend URL registration.
        "publicSessionId" => pub public_session_id: String,
        /// Whether this facade permits steering.
        "remoteSteerable" => pub remote_steerable: bool,
        /// Repository name associated with the remote task.
        "repositoryName" if is_none => pub repository_name: Option<String>,
        /// Repository owner associated with the remote task.
        "repositoryOwner" if is_none => pub repository_owner: Option<String>,
        /// Whether the attachment provides remote JSON-RPC commands.
        "rpcEnabled" => pub rpc_enabled: bool,
        /// Cloud task whose events and commands this session follows.
        "taskId" => pub task_id: String,
    }

    /// Reports whether this call created the attachment. An existing attachment remains unchanged.
    pub(crate) struct RemoteAttachMissionControlResult {
        /// True when this call starts polling; false when the session already has an attachment.
        "started" => pub started: bool,
    }

    /// Remote control is connected to a local session.
    pub struct RemoteControlStatusActive {
        /// Session id remote control is pointed at.
        "attachedSessionId" => pub attached_session_id: String,
        /// True while a read-only/session-sync export is deferred, awaiting the first `user.message` before its MC session exists. Marked internal: this field is excluded from the public SDK surface and is populated only on the CLI in-process path.
        #[doc(hidden)]
        "awaitingFirstMessage" if is_none => pub(crate) awaiting_first_message: Option<bool>,
        /// MC frontend URL for this session, when known.
        "frontendUrl" if is_none => pub frontend_url: Option<String>,
        /// Whether the MC session may steer this session.
        "isSteerable" => pub is_steerable: bool,
        /// In-process prompt-manager handle (CLI-only optimization). Marked internal: this field is excluded from the public SDK surface. Retained as an optional compatibility field; native remote control does not populate or consume it.
        #[doc(hidden)]
        "promptManager" if is_none => pub(crate) prompt_manager: Option<serde_json::Value>,
        /// Remote control state tag: active.
        "state" => pub state: RemoteControlStatusActiveState,
    }

    /// Remote control is in the middle of initial setup.
    pub struct RemoteControlStatusConnecting {
        /// Session id the connection is attaching to.
        "attachedSessionId" => pub attached_session_id: String,
        /// Remote control state tag: connecting.
        "state" => pub state: RemoteControlStatusConnectingState,
    }

    /// The last setup attempt failed. The singleton is otherwise off.
    pub struct RemoteControlStatusError {
        /// Session id the failing setup attempt targeted, when known.
        "attachedSessionId" if is_none => pub attached_session_id: Option<String>,
        /// Human-readable error message from the last setup attempt.
        "error" => pub error: String,
        /// Remote control state tag: setup failed.
        "state" => pub state: RemoteControlStatusErrorState,
    }

    /// Remote control is not connected.
    pub struct RemoteControlStatusOff {
        /// Remote control state tag: not connected.
        "state" => pub state: RemoteControlStatusOffState,
    }

    /// Wrapper for the singleton's current status.
    pub struct RemoteControlStatusResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
    }

    /// Outcome of a stopRemoteControl call.
    pub struct RemoteControlStopResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
        /// Whether the singleton was actually torn down by this call.
        "stopped" => pub stopped: bool,
    }

    /// Outcome of a transferRemoteControl call.
    pub struct RemoteControlTransferResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
        /// Whether the rebinding actually happened.
        "transferred" => pub transferred: bool,
    }

    /// Optional remote session mode ("off", "export", or "on"); defaults to enabling both export and remote steering.
    pub struct RemoteEnableRequest {
        /// Per-session remote mode. "off" disables remote, "export" exports session events to GitHub without enabling remote steering, "on" enables both export and remote steering.
        "mode" if is_none => pub mode: Option<RemoteSessionMode>,
    }

    /// GitHub URL and remote export and steering state, with an optional warning when cloud session storage policy refuses export.
    pub struct RemoteEnableResult {
        /// Whether remote steering is enabled
        "remoteSteerable" => pub remote_steerable: bool,
        /// Whether this request accepted or retained remote export. False when export is disabled or refused; initialization may still be pending when true.
        "started" if is_none => pub started: Option<bool>,
        /// GitHub frontend URL for this session
        "url" if is_none => pub url: Option<String>,
        /// Warning explaining why cloud session storage policy prevented export. Absent when no policy warning applies.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Reads a registered task link. A trusted in-process CLI host can select its live local attachment.
    pub struct RemoteGetFrontendUrlRequest {
        /// Original local attachment identity. Only the trusted in-process CLI host can use this field.
        "attachId" if is_none => pub attach_id: Option<i64>,
    }

    /// Reads the task link this host registered for a session it does not own.
    pub(crate) struct RemoteGetRegisteredFrontendUrlRequest {
        /// Public identity of the session that the task link was registered for.
        "publicSessionId" => pub public_session_id: String,
    }

    /// Authenticate resources using the connection owner's renewable credential.
    pub struct RemoteHostAuthenticateResourcesRequest {
        /// Additional protected resources to answer alongside advertised requirements.
        "extraResources" if is_none => pub extra_resources: Option<Vec<String>>,
        /// Owned outgoing connection UUID.
        "hostId" => pub host_id: String,
    }

    /// Authentication outcome for one protected resource.
    pub struct RemoteHostResourceAuthentication {
        /// Host failure detail when authentication failed.
        "error" if is_none => pub error: Option<String>,
        /// Whether the host accepted the credential.
        "ok" => pub ok: bool,
        /// Protected resource URI.
        "resource" => pub resource: String,
    }

    /// Create a session on the existing remote host.
    pub struct RemoteHostCreateSessionRequest {
        /// Owned outgoing connection UUID.
        "hostId" => pub host_id: String,
        /// Native AHP session options, including model, provider, directory, and project selection.
        "options" if is_none => pub options: Option<serde_json::Value>,
        /// Optional initial prompt, sent exactly once by the owning engine.
        "text" if is_none => pub text: Option<String>,
    }

    /// Address an outgoing connection owned by this SDK connection.
    pub struct RemoteHostRequest {
        /// Outgoing connection UUID returned by create.
        "hostId" => pub host_id: String,
    }

    /// Operate on a session belonging to an owned outgoing connection.
    pub struct RemoteHostSessionRequest {
        /// Owned outgoing connection UUID.
        "hostId" => pub host_id: String,
        /// AHP session URI advertised by that connection.
        "sessionUri" => pub session_uri: String,
    }

    /// New remote-steerability state to persist as a `session.remote_steerable_changed` event.
    pub struct RemoteNotifySteerableChangedRequest {
        /// Whether the session now supports remote steering via GitHub. The runtime persists this as a `session.remote_steerable_changed` event so resume/replay sees the up-to-date capability.
        "remoteSteerable" => pub remote_steerable: bool,
    }

    /// Remote session connection result.
    pub struct RemoteSessionConnectionResult {
        /// Metadata for a connected remote session.
        "metadata" => pub metadata: ConnectedRemoteSessionMetadata,
        /// SDK session ID for the connected remote session.
        "sessionId" => pub session_id: SessionId,
    }

    /// Waits for the attached cloud task to publish session.start. Does not create a task or shut down the retained session.
    pub(crate) struct RemoteWaitForStartRequest {
        /// Maximum wait in milliseconds; omission uses the cloud startup default.
        "timeoutMs" if is_none => pub timeout_ms: Option<i64>,
    }

    /// Reports cloud host readiness and the existing startup error when the host did not start. The caller retains cleanup ownership.
    pub(crate) struct RemoteWaitForStartResult {
        /// Startup error when started is false; absent on success.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// True only after the attached cloud task publishes session.start.
        "started" => pub started: bool,
    }

    /// Agents discovered across user, project, plugin, and remote sources.
    pub struct ServerAgentList {
        /// All discovered agents across all sources
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// Instruction sources discovered across user, repository, and plugin sources.
    pub struct ServerInstructionSourceList {
        /// All discovered instruction sources
        "sources" => pub sources: Vec<InstructionSource>,
    }

    /// Skills discovered across global and project sources.
    pub struct ServerSkillList {
        /// Messages for skills that failed to load (e.g. malformed SKILL.md). Empty when host skills are excluded so host-local paths are not disclosed to multitenant callers.
        "errors" if is_none => pub errors: Option<Vec<String>>,
        /// All discovered skills across all sources
        "skills" => pub skills: Vec<ServerSkill>,
    }

    /// Compaction summary checkpoint to persist.
    pub struct WorkspacesAddSummaryRequest {
        /// Markdown summary content to persist.
        "content" => pub content: String,
        /// Summary title shown in checkpoint listings.
        "title" => pub title: String,
    }

    /// Persisted summary metadata and refreshed workspace metadata.
    pub struct WorkspacesAddSummaryResult {
        /// Metadata for the persisted summary.
        "summary" if is_none => pub summary: Option<serde_json::Value>,
        /// Refreshed metadata for the containing workspace.
        "workspace" if is_none => pub workspace: Option<serde_json::Value>,
    }

    /// Whether the autopilot objective file exists.
    pub struct WorkspacesAutopilotObjectiveExistsResult {
        /// True when the objective file exists.
        "exists" => pub exists: bool,
    }

    /// Directory to create within the session workspace files directory.
    pub struct WorkspacesCreateDirectoryRequest {
        /// Slash-separated relative path within the workspace files directory
        "path" => pub path: String,
        /// Whether to create missing parent directories. Defaults to false.
        "recursive" if is_none => pub recursive: Option<bool>,
    }

    /// Relative path and UTF-8 content for the workspace file to create or overwrite.
    pub struct WorkspacesCreateFileRequest {
        /// File content to write as a UTF-8 string
        "content" => pub content: String,
        /// Slash-separated relative path within the workspace files directory
        "path" => pub path: String,
    }

    /// Result of deleting the autopilot objective file.
    pub struct WorkspacesDeleteAutopilotObjectiveResult {
        /// True when a file was deleted.
        "deleted" => pub deleted: bool,
    }

    /// Parameters for computing a workspace diff.
    pub struct WorkspacesDiffRequest {
        /// When true, ignore whitespace-only changes (git `--ignore-all-space`). Defaults to false.
        "ignoreWhitespace" if is_none => pub ignore_whitespace: Option<bool>,
        /// Include the full before/after text used to compute each session diff. Defaults to false; true is accepted only for session mode. Existing capture/read limits still apply, and binary or unavailable contents are not returned. This can substantially increase response size.
        "includeContents" if is_none => pub include_contents: Option<bool>,
        /// Diff mode requested by the client.
        "mode" => pub mode: WorkspaceDiffMode,
    }

    /// Optional session context used when creating a local workspace.
    pub struct WorkspacesEnsureRequest {
        /// Opaque workspace context supplied by the session host.
        "context" if is_none => pub context: Option<serde_json::Value>,
    }

    /// Current workspace metadata for the session, including its absolute filesystem path when available.
    pub struct WorkspacesGetWorkspaceResult {
        /// Absolute filesystem path to the workspace directory. Omitted when the session has no workspace (e.g. remote sessions).
        "path" if is_none => pub path: Option<String>,
        /// Current workspace metadata, or null if not available
        "workspace" => pub workspace: Option<WorkspacesGetWorkspaceResultWorkspace>,
    }

    /// Workspace checkpoints in chronological order; empty when the workspace is not enabled.
    pub struct WorkspacesListCheckpointsResult {
        /// Workspace checkpoints in chronological order. Empty when workspace is not enabled.
        "checkpoints" => pub checkpoints: Vec<WorkspacesCheckpoints>,
    }

    /// Relative paths of files stored in the session workspace files directory.
    pub struct WorkspacesListFilesResult {
        /// Slash-separated relative file paths in the workspace files directory
        "files" => pub files: Vec<String>,
    }

    /// Autopilot objective file content, or null when missing.
    pub struct WorkspacesReadAutopilotObjectiveResult {
        /// Autopilot objective file content, or null when missing.
        "content" => pub content: Option<String>,
    }

    /// Checkpoint number to read.
    pub struct WorkspacesReadCheckpointRequest {
        /// Checkpoint number to read
        "number" => pub number: i64,
    }

    /// Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing.
    pub struct WorkspacesReadCheckpointResult {
        /// Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing
        "content" => pub content: Option<String>,
    }

    /// Relative path of the workspace file to read.
    pub struct WorkspacesReadFileRequest {
        /// Slash-separated relative path within the workspace files directory
        "path" => pub path: String,
    }

    /// Contents of the requested workspace file as a UTF-8 string.
    pub struct WorkspacesReadFileResult {
        /// File content as a UTF-8 string
        "content" => pub content: String,
    }

    /// File or directory to remove from the session workspace files directory.
    pub struct WorkspacesRemovePathRequest {
        /// Whether a missing path should be treated as success. Defaults to false.
        "force" if is_none => pub force: Option<bool>,
        /// Slash-separated relative path within the workspace files directory
        "path" => pub path: String,
        /// Whether to remove directory contents recursively. Defaults to false.
        "recursive" if is_none => pub recursive: Option<bool>,
    }

    /// Source and destination paths for a rename within the session workspace files directory.
    pub struct WorkspacesRenamePathRequest {
        /// Slash-separated destination path relative to the workspace files directory
        "destination" => pub destination: String,
        /// Slash-separated source path relative to the workspace files directory
        "source" => pub source: String,
    }

    /// Pasted content to save as a UTF-8 file in the session workspace.
    pub struct WorkspacesSaveLargePasteRequest {
        /// Pasted content to save as a UTF-8 file
        "content" => pub content: String,
    }

    /// Descriptor for the saved paste file, or null when the workspace is unavailable.
    pub struct WorkspacesSaveLargePasteResult {
        /// Saved-paste descriptor, or null when the workspace is unavailable (e.g. CCA runtime, non-infinite sessions, remote sessions)
        "saved" => pub saved: Option<WorkspacesSaveLargePasteResultSaved>,
    }

    /// Relative path of the workspace file or directory to inspect.
    pub struct WorkspacesStatFileRequest {
        /// Slash-separated relative path within the workspace files directory
        "path" => pub path: String,
    }

    /// Filesystem metadata for a path in the session workspace files directory.
    pub struct WorkspacesStatFileResult {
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

    /// Rollback point for local workspace summaries.
    pub struct WorkspacesTruncateSummariesRequest {
        /// Highest checkpoint number to keep. Checkpoints 1 through keepCount (the oldest) are kept and every later checkpoint is deleted; 0 deletes all.
        "keepCount" => pub keep_count: i64,
    }

    /// Public-facing workspace metadata for this session, or null if the session has no associated workspace. Excludes runtime-internal fields (GitHub IDs, summary count, internal flags).
    pub struct WorkspaceSummary {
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

    /// Workspace metadata fields to update.
    pub struct WorkspacesUpdateMetadataRequest {
        /// Opaque workspace context supplied by the session host.
        "context" if is_none => pub context: Option<serde_json::Value>,
        /// Optional workspace display name override.
        "name" if is_none => pub name: Option<String>,
    }

    /// Autopilot objective file content to persist.
    pub struct WorkspacesWriteAutopilotObjectiveRequest {
        /// Autopilot objective file content.
        "content" => pub content: String,
    }

    /// Result of writing the autopilot objective file.
    pub struct WorkspacesWriteAutopilotObjectiveResult {
        /// Filesystem operation performed.
        "operation" => pub operation: String,
    }

    /// Session host's working directory and optional repository context.
    pub struct GitWorkingDirectoryContextResult {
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

    /// One request-owned admission decision, sent only to its originating SDK connection.
    pub(crate) struct RemoteCheckSendAdmissionParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Invocation identity supplied by the same client that owns the send.
        "admissionId" => pub admission_id: String,
        /// Recheck a deferred guard, or acknowledge the final irreversible admission.
        "phase" => pub phase: AhpSessionAdmissionPhase,
    }

    /// A decision for one callback, with JavaScript errors retained by its originating client.
    pub(crate) struct RemoteCheckSendAdmissionResult {
        /// Whether this invocation may cross the requested admission boundary.
        "allowed" => pub allowed: bool,
    }
}

wire_struct! {
    /// Authenticate to github.com.
    pub struct AccountAuthenticateBeginRequestGitHub {
        /// Account provider to authenticate.
        "kind" => pub kind: AccountAuthenticateBeginRequestGitHubKind,
        /// Authorization method; omitted means web.
        "method" if is_none => pub method: Option<AuthenticateMethod>,
    }

    /// Authenticate to a GitHub Enterprise Cloud host.
    pub struct AccountAuthenticateBeginRequestGitHubEnterpriseCloud {
        /// GitHub Enterprise Cloud hostname or URL.
        "host" => pub host: String,
        /// Account provider to authenticate.
        "kind" => pub kind: AccountAuthenticateBeginRequestGitHubEnterpriseCloudKind,
        /// Authorization method; omitted means web.
        "method" if is_none => pub method: Option<AuthenticateMethod>,
    }

    /// Establish a Microsoft Entra base identity.
    pub struct AccountAuthenticateBeginRequestEntra {
        /// Existing Entra account to authenticate, if one was selected.
        "accountId" if is_none => pub account_id: Option<String>,
        /// When to prompt; omitted means silent then interactive.
        "interaction" if is_none => pub interaction: Option<AuthenticateInteraction>,
        /// Account provider to authenticate.
        "kind" => pub kind: AccountAuthenticateBeginRequestEntraKind,
    }

    /// Authenticate a GitHub Enterprise Managed User linked to an Entra identity.
    pub struct AccountAuthenticateBeginRequestEntraEmu {
        /// The saved Entra base account to use.
        "baseAccountId" => pub base_account_id: String,
        /// When to prompt; omitted means silent then interactive.
        "interaction" if is_none => pub interaction: Option<AuthenticateInteraction>,
        /// Account provider to authenticate.
        "kind" => pub kind: AccountAuthenticateBeginRequestEntraEmuKind,
    }

    /// Silently authenticate Microsoft 365 Copilot with a saved Entra identity.
    pub struct AccountAuthenticateBeginRequestMicrosoft365Copilot {
        /// The saved Entra base account to use.
        "baseAccountId" => pub base_account_id: String,
        /// Account provider to authenticate.
        "kind" => pub kind: AccountAuthenticateBeginRequestMicrosoft365CopilotKind,
    }

    /// Creates a connection-owned authentication handle without starting a login flow.
    pub(crate) struct AccountLoginProcessRequestOpen {
        /// The original immutable authentication configuration.
        #[doc(hidden)]
        "context" => pub(crate) context: ProcessLoginContext,
        "operation" => pub operation: AccountLoginProcessRequestOpenOperation,
    }

    /// Validates and persists a token through the original authentication handle.
    pub(crate) struct AccountLoginProcessRequestToken {
        /// The normalized GitHub host.
        "host" => pub host: String,
        "operation" => pub operation: AccountLoginProcessRequestTokenOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
        /// The user-supplied token. It is never returned.
        "token" => pub token: String,
    }

    /// Starts the original device-code flow.
    pub(crate) struct AccountLoginProcessRequestStartDevice {
        /// The normalized GitHub host.
        "host" => pub host: String,
        "operation" => pub operation: AccountLoginProcessRequestStartDeviceOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Starts the original loopback browser flow with its existing deadline and PKCE behavior.
    pub(crate) struct AccountLoginProcessRequestStartWeb {
        /// The normalized GitHub host.
        "host" => pub host: String,
        "operation" => pub operation: AccountLoginProcessRequestStartWebOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Completes the owner's current authorization flow.
    pub(crate) struct AccountLoginProcessRequestComplete {
        "operation" => pub operation: AccountLoginProcessRequestCompleteOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Opens the authorization page for the owner's current flow.
    pub(crate) struct AccountLoginProcessRequestOpenBrowser {
        "operation" => pub operation: AccountLoginProcessRequestOpenBrowserOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Cancels the owner's active login operation or authorization flow without closing its credential owner.
    pub(crate) struct AccountLoginProcessRequestCancelFlow {
        "operation" => pub operation: AccountLoginProcessRequestCancelFlowOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Continues the same pending persistence operation after plaintext consent.
    pub(crate) struct AccountLoginProcessRequestContinue {
        /// Whether the user consented to plaintext credential storage.
        "allowPlaintext" => pub allow_plaintext: bool,
        "operation" => pub operation: AccountLoginProcessRequestContinueOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Evaluates both organization policy channels against the owner's current credential.
    pub(crate) struct AccountLoginProcessRequestPolicy {
        /// The original host's current policy inputs.
        #[doc(hidden)]
        "context" => pub(crate) context: ProcessLoginPolicyContext,
        "operation" => pub operation: AccountLoginProcessRequestPolicyOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Removes only the credential that this owner currently resolves.
    pub(crate) struct AccountLoginProcessRequestDiscard {
        "operation" => pub operation: AccountLoginProcessRequestDiscardOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// Cancels pending authorization and releases this owner.
    pub(crate) struct AccountLoginProcessRequestClose {
        "operation" => pub operation: AccountLoginProcessRequestCloseOperation,
        /// The opaque handle returned by open.
        "ownerId" => pub owner_id: String,
    }

    /// The original authentication owner is ready.
    pub(crate) struct AccountLoginProcessResultOpened {
        "kind" => pub kind: AccountLoginProcessResultOpenedKind,
        /// The opaque owner identifier, usable only by this connection.
        "ownerId" => pub owner_id: String,
    }

    /// The device-code instructions to present to the user.
    pub(crate) struct AccountLoginProcessResultDeviceCode {
        "kind" => pub kind: AccountLoginProcessResultDeviceCodeKind,
        /// The code the user enters.
        "userCode" => pub user_code: String,
        /// The authorization page.
        "verificationUri" => pub verification_uri: String,
    }

    /// The authorization page for the original loopback flow.
    pub(crate) struct AccountLoginProcessResultWeb {
        "kind" => pub kind: AccountLoginProcessResultWebKind,
        /// The authorization URL.
        "url" => pub url: String,
    }

    /// A persistence operation completed or requires user input.
    pub(crate) struct AccountLoginProcessResultPersistence {
        "kind" => pub kind: AccountLoginProcessResultPersistenceKind,
        /// The original persistence result.
        #[doc(hidden)]
        "result" => pub(crate) result: ProcessLoginPersistence,
    }

    /// The organization policy verdict.
    pub(crate) struct AccountLoginProcessResultPolicy {
        /// The verdict from both original policy channels.
        #[doc(hidden)]
        "decision" => pub(crate) decision: ForceLoginOrgsDecision,
        "kind" => pub kind: AccountLoginProcessResultPolicyKind,
        /// Original policy warnings for the host's configured logger.
        "warnings" => pub warnings: Vec<String>,
    }

    /// The current credential removal result.
    pub(crate) struct AccountLoginProcessResultDiscarded {
        "kind" => pub kind: AccountLoginProcessResultDiscardedKind,
        /// Whether a credential was removed.
        "removed" => pub removed: bool,
    }

    /// The requested browser or cleanup action completed.
    pub(crate) struct AccountLoginProcessResultDone {
        "kind" => pub kind: AccountLoginProcessResultDoneKind,
    }

    pub struct DiagnosticsReadResultEntriesItem {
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
        "source" => pub source: DiagnosticsReadResultEntriesItemSource,
        /// UTC RFC 3339 timestamp captured at the diagnostic source.
        "timestamp" => pub timestamp: String,
        /// Whether message or data was truncated to the record-size bound.
        "truncated" if is_none => pub truncated: Option<bool>,
    }

    pub struct GitHubFetchResultResponse {
        /// Complete response bytes encoded as base64.
        "bodyBase64" => pub body_base64: String,
        /// Response headers.
        #[doc(hidden)]
        "headers" => pub(crate) headers: Vec<GitHubFetchHeader>,
        /// Formatted non-success response for a named operation.
        #[doc(hidden)]
        "httpError" if is_none => pub(crate) http_error: Option<GitHubFetchHttpError>,
        "kind" => pub kind: GitHubFetchResultResponseKind,
        /// HTTP status, including non-success responses.
        "status" => pub status: i32,
        /// HTTP status text.
        "statusText" => pub status_text: String,
        /// Final response URL.
        "url" => pub url: String,
    }

    pub struct GitHubFetchResultCircuitBreaker {
        /// Host whose breaker is open.
        "host" => pub host: String,
        "kind" => pub kind: GitHubFetchResultCircuitBreakerKind,
        /// Complete circuit-breaker message.
        "message" => pub message: String,
        /// Remaining backoff in milliseconds.
        "timeUntilRetryMs" => pub time_until_retry_ms: i64,
    }

    pub struct GitHubFetchResultProxyResponse {
        "kind" => pub kind: GitHubFetchResultProxyResponseKind,
        /// Complete proxy failure message.
        "message" => pub message: String,
        /// HTTP proxy status.
        "status" => pub status: i32,
    }

    pub struct GitHubFetchResultFailed {
        "kind" => pub kind: GitHubFetchResultFailedKind,
        /// Authentication, transport, or cancellation error.
        "message" => pub message: String,
    }

    pub struct GitHubTokenAcquireResultToken {
        /// GitHub access token acquired by the SDK host.
        "accessToken" => pub access_token: String,
        /// Remaining token lifetime in seconds when callback execution completes. It must exceed the one-hour preflight refresh threshold, and still exceed it after the runtime validates the token: validation time counts against this lifetime, so a value just above 3600 can be rejected.
        "expiresIn" => pub expires_in: i64,
        /// GitHub credential response variant discriminator.
        "kind" => pub kind: GitHubTokenAcquireResultTokenKind,
        /// OAuth token type. Defaults to bearer when omitted.
        "tokenType" if is_none => pub token_type: Option<String>,
    }

    pub struct GitHubTokenAcquireResultCancelled {
        /// GitHub credential response variant discriminator.
        "kind" => pub kind: GitHubTokenAcquireResultCancelledKind,
    }

    /// Select a session from the engine's existing catalog.
    pub struct RemoteHostCommandSelectSession {
        /// Optional session identifier; absence selects the engine's default.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSelectSessionType,
    }

    /// Read the effective client identity assigned during connection.
    pub struct RemoteHostCommandClientId {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandClientIdType,
    }

    /// Prepare local controller attachments before they cross the remote boundary.
    pub struct RemoteHostCommandPrepareAttachments {
        /// Existing SDK attachment descriptions.
        "attachments" => pub attachments: Vec<serde_json::Value>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandPrepareAttachmentsType,
    }

    /// Start a remote turn exactly once.
    pub struct RemoteHostCommandStartTurn {
        /// Prepared AHP attachments.
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// Optional distinct model prompt.
        "modelText" if is_none => pub model_text: Option<String>,
        /// Display prompt.
        "text" => pub text: String,
        /// Optional caller-selected turn identifier.
        "turnId" if is_none => pub turn_id: Option<String>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandStartTurnType,
    }

    /// Cancel an existing remote turn.
    pub struct RemoteHostCommandCancelTurn {
        /// Turn identifier.
        "turnId" => pub turn_id: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandCancelTurnType,
    }

    /// Answer a pending tool approval.
    pub struct RemoteHostCommandConfirmToolCall {
        /// Approval decision.
        "approved" => pub approved: bool,
        /// Permission context forwarded to the session owner.
        "decisionContext" if is_none => pub decision_context: Option<serde_json::Value>,
        /// Machine-readable decision reason.
        "reason" if is_none => pub reason: Option<String>,
        /// User-visible reason.
        "reasonMessage" if is_none => pub reason_message: Option<String>,
        /// Host-advertised option identifier.
        "selectedOptionId" if is_none => pub selected_option_id: Option<String>,
        /// Tool call identifier.
        "toolCallId" => pub tool_call_id: String,
        /// Turn identifier.
        "turnId" => pub turn_id: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandConfirmToolCallType,
    }

    /// Answer approval for a tool result.
    pub struct RemoteHostCommandConfirmToolResult {
        /// Approval decision.
        "approved" => pub approved: bool,
        /// Permission context.
        "decisionContext" if is_none => pub decision_context: Option<serde_json::Value>,
        /// Tool call identifier.
        "toolCallId" => pub tool_call_id: String,
        /// Turn identifier.
        "turnId" => pub turn_id: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandConfirmToolResultType,
    }

    /// Complete a tool call on its owning chat.
    pub struct RemoteHostCommandCompleteToolCall {
        /// AHP tool result.
        "result" => pub result: serde_json::Value,
        /// Tool call identifier.
        "toolCallId" => pub tool_call_id: String,
        /// Turn identifier.
        "turnId" => pub turn_id: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandCompleteToolCallType,
    }

    /// Change the remote session mode.
    pub struct RemoteHostCommandSetMode {
        /// Remote mode identifier.
        "mode" => pub mode: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetModeType,
    }

    /// Set permitted model identifiers.
    pub struct RemoteHostCommandSetAllowedModels {
        /// Null restores the host's default model policy.
        "allowedModels" if is_none => pub allowed_models: Option<Vec<String>>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetAllowedModelsType,
    }

    /// Read models through the remote owner.
    pub struct RemoteHostCommandGetSessionModels {
        /// Whether to bypass the host model cache.
        "skipCache" => pub skip_cache: bool,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandGetSessionModelsType,
    }

    /// Change the approval mode.
    pub struct RemoteHostCommandSetApprovalMode {
        /// Approval mode identifier.
        "mode" => pub mode: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetApprovalModeType,
    }

    /// Set the remote session's approve-all state.
    pub struct RemoteHostCommandSetSessionApproveAll {
        /// Whether approve-all is enabled.
        "enabled" => pub enabled: bool,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetSessionApproveAllType,
    }

    /// Answer a pending plan approval.
    pub struct RemoteHostCommandCompleteExitPlanInput {
        /// Approval decision.
        "approved" => pub approved: bool,
        /// Optional user feedback.
        "feedback" if is_none => pub feedback: Option<String>,
        /// Pending request identifier.
        "requestId" => pub request_id: RequestId,
        /// Selected host action.
        "selectedAction" if is_none => pub selected_action: Option<String>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandCompleteExitPlanInputType,
    }

    /// Answer an interactive user question.
    pub struct RemoteHostCommandCompleteUserInput {
        /// User answer.
        "answer" => pub answer: String,
        /// Whether the user dismissed the question.
        "dismissed" => pub dismissed: bool,
        /// Whether the answer is text.
        "isText" => pub is_text: bool,
        /// Optional question identifier.
        "questionId" if is_none => pub question_id: Option<String>,
        /// Pending request identifier.
        "requestId" => pub request_id: RequestId,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandCompleteUserInputType,
        /// Whether the answer came from a freeform entry.
        "wasFreeform" => pub was_freeform: bool,
    }

    /// Select an AHP model.
    pub struct RemoteHostCommandSetModel {
        /// Host-advertised model selection.
        "model" => pub model: serde_json::Value,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetModelType,
    }

    /// Publish shared composer text.
    pub struct RemoteHostCommandSetDraftText {
        /// Composer text.
        "text" => pub text: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetDraftTextType,
    }

    /// Publish shared terminal view state.
    pub struct RemoteHostCommandPublishViewState {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandPublishViewStateType,
        /// Application view projection.
        "view" => pub view: serde_json::Value,
    }

    /// Select a host agent.
    pub struct RemoteHostCommandSelectAgent {
        /// Agent URI; null selects the host default.
        "agentUri" if is_none => pub agent_uri: Option<String>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSelectAgentType,
    }

    /// Insert or replace a queued or steering message.
    pub struct RemoteHostCommandSetPendingMessage {
        /// Prepared AHP attachments.
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// Message identifier.
        "id" => pub id: String,
        /// AHP pending message kind.
        "kind" => pub kind: RemoteHostPendingMessageKind,
        /// Optional distinct model prompt.
        "modelText" if is_none => pub model_text: Option<String>,
        /// Display prompt.
        "text" => pub text: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetPendingMessageType,
    }

    /// Remove a queued or steering message.
    pub struct RemoteHostCommandRemovePendingMessage {
        /// Message identifier.
        "id" => pub id: String,
        /// AHP pending message kind.
        "kind" => pub kind: RemoteHostPendingMessageKind,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandRemovePendingMessageType,
    }

    /// Read the remote session's changeset.
    pub struct RemoteHostCommandSessionDiff {
        /// Requested workspace diff mode.
        "mode" => pub mode: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSessionDiffType,
    }

    /// Announce this client's presence.
    pub struct RemoteHostCommandAnnounceActiveClient {
        /// Optional client display name.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandAnnounceActiveClientType,
    }

    /// Withdraw this client's presence.
    pub struct RemoteHostCommandRemoveActiveClient {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandRemoveActiveClientType,
    }

    /// Change a remote session title.
    pub struct RemoteHostCommandSetTitle {
        /// New title.
        "title" => pub title: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandSetTitleType,
    }

    /// Read the owner-authoritative Autopilot objective.
    pub struct RemoteHostCommandGetAutopilotObjectiveState {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandGetAutopilotObjectiveStateType,
    }

    /// Disable the sandbox through its pending owner request.
    pub struct RemoteHostCommandDisableSandboxForSession {
        /// Permission decision context.
        "decisionContext" if is_none => pub decision_context: Option<serde_json::Value>,
        /// Pending request identifier.
        "requestId" => pub request_id: RequestId,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandDisableSandboxForSessionType,
    }

    /// Read the remote plan.
    pub struct RemoteHostCommandGetPlan {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandGetPlanType,
    }

    /// List checkpoint titles.
    pub struct RemoteHostCommandListCheckpoints {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandListCheckpointsType,
    }

    /// Read one checkpoint.
    pub struct RemoteHostCommandReadCheckpoint {
        /// Checkpoint number.
        "number" => pub number: i64,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandReadCheckpointType,
    }

    /// List remote workspace files.
    pub struct RemoteHostCommandListWorkspaceFiles {
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandListWorkspaceFilesType,
    }

    /// Request remote composer completions.
    pub struct RemoteHostCommandCompletions {
        /// Cursor offset in UTF-16 code units.
        "offset" => pub offset: i64,
        /// Composer text.
        "text" => pub text: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandCompletionsType,
    }

    /// Associate local shell routing with the remote session.
    pub struct RemoteHostCommandBindUserRequestedShell {
        /// Native session identifier owned by the same runtime.
        "nativeSessionId" => pub native_session_id: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandBindUserRequestedShellType,
    }

    /// Resolve a pending MCP resource approval through the session owner.
    pub struct RemoteHostCommandAuthorizeMcpResource {
        /// Existing resource authorization context.
        "context" => pub context: serde_json::Value,
        /// Native session identifier.
        "nativeSessionId" => pub native_session_id: String,
        /// Pending request identifier.
        "requestId" => pub request_id: RequestId,
        /// Protected resource URI.
        "resource" => pub resource: String,
        /// Native operation executed by the owning remote connection.
        "type" => pub r#type: RemoteHostCommandAuthorizeMcpResourceType,
    }

    /// Connect directly without sharing a GitHub credential unless explicitly allowed.
    pub struct RemoteHostTransportDirect {
        /// Explicit user permission to share the owner's GitHub credential with this endpoint.
        "authenticateWithGitHub" if is_none => pub authenticate_with_git_hub: Option<bool>,
        /// Outgoing AHP transport selected by the application.
        "kind" => pub kind: RemoteHostTransportDirectKind,
        /// Absolute WebSocket endpoint selected by the application.
        "url" => pub url: String,
    }

    /// Connect through the authenticated account's Mission Control environment.
    pub struct RemoteHostTransportMissionControl {
        /// Mission Control service endpoint.
        "baseUrl" => pub base_url: String,
        /// Environment identifier, preserving its original case.
        "environmentId" => pub environment_id: String,
        /// Outgoing AHP transport selected by the application.
        "kind" => pub kind: RemoteHostTransportMissionControlKind,
    }

    /// A session action projected by the existing relay engine.
    pub struct RemoteHostSessionChanged {
        /// Existing engine projection of the remote action.
        "dispatch" => pub dispatch: serde_json::Value,
        /// Owned outgoing connection UUID.
        "hostId" => pub host_id: String,
        /// Subscribed AHP session URI.
        "sessionUri" => pub session_uri: String,
    }

    /// Revisioned connection notification, delivered only to its owning SDK peer.
    pub struct RemoteHostStateChanged {
        /// Owned outgoing connection UUID.
        "hostId" => pub host_id: String,
        /// Canonical engine state.
        "state" => pub state: serde_json::Value,
    }

    pub struct WorkspacesGetWorkspaceResultWorkspace {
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

    pub struct WorkspacesSaveLargePasteResultSaved {
        /// Filename within the workspace files directory
        "filename" => pub filename: String,
        /// Absolute filesystem path to the saved paste file
        "filePath" => pub file_path: String,
        /// Size of the saved file in bytes
        "sizeBytes" => pub size_bytes: i64,
    }
}

/// Extensible [`AccountGetQuotaRequest`], including inputs added after it was published.
///
/// Required inputs are [`AccountGetQuotaOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountGetQuotaOptions {
    #[serde(flatten)]
    legacy: AccountGetQuotaRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    account_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_policy: Option<QuotaCachePolicy>,
}

impl AccountGetQuotaOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: AccountGetQuotaRequest {
                git_hub_token: None,
            },
            account_id: None,
            cache_policy: None,
        }
    }

    /// Explicit GitHub token. Do not combine with accountId.
    pub fn git_hub_token(mut self, value: impl Into<String>) -> Self {
        self.legacy.git_hub_token = Some(value.into());
        self
    }

    /// Saved account ID from account.list. Do not combine with gitHubToken.
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Omit to reuse recent readings and fetch missing or stale data.
    pub fn cache_policy(mut self, value: QuotaCachePolicy) -> Self {
        self.cache_policy = Some(value);
        self
    }
}

impl Default for AccountGetQuotaOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Extensible [`AccountLogoutRequest`], including inputs added after it was published.
///
/// Required inputs are [`AccountLogoutOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountLogoutOptions {
    #[serde(flatten)]
    legacy: AccountLogoutRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    account_id: Option<String>,
}

impl AccountLogoutOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: AccountLogoutRequest {
                selection_id: None,
                auth_info: None,
            },
            account_id: None,
        }
    }

    /// Opaque credential selector returned by `account.getAllUsers`
    pub fn selection_id(mut self, value: impl Into<String>) -> Self {
        self.legacy.selection_id = Some(value.into());
        self
    }

    /// Authentication identity accepted for compatibility with existing SDK clients
    pub fn auth_info(mut self, value: AuthIdentity) -> Self {
        self.legacy.auth_info = Some(value);
        self
    }

    /// Opaque account identifier from account.list. Removes saved accounts even when their credentials are unavailable.
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }
}

impl Default for AccountLogoutOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// A started login flow: its opaque id and first step.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthLoginBegun {
    /// Opaque flow id used to advance or cancel this login.
    pub flow_id: String,
    /// The first step of the flow.
    pub step: AuthLoginStep,
}

/// Execute a closed native operation on an owned remote host.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostCommandRequest {
    /// Native engine command; arbitrary protocol methods are not accepted.
    pub command: RemoteHostCommand,
    /// Owned outgoing connection UUID.
    pub host_id: String,
    /// AHP session or chat URI; absent only for connection-wide commands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_uri: Option<String>,
}

/// Allocate an inert outgoing connection under the calling SDK connection.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostCreateRequest {
    /// Optional stable application client identity for the AHP handshake.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Optional file logger owned by this SDK connection, with its filter and flush boundary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic_log_id: Option<String>,
    /// Application-generated UUID, also usable to dispose a canceled creation.
    pub host_id: String,
    /// The single endpoint this connection may contact.
    pub transport: RemoteHostTransport,
}

/// Completion of an outgoing connection operation with no result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostEmptyResult {}

/// Persist a steerability change as a `session.remote_steerable_changed` event. Used by the host (CLI / SDK consumer) when it has just finished enabling or disabling steering on a remote exporter that the runtime does not directly own.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteNotifySteerableChangedResult {}

/// Completion of an outgoing connection operation with no result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostsDisposeResult {}

/// Completion of an outgoing connection operation with no result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostsDeleteSessionResult {}

/// Completion of an outgoing connection operation with no result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostsSubscribeSessionResult {}

/// Completion of an outgoing connection operation with no result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHostsUnsubscribeSessionResult {}

/// A started login flow: its opaque id and first step.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountWebReauthorizeBeginResult {
    /// Opaque flow id used to advance or cancel this login.
    pub flow_id: String,
    /// The first step of the flow.
    pub step: AuthLoginStep,
}

/// The selected account, or null when none is active.
#[doc = experimental_type_docs!()]
pub type AccountGetActiveResult = Option<Account>;

/// Known shared accounts, one entry per canonical account identifier.
#[doc = experimental_type_docs!()]
pub type AccountList = Vec<Account>;

/// Authentication providers offered for interactive login.
#[doc = experimental_type_docs!()]
pub type AuthProvidersList = Vec<AuthProviderDescriptor>;

/// Validation errors from the most recent authentication attempt.
#[doc = experimental_type_docs!()]
pub type AuthValidationErrors = Vec<AuthValidationError>;

/// Client-owned, case-sensitive string metadata persisted with a local session. Clients should namespace keys by owner. Keys must be non-empty and at most 256 UTF-8 bytes; keys under `copilot/` and `github/` are reserved. Values may contain at most 16 KiB of UTF-8 data. A bag may contain at most 128 entries and its serialized sidecar may contain at most 64 KiB. The runtime stores but never interprets these values.
#[doc = experimental_type_docs!()]
pub type ClientMetadata = HashMap<String, String>;

/// The resolved credential-owner state, or null when no account is available.
#[doc = experimental_type_docs!()]
pub(crate) type AccountResolveCurrentStateResult = Option<SessionAuthState>;

/// List of all authenticated users
#[doc = experimental_type_docs!()]
pub type AccountGetAllUsersResult = Vec<AccountAllUsers>;

/// Known shared accounts, one entry per canonical account identifier.
#[doc = experimental_type_docs!()]
pub type AccountListResult = Vec<Account>;

/// Authentication providers offered for interactive login.
#[doc = experimental_type_docs!()]
pub type AccountAuthProviderListResult = Vec<AuthProviderDescriptor>;

/// Whether an active Copilot-managed identity was signed out.
#[doc = experimental_type_docs!()]
pub type AccountLogoutCurrentResult = bool;

/// The authenticated account's GitHub API URL, or null when no usable credential exists.
#[doc = experimental_type_docs!()]
pub type AccountGetGitHubApiUrlIfAuthenticatedResult = Option<String>;

constant_enum! {
    /// Account provider to authenticate.
    pub enum AccountAuthenticateBeginRequestGitHubKind { GitHub => "gitHub" }

    /// Account provider to authenticate.
    pub enum AccountAuthenticateBeginRequestGitHubEnterpriseCloudKind { GitHubEnterpriseCloud => "gitHubEnterpriseCloud" }

    /// Account provider to authenticate.
    pub enum AccountAuthenticateBeginRequestEntraKind { Entra => "entra" }

    /// Account provider to authenticate.
    pub enum AccountAuthenticateBeginRequestEntraEmuKind { EntraEmu => "entraEmu" }

    /// Account provider to authenticate.
    pub enum AccountAuthenticateBeginRequestMicrosoft365CopilotKind { Microsoft365Copilot => "microsoft365Copilot" }

    /// Authentication step variant discriminator.
    pub enum AccountAuthenticateStepOpenUrlKind { OpenUrl => "open-url" }

    /// Authentication step variant discriminator.
    pub enum AccountAuthenticateStepDeviceCodeKind { DeviceCode => "device-code" }

    /// Authentication step variant discriminator.
    pub enum AccountAuthenticateStepPlaintextConsentRequiredKind { PlaintextConsentRequired => "plaintext-consent-required" }

    /// Authentication step variant discriminator.
    pub enum AccountAuthenticateStepCompletedKind { Completed => "completed" }

    /// Authentication step variant discriminator.
    pub enum AccountAuthenticateStepFailedKind { Failed => "failed" }

    pub(crate) enum AccountLoginProcessRequestOpenOperation { Open => "open" }

    pub(crate) enum AccountLoginProcessRequestTokenOperation { Token => "token" }

    pub(crate) enum AccountLoginProcessRequestStartDeviceOperation { StartDevice => "startDevice" }

    pub(crate) enum AccountLoginProcessRequestStartWebOperation { StartWeb => "startWeb" }

    pub(crate) enum AccountLoginProcessRequestCompleteOperation { Complete => "complete" }

    pub(crate) enum AccountLoginProcessRequestOpenBrowserOperation { OpenBrowser => "openBrowser" }

    pub(crate) enum AccountLoginProcessRequestCancelFlowOperation { CancelFlow => "cancelFlow" }

    pub(crate) enum AccountLoginProcessRequestContinueOperation { Continue => "continue" }

    pub(crate) enum AccountLoginProcessRequestPolicyOperation { Policy => "policy" }

    pub(crate) enum AccountLoginProcessRequestDiscardOperation { Discard => "discard" }

    pub(crate) enum AccountLoginProcessRequestCloseOperation { Close => "close" }

    pub(crate) enum AccountLoginProcessResultOpenedKind { Opened => "opened" }

    pub(crate) enum AccountLoginProcessResultDeviceCodeKind { DeviceCode => "deviceCode" }

    pub(crate) enum AccountLoginProcessResultWebKind { Web => "web" }

    pub(crate) enum AccountLoginProcessResultPersistenceKind { Persistence => "persistence" }

    pub(crate) enum AccountLoginProcessResultPolicyKind { Policy => "policy" }

    pub(crate) enum AccountLoginProcessResultDiscardedKind { Discarded => "discarded" }

    pub(crate) enum AccountLoginProcessResultDoneKind { Done => "done" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepOpenUrlKind { OpenUrl => "open-url" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepInputRequiredKind { InputRequired => "input-required" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepAwaitingKind { Awaiting => "awaiting" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepNeedsInteractionKind { NeedsInteraction => "needs-interaction" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepCompletedKind { Completed => "completed" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepErrorKind { Error => "error" }

    /// Login flow step variant discriminator.
    pub enum AuthLoginStepDeviceCodeKind { DeviceCode => "device-code" }

    /// Diagnostic source identifying the typed details payload.
    pub enum DiagnosticEntrySource { Mcp => "mcp" }

    /// Diagnostic source identifying the typed details payload.
    pub enum DiagnosticsReadResultEntriesItemSource { Mcp => "mcp" }

    pub enum GitHubFetchResultResponseKind { Response => "response" }

    pub enum GitHubFetchResultCircuitBreakerKind { CircuitBreaker => "circuit-breaker" }

    pub enum GitHubFetchResultProxyResponseKind { ProxyResponse => "proxy-response" }

    pub enum GitHubFetchResultFailedKind { Failed => "failed" }

    pub(crate) enum GitHubReleaseSnapshotResultSuccessOutcome { Success => "success" }

    pub(crate) enum GitHubReleaseSnapshotResultFailedOutcome { Failed => "failed" }

    /// GitHub credential response variant discriminator.
    pub enum GitHubTokenAcquireResultTokenKind { Token => "token" }

    /// GitHub credential response variant discriminator.
    pub enum GitHubTokenAcquireResultCancelledKind { Cancelled => "cancelled" }

    /// Remote control state tag: active.
    pub enum RemoteControlStatusActiveState { Active => "active" }

    /// Remote control state tag: connecting.
    pub enum RemoteControlStatusConnectingState { Connecting => "connecting" }

    /// Remote control state tag: setup failed.
    pub enum RemoteControlStatusErrorState { Error => "error" }

    /// Remote control state tag: not connected.
    pub enum RemoteControlStatusOffState { Off => "off" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSelectSessionType { SelectSession => "selectSession" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandClientIdType { ClientId => "clientId" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandPrepareAttachmentsType { PrepareAttachments => "prepareAttachments" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandStartTurnType { StartTurn => "startTurn" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandCancelTurnType { CancelTurn => "cancelTurn" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandConfirmToolCallType { ConfirmToolCall => "confirmToolCall" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandConfirmToolResultType { ConfirmToolResult => "confirmToolResult" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandCompleteToolCallType { CompleteToolCall => "completeToolCall" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetModeType { SetMode => "setMode" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetAllowedModelsType { SetAllowedModels => "setAllowedModels" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandGetSessionModelsType { GetSessionModels => "getSessionModels" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetApprovalModeType { SetApprovalMode => "setApprovalMode" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetSessionApproveAllType { SetSessionApproveAll => "setSessionApproveAll" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandCompleteExitPlanInputType { CompleteExitPlanInput => "completeExitPlanInput" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandCompleteUserInputType { CompleteUserInput => "completeUserInput" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetModelType { SetModel => "setModel" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetDraftTextType { SetDraftText => "setDraftText" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandPublishViewStateType { PublishViewState => "publishViewState" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSelectAgentType { SelectAgent => "selectAgent" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetPendingMessageType { SetPendingMessage => "setPendingMessage" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandRemovePendingMessageType { RemovePendingMessage => "removePendingMessage" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSessionDiffType { SessionDiff => "sessionDiff" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandAnnounceActiveClientType { AnnounceActiveClient => "announceActiveClient" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandRemoveActiveClientType { RemoveActiveClient => "removeActiveClient" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandSetTitleType { SetTitle => "setTitle" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandGetAutopilotObjectiveStateType { GetAutopilotObjectiveState => "getAutopilotObjectiveState" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandDisableSandboxForSessionType { DisableSandboxForSession => "disableSandboxForSession" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandGetPlanType { GetPlan => "getPlan" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandListCheckpointsType { ListCheckpoints => "listCheckpoints" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandReadCheckpointType { ReadCheckpoint => "readCheckpoint" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandListWorkspaceFilesType { ListWorkspaceFiles => "listWorkspaceFiles" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandCompletionsType { Completions => "completions" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandBindUserRequestedShellType { BindUserRequestedShell => "bindUserRequestedShell" }

    /// Native operation executed by the owning remote connection.
    pub enum RemoteHostCommandAuthorizeMcpResourceType { AuthorizeMcpResource => "authorizeMcpResource" }

    /// Outgoing AHP transport selected by the application.
    pub enum RemoteHostTransportDirectKind { Direct => "direct" }

    /// Outgoing AHP transport selected by the application.
    pub enum RemoteHostTransportMissionControlKind { MissionControl => "missionControl" }
}

experimental_wire! { closed_enum;
    /// How to authorize a GitHub account; defaults to web.
    pub enum AuthenticateMethod {
        /// Browser authorization with a loopback callback.
        Web => "web",
        /// Authorize a code at the GitHub device verification URL.
        DeviceCode => "device-code",
    }

    /// When Microsoft authentication can interact with the user; defaults to silentThenInteractive.
    pub enum AuthenticateInteraction {
        /// Do not prompt the user.
        SilentOnly => "silentOnly",
        /// Use a cached credential if possible, otherwise prompt.
        SilentThenInteractive => "silentThenInteractive",
        /// Prompt even if the credential is available silently.
        ForceInteractive => "forceInteractive",
    }

    /// The terminal authentication failure reason.
    pub enum AccountAuthenticateFailure {
        /// The provider needs user interaction.
        InteractionRequired => "interaction-required",
        /// The user or calling connection cancelled authentication.
        Cancelled => "cancelled",
        /// The user declined plaintext credential storage.
        StorageDeclined => "storage-declined",
        /// Tenant policy denies this provider.
        TenantDenied => "tenant-denied",
        /// GitHub could not verify the account due to a temporary failure.
        GitHubVerificationUnavailable => "github-verification-unavailable",
        /// The requested account or provider is unavailable.
        Unavailable => "unavailable",
        /// Authentication failed for another reason.
        Other => "other",
    }

    /// Disposition of a login attempt, including pending user decisions.
    pub enum AuthLoginResultStatus {
        /// The credential was persisted and the selected account is signed in.
        Completed => "completed",
        /// Persistence needs explicit consent to store the token in plaintext.
        NeedsPlaintextConsent => "needs-plaintext-consent",
        /// Credentials are saved; select an account using a returned accountId as advance input to complete sign-in.
        NeedsAccountSelection => "needs-account-selection",
        /// The user declined plaintext persistence.
        Declined => "declined",
    }

    /// A provider a consumer may interactively sign in with.
    pub enum LoginProviderKind {
        /// OAuth github.com sign-in, in the browser (web loopback + PKCE) or by device code — see the login method.
        GitHub => "gitHub",
        /// A GitHub Enterprise Cloud account on a non-github.com host, e.g. *.ghe.com; the host is supplied interactively through the input-required step.
        GitHubEnterpriseCloud => "gitHubEnterpriseCloud",
        /// Microsoft Entra sign-in that derives service accounts from a base identity.
        Entra => "entra",
    }

    /// Why the runtime requests client-task cancellation.
    pub enum ClientTaskCancelReason {
        /// A caller requested task cancellation.
        CancelRequested => "cancel_requested",
        /// The session is shutting down.
        SessionShutdown => "session_shutdown",
    }

    /// A supported diagnostic source.
    pub enum DiagnosticSource {
        Mcp => "mcp",
    }

    /// Operation applied by the runtime logger, including its filtering and category formatting.
    pub enum FileLogOperation {
        /// Writes an unconditional LOG record.
        Log => "log",
        /// Writes a DEBUG record at debug severity.
        Debug => "debug",
        /// Writes an INFO record at informational severity or the supplied group level.
        Info => "info",
        /// Writes a NOTICE record at warning severity.
        Notice => "notice",
        /// Writes a WARNING record at warning severity.
        Warning => "warning",
        /// Writes an ERROR record at error severity.
        Error => "error",
        /// Writes a START-GROUP record at informational severity or the supplied group level.
        StartGroup => "startGroup",
        /// Writes an END-GROUP record at informational severity or the supplied group level.
        EndGroup => "endGroup",
    }

    /// The change made to a checkout file.
    pub enum GitDiffChangeType {
        /// A new file.
        Added => "added",
        /// An edited file.
        Modified => "modified",
        /// A removed file.
        Deleted => "deleted",
        /// A moved file.
        Renamed => "renamed",
    }

    /// Rolled-up state of one pull-request check. GitHub's own conclusions are collapsed to these three so a caller renders a check without enumerating every API conclusion.
    pub(crate) enum GitHubPullRequestCheckStatus {
        /// The check concluded successfully, or was neutral or skipped.
        Pass => "pass",
        /// The check concluded unsuccessfully, timed out, or was cancelled.
        Fail => "fail",
        /// The check has not concluded, or reported a conclusion with no settled meaning.
        Pending => "pending",
    }

    /// Why a branch pull-request lookup reported what it did. The three unsuccessful outcomes are kept apart because each one asks the caller for something different.
    pub(crate) enum GitHubBranchPullRequestLookupStatus {
        /// A matching pull request was found and is carried in `pullRequest`.
        Found => "found",
        /// The credential resolved to no usable token, so the caller must authenticate.
        NoToken => "no-token",
        /// The search succeeded and the branch has no matching pull request.
        NoPr => "no-pr",
        /// The search itself could not be completed, so whether a pull request exists is unknown.
        LookupFailed => "lookup-failed",
    }

    /// The export purpose that selects existing account policy and error messages.
    pub(crate) enum GitHubSecretGistUseCase {
        /// Export a session transcript under the existing session account policy.
        Session => "session",
        /// Export a research report under the existing research account policy.
        Research => "research",
        /// Export debug logs under the existing debug account policy.
        Debug => "debug",
        /// Export a prompt-mode session transcript and report upload errors without a share prefix.
        Export => "export",
    }

    /// A runtime-owned GitHub or Copilot operation.
    pub(crate) enum GitHubFetchOperation {
        /// Check repository access.
        RepositoryAccess => "repository-access",
        /// Look up a branch.
        BranchExists => "branch-exists",
        /// Create a Copilot job.
        JobCreate => "job-create",
        /// Read a Copilot job.
        JobStatus => "job-status",
        /// List remote sessions.
        SessionsList => "sessions-list",
        /// Read one remote session.
        SessionStatus => "session-status",
        /// Resolve pull requests through GraphQL.
        PullRequestsGraphql => "pull-requests-graphql",
        /// Read a pull request.
        PullRequest => "pull-request",
        /// Read pull request files.
        PullRequestFiles => "pull-request-files",
    }

    /// How an asset download ended. A caller tells a refused response from a transport failure or a cancellation by this alone, without parsing `message`.
    pub(crate) enum GitHubReleaseDownloadKind {
        /// The asset is on disk at `path`.
        Downloaded => "downloaded",
        /// GitHub answered with a status other than 2xx, including after the retry without the credential. `status` and `statusText` describe it.
        HttpError => "http-error",
        /// The downloaded bytes did not match `expectedSha256`, and the file was removed.
        DigestMismatch => "digest-mismatch",
        /// `gitHubRelease.cancel` abandoned the download, and any partial file was removed.
        Cancelled => "cancelled",
        /// The download failed for any other reason, described by `message`.
        Failed => "failed",
    }

    /// How a release lookup ended. A caller tells a conclusive absence from a transport error by this alone, without parsing `message`.
    pub(crate) enum GitHubReleaseLookupKind {
        /// A release was found, and `releaseJson` carries it.
        Found => "found",
        /// The tag names no release. Conclusive, not a failure.
        NotFound => "not-found",
        /// The repository publishes no release matching the query at all.
        NoRelease => "no-release",
        /// GitHub refused the request for rate limiting. `message` is phrased for the user and already accounts for whether the lookup ran authenticated.
        RateLimited => "rate-limited",
        /// The lookup failed for any other reason, described by `message`.
        Failed => "failed",
    }

    /// Which release to look up. Enumerated rather than free text because the runtime accepts exactly these and rejects anything else.
    pub(crate) enum GitHubReleaseQuery {
        /// The newest stable command-line release.
        LatestStable => "latest-stable",
        /// The newest prerelease command-line release, which is found by scanning recent releases rather than by asking for the latest one.
        LatestPrerelease => "latest-prerelease",
        /// The newest release of the desktop application.
        LatestApp => "latest-app",
        /// The release a specific tag names, supplied in `value`.
        Tag => "tag",
        /// Recent releases for process-scoped update and metrics decisions.
        ReleaseList => "release-list",
    }

    /// Whether the caller runs a development build or a release package.
    pub(crate) enum GitHubReleasePackageIdentity {
        /// Development builds are not eligible for release admission.
        Dev => "dev",
        /// The caller runs a release package.
        Release => "release",
    }

    /// The release channel used for update selection.
    pub(crate) enum GitHubReleaseUpdateChannel {
        /// Select the newest stable release.
        Stable => "stable",
        /// Select the newest published release marked as a prerelease. A stable-only feed has no candidate.
        Prerelease => "prerelease",
    }

    /// Per-session remote mode. "off" disables remote, "export" exports session events to GitHub without enabling remote steering, "on" enables both export and remote steering.
    pub enum RemoteSessionMode {
        /// Disable remote session export and steering.
        Off => "off",
        /// Export session events to GitHub without enabling remote steering.
        Export => "export",
        /// Enable both remote session export and remote steering.
        On => "on",
    }

    /// AHP message queue selection.
    pub enum RemoteHostPendingMessageKind {
        /// Steer the active turn.
        Steering => "steering",
        /// Dispatch after the active turn settles.
        Queued => "queued",
    }
}

/// Provider and optional identity for a connection-owned authentication flow.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AccountAuthenticateBeginRequest {
    GitHub(AccountAuthenticateBeginRequestGitHub),
    GitHubEnterpriseCloud(AccountAuthenticateBeginRequestGitHubEnterpriseCloud),
    Entra(AccountAuthenticateBeginRequestEntra),
    EntraEmu(AccountAuthenticateBeginRequestEntraEmu),
    Microsoft365Copilot(AccountAuthenticateBeginRequestMicrosoft365Copilot),
}

/// The next action or terminal result of a connection-owned authentication flow.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AccountAuthenticateStep {
    OpenUrl(AccountAuthenticateStepOpenUrl),
    DeviceCode(AccountAuthenticateStepDeviceCode),
    PlaintextConsentRequired(AccountAuthenticateStepPlaintextConsentRequired),
    Completed(AccountAuthenticateStepCompleted),
    Failed(AccountAuthenticateStepFailed),
}

/// A pre-session login action. Every action after open retains the same credential and persistence owner.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum AccountLoginProcessRequest {
    Open(AccountLoginProcessRequestOpen),
    Token(AccountLoginProcessRequestToken),
    StartDevice(AccountLoginProcessRequestStartDevice),
    StartWeb(AccountLoginProcessRequestStartWeb),
    Complete(AccountLoginProcessRequestComplete),
    OpenBrowser(AccountLoginProcessRequestOpenBrowser),
    CancelFlow(AccountLoginProcessRequestCancelFlow),
    Continue(AccountLoginProcessRequestContinue),
    Policy(AccountLoginProcessRequestPolicy),
    Discard(AccountLoginProcessRequestDiscard),
    Close(AccountLoginProcessRequestClose),
}

/// The result of one connection-owned pre-session login action.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum AccountLoginProcessResult {
    Opened(AccountLoginProcessResultOpened),
    DeviceCode(AccountLoginProcessResultDeviceCode),
    Web(AccountLoginProcessResultWeb),
    Persistence(AccountLoginProcessResultPersistence),
    Policy(AccountLoginProcessResultPolicy),
    Discarded(AccountLoginProcessResultDiscarded),
    Done(AccountLoginProcessResultDone),
}

/// One step in an interactive login flow. The consumer acts on the step and calls advance to proceed. Browser-open is encoded as two distinct steps by design: `open-url` is CONSUMER-driven (the provider surfaces the authorize URL and the consumer opens it — github.com/GHEC web), while `needs-interaction` is PROVIDER-driven (the provider opens the browser or broker UI itself and does not surface a URL — Entra). A device-code flow surfaces its one-time code as `device-code`; the consumer shows the code, may open the verification URI, and calls advance, which resolves once the user has authorized the device.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AuthLoginStep {
    OpenUrl(AuthLoginStepOpenUrl),
    InputRequired(AuthLoginStepInputRequired),
    Awaiting(AuthLoginStepAwaiting),
    NeedsInteraction(AuthLoginStepNeedsInteraction),
    Completed(AuthLoginStepCompleted),
    Error(AuthLoginStepError),
    DeviceCode(AuthLoginStepDeviceCode),
}

/// The HTTP response or a classified request failure.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum GitHubFetchResult {
    Response(GitHubFetchResultResponse),
    CircuitBreaker(GitHubFetchResultCircuitBreaker),
    ProxyResponse(GitHubFetchResultProxyResponse),
    Failed(GitHubFetchResultFailed),
}

/// The shared release result with its original lookup duration. Runtime worker faults remain RPC errors.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum GitHubReleaseSnapshotResult {
    Success(GitHubReleaseSnapshotResultSuccess),
    Failed(GitHubReleaseSnapshotResultFailed),
}

closed_enum! {
    /// Why the runtime is requesting a GitHub credential.
    pub enum GitHubTokenAcquireReason {
        /// The runtime is acquiring the registration's first credential.
        Initial => "initial",
        /// The runtime is replacing a credential that is approaching expiry.
        Refresh => "refresh",
    }
}

/// SDK host response to a GitHub credential request.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GitHubTokenAcquireResult {
    Token(GitHubTokenAcquireResultToken),
    Cancelled(GitHubTokenAcquireResultCancelled),
}

/// A native relay operation, not an arbitrary remote JSON-RPC method.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoteHostCommand {
    SelectSession(RemoteHostCommandSelectSession),
    ClientId(RemoteHostCommandClientId),
    PrepareAttachments(RemoteHostCommandPrepareAttachments),
    StartTurn(RemoteHostCommandStartTurn),
    CancelTurn(RemoteHostCommandCancelTurn),
    ConfirmToolCall(RemoteHostCommandConfirmToolCall),
    ConfirmToolResult(RemoteHostCommandConfirmToolResult),
    CompleteToolCall(RemoteHostCommandCompleteToolCall),
    SetMode(RemoteHostCommandSetMode),
    SetAllowedModels(RemoteHostCommandSetAllowedModels),
    GetSessionModels(RemoteHostCommandGetSessionModels),
    SetApprovalMode(RemoteHostCommandSetApprovalMode),
    SetSessionApproveAll(RemoteHostCommandSetSessionApproveAll),
    CompleteExitPlanInput(RemoteHostCommandCompleteExitPlanInput),
    CompleteUserInput(RemoteHostCommandCompleteUserInput),
    SetModel(RemoteHostCommandSetModel),
    SetDraftText(RemoteHostCommandSetDraftText),
    PublishViewState(RemoteHostCommandPublishViewState),
    SelectAgent(RemoteHostCommandSelectAgent),
    SetPendingMessage(RemoteHostCommandSetPendingMessage),
    RemovePendingMessage(RemoteHostCommandRemovePendingMessage),
    SessionDiff(RemoteHostCommandSessionDiff),
    AnnounceActiveClient(RemoteHostCommandAnnounceActiveClient),
    RemoveActiveClient(RemoteHostCommandRemoveActiveClient),
    SetTitle(RemoteHostCommandSetTitle),
    GetAutopilotObjectiveState(RemoteHostCommandGetAutopilotObjectiveState),
    DisableSandboxForSession(RemoteHostCommandDisableSandboxForSession),
    GetPlan(RemoteHostCommandGetPlan),
    ListCheckpoints(RemoteHostCommandListCheckpoints),
    ReadCheckpoint(RemoteHostCommandReadCheckpoint),
    ListWorkspaceFiles(RemoteHostCommandListWorkspaceFiles),
    Completions(RemoteHostCommandCompletions),
    BindUserRequestedShell(RemoteHostCommandBindUserRequestedShell),
    AuthorizeMcpResource(RemoteHostCommandAuthorizeMcpResource),
}

/// Exactly one outgoing AHP transport.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoteHostTransport {
    Direct(RemoteHostTransportDirect),
    MissionControl(RemoteHostTransportMissionControl),
}

shared_wire_struct! {
    /// An opaque authentication identifier owned by the SDK connection.
    #[doc = experimental_type_docs!()]
    pub struct AccountAuthenticateFlow,
    pub struct AccountAuthenticateBeginResult {
        /// Identifier returned by account.authenticate.begin.
        "flowId" => pub flow_id: String,
    }

    /// Relay endpoints from the original account owner and its captured credential environment.
    #[doc = experimental_type_docs!()]
    pub struct AccountRelayBootstrapConfig,
    pub struct AccountGetRelayBootstrapConfigResult {
        /// Mission Control endpoint, including a configured endpoint override.
        "missionControlUrl" => pub mission_control_url: String,
        /// GitHub host of the active account.
        "relayHost" => pub relay_host: String,
        /// Whether an interactive flow can upgrade the active credential.
        "tokenUpgradeable" => pub token_upgradeable: bool,
    }

    /// The answer to a repository predicate.
    #[doc = experimental_type_docs!()]
    pub struct GitBooleanResult,
    pub struct GitBranchExistsResult,
    pub struct GitWorktreeNameAvailableResult,
    pub struct GitIsValidBranchNameResult {
        /// Whether the predicate holds.
        "value" => pub value: bool,
    }

    /// A new worktree and the base ref actually used.
    #[doc = experimental_type_docs!()]
    pub struct GitCreatedWorktree,
    pub struct GitCreateWorktreeFromBaseResult {
        /// Actual base ref, including the HEAD fallback.
        "baseRef" => pub base_ref: String,
        /// Actual branch name, including any collision suffix.
        "branch" => pub branch: String,
        /// Worktree directory.
        "path" => pub path: String,
    }

    /// Outcome of a branch pull-request lookup. `status` carries why, because 'not authenticated', 'no pull request' and 'the search failed' are three different answers and only the first two are conclusive.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GitHubBranchPullRequestLookupResult,
    pub(crate) struct GitHubRepositoryLookupBranchPullRequestResult {
        /// The matching pull request, or null for every status other than `found`.
        "pullRequest" if is_none => pub pull_request: Option<GitHubBranchPullRequest>,
        /// Why the lookup reported what it did.
        #[doc(hidden)]
        "status" => pub(crate) status: GitHubBranchPullRequestLookupStatus,
    }

    /// One registered GitHub request, shared by execution and cancellation.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GitHubFetchRequestId,
    pub(crate) struct GitHubFetchAllocateRequestIdResult {
        /// One fresh id from `gitHubFetch.allocateRequestId`.
        "requestId" => pub request_id: i64,
    }

    /// A freshly registered request id. Registering it before the listing starts is what lets a cancel that races the request still find the owner listing slot. The id serves one listing only. Long-abandoned unused ids can be released by later allocations.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GitHubOwnersRequestIdResult,
    pub(crate) struct GitHubOwnersNextRequestIdResult {
        /// Request id to pass to `gitHubOwners.list` and, to abandon it, `gitHubOwners.cancel`.
        "requestId" => pub request_id: i64,
    }

    /// Byte progress of a running download.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GitHubReleaseDownloadProgressResult,
    pub(crate) struct GitHubReleaseGetDownloadProgressResult {
        /// Bytes written so far.
        "receivedBytes" => pub received_bytes: i64,
        /// Size the server announced for the body. Omitted when it announced none.
        "totalBytes" if is_none => pub total_bytes: Option<i64>,
    }

    /// A freshly registered request id. Registering it before the work starts is what lets a cancel that races the request still find something to cancel.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GitHubReleaseRequestIdResult,
    pub(crate) struct GitHubReleaseAllocateRequestIdResult {
        /// Request id to pass to `gitHubRelease.lookup` or `gitHubRelease.downloadAsset` and, to abandon the work, `gitHubRelease.cancel`.
        "requestId" => pub request_id: i64,
    }

    /// The repository the requested id names, when the credential can see one.
    #[doc = experimental_type_docs!()]
    pub(crate) struct GitHubRepositoryByIdResult,
    pub(crate) struct GitHubRepositoryGetByIdResult {
        /// Owner and name of the repository, or null when the id names no repository visible to the credential.
        "repository" if is_none => pub repository: Option<GitHubRepositoryOwnerName>,
    }

    /// A completed move or an actionable recovery message.
    #[doc = experimental_type_docs!()]
    pub struct GitMoveWorktreeResult,
    pub struct GitMoveWorktreeChangesResult {
        /// Recovery instructions when the move failed.
        "failureMessage" if is_none => pub failure_message: Option<String>,
        /// Successful move, when present.
        "moved" if is_none => pub moved: Option<GitMovedWorktree>,
    }

    /// A Git value, or null when the requested identity does not exist.
    #[doc = experimental_type_docs!()]
    pub struct GitOptionalStringResult,
    pub struct GitFindRootCheckedResult,
    pub struct GitCurrentBranchResult {
        /// The resolved value. Null represents an absent root or branch identity.
        "value" if is_none => pub value: Option<String>,
    }

    /// A created or reused worktree.
    #[doc = experimental_type_docs!()]
    pub struct GitPreparedWorktree,
    pub struct GitCreateWorktreeResult,
    pub struct GitCreatePullRequestWorktreeResult,
    pub struct GitCreateIssueWorktreeResult {
        /// Actual branch name.
        "branch" => pub branch: String,
        /// Worktree directory.
        "path" => pub path: String,
        /// Whether an existing worktree was reused.
        "reused" => pub reused: bool,
    }

    /// Known forge hosts reachable through repository remotes.
    #[doc = experimental_type_docs!()]
    pub struct GitRemoteHostDetection,
    pub struct GitDetectRemoteHostsResult {
        /// The Azure DevOps URL, when present.
        "azureDevOpsUrl" if is_none => pub azure_dev_ops_url: Option<String>,
        /// Whether a remote points to Azure DevOps.
        "hasAzureDevOps" => pub has_azure_dev_ops: bool,
        /// Whether a remote points to GitHub.
        "hasGitHub" => pub has_git_hub: bool,
    }

    /// Repository identity, or null when no supported forge is configured.
    #[doc = experimental_type_docs!()]
    pub struct GitRepoIdentifierResult,
    pub struct GitRepositoryIdentifierResult {
        /// The detected repository.
        "repository" if is_none => pub repository: Option<GitRepoIdentifierInfo>,
    }

    /// Repository discovery, including the explicit not-found result.
    #[doc = experimental_type_docs!()]
    pub struct GitRootResult,
    pub struct GitFindRootResult {
        /// Whether the directory belongs to a repository.
        "found" => pub found: bool,
        /// Root path, or the resolver's empty path when no repository exists.
        "gitRoot" => pub git_root: String,
    }

    /// A textual result of a Git operation.
    #[doc = experimental_type_docs!()]
    pub struct GitStringResult,
    pub struct GitBranchNameResult,
    pub struct GitRemoteUrlResult,
    pub struct GitReadHeadFileResult,
    pub struct GitDefaultBranchResult,
    pub struct GitWorktreeChangeSummaryResult {
        /// The operation's text.
        "value" => pub value: String,
    }

    /// Tracked and untracked changes in a checkout.
    #[doc = experimental_type_docs!()]
    pub struct GitWorkingTreeStatus,
    pub struct GitWorkingTreeStatusResult {
        /// Whether the index has staged changes.
        "hasStagedChanges" => pub has_staged_changes: bool,
        /// Whether tracked files have unstaged changes.
        "hasUnstagedChanges" => pub has_unstaged_changes: bool,
        /// Whether untracked files exist.
        "hasUntrackedFiles" => pub has_untracked_files: bool,
    }

    /// The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists.
    #[doc = experimental_type_docs!()]
    pub struct RemoteGetFrontendUrlResult,
    pub struct RemoteGetRegisteredFrontendUrlResult {
        /// Registered task URL, including its configured frontend origin, or null without an attachment.
        "frontendUrl" => pub frontend_url: Option<String>,
    }

    /// Independent authentication outcomes; one failure does not hide other outcomes.
    #[doc = experimental_type_docs!()]
    pub struct RemoteHostAuthenticateResourcesResult,
    pub struct RemoteHostsAuthenticateResourcesResult {
        /// One outcome for every resource answered.
        "resources" => pub resources: Vec<RemoteHostResourceAuthentication>,
    }

    /// Result of a closed native relay operation.
    #[doc = experimental_type_docs!()]
    pub struct RemoteHostCommandResult,
    pub struct RemoteHostsCommandResult {
        /// Native operation result; null indicates an absent optional host feature.
        "value" => pub value: serde_json::Value,
    }

    /// An allocated, inert outgoing connection.
    #[doc = experimental_type_docs!()]
    pub struct RemoteHostCreateResult,
    pub struct RemoteHostsCreateResult {
        /// Initial effective client identity.
        "clientId" => pub client_id: String,
        /// Application-selected connection UUID.
        "hostId" => pub host_id: String,
        /// Correlation identifier for existing host event consumers.
        "relayId" => pub relay_id: i64,
        /// Canonical initial engine state.
        "state" => pub state: serde_json::Value,
    }

    /// The created session and the refresh already performed by its owning engine.
    #[doc = experimental_type_docs!()]
    pub struct RemoteHostCreateSessionResult,
    pub struct RemoteHostsCreateSessionResult {
        /// Effective client identity after the connection's negotiation.
        "clientId" => pub client_id: String,
        /// Canonical engine state after creation.
        "state" => pub state: serde_json::Value,
        /// Newly created AHP session URI.
        "uri" => pub uri: String,
    }

    /// An outgoing connection's canonical engine snapshot.
    #[doc = experimental_type_docs!()]
    pub struct RemoteHostStateResult,
    pub struct RemoteHostsConnectResult,
    pub struct RemoteHostsReconnectResult,
    pub struct RemoteHostsGetStateResult,
    pub struct RemoteHostsListSessionsResult {
        /// Effective client identity assigned by the same relay engine.
        "clientId" => pub client_id: String,
        /// The runtime engine's revisioned AHP state, not another session model.
        "state" => pub state: serde_json::Value,
    }

    /// Workspace diff result for the requested mode.
    #[doc = experimental_type_docs!()]
    pub struct WorkspaceDiffResult,
    pub struct GitDiffResult {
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
}
