//! Auto-generated from api.schema.json — do not edit manually.

#![allow(clippy::large_enum_variant)]
#![allow(deprecated)]
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(rustdoc::invalid_html_tags)]

use std::collections::HashMap;

use crate::generated::{lifecycle_diagnostics, session_events};
pub(super) use crate::session_events::{CopilotQuotaSnapshot, M365QuotaAcquisitionStatus};
use crate::types::{RequestId, SessionEvent, SessionId};
pub(super) use lifecycle_diagnostics::LifecycleDiagnosticEvent;
use serde::{Deserialize, Serialize};
pub use session_events::{
    AbortReason, AgentModelPolicy, AssistedApprovalAssessment, AutoTier, BlockedPermissionAction,
    ContextTier, EscalationTarget, FusionFeedbackResponse, IdeConnectedInfo, IdeSelection,
    IndexedSearchState, ManagedPermissionsContext, ManagedSettingsResolvedSource,
    McpOauthHttpResponse, McpOauthWWWAuthenticateParams, McpServerMetadata, McpServerSource,
    McpServerStatus, McpSkillOrigin, ModelChangeSource, ModelProviderKind, ModelProviderRef,
    OmittedBinaryOmittedReason, PermissionApprovalPolicy, PermissionDecisionSource, PermissionMode,
    PermissionPromptRequest, PermissionRule, PermissionSandboxPathGrant, PolicyHelperCapabilities,
    PolicyHelperDiagnostic, PolicyHelperFailure, Quota, QuotaDetails, QuotaMeter, ReasoningSummary,
    RemediationAction, SensitivityLabel, ServiceTierOptions, SessionLimitsConfig, SessionMode,
    ShutdownType, SkillSource, TaskBlocker, TaskCompletionOutcome, UsageGetMetricsResult,
    UserInputImageAttachment, UserToolSessionApproval, Verbosity,
};

experimental_wire! { wire_struct;
    /// Credential-free metadata for a known account, including saved identities and accounts that are not currently available.
    pub struct Account {
        /// Stable opaque account identifier, shared across credential sources for the same identity. Distinct from a credential selectionId.
        "accountId" => pub account_id: String,
        /// Human-readable credential source, such as gh or GITHUB_TOKEN, when applicable.
        "authSource" if is_none => pub auth_source: Option<String>,
        /// Opaque accountId of the base identity, when applicable.
        "derivedFrom" if is_none => pub derived_from: Option<String>,
        /// Account availability in the context of this read; not a guarantee of session switch eligibility.
        "health" if is_none => pub health: Option<AccountHealth>,
        /// Authentication host URL.
        "host" => pub host: String,
        /// The provider kind of this account.
        "kind" => pub kind: AccountKind,
        /// Human-readable identity and provider label.
        "label" if is_none => pub label: Option<String>,
        /// Account login or display identity.
        "login" => pub login: String,
        /// Human-readable availability or recovery reason.
        "statusMessage" if is_none => pub status_message: Option<String>,
        /// Whether this is an inference account rather than a base sign-in identity.
        "supportsInference" => pub supports_inference: bool,
    }

    /// Endpoint URLs from the raw Copilot `/copilot_internal/v2/token` user-response passthrough.
    pub struct CopilotUserResponseEndpoints {
        /// Copilot API endpoint URL.
        "api" if is_none => pub api: Option<String>,
        /// Experimental-service endpoint URL.
        "exp" if is_none => pub exp: Option<String>,
        /// Origin-tracker endpoint URL.
        "origin-tracker" if is_none => pub origin_tracker: Option<String>,
        /// Copilot proxy endpoint URL.
        "proxy" if is_none => pub proxy: Option<String>,
        /// Copilot telemetry endpoint URL.
        "telemetry" if is_none => pub telemetry: Option<String>,
    }

    /// Chat quota snapshot from the raw Copilot user-response passthrough, with entitlement, overage, remaining quota, reset, and billing fields.
    pub struct CopilotUserResponseQuotaSnapshotsChat {
        /// Number of requests/units included in the entitlement for this period; `-1` denotes an unlimited entitlement.
        "entitlement" if is_none => pub entitlement: Option<f64>,
        /// Whether the user currently has quota available; when `false` and not unlimited, further requests are blocked until the quota resets.
        "has_quota" if is_none => pub has_quota: Option<bool>,
        /// Count of additional pay-per-request usage consumed this period beyond the entitlement.
        "overage_count" if is_none => pub overage_count: Option<f64>,
        /// Whether usage may continue at pay-per-request rates once the entitlement is exhausted.
        "overage_permitted" if is_none => pub overage_permitted: Option<bool>,
        /// Percentage of the entitlement remaining at the snapshot timestamp.
        "percent_remaining" if is_none => pub percent_remaining: Option<f64>,
        /// Identifier of the quota bucket this snapshot describes.
        "quota_id" if is_none => pub quota_id: Option<String>,
        /// Amount of quota remaining at the snapshot timestamp.
        "quota_remaining" if is_none => pub quota_remaining: Option<f64>,
        /// Unix epoch time, in seconds, when this quota next resets.
        "quota_reset_at" if is_none => pub quota_reset_at: Option<f64>,
        /// Remaining entitlement/quota amount at the snapshot timestamp.
        "remaining" if is_none => pub remaining: Option<f64>,
        /// UTC timestamp when this snapshot was captured.
        "timestamp_utc" if is_none => pub timestamp_utc: Option<String>,
        /// Whether this category uses usage-based (token/AI-credit) billing rather than a fixed premium-request count.
        "token_based_billing" if is_none => pub token_based_billing: Option<bool>,
        /// Whether the entitlement for this category is unlimited.
        "unlimited" if is_none => pub unlimited: Option<bool>,
    }

    /// Completions quota snapshot from the raw Copilot user-response passthrough, with entitlement, overage, remaining quota, reset, and billing fields.
    pub struct CopilotUserResponseQuotaSnapshotsCompletions {
        /// Number of requests/units included in the entitlement for this period; `-1` denotes an unlimited entitlement.
        "entitlement" if is_none => pub entitlement: Option<f64>,
        /// Whether the user currently has quota available; when `false` and not unlimited, further requests are blocked until the quota resets.
        "has_quota" if is_none => pub has_quota: Option<bool>,
        /// Count of additional pay-per-request usage consumed this period beyond the entitlement.
        "overage_count" if is_none => pub overage_count: Option<f64>,
        /// Whether usage may continue at pay-per-request rates once the entitlement is exhausted.
        "overage_permitted" if is_none => pub overage_permitted: Option<bool>,
        /// Percentage of the entitlement remaining at the snapshot timestamp.
        "percent_remaining" if is_none => pub percent_remaining: Option<f64>,
        /// Identifier of the quota bucket this snapshot describes.
        "quota_id" if is_none => pub quota_id: Option<String>,
        /// Amount of quota remaining at the snapshot timestamp.
        "quota_remaining" if is_none => pub quota_remaining: Option<f64>,
        /// Unix epoch time, in seconds, when this quota next resets.
        "quota_reset_at" if is_none => pub quota_reset_at: Option<f64>,
        /// Remaining entitlement/quota amount at the snapshot timestamp.
        "remaining" if is_none => pub remaining: Option<f64>,
        /// UTC timestamp when this snapshot was captured.
        "timestamp_utc" if is_none => pub timestamp_utc: Option<String>,
        /// Whether this category uses usage-based (token/AI-credit) billing rather than a fixed premium-request count.
        "token_based_billing" if is_none => pub token_based_billing: Option<bool>,
        /// Whether the entitlement for this category is unlimited.
        "unlimited" if is_none => pub unlimited: Option<bool>,
    }

    /// Premium-interactions quota snapshot from the raw Copilot user-response passthrough, with entitlement, overage, remaining quota, reset, and billing fields.
    pub struct CopilotUserResponseQuotaSnapshotsPremiumInteractions {
        /// Number of requests/units included in the entitlement for this period; `-1` denotes an unlimited entitlement.
        "entitlement" if is_none => pub entitlement: Option<f64>,
        /// Whether the user currently has quota available; when `false` and not unlimited, further requests are blocked until the quota resets.
        "has_quota" if is_none => pub has_quota: Option<bool>,
        /// Count of additional pay-per-request usage consumed this period beyond the entitlement.
        "overage_count" if is_none => pub overage_count: Option<f64>,
        /// Whether usage may continue at pay-per-request rates once the entitlement is exhausted.
        "overage_permitted" if is_none => pub overage_permitted: Option<bool>,
        /// Percentage of the entitlement remaining at the snapshot timestamp.
        "percent_remaining" if is_none => pub percent_remaining: Option<f64>,
        /// Identifier of the quota bucket this snapshot describes.
        "quota_id" if is_none => pub quota_id: Option<String>,
        /// Amount of quota remaining at the snapshot timestamp.
        "quota_remaining" if is_none => pub quota_remaining: Option<f64>,
        /// Unix epoch time, in seconds, when this quota next resets.
        "quota_reset_at" if is_none => pub quota_reset_at: Option<f64>,
        /// Remaining entitlement/quota amount at the snapshot timestamp.
        "remaining" if is_none => pub remaining: Option<f64>,
        /// UTC timestamp when this snapshot was captured.
        "timestamp_utc" if is_none => pub timestamp_utc: Option<String>,
        /// Whether this category uses usage-based (token/AI-credit) billing rather than a fixed premium-request count.
        "token_based_billing" if is_none => pub token_based_billing: Option<bool>,
        /// Whether the entitlement for this category is unlimited.
        "unlimited" if is_none => pub unlimited: Option<bool>,
    }

    /// Quota snapshot map from the raw Copilot user-response passthrough, with chat, completions, premium-interactions, and other entries.
    pub struct CopilotUserResponseQuotaSnapshots {
        /// Chat quota snapshot from the raw Copilot user-response passthrough, with entitlement, overage, remaining quota, reset, and billing fields.
        "chat" if is_none => pub chat: Option<CopilotUserResponseQuotaSnapshotsChat>,
        /// Completions quota snapshot from the raw Copilot user-response passthrough, with entitlement, overage, remaining quota, reset, and billing fields.
        "completions" if is_none => pub completions: Option<CopilotUserResponseQuotaSnapshotsCompletions>,
        /// Premium-interactions quota snapshot from the raw Copilot user-response passthrough, with entitlement, overage, remaining quota, reset, and billing fields.
        "premium_interactions" if is_none => pub premium_interactions: Option<CopilotUserResponseQuotaSnapshotsPremiumInteractions>,
    }

    /// Snapshot of the authenticated user's Copilot subscription info, if known. Mirrors the GitHub API `/copilot_internal/v2/token` user response shape — the runtime trusts this verbatim and does not re-fetch when set.
    pub struct CopilotUserResponse {
        /// Copilot access SKU identifier (e.g. `free_limited_copilot`, `copilot_for_business_seat_quota`) used to gate model and feature access.
        "access_type_sku" if is_none => pub access_type_sku: Option<String>,
        /// Opaque analytics tracking identifier for the user, forwarded from the Copilot API.
        "analytics_tracking_id" if is_none => pub analytics_tracking_id: Option<String>,
        /// Date the Copilot seat was assigned to the user, if applicable.
        "assigned_date" if is_none => pub assigned_date: Option<serde_json::Value>,
        /// Whether the user is eligible to sign up for the free/limited Copilot tier.
        "can_signup_for_limited" if is_none => pub can_signup_for_limited: Option<bool>,
        /// Whether the user is able to upgrade their Copilot plan.
        "can_upgrade_plan" if is_none => pub can_upgrade_plan: Option<bool>,
        /// Whether Copilot chat is enabled for the user.
        "chat_enabled" if is_none => pub chat_enabled: Option<bool>,
        /// Whether CLI remote control is enabled for the user.
        "cli_remote_control_enabled" if is_none => pub cli_remote_control_enabled: Option<bool>,
        /// Whether cloud session storage is enabled for the user.
        "cloud_session_storage_enabled" if is_none => pub cloud_session_storage_enabled: Option<bool>,
        /// Whether the Codex agent is enabled for the user.
        "codex_agent_enabled" if is_none => pub codex_agent_enabled: Option<bool>,
        /// Copilot plan name for the user (e.g. `individual`, `business`, `enterprise`).
        "copilot_plan" if is_none => pub copilot_plan: Option<String>,
        /// Whether `.copilotignore` content-exclusion support is enabled for the user.
        "copilotignore_enabled" if is_none => pub copilotignore_enabled: Option<bool>,
        /// Endpoint URLs from the raw Copilot `/copilot_internal/v2/token` user-response passthrough.
        "endpoints" if is_none => pub endpoints: Option<CopilotUserResponseEndpoints>,
        /// Enterprises that provide the user's Copilot license; malformed entries are normalized to null or ID-less shapes.
        "enterprise_list" if is_none => pub enterprise_list: Option<Vec<Option<CopilotUserResponseEnterpriseListItem>>>,
        /// Whether MCP (Model Context Protocol) support is enabled for the user.
        "is_mcp_enabled" if is_none => pub is_mcp_enabled: Option<serde_json::Value>,
        /// Whether the user is a GitHub/Microsoft staff member.
        "is_staff" if is_none => pub is_staff: Option<bool>,
        /// Per-category quota allotments for free/limited-tier users, keyed by quota category.
        "limited_user_quotas" if is_none => pub limited_user_quotas: Option<HashMap<String, f64>>,
        /// Date the free/limited-tier user's quotas next reset, as a raw string from the Copilot API.
        "limited_user_reset_date" if is_none => pub limited_user_reset_date: Option<String>,
        /// GitHub login of the authenticated user.
        "login" if is_none => pub login: Option<String>,
        /// Per-category monthly quota allotments, keyed by quota category.
        "monthly_quotas" if is_none => pub monthly_quotas: Option<HashMap<String, f64>>,
        /// Organizations the user belongs to, each with an optional ID, login, and display name.
        "organization_list" if is_none => pub organization_list: Option<serde_json::Value>,
        /// Logins of the organizations the user belongs to.
        "organization_login_list" if is_none => pub organization_login_list: Option<Vec<String>>,
        /// Date the user's usage quota next resets, as a raw string from the Copilot API; see `quota_reset_date_utc` for the UTC-normalized value.
        "quota_reset_date" if is_none => pub quota_reset_date: Option<String>,
        /// UTC-normalized form of `quota_reset_date` (the date the user's usage quota next resets).
        "quota_reset_date_utc" if is_none => pub quota_reset_date_utc: Option<String>,
        /// Quota snapshot map from the raw Copilot user-response passthrough, with chat, completions, premium-interactions, and other entries.
        "quota_snapshots" if is_none => pub quota_snapshots: Option<CopilotUserResponseQuotaSnapshots>,
        /// Whether the user's telemetry is subject to restricted-data handling.
        "restricted_telemetry" if is_none => pub restricted_telemetry: Option<bool>,
        /// Raw passthrough of the Copilot API `te` flag for the user (an opaque server-side eligibility signal surfaced in telemetry); not otherwise interpreted by the runtime.
        "te" if is_none => pub te: Option<bool>,
        /// Whether the account is on usage-based (token/AI-credit) billing rather than a fixed premium-request quota.
        "token_based_billing" if is_none => pub token_based_billing: Option<bool>,
    }

    /// Credential-free authentication identity safe to expose to hosts and user interfaces.
    pub struct AuthIdentity {
        /// Snapshot of the authenticated user's Copilot subscription info, if known
        "copilotUser" if is_none => pub copilot_user: Option<CopilotUserResponse>,
        /// Name of the environment variable that supplied the credential, when applicable
        "envVar" if is_none => pub env_var: Option<String>,
        /// Authentication host
        "host" => pub host: String,
        /// Authenticated login, when available
        "login" if is_none => pub login: Option<String>,
        /// Opaque SDK GitHub credential registration backing this identity. Routing metadata only; never a credential.
        "registrationId" if is_none => pub registration_id: Option<String>,
        /// Authentication type
        "type" => pub r#type: AuthInfoType,
    }

    /// The verdict of the `forceLoginOrgs` enterprise sign-in pin for one credential. A managed device may pin Copilot to an approved set of GitHub organizations so a developer cannot sign in with a personal — or another enterprise's — account and escape every control that keys off the signed-in identity. A host must refuse to proceed when `allowed` is false; the remaining fields explain the refusal rather than qualifying it.
    pub(crate) struct ForceLoginOrgsDecision {
        /// Whether the client may proceed. True whenever no pin is in force, so an unmanaged host is never blocked.
        "allowed" => pub allowed: bool,
        /// A stable kebab-case reason code when refused: `org-not-approved`, `unverifiable-credential`, `policy-undetermined`, `policy-invalid`, `not-signed-in`, or `membership-unknown`. Omitted when allowed. Treat an unrecognized code as a refusal rather than mapping it to an allow: a code this host has not been taught about still denied the credential.
        "denial" if is_none => pub denial: Option<String>,
        /// Whether a pin applies at all. Distinguishes "allowed because unmanaged" from "allowed because the account is approved", which a diagnostics surface needs and which also decides whether a bring-your-own-key provider may serve inference.
        "enforced" => pub enforced: bool,
        /// The approved organization the account matched, when allowed under a pin.
        "matchedOrg" if is_none => pub matched_org: Option<String>,
        /// A developer-facing explanation of the refusal. Omitted when allowed.
        "message" if is_none => pub message: Option<String>,
        /// Error-level detail from managed-policy discovery — which file failed to load, which field failed validation. Carried on the decision rather than left to the log because a refusal can exit the process before a log sink exists, which would discard the only actionable diagnostic a misconfigured managed device produces.
        "policyDiagnostics" => pub policy_diagnostics: Vec<String>,
        /// The approved organization logins, as configured. Enterprise configuration rather than user data, so it is safe to name in a message or a log line.
        "requiredOrgs" => pub required_orgs: Vec<String>,
    }

    /// Agent metadata, including identifiers, display details, source, tools, model, models, reasoning effort, MCP servers, skills, and file path.
    pub struct AgentInfo {
        /// Description of the agent's purpose
        "description" => pub description: String,
        /// Whether model-driven invocation is disabled for this agent.
        "disableModelInvocation" if is_none => pub disable_model_invocation: Option<bool>,
        /// Human-readable display name
        "displayName" => pub display_name: String,
        /// Declarative hook actions keyed by event name, executed only while this agent is active.
        "hooks" if is_none => pub hooks: Option<HashMap<String, Vec<serde_json::Value>>>,
        /// Stable identifier for selection. For most agents this is the same as `name`; for plugin/builtin agents it may differ. Always populated; defaults to `name` when no distinct id was assigned.
        "id" => pub id: String,
        /// MCP server configurations attached to this agent, keyed by server name. Server config shape mirrors the MCP `mcpServers` schema.
        #[doc = experimental_type_docs!()]
        "mcpServers" if is_none => pub mcp_servers: Option<HashMap<String, serde_json::Value>>,
        /// Authored preferred model id for this agent. Runtime model selection may choose a different model; omitted means no authored preference.
        "model" if is_none => pub model: Option<String>,
        /// Whether authored models are preferences or required constraints.
        "modelPolicy" if is_none => pub model_policy: Option<AgentModelPolicy>,
        /// Authored preferred model ids for this agent, in priority order. Runtime model selection chooses the first available model; omitted means no authored preference.
        "models" if is_none => pub models: Option<Vec<String>>,
        /// Name of the agent. Use `id` as the stable selection identifier.
        "name" => pub name: String,
        /// Absolute local file path of the agent definition. Only set for file-based agents loaded from disk; remote agents do not have a path.
        "path" if is_none => pub path: Option<String>,
        /// Opaque identity of the plugin owning this agent. Matches plugins.list().plugins[].id on the same runtime host. Compare the complete value without parsing it. Omitted for non-plugin agents.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// Authored base prompt for the agent. Runtime prompt assembly may add dynamic context at invocation time. Omitted from `session.agent.list` unless `includePrompt` is true.
        "prompt" if is_none => pub prompt: Option<String>,
        /// Authored reasoning effort for this agent. Applied on selection to models that support it; omitted means no authored preference.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Skill names preloaded into this agent's context. Omitted means none.
        "skills" if is_none => pub skills: Option<Vec<String>>,
        /// Where the agent definition was loaded from
        "source" if is_none => pub source: Option<AgentInfoSource>,
        /// Allowed tool names for this agent. Empty array means none; omitted means inherit defaults.
        "tools" if is_none => pub tools: Option<Vec<String>>,
        /// Whether the agent can be selected directly by the user. Agents marked `false` are subagent-only.
        "userInvocable" if is_none => pub user_invocable: Option<bool>,
    }

    /// Pointer to a GitHub repository.
    pub struct GitHubRepoRef {
        /// Numeric GitHub repository id
        "id" if is_none => pub id: Option<i64>,
        /// Repository name (without owner)
        "name" => pub name: String,
        /// Repository owner login (user or organization)
        "owner" => pub owner: String,
    }

    /// Credential-free identity metadata.
    pub struct AuthIdentityMetadata {
        /// Identity host.
        "host" => pub host: String,
        /// User login.
        "login" => pub login: String,
        /// Authentication type.
        "type" => pub r#type: AuthInfoType,
    }

    /// Validation error from an authentication attempt.
    pub struct AuthValidationError {
        /// Optional message returned by GitHub
        "githubMessage" if is_none => pub github_message: Option<String>,
        /// Authentication validation error message
        "message" => pub message: String,
    }

    /// Current per-window credit limit and consumption for an autopilot objective.
    pub struct AutopilotObjectiveCreditLimit {
        /// Configured AI-credit cap, when one is set.
        "credits" if is_none => pub credits: Option<f64>,
        /// Window consumption in fractional AI credits, for display.
        "creditsUsed" => pub credits_used: f64,
        /// Exact window consumption in non-negative integer nano-AIU, encoded as a decimal string.
        "creditsUsedNanoAiu" => pub credits_used_nano_aiu: String,
    }

    /// Public, persistence-independent projection of an autopilot objective.
    pub struct AutopilotObjectiveState {
        /// Optional summary recorded when the objective completed.
        "completionSummary" if is_none => pub completion_summary: Option<String>,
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
        /// Current normalized lifecycle status.
        "status" => pub status: AutopilotObjectiveStatus,
        /// Number of objective turns started.
        "turnCount" => pub turn_count: i64,
    }

    pub struct AutopilotOptions {
        /// Enable runtime-owned automatic continuation while in Autopilot mode. Defaults to true for SDK sessions; does not change the session mode.
        "continuationEnabled" if is_none => pub continuation_enabled: Option<bool>,
        /// Maximum automatic continuations outside an active objective. Zero allows none; defaults to five. Omitted values preserve the current limit on update or warm resume.
        "maxContinues" if is_none => pub max_continues: Option<i64>,
    }

    /// Server-driven promotion for an Auto routing preference. It can be announced before it starts.
    pub struct AutoTierBillingPromo {
        /// Percentage discount (0-100) while the promotion is active. Absent or 0 means the promotion is an announcement only: do not present a discount.
        "discountPercent" if is_none => pub discount_percent: Option<f64>,
        /// UTC ISO 8601 timestamp marking when the promotion ends. Absent means open-ended. The runtime omits promotions that have already ended.
        "endsAt" if is_none => pub ends_at: Option<String>,
        /// Stable identifier for the promotion campaign.
        "id" if is_none => pub id: Option<String>,
        /// Human-readable promotion message. Does not include the start or end timestamps.
        "message" if is_none => pub message: Option<String>,
        /// Whether the service asked hosts to give this promotion a prominent surface, such as a banner. Absent means the service expressed no preference, so hosts should apply their own default rather than read it as `false`.
        "showBanner" if is_none => pub show_banner: Option<bool>,
        /// UTC ISO 8601 timestamp marking when the promotion starts. The service can announce a promotion before it starts, so do not present the discount as active before this time. Absent means it has already started.
        "startsAt" if is_none => pub starts_at: Option<String>,
    }

    /// Billing information for a server-advertised routing preference.
    pub struct AutoTierBilling {
        /// Promotion the service attached to this preference, if any.
        "promo" if is_none => pub promo: Option<AutoTierBillingPromo>,
    }

    /// Availability of a server-advertised routing preference.
    pub struct AutoTierStatus {
        /// Whether the provider permits selecting this preference.
        "enabled" => pub enabled: bool,
        /// Human-readable explanation of availability.
        "message" if is_none => pub message: Option<String>,
        /// Whether hosts should list this preference in a picker. Absent means visible. A hidden preference can still be requested explicitly through the SDK.
        "pickerVisible" if is_none => pub picker_visible: Option<bool>,
        /// Extensible machine-readable unavailability reason.
        "reason" if is_none => pub reason: Option<String>,
    }

    /// A server-advertised routing preference. Identifiers and execution types are extensible.
    pub struct AutoTierDescriptor {
        /// Billing information for this preference, such as an announced or active promotion.
        "billing" if is_none => pub billing: Option<AutoTierBilling>,
        /// Description displayed beside the preference.
        "description" => pub description: String,
        /// Human-readable label, not a routing identifier.
        "displayName" => pub display_name: String,
        /// Runtime-owned managed Fusion tier represented by this execution descriptor, if any.
        "fusionTier" if is_none => pub fusion_tier: Option<String>,
        /// Opaque routing identifier transmitted unchanged to the provider.
        "id" => pub id: String,
        /// Current account-specific availability.
        "status" => pub status: AutoTierStatus,
        /// Execution kind; supported preferences use `auto` or the runtime's `fusion` modes.
        "type" => pub r#type: String,
    }

    /// Account-bound discovery metadata for the virtual `auto` model.
    pub struct AutoTierMetadata {
        /// Provider-default preference, used only when no explicit preference exists.
        "defaultTier" => pub default_tier: String,
        /// Provider that supplied this metadata, when the catalog is provider-attributed.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Routing preferences in the server's presentation order.
        "tiers" => pub tiers: Vec<AutoTierDescriptor>,
    }

    /// Vision-specific limits
    pub struct ModelCapabilitiesOverrideLimitsVision {
        /// Maximum image size in bytes
        "max_prompt_image_size" if is_none => pub max_prompt_image_size: Option<i64>,
        /// Maximum number of images per prompt
        "max_prompt_images" if is_none => pub max_prompt_images: Option<i64>,
        /// MIME types the model accepts
        "supported_media_types" if is_none => pub supported_media_types: Option<Vec<String>>,
    }

    /// Token limits for prompts, outputs, and context window
    pub struct ModelCapabilitiesOverrideLimits {
        /// Maximum total context window size in tokens
        "max_context_window_tokens" if is_none => pub max_context_window_tokens: Option<i64>,
        /// Maximum number of output/completion tokens
        "max_output_tokens" if is_none => pub max_output_tokens: Option<i64>,
        /// Maximum number of prompt/input tokens
        "max_prompt_tokens" if is_none => pub max_prompt_tokens: Option<i64>,
        /// Vision-specific limits
        "vision" if is_none => pub vision: Option<ModelCapabilitiesOverrideLimitsVision>,
    }

    /// Feature flags indicating what the model supports
    pub struct ModelCapabilitiesOverrideSupports {
        /// Resolved Anthropic adaptive-thinking capability — unsupported / optional / required / adaptive_only. 'required' models reject thinking.type='enabled' with HTTP 400 but still accept 'disabled' (e.g. opus-4.7/4.8/5, sonnet-5); 'adaptive_only' models accept nothing but 'adaptive' (e.g. fable, mythos).
        "adaptive_thinking" if is_none => pub adaptive_thinking: Option<AdaptiveThinkingSupport>,
        /// Whether this model supports reasoning effort configuration
        "reasoningEffort" if is_none => pub reasoning_effort: Option<bool>,
        /// Whether this model supports canonical tool calling
        "toolCalls" if is_none => pub tool_calls: Option<bool>,
        /// Whether this model supports vision/image input
        "vision" if is_none => pub vision: Option<bool>,
    }

    /// Optional capability overrides (vision, tool_calls, reasoning, etc.).
    pub struct ModelCapabilitiesOverride {
        /// Token limits for prompts, outputs, and context window
        "limits" if is_none => pub limits: Option<ModelCapabilitiesOverrideLimits>,
        /// Feature flags indicating what the model supports
        "supports" if is_none => pub supports: Option<ModelCapabilitiesOverrideSupports>,
    }

    /// Azure-specific provider options.
    pub struct ProviderConfigAzure {
        /// API version. When set, uses the versioned deployment route. When omitted, uses the GA versionless v1 route.
        "apiVersion" if is_none => pub api_version: Option<String>,
    }

    /// External SDK input for a named custom model provider. Ingested by the native protocol boundary before host dispatch.
    pub struct NamedProviderConfig {
        /// Controls request recovery for this BYOK provider. Defaults to `true`. See `ProviderConfig.allowRequestRewrites`.
        "allowRequestRewrites" if is_none => pub allow_request_rewrites: Option<bool>,
        /// Static API key used to authenticate provider requests.
        "apiKey" if is_none => pub api_key: Option<String>,
        /// Command run before each request to acquire a fresh API key. Failure
        /// fails the request without static-key or anonymous fallback. Bearer
        /// authentication takes precedence.
        "apiKeyCommand" if is_none => pub api_key_command: Option<String>,
        /// Azure authentication configuration for the provider.
        "azure" if is_none => pub azure: Option<ProviderConfigAzure>,
        /// Base URL for provider API requests.
        "baseUrl" => pub base_url: String,
        /// Static bearer token used to authenticate provider requests.
        "bearerToken" if is_none => pub bearer_token: Option<String>,
        /// Whether the host supplies bearer tokens dynamically.
        "hasBearerTokenProvider" if is_none => pub has_bearer_token_provider: Option<bool>,
        /// Additional HTTP headers included with provider requests.
        "headers" if is_none => pub headers: Option<HashMap<String, String>>,
        /// Local model runtime options for a WinML provider whose base URL is its GGUF path.
        "localModel" if is_none => pub local_model: Option<serde_json::Value>,
        /// The product serving the provider's models, reported in telemetry as `model_provider`. Only affects telemetry.
        "modelProvider" if is_none => pub model_provider: Option<ProviderConfigModelProvider>,
        /// Unique provider name used to qualify model selection IDs.
        "name" => pub name: String,
        /// Transport used to communicate with the provider.
        "transport" if is_none => pub transport: Option<ProviderConfigTransport>,
        /// Provider protocol family.
        "type" if is_none => pub r#type: Option<ProviderConfigType>,
        /// Wire API used to communicate with the provider.
        "wireApi" if is_none => pub wire_api: Option<ProviderConfigWireApi>,
    }

    /// Provider and model rows prepared by provider discovery to save for future sessions.
    pub struct ModelProviderSaveConfigurationRequest {
        /// Discovered model definition. If both saved rows exist, neither row changes.
        "model" => pub model: ProviderModelConfig,
        /// Discovered provider connection. An existing saved provider remains unchanged.
        "provider" => pub provider: NamedProviderConfig,
    }

    /// A well-known model in the runtime's built-in catalog.
    pub struct BuiltInModelCatalogEntry {
        /// Well-known runtime model ID suitable for provider or provider-model metadata. This is not necessarily the provider-facing deployment or model name and does not indicate CAPI entitlement or provider availability.
        "id" => pub id: String,
    }

    /// Canvas action that the agent or host can invoke. To discover the input schema for a particular action, call the list_canvas_capabilities tool.
    pub struct CanvasAction {
        /// Description of the action
        "description" if is_none => pub description: Option<String>,
        /// JSON Schema for the action input
        "inputSchema" if is_none => pub input_schema: Option<serde_json::Value>,
        /// Action name exposed by the canvas provider
        "name" => pub name: String,
    }

    /// Canvas available in the current session.
    pub struct DiscoveredCanvas {
        /// Actions the agent or host may invoke on an open instance
        "actions" if is_none => pub actions: Option<Vec<CanvasAction>>,
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Short, single-sentence description shown to the agent in canvas catalogs.
        "description" => pub description: String,
        /// Human-readable canvas name
        "displayName" => pub display_name: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Owning extension display name, when available
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Host-local PNG path for the canvas icon, when supplied
        "icon" if is_none => pub icon: Option<String>,
        /// JSON Schema for canvas open input
        "inputSchema" if is_none => pub input_schema: Option<serde_json::Value>,
    }

    /// Open canvas instance snapshot.
    pub struct OpenCanvasInstance {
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

    /// Options scoped to the built-in CAPI (Copilot API) provider.
    pub struct CapiSessionOptions {
        /// Routing preference for sessions whose model is `auto`. On create or cold resume, this establishes the preference sent as `tier` on CAPI `/auto` requests; when omitted on cold resume, the runtime restores the last committed preference. On resident resume, a different value requests a safe switch after resume succeeds and cannot change an in-flight turn. Successful switches are persisted for later cold resume. When no preference is supplied or restored, CAPI default routing is used. `fast` is an integrator-only latency preset, not a first-party GitHub Copilot product preference. For Copilot Fusion, prefer `fusionTier`: the `balance`, `hydrafusion` and `hydrafusion-max` identifiers it replaces remain accepted but are deprecated.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// Enables the session's built-in Copilot model catalog, authentication and
        /// inference, including subagent and ancillary model work. Defaults to true
        /// on create; omission on resume preserves the policy. Does not disable
        /// GitHub identity, tools, MCP, managed settings or separate telemetry.
        "enabled" if is_none => pub enabled: Option<bool>,
        /// Whether to use WebSocket transport for the CAPI Responses API. Enabled by default when the model advertises `ws:/responses` support; set to `false` to force the HTTP Responses transport in environments where WebSockets are blocked (e.g. behind a proxy). Setting this to `false` is equivalent to the `COPILOT_CLI_DISABLE_WEBSOCKET_RESPONSES` environment variable.
        "enableWebSocketResponses" if is_none => pub enable_web_socket_responses: Option<bool>,
        /// Copilot Fusion tier for sessions whose model is `fusion` or `auto`, matching the CLI's `--fusion-tier`. The runtime resolves the tier to the routing preference it stands for and then applies it exactly like `autoTier`, so `session.model.getCurrent` and `session.model_change` report that preference as `autoTier`; `session.model.getCurrent` also reports the resolved tier as `fusionTier` once the session's Auto tier metadata is known. Cannot be combined with `autoTier`.
        "fusionTier" if is_none => pub fusion_tier: Option<FusionTier>,
    }

    /// An optional catalog authentication exchange did not establish the caller's identity. Anonymous search remains supported; this refusal is reserved for an operation that cannot continue after the attempted exchange. It is distinct from `policy-rejected` and from a network failure, and the reason identifies the recovery action.
    pub struct CatalogAuthenticationRequiredError {
        /// Discriminator: the caller is not authenticated
        "kind" => pub kind: CatalogAuthenticationRequiredErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a credential or token, nor a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Why authentication failed. Only an expired credential justifies attempting a silent refresh; an absent or rejected credential requires sign-in.
        "reason" => pub reason: CatalogAuthenticationRequiredReason,
    }

    /// The protocol version and capability set a caller requires, supplied on every catalog request so negotiation cannot be skipped by omission.
    pub struct CatalogClientContract {
        /// SDK protocol version the caller was generated against. A caller below the runtime's minimum supported version is refused rather than served a partial result.
        "protocolVersion" => pub protocol_version: i64,
        /// Wire features the caller requires the runtime to understand. Identifiers are bounded but extensible so a newer caller can negotiate with an older runtime. Requiring an unknown feature yields a typed refusal listing what is understood, never a partial grant. A grant does not promise that a deployment has enabled the operation; typed unavailable results report that separately.
        "requiredCapabilities" => pub required_capabilities: Vec<String>,
    }

    /// An upstream catalog response broke the wire contract. Most importantly, every result must carry exactly one of a URL or embedded data: a result carrying both, or neither, is refused here rather than being guessed at.
    pub struct CatalogContractViolationError {
        /// Discriminator: the upstream response broke the contract
        "kind" => pub kind: CatalogContractViolationErrorKind,
        /// Human-readable explanation, safe to surface. Never echoes response content, nor a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Which rule the response broke.
        "reason" => pub reason: CatalogContractViolationReason,
    }

    /// The protocol version and capability set the runtime actually honoured for a successful catalog operation.
    pub struct CatalogNegotiatedContract {
        /// Wire features the runtime understood for this operation. Includes the five original catalog capabilities and only explicitly requested supported additions, in supported order without duplicates. Capabilities that introduce new success-union variants or operations are therefore included only when explicitly required, preserving older protocol-v3 clients. Always a superset of the caller's required features, because any shortfall is a refusal instead. Operation availability remains a separate typed result.
        "grantedCapabilities" => pub granted_capabilities: Vec<CatalogCapability>,
        /// Protocol version of the runtime that served the request.
        "runtimeProtocolVersion" => pub runtime_protocol_version: i64,
    }

    /// The request was rejected because a bounded field fell outside its permitted range or a required field was unusable. Pagination may also be rejected by the authority after a continuation request; repeat the search without page.
    pub struct CatalogInvalidRequestError {
        /// Which request field was rejected.
        "field" => pub field: CatalogInvalidRequestField,
        /// Discriminator: the request itself was invalid
        "kind" => pub kind: CatalogInvalidRequestErrorKind,
        /// Human-readable explanation, safe to surface. Never echoes the offending value, nor a query, URL, handle, or secret.
        "message" => pub message: String,
    }

    /// A card could not be parsed or did not satisfy its declared media type's schema.
    pub struct CatalogMalformedCardError {
        /// Discriminator: the card was malformed
        "kind" => pub kind: CatalogMalformedCardErrorKind,
        /// Media type the card was interpreted as, when it declared one this runtime recognises.
        "mediaType" if is_none => pub media_type: Option<CatalogMediaType>,
        /// Human-readable explanation, safe to surface. Never echoes card content, nor a query, URL, handle, or secret.
        "message" => pub message: String,
        /// How the card failed validation.
        "reason" => pub reason: CatalogMalformedCardReason,
    }

    /// The caller's protocol version or required capabilities cannot be honoured. Returned instead of a partial or ambiguous success.
    pub struct CatalogNegotiationRefusedError {
        /// Discriminator: capability or protocol-version negotiation failed
        "kind" => pub kind: CatalogNegotiationRefusedErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Lowest caller protocol version this runtime will serve.
        "minimumSupportedProtocolVersion" => pub minimum_supported_protocol_version: i64,
        /// Whether the version or the capability set was the problem.
        "reason" => pub reason: CatalogNegotiationRefusedReason,
        /// Protocol version of the runtime that refused the request.
        "runtimeProtocolVersion" => pub runtime_protocol_version: i64,
        /// Capabilities this runtime can safely advertise to this caller. The complete five-capability protocol-3 legacy set is always present; every capability added after that baseline appears only when the caller required it, so an older closed-enum decoder can still consume a refusal. This list does not imply that every deployment has enabled every operation.
        "supportedCapabilities" => pub supported_capabilities: Vec<String>,
        /// The subset of the caller's bounded extensible capability identifiers this runtime cannot honour.
        "unsupportedCapabilities" => pub unsupported_capabilities: Vec<String>,
    }

    /// The runtime could not reach the catalog authority or retrieve a card. Covers being offline as well as transport-level failure.
    pub struct CatalogNetworkFailureError {
        /// Discriminator: the network operation failed
        "kind" => pub kind: CatalogNetworkFailureErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Categorised failure, low cardinality so it can be aggregated without carrying a URL.
        "reason" => pub reason: CatalogNetworkFailureReason,
        /// Bounded cooldown in seconds before another catalog request should be attempted, when the authority supplied a numeric Retry-After value or the runtime applied its documented fallback.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i32>,
        /// HTTP status code, when the failure was a rejected response.
        "statusCode" if is_none => pub status_code: Option<i32>,
    }

    /// Registry or enterprise policy refused the operation.
    pub struct CatalogPolicyRejectedError {
        /// Discriminator: policy refused the operation
        "kind" => pub kind: CatalogPolicyRejectedErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Which authority produced the decision.
        "source" => pub source: McpPlanPolicySource,
    }

    /// Catalogue identity retained from a bound candidate or plan at installation time.
    pub struct InstallationCatalogueIdentity {
        /// Catalogue description retained at install planning time.
        "description" if is_none => pub description: Option<String>,
        /// Human display name retained from the catalogue candidate.
        "displayName" => pub display_name: String,
        /// HTTPS URL of the resource's icon on raw.githubusercontent.com, retained from the catalogue
        /// candidate. Untrusted external content: load it without credentials. Omitted when the
        /// candidate had none.
        "iconUrl" if is_none => pub icon_url: Option<String>,
        /// Catalogue item URL when supplied by the authority.
        "itemUrl" if is_none => pub item_url: Option<String>,
        /// Catalogue publisher retained at install planning time.
        "publisher" if is_none => pub publisher: Option<String>,
        /// Authority resource identifier when supplied by the catalogue.
        "resourceId" if is_none => pub resource_id: Option<String>,
        /// Catalogue authority/source string that supplied the candidate.
        "source" => pub source: String,
        /// Catalogue trust observation retained at install planning time.
        "trustAtInstall" if is_none => pub trust_at_install: Option<serde_json::Value>,
        /// Catalogue version retained at install planning time.
        "version" if is_none => pub version: Option<String>,
    }

    /// One reviewed Skill file.
    pub struct SkillInstallationFileReview {
        /// SHA-256 digest of the exact file bytes.
        "digest" => pub digest: String,
        /// Whether the file is installed with executable permissions.
        "executable" => pub executable: bool,
        /// Declared media type for the file.
        "mediaType" => pub media_type: String,
        /// Relative file path within the Skill root.
        "path" => pub path: String,
        /// Exact reviewed file size in bytes.
        "sizeBytes" => pub size_bytes: i64,
    }

    /// Source identity retained from Agent Finder and the pinned GitHub descriptor.
    pub struct SkillInstallationSource {
        /// Digest of the descriptor's bundle manifest.
        "bundleDigest" => pub bundle_digest: String,
        /// Agent Finder materialisation revision identifier.
        "catalogRevisionId" => pub catalog_revision_id: String,
        /// Digest of the canonical materialisation descriptor.
        "descriptorDigest" => pub descriptor_digest: String,
        /// Repository full name, for example owner/name.
        "repository" => pub repository: String,
        /// GitHub repository database identifier.
        "repositoryId" => pub repository_id: String,
        /// Agent Finder resource identifier.
        "resourceId" => pub resource_id: String,
        /// Pinned Git commit revision.
        "revision" => pub revision: String,
        /// Root path within the pinned repository.
        "root" => pub root: String,
    }

    /// A user-facing personal Skill installation location without absolute host paths.
    pub struct SkillInstallationLocation {
        /// Diagnostics-only absolute host path. Hosts must not display it by default.
        "diagnosticsAbsolutePath" if is_none => pub diagnostics_absolute_path: Option<String>,
        /// Safe display label, for example ~/.copilot/skills/run-checks.
        "displayLabel" => pub display_label: String,
        /// Path relative to the Copilot home.
        "relativePath" => pub relative_path: String,
        /// Installation scope. Agent Finder Skills are installed in the user's personal Copilot home.
        "scope" => pub scope: SkillInstallationScope,
    }

    /// Durable verified Skill ownership summary.
    pub struct SkillInstallationSummary {
        /// Catalogue identity retained at install time.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Persisted enablement requested for this installation.
        "configuredEnabled" => pub configured_enabled: bool,
        /// Exact durable installation receipt identity.
        "installationId" => pub installation_id: String,
        /// ISO 8601 wall-clock installation time.
        "installedAt" => pub installed_at: String,
        /// Skill invocation name.
        "name" => pub name: String,
        /// Operation that installed this Skill.
        "operationId" => pub operation_id: String,
        /// Ownership state observed from files and receipts.
        "ownershipState" => pub ownership_state: SkillInstallationOwnershipState,
        /// Bound-session load observation.
        "sessionState" => pub session_state: SkillInstallationSessionState,
        /// Exact retained verified source identity.
        "source" => pub source: SkillInstallationSource,
        /// User-facing installation location without an absolute host path.
        "target" => pub target: SkillInstallationLocation,
    }

    /// One reviewed plugin file.
    pub struct PluginInstallationFileReview {
        /// SHA-256 digest of the exact file bytes.
        "digest" => pub digest: String,
        /// Whether the file is installed with executable permissions.
        "executable" => pub executable: bool,
        /// Declared media type for the file.
        "mediaType" => pub media_type: String,
        /// Relative file path within the plugin root.
        "path" => pub path: String,
        /// Exact reviewed file size in bytes.
        "sizeBytes" => pub size_bytes: i64,
    }

    /// One MCP server a reviewed plugin declares.
    pub struct PluginInstallationMcpServerReview {
        /// Host of a remote server's URL.
        "host" if is_none => pub host: Option<String>,
        /// Server name as the plugin declares it.
        "name" => pub name: String,
        /// `remote` for an HTTP or SSE server, `local` for a command the plugin runs.
        "transport" => pub transport: PluginInstallationMcpTransport,
    }

    /// Source identity retained from Agent Finder and the pinned GitHub descriptor.
    pub struct PluginInstallationSource {
        /// Digest of the descriptor's bundle manifest.
        "bundleDigest" => pub bundle_digest: String,
        /// Agent Finder materialisation revision identifier.
        "catalogRevisionId" => pub catalog_revision_id: String,
        /// Digest of the canonical materialisation descriptor.
        "descriptorDigest" => pub descriptor_digest: String,
        /// Repository full name, for example owner/name.
        "repository" => pub repository: String,
        /// GitHub repository database identifier.
        "repositoryId" => pub repository_id: String,
        /// Agent Finder resource identifier.
        "resourceId" => pub resource_id: String,
        /// Pinned Git commit revision.
        "revision" => pub revision: String,
        /// Plugin root within the pinned repository. Empty for the repository root.
        "root" => pub root: String,
    }

    /// Where a plugin is installed, without an absolute host path.
    pub struct PluginInstallationLocation {
        /// Safe display label, for example ~/.copilot/installed-plugins/_direct/owner--repo--plugins-work-hub.
        "displayLabel" => pub display_label: String,
        /// Path relative to the Copilot home, under installed-plugins/_direct like any direct plugin install.
        "relativePath" => pub relative_path: String,
    }

    /// A computed Agent Plugin install plan. Nothing has been applied.
    pub struct PluginInstallPlan {
        /// Original wall-clock expiry as an ISO 8601 timestamp.
        "expiresAt" => pub expires_at: String,
        /// Original operation identifier returned before confirmation.
        "operationId" => pub operation_id: String,
        /// One-use plan handle, bound to the original authority.
        "planHandle" => pub plan_handle: String,
        /// Safe review to present before applying the plan.
        "review" => pub review: PluginInstallPlanReview,
    }

    /// The configuration-change alternative for the transportChoices entry at the same index. Only the selected alternative is applied; entries are not cumulative. The payload stays behind the runtime boundary.
    pub struct McpPlanConfigurationChange {
        /// Names of the configuration fields the change would set, without their values.
        "changedFields" => pub changed_fields: Vec<String>,
        /// Configuration key the change applies to.
        "configKey" => pub config_key: String,
        /// Whether the change would create a new entry or modify an existing one.
        "operation" => pub operation: McpPlanConfigurationOperation,
        /// Scope the change would be written to.
        "scope" => pub scope: McpPlanScope,
        /// Secret placeholders the written configuration would reference. The constrained placeholder type cannot carry a literal secret value.
        "secretReferences" => pub secret_references: Vec<String>,
    }

    /// Normalised identity of the MCP server a plan targets, independent of how the card spelled it.
    pub struct McpPlanResourceIdentity {
        /// Canonical, normalised name of the server, for example `io.github.owner/server`.
        "canonicalName" => pub canonical_name: String,
        /// Registry identifier of the server, when it came from a registry.
        "registryId" if is_none => pub registry_id: Option<String>,
        /// Local configuration key the server would be recorded under.
        "serverName" => pub server_name: String,
        /// Version advertised by the card, when it declares one.
        "version" if is_none => pub version: Option<String>,
    }

    /// Outcome of evaluating the planned server against registry and enterprise policy. Evaluation is read-only.
    pub struct McpPlanPolicyResult {
        /// What policy decided for this server.
        "decision" => pub decision: McpPlanPolicyDecision,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "reason" if is_none => pub reason: Option<String>,
        /// Which authority produced the decision.
        "source" => pub source: McpPlanPolicySource,
    }

    /// Provenance of the exact validated JSON MCP card content bound privately to a completed plan and its opaque handle.
    pub struct McpPlanProvenance {
        /// Authority associated with the validated card, without path, query, or credentials. Inert untrusted data.
        "authority" => pub authority: String,
        /// Semantic digest of the exact validated JSON content bound to the plan handle.
        "cardDigest" => pub card_digest: CardDigest,
        /// JSON MCP media type the validated card was interpreted as.
        "mediaType" => pub media_type: McpServerCardMediaType,
        /// ISO 8601 timestamp at which the runtime completed strict parsing and schema validation of the card content.
        "validatedAt" => pub validated_at: String,
    }

    /// Where a plan would be written.
    pub struct McpPlanTarget {
        /// Configuration key the server would be recorded under within that scope.
        "configKey" => pub config_key: String,
        /// Configuration scope the plan targets.
        "scope" => pub scope: McpPlanScope,
    }

    /// A secret a transport choice needs, referenced by placeholder. No secret value ever appears in a plan, and the placeholder resolves against the keychain only when a plan is applied.
    pub struct McpPlanSecretPlaceholder {
        /// Key the secret is supplied under. Inert untrusted data.
        "key" => pub key: String,
        /// The runtime-assigned `${secret:<id>}` placeholder written into configuration in place of the value.
        "placeholder" => pub placeholder: String,
        /// Human-readable label from the card. Inert untrusted text.
        "title" if is_none => pub title: Option<String>,
    }

    /// A normalised, inert description of what installing an MCP server would involve. Carries no raw card, no install specification, and no secret value.
    pub struct McpInstallPlan {
        /// Alternative configuration changes, with exactly one entry for each transportChoices entry in the same order. Only the entry for the subsequently selected transport applies; these are not cumulative writes. Payloads remain behind the runtime boundary.
        "configurationChanges" => pub configuration_changes: Vec<McpPlanConfigurationChange>,
        /// Normalised identity of the server the plan would install.
        "identity" => pub identity: McpPlanResourceIdentity,
        /// Opaque, runtime-instance scoped, TTL-bound, single-use handle for this plan. Rejected when stale, replayed, or presented to a different runtime instance. Never logged.
        "planHandle" => pub plan_handle: String,
        /// ISO 8601 timestamp after which the plan handle is stale and will be rejected. Abandoning a plan needs no call: an unused handle simply expires, so cancellation before commit is side-effect free.
        "planHandleExpiresAt" => pub plan_handle_expires_at: String,
        /// Outcome of evaluating the server against registry and enterprise policy.
        "policy" => pub policy: McpPlanPolicyResult,
        /// Origin and semantic digest of the exact validated JSON MCP card content bound to this plan.
        "provenance" => pub provenance: McpPlanProvenance,
        /// Identifier of the choice the runtime would pick by default. Omitted when there is no eligible transport, or when the runtime expresses no preference.
        "recommendedTransportChoiceId" if is_none => pub recommended_transport_choice_id: Option<String>,
        /// Whether applying this plan would require an MCP reload to take effect. Planning itself never reloads.
        "reloadRequired" => pub reload_required: bool,
        /// True only when every eligible transport choice needs additional values or secrets. False means at least one choice needs no additional configuration, not that every choice is ready. A later apply operation must validate the selected choice's own inputs, secrets and policy after explicit confirmation.
        "requiresInteractiveConfiguration" => pub requires_interactive_configuration: bool,
        /// Configuration scope and key the plan would write to.
        "target" => pub target: McpPlanTarget,
        /// Every eligible transport, so a host can present an explicit choice. A completed plan always has at least one; when none is eligible, planning returns `CatalogUnavailableTransportError` instead.
        "transportChoices" => pub transport_choices: Vec<McpPlanTransportChoice>,
    }

    /// Retrieval was refused by the runtime's hardened fetch boundary before any request left the process, or before a redirect was followed.
    pub struct CatalogUnsafeRetrievalError {
        /// Discriminator: retrieval was refused as unsafe
        "kind" => pub kind: CatalogUnsafeRetrievalErrorKind,
        /// Human-readable explanation, safe to surface. Never contains the refused URL, nor a query, handle, or secret.
        "message" => pub message: String,
        /// Which control refused the retrieval, low cardinality so it can be aggregated without carrying a URL.
        "reason" => pub reason: CatalogUnsafeRetrievalReason,
    }

    /// The operation is not available on this runtime. Distinct from a network failure: nothing was attempted.
    pub struct CatalogUnavailableError {
        /// Discriminator: the operation is not available
        "kind" => pub kind: CatalogUnavailableErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Why the operation is unavailable.
        "reason" => pub reason: CatalogUnavailableReason,
    }

    /// Authority-reported navigation metadata, returned only to callers requiring catalog-search-pagination and only when a supported token is present. Tokenless first-page and continuation responses omit this object; no counts are inferred from candidates. The opaque token may be retained for previous or numbered navigation even when hasNextPage is false.
    pub struct CatalogSearchPagination {
        /// One-based page returned by the authority.
        "currentPage" => pub current_page: i32,
        /// Whether the authority token advertises a valid next target within the navigation window. Not inferred from token presence, truncated, or currentPage being less than pageCount.
        "hasNextPage" => pub has_next_page: bool,
        /// Navigation window ceiling ceil(1000 / pageSize), not the number of existing pages. Legal targets must not exceed this ceiling or the token's signed pageCount.
        "maxPage" => pub max_page: i32,
        /// Backend-reported page count, which may exceed maxPage. Present pagination metadata always describes a multi-page result; zero- and single-page responses omit pagination. Navigation targets must also be within the signed pageCount carried by the supplied token.
        "pageCount" => pub page_count: i64,
        /// Page size bound to the search, equal to the effective request limit.
        "pageSize" => pub page_size: i32,
        /// Opaque pagination token. Session-bound search returns an expiring runtime-owned reference retaining the exact private authority token, original search and authority. Legacy unbound search returns the authority token unchanged, without a runtime-created expiry. Only the runtime unwraps tokens or changes targetPage; SDK consumers must not decode, modify or log them.
        "token" => pub token: String,
        /// Backend-reported count for this response, not the number of returned candidates. Its relationship to the full query result set is unknown.
        "totalCount" => pub total_count: i64,
        /// The relationship of totalCount to the complete query result set is unknown; neither exactness nor a lower-bound guarantee is implied.
        "totalCountRelation" => pub total_count_relation: CatalogSearchTotalCountRelation,
    }

    /// Repository context for the remote session.
    pub struct RemoteSessionRepository {
        /// Optional branch associated with the remote session.
        "branch" if is_none => pub branch: Option<String>,
        /// Repository name.
        "name" => pub name: String,
        /// Repository owner or organization login.
        "owner" => pub owner: String,
    }

    /// Pre-resolved working-directory context for session startup.
    pub struct SessionContext {
        /// Active git branch
        "branch" if is_none => pub branch: Option<String>,
        /// Most recent working directory for this session
        "cwd" => pub cwd: String,
        /// Git repository root, if the cwd was inside a git repo
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Repository host type
        "hostType" if is_none => pub host_type: Option<SessionContextHostType>,
        /// Repository slug in `owner/name` form, when known
        "repository" if is_none => pub repository: Option<String>,
    }

    /// GitHub repository the remote session belongs to.
    pub struct RemoteSessionMetadataRepository {
        /// Branch associated with the remote session.
        "branch" => pub branch: String,
        /// Repository name.
        "name" => pub name: String,
        /// Repository owner.
        "owner" => pub owner: String,
    }

    /// Remote session metadata for the session to hand off (typically obtained from `sessions.list` with `source: "remote"`).
    pub struct RemoteSessionMetadataValue {
        /// Most recent working directory context.
        "context" if is_none => pub context: Option<SessionContext>,
        /// Host-supplied human description of what the session is doing right now ("running tests", "waiting for approval"). Optional in the protocol and absent on hosts that do not publish it, so never rely on it -- it enriches `hostStatus`, it does not replace it.
        "hostActivity" if is_none => pub host_activity: Option<String>,
        /// Live status as the owning host reports it in its session listing, so a row for a session running elsewhere can show that it is running. Absent for hosts that publish no such status (the cloud task managers), which read as idle.
        "hostStatus" if is_none => pub host_status: Option<RemoteSessionHostStatus>,
        /// Always true for remote sessions.
        "isRemote" => pub is_remote: bool,
        /// Last-modified time as an ISO 8601 timestamp.
        "modifiedTime" => pub modified_time: String,
        /// Optional human-friendly name set via /rename.
        "name" if is_none => pub name: Option<String>,
        /// Pull request number associated with the session.
        "pullRequestNumber" if is_none => pub pull_request_number: Option<i64>,
        /// Backing remote session IDs (most recent first).
        "remoteSessionIds" => pub remote_session_ids: Vec<String>,
        /// GitHub repository the remote session belongs to.
        "repository" => pub repository: RemoteSessionMetadataRepository,
        /// Original remote resource identifier (task ID or PR node ID).
        "resourceId" if is_none => pub resource_id: Option<String>,
        /// Stable session identifier.
        "sessionId" => pub session_id: SessionId,
        /// Deadline (ISO 8601) at which a CLI remote session becomes stale without further heartbeats.
        "staleAt" if is_none => pub stale_at: Option<String>,
        /// Session creation time as an ISO 8601 timestamp.
        "startTime" => pub start_time: String,
        /// Server-side task state returned by GitHub.
        "state" if is_none => pub state: Option<String>,
        /// Short summary of the session, when one has been derived.
        "summary" if is_none => pub summary: Option<String>,
        /// Whether the remote task originated from CCA or CLI `--remote`.
        "taskType" if is_none => pub task_type: Option<RemoteSessionMetadataTaskType>,
    }

    /// A literal choice the command input accepts, with a human-facing description
    pub struct SlashCommandInputChoice {
        /// Human-readable description shown alongside the choice
        "description" => pub description: String,
        /// The literal choice value (e.g. 'on', 'off', 'show')
        "name" => pub name: String,
    }

    /// Optional unstructured input hint
    pub struct SlashCommandInput {
        /// Optional literal choices the input accepts, each with a human-facing description; clients may render these as selectable options
        "choices" if is_none => pub choices: Option<Vec<SlashCommandInputChoice>>,
        /// Optional completion hint for the input (e.g. 'directory' for filesystem path completion)
        "completion" if is_none => pub completion: Option<SlashCommandInputCompletion>,
        /// Hint to display when command input has not been provided
        "hint" => pub hint: String,
        /// When true, clients should pass the full text after the command name as a single argument rather than splitting on whitespace
        "preserveMultilineInput" if is_none => pub preserve_multiline_input: Option<bool>,
        /// When true, the command requires non-empty input; clients should render the input hint as required
        "required" if is_none => pub required: Option<bool>,
    }

    /// Slash-command metadata with name, aliases, description, kind, input hint, execution allowance, and schedulability.
    pub struct SlashCommandInfo {
        /// Canonical aliases without leading slashes
        "aliases" if is_none => pub aliases: Option<Vec<String>>,
        /// Whether the command may run while an agent turn is active
        "allowDuringAgentExecution" => pub allow_during_agent_execution: bool,
        /// Human-readable command description
        "description" => pub description: String,
        /// Whether the command is experimental
        "experimental" if is_none => pub experimental: Option<bool>,
        /// Optional unstructured input hint
        "input" if is_none => pub input: Option<SlashCommandInput>,
        /// Coarse command category for grouping and behavior: runtime built-in, skill-backed command, or SDK/client-owned command
        "kind" => pub kind: SlashCommandKind,
        /// Canonical command name without a leading slash
        "name" => pub name: String,
        /// Whether the command may be the target of `/every` / `/after` schedules. Resolution happens at every tick, so only set this when the command is safe to re-invoke and produces an agent prompt.
        "schedulable" if is_none => pub schedulable: Option<bool>,
    }

    /// A single host-driven completion. Accepting an item replaces `[rangeStart, rangeEnd)` (UTF-16 code units) in the composer with `insertText`; when the range is absent, the active token around the cursor is replaced.
    pub struct SessionCompletionItem {
        /// Text spliced into the composer when the item is accepted.
        "insertText" => pub insert_text: String,
        /// Render-kind hint for the picker row (e.g. `"document"`, `"directory"`), derived from the host's display kind.
        "kind" if is_none => pub kind: Option<String>,
        /// Primary display label for the picker row. Falls back to `insertText` when absent.
        "label" if is_none => pub label: Option<String>,
        /// End (exclusive) of the replacement range in `text`, in UTF-16 code units.
        "rangeEnd" if is_none => pub range_end: Option<i64>,
        /// Start of the replacement range in `text`, in UTF-16 code units.
        "rangeStart" if is_none => pub range_start: Option<i64>,
    }

    /// Repository associated with the connected remote session.
    pub struct ConnectedRemoteSessionMetadataRepository {
        /// Branch associated with the remote session.
        "branch" => pub branch: String,
        /// Repository name.
        "name" => pub name: String,
        /// Repository owner or organization login.
        "owner" => pub owner: String,
    }

    /// Metadata for a connected remote session.
    pub struct ConnectedRemoteSessionMetadata {
        /// Neutral SDK discriminator for the connected remote session kind.
        "kind" => pub kind: ConnectedRemoteSessionMetadataKind,
        /// Last session update time as an ISO 8601 string.
        "modifiedTime" => pub modified_time: String,
        /// Optional friendly session name.
        "name" if is_none => pub name: Option<String>,
        /// Pull request number associated with the session.
        "pullRequestNumber" if is_none => pub pull_request_number: Option<i64>,
        /// Repository associated with the connected remote session.
        "repository" => pub repository: ConnectedRemoteSessionMetadataRepository,
        /// Original remote resource identifier.
        "resourceId" if is_none => pub resource_id: Option<String>,
        /// SDK session ID for the connected remote session.
        "sessionId" => pub session_id: SessionId,
        /// Remote session staleness deadline as an ISO 8601 string.
        "staleAt" if is_none => pub stale_at: Option<String>,
        /// Session start time as an ISO 8601 string.
        "startTime" => pub start_time: String,
        /// Remote session state returned by the backing service.
        "state" if is_none => pub state: Option<String>,
        /// Optional session summary.
        "summary" if is_none => pub summary: Option<String>,
    }

    /// Account-targeted authorization update required by the Connector service. The account ID is an opaque host routing identifier; no credential is included.
    pub struct ConnectorAuthorizationRequirement {
        /// Exact opaque account selection that made the Connector request.
        "accountId" => pub account_id: String,
        /// Stable OAuth scope the selected account must grant.
        "scope" => pub scope: ConnectorAuthorizationScope,
    }

    /// Credential-free Connector catalog entry.
    pub struct ConnectorCatalogEntry {
        /// Untrusted service description, when present.
        "description" if is_none => pub description: Option<String>,
        /// Untrusted display label from the service.
        "displayName" => pub display_name: String,
        /// Provider documentation HTTPS URL without userinfo, query, or fragment.
        "documentation" if is_none => pub documentation: Option<String>,
        /// Display-only canonical upstream MCP HTTPS endpoints without userinfo, query, or fragment; connections still use the GitHub proxy.
        "endpoints" if is_none => pub endpoints: Option<ConnectorEndpoints>,
        /// Optional catalog logo.
        "logo" if is_none => pub logo: Option<String>,
        /// Canonical Connector name used by lifecycle methods.
        "name" => pub name: String,
        /// Optional catalog release tag.
        "releaseTag" if is_none => pub release_tag: Option<String>,
        /// Opaque stable runtime IDs currently projected into the session for this Connector.
        "runtimeServerIds" => pub runtime_server_ids: Vec<String>,
        /// Current authoritative service connection state.
        "status" => pub status: ConnectorCatalogStatus,
        /// Optional catalog tier.
        "tier" if is_none => pub tier: Option<String>,
    }

    /// Validated Connector catalog snapshot cached by the session.
    pub struct ConnectorCatalogResult {
        /// Validated catalog entries in service order.
        "connectors" => pub connectors: Vec<ConnectorCatalogEntry>,
        /// Unix epoch milliseconds when this snapshot was accepted.
        "refreshedAtMs" => pub refreshed_at_ms: i64,
        /// Monotonically increasing session-local catalog revision.
        "revision" => pub revision: i64,
    }

    /// Account-targeted requirement to choose which account pays for Copilot before Connectors can be used. Only a settings change satisfies it: signing in again, changing credentials or reconnecting a Connector cannot. Connectors stay unavailable until the payer is chosen and Connectors are refreshed.
    pub struct ConnectorPayerSelectionRequirement {
        /// Exact opaque account selection that made the Connector request.
        "accountId" => pub account_id: String,
        /// Validated HTTPS GitHub settings URL where the user chooses the paying account, when the service supplied one. Hosts must not construct one when absent.
        "settingsUrl" if is_none => pub settings_url: Option<String>,
    }

    /// Live status of one session-owned MCP projection.
    pub struct ConnectorRuntimeStatus {
        /// Canonical Connector name that owns this server.
        "connectorName" => pub connector_name: String,
        /// Opaque runtime server ID.
        "runtimeServerId" => pub runtime_server_id: String,
        /// Current live MCP host status.
        "status" => pub status: ConnectorMcpStatus,
    }

    /// Service-identified Copilot license owner requiring SSO. An ID alone does not identify a browser authorization URL.
    pub struct ConnectorSsoOwner {
        /// GitHub database ID of the Copilot license owner.
        "id" => pub id: i64,
        /// Owner login or slug, when supplied by the service; never inferred from organization membership.
        "login" if is_none => pub login: Option<String>,
        /// Whether the Copilot license owner is an organization or an enterprise.
        "type" => pub r#type: ConnectorSsoOwnerType,
    }

    /// Account-targeted single sign-on (SSO) authorization required by the Connector service. The selected credential is valid but not authorized for the SSO enforced by the organization or enterprise that provides Copilot access; reconnecting a Connector cannot satisfy it. Connectors stay unavailable until the credential is authorized for SSO and Connectors are refreshed.
    pub struct ConnectorSsoRequirement {
        /// Exact opaque account selection that made the Connector request.
        "accountId" => pub account_id: String,
        /// Organization or enterprise providing Copilot, only when identified by the service.
        "owner" if is_none => pub owner: Option<ConnectorSsoOwner>,
        /// Recovery required for the selected credential; individual Connector consent cannot satisfy it.
        "recovery" => pub recovery: ConnectorSsoRecovery,
        /// Validated HTTPS GitHub URL where the user can authorize the credential for SSO, when the service supplied one.
        "ssoUrl" if is_none => pub sso_url: Option<String>,
    }

    /// Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included.
    pub struct ConnectorStatus {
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

    /// Session account selection.
    pub struct ConnectorSessionAccount {
        /// Opaque session-scoped account selection ID.
        "accountId" => pub account_id: String,
        /// Credential-free identity metadata.
        "authInfo" => pub auth_info: AuthIdentityMetadata,
    }

    /// Content-exclusion decision for one requested path.
    pub struct ContentExclusionPathCheck {
        /// Whether the session's complete content-exclusion policy excludes the path.
        "excluded" => pub excluded: bool,
        /// The path supplied by the caller.
        "path" => pub path: String,
    }

    /// A single large message currently in context.
    pub struct ContextHeaviestMessage {
        /// Stable identifier for this message within the snapshot.
        "id" => pub id: String,
        /// Human-readable source label, e.g. `tool: bash` or `skill: tmux`. Presentation-only.
        "label" => pub label: String,
        /// Role of the chat message (`user`, `assistant`, or `tool`).
        "role" => pub role: String,
        /// Token count currently in context for this individual message.
        "tokens" => pub tokens: i64,
    }

    /// The session's authoritative model snapshot. Auto preference fields are configuration for the virtual `auto` model and do not change the selected model identifier. The context tier is restored from the session journal on resume.
    pub struct CurrentModel {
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

    /// A file included in the session debug bundle.
    pub struct DebugCollectLogsCollectedEntry {
        /// Relative path of the file in the staged bundle/archive.
        "bundlePath" => pub bundle_path: String,
        /// Redacted output size in bytes.
        "sizeBytes" => pub size_bytes: i64,
        /// Source category for this entry.
        "source" => pub source: DebugCollectLogsSource,
    }

    /// An optional debug bundle entry that could not be included.
    pub struct DebugCollectLogsSkippedEntry {
        /// Relative path requested for this bundle entry.
        "bundlePath" => pub bundle_path: String,
        /// Server-local source path that could not be read.
        "path" if is_none => pub path: Option<String>,
        /// Reason the entry was skipped.
        "reason" => pub reason: String,
    }

    /// MCP-specific detail for a source-discriminated diagnostic entry.
    pub struct McpDiagnosticDetails {
        /// Fresh identifier for the MCP connection attempt, including failed starts.
        "connectionId" => pub connection_id: String,
        /// Serialized diagnostic detail. Protocol and HTTP records use JSON when detail is present.
        "data" if is_none => pub data: Option<String>,
        /// Protocol-frame direction when kind is protocol.
        "direction" if is_none => pub direction: Option<McpDiagnosticDirection>,
        /// Diagnostic record category.
        "kind" => pub kind: McpDiagnosticKind,
        /// Configured MCP server name.
        "serverName" => pub server_name: String,
    }

    /// MCP diagnostic source configuration.
    pub struct McpDiagnosticSourceConfiguration {
        /// Threshold to apply to MCP diagnostic producers in this session.
        "level" => pub level: DiagnosticLogLevel,
    }

    /// Typed diagnostic source configuration. At least one source is required by diagnostics configuration methods.
    pub struct DiagnosticSourcesConfiguration {
        /// MCP diagnostic capture threshold. Omit to leave the current threshold unchanged.
        "mcp" if is_none => pub mcp: Option<McpDiagnosticSourceConfiguration>,
    }

    /// Canvas declared by a discovered extension's manifest, in the session canvas catalog shape without the owning extension fields.
    pub struct DiscoveredExtensionCanvas {
        /// Actions the agent or host may invoke on an open instance
        "actions" if is_none => pub actions: Option<Vec<CanvasAction>>,
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Short, single-sentence description shown to the agent in canvas catalogs.
        "description" => pub description: String,
        /// Human-readable canvas name
        "displayName" => pub display_name: String,
        /// Absolute host-local PNG path for the canvas icon, when declared
        "icon" if is_none => pub icon: Option<String>,
        /// JSON Schema for canvas open input
        "inputSchema" if is_none => pub input_schema: Option<serde_json::Value>,
    }

    /// Installed plugin that contributes a discovered extension.
    pub struct DiscoveredExtensionPlugin {
        /// Opaque identity of the owning plugin. Matches plugins.list().plugins[].id on the same runtime host. Compare the complete value without parsing it. May be absent on older runtimes.
        "id" if is_none => pub id: Option<String>,
        /// Installed plugin name
        "name" => pub name: String,
    }

    /// Discovered extension metadata and persistent enablement state.
    pub struct DiscoveredExtension {
        /// Canvases claimed by the extension's valid extension.json manifest, read without starting the extension. Absent when the extension has no manifest or its manifest is invalid, so a session must start it to learn its canvases. Empty when a valid manifest declares no canvases. Reported regardless of enabled. Once the extension runs, session.canvas.list is authoritative.
        "declaredCanvases" if is_none => pub declared_canvases: Option<Vec<DiscoveredExtensionCanvas>>,
        /// Whether this extension's persistent per-ID preference is enabled
        "enabled" => pub enabled: bool,
        /// Source-qualified ID accepted by both server and session extension enablement methods
        "id" => pub id: String,
        /// Human-readable extension name
        "name" => pub name: String,
        /// Absolute path to the extension entry module, suitable for revealing it in a file manager
        "path" => pub path: String,
        /// Containing plugin metadata for plugin-contributed extensions
        "plugin" if is_none => pub plugin: Option<DiscoveredExtensionPlugin>,
        /// Discovery source
        "source" => pub source: DiscoveredExtensionSource,
    }

    /// Vision-specific limits
    pub struct ModelCapabilitiesLimitsVision {
        /// Maximum image size in bytes
        "max_prompt_image_size" => pub max_prompt_image_size: i64,
        /// Maximum number of images per prompt
        "max_prompt_images" => pub max_prompt_images: i64,
        /// MIME types the model accepts
        "supported_media_types" => pub supported_media_types: Vec<String>,
    }

    /// Token limits for prompts, outputs, and context window
    pub struct ModelCapabilitiesLimits {
        /// Maximum total context window size in tokens
        "max_context_window_tokens" if is_none => pub max_context_window_tokens: Option<i64>,
        /// Maximum number of output/completion tokens
        "max_output_tokens" if is_none => pub max_output_tokens: Option<i64>,
        /// Maximum number of prompt/input tokens
        "max_prompt_tokens" if is_none => pub max_prompt_tokens: Option<i64>,
        /// Vision-specific limits
        "vision" if is_none => pub vision: Option<ModelCapabilitiesLimitsVision>,
    }

    /// Feature flags indicating what the model supports
    pub struct ModelCapabilitiesSupports {
        /// Resolved Anthropic adaptive-thinking capability — unsupported / optional / required / adaptive_only. 'required' models reject thinking.type='enabled' with HTTP 400 but still accept 'disabled' (e.g. opus-4.7/4.8/5, sonnet-5); 'adaptive_only' models accept nothing but 'adaptive' (e.g. fable, mythos).
        "adaptive_thinking" if is_none => pub adaptive_thinking: Option<AdaptiveThinkingSupport>,
        /// Whether this model supports reasoning effort configuration
        "reasoningEffort" if is_none => pub reasoning_effort: Option<bool>,
        /// Whether the model supports provider-native thinking. Independent of configurable reasoning effort; omission means unknown.
        "thinking" if is_none => pub thinking: Option<bool>,
        /// Whether this model supports canonical tool calling
        "toolCalls" if is_none => pub tool_calls: Option<bool>,
        /// Whether this model supports vision/image input
        "vision" if is_none => pub vision: Option<bool>,
    }

    /// Model capabilities and limits
    pub struct ModelCapabilities {
        /// Token limits for prompts, outputs, and context window
        "limits" if is_none => pub limits: Option<ModelCapabilitiesLimits>,
        /// Feature flags indicating what the model supports
        "supports" if is_none => pub supports: Option<ModelCapabilitiesSupports>,
    }

    /// Provider-reported model artifact metadata.
    pub struct ModelArtifactDetails {
        /// Provider-reported model architecture.
        "architecture" if is_none => pub architecture: Option<String>,
        /// Provider-reported model families.
        "families" if is_none => pub families: Option<Vec<String>>,
        /// Primary model family.
        "family" if is_none => pub family: Option<String>,
        /// Artifact format, such as `gguf`.
        "format" if is_none => pub format: Option<String>,
        /// Provider-reported parameter count label.
        "parameterSize" if is_none => pub parameter_size: Option<String>,
        /// Provider-reported quantization label.
        "quantization" if is_none => pub quantization: Option<String>,
        /// Provider-reported tokenizer.
        "tokenizer" if is_none => pub tokenizer: Option<String>,
    }

    /// Attribution for the adapter that produced a provider row.
    pub struct ModelProviderProvenance {
        /// Stable opaque adapter identity from the effective catalog. Treat this as a whole identifier, not a parseable owner or kind.
        "adapterId" => pub adapter_id: String,
        /// Human-readable contributor name, not the adapter display name.
        "ownerDisplayName" if is_none => pub owner_display_name: Option<String>,
        /// Stable contributor identifier when the adapter has an owner outside the runtime. Independent of the contribution mechanism and not a routing key.
        "ownerId" if is_none => pub owner_id: Option<String>,
        /// Descriptive provider family that produced this row; not a routing key.
        "providerKind" => pub provider_kind: String,
        /// Kind of component that supplied the adapter.
        "source" => pub source: ModelProviderProvenanceSource,
    }

    /// A non-fatal provider observation warning.
    pub struct ModelProviderWarning {
        /// Machine-readable warning code.
        "code" => pub code: String,
        /// Human-readable warning message.
        "message" => pub message: String,
    }

    /// A model offered for agent conversations. Missing capability metadata does not disqualify a candidate. Models known to be incompatible, such as embedding-only models, are excluded by the adapter.
    pub struct DiscoveredModel {
        /// Provider-reported model capabilities. Omitted capability fields are unknown; explicit false values are preserved.
        "capabilities" => pub capabilities: ModelCapabilities,
        /// Provider-reported model artifact details.
        "details" => pub details: ModelArtifactDetails,
        /// Provider-reported artifact digest.
        "digest" if is_none => pub digest: Option<String>,
        /// Provider-native model identifier.
        "id" => pub id: String,
        /// Provider-reported last-modified timestamp.
        "modifiedAt" if is_none => pub modified_at: Option<String>,
        /// Provider-reported display name.
        "name" if is_none => pub name: Option<String>,
        /// Attribution for the adapter that produced this model row.
        "provenance" => pub provenance: ModelProviderProvenance,
        /// Provider-reported artifact size in bytes.
        "sizeBytes" if is_none => pub size_bytes: Option<i64>,
        /// Non-fatal warnings encountered while enriching this model.
        "warnings" => pub warnings: Vec<ModelProviderWarning>,
    }

    /// Typed provider-operation outcome. Use the code for control flow and the optional message for display.
    pub struct ModelProviderOperationOutcome {
        /// Machine-readable operation outcome.
        "code" => pub code: ModelProviderOperationOutcomeCode,
        /// Human-readable detail for non-success outcomes.
        "message" if is_none => pub message: Option<String>,
    }

    /// An executable extension entry with runtime-verified plugin provenance.
    pub struct EligiblePluginExtensionEntry {
        /// Runtime-discovered extension identifier.
        "id" => pub id: String,
        /// Absolute executable module path discovered under an eligible plugin root.
        "modulePath" => pub module_path: String,
    }

    /// Discovered extension metadata, including source-qualified ID, name, discovery source, status, and optional process ID.
    pub struct Extension {
        /// Source-qualified ID (e.g., 'project:my-ext', 'user:auth-helper', 'plugin:my-plugin:my-ext')
        "id" => pub id: String,
        /// Extension name (directory name)
        "name" => pub name: String,
        /// Process ID if the extension is running
        "pid" if is_none => pub pid: Option<i64>,
        /// Extension provenance: project, user, plugin, session, or explicit.
        "source" => pub source: ExtensionSource,
        /// Current status: running, dormant, disabled, failed, or starting
        "status" => pub status: ExtensionStatus,
    }

    /// Retained outcome of the original host's extension reconciliation.
    pub(crate) struct ExtensionsHostReconciliation {
        /// Shared configuration revision within this runtime host.
        "configurationRevision" => pub configuration_revision: i64,
        /// Current host preference.
        #[doc(hidden)]
        "mode" => pub(crate) mode: ExtensionHostMode,
        /// Admission or completion remains pending.
        "pending" => pub pending: bool,
        /// Running count after completion or adoption. Absent before any outcome.
        "runningCount" if is_none => pub running_count: Option<i64>,
    }

    /// Binary result returned by a tool for the model
    pub struct ExternalToolTextResultForLlmBinaryResultsForLlm {
        /// Base64-encoded binary data
        "data" => pub data: String,
        /// Human-readable description of the binary data
        "description" if is_none => pub description: Option<String>,
        /// Optional metadata from the producing tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// MIME type of the binary data
        "mimeType" => pub mime_type: String,
        /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
        "type" => pub r#type: ExternalToolTextResultForLlmBinaryResultsForLlmType,
    }

    /// An explicit replacement or clear of the current assignments.
    pub struct FeatureFlagAssignmentsUpdate {
        /// The original assignment response; null clears delivered assignments.
        "response" => pub response: Option<serde_json::Value>,
    }

    /// A patch to retained user settings, without a disk write.
    pub struct FeatureFlagConfigPatch {
        /// Top-level keys to remove after the merge.
        "undefinedKeys" => pub undefined_keys: Vec<String>,
        /// Settings keys to merge. Null has the original empty-patch semantics.
        "values" => pub values: serde_json::Value,
    }

    /// One persisted feature preference.
    pub struct FeatureFlagEnabledOverride {
        /// Null removes the preference and restores lower-precedence behavior.
        "enabled" => pub enabled: Option<bool>,
        /// A runtime-defined feature name. Unknown names fail.
        "name" => pub name: String,
    }

    /// A boolean experiment value with a static feature fallback.
    pub struct FeatureFlagExpOverrideQuery {
        /// Experiment key whose boolean value takes precedence.
        "expFlag" => pub exp_flag: String,
        /// Static feature name.
        "flag" => pub flag: String,
    }

    /// The runtime's interpretation of the reasoning-summary arm.
    pub struct FeatureFlagReasoningSummariesArm {
        /// Whether the hidden-summary hint is enabled.
        "hintEnabled" => pub hint_enabled: bool,
        /// Whether summaries are hidden by default.
        "offByDefault" => pub off_by_default: bool,
    }

    /// Current service state, without configuration documents or credentials.
    pub struct FeatureFlagServiceSnapshot {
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

    /// Existing persisted counts for a proposal.
    pub struct ForgeProposalSummary {
        /// Added files.
        "added_count" => pub added_count: i64,
        /// Deleted files.
        "deleted_count" => pub deleted_count: i64,
        /// Total changed files.
        "file_count" => pub file_count: i64,
        /// Modified files.
        "modified_count" => pub modified_count: i64,
        /// Renamed files.
        "renamed_count" => pub renamed_count: i64,
    }

    /// Canonical Forge proposal with the unchanged persisted field names.
    pub struct ForgeProposalRecord {
        /// Proposal branch.
        "branch_name" => pub branch_name: String,
        /// Creation time in ISO 8601 format.
        "created_at" => pub created_at: String,
        /// Existing failure classification.
        "failure_reason" if is_none => pub failure_reason: Option<String>,
        /// Content-addressed proposal identity.
        "fingerprint" if is_none => pub fingerprint: Option<String>,
        /// Working tree root in persisted path format.
        "git_root_path" => pub git_root_path: String,
        /// Proposal identifier assigned at generation admission.
        "id" => pub id: String,
        /// Ordered restoration metadata.
        "manifest" => pub manifest: Vec<ForgeProposalManifestEntry>,
        /// Repository name when known.
        "repo_name" if is_none => pub repo_name: Option<String>,
        /// Repository owner when known.
        "repo_owner" if is_none => pub repo_owner: Option<String>,
        /// Existing persisted proposal state.
        "status" => pub status: ForgeProposalStatus,
        /// File-change counts when generation produced them.
        "summary" if is_none => pub summary: Option<ForgeProposalSummary>,
        /// Replacement proposal identifier.
        "superseded_by" if is_none => pub superseded_by: Option<String>,
        /// Original generation trigger.
        "trigger_mode" => pub trigger_mode: ForgeProposalTriggerMode,
        /// Last transition time in ISO 8601 format.
        "updated_at" => pub updated_at: String,
    }

    /// Options for the built-in GitHub MCP server.
    pub(crate) struct GitHubMcpOptions {
        /// Additional tools to expose.
        "additionalTools" if is_none => pub additional_tools: Option<Vec<String>>,
        /// Additional toolsets to expose.
        "additionalToolsets" if is_none => pub additional_toolsets: Option<Vec<String>>,
        /// Integration attribution for requests.
        "copilotIntegrationId" if is_none => pub copilot_integration_id: Option<String>,
        /// Disable deferred form loading.
        "disableFormDeferral" if is_none => pub disable_form_deferral: Option<bool>,
        /// Expose all supported tools.
        "enableAllTools" if is_none => pub enable_all_tools: Option<bool>,
        /// Enable FIDES tools.
        "enableFidesIfc" if is_none => pub enable_fides_ifc: Option<bool>,
        /// Enable insiders mode.
        "enableInsidersMode" if is_none => pub enable_insiders_mode: Option<bool>,
        /// Enable MCP app responses.
        "enableMcpApps" if is_none => pub enable_mcp_apps: Option<bool>,
        /// Exclude tools that the host's gh CLI can replace.
        "excludeGhReplaceableTools" if is_none => pub exclude_gh_replaceable_tools: Option<bool>,
    }

    /// Installed plugin record from global state, with marketplace, version, install time, enabled state, cache path, and source.
    pub struct InstalledPlugin {
        /// Path where the plugin is cached locally
        "cache_path" if is_none => pub cache_path: Option<String>,
        /// Whether the plugin is currently enabled
        "enabled" => pub enabled: bool,
        /// Installation timestamp
        "installed_at" => pub installed_at: String,
        /// Absolute path of the marketplace directory a live plugin was resolved from. Present only on live, never-persisted records — those synthesized at session start for a directory/local marketplace, whose cache_path points at the real plugin directory on disk rather than a copy under the installed-plugins cache. Its presence is what marks a record as live, and no record carrying it is ever written to the persisted installedPlugins key.
        "installed_from" if is_none => pub installed_from: Option<String>,
        /// Installation-time marketplace or direct source, independent of mutable marketplace aliases. Local paths are absolute. Absent for older installs; reinstall to record provenance.
        "installed_source" if is_none => pub installed_source: Option<serde_json::Value>,
        /// Marketplace the plugin came from (empty string for direct repo installs)
        "marketplace" => pub marketplace: String,
        /// Plugin name
        "name" => pub name: String,
        /// Source for direct repo installs (when marketplace is empty)
        "source" if is_none => pub source: Option<serde_json::Value>,
        /// Per-plugin source fingerprint (a SHA-256 hash of the plugin's catalog source spec plus its resolved source subtree — NOT a Git commit SHA) captured at marketplace install/update time. Auto-update compares it against the freshly recomputed fingerprint to detect a content change that does not bump the version. Absent for pre-existing installs and for direct (non-marketplace) installs.
        "source_sha" if is_none => pub source_sha: Option<String>,
        /// Version installed (if available)
        "version" if is_none => pub version: Option<String>,
    }

    /// Post-compaction context window usage breakdown
    pub struct HistoryCompactContextWindow {
        /// Token count from non-system messages (user, assistant, tool)
        "conversationTokens" if is_none => pub conversation_tokens: Option<i64>,
        /// Current total tokens in the context window (system + conversation + tool definitions)
        "currentTokens" => pub current_tokens: i64,
        /// Current number of messages in the conversation
        "messagesLength" => pub messages_length: i64,
        /// Token count from system message(s)
        "systemTokens" if is_none => pub system_tokens: Option<i64>,
        /// Maximum token count for the model's context window
        "tokenLimit" => pub token_limit: i64,
        /// Token count from tool definitions
        "toolDefinitionsTokens" if is_none => pub tool_definitions_tokens: Option<i64>,
    }

    /// An assistant message from an external conversation.
    pub struct HistoryImportAssistantMessage {
        /// Original assistant message text.
        "content" => pub content: String,
        /// Identifier of this message.
        "messageId" => pub message_id: String,
        /// Model that produced the original message.
        "model" if is_none => pub model: Option<String>,
        /// Original tool requests, which the runtime does not execute.
        "toolRequests" if is_none => pub tool_requests: Option<Vec<HistoryImportToolRequest>>,
        /// Identifier shared with records from the original turn.
        "turnId" if is_none => pub turn_id: Option<String>,
    }

    /// An inline attachment from an external conversation.
    pub struct HistoryImportAttachment {
        /// Base64-encoded attachment bytes.
        "data" => pub data: String,
        /// Name shown with the attachment.
        "displayName" => pub display_name: String,
        /// Original MIME type.
        "mimeType" => pub mime_type: String,
        /// Attachment format.
        "type" => pub r#type: HistoryImportAttachmentType,
    }

    /// A user message from an external conversation.
    pub struct HistoryImportUserMessage {
        /// Inline attachments from the original message.
        "attachments" if is_none => pub attachments: Option<Vec<HistoryImportAttachment>>,
        /// Original user message text.
        "content" => pub content: String,
    }

    /// Failure from an imported tool invocation.
    pub struct HistoryImportToolError {
        /// Original error code, when present.
        "code" if is_none => pub code: Option<String>,
        /// Original error message, including any associated output.
        "message" => pub message: String,
    }

    /// Text output from an imported tool invocation.
    pub struct HistoryImportToolOutput {
        /// Original tool output text.
        "content" => pub content: String,
    }

    /// An imported tool completion with a text result or an error.
    pub struct HistoryImportToolCompletion {
        /// Original error for a failed invocation.
        "error" if is_none => pub error: Option<HistoryImportToolError>,
        /// Original text output for a successful invocation.
        "result" if is_none => pub result: Option<HistoryImportToolOutput>,
        /// Whether the original tool invocation succeeded.
        "success" => pub success: bool,
        /// Identifier shared with the imported tool invocation.
        "toolCallId" => pub tool_call_id: String,
        /// Identifier shared with other records from the original turn.
        "turnId" if is_none => pub turn_id: Option<String>,
    }

    /// A root user turn that the session can rewind to.
    pub struct HistoryRewindPoint {
        /// Whether at least one file in this turn or a later turn can be restored.
        "canRestoreFiles" => pub can_restore_files: bool,
        /// ID of the user.message event that begins the discarded suffix.
        "eventId" => pub event_id: String,
        /// Number of unique files in this turn and all later turns that have captured changes.
        "fileCount" => pub file_count: i64,
        /// Whether this turn was an automatically injected autopilot continuation.
        "isAutopilotContinuation" => pub is_autopilot_continuation: bool,
        /// Lines added by this turn's captured file changes.
        "linesAdded" => pub lines_added: i64,
        /// Lines removed by this turn's captured file changes.
        "linesRemoved" => pub lines_removed: i64,
        /// ISO timestamp of the user turn.
        "timestamp" => pub timestamp: String,
        /// Whether this turn itself captured any file changes.
        "turnChangedFiles" => pub turn_changed_files: bool,
        /// User-visible message text for the turn.
        "userMessage" => pub user_message: String,
    }

    /// A file that a conversation-and-files rewind would restore.
    pub struct HistoryRewindFilePreview {
        /// Aggregate change made across the discarded turns.
        "changeType" => pub change_type: HistoryRewindChangeType,
        /// Lines added across the discarded turns.
        "linesAdded" => pub lines_added: i64,
        /// Lines removed across the discarded turns.
        "linesRemoved" => pub lines_removed: i64,
        /// Absolute path of the captured file.
        "path" => pub path: String,
    }

    /// A captured file that rewind intentionally left unchanged.
    pub struct HistorySkippedFileRestore {
        /// Absolute path of the skipped file.
        "path" => pub path: String,
        /// Reason the file was not restored.
        "reason" => pub reason: HistoryFileRestoreSkipReason,
    }

    /// One diagnostic in physical input order.
    pub struct ImportDiagnostic {
        /// Stable diagnostic code.
        "code" => pub code: String,
        /// External record identifier, when available.
        "externalId" if is_none => pub external_id: Option<String>,
        /// Physical JSONL line number, starting at one.
        "line" => pub line: i64,
        /// Description of the input problem.
        "message" => pub message: String,
    }

    /// An optional plugin default from managed settings. Explicit user choices override this default.
    pub struct ManagedPluginAssignment {
        /// Administrator-provided explanation from the same winning policy entry as the state.
        "reason" if is_none => pub reason: Option<String>,
        /// Assignment state. The runtime currently supports defaultEnabled.
        "state" => pub state: String,
    }

    /// The GitHub repository and commit an installed plugin is pinned to.
    pub struct InstalledPluginVerifiedSource {
        /// GitHub repository in `owner/repo` form.
        "repository" => pub repository: String,
        /// Full 40-character hexadecimal commit SHA the plugin is pinned to.
        "revision" => pub revision: String,
    }

    /// Information about an installed plugin tracked in global state.
    pub struct InstalledPluginInfo {
        /// Soft assignment from effective managed settings. This is not a mandatory enabled-state restriction.
        "assignment" if is_none => pub assignment: Option<ManagedPluginAssignment>,
        /// Manifest description. Present for a direct install pinned to one GitHub commit, or for bundled and external plugins in invocation queries.
        "description" if is_none => pub description: Option<String>,
        /// Opaque, stable hash identifying a direct (non-marketplace) install source. Present only for direct repo / URL / local installs; absent for marketplace plugins. Same source yields the same id; distinct sources never collide.
        "directSourceId" if is_none => pub direct_source_id: Option<String>,
        /// Human-readable display name from the plugin manifest, when available.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Whether the plugin is currently enabled for new sessions
        "enabled" => pub enabled: bool,
        /// HTTPS URL of the plugin's icon on raw.githubusercontent.com, retained from the catalogue entry it was installed from. Untrusted external content: load it without credentials. Present only for a direct install pinned to one GitHub commit whose catalogue entry had an icon.
        "iconUrl" if is_none => pub icon_url: Option<String>,
        /// Opaque plugin identity in this runtime's inventory. Matches MCP effectiveSource.plugin.id for the same plugin. Stable across enablement changes, updates and restarts while the installation source is unchanged; not a cross-host identifier or a mutation argument. Compare the complete value without parsing it. May be absent on older runtimes.
        "id" if is_none => pub id: Option<String>,
        /// Whether the managed desired plugin currently has an installed or live record. Set to false for a managed desired entry retained in the listing after installation or reconciliation failed.
        "installed" if is_none => pub installed: Option<bool>,
        /// Absolute path of the marketplace directory a live plugin was resolved from. Present only on live, never-persisted records — a plugin belonging to a directory/local marketplace, which is loaded from its real directory on every pass instead of a copy under the installed-plugins cache. Its presence is what marks a listed plugin as live: such a plugin is always present on disk, so `enabled` is its only meaningful state and it is never "not installed".
        "installedFrom" if is_none => pub installed_from: Option<String>,
        /// Whether enterprise managed settings control this plugin's enabled state.
        "managed" if is_none => pub managed: Option<bool>,
        /// The enabled state required by enterprise managed settings, when this plugin spec is managed.
        "managedDesiredEnabled" if is_none => pub managed_desired_enabled: Option<bool>,
        /// Marketplace the plugin came from. Empty string ("") for direct repo / URL / local installs.
        "marketplace" => pub marketplace: String,
        /// Plugin name
        "name" => pub name: String,
        /// Absolute local directory containing this plugin's installed content, including disabled installations. Absent when the runtime has no resolved content directory. This is the plugin root, not its marketplace directory; clients must not forward it back as an additional plugin.
        "rootPath" if is_none => pub root_path: Option<String>,
        /// Runtime-reported plugin provenance. Set to "builtin" for trusted host bundles, or "external" for invocation plugin directories. Absent for installed, marketplace, direct, and live plugins.
        "source" if is_none => pub source: Option<String>,
        /// True when the signed-in account's GitHub Team assigns this plugin, whatever default enabled state the assignment carries. This reports provenance only: it does not mean the Team installed the plugin or controls whether it is enabled, and the user's own choices still apply. When `managed` is also true, enterprise managed settings decide the plugin's state.
        "team" if is_none => pub team: Option<bool>,
        /// The GitHub repository and commit a direct install is pinned to, from its install record. Present only for a direct install pinned to one GitHub commit, such as a verified install from GitHub; absent for marketplace, local and unpinned installs.
        "verifiedSource" if is_none => pub verified_source: Option<InstalledPluginVerifiedSource>,
        /// Installed version (when reported by the plugin manifest)
        "version" if is_none => pub version: Option<String>,
    }

    /// Loaded instruction source for a session, including path, content, category, location, applicability, and optional description.
    pub struct InstructionSource {
        /// Glob pattern(s) from frontmatter — when set, this instruction applies only to matching files
        "applyTo" if is_none => pub apply_to: Option<Vec<String>>,
        /// Raw content of the instruction file
        "content" => pub content: String,
        /// When true, this source starts disabled and must be toggled on by the user
        "defaultDisabled" if is_none => pub default_disabled: Option<bool>,
        /// Short description (body after frontmatter) for use in instruction tables
        "description" if is_none => pub description: Option<String>,
        /// Unique identifier for this source (used for toggling)
        "id" => pub id: String,
        /// Human-readable label
        "label" => pub label: String,
        /// Where this source lives — used for UI grouping
        "location" => pub location: InstructionSourceLocation,
        /// Opaque identity of the plugin owning this instruction source. Matches plugins.list().plugins[].id on the same runtime host. Compare the complete value without parsing it. Omitted for non-plugin sources.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// The project path this source was discovered from. Only set by sessionless discovery for repository, working-directory, and project-scoped plugin sources, where it disambiguates sources across multiple workspace roots. The session-scoped getSources leaves it unset.
        "projectPath" if is_none => pub project_path: Option<String>,
        /// File path relative to repo or absolute for home
        "sourcePath" => pub source_path: String,
        /// Category of instruction source — used for merge logic
        "type" => pub r#type: InstructionSourceType,
    }

    /// Billing and feature entitlements evaluated for this session's credentials and providers.
    pub struct SessionEntitlements {
        /// Whether the account can sign up for Copilot Free.
        "canSignupForCopilotFree" => pub can_signup_for_copilot_free: bool,
        /// Whether dynamic workflows are enabled for the active account.
        "dynamicWorkflowsEnabled" => pub dynamic_workflows_enabled: bool,
        /// Whether dynamic workflows are visible under the session's feature flags.
        "dynamicWorkflowsUiVisible" => pub dynamic_workflows_ui_visible: bool,
        /// Whether the account uses the free limited Copilot plan.
        "isFreeUser" => pub is_free_user: bool,
        /// Whether the account uses token-based billing.
        "isTbbUser" => pub is_tbb_user: bool,
        /// Resolved Copilot plan tier.
        "planTier" => pub plan_tier: SessionQuotaPlanTier,
        /// Upgrade link for a free account.
        "upgradeUrl" if is_none => pub upgrade_url: Option<String>,
    }

    /// Authoritative budget measurements and policy metadata, independent of provider.
    pub(crate) struct ProviderQuotaBudgetMetadata {
        /// Exact measured consumption in the budget's unit.
        "consumed" => pub consumed: f64,
        /// Exact budget entitlement, retaining incumbent fractional-unit compatibility.
        "entitlement" => pub entitlement: f64,
        /// Usage beyond entitlement, in the budget's unit.
        "overage" => pub overage: f64,
        /// Whether additional usage is allowed when the budget is exhausted.
        "overageAllowedWhenExhausted" => pub overage_allowed_when_exhausted: bool,
        /// Optional additional-usage budget cap.
        "overageLimit" if is_none => pub overage_limit: Option<f64>,
        /// Service-reported remaining percentage for authoritative budget presentation.
        "remainingPercentage" => pub remaining_percentage: f64,
        /// Reset instant in epoch milliseconds when this budget actually defines a window.
        "resetAtEpochMs" if is_none => pub reset_at_epoch_ms: Option<f64>,
        /// Whether the reset instant is an estimate.
        "resetEstimated" if is_none => pub reset_estimated: Option<bool>,
        /// Whether this budget uses token-based billing.
        "tokenBasedBilling" if is_none => pub token_based_billing: Option<bool>,
        /// Whether the budget has unlimited entitlement.
        "unlimited" => pub unlimited: bool,
        /// Whether service policy allows continued usage after exhaustion.
        "usageAllowedWhenExhausted" => pub usage_allowed_when_exhausted: bool,
    }

    /// An authoritative monthly usage reading for the observation's provider, account, and service.
    pub(crate) struct ProviderMonthlyUsage {
        /// Nonnegative finite consumption reported by the service, preserving zero and fractions. Present only when state is available; never computed from tokens or balance differences.
        "consumedQuantity" if is_none => pub consumed_quantity: Option<f64>,
        /// Start of the service-reported monthly billing cycle, in UTC RFC 3339.
        "cycleStart" if is_none => pub cycle_start: Option<String>,
        /// Service read time in UTC RFC 3339, not a ledger reconciliation watermark or confirmation of the latest inference charge.
        "queriedAt" if is_none => pub queried_at: Option<String>,
        /// End of the service-reported monthly billing cycle, in UTC RFC 3339.
        "resetOn" if is_none => pub reset_on: Option<String>,
        /// Identity scope of the reading within its provider and service.
        #[doc(hidden)]
        "scope" => pub(crate) scope: ProviderMonthlyUsageScope,
        /// Availability of monthly consumption. Missing or unavailable usage must never be interpreted as zero.
        #[doc(hidden)]
        "state" => pub(crate) state: ProviderMonthlyUsageState,
        /// Unit of consumedQuantity; independent of the parent observation's balance unit.
        #[doc(hidden)]
        "unit" => pub(crate) unit: ProviderQuotaUnit,
    }

    /// An account quota reading. Absence of a quantity is unknown, never zero.
    pub(crate) struct ProviderQuotaState {
        /// Whether the service permits access, independently of balance.
        #[doc(hidden)]
        "accessState" => pub(crate) access_state: ProviderQuotaAccessState,
        /// Service error code or client acquisition category, separate from the business-state reason.
        "acquisitionError" if is_none => pub acquisition_error: Option<String>,
        /// Acquisition outcome. Unavailable/failed readings have no service verdict; access/capacity unavailable are compatibility placeholders only.
        "acquisitionStatus" if is_none => pub acquisition_status: Option<M365QuotaAcquisitionStatus>,
        /// Independently reported signed 64-bit balance. For Microsoft 365, -1 means no applicable cap limits the balance. Zero does not override the service verdict.
        "availableQuantity" if is_none => pub available_quantity: Option<i64>,
        /// Optional metadata for an authoritative budget. Advisory balances and admission-only observations do not populate this.
        #[doc(hidden)]
        "budgetMetadata" if is_none => pub(crate) budget_metadata: Option<ProviderQuotaBudgetMetadata>,
        /// Service capacity state; missing quantities do not imply exhaustion.
        #[doc(hidden)]
        "capacityState" => pub(crate) capacity_state: ProviderQuotaCapacityState,
        /// Key for the backwards-compatible snapshots projection, when the authoritative budget supports that contract.
        "compatibilityKey" if is_none => pub compatibility_key: Option<String>,
        /// Independently reported signed 64-bit entitlement. -1 is an unlimited sentinel, not a capacity-state rewrite; omission and null are preserved.
        "entitledQuantity" if is_none => pub entitled_quantity: Option<i64>,
        /// Explicit service admission flag, when reported.
        "hasQuota" if is_none => pub has_quota: Option<bool>,
        /// HTTP status from acquisition, when available.
        "httpStatus" if is_none => pub http_status: Option<i64>,
        /// Service-reported monthly consumption, independent of quota balances and per-call or session cost. Omitted when the service does not report monthly usage.
        #[doc(hidden)]
        "monthlyUsage" if is_none => pub(crate) monthly_usage: Option<ProviderMonthlyUsage>,
        /// Whether this is a GET account reading or a pre-response admission observation. Observations are never merged across kinds.
        #[doc(hidden)]
        "observationKind" if is_none => pub(crate) observation_kind: Option<ProviderQuotaObservationKind>,
        /// When the runtime observed this reading, not a charge timestamp or guarantee that consumption has settled.
        "observedAt" if is_none => pub observed_at: Option<String>,
        /// Provider/account whose service reported this state.
        "provider" => pub provider: ModelProviderRef,
        /// Whether quantities are authoritative budget measurements, advisory balances, or absent. Use meters for the percentage remaining.
        #[doc(hidden)]
        "quantityKind" if is_none => pub(crate) quantity_kind: Option<ProviderQuotaQuantityKind>,
        /// Service-owned quota identifier within this provider.
        "quotaId" => pub quota_id: String,
        /// Service-reported explanation for the state.
        "reason" if is_none => pub reason: Option<String>,
        /// Service name owning this reading.
        "service" if is_none => pub service: Option<String>,
        /// Service-reported quota source.
        "source" if is_none => pub source: Option<String>,
        /// Unit of entitledQuantity and availableQuantity.
        #[doc(hidden)]
        "unit" => pub(crate) unit: ProviderQuotaUnit,
    }

    /// UI capabilities of this runtime's session representation, named as in `SessionCapabilities.ui`.
    pub(crate) struct LocalSessionUICapabilities {
        /// Whether a canvas renderer is available.
        "canvases" => pub canvases: bool,
        /// Whether a structured input responder is available.
        "elicitation" => pub elicitation: bool,
        /// Whether an interactive MCP Apps renderer is available.
        "mcpApps" => pub mcp_apps: bool,
    }

    /// Complete parsed definition for editor previews and inline skill expansion.
    pub struct LocalSkillDefinition {
        /// Allowed tool specifications from frontmatter.
        "allowedTools" => pub allowed_tools: Vec<String>,
        /// Freeform argument hint for a command picker.
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Absolute directory that holds supporting files.
        "baseDir" => pub base_dir: String,
        /// Complete skill file text, including YAML frontmatter.
        "content" => pub content: String,
        /// Description of the skill.
        "description" => pub description: String,
        /// Whether model invocation is disabled.
        "disableModelInvocation" => pub disable_model_invocation: bool,
        /// Absolute definition file path.
        "filePath" => pub file_path: String,
        /// Collision-resolved invocation identity.
        "invocationName" if is_none => pub invocation_name: Option<String>,
        /// Whether a command file supplied this definition.
        "isCommand" => pub is_command: bool,
        /// Declared name before invocation collision resolution.
        "name" => pub name: String,
        /// Owning plugin's name.
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Owning plugin's version.
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Checkout boundary for fresh reads of repository definitions.
        "repositoryBoundary" if is_none => pub repository_boundary: Option<String>,
        /// Source that owns this definition.
        "source" => pub source: LocalSkillDefinitionSource,
        /// Whether a user can invoke this definition.
        "userInvocable" => pub user_invocable: bool,
    }

    /// A project configuration that the tolerant loader could not use.
    pub struct LspConfigurationProblem {
        /// Configuration read or validation failure.
        "error" => pub error: String,
        /// Configuration file path.
        "path" => pub path: String,
    }

    /// One language server in the runtime's configuration inventory.
    pub struct LspServerSummary {
        /// Whether the effective configuration disables this entry.
        "disabled" => pub disabled: bool,
        /// File suffixes handled by the server.
        "fileExtensions" => pub file_extensions: HashMap<String, String>,
        /// Configured server identifier.
        "id" => pub id: String,
        /// Protocol initialization deadline in milliseconds.
        "initializationTimeoutMs" if is_none => pub initialization_timeout_ms: Option<f64>,
        /// Platform-selected launch script for a user entry.
        "launchDescription" if is_none => pub launch_description: Option<String>,
        /// Request deadline in milliseconds.
        "requestTimeoutMs" if is_none => pub request_timeout_ms: Option<f64>,
        /// Project root relative to the repository root.
        "rootUri" if is_none => pub root_uri: Option<String>,
        /// Plugin that supplies the server, when applicable.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Process startup deadline in milliseconds.
        "spawnTimeoutMs" if is_none => pub spawn_timeout_ms: Option<f64>,
        /// Warmup deadline in milliseconds.
        "warmupTimeoutMs" if is_none => pub warmup_timeout_ms: Option<f64>,
    }

    /// Process exit information from a startup probe.
    pub struct LspProbeExitStatus {
        /// Exit code, or null when the process ended through a signal.
        "code" => pub code: Option<i64>,
        /// Failure to observe the child process.
        "error" if is_none => pub error: Option<String>,
        /// Termination signal, or null for a normal exit.
        "signal" => pub signal: Option<String>,
    }

    /// A server whose warmup failed.
    pub struct LspWarmupError {
        /// Server startup failure.
        "error" => pub error: String,
        /// Configured server identifier.
        "serverId" => pub server_id: String,
    }

    /// Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes.
    pub struct ManagedSettingsResolvedData {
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

    /// Plugin entry advertised by a marketplace.
    pub struct MarketplacePluginInfo {
        /// Soft assignment from effective managed settings for this marketplace entry.
        "assignment" if is_none => pub assignment: Option<ManagedPluginAssignment>,
        /// Short description from the marketplace catalog, when present
        "description" if is_none => pub description: Option<String>,
        /// The enabled state required by enterprise managed settings, when this plugin spec is managed. False means the plugin cannot be installed or enabled. Absent when managed settings do not control this plugin.
        "managedDesiredEnabled" if is_none => pub managed_desired_enabled: Option<bool>,
        /// Plugin name as listed in the marketplace catalog
        "name" => pub name: String,
    }

    /// Registered marketplace summary.
    pub struct MarketplaceInfo {
        /// Whether the managed marketplace currently resolved into the runtime marketplace registry. Set to false when the desired managed entry is retained for governance visibility after loading or reconciliation failed.
        "available" if is_none => pub available: Option<bool>,
        /// True when this is a default marketplace shipped with the runtime. Defaults are not removable.
        "isDefault" if is_none => pub is_default: Option<bool>,
        /// Whether enterprise managed settings provide and control this marketplace entry.
        "managed" if is_none => pub managed: Option<bool>,
        /// Marketplace name (matches the @marketplace suffix in plugin specs)
        "name" => pub name: String,
        /// Human-readable description of where the marketplace data is fetched from (e.g. "GitHub: owner/repo").
        "source" => pub source: String,
        /// True when the signed-in account's GitHub Team provides this marketplace and no user, repository, or default entry of the same name exists. Team marketplaces are not persisted, so they cannot be removed.
        "team" if is_none => pub team: Option<bool>,
    }

    /// Per-marketplace refresh result, including marketplace name, success flag, and optional failure error.
    pub struct MarketplaceRefreshEntry {
        /// Error message (failure only)
        "error" if is_none => pub error: Option<String>,
        /// Marketplace name that was refreshed
        "name" => pub name: String,
        /// Whether the refresh succeeded
        "success" => pub success: bool,
    }

    /// MCP server allowed by policy, with server name and optional PII-free explanatory note.
    pub struct McpAllowedServer {
        /// Allowed server name
        "name" => pub name: String,
        /// PII-free note explaining why the server was allowed
        "redactedNote" if is_none => pub redacted_note: Option<String>,
    }

    /// Capability negotiation snapshot
    pub struct McpAppsDiagnoseCapability {
        /// Whether the runtime advertises `extensions.io.modelcontextprotocol/ui` to MCP servers
        "advertised" => pub advertised: bool,
        /// Whether the MCP_APPS feature flag (or COPILOT_MCP_APPS env override) is on
        "featureFlagEnabled" => pub feature_flag_enabled: bool,
        /// Whether the session has the `mcp-apps` capability
        "sessionHasMcpApps" => pub session_has_mcp_apps: bool,
    }

    /// What the server returned for this session
    pub struct McpAppsDiagnoseServer {
        /// Whether the named server is currently connected
        "connected" => pub connected: bool,
        /// Up to 5 tool names with `_meta.ui` for quick inspection
        "sampleToolNames" => pub sample_tool_names: Vec<String>,
        /// Total tools returned by the server's tools/list
        "toolCount" => pub tool_count: f64,
        /// Tools whose `_meta.ui` is populated (resourceUri and/or visibility set)
        "toolsWithUiMeta" => pub tools_with_ui_meta: f64,
    }

    /// Current host context
    pub struct McpAppsHostContextDetails {
        /// Display modes the host supports
        "availableDisplayModes" if is_none => pub available_display_modes: Option<Vec<McpAppsHostContextDetailsAvailableDisplayMode>>,
        /// Current display mode (SEP-1865)
        "displayMode" if is_none => pub display_mode: Option<McpAppsHostContextDetailsDisplayMode>,
        /// BCP-47 locale, e.g. 'en-US'
        "locale" if is_none => pub locale: Option<String>,
        /// Platform type for responsive design
        "platform" if is_none => pub platform: Option<McpAppsHostContextDetailsPlatform>,
        /// UI theme preference per SEP-1865
        "theme" if is_none => pub theme: Option<McpAppsHostContextDetailsTheme>,
        /// IANA timezone, e.g. 'America/New_York'
        "timeZone" if is_none => pub time_zone: Option<String>,
        /// Host application identifier
        "userAgent" if is_none => pub user_agent: Option<String>,
    }

    /// MCP Apps resource content with URI, optional MIME type, text or base64 blob, and resource metadata.
    pub struct McpAppsResourceContent {
        /// Resource-level metadata (CSP, permissions, etc.)
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Base64-encoded binary content
        "blob" if is_none => pub blob: Option<String>,
        /// MIME type of the content
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Text content (e.g. HTML)
        "text" if is_none => pub text: Option<String>,
        /// The resource URI (typically ui://...)
        "uri" => pub uri: String,
    }

    /// A source file or server entry that the MCP composition omitted.
    pub(crate) struct McpConfigSourceDiagnostic {
        /// Diagnostic from the existing MCP parser.
        "message" => pub message: String,
        /// Source file that contains the problem.
        "path" => pub path: String,
        /// Either malformed, unreadable, or invalid-server.
        "reason" => pub reason: String,
    }

    /// Observational state for a matching already materialized MCP server.
    pub struct McpConfiguredServerState {
        /// Observed connection error, when the materialized server failed.
        "error" if is_none => pub error: Option<String>,
        /// Observed connection status. This is not a configuration or readiness guarantee.
        "status" => pub status: McpServerStatus,
        /// Whether the server's current connection has loaded its tool list (from tools/list or a cached snapshot). A connected server without loaded tools is still loading them; the change is signalled by session.mcp_server_tools_loaded. Absent when the runtime does not report it.
        "toolsLoaded" if is_none => pub tools_loaded: Option<bool>,
    }

    /// Effective MCP configuration entry. Configuration enablement is distinct from the optional live observation.
    pub struct McpConfiguredServer {
        /// Human-readable display name supplied by configuration.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Whether this configured server is enabled after session configuration and policy filtering.
        "enabled" => pub enabled: bool,
        /// Observed state from an already materialized matching server. Omitted when no live graph has this configured server; it never determines configuration enablement.
        "live" => pub live: McpConfiguredServerState,
        /// Server name (config key)
        "name" => pub name: String,
        /// Configuration provenance: user, workspace, plugin, builtin, or managed.
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Plugin name that provided this server, when source is plugin.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Plugin version that provided this server, when source is plugin.
        "sourcePluginVersion" if is_none => pub source_plugin_version: Option<String>,
    }

    /// MCP server whose connection attempt failed.
    pub struct McpFailedServer {
        /// The captured connection failure detail.
        "error" if is_none => pub error: Option<String>,
        /// The config key of the server that failed to connect.
        "name" => pub name: String,
    }

    /// MCP server filtered by policy, with name, reason, and optional redacted reason.
    pub struct McpFilteredServer {
        /// Filtered server name
        "name" => pub name: String,
        /// Human-readable filter reason
        "reason" => pub reason: String,
        /// PII-free filter reason
        "redactedReason" if is_none => pub redacted_reason: Option<String>,
    }

    /// Recorded MCP server connection failure.
    pub struct McpServerFailureInfo {
        /// Failure message produced when the MCP server connection failed.
        "message" => pub message: String,
        /// epoch-ms timestamp at which the failure was recorded.
        "timestamp" => pub timestamp: i64,
    }

    /// Recorded MCP server pending-auth state.
    pub struct McpServerNeedsAuthInfo {
        /// epoch-ms timestamp at which the server signalled it needs authentication.
        "timestamp" => pub timestamp: i64,
    }

    /// Host-level state, omitted when no MCP host is initialized.
    pub struct McpHostState {
        /// Names of currently-connected MCP clients.
        "clients" => pub clients: Vec<String>,
        /// Configured servers that are explicitly disabled.
        "disabledServers" => pub disabled_servers: Vec<String>,
        /// Map of server name to recorded connection failure.
        "failedServers" => pub failed_servers: HashMap<String, McpServerFailureInfo>,
        /// Configured servers filtered out by MCP server policy.
        "filteredServers" => pub filtered_servers: Vec<String>,
        /// Whether third-party MCP servers are policy-enabled for this session.
        "mcp3pEnabled" => pub mcp3p_enabled: bool,
        /// Map of server name to recorded pending-auth state.
        "needsAuthServers" => pub needs_auth_servers: HashMap<String, McpServerNeedsAuthInfo>,
        /// Names of servers with in-flight connection attempts.
        "pendingConnections" => pub pending_connections: Vec<String>,
    }

    /// Serializable snapshot of a host-owned IDE client.
    pub struct McpIdeClientSnapshot {
        /// Actual backing-server capabilities as JSON.
        "capabilitiesJson" => pub capabilities_json: String,
        /// Serializable configuration, without live client or transport objects.
        "configJson" if is_none => pub config_json: Option<String>,
        /// Logical server name.
        "serverName" => pub server_name: String,
        /// Backing server version.
        "serverVersion" => pub server_version: String,
        /// Complete MCP tool descriptors as JSON.
        "toolsJson" => pub tools_json: String,
    }

    /// Standard MCP tool annotations (spec `ToolAnnotations`). These are untrusted hints from the server.
    pub struct McpToolAnnotations {
        /// If true, the tool may perform destructive updates; if false, only additive updates. Meaningful only when `readOnlyHint` is false. Defaults to true when absent.
        "destructiveHint" if is_none => pub destructive_hint: Option<bool>,
        /// If true, repeated calls with the same arguments have no additional effect. Meaningful only when `readOnlyHint` is false. Defaults to false when absent.
        "idempotentHint" if is_none => pub idempotent_hint: Option<bool>,
        /// If true, the tool may interact with an open world of external entities; if false, its domain is closed. Defaults to true when absent.
        "openWorldHint" if is_none => pub open_world_hint: Option<bool>,
        /// If true, the tool does not modify its environment. Defaults to false when absent.
        "readOnlyHint" if is_none => pub read_only_hint: Option<bool>,
        /// Human-readable title for the tool.
        "title" if is_none => pub title: Option<String>,
    }

    /// An MCP tool icon descriptor (spec `Icon`).
    pub struct McpToolIcon {
        /// Icon MIME type, when provided.
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Sizes the icon is available at, such as `48x48` or `any`.
        "sizes" if is_none => pub sizes: Option<Vec<String>>,
        /// Icon URI: an HTTP(S) URL or a `data:` URI.
        "src" => pub src: String,
        /// Theme the icon is designed for, when provided.
        "theme" if is_none => pub theme: Option<McpToolIconTheme>,
    }

    /// Normalized MCP Apps discovery metadata from a tool's `_meta.ui` block.
    pub struct McpToolUi {
        /// URI of the tool's MCP App resource, typically a `ui://` resource identifier. Use `session.mcp.resources.read` to fetch its HTML and resource metadata.
        "resourceUri" if is_none => pub resource_uri: Option<String>,
        /// Tool visibility advertised by the server. When absent, MCP Apps defaults apply.
        "visibility" if is_none => pub visibility: Option<Vec<McpToolUiVisibility>>,
    }

    /// An MCP tool descriptor (spec `Tool`): name and optional title, description, input and output schemas, annotations, icons and metadata, plus normalized MCP Apps discovery metadata. Server-provided fields outside the standard descriptor shape are exposed under `additionalProperties`.
    pub struct McpTools {
        /// Tool-level metadata (`_meta`), when provided.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard descriptor fields preserved from the MCP response.
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Behavior hints advertised by the server, when provided.
        "annotations" if is_none => pub annotations: Option<McpToolAnnotations>,
        /// Tool description, when provided.
        "description" if is_none => pub description: Option<String>,
        /// Icons associated with this tool, when provided.
        "icons" if is_none => pub icons: Option<Vec<McpToolIcon>>,
        /// JSON Schema object describing the tool's input parameters.
        "inputSchema" if is_none => pub input_schema: Option<HashMap<String, serde_json::Value>>,
        /// Tool name.
        "name" => pub name: String,
        /// JSON Schema object describing the tool's structured output, when provided.
        "outputSchema" if is_none => pub output_schema: Option<HashMap<String, serde_json::Value>>,
        /// Human-readable display title, when provided. For display, prefer `title`, then `annotations.title`, then `name`.
        "title" if is_none => pub title: Option<String>,
        /// Normalized MCP Apps discovery metadata. An empty object indicates that a valid `_meta.ui` block was present without recognized fields.
        "ui" if is_none => pub ui: Option<McpToolUi>,
    }

    /// A pre-registered OAuth client for this attempt.
    pub(crate) struct McpOauthFlowStaticClientConfig {
        /// Pre-registered client identifier.
        "clientId" => pub client_id: String,
        /// Ephemeral secret that the runtime never persists.
        "clientSecret" if is_none => pub client_secret: Option<String>,
        /// OAuth grant override.
        "grantType" if is_none => pub grant_type: Option<McpOauthLoginGrantType>,
        /// Whether this client has no secret. Defaults to true.
        "publicClient" if is_none => pub public_client: Option<bool>,
        /// Scope used when the server omits its challenge scope.
        "scope" if is_none => pub scope: Option<String>,
    }

    /// An argument accepted by an MCP prompt.
    pub struct McpPromptArgument {
        /// Argument-level metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard argument fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Description of the argument
        "description" if is_none => pub description: Option<String>,
        /// Name of the argument
        "name" => pub name: String,
        /// Whether the argument is required; omission is distinct from false
        "required" if is_none => pub required: Option<bool>,
    }

    /// An MCP prompt icon with standard size hints and preserved non-standard fields.
    pub struct McpPromptIcon {
        /// Server-provided non-standard icon fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Icon MIME type, when known
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Icon sizes, such as `48x48` or `any`
        "sizes" if is_none => pub sizes: Option<Vec<String>>,
        /// Icon URI
        "src" => pub src: String,
        /// Theme hint for this icon
        "theme" if is_none => pub theme: Option<String>,
    }

    /// An MCP prompt descriptor. Server-provided non-standard fields are exposed under `additionalProperties`.
    pub struct McpPrompt {
        /// Prompt-level metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard descriptor fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Arguments accepted by the prompt
        "arguments" if is_none => pub arguments: Option<Vec<McpPromptArgument>>,
        /// Description of what this prompt provides
        "description" if is_none => pub description: Option<String>,
        /// Icons associated with this prompt
        "icons" if is_none => pub icons: Option<Vec<McpPromptIcon>>,
        /// The programmatic name of the prompt
        "name" => pub name: String,
        /// Human-readable display title
        "title" if is_none => pub title: Option<String>,
    }

    /// An MCP prompt message with opaque JSON content preserved without flattening or content-type filtering.
    pub struct McpPromptMessage {
        /// Message-level metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard message fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// The original MCP content block, including nested metadata and unfamiliar content types
        "content" => pub content: serde_json::Value,
        /// The role of the message sender
        "role" => pub role: McpPromptRole,
    }

    /// Standard MCP resource annotations plus preserved non-standard annotation fields.
    pub struct McpResourceAnnotations {
        /// Server-provided non-standard annotation fields preserved from the MCP response
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Intended audience roles for this resource
        "audience" if is_none => pub audience: Option<Vec<String>>,
        /// Last-modified timestamp hint
        "lastModified" if is_none => pub last_modified: Option<String>,
        /// Priority hint for model/client use
        "priority" if is_none => pub priority: Option<f64>,
    }

    /// A resource icon descriptor plus preserved non-standard icon fields.
    pub struct McpResourceIcon {
        /// Server-provided non-standard icon fields preserved from the MCP response
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Icon MIME type, when known
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Icon sizes hint
        "sizes" if is_none => pub sizes: Option<String>,
        /// Icon URI
        "src" => pub src: String,
        /// Theme hint for this icon
        "theme" if is_none => pub theme: Option<String>,
    }

    /// An MCP resource descriptor (spec `Resource`): URI, name, and optional title, description, MIME type, size, icons, annotations, and metadata. Server-provided fields outside the standard descriptor shape are exposed under `additionalProperties`.
    pub struct McpResource {
        /// Resource-level metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard descriptor fields preserved from the MCP response
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Model/client annotations associated with this resource
        "annotations" if is_none => pub annotations: Option<McpResourceAnnotations>,
        /// Optional description of what this resource represents
        "description" if is_none => pub description: Option<String>,
        /// Icons associated with this resource
        "icons" if is_none => pub icons: Option<Vec<McpResourceIcon>>,
        /// MIME type of the resource, if known
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// The programmatic name of the resource
        "name" => pub name: String,
        /// Resource size in bytes, when known
        "size" if is_none => pub size: Option<i64>,
        /// Optional human-readable display title
        "title" if is_none => pub title: Option<String>,
        /// The resource URI (e.g. ui://... or file:///...)
        "uri" => pub uri: String,
    }

    /// MCP resource content with URI, optional MIME type, text or base64 blob, and resource metadata.
    pub struct McpResourceContent {
        /// Resource-level metadata (CSP, permissions, etc.)
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Base64-encoded binary content
        "blob" if is_none => pub blob: Option<String>,
        /// MIME type of the content
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Text content (e.g. HTML)
        "text" if is_none => pub text: Option<String>,
        /// The resource URI
        "uri" => pub uri: String,
    }

    /// An MCP resource template descriptor (spec `ResourceTemplate`): an RFC 6570 URI template, name, and optional title, description, MIME type, icons, annotations, and metadata. Server-provided fields outside the standard descriptor shape are exposed under `additionalProperties`.
    pub struct McpResourceTemplate {
        /// Resource-template-level metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard descriptor fields preserved from the MCP response
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Model/client annotations associated with this template
        "annotations" if is_none => pub annotations: Option<McpResourceAnnotations>,
        /// Optional description of what this template is for
        "description" if is_none => pub description: Option<String>,
        /// Icons associated with resources matching this template
        "icons" if is_none => pub icons: Option<Vec<McpResourceIcon>>,
        /// MIME type for resources matching this template, if uniform
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// The programmatic name of the resource template
        "name" => pub name: String,
        /// Optional human-readable display title
        "title" if is_none => pub title: Option<String>,
        /// An RFC 6570 URI template for constructing resource URIs
        "uriTemplate" => pub uri_template: String,
    }

    /// Owned installation that a listed MCP server's live configuration came from.
    pub struct McpServerOwnership {
        /// Stable installation identifier from the owned installation receipt.
        "installationId" => pub installation_id: String,
    }

    /// MCP server status entry, including config source/plugin source and any connection error.
    pub struct McpServer {
        /// Human-readable display name supplied by a managed server catalog.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Error message if the server failed to connect
        "error" if is_none => pub error: Option<String>,
        /// Server name (config key)
        "name" => pub name: String,
        /// Owned installation this entry's live configuration came from. Absent for manual, workspace, plugin, builtin and same-name servers, and on runtimes without owned installations.
        "owned" if is_none => pub owned: Option<McpServerOwnership>,
        /// Server-advertised metadata for a connected server. Omitted when no live connection metadata is available, including while pending or when failed, disabled, stopped, or not configured.
        "serverMetadata" if is_none => pub server_metadata: Option<McpServerMetadata>,
        /// Configuration source: user, workspace, plugin, builtin, or managed
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Plugin name that provided this server, when source is plugin.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Plugin version that provided this server, when source is plugin.
        "sourcePluginVersion" if is_none => pub source_plugin_version: Option<String>,
        /// Connection status: connected, failed, needs-auth, pending, disabled, stopped, or not_configured
        "status" => pub status: McpServerStatus,
        /// Configured URL for an HTTP/SSE server, regardless of configuration source. Omitted for local and in-memory servers.
        "url" if is_none => pub url: Option<String>,
    }

    /// Context tokens one MCP tool definition costs.
    pub struct McpToolTokenCount {
        /// True when the tool definition is deferred and not sent to the model up front.
        "deferred" => pub deferred: bool,
        /// Tool name as the MCP server reports it.
        "mcpToolName" => pub mcp_tool_name: String,
        /// Tool name as the model sees it, copied verbatim from the session's tool metadata. Usually namespaced with the server, but that is not guaranteed: use `serverName` rather than parsing this name.
        "name" => pub name: String,
        /// Share of the server's total tokens attributed to this tool; 0 when deferred. The tools of one server sum to that server's `totalTokens`.
        "tokens" => pub tokens: i64,
    }

    /// Context tokens one MCP server's tool definitions cost.
    pub struct McpServerToolTokenBreakdown {
        /// Server name the tools are namespaced under.
        "serverName" => pub server_name: String,
        /// Per-tool breakdown, in the session's tool order.
        "tools" => pub tools: Vec<McpToolTokenCount>,
        /// Tokens the server's non-deferred tool definitions cost together for the model the breakdown was counted with.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Metadata controlling an MCP task's lifetime.
    pub struct McpTaskMetadata {
        /// Task time-to-live.
        "ttl" if is_none => pub ttl: Option<i64>,
    }

    /// One actionable semantic import diagnostic.
    pub struct SemanticImportDiagnostic {
        /// Stable diagnostic code.
        "code" => pub code: String,
        /// External record identifier, when present.
        "externalId" if is_none => pub external_id: Option<String>,
        /// One-based input line.
        "line" => pub line: i64,
        /// Explanation of the invalid input or failed operation.
        "message" => pub message: String,
    }

    /// The repository the remote session targets.
    pub struct MetadataSnapshotRemoteMetadataRepository {
        /// The branch the remote session is operating on.
        "branch" => pub branch: String,
        /// The GitHub repository name (without owner).
        "name" => pub name: String,
        /// The GitHub owner (user or organization) of the target repository.
        "owner" => pub owner: String,
    }

    /// Remote-session-specific metadata. Populated only when `isRemote` is true. Fields are immutable for the lifetime of the session.
    pub struct MetadataSnapshotRemoteMetadata {
        /// The pull request number the remote session is associated with, if any.
        "pullRequestNumber" if is_none => pub pull_request_number: Option<i64>,
        /// The repository the remote session targets.
        "repository" => pub repository: MetadataSnapshotRemoteMetadataRepository,
        /// The original resource identifier (task ID or PR node ID), preserved across event-replay reconstructions. Falls back to `sessionId` when absent.
        "resourceId" if is_none => pub resource_id: Option<String>,
        /// Whether the remote task originated from Copilot Coding Agent (cca) or a CLI `--remote` invocation.
        "taskType" if is_none => pub task_type: Option<MetadataSnapshotRemoteMetadataTaskType>,
    }

    /// Active server-driven promotion for a model, including its discount and optional expiry.
    pub struct ModelBillingPromo {
        /// Percentage discount (0-100) applied while the promotion is active. May be fractional.
        "discountPercent" if is_none => pub discount_percent: Option<f64>,
        /// UTC ISO 8601 timestamp marking when the promotion ends. Optional: an open-ended promotion omits this field. When present, the API only surfaces a promo whose expiry parses and is in the future, so consumers should treat a past value as expired.
        "endsAt" if is_none => pub ends_at: Option<String>,
        /// Stable identifier for the promotion campaign.
        "id" if is_none => pub id: Option<String>,
        /// Human-readable promotion message. Does not include the expiry timestamp; consumers may format endsAt and append it when present.
        "message" if is_none => pub message: Option<String>,
        /// Whether the service asked hosts to give this promotion a prominent surface, such as a dedicated banner, in addition to listing it with the model. `true` requests that surface and `false` asks for the model list only. Absent means the service expressed no preference — for example a response that predates the field — so hosts should apply their own default rather than read it as `false`.
        "showBanner" if is_none => pub show_banner: Option<bool>,
    }

    /// Long context tier pricing (available for models with extended context windows)
    pub struct ModelBillingTokenPricesLongContext {
        /// AI Credits cost per billing batch of cached (read) tokens
        "cacheReadPrice" if is_none => pub cache_read_price: Option<f64>,
        /// AI Credits cost per billing batch of 1-hour cache-write (cache creation) tokens.
        "cacheWrite1hPrice" if is_none => pub cache_write1h_price: Option<f64>,
        /// AI Credits cost per billing batch of cache-write (cache creation) tokens.
        "cacheWritePrice" if is_none => pub cache_write_price: Option<f64>,
        /// AI Credits cost per billing batch of input tokens
        "inputPrice" if is_none => pub input_price: Option<f64>,
        /// Prompt token budget for the long context tier. The total context window is this value plus the model's max_output_tokens.
        "maxPromptTokens" if is_none => pub max_prompt_tokens: Option<i64>,
        /// AI Credits cost per billing batch of output tokens
        "outputPrice" if is_none => pub output_price: Option<f64>,
    }

    /// Token-level pricing information for this model
    pub struct ModelBillingTokenPrices {
        /// Number of tokens per standard billing batch
        "batchSize" if is_none => pub batch_size: Option<i64>,
        /// Cost per billing batch of cached (read) tokens. The unit is reported by models.listTokenPriceUnits.
        "cacheReadPrice" if is_none => pub cache_read_price: Option<f64>,
        /// AI Credits cost per billing batch of 1-hour cache-write (cache creation) tokens.
        "cacheWrite1hPrice" if is_none => pub cache_write1h_price: Option<f64>,
        /// AI Credits cost per billing batch of cache-write (cache creation) tokens.
        "cacheWritePrice" if is_none => pub cache_write_price: Option<f64>,
        /// Cost per billing batch of input tokens. The unit is reported by models.listTokenPriceUnits.
        "inputPrice" if is_none => pub input_price: Option<f64>,
        /// Long context tier pricing (available for models with extended context windows)
        "longContext" if is_none => pub long_context: Option<ModelBillingTokenPricesLongContext>,
        /// Prompt token budget for the default tier. The total context window is this value plus the model's max_output_tokens.
        "maxPromptTokens" if is_none => pub max_prompt_tokens: Option<i64>,
        /// Cost per billing batch of output tokens. The unit is reported by models.listTokenPriceUnits.
        "outputPrice" if is_none => pub output_price: Option<f64>,
    }

    /// Billing information
    pub struct ModelBilling {
        /// Whole-number percentage discount (0-100) applied to usage billed through this model. Populated for the synthetic `auto` model, where requests routed by auto-mode are billed at a reduced rate; absent for concrete models.
        "discountPercent" if is_none => pub discount_percent: Option<i32>,
        /// Billing cost multiplier relative to the base rate
        "multiplier" if is_none => pub multiplier: Option<f64>,
        /// Active server-driven promotion for this model, if any. Present when the model is being promoted with a discount, which may be time-boxed or open-ended.
        "promo" if is_none => pub promo: Option<ModelBillingPromo>,
        /// Token-level pricing information for this model
        "tokenPrices" if is_none => pub token_prices: Option<ModelBillingTokenPrices>,
    }

    /// Metadata describing an enterprise or organization custom model configured in Copilot.
    pub struct ModelCustomModel {
        /// Configured API key name associated with this custom model.
        "keyName" if is_none => pub key_name: Option<String>,
        /// Name of the enterprise or organization that owns this custom model.
        "ownerName" if is_none => pub owner_name: Option<String>,
        /// Type of owner for this custom model, such as `enterprise` or `organization`.
        "ownerType" if is_none => pub owner_type: Option<String>,
        /// Upstream model provider label for this custom model, such as `Azure OpenAI` or `Anthropic`.
        "provider" if is_none => pub provider: Option<String>,
    }

    /// A service-published message about a model, carrying a stable machine-readable code alongside human-readable text.
    pub struct ModelMessage {
        /// Stable machine-readable identifier for the message, such as `client_version_deprecated`. Hosts can key custom presentation off this; unrecognized codes should fall back to displaying `message`.
        "code" => pub code: String,
        /// Human-readable message text intended for display to the user.
        "message" => pub message: String,
    }

    /// Policy state (if applicable)
    pub struct ModelPolicy {
        /// Current policy state for this model
        "state" => pub state: ModelPolicyState,
        /// Usage terms or conditions for this model
        "terms" if is_none => pub terms: Option<String>,
    }

    /// Service-published warning text that hosts should display when presenting a model.
    pub struct ModelWarningText {
        /// Data-retention warning for the model. The text may contain Markdown links and should be rendered as Markdown when supported.
        "dataRetention" if is_none => pub data_retention: Option<String>,
    }

    /// Copilot model metadata, including identifier, display name, capabilities, policy, billing, reasoning efforts, and picker categories.
    pub struct Model {
        /// Billing information
        "billing" if is_none => pub billing: Option<ModelBilling>,
        /// Model capabilities and limits
        "capabilities" => pub capabilities: ModelCapabilities,
        /// Enterprise or organization custom model metadata supplied by CAPI when the model is a configured custom model. Omitted for standard Copilot models.
        "customModel" if is_none => pub custom_model: Option<ModelCustomModel>,
        /// Default reasoning effort level (only present if model supports reasoning effort)
        "defaultReasoningEffort" if is_none => pub default_reasoning_effort: Option<String>,
        /// Model identifier (e.g., "claude-sonnet-4.5")
        "id" => pub id: String,
        /// Informational notices the service published for this model, such as an upcoming change or a recommended alternative. Present only when the service published at least one notice. Hosts should surface these without implying anything is wrong with the model.
        "infoMessages" if is_none => pub info_messages: Option<Vec<ModelMessage>>,
        /// Issues reported for this model by the service or runtime, such as `missing_tool_calls` when a custom model does not support tool calling. Present only when at least one issue applies.
        "issues" if is_none => pub issues: Option<Vec<ModelMessage>>,
        /// Provider-supplied model metadata. Keys and JSON-compatible values are preserved unchanged. This is factual metadata published by the model provider; it carries no picker or UX semantics.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// Model capability category for grouping in the model picker
        "modelPickerCategory" if is_none => pub model_picker_category: Option<ModelPickerCategory>,
        /// Relative cost tier for token-based billing users
        "modelPickerPriceCategory" if is_none => pub model_picker_price_category: Option<ModelPickerPriceCategory>,
        /// Display name
        "name" => pub name: String,
        /// Policy state (if applicable)
        "policy" if is_none => pub policy: Option<ModelPolicy>,
        /// The native model provider that produced this model, as a neutral reference (opaque id, human-readable label, and provider kind). Preserved by `session.model.list` and `server.models.list` when supplied by the catalog producer; omitted for unattributed and configured BYOK models. This identifies the model source, not an account or agent harness.
        "provider" if is_none => pub provider: Option<ModelProviderRef>,
        /// Context-window tiers this model offers, when the provider advertises them independently of tiered token pricing. Copilot models carry their tiers in `billing.tokenPrices`; a provider that has no pricing to publish (an agent host reached over AHP, for example) declares them here instead, so the model picker can still offer the tier toggle.
        "supportedContextTiers" if is_none => pub supported_context_tiers: Option<Vec<String>>,
        /// Supported reasoning effort levels (only present if model supports reasoning effort)
        "supportedReasoningEfforts" if is_none => pub supported_reasoning_efforts: Option<Vec<String>>,
        /// Service tiers this model accepts in addition to the standard tier, for example `flex`. Absent when the model advertises none.
        #[doc = experimental_type_docs!()]
        "supportedServiceTiers" if is_none => pub supported_service_tiers: Option<Vec<String>>,
        /// `true` for a utility model the runtime recognizes: a session on it sends every request as background work. Hosts can run background work, such as titles or summaries, in a session on a utility model. Present only when `models.list` was called with `includeUtilityModels: true`.
        "utility" if is_none => pub utility: Option<bool>,
        /// Model vendor as the Copilot API reports it, for example "Anthropic" or "Azure OpenAI". Open vocabulary, passed through unchanged. It can name the vendor that serves the model instead of the one that built it, or a label that is not a vendor, such as "Experimental". Absent when the Copilot API reports no vendor.
        "vendor" if is_none => pub vendor: Option<String>,
        /// Warnings the service published for this model, such as a deprecated client version. Present only when the service published at least one warning. The model remains usable; hosts should surface these as advisory rather than blocking.
        "warningMessages" if is_none => pub warning_messages: Option<Vec<ModelMessage>>,
        /// Warning text the service requires hosts to surface for this model. Present only when the service published at least one warning.
        "warningText" if is_none => pub warning_text: Option<ModelWarningText>,
    }

    /// Default resolution only needs the catalog billing multiplier.
    pub struct ModelDefaultResolutionBilling {
        /// Cost multiplier used by the default ordering.
        "multiplier" if is_none => pub multiplier: Option<f64>,
    }

    /// A captured catalog advisory. Unknown fields do not affect model resolution.
    pub struct ModelDefaultResolutionIssue {
        /// Advisory code. Missing or non-string input reads as an empty string.
        "code" if is_none => pub code: Option<String>,
        /// Advisory text. Missing or non-string input reads as an empty string.
        "message" if is_none => pub message: Option<String>,
    }

    /// Policy state from the caller's catalog.
    pub struct ModelDefaultResolutionPolicy {
        /// Model policy state, when supplied.
        "state" if is_none => pub state: Option<String>,
    }

    /// Directory supplied by a host for a repository policy read.
    pub(crate) struct ModelGetRepositoryPolicyRequest {
        /// Host directory to inspect. Missing or empty means deny all, not the session directory.
        #[doc(hidden)]
        "cwd" if is_none => pub(crate) cwd: Option<String>,
    }

    /// Repository restrictions without the session's separate host allowlist.
    pub(crate) struct RepositoryAllowedModelPolicy {
        /// Replacement for a restricted model, when the policy specifies one.
        #[doc(hidden)]
        "fallbackModel" if is_none => pub(crate) fallback_model: Option<String>,
        /// Allowed model identifier patterns.
        #[doc(hidden)]
        "globs" => pub(crate) globs: Vec<String>,
        /// Policy origin: default, local, or empty.
        #[doc(hidden)]
        "source" => pub(crate) source: String,
        /// Runtime display label for the policy origin.
        #[doc(hidden)]
        "sourceLabel" => pub(crate) source_label: String,
    }

    /// Repository policy and the runtime's process-wide missing-directory notice.
    pub(crate) struct ModelGetRepositoryPolicyResult {
        /// Canonical repository restrictions for the supplied directory.
        #[doc(hidden)]
        "policy" => pub(crate) policy: RepositoryAllowedModelPolicy,
        /// Missing-directory notice, returned only once per runtime process.
        #[doc(hidden)]
        "warning" if is_none => pub(crate) warning: Option<String>,
    }

    /// A caller-owned catalog and the model whose policy is requested.
    pub(crate) struct ModelSelectionSnapshot {
        /// Ordered catalog entries, such as the list from `session.model.list` or `models.list`.
        /// All entries must be valid. Duplicate identifiers use the first entry.
        /// An entry without raw `capabilities.supports.reasoning_effort` uses its
        /// `supportedReasoningEfforts` and `defaultReasoningEffort` when present.
        "catalog" => pub catalog: Vec<serde_json::Value>,
        /// Model identifier to resolve against the catalog.
        "modelId" => pub model_id: String,
    }

    /// Filesystem and environment context used to resolve model-picker settings.
    pub struct ModelPickerSettingsContext {
        /// Optional Copilot configuration directory containing persisted settings.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Environment variables consulted while resolving model-picker settings.
        "environment" => pub environment: serde_json::Value,
        /// User home directory used when resolving persisted settings.
        "homeDirectory" => pub home_directory: String,
    }

    /// The final status of one Copilot Free activation.
    pub(crate) struct ModelListWatchActivationStatus {
        /// Catalog attempts that the activation made.
        "attempts" => pub attempts: i64,
        /// Milliseconds since the activation started.
        "durationMs" => pub duration_ms: i64,
        /// First listed model on success.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Copilot feature settings page on timeout.
        "settingsUrl" if is_none => pub settings_url: Option<String>,
        /// Status kind.
        #[doc(hidden)]
        "type" => pub(crate) r#type: ModelListWatchActivationStatusType,
    }

    /// A failed catalog request, as the runtime presents it.
    pub(crate) struct ModelListWatchError {
        /// Sanitized message for display.
        "message" => pub message: String,
        /// Structured provider error, when the runtime recognized one.
        "wireErrorJson" if is_none => pub wire_error_json: Option<String>,
    }

    /// One model-list result for a watch.
    pub(crate) struct ModelListWatchOutcome {
        /// Auto routing metadata for the account.
        "auto" if is_none => pub auto: Option<serde_json::Value>,
        /// True on a list that predates the session's Copilot credentials and has no owner yet.
        "awaitingCopilotAuth" if is_none => pub awaiting_copilot_auth: Option<bool>,
        /// Whether dynamic Auto tiers are enabled for the session.
        "dynamicAutoTiers" if is_none => pub dynamic_auto_tiers: Option<bool>,
        /// Failure details. Present on error.
        #[doc(hidden)]
        "error" if is_none => pub(crate) error: Option<ModelListWatchError>,
        /// Available models, with the same entries as `session.model.list`. Present on success.
        "list" if is_none => pub list: Option<Vec<serde_json::Value>>,
        /// Cost categories for the full catalog, as `id` and `priceCategory` pairs.
        "modelPriceCategories" if is_none => pub model_price_categories: Option<Vec<serde_json::Value>>,
        /// Quota snapshots keyed by quota type.
        "quotaSnapshots" if is_none => pub quota_snapshots: Option<serde_json::Value>,
        /// Login of the account whose credentials listed the catalog.
        "resolvedAuthLogin" if is_none => pub resolved_auth_login: Option<String>,
        /// Outcome kind.
        #[doc(hidden)]
        "type" => pub(crate) r#type: ModelListWatchOutcomeType,
    }

    /// A model-list outcome that the runtime published for the watch's current generation.
    pub(crate) struct ModelListWatchPublication {
        /// Decimal watch generation of the outcome.
        "generation" => pub generation: String,
        /// Published outcome.
        #[doc(hidden)]
        "outcome" => pub(crate) outcome: ModelListWatchOutcome,
    }

    /// The runtime's classification and explanation of a model authorization failure.
    pub struct ModelLoadAuthorizationError {
        /// Authorization failure classification, such as trial-paused or not-authorized.
        "kind" => pub kind: String,
        /// The runtime's explanation of the authorization failure.
        "message" => pub message: String,
    }

    /// Adapter-declared policy that tells clients whether discovery may run automatically.
    pub struct ModelProviderAutomaticDiscoveryPolicy {
        /// Whether automatic discovery is allowed, limited to configured providers, or explicit-only.
        "mode" => pub mode: ModelProviderAutomaticDiscoveryMode,
        /// Maximum network scope used by this adapter during discovery.
        "networkScope" => pub network_scope: ModelProviderDiscoveryNetworkScope,
        /// True when discovery requires non-null caller input. Omission or null is rejected before adapter execution. When false, omitted or null input selects adapter defaults without schema validation.
        "requiresInput" => pub requires_input: bool,
        /// True when the adapter must be enabled by a trusted owner, such as a trusted extension, before automatic discovery may run.
        "requiresTrust" => pub requires_trust: bool,
    }

    /// An operation supported by a model-provider adapter.
    pub struct ModelProviderAdapterOperationDescriptor {
        /// Optional self-contained JSON Schema Draft 7 for non-null discovery input. Only supported on discover. No external references are resolved. Omitted or null input selects defaults when requiresInput is false. Without a schema, the adapter validates supplied input.
        "inputSchema" if is_none => pub input_schema: Option<serde_json::Value>,
        /// Supported operation name: `discover`, `getStatus`, or `models.list`. Unknown names and duplicate declarations are rejected.
        "name" => pub name: String,
    }

    /// Contributor attribution, independent of routing identity and authorization.
    pub struct ModelProviderAttribution {
        /// Human-readable contributor name, not the adapter display name.
        "ownerDisplayName" if is_none => pub owner_display_name: Option<String>,
        /// Stable contributor identifier. Required and nonblank for extension, plugin, and custom sources; optional for built-in and configured sources. Does not grant authority.
        "ownerId" if is_none => pub owner_id: Option<String>,
        /// Kind of component that supplied the adapter. Attribution does not confer authority.
        "source" => pub source: ModelProviderProvenanceSource,
    }

    /// A normalized model-provider adapter in the session's effective catalog.
    pub struct ModelProviderAdapterDescriptor {
        /// Stable opaque identity for routing to this adapter. Unique in the effective catalog, independent of live registration generations.
        "adapterId" => pub adapter_id: String,
        /// Adapter-declared policy for passive and automatic discovery.
        "automaticDiscovery" => pub automatic_discovery: ModelProviderAutomaticDiscoveryPolicy,
        /// Human-readable provider name.
        "displayName" => pub display_name: String,
        /// Operations supported by this provider adapter.
        "operations" => pub operations: Vec<ModelProviderAdapterOperationDescriptor>,
        /// Attribution for the adapter itself.
        "provenance" => pub provenance: ModelProviderAttribution,
        /// Descriptive provider family, such as `ollama`. Different adapters may have the same family; use adapterId for routing.
        "providerKind" => pub provider_kind: String,
    }

    /// Serializable reference to a discovered provider instance.
    pub struct ModelProviderInstanceReference {
        /// Stable opaque identity of the adapter that owns this reference. Must be present in the target session's effective catalog.
        "adapterId" => pub adapter_id: String,
        /// Stable instance identifier derived by the provider adapter, such as `ollama:{normalizedEndpoint}`.
        "id" => pub id: String,
        /// Absolute provider management URI. The adapter validates normalization, supported schemes, and permission to access it against its bound configuration; a reference does not grant authority.
        "managementEndpoint" => pub management_endpoint: String,
        /// Descriptive provider family. Must match the selected adapter; not a routing key.
        "providerKind" => pub provider_kind: String,
    }

    /// A normalized model-provider instance discovered by the runtime.
    pub struct ModelProviderInstance {
        /// Human-readable instance name.
        "displayName" => pub display_name: String,
        /// Inference API endpoint when the provider exposes one separately from its management endpoint.
        "inferenceEndpoint" if is_none => pub inference_endpoint: Option<String>,
        /// Transport to use for inference against this instance.
        "inferenceTransport" if is_none => pub inference_transport: Option<ProviderEndpointTransport>,
        /// Provider family to use for inference against this instance.
        "inferenceType" if is_none => pub inference_type: Option<ProviderEndpointType>,
        /// Wire API to use for inference against this instance, when required by the provider family.
        "inferenceWireApi" if is_none => pub inference_wire_api: Option<ProviderEndpointWireApi>,
        /// Attribution for the adapter that produced this instance.
        "provenance" => pub provenance: ModelProviderProvenance,
        /// Self-contained reference for subsequent provider operations.
        "reference" => pub reference: ModelProviderInstanceReference,
    }

    /// Selected model facts captured before resolution.
    pub struct ModelResolveSelectionCurrent {
        /// Selected model ID.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Selected provider ID.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Selected reasoning effort.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Host environment fields that affect model selection.
    pub struct ModelResolveSelectionEnvironment {
        /// Agent model from the environment.
        "agentModel" if is_none => pub agent_model: Option<String>,
        /// Whether alternate providers are enabled.
        "altProvidersEnabled" => pub alt_providers_enabled: bool,
        /// Model from the environment.
        "model" if is_none => pub model: Option<String>,
    }

    /// User settings that affect model selection.
    pub struct ModelResolveSelectionSettings {
        /// Saved reasoning effort.
        "effortLevel" if is_none => pub effort_level: Option<String>,
        /// Saved model ID.
        "model" if is_none => pub model: Option<String>,
        /// Saved provider ID.
        "modelProviderId" if is_none => pub model_provider_id: Option<String>,
    }

    /// Runtime policy for one cached catalog entry.
    pub(crate) struct ModelSelectionCatalogEntry {
        /// Whether this entry survives selection exclusions and runtime allowed-model policy before categorization.
        "admitted" => pub admitted: bool,
        /// Default reasoning effort, when a reasoning choice exists.
        "defaultReasoningEffort" if is_none => pub default_reasoning_effort: Option<String>,
        /// Whether this identity executes a Fusion workflow.
        "fusion" => pub fusion: bool,
        /// Whether this source participates after catalog exclusions and registered-model deduplication.
        /// This precedes selection exclusions and allowed-model policy.
        "includedInCatalog" => pub included_in_catalog: bool,
        /// Raw model metadata, using the catalog's capability and billing field names.
        /// This contains catalog data only, never authentication or session state.
        "metadata" => pub metadata: serde_json::Value,
        /// Model identity.
        "modelId" => pub model_id: String,
        /// Premium-request multiplier for this exact catalog entry.
        "multiplier" => pub multiplier: f64,
        /// Whether runtime policy requires user enablement for this catalog entry.
        "needsEnablement" => pub needs_enablement: bool,
        /// Provider identity, when the catalog qualifies the model.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Entitled reasoning choices, empty when the runtime controls reasoning per turn.
        "reasoningEfforts" => pub reasoning_efforts: Vec<String>,
        /// Runtime reasoning control kind: reasoning or effort.
        "reasoningPickerType" => pub reasoning_picker_type: String,
        /// Whether this identity routes to a concrete model per turn.
        "routing" => pub routing: bool,
        /// Whether default-context pricing may include the one-hour cache write price.
        "showOneHourCacheWritePriceDefault" => pub show_one_hour_cache_write_price_default: bool,
        /// Whether long-context pricing may include the one-hour cache write price.
        "showOneHourCacheWritePriceLong" => pub show_one_hour_cache_write_price_long: bool,
    }

    /// Runtime categorization for an unavailable model, including absent catalog identities.
    pub(crate) struct ModelSelectionCatalogUnavailable {
        /// Source index into models, omitted for synthetic subscription entries.
        "catalogIndex" if is_none => pub catalog_index: Option<i64>,
        /// Model identity.
        "id" => pub id: String,
        /// Premium-request multiplier.
        "multiplier" => pub multiplier: f64,
        /// Catalog name, or the built-in identity when no catalog entry exists.
        "name" => pub name: String,
        /// Token billing price category, when known.
        "priceCategory" if is_none => pub price_category: Option<String>,
        /// Runtime availability reason.
        "reason" => pub reason: String,
        /// Runtime policy reason description.
        "reasonLabel" => pub reason_label: String,
    }

    pub struct ModelSwitchConfirmation {
        /// Current conversation token count before switching models.
        "currentTokens" => pub current_tokens: f64,
        /// Display name of the model whose compacted form of the earlier conversation the target model cannot read, present only when switching first needs that model to rewrite it as a text summary, which takes one extra model request. Resubmit the switch with compactionDecision set to compact to rewrite it and switch, or to cancel to keep the current model and history.
        "historyConversionModelDisplayName" if is_none => pub history_conversion_model_display_name: Option<String>,
        /// Effective prompt-token limit with the target model's long_context tier, present only when that tier can fit the conversation and managed policy permits it. Resubmit the switch with contextTier set to long_context to avoid compaction.
        "longContextLimit" if is_none => pub long_context_limit: Option<f64>,
        /// Target model token limit used by the compaction preflight.
        "targetLimit" => pub target_limit: f64,
        /// Display name of the model that requires compaction confirmation.
        "targetModelDisplayName" => pub target_model_display_name: String,
    }

    /// Next Action Prediction session policy. Omitted or null fields keep their values on update; use false to disable a switch. The `suggest*` switches turn off only automatic suggestions, never a `suggest` request.
    pub struct NextActionPredictionOptions {
        /// In autopilot mode, answer the agent's `ask_user` questions with the suggested reply; defaults to false.
        "answerQuestions" if is_none => pub answer_questions: Option<bool>,
        /// In autopilot mode, apply suggested steers to the running turn; defaults to false.
        "applySteers" if is_none => pub apply_steers: Option<bool>,
        /// Turns suggestions on where policy and the rollout allow them; defaults to false.
        "enabled" if is_none => pub enabled: Option<bool>,
        /// Suggest answers to the agent's `ask_user` questions; defaults to true.
        "suggestAnswers" if is_none => pub suggest_answers: Option<bool>,
        /// Suggest a response to the agent's plan review; defaults to true.
        "suggestPlanReviews" if is_none => pub suggest_plan_reviews: Option<bool>,
        /// Redraft the suggested reply when the user pauses typing; defaults to true.
        "suggestRedrafts" if is_none => pub suggest_redrafts: Option<bool>,
        /// Suggest a reply when the agent hands back; defaults to true.
        "suggestReplies" if is_none => pub suggest_replies: Option<bool>,
        /// Suggest steers while the agent works; defaults to true.
        "suggestSteers" if is_none => pub suggest_steers: Option<bool>,
        /// The user's consent to read their Work IQ mail, chats and meetings; defaults to false.
        "workIq" if is_none => pub work_iq: Option<bool>,
    }

    /// External tool call of the session or one of its sub-agents that is still waiting for session.tools.handlePendingToolCall.
    pub struct PendingExternalToolRequest {
        /// Sub-agent instance identifier (the envelope agentId of its events) of the agent that issued the call; absent for calls issued by the root agent
        "agentId" if is_none => pub agent_id: Option<String>,
        /// Arguments to pass to the external tool
        "arguments" if is_none => pub arguments: Option<serde_json::Value>,
        /// Stable identity of the provider that offered the tool, for hosts that route extension-owned tools by provider
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Request ID to pass to session.tools.handlePendingToolCall
        "requestId" => pub request_id: RequestId,
        /// Tool call ID assigned to this external tool invocation
        "toolCallId" => pub tool_call_id: String,
        /// Name of the external tool to invoke
        "toolName" => pub tool_name: String,
    }

    /// Who answered a prompt and how. A label saying a person answered (`source` `human_response`) gives the answer human authority for Assisted Permissions: for permission prompts it becomes `permission.completed.decisionSource`, and with `responseCapability` `interactive` it also covers `ask_user`, user-input and plan-review answers. The runtime accepts that claim only from the session's authenticated owning, non-extension connection, the in-process host, or a Mission Control answer the session owner wrote; any other answer settles without it. Other fields attribute the decision in telemetry.
    pub struct PermissionDecisionContext {
        /// Disposition of the permission request as observed by the responding client.
        "outcome" => pub outcome: PermissionDecisionOutcome,
        /// Whether the responding client could ask a user interactively, was running headlessly, or had no response path. Omit when the client cannot determine this authoritatively.
        "responseCapability" if is_none => pub response_capability: Option<PermissionResponseCapability>,
        /// Controlled reason or actor responsible for the response.
        "source" => pub source: PermissionDecisionSource,
        /// Client surface that submitted the response.
        "surface" => pub surface: PermissionDecisionSurface,
        /// Optional user-authored explanation of this decision, independent of approval scope. Collected for accepted human responses to Assisted Permissions prompts: in restricted telemetry, or, when the prompt's `assistedApproval.userFeedbackUpload` is true, uploaded to GitHub with the redacted session event log after the user consents. Never persisted in session history, sent to the agent or judge, or used to create approval rules. Existing rejection feedback is separate.
        "userFeedback" if is_none => pub user_feedback: Option<String>,
    }

    /// A single todo row read from the session SQL `todos` table. All fields are optional because the SQL schema is best-effort and the agent may not have populated every column.
    pub struct PlanSqlTodosRow {
        /// Todo creation time, as stored by the session SQL schema's `datetime('now')` default: `YYYY-MM-DD HH:MM:SS` in UTC. Lets clients attribute todos to the work item that created them (e.g. scoping a goal's progress to the todos it produced) rather than to the whole session.
        "createdAt" if is_none => pub created_at: Option<String>,
        /// Todo description.
        "description" if is_none => pub description: Option<String>,
        /// Todo identifier.
        "id" if is_none => pub id: Option<String>,
        /// Todo status.
        "status" if is_none => pub status: Option<String>,
        /// Todo title.
        "title" if is_none => pub title: Option<String>,
    }

    /// A single dependency edge read from the session SQL `todo_deps` table, indicating that one todo must complete before another.
    pub struct PlanSqlTodoDependency {
        /// ID of the todo it depends on.
        "dependsOn" => pub depends_on: String,
        /// ID of the todo that has the dependency.
        "todoId" => pub todo_id: String,
    }

    /// Session plugin metadata, with name, optional display name, marketplace, optional version, and enabled state.
    pub struct Plugin {
        /// Soft assignment from effective managed settings. This does not mark the plugin as hard-managed.
        "assignment" if is_none => pub assignment: Option<ManagedPluginAssignment>,
        /// Opaque stable identity for a direct plugin source.
        "directSourceId" if is_none => pub direct_source_id: Option<String>,
        /// Optional display name from the plugin manifest. The runtime host reads this value; clients must not read the plugin's local files.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Whether the plugin is currently enabled
        "enabled" => pub enabled: bool,
        /// Opaque plugin identity in this runtime's inventory. Matches global inventory id and MCP effectiveSource.plugin.id for the same plugin. Stable across enablement changes, updates and restarts while the source is unchanged. Session-only plugin identities are scoped to their session; not a cross-host identifier or a mutation argument. Compare the complete value without parsing it. May be absent on older runtimes.
        "id" if is_none => pub id: Option<String>,
        /// Whether this managed desired plugin has an installed or live record.
        "installed" if is_none => pub installed: Option<bool>,
        /// Absolute marketplace directory for a live plugin.
        "installedFrom" if is_none => pub installed_from: Option<String>,
        /// Whether enterprise managed settings control this plugin.
        "managed" if is_none => pub managed: Option<bool>,
        /// Enabled state required by enterprise managed settings.
        "managedDesiredEnabled" if is_none => pub managed_desired_enabled: Option<bool>,
        /// Marketplace the plugin came from
        "marketplace" => pub marketplace: String,
        /// Plugin name
        "name" => pub name: String,
        /// Absolute local directory containing this plugin's resolved content, including disabled installations. Absent when no content directory is resolved. This is the plugin root, not its marketplace directory; clients must not forward it back as an additional plugin.
        "rootPath" if is_none => pub root_path: Option<String>,
        /// Runtime plugin provenance, such as "builtin".
        "source" if is_none => pub source: Option<String>,
        /// True when the signed-in account's GitHub Team assigns this plugin, whatever default enabled state the assignment carries. This reports provenance only: it does not mean the Team installed the plugin or controls whether it is enabled, and the user's own choices still apply. When `managed` is also true, enterprise managed settings decide the plugin's state.
        "team" if is_none => pub team: Option<bool>,
        /// The GitHub repository and full commit SHA from a pinned direct installation. Absent for marketplace, local and unpinned installations.
        "verifiedSource" if is_none => pub verified_source: Option<InstalledPluginVerifiedSource>,
        /// Installed version
        "version" if is_none => pub version: Option<String>,
    }

    /// Runtime activation and source for a directory-backed marketplace plugin.
    pub struct PluginMarketplaceLiveState {
        /// Whether this plugin is active in the session's current policy context.
        "enabled" => pub enabled: bool,
        /// The configured directory marketplace that supplies this plugin.
        "installedFrom" => pub installed_from: String,
    }

    /// A partial catalog failure. Other marketplace results remain available.
    pub struct PluginMarketplaceSearchError {
        /// Explanation of the failure.
        "error" => pub error: String,
        /// Marketplace name, or "*" for a failure shared by the search.
        "marketplace" => pub marketplace: String,
        /// "installed-inventory" means installation state is unavailable and must not drive installation controls.
        "scope" if is_none => pub scope: Option<String>,
    }

    /// A diagnostic from plugin policy resolution.
    pub(crate) struct PluginPolicyDiagnostic {
        /// Diagnostic severity: debug, info, warning, or error.
        "level" => pub level: String,
        /// Diagnostic text for the host's private log.
        "message" => pub message: String,
    }

    /// Context used for effective plugin resolution.
    pub struct UIPluginActivationContext {
        /// Repository root, when present.
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Working directory requested by the caller.
        "requestedWorkingDirectory" => pub requested_working_directory: String,
        /// Working directory used by the resolver.
        "resolvedWorkingDirectory" => pub resolved_working_directory: String,
        /// Settings root used by the resolver.
        "settingsRoot" => pub settings_root: String,
        /// Whether repository plugin inputs are trusted.
        "trusted" => pub trusted: bool,
        /// Root covered by workspace trust, when present.
        "trustRoot" if is_none => pub trust_root: Option<String>,
        /// Runtime source of the trust decision.
        "trustSource" => pub trust_source: String,
    }

    /// Source and reason for a plugin activation decision.
    pub struct UIPluginActivationDecision {
        /// Whether the plugin is active.
        "active" => pub active: bool,
        /// Whether the inventory entry comes from persistent configuration.
        "persisted" => pub persisted: bool,
        /// Installed plugin descriptor.
        "plugin" => pub plugin: InstalledPlugin,
        /// Runtime explanation of the decision.
        "reason" => pub reason: String,
        /// Configuration layer that selected the plugin.
        "source" if is_none => pub source: Option<String>,
    }

    /// A plugin resolution warning ready for display.
    pub struct UIPluginActivationWarning {
        /// Expected plugin directory, when present.
        "expectedDir" if is_none => pub expected_dir: Option<String>,
        /// Warning classification.
        "kind" => pub kind: String,
        /// Configuration layer.
        "layer" => pub layer: String,
        /// Marketplace name.
        "marketplace" => pub marketplace: String,
        /// Marketplace directory.
        "marketplaceDir" => pub marketplace_dir: String,
        /// Human-readable warning.
        "message" => pub message: String,
        /// Plugin name for a plugin-specific warning.
        "plugin" if is_none => pub plugin: Option<String>,
    }

    /// Effective plugin activation resolved by the runtime.
    pub struct UIPluginActivationSnapshot {
        /// Resolution context.
        "context" => pub context: UIPluginActivationContext,
        /// Identity of the resolved activation.
        "fingerprint" => pub fingerprint: String,
        /// Activation decisions for every considered plugin.
        "inventory" => pub inventory: Vec<UIPluginActivationDecision>,
        /// Active plugin inventory.
        "plugins" => pub plugins: Vec<InstalledPlugin>,
        /// Repository-owned live plugin directories, when known.
        "repositoryLivePluginPaths" if is_none => pub repository_live_plugin_paths: Option<Vec<String>>,
        /// Classification of a failed resolution, when present.
        "resolutionFailure" if is_none => pub resolution_failure: Option<String>,
        /// Marketplace resolution warnings.
        "warnings" => pub warnings: Vec<UIPluginActivationWarning>,
    }

    /// Current status of the session's runtime-owned pull request automation controller.
    pub struct PrAutoStatusResult {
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

    /// Short-lived, rotating credential the caller must send on every request, in addition to `apiKey` if one is present. Omitted when the endpoint does not require one.
    pub struct ProviderSessionToken {
        /// When the token expires, if known. Callers should refresh by calling `getEndpoint` again before this time, or reactively on any 401/403 response from `baseUrl`.
        "expiresAt" if is_none => pub expires_at: Option<String>,
        /// HTTP header name the token must be sent under.
        "header" => pub header: String,
        /// The model the token is bound to, when applicable. When set, the token is only valid for requests against this model.
        "model" if is_none => pub model: Option<String>,
        /// The short-lived token value.
        "token" => pub token: String,
    }

    /// Editable provider settings, without credential values or custom headers.
    pub struct SavedProviderConfigurationProviderInput {
        /// Safe Azure connection settings, including API version.
        "azure" if is_none => pub azure: Option<ProviderConfigAzure>,
        /// Provider endpoint.
        "baseUrl" => pub base_url: String,
        /// Non-secret local model runtime options, such as the WinML device.
        "localModel" if is_none => pub local_model: Option<serde_json::Value>,
        /// Serving product used for attribution.
        "modelProvider" if is_none => pub model_provider: Option<ProviderConfigModelProvider>,
        /// Provider name used to qualify model selection ids.
        "name" => pub name: String,
        /// HTTP or WebSocket transport.
        "transport" if is_none => pub transport: Option<ProviderConfigTransport>,
        /// Provider protocol family.
        "type" if is_none => pub r#type: Option<SavedProviderConfigurationType>,
        /// OpenAI-compatible wire API.
        "wireApi" if is_none => pub wire_api: Option<ProviderConfigWireApi>,
    }

    /// User-facing pending queue entry, with kind and display text for a queued message, slash command, or model change.
    pub struct QueuePendingItems {
        /// Agent mode stored on this queued entry, as stamped when it was enqueued. Items without an explicit mode report interactive. This is not necessarily the mode that will constrain the turn: a plan or autopilot session applies its own write gate, continuation loop and permission posture to every drained item regardless of the mode stored here.
        "agentMode" => pub agent_mode: SendAgentMode,
        /// Human-readable text to display for this queue entry in the UI
        "displayText" => pub display_text: String,
        /// Stable opaque id for the canonical queued item. Batch rows share one id.
        "id" => pub id: String,
        /// Whether this item is a queued user message or a queued slash command / model change
        "kind" => pub kind: QueuePendingItemsKind,
        /// Stable identity of the queued user message. Present for message rows and absent for slash commands and model changes.
        "messageId" if is_none => pub message_id: Option<String>,
        /// Optional source tag associated with this pending queue entry. This is an open string, not authenticated authorship. In particular, `user` does not prove that a person typed the message. If the source is absent or unrecognized, consumers must not infer human or agent authorship and should handle the entry neutrally. Consumers should tolerate future source values.
        "source" if is_none => pub source: Option<String>,
    }

    /// The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means.
    pub struct UserSettingsHostContext {
        /// The Copilot configuration directory, when the host set one. Takes precedence over `COPILOT_HOME` and the home directory.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// The host's environment variables. `COPILOT_HOME` is read from here, as are the variables a settings hook may expand.
        "environment" => pub environment: serde_json::Value,
        /// The user's home directory, used when neither a configuration directory nor `COPILOT_HOME` is set.
        "homeDirectory" => pub home_directory: String,
    }

    /// A stored Markdown research report in the bound session's authoritative state directory.
    pub struct ResearchStoredReport {
        /// The full report path on the runtime host.
        "filePath" => pub file_path: String,
        /// The file name without its final .md extension.
        "id" => pub id: String,
        /// The file modification time as a UTC ISO timestamp.
        "timestamp" => pub timestamp: String,
        /// The identifier with hyphens replaced by spaces.
        "topic" => pub topic: String,
    }

    /// Credential-injection capability flags applied while the sandbox is enabled. For the same capability independent of sandboxing, and matched to the credential's GitHub host, see `shell.credentials`; the two are additive.
    pub struct SandboxConfigAuth {
        /// Whether to authenticate sandboxed gh through the local masking proxy. The child receives a fake GH_TOKEN; its real value is substituted only at github.com, api.github.com and uploads.github.com (github.com because gh repo clone authenticates git through gh auth git-credential). The repository's GitHub account takes precedence over the Copilot login. Default: false (opt-in).
        "gh" if is_none => pub gh: Option<bool>,
        /// Whether to authenticate sandboxed HTTPS git through the local masking proxy. The child receives a fake `http.<url>.extraheader`; the real Authorization header is substituted only at its original HTTPS host, port, and repository path scope. github.com uses the Copilot token; other forges use credentials resolved from the user's own helper on the host. Default: false (opt-in).
        "git" if is_none => pub git: Option<bool>,
    }

    /// Destinations authorized to receive one masked environment credential.
    pub struct SandboxMaskedEnvVar {
        /// Nonempty list of HTTPS injection hostnames or *.example.com patterns. Bare * is not accepted. These grants never override the sandbox network policy. Values in plaintext HTTP requests, URLs, bodies, encoded credentials, and signed requests are not substituted.
        "injectHosts" => pub inject_hosts: Vec<String>,
    }

    /// Whole-value environment credential masking for sandboxed children.
    pub struct SandboxCredentialsConfig {
        /// Environment variable names and their HTTPS injection destinations. Absent variables stay absent. No real values or sentinels are stored in this map.
        "envVars" => pub env_vars: HashMap<String, SandboxMaskedEnvVar>,
    }

    /// Platform-specific filesystem rules appended to the common filesystem lists when the execution host matches that OS.
    pub struct SandboxConfigUserPolicyFilesystemPlatform {
        /// Paths explicitly denied on this execution OS.
        "deniedPaths" if is_none => pub denied_paths: Option<Vec<String>>,
        /// Paths granted enumerate-only access on this execution OS. Honored only on Windows hosts with the `filesystem_enumeration` capability; ignored elsewhere.
        "enumeratePaths" if is_none => pub enumerate_paths: Option<Vec<String>>,
        /// Paths granted read-only access on this execution OS.
        "readonlyPaths" if is_none => pub readonly_paths: Option<Vec<String>>,
        /// Paths granted read/write access on this execution OS.
        "readwritePaths" if is_none => pub readwrite_paths: Option<Vec<String>>,
    }

    /// Sparse per-execution-OS filesystem path branches merged after the common lists before policy composition.
    pub struct SandboxConfigUserPolicyFilesystemPlatforms {
        /// Filesystem rules applied when the execution host is Linux (including native WSL runtimes).
        "linux" if is_none => pub linux: Option<SandboxConfigUserPolicyFilesystemPlatform>,
        /// Filesystem rules applied when the execution host is macOS.
        "macos" if is_none => pub macos: Option<SandboxConfigUserPolicyFilesystemPlatform>,
        /// Filesystem rules applied when the execution host is Windows.
        "windows" if is_none => pub windows: Option<SandboxConfigUserPolicyFilesystemPlatform>,
    }

    /// Filesystem rules to merge into the base policy.
    pub struct SandboxConfigUserPolicyFilesystem {
        /// Paths explicitly denied.
        "deniedPaths" if is_none => pub denied_paths: Option<Vec<String>>,
        /// Paths granted enumerate-only access: sandboxed commands can list these directories without reading the files in them. Honored only on Windows hosts with the `filesystem_enumeration` capability; ignored elsewhere. An entry at or under a read-only, read-write, or denied path is ignored, so it never narrows a grant or reopens a denial.
        "enumeratePaths" if is_none => pub enumerate_paths: Option<Vec<String>>,
        /// Optional per-execution-OS filesystem path branches (`windows`, `linux`, `macos`) appended to the common lists on the matching execution host.
        "platforms" if is_none => pub platforms: Option<SandboxConfigUserPolicyFilesystemPlatforms>,
        /// Paths granted read-only access.
        "readonlyPaths" if is_none => pub readonly_paths: Option<Vec<String>>,
        /// Paths granted read/write access.
        "readwritePaths" if is_none => pub readwrite_paths: Option<Vec<String>>,
    }

    /// HTTP proxy configuration for sandboxed traffic.
    pub struct SandboxConfigUserPolicyNetworkProxy {
        /// Optional password for proxy authentication, combined with the URL at spawn time. The persisted value may be a literal password, a `${secret:…}` reference resolved from the OS keychain, or a `${VAR}`/`$VAR` environment reference; it is resolved just before the sandboxed process routes through the proxy. The /sandbox dialog stores a real password in the OS keychain and persists only a `${secret:…}` placeholder (never plaintext in settings.json); the field is masked in the dialog and redacted by /settings show.
        "password" if is_none => pub password: Option<String>,
        /// Proxy URL (e.g. http://proxy.example.com:8080). The port is optional and defaults to the scheme's standard port when omitted; an explicit port must be between 1 and 65535. Credentials must not be embedded here — a `user:pass@` authority is rejected; put them in the separate `username`/`password` fields. A credential-free http:// loopback proxy URL is routed through the localhost proxy automatically; loopback covers localhost and any *.localhost subdomain, the whole 127.0.0.0/8 range, ::1, and IPv4-mapped loopback (::ffff:127.0.0.1). An https:// URL, or one with a username/password set, is used as-is.
        "url" => pub url: String,
        /// Optional username for proxy authentication. Combined with the URL (and `password`) into `user:pass@host` when the sandboxed process routes through the proxy.
        "username" if is_none => pub username: Option<String>,
    }

    /// Network rules to merge into the base policy.
    pub struct SandboxConfigUserPolicyNetwork {
        /// Destinations allowed through the built-in sandbox proxy. Supports hostnames, IP addresses, IPv4/IPv6 CIDRs (10.0.0.0/8, fd00::/8), and *.example.com for strict subdomains. CIDR host bits must be zero; invalid entries suggest the network address. Within each nonempty list, matching names or addresses are alternative grants; every user and managed list must permit every resolved address. Empty lists add no restriction. Host rules never override outbound or local-network toggles. An upstream proxy owns DNS: CIDR-only grants cannot authorize unresolved names, and address denials cannot constrain its resolver.
        "allowedHosts" if is_none => pub allowed_hosts: Option<Vec<String>>,
        /// Whether host-local destinations, including loopback and unspecified addresses, are allowed. Private networks follow outbound and host rules. Host rules still apply.
        "allowLocalNetwork" if is_none => pub allow_local_network: Option<bool>,
        /// Whether outbound network destinations, including private networks, are allowed. Host-loopback access is controlled separately by allowLocalNetwork. Host rules still apply.
        "allowOutbound" if is_none => pub allow_outbound: Option<bool>,
        /// Destinations denied by the built-in sandbox proxy. Deny overrides allowedHosts, including CIDR denials against allowed names and their resolved addresses. Supports exact IPs and IPv4/IPv6 CIDRs with zero host bits. A denied domain also denies its subdomains; *.example.com matches strict subdomains, and * denies every host. With upstream-owned DNS, address denials cannot constrain remotely resolved names.
        "blockedHosts" if is_none => pub blocked_hosts: Option<Vec<String>>,
        /// Absolute paths of PEM files holding public CA certificates to trust, in addition to the system roots, for sandboxed traffic that passes through the built-in proxy. Use this for a local developer proxy that intercepts TLS. The proxy verifies its upstream proxy and the destinations behind it against these certificates, and sandboxed commands receive a trust bundle that includes them through NODE_EXTRA_CA_CERTS, SSL_CERT_FILE, REQUESTS_CA_BUNDLE, CURL_CA_BUNDLE and GIT_SSL_CAINFO. Each file must contain at least one CA certificate and no private key; an unreadable, relative or invalid entry stops the launch. A listed CA can vouch for any destination, so add only CAs you trust. Applies only when the built-in proxy is active.
        "extraCaCertificates" if is_none => pub extra_ca_certificates: Option<Vec<String>>,
        /// HTTP(S) proxy for sandboxed traffic. This is the built-in local proxy's upstream: every sandboxed command reaches it through a loopback listener, so credentials stay in the runtime and never reach the child. On Windows the sandbox also needs local network access, because it reaches that listener over host loopback. Configure credentials in the separate username/password fields. The transient local listener URL is never persisted.
        "proxy" if is_none => pub proxy: Option<SandboxConfigUserPolicyNetworkProxy>,
    }

    /// macOS seatbelt-specific options.
    pub struct SandboxConfigUserPolicySeatbelt {
        /// Additional macOS Mach service names or dot-terminated prefixes ending in .* that sandboxed processes may look up.
        "extraMachLookups" if is_none => pub extra_mach_lookups: Option<Vec<String>>,
        /// Additional macOS Mach service names or dot-terminated prefixes ending in .* that sandboxed processes may register globally.
        "extraMachRegisters" if is_none => pub extra_mach_registers: Option<Vec<String>>,
        /// Whether the macOS seatbelt profile may access the keychain.
        "keychainAccess" if is_none => pub keychain_access: Option<bool>,
    }

    /// User-managed sandbox policy fragment merged into the auto-discovered base policy.
    pub struct SandboxConfigUserPolicy {
        /// Additional Windows OS capability names. Default: ["packageQuery"]; set [] to opt out. Only packageQuery is accepted; other names are ignored. Applies to every sandboxed child and its descendants, including sandboxed MCP, LSP and extension processes. Does not grant filesystem access to returned package locations. Managed lists constrain default and requested names by exact intersection; an empty managed list denies all additional capabilities. Ignored on other platforms. Learning-mode capabilities are not accepted.
        "capabilities" if is_none => pub capabilities: Option<Vec<String>>,
        /// Filesystem rules to merge into the base policy.
        "filesystem" if is_none => pub filesystem: Option<SandboxConfigUserPolicyFilesystem>,
        /// Network rules to merge into the base policy.
        "network" if is_none => pub network: Option<SandboxConfigUserPolicyNetwork>,
        /// macOS seatbelt options to merge into the base policy.
        "seatbelt" if is_none => pub seatbelt: Option<SandboxConfigUserPolicySeatbelt>,
    }

    /// Resolved sandbox configuration.
    pub struct SandboxConfig {
        /// Whether to auto-add the current working directory to readwritePaths. Default: true.
        "addCurrentWorkingDirectory" if is_none => pub add_current_working_directory: Option<bool>,
        /// Whether the agent may request that an individual command run outside the sandbox, which the host then approves or denies through the usual permission flow. A host capability flag rather than part of the policy: it is stripped from the effective spawn policy and only has an effect while `enabled` is true. Fail-closed, unlike the opt-out flags on this object: omitting it offers no bypass. Default: false (opt-in).
        "allowBypass" if is_none => pub allow_bypass: Option<bool>,
        /// Whether to auto-grant read access to tool directories discovered on PATH and in toolchain environment variables (GOROOT, JAVA_HOME, VIRTUAL_ENV, and similar), and to common developer-tool caches, config, and toolchains. Writable grants cover scratch caches, the Unix GitHub CLI cache, and Cargo's whole home (~/.cargo or a relocated CARGO_HOME), including its config, credentials.toml, and bin. Set to false to disable every grant listed above; user-installed toolchains and caches then need explicit userPolicy.filesystem readonlyPaths and readwritePaths entries. The working directory (see addCurrentWorkingDirectory), temporary storage (see allowTempStorage), session log paths, and system locations follow their own rules; this setting does not remove them. Default: true (enabled by default; set to false to opt out).
        "allowDevToolAccess" if is_none => pub allow_dev_tool_access: Option<bool>,
        /// Whether to automatically grant read-write access to the system temporary directory: `$TMPDIR` (`/tmp` when unset on Linux, the per-user container on macOS) or `%TEMP%`/`%TMP%` on Windows. Set to false to withhold this runtime-derived grant. On Linux and macOS, hosts can give the session its own scratch directory with userPolicy.filesystem readwritePaths and set `TMPDIR` for the processes that need one. On Windows, sandboxed processes keep the AppContainer's redirected `TEMP` and `TMP`; the runtime does not point those variables at a host-provided scratch directory. Only this grant is removed: the working directory (see addCurrentWorkingDirectory), the session's own files directory, developer-tool grants (see allowDevToolAccess), and every literal readwritePaths and readonlyPaths entry are unaffected, and deniedPaths still apply. SDK hosts can observe this setting in the `github.copilot.sandbox.policy_resolved` OpenTelemetry span event through `github.copilot.sandbox.allow_temp_storage`; the internal `sandbox.decision` record is not part of the public SDK event contract. Resolved paths are included only when content capture is enabled. Default: true (enabled by default; set to false to opt out).
        "allowTempStorage" if is_none => pub allow_temp_storage: Option<bool>,
        /// Credential-injection capability flags.
        "auth" if is_none => pub auth: Option<SandboxConfigAuth>,
        /// Whether the built-in Computer Use MCP server may run outside the sandbox while `enabled` and `sandboxMcpServers` are both true. A host capability flag rather than part of the spawn policy: it is stripped from the effective spawn policy and only has an effect while MCP sandboxing is active. Fail-closed: omitting it disables Computer Use while MCP sandboxing is enabled. Default: false (opt-in).
        "computerUseBypass" if is_none => pub computer_use_bypass: Option<bool>,
        /// Opt-in whole-value environment masking for sandboxed shell, MCP, and LSP children. Configured names get random sentinels; the local proxy substitutes them only in HTTPS request headers at their injection hosts. Approved bypasses skip masking and the sandbox proxy, so bypassed shells may receive the real environment values. Disabled or explicitly opted-out routes are not protected. No credential values are stored in this configuration.
        "credentials" if is_none => pub credentials: Option<SandboxCredentialsConfig>,
        /// Whether sandboxing is enabled for the session.
        "enabled" => pub enabled: bool,
        /// The `sandboxExtensions` counterpart of `managedMcpRoutingLocked`.
        #[doc(hidden)]
        "managedExtensionsRoutingLocked" if is_none => pub(crate) managed_extensions_routing_locked: Option<bool>,
        /// The `sandboxLspServers` counterpart of `managedMcpRoutingLocked`.
        #[doc(hidden)]
        "managedLspRoutingLocked" if is_none => pub(crate) managed_lsp_routing_locked: Option<bool>,
        /// Set by the runtime when a managed policy forced `sandboxMcpServers` on and took the local opt-out away. Provenance rather than policy: it lets a sandbox startup failure point at the administrator instead of a setting the next managed merge would override, and it is ignored when comparing two configs for change. Only the managed merge may set it; a caller-supplied value is stripped.
        #[doc(hidden)]
        "managedMcpRoutingLocked" if is_none => pub(crate) managed_mcp_routing_locked: Option<bool>,
        /// Whether extension processes the session launches are confined by the sandbox. Only an explicit `false` opts out. Ignored while `enabled` is false. Default: true (enabled by default; set to false to opt out).
        "sandboxExtensions" if is_none => pub sandbox_extensions: Option<bool>,
        /// Whether language servers the session launches are confined by the sandbox. Only an explicit `false` opts out. Ignored while `enabled` is false. Default: true (enabled by default; set to false to opt out).
        "sandboxLspServers" if is_none => pub sandbox_lsp_servers: Option<bool>,
        /// Whether MCP servers the session launches are confined by the sandbox. Only an explicit `false` opts out; doing so also lets remote-MCP egress leave the sandbox, so the flag and `enabled` are always read together. While enabled, the built-in Computer Use MCP server is disabled unless `computerUseBypass` is true. Ignored while `enabled` is false. Default: true (enabled by default; set to false to opt out).
        "sandboxMcpServers" if is_none => pub sandbox_mcp_servers: Option<bool>,
        /// User-managed sandbox policy fragment merged into the auto-discovered base policy.
        "userPolicy" if is_none => pub user_policy: Option<SandboxConfigUserPolicy>,
    }

    /// A possible secret-bearing environment variable and optional locally suggested HTTPS injection hosts. This is a draft for user review, not an active grant.
    pub struct SandboxCredentialSuggestion {
        /// Environment variable name. The secret value is never returned.
        "name" => pub name: String,
        /// HTTPS hostnames suggested by a local known-provider mapping. An empty list requires the user to supply injection hosts before adding a masking entry. These suggestions do not allow network access.
        "suggestedInjectHosts" => pub suggested_inject_hosts: Vec<String>,
    }

    /// One local RPC attachment, not the current route for a session ID.
    pub(crate) struct SandboxTransportOwnerLocalRpc {
        /// Identity of the original authenticated attachment.
        "attachId" => pub attach_id: i64,
        /// Original sandbox transport owner discriminator.
        "kind" => pub kind: SandboxTransportOwnerLocalRpcKind,
    }

    /// One AHP connection and its runtime-bound session channel.
    pub(crate) struct SandboxTransportOwnerAhp {
        /// Original sandbox transport owner discriminator.
        "kind" => pub kind: SandboxTransportOwnerAhpKind,
        /// Identity of the original relay connection.
        "relayId" => pub relay_id: i64,
        /// Owner-side session channel bound to the local presentation session.
        "sessionUri" => pub session_uri: String,
    }

    /// Runtime owner and explicit choice that a conditional reset must still match.
    pub struct SandboxSessionChoice {
        /// Runtime incarnation of the session that accepted the settings edit.
        "incarnation" => pub incarnation: i64,
        /// Explicit choice revision from the accepted sandbox snapshot.
        "revision" => pub revision: i64,
    }

    /// A saved provider's editable settings and credential status, never secret values.
    pub struct SavedProviderConfigurationProvider {
        /// Credential availability without disclosing its value.
        "credentialStatus" => pub credential_status: SavedProviderCredentialStatus,
        /// Safe connection settings; commands, headers, credentials, and internal storage metadata are omitted.
        "provider" => pub provider: SavedProviderConfigurationProviderInput,
    }

    /// Scheduled prompt entry with ID, timing (`intervalMs`, `cron`, or `at`), prompt text, recurrence, and next run time.
    pub struct ScheduleEntry {
        /// Absolute fire time (epoch milliseconds) for a one-shot calendar schedule.
        "at" if is_none => pub at: Option<i64>,
        /// 5-field cron expression for a recurring calendar schedule, evaluated in `tz`.
        "cron" if is_none => pub cron: Option<String>,
        /// Display-only label for the prompt as shown in the UI (e.g. `/skill-name` for a skill-invocation schedule). The actual enqueued prompt is `prompt`.
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Sequential id assigned by the runtime within the session. Stable across resumes (rebuilt from the event log).
        "id" => pub id: i64,
        /// Interval between scheduled ticks, in milliseconds (relative-interval schedules).
        "intervalMs" if is_none => pub interval_ms: Option<i64>,
        /// ISO 8601 timestamp when the next tick is scheduled to fire.
        "nextRunAt" => pub next_run_at: String,
        /// Prompt text that gets enqueued on every tick.
        "prompt" => pub prompt: String,
        /// Whether the schedule re-arms after each tick (`/every`) or fires once (`/after`).
        "recurring" => pub recurring: bool,
        /// True for a self-paced (`dynamic`) schedule: no fixed cadence; the model arms each next run via the `manage_schedule` `wakeup` action. `nextRunAt` is model-controlled.
        "selfPaced" if is_none => pub self_paced: Option<bool>,
        /// IANA timezone the `cron` expression is evaluated in.
        "tz" if is_none => pub tz: Option<String>,
    }

    /// Server-side skill metadata, including name, description, source, enabled/invocable state, path, project path, and argument hint.
    pub struct ServerSkill {
        /// Optional freeform hint describing the skill's expected arguments, from the `argument-hint` frontmatter field
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Canonical slash command name used to invoke the skill, without the leading '/'
        "commandName" if is_none => pub command_name: Option<String>,
        /// Description of what the skill does
        "description" => pub description: String,
        /// Whether the skill is currently enabled (based on global config)
        "enabled" => pub enabled: bool,
        /// Unique identifier for the skill
        "name" => pub name: String,
        /// Absolute path to the skill file
        "path" if is_none => pub path: Option<String>,
        /// Opaque identity of the plugin owning this skill. Matches plugins.list().plugins[].id on the same runtime host. Compare the complete value without parsing it. Omitted for non-plugin skills.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// The project path this skill belongs to (only for project/inherited skills)
        "projectPath" if is_none => pub project_path: Option<String>,
        /// Source location type (e.g., project, personal-copilot, plugin, builtin)
        "source" => pub source: SkillSource,
        /// Whether the skill can be invoked by the user as a slash command
        "userInvocable" => pub user_invocable: bool,
    }

    /// One resolved credential owner's selection and credential-free identity.
    pub struct SessionAuthState {
        /// Public identity from the same resolved account. Contains no credential.
        "authInfo" => pub auth_info: AuthIdentity,
        /// Opaque credential-source identity, independent of Copilot user metadata.
        "selectionId" => pub selection_id: String,
    }

    /// Command-scoped GitHub credential injection for the shell commands an agent runs.
    ///
    /// Each channel is opt-in and independent, and injection is scoped to the individual command
    /// spawn: the credential is resolved from the session's *current* authentication at every spawn
    /// and reaches only spawns whose script actually invokes `git` or `gh`. Because nothing is
    /// retained between spawns, replacing the session credential (`session.gitHubAuth.setCredentials`)
    /// changes what the next spawned command presents — which seeding a credential into the runtime
    /// process's own environment cannot do, since a child's environment is fixed at `exec`.
    ///
    /// The credential is matched to the host it authenticates to, so a github.com credential is never
    /// presented to a GitHub Enterprise host and vice versa. Where a channel cannot express that
    /// boundary it injects nothing rather than crossing it -- see `gh` below.
    ///
    /// This is independent of `sandboxConfig`: it is a decision about which identity the agent
    /// presents, not about what the agent may touch, and it works on every platform whether or not
    /// an OS sandboxing backend is available. `sandboxConfig.auth` remains the sandbox-scoped
    /// spelling and is additive with this one.
    pub struct ShellCredentials {
        /// Whether to authenticate the agent's `gh` commands as the session's GitHub credential, by
        /// exporting `GH_TOKEN` to a spawn that runs `gh`. Any inherited `gh` credential is removed from
        /// spawns that do not, so the credential stays command-scoped.
        ///
        /// Applies to a github.com credential only. `gh` picks its credential variable from the host a
        /// command targets rather than the one the credential belongs to, and the command can choose that
        /// target, so `GH_ENTERPRISE_TOKEN` would offer a single-tenant enterprise credential to every
        /// other enterprise host. A session whose credential is enterprise-scoped therefore runs `gh`
        /// unauthenticated; its `git` commands are unaffected, because `http.<host>.extraheader` is scoped
        /// to one host by construction. Default: false (opt-in).
        "gh" if is_none => pub gh: Option<bool>,
        /// Whether to authenticate the agent's `git` commands as the session's GitHub credential, by
        /// injecting an `http.<host>.extraheader` (plus `insteadOf` rewrites so SSH-spelled remotes for
        /// that host use the authenticated HTTPS transport). Applied only to a spawn that runs a
        /// remote-contacting `git` subcommand. Default: false (opt-in).
        "git" if is_none => pub git: Option<bool>,
    }

    /// A host-provided script sourced before each built-in shell command when its shell target matches the active shell.
    pub struct ShellInitScript {
        /// Path to the script to source.
        "path" => pub path: String,
        /// Built-in shell that may source this script.
        "shell" => pub shell: ShellInitScriptShell,
    }

    /// Per-session settings for built-in shell tools.
    pub struct ShellOptions {
        /// Command-scoped GitHub credential injection for shell commands.
        "credentials" if is_none => pub credentials: Option<ShellCredentials>,
        /// Controls automatic non-interactive profile loading where supported. Explicit initScripts are unaffected.
        "initProfile" if is_none => pub init_profile: Option<ShellInitProfile>,
        /// Ordered host-provided script paths sourced before each built-in shell command when the
        /// entry's shell target matches the active shell. Use these for rc files, environment setup scripts,
        /// or other custom scripts. A script that returns a nonzero status is reported, and later scripts
        /// and the user command continue while the shell remains running. Because scripts are sourced into
        /// the command shell, `exit`, `exec`, failures under `set -e`, or other shell-terminating behavior
        /// can prevent continuation. Script standard output is preserved; Bash script stderr is discarded,
        /// PowerShell exception messages are replaced, and runtime-generated failure notices omit
        /// configured script paths. When sandboxing is enabled, each script must already be readable under
        /// the active sandbox filesystem policy. Pass an empty array to clear the list.
        "initScripts" if is_none => pub init_scripts: Option<Vec<ShellInitScript>>,
        /// Flags passed to the active built-in shell process on startup, replacing its default flags.
        /// When omitted, the built-in Bash shell uses `--norc --noprofile`,
        /// and the built-in PowerShell shell uses `-NoProfile -NoLogo`.
        "processFlags" if is_none => pub process_flags: Option<Vec<String>>,
    }

    /// Skill metadata available to a session, with name, description, source, enabled/invocable state, path, plugin, and argument hint.
    pub struct Skill {
        /// Optional freeform hint describing the skill's expected arguments, from the `argument-hint` frontmatter field
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Canonical slash command name used to invoke the skill, without the leading '/'
        "commandName" if is_none => pub command_name: Option<String>,
        /// Original frontmatter name for an MCP skill, for display only. Use name for identity and enable/disable operations.
        "declaredName" if is_none => pub declared_name: Option<String>,
        /// Description of what the skill does
        "description" => pub description: String,
        /// Whether the skill is currently enabled
        "enabled" => pub enabled: bool,
        /// Whether this record is a command file rather than a directory-based skill. Command files must not be removed by deleting their parent directory.
        "isCommand" if is_none => pub is_command: Option<bool>,
        /// MCP server and skill resource address when source is 'mcp'. Contains no activation grants or internal verification metadata.
        "mcpOrigin" if is_none => pub mcp_origin: Option<McpSkillOrigin>,
        /// Unique identifier for the skill
        "name" => pub name: String,
        /// Absolute path to the skill file
        "path" if is_none => pub path: Option<String>,
        /// Opaque identity of the plugin owning this skill. Matches plugins.list().plugins[].id on the same runtime host. Compare the complete value without parsing it. Omitted for non-plugin skills.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// Name of the plugin that provides the skill, when source is 'plugin'
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Source location type (e.g., project, personal-copilot, plugin, builtin)
        "source" => pub source: SkillSource,
        /// Whether the skill can be invoked by the user as a slash command
        "userInvocable" => pub user_invocable: bool,
    }

    /// Skill invocation record with name, path, content, allowed tools, and turn number.
    pub struct SkillsInvokedSkill {
        /// Tools that should be auto-approved when this skill is active, captured at invocation time
        "allowedTools" if is_none => pub allowed_tools: Option<Vec<String>>,
        /// Exact invocation arguments when recorded, retained separately from the reusable skill body
        "arguments" if is_none => pub arguments: Option<String>,
        /// Full content of the skill file
        "content" => pub content: String,
        /// Whether model invocation was disabled when this skill was invoked
        "disableModelInvocation" if is_none => pub disable_model_invocation: Option<bool>,
        /// Turn number when the skill was invoked
        "invokedAtTurn" => pub invoked_at_turn: i64,
        /// Unique identifier for the skill
        "name" => pub name: String,
        /// Path to the SKILL.md file, or an empty string for an SDK-provided skill without a filesystem identity
        "path" => pub path: String,
    }

    /// Subagent model, reasoning effort, context tier, and auto-invocation settings
    pub struct SubagentSettingsEntry {
        /// Whether this agent's runtime-defined proactive invocation prompting is enabled, if supported. Currently consumed by the built-in rubber-duck agent.
        "autoInvoke" if is_none => pub auto_invoke: Option<bool>,
        /// Context tier override for matching subagents
        "contextTier" if is_none => pub context_tier: Option<SubagentSettingsEntryContextTier>,
        /// Reasoning effort override for matching subagents
        "effortLevel" if is_none => pub effort_level: Option<String>,
        /// Model override for matching subagents
        "model" if is_none => pub model: Option<String>,
        /// Whether the configured model strategy is preferred or required
        "modelPolicy" if is_none => pub model_policy: Option<AgentModelPolicy>,
        /// Provider identifier for the configured model override
        "providerId" if is_none => pub provider_id: Option<String>,
    }

    /// Configured per-agent subagent overrides
    pub struct SubagentSettingsConfig {
        /// Per-agent settings keyed by subagent agent_type
        "agents" if is_none => pub agents: Option<HashMap<String, SubagentSettingsEntry>>,
        /// Configured opt-in for subagent context management tools; applied from persisted settings when the session starts
        "contextManagementTools" if is_none => pub context_management_tools: Option<bool>,
        /// Names of subagents the user has turned off; they cannot be dispatched
        "disabledSubagents" if is_none => pub disabled_subagents: Option<Vec<String>>,
        /// Maximum number of subagents that can run concurrently; applies to usage-based billing users only
        "maxConcurrency" if is_none => pub max_concurrency: Option<i32>,
        /// Maximum subagent nesting depth; applies to usage-based billing users only
        "maxDepth" if is_none => pub max_depth: Option<i32>,
    }

    /// Current state of a background sidekick agent.
    pub struct UIBackgroundAgentTask {
        /// Start of the current active period in milliseconds since the Unix epoch.
        "activeStartedAt" if is_none => pub active_started_at: Option<f64>,
        /// Accumulated active time in milliseconds.
        "activeTimeMs" if is_none => pub active_time_ms: Option<f64>,
        /// Agent type.
        "agentType" => pub agent_type: String,
        /// Whether the task can move to background execution.
        "canPromoteToBackground" if is_none => pub can_promote_to_background: Option<bool>,
        /// Completion time in milliseconds since the Unix epoch.
        "completedAt" if is_none => pub completed_at: Option<f64>,
        /// Task description.
        "description" => pub description: String,
        /// Friendly display name.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Failure text, when present.
        "error" if is_none => pub error: Option<String>,
        /// Synchronous or background execution.
        "executionMode" if is_none => pub execution_mode: Option<String>,
        /// Registry task identity.
        "id" => pub id: String,
        /// Idle start time in milliseconds since the Unix epoch.
        "idleSince" if is_none => pub idle_since: Option<f64>,
        /// Most recent agent response.
        "latestResponse" if is_none => pub latest_response: Option<String>,
        /// Requested model override.
        "modelOverride" if is_none => pub model_override: Option<String>,
        /// Most recent prompt.
        "prompt" => pub prompt: String,
        /// Model selected by the runtime.
        "resolvedModel" if is_none => pub resolved_model: Option<String>,
        /// Completed result, when present.
        "result" if is_none => pub result: Option<String>,
        /// Event source when the task derives from history.
        "source" if is_none => pub source: Option<String>,
        /// Start time in milliseconds since the Unix epoch.
        "startedAt" => pub started_at: f64,
        /// Current lifecycle status.
        "status" => pub status: String,
        /// Tool call associated with the agent.
        "toolCallId" => pub tool_call_id: String,
        /// Task kind, always agent.
        "type" => pub r#type: UIBackgroundAgentTaskType,
    }

    /// Form fields retained in their declared order for an attached view.
    pub struct UIElicitationSnapshotSchema {
        /// Form field definitions in their declared order.
        "properties" => pub properties: indexmap::IndexMap<String, serde_json::Value>,
        /// Names of required form fields.
        "required" if is_none => pub required: Option<Vec<String>>,
        /// Schema type indicator, always object.
        "type" => pub r#type: UIElicitationSnapshotSchemaType,
    }

    /// A plan that awaits approval.
    pub struct UIPlanApprovalPrompt {
        /// Available actions.
        "actions" => pub actions: Vec<UIExitPlanModeAction>,
        /// Model that authored the plan.
        "model" if is_none => pub model: Option<String>,
        /// Full plan content.
        "planContent" => pub plan_content: String,
        /// Action selected by default.
        "recommendedAction" => pub recommended_action: UIExitPlanModeAction,
        /// Runtime identity of this request.
        "requestId" => pub request_id: RequestId,
        /// Plan summary.
        "summary" => pub summary: String,
    }

    /// An unanswered plan-approval request.
    pub struct UIPendingPlanApproval {
        /// Original plan and available actions.
        "request" => pub request: UIPlanApprovalPrompt,
        /// Runtime identity accepted by the plan-approval response method.
        "requestId" => pub request_id: RequestId,
    }

    /// A question shown to the user.
    pub struct UIUserInputPrompt {
        /// Whether a custom answer is allowed.
        "allowFreeform" if is_none => pub allow_freeform: Option<bool>,
        /// Suggested answers, when present.
        "choices" if is_none => pub choices: Option<Vec<String>>,
        /// Question text.
        "question" => pub question: String,
        /// Tool call that requested the answer.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// An unanswered user-input request.
    pub struct UIPendingUserInput {
        /// Original question and available answers.
        "request" => pub request: UIUserInputPrompt,
        /// Runtime identity accepted by the user-input response method.
        "requestId" => pub request_id: RequestId,
    }

    /// Trust inputs retained by the runtime's plugin policy.
    pub struct UIPluginTrustContext {
        /// Persisted or authoritative trust mode.
        "mode" => pub mode: String,
        /// Host that supplied the authoritative decision.
        "source" if is_none => pub source: Option<String>,
        /// Authoritative trust decision, when supplied.
        "trusted" if is_none => pub trusted: Option<bool>,
    }

    /// Runtime-owned plugin discovery and trust policy.
    pub struct UIPluginActivationPolicy {
        /// Additional caller-supplied ambient plugin inputs.
        "ambientPlugins" if is_none => pub ambient_plugins: Option<Vec<InstalledPlugin>>,
        /// Host enablement overrides, when supplied.
        "baseEnabledPlugins" if is_none => pub base_enabled_plugins: Option<HashMap<String, bool>>,
        /// Session enablement defaults, when supplied.
        "defaultEnabledPlugins" if is_none => pub default_enabled_plugins: Option<HashMap<String, bool>>,
        /// Explicit plugin-directory inputs.
        "explicitPlugins" => pub explicit_plugins: Vec<InstalledPlugin>,
        /// Whether ambient plugin discovery is enabled.
        "includeAmbient" => pub include_ambient: bool,
        /// Trust context used by the policy.
        "trust" => pub trust: UIPluginTrustContext,
    }

    /// A timestamped service message.
    pub struct UIServiceLogEntry {
        /// Display message.
        "message" => pub message: String,
        /// Time in milliseconds since the Unix epoch.
        "timestamp" => pub timestamp: f64,
    }

    /// Current state of a long-lived service.
    pub struct UIServiceTask {
        /// Completion time in milliseconds since the Unix epoch.
        "completedAt" if is_none => pub completed_at: Option<f64>,
        /// Display description.
        "description" => pub description: String,
        /// Failure text, when present.
        "error" if is_none => pub error: Option<String>,
        /// Registry task identity.
        "id" => pub id: String,
        /// Recent display messages.
        "log" => pub log: Vec<UIServiceLogEntry>,
        /// Current completion percentage.
        "percentage" if is_none => pub percentage: Option<f64>,
        /// Current initialization phase.
        "phase" if is_none => pub phase: Option<String>,
        /// Whether the service can accept work.
        "ready" => pub ready: bool,
        /// Identity of the service instance.
        "serviceId" => pub service_id: String,
        /// Service kind, such as LSP.
        "serviceKind" => pub service_kind: String,
        /// Start time in milliseconds since the Unix epoch.
        "startedAt" => pub started_at: f64,
        /// Current lifecycle status.
        "status" => pub status: String,
        /// Task kind, always service.
        "type" => pub r#type: UIServiceTaskType,
    }

    /// Requested and resolved context configuration observed when a direct workflow agent launched.
    pub struct WorkflowAgentContextObservation {
        /// Full context-window capacity resolved for the initialized child session.
        "maxContextWindowTokens" if is_none => pub max_context_window_tokens: Option<i64>,
        /// Effective prompt-token input budget resolved for the initialized child session.
        "promptTokenLimit" if is_none => pub prompt_token_limit: Option<i64>,
        /// Context-tier override explicitly supplied by the workflow call.
        "requestedTier" if is_none => pub requested_tier: Option<ContextTier>,
        /// Effective context-tier identifier reported by the initialized child session. Native sessions currently report `default` or `long_context`; remote participants may report another supported identifier.
        "resolvedTier" if is_none => pub resolved_tier: Option<String>,
    }

    /// Requested and resolved model observations for a direct workflow agent.
    pub struct WorkflowAgentModelObservation {
        /// Non-empty model override explicitly supplied by the workflow call.
        "requested" if is_none => pub requested: Option<String>,
        /// Concrete model reported by the initialized child session.
        "resolved" if is_none => pub resolved: Option<String>,
    }

    /// Requested and resolved reasoning-effort observations for a direct workflow agent.
    pub struct WorkflowAgentReasoningEffortObservation {
        /// Non-empty reasoning-effort override explicitly supplied by the workflow call.
        "requested" if is_none => pub requested: Option<String>,
        /// Effective reasoning effort reported by the initialized child session.
        "resolved" if is_none => pub resolved: Option<String>,
    }

    /// Prompt-safe durable identity and live status for a direct workflow agent.
    pub struct WorkflowAgentSummary {
        /// Accumulated active agent time in milliseconds.
        "activeMs" => pub active_ms: i64,
        /// Prompt-safe live activity text.
        "activity" if is_none => pub activity: Option<String>,
        /// Stable direct-agent identifier.
        "agentId" => pub agent_id: String,
        /// Registered agent type.
        "agentType" => pub agent_type: String,
        /// Epoch milliseconds when the agent completed.
        "completedAt" if is_none => pub completed_at: Option<i64>,
        /// Known AI-credit spend, in nano-AIU, produced by this direct agent and its descendants. Omitted for historical agents when unattributed charges prevent a known zero.
        "consumedNanoAiu" if is_none => pub consumed_nano_aiu: Option<i64>,
        /// Requested and resolved context observations, when available.
        "context" if is_none => pub context: Option<WorkflowAgentContextObservation>,
        /// Friendly, non-unique name intended for display
        "displayName" if is_none => pub display_name: Option<String>,
        /// Friendly, non-unique name intended for display
        "label" => pub label: String,
        /// Requested and resolved model observations, when available.
        "model" if is_none => pub model: Option<WorkflowAgentModelObservation>,
        /// Phase identifier active when the agent was launched, or null.
        "phaseId" => pub phase_id: Option<String>,
        /// Requested and resolved reasoning-effort observations, when available.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<WorkflowAgentReasoningEffortObservation>,
        /// Owning workflow run identifier.
        "runId" => pub run_id: String,
        /// Epoch milliseconds when the agent started.
        "startedAt" if is_none => pub started_at: Option<i64>,
        /// Current durable or live agent status.
        "status" => pub status: String,
        /// Tool-call identifier that launched the agent.
        "toolCallId" => pub tool_call_id: String,
    }

    /// Current workflow phase identity.
    pub struct WorkflowCurrentPhase {
        /// Current phase identifier.
        "id" => pub id: String,
        /// Zero-based declared phase ordinal, or null for an undeclared phase.
        "ordinal" => pub ordinal: Option<i64>,
    }

    /// Declared or approved workflow resource ceilings.
    pub struct WorkflowDeclaredLimits {
        /// Maximum AI credits consumed by subagents and descendants.
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
        /// Maximum concurrently active subagents.
        "maxConcurrentSubagents" if is_none => pub max_concurrent_subagents: Option<i64>,
        /// Maximum total subagents spawned by the run.
        "maxTotalSubagents" if is_none => pub max_total_subagents: Option<i64>,
        /// Maximum accumulated active execution time in seconds.
        "timeoutSeconds" if is_none => pub timeout_seconds: Option<f64>,
    }

    /// Durable workflow resource consumption.
    pub struct WorkflowRunConsumed {
        /// Accumulated active execution time in milliseconds.
        "activeMs" => pub active_ms: i64,
        /// AI usage consumed by the run in nano-AIU.
        "nanoAiu" => pub nano_aiu: i64,
        /// Total subagents spawned by the run.
        "subagents" => pub subagents: i64,
    }

    /// Prompt-safe terminal workflow outcome.
    pub struct WorkflowRunTerminal {
        /// Human-readable terminal error.
        "error" if is_none => pub error: Option<String>,
        /// Machine-readable terminal failure.
        "failure" if is_none => pub failure: Option<serde_json::Value>,
        /// Pause initiator metadata, or null when the run did not pause.
        "pauseInfo" => pub pause_info: Option<serde_json::Value>,
        /// Human-readable terminal reason.
        "reason" if is_none => pub reason: Option<String>,
        /// Prompt-safe preview of the completed result.
        "resultPreview" if is_none => pub result_preview: Option<String>,
    }

    /// Durable workflow run summary with read-time live overlays.
    pub struct WorkflowRunSummary {
        /// Epoch milliseconds when the current active segment started, or null while inactive.
        "activeSegmentStartedAt" => pub active_segment_started_at: Option<i64>,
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

    /// Durable lifecycle and timing for one workflow phase.
    pub struct WorkflowPhaseObservation {
        /// Completed active time accumulated by this phase in milliseconds.
        "accumulatedActiveMs" => pub accumulated_active_ms: i64,
        /// Epoch milliseconds when this phase completed; for a skipped phase, the synthetic skip timestamp (equal to `startedAt`).
        "completedAt" if is_none => pub completed_at: Option<i64>,
        /// Current live active time for this phase in milliseconds.
        "currentActiveMs" => pub current_active_ms: i64,
        /// Optional human-readable phase detail.
        "detail" if is_none => pub detail: Option<String>,
        /// Number of times execution entered this phase.
        "entryCount" => pub entry_count: i64,
        /// Phase identifier.
        "id" => pub id: String,
        /// Most recent run attempt that entered this phase, or `0` if the phase has never been entered.
        "lastEnteredRunAttempt" => pub last_entered_run_attempt: i64,
        /// Direct agents in this phase that are currently live.
        "liveAgentCount" => pub live_agent_count: i64,
        /// Zero-based declared phase ordinal, or null for an undeclared phase.
        "ordinal" => pub ordinal: Option<i64>,
        /// Epoch milliseconds when this phase first started; for a skipped phase, the synthetic skip timestamp (equal to `completedAt`).
        "startedAt" if is_none => pub started_at: Option<i64>,
        /// Derived lifecycle state of the phase.
        "status" => pub status: WorkflowPhaseStatus,
        /// Human-readable phase title.
        "title" => pub title: String,
        /// Total direct agents associated with this phase.
        "totalAgentCount" => pub total_agent_count: i64,
    }

    /// One durable workflow progress record.
    pub struct WorkflowProgressLine {
        /// Resume attempt that emitted this record.
        "attempt" => pub attempt: i64,
        /// Progress record kind.
        "kind" => pub kind: WorkflowLogLineKind,
        /// Phase active when the record was emitted, or null before any phase.
        "phaseId" => pub phase_id: Option<String>,
        /// Epoch milliseconds when the record was persisted.
        "recordedAt" => pub recorded_at: i64,
        /// Global monotonic sequence number within the run.
        "seq" => pub seq: i64,
        /// Prompt-safe progress text.
        "text" => pub text: String,
    }

    /// A bidirectional page of workflow progress.
    pub struct WorkflowProgressPage {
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

    /// Complete current or terminal workflow run envelope.
    pub struct WorkflowRunResult {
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

    /// Complete text used to generate one session diff. These are display contents, with the same text decoding as the patch, not a file-restore contract.
    pub struct WorkspaceDiffContents {
        /// Complete current text read when computing the diff. Omitted for a deleted file; an empty string represents an existing empty file.
        "after" if is_none => pub after: Option<String>,
        /// Complete text before the session first changed the file. Omitted when the file did not exist; an empty string represents an existing empty file.
        "before" if is_none => pub before: Option<String>,
    }

    /// A single changed file and its unified diff.
    pub struct WorkspaceDiffFileChange {
        /// Type of change represented by this file diff.
        "changeType" => pub change_type: WorkspaceDiffFileChangeType,
        /// Full text used for this patch, only when includeContents was requested for session mode. Omitted for binary, oversized or unavailable contents, and for fallback results. Read isFallback and isTruncated before treating an absent value as a missing file.
        "contents" if is_none => pub contents: Option<WorkspaceDiffContents>,
        /// Unified diff content for the file. Empty when the diff was truncated.
        "diff" => pub diff: String,
        /// Whether the diff content was omitted because it exceeded the per-file size limit.
        "isTruncated" if is_none => pub is_truncated: Option<bool>,
        /// Original file path for renamed files.
        "oldPath" if is_none => pub old_path: Option<String>,
        /// Path to the changed file, relative to the workspace root when the file lives under it. A file changed outside the workspace root keeps a `../`-relative path, or an absolute path when no relative path exists (for example a different Windows drive).
        "path" => pub path: String,
    }

    /// Workspace checkpoint metadata with assigned number, human-readable title, and checkpoint filename.
    pub struct WorkspacesCheckpoints {
        /// Filename of the checkpoint within the workspace checkpoints directory
        "filename" => pub filename: String,
        /// Checkpoint number assigned by the workspace manager
        "number" => pub number: i64,
        /// Human-readable checkpoint title
        "title" => pub title: String,
    }
}

wire_struct! {
    pub struct CopilotUserResponseEnterpriseListItem {
        /// JavaScript-safe numeric database ID of the enterprise.
        "id" if is_none => pub id: Option<i64>,
    }

    /// Review for installing a verified Skill.
    pub struct SkillInstallationReviewInstall {
        /// Exact reviewed Skill installation action.
        "action" => pub action: SkillInstallationReviewInstallAction,
        /// Catalogue identity retained from the bound candidate before consent.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Skill description from SKILL.md when present.
        "description" if is_none => pub description: Option<String>,
        /// Complete verified SKILL.md content. Planning refuses with review-too-large
        /// when this exceeds 262144 UTF-8 bytes; it is never truncated.
        "entrypointContent" => pub entrypoint_content: String,
        /// Relative path of the verified Skill entrypoint.
        "entrypointPath" => pub entrypoint_path: String,
        /// Reviewed files and digests.
        "files" => pub files: Vec<SkillInstallationFileReview>,
        /// Installing never grants immediate use; the Skill is written disabled.
        "installsDisabled" => pub installs_disabled: bool,
        /// Skill invocation name from SKILL.md.
        "name" => pub name: String,
        /// Exact verified source identity.
        "source" => pub source: SkillInstallationSource,
        /// Exact user-scope target location without an absolute host path.
        "target" => pub target: SkillInstallationLocation,
        /// Total reviewed payload size in bytes.
        "totalBytes" => pub total_bytes: i64,
    }

    /// Review for uninstalling an owned verified Skill.
    pub struct SkillInstallationReviewUninstall {
        /// Exact reviewed Skill installation action.
        "action" => pub action: SkillInstallationReviewUninstallAction,
        /// Catalogue identity retained at install time.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Files recorded by the installation receipt.
        "files" => pub files: Vec<SkillInstallationFileReview>,
        /// Whether current files differ from the receipt. Apply refuses drift.
        "filesModified" => pub files_modified: bool,
        /// Owned installation being removed.
        "installation" => pub installation: SkillInstallationSummary,
        /// Total receipt-owned payload size in bytes.
        "totalBytes" => pub total_bytes: i64,
    }

    /// Review for installing a verified Agent Plugin.
    pub struct PluginInstallPlanReview {
        /// Exact reviewed Agent Plugin installation action.
        "action" => pub action: PluginInstallPlanReviewAction,
        /// Catalogue identity retained from the bound candidate, or verified data for a reference.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Manifest description when present.
        "description" if is_none => pub description: Option<String>,
        /// Reviewed files and digests.
        "files" => pub files: Vec<PluginInstallationFileReview>,
        /// Installing never grants immediate use; the plugin is registered disabled.
        "installsDisabled" => pub installs_disabled: bool,
        /// Complete verified manifest content. Planning refuses with review-too-large
        /// when this exceeds 262144 UTF-8 bytes; it is never truncated.
        "manifestContent" => pub manifest_content: String,
        /// Relative path of the verified plugin manifest.
        "manifestPath" => pub manifest_path: String,
        /// MCP servers the verified files declare, exactly as an install of these files loads
        /// them. Omitted when the plugin declares none.
        "mcpServers" if is_none => pub mcp_servers: Option<Vec<PluginInstallationMcpServerReview>>,
        /// Installed plugin name, derived from the verified manifest exactly as a direct install derives it.
        "name" => pub name: String,
        /// Exact verified source identity.
        "source" => pub source: PluginInstallationSource,
        /// Exact install location without an absolute host path.
        "target" => pub target: PluginInstallationLocation,
        /// Total reviewed payload size in bytes.
        "totalBytes" => pub total_bytes: i64,
        /// Manifest version when present.
        "version" if is_none => pub version: Option<String>,
    }

    pub struct ConnectorEndpointsSingle {
        /// Whether the catalog declares one upstream URL or a region/provider site map.
        "kind" => pub kind: ConnectorEndpointsSingleKind,
        /// Canonical upstream MCP HTTPS URL without userinfo, query, or fragment.
        "url" => pub url: String,
    }

    pub struct ConnectorEndpointsRegional {
        /// Whether the catalog declares one upstream URL or a region/provider site map.
        "kind" => pub kind: ConnectorEndpointsRegionalKind,
        /// Canonical upstream MCP HTTPS URLs without userinfo, query, or fragment, keyed by region/provider site code.
        "regions" => pub regions: HashMap<String, String>,
    }

    /// An imported user message and its attachments.
    pub struct HistoryImportConversationEventUserMessage {
        /// Original conversation record payload.
        "data" => pub data: HistoryImportUserMessage,
        /// Original conversation record type.
        "type" => pub r#type: HistoryImportConversationEventUserMessageType,
    }

    /// An imported assistant message and its tool requests.
    pub struct HistoryImportConversationEventAssistantMessage {
        /// Original conversation record payload.
        "data" => pub data: HistoryImportAssistantMessage,
        /// Original conversation record type.
        "type" => pub r#type: HistoryImportConversationEventAssistantMessageType,
    }

    /// An imported tool invocation, which the runtime does not execute.
    pub struct HistoryImportConversationEventToolExecutionStart {
        /// Original conversation record payload.
        "data" => pub data: HistoryImportToolInvocation,
        /// Original conversation record type.
        "type" => pub r#type: HistoryImportConversationEventToolExecutionStartType,
    }

    /// An imported tool result.
    pub struct HistoryImportConversationEventToolExecutionComplete {
        /// Original conversation record payload.
        "data" => pub data: HistoryImportToolCompletion,
        /// Original conversation record type.
        "type" => pub r#type: HistoryImportConversationEventToolExecutionCompleteType,
    }

    /// Installs a callback identity before the graph starts the server.
    pub struct McpIdeClientOperationRegister {
        /// Operation on the original host's IDE client.
        "action" => pub action: McpIdeClientOperationRegisterAction,
        /// Unique callback identity retained by the original SDK host.
        "callbackId" => pub callback_id: String,
        /// The current backing-client snapshot.
        "snapshot" => pub snapshot: McpIdeClientSnapshot,
    }

    /// Replaces descriptors only while the registration token matches.
    pub struct McpIdeClientOperationRefresh {
        /// Operation on the original host's IDE client.
        "action" => pub action: McpIdeClientOperationRefreshAction,
        /// Unique callback identity of the installed registration.
        "callbackId" => pub callback_id: String,
        /// The current backing-client snapshot.
        "snapshot" => pub snapshot: McpIdeClientSnapshot,
        /// Opaque graph ownership token.
        "token" => pub token: String,
    }

    /// Stops the graph before the host drops its callback identity.
    pub struct McpIdeClientOperationRemove {
        /// Operation on the original host's IDE client.
        "action" => pub action: McpIdeClientOperationRemoveAction,
        /// Logical server name.
        "serverName" => pub server_name: String,
        /// Opaque graph ownership token.
        "token" => pub token: String,
    }

    /// Invalidates the matching registration's resource or prompt projection.
    pub struct McpIdeClientOperationListChanged {
        /// Operation on the original host's IDE client.
        "action" => pub action: McpIdeClientOperationListChangedAction,
        /// Resources or prompts.
        "kind" => pub kind: String,
        /// Logical server name.
        "serverName" => pub server_name: String,
        /// Opaque graph ownership token.
        "token" => pub token: String,
    }

    /// Routes a backing client's notification under its registration token.
    pub struct McpIdeClientOperationNotification {
        /// Operation on the original host's IDE client.
        "action" => pub action: McpIdeClientOperationNotificationAction,
        /// Notification method.
        "method" => pub method: String,
        /// Notification parameters as JSON.
        "paramsJson" => pub params_json: String,
        /// Logical server name.
        "serverName" => pub server_name: String,
        /// Opaque graph ownership token.
        "token" => pub token: String,
    }

    /// Sends progress only for this callback identity's active call.
    pub struct McpIdeClientOperationProgress {
        /// Operation on the original host's IDE client.
        "action" => pub action: McpIdeClientOperationProgressAction,
        /// Callback identity that owns the active call.
        "callbackId" => pub callback_id: String,
        /// Complete MCP progress notification as JSON.
        "notificationJson" => pub notification_json: String,
        /// Active tool-call correlation token.
        "token" => pub token: i64,
    }

    /// Use the current session authorizer's store.
    pub struct McpOauthFlowStoreSession {
        "kind" => pub kind: McpOauthFlowStoreSessionKind,
    }

    /// Retain an isolated in-memory store until disposal or requester detachment.
    pub struct McpOauthFlowStoreMemory {
        "kind" => pub kind: McpOauthFlowStoreMemoryKind,
        /// Identity chosen by the host, scoped to this session requester.
        "storeId" => pub store_id: String,
    }

    /// Use the host's configured profile directory.
    pub struct McpOauthFlowStorePersistent {
        /// Profile directory containing the OAuth credential store.
        "configDir" => pub config_dir: String,
        "kind" => pub kind: McpOauthFlowStorePersistentKind,
        /// Identity chosen by the host, scoped to this session requester.
        "storeId" => pub store_id: String,
        /// Original store's effective token session. An empty value selects unscoped storage.
        "tokenSessionId" => pub token_session_id: String,
    }

    /// Call the original requester's OAuth store host effects.
    pub struct McpOauthFlowStoreCallback {
        "kind" => pub kind: McpOauthFlowStoreCallbackKind,
        /// Host-owned callback store identity.
        "storeId" => pub store_id: String,
    }

    /// Opt into native CAPI image generation.
    pub struct ProtocolImageGenerationOptions {
        /// Disabled by default for SDK sessions. CAPI model access and permissions still apply.
        "enabled" if is_none => pub enabled: Option<bool>,
        /// Save each generated or edited image under the session-state
        /// directory's `images` folder and add a `saved_to: <path>` line per image to
        /// the tool result the model sees. Defaults to true; set false to opt out.
        /// Subagents follow their
        /// parent's value unless they set their own. A failed save still returns the
        /// image, without `saved_to`. Sessions without a local session-state
        /// directory, such as those using a session filesystem provider, never save.
        /// Re-supply after a cold resume. Does not enable image generation.
        "saveToDisk" if is_none => pub save_to_disk: Option<bool>,
        /// Request a visible "Made with AI" label on generated and edited images.
        /// Overrides the user's imageGenerationWatermark preference for this session;
        /// otherwise that preference applies, defaulting to false. Re-supply after a
        /// cold resume. Does not enable image generation or enforce enterprise policy.
        "watermark" if is_none => pub watermark: Option<bool>,
    }

    /// Opt into programmatic tool calling.
    pub struct ProtocolProgrammaticToolCallingOptions {
        /// Opt in to programmatic tool calling, which exposes the `run_program` tool so the model
        /// can call tools from a short program. Disabled by default for SDK sessions. Re-supply
        /// after a cold resume.
        "enabled" if is_none => pub enabled: Option<bool>,
    }

    /// Public-facing projection of workspace metadata for SDK / TUI consumers
    pub struct SessionMetadataSnapshotDetailsWorkspace {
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

    /// Point-in-time snapshot of slow-changing session identifier and state fields
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SessionMetadataSnapshot` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct SessionMetadataSnapshotDetails {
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
        "workspace" => pub workspace: Option<SessionMetadataSnapshotDetailsWorkspace>,
        /// Absolute path to the session's workspace directory on disk, or null if the session has no associated workspace
        "workspacePath" => pub workspace_path: Option<String>,
    }
}

/// A BYOK model definition referencing a named provider.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderModelConfig {
    /// Forward-compatible persisted on-device Auto annotation. The live counterpart is metadata.autoLocal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_local: Option<serde_json::Value>,
    /// Optional capability overrides (vision, tool_calls, reasoning, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ModelCapabilitiesOverride>,
    /// Provider-local model id, unique within its provider. The session-wide selection id (shown in the model list and passed to switchTo) is the provider-qualified `provider/id`.
    pub id: String,
    /// Maximum context window tokens for the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "ProviderModelConfig::deserialize_token_limit"
    )]
    pub max_context_window_tokens: Option<i64>,
    /// Maximum output tokens for the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "ProviderModelConfig::deserialize_token_limit"
    )]
    pub max_output_tokens: Option<i64>,
    /// Maximum prompt/input tokens for the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "ProviderModelConfig::deserialize_token_limit"
    )]
    pub max_prompt_tokens: Option<i64>,
    /// Provider-published model metadata, preserved verbatim as the public Model.metadata object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// Well-known base model id used for behavior/capability/config lookup. Defaults to `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    /// Display name for model pickers. Defaults to the provider-qualified selection id (`provider/id`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Name of the configured provider that serves this model.
    pub provider: String,
    /// System-message configuration used when the runtime builds the standard prompt for this provider-qualified model, including general-purpose subagents. It uses the same object hierarchy as session-level systemMessage configuration, except transform actions are rejected because the current callback protocol is not model-scoped. When present, it overrides the session-wide configuration on those prompt paths. Selected custom-agent and specialized-subagent prompts remain authoritative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_message: Option<serde_json::Value>,
    /// The model name sent to the provider API for inference. Defaults to `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wire_model: Option<String>,
}

impl ProviderModelConfig {
    fn deserialize_token_limit<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let Some(number) = Option::<serde_json::Number>::deserialize(deserializer)? else {
            return Ok(None);
        };
        if let Some(value) = number.as_i64() {
            return Ok(Some(value));
        }
        if let Some(value) = number.as_f64()
            && value.fract() == 0.0
            // i64::MAX rounds up to 2^63 as f64, so the upper bound is exclusive.
            && ((i64::MIN as f64)..-(i64::MIN as f64)).contains(&value)
        {
            return Ok(Some(value as i64));
        }
        Err(serde::de::Error::custom(
            "expected an integer token limit in the i64 range",
        ))
    }
}

/// Semantic digest of a strictly parsed and schema-validated JSON MCP card. Both URL-backed and embedded cards are canonicalised with RFC 8785 JSON Canonicalization Scheme, encoded as UTF-8, and hashed with SHA-256.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardDigest {
    /// Digest algorithm and canonical representation
    #[serde(deserialize_with = "CardDigest::deserialize_algorithm")]
    pub algorithm: CardDigestAlgorithm,
    /// SHA-256 digest of the RFC 8785 canonical UTF-8 bytes, encoded as exactly 64 lowercase hexadecimal characters.
    pub value: String,
}

impl CardDigest {
    fn deserialize_algorithm<'de, D>(deserializer: D) -> Result<CardDigestAlgorithm, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "sha256-rfc8785" {
            return Err(serde::de::Error::unknown_variant(
                &value,
                &["sha256-rfc8785"],
            ));
        }
        <CardDigestAlgorithm>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(
            value,
        ))
    }
}

/// A computed Skill install plan. Nothing has been applied.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallPlan {
    /// Original wall-clock expiry as an ISO 8601 timestamp.
    pub expires_at: String,
    /// Original operation identifier returned before confirmation.
    pub operation_id: String,
    /// One-use plan handle, bound to the original candidate authority.
    pub plan_handle: String,
    /// Safe review to present before applying the plan.
    pub review: SkillInstallationReview,
}

/// One non-secret scalar value a transport choice needs before it can be applied.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanRequiredValueScalar {
    /// Where the value is applied when the server is launched.
    pub category: McpPlanValueCategory,
    /// Default supplied by the card, when the value can be resolved without input. Presence is the authoritative indication that a default exists. Inert untrusted data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
    /// Human-readable explanation from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the value may be supplied more than once.
    pub is_repeated: bool,
    /// Key the value is supplied under. Inert untrusted data.
    pub key: String,
    /// Discriminator: this required value uses a scalar type.
    #[serde(deserialize_with = "McpPlanRequiredValueScalar::deserialize_kind")]
    pub kind: McpPlanRequiredValueScalarKind,
    /// Whether the value must be present for the plan to be applicable.
    pub required: bool,
    /// Human-readable label from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Scalar type the value must conform to.
    pub value_type: McpPlanScalarValueType,
}

impl McpPlanRequiredValueScalar {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<McpPlanRequiredValueScalarKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "scalar" {
            return Err(serde::de::Error::unknown_variant(&value, &["scalar"]));
        }
        <McpPlanRequiredValueScalarKind>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// One enumerated non-secret value a transport choice needs before it can be applied. The permitted values are structurally required.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanRequiredValueEnum {
    /// Where the value is applied when the server is launched.
    pub category: McpPlanValueCategory,
    /// Default supplied by the card, when the value can be resolved without input. Presence is the authoritative indication that a default exists. Inert untrusted data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
    /// Human-readable explanation from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Non-empty permitted value set. Inert untrusted data.
    pub enum_values: Vec<String>,
    /// Whether the value may be supplied more than once.
    pub is_repeated: bool,
    /// Key the value is supplied under. Inert untrusted data.
    pub key: String,
    /// Discriminator: this required value uses a fixed enumeration.
    #[serde(deserialize_with = "McpPlanRequiredValueEnum::deserialize_kind")]
    pub kind: McpPlanRequiredValueEnumKind,
    /// Whether the value must be present for the plan to be applicable.
    pub required: bool,
    /// Human-readable label from the card. Inert untrusted text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Discriminator: the value must be one of `enumValues`.
    #[serde(deserialize_with = "McpPlanRequiredValueEnum::deserialize_value_type")]
    pub value_type: McpPlanEnumValueType,
}

impl McpPlanRequiredValueEnum {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<McpPlanRequiredValueEnumKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "enum" {
            return Err(serde::de::Error::unknown_variant(&value, &["enum"]));
        }
        <McpPlanRequiredValueEnumKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }

    fn deserialize_value_type<'de, D>(deserializer: D) -> Result<McpPlanEnumValueType, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "enum" {
            return Err(serde::de::Error::unknown_variant(&value, &["enum"]));
        }
        <McpPlanEnumValueType>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(
            value,
        ))
    }
}

/// An eligible local-package transport choice. Package identity is required and a remote endpoint cannot be represented.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanTransportChoicePackage {
    /// Stable identifier for this choice within the plan, used to select it when the plan is applied.
    pub choice_id: String,
    /// Discriminator: this choice runs a local package
    #[serde(deserialize_with = "McpPlanTransportChoicePackage::deserialize_install_method")]
    pub install_method: McpPlanPackageInstallMethod,
    /// Package identifier. Inert untrusted data.
    pub package_identifier: String,
    /// Packaging ecosystem, for example `oci` or `npm`.
    pub package_type: String,
    /// Typed values this choice requires, excluding secrets.
    pub required_values: Vec<McpPlanRequiredValue>,
    /// Secrets this choice requires, referenced by placeholder only.
    pub secret_placeholders: Vec<McpPlanSecretPlaceholder>,
    /// Local process transport this package choice would use.
    pub transport: McpPlanPackageTransport,
}

impl McpPlanTransportChoicePackage {
    fn deserialize_install_method<'de, D>(
        deserializer: D,
    ) -> Result<McpPlanPackageInstallMethod, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "package" {
            return Err(serde::de::Error::unknown_variant(&value, &["package"]));
        }
        <McpPlanPackageInstallMethod>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An eligible remote-endpoint transport choice. The endpoint is required and package identity cannot be represented.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanTransportChoiceRemote {
    /// Stable identifier for this choice within the plan, used to select it when the plan is applied.
    pub choice_id: String,
    /// Endpoint URL. Inert untrusted data.
    pub endpoint: String,
    /// Discriminator: this choice connects to a remote endpoint
    #[serde(deserialize_with = "McpPlanTransportChoiceRemote::deserialize_install_method")]
    pub install_method: McpPlanRemoteInstallMethod,
    /// Typed values this choice requires, excluding secrets.
    pub required_values: Vec<McpPlanRequiredValue>,
    /// Secrets this choice requires, referenced by placeholder only.
    pub secret_placeholders: Vec<McpPlanSecretPlaceholder>,
    /// Endpoint transport this remote choice would use.
    pub transport: McpPlanRemoteTransport,
}

impl McpPlanTransportChoiceRemote {
    fn deserialize_install_method<'de, D>(
        deserializer: D,
    ) -> Result<McpPlanRemoteInstallMethod, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "remote" {
            return Err(serde::de::Error::unknown_variant(&value, &["remote"]));
        }
        <McpPlanRemoteInstallMethod>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// An MCP server card to be retrieved from a URL through the runtime's hardened fetch boundary.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerCardUrl {
    /// Discriminator: the card is URL-backed, and carries no embedded data
    #[serde(deserialize_with = "McpServerCardUrl::deserialize_kind")]
    pub kind: McpServerCardUrlKind,
    /// Media type the card is expected to conform to.
    pub media_type: McpServerCardMediaType,
    /// Card URL. Retrieved only through the runtime's hardened boundary, with scheme, credential, address-range, redirect, timeout, and response-size controls applied. Never logged.
    pub url: String,
}

impl McpServerCardUrl {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<McpServerCardUrlKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "url" {
            return Err(serde::de::Error::unknown_variant(&value, &["url"]));
        }
        <McpServerCardUrlKind>::deserialize(serde::de::value::StringDeserializer::<D::Error>::new(
            value,
        ))
    }
}

/// An MCP server card supplied inline as an inert document.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerCardEmbedded {
    /// The card document verbatim, treated as inert untrusted bytes. The runtime parses and validates it; the host is not expected to interpret it. Never logged.
    pub data: String,
    /// Discriminator: the card is embedded, and carries no URL
    #[serde(deserialize_with = "McpServerCardEmbedded::deserialize_kind")]
    pub kind: McpServerCardEmbeddedKind,
    /// Media type the card is expected to conform to.
    pub media_type: McpServerCardMediaType,
}

impl McpServerCardEmbedded {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<McpServerCardEmbeddedKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "embedded" {
            return Err(serde::de::Error::unknown_variant(&value, &["embedded"]));
        }
        <McpServerCardEmbeddedKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// Existing persisted restoration metadata for one proposal file.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgeProposalManifestEntry {
    /// Expected content hash after generation; null means deletion.
    #[serde(rename = "after_hash", skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "ForgeProposalManifestEntry::deserialize_present_nullable"
    )]
    pub after_hash: Option<Option<String>>,
    /// Captured content before generation. Absence remains distinct from explicit null.
    #[serde(rename = "before_content", skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "ForgeProposalManifestEntry::deserialize_present_nullable"
    )]
    pub before_content: Option<Option<String>>,
    /// Content hash before generation; null means that no file existed.
    #[serde(rename = "before_hash", skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "ForgeProposalManifestEntry::deserialize_present_nullable"
    )]
    pub before_hash: Option<Option<String>>,
    /// File-change classification.
    #[serde(rename = "change_type")]
    pub change_type: ForgeProposalChangeType,
    /// Original path of a renamed file.
    #[serde(rename = "old_path", skip_serializing_if = "Option::is_none")]
    pub old_path: Option<String>,
    /// Path in the proposal's working tree.
    pub path: String,
}

impl ForgeProposalManifestEntry {
    fn deserialize_present_nullable<'de, D, T>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error>
    where
        D: serde::Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

/// A tool request from an external conversation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryImportToolRequest {
    /// Original tool arguments.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "HistoryImportToolRequest::deserialize_present_nullable"
    )]
    pub arguments: Option<Option<serde_json::Value>>,
    /// Original tool name.
    pub name: String,
    /// Identifier shared with the invocation and result.
    pub tool_call_id: String,
}

impl HistoryImportToolRequest {
    fn deserialize_present_nullable<'de, D, T>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error>
    where
        D: serde::Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

/// A tool invocation from an external conversation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryImportToolInvocation {
    /// Original tool arguments.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "HistoryImportToolInvocation::deserialize_present_nullable"
    )]
    pub arguments: Option<Option<serde_json::Value>>,
    /// Identifier shared with the tool request and result.
    pub tool_call_id: String,
    /// Original tool name.
    pub tool_name: String,
    /// Identifier shared with records from the original turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
}

impl HistoryImportToolInvocation {
    fn deserialize_present_nullable<'de, D, T>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error>
    where
        D: serde::Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

/// A custom-model presence marker; descriptor values do not affect resolution.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelDefaultResolutionCustomModel {}

/// Catalog facts used by default resolution, with the original catalog field names.
/// Other catalog fields do not affect resolution and are ignored on input.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelDefaultResolutionCatalogEntry {
    /// Billing facts used to select an eligible default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing: Option<ModelDefaultResolutionBilling>,
    /// Presence allows warn-only issues on a custom model.
    #[serde(rename = "custom_model", skip_serializing_if = "Option::is_none")]
    pub custom_model: Option<ModelDefaultResolutionCustomModel>,
    /// Model identifier.
    pub id: String,
    /// Issues used for availability, family aliases, and limitation warnings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issues: Option<Vec<ModelDefaultResolutionIssue>>,
    /// False excludes a provider model from default fallback.
    #[serde(
        rename = "model_picker_enabled",
        skip_serializing_if = "Option::is_none"
    )]
    pub model_picker_enabled: Option<bool>,
    /// Provider identity used to validate saved provider/model pairs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provider_id: Option<String>,
    /// Display name used in limitation warnings.
    pub name: String,
    /// Catalog policy state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<ModelDefaultResolutionPolicy>,
    /// Preview models cannot satisfy a saved family alias.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<bool>,
}

/// Catalog facts used to resolve the selected model.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelResolveSelectionCatalogEntry {
    /// Billing facts used for default selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing: Option<ModelDefaultResolutionBilling>,
    /// Presence identifies a custom model.
    #[serde(rename = "custom_model", skip_serializing_if = "Option::is_none")]
    pub custom_model: Option<ModelDefaultResolutionCustomModel>,
    /// Model identifier.
    pub id: String,
    /// Availability and limitation advisories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issues: Option<Vec<ModelDefaultResolutionIssue>>,
    /// Whether this model is eligible for picker fallback.
    #[serde(
        rename = "model_picker_enabled",
        skip_serializing_if = "Option::is_none"
    )]
    pub model_picker_enabled: Option<bool>,
    /// Provider identity attached to this model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provider_id: Option<String>,
    /// Display name for diagnostic messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Catalog policy state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<ModelDefaultResolutionPolicy>,
    /// Preview state used for family aliases.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<bool>,
    /// Provider metadata, including a fallback provider identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<serde_json::Value>,
}

/// Pending permission prompt reconstructed from event history, with request ID and user-facing prompt details.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingPermissionRequest {
    /// Runtime-computed approval policy captured on the originating permission request. Absent for older runtimes and historical events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_policy: Option<PermissionApprovalPolicy>,
    /// Canonical runtime-owned Assisted Permissions assessment captured on the originating permission request. Absent for historical events.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assisted_approval_assessment: Option<AssistedApprovalAssessment>,
    /// Runtime-generated plain-language summary of detected shell command effects captured on the originating permission request. Display-only and heuristic; absent when not applicable or for historical events.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_summary: Option<String>,
    /// Permission-recovery episode that authorized this request to surface for interactive attention
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_episode_id: Option<String>,
    /// The user-facing permission prompt details (commands, write, read, mcp, url, memory, custom-tool, path, hook)
    pub request: PermissionPromptRequest,
    /// Unique identifier for the pending permission request
    pub request_id: RequestId,
}

/// A marketplace plugin with its installation state in the session's profile.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMarketplaceSearchEntry {
    /// Description declared by the marketplace entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether this profile has an installation of this plugin from this marketplace.
    pub installed: bool,
    /// Plugin source accepted by session.plugins.install.
    pub install_spec: String,
    /// Runtime activation state for a plugin read directly from its marketplace directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<PluginMarketplaceLiveState>,
    /// Configured marketplace name.
    pub marketplace: String,
    /// Plugin-supplied catalog metadata. These fields grant no session or managed-policy authority.
    pub metadata: serde_json::Value,
    /// Name declared by the marketplace entry.
    pub name: String,
    /// Marketplace source shown for this catalog entry, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// Version declared by the marketplace entry, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// An MCP form elicitation prompt with its default mode made explicit.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UIFormElicitationPrompt {
    /// MCP request metadata.
    #[serde(rename = "_meta", skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, serde_json::Value>>,
    /// Message that explains the requested information.
    pub message: String,
    /// Elicitation mode, always form.
    pub mode: UIFormElicitationPromptMode,
    /// Schema of the form fields.
    pub requested_schema: UIElicitationSnapshotSchema,
    /// MCP task metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<McpTaskMetadata>,
    /// MCP extension properties not declared by this SDK.
    #[serde(flatten)]
    pub additional_properties: HashMap<String, serde_json::Value>,
}

/// An MCP URL elicitation prompt.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UIUrlElicitationPrompt {
    /// MCP request metadata.
    #[serde(rename = "_meta", skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, serde_json::Value>>,
    /// MCP identity of the browser request.
    pub elicitation_id: String,
    /// Message that explains the browser action.
    pub message: String,
    /// Elicitation mode, always URL.
    pub mode: UIUrlElicitationPromptMode,
    /// MCP task metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<McpTaskMetadata>,
    /// Browser destination supplied by the MCP server.
    pub url: String,
    /// MCP extension properties not declared by this SDK.
    #[serde(flatten)]
    pub additional_properties: HashMap<String, serde_json::Value>,
}

/// An unanswered elicitation request.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UIPendingElicitation {
    /// MCP source of the request, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elicitation_source: Option<String>,
    /// Runtime-verified display name of the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elicitation_source_display_name: Option<String>,
    /// Original form or URL prompt.
    pub request: UIElicitationPrompt,
    /// Runtime identity accepted by the elicitation response method.
    pub request_id: RequestId,
}

/// MCP CreateMessageResult payload (with optional 'tools' extension), present when action='success'. Treated as opaque at the schema layer; consumers should construct/consume it per the MCP CreateMessageResult shape.
#[doc = experimental_type_docs!()]
pub type McpExecuteSamplingResult = HashMap<String, serde_json::Value>;

/// A standard MCP tool result.
#[doc = experimental_type_docs!()]
pub type McpToolResult = HashMap<String, serde_json::Value>;

experimental_wire! { closed_enum;
    /// Canonical availability treatment for an account row.
    pub enum AccountHealth {
        /// The account is available and may be switchable.
        Available => "available",
        /// The account is intentionally unavailable, for example because access is disabled or the platform is unsupported.
        Unavailable => "unavailable",
        /// Availability has not been checked, or a transient or retryable check failed.
        Warning => "warning",
        /// Authentication or saved credentials require user action.
        Error => "error",
    }

    /// The provider kind of a signed-in account.
    pub enum AccountKind {
        /// An OAuth github.com account.
        GitHub => "gitHub",
        /// A GitHub Enterprise Cloud account on a non-github.com host, e.g. *.ghe.com.
        GitHubEnterpriseCloud => "gitHubEnterpriseCloud",
        /// A GitHub (EMU) account derived from a base Entra identity.
        EntraEmu => "entraEmu",
        /// A base Microsoft Entra identity.
        Entra => "entra",
        /// A selectable Microsoft 365 Copilot inference account, backed by a base Entra identity or an external bearer.
        Microsoft365Copilot => "microsoft365Copilot",
    }

    /// Authentication type
    pub enum AuthInfoType {
        /// Authentication provided by a GitHub App HMAC credential.
        Hmac => "hmac",
        /// Authentication resolved from environment-provided credentials.
        Env => "env",
        /// Authentication from an interactive user sign-in.
        User => "user",
        /// Authentication from a selected provider-owned account, without a GitHub credential.
        Account => "account",
        /// Authentication delegated to the GitHub CLI.
        GhCli => "gh-cli",
        /// Authentication from an API key credential.
        ApiKey => "api-key",
        /// Authentication from a GitHub token.
        Token => "token",
        /// Authentication from an SDK GitHub token callback.
        TokenProvider => "token-provider",
        /// Authentication from a Copilot API token.
        CopilotApiToken => "copilot-api-token",
    }

    /// Controls whether an account quota read can contact the provider.
    pub enum QuotaCachePolicy {
        /// Reuse recent readings and fetch missing or stale data, as when cachePolicy is omitted.
        Default => "default",
        /// Read local observations without resolving credentials or contacting the provider.
        CacheOnly => "cacheOnly",
        /// Fetch the latest quota from the provider.
        Refresh => "refresh",
    }

    /// Resolved Anthropic adaptive-thinking capability for a model.
    pub enum AdaptiveThinkingSupport {
        /// The model does not accept thinking.type='adaptive'
        Unsupported => "unsupported",
        /// The model accepts adaptive thinking but also accepts thinking.type='enabled'
        Optional => "optional",
        /// The model defaults to adaptive thinking and rejects thinking.type='enabled' with HTTP 400, but still accepts thinking.type='disabled' (e.g. opus-4.7/4.8/5, sonnet-5)
        Required => "required",
        /// The model accepts only thinking.type='adaptive'; 'enabled', 'disabled', and an omitted thinking block all fail with HTTP 400 (e.g. fable, mythos)
        AdaptiveOnly => "adaptive_only",
    }

    /// Where the agent definition was loaded from
    pub enum AgentInfoSource {
        /// Agent loaded from the user's personal agent configuration.
        User => "user",
        /// Agent loaded from the current project's repository configuration.
        Project => "project",
        /// Agent inherited from a parent project or workspace.
        Inherited => "inherited",
        /// Agent provided by a remote runtime or service.
        Remote => "remote",
        /// Agent contributed by an installed plugin.
        Plugin => "plugin",
        /// Agent built into the Copilot runtime.
        Builtin => "builtin",
    }

    /// The request-local callback's admission boundary.
    pub(crate) enum AhpSessionAdmissionPhase {
        /// Recheck the original guard after runtime-owned deferred work.
        Check => "check",
        /// Acknowledge admission immediately before the runtime commits the host write.
        Admit => "admit",
    }

    /// Outcome of applying the session-idle Autopilot continuation policy.
    pub enum AutopilotEvaluateIdleContinuationOutcome {
        /// The policy admitted and scheduled another Autopilot turn.
        Continued => "continued",
        /// No Autopilot continuation was scheduled after the policy was applied.
        Stopped => "stopped",
        /// The session was not eligible for an Autopilot continuation.
        NotApplicable => "notApplicable",
    }

    /// Current normalized autopilot objective lifecycle status.
    pub enum AutopilotObjectiveStatus {
        /// The objective is actively running.
        Active => "active",
        /// The objective is paused and may be resumed.
        Paused => "paused",
        /// The objective completed.
        Completed => "completed",
    }

    /// The product serving the model, reported in telemetry as `model_provider`.
    pub enum ProviderConfigModelProvider {
        /// OpenAI API.
        Openai => "openai",
        /// Anthropic API.
        Anthropic => "anthropic",
        /// Azure OpenAI Service.
        AzureOpenai => "azure_openai",
        /// Ollama.
        Ollama => "ollama",
        /// LM Studio.
        LmStudio => "lm_studio",
        /// Foundry Local.
        FoundryLocal => "foundry_local",
        /// llama.cpp server.
        LlamaCpp => "llama_cpp",
    }

    /// Provider transport. Defaults to "http".
    pub enum ProviderConfigTransport {
        /// HTTP request/streaming transport.
        Http => "http",
        /// WebSocket transport.
        Websockets => "websockets",
    }

    /// Provider type. Defaults to "openai" for generic OpenAI-compatible APIs.
    pub enum ProviderConfigType {
        /// Generic OpenAI-compatible API.
        Openai => "openai",
        /// Azure OpenAI Service endpoint.
        Azure => "azure",
        /// Anthropic API endpoint.
        Anthropic => "anthropic",
        /// Experimental: Google Gemini API endpoint, served over the native Gemini Interactions API.
        Google => "google",
        /// On-device Windows ML model with a local GGUF path.
        Winml => "winml",
    }

    /// Wire API format (openai/azure only). Defaults to "completions".
    pub enum ProviderConfigWireApi {
        /// OpenAI Chat Completions wire format.
        Completions => "completions",
        /// OpenAI Responses API wire format.
        Responses => "responses",
    }

    /// Copilot Fusion tier, matching the CLI's `--fusion-tier`. The runtime resolves each tier to the Auto routing preference it stands for, using the same runtime-owned bindings as the CLI; reads report that preference as `autoTier`, and `session.model.getCurrent` and Auto switch results also report the resolved tier once the session's Auto tier metadata is known.
    pub enum FusionTier {
        /// Copilot Fusion Standard, which balances capability, speed, and cost.
        Standard => "standard",
        /// Copilot Fusion High.
        High => "high",
        /// Copilot Fusion Max, which prioritizes quality.
        Max => "max",
    }

    /// Canonical digest algorithm for a validated MCP card
    pub enum CardDigestAlgorithm {
        /// SHA-256 over RFC 8785 canonical JSON encoded as UTF-8.
        Sha256Rfc8785 => "sha256-rfc8785",
    }

    /// Why the catalog authority did not accept the caller's identity
    pub enum CatalogAuthenticationRequiredReason {
        /// No credential was presented, so there is nothing to refresh and the caller must sign in.
        NoCredential => "no-credential",
        /// A credential was presented and its lifetime has elapsed. A silent refresh is worth attempting before prompting anyone.
        CredentialExpired => "credential-expired",
        /// A credential was presented and the authority refused it, for example because it was revoked, malformed, or issued for another audience. Refreshing the same rejected credential is not useful; the caller must sign in again.
        CredentialRejected => "credential-rejected",
    }

    /// JSON MCP card media type accepted for install planning
    pub enum McpServerCardMediaType {
        /// The current MCP server card media type.
        ApplicationMcpServerCardJson => "application/mcp-server-card+json",
        /// The legacy MCP server card media type, accepted for compatibility.
        ApplicationMcpServerJson => "application/mcp-server+json",
    }

    /// A wire feature a caller can require of the catalog surface, negotiated per request. A grant means the runtime understands the feature's contract, not that the deployment has enabled the operation; typed unavailable results report availability separately.
    pub enum CatalogCapability {
        /// Understands the current `application/mcp-server-card+json` media type.
        McpServerCard => "mcp-server-card",
        /// Understands the legacy `application/mcp-server+json` media type.
        LegacyMcpServerCard => "legacy-mcp-server-card",
        /// Understands `application/ai-skill` candidates as discovery-only and typed non-installable.
        AiSkillDiscovery => "ai-skill-discovery",
        /// Understands opt-in `application/vnd.github.copilot-plugin` candidates and their typed identity, version, source, and compatibility fields.
        AgentPluginDiscovery => "agent-plugin-discovery",
        /// Extends agent-plugin-discovery to Claude plugin (`application/vnd.anthropic.claude-plugin+json`) and portable Agent Plugin (`application/agent-plugin+json`) candidates, each reporting its format as its media type. Requires agent-plugin-discovery; without it, plugin searches return only Copilot plugins.
        AgentPluginFormats => "agent-plugin-formats",
        /// Understands side-effect-free MCP install-plan requests, results, and plan handles; `planning-unavailable` separately reports that planning is not enabled.
        McpInstallPlanning => "mcp-install-planning",
        /// Understands plans that enumerate every eligible transport rather than a single preferred one.
        MultipleTransportChoice => "multiple-transport-choice",
        /// Understands explicit numbered navigation and authority-reported pagination metadata with opaque tokens. Advertised and granted only when requested.
        CatalogSearchPagination => "catalog-search-pagination",
        /// Understands versioned candidate trust snapshots. Protocol-3 callers must require this capability before the runtime adds the optional snapshot field.
        TrustSnapshot => "trust-snapshot",
        /// Understands exact candidate selection through model-safe opaque references and host-only candidate-handle hand-off.
        CatalogSelection => "catalog-selection",
        /// Requires an eligible credential for the selected GitHub.com account before search egress and prohibits client-side anonymous retry, including after HTTP 401 or 403. The credential is scoped to the fixed catalog authority without redirect forwarding. Neither a grant nor successful response proves that the authority accepted the identity or selected a particular backend. Preserve this requirement on every page and retry; callers omitting it retain optional authentication.
        CatalogSearchCredentialRequired => "catalog-search-credential-required",
        /// Captures the exact existing native session, account, host and connection for authenticated catalogue search, selection and planning. Requires catalog-search-credential-required; does not grant installation or create a session.
        CatalogSearchSessionBound => "catalog-search-session-bound",
        /// Understands initial-page official-product recommendations for a full task and product with fixed pageSize 10. Requires session-bound, credential-required catalogue support. No anonymous retry, broad-search fallback or continuation. Authentication uses the selected GitHub.com user credential; successful capability negotiation does not establish service acceptance.
        CatalogRecommend => "catalog-recommend",
        /// Understands effect-free preparation, exact human-confirmed apply and owned removal for fully resolved personal remote MCP choices without supplied inputs or configured secrets. Advertised only when the real producer and lower owned admission are linked; requires original connection and bound session authority for new work.
        McpConfirmedRemoteInstallation => "mcp-confirmed-remote-installation",
        /// Extends mcp-confirmed-remote-installation to declared non-secret header and URL values and receipt-owned header secrets for personal remote MCP choices. Requires mcp-confirmed-remote-installation and bound session authority. Secret values are written only to the reviewed backend after confirmation and are never returned; package and stdio choices remain unsupported. Advertised only when owned secret effects and owned secret activation are linked.
        McpConfiguredRemoteInstallation => "mcp-configured-remote-installation",
        /// Understands verified Agent Finder Skill install, uninstall, recovery and installation-scoped enablement APIs. Advertised only by runtimes with the Skill installation engine linked; acquisition may still be refused as feature-disabled per selected session.
        SkillConfirmedInstallation => "skill-confirmed-installation",
        /// Understands `installability`, the reviewable `installPlan` and the optional materialisation `handle` on Agent Plugin candidates, and the verified Agent Plugin installation APIs plugins.planInstall and plugins.applyInstall, and Agent Plugin plans from catalog.planInstallFromReference. Requires agent-plugin-discovery; without it, plugin candidates are unchanged. Advertised only by runtimes with the plugin installer linked; acquisition may still be refused as feature-disabled per selected session.
        AgentPluginConfirmedInstallation => "agent-plugin-confirmed-installation",
        /// Understands catalog.planInstallFromReference, which plans installing whatever resource an Agent Finder materialisation reference pins. It plans only kinds whose installation capability the caller also requires: skill-confirmed-installation for Skills, agent-plugin-confirmed-installation for Agent Plugins. Advertised only by runtimes with the Skill installation engine linked.
        CatalogReferenceInstallation => "catalog-reference-installation",
        /// Extends catalog-reference-installation so catalog.planInstallFromReference also plans a materialisation reference that pins an MCP server, returning an mcp-install-planned outcome that continues through mcp.prepareInstall and mcp.applyInstall. Requires catalog-reference-installation and mcp-confirmed-remote-installation, and is honoured only when the caller requires all three. Callers that omit it keep receiving unsupported-resource for an MCP reference. Advertised only when the MCP installation engine is linked.
        CatalogReferenceMcpInstallation => "catalog-reference-mcp-installation",
        /// Understands catalog.getSavedFeed and catalog.getGeneratedFeed, which retrieve a saved or generated feed with entries projected exactly like catalog.search candidates. Requires catalog-search-credential-required; add catalog-search-session-bound to bind the retrieval to a selected session.
        CatalogFeeds => "catalog-feeds",
        /// Understands the optional `categories` filter on catalog.search, which the runtime forwards to the catalog authority. Required to send the filter, so an older runtime refuses the request instead of silently returning unfiltered results.
        CatalogSearchCategories => "catalog-search-categories",
    }

    /// Which wire-contract rule an upstream response broke
    pub enum CatalogContractViolationReason {
        /// A result carried both a URL and embedded data, when exactly one is permitted.
        BothUrlAndData => "both-url-and-data",
        /// A result carried neither a URL nor embedded data, when exactly one is required.
        NeitherUrlNorData => "neither-url-nor-data",
        /// Two results claimed the same collision key: normalised identity for existing kinds, or normalised identity and declared version for Agent Plugins.
        DuplicateIdentity => "duplicate-identity",
        /// A result declared no media type, or one this contract does not model.
        UnknownMediaType => "unknown-media-type",
    }

    /// Which request field was rejected locally or by the catalog authority
    pub enum CatalogInvalidRequestField {
        /// The selected existing attached session was missing, malformed or unavailable.
        PolicySessionId => "policySessionId",
        /// The search query was empty or longer than permitted.
        Query => "query",
        /// The requested recommendation product was missing, blank or longer than permitted.
        Product => "product",
        /// The requested result count fell outside its permitted range.
        Limit => "limit",
        /// The requested candidate kinds were empty or contained a duplicate.
        Kinds => "kinds",
        /// The negotiation block was missing or malformed.
        Contract => "contract",
        /// The plan source was missing or malformed.
        Source => "source",
        /// The supplied card was missing its media type, URL, or data.
        Card => "card",
        /// The requested configuration scope is not one this runtime writes.
        Scope => "scope",
        /// The pagination token or target was invalid, or the authority rejected the continuation. Repeat the search without page.
        Page => "page",
        /// The locally owned session identifier was missing or malformed.
        SessionId => "sessionId",
        /// The opaque selection reference was missing or malformed.
        SelectionRef => "selectionRef",
        /// The terminal selection outcome was missing or unsupported.
        Outcome => "outcome",
        /// The saved feed ID, or the generated feed strategy or key, was missing or malformed.
        Feed => "feed",
        /// The trust tier filter was empty, repeated a tier or named an unknown tier.
        TrustTiers => "trustTiers",
        /// The category filter was empty, too long, repeated a category or contained a value that is not a lowercase slug.
        Categories => "categories",
    }

    /// Media type a catalog card is interpreted as
    pub enum CatalogMediaType {
        /// The current MCP server card media type.
        ApplicationMcpServerCardJson => "application/mcp-server-card+json",
        /// The legacy MCP server card media type, accepted for compatibility.
        ApplicationMcpServerJson => "application/mcp-server+json",
        /// An AI skill card. Representable and searchable, but typed non-installable.
        ApplicationAiSkill => "application/ai-skill",
        /// An inert Agent Plugin descriptor.
        ApplicationVndGitHubCopilotPlugin => "application/vnd.github.copilot-plugin",
        /// An inert Claude plugin descriptor, surfaced only under the agent-plugin-formats capability.
        ApplicationVndAnthropicClaudePluginJson => "application/vnd.anthropic.claude-plugin+json",
        /// An inert portable Agent Plugin descriptor, surfaced only under the agent-plugin-formats capability.
        ApplicationAgentPluginJson => "application/agent-plugin+json",
    }

    /// How a card failed validation
    pub enum CatalogMalformedCardReason {
        /// The document is not well-formed JSON.
        InvalidJson => "invalid-json",
        /// The document does not satisfy its media type's schema.
        SchemaViolation => "schema-violation",
        /// The declared media type is not one this runtime understands.
        UnsupportedMediaType => "unsupported-media-type",
        /// A field the media type requires is absent.
        MissingRequiredField => "missing-required-field",
        /// The document exceeded the permitted size.
        SizeLimitExceeded => "size-limit-exceeded",
    }

    /// Why capability and protocol-version negotiation refused a caller
    pub enum CatalogNegotiationRefusedReason {
        /// The caller's protocol version is below the lowest this runtime serves.
        UnsupportedProtocolVersion => "unsupported-protocol-version",
        /// The caller requires at least one capability this runtime cannot honour.
        UnsupportedCapability => "unsupported-capability",
    }

    /// Categorised network failure, low cardinality so it can be aggregated without carrying a URL
    pub enum CatalogNetworkFailureReason {
        /// No network is available, so nothing was attempted.
        Offline => "offline",
        /// The authority's name could not be resolved.
        Dns => "dns",
        /// The request exceeded its time budget.
        Timeout => "timeout",
        /// The TLS handshake or certificate validation failed.
        Tls => "tls",
        /// The connection was refused or reset.
        ConnectionRefused => "connection-refused",
        /// The configured proxy returned 407 and requires authentication.
        ProxyAuthenticationRequired => "proxy-authentication-required",
        /// The authority rate-limited requests and supplied or implied a bounded cooldown.
        RateLimited => "rate-limited",
        /// The authority returned a transient 5xx response.
        ServiceUnavailable => "service-unavailable",
        /// The authority returned another status the runtime treats as a failure.
        HttpStatus => "http-status",
        /// The response exceeded the permitted size.
        ResponseTooLarge => "response-too-large",
        /// A redirect was refused by the runtime's redirect policy.
        RedirectRejected => "redirect-rejected",
    }

    /// Which authority produced a policy decision
    pub enum McpPlanPolicySource {
        /// No policy applied, so the server is permitted by default.
        None => "none",
        /// An enterprise allowlist evaluated the server.
        EnterpriseAllowlist => "enterprise-allowlist",
        /// The registry the card came from evaluated the server.
        RegistryPolicy => "registry-policy",
        /// Local trust settings evaluated the server.
        LocalTrust => "local-trust",
    }

    pub enum SkillInstallationScope {
        /// The user's personal Copilot home.
        Personal => "personal",
    }

    /// Owned Skill state observed from files and receipts.
    pub enum SkillInstallationOwnershipState {
        /// Owned files and receipt evidence match.
        Intact => "intact",
        /// Owned files no longer match the receipt.
        Modified => "modified",
        /// Ownership evidence requires recovery before mutation.
        RecoveryRequired => "recovery-required",
    }

    /// Bound-session observation after reconciling persisted enablement.
    pub enum SkillInstallationSessionState {
        /// The selected session has loaded this Skill and it is enabled.
        LoadedEnabled => "loaded-enabled",
        /// The selected session has loaded this Skill or settings and it is disabled.
        LoadedDisabled => "loaded-disabled",
        /// The selected session has not loaded Skills after the latest change.
        NotLoaded => "not-loaded",
        /// The selected session could not be inspected.
        UnknownValue => "unknown",
    }

    /// How a reviewed plugin's MCP server is reached.
    pub enum PluginInstallationMcpTransport {
        /// An HTTP or SSE server reached over the network, which may ask the user to sign in.
        Remote => "remote",
        /// A command the plugin runs on this machine.
        Local => "local",
    }

    /// Whether a planned configuration change would create or modify an entry
    pub enum McpPlanConfigurationOperation {
        /// Creates a configuration entry that does not exist yet.
        Add => "add",
        /// Modifies a configuration entry that already exists.
        Update => "update",
    }

    /// Configuration scope an MCP install plan targets
    pub enum McpPlanScope {
        /// The user's own MCP configuration.
        User => "user",
    }

    /// What policy decided for a planned server
    pub enum McpPlanPolicyDecision {
        /// Policy permits the server.
        Allowed => "allowed",
        /// Policy forbids the server, so the plan cannot be applied.
        Blocked => "blocked",
        /// Policy permits the server only after an explicit approval.
        RequiresApproval => "requires-approval",
    }

    /// Discriminator for a package-backed transport choice
    pub enum McpPlanPackageInstallMethod {
        /// Install and run a local package.
        Package => "package",
    }

    /// Where a required value is applied when the planned server is launched
    pub enum McpPlanValueCategory {
        /// Set as an environment variable on the launched process.
        EnvironmentVariable => "environment-variable",
        /// Passed to the runtime that launches the package.
        RuntimeArgument => "runtime-argument",
        /// Passed to the packaged server itself.
        PackageArgument => "package-argument",
        /// Sent as a request header to a remote endpoint.
        Header => "header",
        /// Substituted into the remote endpoint URL.
        UrlVariable => "url-variable",
    }

    /// Discriminator for a scalar required value
    pub enum McpPlanRequiredValueScalarKind {
        /// The value uses one scalar type.
        Scalar => "scalar",
    }

    /// Scalar type a required value must conform to
    pub enum McpPlanScalarValueType {
        /// Free text.
        String => "string",
        /// A number.
        Number => "number",
        /// A boolean.
        Boolean => "boolean",
        /// A filesystem path.
        Path => "path",
    }

    /// Discriminator for an enumerated required value
    pub enum McpPlanRequiredValueEnumKind {
        /// The value uses a fixed non-empty enumeration.
        Enum => "enum",
    }

    /// Discriminator for an enumerated required value
    pub enum McpPlanEnumValueType {
        /// One of a fixed, non-empty set of permitted values.
        Enum => "enum",
    }

    /// Transport exposed by a locally launched package
    pub enum McpPlanPackageTransport {
        /// A locally launched process spoken to over standard input and output.
        Stdio => "stdio",
    }

    /// Discriminator for a remote-endpoint transport choice
    pub enum McpPlanRemoteInstallMethod {
        /// Connect to a remote endpoint.
        Remote => "remote",
    }

    /// Transport exposed by a remote endpoint
    pub enum McpPlanRemoteTransport {
        /// An HTTP endpoint.
        Http => "http",
        /// A streamable HTTP endpoint.
        StreamableHttp => "streamable-http",
        /// A server-sent events endpoint.
        Sse => "sse",
    }

    /// Discriminator for a URL-backed MCP server card
    pub enum McpServerCardUrlKind {
        /// Retrieve the card from its URL.
        Url => "url",
    }

    /// Discriminator for an embedded MCP server card
    pub enum McpServerCardEmbeddedKind {
        /// Use the embedded card document.
        Embedded => "embedded",
    }

    /// Which hardened-fetch control refused a retrieval
    pub enum CatalogUnsafeRetrievalReason {
        /// The URL used a scheme the runtime refuses to fetch.
        BlockedScheme => "blocked-scheme",
        /// The URL embedded credentials.
        CredentialsInUrl => "credentials-in-url",
        /// The URL resolved to a loopback, private, link-local, or cloud metadata address.
        BlockedAddress => "blocked-address",
        /// A redirect target resolved to a blocked address.
        RedirectToBlockedAddress => "redirect-to-blocked-address",
        /// The configured proxy policy refused the request.
        ProxyRejected => "proxy-rejected",
        /// The authority is not permitted for card retrieval.
        HostNotPermitted => "host-not-permitted",
    }

    /// Why a catalog operation is not available on this runtime
    pub enum CatalogUnavailableReason {
        /// Bounded search is not wired up on this runtime build.
        SearchUnavailable => "search-unavailable",
        /// Install planning is not wired up on this runtime build.
        PlanningUnavailable => "planning-unavailable",
        /// Exact candidate selection is not available in this session or runtime.
        SelectionUnavailable => "selection-unavailable",
        /// No catalog authority is configured for this runtime.
        AuthorityNotConfigured => "authority-not-configured",
        /// The surface is disabled by policy on this runtime.
        DisabledByPolicy => "disabled-by-policy",
        /// The requested saved feed, or generated feed strategy or key, does not exist.
        FeedNotFound => "feed-not-found",
        /// Managed policy could not be checked for the selected session, so the operation failed closed.
        PolicyUnavailable => "policy-unavailable",
    }

    /// Relationship of the backend-reported count to the complete query result set.
    pub enum CatalogSearchTotalCountRelation {
        /// No exact/full-query or lower-bound guarantee is available.
        UnknownValue => "unknown",
    }

    /// Repository host type
    pub enum SessionContextHostType {
        /// Session repository is hosted on GitHub.
        GitHub => "github",
        /// Session repository is hosted on Azure DevOps.
        Ado => "ado",
    }

    /// What a remote host says one of its sessions is doing right now. Deliberately coarse: this is what a host can report for EVERY session in a catalogue listing, without a client subscribing to each one. AHP's `SessionSummary.status` is the source today; `input-needed` covers both a permission prompt and an `ask_user` question, since the summary does not say which.
    pub enum RemoteSessionHostStatus {
        /// No turn is running.
        Idle => "idle",
        /// A turn is running.
        Working => "working",
        /// The session is blocked on the user: a permission prompt or an `ask_user` question.
        InputNeeded => "input-needed",
        /// The session ended its last turn in an error.
        Error => "error",
    }

    /// Whether the remote task originated from CCA or CLI `--remote`.
    pub enum RemoteSessionMetadataTaskType {
        /// GitHub Copilot coding agent task.
        Cca => "cca",
        /// CLI remote task.
        Cli => "cli",
    }

    /// Optional completion hint for the input (e.g. 'directory' for filesystem path completion)
    pub enum SlashCommandInputCompletion {
        /// Input should complete filesystem directories.
        Directory => "directory",
    }

    /// Coarse command category for grouping and behavior: runtime built-in, skill-backed command, or SDK/client-owned command
    pub enum SlashCommandKind {
        /// Command implemented by the runtime.
        Builtin => "builtin",
        /// Command backed by a skill.
        Skill => "skill",
        /// Command registered by an SDK client or extension.
        Client => "client",
    }

    /// Neutral SDK discriminator for the connected remote session kind.
    pub enum ConnectedRemoteSessionMetadataKind {
        /// Remote CLI session.
        RemoteSession => "remote-session",
        /// GitHub Copilot coding agent session.
        CodingAgent => "coding-agent",
    }

    /// Stable OAuth scope whose absence prevents Connector management.
    pub enum ConnectorAuthorizationScope {
        /// Allows Copilot to manage Connector connections and use their tools.
        WritePluginGatewayConnections => "write_plugin_gateway_connections",
    }

    /// Availability of the EXPERIMENTAL session connector API.
    pub enum ConnectorAvailability {
        /// The resolved Connector feature is enabled and Connector requests are permitted.
        Enabled => "enabled",
        /// The resolved Connector feature is off. No Connector service request is made while disabled.
        Disabled => "disabled",
        /// The session has no eligible host-owned GitHub account or does not support local Connector projection.
        Unavailable => "unavailable",
    }

    /// Authoritative service connection state for one Connector.
    pub enum ConnectorCatalogStatus {
        /// The Connector is available but not connected.
        NotConnected => "not_connected",
        /// The Connector service is still completing connection or consent.
        Pending => "pending",
        /// The Connector is connected and may contribute MCP servers.
        Connected => "connected",
        /// The Connector service reports an unusable connection.
        Error => "error",
        /// The service returned a future or unrecognized state.
        UnknownValue => "unknown",
    }

    /// Live MCP status of one Connector-owned runtime server.
    pub enum ConnectorMcpStatus {
        /// The server is connected and its tools are available.
        Connected => "connected",
        /// The server connection is still being established.
        Pending => "pending",
        /// The server requires refreshed GitHub authorization.
        NeedsAuth => "needs_auth",
        /// The server failed to connect or initialize.
        Failed => "failed",
        /// The server is intentionally stopped, including when managed policy blocks it.
        Stopped => "stopped",
        /// The server is configured but explicitly disabled.
        Disabled => "disabled",
        /// The Connector currently has no live server configuration.
        NotConfigured => "not_configured",
    }

    /// Type of Copilot license owner requiring SSO.
    pub enum ConnectorSsoOwnerType {
        /// A GitHub organization.
        Organization => "organization",
        /// A GitHub enterprise.
        Enterprise => "enterprise",
    }

    /// Account-wide SSO recovery; hosts may offer browser SSO and sign-in or an authorized replacement token.
    pub enum ConnectorSsoRecovery {
        /// Authorize this token for the license owner's SSO or replace it with an SSO-authorized token.
        AuthorizeToken => "authorize_token",
    }

    /// Source category for a collected debug bundle entry.
    pub enum DebugCollectLogsSource {
        /// Session event log.
        Events => "events",
        /// Process log for the session.
        ProcessLog => "process-log",
        /// Interactive shell log for the session.
        ShellLog => "shell-log",
        /// Caller-provided diagnostic entry.
        Additional => "additional",
    }

    /// Destination kind that was written.
    pub enum DebugCollectLogsResultKind {
        /// A .tgz archive was written.
        Archive => "archive",
        /// A directory containing the collected files was written.
        Directory => "directory",
    }

    /// Whether the supplied diagnostic cursor remained within the retained buffer window.
    pub enum DiagnosticCursorStatus {
        /// The cursor is valid for the current retained window.
        Ok => "ok",
        /// The cursor no longer addresses retained records; reading resumes at the oldest retained record.
        Expired => "expired",
    }

    /// Direction of an observed MCP protocol frame.
    pub enum McpDiagnosticDirection {
        /// Frame emitted by the Copilot MCP client.
        ClientToServer => "client-to-server",
        /// Frame received from the MCP server.
        ServerToClient => "server-to-client",
    }

    /// Category for an MCP diagnostic record.
    pub enum McpDiagnosticKind {
        /// Connection lifecycle transition or failure.
        Lifecycle => "lifecycle",
        /// JSON-RPC protocol frame.
        Protocol => "protocol",
        /// HTTP request or response metadata.
        Http => "http",
        /// Local MCP server standard-error output.
        Stderr => "stderr",
    }

    /// Severity of an emitted diagnostic record.
    pub enum DiagnosticSeverity {
        /// Failure that prevented or interrupted communication.
        Error => "error",
        /// A recoverable warning or server standard-error output.
        Warning => "warning",
        /// Lifecycle transition.
        Info => "info",
        /// Protocol-frame or launch diagnostic.
        Debug => "debug",
        /// HTTP metadata diagnostic.
        Trace => "trace",
    }

    /// Session-scoped diagnostic threshold. Capture is disabled by default and is never persisted with the session.
    pub enum DiagnosticLogLevel {
        /// Disable capture and clear retained diagnostics.
        Off => "off",
        /// Capture failures only.
        Error => "error",
        /// Capture failures, warnings, and stderr.
        Warning => "warning",
        /// Capture lifecycle diagnostics.
        Info => "info",
        /// Capture protocol frames and launch diagnostics.
        Debug => "debug",
        /// Capture HTTP metadata in addition to debug diagnostics.
        Trace => "trace",
    }

    /// Persisted extension discovery source
    pub enum DiscoveredExtensionSource {
        /// Extension discovered from the user's extensions directory.
        User => "user",
        /// Extension contributed by an installed plugin.
        Plugin => "plugin",
    }

    /// Compatibility mode for the persisted extension preference, not session activation. Current runtimes never return load_only and report disabled instead.
    pub enum DiscoveredExtensionMode {
        /// The extension preference is disabled.
        Disabled => "disabled",
        /// Legacy compatibility value. Current runtimes report disabled instead.
        LoadOnly => "load_only",
        /// The extension preference permits loading and management, subject to activation and permissions.
        LoadAndAugment => "load_and_augment",
    }

    /// Kind of component that supplied a provider adapter or row. Attribution does not confer authority.
    pub enum ModelProviderProvenanceSource {
        /// Built into the runtime.
        BuiltIn => "builtIn",
        /// Derived from existing user configuration.
        Configured => "configured",
        /// Supplied by an extension.
        Extension => "extension",
        /// Supplied by an installed plugin.
        Plugin => "plugin",
        /// Supplied by another trusted contributor.
        Custom => "custom",
    }

    /// Typed outcome for a provider operation.
    pub enum ModelProviderOperationOutcomeCode {
        /// The operation completed successfully; an empty inventory is valid.
        Success => "success",
        /// The provider or instance is absent during discovery, status, or model listing. Distinct from a successful empty inventory.
        Absent => "absent",
        /// The provider is configured or expected but could not be reached.
        Unreachable => "unreachable",
        /// The operation failed for a reason other than absence or reachability.
        Failed => "failed",
    }

    /// Direction to page through the session's persisted event history. 'forward' pages from the cursor toward newer events; 'backward' returns the newest window first (tail-first) and pages toward older events. Events within a returned batch are always chronological (oldest-to-newest), even for a backward read.
    pub enum EventsReadDirection {
        /// Page from the cursor toward newer events (default).
        Forward => "forward",
        /// Tail-first: return the newest events and page toward older events.
        Backward => "backward",
    }

    /// How a history read presents binary data that persisted events store once on a private asset record and reference by assetId: tool.execution_complete and hook binaryResultsForLlm entries, and user.message blob attachments.
    pub enum EventsBinaryReferences {
        /// Replace each reference with its inline base64 data (default).
        Resolve => "resolve",
        /// Return each reference with its assetId, mimeType and byteLength but without data, and without loading the asset bytes. Read the bytes with sessions.readBinaryAsset.
        Keep => "keep",
    }

    /// Cursor status: 'ok' means the read succeeded against the requested history; 'expired' means the requested continuation is unavailable. Recovery is endpoint-specific: session.eventLog.read returns a boundary window of remaining active history that may overlap prior pages, while sessions.readPersistedEvents returns an empty terminal page and never switches journal generations. An expired persisted read is not successful completion; a complete persisted snapshot requires cursorStatus 'ok' and hasMore false.
    pub enum EventsCursorStatus {
        /// The read succeeded against the requested history.
        Ok => "ok",
        /// The requested continuation is unavailable; see the endpoint's recovery semantics.
        Expired => "expired",
    }

    /// Extension provenance.
    pub enum ExtensionSource {
        /// Extension discovered from the current project's .github/extensions directory.
        Project => "project",
        /// Extension discovered from the user's ~/.copilot/extensions directory.
        User => "user",
        /// Extension contributed by an installed plugin.
        Plugin => "plugin",
        /// Extension discovered from the current session's state directory (loaded only for this session).
        Session => "session",
        /// Standalone extension supplied by the SDK host through extensionPaths.
        Explicit => "explicit",
    }

    /// Current status: running, dormant, disabled, failed, or starting
    pub enum ExtensionStatus {
        /// The extension process is running.
        Running => "running",
        /// The extension is enabled and discoverable but not yet requested.
        Dormant => "dormant",
        /// The extension is installed but disabled.
        Disabled => "disabled",
        /// The extension failed to start or crashed.
        Failed => "failed",
        /// The extension process is starting.
        Starting => "starting",
    }

    /// Extension preference, independent of workspace readiness.
    pub(crate) enum ExtensionHostMode {
        /// Do not run extension processes or offer management tools.
        Disabled => "disabled",
        /// Run extension processes without management tools.
        LoadOnly => "load_only",
        /// Run extension processes and offer management tools.
        LoadAndAugment => "load_and_augment",
    }

    /// Extension source category permitted by managed policy.
    pub enum ManagedExtensionSource {
        /// Standalone extensions supplied by the host, including runtime built-ins.
        Host => "host",
        /// Extensions from otherwise-eligible active plugins.
        Plugins => "plugins",
        /// Extensions from personal extension directories.
        User => "user",
        /// Extensions from project extension directories.
        Project => "project",
        /// Extensions owned by the session.
        Session => "session",
    }

    /// Runtime-derived standalone extension eligibility.
    pub enum StandaloneExtensionAdmission {
        /// Policy is resolved and permits standalone extensions.
        Allowed => "allowed",
        /// Standalone extensions are prohibited; eligible plugin extensions remain governed by existing plugin controls.
        PluginOnly => "plugin_only",
        /// Managed policy is unresolved; standalone extensions must not execute.
        Pending => "pending",
    }

    /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
    pub enum ExternalToolTextResultForLlmBinaryResultsForLlmType {
        /// Binary image data.
        Image => "image",
        /// Other binary resource data.
        Resource => "resource",
    }

    /// Verbosity for a runtime-owned file logger.
    pub enum FileLogLevel {
        /// Disables level-filtered records. Unconditional log operations still write.
        None => "none",
        /// Includes error records.
        Error => "error",
        /// Includes error, warning, and notice records.
        Warning => "warning",
        /// Includes informational records and higher severities.
        Info => "info",
        /// Includes debug records and higher severities.
        Debug => "debug",
    }

    /// Original proposal generation trigger.
    pub enum ForgeProposalTriggerMode {
        /// Generation started automatically when the session closed.
        AutoClose => "auto_close",
        /// Generation started at the user's request.
        OnDemand => "on_demand",
    }

    /// Existing persisted file-change classification.
    pub enum ForgeProposalChangeType {
        /// The file was added.
        Added => "added",
        /// The file was modified.
        Modified => "modified",
        /// The file was deleted.
        Deleted => "deleted",
        /// The file was renamed.
        Renamed => "renamed",
    }

    /// Persisted proposal lifecycle state.
    pub enum ForgeProposalStatus {
        /// The proposal generation is in progress.
        Generating => "generating",
        /// The proposal is ready for review.
        Ready => "ready",
        /// The user opened the proposal for review.
        Reviewing => "reviewing",
        /// The user accepted the proposal.
        Accepted => "accepted",
        /// The user rejected the proposal.
        Rejected => "rejected",
        /// A newer proposal replaced this proposal.
        Superseded => "superseded",
        /// The proposal generation failed.
        Failed => "failed",
    }

    /// Hosting platform type of the repository
    pub enum SessionWorkingDirectoryContextHostType {
        /// The working directory repository is hosted on GitHub.
        GitHub => "github",
        /// The working directory repository is hosted on Azure DevOps.
        Ado => "ado",
    }

    /// Reason a captured file was not restored.
    pub enum HistoryFileRestoreSkipReason {
        /// The file changed after Copilot's last captured write.
        UserModified => "user-modified",
        /// A faithful preimage was not captured.
        SkippedCapture => "skipped-capture",
    }

    /// The supported imported attachment format.
    pub enum HistoryImportAttachmentType {
        Blob => "blob",
    }

    /// Reason a rewind read (rewind points, file-restore preview, or session diff) could not be answered from the session's file-change captures.
    pub enum HistoryRewindUnavailableReason {
        /// The session did not opt into file-change tracking before its first turn.
        FileChangeTrackingDisabled => "file-change-tracking-disabled",
        /// The session still has work that may mutate files or history. Transient: the same request succeeds once the session settles, so callers should retry rather than treat it as a failure.
        SessionBusy => "session-busy",
        /// Remote-backed rewind routing is not supported.
        UnsupportedRemoteSession => "unsupported-remote-session",
    }

    /// Aggregate file change represented by a rewind preview.
    pub enum HistoryRewindChangeType {
        /// The discarded turns created the file.
        Created => "created",
        /// The discarded turns deleted the file.
        Deleted => "deleted",
        /// The discarded turns modified the file.
        Modified => "modified",
    }

    /// Outcome of a rewind request.
    pub enum HistoryRewindOutcome {
        /// The requested rewind completed; reachable in either mode.
        Success => "success",
        /// The session still has work that may mutate files or history; reachable in either mode.
        SessionBusy => "session-busy",
        /// A conversation-and-files rewind was requested for a session that did not enable capture; conversation-only rewinds never produce this.
        FileChangeTrackingDisabled => "file-change-tracking-disabled",
        /// Remote-backed rewind routing is not supported; reachable in either mode.
        UnsupportedRemoteSession => "unsupported-remote-session",
        /// File restore failed and all applied file changes were rolled back; only conversation-and-files rewinds produce this.
        FilesRolledBack => "files-rolled-back",
        /// File restore failed and its rollback could not fully restore the pre-rewind state; only conversation-and-files rewinds produce this.
        RollbackIncomplete => "rollback-incomplete",
        /// Conversation truncation failed. In conversation-and-files mode any files that were restored are left in place because conversation history cannot be un-truncated; in conversation-only mode no files are restored. Consult restoredFiles for what, if anything, was applied.
        TruncationFailed => "truncation-failed",
        /// The conversation was rewound (and, in conversation-and-files mode, captured files were restored), but persisted checkpoints could not be cleaned up; reachable in either mode.
        CheckpointCleanupFailed => "checkpoint-cleanup-failed",
        /// Files and conversation were rewound, but obsolete file snapshots could not be removed; only conversation-and-files rewinds produce this.
        SnapshotPruneFailed => "snapshot-prune-failed",
    }

    /// A search index of the session's repository.
    pub enum IndexKind {
        /// The code search index on the forge that hosts the repository: GitHub or a GHE.com tenant.
        Remote => "remote",
    }

    /// Outcome of asking for the session's repository to be indexed.
    pub enum IndexRequestOutcome {
        /// The forge queued the repository for indexing.
        Queued => "queued",
        /// The repository is already indexed or being indexed, so nothing was requested.
        AlreadyIndexed => "alreadyIndexed",
        /// The forge will not index the repository for this account.
        NotIndexable => "notIndexable",
        /// The forge declined the request.
        Refused => "refused",
        /// The request could not be made: no credential for the repository's host, a rate limit is in effect, or the forge did not respond.
        Unavailable => "unavailable",
        /// The session's working directory is not a repository the requested index covers.
        NoRepository => "noRepository",
    }

    /// Where this source lives — used for UI grouping
    pub enum InstructionSourceLocation {
        /// Instructions live in user-level configuration.
        User => "user",
        /// Instructions live in repository-level configuration.
        Repository => "repository",
        /// Instructions live under the current working directory.
        WorkingDirectory => "working-directory",
        /// Instructions live in plugin-provided configuration.
        Plugin => "plugin",
    }

    /// Category of instruction source — used for merge logic
    pub enum InstructionSourceType {
        /// Instructions loaded from the user's home configuration.
        Home => "home",
        /// Instructions loaded from repository-scoped files.
        Repo => "repo",
        /// Instructions loaded from model-specific files.
        Model => "model",
        /// Instructions loaded from VS Code instruction files.
        Vscode => "vscode",
        /// Instructions discovered from nested agent files.
        NestedAgents => "nested-agents",
        /// Instructions inherited from child instruction files.
        ChildInstructions => "child-instructions",
        /// Instructions supplied by an installed plugin.
        Plugin => "plugin",
    }

    /// Copilot plan tier of the session account.
    pub enum SessionQuotaPlanTier {
        /// Copilot Free.
        Free => "free",
        /// Copilot education entitlement.
        Edu => "edu",
        /// Copilot Pro.
        Pro => "pro",
        /// Copilot Pro+.
        ProPlus => "pro_plus",
        /// Copilot Business.
        Business => "business",
        /// Copilot Enterprise.
        Enterprise => "enterprise",
        /// Copilot Access.
        Access => "access",
        /// Copilot Max.
        Max => "max",
        /// The account's plan tier is not known.
        UnknownValue => "unknown",
    }

    /// Access policy reported by the quota service.
    pub(crate) enum ProviderQuotaAccessState {
        /// Access is allowed.
        Allowed => "allowed",
        /// Access is denied.
        Denied => "denied",
        /// Quota is not required for this access.
        NotRequired => "not_required",
        /// The service did not supply a recognized access state.
        UnknownValue => "unknown",
        /// Client-only compatibility placeholder when acquisitionStatus is unavailable or failed; not an observed service verdict.
        Unavailable => "unavailable",
    }

    /// Capacity is independent of whether a numeric balance was supplied.
    pub(crate) enum ProviderQuotaCapacityState {
        /// Capacity is available.
        Available => "available",
        /// The service explicitly reports exhaustion.
        Exhausted => "exhausted",
        /// The reported entitlement is unlimited.
        Unlimited => "unlimited",
        /// No billable quota is required.
        NotRequired => "not_required",
        /// The service reports that capacity is not applicable.
        NotApplicable => "not_applicable",
        /// No recognized capacity state was supplied.
        UnknownValue => "unknown",
        /// Client-only compatibility placeholder when acquisitionStatus is unavailable or failed; not an observed service verdict.
        Unavailable => "unavailable",
    }

    /// Identity scope of a monthly usage reading.
    pub(crate) enum ProviderMonthlyUsageScope {
        /// Consumption of the authenticated user within the parent observation's service and returned cycle.
        User => "user",
        /// The service did not establish a recognized usage scope.
        UnknownValue => "unknown",
    }

    /// Availability of a service's monthly consumption reading.
    pub(crate) enum ProviderMonthlyUsageState {
        /// The service reported a usable consumption reading, including an explicit zero.
        Available => "available",
        /// The service found no usage policy; no consumption amount is known.
        NoPolicy => "no_policy",
        /// The read failed or its data could not be used; consumption is unknown.
        Unavailable => "unavailable",
        /// The service reported an unrecognized usage state.
        UnknownValue => "unknown",
    }

    /// Units explicitly reported by a quota provider.
    pub(crate) enum ProviderQuotaUnit {
        /// AI credits, not tokens or currency.
        AiCredits => "ai_credits",
        /// Requests charged against an entitlement.
        Requests => "requests",
        /// Model tokens.
        Tokens => "tokens",
        /// The observation does not establish a quantity unit.
        UnknownValue => "unknown",
    }

    /// Timing and purpose of a provider quota observation.
    pub(crate) enum ProviderQuotaObservationKind {
        /// An explicit account read; consumption may still be subject to service aggregation delay.
        AccountSnapshot => "account_snapshot",
        /// A verdict attached before an inference response. May be cached; never a post-charge balance.
        AdmissionState => "admission_state",
    }

    /// Interpretation permitted for independently reported quantities.
    pub(crate) enum ProviderQuotaQuantityKind {
        /// Quantities form an authoritative available-of-entitled budget suitable for percentage presentation.
        AuthoritativeBudget => "authoritative_budget",
        /// Reported balances do not establish permission, personal consumption, reset time, or post-charge balance.
        AdvisoryBalance => "advisory_balance",
        /// No quantity measurement, as with admission-only response headers.
        None => "none",
    }

    /// Source tiers that can supply a local skill definition.
    pub enum LocalSkillDefinitionSource {
        /// The current project.
        Project => "project",
        /// An enclosing project directory.
        Inherited => "inherited",
        /// Personal Copilot skills.
        PersonalCopilot => "personal-copilot",
        /// Personal agent skills.
        PersonalAgents => "personal-agents",
        /// An enabled plugin.
        Plugin => "plugin",
        /// An explicit custom directory.
        Custom => "custom",
        /// A skill shipped with the runtime.
        Builtin => "builtin",
    }

    /// The result of the guarded retired marketplace migration.
    pub enum MarketplaceMigrationStatus {
        /// The migration already ran for this profile in this process.
        AlreadyRan => "alreadyRan",
        /// This profile has no retained install that needs migration.
        NotApplicable => "notApplicable",
        /// The user already registered the marketplace.
        AlreadyRegistered => "alreadyRegistered",
        /// Managed policy controls the marketplace name.
        BlockedByManagedPolicy => "blockedByManagedPolicy",
        /// The migration registered the marketplace and persisted its completion.
        Migrated => "migrated",
    }

    /// Allowed values for the `McpAppsHostContextDetailsAvailableDisplayMode` enumeration.
    pub enum McpAppsHostContextDetailsAvailableDisplayMode {
        /// Rendered inline within the host conversation surface
        Inline => "inline",
        /// Rendered as a fullscreen overlay
        Fullscreen => "fullscreen",
        /// Rendered as a picture-in-picture floating panel
        Pip => "pip",
    }

    /// Current display mode (SEP-1865)
    pub enum McpAppsHostContextDetailsDisplayMode {
        /// Rendered inline within the host conversation surface
        Inline => "inline",
        /// Rendered as a fullscreen overlay
        Fullscreen => "fullscreen",
        /// Rendered as a picture-in-picture floating panel
        Pip => "pip",
    }

    /// Platform type for responsive design
    pub enum McpAppsHostContextDetailsPlatform {
        /// Host runs in a web browser
        Web => "web",
        /// Host runs as a desktop application
        Desktop => "desktop",
        /// Host runs on a mobile device
        Mobile => "mobile",
    }

    /// UI theme preference per SEP-1865
    pub enum McpAppsHostContextDetailsTheme {
        /// Light UI theme
        Light => "light",
        /// Dark UI theme
        Dark => "dark",
    }

    /// Controls how availableTools (allowlist) and excludedTools (denylist) combine when both are set.
    pub enum OptionsUpdateToolFilterPrecedence {
        /// If availableTools is set, it is the only constraint that applies (excludedTools is ignored). Explicitly opts into allowlist precedence.
        Available => "available",
        /// A tool is enabled if and only if it matches the allowlist (or the allowlist is unset) AND it does not match the denylist. Default for new sessions.
        Excluded => "excluded",
    }

    /// Theme an MCP icon is designed for.
    pub enum McpToolIconTheme {
        /// The icon is designed for a light background.
        Light => "light",
        /// The icon is designed for a dark background.
        Dark => "dark",
    }

    /// Consumer allowed to call an MCP tool.
    pub enum McpToolUiVisibility {
        /// The model may call the tool.
        Model => "model",
        /// An MCP App view may call the tool.
        App => "app",
    }

    /// OAuth grant type override for this login.
    pub enum McpOauthLoginGrantType {
        /// Interactive browser-based OAuth flow using an authorization code, typically with PKCE.
        AuthorizationCode => "authorization_code",
        /// Headless OAuth flow where a confidential client authenticates directly with a client secret.
        ClientCredentials => "client_credentials",
    }

    /// Outcome of starting the original prepared owned login.
    pub enum McpOwnedOauthLoginStatus {
        /// The original requester may open the returned authorisation URL.
        AwaitingBrowser => "awaiting-browser",
        /// Cached credentials were accepted and the original server finished reconnecting.
        Connected => "connected",
    }

    /// Remote protocol selected for the tokenless handshake.
    pub(crate) enum McpOauthTestConnectionTransport {
        /// Streamable HTTP.
        Http => "http",
        /// Legacy HTTP with server-sent events.
        Sse => "sse",
    }

    /// The sender role of an MCP prompt message.
    pub enum McpPromptRole {
        /// A message from the user.
        User => "user",
        /// A message from the assistant.
        Assistant => "assistant",
    }

    /// Outcome of the sampling inference. 'success' produced a response; 'failure' encountered an error (including agent-side rejection by content filter or criteria); 'cancelled' the caller cancelled this execution via cancelSamplingExecution.
    pub enum McpSamplingExecutionAction {
        /// The sampling inference completed and produced a result.
        Success => "success",
        /// The sampling inference failed or was rejected.
        Failure => "failure",
        /// The sampling inference was cancelled before completion.
        Cancelled => "cancelled",
    }

    /// How environment-variable values supplied to MCP servers are resolved. "direct" passes literal string values; "indirect" treats values as references (e.g. names of environment variables on the host) that the runtime resolves before launch. Defaults to the runtime's startup mode; clients that intentionally launch MCP servers with literal values (e.g. CLI prompt mode and ACP) set this to "direct".
    pub enum McpSetEnvValueModeDetails {
        /// Treat MCP server environment values as literal strings.
        Direct => "direct",
        /// Treat MCP server environment values as host-side references to resolve before launch.
        Indirect => "indirect",
    }

    /// Scope for one user-requested cloud memory import.
    pub enum MemoryImportScope {
        /// Store the memory for the current user.
        User => "user",
        /// Store the memory for the session's resolved repository.
        Repository => "repository",
    }

    /// Outcome of an explicit cloud memory import.
    pub enum MemoryImportStatus {
        /// The service stored the memory.
        Imported => "imported",
        /// The service rejected a conflicting memory.
        Conflict => "conflict",
        /// Policy or configuration disables memory storage.
        Disabled => "disabled",
        /// Cloud memory storage is unavailable.
        Unavailable => "unavailable",
        /// The service could not store the memory.
        Failed => "failed",
    }

    /// The current agent mode for this session (e.g., 'interactive', 'plan', 'autopilot')
    pub enum MetadataSnapshotCurrentMode {
        /// The agent is responding interactively to the user.
        Interactive => "interactive",
        /// The agent is preparing a plan before making changes.
        Plan => "plan",
        /// The agent is working autonomously toward task completion.
        Autopilot => "autopilot",
    }

    /// Whether the remote task originated from Copilot Coding Agent (cca) or a CLI `--remote` invocation.
    pub enum MetadataSnapshotRemoteMetadataTaskType {
        /// Remote task originated from Copilot Coding Agent.
        Cca => "cca",
        /// Remote task originated from a CLI remote-session invocation.
        Cli => "cli",
    }

    /// Model capability category for grouping in the model picker
    pub enum ModelPickerCategory {
        /// Lightweight model category optimized for faster, lower-cost interactions.
        Lightweight => "lightweight",
        /// Versatile model category suitable for a broad range of tasks.
        Versatile => "versatile",
        /// Powerful model category optimized for complex tasks.
        Powerful => "powerful",
    }

    /// Relative cost tier for token-based billing users
    pub enum ModelPickerPriceCategory {
        /// Lowest relative token cost tier.
        Low => "low",
        /// Medium relative token cost tier.
        Medium => "medium",
        /// High relative token cost tier.
        High => "high",
        /// Highest relative token cost tier.
        VeryHigh => "very_high",
    }

    /// Current policy state for this model
    pub enum ModelPolicyState {
        /// The model is enabled by policy.
        Enabled => "enabled",
        /// The model is disabled by policy.
        Disabled => "disabled",
        /// No explicit policy is configured for the model.
        Unconfigured => "unconfigured",
    }

    /// The kind of a model policy enablement result.
    pub(crate) enum ModelEnablePolicyResultType {
        /// The policy is enabled.
        Success => "success",
        /// The policy was not enabled.
        Error => "error",
    }

    /// The kind of a Copilot Free activation status.
    pub(crate) enum ModelListWatchActivationStatusType {
        /// The account lists Copilot Free models.
        Success => "success",
        /// The account did not list models after every attempt.
        TimeoutWarning => "timeout_warning",
    }

    /// The kind of a model-list outcome.
    pub(crate) enum ModelListWatchOutcomeType {
        /// The catalog was listed.
        Success => "success",
        /// The session has no usable credentials.
        Noauth => "noauth",
        /// The catalog request failed.
        Error => "error",
    }

    /// When the runtime may run an adapter without an explicit user action.
    pub enum ModelProviderAutomaticDiscoveryMode {
        /// The adapter declares that automatic discovery is safe when the other policy fields are satisfied.
        Automatic => "automatic",
        /// The adapter may refresh instances the user already configured, but must not scan for new instances automatically.
        ConfiguredOnly => "configuredOnly",
        /// The adapter must run only after an explicit user action.
        Explicit => "explicit",
    }

    /// Network reach an adapter may use during discovery.
    pub enum ModelProviderDiscoveryNetworkScope {
        /// Discovery does not contact a network service.
        None => "none",
        /// Discovery is limited to loopback addresses on the local machine.
        LoopbackOnly => "loopbackOnly",
        /// Discovery contacts only endpoints the user already configured.
        ConfiguredEndpointOnly => "configuredEndpointOnly",
        /// Discovery may scan or contact the local network.
        LocalNetwork => "localNetwork",
        /// Discovery may contact remote internet services.
        Internet => "internet",
    }

    /// Whether a planned configuration entry is new or already present in the session registry.
    pub enum ModelProviderConfigurationDisposition {
        /// No matching entry is registered; the caller should add the entry.
        Create => "create",
        /// An equivalent entry is already registered; the caller should reuse it rather than adding a duplicate.
        AlreadyConfigured => "alreadyConfigured",
    }

    /// Transport to be used for provider requests.
    pub enum ProviderEndpointTransport {
        /// HTTP request/streaming transport.
        Http => "http",
        /// WebSocket transport.
        Websockets => "websockets",
    }

    /// Provider family. Matches the `type` field of a BYOK provider config.
    pub enum ProviderEndpointType {
        /// OpenAI-compatible endpoint (use the OpenAI client library).
        Openai => "openai",
        /// Azure OpenAI endpoint (use the OpenAI client library with the Azure base URL).
        Azure => "azure",
        /// Anthropic endpoint (use the Anthropic client library).
        Anthropic => "anthropic",
        /// Experimental: Google Gemini API endpoint (use the Gemini Interactions API).
        Google => "google",
    }

    /// Wire API to be used, when required for the provider type.
    pub enum ProviderEndpointWireApi {
        /// Classic chat-completions request shape.
        Completions => "completions",
        /// Newer responses request shape.
        Responses => "responses",
    }

    /// Account identity against which catalog costs apply.
    pub(crate) enum ModelSelectionBillingIdentity {
        /// No online Copilot billing account is available.
        UnknownValue => "unknown",
        /// The Copilot account uses token billing.
        TokenBased => "token-based",
        /// The Copilot account uses premium-request billing.
        PremiumRequests => "premium-requests",
    }

    /// Whether the requested preference was already effective or was accepted for later transactional activation.
    pub enum ModelSwitchAutoTierStatus {
        /// The requested preference is already effective. No activation is pending for it, although this request may have cancelled an earlier unclaimed preference reported in `supersededAutoTier`.
        Unchanged => "unchanged",
        /// The request was accepted but has not committed. A later user turn using the `auto` model must mint and validate the replacement before it becomes effective.
        Pending => "pending",
    }

    /// Disposition of a permission request as observed by the responding client.
    pub enum PermissionDecisionOutcome {
        /// The request was approved automatically without a new human decision.
        AutoApproved => "auto_approved",
        /// The request was denied without an interactive user decision; source records why.
        AutopilotDenied => "autopilot_denied",
        /// The response came from an interactive user prompt.
        PromptedUser => "prompted_user",
    }

    /// Response capability available to the client when it settled a permission request.
    pub enum PermissionResponseCapability {
        /// The client could ask a user for this decision.
        Interactive => "interactive",
        /// The client could return an automated response but could not ask a user.
        Headless => "headless",
        /// The client had no response path available.
        None => "none",
    }

    /// Client surface that submitted a permission response.
    pub enum PermissionDecisionSurface {
        /// The interactive Copilot CLI terminal UI.
        Tui => "tui",
        /// The non-interactive Copilot CLI prompt mode.
        PromptMode => "prompt_mode",
        /// The Copilot App client.
        CopilotApp => "copilot_app",
        /// An Agent Client Protocol host.
        Acp => "acp",
        /// A generic Copilot SDK client.
        Sdk => "sdk",
    }

    /// Where completed plugin content was staged before atomic promotion.
    pub enum PluginInstallStagingMode {
        /// A sibling of the installed-plugins root, outside the recursively watched tree.
        External => "external",
        /// A sibling of the destination plugin directory, used when external staging is unavailable.
        DestinationSibling => "destination_sibling",
    }

    /// Target completion goal for a runtime-owned pull request automation controller.
    pub enum PrAutoGoal {
        /// Drive the pull request to green checks, resolved feedback, and no merge conflicts without merging.
        Green => "green",
        /// Drive the pull request to green and merge it once all requirements pass.
        Merge => "merge",
        /// Watch the pull request for authoritative state changes and run a custom prompt or skill.
        Changed => "changed",
    }

    /// Lifecycle state of the session's runtime-owned pull request automation controller.
    pub enum PrAutoState {
        /// No pull request automation controller is active for this session.
        Idle => "idle",
        /// The controller is watching the pull request for state changes.
        Observing => "observing",
        /// The controller identified an actionable change for the current pull request head.
        ActionPending => "actionPending",
        /// The controller stopped because human intervention or an external prerequisite is required.
        Blocked => "blocked",
        /// The pull request reached its requested goal.
        Complete => "complete",
        /// The controller was explicitly stopped.
        Stopped => "stopped",
    }

    /// Current wake transport mode for the pull request automation controller.
    pub enum PrAutoTransportMode {
        /// Listening for real-time GitHub pull request events over server-sent events.
        Sse => "sse",
        /// Using paced polling because the event stream is unavailable or disabled.
        PollingFallback => "pollingFallback",
        /// No wake transport is currently running.
        Inactive => "inactive",
    }

    /// Provider families supported by saved configuration, including managed local models.
    pub enum SavedProviderConfigurationType {
        /// Generic OpenAI-compatible API.
        Openai => "openai",
        /// Azure OpenAI Service endpoint.
        Azure => "azure",
        /// Anthropic API endpoint.
        Anthropic => "anthropic",
        /// Experimental: Google Gemini API endpoint, served over the native Gemini Interactions API.
        Google => "google",
        /// Runtime-managed local model server.
        LocalModel => "local_model",
        /// Windows ML local model provider.
        Winml => "winml",
    }

    /// The UI mode the agent was in when this message was sent. Defaults to the session's current mode.
    pub enum SendAgentMode {
        /// The agent is responding interactively to the user.
        Interactive => "interactive",
        /// The agent is preparing a plan before making changes.
        Plan => "plan",
        /// The agent is working autonomously toward task completion.
        Autopilot => "autopilot",
        /// The agent is in shell-focused UI mode.
        Shell => "shell",
    }

    /// Whether this item is a queued user message or a queued slash command / model change
    pub enum QueuePendingItemsKind {
        /// A queued user message.
        Message => "message",
        /// A queued slash command or model-change command.
        Command => "command",
    }

    /// One atomic settings mutation.
    pub(crate) enum SettingsEditOperation {
        /// Set one scalar value.
        Set => "set",
        /// Add one string to a list, unless present.
        AddItem => "add-item",
        /// Remove one string from a list, unless absent.
        RemoveItem => "remove-item",
        /// Remove the setting without supplying a value.
        Remove => "remove",
    }

    /// A resource disable list to which a repository may contribute names.
    pub enum RepositoryDisabledKey {
        /// MCP servers disabled by the repository.
        DisabledMcpServers => "disabledMcpServers",
        /// Skills disabled by the repository.
        DisabledSkills => "disabledSkills",
    }

    /// Hook lifetime for a local session.
    pub enum SessionLifecycleMode {
        /// Run session end hooks at session shutdown.
        Interactive => "interactive",
        /// Run session end hooks after each completed turn.
        PerTurn => "per-turn",
    }

    /// Origin of the sandbox choice supplied by the host. This value describes preference or session intent; it does not authorize bypassing managed policy.
    pub enum SandboxConfigSource {
        /// The client applied the default because no sandbox preference was configured.
        NeverConfigured => "never_configured",
        /// The user's persisted settings enabled the sandbox.
        UserEnabled => "user_enabled",
        /// The user's persisted settings disabled the sandbox.
        UserDisabled => "user_disabled",
        /// An explicit session-scoped choice selected the sandbox state, such as a command-line flag.
        SessionFlag => "session_flag",
        /// The user disabled the sandbox for the current session.
        SessionDisabled => "session_disabled",
        /// The client disabled the sandbox because the host cannot enforce it.
        UnsupportedHost => "unsupported_host",
        /// A repository policy selected the sandbox state.
        RepositoryPolicy => "repository_policy",
    }

    /// Credential availability, not provider authentication or health.
    pub enum SavedProviderCredentialStatus {
        /// A secure or legacy credential source is configured.
        Present => "present",
        /// No credential source is configured.
        Absent => "absent",
        /// Secure credential storage could not be queried.
        Unavailable => "unavailable",
    }

    /// Repository host type, if known
    pub enum WorkspaceSummaryHostType {
        /// Workspace summary repository is hosted on GitHub.
        GitHub => "github",
        /// Workspace summary repository is hosted on Azure DevOps.
        Ado => "ado",
    }

    /// Controls automatic non-interactive profile loading where supported. Explicit initScripts are unaffected.
    pub enum ShellInitProfile {
        /// Disable automatic non-interactive profile loading. Explicit initScripts still run.
        None => "none",
        /// Allow automatic non-interactive profile loading when supported. Explicit initScripts still run.
        NonInteractive => "non-interactive",
    }

    /// Supported built-in shells for initialization scripts.
    pub enum ShellInitScriptShell {
        /// Source the script in the built-in Bash shell on macOS and Linux.
        Bash => "bash",
        /// Source the script in the built-in PowerShell shell on Windows.
        Powershell => "powershell",
    }

    /// An original-host persistence barrier stage.
    pub(crate) enum SessionPersistenceBarrierPhase {
        /// Wait for the original owner's initial workspace metadata.
        Prepare => "prepare",
        /// Drain the original owner's retained write callbacks.
        WriteCallbacks => "writeCallbacks",
        /// Release callback results and preserve their original failures.
        Complete => "complete",
        /// Drain the original owner's live tracker or pending teardown.
        Tracking => "tracking",
        /// Release results retained by a canceled flush.
        Cancel => "cancel",
    }

    /// Sharing status for a synced session. "repo" makes the session visible to anyone with read access to the repository; "unshared" restricts it to the creator and collaborators.
    pub enum SessionVisibilityStatus {
        /// The session is visible to repository readers.
        Repo => "repo",
        /// The session is restricted to its creator and collaborators.
        Unshared => "unshared",
    }

    /// Whether one atomic settings edit changed a file.
    pub(crate) enum SettingsEditStatus {
        /// The edit changed the setting and was stored.
        Changed => "changed",
        /// The setting already had the requested state.
        Unchanged => "unchanged",
        /// The existing settings file could not be edited safely; nothing was written.
        Invalid => "invalid",
    }

    /// The source of an installed or registered skill.
    pub enum SkillResourceInstallKind {
        /// A local skill definition.
        File => "file",
        /// An HTTPS skill definition.
        Url => "url",
        /// A registered skill directory.
        Directory => "directory",
    }

    /// The personal or project destination of an installed skill.
    pub enum SkillResourceInstallScope {
        /// The user's personal skill directory.
        Personal => "personal",
        /// The project's skill directory.
        Project => "project",
    }

    /// The removed skill's storage tier.
    pub enum SkillResourceRemoveKind {
        /// An unregistered skill directory.
        Directory => "directory",
        /// A removed personal skill.
        Personal => "personal",
        /// A removed project skill.
        Project => "project",
    }

    /// Context tier override for matching subagents
    pub enum SubagentSettingsEntryContextTier {
        /// Inherit the parent session's effective context tier at dispatch time.
        Inherit => "inherit",
        /// Use the model's default context window.
        Default => "default",
        /// Pin the subagent to the long-context tier when supported.
        LongContext => "long_context",
    }

    /// The user's response: accept (submitted), decline (rejected), or cancel (dismissed)
    pub enum UIElicitationResponseAction {
        /// The user submitted the requested form values.
        Accept => "accept",
        /// The user explicitly declined to provide the requested input.
        Decline => "decline",
        /// The user dismissed the elicitation request.
        Cancel => "cancel",
    }

    /// The action the user selected. Defaults to 'autopilot' when autoApproveEdits is true, otherwise 'interactive'.
    pub enum UIExitPlanModeAction {
        /// Exit plan mode without starting implementation.
        ExitOnly => "exit_only",
        /// Exit plan mode and continue interactively.
        Interactive => "interactive",
        /// Exit plan mode and continue in autopilot mode.
        Autopilot => "autopilot",
        /// Exit plan mode and continue in autopilot mode with parallel subagent execution.
        AutopilotFleet => "autopilot_fleet",
    }

    /// Availability of the utility-model result.
    pub(crate) enum UtilityPromptResultKind {
        /// Generation produced a value.
        Success => "success",
        /// Generation could not produce a value.
        Unavailable => "unavailable",
    }

    /// Current or terminal state of a workflow run.
    pub enum WorkflowRunStatus {
        /// The run was minted and is awaiting approval.
        Pending => "pending",
        /// The run is executing.
        Running => "running",
        /// The run completed successfully.
        Completed => "completed",
        /// The run was interrupted while resource budget remained.
        Halted => "halted",
        /// The current attempt stopped intentionally and the run may be resumed.
        Paused => "paused",
        /// The run was cancelled before completion.
        Cancelled => "cancelled",
        /// The workflow body failed or reached a cumulative resource ceiling.
        Error => "error",
    }

    /// Kind of workflow progress line.
    pub enum WorkflowLogLineKind {
        /// A narrator log line.
        Log => "log",
        /// A named workflow phase marker.
        Phase => "phase",
    }

    /// Action the runtime selected for a durable workflow pause checkpoint.
    pub enum WorkflowPauseCheckpointAction {
        /// The checkpoint was committed by a prior paused attempt, so execution may continue.
        Continue => "continue",
        /// This attempt claimed the checkpoint and must cooperatively stop.
        Pause => "pause",
    }

    /// Derived lifecycle state of a workflow phase.
    pub enum WorkflowPhaseStatus {
        /// The phase has not been entered yet.
        Pending => "pending",
        /// The phase is currently entered and accumulating active time.
        Active => "active",
        /// The phase was entered and has since been closed.
        Completed => "completed",
        /// The phase was never entered because a later phase was entered or the run reached a terminal state.
        Skipped => "skipped",
    }

    /// Type of change represented by this file diff.
    pub enum WorkspaceDiffFileChangeType {
        /// The file was added.
        Added => "added",
        /// The file was modified.
        Modified => "modified",
        /// The file was deleted.
        Deleted => "deleted",
        /// The file was renamed.
        Renamed => "renamed",
    }

    /// Diff mode requested by the client.
    pub enum WorkspaceDiffMode {
        /// Return staged, unstaged, and untracked working tree changes.
        Unstaged => "unstaged",
        /// Return changes compared with the default branch.
        Branch => "branch",
        /// Return the cumulative diff of files Copilot changed this session (used in non-git workspaces).
        Session => "session",
    }

    /// Allowed values for the `WorkspacesWorkspaceDetailsHostType` enumeration.
    pub enum WorkspacesWorkspaceDetailsHostType {
        /// Workspace repository is hosted on GitHub.
        GitHub => "github",
        /// Workspace repository is hosted on Azure DevOps.
        Ado => "ado",
    }
}

constant_enum! {
    /// Discriminator: the caller is not authenticated
    pub enum CatalogAuthenticationRequiredErrorKind { AuthenticationRequired => "authentication-required" }

    /// Discriminator: the upstream response broke the contract
    pub enum CatalogContractViolationErrorKind { ContractViolation => "contract-violation" }

    /// Discriminator: the request itself was invalid
    pub enum CatalogInvalidRequestErrorKind { InvalidRequest => "invalid-request" }

    /// Discriminator: the card was malformed
    pub enum CatalogMalformedCardErrorKind { MalformedCard => "malformed-card" }

    /// Discriminator: capability or protocol-version negotiation failed
    pub enum CatalogNegotiationRefusedErrorKind { NegotiationRefused => "negotiation-refused" }

    /// Discriminator: the network operation failed
    pub enum CatalogNetworkFailureErrorKind { NetworkFailure => "network-failure" }

    /// Discriminator: policy refused the operation
    pub enum CatalogPolicyRejectedErrorKind { PolicyRejected => "policy-rejected" }

    /// Exact reviewed Skill installation action.
    pub enum SkillInstallationReviewInstallAction { Install => "install" }

    /// Exact reviewed Skill installation action.
    pub enum SkillInstallationReviewUninstallAction { Uninstall => "uninstall" }

    /// Exact reviewed Agent Plugin installation action.
    pub enum PluginInstallPlanReviewAction { Install => "install" }

    /// Discriminator: retrieval was refused as unsafe
    pub enum CatalogUnsafeRetrievalErrorKind { UnsafeRetrieval => "unsafe-retrieval" }

    /// Discriminator: the operation is not available
    pub enum CatalogUnavailableErrorKind { Unavailable => "unavailable" }

    /// Whether the catalog declares one upstream URL or a region/provider site map.
    pub enum ConnectorEndpointsSingleKind { Single => "single" }

    /// Whether the catalog declares one upstream URL or a region/provider site map.
    pub enum ConnectorEndpointsRegionalKind { Regional => "regional" }

    /// Original conversation record type.
    pub enum HistoryImportConversationEventUserMessageType { UserMessage => "user.message" }

    /// Original conversation record type.
    pub enum HistoryImportConversationEventAssistantMessageType { AssistantMessage => "assistant.message" }

    /// Original conversation record type.
    pub enum HistoryImportConversationEventToolExecutionStartType { ToolExecutionStart => "tool.execution_start" }

    /// Original conversation record type.
    pub enum HistoryImportConversationEventToolExecutionCompleteType { ToolExecutionComplete => "tool.execution_complete" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationRegisterAction { Register => "register" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationRefreshAction { Refresh => "refresh" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationRemoveAction { Remove => "remove" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationListChangedAction { ListChanged => "listChanged" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationNotificationAction { Notification => "notification" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationProgressAction { Progress => "progress" }

    pub enum McpOauthFlowStoreSessionKind { Session => "session" }

    pub enum McpOauthFlowStoreMemoryKind { Memory => "memory" }

    pub enum McpOauthFlowStorePersistentKind { Persistent => "persistent" }

    pub enum McpOauthFlowStoreCallbackKind { Callback => "callback" }

    /// Original sandbox transport owner discriminator.
    pub(crate) enum SandboxTransportOwnerLocalRpcKind { LocalRpc => "localRpc" }

    /// Original sandbox transport owner discriminator.
    pub(crate) enum SandboxTransportOwnerAhpKind { Ahp => "ahp" }

    /// Task kind, always agent.
    pub enum UIBackgroundAgentTaskType { Agent => "agent" }

    /// Elicitation mode, always form.
    pub enum UIFormElicitationPromptMode { Form => "form" }

    /// Schema type indicator, always object.
    pub enum UIElicitationSnapshotSchemaType { Object => "object" }

    /// Elicitation mode, always URL.
    pub enum UIUrlElicitationPromptMode { Url => "url" }

    /// Task kind, always service.
    pub enum UIServiceTaskType { Service => "service" }
}

/// Safe verified Skill review fields. No raw credential, candidate handle or plan handle.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillInstallationReview {
    Install(SkillInstallationReviewInstall),
    Uninstall(SkillInstallationReviewUninstall),
}

/// One non-secret value a transport choice needs, represented as a scalar or enumerated variant so enum values cannot be missing or attached to another type.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpPlanRequiredValue {
    Scalar(McpPlanRequiredValueScalar),
    Enum(McpPlanRequiredValueEnum),
}

/// One eligible way to run the server, represented as a tagged package or remote variant so package identity and endpoint states cannot contradict the install method.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpPlanTransportChoice {
    Package(McpPlanTransportChoicePackage),
    Remote(McpPlanTransportChoiceRemote),
}

/// A card supplied directly by the caller. Exactly one of a URL or embedded data, encoded structurally so neither both nor neither can be expressed.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpServerCardReference {
    Url(McpServerCardUrl),
    Embedded(McpServerCardEmbedded),
}

/// Canonical upstream MCP HTTPS endpoints without userinfo, query, or fragment, normalized from catalog metadata. A one-entry region map remains regional. Informational only, never a connection routing setting.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConnectorEndpoints {
    Single(ConnectorEndpointsSingle),
    Regional(ConnectorEndpointsRegional),
}

/// Conversation records that can enter a session without model or tool execution.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HistoryImportConversationEvent {
    UserMessage(HistoryImportConversationEventUserMessage),
    AssistantMessage(HistoryImportConversationEventAssistantMessage),
    ToolExecutionStart(HistoryImportConversationEventToolExecutionStart),
    ToolExecutionComplete(HistoryImportConversationEventToolExecutionComplete),
}

/// Original-host operations for a session-owned IDE bridge.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpIdeClientOperation {
    Register(McpIdeClientOperationRegister),
    Refresh(McpIdeClientOperationRefresh),
    Remove(McpIdeClientOperationRemove),
    ListChanged(McpIdeClientOperationListChanged),
    Notification(McpIdeClientOperationNotification),
    Progress(McpIdeClientOperationProgress),
}

/// Credential owner for a host-driven OAuth flow.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum McpOauthFlowStore {
    Session(McpOauthFlowStoreSession),
    Memory(McpOauthFlowStoreMemory),
    Persistent(McpOauthFlowStorePersistent),
    Callback(McpOauthFlowStoreCallback),
}

/// Original authenticated transport for an owner-side sandbox operation.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum SandboxTransportOwner {
    LocalRpc(SandboxTransportOwnerLocalRpc),
    Ahp(SandboxTransportOwnerAhp),
}

/// A form or URL elicitation prompt.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UIElicitationPrompt {
    Form(UIFormElicitationPrompt),
    Url(UIUrlElicitationPrompt),
}
