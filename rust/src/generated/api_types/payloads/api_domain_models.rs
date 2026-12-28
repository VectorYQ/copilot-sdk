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
    /// Request limits for one decision model.
    pub struct DecisionModelLimits {
        /// Token budget for the context plus any one question, when the model has one.
        "contextPlusQuestionTokens" if is_none => pub context_plus_question_tokens: Option<i64>,
        /// Maximum nesting depth of JSON context.
        "maxJsonDepth" => pub max_json_depth: i64,
        /// Maximum levels per score question.
        "maxLevels" => pub max_levels: i64,
        /// Maximum options per choice question.
        "maxOptions" => pub max_options: i64,
        /// Maximum questions per request.
        "maxQuestions" => pub max_questions: i64,
        /// Maximum size of the serialized request, in bytes.
        "maxRequestBytes" => pub max_request_bytes: i64,
        /// Minimum levels per score question.
        "minLevels" => pub min_levels: i64,
        /// Minimum options per choice question.
        "minOptions" => pub min_options: i64,
    }

    /// One callable decision model.
    pub struct DecisionModelInfo {
        /// Model id to pass as `model` to `decisions.ask`.
        "id" => pub id: String,
        /// Whether `decisions.ask` uses this model when `model` is omitted.
        "isDefault" => pub is_default: bool,
        /// Effective limits callers can rely on: the stricter of the backend's and the runtime's.
        "limits" => pub limits: DecisionModelLimits,
        /// Display name.
        "name" => pub name: String,
        /// Whether the backend can refuse individual questions.
        "supportsRefusals" => pub supports_refusals: bool,
    }

    /// Default-tier text and image token prices reported for an image model, in AI credits per billing batch. Missing rates remain absent; these are not per-image quotes or actual billed usage.
    pub struct ImageToolModelPricing {
        /// Number of tokens per billing batch.
        "batchSize" => pub batch_size: i64,
        /// Distinct AI credits per batch of image-input tokens, when reported, including zero.
        "imageInputPrice" if is_none => pub image_input_price: Option<f64>,
        /// Distinct AI credits per batch of image-output tokens, when reported, including zero.
        "imageOutputPrice" if is_none => pub image_output_price: Option<f64>,
        /// AI credits per batch of text-input tokens, including a reported zero.
        "textInputPrice" if is_none => pub text_input_price: Option<f64>,
        /// AI credits per batch of text-output tokens, not generated image tokens.
        "textOutputPrice" if is_none => pub text_output_price: Option<f64>,
    }

    /// The runtime-selected image model and its account availability. Availability is independent of per-session image-generation enablement and does not override session policy or permissions.
    pub struct ImageToolModel {
        /// Whether the resolved account can use this image model. This is not the session's enabled setting.
        "availability" => pub availability: ImageToolModelAvailability,
        /// Image model identifier selected by the runtime.
        "id" => pub id: String,
        /// Whether this is the model the runtime currently uses for its native image tool.
        "isDefault" => pub is_default: bool,
        /// Human-readable model name, supplied by the runtime when unavailable from the catalog.
        "name" => pub name: String,
        /// Catalog-reported token prices. Absent means prices were not reported.
        "pricing" if is_none => pub pricing: Option<ImageToolModelPricing>,
        /// Image operations supported by the model's available versioned endpoints.
        "supportedOperations" => pub supported_operations: Vec<ImageToolModelOperation>,
    }

    pub(crate) struct ModelApplyRequestedSessionLimitsRequest {
        /// AI-credit limit the host requested for this resume.
        "maxAiCredits" => pub max_ai_credits: f64,
    }

    pub(crate) struct ModelApplyRequestedSessionLimitsResult {
        /// Why the session keeps its recorded limit. Absent when the requested limit is the session's limit.
        "rejection" if is_none => pub rejection: Option<String>,
    }

    /// Managed, repository, and CLI model overrides to overlay onto the session at startup.
    pub struct ModelApplyStartupOverlayRequest {
        /// Effective default Auto routing preference from user and managed settings. Applies only to fresh sessions and never replaces a per-session selection.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// Model explicitly selected by the CLI, when provided.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Whether the overlay is being applied while resuming a deferred session.
        "deferredResume" if is_none => pub deferred_resume: Option<bool>,
        /// Model required by device-managed policy, when configured.
        "deviceManagedModel" if is_none => pub device_managed_model: Option<String>,
        /// Context tier paired with the effective organization-managed model. Applies only when that concrete managed model is selected; it is ignored for Auto and for CLI, resume, or user overrides.
        "managedContextTier" if is_none => pub managed_context_tier: Option<String>,
        /// Reasoning effort paired with the effective organization-managed model. Applies only when that concrete managed model is selected; it is ignored for Auto and for CLI, resume, or user overrides.
        "managedReasoningEffort" if is_none => pub managed_reasoning_effort: Option<String>,
        /// Composed managed startup mode. Used only when a managed model is present.
        "modelDefaultMode" if is_none => pub model_default_mode: Option<String>,
        /// Startup default model from the enterprise policy helper, when configured. Weakest of the managed sources: it applies only when neither device nor server policy names a model, and an explicit user selection still wins.
        "policyHelperModel" if is_none => pub policy_helper_model: Option<String>,
        /// Auto routing preference selected by repository settings, when configured. Applied only when the overlay selects the Auto model; beside a concrete model it stays dormant.
        "repoAutoTier" if is_none => pub repo_auto_tier: Option<String>,
        /// Context tier selected by repository settings, when configured.
        "repoContextTier" if is_none => pub repo_context_tier: Option<String>,
        /// Model selected by repository settings, when configured.
        "repoModel" if is_none => pub repo_model: Option<String>,
        /// Provider owning the repository-selected model. Omitted repository provider identity retains legacy bare-model behavior.
        "repoModelProviderId" if is_none => pub repo_model_provider_id: Option<String>,
        /// Reasoning effort selected by repository settings, when configured.
        "repoReasoningEffort" if is_none => pub repo_reasoning_effort: Option<String>,
        /// The CLI's explicitly saved personal default, not its current session model.
        "savedModel" if is_none => pub saved_model: Option<String>,
        /// The provider of the saved personal default, if one was specified.
        "savedModelProviderId" if is_none => pub saved_model_provider_id: Option<String>,
        /// Model required by server-managed policy, when configured.
        "serverManagedModel" if is_none => pub server_managed_model: Option<String>,
        /// Whether the account's startup model policy is still pending. The overlay then seeds only the Auto routing preference and leaves the model decision to a later overlay.
        "startupModelPolicyPending" if is_none => pub startup_model_policy_pending: Option<bool>,
    }

    /// Client-version deprecation warnings for the session's selected model, returned at most once for each session.
    pub(crate) struct ModelClaimStartupDeprecationWarningsResult {
        /// Warning messages to show, in catalog order. Empty until the session has a model catalog and a selected model, and empty after an earlier call returned them.
        "warnings" => pub warnings: Vec<String>,
    }

    pub(crate) struct ModelClearStartupSeedRequest {
        /// Saved settings provider installed with `sessionModelOverride`; ignored without it.
        "configProviderId" if is_none => pub config_provider_id: Option<String>,
        "expectedModel" => pub expected_model: String,
        /// Provider captured with the startup seed; omission matches only an unqualified seed.
        "expectedProviderId" if is_none => pub expected_provider_id: Option<String>,
        /// GPT default-model experiment flag installed with `sessionModelOverride`; omission means false.
        "gptDefaultModelEnabled" if is_none => pub gpt_default_model_enabled: Option<bool>,
        /// Staff flag installed with `sessionModelOverride`; omission means false.
        "isStaff" if is_none => pub is_staff: Option<bool>,
        /// Session-scoped default-model assignment. When present, the runtime first installs the
        /// session's standard model inputs (`expectedModel` as the saved settings model, plus
        /// `configProviderId`, `isStaff` and `gptDefaultModelEnabled`) and then clears the seed, so the
        /// clear never resolves against empty inputs. The install happens even when the seed is kept.
        "sessionModelOverride" if is_none => pub session_model_override: Option<String>,
    }

    pub(crate) struct ModelClearStartupSeedResult {
        "cleared" => pub cleared: bool,
    }

    /// Options for the client's session-authenticated description catalog.
    pub struct ModelDescribeClientCatalogRequest {
        /// Bypass the existing catalog cache. The default is false.
        "skipCache" if is_none => pub skip_cache: Option<bool>,
    }

    /// Raw CAPI model descriptions for client-side catalog enrichment.
    /// Unlike `models.list` and `session.model.list`, this result does not normalize model fields.
    pub struct ModelDescribeClientCatalogResult {
        /// Complete model descriptions with their original CAPI field names.
        /// These include `billing.token_prices`, `capabilities.supports.tool_calls`, and snake_case token limits.
        "models" => pub models: Vec<serde_json::Value>,
    }

    /// A model whose organization policy the user asks to enable.
    pub(crate) struct ModelEnablePolicyRequest {
        /// Catalog model identifier.
        "modelId" => pub model_id: String,
    }

    /// The result of a model policy enablement.
    pub(crate) struct ModelEnablePolicyResult {
        /// Whether the user can enable the policy, when the service reported it.
        "canBeEnabled" if is_none => pub can_be_enabled: Option<bool>,
        /// Failure message. Present on error.
        "error" if is_none => pub error: Option<String>,
        /// Result kind.
        #[doc(hidden)]
        "type" => pub(crate) r#type: ModelEnablePolicyResultType,
    }

    /// Conversation and changes for a utility-model branch slug.
    pub(crate) struct ModelGenerateBranchSlugRequest {
        /// Summary of the changes the branch will contain.
        "changeSummary" => pub change_summary: String,
        /// Conversation messages in their original order.
        "conversation" => pub conversation: Vec<String>,
        /// Prefix for the established derived-name fallback.
        "fallbackPrefix" => pub fallback_prefix: String,
        /// Original task, when available.
        "taskPrompt" if is_none => pub task_prompt: Option<String>,
    }

    /// A generated or derived branch slug.
    pub(crate) struct ModelGenerateBranchSlugResult {
        /// Branch slug under the runtime's existing fallback policy.
        "slug" => pub slug: String,
    }

    /// The complementary-family critic model for the session's selected model.
    pub(crate) struct ModelGetComplementaryCriticResult {
        /// The critic model ID. Omitted when the session has no cached model catalog, when the
        /// catalog has no supported price category for the selected model, or when the
        /// complementary critic is not in the catalog.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// Optional caller inputs for the current model snapshot.
    pub(crate) struct ModelGetCurrentRequest {
        /// Reapplies managed model defaults before the read when true or omitted.
        /// Pass false to read the stored selection without changing the session.
        #[doc(hidden)]
        "applyManagedDefaults" if is_none => pub(crate) apply_managed_defaults: Option<bool>,
    }

    /// Provider context for a session's initial reasoning effort.
    pub(crate) struct ModelGetProviderReasoningDefaultRequest {
        /// The host's alternate agent model setting.
        "agentModel" if is_none => pub agent_model: Option<String>,
        /// Whether alternate providers are enabled.
        "altProvidersEnabled" => pub alt_providers_enabled: bool,
        /// The model family selected by the host's merged settings.
        "modelFamily" if is_none => pub model_family: Option<String>,
        /// Whether the host configured a custom provider.
        "providerConfigured" => pub provider_configured: bool,
    }

    /// The provider's initial reasoning effort, when applicable.
    pub(crate) struct ModelGetProviderReasoningDefaultResult {
        /// The effort to apply, omitted when no provider default applies.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Host presentation state the reasoning-summaries policy depends on.
    pub struct ModelGetReasoningSummariesRequest {
        /// The host's persisted `showReasoning` user setting, omitted when unset.
        "persistedShowReasoning" if is_none => pub persisted_show_reasoning: Option<bool>,
        /// Whether the host is currently showing reasoning summaries. Defaults to false.
        "summariesVisible" if is_none => pub summaries_visible: Option<bool>,
    }

    /// Reasoning-summaries presentation policy for the session's current model.
    pub struct ModelGetReasoningSummariesResult {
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

    /// Optional caller inputs for model selection policy.
    pub(crate) struct ModelGetSelectionPolicyRequest {
        /// Evaluate this snapshot instead of the session's cached and registered models.
        /// The session's model-family override is not applied. The result is ready and has one entry
        /// for the requested ID, even when the catalog lacks it; that entry does not establish model availability.
        #[doc(hidden)]
        "snapshot" if is_none => pub(crate) snapshot: Option<ModelSelectionSnapshot>,
    }

    /// Presentation options for a model status read.
    pub(crate) struct ModelGetStatusRequest {
        /// Masks model names that the catalog marks as hidden in streamer mode.
        "streamerMode" if is_none => pub streamer_mode: Option<bool>,
    }

    /// Selects the controller's local session projection for an Auto picker read.
    pub(crate) struct ModelHostAutoAvailabilityRequest {
        /// Session identifier in the controller's runtime.
        "sessionId" => pub session_id: SessionId,
    }

    /// Host settings for the one-time cleanup of a redundant reasoning-summaries setting.
    pub(crate) struct ModelInitializeReasoningSummariesRequest {
        /// The host's persisted `showReasoning` user setting, omitted when unset.
        "persistedShowReasoning" if is_none => pub persisted_show_reasoning: Option<bool>,
        /// Settings paths and host environment that select the settings and global state documents.
        "settingsContext" => pub settings_context: ModelPickerSettingsContext,
    }

    /// Outcome of the one-time reasoning-summaries settings cleanup.
    pub(crate) struct ModelInitializeReasoningSummariesResult {
        /// Whether this call deleted the redundant `showReasoning` setting from the settings document.
        "configCleared" => pub config_cleared: bool,
        /// False until the session has a model catalog and a selected model. While false, the runtime changes no file.
        "ready" => pub ready: bool,
    }

    /// Startup inputs that an interactive host applies once to its own session.
    pub(crate) struct ModelInitializeSelectionRequest {
        /// Context tier requested on the command line.
        "cliContextTier" if is_none => pub cli_context_tier: Option<String>,
        /// Model requested on the command line or restored by the host.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Reasoning effort requested on the command line.
        "cliReasoningEffort" if is_none => pub cli_reasoning_effort: Option<String>,
        /// Context tier from host settings, used when the session has none.
        "fallbackContextTier" if is_none => pub fallback_context_tier: Option<String>,
        /// Reasoning effort from host settings, used when the session has none.
        "fallbackReasoningEffort" if is_none => pub fallback_reasoning_effort: Option<String>,
        /// Whether the signed-in user has staff access.
        "stateStaff" if is_none => pub state_staff: Option<bool>,
        /// Masks model names that the catalog marks as hidden in streamer mode.
        "streamerMode" if is_none => pub streamer_mode: Option<bool>,
    }

    /// Optional listing options.
    pub struct ModelListRequest {
        /// If true, bypasses the per-session model list cache and re-fetches from CAPI.
        "skipCache" if is_none => pub skip_cache: Option<bool>,
    }

    /// The next Copilot Free activation status.
    pub(crate) struct ModelListWatchNextActivationStatusResult {
        /// Next status. Omitted when the watch closed.
        #[doc(hidden)]
        "status" if is_none => pub(crate) status: Option<ModelListWatchActivationStatus>,
    }

    /// The next published model-list outcome.
    pub(crate) struct ModelListWatchNextOutcomeResult {
        /// Next publication. Omitted when the watch closed.
        #[doc(hidden)]
        "publication" if is_none => pub(crate) publication: Option<ModelListWatchPublication>,
    }

    /// A new model-list watch.
    pub(crate) struct ModelListWatchOpenResult {
        /// Identifier for later `session.model.listWatch.*` calls from this connection.
        "watchId" => pub watch_id: String,
    }

    /// Options for one model-list refresh.
    pub(crate) struct ModelListWatchRefreshRequest {
        /// Opaque account selection that must own the catalog. The runtime waits for that
        /// account's credentials and retries a catalog that belongs to another account.
        "expectedSelectionId" if is_none => pub expected_selection_id: Option<String>,
        /// Keep the last successful catalog when this refresh fails. The default is false.
        "preserveExistingOnFailure" if is_none => pub preserve_existing_on_failure: Option<bool>,
        /// Bypass the session's model-list cache.
        "skipCache" => pub skip_cache: bool,
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
    }

    /// The generation that a refresh started and the outcome it committed.
    pub(crate) struct ModelListWatchRefreshResult {
        /// Decimal watch generation. A larger generation supersedes a smaller one.
        "generation" => pub generation: String,
        /// Committed outcome. Omitted when a newer refresh superseded this one or the runtime
        /// ignored a catalog for another account.
        #[doc(hidden)]
        "outcome" if is_none => pub(crate) outcome: Option<ModelListWatchOutcome>,
    }

    /// A model-list watch that the calling connection opened on the session.
    pub(crate) struct ModelListWatchRequest {
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
    }

    /// Whether a Copilot Free activation started.
    pub(crate) struct ModelListWatchStartCopilotFreeActivationResult {
        /// False when an activation for this watch is already running.
        "started" => pub started: bool,
    }

    /// Provider and model inputs that select the catalog a watch lists.
    pub(crate) struct ModelListWatchUpdateContextRequest {
        /// Model named on the command line, used to describe a provider model.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Provider configuration context. The runtime rejects an unresolvable context.
        "providerContextId" if is_none => pub provider_context_id: Option<String>,
        /// Identifier that `session.model.listWatch.open` returned to this connection.
        "watchId" => pub watch_id: String,
    }

    /// Model-catalog failure facts without host-specific presentation text.
    pub struct ModelLoadErrorDetails {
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
    pub struct ModelLoadErrorRequest {
        /// Provider error JSON, when the catalog supplied structured error details.
        "wireErrorJson" if is_none => pub wire_error_json: Option<String>,
    }

    pub struct ModelPickerPersistenceRequest {
        /// Whether context tier was explicitly selected and should be persisted.
        "contextTierExplicit" if is_none => pub context_tier_explicit: Option<bool>,
        /// Whether reasoning effort was explicitly selected and should be persisted.
        "reasoningEffortExplicit" if is_none => pub reasoning_effort_explicit: Option<bool>,
        /// Filesystem and environment context used to resolve settings persistence.
        "settingsContext" => pub settings_context: ModelPickerSettingsContext,
    }

    /// Normalized model-provider adapter definitions available to the session, not discovered instances.
    pub struct ModelProviderAdapterCatalog {
        /// Available provider adapters ordered by adapterId.
        "providers" => pub providers: Vec<ModelProviderAdapterDescriptor>,
    }

    /// Reads current cached availability without fetching a remote model catalog.
    pub struct ModelProviderAvailabilityRequest {
        /// Optional provider identity used to disambiguate a selection.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Provider-qualified model selection identifier.
        "selectionId" => pub selection_id: String,
    }

    /// Action-boundary availability of a registered provider model.
    pub struct ModelProviderAvailabilityResult {
        /// True for a selectable model, false for a blocked model, absent for a missing row.
        "available" if is_none => pub available: Option<bool>,
    }

    /// Provider configuration prepared from a discovered model. Preparing a plan changes nothing: it neither registers the model with the session nor writes durable configuration. To apply it, pass `provider` and `model` to `session.provider.add`, omitting whichever the dispositions report as already configured.
    pub struct ModelProviderConfigurationPlan {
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
    pub struct ModelProviderDiscoveredModelsResult {
        /// Discovered provider selection IDs in registry insertion order. Excludes explicitly configured model rows. Empty when discovery has registered no models.
        "selectionIds" => pub selection_ids: Vec<String>,
    }

    /// Provider discovery parameters.
    pub struct ModelProviderDiscoverRequest {
        /// Opaque adapter identity returned by `session.providers.getCatalog`.
        "adapterId" => pub adapter_id: String,
        /// Provider-specific JSON input. Omission or null selects adapter defaults unless requiresInput is true. Non-null input is validated against the advertised Draft 7 schema when present; otherwise validation belongs to the adapter.
        "input" if is_none => pub input: Option<serde_json::Value>,
    }

    /// Provider instances found by a discovery operation.
    pub struct ModelProviderDiscoverResult {
        /// Discovered provider instances. Empty when passive default discovery finds no reachable provider.
        "instances" => pub instances: Vec<ModelProviderInstance>,
        /// Typed operation outcome. Passive discovery can return `absent` with an empty instance list.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
    }

    /// Provider status request parameters.
    pub struct ModelProviderGetStatusRequest {
        /// Provider instance reference returned by discovery.
        "instance" => pub instance: ModelProviderInstanceReference,
    }

    /// Provider model inventory request parameters.
    pub struct ModelProviderModelsListRequest {
        /// Provider instance reference returned by discovery.
        "instance" => pub instance: ModelProviderInstanceReference,
    }

    /// A discovered instance and one of its models to translate into provider configuration. Pass back the instance and model as returned by `session.providers.discover` and `session.providers.models.list`.
    pub struct ModelProviderPrepareConfigurationRequest {
        /// The discovered instance that serves the model.
        "instance" => pub instance: ModelProviderInstance,
        /// The discovered model to configure.
        "model" => pub model: DiscoveredModel,
    }

    /// Current health information for a provider instance.
    pub struct ModelProviderStatus {
        /// Normalized provider instance.
        "instance" => pub instance: ModelProviderInstance,
        /// Typed operation outcome.
        "outcome" => pub outcome: ModelProviderOperationOutcome,
        /// Open provider status value, such as `healthy`, `unreachable`, or `notInstalled`.
        "status" => pub status: String,
        /// Provider-reported version.
        "version" if is_none => pub version: Option<String>,
    }

    /// Input for utility-model prompt refinement without a conversation turn.
    pub(crate) struct ModelRefinePromptRequest {
        /// Original authenticated local attachment, when the in-process CLI refines an attached draft.
        "attachId" if is_none => pub attach_id: Option<i64>,
        /// Draft text to refine. The runtime does not add it to conversation history.
        "text" => pub text: String,
    }

    /// Host inputs for resolving the default model without retaining an agent's selection.
    pub struct ModelResolveDefaultRequest {
        /// Original local attachment, supplied only by the trusted CLI bridge.
        "attachId" if is_none => pub attach_id: Option<i64>,
        /// Whether the session currently permits Auto as a fallback.
        "autoAvailable" => pub auto_available: bool,
        /// Explicit command-line selection, when present.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// The host's current GPT-default experiment evaluation.
        "gptDefaultEnabled" => pub gpt_default_enabled: bool,
        /// Staff status captured by the host. Missing status means false.
        "isStaff" if is_none => pub is_staff: Option<bool>,
        /// The caller's exact catalog snapshot, in its original order.
        /// An unavailable catalog must be an empty array, not a cached session catalog.
        "models" => pub models: Vec<ModelDefaultResolutionCatalogEntry>,
        /// Settings paths and host environment, read afresh for this request.
        "settingsContext" => pub settings_context: ModelPickerSettingsContext,
    }

    /// Captured host inputs for resolving a session's selected model.
    pub struct ModelResolveSelectionRequest {
        /// Whether Auto is available.
        "autoAvailable" => pub auto_available: bool,
        /// Explicit command-line selection.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// The model selection captured before resolution.
        "current" => pub current: ModelResolveSelectionCurrent,
        /// The calling host's model environment snapshot.
        "environment" => pub environment: ModelResolveSelectionEnvironment,
        /// Whether the GPT default experiment is enabled.
        "gptDefaultEnabled" => pub gpt_default_enabled: bool,
        /// The calling host's staff status.
        "isStaff" if is_none => pub is_staff: Option<bool>,
        /// Composed startup mode for a fresh session with a managed model.
        "managedModelDefaultMode" if is_none => pub managed_model_default_mode: Option<String>,
        /// The captured catalog, or absent when no catalog was loaded.
        "models" if is_none => pub models: Option<Vec<ModelResolveSelectionCatalogEntry>>,
        /// The calling host's provider context identity.
        "providerContextId" if is_none => pub provider_context_id: Option<String>,
        /// Provider model IDs in discovery order.
        "providerDiscoveredModelIds" if is_none => pub provider_discovered_model_ids: Option<Vec<String>>,
        /// The session model experiment assignment.
        "sessionModelOverride" if is_none => pub session_model_override: Option<String>,
        /// The effective user settings snapshot.
        "settings" => pub settings: ModelResolveSelectionSettings,
    }

    /// Immutable catalog and runtime selection facts, without discovery or Auto resolution.
    pub(crate) struct ModelSelectionCatalog {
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

    /// Host-supplied exact model selection IDs to allow for this running session. CAPI IDs are intersected with repository `.github/allowed_models.txt` policy; provider-qualified IDs remain exempt from repository-only policy but are restricted by this host list. Omit or pass null to clear the host restriction; an explicit empty or disjoint list is rejected. Validation and pre-selection fallback failures preserve the previous restriction. Failures after a fallback selection commits retain the new restriction and selected model; callers should inspect current session state after such an error.
    pub struct ModelSetAllowedModelsRequest {
        /// Exact model IDs to permit, or null to clear the host restriction.
        "allowedModels" if is_none => pub allowed_models: Option<Vec<String>>,
    }

    /// The applied host allowlist and effective session model policy after intersection.
    pub struct ModelSetAllowedModelsResult {
        /// Normalized host allowlist. Omitted when the host restriction was cleared, or when a relay client does not return the host policy.
        "allowedModels" if is_none => pub allowed_models: Option<Vec<String>>,
        /// Effective exact IDs or repository policy patterns after applying the host restriction. Omitted by relay clients that do not return the host policy.
        "effectiveAllowedModels" if is_none => pub effective_allowed_models: Option<Vec<String>>,
        /// Effective deterministic fallback model, when the policy defines one.
        "fallbackModel" if is_none => pub fallback_model: Option<String>,
        /// Selected session model after reconciling a now-disallowed concrete selection.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// Reasoning effort level to apply to the currently selected model.
    pub struct ModelSetReasoningEffortRequest {
        /// Reasoning effort level to apply to the currently selected model. The host is responsible for validating the value against the model's supported levels before calling.
        "reasoningEffort" => pub reasoning_effort: String,
    }

    /// Update the session's reasoning effort without changing the selected model. Use `switchTo` instead when you also need to change the model. The runtime applies the effort to the next new model request, including tool continuations, without changing retries of an already-started request.
    pub struct ModelSetReasoningEffortResult {
        /// Reasoning effort level recorded on the session after the update
        "reasoningEffort" => pub reasoning_effort: String,
    }

    /// Service tier preference to apply to the session's model requests.
    pub struct ModelSetServiceTierRequest {
        /// Service tier preference to record. Pass `{ tier: "default" }` to turn flex processing off.
        "serviceTier" => pub service_tier: ServiceTierOptions,
    }

    /// The service tier preference recorded on the session. The runtime applies it from the next model request, including tool continuations and retries in the current turn.
    pub struct ModelSetServiceTierResult {
        /// Service tier preference recorded on the session after the update.
        "serviceTier" => pub service_tier: ServiceTierOptions,
    }

    /// A message the host shows before its first turn.
    pub(crate) struct ModelsHeadlessConfigurationMessage {
        /// Message level: `info` or `warning`.
        "level" => pub level: String,
        /// Message text.
        "text" => pub text: String,
    }

    /// Optional opaque account selection, compatibility GitHub token, streamer-mode masking, or utility-model listing used to list models.
    pub struct ModelsListRequest {
        /// GitHub token accepted for compatibility with existing SDK clients. When provided, resolves this token instead of using the current account.
        "gitHubToken" if is_none => pub git_hub_token: Option<String>,
        /// When true, also lists the utility models the runtime recognizes, which the model picker hides, after the picker models and most preferred first, and marks every utility model with `utility: true`. A session on a utility model sends every request as background work, so hosts can run work such as titles or summaries in one. When omitted or false, the list is unchanged.
        "includeUtilityModels" if is_none => pub include_utility_models: Option<bool>,
        /// Opaque account identifier returned by `account.getAllUsers`. When omitted, the current account is used.
        "selectionId" if is_none => pub selection_id: Option<String>,
        /// When true, replaces the display names of preview and hidden models with `Hidden Model N`, and masks their promotion and data-retention text. Model ids are unchanged.
        "streamerMode" if is_none => pub streamer_mode: Option<bool>,
    }

    /// The model selection a non-interactive host validates before its first turn.
    pub(crate) struct ModelsResolveHeadlessConfigurationRequest {
        /// Model the host pins for its agent, which owns reasoning-effort semantics when set.
        "agentModel" if is_none => pub agent_model: Option<String>,
        /// Whether alternative model providers are enabled.
        "altProvidersEnabled" => pub alt_providers_enabled: bool,
        /// Model named on the command line.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Reasoning effort named on the command line.
        "cliReasoningEffort" if is_none => pub cli_reasoning_effort: Option<String>,
        /// Reasoning effort named in the merged settings.
        "configReasoningEffort" if is_none => pub config_reasoning_effort: Option<String>,
        /// Agent mode the session starts in.
        "initialAgentMode" if is_none => pub initial_agent_mode: Option<String>,
        /// Model the session had before the host selected one.
        "initialModel" if is_none => pub initial_model: Option<String>,
        /// Model family the merged settings select.
        "modelFamily" if is_none => pub model_family: Option<String>,
        /// Model entries from a successful `session.model.list`. Omitted when the host has no catalog.
        "models" if is_none => pub models: Option<Vec<serde_json::Value>>,
        /// Context tier named in the merged settings for plan mode.
        "planContextTier" if is_none => pub plan_context_tier: Option<String>,
        /// Model named in the merged settings for plan mode.
        "planModel" if is_none => pub plan_model: Option<String>,
        /// Reasoning effort named in the merged settings for plan mode.
        "planReasoningEffort" if is_none => pub plan_reasoning_effort: Option<String>,
        /// Whether the host configured a custom model provider.
        "providerConfigured" => pub provider_configured: bool,
        /// Model the host selected for the session.
        "selectedModel" => pub selected_model: String,
        /// Session the host runs the turn in.
        "sessionId" => pub session_id: SessionId,
        /// Reasoning effort the session currently holds.
        "sessionReasoningEffort" if is_none => pub session_reasoning_effort: Option<String>,
        /// Whether the user has token-based billing.
        "tokenBasedBilling" => pub token_based_billing: bool,
    }

    /// The validated model, reasoning effort, and plan-mode selection for a non-interactive first turn.
    pub(crate) struct ModelsResolveHeadlessConfigurationResult {
        /// Model the turn runs on.
        "effectiveModel" => pub effective_model: String,
        /// Error that stops the run, when the selection is not valid.
        "fatalError" if is_none => pub fatal_error: Option<String>,
        /// Messages to show before the turn.
        #[doc(hidden)]
        "messages" => pub(crate) messages: Vec<ModelsHeadlessConfigurationMessage>,
        /// Plan-mode context tier.
        "planContextTier" if is_none => pub plan_context_tier: Option<String>,
        /// Validated plan-mode model.
        "planModel" if is_none => pub plan_model: Option<String>,
        /// Validated plan-mode reasoning effort.
        "planReasoningEffort" if is_none => pub plan_reasoning_effort: Option<String>,
        /// Reasoning effort the turn runs with.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Model the host must switch the session to, when it differs from the selection.
        "switchModel" if is_none => pub switch_model: Option<String>,
    }

    /// The model selection sources a host gathered before it creates its first session.
    pub(crate) struct ModelsResolveStartupConfigurationRequest {
        /// Model the host pins for its agent, which owns reasoning-effort semantics when set.
        "agentModel" if is_none => pub agent_model: Option<String>,
        /// Whether alternative model providers are enabled.
        "altProvidersEnabled" => pub alt_providers_enabled: bool,
        /// Auto routing profile named on the command line.
        "cliAutoTier" if is_none => pub cli_auto_tier: Option<String>,
        /// Context tier named on the command line.
        "cliContextTier" if is_none => pub cli_context_tier: Option<String>,
        /// Model named on the command line.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Reasoning effort named on the command line.
        "cliReasoningEffort" if is_none => pub cli_reasoning_effort: Option<String>,
        /// Auto routing profile named in the merged settings.
        "configAutoTier" if is_none => pub config_auto_tier: Option<String>,
        /// Context tier named in the merged settings.
        "configContextTier" if is_none => pub config_context_tier: Option<String>,
        /// Fusion tier named in the merged settings, unwrapped from its overridable form. A Fusion tier outranks the settings Auto routing profile.
        "configFusionTier" if is_none => pub config_fusion_tier: Option<String>,
        /// Model named in the merged settings.
        "configModel" if is_none => pub config_model: Option<String>,
        /// Provider ID the merged settings pair with their model.
        "configProviderId" if is_none => pub config_provider_id: Option<String>,
        /// Reasoning effort named in the merged settings.
        "configReasoningEffort" if is_none => pub config_reasoning_effort: Option<String>,
        /// Whether dynamic Auto routing is available to the session the host will create. Omitted means unavailable.
        "dynamicAutoTiersEnabled" if is_none => pub dynamic_auto_tiers_enabled: Option<bool>,
        /// Auto routing profile named in the environment.
        "environmentAutoTier" if is_none => pub environment_auto_tier: Option<String>,
        /// Model named in the environment.
        "environmentModel" if is_none => pub environment_model: Option<String>,
        /// Model family the merged settings select.
        "modelFamily" if is_none => pub model_family: Option<String>,
        /// Whether the host configured a custom model provider.
        "providerConfigured" => pub provider_configured: bool,
    }

    /// The model, Auto routing profile, reasoning effort, and context tier a host's first session starts with.
    pub(crate) struct ModelsResolveStartupConfigurationResult {
        /// Notice to show when a configured profile the host cannot route on was ignored.
        "autoTierFallbackNotice" if is_none => pub auto_tier_fallback_notice: Option<String>,
        /// Runnable Auto routing profile. Omitted when a configured profile was ignored.
        "initialAutoTier" if is_none => pub initial_auto_tier: Option<String>,
        /// Whether the Auto routing profile came from the command line or the environment rather than settings. Resume applies only an explicit profile.
        "initialAutoTierIsExplicit" => pub initial_auto_tier_is_explicit: bool,
        /// Context tier the session starts with.
        "initialContextTier" if is_none => pub initial_context_tier: Option<String>,
        /// Model the session starts with, when one was named.
        "initialModel" if is_none => pub initial_model: Option<String>,
        /// Provider ID paired with a settings-selected model.
        "initialProviderId" if is_none => pub initial_provider_id: Option<String>,
        /// Reasoning effort the session starts with.
        "initialReasoningEffort" if is_none => pub initial_reasoning_effort: Option<String>,
        /// Whether the selected provider defines reasoning-effort semantics.
        "usesProviderDefinedReasoningEffort" => pub uses_provider_defined_reasoning_effort: bool,
    }

    /// Options for a host's startup model admission check.
    pub struct ModelStartupAdmissionRequest {
        /// Claims the session's one-time enablement prompt only when its catalog is ready.
        "claimEnablement" if is_none => pub claim_enablement: Option<bool>,
    }

    /// A cached startup model snapshot and an optional one-time enablement prompt. This check never resolves credentials or fetches a catalog.
    pub struct ModelStartupAdmissionResult {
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
    pub(crate) struct ModelStatus {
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

    /// An Auto preference request for the session. This updates Auto configuration only; it does not change the selected model to `auto`.
    pub struct ModelSwitchAutoTierRequest {
        /// Auto preference to activate when a future user turn using the `auto` model safely mints a replacement model and token pair. Pass null to return to provider-default Auto routing. For Copilot Fusion, prefer `fusionTier`: the `balance`, `hydrafusion` and `hydrafusion-max` identifiers it replaces remain accepted but are deprecated.
        "autoTier" => pub auto_tier: Option<AutoTier>,
        /// Origin to record on the effective `session.model_change` event. Defaults to `sdk` when omitted.
        "source" if is_none => pub source: Option<ModelChangeSource>,
    }

    /// Immediate acknowledgement and Auto preference snapshot after a switch request. This result never implies that a pending preference committed.
    pub struct ModelSwitchAutoTierResult {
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

    /// A Copilot Fusion tier request for the session, named as the CLI's `--fusion-tier` names it. The runtime resolves the tier to the Auto routing preference it stands for and requests that preference exactly as `switchAutoTier` does. This updates Auto configuration only; it does not change the selected model to `auto`.
    pub struct ModelSwitchFusionTierRequest {
        /// Copilot Fusion tier to activate when a future user turn using the `auto` model safely mints a replacement model and token pair. Use `switchAutoTier` to return to provider-default Auto routing.
        "fusionTier" => pub fusion_tier: FusionTier,
        /// Origin to record on the effective `session.model_change` event. Defaults to `sdk` when omitted.
        "source" if is_none => pub source: Option<ModelChangeSource>,
    }

    /// Target model identifier and optional reasoning effort, summary, capability overrides, and context tier.
    pub struct ModelSwitchToRequest {
        /// Optional Auto routing preference to stage atomically with selecting `auto`. Pass null to return to provider-default Auto routing. This field is rejected when `modelId` is not `auto`. For Copilot Fusion, prefer `fusionTier`: the `balance`, `hydrafusion` and `hydrafusion-max` identifiers it replaces remain accepted but are deprecated.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// Explicit response to a model-switch compaction preflight: `compact` compacts the conversation and then switches; `cancel` keeps the current model and conversation and reports status `cancelled`. Omit it to have a switch that needs compaction report status `confirmation_required` with a `confirmation` projection and change nothing; resubmit with a decision to proceed. One exception: when the conversation holds a native compaction item the target model cannot read and the session was not created with `interactiveUser: true`, omission counts as `compact`, so the model that produced the item rewrites it as a text summary, which takes one extra model request, and the switch is applied. Sessions created with `interactiveUser: true` get the `confirmation_required` result instead, with `historyConversionModelDisplayName` set. Send `cancel` to leave such a session unchanged without that request.
        "compactionDecision" if is_none => pub compaction_decision: Option<String>,
        /// Explicit context tier for the selected model. `"default"` / `"long_context"` apply the requested tier; omit this field to use normal model behavior with no explicit tier.
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// When true, defer this switch (enqueue it) if another model change is already queued, even when no turn is active — so it drains last (FIFO) and wins over the already-queued change. Intended for genuine user-initiated model selections; internal restore/reapply switches omit it and apply immediately when no turn is active. When no other model change is queued this has no effect (a switch still applies immediately unless a turn is active).
        "deferIfModelChangeQueued" if is_none => pub defer_if_model_change_queued: Option<bool>,
        /// Optional Copilot Fusion tier to stage atomically with selecting `fusion` or `auto`, matching the CLI's `--fusion-tier`. The runtime resolves it to the Auto routing preference it stands for and stages that preference exactly like `autoTier`. Cannot be combined with `autoTier`, and is rejected when `modelId` is not `fusion` or `auto`.
        "fusionTier" if is_none => pub fusion_tier: Option<FusionTier>,
        /// Override individual model capabilities resolved by the runtime
        "modelCapabilities" if is_none => pub model_capabilities: Option<ModelCapabilitiesOverride>,
        /// Settings scope used when persisting the selected model.
        "modelChangeScope" if is_none => pub model_change_scope: Option<String>,
        /// Model id to switch to, as returned by `list`. Include providerId to select an exact catalog entry when providers share the id. Without providerId, a bare id retains incumbent selection behavior; a registry-qualified id (`provider/id`, e.g. `acme/claude-sonnet`) targets a BYOK model.
        "modelId" => pub model_id: String,
        /// Optional settings context and explicit-override flags used to persist a picker selection.
        "pickerPersistence" if is_none => pub picker_persistence: Option<ModelPickerPersistenceRequest>,
        /// Provider id from the selected list entry's provider reference. Selects this exact provider/model pair; an unavailable pair fails rather than using another provider. Omit for deterministic legacy bare-model selection.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Reasoning effort level to use for the model. CAPI values are model-defined and validated against the selected model; BYOK providers may define additional values. "none" disables reasoning. Pass null to clear any session effort override and fall back to the model's default. When omitted, the session's current effort is kept.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Reasoning summary mode to request for supported model clients
        "reasoningSummary" if is_none => pub reasoning_summary: Option<ReasoningSummary>,
        /// Optional repository settings scope to persist after the switch commits.
        "repoScope" if is_none => pub repo_scope: Option<String>,
        /// Require the target to be currently available and enabled before applying the switch.
        "requireAvailable" if is_none => pub require_available: Option<bool>,
        /// When true, evaluate context-window compaction policy before applying the switch, including effort-only and unchanged selections while idle. An effort-only change applies immediately without compaction when a turn is active, including when the turn starts during preflight; an explicit `compactionDecision: "cancel"` still cancels the change. Other switches retain preflight and may be deferred until the active turn ends.
        "runCompactionPreflight" if is_none => pub run_compaction_preflight: Option<bool>,
        /// Origin to record on the effective `session.model_change` event for trusted in-process calls. Transport SDK calls are always recorded as `sdk`, regardless of this value.
        "source" if is_none => pub source: Option<ModelChangeSource>,
        /// Output verbosity level to request for supported models
        "verbosity" if is_none => pub verbosity: Option<Verbosity>,
    }

    /// The model identifier active on the session after the switch.
    pub struct ModelSwitchToResult {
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

    /// The unit one model's published token prices are quoted in.
    pub struct ModelTokenPriceUnit {
        /// Model ID the unit applies to, matching the id of a models.list entry.
        "modelId" => pub model_id: String,
        /// Unit this model's token prices are quoted in.
        "unit" => pub unit: TokenPriceUnit,
    }

    /// BYOK providers and/or models to add to the session's registry at runtime. Both fields are optional; provide providers, models, or both.
    pub struct ProviderAddRequest {
        /// BYOK model definitions to register. Each must reference a provider that is already registered or included in this same call. Selection ids (`provider/id`) must be unique across the registry.
        "models" if is_none => pub models: Option<Vec<ProviderModelConfig>>,
        /// Named BYOK provider connections to register, additive to the session registry. Names must not contain '/'. An existing name can be supplied only when this call adds new models for it and the connection settings, including headers, match the registered provider.
        "providers" if is_none => pub providers: Option<Vec<NamedProviderConfig>>,
    }

    /// The selectable model entries synthesized for the models added by this call.
    pub struct ProviderAddResult {
        /// Synthesized selectable model entries for the newly added BYOK models, each under its provider-qualified selection id (`provider/id`). Empty when only providers were added.
        "models" => pub models: Vec<serde_json::Value>,
    }

    /// Inputs for resolving a host provider context.
    pub(crate) struct ProviderContextResolveRequest {
        /// Model selected by the host, when present.
        "cliModel" if is_none => pub cli_model: Option<String>,
        /// Exact environment snapshot. Omit to read the process environment; an empty map disables ambient discovery.
        #[doc(hidden)]
        "environment" if is_none => pub(crate) environment: Option<HashMap<String, String>>,
        /// Whether the host selected the path explicitly.
        "isExplicitSource" => pub is_explicit_source: bool,
        /// Path to the host's provider configuration file. Native wire requests can omit this path for environment-only resolution.
        "path" if is_none => pub path: Option<String>,
    }

    /// A snapshot of the provider endpoint the session is currently configured to talk to.
    pub struct ProviderEndpoint {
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

    /// Optional model identifier to scope the endpoint snapshot to.
    pub struct ProviderGetEndpointRequest {
        /// Model identifier the caller intends to use against the returned endpoint. Used to pick the correct wire shape. Omit to use whichever model the session is currently using.
        "modelId" if is_none => pub model_id: Option<String>,
    }

    /// Credential-free provider configuration status for the selected model.
    pub struct ProviderStatus {
        /// Whether the selected model uses a custom provider instead of requiring GitHub authentication.
        "hasCustomProvider" => pub has_custom_provider: bool,
    }

    /// Authoritative BYOK provider and model registry snapshot to apply atomically to the session.
    pub struct ProviderSyncRequest {
        /// BYOK model definition snapshot. Models absent from this list are removed.
        "models" if is_none => pub models: Option<Vec<ProviderModelConfig>>,
        /// Named BYOK provider connection snapshot. Providers absent from this list are removed.
        "providers" if is_none => pub providers: Option<Vec<NamedProviderConfig>>,
    }

    /// The selectable model entries and selection ids synthesized for the synchronized BYOK models.
    pub struct ProviderSyncResult {
        /// True when synchronization withdrew the selected host-managed model, leaving the session with no explicit selection, so ordinary model resolution picks the session default. Synchronization never promotes a surviving host model in its place: publishing a model offers it, and the choice of which model to use stays with the user.
        "modelDeselected" if is_none => pub model_deselected: Option<bool>,
        /// Synthesized selectable model entries for the synchronized BYOK models.
        "models" => pub models: Vec<serde_json::Value>,
        /// Provider-qualified model selection ids present after synchronization.
        "selectionIds" => pub selection_ids: Vec<String>,
    }

    /// Asks the SDK client to acquire a bearer token for a BYOK provider whose config set `hasBearerTokenProvider: true`. Issued by the runtime before each outbound model request; the runtime does no caching, so this is sent once per request.
    pub struct ProviderTokenAcquireRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Explicit name of the BYOK connection needing a token, including when it is the default connection.
        "providerName" => pub provider_name: String,
    }

    /// Request to update one provider-local model in a single session.
    pub struct ProviderUpdateModelRequest {
        /// Replacement model definition. Its provider and id identify the session row to replace.
        "model" => pub model: ProviderModelConfig,
    }

    /// Request to update one provider's connection settings in a single session.
    pub struct ProviderUpdateProviderRequest {
        /// Replacement provider settings. Credentials and custom headers are not accepted in this session update.
        "provider" => pub provider: SavedProviderConfigurationProviderInput,
    }

    /// Host-managed model selection ids to withdraw from the session's BYOK registry.
    pub struct ProviderWithdrawRequest {
        /// Provider-qualified selection ids to withdraw. Ids that are not registered are ignored, so withdrawal is idempotent. A provider left with no models referencing it is removed too, unless it is the session's default provider.
        "models" => pub models: Vec<String>,
    }

    /// What the withdrawal actually removed from the registry.
    pub struct ProviderWithdrawResult {
        /// True when withdrawal removed the selected host-managed model, leaving the session with no explicit selection, so ordinary model resolution picks the session default. Withdrawal never promotes a surviving model in its place: the choice of which model to use stays with the user.
        "modelDeselected" if is_none => pub model_deselected: Option<bool>,
        /// Providers removed because one of the withdrawn models was the last entry referencing them. The default provider and providers that merely have no models are not removed.
        "providersRemoved" => pub providers_removed: Vec<String>,
        /// Selection ids that were registered and are now withdrawn. Excludes requested ids that were not present.
        "withdrawn" => pub withdrawn: Vec<String>,
    }

    /// Saved configuration. Reading does not activate, select, or load a model.
    pub struct ProvidersConfigReadResult {
        /// Saved model definitions in file order.
        "models" => pub models: Vec<ProviderModelConfig>,
        /// Providers in saved order.
        "providers" => pub providers: Vec<SavedProviderConfigurationProvider>,
    }

    /// Result of updating shared saved provider settings.
    pub struct ProvidersConfigUpdateProviderResult {
        /// Name of the provider whose settings were updated.
        "providerName" => pub provider_name: String,
    }

    /// Result of updating one saved provider model.
    pub struct ProvidersConfigUpdateModelResult {
        /// Provider-local id of the updated model.
        "modelId" => pub model_id: String,
        /// Name of the provider that owns the updated model.
        "providerName" => pub provider_name: String,
    }

    /// Result of removing one saved provider model.
    pub struct ProvidersConfigRemoveModelResult {
        /// True when removing the final model also removed its provider and managed credential.
        "providerRemoved" => pub provider_removed: bool,
    }

    /// Result of adding a model to the saved provider configuration.
    pub struct ProvidersConfigAddModelResult {
        /// True when this operation created the provider row.
        "providerAdded" => pub provider_added: bool,
    }

    /// The running runtime's complete catalog of well-known built-in model IDs, including supported models and additional IDs with built-in metadata.
    pub struct ModelsGetBuiltInCatalogResult {
        /// Built-in model entries.
        "models" => pub models: Vec<BuiltInModelCatalogEntry>,
    }
}

wire_struct! {
    /// Exclusions applied to a cache-only selection catalog read.
    pub(crate) struct ModelGetSelectionCatalogRequest {
        /// Excludes Fusion identities offered as enabled, visible tiers by dynamic Auto metadata.
        "excludeAutoTierModels" if is_none => pub exclude_auto_tier_models: Option<bool>,
        /// Azure registry names excluded from each raw source before the cached/registered merge.
        /// The predicate applies on every read, including newly cached or registered sources.
        "excludedAzureRegistries" if is_none => pub excluded_azure_registries: Option<Vec<String>>,
        /// Selection exclusions after the cached/registered merge. Bare IDs match all providers.
        /// JSON [providerId, modelId] keys match one provider; null matches no provider.
        "excludedModelIds" if is_none => pub excluded_model_ids: Option<Vec<String>>,
        /// Model kinds excluded after merge: fusion and routing. Other values have no effect.
        "excludedModelKinds" if is_none => pub excluded_model_kinds: Option<Vec<String>>,
    }
}

/// Whether Auto is available in the controller's model picker.
#[doc = experimental_type_docs!()]
pub(crate) type ModelsHostAutoAvailabilityResult = bool;

experimental_wire! { closed_enum;
    /// Account availability of the runtime image model. Discovery errors are returned as errors, not converted to unavailable.
    pub enum ImageToolModelAvailability {
        /// The account has access to a supported image operation.
        Available => "available",
        /// The runtime default is not available to this account; enabling the tool cannot grant access.
        Unavailable => "unavailable",
    }

    /// A supported image-service operation.
    pub enum ImageToolModelOperation {
        /// Generate an image from a text prompt.
        Generate => "generate",
        /// Generate or edit an image using explicitly selected image inputs.
        Edit => "edit",
    }

    /// Unit the catalog publishes a model's token prices in. The numeric fields of ModelBillingTokenPrices carry no unit of their own, so a client that renders a price needs this to scale it.
    pub enum TokenPriceUnit {
        /// Prices are already quoted in AI Credits and need no conversion.
        AiCredits => "ai_credits",
        /// Prices are quoted in nano-AIU; divide by 1,000,000,000 to get AI Credits.
        NanoAiu => "nano_aiu",
    }
}

shared_wire_struct! {
    /// List of Copilot models available to the resolved user, including capabilities and billing metadata.
    #[doc = experimental_type_docs!()]
    pub struct ModelList,
    pub struct ModelsListResult {
        /// Ordered Auto routing preferences discovered for the resolved account. Present only
        /// when CAPI returned Auto metadata; same shape and semantics as `SessionModelList.auto`.
        "auto" if is_none => pub auto: Option<AutoTierMetadata>,
        /// Decision models the resolved account can call with `decisions.ask`, separate from conversation models, with each model's effective limits. Absent when the `DECISIONS_API` feature flag is off or the runtime does not expose this catalog; empty when the account has none. These entries must not be selected as chat models.
        #[doc = experimental_type_docs!()]
        "decisionModels" if is_none => pub decision_models: Option<Vec<DecisionModelInfo>>,
        /// The runtime's default image model, separate from conversation models, with its availability for the resolved account. The default is reported even when unavailable; clients choose whether to display it. These entries must not be selected as chat models. Absent on runtimes that do not expose this catalog.
        "imageModels" if is_none => pub image_models: Option<Vec<ImageToolModel>>,
        /// List of available models with full metadata
        "models" => pub models: Vec<Model>,
    }

    /// Default selection facts. Resolution does not change the session or persisted settings.
    #[doc = experimental_type_docs!()]
    pub struct ModelResolveDefaultResult,
    pub struct ModelsResolveDefaultResult {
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
    #[doc = experimental_type_docs!()]
    pub struct ModelResolveSelectionResult,
    pub struct ModelsResolveSelectionResult {
        /// Resolved model ID, if available.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Resolved provider ID, if available.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Source of the selected model.
        "source" => pub source: String,
    }

    /// Price units for every catalog model that publishes token prices.
    #[doc = experimental_type_docs!()]
    pub struct ModelTokenPriceUnitList,
    pub struct ModelsListTokenPriceUnitsResult {
        /// One entry per model that publishes token prices, in catalog order. A model with no published prices is omitted.
        "units" => pub units: Vec<ModelTokenPriceUnit>,
    }

    /// Provider context and diagnostics for the host.
    #[doc = experimental_type_docs!()]
    pub(crate) struct ProviderContextResolveResult,
    pub(crate) struct ProvidersResolveContextResult {
        /// Whether a provider context was configured.
        "configured" => pub configured: bool,
        /// Opaque identifier of the configured provider context.
        "contextId" if is_none => pub context_id: Option<String>,
        /// Provider configuration errors.
        "errors" => pub errors: Vec<String>,
        /// Whether GHES credentials were ignored because offline mode is disabled.
        "ghesCredentialsIgnoredOfflineOff" => pub ghes_credentials_ignored_offline_off: bool,
        /// Whether the provider is a GHES provider.
        "isGhes" => pub is_ghes: bool,
        /// Selected model identifier, when present.
        "modelId" if is_none => pub model_id: Option<String>,
        /// Nonfatal diagnostics.
        "warnings" => pub warnings: Vec<String>,
    }

    /// A bearer token supplied by the SDK client for a BYOK provider. The runtime sets it as `Authorization: Bearer <token>` on the outbound request and does no caching; the SDK consumer owns token caching and refresh.
    #[doc = experimental_type_docs!()]
    pub struct ProviderTokenAcquireResult,
    pub struct ProviderTokenGetTokenResult {
        /// The bearer token value (without the `Bearer ` prefix).
        "token" => pub token: String,
    }
}
