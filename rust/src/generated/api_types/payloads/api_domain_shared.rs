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
    enum_literal!(deserialize_algorithm, CardDigestAlgorithm, "sha256-rfc8785");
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
    enum_literal!(deserialize_kind, McpPlanRequiredValueScalarKind, "scalar");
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
    enum_literal!(deserialize_kind, McpPlanRequiredValueEnumKind, "enum");

    enum_literal!(deserialize_value_type, McpPlanEnumValueType, "enum");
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
    enum_literal!(
        deserialize_install_method,
        McpPlanPackageInstallMethod,
        "package"
    );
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
    enum_literal!(
        deserialize_install_method,
        McpPlanRemoteInstallMethod,
        "remote"
    );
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
    enum_literal!(deserialize_kind, McpServerCardUrlKind, "url");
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
    enum_literal!(deserialize_kind, McpServerCardEmbeddedKind, "embedded");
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

experimental_wire! { empty_record;
    /// A custom-model presence marker; descriptor values do not affect resolution.
    pub struct ModelDefaultResolutionCustomModel {}
}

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
    pub enum SkillInstallationReviewInstallAction { Install => "install" },
    pub enum SkillInstallationReviewUninstallAction { Uninstall => "uninstall" }

    /// Exact reviewed Agent Plugin installation action.
    pub enum PluginInstallPlanReviewAction { Install => "install" }

    /// Discriminator: retrieval was refused as unsafe
    pub enum CatalogUnsafeRetrievalErrorKind { UnsafeRetrieval => "unsafe-retrieval" }

    /// Discriminator: the operation is not available
    pub enum CatalogUnavailableErrorKind { Unavailable => "unavailable" }

    /// Whether the catalog declares one upstream URL or a region/provider site map.
    pub enum ConnectorEndpointsSingleKind { Single => "single" },
    pub enum ConnectorEndpointsRegionalKind { Regional => "regional" }

    /// Original conversation record type.
    pub enum HistoryImportConversationEventUserMessageType { UserMessage => "user.message" },
    pub enum HistoryImportConversationEventAssistantMessageType { AssistantMessage => "assistant.message" },
    pub enum HistoryImportConversationEventToolExecutionStartType { ToolExecutionStart => "tool.execution_start" },
    pub enum HistoryImportConversationEventToolExecutionCompleteType { ToolExecutionComplete => "tool.execution_complete" }

    /// Operation on the original host's IDE client.
    pub enum McpIdeClientOperationRegisterAction { Register => "register" },
    pub enum McpIdeClientOperationRefreshAction { Refresh => "refresh" },
    pub enum McpIdeClientOperationRemoveAction { Remove => "remove" },
    pub enum McpIdeClientOperationListChangedAction { ListChanged => "listChanged" },
    pub enum McpIdeClientOperationNotificationAction { Notification => "notification" },
    pub enum McpIdeClientOperationProgressAction { Progress => "progress" }

    pub enum McpOauthFlowStoreSessionKind { Session => "session" },
    pub enum McpOauthFlowStoreMemoryKind { Memory => "memory" },
    pub enum McpOauthFlowStorePersistentKind { Persistent => "persistent" },
    pub enum McpOauthFlowStoreCallbackKind { Callback => "callback" }

    /// Original sandbox transport owner discriminator.
    pub(crate) enum SandboxTransportOwnerLocalRpcKind { LocalRpc => "localRpc" },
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

experimental_wire! { untagged_enum;
    /// Safe verified Skill review fields. No raw credential, candidate handle or plan handle.
    pub enum SkillInstallationReview {
        Install(SkillInstallationReviewInstall),
        Uninstall(SkillInstallationReviewUninstall),
    }

    /// One non-secret value a transport choice needs, represented as a scalar or enumerated variant so enum values cannot be missing or attached to another type.
    pub enum McpPlanRequiredValue {
        Scalar(McpPlanRequiredValueScalar),
        Enum(McpPlanRequiredValueEnum),
    }

    /// One eligible way to run the server, represented as a tagged package or remote variant so package identity and endpoint states cannot contradict the install method.
    pub enum McpPlanTransportChoice {
        Package(McpPlanTransportChoicePackage),
        Remote(McpPlanTransportChoiceRemote),
    }

    /// A card supplied directly by the caller. Exactly one of a URL or embedded data, encoded structurally so neither both nor neither can be expressed.
    pub enum McpServerCardReference {
        Url(McpServerCardUrl),
        Embedded(McpServerCardEmbedded),
    }

    /// Canonical upstream MCP HTTPS endpoints without userinfo, query, or fragment, normalized from catalog metadata. A one-entry region map remains regional. Informational only, never a connection routing setting.
    pub enum ConnectorEndpoints {
        Single(ConnectorEndpointsSingle),
        Regional(ConnectorEndpointsRegional),
    }

    /// Conversation records that can enter a session without model or tool execution.
    pub enum HistoryImportConversationEvent {
        UserMessage(HistoryImportConversationEventUserMessage),
        AssistantMessage(HistoryImportConversationEventAssistantMessage),
        ToolExecutionStart(HistoryImportConversationEventToolExecutionStart),
        ToolExecutionComplete(HistoryImportConversationEventToolExecutionComplete),
    }

    /// Original-host operations for a session-owned IDE bridge.
    pub enum McpIdeClientOperation {
        Register(McpIdeClientOperationRegister),
        Refresh(McpIdeClientOperationRefresh),
        Remove(McpIdeClientOperationRemove),
        ListChanged(McpIdeClientOperationListChanged),
        Notification(McpIdeClientOperationNotification),
        Progress(McpIdeClientOperationProgress),
    }

    /// Credential owner for a host-driven OAuth flow.
    pub(crate) enum McpOauthFlowStore {
        Session(McpOauthFlowStoreSession),
        Memory(McpOauthFlowStoreMemory),
        Persistent(McpOauthFlowStorePersistent),
        Callback(McpOauthFlowStoreCallback),
    }

    /// Original authenticated transport for an owner-side sandbox operation.
    pub(crate) enum SandboxTransportOwner {
        LocalRpc(SandboxTransportOwnerLocalRpc),
        Ahp(SandboxTransportOwnerAhp),
    }

    /// A form or URL elicitation prompt.
    pub enum UIElicitationPrompt {
        Form(UIFormElicitationPrompt),
        Url(UIUrlElicitationPrompt),
    }
}

experimental_wire! { shared_wire_struct;
    /// Result of aborting the current turn
    pub struct AbortResult,
    pub struct SessionAbortResult {
        /// Error message if the abort failed
        "error" if is_none => pub error: Option<String>,
        /// Whether the abort completed successfully
        "success" => pub success: bool,
    }

    /// The verdict of the `forceLoginOrgs` enterprise sign-in pin for one credential. A managed device may pin Copilot to an approved set of GitHub organizations so a developer cannot sign in with a personal — or another enterprise's — account and escape every control that keys off the signed-in identity. A host must refuse to proceed when `allowed` is false; the remaining fields explain the refusal rather than qualifying it.
    pub(crate) struct ForceLoginOrgsDecision,
    pub(crate) struct ManagedSettingsResolveDeviceForceLoginOrgsGateResult {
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

    /// Already loaded and selected custom-agent definitions without discovery, plugin admission, or events.
    pub(crate) struct AgentAvailableSnapshotResult,
    pub(crate) struct SessionAgentGetAvailableSnapshotResult {
        /// Available custom-agent definitions in session order, after the agents lockdown filter. Each record keeps the runtime-owned definition fields, including `hasPromptCallback` and `hasBuildSystemPrompt` markers for host-registered callbacks.
        "agents" => pub agents: Vec<serde_json::Value>,
        /// Selected custom-agent definition record as the session stores it, with the same callback markers. Omitted when no custom agent is selected, or when the agents lockdown blocks the selected agent.
        "selectedAgent" if is_none => pub selected_agent: Option<serde_json::Value>,
    }

    /// The authored prompt of a remote custom agent.
    pub struct AgentFetchRemotePromptResult,
    pub struct SessionAgentFetchRemotePromptResult {
        /// Authored prompt text. Omitted when the service does not find the agent.
        "prompt" if is_none => pub prompt: Option<String>,
    }

    /// The currently selected custom agent, or null when using the default agent.
    pub struct AgentGetCurrentResult,
    pub struct SessionAgentGetCurrentResult {
        /// Currently selected custom agent, or null if using the default agent
        "agent" => pub agent: Option<AgentInfo>,
    }

    /// Agents available to the session.
    pub struct AgentList,
    pub struct SessionAgentListResult {
        /// Available agents
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// A metadata attempt owned by the accepting connection and session incarnation.
    pub(crate) struct AgentMetadataGeneration,
    pub(crate) struct SessionAgentStartMetadataGenerationResult {
        /// The runtime-generated attempt identifier.
        "generationId" => pub generation_id: String,
    }

    /// Custom agents available to the session after reloading definitions from disk.
    pub struct AgentReloadResult,
    pub struct SessionAgentReloadResult {
        /// Reloaded custom agents
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// The newly selected custom agent.
    pub struct AgentSelectResult,
    pub struct SessionAgentSelectResult {
        /// The newly selected custom agent
        "agent" => pub agent: AgentInfo,
    }

    /// A decision for one callback, with JavaScript errors retained by its originating client.
    pub(crate) struct AhpSessionAdmissionCallbackResult,
    pub(crate) struct RemoteCheckSendAdmissionResult {
        /// Whether this invocation may cross the requested admission boundary.
        "allowed" => pub allowed: bool,
    }

    /// Request for one phase of replacing an attached session's transport subscription.
    pub struct AhpSessionLeaseRequest,
    pub struct SessionRemoteReattachParams {
        /// Release or restore operation for the caller's attachment lease.
        "phase" => pub phase: serde_json::Value,
    }

    /// Runtime generation that fences the two subscription replacement phases.
    pub struct AhpSessionLeaseResult,
    pub struct SessionRemoteReattachResult {
        /// Generation released or restored by this operation.
        "generation" => pub generation: i64,
    }

    /// Reads the host-owned collaboration and pending-request projection.
    pub struct AhpSessionProjectionRequest,
    pub struct SessionRemoteReadProjectionParams {
        /// Last observed revision. An unchanged projection waits for an update.
        "afterRevision" if is_none => pub after_revision: Option<i64>,
    }

    /// A read-only host projection for clients with synchronous render paths.
    pub struct AhpSessionProjectionResult,
    pub struct SessionRemoteReadProjectionResult {
        /// Whether this attachment has closed.
        "closed" => pub closed: bool,
        /// Monotonic revision within this attachment.
        "revision" => pub revision: i64,
        /// Serialized collaboration, approval, and pending-request snapshot.
        "snapshotJson" => pub snapshot_json: String,
    }

    /// Publishes this client's collaboration state through the AHP host.
    pub struct AhpSessionPublishRequest,
    pub struct SessionRemotePublishStateParams {
        /// Latest composer text, when the composer changes.
        "draftText" if is_none => pub draft_text: Option<String>,
        /// Serialized peer view, when the visible surfaces change.
        "viewJson" if is_none => pub view_json: Option<String>,
    }

    /// One trusted CLI host's message and its invocation-local admission identity.
    pub(crate) struct AhpSessionSendAdmissionRequest,
    pub(crate) struct SessionRemoteSendWithAdmissionParams {
        /// Opaque identity registered by the originating client before this request.
        "admissionId" => pub admission_id: String,
        /// Serialized canonical SendRequest, including clientTurnId and all supplied message options.
        /// The runtime validates these options and owns their preparation and routing.
        "requestJson" => pub request_json: String,
    }

    /// Pointer to a GitHub repository.
    pub struct GitHubRepoRef,
    pub struct PushGitHubRepoRef {
        /// Numeric GitHub repository id
        "id" if is_none => pub id: Option<i64>,
        /// Repository name (without owner)
        "name" => pub name: String,
        /// Repository owner login (user or organization)
        "owner" => pub owner: String,
    }

    /// Result of applying the ordinary session-idle Autopilot continuation decision.
    pub struct AutopilotEvaluateIdleContinuationResult,
    pub struct SessionAutopilotEvaluateIdleContinuationResult {
        /// Applied continuation outcome.
        "outcome" => pub outcome: AutopilotEvaluateIdleContinuationOutcome,
    }

    /// Canonical runtime state for the session's current autopilot objective.
    pub struct AutopilotObjectiveGetStateResult,
    pub struct SessionAutopilotObjectiveGetStateResult {
        /// Current objective state, or `null` when the session has no objective.
        "state" => pub state: Option<AutopilotObjectiveState>,
    }

    /// The running runtime's complete catalog of well-known built-in model IDs, including supported models and additional IDs with built-in metadata.
    pub struct BuiltInModelCatalog,
    pub struct ModelsGetBuiltInCatalogResult {
        /// Built-in model entries.
        "models" => pub models: Vec<BuiltInModelCatalogEntry>,
    }

    /// Cancellation result for a user-requested shell command.
    pub struct CancelUserRequestedShellCommandResult,
    pub struct SessionShellCancelUserRequestedResult {
        /// Whether an in-flight execution was found and signalled to cancel
        "cancelled" => pub cancelled: bool,
    }

    /// Canvas action invocation result.
    pub struct CanvasActionInvokeResult,
    pub struct SessionCanvasActionInvokeResult {
        /// Provider-supplied action result
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Declared canvases available in this session.
    pub struct CanvasList,
    pub struct SessionCanvasListResult {
        /// Declared canvases available in this session
        "canvases" => pub canvases: Vec<DiscoveredCanvas>,
    }

    /// Open canvas instance snapshot.
    pub struct OpenCanvasInstance,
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

    /// Live open-canvas snapshot.
    pub struct CanvasListOpenResult,
    pub struct SessionCanvasListOpenResult {
        /// Currently open canvas instances
        "openCanvases" => pub open_canvases: Vec<OpenCanvasInstance>,
    }

    /// Slash commands available in the session, after applying any include/exclude filters.
    pub struct CommandList,
    pub struct CommandsListResult,
    pub struct SessionCommandsListResult {
        /// Commands available in this session
        "commands" => pub commands: Vec<SlashCommandInfo>,
    }

    /// Whether finalizing the invocation effect succeeded, and the failure reason when it did not.
    pub struct CommandsFinalizeInvocationEffectResult,
    pub struct SessionCommandsFinalizeInvocationEffectResult {
        /// Failure reason when the invocation effect could not be finalized.
        "error" if is_none => pub error: Option<String>,
        /// Whether the pending invocation effect was finalized successfully.
        "success" => pub success: bool,
    }

    /// Indicates whether the pending client-handled command was completed successfully.
    pub struct CommandsHandlePendingCommandResult,
    pub struct SessionCommandsHandlePendingCommandResult {
        /// Whether the command was handled successfully
        "success" => pub success: bool,
    }

    /// Whether the runtime recorded the queued-command wait.
    pub struct CommandsReportQueuedCommandWaitResult,
    pub struct SessionCommandsReportQueuedCommandWaitResult {
        /// False when the queued command is no longer pending or the awaited state is not observed.
        "recorded" => pub recorded: bool,
    }

    /// Indicates whether the queued-command response was matched to a pending request.
    pub struct CommandsRespondToQueuedCommandResult,
    pub struct SessionCommandsRespondToQueuedCommandResult {
        /// Whether a pending queued command with the given request ID was found and resolved. False when the request was already resolved, cancelled, or unknown.
        "success" => pub success: bool,
    }

    /// Characters that, when typed in the composer, should trigger a `completions.request`. Empty when the session has no host-driven completions (e.g. local sessions, or a relay host that does not advertise `completionTriggerCharacters`).
    pub struct CompletionsGetTriggerCharactersResult,
    pub struct SessionCompletionsGetTriggerCharactersResult {
        /// Trigger characters advertised by the host (e.g. `["@", "#"]`). Empty disables host-driven completions for the session.
        "triggerCharacters" => pub trigger_characters: Vec<String>,
    }

    /// Host-driven completion items for the current composer input. Empty when the host returns no items or does not support completions.
    pub struct CompletionsRequestResult,
    pub struct SessionCompletionsRequestResult {
        /// Completion items in host-ranked order.
        "items" => pub items: Vec<SessionCompletionItem>,
    }

    /// Feature detection and hard polling limits for the EXPERIMENTAL session connector API.
    pub struct ConnectorCapabilities,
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

    /// Validated Connector catalog snapshot cached by the session.
    pub struct ConnectorCatalogResult,
    pub struct SessionConnectorsListResult,
    pub struct SessionConnectorsRefreshResult {
        /// Validated catalog entries in service order.
        "connectors" => pub connectors: Vec<ConnectorCatalogEntry>,
        /// Unix epoch milliseconds when this snapshot was accepted.
        "refreshedAtMs" => pub refreshed_at_ms: i64,
        /// Monotonically increasing session-local catalog revision.
        "revision" => pub revision: i64,
    }

    /// Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included.
    pub struct ConnectorStatus,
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

    /// Authoritative result after disconnect and MCP reconciliation.
    pub struct ConnectorDisconnectResult,
    pub struct SessionConnectorsDisconnectResult {
        /// Whether the service accepted the idempotent disconnect.
        "disconnected" => pub disconnected: bool,
        /// Fresh authoritative session state after removing Connector-owned MCP servers.
        "status" => pub status: ConnectorStatus,
    }

    /// A started GitHub CLI scope expansion.
    pub struct ConnectorGitHubCliAuthorizationBegun,
    pub struct SessionConnectorsGitHubCliAuthorizationBeginResult {
        /// Opaque flow ID, owned by the session and the connection that started it.
        "flowId" => pub flow_id: String,
    }

    /// Transient GitHub CLI instructions.
    pub struct ConnectorGitHubCliAuthorizationOutput,
    pub struct SessionConnectorsGitHubCliAuthorizationReadOutputResult {
        /// Output gh has written so far. It can contain a one-time code; do not persist or log it.
        "output" => pub output: String,
    }

    /// Batch content-exclusion result. Callers must fail closed when policy evaluation is unavailable.
    pub struct ContentExclusionCheckPathsResult,
    pub struct SessionContentExclusionCheckPathsResult {
        /// Whether the session's policy service was available for the complete batch. When false, checks is empty and callers must treat every requested path as excluded.
        "available" => pub available: bool,
        /// Per-path decisions in request order. Empty when available is false.
        "checks" => pub checks: Vec<ContentExclusionPathCheck>,
    }

    /// The session's authoritative model snapshot. Auto preference fields are configuration for the virtual `auto` model and do not change the selected model identifier. The context tier is restored from the session journal on resume.
    pub struct CurrentModel,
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

    /// Current enterprise restrictions on session customizations. Malformed managed policy fails closed. MCP also remains restricted while its policy is pending; other surfaces reflect resolved policy.
    pub(crate) struct CustomizationPolicy,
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

    /// Result of collecting a session debug bundle.
    pub struct DebugCollectLogsResult,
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

    /// Per-source session diagnostics configuration.
    pub struct DiagnosticsConfiguration,
    pub struct SessionDiagnosticsConfigureResult {
        /// Diagnostic thresholds keyed by supported source.
        "sources" => pub sources: DiagnosticSourcesConfiguration,
    }

    /// Extensions discovered from persisted Copilot home state and their effective loading mode. Launch-scoped additional plugins are not included.
    pub struct DiscoveredExtensions,
    pub struct ExtensionsDiscoverResult {
        /// Discovered user and enabled installed-plugin extensions from persisted Copilot home state
        "extensions" => pub extensions: Vec<DiscoveredExtension>,
        /// Effective extension loading mode. Defaults to load_and_augment when unset.
        "mode" => pub mode: DiscoveredExtensionMode,
    }

    /// Models offered for agent conversations by one provider instance. Adapters exclude known-incompatible models, but retain candidates with unknown capabilities. Listing does not guarantee compatibility.
    pub struct DiscoveredModelList,
    pub struct SessionProvidersModelsListResult {
        /// Provider-native models in provider order.
        "models" => pub models: Vec<DiscoveredModel>,
        /// Typed operation outcome.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
    }

    /// Result of escalating a session turn to a stronger model or Fusion plan (Escalate & Fix).
    pub struct EscalateResult,
    pub struct SessionEscalateResult {
        /// Model ID that was active before escalation.
        "fromModel" => pub from_model: String,
        /// Message ID of the newly dispatched escalated turn.
        "messageId" if is_none => pub message_id: Option<String>,
        /// Validated model or Fusion workflow plan that escalation switched to.
        "target" => pub target: EscalationTarget,
    }

    /// Indicates whether the operation succeeded.
    pub struct EventLogReleaseInterestResult,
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

    /// Snapshot of the current tail cursor without returning any events. Use this when a consumer wants to subscribe to live events going forward without first paginating through the entire persisted history (which would happen if `read` were called without a cursor on a long-lived session).
    pub struct EventLogTailResult,
    pub struct SessionEventLogTailResult {
        /// Opaque cursor pointing at the current tail of the session's persisted-events history. Pass back to `read` to receive only events that arrive AFTER this snapshot. When the session has no events, this returns the same sentinel as an unset cursor (i.e. equivalent to omitting the cursor on a first read).
        "cursor" => pub cursor: String,
    }

    /// Batch of session events returned by a read, with cursor and continuation metadata.
    pub struct EventsReadResult,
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

    /// Error message produced while executing the command, if any.
    pub struct ExecuteCommandResult,
    pub struct SessionCommandsExecuteResult {
        /// Error message produced while executing the command, if any. Omitted when the handler succeeded.
        "error" if is_none => pub error: Option<String>,
    }

    /// Runtime support and session-context standalone executable extension policy.
    pub struct ExtensionManagedPolicy,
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

    /// Canonical extension policy and readiness for an existing local session.
    pub(crate) struct ExtensionsHostState,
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

    /// Current service state, without configuration documents or credentials.
    pub struct FeatureFlagServiceSnapshot,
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

    /// One authoritative snapshot and the requested evaluations.
    pub struct FeatureFlagServiceReadResult,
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

    /// The AHP companion log of an owned process log.
    pub(crate) struct FileLogAhpPathResult,
    pub(crate) struct LoggingFileAhpPathResult {
        /// The companion file, once its writer has created it. Absent before then and after close.
        "path" if is_none => pub path: Option<String>,
    }

    /// Identifies a file logger owned by the originating SDK connection generation.
    pub struct FileLogResource,
    pub struct LoggingFileOpenResult {
        /// Opaque identifier returned by logging.file.open.
        "logId" => pub log_id: String,
    }

    /// Folder trust check result.
    pub struct FolderTrustCheckResult,
    pub struct PermissionsFolderTrustCheckTrustResult,
    pub struct SessionPermissionsFolderTrustIsTrustedResult {
        /// Whether the folder is trusted
        "trusted" => pub trusted: bool,
    }

    /// Generating proposal created by the runtime.
    pub(crate) struct ForgeProposalBeginResult,
    pub(crate) struct SessionsForgeProposalsBeginResult {
        /// New proposal in the generating state, with its runtime-assigned identifier.
        "proposal" => pub proposal: ForgeProposalRecord,
    }

    /// Exact binary before-generation capture of one proposal.
    pub(crate) struct ForgeProposalBinaryBeforeResult,
    pub(crate) struct SessionsForgeProposalsBinaryBeforeResult {
        /// Path-to-base64 capture. Absent when the proposal has no exact capture; an empty map still
        /// marks an exact capture.
        "contents" if is_none => pub contents: Option<HashMap<String, String>>,
    }

    /// Number of generations that the canonical store marked failed.
    pub struct ForgeProposalFailStaleResult,
    pub struct SessionsForgeProposalsFailStaleResult {
        /// Number of changed proposal rows.
        "count" => pub count: i64,
    }

    /// Canonical Forge proposals in one scope.
    pub(crate) struct ForgeProposalListResult,
    pub(crate) struct SessionsForgeProposalsListResult {
        /// Matching proposals, most recently updated first.
        "proposals" => pub proposals: Vec<ForgeProposalRecord>,
    }

    /// Existing ready proposal or completed generation; null for an ineligible automatic generation.
    pub struct ForgeProposalReconcileResult,
    pub struct SessionsForgeProposalsReconcileResult {
        /// Canonical proposal selected or completed by reconciliation.
        "proposal" => pub proposal: Option<ForgeProposalRecord>,
    }

    /// Whether the canonical store changed the proposal.
    pub(crate) struct ForgeProposalTransitionResult,
    pub(crate) struct SessionsForgeProposalsTransitionResult {
        /// False when the proposal does not exist or its status was not expected.
        "transitioned" => pub transitioned: bool,
    }

    /// Stored before-generation capture, or null when no capture exists.
    pub struct ForgeProposalWorkspaceBeforeResult,
    pub struct SessionsForgeProposalsWorkspaceBeforeResult {
        /// Original path-to-content mapping; an empty map remains distinct from no capture.
        "contents" => pub contents: Option<HashMap<String, String>>,
    }

    /// The URL returned by GitHub after it creates the secret gist.
    pub(crate) struct GitHubCreateSecretGistResult,
    pub(crate) struct SessionGitHubCreateSecretGistResult {
        /// The URL of the new secret gist.
        "url" => pub url: String,
    }

    /// Indicates whether the external tool call result was handled successfully.
    pub struct HandlePendingToolCallResult,
    pub struct SessionToolsHandlePendingToolCallResult {
        /// Whether the tool call result was handled successfully
        "success" => pub success: bool,
    }

    /// Indicates whether an in-progress manual compaction was aborted.
    pub struct HistoryAbortManualCompactionResult,
    pub struct SessionHistoryAbortManualCompactionResult {
        /// Whether an in-progress manual compaction was aborted. False when no manual compaction was running, when its abort controller was already aborted, or when the session is remote.
        "aborted" => pub aborted: bool,
    }

    /// Indicates whether an in-progress background compaction was cancelled.
    pub struct HistoryCancelBackgroundCompactionResult,
    pub struct SessionHistoryCancelBackgroundCompactionResult {
        /// Whether an in-progress background compaction was cancelled. False when no compaction was running, when the session is remote, or when the underlying processor was unavailable.
        "cancelled" => pub cancelled: bool,
    }

    /// What a successful clear removed. A clear that could not be applied rejects instead of reporting a count.
    pub struct HistoryClearContextResult,
    pub struct SessionHistoryClearContextResult {
        /// Number of non-system, non-developer messages that were removed from the conversation. Zero only when the window already held no conversation.
        "messagesCleared" => pub messages_cleared: i64,
    }

    /// Compaction outcome with the number of tokens and messages removed, summary text, and the resulting context window breakdown.
    pub struct HistoryCompactResult,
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

    /// The session's chat history with deferred shell output hydrated.
    pub(crate) struct HistoryGetChatMessagesResult,
    pub(crate) struct SessionHistoryGetChatMessagesResult {
        /// Chat completion messages in conversation order, without runtime-private fields.
        #[doc(hidden)]
        "messages" => pub(crate) messages: Vec<serde_json::Value>,
    }

    /// Conversation history to append through the session's canonical event writer.
    pub struct HistoryImportConversationRequest,
    pub struct SessionHistoryImportConversationParams {
        /// Conversation records in their original order. The runtime generates event IDs and timestamps.
        "events" => pub events: Vec<HistoryImportConversationEvent>,
    }

    /// Rewind points and file-change-tracking availability for the session.
    pub struct HistoryListRewindPointsResult,
    pub struct SessionHistoryListRewindPointsResult {
        /// Whether this session captured file changes from its first turn.
        "fileChangeTrackingEnabled" => pub file_change_tracking_enabled: bool,
        /// Root user turns in chronological order. Empty when `unavailableReason` is set.
        "points" => pub points: Vec<HistoryRewindPoint>,
        /// Why the listed points could not be produced, when applicable; the points list is empty whenever it is set. `unsupported-remote-session` is permanent for the session and comes with `fileChangeTrackingEnabled: false`. `session-busy` is transient and only ever reported by a session that *is* tracking (`fileChangeTrackingEnabled: true`), because the file-change captures cannot be read while work that may still mutate them is in flight; the same request succeeds once the session settles, so a client that wants points should retry rather than treat it as a failure. It is never `file-change-tracking-disabled`: an untracked local session still lists conversation-only points and reports that through `fileChangeTrackingEnabled: false`.
        "unavailableReason" if is_none => pub unavailable_reason: Option<HistoryRewindUnavailableReason>,
    }

    /// Files and aggregate changes for a prospective rewind.
    pub struct HistoryPreviewRewindResult,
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
    pub struct HistoryRewindResult,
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

    /// Markdown summary of the conversation context (empty when not available).
    pub struct HistorySummarizeForHandoffResult,
    pub struct SessionHistorySummarizeForHandoffResult {
        /// Markdown summary of the conversation context produced by an LLM. Empty string when there are no messages or when the session does not support local summarization.
        "summary" => pub summary: String,
    }

    /// Number of events that were removed by the truncation.
    pub struct HistoryTruncateResult,
    pub struct SessionHistoryTruncateResult {
        /// Failure detail when checkpointCleanupFailed is true.
        "checkpointCleanupError" if is_none => pub checkpoint_cleanup_error: Option<String>,
        /// True when conversation truncation succeeded but post-truncation workspace checkpoint cleanup failed. History is already truncated; callers may still prune snapshots but should report a checkpoint-cleanup rather than a truncation failure.
        "checkpointCleanupFailed" if is_none => pub checkpoint_cleanup_failed: Option<bool>,
        /// Number of events that were removed
        "eventsRemoved" => pub events_removed: i64,
    }

    /// Whether the session's local state directory holds durable evidence of earlier file-change tracking.
    pub(crate) struct HistoryWasFileChangeTrackingActiveResult,
    pub(crate) struct SessionHistoryWasFileChangeTrackingActiveResult {
        /// True when file-change tracking was active in an earlier run of this session, so a resume can continue tracking without a capture gap.
        #[doc(hidden)]
        "active" => pub(crate) active: bool,
    }

    /// Callback file sinks currently stored for the session.
    pub(crate) struct HostCallbackFileSinksResult,
    pub(crate) struct SessionHostGetCallbackFileSinksResult {
        /// Session events log directory override, when one is set.
        "eventsLogDirectory" if is_none => pub events_log_directory: Option<String>,
        /// Trajectory output file, when one is set.
        "trajectoryFile" if is_none => pub trajectory_file: Option<String>,
    }

    /// Queue scheduling work released by a host control update.
    pub struct HostUpdateControlsResult,
    pub struct SessionHostUpdateControlsResult {
        /// Whether the update released queued work for processing.
        "scheduleProcessQueue" => pub schedule_process_queue: bool,
    }

    /// Live IDE state. This state never restores a connection from session history.
    pub struct IdeConnectionState,
    pub struct SessionMcpIdeStateResult {
        /// Currently available IDE, absent during an outage.
        "connectedIde" if is_none => pub connected_ide: Option<IdeConnectedInfo>,
        /// IDE whose tool definitions remain registered, including during an outage.
        "retainedIde" if is_none => pub retained_ide: Option<IdeConnectedInfo>,
        /// Latest observed selection, absent after disconnect.
        "selection" if is_none => pub selection: Option<IdeSelection>,
    }

    /// Which of the session's repository indexes to request.
    pub struct IndexRequestParams,
    pub struct SessionIndexRequestParams {
        /// The index to request.
        "index" => pub index: IndexKind,
    }

    /// Result of asking for the session's repository to be indexed. Describes the
    /// repository as a whole.
    pub struct IndexRequestResult,
    pub struct SessionIndexRequestResult {
        /// What came of the request.
        "outcome" => pub outcome: IndexRequestOutcome,
        /// The repository as `owner/name`, absent when the session has none the index covers.
        "repository" if is_none => pub repository: Option<String>,
    }

    /// Instruction sources loaded for the session, in merge order.
    pub struct InstructionsGetSourcesResult,
    pub struct SessionInstructionsGetSourcesResult {
        /// Instruction sources for the session
        "sources" => pub sources: Vec<InstructionSource>,
    }

    /// Result of interrupting the main agent turn.
    pub struct InterruptMainTurnResult,
    pub struct SessionInterruptMainTurnResult {
        /// Whether an in-flight main agent turn was interrupted. False when the main loop was not processing.
        "interrupted" => pub interrupted: bool,
    }

    /// One cursor-addressed page of retained experimental runtime lifecycle diagnostic events.
    pub(crate) struct LifecycleDiagnosticsReadResult,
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

    /// This runtime's current session capabilities, in the `SessionCapabilities` shape.
    pub(crate) struct LocalSessionCapabilities,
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

    /// Local definitions and diagnostics from an admitted runtime session.
    pub struct LocalSkillDefinitionList,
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

    /// Which stored location permissions were dropped because their directory is gone.
    pub(crate) struct LocationPermissionsCleanupResult,
    pub(crate) struct PermissionsLocationsCleanupOrphanedResult {
        /// Location keys whose grants were removed. Empty when every stored location still exists.
        "removedLocationKeys" => pub removed_location_keys: Vec<String>,
    }

    /// Identifier of the session event that was emitted for the log message.
    pub struct LogResult,
    pub struct SessionLogResult {
        /// The unique identifier of the emitted session event
        "eventId" => pub event_id: String,
    }

    /// Runtime-owned configuration inventory and configuration diagnostics.
    pub struct LspConfigurationSnapshot,
    pub struct LspListResult,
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

    /// A server selected for a startup probe.
    pub struct LspProbeRequest,
    pub struct SessionLspDiagnoseParams {
        /// Configured server identifier.
        "serverId" => pub server_id: String,
    }

    /// Result of a language-server startup probe.
    pub struct LspProbeResult,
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

    /// The servers retained by the session after warmup.
    pub struct LspWarmupResult,
    pub struct SessionLspStartResult {
        /// Individual server startup failures.
        "errors" => pub errors: Vec<LspWarmupError>,
        /// Successfully acquired server identifiers.
        "servers" => pub servers: Vec<String>,
    }

    /// Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes.
    pub struct ManagedSettingsResolvedData,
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

    /// Result of registering a new marketplace.
    pub struct MarketplaceAddResult,
    pub struct PluginsMarketplacesAddResult,
    pub struct SessionPluginsMarketplacesAddResult {
        /// Final name of the marketplace as resolved from its manifest
        "name" => pub name: String,
    }

    /// Plugins advertised by the marketplace.
    pub struct MarketplaceBrowseResult,
    pub struct PluginsMarketplacesBrowseResult,
    pub struct SessionPluginsMarketplacesBrowseResult {
        /// Plugins advertised by the marketplace
        "plugins" => pub plugins: Vec<MarketplacePluginInfo>,
    }

    /// All registered marketplaces, including built-in defaults.
    pub struct MarketplaceListResult,
    pub struct PluginsMarketplacesListResult,
    pub struct SessionPluginsMarketplacesListResult {
        /// Registered marketplaces
        "marketplaces" => pub marketplaces: Vec<MarketplaceInfo>,
    }

    /// The retired marketplace migration result for the runtime's configured profile.
    pub struct MarketplaceMigrationResult,
    pub struct PluginsMarketplacesMigrateRetiredDefaultResult {
        /// The marketplace registered by this call. Present only when status is migrated.
        "marketplace" if is_none => pub marketplace: Option<String>,
        /// Whether the migration changed the profile or why it left the profile unchanged.
        "status" => pub status: MarketplaceMigrationStatus,
    }

    /// Result of refreshing one or more marketplace catalogs.
    pub struct MarketplaceRefreshResult,
    pub struct PluginsMarketplacesRefreshResult,
    pub struct SessionPluginsMarketplacesRefreshResult {
        /// Per-marketplace refresh results in deterministic order.
        "results" => pub results: Vec<MarketplaceRefreshEntry>,
    }

    /// Outcome of the remove attempt, including dependent-plugin info when applicable.
    pub struct MarketplaceRemoveResult,
    pub struct PluginsMarketplacesRemoveResult,
    pub struct SessionPluginsMarketplacesRemoveResult {
        /// Names of installed plugins that prevented removal. Populated only when `removed=false`.
        "dependentPlugins" if is_none => pub dependent_plugins: Option<Vec<String>>,
        /// True when the marketplace was actually removed. False when removal was skipped because the marketplace has dependent plugins and `force` was not set.
        "removed" => pub removed: bool,
    }

    /// Diagnostic snapshot of MCP Apps wiring for the named server.
    pub struct McpAppsDiagnoseResult,
    pub struct SessionMcpAppsDiagnoseResult {
        /// Capability negotiation snapshot
        "capability" => pub capability: McpAppsDiagnoseCapability,
        /// What the server returned for this session
        "server" => pub server: McpAppsDiagnoseServer,
    }

    /// Current host context advertised to MCP App guests.
    pub struct McpAppsHostContext,
    pub struct SessionMcpAppsGetHostContextResult {
        /// Current host context
        "context" => pub context: McpAppsHostContextDetails,
    }

    /// App-callable tools from the named MCP server.
    pub struct McpAppsListToolsResult,
    pub struct SessionMcpAppsListToolsResult {
        /// App-callable tools from the server
        "tools" => pub tools: Vec<HashMap<String, serde_json::Value>>,
    }

    /// Resource contents returned by the MCP server.
    pub struct McpAppsReadResourceResult,
    pub struct SessionMcpAppsReadResourceResult {
        /// Resource contents returned by the server
        "contents" => pub contents: Vec<McpAppsResourceContent>,
    }

    /// Indicates whether an in-flight sampling execution with the given requestId was found and cancelled.
    pub struct McpCancelSamplingExecutionResult,
    pub struct SessionMcpCancelSamplingExecutionResult {
        /// True if an in-flight execution with the given requestId was found and signalled to cancel. False when no such execution is in flight (already completed, never started, or cancelled by another caller).
        "cancelled" => pub cancelled: bool,
    }

    /// The composed MCP configuration and all omitted-source diagnostics.
    pub(crate) struct McpConfigMergeSourcesResult,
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

    /// The session's host-provided MCP configuration and its reload revision.
    pub(crate) struct McpConfigState,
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

    /// Effective MCP configuration with optional live observations from matching already materialized servers.
    pub struct McpConfiguredServerList,
    pub struct SessionMcpListConfiguredResult {
        /// Effective configured MCP servers.
        "servers" => pub servers: Vec<McpConfiguredServer>,
    }

    /// Result of configuring GitHub MCP.
    pub struct McpConfigureGitHubResult,
    pub struct SessionMcpConfigureGitHubResult {
        /// Whether GitHub MCP configuration changed.
        "changed" => pub changed: bool,
    }

    /// Object envelope for one trusted live-client transport operation.
    pub struct McpExternalClientExchangeRequest,
    pub struct SessionMcpExternalClientExchangeParams {
        /// The operation and its serializable arguments.
        "request" => pub request: serde_json::Value,
    }

    /// Operation-specific reply or a complete live-client callback frame.
    pub struct McpExternalClientResult,
    pub struct SessionMcpExternalClientExchangeResult {
        /// Operation-specific reply or callback frame. A null next value closes the channel.
        /// Memory opens return bridgeId, completion returns registered, and next returns
        /// {"kind":"memory","frameJson":"..."} for each complete client-to-server packet.
        "value" => pub value: serde_json::Value,
    }

    /// Indicates whether the pending MCP headers refresh response was accepted.
    pub struct McpHeadersHandlePendingHeadersRefreshRequestResult,
    pub struct SessionMcpHeadersHandlePendingHeadersRefreshRequestResult {
        /// Whether the response was accepted. False if the request was unknown, timed out, or already resolved.
        "success" => pub success: bool,
    }

    /// Result of an original-host IDE operation.
    pub struct McpIdeClientResult,
    pub struct SessionMcpSourceIdeClientResult {
        /// Whether this operation changed or addressed the current registration.
        "applied" => pub applied: bool,
        /// Opaque token returned only after successful registration.
        "token" if is_none => pub token: Option<String>,
    }

    /// Whether the named MCP server is running.
    pub struct McpIsServerRunningResult,
    pub struct SessionMcpIsServerRunningResult {
        /// True if the server has an active client and transport.
        "running" => pub running: bool,
    }

    /// Tools exposed by the connected MCP server. Throws when the server is not connected.
    pub struct McpListToolsResult,
    pub struct SessionMcpListToolsResult {
        /// Tools exposed by the server.
        "tools" => pub tools: Vec<McpTools>,
    }

    /// Token projection for the existing host-delegated provider.
    pub(crate) struct McpOauthAuthenticateResult,
    pub(crate) struct SessionMcpOauthAuthenticateResult {
        /// Access token from the runtime-owned store.
        "accessToken" => pub access_token: String,
        /// Remaining lifetime in seconds when the issuer supplied an expiry.
        "expiresIn" if is_none => pub expires_in: Option<i64>,
        /// Token scheme. Defaults to Bearer.
        "tokenType" => pub token_type: String,
    }

    /// Targets only the original prepared/applying owned login on this exact session requester.
    pub struct McpOauthCancelLoginRequest,
    pub struct SessionMcpOauthCancelLoginParams {
        /// The same authoritative installation identity supplied during preparation.
        "expectedInstallationId" => pub expected_installation_id: String,
        /// Runtime-issued login handle known before the effectful login request begins.
        "loginId" => pub login_id: String,
    }

    /// Honest terminal cancellation result; persistence or recovery failures remain RPC errors.
    pub struct McpOauthCancelLoginResult,
    pub struct SessionMcpOauthCancelLoginResult {
        /// True after cancellation settles, false when the original login already connected successfully.
        "cancelled" => pub cancelled: bool,
    }

    /// Indicates whether the pending MCP OAuth response was accepted.
    pub struct McpOauthHandlePendingResult,
    pub struct McpOauthRespondResult,
    pub struct SessionMcpOauthHandlePendingRequestResult,
    pub struct SessionMcpOauthRespondResult {
        /// Whether the response was accepted. False if the request was unknown, timed out, or already resolved.
        "success" => pub success: bool,
    }

    /// OAuth authorization URL the caller should open, or empty when cached tokens already authenticated the server.
    pub struct McpOauthLoginResult,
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

    /// An inert runtime-issued login handle. Preparation alone performs no activation or OAuth work.
    pub struct McpOauthPrepareLoginResult,
    pub struct SessionMcpOauthPrepareLoginResult {
        /// Original expiry, not extended by consumption, retries or cancellation.
        "expiresAt" => pub expires_at: String,
        /// Retain with the original requester and use for one login or cancellation.
        "loginId" => pub login_id: String,
    }

    /// Prompt messages returned by the MCP server without sending them to the model.
    pub struct McpPromptsGetResult,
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

    /// One page of prompts advertised by the named MCP server.
    pub struct McpPromptsListResult,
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

    /// Indicates whether the auto-managed `github` MCP server was removed (false when nothing to remove).
    pub struct McpRemoveGitHubResult,
    pub struct SessionMcpRemoveGitHubResult {
        /// True when the auto-managed `github` MCP server was removed; false when no removal happened (e.g. user has explicitly configured a `github` server, or the server was not registered).
        "removed" => pub removed: bool,
    }

    /// One page of resources advertised by the named MCP server.
    pub struct McpResourcesListResult,
    pub struct SessionMcpResourcesListResult {
        /// Opaque cursor for the next page, if the server has more resources
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Resources advertised by the server (proxied MCP `resources/list`)
        "resources" => pub resources: Vec<McpResource>,
    }

    /// One page of resource templates advertised by the named MCP server.
    pub struct McpResourcesListTemplatesResult,
    pub struct SessionMcpResourcesListTemplatesResult {
        /// Opaque cursor for the next page, if the server has more resource templates
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Resource templates advertised by the server (proxied MCP `resources/templates/list`)
        "resourceTemplates" => pub resource_templates: Vec<McpResourceTemplate>,
    }

    /// Resource contents returned by the MCP server.
    pub struct McpResourcesReadResult,
    pub struct SessionMcpResourcesReadResult {
        /// Resource contents returned by the server
        "contents" => pub contents: Vec<McpResourceContent>,
    }

    /// Outcome of an MCP sampling execution: success result, failure error, or cancellation.
    pub struct McpSamplingExecutionResult,
    pub struct SessionMcpExecuteSamplingResult {
        /// Outcome of the sampling inference. 'success' produced a response; 'failure' encountered an error (including agent-side rejection by content filter or criteria); 'cancelled' the caller cancelled this execution via cancelSamplingExecution.
        "action" => pub action: McpSamplingExecutionAction,
        /// Error description, present when action='failure'.
        "error" if is_none => pub error: Option<String>,
        /// MCP CreateMessageResult payload (with optional 'tools' extension), present when action='success'. Treated as opaque at the schema layer; consumers should construct/consume it per the MCP CreateMessageResult shape.
        "result" if is_none => pub result: Option<McpExecuteSamplingResult>,
    }

    /// MCP servers configured for the session, with their connection status and host-level state.
    pub struct McpServerList,
    pub struct SessionMcpListResult {
        /// Host-level state, omitted when no MCP host is initialized.
        "host" if is_none => pub host: Option<McpHostState>,
        /// Configured MCP servers
        "servers" => pub servers: Vec<McpServer>,
    }

    /// Env-value mode recorded on the session after the update.
    pub struct McpSetEnvValueModeResult,
    pub struct SessionMcpSetEnvValueModeResult {
        /// Mode recorded on the session after the update
        "mode" => pub mode: McpSetEnvValueModeDetails,
    }

    /// MCP server startup filtering result.
    pub struct McpStartServersResult,
    pub struct SessionMcpReloadWithConfigResult {
        /// Non-default servers allowed by policy
        "allowedServers" if is_none => pub allowed_servers: Option<Vec<McpAllowedServer>>,
        /// Servers whose connection attempt failed.
        "failedServers" if is_none => pub failed_servers: Option<Vec<McpFailedServer>>,
        /// Servers filtered out before startup
        "filteredServers" => pub filtered_servers: Vec<McpFilteredServer>,
    }

    /// Plugin identity for a scoped MCP server stop.
    pub struct McpStopPluginServersRequest,
    pub struct SessionMcpStopPluginServersParams {
        /// Name of the plugin whose owned MCP servers must stop.
        "pluginName" => pub plugin_name: String,
    }

    /// Per-server MCP tool definition token costs.
    pub struct McpToolTokenBreakdownResult,
    pub struct SessionMcpGetToolTokenBreakdownResult {
        /// One entry per MCP server with tools in the session's current tool set, in tool order. Empty both when the session has not computed its tool set yet and when the computed tool set contains no MCP tools; the two cases are not distinguished.
        "servers" => pub servers: Vec<McpServerToolTokenBreakdown>,
    }

    /// Result from the session's cloud memory service, without a local fallback.
    pub struct MemoryImportRecordResult,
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

    /// The heaviest individual messages in the session's context window, most-expensive first.
    pub struct MetadataContextHeaviestMessagesResult,
    pub struct SessionMetadataGetContextHeaviestMessagesResult {
        /// Heaviest messages, most-expensive first.
        "messages" => pub messages: Vec<ContextHeaviestMessage>,
        /// Total token count of the current context window, so callers can compute each message's share without a second call.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Identifying metadata held by the live session, read without workspace I/O or execution-directory restoration.
    pub(crate) struct MetadataGetLiveMetadataResult,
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

    /// Working directory context options. Git access follows the original session host's authority.
    pub struct MetadataGetWorkingDirectoryContextRequest,
    pub struct SessionMetadataGetWorkingDirectoryContextParams {
        /// Requested working directory, echoed without normalization.
        "cwd" => pub cwd: String,
        /// Resolve the default branch when true; defaults to false.
        "includeDefaultBranch" if is_none => pub include_default_branch: Option<bool>,
    }

    /// Session host's working directory and optional repository context.
    pub struct MetadataGetWorkingDirectoryContextResult,
    pub struct GitWorkingDirectoryContextResult,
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

    /// Indicates whether the local session is currently processing a turn or background continuation.
    pub struct MetadataIsProcessingResult,
    pub struct SessionMetadataIsProcessingResult {
        /// Whether the session is currently processing user/agent messages. False for non-local sessions (which don't run a local agentic loop). Reflects an in-flight turn or background continuation.
        "processing" => pub processing: bool,
    }

    /// Re-tokenize the session's existing messages against `modelId` and return the token totals. Useful for hosts that want an initial estimate of context usage on session resume, before the next agent turn fires `session.usage_info` events. Returns zeros for an empty session.
    pub struct MetadataRecomputeContextTokensResult,
    pub struct SessionMetadataRecomputeContextTokensResult {
        /// Tokens contributed by user/assistant/tool messages (excludes system/developer prompts).
        "messagesTokenCount" => pub messages_token_count: i64,
        /// Tokens contributed by system/developer prompt snapshots.
        "systemTokenCount" => pub system_token_count: i64,
        /// Sum of tokens across chat-context and system-context messages currently held by the session.
        "totalTokens" => pub total_tokens: i64,
    }

    /// Update the session's working directory. Used by the host when the user explicitly changes cwd (e.g., the `/cd` slash command). The host is responsible for any related side-effects (file index, etc.); it does NOT change the process working directory (a session's cwd is per-session, not process-global). For local sessions the runtime validates the target first (an absolute path that exists on disk) and re-bases the permission primary directory; a rejected validation fails the call before anything is mutated, persisted, or emitted. Location-scoped permission rules are then re-keyed to the new directory (best-effort). Remote sessions only record the path.
    pub struct MetadataSetWorkingDirectoryResult,
    pub struct SessionMetadataSetWorkingDirectoryResult {
        /// Working directory after the update
        "workingDirectory" => pub working_directory: String,
    }

    pub(crate) struct ModelApplyRequestedSessionLimitsRequest,
    pub(crate) struct SessionModelApplyRequestedSessionLimitsParams {
        /// AI-credit limit the host requested for this resume.
        "maxAiCredits" => pub max_ai_credits: f64,
    }

    pub(crate) struct ModelApplyRequestedSessionLimitsResult,
    pub(crate) struct SessionModelApplyRequestedSessionLimitsResult {
        /// Why the session keeps its recorded limit. Absent when the requested limit is the session's limit.
        "rejection" if is_none => pub rejection: Option<String>,
    }

    /// Client-version deprecation warnings for the session's selected model, returned at most once for each session.
    pub(crate) struct ModelClaimStartupDeprecationWarningsResult,
    pub(crate) struct SessionModelClaimStartupDeprecationWarningsResult {
        /// Warning messages to show, in catalog order. Empty until the session has a model catalog and a selected model, and empty after an earlier call returned them.
        "warnings" => pub warnings: Vec<String>,
    }

    pub(crate) struct ModelClearStartupSeedResult,
    pub(crate) struct SessionModelClearStartupSeedResult {
        "cleared" => pub cleared: bool,
    }

    /// Options for the client's session-authenticated description catalog.
    pub struct ModelDescribeClientCatalogRequest,
    pub struct SessionModelDescribeClientCatalogParams {
        /// Bypass the existing catalog cache. The default is false.
        "skipCache" if is_none => pub skip_cache: Option<bool>,
    }

    /// Raw CAPI model descriptions for client-side catalog enrichment.
    /// Unlike `models.list` and `session.model.list`, this result does not normalize model fields.
    pub struct ModelDescribeClientCatalogResult,
    pub struct SessionModelDescribeClientCatalogResult {
        /// Complete model descriptions with their original CAPI field names.
        /// These include `billing.token_prices`, `capabilities.supports.tool_calls`, and snake_case token limits.
        "models" => pub models: Vec<serde_json::Value>,
    }

    /// A model whose organization policy the user asks to enable.
    pub(crate) struct ModelEnablePolicyRequest,
    pub(crate) struct SessionModelEnablePolicyParams {
        /// Catalog model identifier.
        "modelId" => pub model_id: String,
    }

    /// The result of a model policy enablement.
    pub(crate) struct ModelEnablePolicyResult,
    pub(crate) struct SessionModelEnablePolicyResult {
        /// Whether the user can enable the policy, when the service reported it.
        "canBeEnabled" if is_none => pub can_be_enabled: Option<bool>,
        /// Failure message. Present on error.
        "error" if is_none => pub error: Option<String>,
        /// Result kind.
        #[doc(hidden)]
        "type" => pub(crate) r#type: ModelEnablePolicyResultType,
    }

    /// A generated or derived branch slug.
    pub(crate) struct ModelGenerateBranchSlugResult,
    pub(crate) struct SessionModelGenerateBranchSlugResult {
        /// Branch slug under the runtime's existing fallback policy.
        "slug" => pub slug: String,
    }

    /// The complementary-family critic model for the session's selected model.
    pub(crate) struct ModelGetComplementaryCriticResult,
    pub(crate) struct SessionModelGetComplementaryCriticResult {
        /// The critic model ID. Omitted when the session has no cached model catalog, when the
        /// catalog has no supported price category for the selected model, or when the
        /// complementary critic is not in the catalog.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// The provider's initial reasoning effort, when applicable.
    pub(crate) struct ModelGetProviderReasoningDefaultResult,
    pub(crate) struct SessionModelGetProviderReasoningDefaultResult {
        /// The effort to apply, omitted when no provider default applies.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Reasoning-summaries presentation policy for the session's current model.
    pub struct ModelGetReasoningSummariesResult,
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
    pub(crate) struct ModelInitializeReasoningSummariesResult,
    pub(crate) struct SessionModelInitializeReasoningSummariesResult {
        /// Whether this call deleted the redundant `showReasoning` setting from the settings document.
        "configCleared" => pub config_cleared: bool,
        /// False until the session has a model catalog and a selected model. While false, the runtime changes no file.
        "ready" => pub ready: bool,
    }

    /// The next Copilot Free activation status.
    pub(crate) struct ModelListWatchNextActivationStatusResult,
    pub(crate) struct SessionModelListWatchNextActivationStatusResult {
        /// Next status. Omitted when the watch closed.
        #[doc(hidden)]
        "status" if is_none => pub(crate) status: Option<ModelListWatchActivationStatus>,
    }

    /// The next published model-list outcome.
    pub(crate) struct ModelListWatchNextOutcomeResult,
    pub(crate) struct SessionModelListWatchNextOutcomeResult {
        /// Next publication. Omitted when the watch closed.
        #[doc(hidden)]
        "publication" if is_none => pub(crate) publication: Option<ModelListWatchPublication>,
    }

    /// A new model-list watch.
    pub(crate) struct ModelListWatchOpenResult,
    pub(crate) struct SessionModelListWatchOpenResult {
        /// Identifier for later `session.model.listWatch.*` calls from this connection.
        "watchId" => pub watch_id: String,
    }

    /// The generation that a refresh started and the outcome it committed.
    pub(crate) struct ModelListWatchRefreshResult,
    pub(crate) struct SessionModelListWatchRefreshResult {
        /// Decimal watch generation. A larger generation supersedes a smaller one.
        "generation" => pub generation: String,
        /// Committed outcome. Omitted when a newer refresh superseded this one or the runtime
        /// ignored a catalog for another account.
        #[doc(hidden)]
        "outcome" if is_none => pub(crate) outcome: Option<ModelListWatchOutcome>,
    }

    /// A model-list watch that the calling connection opened on the session.
    pub(crate) struct ModelListWatchRequest,
    pub(crate) struct SessionModelListWatchNextOutcomeParams,
    pub(crate) struct SessionModelListWatchStartCopilotFreeActivationParams,
    pub(crate) struct SessionModelListWatchNextActivationStatusParams,
    pub(crate) struct SessionModelListWatchCloseParams {
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
    }

    /// Whether a Copilot Free activation started.
    pub(crate) struct ModelListWatchStartCopilotFreeActivationResult,
    pub(crate) struct SessionModelListWatchStartCopilotFreeActivationResult {
        /// False when an activation for this watch is already running.
        "started" => pub started: bool,
    }

    /// Model-catalog failure facts without host-specific presentation text.
    pub struct ModelLoadErrorDetails,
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

    /// A serialized provider error from a failed model-catalog request.
    pub struct ModelLoadErrorRequest,
    pub struct SessionModelDescribeLoadErrorParams {
        /// Provider error JSON, when the catalog supplied structured error details.
        "wireErrorJson" if is_none => pub wire_error_json: Option<String>,
    }

    /// Normalized model-provider adapter definitions available to the session, not discovered instances.
    pub struct ModelProviderAdapterCatalog,
    pub struct SessionProvidersGetCatalogResult {
        /// Available provider adapters ordered by adapterId.
        "providers" => pub providers: Vec<ModelProviderAdapterDescriptor>,
    }

    /// Action-boundary availability of a registered provider model.
    pub struct ModelProviderAvailabilityResult,
    pub struct SessionProvidersModelsDiagnoseResult {
        /// True for a selectable model, false for a blocked model, absent for a missing row.
        "available" if is_none => pub available: Option<bool>,
    }

    /// Provider configuration prepared from a discovered model. Preparing a plan changes nothing: it neither registers the model with the session nor writes durable configuration. To apply it, pass `provider` and `model` to `session.provider.add`, omitting whichever the dispositions report as already configured.
    pub struct ModelProviderConfigurationPlan,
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

    /// Selection IDs from the session's completed provider catalog discovery.
    pub struct ModelProviderDiscoveredModelsResult,
    pub struct SessionProvidersModelsListDiscoveredResult {
        /// Discovered provider selection IDs in registry insertion order. Excludes explicitly configured model rows. Empty when discovery has registered no models.
        "selectionIds" => pub selection_ids: Vec<String>,
    }

    /// Provider instances found by a discovery operation.
    pub struct ModelProviderDiscoverResult,
    pub struct SessionProvidersDiscoverResult {
        /// Discovered provider instances. Empty when passive default discovery finds no reachable provider.
        "instances" => pub instances: Vec<ModelProviderInstance>,
        /// Typed operation outcome. Passive discovery can return `absent` with an empty instance list.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
    }

    /// Current health information for a provider instance.
    pub struct ModelProviderStatus,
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

    /// Default selection facts. Resolution does not change the session or persisted settings.
    pub struct ModelResolveDefaultResult,
    pub struct ModelsResolveDefaultResult,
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
    pub struct ModelResolveSelectionResult,
    pub struct ModelsResolveSelectionResult,
    pub struct SessionModelResolveSelectionResult {
        /// Resolved model ID, if available.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Resolved provider ID, if available.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Source of the selected model.
        "source" => pub source: String,
    }

    /// Immutable catalog and runtime selection facts, without discovery or Auto resolution.
    pub(crate) struct ModelSelectionCatalog,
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

    /// The applied host allowlist and effective session model policy after intersection.
    pub struct ModelSetAllowedModelsResult,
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
    pub struct ModelSetReasoningEffortResult,
    pub struct SessionModelSetReasoningEffortResult {
        /// Reasoning effort level recorded on the session after the update
        "reasoningEffort" => pub reasoning_effort: String,
    }

    /// The service tier preference recorded on the session. The runtime applies it from the next model request, including tool continuations and retries in the current turn.
    pub struct ModelSetServiceTierResult,
    pub struct SessionModelSetServiceTierResult {
        /// Service tier preference recorded on the session after the update.
        "serviceTier" => pub service_tier: ServiceTierOptions,
    }

    /// A cached startup model snapshot and an optional one-time enablement prompt. This check never resolves credentials or fetches a catalog.
    pub struct ModelStartupAdmissionResult,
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

    /// The session's model selection and the display facts derived from it.
    pub(crate) struct ModelStatus,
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

    /// Immediate acknowledgement and Auto preference snapshot after a switch request. This result never implies that a pending preference committed.
    pub struct ModelSwitchAutoTierResult,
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

    /// The model identifier active on the session after the switch.
    pub struct ModelSwitchToResult,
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

    /// Outcome of a session mode change, including any model switch it triggered and follow-up the host must perform.
    pub struct ModeSetResult,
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

    /// Result of moving in-flight MCP loading to the background.
    pub struct MoveMcpLoadingToBackgroundResult,
    pub struct SessionMcpMoveLoadingToBackgroundResult {
        /// Whether an in-flight MCP load was moved to the background, releasing turns that were waiting on it. False when no MCP load was in flight or the waiting turns had already been released.
        "movedToBackground" => pub moved_to_background: bool,
    }

    /// The session's friendly name, or null when not yet set.
    pub struct NameGetResult,
    pub struct SessionNameGetResult {
        /// The session name (user-set or auto-generated), or null if not yet set
        "name" => pub name: Option<String>,
    }

    /// Indicates whether the auto-generated summary was applied as the session's name.
    pub struct NameSetAutoResult,
    pub struct SessionNameSetAutoResult {
        /// Whether the auto-generated summary was persisted. False if the session already has a user-set name, the summary normalized to empty, the normalized summary already is the session's name, or the session does not have a workspace.
        "applied" => pub applied: bool,
    }

    /// What came of a `suggest` request: a suggestion's `id`, or why there is none. The suggestion is also in `next_action_prediction.changed`.
    pub struct NextActionPredictionSuggestResult,
    pub struct SessionNextActionPredictionSuggestResult {
        /// Why there is no suggestion, set exactly when `suggestionId` is absent: `disabled` (suggestions are off), `ineligible` (none can be made now), `declined` (the prediction offered nothing that still fits), `failed` or `cancelled` (newer context replaced it).
        "reason" if is_none => pub reason: Option<String>,
        /// The suggestion's `id`: the open suggestion that already fits, or the one a prediction made. Absent exactly when `reason` is set.
        "suggestionId" if is_none => pub suggestion_id: Option<String>,
    }

    /// External tool calls still waiting for a result.
    pub struct PendingExternalToolRequestList,
    pub struct SessionToolsListPendingRequestsResult {
        /// External tool calls of the session and its sub-agents that session.tools.handlePendingToolCall would still accept, in the order they were requested. Includes calls that were pending when the session was last suspended and resumed with pending work continued, so a host that did not observe the original external_tool.requested event can answer them.
        "items" => pub items: Vec<PendingExternalToolRequest>,
    }

    /// List of pending permission requests reconstructed from event history.
    pub struct PendingPermissionRequestList,
    pub struct SessionPermissionsPendingRequestsResult {
        /// Pending permission prompts reconstructed from the session's event history. Equivalent to the set of `permission.requested` events that have not yet been followed by a matching `permission.completed` event. Used by clients (e.g. the CLI) to hydrate UI for prompts that were emitted before the client attached to the session.
        "items" => pub items: Vec<PendingPermissionRequest>,
    }

    /// Existence, contents, and resolved path of the session plan file.
    pub struct PlanReadResult,
    pub struct SessionPlanReadResult {
        /// The content of the plan file, or null if it does not exist
        "content" => pub content: Option<String>,
        /// Whether the plan file exists in the workspace
        "exists" => pub exists: bool,
        /// Absolute file path of the plan file, or null if workspace is not enabled
        "path" => pub path: Option<String>,
    }

    /// Todo rows read from the session SQL database. Empty when no session database is available.
    pub struct PlanReadSqlTodosResult,
    pub struct SessionPlanReadSqlTodosResult {
        /// Rows from the session SQL todos table, ordered by creation time with insertion order used to break ties when available and id used for WITHOUT ROWID tables.
        "rows" => pub rows: Vec<PlanSqlTodosRow>,
    }

    /// Todo rows + dependency edges read from the session SQL database.
    pub struct PlanReadSqlTodosWithDependenciesResult,
    pub struct SessionPlanReadSqlTodosWithDependenciesResult {
        /// Edges from the session SQL todo_deps table. Empty when no database, no todo_deps table, or the SELECT failed. Read independently from `rows`, so a broken todo_deps table does not affect the rows result and vice versa.
        "dependencies" => pub dependencies: Vec<PlanSqlTodoDependency>,
        /// Rows from the session SQL todos table, ordered by creation time with insertion order used to break ties when available and id used for WITHOUT ROWID tables. Empty when no database, no todos table, or the SELECT failed.
        "rows" => pub rows: Vec<PlanSqlTodosRow>,
    }

    /// Result of installing a plugin.
    pub struct PluginInstallResult,
    pub struct PluginsInstallResult,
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

    /// Plugins installed for the session, with their enabled state and version metadata.
    pub struct PluginList,
    pub struct SessionPluginsListResult {
        /// Installed plugins
        "plugins" => pub plugins: Vec<Plugin>,
    }

    /// Matching plugins across configured marketplaces, with partial failures.
    pub struct PluginMarketplaceSearchResult,
    pub struct SessionPluginsMarketplacesSearchResult {
        /// Catalog or installation-inventory failures that did not prevent other results.
        "errors" => pub errors: Vec<PluginMarketplaceSearchError>,
        /// Matching catalog entries in configured marketplace order.
        "plugins" => pub plugins: Vec<PluginMarketplaceSearchEntry>,
    }

    /// Canonical activation after workspace consent and plugin policy reconciliation.
    pub struct PluginsResolveActivationResult,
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

    /// Update availability without installation or checkout mutation. An error means availability is unknown.
    pub struct PluginUpdateCheckResult,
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

    /// Result of updating a single plugin.
    pub struct PluginUpdateResult,
    pub struct PluginsUpdateResult,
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

    /// Current status of the session's runtime-owned pull request automation controller.
    pub struct PrAutoStatusResult,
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

    /// Result of stopping the session's runtime-owned pull request automation controller.
    pub struct PrAutoStopResult,
    pub struct SessionPrAutoStopResult {
        /// Controller status after stop.
        "status" => pub status: PrAutoStatusResult,
        /// Whether an active controller was running and stopped by this call.
        "stopped" => pub stopped: bool,
    }

    /// The selectable model entries synthesized for the models added by this call.
    pub struct ProviderAddResult,
    pub struct SessionProviderAddResult {
        /// Synthesized selectable model entries for the newly added BYOK models, each under its provider-qualified selection id (`provider/id`). Empty when only providers were added.
        "models" => pub models: Vec<serde_json::Value>,
    }

    /// A snapshot of the provider endpoint the session is currently configured to talk to.
    pub struct ProviderEndpoint,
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

    /// Credential-free provider configuration status for the selected model.
    pub struct ProviderStatus,
    pub struct SessionProviderGetStatusResult,
    pub struct SessionProviderGetSelectedModelUsageStatusResult {
        /// Whether the selected model uses a custom provider instead of requiring GitHub authentication.
        "hasCustomProvider" => pub has_custom_provider: bool,
    }

    /// The selectable model entries and selection ids synthesized for the synchronized BYOK models.
    pub struct ProviderSyncResult,
    pub struct SessionProviderSyncResult {
        /// True when synchronization withdrew the selected host-managed model, leaving the session with no explicit selection, so ordinary model resolution picks the session default. Synchronization never promotes a surviving host model in its place: publishing a model offers it, and the choice of which model to use stays with the user.
        "modelDeselected" if is_none => pub model_deselected: Option<bool>,
        /// Synthesized selectable model entries for the synchronized BYOK models.
        "models" => pub models: Vec<serde_json::Value>,
        /// Provider-qualified model selection ids present after synchronization.
        "selectionIds" => pub selection_ids: Vec<String>,
    }

    /// Request to update one provider-local model in a single session.
    pub struct ProviderUpdateModelRequest,
    pub struct SessionProviderUpdateModelParams {
        /// Replacement model definition. Its provider and id identify the session row to replace.
        "model" => pub model: ProviderModelConfig,
    }

    /// Request to update one provider's connection settings in a single session.
    pub struct ProviderUpdateProviderRequest,
    pub struct SessionProviderUpdateProviderParams {
        /// Replacement provider settings. Credentials and custom headers are not accepted in this session update.
        "provider" => pub provider: SavedProviderConfigurationProviderInput,
    }

    /// What the withdrawal actually removed from the registry.
    pub struct ProviderWithdrawResult,
    pub struct SessionProviderWithdrawResult {
        /// True when withdrawal removed the selected host-managed model, leaving the session with no explicit selection, so ordinary model resolution picks the session default. Withdrawal never promotes a surviving model in its place: the choice of which model to use stays with the user.
        "modelDeselected" if is_none => pub model_deselected: Option<bool>,
        /// Providers removed because one of the withdrawn models was the last entry referencing them. The default provider and providers that merely have no models are not removed.
        "providersRemoved" => pub providers_removed: Vec<String>,
        /// Selection ids that were registered and are now withdrawn. Excludes requested ids that were not present.
        "withdrawn" => pub withdrawn: Vec<String>,
    }

    /// Whether a deferred-idle drain should run.
    pub struct QueueBeginDeferredIdleDrainResult,
    pub struct SessionQueueBeginDeferredIdleDrainResult {
        /// True when the host should run finishDeferredIdleDrain asynchronously.
        "shouldDrain" => pub should_drain: bool,
    }

    /// Result of duplicating a queued item.
    pub struct QueueDuplicateAtResult,
    pub struct SessionQueueDuplicateAtResult {
        /// Fresh stable opaque id assigned to the duplicate.
        "id" => pub id: String,
    }

    /// Result of enqueueing the resume-pending wake item.
    pub struct QueueEnqueueResumePendingResult,
    pub struct SessionQueueEnqueueResumePendingResult {
        /// True when a wake item was newly queued.
        "queued" => pub queued: bool,
    }

    /// Action selected by the native deferred-idle drain.
    pub struct QueueFinishDeferredIdleDrainResult,
    pub struct SessionQueueFinishDeferredIdleDrainResult {
        /// Whether the deferred idle was caused by an aborted foreground turn.
        "aborted" => pub aborted: bool,
        /// One of none, processQueue, or emitSessionIdle.
        "action" => pub action: String,
    }

    /// Whether the native queue has pending work.
    pub struct QueueHasPendingResult,
    pub struct SessionQueueHasPendingResult {
        /// True when queued or immediate native work is pending.
        "hasPending" => pub has_pending: bool,
    }

    /// Result of inserting a queued message.
    pub struct QueueInsertAtResult,
    pub struct SessionQueueInsertAtResult {
        /// Fresh stable opaque id assigned to the inserted item.
        "id" => pub id: String,
    }

    /// Result of moving a queued item.
    pub struct QueueMoveItemResult,
    pub struct SessionQueueMoveItemResult {
        /// True when the item changed position; false when it was already at the requested position.
        "changed" => pub changed: bool,
    }

    /// Snapshot of the session's pending queued items and immediate-steering messages.
    pub struct QueuePendingItemsResult,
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

    /// Result of removing a queued item.
    pub struct QueueRemoveAtResult,
    pub struct SessionQueueRemoveAtResult {
        /// True when the addressed item was removed.
        "removed" => pub removed: bool,
    }

    /// Indicates whether a user-facing pending item was removed.
    pub struct QueueRemoveMostRecentResult,
    pub struct SessionQueueRemoveMostRecentResult,
    pub struct SessionQueueConsumeSystemNotificationsResult {
        /// True if a user-facing pending item was removed (LIFO across both queues); false when no removable items remained.
        "removed" => pub removed: bool,
    }

    /// Result of trying to steer a queued message into a live turn.
    pub struct QueueSendNowResult,
    pub struct SessionQueueSendNowResult {
        /// True when the item was accepted into the steering lane; false when no main turn was live.
        "steered" => pub steered: bool,
    }

    /// Internal snapshot of native queue state for local session orchestration.
    pub struct QueueSnapshotResult,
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

    /// Result of editing a queued message.
    pub struct QueueUpdateTextResult,
    pub struct SessionQueueUpdateTextResult,
    pub struct SessionQueueAppendSteeringResult {
        /// True when the stored text changed.
        "updated" => pub updated: bool,
    }

    /// Result of withdrawing a user message.
    pub struct QueueWithdrawMessageResult,
    pub struct SessionQueueWithdrawMessageResult {
        /// True when the running turn was interrupted to withdraw the message. With removed false, the turn was interrupted but its events could not be removed, for example because the model answered first, so the message stays in the interrupted turn.
        "interrupted" => pub interrupted: bool,
        /// True when the message left the queue or, for a running turn, history.
        "removed" => pub removed: bool,
    }

    /// Opaque handle representing an event-type interest registration.
    pub struct RegisterEventInterestResult,
    pub struct SessionEventLogRegisterInterestResult {
        /// Opaque handle for this registration. Pass to releaseInterest to release. Each call to registerInterest produces a fresh handle, even when the same eventType is registered multiple times.
        "handle" => pub handle: String,
    }

    /// Reports whether this call created the attachment. An existing attachment remains unchanged.
    pub(crate) struct RemoteAttachMissionControlResult,
    pub(crate) struct SessionRemoteAttachMissionControlResult {
        /// True when this call starts polling; false when the session already has an attachment.
        "started" => pub started: bool,
    }

    /// Wrapper for the singleton's current status.
    pub struct RemoteControlStatusResult,
    pub struct SessionsStartRemoteControlResult,
    pub struct SessionsSetRemoteControlSteeringResult,
    pub struct SessionsGetRemoteControlStatusResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
    }

    /// Outcome of a stopRemoteControl call.
    pub struct RemoteControlStopResult,
    pub struct SessionsStopRemoteControlResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
        /// Whether the singleton was actually torn down by this call.
        "stopped" => pub stopped: bool,
    }

    /// Outcome of a transferRemoteControl call.
    pub struct RemoteControlTransferResult,
    pub struct SessionsTransferRemoteControlResult {
        /// State of the runtime-managed remote-control singleton.
        "status" => pub status: serde_json::Value,
        /// Whether the rebinding actually happened.
        "transferred" => pub transferred: bool,
    }

    /// GitHub URL and remote export and steering state, with an optional warning when cloud session storage policy refuses export.
    pub struct RemoteEnableResult,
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

    /// The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists.
    pub struct RemoteGetFrontendUrlResult,
    pub struct RemoteGetRegisteredFrontendUrlResult,
    pub struct SessionRemoteGetFrontendUrlResult {
        /// Registered task URL, including its configured frontend origin, or null without an attachment.
        "frontendUrl" => pub frontend_url: Option<String>,
    }

    /// Remote session connection result.
    pub struct RemoteSessionConnectionResult,
    pub struct SessionsConnectResult {
        /// Metadata for a connected remote session.
        "metadata" => pub metadata: ConnectedRemoteSessionMetadata,
        /// SDK session ID for the connected remote session.
        "sessionId" => pub session_id: SessionId,
    }

    /// Reports cloud host readiness and the existing startup error when the host did not start. The caller retains cleanup ownership.
    pub(crate) struct RemoteWaitForStartResult,
    pub(crate) struct SessionRemoteWaitForStartResult {
        /// Startup error when started is false; absent on success.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// True only after the attached cloud task publishes session.start.
        "started" => pub started: bool,
    }

    /// The advisory repository disable list. A read failure returns no names and a diagnostic, rather than blocking a listing or mutation.
    pub struct RepositoryDisabledNamesResult,
    pub struct UserSettingsRepositoryDisabledNamesResult,
    pub struct SessionPermissionsRepositoryDisabledNamesResult {
        /// Repository-owned names, excluding the user contribution.
        "names" => pub names: Vec<String>,
        /// Debug diagnostic for a repository that could not be inspected.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Stored Markdown reports, newest first, from the selected session.
    pub struct ResearchListReportsResult,
    pub struct SessionResearchListReportsResult {
        /// Reports sorted by descending modification time with stable ties.
        "reports" => pub reports: Vec<ResearchStoredReport>,
    }

    /// Possible unconfigured secrets in the sandbox shell environment, sorted by variable name, with no secret values.
    pub struct SandboxCredentialSuggestionsResult,
    pub struct SessionSandboxGetCredentialSuggestionsResult {
        /// Candidates for user review. Empty when sandboxing is disabled or no unconfigured candidates are present.
        "suggestions" => pub suggestions: Vec<SandboxCredentialSuggestion>,
    }

    /// Result of attempting to disable sandboxing for the current session.
    pub struct SandboxDisableForSessionResult,
    pub struct SessionSandboxDisableForSessionResult {
        /// The authoritative sandbox enabled state after the operation.
        "enabled" => pub enabled: bool,
        /// Whether this call resolved the pending request and applied the session opt-out.
        "success" => pub success: bool,
    }

    /// Managed sandbox enforcement state for a session.
    pub struct SandboxEnforcementStatus,
    pub struct SessionSandboxGetEnforcementStatusResult,
    pub struct SessionSandboxGetCachedEnforcementStatusResult {
        /// Whether an enforcement failure has permanently blocked the session.
        "blocked" => pub blocked: bool,
        /// The first sandbox enforcement failure that blocked the session.
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the effective managed policy requires an available sandbox backend.
        "required" => pub required: bool,
    }

    /// Remote MCP endpoint and the host's existing proxy secret directory.
    pub struct SandboxGetRemoteMcpEgressRequest,
    pub struct SessionSandboxGetRemoteMcpEgressParams {
        /// Existing proxy secret directory on the runtime host.
        "secretConfigDir" if is_none => pub secret_config_dir: Option<String>,
        /// Target endpoint for the session network policy decision.
        "url" if is_none => pub url: Option<String>,
    }

    /// Session-owned remote MCP egress decision. A denial forbids connection.
    pub struct SandboxGetRemoteMcpEgressResult,
    pub struct SessionSandboxGetRemoteMcpEgressResult {
        /// Reason a connection is forbidden; absent when allowed.
        "deniedReason" if is_none => pub denied_reason: Option<String>,
        /// Authorized proxy URL; absent for a direct connection or a denial.
        "proxyUrl" if is_none => pub proxy_url: Option<String>,
    }

    /// Result of accepting a sandbox path grant.
    pub struct SandboxGrantPathForRequestResult,
    pub struct SessionSandboxGrantPathForRequestResult,
    pub struct SessionSandboxGrantPathWithoutRerunForRequestResult {
        /// Whether this call resolved the pending request and added the path to the session's sandbox policy.
        "success" => pub success: bool,
    }

    /// Existing result of the sandbox operation on its original transport owner.
    pub(crate) struct SandboxInvokeOwnedResult,
    pub(crate) struct SessionSandboxInvokeOwnedResult {
        /// Operation-specific result, including null for operations without a value.
        "value" => pub value: serde_json::Value,
    }

    /// Saved preference to adopt after clearing this session's temporary choices.
    pub struct SandboxResetSessionChoicesRequest,
    pub struct SessionSandboxResetSessionChoicesParams {
        /// Host preference before the runtime applies the managed floor.
        "config" => pub config: serde_json::Value,
        /// Origin of the saved preference; this field grants no bypass authority.
        "configSource" => pub config_source: SandboxConfigSource,
    }

    /// Effective session policy and runtime-owned session choices.
    pub struct SandboxSessionState,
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

    /// Result of adding a model to the saved provider configuration.
    pub struct SavedProviderConfigurationAddModelResult,
    pub struct ProvidersConfigAddModelResult {
        /// True when this operation created the provider row.
        "providerAdded" => pub provider_added: bool,
    }

    /// Saved configuration. Reading does not activate, select, or load a model.
    pub struct SavedProviderConfigurationReadResult,
    pub struct ProvidersConfigReadResult {
        /// Saved model definitions in file order.
        "models" => pub models: Vec<ProviderModelConfig>,
        /// Providers in saved order.
        "providers" => pub providers: Vec<SavedProviderConfigurationProvider>,
    }

    /// Result of removing one saved provider model.
    pub struct SavedProviderConfigurationRemoveModelResult,
    pub struct ProvidersConfigRemoveModelResult {
        /// True when removing the final model also removed its provider and managed credential.
        "providerRemoved" => pub provider_removed: bool,
    }

    /// Result of updating one saved provider model.
    pub struct SavedProviderConfigurationUpdateModelResult,
    pub struct ProvidersConfigUpdateModelResult {
        /// Provider-local id of the updated model.
        "modelId" => pub model_id: String,
        /// Name of the provider that owns the updated model.
        "providerName" => pub provider_name: String,
    }

    /// Result of updating shared saved provider settings.
    pub struct SavedProviderConfigurationUpdateProviderResult,
    pub struct ProvidersConfigUpdateProviderResult {
        /// Name of the provider whose settings were updated.
        "providerName" => pub provider_name: String,
    }

    /// Result of registering or re-arming a scheduled prompt.
    pub struct ScheduleAddResult,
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

    /// Whether the session currently has an active self-paced schedule.
    pub struct ScheduleHasSelfPacedResult,
    pub struct SessionScheduleHasSelfPacedResult {
        /// True when at least one active schedule is self-paced.
        "hasSelfPaced" => pub has_self_paced: bool,
    }

    /// Snapshot of the currently active recurring prompts for this session.
    pub struct ScheduleList,
    pub struct SessionScheduleListResult {
        /// Active scheduled prompts, ordered by id.
        "entries" => pub entries: Vec<ScheduleEntry>,
    }

    /// Remove a scheduled prompt by id. The result entry is omitted if the id was unknown.
    pub struct ScheduleStopResult,
    pub struct SessionScheduleStopResult {
        /// The removed entry, or omitted if no entry matched.
        "entry" if is_none => pub entry: Option<ScheduleEntry>,
    }

    /// Internal request-correlated completion of one submitted message.
    pub struct SendAndWaitResult,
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
    pub struct SendMessagesResult,
    pub struct SessionSendMessagesResult {
        /// Unique identifiers assigned to the messages, one per provided message in order. For a batch that starts a run, assistant messages use the last user message's ID as originatingMessageId throughout that run, including tool iterations and stop-hook corrections. Immediate steering does not replace the active run's origin. Empty when no messages were provided; that run has no originatingMessageId.
        "messageIds" => pub message_ids: Vec<String>,
    }

    /// Result of sending a user message
    pub struct SendResult,
    pub struct SessionRemoteSendWithAdmissionResult,
    pub struct SessionSendResult {
        /// Unique identifier assigned to the message
        "messageId" => pub message_id: String,
    }

    /// Agents discovered across user, project, plugin, and remote sources.
    pub struct ServerAgentList,
    pub struct AgentsDiscoverResult {
        /// All discovered agents across all sources
        "agents" => pub agents: Vec<AgentInfo>,
    }

    /// Instruction sources discovered across user, repository, and plugin sources.
    pub struct ServerInstructionSourceList,
    pub struct InstructionsDiscoverResult,
    pub struct InstructionsDiscoverRepoSourcesResult {
        /// All discovered instruction sources
        "sources" => pub sources: Vec<InstructionSource>,
    }

    /// Skills discovered across global and project sources.
    pub struct ServerSkillList,
    pub struct SkillsDiscoverResult {
        /// Messages for skills that failed to load (e.g. malformed SKILL.md). Empty when host skills are excluded so host-local paths are not disclosed to multitenant callers.
        "errors" if is_none => pub errors: Option<Vec<String>>,
        /// All discovered skills across all sources
        "skills" => pub skills: Vec<ServerSkill>,
    }

    /// One resolved credential owner's selection and credential-free identity.
    pub struct SessionAuthState,
    pub struct SessionConnectorsGitHubCliAuthorizationCompleteResult {
        /// Public identity from the same resolved account. Contains no credential.
        "authInfo" => pub auth_info: AuthIdentity,
        /// Opaque credential-source identity, independent of Copilot user metadata.
        "selectionId" => pub selection_id: String,
    }

    /// Outcome of an atomic user or repository settings edit.
    pub(crate) struct SettingsEditResult,
    pub(crate) struct UserSettingsEditResult,
    pub(crate) struct RepoSettingsEditResult {
        /// Changed, unchanged or invalid existing file. Rejected input, validation failures and I/O errors remain RPC errors.
        #[doc(hidden)]
        "status" => pub(crate) status: SettingsEditStatus,
    }

    /// Identifier of the spawned shell process, usable with shell.kill while the process is running.
    pub struct ShellExecResult,
    pub struct SessionShellExecResult {
        /// Identifier usable with shell.kill while the process is running
        "processId" => pub process_id: String,
    }

    /// Indicates whether the signal was delivered; false if the process was unknown or already exited.
    pub struct ShellKillResult,
    pub struct SessionShellKillResult {
        /// Whether the signal was sent successfully
        "killed" => pub killed: bool,
    }

    /// Skills available to the session, with their enabled state.
    pub struct SkillList,
    pub struct SessionSkillsListResult {
        /// Available skills
        "skills" => pub skills: Vec<Skill>,
    }

    /// The persisted result of a skill source installation.
    pub struct SkillResourceInstallResult,
    pub struct SkillsResourcesInstallResult,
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
    pub struct SkillResourceRemoveResult,
    pub struct SkillsResourcesRemoveResult,
    pub struct SessionSkillsResourcesRemoveResult {
        /// Removed storage tier.
        "kind" => pub kind: SkillResourceRemoveKind,
        /// Removed skill name, absent for a registered directory.
        "name" if is_none => pub name: Option<String>,
        /// Removed definition path or unregistered directory.
        "path" => pub path: String,
    }

    /// Skills invoked during this session, ordered by invocation time (most recent last).
    pub struct SkillsGetInvokedResult,
    pub struct SessionSkillsGetInvokedResult {
        /// Skills invoked during this session, ordered by invocation time (most recent last)
        "skills" => pub skills: Vec<SkillsInvokedSkill>,
    }

    /// Diagnostics from reloading skill definitions, with warnings and errors as separate lists.
    pub struct SkillsLoadDiagnostics,
    pub struct SessionSkillsReloadResult,
    pub struct SessionSkillsGetDiagnosticsResult {
        /// Errors emitted while loading skills (e.g. skills that failed to load entirely)
        "errors" => pub errors: Vec<String>,
        /// Warnings emitted while loading skills (e.g. skills that loaded but had issues)
        "warnings" => pub warnings: Vec<String>,
    }

    /// The elicitation response (accept with form values, decline, or cancel)
    pub struct UIElicitationResponse,
    pub struct SessionUiElicitationResult {
        /// MCP response metadata.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// The user's response: accept (submitted), decline (rejected), or cancel (dismissed)
        "action" => pub action: UIElicitationResponseAction,
        /// The form values submitted by the user (present when action is 'accept')
        "content" if is_none => pub content: Option<HashMap<String, serde_json::Value>>,
    }

    /// Indicates whether the elicitation response was accepted; false if it was already resolved by another client.
    pub struct UIElicitationResult,
    pub struct SessionUiHandlePendingElicitationResult,
    pub struct SessionUiHandleHumanAskUserResult {
        /// Whether the response was accepted. False if the request was already resolved by another client.
        "success" => pub success: bool,
    }

    /// Completed transient query. Ordered chunks and the terminal outcome are also delivered through `ui.ephemeral_query` session events while it runs.
    pub struct UIEphemeralQueryResult,
    pub struct SessionUiEphemeralQueryResult {
        /// Answer returned by the model
        "answer" => pub answer: String,
    }

    /// Indicates whether the pending UI request was resolved by this call.
    pub struct UIHandlePendingResult,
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

    /// Registers an in-process Auto-switch responder and suppresses server-bridge dispatch to avoid competing responders for the same requestId. When requested, also enrolls the responder for active-request Auto recovery and acknowledges support. Attach the actual listener separately through standard event subscriptions before starting a turn, and release the handle when the responder is removed.
    pub struct UIRegisterDirectAutoModeSwitchHandlerResult,
    pub struct SessionUiRegisterDirectAutoModeSwitchHandlerResult {
        /// Positive acknowledgment of recovery-aware enrollment. Absence on an older runtime means recovery is unsupported.
        "autoModeRecovery" if is_none => pub auto_mode_recovery: Option<bool>,
        /// Opaque handle representing the registration. Pass this same handle to `unregisterDirectAutoModeSwitchHandler` when the in-process handler is no longer active. Multiple registrations are reference-counted; the server bridge will only dispatch auto-mode-switch requests when no handles are active.
        "handle" => pub handle: String,
    }

    /// Current transient prompts and native service state for an attached conversation view.
    pub struct UISnapshot,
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

    /// Indicates whether the handle was active and the registration count was decremented.
    pub struct UIUnregisterDirectAutoModeSwitchHandlerResult,
    pub struct SessionUiUnregisterDirectAutoModeSwitchHandlerResult {
        /// True if the handle was active and decremented the counter; false if the handle was unknown.
        "unregistered" => pub unregistered: bool,
    }

    /// Result of a user-requested shell command.
    pub struct UserRequestedShellCommandResult,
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

    /// Utility generation outcome under the session's model and credential policy.
    pub(crate) struct UtilityPromptResult,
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

    /// Current sharing status and shareable GitHub URL for a session.
    pub struct VisibilityGetResult,
    pub struct SessionVisibilityGetResult {
        /// Shareable GitHub URL for the session. Present when the session is synced and the URL can be resolved.
        "shareUrl" if is_none => pub share_url: Option<String>,
        /// Current sharing status. Absent when the session is not synced or the status could not be retrieved (e.g. the user is not authenticated).
        "status" if is_none => pub status: Option<SessionVisibilityStatus>,
        /// Whether the session has been synced to Mission Control (i.e. has a GitHub task). When false, the session cannot be shared and `status`/`shareUrl` are absent.
        "synced" => pub synced: bool,
    }

    /// Effective sharing status and shareable GitHub URL after updating session visibility.
    pub struct VisibilitySetResult,
    pub struct SessionVisibilitySetResult {
        /// Shareable GitHub URL for the session. Present when the session is synced and the URL can be resolved.
        "shareUrl" if is_none => pub share_url: Option<String>,
        /// Effective sharing status after the update. May differ from the requested status for task types that are already visible to repository readers by default. Absent when the update could not be applied (e.g. the session is not synced or the user is not authenticated).
        "status" if is_none => pub status: Option<SessionVisibilityStatus>,
        /// Whether the session has been synced to Mission Control (i.e. has a GitHub task). When false, the visibility change could not be applied and `status`/`shareUrl` are absent.
        "synced" => pub synced: bool,
    }

    /// Result of one workflow-scoped subagent call.
    pub struct WorkflowAgentResult,
    pub struct SessionWorkflowAgentResult {
        /// Agent result, omitted when the agent produced no result.
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Result of reading a workflow journal entry.
    pub struct WorkflowJournalGetResult,
    pub struct SessionWorkflowJournalGetResult {
        /// Whether the journal contained the requested key.
        "hit" => pub hit: bool,
        /// Cached JSON result. The hit field distinguishes a cached JSON null from a miss.
        "resultJson" if is_none => pub result_json: Option<serde_json::Value>,
    }

    /// A page of workflow runs in durable creation order.
    pub struct WorkflowListRunsResult,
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

    pub struct WorkflowPauseCheckpointResult,
    pub struct SessionWorkflowPauseAtCheckpointResult {
        /// Whether this execution attempt must pause or may continue.
        "action" => pub action: WorkflowPauseCheckpointAction,
    }

    /// A bidirectional page of workflow progress.
    pub struct WorkflowProgressPage,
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

    /// Complete current or terminal workflow run envelope.
    pub struct WorkflowRunResult,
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
    pub struct WorkflowResumeResult,
    pub struct SessionWorkflowResumeResult,
    pub struct SessionWorkflowResumeFromToolResult {
        /// Terminal resumed run envelope.
        "run" => pub run: WorkflowRunResult,
        /// Persisted workflow name resolved for the resumed run.
        "workflowName" => pub workflow_name: String,
    }

    /// Full workflow run observability detail.
    pub struct WorkflowRunDetail,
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

    /// Workspace diff result for the requested mode.
    pub struct WorkspaceDiffResult,
    pub struct GitDiffResult,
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

    /// Persisted summary metadata and refreshed workspace metadata.
    pub struct WorkspacesAddSummaryResult,
    pub struct SessionWorkspacesAddSummaryResult {
        /// Metadata for the persisted summary.
        "summary" if is_none => pub summary: Option<serde_json::Value>,
        /// Refreshed metadata for the containing workspace.
        "workspace" if is_none => pub workspace: Option<serde_json::Value>,
    }

    /// Whether the autopilot objective file exists.
    pub struct WorkspacesAutopilotObjectiveExistsResult,
    pub struct SessionWorkspacesAutopilotObjectiveExistsResult {
        /// True when the objective file exists.
        "exists" => pub exists: bool,
    }

    /// Result of deleting the autopilot objective file.
    pub struct WorkspacesDeleteAutopilotObjectiveResult,
    pub struct SessionWorkspacesDeleteAutopilotObjectiveResult {
        /// True when a file was deleted.
        "deleted" => pub deleted: bool,
    }

    /// Workspace checkpoints in chronological order; empty when the workspace is not enabled.
    pub struct WorkspacesListCheckpointsResult,
    pub struct SessionWorkspacesListCheckpointsResult {
        /// Workspace checkpoints in chronological order. Empty when workspace is not enabled.
        "checkpoints" => pub checkpoints: Vec<WorkspacesCheckpoints>,
    }

    /// Relative paths of files stored in the session workspace files directory.
    pub struct WorkspacesListFilesResult,
    pub struct SessionWorkspacesListFilesResult {
        /// Slash-separated relative file paths in the workspace files directory
        "files" => pub files: Vec<String>,
    }

    /// Autopilot objective file content, or null when missing.
    pub struct WorkspacesReadAutopilotObjectiveResult,
    pub struct SessionWorkspacesReadAutopilotObjectiveResult {
        /// Autopilot objective file content, or null when missing.
        "content" => pub content: Option<String>,
    }

    /// Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing.
    pub struct WorkspacesReadCheckpointResult,
    pub struct SessionWorkspacesReadCheckpointResult {
        /// Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing
        "content" => pub content: Option<String>,
    }

    /// Contents of the requested workspace file as a UTF-8 string.
    pub struct WorkspacesReadFileResult,
    pub struct SessionWorkspacesReadFileResult {
        /// File content as a UTF-8 string
        "content" => pub content: String,
    }

    /// Filesystem metadata for a path in the session workspace files directory.
    pub struct WorkspacesStatFileResult,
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

    /// Result of writing the autopilot objective file.
    pub struct WorkspacesWriteAutopilotObjectiveResult,
    pub struct SessionWorkspacesWriteAutopilotObjectiveResult {
        /// Filesystem operation performed.
        "operation" => pub operation: String,
    }

    /// Identifies the target session.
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
    pub struct SkillProviderListParams,
    pub struct SessionFsSqliteExistsParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
    }
}

shared_wire_struct! {
    /// The six normalized `/context` header buckets, computed from the same tokenization as `entries` so the two never disagree. Convenience rollups: `freeSpace` and `buffer` describe window capacity rather than occupied context, so the values do not sum to `totalTokens`.
    pub struct MetadataContextAttributionResultContextAttributionCategories,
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
    pub struct MetadataContextAttributionResultContextAttributionCompactions,
    pub struct SessionContextAttributionCompactions,
    pub struct SessionMetadataGetContextAttributionResultContextAttributionCompactions {
        /// Number of successful compactions in this session.
        "count" => pub count: i64,
    }

    pub struct MetadataContextAttributionResultContextAttributionEntriesItem,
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

    /// Token-usage breakdown for the session's current context window
    pub struct MetadataContextInfoResultContextInfo,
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

    /// Public-facing projection of workspace metadata for SDK / TUI consumers
    pub struct SessionMetadataSnapshotWorkspace,
    pub struct SessionMetadataSnapshotDetailsWorkspace,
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

    pub struct WorkspacesGetWorkspaceResultWorkspace,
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

    pub struct WorkspacesSaveLargePasteResultSaved,
    pub struct SessionWorkspacesSaveLargePasteResultSaved {
        /// Filename within the workspace files directory
        "filename" => pub filename: String,
        /// Absolute filesystem path to the saved paste file
        "filePath" => pub file_path: String,
        /// Size of the saved file in bytes
        "sizeBytes" => pub size_bytes: i64,
    }
}
