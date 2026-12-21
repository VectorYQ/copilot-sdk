/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;
import javax.annotation.processing.Generated;

/**
 * API methods for the {@code model} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionModelApi {

    private static final com.fasterxml.jackson.databind.ObjectMapper MAPPER = RpcMapper.INSTANCE;

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code model.listWatch} sub-namespace. */
    final SessionModelListWatchApi listWatch;

    /** @param caller the RPC transport function */
    SessionModelApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.listWatch = new SessionModelListWatchApi(caller, sessionId);
    }

    /**
     * Refines draft text with the original session's utility-model policy and renewable credentials. Does not send a conversation turn, run tools, or change history.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UtilityPromptResult> refinePrompt(SessionModelRefinePromptParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.refinePrompt", _p, UtilityPromptResult.class);
    }

    /**
     * Generates a branch slug with the original session's model policy and renewable credentials, including its established derived-name fallback.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelGenerateBranchSlugResult> generateBranchSlug(SessionModelGenerateBranchSlugParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.generateBranchSlug", _p, ModelGenerateBranchSlugResult.class);
    }

    /**
     * Gets the session's authoritative model snapshot, including the committed Auto preference and any newer unclaimed Auto preference waiting for a future user turn.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelGetCurrentResult> getCurrent() {
        return caller.invoke("session.model.getCurrent", java.util.Map.of("sessionId", this.sessionId), SessionModelGetCurrentResult.class);
    }

    /**
     * Resolves a default model from fresh host settings, the host environment, and the caller's exact catalog snapshot, without retaining the current model or reasoning override. Does not fetch models, read the session catalog cache, or mutate selection. Requires a trusted host because the request supplies a settings context.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelResolveDefaultResult> resolveDefault(SessionModelResolveDefaultParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.resolveDefault", _p, ModelResolveDefaultResult.class);
    }

    /**
     * Resolves a model from a trusted host's captured selection, settings, catalog, and provider context without changing the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelResolveSelectionResult> resolveSelection(SessionModelResolveSelectionParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.resolveSelection", _p, ModelResolveSelectionResult.class);
    }

    /**
     * Reads the session's cached startup model state without fetching a catalog or resolving credentials. An interactive host can claim the one-time enablement prompt after applying its startup configuration. Claims remain shared with the owning host and are scoped to this session's lifetime.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelStartupAdmissionResult> startupAdmission(SessionModelStartupAdmissionParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.startupAdmission", _p, SessionModelStartupAdmissionResult.class);
    }

    /**
     * Reports Auto eligibility for a model picker without fetching a catalog or resolving credentials. An unhydrated roster account is ineligible. Other accounts use the runtime process COPILOT_API_URL or the account API endpoint. This differs from turn resolution eligibility.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> isAutoAvailableForPicker() {
        return caller.invoke("session.model.isAutoAvailableForPicker", java.util.Map.of("sessionId", this.sessionId), Boolean.class);
    }

    /**
     * Classifies a serialized model-catalog error and returns request identifiers, authorization details, and the bound account's Copilot settings URL. Hosts use these facts to present catalog failures without parsing provider errors or deriving enterprise URLs themselves. Does not resolve credentials or fetch models.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelLoadErrorDetails> describeLoadError(SessionModelDescribeLoadErrorParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.describeLoadError", _p, ModelLoadErrorDetails.class);
    }

    /**
     * Switches the session to a model and optional reasoning configuration.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelSwitchToResult> switchTo(SessionModelSwitchToParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.switchTo", _p, SessionModelSwitchToResult.class);
    }

    /**
     * Requests an Auto preference change without changing the session's selected model. The latest unclaimed request wins; the runtime commits it only after a later prompt using the `auto` model mints a usable model and token pair. A `pending` response confirms that the request was accepted, not that it committed. Observe eventual success through `session.model_change`, failure through the ephemeral `session.auto_tier_switch_failed` event, or current unclaimed state through `session.model.getCurrent`.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelSwitchAutoTierResult> switchAutoTier(SessionModelSwitchAutoTierParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.switchAutoTier", _p, SessionModelSwitchAutoTierResult.class);
    }

    /**
     * Requests a Copilot Fusion tier without changing the session's selected model, naming the tier as the CLI's `--fusion-tier` does. The runtime resolves the tier to the Auto routing preference it stands for and then behaves exactly like `switchAutoTier`: the latest unclaimed request wins, and the runtime commits it only after a later prompt using the `auto` model mints a usable model and token pair.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelSwitchAutoTierResult> switchFusionTier(SessionModelSwitchFusionTierParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.switchFusionTier", _p, SessionModelSwitchAutoTierResult.class);
    }

    /**
     * Resolves and applies organization-managed and repository model overlays.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelSwitchToResult> applyStartupOverlay(SessionModelApplyStartupOverlayParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.applyStartupOverlay", _p, ModelSwitchToResult.class);
    }

    /**
     * Clears an unchanged startup model/provider seed before default-model resolution, optionally installing a session model assignment first. Never clears a resumed or user-selected model.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelClearStartupSeedResult> clearStartupSeed(SessionModelClearStartupSeedParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.clearStartupSeed", _p, ModelClearStartupSeedResult.class);
    }

    /**
     * Makes an AI-credit limit the host requested for a cold resume the session's limit, replacing the one replay restored, without a limit-change event or telemetry. A limit at or below the AI credits the session has already used is refused, and the session keeps its recorded limit.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelApplyRequestedSessionLimitsResult> applyRequestedSessionLimits(SessionModelApplyRequestedSessionLimitsParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.applyRequestedSessionLimits", _p, ModelApplyRequestedSessionLimitsResult.class);
    }

    /**
     * Replaces or clears the host-supplied model allowlist for a running session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelSetAllowedModelsResult> setAllowedModels(SessionModelSetAllowedModelsParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.setAllowedModels", _p, SessionModelSetAllowedModelsResult.class);
    }

    /**
     * Updates the session's reasoning effort without changing the selected model.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelSetReasoningEffortResult> setReasoningEffort(SessionModelSetReasoningEffortParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.setReasoningEffort", _p, SessionModelSetReasoningEffortResult.class);
    }

    /**
     * Reads pricing, enablement, entitled reasoning policy, and selectable context tiers from the session's cached and registered model catalog. IDE and protocol hosts use this to render model selectors without duplicating runtime policy. This read never resolves credentials or fetches a catalog. Call session.model.list first; ready remains false until a cached or registered model catalog is available.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelGetSelectionPolicyResult> getSelectionPolicy() {
        return caller.invoke("session.model.getSelectionPolicy", java.util.Map.of("sessionId", this.sessionId), SessionModelGetSelectionPolicyResult.class);
    }

    /**
     * Reads allowed cached model metadata and runtime selection, account, and Auto policy without discovery, credential resolution, or mutation.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelSelectionCatalog> getSelectionCatalog(SessionModelGetSelectionCatalogParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.getSelectionCatalog", _p, ModelSelectionCatalog.class);
    }

    /**
     * Reads the session's model selection with its status-line label, Auto routing, and Auto billing facts. This read never resolves credentials, fetches a catalog, or changes the selection.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelStatus> getStatus() {
        return getStatus(null);
    }

    /**
     * Reads the session's model selection with its status-line label, Auto routing, and Auto billing facts. This read never resolves credentials, fetches a catalog, or changes the selection.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelStatus> getStatus(SessionModelGetStatusParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = params == null ? MAPPER.createObjectNode() : MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.getStatus", _p, ModelStatus.class);
    }

    /**
     * Resolves and commits the interactive host's startup model, reasoning effort, and context tier for its own session after the model catalog loads, then returns the resulting status. Requires the trusted in-process CLI host. Returns ready false while the catalog is not loaded.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelStatus> initializeSelection(SessionModelInitializeSelectionParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.initializeSelection", _p, ModelStatus.class);
    }

    /**
     * Updates the session's service tier preference without changing the selected model or its other settings.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelSetServiceTierResult> setServiceTier(SessionModelSetServiceTierParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.setServiceTier", _p, SessionModelSetServiceTierResult.class);
    }

    /**
     * Reads canonical repository model restrictions and fallback choice for a directory supplied by the session's host. SDK applications use this to present repository restrictions separately from catalog pricing and host allowlists. The runtime inspects the supplied directory on this host, even for a relay session; it never substitutes the session directory. Missing or empty cwd returns a deny-all policy and a notice only once per runtime process. This read does not change model selection or host restrictions. Policy load errors reject the request.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelGetRepositoryPolicyResult> getRepositoryPolicy(SessionModelGetRepositoryPolicyParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.getRepositoryPolicy", _p, ModelGetRepositoryPolicyResult.class);
    }

    /**
     * Reads the initial provider-defined reasoning effort for a session without changing its selection. An existing session effort takes precedence.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelGetProviderReasoningDefaultResult> getProviderReasoningDefault(SessionModelGetProviderReasoningDefaultParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.getProviderReasoningDefault", _p, ModelGetProviderReasoningDefaultResult.class);
    }

    /**
     * Computes whether the session's current model shows reasoning summaries and how a host should present them: the default Ctrl+T visibility, reasoning headers, the hidden-summaries hint, and whether a persisted `showReasoning` setting is redundant. The runtime folds in the session's model catalog, selection and reasoning-summaries experiment assignment; the host supplies only its own persisted setting and current visibility. This method reads the session's resolved model catalog rather than resolving it, so call `session.model.list` first on a session that has not listed models or run a turn; until then the result is `ready: false`. A session that resolves models without a Copilot catalog, that is a BYOK registry or an alternate provider, never caches one and stays `ready: false`.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelGetReasoningSummariesResult> getReasoningSummaries(SessionModelGetReasoningSummariesParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.getReasoningSummaries", _p, SessionModelGetReasoningSummariesResult.class);
    }

    /**
     * Runs the one-time cleanup of a persisted `showReasoning` setting that only restates the session model's default. The runtime deletes the setting only when its value and in-process mutation revision are unchanged, then records the `reasoningSummariesCleanupDone` global state marker. It runs at most once for each session and does nothing when the marker exists or the global state document is unreadable. Returns `ready: false` without changes until the session has a model catalog and a selected model.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelInitializeReasoningSummariesResult> initializeReasoningSummaries(SessionModelInitializeReasoningSummariesParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.initializeReasoningSummaries", _p, ModelInitializeReasoningSummariesResult.class);
    }

    /**
     * Claims the `client_version_deprecated` warnings that the service published for the session's selected model, so the host can show them once at startup. The first call after the session has a model catalog and a selected model returns the warnings and records the claim for the session in this runtime process; later calls return no warnings. Calls before then return no warnings and do not record the claim. Only the session's original host can call this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelClaimStartupDeprecationWarningsResult> claimStartupDeprecationWarnings() {
        return caller.invoke("session.model.claimStartupDeprecationWarnings", java.util.Map.of("sessionId", this.sessionId), ModelClaimStartupDeprecationWarningsResult.class);
    }

    /**
     * Gets the complementary-family critic model that the rubber-duck agent's `complementary` strategy selects for the session's selected model. The runtime resolves a model display name or alias against the session's model catalog and uses the catalog's price category for that model. This method reads the session's cached model catalog and does not resolve it, so call `session.model.list` first on a session that has not listed models or run a turn; until then `modelId` is omitted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelGetComplementaryCriticResult> getComplementaryCritic() {
        return caller.invoke("session.model.getComplementaryCritic", java.util.Map.of("sessionId", this.sessionId), ModelGetComplementaryCriticResult.class);
    }

    /**
     * Describes this client's Copilot model catalog using the session's original authentication and integration. Remote clients can enrich host models without forwarding this request to that host or changing its advertised membership. The result preserves raw CAPI descriptions, including billing.token_prices, capability flags, and snake_case limits. Unlike models.list and session.model.list, it does not normalize model fields. Sessions without Copilot authentication or with a custom provider return an empty list. Omitted skipCache preserves existing cache behavior.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelDescribeClientCatalogResult> describeClientCatalog(SessionModelDescribeClientCatalogParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.describeClientCatalog", _p, ModelDescribeClientCatalogResult.class);
    }

    /**
     * Enables the organization policy for a catalog model with the session's credentials. A failure returns type error and its message, not a rejected request.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelEnablePolicyResult> enablePolicy(SessionModelEnablePolicyParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.enablePolicy", _p, ModelEnablePolicyResult.class);
    }

    /**
     * Lists models available to this session using its own auth and integration context. Connected hosts (CLI TUI, GitHub App) should call this through the session client so remote sessions return the remote CLI's available models rather than the caller's.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelListResult> list() {
        return list(null);
    }

    /**
     * Lists models available to this session using its own auth and integration context. Connected hosts (CLI TUI, GitHub App) should call this through the session client so remote sessions return the remote CLI's available models rather than the caller's.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionModelListResult> list(SessionModelListParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = params == null ? MAPPER.createObjectNode() : MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.list", _p, SessionModelListResult.class);
    }

}
